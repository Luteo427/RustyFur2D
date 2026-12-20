# Записи 2099001–2100000

[По модулям](README.md) · [Предыдущий том](symbols-2099.md) · [Следующий том](symbols-2101.md)

<a id="sym-2099001"></a>

## nonstd::optional_lite::operator !=

Source/ThirdParty/rpclib/2.2.1/include/rpc/nonstd/optional.hpp, строка 971 · function

```
bool nonstd::optional_lite::operator !=(T const & v,optional<T> const & x)
```

AST · строки 971–974

```
973 Возвращает bool(x) ? v != *x : true
```

<a id="sym-2099002"></a>

## nonstd::optional_lite::operator <

Source/ThirdParty/rpclib/2.2.1/include/rpc/nonstd/optional.hpp, строка 976 · function

```
bool nonstd::optional_lite::operator <(optional<T> const & x,const T & v)
```

AST · строки 976–979

```
978 Возвращает bool(x) ? *x < v : true
```

<a id="sym-2099003"></a>

## nonstd::optional_lite::operator <

Source/ThirdParty/rpclib/2.2.1/include/rpc/nonstd/optional.hpp, строка 981 · function

```
bool nonstd::optional_lite::operator <(T const & v,optional<T> const & x)
```

AST · строки 981–984

```
983 Возвращает bool(x) ? v < *x : false
```

<a id="sym-2099004"></a>

## nonstd::optional_lite::operator <=

Source/ThirdParty/rpclib/2.2.1/include/rpc/nonstd/optional.hpp, строка 986 · function

```
bool nonstd::optional_lite::operator <=(optional<T> const & x,const T & v)
```

AST · строки 986–989

```
988 Возвращает bool(x) ? *x <= v : true
```

<a id="sym-2099005"></a>

## nonstd::optional_lite::operator <=

Source/ThirdParty/rpclib/2.2.1/include/rpc/nonstd/optional.hpp, строка 991 · function

```
bool nonstd::optional_lite::operator <=(T const & v,optional<T> const & x)
```

AST · строки 991–994

```
993 Возвращает bool(x) ? v <= *x : false
```

<a id="sym-2099006"></a>

## nonstd::optional_lite::operator >

Source/ThirdParty/rpclib/2.2.1/include/rpc/nonstd/optional.hpp, строка 996 · function

```
bool nonstd::optional_lite::operator >(optional<T> const & x,const T & v)
```

AST · строки 996–999

```
998 Возвращает bool(x) ? *x > v : false
```

<a id="sym-2099007"></a>

## nonstd::optional_lite::operator >

Source/ThirdParty/rpclib/2.2.1/include/rpc/nonstd/optional.hpp, строка 1001 · function

```
bool nonstd::optional_lite::operator >(T const & v,optional<T> const & x)
```

AST · строки 1001–1004

```
1003 Возвращает bool(x) ? v > *x : true
```

<a id="sym-2099008"></a>

## nonstd::optional_lite::operator >=

Source/ThirdParty/rpclib/2.2.1/include/rpc/nonstd/optional.hpp, строка 1006 · function

```
bool nonstd::optional_lite::operator >=(optional<T> const & x,const T & v)
```

AST · строки 1006–1009

```
1008 Возвращает bool(x) ? *x >= v : false
```

<a id="sym-2099009"></a>

## nonstd::optional_lite::operator >=

Source/ThirdParty/rpclib/2.2.1/include/rpc/nonstd/optional.hpp, строка 1011 · function

```
bool nonstd::optional_lite::operator >=(T const & v,optional<T> const & x)
```

AST · строки 1011–1014

```
1013 Возвращает bool(x) ? v >= *x : true
```

<a id="sym-2099010"></a>

## nonstd::optional_lite::swap

Source/ThirdParty/rpclib/2.2.1/include/rpc/nonstd/optional.hpp, строка 1019 · function

```
void nonstd::optional_lite::swap(optional<T> & x,optional<T> & y)
```

Передаёт управление x.swap с аргументами  y . Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1019–1025

```
1024 Вызывает x.swap( y )
```

<a id="sym-2099011"></a>

## nonstd::optional_lite::make_optional

Source/ThirdParty/rpclib/2.2.1/include/rpc/nonstd/optional.hpp, строка 1030 · function

```
optional_constexpr optional<typename std::decay<T>::type> nonstd::optional_lite::make_optional(T && v)
```

AST · строки 1030–1033

```
1032 Возвращает optional< typename std::decay<T>::type >( std::forward<T>( v ) )
```

<a id="sym-2099012"></a>

## nonstd::optional_lite::make_optional

Source/ThirdParty/rpclib/2.2.1/include/rpc/nonstd/optional.hpp, строка 1036 · function

```
optional_constexpr optional<T> nonstd::optional_lite::make_optional(Args &&...args)
```

AST · строки 1036–1039

```
1038 Возвращает optional<T>( in_place, std::forward<Args>(args)...)
```

<a id="sym-2099013"></a>

## nonstd::optional_lite::make_optional

Source/ThirdParty/rpclib/2.2.1/include/rpc/nonstd/optional.hpp, строка 1042 · function

```
optional_constexpr optional<T> nonstd::optional_lite::make_optional(std::initializer_list<U> il,Args &&...args)
```

AST · строки 1042–1045

```
1044 Возвращает optional<T>( in_place, il, std::forward<Args>(args)...)
```

<a id="sym-2099014"></a>

## nonstd::optional_lite::make_optional

Source/ThirdParty/rpclib/2.2.1/include/rpc/nonstd/optional.hpp, строка 1050 · function

```
optional<T> nonstd::optional_lite::make_optional(T const & v)
```

AST · строки 1050–1053

```
1052 Возвращает optional<T>( v )
```

<a id="sym-2099015"></a>

## std::hash::operator ()

Source/ThirdParty/rpclib/2.2.1/include/rpc/nonstd/optional.hpp, строка 1073 · function

```
std::size_t std::hash::operator ()(nonstd::optional<T> const & v) const
```

AST · строки 1073–1076

```
1075 Возвращает bool( v ) ? hash<T>()( *v ) : 0
```

<a id="sym-2099016"></a>

## rpc::rpc_error::get_function_name

Source/ThirdParty/rpclib/2.2.1/include/rpc/rpc_error.h, строка 22 · prototype

```
std::string rpc::rpc_error::get_function_name() const
```

Комментарий исходника

```
! \brief Returns the name of the function that was
! called on the server while the error occurred.
```

<a id="sym-2099017"></a>

## rpc::rpc_error::get_error

Source/ThirdParty/rpclib/2.2.1/include/rpc/rpc_error.h, строка 26 · prototype

```
RPCLIB_MSGPACK::object_handle & rpc::rpc_error::get_error()
```

Комментарий исходника

```
! \brief Returns the error object that the server
! provided.
```

<a id="sym-2099018"></a>

## rpc::rpc_error::rpc_error

Source/ThirdParty/rpclib/2.2.1/include/rpc/rpc_error.h, строка 30 · prototype

```
rpc::rpc_error::rpc_error(std::string const & what_arg,std::string const & function_name,std::shared_ptr<RPCLIB_MSGPACK::object_handle> o)
```

Реализация для этой записи пока не установлена.

<a id="sym-2099019"></a>

## rpc::timeout::what

Source/ThirdParty/rpclib/2.2.1/include/rpc/rpc_error.h, строка 44 · prototype

```
const char * rpc::timeout::what() const
```

Комментарий исходника

```
! \brief Describes the exception.
```

<a id="sym-2099020"></a>

## rpc::timeout::timeout

Source/ThirdParty/rpclib/2.2.1/include/rpc/rpc_error.h, строка 48 · prototype

```
rpc::timeout::timeout(std::string const & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2099021"></a>

## rpc::server::server

Source/ThirdParty/rpclib/2.2.1/include/rpc/server.h, строка 34 · prototype

```
rpc::server::server(uint16_t port)
```

Комментарий исходника

```
! \brief Constructs a server that listens on the localhost on the
! specified port.
!
! \param port The port number to listen on.
```

<a id="sym-2099022"></a>

## rpc::server::server

Source/ThirdParty/rpclib/2.2.1/include/rpc/server.h, строка 40 · prototype

```
rpc::server::server(server && other)
```

Комментарий исходника

```
! \brief Move constructor. This is implemented by calling the
! move assignment operator.
!
! \param other The other instance to move from.
```

<a id="sym-2099023"></a>

## rpc::server::server

Source/ThirdParty/rpclib/2.2.1/include/rpc/server.h, строка 48 · prototype

```
rpc::server::server(std::string const & address,uint16_t port)
```

Комментарий исходника

```
! \brief Constructs a server that listens on the specified address on
! the specified port.
!
! \param address The address to bind to. This only works if oee of your
! network adapaters control the given address.
! \param port The port number to listen on.
```

<a id="sym-2099024"></a>

## rpc::server::~server

Source/ThirdParty/rpclib/2.2.1/include/rpc/server.h, строка 53 · prototype

```
rpc::server::~server()
```

Комментарий исходника

```
! \brief Destructor.
!
! When the server is destroyed, all ongoin sessions are closed gracefully.
```

<a id="sym-2099025"></a>

## rpc::server::operator =

Source/ThirdParty/rpclib/2.2.1/include/rpc/server.h, строка 59 · prototype

```
server & rpc::server::operator =(server && other)
```

Комментарий исходника

```
! \brief Move assignment operator.
!
! \param other The other instance to move from.
! \return The result of the assignment.
```

<a id="sym-2099026"></a>

## rpc::server::run

Source/ThirdParty/rpclib/2.2.1/include/rpc/server.h, строка 69 · prototype

```
void rpc::server::run()
```

Комментарий исходника

```
! \brief Starts the server loop. This is a blocking call.
!
! First and foremost, running the event loop causes the server to start
! listening on the specified port. Also, as connections are established
! and calls are made by clients, the server executes the calls as part
! of this call. This means that the handlers are executed on the thread
! that calls `run`. Reads and writes are initiated by this function
! internally as well.
```

<a id="sym-2099027"></a>

## rpc::server::async_run

Source/ThirdParty/rpclib/2.2.1/include/rpc/server.h, строка 80 · prototype

```
void rpc::server::async_run(std::size_t worker_threads=1)
```

Комментарий исходника

```
! \brief Starts the server loop on one or more threads. This is a
! non-blocking call.
!
! This function behaves similarly to `run`, except the event loop is
! optionally started on different threads. Effectively this sets up a
! worker thread pool for the server. Handlers will be executed on one
! of the threads.
!
! \param worker_threads The number of worker threads to start.
```

<a id="sym-2099028"></a>

## rpc::server::bind

Source/ThirdParty/rpclib/2.2.1/include/rpc/server.h, строка 92 · function

```
void rpc::server::bind(std::string const & name,F func)
```

Передаёт управление disp_->bind с аргументами name, func. Сам вызов записан как отдельная инструкция.

AST · строки 92–94

```
93 Вызывает disp_->bind(name, func)
```

<a id="sym-2099029"></a>

## rpc::server::suppress_exceptions

Source/ThirdParty/rpclib/2.2.1/include/rpc/server.h, строка 101 · prototype

```
void rpc::server::suppress_exceptions(bool suppress)
```

Комментарий исходника

```
! \brief Sets the exception behavior in handlers. By default,
! handlers throwing will crash the server. If suppressing is on,
! the server will try to gather textual data and return it to
! the client as an error response.
! \note Setting this flag only affects subsequent connections.
```

<a id="sym-2099030"></a>

## rpc::server::stop

Source/ThirdParty/rpclib/2.2.1/include/rpc/server.h, строка 105 · prototype

```
void rpc::server::stop()
```

Комментарий исходника

```
! \brief Stops the server.
! \note This should not be called from worker threads.
```

<a id="sym-2099031"></a>

## rpc::server::close_sessions

Source/ThirdParty/rpclib/2.2.1/include/rpc/server.h, строка 108 · prototype

```
void rpc::server::close_sessions()
```

Комментарий исходника

```
! \brief Closes all sessions gracefully.
```

<a id="sym-2099032"></a>

## rpc::server::close_session

Source/ThirdParty/rpclib/2.2.1/include/rpc/server.h, строка 114 · prototype

```
void rpc::server::close_session(std::shared_ptr<detail::server_session> const & s)
```

Комментарий исходника

```
! \brief Closes a specific session.
```

<a id="sym-2099033"></a>

## rpc::server::RPCLIB_DECLARE_PIMPL

Source/ThirdParty/rpclib/2.2.1/include/rpc/server.h, строка 117 · prototype

```
rpc::server::RPCLIB_DECLARE_PIMPL()
```

[Одноимённые определения макроса](macros.md#macro-1746)

<a id="sym-2099034"></a>

## rpc::this_handler_t::respond_error

Source/ThirdParty/rpclib/2.2.1/include/rpc/this_handler.h, строка 35 · prototype

```
void rpc::this_handler_t::respond_error(T && err_obj)
```

[Разбор связанной реализации](symbols-2100.md#sym-2099040)

Комментарий исходника

```
! \brief Sets an arbitrary object to be sent back as an error
! response to the client.
! \param err_obj The error object. This can be anything that
! is possible to encode with messagepack (even custom structures).
! \tparam T The type of the error object.
```

<a id="sym-2099035"></a>

## rpc::this_handler_t::respond

Source/ThirdParty/rpclib/2.2.1/include/rpc/this_handler.h, строка 46 · prototype

```
void rpc::this_handler_t::respond(T && resp_obj)
```

[Разбор связанной реализации](symbols-2100.md#sym-2099041)

Комментарий исходника

```
! \brief Sets an arbitrary object to be sent back as the response
! to the call.
! \param resp_obj The response object. This can be anything that
! is possible to encode with messagepack (even custom structures).
! \tparam T The type of the response object.
! \note The normal return value of the function (if any) will be
! ignored if a special response is set.
! \note You can use clear_special_response() to clear the special
! response and use the normal return value.
```

<a id="sym-2099036"></a>

## rpc::this_handler_t::disable_response

Source/ThirdParty/rpclib/2.2.1/include/rpc/this_handler.h, строка 52 · prototype

```
void rpc::this_handler_t::disable_response()
```

Комментарий исходника

```
! \brief Instructs the server to not send a response to the client
! (ignoring any errors and return values).
! \note It is unusual to not send a response to requests, and doing so
! might cause problems in the client (depending on its implementation).
```

<a id="sym-2099037"></a>

## rpc::this_handler_t::enable_response

Source/ThirdParty/rpclib/2.2.1/include/rpc/this_handler.h, строка 57 · prototype

```
void rpc::this_handler_t::enable_response()
```

Комментарий исходника

```
! \brief Enables sending a response to the call. Sending the response
! is by default enabled. Enabling the response multiple times have
! no effect.
```

<a id="sym-2099038"></a>

## rpc::this_handler_t::clear

Source/ThirdParty/rpclib/2.2.1/include/rpc/this_handler.h, строка 60 · prototype

```
void rpc::this_handler_t::clear()
```

Комментарий исходника

```
! \brief Sets all state of the object to default.
```

<a id="sym-2099039"></a>

## rpc::this_handler

Source/ThirdParty/rpclib/2.2.1/include/rpc/this_handler.h, строка 78 · prototype

```
this_handler_t & rpc::this_handler()
```

Комментарий исходника

```
! \brief A thread-local object that can be used to control
! the behavior of the server w.r.t. the handler. Accessing this object
! from handlers that execute the same function concurrently is safe.
! \note Accessing this object outside of handlers while a server is
! running is potentially unsafe.
```

<a id="sym-2099040"></a>

## rpc::this_handler_t::respond_error

Source/ThirdParty/rpclib/2.2.1/include/rpc/this_handler.inl, строка 4 · function

```
void rpc::this_handler_t::respond_error(T && err_obj)
```

AST · строки 4–7

```
5 Записывает в error_ значение detail::pack(std::forward<T>(err_obj))
6 Выбрасывает исключение — throw detail::handler_error();
```

<a id="sym-2099041"></a>

## rpc::this_handler_t::respond

Source/ThirdParty/rpclib/2.2.1/include/rpc/this_handler.inl, строка 9 · function

```
void rpc::this_handler_t::respond(T && resp_obj)
```

AST · строки 9–12

```
10 Записывает в resp_ значение detail::pack(std::forward<T>(resp_obj))
```

<a id="sym-2099042"></a>

## rpc::this_server_t::stop

Source/ThirdParty/rpclib/2.2.1/include/rpc/this_server.h, строка 17 · prototype

```
void rpc::this_server_t::stop()
```

Комментарий исходника

```
! \brief Gracefully stops the server.
```

<a id="sym-2099043"></a>

## rpc::this_server_t::cancel_stop

Source/ThirdParty/rpclib/2.2.1/include/rpc/this_server.h, строка 20 · prototype

```
void rpc::this_server_t::cancel_stop()
```

Комментарий исходника

```
! \brief Cancels a requested stop operation.
```

<a id="sym-2099044"></a>

## rpc::this_server

Source/ThirdParty/rpclib/2.2.1/include/rpc/this_server.h, строка 33 · prototype

```
this_server_t & rpc::this_server()
```

Комментарий исходника

```
! \brief A thread-local object that can be used to control
! the behavior of the server w.r.t. the handler. Accessing this object
! from handlers that execute the same function concurrently is safe.
! \note Accessing this object outside of handlers while a server is
! running is potentially unsafe.
```

<a id="sym-2099045"></a>

## rpc::this_session_t::post_exit

Source/ThirdParty/rpclib/2.2.1/include/rpc/this_session.h, строка 26 · prototype

```
void rpc::this_session_t::post_exit()
```

Комментарий исходника

```
! \brief Gracefully exits the session (i.e. ongoing writes and reads are
! completed; queued writes and reads are not).
! \note Use this function if you need to close the connection from a
! handler.
```

<a id="sym-2099046"></a>

## rpc::this_session_t::id

Source/ThirdParty/rpclib/2.2.1/include/rpc/this_session.h, строка 33 · prototype

```
session_id_t rpc::this_session_t::id() const
```

Комментарий исходника

```
! \brief Returns an ID that uniquely identifies a session.
! \note This is not an ID for the client. If the client disconnects
! and reconnects, this ID may change. That being said, you can
! use this ID to store client-specific information *for the duration
! of the session.
```

<a id="sym-2099047"></a>

## rpc::this_session_t::clear

Source/ThirdParty/rpclib/2.2.1/include/rpc/this_session.h, строка 38 · prototype

```
void rpc::this_session_t::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-2099048"></a>

## rpc::this_session_t::set_id

Source/ThirdParty/rpclib/2.2.1/include/rpc/this_session.h, строка 39 · prototype

```
void rpc::this_session_t::set_id(session_id_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2099049"></a>

## rpc::this_session

Source/ThirdParty/rpclib/2.2.1/include/rpc/this_session.h, строка 49 · prototype

```
this_session_t & rpc::this_session()
```

Комментарий исходника

```
! \brief A thread-local object that can be used to control the currently
! active server session.
! \note Accessing this object outside of handlers while a server is
! running is potentially unsafe.
```

<a id="sym-2099050"></a>

## simde_vaba_s8

Source/ThirdParty/simde/include/simde/arm/neon/aba.h, строка 39 · function

```
simde_vaba_s8(simde_int8x8_t a,simde_int8x8_t b,simde_int8x8_t c)
```

AST · строки 39–45

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
41   Возвращает vaba_s8(a, b, c)
42   Ветка препроцессора — #else
43     Возвращает simde_vadd_s8(simde_vabd_s8(b, c), a)
```

<a id="sym-2099051"></a>

## simde_vaba_s16

Source/ThirdParty/simde/include/simde/arm/neon/aba.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vaba_s16(simde_int16x4_t a,simde_int16x4_t b,simde_int16x4_t c)
```

AST · строки 53–59

```
54 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
55   Возвращает vaba_s16(a, b, c)
56   Ветка препроцессора — #else
57     Возвращает simde_vadd_s16(simde_vabd_s16(b, c), a)
```

<a id="sym-2099052"></a>

## simde_vaba_s32

Source/ThirdParty/simde/include/simde/arm/neon/aba.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vaba_s32(simde_int32x2_t a,simde_int32x2_t b,simde_int32x2_t c)
```

AST · строки 67–73

```
68 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
69   Возвращает vaba_s32(a, b, c)
70   Ветка препроцессора — #else
71     Возвращает simde_vadd_s32(simde_vabd_s32(b, c), a)
```

<a id="sym-2099053"></a>

## simde_vaba_u8

Source/ThirdParty/simde/include/simde/arm/neon/aba.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vaba_u8(simde_uint8x8_t a,simde_uint8x8_t b,simde_uint8x8_t c)
```

AST · строки 81–87

```
82 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
83   Возвращает vaba_u8(a, b, c)
84   Ветка препроцессора — #else
85     Возвращает simde_vadd_u8(simde_vabd_u8(b, c), a)
```

<a id="sym-2099054"></a>

## simde_vaba_u16

Source/ThirdParty/simde/include/simde/arm/neon/aba.h, строка 95 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vaba_u16(simde_uint16x4_t a,simde_uint16x4_t b,simde_uint16x4_t c)
```

AST · строки 95–101

```
96 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
97   Возвращает vaba_u16(a, b, c)
98   Ветка препроцессора — #else
99     Возвращает simde_vadd_u16(simde_vabd_u16(b, c), a)
```

<a id="sym-2099055"></a>

## simde_vaba_u32

Source/ThirdParty/simde/include/simde/arm/neon/aba.h, строка 109 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vaba_u32(simde_uint32x2_t a,simde_uint32x2_t b,simde_uint32x2_t c)
```

AST · строки 109–115

```
110 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
111   Возвращает vaba_u32(a, b, c)
112   Ветка препроцессора — #else
113     Возвращает simde_vadd_u32(simde_vabd_u32(b, c), a)
```

<a id="sym-2099056"></a>

## simde_vabaq_s8

Source/ThirdParty/simde/include/simde/arm/neon/aba.h, строка 123 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vabaq_s8(simde_int8x16_t a,simde_int8x16_t b,simde_int8x16_t c)
```

AST · строки 123–129

```
124 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
125   Возвращает vabaq_s8(a, b, c)
126   Ветка препроцессора — #else
127     Возвращает simde_vaddq_s8(simde_vabdq_s8(b, c), a)
```

<a id="sym-2099057"></a>

## simde_vabaq_s16

Source/ThirdParty/simde/include/simde/arm/neon/aba.h, строка 137 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vabaq_s16(simde_int16x8_t a,simde_int16x8_t b,simde_int16x8_t c)
```

AST · строки 137–143

```
138 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
139   Возвращает vabaq_s16(a, b, c)
140   Ветка препроцессора — #else
141     Возвращает simde_vaddq_s16(simde_vabdq_s16(b, c), a)
```

<a id="sym-2099058"></a>

## simde_vabaq_s32

Source/ThirdParty/simde/include/simde/arm/neon/aba.h, строка 151 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vabaq_s32(simde_int32x4_t a,simde_int32x4_t b,simde_int32x4_t c)
```

AST · строки 151–157

```
152 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
153   Возвращает vabaq_s32(a, b, c)
154   Ветка препроцессора — #else
155     Возвращает simde_vaddq_s32(simde_vabdq_s32(b, c), a)
```

<a id="sym-2099059"></a>

## simde_vabaq_u8

Source/ThirdParty/simde/include/simde/arm/neon/aba.h, строка 165 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vabaq_u8(simde_uint8x16_t a,simde_uint8x16_t b,simde_uint8x16_t c)
```

AST · строки 165–171

```
166 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
167   Возвращает vabaq_u8(a, b, c)
168   Ветка препроцессора — #else
169     Возвращает simde_vaddq_u8(simde_vabdq_u8(b, c), a)
```

<a id="sym-2099060"></a>

## simde_vabaq_u16

Source/ThirdParty/simde/include/simde/arm/neon/aba.h, строка 179 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vabaq_u16(simde_uint16x8_t a,simde_uint16x8_t b,simde_uint16x8_t c)
```

AST · строки 179–185

```
180 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
181   Возвращает vabaq_u16(a, b, c)
182   Ветка препроцессора — #else
183     Возвращает simde_vaddq_u16(simde_vabdq_u16(b, c), a)
```

<a id="sym-2099061"></a>

## simde_vabaq_u32

Source/ThirdParty/simde/include/simde/arm/neon/aba.h, строка 193 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vabaq_u32(simde_uint32x4_t a,simde_uint32x4_t b,simde_uint32x4_t c)
```

AST · строки 193–199

```
194 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
195   Возвращает vabaq_u32(a, b, c)
196   Ветка препроцессора — #else
197     Возвращает simde_vaddq_u32(simde_vabdq_u32(b, c), a)
```

<a id="sym-2099062"></a>

## simde_vabds_f32

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 42 · function

```
simde_vabds_f32(simde_float32_t a,simde_float32_t b)
```

AST · строки 42–49

```
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
44   Возвращает vabds_f32(a, b)
45   Ветка препроцессора — #else
46     Объявляет — simde_float32_t r = a - b;
47     Возвращает r < 0 ? -r : r
```

<a id="sym-2099063"></a>

## simde_vabdd_f64

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 57 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64_t simde_vabdd_f64(simde_float64_t a,simde_float64_t b)
```

AST · строки 57–64

```
58 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
59   Возвращает vabdd_f64(a, b)
60   Ветка препроцессора — #else
61     Объявляет — simde_float64_t r = a - b;
62     Возвращает r < 0 ? -r : r
```

<a id="sym-2099064"></a>

## simde_vabd_f32

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vabd_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST · строки 72–78

```
73 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
74   Возвращает vabd_f32(a, b)
75   Ветка препроцессора — #else
76     Возвращает simde_vabs_f32(simde_vsub_f32(a, b))
```

<a id="sym-2099065"></a>

## simde_vabd_f64

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vabd_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST · строки 86–92

```
87 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
88   Возвращает vabd_f64(a, b)
89   Ветка препроцессора — #else
90     Возвращает simde_vabs_f64(simde_vsub_f64(a, b))
```

<a id="sym-2099066"></a>

## simde_vabd_s8

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 100 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vabd_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST · строки 100–123

```
101 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
102   Возвращает vabd_s8(a, b)
103   Ветка препроцессора — #elif defined(SIMDE_X86_MMX_NATIVE)
104     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
109     Объявляет — const __m64 m = _mm_cmpgt_pi8(b_.m64, a_.m64);
110     Записывает в r_.m64 значение _mm_xor_si64( _mm_add_pi8( _mm_sub_pi8(a_.m64, b_.m64), m ), m )
119     Возвращает simde_int8x8_from_private(r_)
120     Ветка препроцессора — #else
121       Возвращает simde_vmovn_s16(simde_vabsq_s16(simde_vsubl_s8(a, b)))
```

<a id="sym-2099067"></a>

## simde_vabd_s16

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 131 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vabd_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST · строки 131–146

```
132 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
133   Возвращает vabd_s16(a, b)
134   Ветка препроцессора — #elif defined(SIMDE_X86_MMX_NATIVE) && defined(SIMDE_X86_SSE_NATIVE)
135     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
140     Записывает в r_.m64 значение _mm_sub_pi16(_mm_max_pi16(a_.m64, b_.m64), _mm_min_pi16(a_.m64, b_.m64))
142     Возвращает simde_int16x4_from_private(r_)
143     Ветка препроцессора — #else
144       Возвращает simde_vmovn_s32(simde_vabsq_s32(simde_vsubl_s16(a, b)))
```

<a id="sym-2099068"></a>

## simde_vabd_s32

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 154 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vabd_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST · строки 154–160

```
155 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
156   Возвращает vabd_s32(a, b)
157   Ветка препроцессора — #else
158     Возвращает simde_vmovn_s64(simde_vabsq_s64(simde_vsubl_s32(a, b)))
```

<a id="sym-2099069"></a>

## simde_vabd_u8

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 168 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vabd_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST · строки 168–179

```
169 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
170   Возвращает vabd_u8(a, b)
171   Ветка препроцессора — #else
172     Возвращает simde_vmovn_u16( simde_vreinterpretq_u16_s16( simde_vabsq_s16( simde_vsubq_s16( simde_vreinterpretq_s16_u16(simde_vmovl_u8(a)), simde_vreinterpretq_s16_u16(simde_vmovl_u8(b))))))
```

<a id="sym-2099070"></a>

## simde_vabd_u16

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 187 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vabd_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST · строки 187–198

```
188 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
189   Возвращает vabd_u16(a, b)
190   Ветка препроцессора — #else
191     Возвращает simde_vmovn_u32( simde_vreinterpretq_u32_s32( simde_vabsq_s32( simde_vsubq_s32( simde_vreinterpretq_s32_u32(simde_vmovl_u16(a)), simde_vreinterpretq_s32_u32(simde_vmovl_u16(b))))))
```

<a id="sym-2099071"></a>

## simde_vabd_u32

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 206 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vabd_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST · строки 206–217

```
207 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
208   Возвращает vabd_u32(a, b)
209   Ветка препроцессора — #else
210     Возвращает simde_vmovn_u64( simde_vreinterpretq_u64_s64( simde_vabsq_s64( simde_vsubq_s64( simde_vreinterpretq_s64_u64(simde_vmovl_u32(a)), simde_vreinterpretq_s64_u64(simde_vmovl_u32(b))))))
```

<a id="sym-2099072"></a>

## simde_vabdq_f32

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 225 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vabdq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST · строки 225–231

```
226 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
227   Возвращает vabdq_f32(a, b)
228   Ветка препроцессора — #else
229     Возвращает simde_vabsq_f32(simde_vsubq_f32(a, b))
```

<a id="sym-2099073"></a>

## simde_vabdq_f64

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 239 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vabdq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST · строки 239–245

```
240 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
241   Возвращает vabdq_f64(a, b)
242   Ветка препроцессора — #else
243     Возвращает simde_vabsq_f64(simde_vsubq_f64(a, b))
```

<a id="sym-2099074"></a>

## simde_vabdq_s8

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 253 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vabdq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 253–290

```
254 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
255   Возвращает vabdq_s8(a, b)
256   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
257     Возвращает vec_sub(vec_max(a, b), vec_min(a, b))
258     Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
259       Возвращает vec_max(a, b) - vec_min(a, b)
260       Ветка препроцессора — #else
261         Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
266         Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
267           Записывает в r_.m128i значение _mm_sub_epi8(_mm_max_epi8(a_.m128i, b_.m128i), _mm_min_epi8(a_.m128i, b_.m128i))
268           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
269             Объявляет — const __m128i m = _mm_cmpgt_epi8(b_.m128i, a_.m128i);
270             Записывает в r_.m128i значение _mm_xor_si128( _mm_add_epi8( _mm_sub_epi8(a_.m128i, b_.m128i), m ), m )
278             Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
279               Записывает в r_.v128 значение wasm_i8x16_sub(wasm_i8x16_max(a_.v128, b_.v128), wasm_i8x16_min(a_.v128, b_.v128))
280               Ветка препроцессора — #else
281                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
282                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
282                 Фрагмент с неоднозначным синтаксисом — i++)
283                 Объявляет — int16_t tmp = HEDLEY_STATIC_CAST(int16_t, a_.values[i]) - HEDLEY_STATIC_CAST(int16_t, b_.values[i]);
284                 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int8_t, tmp < 0 ? -tmp : tmp)
288         Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2099075"></a>

## simde_vabdq_s16

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 298 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vabdq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 298–328

```
299 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
300   Возвращает vabdq_s16(a, b)
301   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
302     Возвращает vec_sub(vec_max(a, b), vec_min(a, b))
303     Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
304       Возвращает vec_max(a, b) - vec_min(a, b)
305       Ветка препроцессора — #else
306         Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
311         Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
313           Записывает в r_.m128i значение _mm_sub_epi16(_mm_max_epi16(a_.m128i, b_.m128i), _mm_min_epi16(a_.m128i, b_.m128i))
314           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
315             Записывает в r_.v128 значение wasm_i16x8_sub(wasm_i16x8_max(a_.v128, b_.v128), wasm_i16x8_min(a_.v128, b_.v128))
316             Ветка препроцессора — #else
317               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
318               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
318               Фрагмент с неоднозначным синтаксисом — i++)
319               Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? (b_.values[i] - a_.values[i]) : (a_.values[i] - b_.values[i])
326         Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2099076"></a>

## simde_vabdq_s32

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 336 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vabdq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 336–373

```
337 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
338   Возвращает vabdq_s32(a, b)
339   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
340     Возвращает vec_sub(vec_max(a, b), vec_min(a, b))
341     Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
342       Возвращает vec_max(a, b) - vec_min(a, b)
343       Ветка препроцессора — #else
344         Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
349         Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
350           Записывает в r_.m128i значение _mm_sub_epi32(_mm_max_epi32(a_.m128i, b_.m128i), _mm_min_epi32(a_.m128i, b_.m128i))
351           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
352             Записывает в r_.v128 значение wasm_i32x4_sub(wasm_i32x4_max(a_.v128, b_.v128), wasm_i32x4_min(a_.v128, b_.v128))
353             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
354               Объявляет — const __m128i m = _mm_cmpgt_epi32(b_.m128i, a_.m128i);
355               Записывает в r_.m128i значение _mm_xor_si128( _mm_add_epi32( _mm_sub_epi32(a_.m128i, b_.m128i), m ), m )
363               Ветка препроцессора — #else
364                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
365                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
365                 Фрагмент с неоднозначным синтаксисом — i++)
366                 Объявляет — int64_t tmp = HEDLEY_STATIC_CAST(int64_t, a_.values[i]) - HEDLEY_STATIC_CAST(int64_t, b_.values[i]);
367                 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int32_t, tmp < 0 ? -tmp : tmp)
371         Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099077"></a>

## simde_vabdq_u8

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 381 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vabdq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 381–410

```
382 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
383   Возвращает vabdq_u8(a, b)
384   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P9_NATIVE)
385     Возвращает vec_absd(a, b)
386     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
387       Возвращает vec_sub(vec_max(a, b), vec_min(a, b))
388       Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
389         Возвращает vec_max(a, b) - vec_min(a, b)
390         Ветка препроцессора — #else
391           Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
396           Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
397             Записывает в r_.m128i значение _mm_sub_epi8(_mm_max_epu8(a_.m128i, b_.m128i), _mm_min_epu8(a_.m128i, b_.m128i))
398             Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
399               Записывает в r_.v128 значение wasm_i8x16_sub(wasm_u8x16_max(a_.v128, b_.v128), wasm_u8x16_min(a_.v128, b_.v128))
400               Ветка препроцессора — #else
401                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
402                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
402                 Фрагмент с неоднозначным синтаксисом — i++)
403                 Объявляет — int16_t tmp = HEDLEY_STATIC_CAST(int16_t, a_.values[i]) - HEDLEY_STATIC_CAST(int16_t, b_.values[i]);
404                 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint8_t, tmp < 0 ? -tmp : tmp)
408           Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099078"></a>

## simde_vabdq_u16

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 418 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vabdq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 418–447

```
419 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
420   Возвращает vabdq_u16(a, b)
421   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P9_NATIVE)
422     Возвращает vec_absd(a, b)
423     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
424       Возвращает vec_sub(vec_max(a, b), vec_min(a, b))
425       Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
426         Возвращает vec_max(a, b) - vec_min(a, b)
427         Ветка препроцессора — #else
428           Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
433           Ветка препроцессора — #if defined(SIMDE_X86_SSE4_2_NATIVE)
434             Записывает в r_.m128i значение _mm_sub_epi16(_mm_max_epu16(a_.m128i, b_.m128i), _mm_min_epu16(a_.m128i, b_.m128i))
435             Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
436               Записывает в r_.v128 значение wasm_i16x8_sub(wasm_u16x8_max(a_.v128, b_.v128), wasm_u16x8_min(a_.v128, b_.v128))
437               Ветка препроцессора — #else
438                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
439                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
439                 Фрагмент с неоднозначным синтаксисом — i++)
440                 Объявляет — int32_t tmp = HEDLEY_STATIC_CAST(int32_t, a_.values[i]) - HEDLEY_STATIC_CAST(int32_t, b_.values[i]);
441                 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint16_t, tmp < 0 ? -tmp : tmp)
445           Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099079"></a>

## simde_vabdq_u32

Source/ThirdParty/simde/include/simde/arm/neon/abd.h, строка 455 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vabdq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 455–484

```
456 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
457   Возвращает vabdq_u32(a, b)
458   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P9_NATIVE)
459     Возвращает vec_absd(a, b)
460     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
461       Возвращает vec_sub(vec_max(a, b), vec_min(a, b))
462       Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
463         Возвращает vec_max(a, b) - vec_min(a, b)
464         Ветка препроцессора — #else
465           Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
470           Ветка препроцессора — #if defined(SIMDE_X86_SSE4_2_NATIVE)
471             Записывает в r_.m128i значение _mm_sub_epi32(_mm_max_epu32(a_.m128i, b_.m128i), _mm_min_epu32(a_.m128i, b_.m128i))
472             Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
473               Записывает в r_.v128 значение wasm_i32x4_sub(wasm_u32x4_max(a_.v128, b_.v128), wasm_u32x4_min(a_.v128, b_.v128))
474               Ветка препроцессора — #else
475                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
476                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
476                 Фрагмент с неоднозначным синтаксисом — i++)
477                 Объявляет — int64_t tmp = HEDLEY_STATIC_CAST(int64_t, a_.values[i]) - HEDLEY_STATIC_CAST(int64_t, b_.values[i]);
478                 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(uint32_t, tmp < 0 ? -tmp : tmp)
482           Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099080"></a>

## simde_vabdl_s8

Source/ThirdParty/simde/include/simde/arm/neon/abdl.h, строка 41 · function

```
simde_vabdl_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Возвращает vabdl_s8(a, b)
44   Ветка препроцессора — #else
45     Возвращает simde_vabsq_s16(simde_vsubl_s8(a, b))
```

<a id="sym-2099081"></a>

## simde_vabdl_s16

Source/ThirdParty/simde/include/simde/arm/neon/abdl.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vabdl_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
57   Возвращает vabdl_s16(a, b)
58   Ветка препроцессора — #else
59     Возвращает simde_vabsq_s32(simde_vsubl_s16(a, b))
```

<a id="sym-2099082"></a>

## simde_vabdl_s32

Source/ThirdParty/simde/include/simde/arm/neon/abdl.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vabdl_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
71   Возвращает vabdl_s32(a, b)
72   Ветка препроцессора — #else
73     Возвращает simde_vabsq_s64(simde_vsubl_s32(a, b))
```

<a id="sym-2099083"></a>

## simde_vabdl_u8

Source/ThirdParty/simde/include/simde/arm/neon/abdl.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vabdl_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST · строки 83–96

```
84 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
85   Возвращает vabdl_u8(a, b)
86   Ветка препроцессора — #else
87     Возвращает simde_vreinterpretq_u16_s16( simde_vabsq_s16( simde_vsubq_s16( simde_vreinterpretq_s16_u16(simde_vmovl_u8(a)), simde_vreinterpretq_s16_u16(simde_vmovl_u8(b)) ) ) )
```

<a id="sym-2099084"></a>

## simde_vabdl_u16

Source/ThirdParty/simde/include/simde/arm/neon/abdl.h, строка 104 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vabdl_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST · строки 104–117

```
105 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
106   Возвращает vabdl_u16(a, b)
107   Ветка препроцессора — #else
108     Возвращает simde_vreinterpretq_u32_s32( simde_vabsq_s32( simde_vsubq_s32( simde_vreinterpretq_s32_u32(simde_vmovl_u16(a)), simde_vreinterpretq_s32_u32(simde_vmovl_u16(b)) ) ) )
```

<a id="sym-2099085"></a>

## simde_vabdl_u32

Source/ThirdParty/simde/include/simde/arm/neon/abdl.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vabdl_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST · строки 125–138

```
126 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
127   Возвращает vabdl_u32(a, b)
128   Ветка препроцессора — #else
129     Возвращает simde_vreinterpretq_u64_s64( simde_vabsq_s64( simde_vsubq_s64( simde_vreinterpretq_s64_u64(simde_vmovl_u32(a)), simde_vreinterpretq_s64_u64(simde_vmovl_u32(b)) ) ) )
```

<a id="sym-2099086"></a>

## simde_vabsd_s64

Source/ThirdParty/simde/include/simde/arm/neon/abs.h, строка 38 · function

```
simde_vabsd_s64(int64_t a)
```

AST · строки 38–44

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(9,1,0))
40   Возвращает vabsd_s64(a)
41   Ветка препроцессора — #else
42     Возвращает a < 0 ? -a : a
```

<a id="sym-2099087"></a>

## simde_vabs_f32

Source/ThirdParty/simde/include/simde/arm/neon/abs.h, строка 52 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vabs_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 52–67

```
53 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
54   Возвращает vabs_f32(a)
55   Ветка препроцессора — #else
56     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a);
60     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
61     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
61     Фрагмент с неоднозначным синтаксисом — i++)
62     Записывает в r_.values[i] значение a_.values[i] < 0 ? -a_.values[i] : a_.values[i]
65     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2099088"></a>

## simde_vabs_f64

Source/ThirdParty/simde/include/simde/arm/neon/abs.h, строка 75 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vabs_f64(simde_float64x1_t a)
```

AST с фрагментами · строки 75–90

```
76 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
77   Возвращает vabs_f64(a)
78   Ветка препроцессора — #else
79     Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a);
83     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
84     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
84     Фрагмент с неоднозначным синтаксисом — i++)
85     Записывает в r_.values[i] значение a_.values[i] < 0 ? -a_.values[i] : a_.values[i]
88     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2099089"></a>

## simde_vabs_s8

Source/ThirdParty/simde/include/simde/arm/neon/abs.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vabs_s8(simde_int8x8_t a)
```

AST с фрагментами · строки 98–120

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
100   Возвращает vabs_s8(a)
101   Ветка препроцессора — #else
102     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a);
106     Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
107       Записывает в r_.m64 значение _mm_abs_pi8(a_.m64)
108       Ветка препроцессора — #elif (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
109         Обновляет __typeof__(r_.values) операцией m = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < INT8_C(0))
110         Записывает в r_.values значение (-a_.values & m) | (a_.values & ~m)
111         Ветка препроцессора — #else
112           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
113           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
113           Фрагмент с неоднозначным синтаксисом — i++)
114           Записывает в r_.values[i] значение a_.values[i] < 0 ? -a_.values[i] : a_.values[i]
118     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2099090"></a>

## simde_vabs_s16

Source/ThirdParty/simde/include/simde/arm/neon/abs.h, строка 128 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vabs_s16(simde_int16x4_t a)
```

AST с фрагментами · строки 128–150

```
129 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
130   Возвращает vabs_s16(a)
131   Ветка препроцессора — #else
132     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a);
136     Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
137       Записывает в r_.m64 значение _mm_abs_pi16(a_.m64)
138       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100761)
139         Обновляет __typeof__(r_.values) операцией m = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < INT16_C(0))
140         Записывает в r_.values значение (-a_.values & m) | (a_.values & ~m)
141         Ветка препроцессора — #else
142           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
143           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
143           Фрагмент с неоднозначным синтаксисом — i++)
144           Записывает в r_.values[i] значение a_.values[i] < 0 ? -a_.values[i] : a_.values[i]
148     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2099091"></a>

## simde_vabs_s32

Source/ThirdParty/simde/include/simde/arm/neon/abs.h, строка 158 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vabs_s32(simde_int32x2_t a)
```

AST с фрагментами · строки 158–180

```
159 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
160   Возвращает vabs_s32(a)
161   Ветка препроцессора — #else
162     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a);
166     Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
167       Записывает в r_.m64 значение _mm_abs_pi32(a_.m64)
168       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100761)
169         Обновляет __typeof__(r_.values) операцией m = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < INT32_C(0))
170         Записывает в r_.values значение (-a_.values & m) | (a_.values & ~m)
171         Ветка препроцессора — #else
172           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
173           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
173           Фрагмент с неоднозначным синтаксисом — i++)
174           Записывает в r_.values[i] значение a_.values[i] < 0 ? -a_.values[i] : a_.values[i]
178     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2099092"></a>

## simde_vabs_s64

Source/ThirdParty/simde/include/simde/arm/neon/abs.h, строка 188 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vabs_s64(simde_int64x1_t a)
```

AST с фрагментами · строки 188–208

```
189 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
190   Возвращает vabs_s64(a)
191   Ветка препроцессора — #else
192     Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a);
196     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
197       Обновляет __typeof__(r_.values) операцией m = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < INT64_C(0))
198       Записывает в r_.values значение (-a_.values & m) | (a_.values & ~m)
199       Ветка препроцессора — #else
200         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
201         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
201         Фрагмент с неоднозначным синтаксисом — i++)
202         Записывает в r_.values[i] значение a_.values[i] < 0 ? -a_.values[i] : a_.values[i]
206     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2099093"></a>

## simde_vabsq_f32

Source/ThirdParty/simde/include/simde/arm/neon/abs.h, строка 216 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vabsq_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 216–242

```
217 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
218   Возвращает vabsq_f32(a)
219   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
220     Возвращает vec_abs(a)
221     Ветка препроцессора — #else
222       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a);
226       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
227         Записывает в r_.v128 значение wasm_f32x4_abs(a_.v128)
228         Ветка препроцессора — #elif defined(SIMDE_X86_SSE_NATIVE)
229           Объявляет — simde_float32 mask_;
230           Объявляет — uint32_t u32_ = UINT32_C(0x7FFFFFFF);
231           Вызывает simde_memcpy(&mask_, &u32_, sizeof(u32_))
232           Записывает в r_.m128 значение _mm_and_ps(_mm_set1_ps(mask_), a_.m128)
233           Ветка препроцессора — #else
234             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
235             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
235             Фрагмент с неоднозначным синтаксисом — i++)
236             Записывает в r_.values[i] значение simde_math_fabsf(a_.values[i])
240       Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2099094"></a>

## simde_vabsq_f64

Source/ThirdParty/simde/include/simde/arm/neon/abs.h, строка 250 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vabsq_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 250–274

```
251 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
252   Возвращает vabsq_f64(a)
253   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
254     Возвращает vec_abs(a)
255     Ветка препроцессора — #else
256       Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a);
260       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
261         Объявляет — simde_float64 mask_;
262         Объявляет — uint64_t u64_ = UINT64_C(0x7FFFFFFFFFFFFFFF);
263         Вызывает simde_memcpy(&mask_, &u64_, sizeof(u64_))
264         Записывает в r_.m128d значение _mm_and_pd(_mm_set1_pd(mask_), a_.m128d)
265         Ветка препроцессора — #else
266           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
267           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
267           Фрагмент с неоднозначным синтаксисом — i++)
268           Записывает в r_.values[i] значение simde_math_fabs(a_.values[i])
272       Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2099095"></a>

## simde_vabsq_s8

Source/ThirdParty/simde/include/simde/arm/neon/abs.h, строка 282 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vabsq_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 282–310

```
283 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
284   Возвращает vabsq_s8(a)
285   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
286     Возвращает vec_abs(a)
287     Ветка препроцессора — #else
288       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a);
292       Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE)
293         Записывает в r_.m128i значение _mm_abs_epi8(a_.m128i)
294         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
295           Записывает в r_.m128i значение _mm_min_epu8(a_.m128i, _mm_sub_epi8(_mm_setzero_si128(), a_.m128i))
296           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
297             Записывает в r_.v128 значение wasm_i8x16_abs(a_.v128)
298             Ветка препроцессора — #elif (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
299               Обновляет __typeof__(r_.values) операцией m = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < INT8_C(0))
300               Записывает в r_.values значение (-a_.values & m) | (a_.values & ~m)
301               Ветка препроцессора — #else
302                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
303                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
303                 Фрагмент с неоднозначным синтаксисом — i++)
304                 Записывает в r_.values[i] значение a_.values[i] < 0 ? -a_.values[i] : a_.values[i]
308       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2099096"></a>

## simde_vabsq_s16

Source/ThirdParty/simde/include/simde/arm/neon/abs.h, строка 318 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vabsq_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 318–346

```
319 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
320   Возвращает vabsq_s16(a)
321   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
322     Возвращает vec_abs(a)
323     Ветка препроцессора — #else
324       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a);
328       Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE)
329         Записывает в r_.m128i значение _mm_abs_epi16(a_.m128i)
330         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
331           Записывает в r_.m128i значение _mm_max_epi16(a_.m128i, _mm_sub_epi16(_mm_setzero_si128(), a_.m128i))
332           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
333             Записывает в r_.v128 значение wasm_i16x8_abs(a_.v128)
334             Ветка препроцессора — #elif (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
335               Обновляет __typeof__(r_.values) операцией m = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < INT16_C(0))
336               Записывает в r_.values значение (-a_.values & m) | (a_.values & ~m)
337               Ветка препроцессора — #else
338                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
339                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
339                 Фрагмент с неоднозначным синтаксисом — i++)
340                 Записывает в r_.values[i] значение a_.values[i] < 0 ? -a_.values[i] : a_.values[i]
344       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2099097"></a>

## simde_vabsq_s32

Source/ThirdParty/simde/include/simde/arm/neon/abs.h, строка 354 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vabsq_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 354–383

```
355 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
356   Возвращает vabsq_s32(a)
357   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
358     Возвращает vec_abs(a)
359     Ветка препроцессора — #else
360       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a);
364       Ветка препроцессора — #if defined(SIMDE_X86_SSSE3_NATIVE)
365         Записывает в r_.m128i значение _mm_abs_epi32(a_.m128i)
366         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
367           Объявляет — const __m128i m = _mm_cmpgt_epi32(_mm_setzero_si128(), a_.m128i);
368           Записывает в r_.m128i значение _mm_sub_epi32(_mm_xor_si128(a_.m128i, m), m)
369           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
370             Записывает в r_.v128 значение wasm_i32x4_abs(a_.v128)
371             Ветка препроцессора — #elif (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
372               Обновляет __typeof__(r_.values) операцией m = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < INT32_C(0))
373               Записывает в r_.values значение (-a_.values & m) | (a_.values & ~m)
374               Ветка препроцессора — #else
375                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
376                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
376                 Фрагмент с неоднозначным синтаксисом — i++)
377                 Записывает в r_.values[i] значение a_.values[i] < 0 ? -a_.values[i] : a_.values[i]
381       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099098"></a>

## simde_vabsq_s64

Source/ThirdParty/simde/include/simde/arm/neon/abs.h, строка 391 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vabsq_s64(simde_int64x2_t a)
```

AST с фрагментами · строки 391–422

```
392 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
393   Возвращает vabsq_s64(a)
394   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
395     Возвращает vbslq_s64(vreinterpretq_u64_s64(vshrq_n_s64(a, 63)), vsubq_s64(vdupq_n_s64(0), a), a)
396     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE) && !defined(HEDLEY_IBM_VERSION)
397       Возвращает vec_abs(a)
398       Ветка препроцессора — #else
399         Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a);
403         Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
404           Записывает в r_.m128i значение _mm_abs_epi64(a_.m128i)
405           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
406             Объявляет — const __m128i m = _mm_srai_epi32(_mm_shuffle_epi32(a_.m128i, 0xF5), 31);
407             Записывает в r_.m128i значение _mm_sub_epi64(_mm_xor_si128(a_.m128i, m), m)
408             Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
409               Записывает в r_.v128 значение wasm_i64x2_abs(a_.v128)
410               Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
411                 Обновляет __typeof__(r_.values) операцией m = с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < INT64_C(0))
412                 Записывает в r_.values значение (-a_.values & m) | (a_.values & ~m)
413                 Ветка препроцессора — #else
414                   Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
415                   Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
415                   Фрагмент с неоднозначным синтаксисом — i++)
416                   Записывает в r_.values[i] значение a_.values[i] < 0 ? -a_.values[i] : a_.values[i]
420         Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2099099"></a>

## simde_vaddh_f16

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 38 · function

```
simde_vaddh_f16(simde_float16 a,simde_float16 b)
```

AST · строки 38–46

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
40   Возвращает vaddh_f16(a, b)
41   Ветка препроцессора — #else
42     Объявляет — simde_float32 af = simde_float16_to_float32(a);
43     Объявляет — simde_float32 bf = simde_float16_to_float32(b);
44     Возвращает simde_float16_from_float32(af + bf)
```

<a id="sym-2099100"></a>

## simde_vaddd_s64

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 54 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vaddd_s64(int64_t a,int64_t b)
```

AST · строки 54–60

```
55 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
56   Возвращает vaddd_s64(a, b)
57   Ветка препроцессора — #else
58     Возвращает a + b
```

<a id="sym-2099101"></a>

## simde_vaddd_u64

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vaddd_u64(uint64_t a,uint64_t b)
```

AST · строки 68–74

```
69 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
70   Возвращает vaddd_u64(a, b)
71   Ветка препроцессора — #else
72     Возвращает a + b
```

<a id="sym-2099102"></a>

## simde_vadd_f16

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 82 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float16x4_t simde_vadd_f16(simde_float16x4_t a,simde_float16x4_t b)
```

AST с фрагментами · строки 82–98

```
83 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
84   Возвращает vadd_f16(a, b)
85   Ветка препроцессора — #else
86     Объявляет — simde_float16x4_private r_, a_ = simde_float16x4_to_private(a), b_ = simde_float16x4_to_private(b);
91     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
92     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
92     Фрагмент с неоднозначным синтаксисом — i++)
93     Записывает в r_.values[i] значение simde_vaddh_f16(a_.values[i], b_.values[i])
96     Возвращает simde_float16x4_from_private(r_)
```

<a id="sym-2099103"></a>

## simde_vadd_f32

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 106 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vadd_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 106–126

```
107 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
108   Возвращает vadd_f32(a, b)
109   Ветка препроцессора — #else
110     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
115     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
116       Записывает в r_.values значение a_.values + b_.values
117       Ветка препроцессора — #else
118         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
119         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
119         Фрагмент с неоднозначным синтаксисом — i++)
120         Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
124     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2099104"></a>

## simde_vadd_f64

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 134 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vadd_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST с фрагментами · строки 134–154

```
135 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
136   Возвращает vadd_f64(a, b)
137   Ветка препроцессора — #else
138     Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a), b_ = simde_float64x1_to_private(b);
143     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
144       Записывает в r_.values значение a_.values + b_.values
145       Ветка препроцессора — #else
146         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
147         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
147         Фрагмент с неоднозначным синтаксисом — i++)
148         Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
152     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2099105"></a>

## simde_vadd_s8

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 162 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vadd_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 162–184

```
163 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
164   Возвращает vadd_s8(a, b)
165   Ветка препроцессора — #else
166     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
171     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
172       Записывает в r_.values значение a_.values + b_.values
173       Ветка препроцессора — #elif defined(SIMDE_X86_MMX_NATIVE)
174         Записывает в r_.m64 значение _mm_add_pi8(a_.m64, b_.m64)
175         Ветка препроцессора — #else
176           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
177           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
177           Фрагмент с неоднозначным синтаксисом — i++)
178           Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
182     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2099106"></a>

## simde_vadd_s16

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 192 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vadd_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 192–214

```
193 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
194   Возвращает vadd_s16(a, b)
195   Ветка препроцессора — #else
196     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
201     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
202       Записывает в r_.values значение a_.values + b_.values
203       Ветка препроцессора — #elif defined(SIMDE_X86_MMX_NATIVE)
204         Записывает в r_.m64 значение _mm_add_pi16(a_.m64, b_.m64)
205         Ветка препроцессора — #else
206           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
207           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
207           Фрагмент с неоднозначным синтаксисом — i++)
208           Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
212     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2099107"></a>

## simde_vadd_s32

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 222 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vadd_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 222–244

```
223 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
224   Возвращает vadd_s32(a, b)
225   Ветка препроцессора — #else
226     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
231     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
232       Записывает в r_.values значение a_.values + b_.values
233       Ветка препроцессора — #elif defined(SIMDE_X86_MMX_NATIVE)
234         Записывает в r_.m64 значение _mm_add_pi32(a_.m64, b_.m64)
235         Ветка препроцессора — #else
236           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
237           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
237           Фрагмент с неоднозначным синтаксисом — i++)
238           Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
242     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2099108"></a>

## simde_vadd_s64

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 252 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vadd_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 252–272

```
253 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
254   Возвращает vadd_s64(a, b)
255   Ветка препроцессора — #else
256     Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
261     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
262       Записывает в r_.values значение a_.values + b_.values
263       Ветка препроцессора — #else
264         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
265         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
265         Фрагмент с неоднозначным синтаксисом — i++)
266         Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
270     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2099109"></a>

## simde_vadd_u8

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 280 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vadd_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 280–300

```
281 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
282   Возвращает vadd_u8(a, b)
283   Ветка препроцессора — #else
284     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
289     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
290       Записывает в r_.values значение a_.values + b_.values
291       Ветка препроцессора — #else
292         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
293         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
293         Фрагмент с неоднозначным синтаксисом — i++)
294         Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
298     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099110"></a>

## simde_vadd_u16

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 308 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vadd_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 308–328

```
309 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
310   Возвращает vadd_u16(a, b)
311   Ветка препроцессора — #else
312     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
317     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
318       Записывает в r_.values значение a_.values + b_.values
319       Ветка препроцессора — #else
320         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
321         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
321         Фрагмент с неоднозначным синтаксисом — i++)
322         Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
326     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099111"></a>

## simde_vadd_u32

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 336 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vadd_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 336–356

```
337 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
338   Возвращает vadd_u32(a, b)
339   Ветка препроцессора — #else
340     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
345     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
346       Записывает в r_.values значение a_.values + b_.values
347       Ветка препроцессора — #else
348         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
349         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
349         Фрагмент с неоднозначным синтаксисом — i++)
350         Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
354     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099112"></a>

## simde_vadd_u64

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 364 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vadd_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 364–384

```
365 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
366   Возвращает vadd_u64(a, b)
367   Ветка препроцессора — #else
368     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b);
373     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
374       Записывает в r_.values значение a_.values + b_.values
375       Ветка препроцессора — #else
376         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
377         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
377         Фрагмент с неоднозначным синтаксисом — i++)
378         Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
382     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099113"></a>

## simde_vaddq_f16

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 392 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float16x8_t simde_vaddq_f16(simde_float16x8_t a,simde_float16x8_t b)
```

AST с фрагментами · строки 392–407

```
393 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
394   Возвращает vaddq_f16(a, b)
395   Ветка препроцессора — #else
396     Объявляет — simde_float16x8_private r_, a_ = simde_float16x8_to_private(a), b_ = simde_float16x8_to_private(b);
400     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
401     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
401     Фрагмент с неоднозначным синтаксисом — i++)
402     Записывает в r_.values[i] значение simde_vaddh_f16(a_.values[i], b_.values[i])
405     Возвращает simde_float16x8_from_private(r_)
```

<a id="sym-2099114"></a>

## simde_vaddq_f32

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 415 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vaddq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 415–445

```
416 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
417   Возвращает vaddq_f32(a, b)
418   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
419     Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(float)
419     Операция — a_ , b_, r_
420     Записывает в a_ значение a
421     Записывает в b_ значение b
422     Записывает в r_ значение vec_add(a_, b_)
423     Возвращает r_
424     Ветка препроцессора — #else
425       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
430       Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
431         Записывает в r_.m128 значение _mm_add_ps(a_.m128, b_.m128)
432         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
433           Записывает в r_.v128 значение wasm_f32x4_add(a_.v128, b_.v128)
434           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
435             Записывает в r_.values значение a_.values + b_.values
436             Ветка препроцессора — #else
437               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
438               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
438               Фрагмент с неоднозначным синтаксисом — i++)
439               Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
443       Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2099115"></a>

## simde_vaddq_f64

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 453 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vaddq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 453–479

```
454 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
455   Возвращает vaddq_f64(a, b)
456   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
457     Возвращает vec_add(a, b)
458     Ветка препроцессора — #else
459       Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
464       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
465         Записывает в r_.m128d значение _mm_add_pd(a_.m128d, b_.m128d)
466         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
467           Записывает в r_.v128 значение wasm_f64x2_add(a_.v128, b_.v128)
468           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
469             Записывает в r_.values значение a_.values + b_.values
470             Ветка препроцессора — #else
471               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
472               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
472               Фрагмент с неоднозначным синтаксисом — i++)
473               Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
477       Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2099116"></a>

## simde_vaddq_s8

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 487 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vaddq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 487–513

```
488 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
489   Возвращает vaddq_s8(a, b)
490   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
491     Возвращает vec_add(a, b)
492     Ветка препроцессора — #else
493       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
498       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
499         Записывает в r_.m128i значение _mm_add_epi8(a_.m128i, b_.m128i)
500         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
501           Записывает в r_.v128 значение wasm_i8x16_add(a_.v128, b_.v128)
502           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
503             Записывает в r_.values значение a_.values + b_.values
504             Ветка препроцессора — #else
505               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
506               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
506               Фрагмент с неоднозначным синтаксисом — i++)
507               Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
511       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2099117"></a>

## simde_vaddq_s16

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 521 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vaddq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 521–547

```
522 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
523   Возвращает vaddq_s16(a, b)
524   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
525     Возвращает vec_add(a, b)
526     Ветка препроцессора — #else
527       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
532       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
533         Записывает в r_.m128i значение _mm_add_epi16(a_.m128i, b_.m128i)
534         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
535           Записывает в r_.v128 значение wasm_i16x8_add(a_.v128, b_.v128)
536           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
537             Записывает в r_.values значение a_.values + b_.values
538             Ветка препроцессора — #else
539               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
540               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
540               Фрагмент с неоднозначным синтаксисом — i++)
541               Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
545       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2099118"></a>

## simde_vaddq_s32

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 555 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vaddq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 555–581

```
556 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
557   Возвращает vaddq_s32(a, b)
558   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
559     Возвращает vec_add(a, b)
560     Ветка препроцессора — #else
561       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
566       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
567         Записывает в r_.m128i значение _mm_add_epi32(a_.m128i, b_.m128i)
568         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
569           Записывает в r_.v128 значение wasm_i32x4_add(a_.v128, b_.v128)
570           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
571             Записывает в r_.values значение a_.values + b_.values
572             Ветка препроцессора — #else
573               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
574               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
574               Фрагмент с неоднозначным синтаксисом — i++)
575               Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
579       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099119"></a>

## simde_vaddq_s64

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 589 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vaddq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 589–615

```
590 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
591   Возвращает vaddq_s64(a, b)
592   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
593     Возвращает vec_add(a, b)
594     Ветка препроцессора — #else
595       Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
600       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
601         Записывает в r_.m128i значение _mm_add_epi64(a_.m128i, b_.m128i)
602         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
603           Записывает в r_.v128 значение wasm_i64x2_add(a_.v128, b_.v128)
604           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
605             Записывает в r_.values значение a_.values + b_.values
606             Ветка препроцессора — #else
607               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
608               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
608               Фрагмент с неоднозначным синтаксисом — i++)
609               Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
613       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2099120"></a>

## simde_vaddq_u8

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 623 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vaddq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 623–645

```
624 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
625   Возвращает vaddq_u8(a, b)
626   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
627     Возвращает vec_add(a, b)
628     Ветка препроцессора — #else
629       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
634       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
635         Записывает в r_.values значение a_.values + b_.values
636         Ветка препроцессора — #else
637           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
638           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
638           Фрагмент с неоднозначным синтаксисом — i++)
639           Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
643       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099121"></a>

## simde_vaddq_u16

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 653 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vaddq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 653–675

```
654 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
655   Возвращает vaddq_u16(a, b)
656   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
657     Возвращает vec_add(a, b)
658     Ветка препроцессора — #else
659       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
664       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
665         Записывает в r_.values значение a_.values + b_.values
666         Ветка препроцессора — #else
667           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
668           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
668           Фрагмент с неоднозначным синтаксисом — i++)
669           Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
673       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099122"></a>

## simde_vaddq_u32

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 683 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vaddq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 683–705

```
684 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
685   Возвращает vaddq_u32(a, b)
686   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
687     Возвращает vec_add(a, b)
688     Ветка препроцессора — #else
689       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
694       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
695         Записывает в r_.values значение a_.values + b_.values
696         Ветка препроцессора — #else
697           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
698           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
698           Фрагмент с неоднозначным синтаксисом — i++)
699           Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
703       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099123"></a>

## simde_vaddq_u64

Source/ThirdParty/simde/include/simde/arm/neon/add.h, строка 713 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vaddq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 713–735

```
714 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
715   Возвращает vaddq_u64(a, b)
716   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
717     Возвращает vec_add(a, b)
718     Ветка препроцессора — #else
719       Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
724       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
725         Записывает в r_.values значение a_.values + b_.values
726         Ветка препроцессора — #else
727           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
728           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
728           Фрагмент с неоднозначным синтаксисом — i++)
729           Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
733       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099124"></a>

## simde_vaddhn_s16

Source/ThirdParty/simde/include/simde/arm/neon/addhn.h, строка 42 · function

```
simde_vaddhn_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST · строки 42–62

```
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
44   Возвращает vaddhn_s16(a, b)
45   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
46     Объявляет — simde_int8x8_private r_;
47     Объявляет — simde_int8x16_private tmp_ = simde_int8x16_to_private( simde_vreinterpretq_s8_s16( simde_vaddq_s16(a, b) ) );
53     Ветка препроцессора — #if SIMDE_ENDIAN_ORDER == SIMDE_ENDIAN_LITTLE
54       Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 1, 3, 5, 7, 9, 11, 13, 15)
55       Ветка препроцессора — #else
56         Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 0, 2, 4, 6, 8, 10, 12, 14)
58     Возвращает simde_int8x8_from_private(r_)
59     Ветка препроцессора — #else
60       Возвращает simde_vmovn_s16(simde_vshrq_n_s16(simde_vaddq_s16(a, b), 8))
```

<a id="sym-2099125"></a>

## simde_vaddhn_s32

Source/ThirdParty/simde/include/simde/arm/neon/addhn.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vaddhn_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST · строки 70–90

```
71 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
72   Возвращает vaddhn_s32(a, b)
73   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
74     Объявляет — simde_int16x4_private r_;
75     Объявляет — simde_int16x8_private tmp_ = simde_int16x8_to_private( simde_vreinterpretq_s16_s32( simde_vaddq_s32(a, b) ) );
81     Ветка препроцессора — #if SIMDE_ENDIAN_ORDER == SIMDE_ENDIAN_LITTLE
82       Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 1, 3, 5, 7)
83       Ветка препроцессора — #else
84         Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 0, 2, 4, 6)
86     Возвращает simde_int16x4_from_private(r_)
87     Ветка препроцессора — #else
88       Возвращает simde_vmovn_s32(simde_vshrq_n_s32(simde_vaddq_s32(a, b), 16))
```

<a id="sym-2099126"></a>

## simde_vaddhn_s64

Source/ThirdParty/simde/include/simde/arm/neon/addhn.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vaddhn_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST · строки 98–118

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
100   Возвращает vaddhn_s64(a, b)
101   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
102     Объявляет — simde_int32x2_private r_;
103     Объявляет — simde_int32x4_private tmp_ = simde_int32x4_to_private( simde_vreinterpretq_s32_s64( simde_vaddq_s64(a, b) ) );
109     Ветка препроцессора — #if SIMDE_ENDIAN_ORDER == SIMDE_ENDIAN_LITTLE
110       Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 1, 3)
111       Ветка препроцессора — #else
112         Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 0, 2)
114     Возвращает simde_int32x2_from_private(r_)
115     Ветка препроцессора — #else
116       Возвращает simde_vmovn_s64(simde_vshrq_n_s64(simde_vaddq_s64(a, b), 32))
```

<a id="sym-2099127"></a>

## simde_vaddhn_u16

Source/ThirdParty/simde/include/simde/arm/neon/addhn.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vaddhn_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST · строки 126–146

```
127 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
128   Возвращает vaddhn_u16(a, b)
129   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
130     Объявляет — simde_uint8x8_private r_;
131     Объявляет — simde_uint8x16_private tmp_ = simde_uint8x16_to_private( simde_vreinterpretq_u8_u16( simde_vaddq_u16(a, b) ) );
137     Ветка препроцессора — #if SIMDE_ENDIAN_ORDER == SIMDE_ENDIAN_LITTLE
138       Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 1, 3, 5, 7, 9, 11, 13, 15)
139       Ветка препроцессора — #else
140         Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 0, 2, 4, 6, 8, 10, 12, 14)
142     Возвращает simde_uint8x8_from_private(r_)
143     Ветка препроцессора — #else
144       Возвращает simde_vmovn_u16(simde_vshrq_n_u16(simde_vaddq_u16(a, b), 8))
```

<a id="sym-2099128"></a>

## simde_vaddhn_u32

Source/ThirdParty/simde/include/simde/arm/neon/addhn.h, строка 154 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vaddhn_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST · строки 154–174

```
155 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
156   Возвращает vaddhn_u32(a, b)
157   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
158     Объявляет — simde_uint16x4_private r_;
159     Объявляет — simde_uint16x8_private tmp_ = simde_uint16x8_to_private( simde_vreinterpretq_u16_u32( simde_vaddq_u32(a, b) ) );
165     Ветка препроцессора — #if SIMDE_ENDIAN_ORDER == SIMDE_ENDIAN_LITTLE
166       Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 1, 3, 5, 7)
167       Ветка препроцессора — #else
168         Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 0, 2, 4, 6)
170     Возвращает simde_uint16x4_from_private(r_)
171     Ветка препроцессора — #else
172       Возвращает simde_vmovn_u32(simde_vshrq_n_u32(simde_vaddq_u32(a, b), 16))
```

<a id="sym-2099129"></a>

## simde_vaddhn_u64

Source/ThirdParty/simde/include/simde/arm/neon/addhn.h, строка 182 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vaddhn_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST · строки 182–202

```
183 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
184   Возвращает vaddhn_u64(a, b)
185   Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
186     Объявляет — simde_uint32x2_private r_;
187     Объявляет — simde_uint32x4_private tmp_ = simde_uint32x4_to_private( simde_vreinterpretq_u32_u64( simde_vaddq_u64(a, b) ) );
193     Ветка препроцессора — #if SIMDE_ENDIAN_ORDER == SIMDE_ENDIAN_LITTLE
194       Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 1, 3)
195       Ветка препроцессора — #else
196         Записывает в r_.values значение __builtin_shufflevector(tmp_.values, tmp_.values, 0, 2)
198     Возвращает simde_uint32x2_from_private(r_)
199     Ветка препроцессора — #else
200       Возвращает simde_vmovn_u64(simde_vshrq_n_u64(simde_vaddq_u64(a, b), 32))
```

<a id="sym-2099130"></a>

## simde_vaddl_s8

Source/ThirdParty/simde/include/simde/arm/neon/addl.h, строка 42 · function

```
simde_vaddl_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST · строки 42–48

```
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
44   Возвращает vaddl_s8(a, b)
45   Ветка препроцессора — #else
46     Возвращает simde_vaddq_s16(simde_vmovl_s8(a), simde_vmovl_s8(b))
```

<a id="sym-2099131"></a>

## simde_vaddl_s16

Source/ThirdParty/simde/include/simde/arm/neon/addl.h, строка 56 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vaddl_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST · строки 56–62

```
57 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
58   Возвращает vaddl_s16(a, b)
59   Ветка препроцессора — #else
60     Возвращает simde_vaddq_s32(simde_vmovl_s16(a), simde_vmovl_s16(b))
```

<a id="sym-2099132"></a>

## simde_vaddl_s32

Source/ThirdParty/simde/include/simde/arm/neon/addl.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vaddl_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST · строки 70–76

```
71 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
72   Возвращает vaddl_s32(a, b)
73   Ветка препроцессора — #else
74     Возвращает simde_vaddq_s64(simde_vmovl_s32(a), simde_vmovl_s32(b))
```

<a id="sym-2099133"></a>

## simde_vaddl_u8

Source/ThirdParty/simde/include/simde/arm/neon/addl.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vaddl_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
86   Возвращает vaddl_u8(a, b)
87   Ветка препроцессора — #else
88     Возвращает simde_vaddq_u16(simde_vmovl_u8(a), simde_vmovl_u8(b))
```

<a id="sym-2099134"></a>

## simde_vaddl_u16

Source/ThirdParty/simde/include/simde/arm/neon/addl.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vaddl_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST · строки 98–104

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
100   Возвращает vaddl_u16(a, b)
101   Ветка препроцессора — #else
102     Возвращает simde_vaddq_u32(simde_vmovl_u16(a), simde_vmovl_u16(b))
```

<a id="sym-2099135"></a>

## simde_vaddl_u32

Source/ThirdParty/simde/include/simde/arm/neon/addl.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vaddl_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST · строки 112–118

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
114   Возвращает vaddl_u32(a, b)
115   Ветка препроцессора — #else
116     Возвращает simde_vaddq_u64(simde_vmovl_u32(a), simde_vmovl_u32(b))
```

<a id="sym-2099136"></a>

## simde_vaddl_high_s8

Source/ThirdParty/simde/include/simde/arm/neon/addl_high.h, строка 42 · function

```
simde_vaddl_high_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST · строки 42–48

```
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
44   Возвращает vaddl_high_s8(a, b)
45   Ветка препроцессора — #else
46     Возвращает simde_vaddq_s16(simde_vmovl_high_s8(a), simde_vmovl_high_s8(b))
```

<a id="sym-2099137"></a>

## simde_vaddl_high_s16

Source/ThirdParty/simde/include/simde/arm/neon/addl_high.h, строка 56 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vaddl_high_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST · строки 56–62

```
57 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
58   Возвращает vaddl_high_s16(a, b)
59   Ветка препроцессора — #else
60     Возвращает simde_vaddq_s32(simde_vmovl_high_s16(a), simde_vmovl_high_s16(b))
```

<a id="sym-2099138"></a>

## simde_vaddl_high_s32

Source/ThirdParty/simde/include/simde/arm/neon/addl_high.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vaddl_high_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST · строки 70–76

```
71 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
72   Возвращает vaddl_high_s32(a, b)
73   Ветка препроцессора — #else
74     Возвращает simde_vaddq_s64(simde_vmovl_high_s32(a), simde_vmovl_high_s32(b))
```

<a id="sym-2099139"></a>

## simde_vaddl_high_u8

Source/ThirdParty/simde/include/simde/arm/neon/addl_high.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vaddl_high_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
86   Возвращает vaddl_high_u8(a, b)
87   Ветка препроцессора — #else
88     Возвращает simde_vaddq_u16(simde_vmovl_high_u8(a), simde_vmovl_high_u8(b))
```

<a id="sym-2099140"></a>

## simde_vaddl_high_u16

Source/ThirdParty/simde/include/simde/arm/neon/addl_high.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vaddl_high_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST · строки 98–104

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
100   Возвращает vaddl_high_u16(a, b)
101   Ветка препроцессора — #else
102     Возвращает simde_vaddq_u32(simde_vmovl_high_u16(a), simde_vmovl_high_u16(b))
```

<a id="sym-2099141"></a>

## simde_vaddl_high_u32

Source/ThirdParty/simde/include/simde/arm/neon/addl_high.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vaddl_high_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST · строки 112–118

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
114   Возвращает vaddl_high_u32(a, b)
115   Ветка препроцессора — #else
116     Возвращает simde_vaddq_u64(simde_vmovl_high_u32(a), simde_vmovl_high_u32(b))
```

<a id="sym-2099142"></a>

## simde_vaddlv_s8

Source/ThirdParty/simde/include/simde/arm/neon/addlv.h, строка 40 · function

```
simde_vaddlv_s8(simde_int8x8_t a)
```

AST с фрагментами · строки 40–56

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
42   Возвращает vaddlv_s8(a)
43   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
44     Возвращает simde_vaddvq_s16(simde_vmovl_s8(a))
45     Ветка препроцессора — #else
46       Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
47       Объявляет — int16_t r = 0;
49       Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
50       Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
51         Обновляет r операцией += с a_.values[i]
54       Возвращает r
```

<a id="sym-2099143"></a>

## simde_vaddlv_s16

Source/ThirdParty/simde/include/simde/arm/neon/addlv.h, строка 64 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vaddlv_s16(simde_int16x4_t a)
```

AST с фрагментами · строки 64–80

```
65 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
66   Возвращает vaddlv_s16(a)
67   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
68     Возвращает simde_vaddvq_s32(simde_vmovl_s16(a))
69     Ветка препроцессора — #else
70       Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
71       Объявляет — int32_t r = 0;
73       Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
74       Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
75         Обновляет r операцией += с a_.values[i]
78       Возвращает r
```

<a id="sym-2099144"></a>

## simde_vaddlv_s32

Source/ThirdParty/simde/include/simde/arm/neon/addlv.h, строка 88 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vaddlv_s32(simde_int32x2_t a)
```

AST с фрагментами · строки 88–104

```
89 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
90   Возвращает vaddlv_s32(a)
91   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
92     Возвращает simde_vaddvq_s64(simde_vmovl_s32(a))
93     Ветка препроцессора — #else
94       Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
95       Объявляет — int64_t r = 0;
97       Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
98       Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
99         Обновляет r операцией += с a_.values[i]
102       Возвращает r
```

<a id="sym-2099145"></a>

## simde_vaddlv_u8

Source/ThirdParty/simde/include/simde/arm/neon/addlv.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vaddlv_u8(simde_uint8x8_t a)
```

AST с фрагментами · строки 112–128

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
114   Возвращает vaddlv_u8(a)
115   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
116     Возвращает simde_vaddvq_u16(simde_vmovl_u8(a))
117     Ветка препроцессора — #else
118       Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a);
119       Объявляет — uint16_t r = 0;
121       Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
122       Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
123         Обновляет r операцией += с a_.values[i]
126       Возвращает r
```

<a id="sym-2099146"></a>

## simde_vaddlv_u16

Source/ThirdParty/simde/include/simde/arm/neon/addlv.h, строка 136 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vaddlv_u16(simde_uint16x4_t a)
```

AST с фрагментами · строки 136–152

```
137 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
138   Возвращает vaddlv_u16(a)
139   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
140     Возвращает simde_vaddvq_u32(simde_vmovl_u16(a))
141     Ветка препроцессора — #else
142       Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
143       Объявляет — uint32_t r = 0;
145       Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
146       Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
147         Обновляет r операцией += с a_.values[i]
150       Возвращает r
```

<a id="sym-2099147"></a>

## simde_vaddlv_u32

Source/ThirdParty/simde/include/simde/arm/neon/addlv.h, строка 160 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vaddlv_u32(simde_uint32x2_t a)
```

AST с фрагментами · строки 160–176

```
161 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
162   Возвращает vaddlv_u32(a)
163   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
164     Возвращает simde_vaddvq_u64(simde_vmovl_u32(a))
165     Ветка препроцессора — #else
166       Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
167       Объявляет — uint64_t r = 0;
169       Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
170       Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
171         Обновляет r операцией += с a_.values[i]
174       Возвращает r
```

<a id="sym-2099148"></a>

## simde_vaddlvq_s8

Source/ThirdParty/simde/include/simde/arm/neon/addlv.h, строка 184 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_vaddlvq_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 184–204

```
185 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
186   Возвращает vaddlvq_s8(a)
187   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
188     Объявляет — __m128i a_ = simde_int8x16_to_m128i(a);
189     Записывает в a_ значение _mm_xor_si128(a_, _mm_set1_epi8('\x80'))
190     Записывает в a_ значение _mm_sad_epu8(a_, _mm_setzero_si128())
191     Записывает в a_ значение _mm_add_epi16(a_, _mm_shuffle_epi32(a_, 0xEE))
192     Возвращает HEDLEY_STATIC_CAST(int16_t, _mm_cvtsi128_si32(a_) - 2048)
193     Ветка препроцессора — #else
194       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
195       Объявляет — int16_t r = 0;
197       Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
198       Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
199         Обновляет r операцией += с a_.values[i]
202       Возвращает r
```

<a id="sym-2099149"></a>

## simde_vaddlvq_s16

Source/ThirdParty/simde/include/simde/arm/neon/addlv.h, строка 212 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vaddlvq_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 212–233

```
213 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
214   Возвращает vaddlvq_s16(a)
215   Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE) && !defined(HEDLEY_MSVC_VERSION)
216     Объявляет — __m128i a_ = simde_int16x8_to_m128i(a);
217     Записывает в a_ значение _mm_xor_si128(a_, _mm_set1_epi16(HEDLEY_STATIC_CAST(int16_t, 0x8000)))
218     Записывает в a_ значение _mm_shuffle_epi8(a_, _mm_set_epi8(15, 13, 11, 9, 7, 5, 3, 1, 14, 12, 10, 8, 6, 4, 2, 0))
219     Записывает в a_ значение _mm_sad_epu8(a_, _mm_setzero_si128())
220     Записывает в a_ значение _mm_add_epi32(a_, _mm_srli_si128(a_, 7))
221     Возвращает _mm_cvtsi128_si32(a_) - 262144
222     Ветка препроцессора — #else
223       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
224       Объявляет — int32_t r = 0;
226       Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
227       Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
228         Обновляет r операцией += с a_.values[i]
231       Возвращает r
```

<a id="sym-2099150"></a>

## simde_vaddlvq_s32

Source/ThirdParty/simde/include/simde/arm/neon/addlv.h, строка 241 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vaddlvq_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 241–255

```
242 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
243   Возвращает vaddlvq_s32(a)
244   Ветка препроцессора — #else
245     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
246     Объявляет — int64_t r = 0;
248     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
249     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
250       Обновляет r операцией += с a_.values[i]
253     Возвращает r
```

<a id="sym-2099151"></a>

## simde_vaddlvq_u8

Source/ThirdParty/simde/include/simde/arm/neon/addlv.h, строка 263 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vaddlvq_u8(simde_uint8x16_t a)
```

AST с фрагментами · строки 263–282

```
264 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
265   Возвращает vaddlvq_u8(a)
266   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
267     Объявляет — __m128i a_ = simde_uint8x16_to_m128i(a);
268     Записывает в a_ значение _mm_sad_epu8(a_, _mm_setzero_si128())
269     Записывает в a_ значение _mm_add_epi16(a_, _mm_shuffle_epi32(a_, 0xEE))
270     Возвращает HEDLEY_STATIC_CAST(uint16_t, _mm_cvtsi128_si32(a_))
271     Ветка препроцессора — #else
272       Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
273       Объявляет — uint16_t r = 0;
275       Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
276       Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
277         Обновляет r операцией += с a_.values[i]
280       Возвращает r
```

<a id="sym-2099152"></a>

## simde_vaddlvq_u16

Source/ThirdParty/simde/include/simde/arm/neon/addlv.h, строка 290 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vaddlvq_u16(simde_uint16x8_t a)
```

AST с фрагментами · строки 290–310

```
291 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
292   Возвращает vaddlvq_u16(a)
293   Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE)
294     Объявляет — __m128i a_ = simde_uint16x8_to_m128i(a);
295     Записывает в a_ значение _mm_shuffle_epi8(a_, _mm_set_epi8(15, 13, 11, 9, 7, 5, 3, 1, 14, 12, 10, 8, 6, 4, 2, 0))
296     Записывает в a_ значение _mm_sad_epu8(a_, _mm_setzero_si128())
297     Записывает в a_ значение _mm_add_epi32(a_, _mm_srli_si128(a_, 7))
298     Возвращает HEDLEY_STATIC_CAST(uint32_t, _mm_cvtsi128_si32(a_))
299     Ветка препроцессора — #else
300       Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
301       Объявляет — uint32_t r = 0;
303       Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
304       Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
305         Обновляет r операцией += с a_.values[i]
308       Возвращает r
```

<a id="sym-2099153"></a>

## simde_vaddlvq_u32

Source/ThirdParty/simde/include/simde/arm/neon/addlv.h, строка 318 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vaddlvq_u32(simde_uint32x4_t a)
```

AST с фрагментами · строки 318–332

```
319 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
320   Возвращает vaddlvq_u32(a)
321   Ветка препроцессора — #else
322     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
323     Объявляет — uint64_t r = 0;
325     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
326     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
327       Обновляет r операцией += с a_.values[i]
330     Возвращает r
```

<a id="sym-2099154"></a>

## simde_vaddv_f32

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 38 · function

```
simde_vaddv_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 38–54

```
39 Объявляет — simde_float32_t r;
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
42   Записывает в r значение vaddv_f32(a)
43   Ветка препроцессора — #else
44     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
46     Записывает в r значение 0
47     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
48     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
49       Обновляет r операцией += с a_.values[i]
53 Возвращает r
```

<a id="sym-2099155"></a>

## simde_vaddv_s8

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 62 · function

```
SIMDE_FUNCTION_ATTRIBUTES int8_t simde_vaddv_s8(simde_int8x8_t a)
```

AST с фрагментами · строки 62–78

```
63 Объявляет — int8_t r;
65 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
66   Записывает в r значение vaddv_s8(a)
67   Ветка препроцессора — #else
68     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
70     Записывает в r значение 0
71     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
72     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
73       Обновляет r операцией += с a_.values[i]
77 Возвращает r
```

<a id="sym-2099156"></a>

## simde_vaddv_s16

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_vaddv_s16(simde_int16x4_t a)
```

AST с фрагментами · строки 86–102

```
87 Объявляет — int16_t r;
89 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
90   Записывает в r значение vaddv_s16(a)
91   Ветка препроцессора — #else
92     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
94     Записывает в r значение 0
95     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
96     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
97       Обновляет r операцией += с a_.values[i]
101 Возвращает r
```

<a id="sym-2099157"></a>

## simde_vaddv_s32

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 110 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vaddv_s32(simde_int32x2_t a)
```

AST с фрагментами · строки 110–126

```
111 Объявляет — int32_t r;
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
114   Записывает в r значение vaddv_s32(a)
115   Ветка препроцессора — #else
116     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
118     Записывает в r значение 0
119     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
120     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
121       Обновляет r операцией += с a_.values[i]
125 Возвращает r
```

<a id="sym-2099158"></a>

## simde_vaddv_u8

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 134 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint8_t simde_vaddv_u8(simde_uint8x8_t a)
```

AST с фрагментами · строки 134–150

```
135 Объявляет — uint8_t r;
137 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
138   Записывает в r значение vaddv_u8(a)
139   Ветка препроцессора — #else
140     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a);
142     Записывает в r значение 0
143     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
144     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
145       Обновляет r операцией += с a_.values[i]
149 Возвращает r
```

<a id="sym-2099159"></a>

## simde_vaddv_u16

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 158 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vaddv_u16(simde_uint16x4_t a)
```

AST с фрагментами · строки 158–174

```
159 Объявляет — uint16_t r;
161 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
162   Записывает в r значение vaddv_u16(a)
163   Ветка препроцессора — #else
164     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
166     Записывает в r значение 0
167     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
168     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
169       Обновляет r операцией += с a_.values[i]
173 Возвращает r
```

<a id="sym-2099160"></a>

## simde_vaddv_u32

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 182 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vaddv_u32(simde_uint32x2_t a)
```

AST с фрагментами · строки 182–198

```
183 Объявляет — uint32_t r;
185 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
186   Записывает в r значение vaddv_u32(a)
187   Ветка препроцессора — #else
188     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
190     Записывает в r значение 0
191     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
192     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
193       Обновляет r операцией += с a_.values[i]
197 Возвращает r
```

<a id="sym-2099161"></a>

## simde_vaddvq_f32

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 206 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32_t simde_vaddvq_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 206–222

```
207 Объявляет — simde_float32_t r;
209 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
210   Записывает в r значение vaddvq_f32(a)
211   Ветка препроцессора — #else
212     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
214     Записывает в r значение 0
215     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
216     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
217       Обновляет r операцией += с a_.values[i]
221 Возвращает r
```

<a id="sym-2099162"></a>

## simde_vaddvq_f64

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 230 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64_t simde_vaddvq_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 230–246

```
231 Объявляет — simde_float64_t r;
233 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
234   Записывает в r значение vaddvq_f64(a)
235   Ветка препроцессора — #else
236     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
238     Записывает в r значение 0
239     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
240     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
241       Обновляет r операцией += с a_.values[i]
245 Возвращает r
```

<a id="sym-2099163"></a>

## simde_vaddvq_s8

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 254 · function

```
SIMDE_FUNCTION_ATTRIBUTES int8_t simde_vaddvq_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 254–270

```
255 Объявляет — int8_t r;
257 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
258   Записывает в r значение vaddvq_s8(a)
259   Ветка препроцессора — #else
260     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
262     Записывает в r значение 0
263     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
264     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
265       Обновляет r операцией += с a_.values[i]
269 Возвращает r
```

<a id="sym-2099164"></a>

## simde_vaddvq_s16

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 278 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_vaddvq_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 278–294

```
279 Объявляет — int16_t r;
281 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
282   Записывает в r значение vaddvq_s16(a)
283   Ветка препроцессора — #else
284     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
286     Записывает в r значение 0
287     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
288     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
289       Обновляет r операцией += с a_.values[i]
293 Возвращает r
```

<a id="sym-2099165"></a>

## simde_vaddvq_s32

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 302 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vaddvq_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 302–318

```
303 Объявляет — int32_t r;
305 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
306   Записывает в r значение vaddvq_s32(a)
307   Ветка препроцессора — #else
308     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
310     Записывает в r значение 0
311     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
312     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
313       Обновляет r операцией += с a_.values[i]
317 Возвращает r
```

<a id="sym-2099166"></a>

## simde_vaddvq_s64

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 326 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vaddvq_s64(simde_int64x2_t a)
```

AST с фрагментами · строки 326–342

```
327 Объявляет — int64_t r;
329 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
330   Записывает в r значение vaddvq_s64(a)
331   Ветка препроцессора — #else
332     Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
334     Записывает в r значение 0
335     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
336     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
337       Обновляет r операцией += с a_.values[i]
341 Возвращает r
```

<a id="sym-2099167"></a>

## simde_vaddvq_u8

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 350 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint8_t simde_vaddvq_u8(simde_uint8x16_t a)
```

AST с фрагментами · строки 350–371

```
351 Объявляет — uint8_t r;
353 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
354   Записывает в r значение vaddvq_u8(a)
355   Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
356     Объявляет — __m128i a_ = simde_uint8x16_to_m128i(a);
357     Записывает в a_ значение _mm_sad_epu8(a_, _mm_setzero_si128())
358     Записывает в a_ значение _mm_add_epi8(a_, _mm_shuffle_epi32(a_, 0xEE))
359     Возвращает HEDLEY_STATIC_CAST(uint8_t, _mm_cvtsi128_si32(a_))
360     Ветка препроцессора — #else
361       Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
363       Записывает в r значение 0
364       Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
365       Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
366         Обновляет r операцией += с a_.values[i]
370 Возвращает r
```

<a id="sym-2099168"></a>

## simde_vaddvq_u16

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 379 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vaddvq_u16(simde_uint16x8_t a)
```

AST с фрагментами · строки 379–395

```
380 Объявляет — uint16_t r;
382 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
383   Записывает в r значение vaddvq_u16(a)
384   Ветка препроцессора — #else
385     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
387     Записывает в r значение 0
388     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
389     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
390       Обновляет r операцией += с a_.values[i]
394 Возвращает r
```

<a id="sym-2099169"></a>

## simde_vaddvq_u32

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 403 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vaddvq_u32(simde_uint32x4_t a)
```

AST с фрагментами · строки 403–419

```
404 Объявляет — uint32_t r;
406 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
407   Записывает в r значение vaddvq_u32(a)
408   Ветка препроцессора — #else
409     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
411     Записывает в r значение 0
412     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
413     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
414       Обновляет r операцией += с a_.values[i]
418 Возвращает r
```

<a id="sym-2099170"></a>

## simde_vaddvq_u64

Source/ThirdParty/simde/include/simde/arm/neon/addv.h, строка 427 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vaddvq_u64(simde_uint64x2_t a)
```

AST с фрагментами · строки 427–443

```
428 Объявляет — uint64_t r;
430 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
431   Записывает в r значение vaddvq_u64(a)
432   Ветка препроцессора — #else
433     Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
435     Записывает в r значение 0
436     Вызывает SIMDE_VECTORIZE_REDUCTION(+:r)
437     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
438       Обновляет r операцией += с a_.values[i]
442 Возвращает r
```

<a id="sym-2099171"></a>

## simde_vaddw_s8

Source/ThirdParty/simde/include/simde/arm/neon/addw.h, строка 41 · function

```
simde_vaddw_s8(simde_int16x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 41–63

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Возвращает vaddw_s8(a, b)
44   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
45     Возвращает simde_vaddq_s16(a, simde_vmovl_s8(b))
46     Ветка препроцессора — #else
47       Объявляет — simde_int16x8_private r_;
48       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
49       Объявляет — simde_int8x8_private b_ = simde_int8x8_to_private(b);
51       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
52         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
53         Обновляет r_.values операцией += с a_.values
54         Ветка препроцессора — #else
55           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
56           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
56           Фрагмент с неоднозначным синтаксисом — i++)
57           Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
61       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2099172"></a>

## simde_vaddw_s16

Source/ThirdParty/simde/include/simde/arm/neon/addw.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vaddw_s16(simde_int32x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 71–93

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
73   Возвращает vaddw_s16(a, b)
74   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
75     Возвращает simde_vaddq_s32(a, simde_vmovl_s16(b))
76     Ветка препроцессора — #else
77       Объявляет — simde_int32x4_private r_;
78       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
79       Объявляет — simde_int16x4_private b_ = simde_int16x4_to_private(b);
81       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
82         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
83         Обновляет r_.values операцией += с a_.values
84         Ветка препроцессора — #else
85           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
86           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
86           Фрагмент с неоднозначным синтаксисом — i++)
87           Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
91       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099173"></a>

## simde_vaddw_s32

Source/ThirdParty/simde/include/simde/arm/neon/addw.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vaddw_s32(simde_int64x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 101–123

```
102 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
103   Возвращает vaddw_s32(a, b)
104   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
105     Возвращает simde_vaddq_s64(a, simde_vmovl_s32(b))
106     Ветка препроцессора — #else
107       Объявляет — simde_int64x2_private r_;
108       Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
109       Объявляет — simde_int32x2_private b_ = simde_int32x2_to_private(b);
111       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
112         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
113         Обновляет r_.values операцией += с a_.values
114         Ветка препроцессора — #else
115           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
116           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
116           Фрагмент с неоднозначным синтаксисом — i++)
117           Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
121       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2099174"></a>

## simde_vaddw_u8

Source/ThirdParty/simde/include/simde/arm/neon/addw.h, строка 131 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vaddw_u8(simde_uint16x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 131–153

```
132 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
133   Возвращает vaddw_u8(a, b)
134   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
135     Возвращает simde_vaddq_u16(a, simde_vmovl_u8(b))
136     Ветка препроцессора — #else
137       Объявляет — simde_uint16x8_private r_;
138       Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
139       Объявляет — simde_uint8x8_private b_ = simde_uint8x8_to_private(b);
141       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
142         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
143         Обновляет r_.values операцией += с a_.values
144         Ветка препроцессора — #else
145           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
146           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
146           Фрагмент с неоднозначным синтаксисом — i++)
147           Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
151       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099175"></a>

## simde_vaddw_u16

Source/ThirdParty/simde/include/simde/arm/neon/addw.h, строка 161 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vaddw_u16(simde_uint32x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 161–183

```
162 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
163   Возвращает vaddw_u16(a, b)
164   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
165     Возвращает simde_vaddq_u32(a, simde_vmovl_u16(b))
166     Ветка препроцессора — #else
167       Объявляет — simde_uint32x4_private r_;
168       Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
169       Объявляет — simde_uint16x4_private b_ = simde_uint16x4_to_private(b);
171       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
172         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
173         Обновляет r_.values операцией += с a_.values
174         Ветка препроцессора — #else
175           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
176           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
176           Фрагмент с неоднозначным синтаксисом — i++)
177           Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
181       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099176"></a>

## simde_vaddw_u32

Source/ThirdParty/simde/include/simde/arm/neon/addw.h, строка 191 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vaddw_u32(simde_uint64x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 191–213

```
192 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
193   Возвращает vaddw_u32(a, b)
194   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
195     Возвращает simde_vaddq_u64(a, simde_vmovl_u32(b))
196     Ветка препроцессора — #else
197       Объявляет — simde_uint64x2_private r_;
198       Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
199       Объявляет — simde_uint32x2_private b_ = simde_uint32x2_to_private(b);
201       Ветка препроцессора — #if (SIMDE_NATURAL_VECTOR_SIZE > 0) && defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && defined(SIMDE_CONVERT_VECTOR_)
202         Вызывает SIMDE_CONVERT_VECTOR_(r_.values, b_.values)
203         Обновляет r_.values операцией += с a_.values
204         Ветка препроцессора — #else
205           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
206           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
206           Фрагмент с неоднозначным синтаксисом — i++)
207           Записывает в r_.values[i] значение a_.values[i] + b_.values[i]
211       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099177"></a>

## simde_vaddw_high_s8

Source/ThirdParty/simde/include/simde/arm/neon/addw_high.h, строка 40 · function

```
simde_vaddw_high_s8(simde_int16x8_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 40–57

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
42   Возвращает vaddw_high_s8(a, b)
43   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
44     Возвращает simde_vaddq_s16(a, simde_vmovl_high_s8(b))
45     Ветка препроцессора — #else
46       Объявляет — simde_int16x8_private r_;
47       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
48       Объявляет — simde_int8x16_private b_ = simde_int8x16_to_private(b);
50       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
51       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
51       Фрагмент с неоднозначным синтаксисом — i++)
52       Записывает в r_.values[i] значение a_.values[i] + b_.values[i + ((sizeof(b_.values) / sizeof(b_.values[0])) / 2)]
55       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2099178"></a>

## simde_vaddw_high_s16

Source/ThirdParty/simde/include/simde/arm/neon/addw_high.h, строка 65 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vaddw_high_s16(simde_int32x4_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 65–82

```
66 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
67   Возвращает vaddw_high_s16(a, b)
68   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
69     Возвращает simde_vaddq_s32(a, simde_vmovl_high_s16(b))
70     Ветка препроцессора — #else
71       Объявляет — simde_int32x4_private r_;
72       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
73       Объявляет — simde_int16x8_private b_ = simde_int16x8_to_private(b);
75       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
76       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
76       Фрагмент с неоднозначным синтаксисом — i++)
77       Записывает в r_.values[i] значение a_.values[i] + b_.values[i + ((sizeof(b_.values) / sizeof(b_.values[0])) / 2)]
80       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099179"></a>

## simde_vaddw_high_s32

Source/ThirdParty/simde/include/simde/arm/neon/addw_high.h, строка 90 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vaddw_high_s32(simde_int64x2_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 90–107

```
91 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
92   Возвращает vaddw_high_s32(a, b)
93   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
94     Возвращает simde_vaddq_s64(a, simde_vmovl_high_s32(b))
95     Ветка препроцессора — #else
96       Объявляет — simde_int64x2_private r_;
97       Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
98       Объявляет — simde_int32x4_private b_ = simde_int32x4_to_private(b);
100       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
101       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
101       Фрагмент с неоднозначным синтаксисом — i++)
102       Записывает в r_.values[i] значение a_.values[i] + b_.values[i + ((sizeof(b_.values) / sizeof(b_.values[0])) / 2)]
105       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2099180"></a>

## simde_vaddw_high_u8

Source/ThirdParty/simde/include/simde/arm/neon/addw_high.h, строка 115 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vaddw_high_u8(simde_uint16x8_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 115–132

```
116 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
117   Возвращает vaddw_high_u8(a, b)
118   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
119     Возвращает simde_vaddq_u16(a, simde_vmovl_high_u8(b))
120     Ветка препроцессора — #else
121       Объявляет — simde_uint16x8_private r_;
122       Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
123       Объявляет — simde_uint8x16_private b_ = simde_uint8x16_to_private(b);
125       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
126       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
126       Фрагмент с неоднозначным синтаксисом — i++)
127       Записывает в r_.values[i] значение a_.values[i] + b_.values[i + ((sizeof(b_.values) / sizeof(b_.values[0])) / 2)]
130       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099181"></a>

## simde_vaddw_high_u16

Source/ThirdParty/simde/include/simde/arm/neon/addw_high.h, строка 140 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vaddw_high_u16(simde_uint32x4_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 140–157

```
141 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
142   Возвращает vaddw_high_u16(a, b)
143   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
144     Возвращает simde_vaddq_u32(a, simde_vmovl_high_u16(b))
145     Ветка препроцессора — #else
146       Объявляет — simde_uint32x4_private r_;
147       Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
148       Объявляет — simde_uint16x8_private b_ = simde_uint16x8_to_private(b);
150       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
151       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
151       Фрагмент с неоднозначным синтаксисом — i++)
152       Записывает в r_.values[i] значение a_.values[i] + b_.values[i + ((sizeof(b_.values) / sizeof(b_.values[0])) / 2)]
155       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099182"></a>

## simde_vaddw_high_u32

Source/ThirdParty/simde/include/simde/arm/neon/addw_high.h, строка 165 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vaddw_high_u32(simde_uint64x2_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 165–182

```
166 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
167   Возвращает vaddw_high_u32(a, b)
168   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
169     Возвращает simde_vaddq_u64(a, simde_vmovl_high_u32(b))
170     Ветка препроцессора — #else
171       Объявляет — simde_uint64x2_private r_;
172       Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
173       Объявляет — simde_uint32x4_private b_ = simde_uint32x4_to_private(b);
175       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
176       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
176       Фрагмент с неоднозначным синтаксисом — i++)
177       Записывает в r_.values[i] значение a_.values[i] + b_.values[i + ((sizeof(b_.values) / sizeof(b_.values[0])) / 2)]
180       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099183"></a>

## simde_vand_s8

Source/ThirdParty/simde/include/simde/arm/neon/and.h, строка 39 · function

```
simde_vand_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 39–61

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
41   Возвращает vand_s8(a, b)
42   Ветка препроцессора — #else
43     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
48     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
49       Записывает в r_.m64 значение _mm_and_si64(a_.m64, b_.m64)
50       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
51         Записывает в r_.values значение a_.values & b_.values
52         Ветка препроцессора — #else
53           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
54           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
54           Фрагмент с неоднозначным синтаксисом — i++)
55           Записывает в r_.values[i] значение a_.values[i] & b_.values[i]
59     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2099184"></a>

## simde_vand_s16

Source/ThirdParty/simde/include/simde/arm/neon/and.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vand_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 69–91

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
71   Возвращает vand_s16(a, b)
72   Ветка препроцессора — #else
73     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
78     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
79       Записывает в r_.m64 значение _mm_and_si64(a_.m64, b_.m64)
80       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
81         Записывает в r_.values значение a_.values & b_.values
82         Ветка препроцессора — #else
83           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
84           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
84           Фрагмент с неоднозначным синтаксисом — i++)
85           Записывает в r_.values[i] значение a_.values[i] & b_.values[i]
89     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2099185"></a>

## simde_vand_s32

Source/ThirdParty/simde/include/simde/arm/neon/and.h, строка 99 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vand_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 99–121

```
100 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
101   Возвращает vand_s32(a, b)
102   Ветка препроцессора — #else
103     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
108     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
109       Записывает в r_.m64 значение _mm_and_si64(a_.m64, b_.m64)
110       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
111         Записывает в r_.values значение a_.values & b_.values
112         Ветка препроцессора — #else
113           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
114           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
114           Фрагмент с неоднозначным синтаксисом — i++)
115           Записывает в r_.values[i] значение a_.values[i] & b_.values[i]
119     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2099186"></a>

## simde_vand_s64

Source/ThirdParty/simde/include/simde/arm/neon/and.h, строка 129 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vand_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 129–151

```
130 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
131   Возвращает vand_s64(a, b)
132   Ветка препроцессора — #else
133     Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
138     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
139       Записывает в r_.m64 значение _mm_and_si64(a_.m64, b_.m64)
140       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
141         Записывает в r_.values значение a_.values & b_.values
142         Ветка препроцессора — #else
143           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
144           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
144           Фрагмент с неоднозначным синтаксисом — i++)
145           Записывает в r_.values[i] значение a_.values[i] & b_.values[i]
149     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2099187"></a>

## simde_vand_u8

Source/ThirdParty/simde/include/simde/arm/neon/and.h, строка 159 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vand_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 159–181

```
160 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
161   Возвращает vand_u8(a, b)
162   Ветка препроцессора — #else
163     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
168     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
169       Записывает в r_.m64 значение _mm_and_si64(a_.m64, b_.m64)
170       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
171         Записывает в r_.values значение a_.values & b_.values
172         Ветка препроцессора — #else
173           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
174           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
174           Фрагмент с неоднозначным синтаксисом — i++)
175           Записывает в r_.values[i] значение a_.values[i] & b_.values[i]
179     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099188"></a>

## simde_vand_u16

Source/ThirdParty/simde/include/simde/arm/neon/and.h, строка 189 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vand_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 189–211

```
190 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
191   Возвращает vand_u16(a, b)
192   Ветка препроцессора — #else
193     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
198     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
199       Записывает в r_.m64 значение _mm_and_si64(a_.m64, b_.m64)
200       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
201         Записывает в r_.values значение a_.values & b_.values
202         Ветка препроцессора — #else
203           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
204           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
204           Фрагмент с неоднозначным синтаксисом — i++)
205           Записывает в r_.values[i] значение a_.values[i] & b_.values[i]
209     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099189"></a>

## simde_vand_u32

Source/ThirdParty/simde/include/simde/arm/neon/and.h, строка 219 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vand_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 219–241

```
220 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
221   Возвращает vand_u32(a, b)
222   Ветка препроцессора — #else
223     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
228     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
229       Записывает в r_.m64 значение _mm_and_si64(a_.m64, b_.m64)
230       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
231         Записывает в r_.values значение a_.values & b_.values
232         Ветка препроцессора — #else
233           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
234           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
234           Фрагмент с неоднозначным синтаксисом — i++)
235           Записывает в r_.values[i] значение a_.values[i] & b_.values[i]
239     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099190"></a>

## simde_vand_u64

Source/ThirdParty/simde/include/simde/arm/neon/and.h, строка 249 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vand_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 249–271

```
250 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
251   Возвращает vand_u64(a, b)
252   Ветка препроцессора — #else
253     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b);
258     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
259       Записывает в r_.m64 значение _mm_and_si64(a_.m64, b_.m64)
260       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
261         Записывает в r_.values значение a_.values & b_.values
262         Ветка препроцессора — #else
263           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
264           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
264           Фрагмент с неоднозначным синтаксисом — i++)
265           Записывает в r_.values[i] значение a_.values[i] & b_.values[i]
269     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099191"></a>

## simde_vandq_s8

Source/ThirdParty/simde/include/simde/arm/neon/and.h, строка 279 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vandq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 279–305

```
280 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
281   Возвращает vandq_s8(a, b)
282   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
283     Возвращает vec_and(a, b)
284     Ветка препроцессора — #else
285       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
290       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
291         Записывает в r_.m128i значение _mm_and_si128(a_.m128i, b_.m128i)
292         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
293           Записывает в r_.v128 значение wasm_v128_and(a_.v128, b_.v128)
294           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
295             Записывает в r_.values значение a_.values & b_.values
296             Ветка препроцессора — #else
297               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
298               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
298               Фрагмент с неоднозначным синтаксисом — i++)
299               Записывает в r_.values[i] значение a_.values[i] & b_.values[i]
303       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2099192"></a>

## simde_vandq_s16

Source/ThirdParty/simde/include/simde/arm/neon/and.h, строка 313 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vandq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 313–339

```
314 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
315   Возвращает vandq_s16(a, b)
316   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
317     Возвращает vec_and(a, b)
318     Ветка препроцессора — #else
319       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
324       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
325         Записывает в r_.m128i значение _mm_and_si128(a_.m128i, b_.m128i)
326         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
327           Записывает в r_.v128 значение wasm_v128_and(a_.v128, b_.v128)
328           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
329             Записывает в r_.values значение a_.values & b_.values
330             Ветка препроцессора — #else
331               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
332               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
332               Фрагмент с неоднозначным синтаксисом — i++)
333               Записывает в r_.values[i] значение a_.values[i] & b_.values[i]
337       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2099193"></a>

## simde_vandq_s32

Source/ThirdParty/simde/include/simde/arm/neon/and.h, строка 347 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vandq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 347–373

```
348 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
349   Возвращает vandq_s32(a, b)
350   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
351     Возвращает vec_and(a, b)
352     Ветка препроцессора — #else
353       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
358       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
359         Записывает в r_.m128i значение _mm_and_si128(a_.m128i, b_.m128i)
360         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
361           Записывает в r_.v128 значение wasm_v128_and(a_.v128, b_.v128)
362           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
363             Записывает в r_.values значение a_.values & b_.values
364             Ветка препроцессора — #else
365               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
366               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
366               Фрагмент с неоднозначным синтаксисом — i++)
367               Записывает в r_.values[i] значение a_.values[i] & b_.values[i]
371       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099194"></a>

## simde_vandq_s64

Source/ThirdParty/simde/include/simde/arm/neon/and.h, строка 381 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vandq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 381–407

```
382 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
383   Возвращает vandq_s64(a, b)
384   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
385     Возвращает vec_and(a, b)
386     Ветка препроцессора — #else
387       Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
392       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
393         Записывает в r_.m128i значение _mm_and_si128(a_.m128i, b_.m128i)
394         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
395           Записывает в r_.v128 значение wasm_v128_and(a_.v128, b_.v128)
396           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
397             Записывает в r_.values значение a_.values & b_.values
398             Ветка препроцессора — #else
399               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
400               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
400               Фрагмент с неоднозначным синтаксисом — i++)
401               Записывает в r_.values[i] значение a_.values[i] & b_.values[i]
405       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2099195"></a>

## simde_vandq_u8

Source/ThirdParty/simde/include/simde/arm/neon/and.h, строка 415 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vandq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 415–441

```
416 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
417   Возвращает vandq_u8(a, b)
418   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
419     Возвращает vec_and(a, b)
420     Ветка препроцессора — #else
421       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
426       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
427         Записывает в r_.m128i значение _mm_and_si128(a_.m128i, b_.m128i)
428         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
429           Записывает в r_.v128 значение wasm_v128_and(a_.v128, b_.v128)
430           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
431             Записывает в r_.values значение a_.values & b_.values
432             Ветка препроцессора — #else
433               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
434               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
434               Фрагмент с неоднозначным синтаксисом — i++)
435               Записывает в r_.values[i] значение a_.values[i] & b_.values[i]
439       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099196"></a>

## simde_vandq_u16

Source/ThirdParty/simde/include/simde/arm/neon/and.h, строка 449 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vandq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 449–475

```
450 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
451   Возвращает vandq_u16(a, b)
452   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
453     Возвращает vec_and(a, b)
454     Ветка препроцессора — #else
455       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
460       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
461         Записывает в r_.m128i значение _mm_and_si128(a_.m128i, b_.m128i)
462         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
463           Записывает в r_.v128 значение wasm_v128_and(a_.v128, b_.v128)
464           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
465             Записывает в r_.values значение a_.values & b_.values
466             Ветка препроцессора — #else
467               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
468               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
468               Фрагмент с неоднозначным синтаксисом — i++)
469               Записывает в r_.values[i] значение a_.values[i] & b_.values[i]
473       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099197"></a>

## simde_vandq_u32

Source/ThirdParty/simde/include/simde/arm/neon/and.h, строка 483 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vandq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 483–509

```
484 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
485   Возвращает vandq_u32(a, b)
486   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
487     Возвращает vec_and(a, b)
488     Ветка препроцессора — #else
489       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
494       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
495         Записывает в r_.m128i значение _mm_and_si128(a_.m128i, b_.m128i)
496         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
497           Записывает в r_.v128 значение wasm_v128_and(a_.v128, b_.v128)
498           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
499             Записывает в r_.values значение a_.values & b_.values
500             Ветка препроцессора — #else
501               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
502               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
502               Фрагмент с неоднозначным синтаксисом — i++)
503               Записывает в r_.values[i] значение a_.values[i] & b_.values[i]
507       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099198"></a>

## simde_vandq_u64

Source/ThirdParty/simde/include/simde/arm/neon/and.h, строка 517 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vandq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 517–543

```
518 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
519   Возвращает vandq_u64(a, b)
520   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
521     Возвращает vec_and(a, b)
522     Ветка препроцессора — #else
523       Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
528       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
529         Записывает в r_.m128i значение _mm_and_si128(a_.m128i, b_.m128i)
530         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
531           Записывает в r_.v128 значение wasm_v128_and(a_.v128, b_.v128)
532           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
533             Записывает в r_.values значение a_.values & b_.values
534             Ветка препроцессора — #else
535               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
536               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
536               Фрагмент с неоднозначным синтаксисом — i++)
537               Записывает в r_.values[i] значение a_.values[i] & b_.values[i]
541       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099199"></a>

## simde_vbcaxq_u8

Source/ThirdParty/simde/include/simde/arm/neon/bcax.h, строка 41 · function

```
simde_vbcaxq_u8(simde_uint8x16_t a,simde_uint8x16_t b,simde_uint8x16_t c)
```

AST · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(__ARM_FEATURE_SHA3)
43   Возвращает vbcaxq_u8(a, b, c)
44   Ветка препроцессора — #else
45     Возвращает simde_veorq_u8(a, simde_vbicq_u8(b, c))
```

<a id="sym-2099200"></a>

## simde_vbcaxq_u16

Source/ThirdParty/simde/include/simde/arm/neon/bcax.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vbcaxq_u16(simde_uint16x8_t a,simde_uint16x8_t b,simde_uint16x8_t c)
```

AST · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(__ARM_FEATURE_SHA3)
57   Возвращает vbcaxq_u16(a, b, c)
58   Ветка препроцессора — #else
59     Возвращает simde_veorq_u16(a, simde_vbicq_u16(b, c))
```

<a id="sym-2099201"></a>

## simde_vbcaxq_u32

Source/ThirdParty/simde/include/simde/arm/neon/bcax.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vbcaxq_u32(simde_uint32x4_t a,simde_uint32x4_t b,simde_uint32x4_t c)
```

AST · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(__ARM_FEATURE_SHA3)
71   Возвращает vbcaxq_u32(a, b, c)
72   Ветка препроцессора — #else
73     Возвращает simde_veorq_u32(a, simde_vbicq_u32(b, c))
```

<a id="sym-2099202"></a>

## simde_vbcaxq_u64

Source/ThirdParty/simde/include/simde/arm/neon/bcax.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vbcaxq_u64(simde_uint64x2_t a,simde_uint64x2_t b,simde_uint64x2_t c)
```

AST · строки 83–89

```
84 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(__ARM_FEATURE_SHA3)
85   Возвращает vbcaxq_u64(a, b, c)
86   Ветка препроцессора — #else
87     Возвращает simde_veorq_u64(a, simde_vbicq_u64(b, c))
```

<a id="sym-2099203"></a>

## simde_vbcaxq_s8

Source/ThirdParty/simde/include/simde/arm/neon/bcax.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vbcaxq_s8(simde_int8x16_t a,simde_int8x16_t b,simde_int8x16_t c)
```

AST · строки 97–103

```
98 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(__ARM_FEATURE_SHA3)
99   Возвращает vbcaxq_s8(a, b, c)
100   Ветка препроцессора — #else
101     Возвращает simde_veorq_s8(a, simde_vbicq_s8(b, c))
```

<a id="sym-2099204"></a>

## simde_vbcaxq_s16

Source/ThirdParty/simde/include/simde/arm/neon/bcax.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vbcaxq_s16(simde_int16x8_t a,simde_int16x8_t b,simde_int16x8_t c)
```

AST · строки 111–117

```
112 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(__ARM_FEATURE_SHA3)
113   Возвращает vbcaxq_s16(a, b, c)
114   Ветка препроцессора — #else
115     Возвращает simde_veorq_s16(a,simde_vbicq_s16(b, c))
```

<a id="sym-2099205"></a>

## simde_vbcaxq_s32

Source/ThirdParty/simde/include/simde/arm/neon/bcax.h, строка 125 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vbcaxq_s32(simde_int32x4_t a,simde_int32x4_t b,simde_int32x4_t c)
```

AST · строки 125–131

```
126 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(__ARM_FEATURE_SHA3)
127   Возвращает vbcaxq_s32(a, b, c)
128   Ветка препроцессора — #else
129     Возвращает simde_veorq_s32(a, simde_vbicq_s32(b, c))
```

<a id="sym-2099206"></a>

## simde_vbcaxq_s64

Source/ThirdParty/simde/include/simde/arm/neon/bcax.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vbcaxq_s64(simde_int64x2_t a,simde_int64x2_t b,simde_int64x2_t c)
```

AST · строки 139–145

```
140 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(__ARM_FEATURE_SHA3)
141   Возвращает vbcaxq_s64(a, b, c)
142   Ветка препроцессора — #else
143     Возвращает simde_veorq_s64(a, simde_vbicq_s64(b, c))
```

<a id="sym-2099207"></a>

## simde_vbic_s8

Source/ThirdParty/simde/include/simde/arm/neon/bic.h, строка 39 · function

```
simde_vbic_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST · строки 39–58

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
41   Возвращает vbic_s8(a, b)
42   Ветка препроцессора — #else
43     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b), r_;
48     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
49       Записывает в r_.m64 значение _mm_andnot_si64(b_.m64, a_.m64)
50       Ветка препроцессора — #else
51         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
52           Записывает в r_.values[i] значение a_.values[i] & ~b_.values[i]
56     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2099208"></a>

## simde_vbic_s16

Source/ThirdParty/simde/include/simde/arm/neon/bic.h, строка 66 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vbic_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST · строки 66–85

```
67 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
68   Возвращает vbic_s16(a, b)
69   Ветка препроцессора — #else
70     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b), r_;
75     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
76       Записывает в r_.m64 значение _mm_andnot_si64(b_.m64, a_.m64)
77       Ветка препроцессора — #else
78         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
79           Записывает в r_.values[i] значение a_.values[i] & ~b_.values[i]
83     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2099209"></a>

## simde_vbic_s32

Source/ThirdParty/simde/include/simde/arm/neon/bic.h, строка 93 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vbic_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST · строки 93–112

```
94 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
95   Возвращает vbic_s32(a, b)
96   Ветка препроцессора — #else
97     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b), r_;
102     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
103       Записывает в r_.m64 значение _mm_andnot_si64(b_.m64, a_.m64)
104       Ветка препроцессора — #else
105         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
106           Записывает в r_.values[i] значение a_.values[i] & ~b_.values[i]
110     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2099210"></a>

## simde_vbic_s64

Source/ThirdParty/simde/include/simde/arm/neon/bic.h, строка 120 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vbic_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST · строки 120–139

```
121 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
122   Возвращает vbic_s64(a, b)
123   Ветка препроцессора — #else
124     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b), r_;
129     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
130       Записывает в r_.m64 значение _mm_andnot_si64(b_.m64, a_.m64)
131       Ветка препроцессора — #else
132         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
133           Записывает в r_.values[i] значение a_.values[i] & ~b_.values[i]
137     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2099211"></a>

## simde_vbic_u8

Source/ThirdParty/simde/include/simde/arm/neon/bic.h, строка 147 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vbic_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST · строки 147–166

```
148 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
149   Возвращает vbic_u8(a, b)
150   Ветка препроцессора — #else
151     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b), r_;
156     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
157       Записывает в r_.m64 значение _mm_andnot_si64(b_.m64, a_.m64)
158       Ветка препроцессора — #else
159         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
160           Записывает в r_.values[i] значение a_.values[i] & ~b_.values[i]
164     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099212"></a>

## simde_vbic_u16

Source/ThirdParty/simde/include/simde/arm/neon/bic.h, строка 174 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vbic_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST · строки 174–193

```
175 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
176   Возвращает vbic_u16(a, b)
177   Ветка препроцессора — #else
178     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b), r_;
183     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
184       Записывает в r_.m64 значение _mm_andnot_si64(b_.m64, a_.m64)
185       Ветка препроцессора — #else
186         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
187           Записывает в r_.values[i] значение a_.values[i] & ~b_.values[i]
191     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099213"></a>

## simde_vbic_u32

Source/ThirdParty/simde/include/simde/arm/neon/bic.h, строка 201 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vbic_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST · строки 201–220

```
202 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
203   Возвращает vbic_u32(a, b)
204   Ветка препроцессора — #else
205     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b), r_;
210     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
211       Записывает в r_.m64 значение _mm_andnot_si64(b_.m64, a_.m64)
212       Ветка препроцессора — #else
213         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
214           Записывает в r_.values[i] значение a_.values[i] & ~b_.values[i]
218     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099214"></a>

## simde_vbic_u64

Source/ThirdParty/simde/include/simde/arm/neon/bic.h, строка 228 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vbic_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST · строки 228–247

```
229 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
230   Возвращает vbic_u64(a, b)
231   Ветка препроцессора — #else
232     Объявляет — simde_uint64x1_private a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b), r_;
237     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
238       Записывает в r_.m64 значение _mm_andnot_si64(b_.m64, a_.m64)
239       Ветка препроцессора — #else
240         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
241           Записывает в r_.values[i] значение a_.values[i] & ~b_.values[i]
245     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099215"></a>

## simde_vbicq_s8

Source/ThirdParty/simde/include/simde/arm/neon/bic.h, строка 255 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vbicq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST · строки 255–278

```
256 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
257   Возвращает vbicq_s8(a, b)
258   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
259     Возвращает vec_andc(a, b)
260     Ветка препроцессора — #else
261       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b), r_;
266       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
267         Записывает в r_.m128i значение _mm_andnot_si128(b_.m128i, a_.m128i)
268         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
269           Записывает в r_.v128 значение wasm_v128_andnot(a_.v128, b_.v128)
270           Ветка препроцессора — #else
271             Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
272               Записывает в r_.values[i] значение a_.values[i] & ~b_.values[i]
276       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2099216"></a>

## simde_vbicq_s16

Source/ThirdParty/simde/include/simde/arm/neon/bic.h, строка 286 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vbicq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST · строки 286–309

```
287 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
288   Возвращает vbicq_s16(a, b)
289   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
290     Возвращает vec_andc(a, b)
291     Ветка препроцессора — #else
292       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b), r_;
297       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
298         Записывает в r_.m128i значение _mm_andnot_si128(b_.m128i, a_.m128i)
299         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
300           Записывает в r_.v128 значение wasm_v128_andnot(a_.v128, b_.v128)
301           Ветка препроцессора — #else
302             Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
303               Записывает в r_.values[i] значение a_.values[i] & ~b_.values[i]
307       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2099217"></a>

## simde_vbicq_s32

Source/ThirdParty/simde/include/simde/arm/neon/bic.h, строка 317 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vbicq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST · строки 317–340

```
318 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
319   Возвращает vbicq_s32(a, b)
320   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
321     Возвращает vec_andc(a, b)
322     Ветка препроцессора — #else
323       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b), r_;
328       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
329         Записывает в r_.m128i значение _mm_andnot_si128(b_.m128i, a_.m128i)
330         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
331           Записывает в r_.v128 значение wasm_v128_andnot(a_.v128, b_.v128)
332           Ветка препроцессора — #else
333             Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
334               Записывает в r_.values[i] значение a_.values[i] & ~b_.values[i]
338       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099218"></a>

## simde_vbicq_s64

Source/ThirdParty/simde/include/simde/arm/neon/bic.h, строка 348 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vbicq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST · строки 348–371

```
349 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
350   Возвращает vbicq_s64(a, b)
351   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
352     Возвращает vec_andc(a, b)
353     Ветка препроцессора — #else
354       Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b), r_;
359       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
360         Записывает в r_.m128i значение _mm_andnot_si128(b_.m128i, a_.m128i)
361         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
362           Записывает в r_.v128 значение wasm_v128_andnot(a_.v128, b_.v128)
363           Ветка препроцессора — #else
364             Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
365               Записывает в r_.values[i] значение a_.values[i] & ~b_.values[i]
369       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2099219"></a>

## simde_vbicq_u8

Source/ThirdParty/simde/include/simde/arm/neon/bic.h, строка 379 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vbicq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST · строки 379–402

```
380 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
381   Возвращает vbicq_u8(a, b)
382   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
383     Возвращает vec_andc(a, b)
384     Ветка препроцессора — #else
385       Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b), r_;
390       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
391         Записывает в r_.m128i значение _mm_andnot_si128(b_.m128i, a_.m128i)
392         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
393           Записывает в r_.v128 значение wasm_v128_andnot(a_.v128, b_.v128)
394           Ветка препроцессора — #else
395             Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
396               Записывает в r_.values[i] значение a_.values[i] & ~b_.values[i]
400       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099220"></a>

## simde_vbicq_u16

Source/ThirdParty/simde/include/simde/arm/neon/bic.h, строка 410 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vbicq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST · строки 410–433

```
411 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
412   Возвращает vbicq_u16(a, b)
413   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
414     Возвращает vec_andc(a, b)
415     Ветка препроцессора — #else
416       Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b), r_;
421       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
422         Записывает в r_.m128i значение _mm_andnot_si128(b_.m128i, a_.m128i)
423         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
424           Записывает в r_.v128 значение wasm_v128_andnot(a_.v128, b_.v128)
425           Ветка препроцессора — #else
426             Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
427               Записывает в r_.values[i] значение a_.values[i] & ~b_.values[i]
431       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099221"></a>

## simde_vbicq_u32

Source/ThirdParty/simde/include/simde/arm/neon/bic.h, строка 441 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vbicq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST · строки 441–464

```
442 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
443   Возвращает vbicq_u32(a, b)
444   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
445     Возвращает vec_andc(a, b)
446     Ветка препроцессора — #else
447       Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b), r_;
452       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
453         Записывает в r_.m128i значение _mm_andnot_si128(b_.m128i, a_.m128i)
454         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
455           Записывает в r_.v128 значение wasm_v128_andnot(a_.v128, b_.v128)
456           Ветка препроцессора — #else
457             Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
458               Записывает в r_.values[i] значение a_.values[i] & ~b_.values[i]
462       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099222"></a>

## simde_vbicq_u64

Source/ThirdParty/simde/include/simde/arm/neon/bic.h, строка 472 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vbicq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST · строки 472–495

```
473 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
474   Возвращает vbicq_u64(a, b)
475   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
476     Возвращает vec_andc(a, b)
477     Ветка препроцессора — #else
478       Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b), r_;
483       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
484         Записывает в r_.m128i значение _mm_andnot_si128(b_.m128i, a_.m128i)
485         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
486           Записывает в r_.v128 значение wasm_v128_andnot(a_.v128, b_.v128)
487           Ветка препроцессора — #else
488             Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
489               Записывает в r_.values[i] значение a_.values[i] & ~b_.values[i]
493       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099223"></a>

## simde_vbsl_f16

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 42 · function

```
simde_vbsl_f16(simde_uint16x4_t a,simde_float16x4_t b,simde_float16x4_t c)
```

AST с фрагментами · строки 42–63

```
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
44   Возвращает vbsl_f16(a, b, c)
45   Ветка препроцессора — #else
46     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(simde_vreinterpret_u16_f16(b)), c_ = simde_uint16x4_to_private(simde_vreinterpret_u16_f16(c));
52     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
53       Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
54       Ветка препроцессора — #else
55         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
56         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
56         Фрагмент с неоднозначным синтаксисом — i++)
57         Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
61     Возвращает simde_vreinterpret_f16_u16(simde_uint16x4_from_private(r_))
```

<a id="sym-2099224"></a>

## simde_vbsl_f32

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vbsl_f32(simde_uint32x2_t a,simde_float32x2_t b,simde_float32x2_t c)
```

AST с фрагментами · строки 71–92

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
73   Возвращает vbsl_f32(a, b, c)
74   Ветка препроцессора — #else
75     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(simde_vreinterpret_u32_f32(b)), c_ = simde_uint32x2_to_private(simde_vreinterpret_u32_f32(c));
81     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
82       Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
83       Ветка препроцессора — #else
84         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
85         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
85         Фрагмент с неоднозначным синтаксисом — i++)
86         Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
90     Возвращает simde_vreinterpret_f32_u32(simde_uint32x2_from_private(r_))
```

<a id="sym-2099225"></a>

## simde_vbsl_f64

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 100 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vbsl_f64(simde_uint64x1_t a,simde_float64x1_t b,simde_float64x1_t c)
```

AST с фрагментами · строки 100–121

```
101 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
102   Возвращает vbsl_f64(a, b, c)
103   Ветка препроцессора — #else
104     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(simde_vreinterpret_u64_f64(b)), c_ = simde_uint64x1_to_private(simde_vreinterpret_u64_f64(c));
110     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
111       Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
112       Ветка препроцессора — #else
113         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
114         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
114         Фрагмент с неоднозначным синтаксисом — i++)
115         Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
119     Возвращает simde_vreinterpret_f64_u64(simde_uint64x1_from_private(r_))
```

<a id="sym-2099226"></a>

## simde_vbsl_s8

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 129 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vbsl_s8(simde_uint8x8_t a,simde_int8x8_t b,simde_int8x8_t c)
```

AST с фрагментами · строки 129–150

```
130 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
131   Возвращает vbsl_s8(a, b, c)
132   Ветка препроцессора — #else
133     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(simde_vreinterpret_u8_s8(b)), c_ = simde_uint8x8_to_private(simde_vreinterpret_u8_s8(c));
139     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
140       Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
141       Ветка препроцессора — #else
142         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
143         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
143         Фрагмент с неоднозначным синтаксисом — i++)
144         Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
148     Возвращает simde_vreinterpret_s8_u8(simde_uint8x8_from_private(r_))
```

<a id="sym-2099227"></a>

## simde_vbsl_s16

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 158 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vbsl_s16(simde_uint16x4_t a,simde_int16x4_t b,simde_int16x4_t c)
```

AST с фрагментами · строки 158–179

```
159 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
160   Возвращает vbsl_s16(a, b, c)
161   Ветка препроцессора — #else
162     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(simde_vreinterpret_u16_s16(b)), c_ = simde_uint16x4_to_private(simde_vreinterpret_u16_s16(c));
168     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
169       Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
170       Ветка препроцессора — #else
171         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
172         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
172         Фрагмент с неоднозначным синтаксисом — i++)
173         Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
177     Возвращает simde_vreinterpret_s16_u16(simde_uint16x4_from_private(r_))
```

<a id="sym-2099228"></a>

## simde_vbsl_s32

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 187 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vbsl_s32(simde_uint32x2_t a,simde_int32x2_t b,simde_int32x2_t c)
```

AST с фрагментами · строки 187–208

```
188 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
189   Возвращает vbsl_s32(a, b, c)
190   Ветка препроцессора — #else
191     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(simde_vreinterpret_u32_s32(b)), c_ = simde_uint32x2_to_private(simde_vreinterpret_u32_s32(c));
197     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
198       Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
199       Ветка препроцессора — #else
200         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
201         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
201         Фрагмент с неоднозначным синтаксисом — i++)
202         Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
206     Возвращает simde_vreinterpret_s32_u32(simde_uint32x2_from_private(r_))
```

<a id="sym-2099229"></a>

## simde_vbsl_s64

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 216 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vbsl_s64(simde_uint64x1_t a,simde_int64x1_t b,simde_int64x1_t c)
```

AST с фрагментами · строки 216–237

```
217 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
218   Возвращает vbsl_s64(a, b, c)
219   Ветка препроцессора — #else
220     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(simde_vreinterpret_u64_s64(b)), c_ = simde_uint64x1_to_private(simde_vreinterpret_u64_s64(c));
226     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
227       Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
228       Ветка препроцессора — #else
229         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
230         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
230         Фрагмент с неоднозначным синтаксисом — i++)
231         Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
235     Возвращает simde_vreinterpret_s64_u64(simde_uint64x1_from_private(r_))
```

<a id="sym-2099230"></a>

## simde_vbsl_u8

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 245 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vbsl_u8(simde_uint8x8_t a,simde_uint8x8_t b,simde_uint8x8_t c)
```

AST с фрагментами · строки 245–266

```
246 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
247   Возвращает vbsl_u8(a, b, c)
248   Ветка препроцессора — #else
249     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b), c_ = simde_uint8x8_to_private(c);
255     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
256       Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
257       Ветка препроцессора — #else
258         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
259         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
259         Фрагмент с неоднозначным синтаксисом — i++)
260         Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
264     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099231"></a>

## simde_vbsl_u16

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 274 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vbsl_u16(simde_uint16x4_t a,simde_uint16x4_t b,simde_uint16x4_t c)
```

AST с фрагментами · строки 274–295

```
275 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
276   Возвращает vbsl_u16(a, b, c)
277   Ветка препроцессора — #else
278     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b), c_ = simde_uint16x4_to_private(c);
284     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
285       Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
286       Ветка препроцессора — #else
287         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
288         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
288         Фрагмент с неоднозначным синтаксисом — i++)
289         Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
293     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099232"></a>

## simde_vbsl_u32

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 303 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vbsl_u32(simde_uint32x2_t a,simde_uint32x2_t b,simde_uint32x2_t c)
```

AST с фрагментами · строки 303–324

```
304 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
305   Возвращает vbsl_u32(a, b, c)
306   Ветка препроцессора — #else
307     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b), c_ = simde_uint32x2_to_private(c);
313     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
314       Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
315       Ветка препроцессора — #else
316         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
317         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
317         Фрагмент с неоднозначным синтаксисом — i++)
318         Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
322     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099233"></a>

## simde_vbsl_u64

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 332 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vbsl_u64(simde_uint64x1_t a,simde_uint64x1_t b,simde_uint64x1_t c)
```

AST с фрагментами · строки 332–353

```
333 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
334   Возвращает vbsl_u64(a, b, c)
335   Ветка препроцессора — #else
336     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b), c_ = simde_uint64x1_to_private(c);
342     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
343       Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
344       Ветка препроцессора — #else
345         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
346         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
346         Фрагмент с неоднозначным синтаксисом — i++)
347         Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
351     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099234"></a>

## simde_vbslq_f16

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 361 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float16x8_t simde_vbslq_f16(simde_uint16x8_t a,simde_float16x8_t b,simde_float16x8_t c)
```

AST с фрагментами · строки 361–382

```
362 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
363   Возвращает vbslq_f16(a, b, c)
364   Ветка препроцессора — #else
365     Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(simde_vreinterpretq_u16_f16(b)), c_ = simde_uint16x8_to_private(simde_vreinterpretq_u16_f16(c));
371     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
372       Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
373       Ветка препроцессора — #else
374         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
375         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
375         Фрагмент с неоднозначным синтаксисом — i++)
376         Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
380     Возвращает simde_vreinterpretq_f16_u16(simde_uint16x8_from_private(r_))
```

<a id="sym-2099235"></a>

## simde_vbslq_f32

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 390 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vbslq_f32(simde_uint32x4_t a,simde_float32x4_t b,simde_float32x4_t c)
```

AST с фрагментами · строки 390–417

```
391 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
392   Возвращает vbslq_f32(a, b, c)
393   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_14_NATIVE)
394     Возвращает vec_sel(c, b, a)
395     Ветка препроцессора — #else
396       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(simde_vreinterpretq_u32_f32(b)), c_ = simde_uint32x4_to_private(simde_vreinterpretq_u32_f32(c));
402       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
403         Записывает в r_.v128 значение wasm_v128_bitselect(b_.v128, c_.v128, a_.v128)
404         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE)
405           Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, b_.m128i, c_.m128i, 0xca)
406           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
407             Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
408             Ветка препроцессора — #else
409               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
410               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
410               Фрагмент с неоднозначным синтаксисом — i++)
411               Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
415       Возвращает simde_vreinterpretq_f32_u32(simde_uint32x4_from_private(r_))
```

<a id="sym-2099236"></a>

## simde_vbslq_f64

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 426 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vbslq_f64(simde_uint64x2_t a,simde_float64x2_t b,simde_float64x2_t c)
```

AST с фрагментами · строки 426–453

```
427 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
428   Возвращает vbslq_f64(a, b, c)
429   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
430     Возвращает vec_sel(c, b, a)
431     Ветка препроцессора — #else
432       Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(simde_vreinterpretq_u64_f64(b)), c_ = simde_uint64x2_to_private(simde_vreinterpretq_u64_f64(c));
438       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
439         Записывает в r_.v128 значение wasm_v128_bitselect(b_.v128, c_.v128, a_.v128)
440         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE)
441           Записывает в r_.m128i значение _mm_ternarylogic_epi64(a_.m128i, b_.m128i, c_.m128i, 0xca)
442           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
443             Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
444             Ветка препроцессора — #else
445               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
446               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
446               Фрагмент с неоднозначным синтаксисом — i++)
447               Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
451       Возвращает simde_vreinterpretq_f64_u64(simde_uint64x2_from_private(r_))
```

<a id="sym-2099237"></a>

## simde_vbslq_s8

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 461 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vbslq_s8(simde_uint8x16_t a,simde_int8x16_t b,simde_int8x16_t c)
```

AST с фрагментами · строки 461–488

```
462 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
463   Возвращает vbslq_s8(a, b, c)
464   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
465     Возвращает vec_sel(c, b, a)
466     Ветка препроцессора — #else
467       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(simde_vreinterpretq_u8_s8(b)), c_ = simde_uint8x16_to_private(simde_vreinterpretq_u8_s8(c));
473       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
474         Записывает в r_.v128 значение wasm_v128_bitselect(b_.v128, c_.v128, a_.v128)
475         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE)
476           Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, b_.m128i, c_.m128i, 0xca)
477           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
478             Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
479             Ветка препроцессора — #else
480               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
481               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
481               Фрагмент с неоднозначным синтаксисом — i++)
482               Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
486       Возвращает simde_vreinterpretq_s8_u8(simde_uint8x16_from_private(r_))
```

<a id="sym-2099238"></a>

## simde_vbslq_s16

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 496 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vbslq_s16(simde_uint16x8_t a,simde_int16x8_t b,simde_int16x8_t c)
```

AST с фрагментами · строки 496–523

```
497 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
498   Возвращает vbslq_s16(a, b, c)
499   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
500     Возвращает vec_sel(c, b, a)
501     Ветка препроцессора — #else
502       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(simde_vreinterpretq_u16_s16(b)), c_ = simde_uint16x8_to_private(simde_vreinterpretq_u16_s16(c));
508       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
509         Записывает в r_.v128 значение wasm_v128_bitselect(b_.v128, c_.v128, a_.v128)
510         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE)
511           Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, b_.m128i, c_.m128i, 0xca)
512           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
513             Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
514             Ветка препроцессора — #else
515               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
516               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
516               Фрагмент с неоднозначным синтаксисом — i++)
517               Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
521       Возвращает simde_vreinterpretq_s16_u16(simde_uint16x8_from_private(r_))
```

<a id="sym-2099239"></a>

## simde_vbslq_s32

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 531 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vbslq_s32(simde_uint32x4_t a,simde_int32x4_t b,simde_int32x4_t c)
```

AST с фрагментами · строки 531–558

```
532 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
533   Возвращает vbslq_s32(a, b, c)
534   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
535     Возвращает vec_sel(c, b, a)
536     Ветка препроцессора — #else
537       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(simde_vreinterpretq_u32_s32(b)), c_ = simde_uint32x4_to_private(simde_vreinterpretq_u32_s32(c));
543       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
544         Записывает в r_.v128 значение wasm_v128_bitselect(b_.v128, c_.v128, a_.v128)
545         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE)
546           Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, b_.m128i, c_.m128i, 0xca)
547           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
548             Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
549             Ветка препроцессора — #else
550               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
551               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
551               Фрагмент с неоднозначным синтаксисом — i++)
552               Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
556       Возвращает simde_vreinterpretq_s32_u32(simde_uint32x4_from_private(r_))
```

<a id="sym-2099240"></a>

## simde_vbslq_s64

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 566 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vbslq_s64(simde_uint64x2_t a,simde_int64x2_t b,simde_int64x2_t c)
```

AST с фрагментами · строки 566–605

```
567 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
568   Возвращает vbslq_s64(a, b, c)
569   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
570     Возвращает simde_vreinterpretq_s64_s32( simde_vbslq_s32( simde_vreinterpretq_u32_u64(a), simde_vreinterpretq_s32_s64(b), simde_vreinterpretq_s32_s64(c) ) )
578     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
579       Возвращает vec_sel( HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed long long), c), HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed long long), b), HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), a))
583       Ветка препроцессора — #else
584         Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(simde_vreinterpretq_u64_s64(b)), c_ = simde_uint64x2_to_private(simde_vreinterpretq_u64_s64(c));
590         Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
591           Записывает в r_.v128 значение wasm_v128_bitselect(b_.v128, c_.v128, a_.v128)
592           Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE)
593             Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, b_.m128i, c_.m128i, 0xca)
594             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
595               Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
596               Ветка препроцессора — #else
597                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
598                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
598                 Фрагмент с неоднозначным синтаксисом — i++)
599                 Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
603         Возвращает simde_vreinterpretq_s64_u64(simde_uint64x2_from_private(r_))
```

<a id="sym-2099241"></a>

## simde_vbslq_u8

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 613 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vbslq_u8(simde_uint8x16_t a,simde_uint8x16_t b,simde_uint8x16_t c)
```

AST с фрагментами · строки 613–640

```
614 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
615   Возвращает vbslq_u8(a, b, c)
616   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
617     Возвращает vec_sel(c, b, a)
618     Ветка препроцессора — #else
619       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b), c_ = simde_uint8x16_to_private(c);
625       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
626         Записывает в r_.v128 значение wasm_v128_bitselect(b_.v128, c_.v128, a_.v128)
627         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE)
628           Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, b_.m128i, c_.m128i, 0xca)
629           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
630             Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
631             Ветка препроцессора — #else
632               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
633               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
633               Фрагмент с неоднозначным синтаксисом — i++)
634               Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
638       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099242"></a>

## simde_vbslq_u16

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 648 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vbslq_u16(simde_uint16x8_t a,simde_uint16x8_t b,simde_uint16x8_t c)
```

AST с фрагментами · строки 648–675

```
649 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
650   Возвращает vbslq_u16(a, b, c)
651   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
652     Возвращает vec_sel(c, b, a)
653     Ветка препроцессора — #else
654       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b), c_ = simde_uint16x8_to_private(c);
660       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
661         Записывает в r_.v128 значение wasm_v128_bitselect(b_.v128, c_.v128, a_.v128)
662         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE)
663           Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, b_.m128i, c_.m128i, 0xca)
664           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
665             Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
666             Ветка препроцессора — #else
667               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
668               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
668               Фрагмент с неоднозначным синтаксисом — i++)
669               Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
673       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099243"></a>

## simde_vbslq_u32

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 683 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vbslq_u32(simde_uint32x4_t a,simde_uint32x4_t b,simde_uint32x4_t c)
```

AST с фрагментами · строки 683–710

```
684 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
685   Возвращает vbslq_u32(a, b, c)
686   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
687     Возвращает vec_sel(c, b, a)
688     Ветка препроцессора — #else
689       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b), c_ = simde_uint32x4_to_private(c);
695       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
696         Записывает в r_.v128 значение wasm_v128_bitselect(b_.v128, c_.v128, a_.v128)
697         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE)
698           Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, b_.m128i, c_.m128i, 0xca)
699           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
700             Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
701             Ветка препроцессора — #else
702               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
703               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
703               Фрагмент с неоднозначным синтаксисом — i++)
704               Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
708       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099244"></a>

## simde_vbslq_u64

Source/ThirdParty/simde/include/simde/arm/neon/bsl.h, строка 718 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vbslq_u64(simde_uint64x2_t a,simde_uint64x2_t b,simde_uint64x2_t c)
```

AST с фрагментами · строки 718–752

```
719 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
720   Возвращает vbslq_u64(a, b, c)
721   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
722     Возвращает simde_vreinterpretq_u64_u32( simde_vbslq_u32( simde_vreinterpretq_u32_u64(a), simde_vreinterpretq_u32_u64(b), simde_vreinterpretq_u32_u64(c) ) )
730     Ветка препроцессора — #else
731       Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b), c_ = simde_uint64x2_to_private(c);
737       Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
738         Записывает в r_.v128 значение wasm_v128_bitselect(b_.v128, c_.v128, a_.v128)
739         Ветка препроцессора — #elif defined(SIMDE_X86_AVX512VL_NATIVE)
740           Записывает в r_.m128i значение _mm_ternarylogic_epi32(a_.m128i, b_.m128i, c_.m128i, 0xca)
741           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
742             Записывает в r_.values значение c_.values ^ ((b_.values ^ c_.values) & a_.values)
743             Ветка препроцессора — #else
744               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
745               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
745               Фрагмент с неоднозначным синтаксисом — i++)
746               Записывает в r_.values[i] значение (b_.values[i] & a_.values[i]) | (c_.values[i] & ~a_.values[i])
750       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099245"></a>

## simde_vcageh_f16

Source/ThirdParty/simde/include/simde/arm/neon/cage.h, строка 41 · function

```
simde_vcageh_f16(simde_float16_t a,simde_float16_t b)
```

AST · строки 41–49

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
43   Возвращает vcageh_f16(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde_float32_t a_ = simde_float16_to_float32(a);
46     Объявляет — simde_float32_t b_ = simde_float16_to_float32(b);
47     Возвращает (simde_math_fabsf(a_) >= simde_math_fabsf(b_)) ? UINT16_MAX : UINT16_C(0)
```

<a id="sym-2099246"></a>

## simde_vcages_f32

Source/ThirdParty/simde/include/simde/arm/neon/cage.h, строка 57 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vcages_f32(simde_float32_t a,simde_float32_t b)
```

AST · строки 57–63

```
58 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
59   Возвращает vcages_f32(a, b)
60   Ветка препроцессора — #else
61     Возвращает (simde_math_fabsf(a) >= simde_math_fabsf(b)) ? ~UINT32_C(0) : UINT32_C(0)
```

<a id="sym-2099247"></a>

## simde_vcaged_f64

Source/ThirdParty/simde/include/simde/arm/neon/cage.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vcaged_f64(simde_float64_t a,simde_float64_t b)
```

AST · строки 71–77

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
73   Возвращает vcaged_f64(a, b)
74   Ветка препроцессора — #else
75     Возвращает (simde_math_fabs(a) >= simde_math_fabs(b)) ? ~UINT64_C(0) : UINT64_C(0)
```

<a id="sym-2099248"></a>

## simde_vcage_f16

Source/ThirdParty/simde/include/simde/arm/neon/cage.h, строка 85 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vcage_f16(simde_float16x4_t a,simde_float16x4_t b)
```

AST с фрагментами · строки 85–101

```
86 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
87   Возвращает vcage_f16(a, b)
88   Ветка препроцессора — #else
89     Объявляет — simde_float16x4_private a_ = simde_float16x4_to_private(a), b_ = simde_float16x4_to_private(b);
92     Объявляет — simde_uint16x4_private r_;
94     Объявляет — SIMDE_VECTORIZE for(size_t i = 0 ;
95     Операция — i < (sizeof(r_) / sizeof(r_.values[0]))
95     Фрагмент с неоднозначным синтаксисом — i++)
96     Записывает в r_.values[i] значение simde_vcageh_f16(a_.values[i], b_.values[i])
99     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099249"></a>

## simde_vcage_f32

Source/ThirdParty/simde/include/simde/arm/neon/cage.h, строка 109 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcage_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST · строки 109–115

```
110 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
111   Возвращает vcage_f32(a, b)
112   Ветка препроцессора — #else
113     Возвращает simde_vcge_f32(simde_vabs_f32(a), simde_vabs_f32(b))
```

<a id="sym-2099250"></a>

## simde_vcage_f64

Source/ThirdParty/simde/include/simde/arm/neon/cage.h, строка 123 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcage_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST · строки 123–129

```
124 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
125   Возвращает vcage_f64(a, b)
126   Ветка препроцессора — #else
127     Возвращает simde_vcge_f64(simde_vabs_f64(a), simde_vabs_f64(b))
```

<a id="sym-2099251"></a>

## simde_vcageq_f16

Source/ThirdParty/simde/include/simde/arm/neon/cage.h, строка 137 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vcageq_f16(simde_float16x8_t a,simde_float16x8_t b)
```

AST с фрагментами · строки 137–152

```
138 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
139   Возвращает vcageq_f16(a, b)
140   Ветка препроцессора — #else
141     Объявляет — simde_float16x8_private a_ = simde_float16x8_to_private(a), b_ = simde_float16x8_to_private(b);
144     Объявляет — simde_uint16x8_private r_;
146     Объявляет — SIMDE_VECTORIZE for(size_t i = 0 ;
147     Операция — i < (sizeof(r_) / sizeof(r_.values[0]))
147     Фрагмент с неоднозначным синтаксисом — i++)
148     Записывает в r_.values[i] значение simde_vcageh_f16(a_.values[i], b_.values[i])
150     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099252"></a>

## simde_vcageq_f32

Source/ThirdParty/simde/include/simde/arm/neon/cage.h, строка 160 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcageq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST · строки 160–166

```
161 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
162   Возвращает vcageq_f32(a, b)
163   Ветка препроцессора — #else
164     Возвращает simde_vcgeq_f32(simde_vabsq_f32(a), simde_vabsq_f32(b))
```

<a id="sym-2099253"></a>

## simde_vcageq_f64

Source/ThirdParty/simde/include/simde/arm/neon/cage.h, строка 174 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcageq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST · строки 174–180

```
175 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
176   Возвращает vcageq_f64(a, b)
177   Ветка препроцессора — #else
178     Возвращает simde_vcgeq_f64(simde_vabsq_f64(a), simde_vabsq_f64(b))
```

<a id="sym-2099254"></a>

## simde_vcagth_f16

Source/ThirdParty/simde/include/simde/arm/neon/cagt.h, строка 41 · function

```
simde_vcagth_f16(simde_float16_t a,simde_float16_t b)
```

AST · строки 41–50

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
43   Возвращает vcagth_f16(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde_float32_t af = simde_float16_to_float32(a), bf = simde_float16_to_float32(b);
48     Возвращает (simde_math_fabsf(af) > simde_math_fabsf(bf)) ? UINT16_MAX : UINT16_C(0)
```

<a id="sym-2099255"></a>

## simde_vcagts_f32

Source/ThirdParty/simde/include/simde/arm/neon/cagt.h, строка 58 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vcagts_f32(simde_float32_t a,simde_float32_t b)
```

AST · строки 58–64

```
59 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
60   Возвращает vcagts_f32(a, b)
61   Ветка препроцессора — #else
62     Возвращает (simde_math_fabsf(a) > simde_math_fabsf(b)) ? ~UINT32_C(0) : UINT32_C(0)
```

<a id="sym-2099256"></a>

## simde_vcagtd_f64

Source/ThirdParty/simde/include/simde/arm/neon/cagt.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vcagtd_f64(simde_float64_t a,simde_float64_t b)
```

AST · строки 72–78

```
73 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
74   Возвращает vcagtd_f64(a, b)
75   Ветка препроцессора — #else
76     Возвращает (simde_math_fabs(a) > simde_math_fabs(b)) ? ~UINT64_C(0) : UINT64_C(0)
```

<a id="sym-2099257"></a>

## simde_vcagt_f16

Source/ThirdParty/simde/include/simde/arm/neon/cagt.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vcagt_f16(simde_float16x4_t a,simde_float16x4_t b)
```

AST с фрагментами · строки 86–101

```
87 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
88   Возвращает vcagt_f16(a, b)
89   Ветка препроцессора — #else
90     Объявляет — simde_uint16x4_private r_;
91     Объявляет — simde_float16x4_private a_ = simde_float16x4_to_private(a), b_ = simde_float16x4_to_private(b);
94     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
95     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
95     Фрагмент с неоднозначным синтаксисом — i++)
96     Записывает в r_.values[i] значение simde_vcagth_f16(a_.values[i], b_.values[i])
99     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099258"></a>

## simde_vcagt_f32

Source/ThirdParty/simde/include/simde/arm/neon/cagt.h, строка 109 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcagt_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST · строки 109–115

```
110 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
111   Возвращает vcagt_f32(a, b)
112   Ветка препроцессора — #else
113     Возвращает simde_vcgt_f32(simde_vabs_f32(a), simde_vabs_f32(b))
```

<a id="sym-2099259"></a>

## simde_vcagt_f64

Source/ThirdParty/simde/include/simde/arm/neon/cagt.h, строка 123 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcagt_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST · строки 123–129

```
124 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
125   Возвращает vcagt_f64(a, b)
126   Ветка препроцессора — #else
127     Возвращает simde_vcgt_f64(simde_vabs_f64(a), simde_vabs_f64(b))
```

<a id="sym-2099260"></a>

## simde_vcagtq_f16

Source/ThirdParty/simde/include/simde/arm/neon/cagt.h, строка 137 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vcagtq_f16(simde_float16x8_t a,simde_float16x8_t b)
```

AST с фрагментами · строки 137–152

```
138 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
139   Возвращает vcagtq_f16(a, b)
140   Ветка препроцессора — #else
141     Объявляет — simde_uint16x8_private r_;
142     Объявляет — simde_float16x8_private a_ = simde_float16x8_to_private(a), b_ = simde_float16x8_to_private(b);
145     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
146     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
146     Фрагмент с неоднозначным синтаксисом — i++)
147     Записывает в r_.values[i] значение simde_vcagth_f16(a_.values[i], b_.values[i])
150     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099261"></a>

## simde_vcagtq_f32

Source/ThirdParty/simde/include/simde/arm/neon/cagt.h, строка 160 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcagtq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST · строки 160–166

```
161 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
162   Возвращает vcagtq_f32(a, b)
163   Ветка препроцессора — #else
164     Возвращает simde_vcgtq_f32(simde_vabsq_f32(a), simde_vabsq_f32(b))
```

<a id="sym-2099262"></a>

## simde_vcagtq_f64

Source/ThirdParty/simde/include/simde/arm/neon/cagt.h, строка 174 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcagtq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST · строки 174–180

```
175 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
176   Возвращает vcagtq_f64(a, b)
177   Ветка препроцессора — #else
178     Возвращает simde_vcgtq_f64(simde_vabsq_f64(a), simde_vabsq_f64(b))
```

<a id="sym-2099263"></a>

## simde_vceqh_f16

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 38 · function

```
simde_vceqh_f16(simde_float16_t a,simde_float16_t b)
```

AST · строки 38–44

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
40   Возвращает vceqh_f16(a, b)
41   Ветка препроцессора — #else
42     Возвращает (simde_float16_to_float32(a) == simde_float16_to_float32(b)) ? UINT16_MAX : UINT16_C(0)
```

<a id="sym-2099264"></a>

## simde_vceqs_f32

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 52 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vceqs_f32(simde_float32_t a,simde_float32_t b)
```

AST · строки 52–58

```
53 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
54   Возвращает vceqs_f32(a, b)
55   Ветка препроцессора — #else
56     Возвращает (a == b) ? ~UINT32_C(0) : UINT32_C(0)
```

<a id="sym-2099265"></a>

## simde_vceqd_f64

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 66 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vceqd_f64(simde_float64_t a,simde_float64_t b)
```

AST · строки 66–72

```
67 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
68   Возвращает vceqd_f64(a, b)
69   Ветка препроцессора — #else
70     Возвращает (a == b) ? ~UINT64_C(0) : UINT64_C(0)
```

<a id="sym-2099266"></a>

## simde_vceqd_s64

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 80 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vceqd_s64(int64_t a,int64_t b)
```

AST с фрагментами · строки 80–86

```
81 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
82   Возвращает HEDLEY_STATIC_CAST(uint64_t, vceqd_s64(a, b))
83   Ветка препроцессора — #else
84     Возвращает (a == b) ? ~UINT64_C(0) : UINT64_C(0)
```

<a id="sym-2099267"></a>

## simde_vceqd_u64

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 94 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vceqd_u64(uint64_t a,uint64_t b)
```

AST · строки 94–100

```
95 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
96   Возвращает vceqd_u64(a, b)
97   Ветка препроцессора — #else
98     Возвращает (a == b) ? ~UINT64_C(0) : UINT64_C(0)
```

<a id="sym-2099268"></a>

## simde_vceq_f16

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 108 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vceq_f16(simde_float16x4_t a,simde_float16x4_t b)
```

AST с фрагментами · строки 108–123

```
109 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
110   Возвращает vceq_f16(a, b)
111   Ветка препроцессора — #else
112     Объявляет — simde_uint16x4_private r_;
113     Объявляет — simde_float16x4_private a_ = simde_float16x4_to_private(a), b_ = simde_float16x4_to_private(b);
117     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
118     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
118     Фрагмент с неоднозначным синтаксисом — i++)
119     Записывает в r_.values[i] значение simde_vceqh_f16(a_.values[i], b_.values[i])
121     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099269"></a>

## simde_vceq_f32

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 131 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vceq_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 131–151

```
132 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
133   Возвращает vceq_f32(a, b)
134   Ветка препроцессора — #else
135     Объявляет — simde_uint32x2_private r_;
136     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
140     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
141       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
142       Ветка препроцессора — #else
143         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
144         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
144         Фрагмент с неоднозначным синтаксисом — i++)
145         Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT32_C(0) : UINT32_C(0)
149     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099270"></a>

## simde_vceq_f64

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 159 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vceq_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST с фрагментами · строки 159–179

```
160 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
161   Возвращает vceq_f64(a, b)
162   Ветка препроцессора — #else
163     Объявляет — simde_uint64x1_private r_;
164     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a), b_ = simde_float64x1_to_private(b);
168     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
169       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
170       Ветка препроцессора — #else
171         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
172         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
172         Фрагмент с неоднозначным синтаксисом — i++)
173         Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT64_C(0) : UINT64_C(0)
177     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099271"></a>

## simde_vceq_s8

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 187 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vceq_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 187–209

```
188 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
189   Возвращает vceq_s8(a, b)
190   Ветка препроцессора — #else
191     Объявляет — simde_uint8x8_private r_;
192     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
196     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
197       Записывает в r_.m64 значение _mm_cmpeq_pi8(a_.m64, b_.m64)
198       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
199         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
200         Ветка препроцессора — #else
201           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
202           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
202           Фрагмент с неоднозначным синтаксисом — i++)
203           Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT8_C(0) : UINT8_C(0)
207     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099272"></a>

## simde_vceq_s16

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 217 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vceq_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 217–239

```
218 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
219   Возвращает vceq_s16(a, b)
220   Ветка препроцессора — #else
221     Объявляет — simde_uint16x4_private r_;
222     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
226     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
227       Записывает в r_.m64 значение _mm_cmpeq_pi16(a_.m64, b_.m64)
228       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
229         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
230         Ветка препроцессора — #else
231           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
232           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
232           Фрагмент с неоднозначным синтаксисом — i++)
233           Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT16_C(0) : UINT16_C(0)
237     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099273"></a>

## simde_vceq_s32

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 247 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vceq_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 247–269

```
248 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
249   Возвращает vceq_s32(a, b)
250   Ветка препроцессора — #else
251     Объявляет — simde_uint32x2_private r_;
252     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
256     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
257       Записывает в r_.m64 значение _mm_cmpeq_pi32(a_.m64, b_.m64)
258       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
259         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
260         Ветка препроцессора — #else
261           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
262           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
262           Фрагмент с неоднозначным синтаксисом — i++)
263           Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT32_C(0) : UINT32_C(0)
267     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099274"></a>

## simde_vceq_s64

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 277 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vceq_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 277–297

```
278 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
279   Возвращает vceq_s64(a, b)
280   Ветка препроцессора — #else
281     Объявляет — simde_uint64x1_private r_;
282     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
286     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
287       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
288       Ветка препроцессора — #else
289         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
290         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
290         Фрагмент с неоднозначным синтаксисом — i++)
291         Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT64_C(0) : UINT64_C(0)
295     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099275"></a>

## simde_vceq_u8

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 305 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vceq_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 305–325

```
306 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
307   Возвращает vceq_u8(a, b)
308   Ветка препроцессора — #else
309     Объявляет — simde_uint8x8_private r_;
310     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
314     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
315       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
316       Ветка препроцессора — #else
317         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
318         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
318         Фрагмент с неоднозначным синтаксисом — i++)
319         Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT8_C(0) : UINT8_C(0)
323     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099276"></a>

## simde_vceq_u16

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 333 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vceq_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 333–353

```
334 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
335   Возвращает vceq_u16(a, b)
336   Ветка препроцессора — #else
337     Объявляет — simde_uint16x4_private r_;
338     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
342     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
343       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
344       Ветка препроцессора — #else
345         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
346         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
346         Фрагмент с неоднозначным синтаксисом — i++)
347         Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT16_C(0) : UINT16_C(0)
351     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099277"></a>

## simde_vceq_u32

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 361 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vceq_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 361–381

```
362 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
363   Возвращает vceq_u32(a, b)
364   Ветка препроцессора — #else
365     Объявляет — simde_uint32x2_private r_;
366     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
370     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
371       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
372       Ветка препроцессора — #else
373         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
374         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
374         Фрагмент с неоднозначным синтаксисом — i++)
375         Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT32_C(0) : UINT32_C(0)
379     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099278"></a>

## simde_vceq_u64

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 389 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vceq_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 389–409

```
390 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
391   Возвращает vceq_u64(a, b)
392   Ветка препроцессора — #else
393     Объявляет — simde_uint64x1_private r_;
394     Объявляет — simde_uint64x1_private a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b);
398     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
399       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
400       Ветка препроцессора — #else
401         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
402         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
402         Фрагмент с неоднозначным синтаксисом — i++)
403         Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT64_C(0) : UINT64_C(0)
407     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099279"></a>

## simde_vceqq_f16

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 417 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vceqq_f16(simde_float16x8_t a,simde_float16x8_t b)
```

AST с фрагментами · строки 417–433

```
418 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
419   Возвращает vceqq_f16(a, b)
420   Ветка препроцессора — #else
421     Объявляет — simde_uint16x8_private r_;
422     Объявляет — simde_float16x8_private a_ = simde_float16x8_to_private(a), b_ = simde_float16x8_to_private(b);
426     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
427     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
427     Фрагмент с неоднозначным синтаксисом — i++)
428     Записывает в r_.values[i] значение simde_vceqh_f16(a_.values[i], b_.values[i])
431     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099280"></a>

## simde_vceqq_f32

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 441 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vceqq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 441–467

```
442 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
443   Возвращает vceqq_f32(a, b)
444   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
445     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmpeq(a, b))
446     Ветка препроцессора — #else
447       Объявляет — simde_uint32x4_private r_;
448       Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
452       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
453         Записывает в r_.m128i значение _mm_castps_si128(_mm_cmpeq_ps(a_.m128, b_.m128))
454         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
455           Записывает в r_.v128 значение wasm_f32x4_eq(a_.v128, b_.v128)
456           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
457             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
458             Ветка препроцессора — #else
459               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
460               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
460               Фрагмент с неоднозначным синтаксисом — i++)
461               Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT32_C(0) : UINT32_C(0)
465       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099281"></a>

## simde_vceqq_f64

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 475 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vceqq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 475–501

```
476 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
477   Возвращает vceqq_f64(a, b)
478   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
479     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmpeq(a, b))
480     Ветка препроцессора — #else
481       Объявляет — simde_uint64x2_private r_;
482       Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
486       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
487         Записывает в r_.m128i значение _mm_castpd_si128(_mm_cmpeq_pd(a_.m128d, b_.m128d))
488         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
489           Записывает в r_.v128 значение wasm_f64x2_eq(a_.v128, b_.v128)
490           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
491             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
492             Ветка препроцессора — #else
493               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
494               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
494               Фрагмент с неоднозначным синтаксисом — i++)
495               Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT64_C(0) : UINT64_C(0)
499       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099282"></a>

## simde_vceqq_s8

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 509 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vceqq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 509–535

```
510 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
511   Возвращает vceqq_s8(a, b)
512   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
513     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_cmpeq(a, b))
514     Ветка препроцессора — #else
515       Объявляет — simde_uint8x16_private r_;
516       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
520       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
521         Записывает в r_.m128i значение _mm_cmpeq_epi8(a_.m128i, b_.m128i)
522         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
523           Записывает в r_.v128 значение wasm_i8x16_eq(a_.v128, b_.v128)
524           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
525             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
526             Ветка препроцессора — #else
527               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
528               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
528               Фрагмент с неоднозначным синтаксисом — i++)
529               Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT8_C(0) : UINT8_C(0)
533       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099283"></a>

## simde_vceqq_s16

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 543 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vceqq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 543–569

```
544 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
545   Возвращает vceqq_s16(a, b)
546   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
547     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_cmpeq(a, b))
548     Ветка препроцессора — #else
549       Объявляет — simde_uint16x8_private r_;
550       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
554       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
555         Записывает в r_.m128i значение _mm_cmpeq_epi16(a_.m128i, b_.m128i)
556         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
557           Записывает в r_.v128 значение wasm_i16x8_eq(a_.v128, b_.v128)
558           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
559             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
560             Ветка препроцессора — #else
561               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
562               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
562               Фрагмент с неоднозначным синтаксисом — i++)
563               Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT16_C(0) : UINT16_C(0)
567       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099284"></a>

## simde_vceqq_s32

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 577 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vceqq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 577–603

```
578 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
579   Возвращает vceqq_s32(a, b)
580   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
581     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmpeq(a, b))
582     Ветка препроцессора — #else
583       Объявляет — simde_uint32x4_private r_;
584       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
588       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
589         Записывает в r_.m128i значение _mm_cmpeq_epi32(a_.m128i, b_.m128i)
590         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
591           Записывает в r_.v128 значение wasm_i32x4_eq(a_.v128, b_.v128)
592           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
593             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
594             Ветка препроцессора — #else
595               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
596               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
596               Фрагмент с неоднозначным синтаксисом — i++)
597               Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT32_C(0) : UINT32_C(0)
601       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099285"></a>

## simde_vceqq_s64

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 611 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vceqq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 611–635

```
612 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
613   Возвращает vceqq_s64(a, b)
614   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
615     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmpeq(a, b))
616     Ветка препроцессора — #else
617       Объявляет — simde_uint64x2_private r_;
618       Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
622       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
623         Записывает в r_.m128i значение _mm_cmpeq_epi64(a_.m128i, b_.m128i)
624         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
625           Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
626           Ветка препроцессора — #else
627             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
628             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
628             Фрагмент с неоднозначным синтаксисом — i++)
629             Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT64_C(0) : UINT64_C(0)
633       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099286"></a>

## simde_vceqq_u8

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 643 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vceqq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 643–667

```
644 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
645   Возвращает vceqq_u8(a, b)
646   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
647     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_cmpeq(a, b))
648     Ветка препроцессора — #else
649       Объявляет — simde_uint8x16_private r_;
650       Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
654       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
655         Записывает в r_.m128i значение _mm_cmpeq_epi8(a_.m128i, b_.m128i)
656         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
657           Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
658           Ветка препроцессора — #else
659             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
660             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
660             Фрагмент с неоднозначным синтаксисом — i++)
661             Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT8_C(0) : UINT8_C(0)
665       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099287"></a>

## simde_vceqq_u16

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 675 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vceqq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 675–699

```
676 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
677   Возвращает vceqq_u16(a, b)
678   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
679     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_cmpeq(a, b))
680     Ветка препроцессора — #else
681       Объявляет — simde_uint16x8_private r_;
682       Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
686       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
687         Записывает в r_.m128i значение _mm_cmpeq_epi16(a_.m128i, b_.m128i)
688         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
689           Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
690           Ветка препроцессора — #else
691             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
692             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
692             Фрагмент с неоднозначным синтаксисом — i++)
693             Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT16_C(0) : UINT16_C(0)
697       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099288"></a>

## simde_vceqq_u32

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 707 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vceqq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 707–731

```
708 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
709   Возвращает vceqq_u32(a, b)
710   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
711     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmpeq(a, b))
712     Ветка препроцессора — #else
713       Объявляет — simde_uint32x4_private r_;
714       Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
718       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
719         Записывает в r_.m128i значение _mm_cmpeq_epi32(a_.m128i, b_.m128i)
720         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
721           Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
722           Ветка препроцессора — #else
723             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
724             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
724             Фрагмент с неоднозначным синтаксисом — i++)
725             Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT32_C(0) : UINT32_C(0)
729       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099289"></a>

## simde_vceqq_u64

Source/ThirdParty/simde/include/simde/arm/neon/ceq.h, строка 739 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vceqq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 739–763

```
740 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
741   Возвращает vceqq_u64(a, b)
742   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
743     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmpeq(a, b))
744     Ветка препроцессора — #else
745       Объявляет — simde_uint64x2_private r_;
746       Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
750       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
751         Записывает в r_.m128i значение _mm_cmpeq_epi64(a_.m128i, b_.m128i)
752         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
753           Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == b_.values)
754           Ветка препроцессора — #else
755             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
756             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
756             Фрагмент с неоднозначным синтаксисом — i++)
757             Записывает в r_.values[i] значение (a_.values[i] == b_.values[i]) ? ~UINT64_C(0) : UINT64_C(0)
761       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099290"></a>

## simde_vceqz_f16

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 42 · function

```
simde_vceqz_f16(simde_float16x4_t a)
```

AST · строки 42–48

```
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
44   Возвращает vceqz_f16(a)
45   Ветка препроцессора — #else
46     Возвращает simde_vceq_f16(a, simde_vdup_n_f16(SIMDE_FLOAT16_VALUE(0.0)))
```

<a id="sym-2099291"></a>

## simde_vceqz_f32

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 56 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vceqz_f32(simde_float32x2_t a)
```

AST · строки 56–62

```
57 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
58   Возвращает vceqz_f32(a)
59   Ветка препроцессора — #else
60     Возвращает simde_vceq_f32(a, simde_vdup_n_f32(0.0f))
```

<a id="sym-2099292"></a>

## simde_vceqz_f64

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vceqz_f64(simde_float64x1_t a)
```

AST · строки 70–76

```
71 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
72   Возвращает vceqz_f64(a)
73   Ветка препроцессора — #else
74     Возвращает simde_vceq_f64(a, simde_vdup_n_f64(0.0))
```

<a id="sym-2099293"></a>

## simde_vceqz_s8

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vceqz_s8(simde_int8x8_t a)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
86   Возвращает vceqz_s8(a)
87   Ветка препроцессора — #else
88     Возвращает simde_vceq_s8(a, simde_vdup_n_s8(0))
```

<a id="sym-2099294"></a>

## simde_vceqz_s16

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vceqz_s16(simde_int16x4_t a)
```

AST · строки 98–104

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
100   Возвращает vceqz_s16(a)
101   Ветка препроцессора — #else
102     Возвращает simde_vceq_s16(a, simde_vdup_n_s16(0))
```

<a id="sym-2099295"></a>

## simde_vceqz_s32

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vceqz_s32(simde_int32x2_t a)
```

AST · строки 112–118

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
114   Возвращает vceqz_s32(a)
115   Ветка препроцессора — #else
116     Возвращает simde_vceq_s32(a, simde_vdup_n_s32(0))
```

<a id="sym-2099296"></a>

## simde_vceqz_s64

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vceqz_s64(simde_int64x1_t a)
```

AST · строки 126–132

```
127 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
128   Возвращает vceqz_s64(a)
129   Ветка препроцессора — #else
130     Возвращает simde_vceq_s64(a, simde_vdup_n_s64(0))
```

<a id="sym-2099297"></a>

## simde_vceqz_u8

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 140 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vceqz_u8(simde_uint8x8_t a)
```

AST · строки 140–146

```
141 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
142   Возвращает vceqz_u8(a)
143   Ветка препроцессора — #else
144     Возвращает simde_vceq_u8(a, simde_vdup_n_u8(0))
```

<a id="sym-2099298"></a>

## simde_vceqz_u16

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 154 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vceqz_u16(simde_uint16x4_t a)
```

AST · строки 154–160

```
155 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
156   Возвращает vceqz_u16(a)
157   Ветка препроцессора — #else
158     Возвращает simde_vceq_u16(a, simde_vdup_n_u16(0))
```

<a id="sym-2099299"></a>

## simde_vceqz_u32

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 168 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vceqz_u32(simde_uint32x2_t a)
```

AST · строки 168–174

```
169 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
170   Возвращает vceqz_u32(a)
171   Ветка препроцессора — #else
172     Возвращает simde_vceq_u32(a, simde_vdup_n_u32(0))
```

<a id="sym-2099300"></a>

## simde_vceqz_u64

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 182 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vceqz_u64(simde_uint64x1_t a)
```

AST · строки 182–188

```
183 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
184   Возвращает vceqz_u64(a)
185   Ветка препроцессора — #else
186     Возвращает simde_vceq_u64(a, simde_vdup_n_u64(0))
```

<a id="sym-2099301"></a>

## simde_vceqzq_f16

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 196 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vceqzq_f16(simde_float16x8_t a)
```

AST · строки 196–202

```
197 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
198   Возвращает vceqzq_f16(a)
199   Ветка препроцессора — #else
200     Возвращает simde_vceqq_f16(a, simde_vdupq_n_f16(SIMDE_FLOAT16_VALUE(0.0)))
```

<a id="sym-2099302"></a>

## simde_vceqzq_f32

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 210 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vceqzq_f32(simde_float32x4_t a)
```

AST · строки 210–216

```
211 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
212   Возвращает vceqzq_f32(a)
213   Ветка препроцессора — #else
214     Возвращает simde_vceqq_f32(a, simde_vdupq_n_f32(0))
```

<a id="sym-2099303"></a>

## simde_vceqzq_f64

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 224 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vceqzq_f64(simde_float64x2_t a)
```

AST · строки 224–230

```
225 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
226   Возвращает vceqzq_f64(a)
227   Ветка препроцессора — #else
228     Возвращает simde_vceqq_f64(a, simde_vdupq_n_f64(0))
```

<a id="sym-2099304"></a>

## simde_vceqzq_s8

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 238 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vceqzq_s8(simde_int8x16_t a)
```

AST · строки 238–244

```
239 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
240   Возвращает vceqzq_s8(a)
241   Ветка препроцессора — #else
242     Возвращает simde_vceqq_s8(a, simde_vdupq_n_s8(0))
```

<a id="sym-2099305"></a>

## simde_vceqzq_s16

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 252 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vceqzq_s16(simde_int16x8_t a)
```

AST · строки 252–258

```
253 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
254   Возвращает vceqzq_s16(a)
255   Ветка препроцессора — #else
256     Возвращает simde_vceqq_s16(a, simde_vdupq_n_s16(0))
```

<a id="sym-2099306"></a>

## simde_vceqzq_s32

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 266 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vceqzq_s32(simde_int32x4_t a)
```

AST · строки 266–272

```
267 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
268   Возвращает vceqzq_s32(a)
269   Ветка препроцессора — #else
270     Возвращает simde_vceqq_s32(a, simde_vdupq_n_s32(0))
```

<a id="sym-2099307"></a>

## simde_vceqzq_s64

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 280 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vceqzq_s64(simde_int64x2_t a)
```

AST · строки 280–286

```
281 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
282   Возвращает vceqzq_s64(a)
283   Ветка препроцессора — #else
284     Возвращает simde_vceqq_s64(a, simde_vdupq_n_s64(0))
```

<a id="sym-2099308"></a>

## simde_vceqzq_u8

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 294 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vceqzq_u8(simde_uint8x16_t a)
```

AST · строки 294–300

```
295 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
296   Возвращает vceqzq_u8(a)
297   Ветка препроцессора — #else
298     Возвращает simde_vceqq_u8(a, simde_vdupq_n_u8(0))
```

<a id="sym-2099309"></a>

## simde_vceqzq_u16

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 308 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vceqzq_u16(simde_uint16x8_t a)
```

AST · строки 308–314

```
309 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
310   Возвращает vceqzq_u16(a)
311   Ветка препроцессора — #else
312     Возвращает simde_vceqq_u16(a, simde_vdupq_n_u16(0))
```

<a id="sym-2099310"></a>

## simde_vceqzq_u32

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 322 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vceqzq_u32(simde_uint32x4_t a)
```

AST · строки 322–328

```
323 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
324   Возвращает vceqzq_u32(a)
325   Ветка препроцессора — #else
326     Возвращает simde_vceqq_u32(a, simde_vdupq_n_u32(0))
```

<a id="sym-2099311"></a>

## simde_vceqzq_u64

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 336 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vceqzq_u64(simde_uint64x2_t a)
```

AST · строки 336–342

```
337 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
338   Возвращает vceqzq_u64(a)
339   Ветка препроцессора — #else
340     Возвращает simde_vceqq_u64(a, simde_vdupq_n_u64(0))
```

<a id="sym-2099312"></a>

## simde_vceqzd_s64

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 350 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vceqzd_s64(int64_t a)
```

AST с фрагментами · строки 350–356

```
351 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
352   Возвращает HEDLEY_STATIC_CAST(uint64_t, vceqzd_s64(a))
353   Ветка препроцессора — #else
354     Возвращает simde_vceqd_s64(a, INT64_C(0))
```

<a id="sym-2099313"></a>

## simde_vceqzd_u64

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 364 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vceqzd_u64(uint64_t a)
```

AST · строки 364–370

```
365 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
366   Возвращает vceqzd_u64(a)
367   Ветка препроцессора — #else
368     Возвращает simde_vceqd_u64(a, UINT64_C(0))
```

<a id="sym-2099314"></a>

## simde_vceqzh_f16

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 378 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vceqzh_f16(simde_float16 a)
```

AST · строки 378–384

```
379 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
380   Возвращает vceqzh_f16(a)
381   Ветка препроцессора — #else
382     Возвращает simde_vceqh_f16(a, SIMDE_FLOAT16_VALUE(0.0))
```

<a id="sym-2099315"></a>

## simde_vceqzs_f32

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 392 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vceqzs_f32(simde_float32_t a)
```

AST · строки 392–398

```
393 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
394   Возвращает vceqzs_f32(a)
395   Ветка препроцессора — #else
396     Возвращает simde_vceqs_f32(a, SIMDE_FLOAT32_C(0.0))
```

<a id="sym-2099316"></a>

## simde_vceqzd_f64

Source/ThirdParty/simde/include/simde/arm/neon/ceqz.h, строка 406 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vceqzd_f64(simde_float64_t a)
```

AST · строки 406–412

```
407 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
408   Возвращает vceqzd_f64(a)
409   Ветка препроцессора — #else
410     Возвращает simde_vceqd_f64(a, SIMDE_FLOAT64_C(0.0))
```

<a id="sym-2099317"></a>

## simde_vcgeh_f16

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 39 · function

```
simde_vcgeh_f16(simde_float16_t a,simde_float16_t b)
```

AST с фрагментами · строки 39–45

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
41   Возвращает HEDLEY_STATIC_CAST(uint16_t, vcgeh_f16(a, b))
42   Ветка препроцессора — #else
43     Возвращает (simde_float16_to_float32(a) >= simde_float16_to_float32(b)) ? UINT16_MAX : 0
```

<a id="sym-2099318"></a>

## simde_vcgeq_f16

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vcgeq_f16(simde_float16x8_t a,simde_float16x8_t b)
```

AST с фрагментами · строки 53–69

```
54 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
55   Возвращает vcgeq_f16(a, b)
56   Ветка препроцессора — #else
57     Объявляет — simde_float16x8_private a_ = simde_float16x8_to_private(a), b_ = simde_float16x8_to_private(b);
60     Объявляет — simde_uint16x8_private r_;
62     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
63     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
63     Фрагмент с неоднозначным синтаксисом — i++)
64     Записывает в r_.values[i] значение simde_vcgeh_f16(a_.values[i], b_.values[i])
67     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099319"></a>

## simde_vcgeq_f32

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 77 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcgeq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 77–103

```
78 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
79   Возвращает vcgeq_f32(a, b)
80   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
81     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmpge(a, b))
82     Ветка препроцессора — #else
83       Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
86       Объявляет — simde_uint32x4_private r_;
88       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
89         Записывает в r_.m128i значение _mm_castps_si128(_mm_cmpge_ps(a_.m128, b_.m128))
90         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
91           Записывает в r_.v128 значение wasm_f32x4_ge(a_.v128, b_.v128)
92           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
93             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
94             Ветка препроцессора — #else
95               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
96               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
96               Фрагмент с неоднозначным синтаксисом — i++)
97               Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT32_MAX : 0
101       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099320"></a>

## simde_vcgeq_f64

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcgeq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 111–137

```
112 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
113   Возвращает vcgeq_f64(a, b)
114   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
115     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmpge(a, b))
116     Ветка препроцессора — #else
117       Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
120       Объявляет — simde_uint64x2_private r_;
122       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
123         Записывает в r_.m128i значение _mm_castpd_si128(_mm_cmpge_pd(a_.m128d, b_.m128d))
124         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
125           Записывает в r_.v128 значение wasm_f64x2_ge(a_.v128, b_.v128)
126           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
127             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
128             Ветка препроцессора — #else
129               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
130               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
130               Фрагмент с неоднозначным синтаксисом — i++)
131               Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT64_MAX : 0
135       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099321"></a>

## simde_vcgeq_s8

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 145 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vcgeq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 145–171

```
146 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
147   Возвращает vcgeq_s8(a, b)
148   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
149     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_cmpge(a, b))
150     Ветка препроцессора — #else
151       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
154       Объявляет — simde_uint8x16_private r_;
156       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
157         Записывает в r_.m128i значение _mm_or_si128(_mm_cmpgt_epi8(a_.m128i, b_.m128i), _mm_cmpeq_epi8(a_.m128i, b_.m128i))
158         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
159           Записывает в r_.v128 значение wasm_i8x16_ge(a_.v128, b_.v128)
160           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
161             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
162             Ветка препроцессора — #else
163               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
164               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
164               Фрагмент с неоднозначным синтаксисом — i++)
165               Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT8_MAX : 0
169       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099322"></a>

## simde_vcgeq_s16

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 179 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vcgeq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 179–205

```
180 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
181   Возвращает vcgeq_s16(a, b)
182   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
183     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_cmpge(a, b))
184     Ветка препроцессора — #else
185       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
188       Объявляет — simde_uint16x8_private r_;
190       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
191         Записывает в r_.m128i значение _mm_or_si128(_mm_cmpgt_epi16(a_.m128i, b_.m128i), _mm_cmpeq_epi16(a_.m128i, b_.m128i))
192         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
193           Записывает в r_.v128 значение wasm_i16x8_ge(a_.v128, b_.v128)
194           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
195             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
196             Ветка препроцессора — #else
197               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
198               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
198               Фрагмент с неоднозначным синтаксисом — i++)
199               Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT16_MAX : 0
203       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099323"></a>

## simde_vcgeq_s32

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 213 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcgeq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 213–239

```
214 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
215   Возвращает vcgeq_s32(a, b)
216   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
217     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmpge(a, b))
218     Ветка препроцессора — #else
219       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
222       Объявляет — simde_uint32x4_private r_;
224       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
225         Записывает в r_.m128i значение _mm_or_si128(_mm_cmpgt_epi32(a_.m128i, b_.m128i), _mm_cmpeq_epi32(a_.m128i, b_.m128i))
226         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
227           Записывает в r_.v128 значение wasm_i32x4_ge(a_.v128, b_.v128)
228           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
229             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
230             Ветка препроцессора — #else
231               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
232               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
232               Фрагмент с неоднозначным синтаксисом — i++)
233               Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT32_MAX : 0
237       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099324"></a>

## simde_vcgeq_s64

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 247 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcgeq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 247–273

```
248 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
249   Возвращает vcgeq_s64(a, b)
250   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
251     Возвращает vreinterpretq_u64_s32(vmvnq_s32(vreinterpretq_s32_s64(vshrq_n_s64(vqsubq_s64(a, b), 63))))
252     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
253       Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmpge(a, b))
254       Ветка препроцессора — #else
255         Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
258         Объявляет — simde_uint64x2_private r_;
260         Ветка препроцессора — #if defined(SIMDE_X86_SSE4_2_NATIVE)
261           Записывает в r_.m128i значение _mm_or_si128(_mm_cmpgt_epi64(a_.m128i, b_.m128i), _mm_cmpeq_epi64(a_.m128i, b_.m128i))
262           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
263             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
264             Ветка препроцессора — #else
265               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
266               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
266               Фрагмент с неоднозначным синтаксисом — i++)
267               Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT64_MAX : 0
271         Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099325"></a>

## simde_vcgeq_u8

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 281 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vcgeq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 281–311

```
282 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
283   Возвращает vcgeq_u8(a, b)
284   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
285     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_cmpge(a, b))
286     Ветка препроцессора — #else
287       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
292       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
293         Записывает в r_.m128i значение _mm_cmpeq_epi8( _mm_min_epu8(b_.m128i, a_.m128i), b_.m128i )
298         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
299           Записывает в r_.v128 значение wasm_u8x16_ge(a_.v128, b_.v128)
300           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
301             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
302             Ветка препроцессора — #else
303               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
304               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
304               Фрагмент с неоднозначным синтаксисом — i++)
305               Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT8_MAX : 0
309       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099326"></a>

## simde_vcgeq_u16

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 319 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vcgeq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 319–352

```
320 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
321   Возвращает vcgeq_u16(a, b)
322   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
323     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_cmpge(a, b))
324     Ветка препроцессора — #else
325       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
330       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
331         Записывает в r_.m128i значение _mm_cmpeq_epi16( _mm_min_epu16(b_.m128i, a_.m128i), b_.m128i )
336         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
337           Объявляет — __m128i sign_bits = _mm_set1_epi16(INT16_MIN);
338           Записывает в r_.m128i значение _mm_or_si128(_mm_cmpgt_epi16(_mm_xor_si128(a_.m128i, sign_bits), _mm_xor_si128(b_.m128i, sign_bits)), _mm_cmpeq_epi16(a_.m128i, b_.m128i))
339           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
340             Записывает в r_.v128 значение wasm_u16x8_ge(a_.v128, b_.v128)
341             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
342               Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
343               Ветка препроцессора — #else
344                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
345                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
345                 Фрагмент с неоднозначным синтаксисом — i++)
346                 Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT16_MAX : 0
350       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099327"></a>

## simde_vcgeq_u32

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 360 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcgeq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 360–393

```
361 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
362   Возвращает vcgeq_u32(a, b)
363   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
364     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmpge(a, b))
365     Ветка препроцессора — #else
366       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
371       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
372         Записывает в r_.m128i значение _mm_cmpeq_epi32( _mm_min_epu32(b_.m128i, a_.m128i), b_.m128i )
377         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
378           Объявляет — __m128i sign_bits = _mm_set1_epi32(INT32_MIN);
379           Записывает в r_.m128i значение _mm_or_si128(_mm_cmpgt_epi32(_mm_xor_si128(a_.m128i, sign_bits), _mm_xor_si128(b_.m128i, sign_bits)), _mm_cmpeq_epi32(a_.m128i, b_.m128i))
380           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
381             Записывает в r_.v128 значение wasm_u32x4_ge(a_.v128, b_.v128)
382             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
383               Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
384               Ветка препроцессора — #else
385                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
386                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
386                 Фрагмент с неоднозначным синтаксисом — i++)
387                 Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT32_MAX : 0
391       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099328"></a>

## simde_vcgeq_u64

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 401 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcgeq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 401–432

```
402 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
403   Возвращает vcgeq_u64(a, b)
404   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
405     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmpge(a, b))
406     Ветка препроцессора — #else
407       Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
412       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
413         Записывает в r_.m128i значение _mm_cmpeq_epi64( _mm_min_epu64(b_.m128i, a_.m128i), b_.m128i )
418         Ветка препроцессора — #elif defined(SIMDE_X86_SSE4_2_NATIVE)
419           Объявляет — __m128i sign_bits = _mm_set1_epi64x(INT64_MIN);
420           Записывает в r_.m128i значение _mm_or_si128(_mm_cmpgt_epi64(_mm_xor_si128(a_.m128i, sign_bits), _mm_xor_si128(b_.m128i, sign_bits)), _mm_cmpeq_epi64(a_.m128i, b_.m128i))
421           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
422             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
423             Ветка препроцессора — #else
424               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
425               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
425               Фрагмент с неоднозначным синтаксисом — i++)
426               Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT64_MAX : 0
430       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099329"></a>

## simde_vcge_f16

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 440 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vcge_f16(simde_float16x4_t a,simde_float16x4_t b)
```

AST с фрагментами · строки 440–456

```
441 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
442   Возвращает vcge_f16(a, b)
443   Ветка препроцессора — #else
444     Объявляет — simde_float16x4_private a_ = simde_float16x4_to_private(a), b_ = simde_float16x4_to_private(b);
447     Объявляет — simde_uint16x4_private r_;
449     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
450     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
450     Фрагмент с неоднозначным синтаксисом — i++)
451     Записывает в r_.values[i] значение simde_vcgeh_f16(a_.values[i], b_.values[i])
454     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099330"></a>

## simde_vcge_f32

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 464 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcge_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 464–484

```
465 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
466   Возвращает vcge_f32(a, b)
467   Ветка препроцессора — #else
468     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
471     Объявляет — simde_uint32x2_private r_;
473     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
474       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
475       Ветка препроцессора — #else
476         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
477         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
477         Фрагмент с неоднозначным синтаксисом — i++)
478         Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT32_MAX : 0
482     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099331"></a>

## simde_vcge_f64

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 492 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcge_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST с фрагментами · строки 492–512

```
493 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
494   Возвращает vcge_f64(a, b)
495   Ветка препроцессора — #else
496     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a), b_ = simde_float64x1_to_private(b);
499     Объявляет — simde_uint64x1_private r_;
501     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
502       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
503       Ветка препроцессора — #else
504         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
505         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
505         Фрагмент с неоднозначным синтаксисом — i++)
506         Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT64_MAX : 0
510     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099332"></a>

## simde_vcge_s8

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 520 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vcge_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 520–542

```
521 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
522   Возвращает vcge_s8(a, b)
523   Ветка препроцессора — #else
524     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
527     Объявляет — simde_uint8x8_private r_;
529     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
530       Записывает в r_.m64 значение _mm_or_si64(_mm_cmpgt_pi8(a_.m64, b_.m64), _mm_cmpeq_pi8(a_.m64, b_.m64))
531       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
532         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
533         Ветка препроцессора — #else
534           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
535           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
535           Фрагмент с неоднозначным синтаксисом — i++)
536           Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT8_MAX : 0
540     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099333"></a>

## simde_vcge_s16

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 550 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vcge_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 550–572

```
551 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
552   Возвращает vcge_s16(a, b)
553   Ветка препроцессора — #else
554     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
557     Объявляет — simde_uint16x4_private r_;
559     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
560       Записывает в r_.m64 значение _mm_or_si64(_mm_cmpgt_pi16(a_.m64, b_.m64), _mm_cmpeq_pi16(a_.m64, b_.m64))
561       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
562         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
563         Ветка препроцессора — #else
564           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
565           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
565           Фрагмент с неоднозначным синтаксисом — i++)
566           Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT16_MAX : 0
570     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099334"></a>

## simde_vcge_s32

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 580 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcge_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 580–602

```
581 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
582   Возвращает vcge_s32(a, b)
583   Ветка препроцессора — #else
584     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
587     Объявляет — simde_uint32x2_private r_;
589     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
590       Записывает в r_.m64 значение _mm_or_si64(_mm_cmpgt_pi32(a_.m64, b_.m64), _mm_cmpeq_pi32(a_.m64, b_.m64))
591       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
592         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
593         Ветка препроцессора — #else
594           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
595           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
595           Фрагмент с неоднозначным синтаксисом — i++)
596           Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT32_MAX : 0
600     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099335"></a>

## simde_vcge_s64

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 610 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcge_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 610–630

```
611 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
612   Возвращает vcge_s64(a, b)
613   Ветка препроцессора — #else
614     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
617     Объявляет — simde_uint64x1_private r_;
619     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
620       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
621       Ветка препроцессора — #else
622         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
623         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
623         Фрагмент с неоднозначным синтаксисом — i++)
624         Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT64_MAX : 0
628     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099336"></a>

## simde_vcge_u8

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 638 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vcge_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 638–661

```
639 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
640   Возвращает vcge_u8(a, b)
641   Ветка препроцессора — #else
642     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
647     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
648       Объявляет — __m64 sign_bits = _mm_set1_pi8(INT8_MIN);
649       Записывает в r_.m64 значение _mm_or_si64(_mm_cmpgt_pi8(_mm_xor_si64(a_.m64, sign_bits), _mm_xor_si64(b_.m64, sign_bits)), _mm_cmpeq_pi8(a_.m64, b_.m64))
650       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
651         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
652         Ветка препроцессора — #else
653           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
654           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
654           Фрагмент с неоднозначным синтаксисом — i++)
655           Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT8_MAX : 0
659     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099337"></a>

## simde_vcge_u16

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 669 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vcge_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 669–692

```
670 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
671   Возвращает vcge_u16(a, b)
672   Ветка препроцессора — #else
673     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
678     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
679       Объявляет — __m64 sign_bits = _mm_set1_pi16(INT16_MIN);
680       Записывает в r_.m64 значение _mm_or_si64(_mm_cmpgt_pi16(_mm_xor_si64(a_.m64, sign_bits), _mm_xor_si64(b_.m64, sign_bits)), _mm_cmpeq_pi16(a_.m64, b_.m64))
681       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
682         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
683         Ветка препроцессора — #else
684           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
685           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
685           Фрагмент с неоднозначным синтаксисом — i++)
686           Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT16_MAX : 0
690     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099338"></a>

## simde_vcge_u32

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 700 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcge_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 700–723

```
701 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
702   Возвращает vcge_u32(a, b)
703   Ветка препроцессора — #else
704     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
709     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
710       Объявляет — __m64 sign_bits = _mm_set1_pi32(INT32_MIN);
711       Записывает в r_.m64 значение _mm_or_si64(_mm_cmpgt_pi32(_mm_xor_si64(a_.m64, sign_bits), _mm_xor_si64(b_.m64, sign_bits)), _mm_cmpeq_pi32(a_.m64, b_.m64))
712       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
713         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
714         Ветка препроцессора — #else
715           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
716           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
716           Фрагмент с неоднозначным синтаксисом — i++)
717           Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT32_MAX : 0
721     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099339"></a>

## simde_vcge_u64

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 731 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcge_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 731–751

```
732 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
733   Возвращает vcge_u64(a, b)
734   Ветка препроцессора — #else
735     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b);
740     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
741       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= b_.values)
742       Ветка препроцессора — #else
743         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
744         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
744         Фрагмент с неоднозначным синтаксисом — i++)
745         Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? UINT64_MAX : 0
749     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099340"></a>

## simde_vcged_f64

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 759 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vcged_f64(simde_float64_t a,simde_float64_t b)
```

AST с фрагментами · строки 759–765

```
760 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
761   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcged_f64(a, b))
762   Ветка препроцессора — #else
763     Возвращает (a >= b) ? UINT64_MAX : 0
```

<a id="sym-2099341"></a>

## simde_vcged_s64

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 773 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vcged_s64(int64_t a,int64_t b)
```

AST с фрагментами · строки 773–779

```
774 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
775   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcged_s64(a, b))
776   Ветка препроцессора — #else
777     Возвращает (a >= b) ? UINT64_MAX : 0
```

<a id="sym-2099342"></a>

## simde_vcged_u64

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 787 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vcged_u64(uint64_t a,uint64_t b)
```

AST с фрагментами · строки 787–793

```
788 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
789   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcged_u64(a, b))
790   Ветка препроцессора — #else
791     Возвращает (a >= b) ? UINT64_MAX : 0
```

<a id="sym-2099343"></a>

## simde_vcges_f32

Source/ThirdParty/simde/include/simde/arm/neon/cge.h, строка 801 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vcges_f32(simde_float32_t a,simde_float32_t b)
```

AST с фрагментами · строки 801–807

```
802 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
803   Возвращает HEDLEY_STATIC_CAST(uint32_t, vcges_f32(a, b))
804   Ветка препроцессора — #else
805     Возвращает (a >= b) ? UINT32_MAX : 0
```

<a id="sym-2099344"></a>

## simde_vcgezd_f64

Source/ThirdParty/simde/include/simde/arm/neon/cgez.h, строка 41 · function

```
simde_vcgezd_f64(simde_float64_t a)
```

AST с фрагментами · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
43   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcgezd_f64(a))
44   Ветка препроцессора — #else
45     Возвращает (a >= SIMDE_FLOAT64_C(0.0)) ? UINT64_MAX : 0
```

<a id="sym-2099345"></a>

## simde_vcgezd_s64

Source/ThirdParty/simde/include/simde/arm/neon/cgez.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vcgezd_s64(int64_t a)
```

AST с фрагментами · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
57   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcgezd_s64(a))
58   Ветка препроцессора — #else
59     Возвращает (a >= 0) ? UINT64_MAX : 0
```

<a id="sym-2099346"></a>

## simde_vcgezs_f32

Source/ThirdParty/simde/include/simde/arm/neon/cgez.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vcgezs_f32(simde_float32_t a)
```

AST с фрагментами · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
71   Возвращает HEDLEY_STATIC_CAST(uint32_t, vcgezs_f32(a))
72   Ветка препроцессора — #else
73     Возвращает (a >= SIMDE_FLOAT32_C(0.0)) ? UINT32_MAX : 0
```

<a id="sym-2099347"></a>

## simde_vcgezq_f32

Source/ThirdParty/simde/include/simde/arm/neon/cgez.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcgezq_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 83–103

```
84 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
85   Возвращает vcgezq_f32(a)
86   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
87     Возвращает simde_vcgeq_f32(a, simde_vdupq_n_f32(SIMDE_FLOAT32_C(0.0)))
88     Ветка препроцессора — #else
89       Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
90       Объявляет — simde_uint32x4_private r_;
92       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
93         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= SIMDE_FLOAT32_C(0.0))
94         Ветка препроцессора — #else
95           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
96           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
96           Фрагмент с неоднозначным синтаксисом — i++)
97           Записывает в r_.values[i] значение simde_vcgezs_f32(a_.values[i])
101       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099348"></a>

## simde_vcgezq_f64

Source/ThirdParty/simde/include/simde/arm/neon/cgez.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcgezq_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 111–131

```
112 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
113   Возвращает vcgezq_f64(a)
114   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
115     Возвращает simde_vcgeq_f64(a, simde_vdupq_n_f64(SIMDE_FLOAT64_C(0.0)))
116     Ветка препроцессора — #else
117       Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
118       Объявляет — simde_uint64x2_private r_;
120       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
121         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= SIMDE_FLOAT64_C(0.0))
122         Ветка препроцессора — #else
123           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
124           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
124           Фрагмент с неоднозначным синтаксисом — i++)
125           Записывает в r_.values[i] значение simde_vcgezd_f64(a_.values[i])
129       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099349"></a>

## simde_vcgezq_s8

Source/ThirdParty/simde/include/simde/arm/neon/cgez.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vcgezq_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 139–159

```
140 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
141   Возвращает vcgezq_s8(a)
142   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
143     Возвращает simde_vcgeq_s8(a, simde_vdupq_n_s8(0))
144     Ветка препроцессора — #else
145       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
146       Объявляет — simde_uint8x16_private r_;
148       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
149         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= 0)
150         Ветка препроцессора — #else
151           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
152           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
152           Фрагмент с неоднозначным синтаксисом — i++)
153           Записывает в r_.values[i] значение (a_.values[i] >= 0) ? UINT8_MAX : 0
157       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099350"></a>

## simde_vcgezq_s16

Source/ThirdParty/simde/include/simde/arm/neon/cgez.h, строка 167 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vcgezq_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 167–187

```
168 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
169   Возвращает vcgezq_s16(a)
170   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
171     Возвращает simde_vcgeq_s16(a, simde_vdupq_n_s16(0))
172     Ветка препроцессора — #else
173       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
174       Объявляет — simde_uint16x8_private r_;
176       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
177         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= 0)
178         Ветка препроцессора — #else
179           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
180           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
180           Фрагмент с неоднозначным синтаксисом — i++)
181           Записывает в r_.values[i] значение (a_.values[i] >= 0) ? UINT16_MAX : 0
185       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099351"></a>

## simde_vcgezq_s32

Source/ThirdParty/simde/include/simde/arm/neon/cgez.h, строка 195 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcgezq_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 195–215

```
196 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
197   Возвращает vcgezq_s32(a)
198   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
199     Возвращает simde_vcgeq_s32(a, simde_vdupq_n_s32(0))
200     Ветка препроцессора — #else
201       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
202       Объявляет — simde_uint32x4_private r_;
204       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
205         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= 0)
206         Ветка препроцессора — #else
207           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
208           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
208           Фрагмент с неоднозначным синтаксисом — i++)
209           Записывает в r_.values[i] значение (a_.values[i] >= 0) ? UINT32_MAX : 0
213       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099352"></a>

## simde_vcgezq_s64

Source/ThirdParty/simde/include/simde/arm/neon/cgez.h, строка 223 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcgezq_s64(simde_int64x2_t a)
```

AST с фрагментами · строки 223–243

```
224 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
225   Возвращает vcgezq_s64(a)
226   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
227     Возвращает simde_vcgeq_s64(a, simde_vdupq_n_s64(0))
228     Ветка препроцессора — #else
229       Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
230       Объявляет — simde_uint64x2_private r_;
232       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
233         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= 0)
234         Ветка препроцессора — #else
235           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
236           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
236           Фрагмент с неоднозначным синтаксисом — i++)
237           Записывает в r_.values[i] значение simde_vcgezd_s64(a_.values[i])
241       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099353"></a>

## simde_vcgez_f32

Source/ThirdParty/simde/include/simde/arm/neon/cgez.h, строка 251 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcgez_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 251–271

```
252 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
253   Возвращает vcgez_f32(a)
254   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
255     Возвращает simde_vcge_f32(a, simde_vdup_n_f32(SIMDE_FLOAT32_C(0.0)))
256     Ветка препроцессора — #else
257       Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
258       Объявляет — simde_uint32x2_private r_;
260       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
261         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= SIMDE_FLOAT32_C(0.0))
262         Ветка препроцессора — #else
263           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
264           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
264           Фрагмент с неоднозначным синтаксисом — i++)
265           Записывает в r_.values[i] значение simde_vcgezs_f32(a_.values[i])
269       Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099354"></a>

## simde_vcgez_f64

Source/ThirdParty/simde/include/simde/arm/neon/cgez.h, строка 279 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcgez_f64(simde_float64x1_t a)
```

AST с фрагментами · строки 279–299

```
280 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
281   Возвращает vcgez_f64(a)
282   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
283     Возвращает simde_vcge_f64(a, simde_vdup_n_f64(SIMDE_FLOAT64_C(0.0)))
284     Ветка препроцессора — #else
285       Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a);
286       Объявляет — simde_uint64x1_private r_;
288       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
289         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= SIMDE_FLOAT64_C(0.0))
290         Ветка препроцессора — #else
291           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
292           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
292           Фрагмент с неоднозначным синтаксисом — i++)
293           Записывает в r_.values[i] значение simde_vcgezd_f64(a_.values[i])
297       Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099355"></a>

## simde_vcgez_s8

Source/ThirdParty/simde/include/simde/arm/neon/cgez.h, строка 307 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vcgez_s8(simde_int8x8_t a)
```

AST с фрагментами · строки 307–327

```
308 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
309   Возвращает vcgez_s8(a)
310   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
311     Возвращает simde_vcge_s8(a, simde_vdup_n_s8(0))
312     Ветка препроцессора — #else
313       Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
314       Объявляет — simde_uint8x8_private r_;
316       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
317         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= 0)
318         Ветка препроцессора — #else
319           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
320           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
320           Фрагмент с неоднозначным синтаксисом — i++)
321           Записывает в r_.values[i] значение (a_.values[i] >= 0) ? UINT8_MAX : 0
325       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099356"></a>

## simde_vcgez_s16

Source/ThirdParty/simde/include/simde/arm/neon/cgez.h, строка 335 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vcgez_s16(simde_int16x4_t a)
```

AST с фрагментами · строки 335–355

```
336 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
337   Возвращает vcgez_s16(a)
338   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
339     Возвращает simde_vcge_s16(a, simde_vdup_n_s16(0))
340     Ветка препроцессора — #else
341       Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
342       Объявляет — simde_uint16x4_private r_;
344       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
345         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= 0)
346         Ветка препроцессора — #else
347           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
348           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
348           Фрагмент с неоднозначным синтаксисом — i++)
349           Записывает в r_.values[i] значение (a_.values[i] >= 0) ? UINT16_MAX : 0
353       Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099357"></a>

## simde_vcgez_s32

Source/ThirdParty/simde/include/simde/arm/neon/cgez.h, строка 363 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcgez_s32(simde_int32x2_t a)
```

AST с фрагментами · строки 363–383

```
364 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
365   Возвращает vcgez_s32(a)
366   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
367     Возвращает simde_vcge_s32(a, simde_vdup_n_s32(0))
368     Ветка препроцессора — #else
369       Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
370       Объявляет — simde_uint32x2_private r_;
372       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
373         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= 0)
374         Ветка препроцессора — #else
375           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
376           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
376           Фрагмент с неоднозначным синтаксисом — i++)
377           Записывает в r_.values[i] значение (a_.values[i] >= 0) ? UINT32_MAX : 0
381       Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099358"></a>

## simde_vcgez_s64

Source/ThirdParty/simde/include/simde/arm/neon/cgez.h, строка 391 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcgez_s64(simde_int64x1_t a)
```

AST с фрагментами · строки 391–411

```
392 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
393   Возвращает vcgez_s64(a)
394   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
395     Возвращает simde_vcge_s64(a, simde_vdup_n_s64(0))
396     Ветка препроцессора — #else
397       Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a);
398       Объявляет — simde_uint64x1_private r_;
400       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
401         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values >= 0)
402         Ветка препроцессора — #else
403           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
404           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
404           Фрагмент с неоднозначным синтаксисом — i++)
405           Записывает в r_.values[i] значение simde_vcgezd_s64(a_.values[i])
409       Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099359"></a>

## simde_vcgtd_f64

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 41 · function

```
simde_vcgtd_f64(simde_float64_t a,simde_float64_t b)
```

AST с фрагментами · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
43   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcgtd_f64(a, b))
44   Ветка препроцессора — #else
45     Возвращает (a > b) ? UINT64_MAX : 0
```

<a id="sym-2099360"></a>

## simde_vcgtd_s64

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vcgtd_s64(int64_t a,int64_t b)
```

AST с фрагментами · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
57   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcgtd_s64(a, b))
58   Ветка препроцессора — #else
59     Возвращает (a > b) ? UINT64_MAX : 0
```

<a id="sym-2099361"></a>

## simde_vcgtd_u64

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vcgtd_u64(uint64_t a,uint64_t b)
```

AST с фрагментами · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
71   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcgtd_u64(a, b))
72   Ветка препроцессора — #else
73     Возвращает (a > b) ? UINT64_MAX : 0
```

<a id="sym-2099362"></a>

## simde_vcgts_f32

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vcgts_f32(simde_float32_t a,simde_float32_t b)
```

AST с фрагментами · строки 83–89

```
84 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
85   Возвращает HEDLEY_STATIC_CAST(uint32_t, vcgts_f32(a, b))
86   Ветка препроцессора — #else
87     Возвращает (a > b) ? UINT32_MAX : 0
```

<a id="sym-2099363"></a>

## simde_vcgtq_f32

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcgtq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 97–123

```
98 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
99   Возвращает vcgtq_f32(a, b)
100   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
101     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmpgt(a, b))
102     Ветка препроцессора — #else
103       Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
106       Объявляет — simde_uint32x4_private r_;
108       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
109         Записывает в r_.m128i значение _mm_castps_si128(_mm_cmpgt_ps(a_.m128, b_.m128))
110         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
111           Записывает в r_.v128 значение wasm_f32x4_gt(a_.v128, b_.v128)
112           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
113             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
114             Ветка препроцессора — #else
115               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
116               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
116               Фрагмент с неоднозначным синтаксисом — i++)
117               Записывает в r_.values[i] значение simde_vcgts_f32(a_.values[i], b_.values[i])
121       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099364"></a>

## simde_vcgtq_f64

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 131 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcgtq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 131–157

```
132 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
133   Возвращает vcgtq_f64(a, b)
134   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
135     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmpgt(a, b))
136     Ветка препроцессора — #else
137       Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
140       Объявляет — simde_uint64x2_private r_;
142       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
143         Записывает в r_.m128i значение _mm_castpd_si128(_mm_cmpgt_pd(a_.m128d, b_.m128d))
144         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
145           Записывает в r_.v128 значение wasm_f64x2_gt(a_.v128, b_.v128)
146           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
147             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
148             Ветка препроцессора — #else
149               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
150               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
150               Фрагмент с неоднозначным синтаксисом — i++)
151               Записывает в r_.values[i] значение simde_vcgtd_f64(a_.values[i], b_.values[i])
155       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099365"></a>

## simde_vcgtq_s8

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 165 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vcgtq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 165–191

```
166 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
167   Возвращает vcgtq_s8(a, b)
168   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
169     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_cmpgt(a, b))
170     Ветка препроцессора — #else
171       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
174       Объявляет — simde_uint8x16_private r_;
176       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
177         Записывает в r_.m128i значение _mm_cmpgt_epi8(a_.m128i, b_.m128i)
178         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
179           Записывает в r_.v128 значение wasm_i8x16_gt(a_.v128, b_.v128)
180           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
181             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
182             Ветка препроцессора — #else
183               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
184               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
184               Фрагмент с неоднозначным синтаксисом — i++)
185               Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? UINT8_MAX : 0
189       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099366"></a>

## simde_vcgtq_s16

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 199 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vcgtq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 199–225

```
200 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
201   Возвращает vcgtq_s16(a, b)
202   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
203     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_cmpgt(a, b))
204     Ветка препроцессора — #else
205       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
208       Объявляет — simde_uint16x8_private r_;
210       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
211         Записывает в r_.m128i значение _mm_cmpgt_epi16(a_.m128i, b_.m128i)
212         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
213           Записывает в r_.v128 значение wasm_i16x8_gt(a_.v128, b_.v128)
214           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
215             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
216             Ветка препроцессора — #else
217               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
218               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
218               Фрагмент с неоднозначным синтаксисом — i++)
219               Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? UINT16_MAX : 0
223       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099367"></a>

## simde_vcgtq_s32

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 233 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcgtq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 233–259

```
234 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
235   Возвращает vcgtq_s32(a, b)
236   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
237     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmpgt(a, b))
238     Ветка препроцессора — #else
239       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
242       Объявляет — simde_uint32x4_private r_;
244       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
245         Записывает в r_.m128i значение _mm_cmpgt_epi32(a_.m128i, b_.m128i)
246         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
247           Записывает в r_.v128 значение wasm_i32x4_gt(a_.v128, b_.v128)
248           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
249             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
250             Ветка препроцессора — #else
251               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
252               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
252               Фрагмент с неоднозначным синтаксисом — i++)
253               Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? UINT32_MAX : 0
257       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099368"></a>

## simde_vcgtq_s64

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 267 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcgtq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 267–298

```
268 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
269   Возвращает vcgtq_s64(a, b)
270   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
271     Возвращает vreinterpretq_u64_s64(vshrq_n_s64(vqsubq_s64(b, a), 63))
272     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
273       Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmpgt(a, b))
274       Ветка препроцессора — #else
275         Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
278         Объявляет — simde_uint64x2_private r_;
280         Ветка препроцессора — #if defined(SIMDE_X86_SSE4_2_NATIVE)
281           Записывает в r_.m128i значение _mm_cmpgt_epi64(a_.m128i, b_.m128i)
282           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
284             Объявляет — __m128i r = _mm_and_si128(_mm_cmpeq_epi32(a_.m128i, b_.m128i), _mm_sub_epi64(b_.m128i, a_.m128i));
285             Записывает в r значение _mm_or_si128(r, _mm_cmpgt_epi32(a_.m128i, b_.m128i))
286             Записывает в r_.m128i значение _mm_shuffle_epi32(r, _MM_SHUFFLE(3,3,1,1))
287             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
288               Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
289               Ветка препроцессора — #else
290                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
291                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
291                 Фрагмент с неоднозначным синтаксисом — i++)
292                 Записывает в r_.values[i] значение simde_vcgtd_s64(a_.values[i], b_.values[i])
296         Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099369"></a>

## simde_vcgtq_u8

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 306 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vcgtq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 306–333

```
307 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
308   Возвращает vcgtq_u8(a, b)
309   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
310     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_cmpgt(a, b))
311     Ветка препроцессора — #else
312       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
317       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
318         Объявляет — __m128i tmp = _mm_subs_epu8(a_.m128i, b_.m128i);
319         Записывает в r_.m128i значение _mm_adds_epu8(tmp, _mm_sub_epi8(_mm_setzero_si128(), tmp))
320         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
321           Записывает в r_.v128 значение wasm_u8x16_gt(a_.v128, b_.v128)
322           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
323             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
324             Ветка препроцессора — #else
325               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
326               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
326               Фрагмент с неоднозначным синтаксисом — i++)
327               Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? UINT8_MAX : 0
331       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099370"></a>

## simde_vcgtq_u16

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 341 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vcgtq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 341–368

```
342 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
343   Возвращает vcgtq_u16(a, b)
344   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
345     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_cmpgt(a, b))
346     Ветка препроцессора — #else
347       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
352       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
353         Объявляет — __m128i tmp = _mm_subs_epu16(a_.m128i, b_.m128i);
354         Записывает в r_.m128i значение _mm_adds_epu16(tmp, _mm_sub_epi16(_mm_setzero_si128(), tmp))
355         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
356           Записывает в r_.v128 значение wasm_u16x8_gt(a_.v128, b_.v128)
357           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
358             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
359             Ветка препроцессора — #else
360               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
361               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
361               Фрагмент с неоднозначным синтаксисом — i++)
362               Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? UINT16_MAX : 0
366       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099371"></a>

## simde_vcgtq_u32

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 376 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcgtq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 376–406

```
377 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
378   Возвращает vcgtq_u32(a, b)
379   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
380     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmpgt(a, b))
381     Ветка препроцессора — #else
382       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
387       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
388         Записывает в r_.m128i значение _mm_xor_si128( _mm_cmpgt_epi32(a_.m128i, b_.m128i), _mm_srai_epi32(_mm_xor_si128(a_.m128i, b_.m128i), 31) )
393         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
394           Записывает в r_.v128 значение wasm_u32x4_gt(a_.v128, b_.v128)
395           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
396             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
397             Ветка препроцессора — #else
398               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
399               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
399               Фрагмент с неоднозначным синтаксисом — i++)
400               Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? UINT32_MAX : 0
404       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099372"></a>

## simde_vcgtq_u64

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 414 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcgtq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 414–439

```
415 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
416   Возвращает vcgtq_u64(a, b)
417   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
418     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmpgt(a, b))
419     Ветка препроцессора — #else
420       Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
425       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_2_NATIVE)
426         Объявляет — __m128i sign_bit = _mm_set1_epi64x(INT64_MIN);
427         Записывает в r_.m128i значение _mm_cmpgt_epi64(_mm_xor_si128(a_.m128i, sign_bit), _mm_xor_si128(b_.m128i, sign_bit))
428         Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
429           Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
430           Ветка препроцессора — #else
431             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
432             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
432             Фрагмент с неоднозначным синтаксисом — i++)
433             Записывает в r_.values[i] значение simde_vcgtd_u64(a_.values[i], b_.values[i])
437       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099373"></a>

## simde_vcgt_f32

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 447 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcgt_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 447–467

```
448 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
449   Возвращает vcgt_f32(a, b)
450   Ветка препроцессора — #else
451     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
454     Объявляет — simde_uint32x2_private r_;
456     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
457       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
458       Ветка препроцессора — #else
459         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
460         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
460         Фрагмент с неоднозначным синтаксисом — i++)
461         Записывает в r_.values[i] значение simde_vcgts_f32(a_.values[i], b_.values[i])
465     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099374"></a>

## simde_vcgt_f64

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 475 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcgt_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST с фрагментами · строки 475–495

```
476 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
477   Возвращает vcgt_f64(a, b)
478   Ветка препроцессора — #else
479     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a), b_ = simde_float64x1_to_private(b);
482     Объявляет — simde_uint64x1_private r_;
484     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
485       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
486       Ветка препроцессора — #else
487         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
488         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
488         Фрагмент с неоднозначным синтаксисом — i++)
489         Записывает в r_.values[i] значение simde_vcgtd_f64(a_.values[i], b_.values[i])
493     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099375"></a>

## simde_vcgt_s8

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 503 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vcgt_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 503–525

```
504 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
505   Возвращает vcgt_s8(a, b)
506   Ветка препроцессора — #else
507     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
510     Объявляет — simde_uint8x8_private r_;
512     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
513       Записывает в r_.m64 значение _mm_cmpgt_pi8(a_.m64, b_.m64)
514       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
515         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
516         Ветка препроцессора — #else
517           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
518           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
518           Фрагмент с неоднозначным синтаксисом — i++)
519           Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? UINT8_MAX : 0
523     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099376"></a>

## simde_vcgt_s16

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 533 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vcgt_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 533–555

```
534 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
535   Возвращает vcgt_s16(a, b)
536   Ветка препроцессора — #else
537     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
540     Объявляет — simde_uint16x4_private r_;
542     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
543       Записывает в r_.m64 значение _mm_cmpgt_pi16(a_.m64, b_.m64)
544       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
545         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
546         Ветка препроцессора — #else
547           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
548           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
548           Фрагмент с неоднозначным синтаксисом — i++)
549           Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? UINT16_MAX : 0
553     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099377"></a>

## simde_vcgt_s32

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 563 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcgt_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 563–585

```
564 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
565   Возвращает vcgt_s32(a, b)
566   Ветка препроцессора — #else
567     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
570     Объявляет — simde_uint32x2_private r_;
572     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
573       Записывает в r_.m64 значение _mm_cmpgt_pi32(a_.m64, b_.m64)
574       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
575         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
576         Ветка препроцессора — #else
577           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
578           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
578           Фрагмент с неоднозначным синтаксисом — i++)
579           Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? UINT32_MAX : 0
583     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099378"></a>

## simde_vcgt_s64

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 593 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcgt_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 593–613

```
594 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
595   Возвращает vcgt_s64(a, b)
596   Ветка препроцессора — #else
597     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
600     Объявляет — simde_uint64x1_private r_;
602     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
603       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
604       Ветка препроцессора — #else
605         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
606         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
606         Фрагмент с неоднозначным синтаксисом — i++)
607         Записывает в r_.values[i] значение simde_vcgtd_s64(a_.values[i], b_.values[i])
611     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099379"></a>

## simde_vcgt_u8

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 621 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vcgt_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 621–644

```
622 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
623   Возвращает vcgt_u8(a, b)
624   Ветка препроцессора — #else
625     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
630     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
631       Объявляет — __m64 sign_bit = _mm_set1_pi8(INT8_MIN);
632       Записывает в r_.m64 значение _mm_cmpgt_pi8(_mm_xor_si64(a_.m64, sign_bit), _mm_xor_si64(b_.m64, sign_bit))
633       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
634         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
635         Ветка препроцессора — #else
636           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
637           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
637           Фрагмент с неоднозначным синтаксисом — i++)
638           Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? UINT8_MAX : 0
642     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099380"></a>

## simde_vcgt_u16

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 652 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vcgt_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 652–675

```
653 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
654   Возвращает vcgt_u16(a, b)
655   Ветка препроцессора — #else
656     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
661     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
662       Объявляет — __m64 sign_bit = _mm_set1_pi16(INT16_MIN);
663       Записывает в r_.m64 значение _mm_cmpgt_pi16(_mm_xor_si64(a_.m64, sign_bit), _mm_xor_si64(b_.m64, sign_bit))
664       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
665         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
666         Ветка препроцессора — #else
667           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
668           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
668           Фрагмент с неоднозначным синтаксисом — i++)
669           Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? UINT16_MAX : 0
673     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099381"></a>

## simde_vcgt_u32

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 683 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcgt_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 683–706

```
684 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
685   Возвращает vcgt_u32(a, b)
686   Ветка препроцессора — #else
687     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
692     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
693       Объявляет — __m64 sign_bit = _mm_set1_pi32(INT32_MIN);
694       Записывает в r_.m64 значение _mm_cmpgt_pi32(_mm_xor_si64(a_.m64, sign_bit), _mm_xor_si64(b_.m64, sign_bit))
695       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
696         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
697         Ветка препроцессора — #else
698           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
699           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
699           Фрагмент с неоднозначным синтаксисом — i++)
700           Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? UINT32_MAX : 0
704     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099382"></a>

## simde_vcgt_u64

Source/ThirdParty/simde/include/simde/arm/neon/cgt.h, строка 714 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcgt_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 714–734

```
715 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
716   Возвращает vcgt_u64(a, b)
717   Ветка препроцессора — #else
718     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b);
723     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
724       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > b_.values)
725       Ветка препроцессора — #else
726         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
727         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
727         Фрагмент с неоднозначным синтаксисом — i++)
728         Записывает в r_.values[i] значение simde_vcgtd_u64(a_.values[i], b_.values[i])
732     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099383"></a>

## simde_vcgtzd_s64

Source/ThirdParty/simde/include/simde/arm/neon/cgtz.h, строка 43 · function

```
simde_vcgtzd_s64(int64_t a)
```

AST с фрагментами · строки 43–49

```
44 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
45   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcgtzd_s64(a))
46   Ветка препроцессора — #else
47     Возвращает (a > 0) ? UINT64_MAX : 0
```

<a id="sym-2099384"></a>

## simde_vcgtzd_f64

Source/ThirdParty/simde/include/simde/arm/neon/cgtz.h, строка 57 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vcgtzd_f64(simde_float64_t a)
```

AST с фрагментами · строки 57–63

```
58 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
59   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcgtzd_f64(a))
60   Ветка препроцессора — #else
61     Возвращает (a > SIMDE_FLOAT64_C(0.0)) ? UINT64_MAX : 0
```

<a id="sym-2099385"></a>

## simde_vcgtzs_f32

Source/ThirdParty/simde/include/simde/arm/neon/cgtz.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vcgtzs_f32(simde_float32_t a)
```

AST с фрагментами · строки 71–77

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
73   Возвращает HEDLEY_STATIC_CAST(uint32_t, vcgtzs_f32(a))
74   Ветка препроцессора — #else
75     Возвращает (a > SIMDE_FLOAT32_C(0.0)) ? UINT32_MAX : 0
```

<a id="sym-2099386"></a>

## simde_vcgtzq_f32

Source/ThirdParty/simde/include/simde/arm/neon/cgtz.h, строка 85 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcgtzq_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 85–105

```
86 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
87   Возвращает vcgtzq_f32(a)
88   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
89     Возвращает simde_vcgtq_f32(a, simde_vdupq_n_f32(SIMDE_FLOAT32_C(0.0)))
90     Ветка препроцессора — #else
91       Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
92       Объявляет — simde_uint32x4_private r_;
94       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
95         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > SIMDE_FLOAT32_C(0.0))
96         Ветка препроцессора — #else
97           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
98           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
98           Фрагмент с неоднозначным синтаксисом — i++)
99           Записывает в r_.values[i] значение simde_vcgtzs_f32(a_.values[i])
103       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099387"></a>

## simde_vcgtzq_f64

Source/ThirdParty/simde/include/simde/arm/neon/cgtz.h, строка 113 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcgtzq_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 113–133

```
114 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
115   Возвращает vcgtzq_f64(a)
116   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
117     Возвращает simde_vcgtq_f64(a, simde_vdupq_n_f64(SIMDE_FLOAT64_C(0.0)))
118     Ветка препроцессора — #else
119       Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
120       Объявляет — simde_uint64x2_private r_;
122       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
123         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > SIMDE_FLOAT64_C(0.0))
124         Ветка препроцессора — #else
125           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
126           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
126           Фрагмент с неоднозначным синтаксисом — i++)
127           Записывает в r_.values[i] значение simde_vcgtzd_f64(a_.values[i])
131       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099388"></a>

## simde_vcgtzq_s8

Source/ThirdParty/simde/include/simde/arm/neon/cgtz.h, строка 141 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vcgtzq_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 141–161

```
142 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
143   Возвращает vcgtzq_s8(a)
144   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
145     Возвращает simde_vcgtq_s8(a, simde_vdupq_n_s8(0))
146     Ветка препроцессора — #else
147       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
148       Объявляет — simde_uint8x16_private r_;
150       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
151         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > 0)
152         Ветка препроцессора — #else
153           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
154           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
154           Фрагмент с неоднозначным синтаксисом — i++)
155           Записывает в r_.values[i] значение (a_.values[i] > 0) ? UINT8_MAX : 0
159       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099389"></a>

## simde_vcgtzq_s16

Source/ThirdParty/simde/include/simde/arm/neon/cgtz.h, строка 169 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vcgtzq_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 169–189

```
170 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
171   Возвращает vcgtzq_s16(a)
172   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
173     Возвращает simde_vcgtq_s16(a, simde_vdupq_n_s16(0))
174     Ветка препроцессора — #else
175       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
176       Объявляет — simde_uint16x8_private r_;
178       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
179         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > 0)
180         Ветка препроцессора — #else
181           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
182           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
182           Фрагмент с неоднозначным синтаксисом — i++)
183           Записывает в r_.values[i] значение (a_.values[i] > 0) ? UINT16_MAX : 0
187       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099390"></a>

## simde_vcgtzq_s32

Source/ThirdParty/simde/include/simde/arm/neon/cgtz.h, строка 197 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcgtzq_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 197–217

```
198 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
199   Возвращает vcgtzq_s32(a)
200   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
201     Возвращает simde_vcgtq_s32(a, simde_vdupq_n_s32(0))
202     Ветка препроцессора — #else
203       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
204       Объявляет — simde_uint32x4_private r_;
206       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
207         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > 0)
208         Ветка препроцессора — #else
209           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
210           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
210           Фрагмент с неоднозначным синтаксисом — i++)
211           Записывает в r_.values[i] значение (a_.values[i] > 0) ? UINT32_MAX : 0
215       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099391"></a>

## simde_vcgtzq_s64

Source/ThirdParty/simde/include/simde/arm/neon/cgtz.h, строка 225 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcgtzq_s64(simde_int64x2_t a)
```

AST с фрагментами · строки 225–245

```
226 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
227   Возвращает vcgtzq_s64(a)
228   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
229     Возвращает simde_vcgtq_s64(a, simde_vdupq_n_s64(0))
230     Ветка препроцессора — #else
231       Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
232       Объявляет — simde_uint64x2_private r_;
234       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
235         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > 0)
236         Ветка препроцессора — #else
237           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
238           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
238           Фрагмент с неоднозначным синтаксисом — i++)
239           Записывает в r_.values[i] значение simde_vcgtzd_s64(a_.values[i])
243       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099392"></a>

## simde_vcgtz_f32

Source/ThirdParty/simde/include/simde/arm/neon/cgtz.h, строка 253 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcgtz_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 253–273

```
254 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
255   Возвращает vcgtz_f32(a)
256   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
257     Возвращает simde_vcgt_f32(a, simde_vdup_n_f32(SIMDE_FLOAT32_C(0.0)))
258     Ветка препроцессора — #else
259       Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
260       Объявляет — simde_uint32x2_private r_;
262       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
263         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > SIMDE_FLOAT32_C(0.0))
264         Ветка препроцессора — #else
265           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
266           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
266           Фрагмент с неоднозначным синтаксисом — i++)
267           Записывает в r_.values[i] значение simde_vcgtzs_f32(a_.values[i])
271       Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099393"></a>

## simde_vcgtz_f64

Source/ThirdParty/simde/include/simde/arm/neon/cgtz.h, строка 281 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcgtz_f64(simde_float64x1_t a)
```

AST с фрагментами · строки 281–301

```
282 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
283   Возвращает vcgtz_f64(a)
284   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
285     Возвращает simde_vcgt_f64(a, simde_vdup_n_f64(SIMDE_FLOAT64_C(0.0)))
286     Ветка препроцессора — #else
287       Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a);
288       Объявляет — simde_uint64x1_private r_;
290       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
291         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > SIMDE_FLOAT64_C(0.0))
292         Ветка препроцессора — #else
293           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
294           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
294           Фрагмент с неоднозначным синтаксисом — i++)
295           Записывает в r_.values[i] значение simde_vcgtzd_f64(a_.values[i])
299       Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099394"></a>

## simde_vcgtz_s8

Source/ThirdParty/simde/include/simde/arm/neon/cgtz.h, строка 309 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vcgtz_s8(simde_int8x8_t a)
```

AST с фрагментами · строки 309–329

```
310 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
311   Возвращает vcgtz_s8(a)
312   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
313     Возвращает simde_vcgt_s8(a, simde_vdup_n_s8(0))
314     Ветка препроцессора — #else
315       Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
316       Объявляет — simde_uint8x8_private r_;
318       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
319         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > 0)
320         Ветка препроцессора — #else
321           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
322           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
322           Фрагмент с неоднозначным синтаксисом — i++)
323           Записывает в r_.values[i] значение (a_.values[i] > 0) ? UINT8_MAX : 0
327       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099395"></a>

## simde_vcgtz_s16

Source/ThirdParty/simde/include/simde/arm/neon/cgtz.h, строка 337 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vcgtz_s16(simde_int16x4_t a)
```

AST с фрагментами · строки 337–357

```
338 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
339   Возвращает vcgtz_s16(a)
340   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
341     Возвращает simde_vcgt_s16(a, simde_vdup_n_s16(0))
342     Ветка препроцессора — #else
343       Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
344       Объявляет — simde_uint16x4_private r_;
346       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
347         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > 0)
348         Ветка препроцессора — #else
349           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
350           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
350           Фрагмент с неоднозначным синтаксисом — i++)
351           Записывает в r_.values[i] значение (a_.values[i] > 0) ? UINT16_MAX : 0
355       Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099396"></a>

## simde_vcgtz_s32

Source/ThirdParty/simde/include/simde/arm/neon/cgtz.h, строка 365 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcgtz_s32(simde_int32x2_t a)
```

AST с фрагментами · строки 365–385

```
366 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
367   Возвращает vcgtz_s32(a)
368   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
369     Возвращает simde_vcgt_s32(a, simde_vdup_n_s32(0))
370     Ветка препроцессора — #else
371       Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
372       Объявляет — simde_uint32x2_private r_;
374       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
375         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > 0)
376         Ветка препроцессора — #else
377           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
378           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
378           Фрагмент с неоднозначным синтаксисом — i++)
379           Записывает в r_.values[i] значение (a_.values[i] > 0) ? UINT32_MAX : 0
383       Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099397"></a>

## simde_vcgtz_s64

Source/ThirdParty/simde/include/simde/arm/neon/cgtz.h, строка 393 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcgtz_s64(simde_int64x1_t a)
```

AST с фрагментами · строки 393–413

```
394 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
395   Возвращает vcgtz_s64(a)
396   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
397     Возвращает simde_vcgt_s64(a, simde_vdup_n_s64(0))
398     Ветка препроцессора — #else
399       Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a);
400       Объявляет — simde_uint64x1_private r_;
402       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
403         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > 0)
404         Ветка препроцессора — #else
405           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
406           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
406           Фрагмент с неоднозначным синтаксисом — i++)
407           Записывает в r_.values[i] значение simde_vcgtzd_s64(a_.values[i])
411       Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099398"></a>

## simde_vcled_f64

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 39 · function

```
simde_vcled_f64(simde_float64_t a,simde_float64_t b)
```

AST с фрагментами · строки 39–45

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
41   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcled_f64(a, b))
42   Ветка препроцессора — #else
43     Возвращает (a <= b) ? UINT64_MAX : 0
```

<a id="sym-2099399"></a>

## simde_vcled_s64

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vcled_s64(int64_t a,int64_t b)
```

AST с фрагментами · строки 53–59

```
54 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
55   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcled_s64(a, b))
56   Ветка препроцессора — #else
57     Возвращает (a <= b) ? UINT64_MAX : 0
```

<a id="sym-2099400"></a>

## simde_vcled_u64

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vcled_u64(uint64_t a,uint64_t b)
```

AST с фрагментами · строки 67–73

```
68 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
69   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcled_u64(a, b))
70   Ветка препроцессора — #else
71     Возвращает (a <= b) ? UINT64_MAX : 0
```

<a id="sym-2099401"></a>

## simde_vcles_f32

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vcles_f32(simde_float32_t a,simde_float32_t b)
```

AST с фрагментами · строки 81–87

```
82 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
83   Возвращает HEDLEY_STATIC_CAST(uint32_t, vcles_f32(a, b))
84   Ветка препроцессора — #else
85     Возвращает (a <= b) ? UINT32_MAX : 0
```

<a id="sym-2099402"></a>

## simde_vcleq_f32

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 95 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcleq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 95–121

```
96 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
97   Возвращает vcleq_f32(a, b)
98   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
99     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmple(a, b))
100     Ветка препроцессора — #else
101       Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
104       Объявляет — simde_uint32x4_private r_;
106       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
107         Записывает в r_.m128i значение _mm_castps_si128(_mm_cmple_ps(a_.m128, b_.m128))
108         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
109           Записывает в r_.v128 значение wasm_f32x4_le(a_.v128, b_.v128)
110           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
111             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
112             Ветка препроцессора — #else
113               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
114               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
114               Фрагмент с неоднозначным синтаксисом — i++)
115               Записывает в r_.values[i] значение simde_vcles_f32(a_.values[i], b_.values[i])
119       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099403"></a>

## simde_vcleq_f64

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 129 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcleq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 129–155

```
130 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
131   Возвращает vcleq_f64(a, b)
132   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
133     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmple(a, b))
134     Ветка препроцессора — #else
135       Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
138       Объявляет — simde_uint64x2_private r_;
140       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
141         Записывает в r_.m128i значение _mm_castpd_si128(_mm_cmple_pd(a_.m128d, b_.m128d))
142         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
143           Записывает в r_.v128 значение wasm_f64x2_le(a_.v128, b_.v128)
144           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
145             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
146             Ветка препроцессора — #else
147               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
148               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
148               Фрагмент с неоднозначным синтаксисом — i++)
149               Записывает в r_.values[i] значение simde_vcled_f64(a_.values[i], b_.values[i])
153       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099404"></a>

## simde_vcleq_s8

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 163 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vcleq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 163–189

```
164 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
165   Возвращает vcleq_s8(a, b)
166   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
167     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_cmple(a, b))
168     Ветка препроцессора — #else
169       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
172       Объявляет — simde_uint8x16_private r_;
174       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
175         Записывает в r_.m128i значение _mm_or_si128(_mm_cmpgt_epi8(b_.m128i, a_.m128i), _mm_cmpeq_epi8(a_.m128i, b_.m128i))
176         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
177           Записывает в r_.v128 значение wasm_i8x16_le(a_.v128, b_.v128)
178           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
179             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
180             Ветка препроцессора — #else
181               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
182               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
182               Фрагмент с неоднозначным синтаксисом — i++)
183               Записывает в r_.values[i] значение (a_.values[i] <= b_.values[i]) ? UINT8_MAX : 0
187       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099405"></a>

## simde_vcleq_s16

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 197 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vcleq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 197–223

```
198 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
199   Возвращает vcleq_s16(a, b)
200   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
201     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_cmple(a, b))
202     Ветка препроцессора — #else
203       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
206       Объявляет — simde_uint16x8_private r_;
208       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
209         Записывает в r_.m128i значение _mm_or_si128(_mm_cmpgt_epi16(b_.m128i, a_.m128i), _mm_cmpeq_epi16(a_.m128i, b_.m128i))
210         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
211           Записывает в r_.v128 значение wasm_i16x8_le(a_.v128, b_.v128)
212           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
213             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
214             Ветка препроцессора — #else
215               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
216               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
216               Фрагмент с неоднозначным синтаксисом — i++)
217               Записывает в r_.values[i] значение (a_.values[i] <= b_.values[i]) ? UINT16_MAX : 0
221       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099406"></a>

## simde_vcleq_s32

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 231 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcleq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 231–257

```
232 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
233   Возвращает vcleq_s32(a, b)
234   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
235     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmple(a, b))
236     Ветка препроцессора — #else
237       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
240       Объявляет — simde_uint32x4_private r_;
242       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
243         Записывает в r_.m128i значение _mm_or_si128(_mm_cmpgt_epi32(b_.m128i, a_.m128i), _mm_cmpeq_epi32(a_.m128i, b_.m128i))
244         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
245           Записывает в r_.v128 значение wasm_i32x4_le(a_.v128, b_.v128)
246           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
247             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
248             Ветка препроцессора — #else
249               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
250               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
250               Фрагмент с неоднозначным синтаксисом — i++)
251               Записывает в r_.values[i] значение (a_.values[i] <= b_.values[i]) ? UINT32_MAX : 0
255       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099407"></a>

## simde_vcleq_s64

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 265 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcleq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 265–291

```
266 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
267   Возвращает vcleq_s64(a, b)
268   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
269     Возвращает vreinterpretq_u64_s32(vmvnq_s32(vreinterpretq_s32_s64(vshrq_n_s64(vqsubq_s64(b, a), 63))))
270     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
271       Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmple(a, b))
272       Ветка препроцессора — #else
273         Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
276         Объявляет — simde_uint64x2_private r_;
278         Ветка препроцессора — #if defined(SIMDE_X86_SSE4_2_NATIVE)
279           Записывает в r_.m128i значение _mm_or_si128(_mm_cmpgt_epi64(b_.m128i, a_.m128i), _mm_cmpeq_epi64(a_.m128i, b_.m128i))
280           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
281             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
282             Ветка препроцессора — #else
283               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
284               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
284               Фрагмент с неоднозначным синтаксисом — i++)
285               Записывает в r_.values[i] значение simde_vcled_s64(a_.values[i], b_.values[i])
289         Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099408"></a>

## simde_vcleq_u8

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 299 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vcleq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 299–330

```
300 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
301   Возвращает vcleq_u8(a, b)
302   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
303     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_cmple(a, b))
304     Ветка препроцессора — #else
305       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
310       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
312         Записывает в r_.m128i значение _mm_cmpeq_epi8( _mm_min_epu8(a_.m128i, b_.m128i), a_.m128i )
317         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
318           Записывает в r_.v128 значение wasm_u8x16_le(a_.v128, b_.v128)
319           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
320             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
321             Ветка препроцессора — #else
322               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
323               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
323               Фрагмент с неоднозначным синтаксисом — i++)
324               Записывает в r_.values[i] значение (a_.values[i] <= b_.values[i]) ? UINT8_MAX : 0
328       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099409"></a>

## simde_vcleq_u16

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 338 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vcleq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 338–378

```
339 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
340   Возвращает vcleq_u16(a, b)
341   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
342     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_cmple(a, b))
343     Ветка препроцессора — #else
344       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
349       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
350         Записывает в r_.m128i значение _mm_cmpeq_epi16( _mm_min_epu16(a_.m128i, b_.m128i), a_.m128i )
355         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
356           Объявляет — __m128i sign_bits = _mm_set1_epi16(INT16_MIN);
357           Записывает в r_.m128i значение _mm_or_si128( _mm_cmpgt_epi16( _mm_xor_si128(b_.m128i, sign_bits), _mm_xor_si128(a_.m128i, sign_bits) ), _mm_cmpeq_epi16(a_.m128i, b_.m128i) )
365           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
366             Записывает в r_.v128 значение wasm_u16x8_le(a_.v128, b_.v128)
367             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
368               Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
369               Ветка препроцессора — #else
370                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
371                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
371                 Фрагмент с неоднозначным синтаксисом — i++)
372                 Записывает в r_.values[i] значение (a_.values[i] <= b_.values[i]) ? UINT16_MAX : 0
376       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099410"></a>

## simde_vcleq_u32

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 386 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcleq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 386–426

```
387 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
388   Возвращает vcleq_u32(a, b)
389   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
390     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmple(a, b))
391     Ветка препроцессора — #else
392       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
397       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
398         Записывает в r_.m128i значение _mm_cmpeq_epi32( _mm_min_epu32(a_.m128i, b_.m128i), a_.m128i )
403         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
404           Объявляет — __m128i sign_bits = _mm_set1_epi32(INT32_MIN);
405           Записывает в r_.m128i значение _mm_or_si128( _mm_cmpgt_epi32( _mm_xor_si128(b_.m128i, sign_bits), _mm_xor_si128(a_.m128i, sign_bits) ), _mm_cmpeq_epi32(a_.m128i, b_.m128i) )
413           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
414             Записывает в r_.v128 значение wasm_u32x4_le(a_.v128, b_.v128)
415             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
416               Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
417               Ветка препроцессора — #else
418                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
419                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
419                 Фрагмент с неоднозначным синтаксисом — i++)
420                 Записывает в r_.values[i] значение (a_.values[i] <= b_.values[i]) ? UINT32_MAX : 0
424       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099411"></a>

## simde_vcleq_u64

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 434 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcleq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 434–472

```
435 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
436   Возвращает vcleq_u64(a, b)
437   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
438     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmple(a, b))
439     Ветка препроцессора — #else
440       Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
445       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
446         Записывает в r_.m128i значение _mm_cmpeq_epi64( _mm_min_epu64(a_.m128i, b_.m128i), a_.m128i )
451         Ветка препроцессора — #elif defined(SIMDE_X86_SSE4_2_NATIVE)
452           Объявляет — __m128i sign_bits = _mm_set1_epi64x(INT64_MIN);
453           Записывает в r_.m128i значение _mm_or_si128( _mm_cmpgt_epi64( _mm_xor_si128(b_.m128i, sign_bits), _mm_xor_si128(a_.m128i, sign_bits) ), _mm_cmpeq_epi64(a_.m128i, b_.m128i) )
461           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
462             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
463             Ветка препроцессора — #else
464               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
465               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
465               Фрагмент с неоднозначным синтаксисом — i++)
466               Записывает в r_.values[i] значение simde_vcled_u64(a_.values[i], b_.values[i])
470       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099412"></a>

## simde_vcle_f32

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 480 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcle_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 480–500

```
481 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
482   Возвращает vcle_f32(a, b)
483   Ветка препроцессора — #else
484     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
487     Объявляет — simde_uint32x2_private r_;
489     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
490       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
491       Ветка препроцессора — #else
492         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
493         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
493         Фрагмент с неоднозначным синтаксисом — i++)
494         Записывает в r_.values[i] значение simde_vcles_f32(a_.values[i], b_.values[i])
498     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099413"></a>

## simde_vcle_f64

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 508 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcle_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST с фрагментами · строки 508–528

```
509 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
510   Возвращает vcle_f64(a, b)
511   Ветка препроцессора — #else
512     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a), b_ = simde_float64x1_to_private(b);
515     Объявляет — simde_uint64x1_private r_;
517     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
518       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
519       Ветка препроцессора — #else
520         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
521         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
521         Фрагмент с неоднозначным синтаксисом — i++)
522         Записывает в r_.values[i] значение simde_vcled_f64(a_.values[i], b_.values[i])
526     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099414"></a>

## simde_vcle_s8

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 536 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vcle_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 536–558

```
537 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
538   Возвращает vcle_s8(a, b)
539   Ветка препроцессора — #else
540     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
543     Объявляет — simde_uint8x8_private r_;
545     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
546       Записывает в r_.m64 значение _mm_or_si64(_mm_cmpgt_pi8(b_.m64, a_.m64), _mm_cmpeq_pi8(a_.m64, b_.m64))
547       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
548         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
549         Ветка препроцессора — #else
550           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
551           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
551           Фрагмент с неоднозначным синтаксисом — i++)
552           Записывает в r_.values[i] значение (a_.values[i] <= b_.values[i]) ? UINT8_MAX : 0
556     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099415"></a>

## simde_vcle_s16

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 566 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vcle_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 566–588

```
567 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
568   Возвращает vcle_s16(a, b)
569   Ветка препроцессора — #else
570     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
573     Объявляет — simde_uint16x4_private r_;
575     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
576       Записывает в r_.m64 значение _mm_or_si64(_mm_cmpgt_pi16(b_.m64, a_.m64), _mm_cmpeq_pi16(a_.m64, b_.m64))
577       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
578         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
579         Ветка препроцессора — #else
580           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
581           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
581           Фрагмент с неоднозначным синтаксисом — i++)
582           Записывает в r_.values[i] значение (a_.values[i] <= b_.values[i]) ? UINT16_MAX : 0
586     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099416"></a>

## simde_vcle_s32

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 596 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcle_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 596–618

```
597 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
598   Возвращает vcle_s32(a, b)
599   Ветка препроцессора — #else
600     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
603     Объявляет — simde_uint32x2_private r_;
605     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
606       Записывает в r_.m64 значение _mm_or_si64(_mm_cmpgt_pi32(b_.m64, a_.m64), _mm_cmpeq_pi32(a_.m64, b_.m64))
607       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
608         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
609         Ветка препроцессора — #else
610           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
611           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
611           Фрагмент с неоднозначным синтаксисом — i++)
612           Записывает в r_.values[i] значение (a_.values[i] <= b_.values[i]) ? UINT32_MAX : 0
616     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099417"></a>

## simde_vcle_s64

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 626 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcle_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 626–646

```
627 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
628   Возвращает vcle_s64(a, b)
629   Ветка препроцессора — #else
630     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
633     Объявляет — simde_uint64x1_private r_;
635     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
636       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
637       Ветка препроцессора — #else
638         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
639         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
639         Фрагмент с неоднозначным синтаксисом — i++)
640         Записывает в r_.values[i] значение simde_vcled_s64(a_.values[i], b_.values[i])
644     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099418"></a>

## simde_vcle_u8

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 654 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vcle_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 654–677

```
655 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
656   Возвращает vcle_u8(a, b)
657   Ветка препроцессора — #else
658     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
663     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
664       Объявляет — __m64 sign_bits = _mm_set1_pi8(INT8_MIN);
665       Записывает в r_.m64 значение _mm_or_si64(_mm_cmpgt_pi8(_mm_xor_si64(b_.m64, sign_bits), _mm_xor_si64(a_.m64, sign_bits)), _mm_cmpeq_pi8(a_.m64, b_.m64))
666       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
667         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
668         Ветка препроцессора — #else
669           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
670           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
670           Фрагмент с неоднозначным синтаксисом — i++)
671           Записывает в r_.values[i] значение (a_.values[i] <= b_.values[i]) ? UINT8_MAX : 0
675     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099419"></a>

## simde_vcle_u16

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 685 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vcle_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 685–708

```
686 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
687   Возвращает vcle_u16(a, b)
688   Ветка препроцессора — #else
689     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
694     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
695       Объявляет — __m64 sign_bits = _mm_set1_pi16(INT16_MIN);
696       Записывает в r_.m64 значение _mm_or_si64(_mm_cmpgt_pi16(_mm_xor_si64(b_.m64, sign_bits), _mm_xor_si64(a_.m64, sign_bits)), _mm_cmpeq_pi16(a_.m64, b_.m64))
697       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
698         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
699         Ветка препроцессора — #else
700           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
701           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
701           Фрагмент с неоднозначным синтаксисом — i++)
702           Записывает в r_.values[i] значение (a_.values[i] <= b_.values[i]) ? UINT16_MAX : 0
706     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099420"></a>

## simde_vcle_u32

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 716 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcle_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 716–739

```
717 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
718   Возвращает vcle_u32(a, b)
719   Ветка препроцессора — #else
720     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
725     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
726       Объявляет — __m64 sign_bits = _mm_set1_pi32(INT32_MIN);
727       Записывает в r_.m64 значение _mm_or_si64(_mm_cmpgt_pi32(_mm_xor_si64(b_.m64, sign_bits), _mm_xor_si64(a_.m64, sign_bits)), _mm_cmpeq_pi32(a_.m64, b_.m64))
728       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
729         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
730         Ветка препроцессора — #else
731           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
732           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
732           Фрагмент с неоднозначным синтаксисом — i++)
733           Записывает в r_.values[i] значение (a_.values[i] <= b_.values[i]) ? UINT32_MAX : 0
737     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099421"></a>

## simde_vcle_u64

Source/ThirdParty/simde/include/simde/arm/neon/cle.h, строка 747 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcle_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 747–767

```
748 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
749   Возвращает vcle_u64(a, b)
750   Ветка препроцессора — #else
751     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b);
756     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
757       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= b_.values)
758       Ветка препроцессора — #else
759         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
760         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
760         Фрагмент с неоднозначным синтаксисом — i++)
761         Записывает в r_.values[i] значение simde_vcled_u64(a_.values[i], b_.values[i])
765     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099422"></a>

## simde_vclezd_s64

Source/ThirdParty/simde/include/simde/arm/neon/clez.h, строка 41 · function

```
simde_vclezd_s64(int64_t a)
```

AST с фрагментами · строки 41–47

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
43   Возвращает HEDLEY_STATIC_CAST(uint64_t, vclezd_s64(a))
44   Ветка препроцессора — #else
45     Возвращает (a <= 0) ? UINT64_MAX : 0
```

<a id="sym-2099423"></a>

## simde_vclezd_f64

Source/ThirdParty/simde/include/simde/arm/neon/clez.h, строка 55 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vclezd_f64(simde_float64_t a)
```

AST с фрагментами · строки 55–61

```
56 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
57   Возвращает HEDLEY_STATIC_CAST(uint64_t, vclezd_f64(a))
58   Ветка препроцессора — #else
59     Возвращает (a <= SIMDE_FLOAT64_C(0.0)) ? UINT64_MAX : 0
```

<a id="sym-2099424"></a>

## simde_vclezs_f32

Source/ThirdParty/simde/include/simde/arm/neon/clez.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vclezs_f32(simde_float32_t a)
```

AST с фрагментами · строки 69–75

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
71   Возвращает HEDLEY_STATIC_CAST(uint32_t, vclezs_f32(a))
72   Ветка препроцессора — #else
73     Возвращает (a <= SIMDE_FLOAT32_C(0.0)) ? UINT32_MAX : 0
```

<a id="sym-2099425"></a>

## simde_vclezq_f32

Source/ThirdParty/simde/include/simde/arm/neon/clez.h, строка 83 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vclezq_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 83–103

```
84 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
85   Возвращает vclezq_f32(a)
86   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
87     Возвращает simde_vcleq_f32(a, simde_vdupq_n_f32(SIMDE_FLOAT32_C(0.0)))
88     Ветка препроцессора — #else
89       Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
90       Объявляет — simde_uint32x4_private r_;
92       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
93         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= SIMDE_FLOAT32_C(0.0))
94         Ветка препроцессора — #else
95           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
96           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
96           Фрагмент с неоднозначным синтаксисом — i++)
97           Записывает в r_.values[i] значение (a_.values[i] <= SIMDE_FLOAT32_C(0.0)) ? UINT32_MAX : 0
101       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099426"></a>

## simde_vclezq_f64

Source/ThirdParty/simde/include/simde/arm/neon/clez.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vclezq_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 111–131

```
112 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
113   Возвращает vclezq_f64(a)
114   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
115     Возвращает simde_vcleq_f64(a, simde_vdupq_n_f64(SIMDE_FLOAT64_C(0.0)))
116     Ветка препроцессора — #else
117       Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
118       Объявляет — simde_uint64x2_private r_;
120       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
121         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= SIMDE_FLOAT64_C(0.0))
122         Ветка препроцессора — #else
123           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
124           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
124           Фрагмент с неоднозначным синтаксисом — i++)
125           Записывает в r_.values[i] значение (a_.values[i] <= SIMDE_FLOAT64_C(0.0)) ? UINT64_MAX : 0
129       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099427"></a>

## simde_vclezq_s8

Source/ThirdParty/simde/include/simde/arm/neon/clez.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vclezq_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 139–159

```
140 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
141   Возвращает vclezq_s8(a)
142   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
143     Возвращает simde_vcleq_s8(a, simde_vdupq_n_s8(0))
144     Ветка препроцессора — #else
145       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
146       Объявляет — simde_uint8x16_private r_;
148       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
149         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= 0)
150         Ветка препроцессора — #else
151           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
152           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
152           Фрагмент с неоднозначным синтаксисом — i++)
153           Записывает в r_.values[i] значение (a_.values[i] <= 0) ? UINT8_MAX : 0
157       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099428"></a>

## simde_vclezq_s16

Source/ThirdParty/simde/include/simde/arm/neon/clez.h, строка 167 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vclezq_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 167–187

```
168 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
169   Возвращает vclezq_s16(a)
170   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
171     Возвращает simde_vcleq_s16(a, simde_vdupq_n_s16(0))
172     Ветка препроцессора — #else
173       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
174       Объявляет — simde_uint16x8_private r_;
176       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
177         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= 0)
178         Ветка препроцессора — #else
179           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
180           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
180           Фрагмент с неоднозначным синтаксисом — i++)
181           Записывает в r_.values[i] значение (a_.values[i] <= 0) ? UINT16_MAX : 0
185       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099429"></a>

## simde_vclezq_s32

Source/ThirdParty/simde/include/simde/arm/neon/clez.h, строка 195 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vclezq_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 195–215

```
196 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
197   Возвращает vclezq_s32(a)
198   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
199     Возвращает simde_vcleq_s32(a, simde_vdupq_n_s32(0))
200     Ветка препроцессора — #else
201       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
202       Объявляет — simde_uint32x4_private r_;
204       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
205         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= 0)
206         Ветка препроцессора — #else
207           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
208           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
208           Фрагмент с неоднозначным синтаксисом — i++)
209           Записывает в r_.values[i] значение (a_.values[i] <= 0) ? UINT32_MAX : 0
213       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099430"></a>

## simde_vclezq_s64

Source/ThirdParty/simde/include/simde/arm/neon/clez.h, строка 223 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vclezq_s64(simde_int64x2_t a)
```

AST с фрагментами · строки 223–243

```
224 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
225   Возвращает vclezq_s64(a)
226   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
227     Возвращает simde_vcleq_s64(a, simde_vdupq_n_s64(0))
228     Ветка препроцессора — #else
229       Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
230       Объявляет — simde_uint64x2_private r_;
232       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
233         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= 0)
234         Ветка препроцессора — #else
235           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
236           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
236           Фрагмент с неоднозначным синтаксисом — i++)
237           Записывает в r_.values[i] значение (a_.values[i] <= 0) ? UINT64_MAX : 0
241       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099431"></a>

## simde_vclez_f32

Source/ThirdParty/simde/include/simde/arm/neon/clez.h, строка 251 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vclez_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 251–271

```
252 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
253   Возвращает vclez_f32(a)
254   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
255     Возвращает simde_vcle_f32(a, simde_vdup_n_f32(SIMDE_FLOAT32_C(0.0)))
256     Ветка препроцессора — #else
257       Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
258       Объявляет — simde_uint32x2_private r_;
260       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
261         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= SIMDE_FLOAT32_C(0.0))
262         Ветка препроцессора — #else
263           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
264           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
264           Фрагмент с неоднозначным синтаксисом — i++)
265           Записывает в r_.values[i] значение (a_.values[i] <= SIMDE_FLOAT32_C(0.0)) ? UINT32_MAX : 0
269       Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099432"></a>

## simde_vclez_f64

Source/ThirdParty/simde/include/simde/arm/neon/clez.h, строка 279 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vclez_f64(simde_float64x1_t a)
```

AST с фрагментами · строки 279–299

```
280 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
281   Возвращает vclez_f64(a)
282   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
283     Возвращает simde_vcle_f64(a, simde_vdup_n_f64(SIMDE_FLOAT64_C(0.0)))
284     Ветка препроцессора — #else
285       Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a);
286       Объявляет — simde_uint64x1_private r_;
288       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
289         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= SIMDE_FLOAT64_C(0.0))
290         Ветка препроцессора — #else
291           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
292           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
292           Фрагмент с неоднозначным синтаксисом — i++)
293           Записывает в r_.values[i] значение (a_.values[i] <= SIMDE_FLOAT64_C(0.0)) ? UINT64_MAX : 0
297       Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099433"></a>

## simde_vclez_s8

Source/ThirdParty/simde/include/simde/arm/neon/clez.h, строка 307 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vclez_s8(simde_int8x8_t a)
```

AST с фрагментами · строки 307–327

```
308 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
309   Возвращает vclez_s8(a)
310   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
311     Возвращает simde_vcle_s8(a, simde_vdup_n_s8(0))
312     Ветка препроцессора — #else
313       Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
314       Объявляет — simde_uint8x8_private r_;
316       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
317         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= 0)
318         Ветка препроцессора — #else
319           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
320           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
320           Фрагмент с неоднозначным синтаксисом — i++)
321           Записывает в r_.values[i] значение (a_.values[i] <= 0) ? UINT8_MAX : 0
325       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099434"></a>

## simde_vclez_s16

Source/ThirdParty/simde/include/simde/arm/neon/clez.h, строка 335 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vclez_s16(simde_int16x4_t a)
```

AST с фрагментами · строки 335–355

```
336 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
337   Возвращает vclez_s16(a)
338   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
339     Возвращает simde_vcle_s16(a, simde_vdup_n_s16(0))
340     Ветка препроцессора — #else
341       Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
342       Объявляет — simde_uint16x4_private r_;
344       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
345         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= 0)
346         Ветка препроцессора — #else
347           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
348           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
348           Фрагмент с неоднозначным синтаксисом — i++)
349           Записывает в r_.values[i] значение (a_.values[i] <= 0) ? UINT16_MAX : 0
353       Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099435"></a>

## simde_vclez_s32

Source/ThirdParty/simde/include/simde/arm/neon/clez.h, строка 363 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vclez_s32(simde_int32x2_t a)
```

AST с фрагментами · строки 363–383

```
364 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
365   Возвращает vclez_s32(a)
366   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
367     Возвращает simde_vcle_s32(a, simde_vdup_n_s32(0))
368     Ветка препроцессора — #else
369       Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
370       Объявляет — simde_uint32x2_private r_;
372       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
373         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= 0)
374         Ветка препроцессора — #else
375           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
376           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
376           Фрагмент с неоднозначным синтаксисом — i++)
377           Записывает в r_.values[i] значение (a_.values[i] <= 0) ? UINT32_MAX : 0
381       Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099436"></a>

## simde_vclez_s64

Source/ThirdParty/simde/include/simde/arm/neon/clez.h, строка 391 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vclez_s64(simde_int64x1_t a)
```

AST с фрагментами · строки 391–411

```
392 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
393   Возвращает vclez_s64(a)
394   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
395     Возвращает simde_vcle_s64(a, simde_vdup_n_s64(0))
396     Ветка препроцессора — #else
397       Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a);
398       Объявляет — simde_uint64x1_private r_;
400       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
401         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values <= 0)
402         Ветка препроцессора — #else
403           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
404           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
404           Фрагмент с неоднозначным синтаксисом — i++)
405           Записывает в r_.values[i] значение (a_.values[i] <= 0) ? UINT64_MAX : 0
409       Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099437"></a>

## simde_vcls_s8

Source/ThirdParty/simde/include/simde/arm/neon/cls.h, строка 45 · function

```
simde_vcls_s8(simde_int8x8_t a)
```

AST · строки 45–51

```
46 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
47   Возвращает vcls_s8(a)
48   Ветка препроцессора — #else
49     Возвращает simde_vsub_s8(simde_vclz_s8(simde_vbsl_s8(simde_vcltz_s8(a), simde_vmvn_s8(a), a)), simde_vdup_n_s8(INT8_C(1)))
```

<a id="sym-2099438"></a>

## simde_vcls_s16

Source/ThirdParty/simde/include/simde/arm/neon/cls.h, строка 62 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vcls_s16(simde_int16x4_t a)
```

AST · строки 62–68

```
63 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
64   Возвращает vcls_s16(a)
65   Ветка препроцессора — #else
66     Возвращает simde_vsub_s16(simde_vclz_s16(simde_vbsl_s16(simde_vcltz_s16(a), simde_vmvn_s16(a), a)), simde_vdup_n_s16(INT16_C(1)))
```

<a id="sym-2099439"></a>

## simde_vcls_s32

Source/ThirdParty/simde/include/simde/arm/neon/cls.h, строка 79 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vcls_s32(simde_int32x2_t a)
```

AST · строки 79–85

```
80 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
81   Возвращает vcls_s32(a)
82   Ветка препроцессора — #else
83     Возвращает simde_vsub_s32(simde_vclz_s32(simde_vbsl_s32(simde_vcltz_s32(a), simde_vmvn_s32(a), a)), simde_vdup_n_s32(INT32_C(1)))
```

<a id="sym-2099440"></a>

## simde_vclsq_s8

Source/ThirdParty/simde/include/simde/arm/neon/cls.h, строка 96 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vclsq_s8(simde_int8x16_t a)
```

AST · строки 96–102

```
97 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
98   Возвращает vclsq_s8(a)
99   Ветка препроцессора — #else
100     Возвращает simde_vsubq_s8(simde_vclzq_s8(simde_vbslq_s8(simde_vcltzq_s8(a), simde_vmvnq_s8(a), a)), simde_vdupq_n_s8(INT8_C(1)))
```

<a id="sym-2099441"></a>

## simde_vclsq_s16

Source/ThirdParty/simde/include/simde/arm/neon/cls.h, строка 113 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vclsq_s16(simde_int16x8_t a)
```

AST · строки 113–119

```
114 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
115   Возвращает vclsq_s16(a)
116   Ветка препроцессора — #else
117     Возвращает simde_vsubq_s16(simde_vclzq_s16(simde_vbslq_s16(simde_vcltzq_s16(a), simde_vmvnq_s16(a), a)), simde_vdupq_n_s16(INT16_C(1)))
```

<a id="sym-2099442"></a>

## simde_vclsq_s32

Source/ThirdParty/simde/include/simde/arm/neon/cls.h, строка 130 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vclsq_s32(simde_int32x4_t a)
```

AST · строки 130–136

```
131 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
132   Возвращает vclsq_s32(a)
133   Ветка препроцессора — #else
134     Возвращает simde_vsubq_s32(simde_vclzq_s32(simde_vbslq_s32(simde_vcltzq_s32(a), simde_vmvnq_s32(a), a)), simde_vdupq_n_s32(INT32_C(1)))
```

<a id="sym-2099443"></a>

## simde_vcltd_f64

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 40 · function

```
simde_vcltd_f64(simde_float64_t a,simde_float64_t b)
```

AST с фрагментами · строки 40–46

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
42   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcltd_f64(a, b))
43   Ветка препроцессора — #else
44     Возвращает (a < b) ? UINT64_MAX : 0
```

<a id="sym-2099444"></a>

## simde_vcltd_s64

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 54 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vcltd_s64(int64_t a,int64_t b)
```

AST с фрагментами · строки 54–60

```
55 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
56   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcltd_s64(a, b))
57   Ветка препроцессора — #else
58     Возвращает (a < b) ? UINT64_MAX : 0
```

<a id="sym-2099445"></a>

## simde_vcltd_u64

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vcltd_u64(uint64_t a,uint64_t b)
```

AST с фрагментами · строки 68–74

```
69 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
70   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcltd_u64(a, b))
71   Ветка препроцессора — #else
72     Возвращает (a < b) ? UINT64_MAX : 0
```

<a id="sym-2099446"></a>

## simde_vclts_f32

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 82 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vclts_f32(simde_float32_t a,simde_float32_t b)
```

AST с фрагментами · строки 82–88

```
83 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
84   Возвращает HEDLEY_STATIC_CAST(uint32_t, vclts_f32(a, b))
85   Ветка препроцессора — #else
86     Возвращает (a < b) ? UINT32_MAX : 0
```

<a id="sym-2099447"></a>

## simde_vcltq_f32

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 96 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcltq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 96–122

```
97 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
98   Возвращает vcltq_f32(a, b)
99   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
100     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmplt(a, b))
101     Ветка препроцессора — #else
102       Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
105       Объявляет — simde_uint32x4_private r_;
107       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
108         Записывает в r_.m128i значение _mm_castps_si128(_mm_cmplt_ps(a_.m128, b_.m128))
109         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
110           Записывает в r_.v128 значение wasm_f32x4_lt(a_.v128, b_.v128)
111           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
112             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
113             Ветка препроцессора — #else
114               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
115               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
115               Фрагмент с неоднозначным синтаксисом — i++)
116               Записывает в r_.values[i] значение simde_vclts_f32(a_.values[i], b_.values[i])
120       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099448"></a>

## simde_vcltq_f64

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 130 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcltq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 130–156

```
131 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
132   Возвращает vcltq_f64(a, b)
133   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
134     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmplt(a, b))
135     Ветка препроцессора — #else
136       Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
139       Объявляет — simde_uint64x2_private r_;
141       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
142         Записывает в r_.m128i значение _mm_castpd_si128(_mm_cmplt_pd(a_.m128d, b_.m128d))
143         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
144           Записывает в r_.v128 значение wasm_f64x2_lt(a_.v128, b_.v128)
145           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
146             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
147             Ветка препроцессора — #else
148               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
149               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
149               Фрагмент с неоднозначным синтаксисом — i++)
150               Записывает в r_.values[i] значение simde_vcltd_f64(a_.values[i], b_.values[i])
154       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099449"></a>

## simde_vcltq_s8

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 164 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vcltq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 164–190

```
165 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
166   Возвращает vcltq_s8(a, b)
167   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
168     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_cmplt(a, b))
169     Ветка препроцессора — #else
170       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
173       Объявляет — simde_uint8x16_private r_;
175       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
176         Записывает в r_.m128i значение _mm_cmplt_epi8(a_.m128i, b_.m128i)
177         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
178           Записывает в r_.v128 значение wasm_i8x16_lt(a_.v128, b_.v128)
179           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
180             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
181             Ветка препроцессора — #else
182               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
183               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
183               Фрагмент с неоднозначным синтаксисом — i++)
184               Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? UINT8_MAX : 0
188       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099450"></a>

## simde_vcltq_s16

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 198 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vcltq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 198–224

```
199 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
200   Возвращает vcltq_s16(a, b)
201   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
202     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_cmplt(a, b))
203     Ветка препроцессора — #else
204       Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
207       Объявляет — simde_uint16x8_private r_;
209       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
210         Записывает в r_.m128i значение _mm_cmplt_epi16(a_.m128i, b_.m128i)
211         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
212           Записывает в r_.v128 значение wasm_i16x8_lt(a_.v128, b_.v128)
213           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
214             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
215             Ветка препроцессора — #else
216               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
217               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
217               Фрагмент с неоднозначным синтаксисом — i++)
218               Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? UINT16_MAX : 0
222       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099451"></a>

## simde_vcltq_s32

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 232 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcltq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 232–258

```
233 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
234   Возвращает vcltq_s32(a, b)
235   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
236     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmplt(a, b))
237     Ветка препроцессора — #else
238       Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
241       Объявляет — simde_uint32x4_private r_;
243       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
244         Записывает в r_.m128i значение _mm_cmplt_epi32(a_.m128i, b_.m128i)
245         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
246           Записывает в r_.v128 значение wasm_i32x4_lt(a_.v128, b_.v128)
247           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
248             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
249             Ветка препроцессора — #else
250               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
251               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
251               Фрагмент с неоднозначным синтаксисом — i++)
252               Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? UINT32_MAX : 0
256       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099452"></a>

## simde_vcltq_s64

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 266 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcltq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 266–292

```
267 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
268   Возвращает vcltq_s64(a, b)
269   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
270     Возвращает vreinterpretq_u64_s64(vshrq_n_s64(vqsubq_s64(a, b), 63))
271     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
272       Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmplt(a, b))
273       Ветка препроцессора — #else
274         Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
277         Объявляет — simde_uint64x2_private r_;
279         Ветка препроцессора — #if defined(SIMDE_X86_SSE4_2_NATIVE)
280           Записывает в r_.m128i значение _mm_cmpgt_epi64(b_.m128i, a_.m128i)
281           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
282             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
283             Ветка препроцессора — #else
284               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
285               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
285               Фрагмент с неоднозначным синтаксисом — i++)
286               Записывает в r_.values[i] значение simde_vcltd_s64(a_.values[i], b_.values[i])
290         Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099453"></a>

## simde_vcltq_u8

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 300 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vcltq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 300–329

```
301 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
302   Возвращает vcltq_u8(a, b)
303   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
304     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), vec_cmplt(a, b))
305     Ветка препроцессора — #else
306       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
311       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
312         Записывает в r_.m128i значение _mm_andnot_si128( _mm_cmpeq_epi8(b_.m128i, a_.m128i), _mm_cmpeq_epi8(_mm_max_epu8(b_.m128i, a_.m128i), b_.m128i) )
316         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
317           Записывает в r_.v128 значение wasm_u8x16_lt(a_.v128, b_.v128)
318           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
319             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
320             Ветка препроцессора — #else
321               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
322               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
322               Фрагмент с неоднозначным синтаксисом — i++)
323               Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? UINT8_MAX : 0
327       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099454"></a>

## simde_vcltq_u16

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 337 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vcltq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 337–369

```
338 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
339   Возвращает vcltq_u16(a, b)
340   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
341     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned short), vec_cmplt(a, b))
342     Ветка препроцессора — #else
343       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
348       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
349         Записывает в r_.m128i значение _mm_andnot_si128( _mm_cmpeq_epi16(b_.m128i, a_.m128i), _mm_cmpeq_epi16(_mm_max_epu16(b_.m128i, a_.m128i), b_.m128i) )
353         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
354           Объявляет — __m128i sign_bits = _mm_set1_epi16(INT16_MIN);
355           Записывает в r_.m128i значение _mm_cmplt_epi16(_mm_xor_si128(a_.m128i, sign_bits), _mm_xor_si128(b_.m128i, sign_bits))
356           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
357             Записывает в r_.v128 значение wasm_u16x8_lt(a_.v128, b_.v128)
358             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
359               Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
360               Ветка препроцессора — #else
361                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
362                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
362                 Фрагмент с неоднозначным синтаксисом — i++)
363                 Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? UINT16_MAX : 0
367       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099455"></a>

## simde_vcltq_u32

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 377 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcltq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 377–409

```
378 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
379   Возвращает vcltq_u32(a, b)
380   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
381     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned int), vec_cmplt(a, b))
382     Ветка препроцессора — #else
383       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
388       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
389         Записывает в r_.m128i значение _mm_andnot_si128( _mm_cmpeq_epi32(b_.m128i, a_.m128i), _mm_cmpeq_epi32(_mm_max_epu32(b_.m128i, a_.m128i), b_.m128i) )
393         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
394           Объявляет — __m128i sign_bits = _mm_set1_epi32(INT32_MIN);
395           Записывает в r_.m128i значение _mm_cmplt_epi32(_mm_xor_si128(a_.m128i, sign_bits), _mm_xor_si128(b_.m128i, sign_bits))
396           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
397             Записывает в r_.v128 значение wasm_u32x4_lt(a_.v128, b_.v128)
398             Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
399               Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
400               Ветка препроцессора — #else
401                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
402                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
402                 Фрагмент с неоднозначным синтаксисом — i++)
403                 Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? UINT32_MAX : 0
407       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099456"></a>

## simde_vcltq_u64

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 417 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcltq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 417–447

```
418 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
419   Возвращает vcltq_u64(a, b)
420   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
421     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned long long), vec_cmplt(a, b))
422     Ветка препроцессора — #else
423       Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
428       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
429         Записывает в r_.m128i значение _mm_andnot_si128( _mm_cmpeq_epi64(b_.m128i, a_.m128i), _mm_cmpeq_epi64(_mm_max_epu64(b_.m128i, a_.m128i), b_.m128i) )
433         Ветка препроцессора — #elif defined(SIMDE_X86_SSE4_2_NATIVE)
434           Объявляет — __m128i sign_bits = _mm_set1_epi64x(INT64_MIN);
435           Записывает в r_.m128i значение _mm_cmpgt_epi64(_mm_xor_si128(b_.m128i, sign_bits), _mm_xor_si128(a_.m128i, sign_bits))
436           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
437             Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
438             Ветка препроцессора — #else
439               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
440               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
440               Фрагмент с неоднозначным синтаксисом — i++)
441               Записывает в r_.values[i] значение simde_vcltd_u64(a_.values[i], b_.values[i])
445       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099457"></a>

## simde_vclt_f32

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 455 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vclt_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 455–475

```
456 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
457   Возвращает vclt_f32(a, b)
458   Ветка препроцессора — #else
459     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
462     Объявляет — simde_uint32x2_private r_;
464     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
465       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
466       Ветка препроцессора — #else
467         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
468         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
468         Фрагмент с неоднозначным синтаксисом — i++)
469         Записывает в r_.values[i] значение simde_vclts_f32(a_.values[i], b_.values[i])
473     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099458"></a>

## simde_vclt_f64

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 483 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vclt_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST с фрагментами · строки 483–503

```
484 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
485   Возвращает vclt_f64(a, b)
486   Ветка препроцессора — #else
487     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a), b_ = simde_float64x1_to_private(b);
490     Объявляет — simde_uint64x1_private r_;
492     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
493       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
494       Ветка препроцессора — #else
495         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
496         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
496         Фрагмент с неоднозначным синтаксисом — i++)
497         Записывает в r_.values[i] значение simde_vcltd_f64(a_.values[i], b_.values[i])
501     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099459"></a>

## simde_vclt_s8

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 511 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vclt_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 511–533

```
512 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
513   Возвращает vclt_s8(a, b)
514   Ветка препроцессора — #else
515     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
518     Объявляет — simde_uint8x8_private r_;
520     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
521       Записывает в r_.m64 значение _mm_cmpgt_pi8(b_.m64, a_.m64)
522       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
523         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
524         Ветка препроцессора — #else
525           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
526           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
526           Фрагмент с неоднозначным синтаксисом — i++)
527           Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? UINT8_MAX : 0
531     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099460"></a>

## simde_vclt_s16

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 541 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vclt_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 541–563

```
542 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
543   Возвращает vclt_s16(a, b)
544   Ветка препроцессора — #else
545     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
548     Объявляет — simde_uint16x4_private r_;
550     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
551       Записывает в r_.m64 значение _mm_cmpgt_pi16(b_.m64, a_.m64)
552       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
553         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
554         Ветка препроцессора — #else
555           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
556           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
556           Фрагмент с неоднозначным синтаксисом — i++)
557           Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? UINT16_MAX : 0
561     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099461"></a>

## simde_vclt_s32

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 571 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vclt_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 571–593

```
572 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
573   Возвращает vclt_s32(a, b)
574   Ветка препроцессора — #else
575     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
578     Объявляет — simde_uint32x2_private r_;
580     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
581       Записывает в r_.m64 значение _mm_cmpgt_pi32(b_.m64, a_.m64)
582       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
583         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
584         Ветка препроцессора — #else
585           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
586           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
586           Фрагмент с неоднозначным синтаксисом — i++)
587           Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? UINT32_MAX : 0
591     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099462"></a>

## simde_vclt_s64

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 601 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vclt_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 601–621

```
602 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
603   Возвращает vclt_s64(a, b)
604   Ветка препроцессора — #else
605     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
608     Объявляет — simde_uint64x1_private r_;
610     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
611       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
612       Ветка препроцессора — #else
613         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
614         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
614         Фрагмент с неоднозначным синтаксисом — i++)
615         Записывает в r_.values[i] значение simde_vcltd_s64(a_.values[i], b_.values[i])
619     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099463"></a>

## simde_vclt_u8

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 629 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vclt_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 629–652

```
630 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
631   Возвращает vclt_u8(a, b)
632   Ветка препроцессора — #else
633     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
638     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
639       Объявляет — __m64 sign_bits = _mm_set1_pi8(INT8_MIN);
640       Записывает в r_.m64 значение _mm_cmpgt_pi8(_mm_xor_si64(b_.m64, sign_bits), _mm_xor_si64(a_.m64, sign_bits))
641       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
642         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
643         Ветка препроцессора — #else
644           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
645           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
645           Фрагмент с неоднозначным синтаксисом — i++)
646           Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? UINT8_MAX : 0
650     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099464"></a>

## simde_vclt_u16

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 660 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vclt_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 660–683

```
661 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
662   Возвращает vclt_u16(a, b)
663   Ветка препроцессора — #else
664     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
669     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
670       Объявляет — __m64 sign_bits = _mm_set1_pi16(INT16_MIN);
671       Записывает в r_.m64 значение _mm_cmpgt_pi16(_mm_xor_si64(b_.m64, sign_bits), _mm_xor_si64(a_.m64, sign_bits))
672       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
673         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
674         Ветка препроцессора — #else
675           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
676           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
676           Фрагмент с неоднозначным синтаксисом — i++)
677           Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? UINT16_MAX : 0
681     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099465"></a>

## simde_vclt_u32

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 691 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vclt_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 691–714

```
692 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
693   Возвращает vclt_u32(a, b)
694   Ветка препроцессора — #else
695     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
700     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
701       Объявляет — __m64 sign_bits = _mm_set1_pi32(INT32_MIN);
702       Записывает в r_.m64 значение _mm_cmpgt_pi32(_mm_xor_si64(b_.m64, sign_bits), _mm_xor_si64(a_.m64, sign_bits))
703       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS) && !defined(SIMDE_BUG_GCC_100762)
704         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
705         Ветка препроцессора — #else
706           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
707           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
707           Фрагмент с неоднозначным синтаксисом — i++)
708           Записывает в r_.values[i] значение (a_.values[i] < b_.values[i]) ? UINT32_MAX : 0
712     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099466"></a>

## simde_vclt_u64

Source/ThirdParty/simde/include/simde/arm/neon/clt.h, строка 722 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vclt_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 722–742

```
723 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
724   Возвращает vclt_u64(a, b)
725   Ветка препроцессора — #else
726     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b);
731     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
732       Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < b_.values)
733       Ветка препроцессора — #else
734         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
735         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
735         Фрагмент с неоднозначным синтаксисом — i++)
736         Записывает в r_.values[i] значение simde_vcltd_u64(a_.values[i], b_.values[i])
740     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099467"></a>

## simde_vcltzd_s64

Source/ThirdParty/simde/include/simde/arm/neon/cltz.h, строка 44 · function

```
simde_vcltzd_s64(int64_t a)
```

AST с фрагментами · строки 44–50

```
45 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
46   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcltzd_s64(a))
47   Ветка препроцессора — #else
48     Возвращает (a < 0) ? UINT64_MAX : 0
```

<a id="sym-2099468"></a>

## simde_vcltzd_f64

Source/ThirdParty/simde/include/simde/arm/neon/cltz.h, строка 58 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vcltzd_f64(simde_float64_t a)
```

AST с фрагментами · строки 58–64

```
59 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
60   Возвращает HEDLEY_STATIC_CAST(uint64_t, vcltzd_f64(a))
61   Ветка препроцессора — #else
62     Возвращает (a < SIMDE_FLOAT64_C(0.0)) ? UINT64_MAX : 0
```

<a id="sym-2099469"></a>

## simde_vcltzs_f32

Source/ThirdParty/simde/include/simde/arm/neon/cltz.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vcltzs_f32(simde_float32_t a)
```

AST с фрагментами · строки 72–78

```
73 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
74   Возвращает HEDLEY_STATIC_CAST(uint32_t, vcltzs_f32(a))
75   Ветка препроцессора — #else
76     Возвращает (a < SIMDE_FLOAT32_C(0.0)) ? UINT32_MAX : 0
```

<a id="sym-2099470"></a>

## simde_vcltz_f32

Source/ThirdParty/simde/include/simde/arm/neon/cltz.h, строка 86 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcltz_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 86–106

```
87 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
88   Возвращает vcltz_f32(a)
89   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
90     Возвращает simde_vclt_f32(a, simde_vdup_n_f32(SIMDE_FLOAT32_C(0.0)))
91     Ветка препроцессора — #else
92       Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
93       Объявляет — simde_uint32x2_private r_;
95       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR) && !defined(SIMDE_BUG_GCC_100762)
96         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < SIMDE_FLOAT32_C(0.0))
97         Ветка препроцессора — #else
98           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
99           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
99           Фрагмент с неоднозначным синтаксисом — i++)
100           Записывает в r_.values[i] значение (a_.values[i] < SIMDE_FLOAT32_C(0.0)) ? ~UINT32_C(0) : UINT32_C(0)
104       Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099471"></a>

## simde_vcltz_f64

Source/ThirdParty/simde/include/simde/arm/neon/cltz.h, строка 114 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcltz_f64(simde_float64x1_t a)
```

AST с фрагментами · строки 114–134

```
115 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
116   Возвращает vcltz_f64(a)
117   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
118     Возвращает simde_vclt_f64(a, simde_vdup_n_f64(SIMDE_FLOAT64_C(0.0)))
119     Ветка препроцессора — #else
120       Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a);
121       Объявляет — simde_uint64x1_private r_;
123       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
124         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < SIMDE_FLOAT64_C(0.0))
125         Ветка препроцессора — #else
126           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
127           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
127           Фрагмент с неоднозначным синтаксисом — i++)
128           Записывает в r_.values[i] значение (a_.values[i] < SIMDE_FLOAT64_C(0.0)) ? ~UINT64_C(0) : UINT64_C(0)
132       Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099472"></a>

## simde_vcltz_s8

Source/ThirdParty/simde/include/simde/arm/neon/cltz.h, строка 142 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vcltz_s8(simde_int8x8_t a)
```

AST · строки 142–150

```
143 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
144   Возвращает vcltz_s8(a)
145   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
146     Возвращает simde_vclt_s8(a, simde_vdup_n_s8(0))
147     Ветка препроцессора — #else
148       Возвращает simde_vreinterpret_u8_s8(simde_vshr_n_s8(a, 7))
```

<a id="sym-2099473"></a>

## simde_vcltz_s16

Source/ThirdParty/simde/include/simde/arm/neon/cltz.h, строка 158 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vcltz_s16(simde_int16x4_t a)
```

AST · строки 158–166

```
159 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
160   Возвращает vcltz_s16(a)
161   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
162     Возвращает simde_vclt_s16(a, simde_vdup_n_s16(0))
163     Ветка препроцессора — #else
164       Возвращает simde_vreinterpret_u16_s16(simde_vshr_n_s16(a, 15))
```

<a id="sym-2099474"></a>

## simde_vcltz_s32

Source/ThirdParty/simde/include/simde/arm/neon/cltz.h, строка 174 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcltz_s32(simde_int32x2_t a)
```

AST · строки 174–182

```
175 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
176   Возвращает vcltz_s32(a)
177   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
178     Возвращает simde_vclt_s32(a, simde_vdup_n_s32(0))
179     Ветка препроцессора — #else
180       Возвращает simde_vreinterpret_u32_s32(simde_vshr_n_s32(a, 31))
```

<a id="sym-2099475"></a>

## simde_vcltz_s64

Source/ThirdParty/simde/include/simde/arm/neon/cltz.h, строка 190 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcltz_s64(simde_int64x1_t a)
```

AST · строки 190–198

```
191 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
192   Возвращает vcltz_s64(a)
193   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
194     Возвращает simde_vclt_s64(a, simde_vdup_n_s64(0))
195     Ветка препроцессора — #else
196       Возвращает simde_vreinterpret_u64_s64(simde_vshr_n_s64(a, 63))
```

<a id="sym-2099476"></a>

## simde_vcltzq_f32

Source/ThirdParty/simde/include/simde/arm/neon/cltz.h, строка 206 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcltzq_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 206–226

```
207 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
208   Возвращает vcltzq_f32(a)
209   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
210     Возвращает simde_vcltq_f32(a, simde_vdupq_n_f32(SIMDE_FLOAT32_C(0.0)))
211     Ветка препроцессора — #else
212       Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
213       Объявляет — simde_uint32x4_private r_;
215       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
216         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < SIMDE_FLOAT32_C(0.0))
217         Ветка препроцессора — #else
218           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
219           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
219           Фрагмент с неоднозначным синтаксисом — i++)
220           Записывает в r_.values[i] значение (a_.values[i] < SIMDE_FLOAT32_C(0.0)) ? ~UINT32_C(0) : UINT32_C(0)
224       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099477"></a>

## simde_vcltzq_f64

Source/ThirdParty/simde/include/simde/arm/neon/cltz.h, строка 234 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcltzq_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 234–254

```
235 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
236   Возвращает vcltzq_f64(a)
237   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
238     Возвращает simde_vcltq_f64(a, simde_vdupq_n_f64(SIMDE_FLOAT64_C(0.0)))
239     Ветка препроцессора — #else
240       Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
241       Объявляет — simde_uint64x2_private r_;
243       Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT_SCALAR)
244         Записывает в r_.values значение HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values < SIMDE_FLOAT64_C(0.0))
245         Ветка препроцессора — #else
246           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
247           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
247           Фрагмент с неоднозначным синтаксисом — i++)
248           Записывает в r_.values[i] значение (a_.values[i] < SIMDE_FLOAT64_C(0.0)) ? ~UINT64_C(0) : UINT64_C(0)
252       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099478"></a>

## simde_vcltzq_s8

Source/ThirdParty/simde/include/simde/arm/neon/cltz.h, строка 262 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vcltzq_s8(simde_int8x16_t a)
```

AST · строки 262–270

```
263 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
264   Возвращает vcltzq_s8(a)
265   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
266     Возвращает simde_vcltq_s8(a, simde_vdupq_n_s8(0))
267     Ветка препроцессора — #else
268       Возвращает simde_vreinterpretq_u8_s8(simde_vshrq_n_s8(a, 7))
```

<a id="sym-2099479"></a>

## simde_vcltzq_s16

Source/ThirdParty/simde/include/simde/arm/neon/cltz.h, строка 278 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vcltzq_s16(simde_int16x8_t a)
```

AST · строки 278–286

```
279 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
280   Возвращает vcltzq_s16(a)
281   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
282     Возвращает simde_vcltq_s16(a, simde_vdupq_n_s16(0))
283     Ветка препроцессора — #else
284       Возвращает simde_vreinterpretq_u16_s16(simde_vshrq_n_s16(a, 15))
```

<a id="sym-2099480"></a>

## simde_vcltzq_s32

Source/ThirdParty/simde/include/simde/arm/neon/cltz.h, строка 294 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcltzq_s32(simde_int32x4_t a)
```

AST · строки 294–302

```
295 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
296   Возвращает vcltzq_s32(a)
297   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
298     Возвращает simde_vcltq_s32(a, simde_vdupq_n_s32(0))
299     Ветка препроцессора — #else
300       Возвращает simde_vreinterpretq_u32_s32(simde_vshrq_n_s32(a, 31))
```

<a id="sym-2099481"></a>

## simde_vcltzq_s64

Source/ThirdParty/simde/include/simde/arm/neon/cltz.h, строка 310 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcltzq_s64(simde_int64x2_t a)
```

AST · строки 310–318

```
311 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
312   Возвращает vcltzq_s64(a)
313   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
314     Возвращает simde_vcltq_s64(a, simde_vdupq_n_s64(0))
315     Ветка препроцессора — #else
316       Возвращает simde_vreinterpretq_u64_s64(simde_vshrq_n_s64(a, 63))
```

<a id="sym-2099482"></a>

## simde_x_vclzb_u8

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 38 · function

```
simde_x_vclzb_u8(uint8_t a)
```

AST с фрагментами · строки 38–64

```
39 Ветка препроцессора — #if \
40   Операция — defined(SIMDE_BUILTIN_SUFFIX_8_) && \ ( \ SIMDE_BUILTIN_HAS_8_(clz) || \ HEDLEY_ARM_VERSION_CHECK(4,1,0) || \ HEDLEY_GCC_VERSION_CHECK(3,4,0) || \ HEDLEY_IBM_VERSION_CHECK(13,1,0) \ )
47   Если (HEDLEY_UNLIKELY(a == 0))
48     Возвращает 8 * sizeof(r)
50   Возвращает HEDLEY_STATIC_CAST(uint8_t, SIMDE_BUILTIN_8_(clz)(HEDLEY_STATIC_CAST(unsigned SIMDE_BUILTIN_TYPE_8_, a)))
51   Ветка препроцессора — #else
52     Объявляет — uint8_t r;
53     Объявляет — uint8_t shift;
55     Если (HEDLEY_UNLIKELY(a == 0))
56       Возвращает 8 * sizeof(r)
58     Записывает в r значение HEDLEY_STATIC_CAST(uint8_t, (a > UINT8_C(0x0F)) << 2)
58     Обновляет a операцией >>= с r
59     Записывает в shift значение HEDLEY_STATIC_CAST(uint8_t, (a > UINT8_C(0x03)) << 1)
59     Обновляет a операцией >>= с shift
59     Обновляет r операцией |= с shift
60     Обновляет r операцией |= с (a >> 1)
62     Возвращает ((8 * sizeof(r)) - 1) - r
```

<a id="sym-2099483"></a>

## simde_x_vclzh_u16

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_x_vclzh_u16(uint16_t a)
```

AST с фрагментами · строки 68–95

```
69 Ветка препроцессора — #if \
70   Операция — defined(SIMDE_BUILTIN_SUFFIX_16_) && \ ( \ SIMDE_BUILTIN_HAS_16_(clz) || \ HEDLEY_ARM_VERSION_CHECK(4,1,0) || \ HEDLEY_GCC_VERSION_CHECK(3,4,0) || \ HEDLEY_IBM_VERSION_CHECK(13,1,0) \ )
77   Если (HEDLEY_UNLIKELY(a == 0))
78     Возвращает 8 * sizeof(r)
80   Возвращает HEDLEY_STATIC_CAST(uint16_t, SIMDE_BUILTIN_16_(clz)(HEDLEY_STATIC_CAST(unsigned SIMDE_BUILTIN_TYPE_16_, a)))
81   Ветка препроцессора — #else
82     Объявляет — uint16_t r;
83     Объявляет — uint16_t shift;
85     Если (HEDLEY_UNLIKELY(a == 0))
86       Возвращает 8 * sizeof(r)
88     Записывает в r значение HEDLEY_STATIC_CAST(uint16_t, (a > UINT16_C(0x00FF)) << 3)
88     Обновляет a операцией >>= с r
89     Записывает в shift значение HEDLEY_STATIC_CAST(uint16_t, (a > UINT16_C(0x000F)) << 2)
89     Обновляет a операцией >>= с shift
89     Обновляет r операцией |= с shift
90     Записывает в shift значение HEDLEY_STATIC_CAST(uint16_t, (a > UINT16_C(0x0003)) << 1)
90     Обновляет a операцией >>= с shift
90     Обновляет r операцией |= с shift
91     Обновляет r операцией |= с (a >> 1)
93     Возвращает ((8 * sizeof(r)) - 1) - r
```

<a id="sym-2099484"></a>

## simde_x_vclzs_u32

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 99 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_x_vclzs_u32(uint32_t a)
```

AST с фрагментами · строки 99–127

```
100 Ветка препроцессора — #if \
101   Операция — defined(SIMDE_BUILTIN_SUFFIX_32_) && \ ( \ SIMDE_BUILTIN_HAS_32_(clz) || \ HEDLEY_ARM_VERSION_CHECK(4,1,0) || \ HEDLEY_GCC_VERSION_CHECK(3,4,0) || \ HEDLEY_IBM_VERSION_CHECK(13,1,0) \ )
108   Если (HEDLEY_UNLIKELY(a == 0))
109     Возвращает 8 * sizeof(a)
111   Возвращает HEDLEY_STATIC_CAST(uint32_t, SIMDE_BUILTIN_32_(clz)(HEDLEY_STATIC_CAST(unsigned SIMDE_BUILTIN_TYPE_32_, a)))
112   Ветка препроцессора — #else
113     Объявляет — uint32_t r;
114     Объявляет — uint32_t shift;
116     Если (HEDLEY_UNLIKELY(a == 0))
117       Возвращает 8 * sizeof(a)
119     Записывает в r значение HEDLEY_STATIC_CAST(uint32_t, (a > UINT32_C(0xFFFF)) << 4)
119     Обновляет a операцией >>= с r
120     Записывает в shift значение HEDLEY_STATIC_CAST(uint32_t, (a > UINT32_C(0x00FF)) << 3)
120     Обновляет a операцией >>= с shift
120     Обновляет r операцией |= с shift
121     Записывает в shift значение HEDLEY_STATIC_CAST(uint32_t, (a > UINT32_C(0x000F)) << 2)
121     Обновляет a операцией >>= с shift
121     Обновляет r операцией |= с shift
122     Записывает в shift значение HEDLEY_STATIC_CAST(uint32_t, (a > UINT32_C(0x0003)) << 1)
122     Обновляет a операцией >>= с shift
122     Обновляет r операцией |= с shift
123     Обновляет r операцией |= с (a >> 1)
125     Возвращает ((8 * sizeof(r)) - 1) - r
```

<a id="sym-2099485"></a>

## simde_x_vclzb_s8

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 131 · function

```
SIMDE_FUNCTION_ATTRIBUTES int8_t simde_x_vclzb_s8(int8_t a)
```

AST с фрагментами · строки 131–133

```
132 Возвращает HEDLEY_STATIC_CAST(int8_t, simde_x_vclzb_u8(HEDLEY_STATIC_CAST(uint8_t, a)))
```

<a id="sym-2099486"></a>

## simde_x_vclzh_s16

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 137 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_x_vclzh_s16(int16_t a)
```

AST с фрагментами · строки 137–139

```
138 Возвращает HEDLEY_STATIC_CAST(int16_t, simde_x_vclzh_u16(HEDLEY_STATIC_CAST(uint16_t, a)))
```

<a id="sym-2099487"></a>

## simde_x_vclzs_s32

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 143 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_x_vclzs_s32(int32_t a)
```

AST с фрагментами · строки 143–145

```
144 Возвращает HEDLEY_STATIC_CAST(int32_t, simde_x_vclzs_u32(HEDLEY_STATIC_CAST(uint32_t, a)))
```

<a id="sym-2099488"></a>

## simde_vclz_s8

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 149 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vclz_s8(simde_int8x8_t a)
```

AST · строки 149–163

```
150 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
151   Возвращает vclz_s8(a)
152   Ветка препроцессора — #else
153     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a), r_;
157     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
158       Записывает в r_.values[i] значение simde_x_vclzb_s8(a_.values[i])
161     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2099489"></a>

## simde_vclz_s16

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 171 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vclz_s16(simde_int16x4_t a)
```

AST · строки 171–185

```
172 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
173   Возвращает vclz_s16(a)
174   Ветка препроцессора — #else
175     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a), r_;
179     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
180       Записывает в r_.values[i] значение simde_x_vclzh_s16(a_.values[i])
183     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2099490"></a>

## simde_vclz_s32

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 193 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vclz_s32(simde_int32x2_t a)
```

AST · строки 193–207

```
194 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
195   Возвращает vclz_s32(a)
196   Ветка препроцессора — #else
197     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a), r_;
201     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
202       Записывает в r_.values[i] значение simde_x_vclzs_s32(a_.values[i])
205     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2099491"></a>

## simde_vclz_u8

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 215 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vclz_u8(simde_uint8x8_t a)
```

AST · строки 215–229

```
216 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
217   Возвращает vclz_u8(a)
218   Ветка препроцессора — #else
219     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a), r_;
223     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
224       Записывает в r_.values[i] значение simde_x_vclzb_u8(a_.values[i])
227     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099492"></a>

## simde_vclz_u16

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 237 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vclz_u16(simde_uint16x4_t a)
```

AST · строки 237–251

```
238 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
239   Возвращает vclz_u16(a)
240   Ветка препроцессора — #else
241     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a), r_;
245     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
246       Записывает в r_.values[i] значение simde_x_vclzh_u16(a_.values[i])
249     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099493"></a>

## simde_vclz_u32

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 259 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vclz_u32(simde_uint32x2_t a)
```

AST · строки 259–273

```
260 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
261   Возвращает vclz_u32(a)
262   Ветка препроцессора — #else
263     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a), r_;
267     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
268       Записывает в r_.values[i] значение simde_x_vclzs_u32(a_.values[i])
271     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099494"></a>

## simde_vclzq_s8

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 281 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vclzq_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 281–302

```
282 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
283   Возвращает vclzq_s8(a)
284   Ветка препроцессора — #else
285     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a), r_;
289     Ветка препроцессора — #if defined(SIMDE_X86_GFNI_NATIVE)
291       Записывает в a_.m128i значение _mm_gf2p8affine_epi64_epi8(a_.m128i, _mm_set_epi32(HEDLEY_STATIC_CAST(int32_t, 0x80402010), HEDLEY_STATIC_CAST(int32_t, 0x08040201), HEDLEY_STATIC_CAST(int32_t, 0x80402010), HEDLEY_STATIC_CAST(int32_t, 0x08040201)), 0)
292       Записывает в a_.m128i значение _mm_andnot_si128(_mm_add_epi8(a_.m128i, _mm_set1_epi8(HEDLEY_STATIC_CAST(int8_t, 0xff))), a_.m128i)
293       Записывает в r_.m128i значение _mm_gf2p8affine_epi64_epi8(a_.m128i, _mm_set_epi32(HEDLEY_STATIC_CAST(int32_t, 0xaaccf0ff), 0, HEDLEY_STATIC_CAST(int32_t, 0xaaccf0ff), 0), 8)
294       Ветка препроцессора — #else
295         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
296           Записывает в r_.values[i] значение simde_x_vclzb_s8(a_.values[i])
300     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2099495"></a>

## simde_vclzq_s16

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 310 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vclzq_s16(simde_int16x8_t a)
```

AST · строки 310–324

```
311 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
312   Возвращает vclzq_s16(a)
313   Ветка препроцессора — #else
314     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a), r_;
318     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
319       Записывает в r_.values[i] значение simde_x_vclzh_s16(a_.values[i])
322     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2099496"></a>

## simde_vclzq_s32

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 332 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vclzq_s32(simde_int32x4_t a)
```

AST · строки 332–346

```
333 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
334   Возвращает vclzq_s32(a)
335   Ветка препроцессора — #else
336     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a), r_;
340     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
341       Записывает в r_.values[i] значение simde_x_vclzs_s32(a_.values[i])
344     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099497"></a>

## simde_vclzq_u8

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 354 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vclzq_u8(simde_uint8x16_t a)
```

AST с фрагментами · строки 354–374

```
355 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
356   Возвращает vclzq_u8(a)
357   Ветка препроцессора — #else
358     Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a), r_;
362     Ветка препроцессора — #if defined(SIMDE_X86_GFNI_NATIVE)
363       Записывает в a_.m128i значение _mm_gf2p8affine_epi64_epi8(a_.m128i, _mm_set_epi32(HEDLEY_STATIC_CAST(int32_t, 0x80402010), HEDLEY_STATIC_CAST(int32_t, 0x08040201), HEDLEY_STATIC_CAST(int32_t, 0x80402010), HEDLEY_STATIC_CAST(int32_t, 0x08040201)), 0)
364       Записывает в a_.m128i значение _mm_andnot_si128(_mm_add_epi8(a_.m128i, _mm_set1_epi8(HEDLEY_STATIC_CAST(int8_t, 0xff))), a_.m128i)
365       Записывает в r_.m128i значение _mm_gf2p8affine_epi64_epi8(a_.m128i, _mm_set_epi32(HEDLEY_STATIC_CAST(int32_t, 0xaaccf0ff), 0, HEDLEY_STATIC_CAST(int32_t, 0xaaccf0ff), 0), 8)
366       Ветка препроцессора — #else
367         Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
368           Записывает в r_.values[i] значение simde_x_vclzb_u8(a_.values[i])
372     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099498"></a>

## simde_vclzq_u16

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 382 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vclzq_u16(simde_uint16x8_t a)
```

AST · строки 382–396

```
383 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
384   Возвращает vclzq_u16(a)
385   Ветка препроцессора — #else
386     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a), r_;
390     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
391       Записывает в r_.values[i] значение simde_x_vclzh_u16(a_.values[i])
394     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099499"></a>

## simde_vclzq_u32

Source/ThirdParty/simde/include/simde/arm/neon/clz.h, строка 404 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vclzq_u32(simde_uint32x4_t a)
```

AST · строки 404–418

```
405 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
406   Возвращает vclzq_u32(a)
407   Ветка препроцессора — #else
408     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a), r_;
412     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
413       Записывает в r_.values[i] значение simde_x_vclzs_u32(a_.values[i])
416     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099500"></a>

## simde_vcmla_f32

Source/ThirdParty/simde/include/simde/arm/neon/cmla.h, строка 38 · function

```
simde_vcmla_f32(simde_float32x2_t r,simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 38–61

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && SIMDE_ARCH_ARM_CHECK(8,3) && \
42   Возвращает vcmla_f32(r, a, b)
43   Ветка препроцессора — #else
44     Объявляет — simde_float32x2_private r_ = simde_float32x2_to_private(r), a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
49     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
50       Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, a_.values, 0, 0)
51       Обновляет r_.values операцией += с b_.values * a_.values
52       Ветка препроцессора — #else
53         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
54         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
54         Фрагмент с неоднозначным синтаксисом — i++)
55         Обновляет r_.values[i] операцией += с b_.values[i] * a_.values[i & 2]
59     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2099501"></a>

## simde_vcmlaq_f32

Source/ThirdParty/simde/include/simde/arm/neon/cmla.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vcmlaq_f32(simde_float32x4_t r,simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 69–94

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && SIMDE_ARCH_ARM_CHECK(8,3) && \
73   Возвращает vcmlaq_f32(r, a, b)
74   Ветка препроцессора — #else
75     Объявляет — simde_float32x4_private r_ = simde_float32x4_to_private(r), a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
80     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
81       Записывает в r_.v128 значение wasm_f32x4_add(r_.v128, wasm_f32x4_mul(b_.v128, wasm_i32x4_shuffle(a_.v128, a_.v128, 0, 0, 2, 2)))
82       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
83         Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, a_.values, 0, 0, 2, 2)
84         Обновляет r_.values операцией += с b_.values * a_.values
85         Ветка препроцессора — #else
86           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
87           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
87           Фрагмент с неоднозначным синтаксисом — i++)
88           Обновляет r_.values[i] операцией += с b_.values[i] * a_.values[i & 2]
92     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2099502"></a>

## simde_vcmlaq_f64

Source/ThirdParty/simde/include/simde/arm/neon/cmla.h, строка 102 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vcmlaq_f64(simde_float64x2_t r,simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 102–127

```
103 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && SIMDE_ARCH_ARM_CHECK(8,3) && \
106   Возвращает vcmlaq_f64(r, a, b)
107   Ветка препроцессора — #else
108     Объявляет — simde_float64x2_private r_ = simde_float64x2_to_private(r), a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
113     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
114       Записывает в r_.v128 значение wasm_f64x2_add(r_.v128, wasm_f64x2_mul(b_.v128, wasm_i64x2_shuffle(a_.v128, a_.v128, 0, 0)))
115       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
116         Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, a_.values, 0, 0)
117         Обновляет r_.values операцией += с b_.values * a_.values
118         Ветка препроцессора — #else
119           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
120           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
120           Фрагмент с неоднозначным синтаксисом — i++)
121           Обновляет r_.values[i] операцией += с b_.values[i] * a_.values[i & 2]
125     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2099503"></a>

## simde_vcmla_rot180_f32

Source/ThirdParty/simde/include/simde/arm/neon/cmla_rot180.h, строка 38 · function

```
simde_vcmla_rot180_f32(simde_float32x2_t r,simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 38–63

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && SIMDE_ARCH_ARM_CHECK(8,3) && \
42   Возвращает vcmla_rot180_f32(r, a, b)
43   Ветка препроцессора — #else
44     Объявляет — simde_float32x2_private r_ = simde_float32x2_to_private(r), a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
49     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_)
50       Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, a_.values, 0, 0)
51       Записывает в b_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, -b_.values, -b_.values, 0, 1)
52       Обновляет r_.values операцией += с b_.values * a_.values
53       Ветка препроцессора — #else
54         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
55         Операция — i < (sizeof(r_.values) / (2 * sizeof(r_.values[0])))
55         Фрагмент с неоднозначным синтаксисом — i++)
56         Обновляет r_.values[2 * i] операцией += с -(b_.values[2 * i]) * a_.values[2 * i]
57         Обновляет r_.values[2 * i + 1] операцией += с -(b_.values[2 * i + 1]) * a_.values[2 * i]
61     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2099504"></a>

## simde_vcmlaq_rot180_f32

Source/ThirdParty/simde/include/simde/arm/neon/cmla_rot180.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vcmlaq_rot180_f32(simde_float32x4_t r,simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 71–100

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && SIMDE_ARCH_ARM_CHECK(8,3) && \
75   Возвращает vcmlaq_rot180_f32(r, a, b)
76   Ветка препроцессора — #else
77     Объявляет — simde_float32x4_private r_ = simde_float32x4_to_private(r), a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
82     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
83       Записывает в a_.v128 значение wasm_i32x4_shuffle(a_.v128, a_.v128, 0, 0, 2, 2)
84       Записывает в b_.v128 значение wasm_i32x4_shuffle(wasm_f32x4_neg(b_.v128), wasm_f32x4_neg(b_.v128), 0, 1, 2, 3)
85       Записывает в r_.v128 значение wasm_f32x4_add(r_.v128, wasm_f32x4_mul(b_.v128, a_.v128))
86       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
87         Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, a_.values, 0, 0, 2, 2)
88         Записывает в b_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, -b_.values, -b_.values, 0, 1, 2, 3)
89         Обновляет r_.values операцией += с b_.values * a_.values
90         Ветка препроцессора — #else
91           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
92           Операция — i < (sizeof(r_.values) / (2 * sizeof(r_.values[0])))
92           Фрагмент с неоднозначным синтаксисом — i++)
93           Обновляет r_.values[2 * i] операцией += с -(b_.values[2 * i]) * a_.values[2 * i]
94           Обновляет r_.values[2 * i + 1] операцией += с -(b_.values[2 * i + 1]) * a_.values[2 * i]
98     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2099505"></a>

## simde_vcmlaq_rot180_f64

Source/ThirdParty/simde/include/simde/arm/neon/cmla_rot180.h, строка 108 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vcmlaq_rot180_f64(simde_float64x2_t r,simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 108–137

```
109 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && SIMDE_ARCH_ARM_CHECK(8,3) && \
112   Возвращает vcmlaq_rot180_f64(r, a, b)
113   Ветка препроцессора — #else
114     Объявляет — simde_float64x2_private r_ = simde_float64x2_to_private(r), a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
119     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
120       Записывает в a_.v128 значение wasm_i64x2_shuffle(a_.v128, a_.v128, 0, 0)
121       Записывает в b_.v128 значение wasm_i64x2_shuffle(wasm_f64x2_neg(b_.v128), wasm_f64x2_neg(b_.v128), 0, 1)
122       Записывает в r_.v128 значение wasm_f64x2_add(r_.v128, wasm_f64x2_mul(b_.v128, a_.v128))
123       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
124         Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, a_.values, 0, 0)
125         Записывает в b_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, -b_.values, -b_.values, 0, 1)
126         Обновляет r_.values операцией += с b_.values * a_.values
127         Ветка препроцессора — #else
128           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
129           Операция — i < (sizeof(r_.values) / (2 * sizeof(r_.values[0])))
129           Фрагмент с неоднозначным синтаксисом — i++)
130           Обновляет r_.values[2 * i] операцией += с -(b_.values[2 * i]) * a_.values[2 * i]
131           Обновляет r_.values[2 * i + 1] операцией += с -(b_.values[2 * i + 1]) * a_.values[2 * i]
135     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2099506"></a>

## simde_vcmla_rot270_f32

Source/ThirdParty/simde/include/simde/arm/neon/cmla_rot270.h, строка 38 · function

```
simde_vcmla_rot270_f32(simde_float32x2_t r,simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 38–63

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && SIMDE_ARCH_ARM_CHECK(8,3) && \
42   Возвращает vcmla_rot270_f32(r, a, b)
43   Ветка препроцессора — #else
44     Объявляет — simde_float32x2_private r_ = simde_float32x2_to_private(r), a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
49     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_) && !defined(SIMDE_BUG_GCC_100760)
50       Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, a_.values, 1, 1)
51       Записывает в b_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, -b_.values, b_.values, 3, 0)
52       Обновляет r_.values операцией += с b_.values * a_.values
53       Ветка препроцессора — #else
54         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
55         Операция — i < (sizeof(r_.values) / (2 * sizeof(r_.values[0])))
55         Фрагмент с неоднозначным синтаксисом — i++)
56         Обновляет r_.values[2 * i] операцией += с b_.values[2 * i + 1] * a_.values[2 * i + 1]
57         Обновляет r_.values[2 * i + 1] операцией += с -(b_.values[2 * i]) * a_.values[2 * i + 1]
61     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2099507"></a>

## simde_vcmlaq_rot270_f32

Source/ThirdParty/simde/include/simde/arm/neon/cmla_rot270.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vcmlaq_rot270_f32(simde_float32x4_t r,simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 71–100

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && SIMDE_ARCH_ARM_CHECK(8,3) && \
75   Возвращает vcmlaq_rot270_f32(r, a, b)
76   Ветка препроцессора — #else
77     Объявляет — simde_float32x4_private r_ = simde_float32x4_to_private(r), a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
82     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
83       Записывает в a_.v128 значение wasm_i32x4_shuffle(a_.v128, a_.v128, 1, 1, 3, 3)
84       Записывает в b_.v128 значение wasm_i32x4_shuffle(wasm_f32x4_neg(b_.v128), b_.v128, 5, 0, 7, 2)
85       Записывает в r_.v128 значение wasm_f32x4_add(r_.v128, wasm_f32x4_mul(b_.v128, a_.v128))
86       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
87         Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, a_.values, 1, 1, 3, 3)
88         Записывает в b_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, -b_.values, b_.values, 5, 0, 7, 2)
89         Обновляет r_.values операцией += с b_.values * a_.values
90         Ветка препроцессора — #else
91           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
92           Операция — i < (sizeof(r_.values) / (2 * sizeof(r_.values[0])))
92           Фрагмент с неоднозначным синтаксисом — i++)
93           Обновляет r_.values[2 * i] операцией += с b_.values[2 * i + 1] * a_.values[2 * i + 1]
94           Обновляет r_.values[2 * i + 1] операцией += с -(b_.values[2 * i]) * a_.values[2 * i + 1]
98     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2099508"></a>

## simde_vcmlaq_rot270_f64

Source/ThirdParty/simde/include/simde/arm/neon/cmla_rot270.h, строка 108 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vcmlaq_rot270_f64(simde_float64x2_t r,simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 108–137

```
109 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && SIMDE_ARCH_ARM_CHECK(8,3) && \
112   Возвращает vcmlaq_rot270_f64(r, a, b)
113   Ветка препроцессора — #else
114     Объявляет — simde_float64x2_private r_ = simde_float64x2_to_private(r), a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
119     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
120       Записывает в a_.v128 значение wasm_i64x2_shuffle(a_.v128, a_.v128, 1, 1)
121       Записывает в b_.v128 значение wasm_i64x2_shuffle(wasm_f64x2_neg(b_.v128), b_.v128, 3, 0)
122       Записывает в r_.v128 значение wasm_f64x2_add(r_.v128, wasm_f64x2_mul(b_.v128, a_.v128))
123       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
124         Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, a_.values, 1, 1)
125         Записывает в b_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, -b_.values, b_.values, 3, 0)
126         Обновляет r_.values операцией += с b_.values * a_.values
127         Ветка препроцессора — #else
128           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
129           Операция — i < (sizeof(r_.values) / (2 * sizeof(r_.values[0])))
129           Фрагмент с неоднозначным синтаксисом — i++)
130           Обновляет r_.values[2 * i] операцией += с b_.values[2 * i + 1] * a_.values[2 * i + 1]
131           Обновляет r_.values[2 * i + 1] операцией += с -(b_.values[2 * i]) * a_.values[2 * i + 1]
135     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2099509"></a>

## simde_vcmla_rot90_f32

Source/ThirdParty/simde/include/simde/arm/neon/cmla_rot90.h, строка 38 · function

```
simde_vcmla_rot90_f32(simde_float32x2_t r,simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 38–63

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && SIMDE_ARCH_ARM_CHECK(8,3) && \
42   Возвращает vcmla_rot90_f32(r, a, b)
43   Ветка препроцессора — #else
44     Объявляет — simde_float32x2_private r_ = simde_float32x2_to_private(r), a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
49     Ветка препроцессора — #if defined(SIMDE_SHUFFLE_VECTOR_) && !defined(SIMDE_BUG_GCC_100760)
50       Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, a_.values, a_.values, 1, 1)
51       Записывает в b_.values значение SIMDE_SHUFFLE_VECTOR_(32, 8, -b_.values, b_.values, 1, 2)
52       Обновляет r_.values операцией += с b_.values * a_.values
53       Ветка препроцессора — #else
54         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
55         Операция — i < (sizeof(r_.values) / (2 * sizeof(r_.values[0])))
55         Фрагмент с неоднозначным синтаксисом — i++)
56         Обновляет r_.values[2 * i] операцией += с -(b_.values[2 * i + 1]) * a_.values[2 * i + 1]
57         Обновляет r_.values[2 * i + 1] операцией += с b_.values[2 * i] * a_.values[2 * i + 1]
61     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2099510"></a>

## simde_vcmlaq_rot90_f32

Source/ThirdParty/simde/include/simde/arm/neon/cmla_rot90.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vcmlaq_rot90_f32(simde_float32x4_t r,simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 71–100

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && SIMDE_ARCH_ARM_CHECK(8,3) && \
75   Возвращает vcmlaq_rot90_f32(r, a, b)
76   Ветка препроцессора — #else
77     Объявляет — simde_float32x4_private r_ = simde_float32x4_to_private(r), a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
82     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
83       Записывает в a_.v128 значение wasm_i32x4_shuffle(a_.v128, a_.v128, 1, 1, 3, 3)
84       Записывает в b_.v128 значение wasm_i32x4_shuffle(wasm_f32x4_neg(b_.v128), b_.v128, 1, 4, 3, 6)
85       Записывает в r_.v128 значение wasm_f32x4_add(r_.v128, wasm_f32x4_mul(b_.v128, a_.v128))
86       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
87         Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, a_.values, 1, 1, 3, 3)
88         Записывает в b_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, -b_.values, b_.values, 1, 4, 3, 6)
89         Обновляет r_.values операцией += с b_.values * a_.values
90         Ветка препроцессора — #else
91           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
92           Операция — i < (sizeof(r_.values) / (2 * sizeof(r_.values[0])))
92           Фрагмент с неоднозначным синтаксисом — i++)
93           Обновляет r_.values[2 * i] операцией += с -(b_.values[2 * i + 1]) * a_.values[2 * i + 1]
94           Обновляет r_.values[2 * i + 1] операцией += с b_.values[2 * i] * a_.values[2 * i + 1]
98     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2099511"></a>

## simde_vcmlaq_rot90_f64

Source/ThirdParty/simde/include/simde/arm/neon/cmla_rot90.h, строка 108 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vcmlaq_rot90_f64(simde_float64x2_t r,simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 108–137

```
109 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && SIMDE_ARCH_ARM_CHECK(8,3) && \
112   Возвращает vcmlaq_rot90_f64(r, a, b)
113   Ветка препроцессора — #else
114     Объявляет — simde_float64x2_private r_ = simde_float64x2_to_private(r), a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
119     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
120       Записывает в a_.v128 значение wasm_i64x2_shuffle(a_.v128, a_.v128, 1, 1)
121       Записывает в b_.v128 значение wasm_i64x2_shuffle(wasm_f64x2_neg(b_.v128), b_.v128, 1, 2)
122       Записывает в r_.v128 значение wasm_f64x2_add(r_.v128, wasm_f64x2_mul(b_.v128, a_.v128))
123       Ветка препроцессора — #elif defined(SIMDE_SHUFFLE_VECTOR_)
124         Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, a_.values, 1, 1)
125         Записывает в b_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, -b_.values, b_.values, 1, 2)
126         Обновляет r_.values операцией += с b_.values * a_.values
127         Ветка препроцессора — #else
128           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
129           Операция — i < (sizeof(r_.values) / (2 * sizeof(r_.values[0])))
129           Фрагмент с неоднозначным синтаксисом — i++)
130           Обновляет r_.values[2 * i] операцией += с -(b_.values[2 * i + 1]) * a_.values[2 * i + 1]
131           Обновляет r_.values[2 * i + 1] операцией += с b_.values[2 * i] * a_.values[2 * i + 1]
135     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2099512"></a>

## simde_x_arm_neon_cntb

Source/ThirdParty/simde/include/simde/arm/neon/cnt.h, строка 40 · function

```
simde_x_arm_neon_cntb(uint8_t v)
```

AST с фрагментами · строки 40–45

```
41 Записывает в v значение v - ((v >> 1) & (85))
42 Записывает в v значение (v & (51)) + ((v >> (2)) & (51))
43 Записывает в v значение (v + (v >> (4))) & (15)
44 Возвращает HEDLEY_STATIC_CAST(uint8_t, v) >> (sizeof(uint8_t) - 1) * CHAR_BIT
```

<a id="sym-2099513"></a>

## simde_vcnt_s8

Source/ThirdParty/simde/include/simde/arm/neon/cnt.h, строка 49 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vcnt_s8(simde_int8x8_t a)
```

AST с фрагментами · строки 49–64

```
50 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
51   Возвращает vcnt_s8(a)
52   Ветка препроцессора — #else
53     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a);
57     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
58     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
58     Фрагмент с неоднозначным синтаксисом — i++)
59     Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int8_t, simde_x_arm_neon_cntb(HEDLEY_STATIC_CAST(uint8_t, a_.values[i])))
62     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2099514"></a>

## simde_vcnt_u8

Source/ThirdParty/simde/include/simde/arm/neon/cnt.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vcnt_u8(simde_uint8x8_t a)
```

AST с фрагментами · строки 72–87

```
73 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
74   Возвращает vcnt_u8(a)
75   Ветка препроцессора — #else
76     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a);
80     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
81     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
81     Фрагмент с неоднозначным синтаксисом — i++)
82     Записывает в r_.values[i] значение simde_x_arm_neon_cntb(a_.values[i])
85     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099515"></a>

## simde_vcntq_s8

Source/ThirdParty/simde/include/simde/arm/neon/cnt.h, строка 100 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vcntq_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 100–151

```
101 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
102   Возвращает vcntq_s8(a)
103   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
104     Возвращает HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(signed char), vec_popcnt(HEDLEY_REINTERPRET_CAST(SIMDE_POWER_ALTIVEC_VECTOR(unsigned char), a)))
105     Ветка препроцессора — #else
106       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a);
110       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BITALG_NATIVE)
111         Записывает в r_.m128i значение _mm_popcnt_epi8(a_.m128i)
112         Ветка препроцессора — #elif defined(SIMDE_X86_AVX2_NATIVE)
113           Объявляет — __m128i tmp0 = _mm_set1_epi8(0x0f);
114           Объявляет — __m128i tmp1 = _mm_andnot_si128(tmp0, a_.m128i);
115           Объявляет — __m128i y = _mm_and_si128(tmp0, a_.m128i);
116           Записывает в tmp0 значение _mm_set_epi8(4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0)
117           Записывает в tmp1 значение _mm_srli_epi16(tmp1, 4)
118           Записывает в y значение _mm_shuffle_epi8(tmp0, y)
119           Записывает в tmp1 значение _mm_shuffle_epi8(tmp0, tmp1)
120           Записывает в r_.m128i значение _mm_add_epi8(y, tmp1)
121           Ветка препроцессора — #elif defined(SIMDE_X86_SSSE3_NATIVE)
122             Объявляет — __m128i tmp0 = _mm_set1_epi8(0x0f);
123             Объявляет — __m128i tmp1 = a_.m128i;
124             Записывает в tmp1 значение _mm_and_si128(tmp1, tmp0)
125             Записывает в tmp0 значение _mm_andnot_si128(tmp0, a_.m128i)
126             Объявляет — __m128i y = _mm_set_epi8(4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0);
127             Записывает в tmp0 значение _mm_srli_epi16(tmp0, 4)
128             Записывает в y значение _mm_shuffle_epi8(y, tmp1)
129             Записывает в tmp1 значение _mm_set_epi8(4, 3, 3, 2, 3, 2, 2, 1, 3, 2, 2, 1, 2, 1, 1, 0)
130             Записывает в tmp1 значение _mm_shuffle_epi8(tmp1, tmp0)
131             Записывает в r_.m128i значение _mm_add_epi8(y, tmp1)
132             Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
133               Объявляет — __m128i tmp = _mm_and_si128(_mm_srli_epi16(a_.m128i, 1), _mm_set1_epi8(0x55));
134               Записывает в a_.m128i значение _mm_sub_epi8(a_.m128i, tmp)
135               Записывает в tmp значение a_.m128i
136               Записывает в a_.m128i значение _mm_and_si128(a_.m128i, _mm_set1_epi8(0x33))
137               Записывает в tmp значение _mm_and_si128(_mm_srli_epi16(tmp, 2), _mm_set1_epi8(0x33))
138               Записывает в a_.m128i значение _mm_add_epi8(a_.m128i, tmp)
139               Записывает в tmp значение _mm_srli_epi16(a_.m128i, 4)
140               Записывает в a_.m128i значение _mm_add_epi8(a_.m128i, tmp)
141               Записывает в r_.m128i значение _mm_and_si128(a_.m128i, _mm_set1_epi8(0x0f))
142               Ветка препроцессора — #else
143                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
144                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
144                 Фрагмент с неоднозначным синтаксисом — i++)
145                 Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int8_t, simde_x_arm_neon_cntb(HEDLEY_STATIC_CAST(uint8_t, a_.values[i])))
149       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2099516"></a>

## simde_vcntq_u8

Source/ThirdParty/simde/include/simde/arm/neon/cnt.h, строка 159 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vcntq_u8(simde_uint8x16_t a)
```

AST · строки 159–161

```
160 Возвращает simde_vreinterpretq_u8_s8(simde_vcntq_s8(simde_vreinterpretq_s8_u8(a)))
```

<a id="sym-2099517"></a>

## simde_vcombine_f32

Source/ThirdParty/simde/include/simde/arm/neon/combine.h, строка 39 · function

```
simde_vcombine_f32(simde_float32x2_t low,simde_float32x2_t high)
```

AST с фрагментами · строки 39–64

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
41   Возвращает vcombine_f32(low, high)
42   Ветка препроцессора — #else
43     Объявляет — simde_float32x4_private r_;
44     Объявляет — simde_float32x2_private low_ = simde_float32x2_to_private(low), high_ = simde_float32x2_to_private(high);
51     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
52       Записывает в r_.values значение __builtin_shufflevector(low_.values, high_.values, 0, 1, 2, 3)
53       Ветка препроцессора — #else
54         Объявляет — size_t halfway = (sizeof(r_.values) / sizeof(r_.values[0])) / 2;
55         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
56         Операция — i < halfway
56         Фрагмент с неоднозначным синтаксисом — i++)
57         Записывает в r_.values[i] значение low_.values[i]
58         Записывает в r_.values[i + halfway] значение high_.values[i]
62     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2099518"></a>

## simde_vcombine_f64

Source/ThirdParty/simde/include/simde/arm/neon/combine.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vcombine_f64(simde_float64x1_t low,simde_float64x1_t high)
```

AST с фрагментами · строки 72–94

```
73 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
74   Возвращает vcombine_f64(low, high)
75   Ветка препроцессора — #else
76     Объявляет — simde_float64x2_private r_;
77     Объявляет — simde_float64x1_private low_ = simde_float64x1_to_private(low), high_ = simde_float64x1_to_private(high);
81     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
82       Записывает в r_.values значение __builtin_shufflevector(low_.values, high_.values, 0, 1)
83       Ветка препроцессора — #else
84         Объявляет — size_t halfway = (sizeof(r_.values) / sizeof(r_.values[0])) / 2;
85         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
86         Операция — i < halfway
86         Фрагмент с неоднозначным синтаксисом — i++)
87         Записывает в r_.values[i] значение low_.values[i]
88         Записывает в r_.values[i + halfway] значение high_.values[i]
92     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2099519"></a>

## simde_vcombine_s8

Source/ThirdParty/simde/include/simde/arm/neon/combine.h, строка 102 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vcombine_s8(simde_int8x8_t low,simde_int8x8_t high)
```

AST с фрагментами · строки 102–124

```
103 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
104   Возвращает vcombine_s8(low, high)
105   Ветка препроцессора — #else
106     Объявляет — simde_int8x16_private r_;
107     Объявляет — simde_int8x8_private low_ = simde_int8x8_to_private(low), high_ = simde_int8x8_to_private(high);
111     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
112       Записывает в r_.values значение __builtin_shufflevector(low_.values, high_.values, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15)
113       Ветка препроцессора — #else
114         Объявляет — size_t halfway = (sizeof(r_.values) / sizeof(r_.values[0])) / 2;
115         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
116         Операция — i < halfway
116         Фрагмент с неоднозначным синтаксисом — i++)
117         Записывает в r_.values[i] значение low_.values[i]
118         Записывает в r_.values[i + halfway] значение high_.values[i]
122     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2099520"></a>

## simde_vcombine_s16

Source/ThirdParty/simde/include/simde/arm/neon/combine.h, строка 132 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vcombine_s16(simde_int16x4_t low,simde_int16x4_t high)
```

AST с фрагментами · строки 132–154

```
133 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
134   Возвращает vcombine_s16(low, high)
135   Ветка препроцессора — #else
136     Объявляет — simde_int16x8_private r_;
137     Объявляет — simde_int16x4_private low_ = simde_int16x4_to_private(low), high_ = simde_int16x4_to_private(high);
141     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
142       Записывает в r_.values значение __builtin_shufflevector(low_.values, high_.values, 0, 1, 2, 3, 4, 5, 6, 7)
143       Ветка препроцессора — #else
144         Объявляет — size_t halfway = (sizeof(r_.values) / sizeof(r_.values[0])) / 2;
145         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
146         Операция — i < halfway
146         Фрагмент с неоднозначным синтаксисом — i++)
147         Записывает в r_.values[i] значение low_.values[i]
148         Записывает в r_.values[i + halfway] значение high_.values[i]
152     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2099521"></a>

## simde_vcombine_s32

Source/ThirdParty/simde/include/simde/arm/neon/combine.h, строка 162 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vcombine_s32(simde_int32x2_t low,simde_int32x2_t high)
```

AST с фрагментами · строки 162–184

```
163 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
164   Возвращает vcombine_s32(low, high)
165   Ветка препроцессора — #else
166     Объявляет — simde_int32x4_private r_;
167     Объявляет — simde_int32x2_private low_ = simde_int32x2_to_private(low), high_ = simde_int32x2_to_private(high);
171     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
172       Записывает в r_.values значение __builtin_shufflevector(low_.values, high_.values, 0, 1, 2, 3)
173       Ветка препроцессора — #else
174         Объявляет — size_t halfway = (sizeof(r_.values) / sizeof(r_.values[0])) / 2;
175         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
176         Операция — i < halfway
176         Фрагмент с неоднозначным синтаксисом — i++)
177         Записывает в r_.values[i] значение low_.values[i]
178         Записывает в r_.values[i + halfway] значение high_.values[i]
182     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099522"></a>

## simde_vcombine_s64

Source/ThirdParty/simde/include/simde/arm/neon/combine.h, строка 192 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vcombine_s64(simde_int64x1_t low,simde_int64x1_t high)
```

AST с фрагментами · строки 192–214

```
193 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
194   Возвращает vcombine_s64(low, high)
195   Ветка препроцессора — #else
196     Объявляет — simde_int64x2_private r_;
197     Объявляет — simde_int64x1_private low_ = simde_int64x1_to_private(low), high_ = simde_int64x1_to_private(high);
201     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
202       Записывает в r_.values значение __builtin_shufflevector(low_.values, high_.values, 0, 1)
203       Ветка препроцессора — #else
204         Объявляет — size_t halfway = (sizeof(r_.values) / sizeof(r_.values[0])) / 2;
205         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
206         Операция — i < halfway
206         Фрагмент с неоднозначным синтаксисом — i++)
207         Записывает в r_.values[i] значение low_.values[i]
208         Записывает в r_.values[i + halfway] значение high_.values[i]
212     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2099523"></a>

## simde_vcombine_u8

Source/ThirdParty/simde/include/simde/arm/neon/combine.h, строка 222 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vcombine_u8(simde_uint8x8_t low,simde_uint8x8_t high)
```

AST с фрагментами · строки 222–244

```
223 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
224   Возвращает vcombine_u8(low, high)
225   Ветка препроцессора — #else
226     Объявляет — simde_uint8x16_private r_;
227     Объявляет — simde_uint8x8_private low_ = simde_uint8x8_to_private(low), high_ = simde_uint8x8_to_private(high);
231     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
232       Записывает в r_.values значение __builtin_shufflevector(low_.values, high_.values, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15)
233       Ветка препроцессора — #else
234         Объявляет — size_t halfway = (sizeof(r_.values) / sizeof(r_.values[0])) / 2;
235         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
236         Операция — i < halfway
236         Фрагмент с неоднозначным синтаксисом — i++)
237         Записывает в r_.values[i] значение low_.values[i]
238         Записывает в r_.values[i + halfway] значение high_.values[i]
242     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099524"></a>

## simde_vcombine_u16

Source/ThirdParty/simde/include/simde/arm/neon/combine.h, строка 252 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vcombine_u16(simde_uint16x4_t low,simde_uint16x4_t high)
```

AST с фрагментами · строки 252–274

```
253 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
254   Возвращает vcombine_u16(low, high)
255   Ветка препроцессора — #else
256     Объявляет — simde_uint16x8_private r_;
257     Объявляет — simde_uint16x4_private low_ = simde_uint16x4_to_private(low), high_ = simde_uint16x4_to_private(high);
261     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
262       Записывает в r_.values значение __builtin_shufflevector(low_.values, high_.values, 0, 1, 2, 3, 4, 5, 6, 7)
263       Ветка препроцессора — #else
264         Объявляет — size_t halfway = (sizeof(r_.values) / sizeof(r_.values[0])) / 2;
265         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
266         Операция — i < halfway
266         Фрагмент с неоднозначным синтаксисом — i++)
267         Записывает в r_.values[i] значение low_.values[i]
268         Записывает в r_.values[i + halfway] значение high_.values[i]
272     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099525"></a>

## simde_vcombine_u32

Source/ThirdParty/simde/include/simde/arm/neon/combine.h, строка 282 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcombine_u32(simde_uint32x2_t low,simde_uint32x2_t high)
```

AST с фрагментами · строки 282–304

```
283 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
284   Возвращает vcombine_u32(low, high)
285   Ветка препроцессора — #else
286     Объявляет — simde_uint32x4_private r_;
287     Объявляет — simde_uint32x2_private low_ = simde_uint32x2_to_private(low), high_ = simde_uint32x2_to_private(high);
291     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
292       Записывает в r_.values значение __builtin_shufflevector(low_.values, high_.values, 0, 1, 2, 3)
293       Ветка препроцессора — #else
294         Объявляет — size_t halfway = (sizeof(r_.values) / sizeof(r_.values[0])) / 2;
295         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
296         Операция — i < halfway
296         Фрагмент с неоднозначным синтаксисом — i++)
297         Записывает в r_.values[i] значение low_.values[i]
298         Записывает в r_.values[i + halfway] значение high_.values[i]
302     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099526"></a>

## simde_vcombine_u64

Source/ThirdParty/simde/include/simde/arm/neon/combine.h, строка 312 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcombine_u64(simde_uint64x1_t low,simde_uint64x1_t high)
```

AST с фрагментами · строки 312–334

```
313 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
314   Возвращает vcombine_u64(low, high)
315   Ветка препроцессора — #else
316     Объявляет — simde_uint64x2_private r_;
317     Объявляет — simde_uint64x1_private low_ = simde_uint64x1_to_private(low), high_ = simde_uint64x1_to_private(high);
321     Ветка препроцессора — #if defined(SIMDE_VECTOR_SUBSCRIPT) && HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
322       Записывает в r_.values значение __builtin_shufflevector(low_.values, high_.values, 0, 1)
323       Ветка препроцессора — #else
324         Объявляет — size_t halfway = (sizeof(r_.values) / sizeof(r_.values[0])) / 2;
325         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
326         Операция — i < halfway
326         Фрагмент с неоднозначным синтаксисом — i++)
327         Записывает в r_.values[i] значение low_.values[i]
328         Записывает в r_.values[i + halfway] значение high_.values[i]
332     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099527"></a>

## simde_vcreate_s8

Source/ThirdParty/simde/include/simde/arm/neon/create.h, строка 45 · function

```
simde_vcreate_s8(uint64_t a)
```

AST · строки 45–51

```
46 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
47   Возвращает vcreate_s8(a)
48   Ветка препроцессора — #else
49     Возвращает simde_vreinterpret_s8_u64(simde_vdup_n_u64(a))
```

<a id="sym-2099528"></a>

## simde_vcreate_s16

Source/ThirdParty/simde/include/simde/arm/neon/create.h, строка 59 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vcreate_s16(uint64_t a)
```

AST · строки 59–65

```
60 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
61   Возвращает vcreate_s16(a)
62   Ветка препроцессора — #else
63     Возвращает simde_vreinterpret_s16_u64(simde_vdup_n_u64(a))
```

<a id="sym-2099529"></a>

## simde_vcreate_s32

Source/ThirdParty/simde/include/simde/arm/neon/create.h, строка 73 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vcreate_s32(uint64_t a)
```

AST · строки 73–79

```
74 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
75   Возвращает vcreate_s32(a)
76   Ветка препроцессора — #else
77     Возвращает simde_vreinterpret_s32_u64(simde_vdup_n_u64(a))
```

<a id="sym-2099530"></a>

## simde_vcreate_s64

Source/ThirdParty/simde/include/simde/arm/neon/create.h, строка 87 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vcreate_s64(uint64_t a)
```

AST · строки 87–93

```
88 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
89   Возвращает vcreate_s64(a)
90   Ветка препроцессора — #else
91     Возвращает simde_vreinterpret_s64_u64(simde_vdup_n_u64(a))
```

<a id="sym-2099531"></a>

## simde_vcreate_u8

Source/ThirdParty/simde/include/simde/arm/neon/create.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vcreate_u8(uint64_t a)
```

AST · строки 101–107

```
102 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
103   Возвращает vcreate_u8(a)
104   Ветка препроцессора — #else
105     Возвращает simde_vreinterpret_u8_u64(simde_vdup_n_u64(a))
```

<a id="sym-2099532"></a>

## simde_vcreate_u16

Source/ThirdParty/simde/include/simde/arm/neon/create.h, строка 115 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vcreate_u16(uint64_t a)
```

AST · строки 115–121

```
116 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
117   Возвращает vcreate_u16(a)
118   Ветка препроцессора — #else
119     Возвращает simde_vreinterpret_u16_u64(simde_vdup_n_u64(a))
```

<a id="sym-2099533"></a>

## simde_vcreate_u32

Source/ThirdParty/simde/include/simde/arm/neon/create.h, строка 129 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcreate_u32(uint64_t a)
```

AST · строки 129–135

```
130 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
131   Возвращает vcreate_u32(a)
132   Ветка препроцессора — #else
133     Возвращает simde_vreinterpret_u32_u64(simde_vdup_n_u64(a))
```

<a id="sym-2099534"></a>

## simde_vcreate_u64

Source/ThirdParty/simde/include/simde/arm/neon/create.h, строка 143 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcreate_u64(uint64_t a)
```

AST · строки 143–149

```
144 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
145   Возвращает vcreate_u64(a)
146   Ветка препроцессора — #else
147     Возвращает simde_vdup_n_u64(a)
```

<a id="sym-2099535"></a>

## simde_vcreate_f32

Source/ThirdParty/simde/include/simde/arm/neon/create.h, строка 157 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vcreate_f32(uint64_t a)
```

AST · строки 157–163

```
158 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
159   Возвращает vcreate_f32(a)
160   Ветка препроцессора — #else
161     Возвращает simde_vreinterpret_f32_u64(simde_vdup_n_u64(a))
```

<a id="sym-2099536"></a>

## simde_vcreate_f64

Source/ThirdParty/simde/include/simde/arm/neon/create.h, строка 171 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vcreate_f64(uint64_t a)
```

AST · строки 171–177

```
172 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
173   Возвращает vcreate_f64(a)
174   Ветка препроцессора — #else
175     Возвращает simde_vreinterpret_f64_u64(simde_vdup_n_u64(a))
```

<a id="sym-2099537"></a>

## simde_vcvt_f16_f32

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 39 · function

```
simde_vcvt_f16_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 39–57

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
41   Возвращает vcvt_f16_f32(a)
42   Ветка препроцессора — #else
43     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
44     Объявляет — simde_float16x4_private r_;
46     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FLOAT16_VECTOR)
47       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
48       Ветка препроцессора — #else
49         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
50         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
50         Фрагмент с неоднозначным синтаксисом — i++)
51         Записывает в r_.values[i] значение simde_float16_from_float32(a_.values[i])
55     Возвращает simde_float16x4_from_private(r_)
```

<a id="sym-2099538"></a>

## simde_vcvt_f32_f16

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 65 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vcvt_f32_f16(simde_float16x4_t a)
```

AST с фрагментами · строки 65–83

```
66 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
67   Возвращает vcvt_f32_f16(a)
68   Ветка препроцессора — #else
69     Объявляет — simde_float16x4_private a_ = simde_float16x4_to_private(a);
70     Объявляет — simde_float32x4_private r_;
72     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FLOAT16_VECTOR)
73       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
74       Ветка препроцессора — #else
75         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
76         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
76         Фрагмент с неоднозначным синтаксисом — i++)
77         Записывает в r_.values[i] значение simde_float16_to_float32(a_.values[i])
81     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2099539"></a>

## simde_vcvt_f32_f64

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 91 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vcvt_f32_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 91–109

```
92 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
93   Возвращает vcvt_f32_f64(a)
94   Ветка препроцессора — #else
95     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
96     Объявляет — simde_float32x2_private r_;
98     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
99       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
100       Ветка препроцессора — #else
101         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
102         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
102         Фрагмент с неоднозначным синтаксисом — i++)
103         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(simde_float32, a_.values[i])
107     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2099540"></a>

## simde_vcvt_f64_f32

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 117 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vcvt_f64_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 117–135

```
118 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
119   Возвращает vcvt_f64_f32(a)
120   Ветка препроцессора — #else
121     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
122     Объявляет — simde_float64x2_private r_;
124     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
125       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
126       Ветка препроцессора — #else
127         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
128         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
128         Фрагмент с неоднозначным синтаксисом — i++)
129         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(simde_float64, a_.values[i])
133     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2099541"></a>

## simde_x_vcvts_s16_f16

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 143 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_x_vcvts_s16_f16(simde_float16 a)
```

AST с фрагментами · строки 143–158

```
144 Ветка препроцессора — #if defined(SIMDE_FAST_CONVERSION_RANGE) && defined(SIMDE_ARM_NEON_FP16)
145   Возвращает HEDLEY_STATIC_CAST(int16_t, a)
146   Ветка препроцессора — #else
147     Объявляет — simde_float32 af = simde_float16_to_float32(a);
148     Если (HEDLEY_UNLIKELY(af < HEDLEY_STATIC_CAST(simde_float32, INT16_MIN)))
149       Возвращает INT16_MIN
150     Иначе
150       Если (HEDLEY_UNLIKELY(af > HEDLEY_STATIC_CAST(simde_float32, INT16_MAX)))
151         Возвращает INT16_MAX
152       Иначе
152         Если (HEDLEY_UNLIKELY(simde_math_isnanf(af)))
153           Возвращает 0
154         Иначе
155           Возвращает HEDLEY_STATIC_CAST(int16_t, af)
```

<a id="sym-2099542"></a>

## simde_x_vcvts_u16_f16

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 162 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_x_vcvts_u16_f16(simde_float16 a)
```

AST с фрагментами · строки 162–177

```
163 Ветка препроцессора — #if defined(SIMDE_FAST_CONVERSION_RANGE)
164   Возвращает HEDLEY_STATIC_CAST(uint16_t, simde_float16_to_float32(a))
165   Ветка препроцессора — #else
166     Объявляет — simde_float32 af = simde_float16_to_float32(a);
167     Если (HEDLEY_UNLIKELY(af < SIMDE_FLOAT32_C(0.0)))
168       Возвращает 0
169     Иначе
169       Если (HEDLEY_UNLIKELY(af > HEDLEY_STATIC_CAST(simde_float32, UINT16_MAX)))
170         Возвращает UINT16_MAX
171       Иначе
171         Если (simde_math_isnanf(af))
172           Возвращает 0
173         Иначе
174           Возвращает HEDLEY_STATIC_CAST(uint16_t, af)
```

<a id="sym-2099543"></a>

## simde_vcvts_s32_f32

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 181 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vcvts_s32_f32(simde_float32 a)
```

AST с фрагментами · строки 181–197

```
182 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
183   Возвращает vcvts_s32_f32(a)
184   Ветка препроцессора — #elif defined(SIMDE_FAST_CONVERSION_RANGE)
185     Возвращает HEDLEY_STATIC_CAST(int32_t, a)
186     Ветка препроцессора — #else
187       Если (HEDLEY_UNLIKELY(a < HEDLEY_STATIC_CAST(simde_float32, INT32_MIN)))
188         Возвращает INT32_MIN
189       Иначе
189         Если (HEDLEY_UNLIKELY(a > HEDLEY_STATIC_CAST(simde_float32, INT32_MAX)))
190           Возвращает INT32_MAX
191         Иначе
191           Если (HEDLEY_UNLIKELY(simde_math_isnanf(a)))
192             Возвращает 0
193           Иначе
194             Возвращает HEDLEY_STATIC_CAST(int32_t, a)
```

<a id="sym-2099544"></a>

## simde_vcvts_u32_f32

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 205 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vcvts_u32_f32(simde_float32 a)
```

AST с фрагментами · строки 205–221

```
206 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && !defined(SIMDE_BUG_CLANG_46844)
207   Возвращает vcvts_u32_f32(a)
208   Ветка препроцессора — #elif defined(SIMDE_FAST_CONVERSION_RANGE)
209     Возвращает HEDLEY_STATIC_CAST(uint32_t, a)
210     Ветка препроцессора — #else
211       Если (HEDLEY_UNLIKELY(a < SIMDE_FLOAT32_C(0.0)))
212         Возвращает 0
213       Иначе
213         Если (HEDLEY_UNLIKELY(a > HEDLEY_STATIC_CAST(simde_float32, UINT32_MAX)))
214           Возвращает UINT32_MAX
215         Иначе
215           Если (simde_math_isnanf(a))
216             Возвращает 0
217           Иначе
218             Возвращает HEDLEY_STATIC_CAST(uint32_t, a)
```

<a id="sym-2099545"></a>

## simde_vcvts_f32_s32

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 229 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32 simde_vcvts_f32_s32(int32_t a)
```

AST · строки 229–235

```
230 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
231   Возвращает vcvts_f32_s32(a)
232   Ветка препроцессора — #else
233     Возвращает HEDLEY_STATIC_CAST(simde_float32, a)
```

<a id="sym-2099546"></a>

## simde_vcvts_f32_u32

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 243 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32 simde_vcvts_f32_u32(uint32_t a)
```

AST · строки 243–249

```
244 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && !defined(SIMDE_BUG_CLANG_46844)
245   Возвращает vcvts_f32_u32(a)
246   Ветка препроцессора — #else
247     Возвращает HEDLEY_STATIC_CAST(simde_float32, a)
```

<a id="sym-2099547"></a>

## simde_vcvtd_s64_f64

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 258 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vcvtd_s64_f64(simde_float64 a)
```

AST с фрагментами · строки 258–274

```
259 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
260   Возвращает vcvtd_s64_f64(a)
261   Ветка препроцессора — #elif defined(SIMDE_FAST_CONVERSION_RANGE)
262     Возвращает HEDLEY_STATIC_CAST(int64_t, a)
263     Ветка препроцессора — #else
264       Если (HEDLEY_UNLIKELY(a < HEDLEY_STATIC_CAST(simde_float64, INT64_MIN)))
265         Возвращает INT64_MIN
266       Иначе
266         Если (HEDLEY_UNLIKELY(a > HEDLEY_STATIC_CAST(simde_float64, INT64_MAX)))
267           Возвращает INT64_MAX
268         Иначе
268           Если (simde_math_isnanf(a))
269             Возвращает 0
270           Иначе
271             Возвращает HEDLEY_STATIC_CAST(int64_t, a)
```

<a id="sym-2099548"></a>

## simde_vcvtd_u64_f64

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 282 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vcvtd_u64_f64(simde_float64 a)
```

AST с фрагментами · строки 282–298

```
283 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && !defined(SIMDE_BUG_CLANG_46844)
284   Возвращает vcvtd_u64_f64(a)
285   Ветка препроцессора — #elif defined(SIMDE_FAST_CONVERSION_RANGE)
286     Возвращает HEDLEY_STATIC_CAST(uint64_t, a)
287     Ветка препроцессора — #else
288       Если (HEDLEY_UNLIKELY(a < SIMDE_FLOAT64_C(0.0)))
289         Возвращает 0
290       Иначе
290         Если (HEDLEY_UNLIKELY(a > HEDLEY_STATIC_CAST(simde_float64, UINT64_MAX)))
291           Возвращает UINT64_MAX
292         Иначе
292           Если (simde_math_isnan(a))
293             Возвращает 0
294           Иначе
295             Возвращает HEDLEY_STATIC_CAST(uint64_t, a)
```

<a id="sym-2099549"></a>

## simde_vcvtd_f64_s64

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 306 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64 simde_vcvtd_f64_s64(int64_t a)
```

AST · строки 306–312

```
307 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
308   Возвращает vcvtd_f64_s64(a)
309   Ветка препроцессора — #else
310     Возвращает HEDLEY_STATIC_CAST(simde_float64, a)
```

<a id="sym-2099550"></a>

## simde_vcvtd_f64_u64

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 320 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64 simde_vcvtd_f64_u64(uint64_t a)
```

AST · строки 320–326

```
321 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && !defined(SIMDE_BUG_CLANG_46844)
322   Возвращает vcvtd_f64_u64(a)
323   Ветка препроцессора — #else
324     Возвращает HEDLEY_STATIC_CAST(simde_float64, a)
```

<a id="sym-2099551"></a>

## simde_vcvt_s16_f16

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 334 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vcvt_s16_f16(simde_float16x4_t a)
```

AST с фрагментами · строки 334–352

```
335 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
336   Возвращает vcvt_s16_f16(a)
337   Ветка препроцессора — #else
338     Объявляет — simde_float16x4_private a_ = simde_float16x4_to_private(a);
339     Объявляет — simde_int16x4_private r_;
341     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FAST_CONVERSION_RANGE) && defined(SIMDE_FLOAT16_VECTOR)
342       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
343       Ветка препроцессора — #else
344         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
345         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
345         Фрагмент с неоднозначным синтаксисом — i++)
346         Записывает в r_.values[i] значение simde_x_vcvts_s16_f16(a_.values[i])
350     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2099552"></a>

## simde_vcvt_s32_f32

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 360 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vcvt_s32_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 360–378

```
361 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
362   Возвращает vcvt_s32_f32(a)
363   Ветка препроцессора — #else
364     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
365     Объявляет — simde_int32x2_private r_;
367     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FAST_CONVERSION_RANGE)
368       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
369       Ветка препроцессора — #else
370         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
371         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
371         Фрагмент с неоднозначным синтаксисом — i++)
372         Записывает в r_.values[i] значение simde_vcvts_s32_f32(a_.values[i])
376     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2099553"></a>

## simde_vcvt_u16_f16

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 386 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vcvt_u16_f16(simde_float16x4_t a)
```

AST с фрагментами · строки 386–404

```
387 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
388   Возвращает vcvt_u16_f16(a)
389   Ветка препроцессора — #else
390     Объявляет — simde_float16x4_private a_ = simde_float16x4_to_private(a);
391     Объявляет — simde_uint16x4_private r_;
393     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FAST_CONVERSION_RANGE) && defined(SIMDE_FLOAT16_VECTOR)
394       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
395       Ветка препроцессора — #else
396         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
397         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
397         Фрагмент с неоднозначным синтаксисом — i++)
398         Записывает в r_.values[i] значение simde_x_vcvts_u16_f16(a_.values[i])
402     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099554"></a>

## simde_vcvt_u32_f32

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 412 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vcvt_u32_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 412–430

```
413 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && !defined(SIMDE_BUG_CLANG_46844)
414   Возвращает vcvt_u32_f32(a)
415   Ветка препроцессора — #else
416     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
417     Объявляет — simde_uint32x2_private r_;
419     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FAST_CONVERSION_RANGE)
420       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
421       Ветка препроцессора — #else
422         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
423         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
423         Фрагмент с неоднозначным синтаксисом — i++)
424         Записывает в r_.values[i] значение simde_vcvts_u32_f32(a_.values[i])
428     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099555"></a>

## simde_vcvt_s64_f64

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 438 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vcvt_s64_f64(simde_float64x1_t a)
```

AST с фрагментами · строки 438–456

```
439 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
440   Возвращает vcvt_s64_f64(a)
441   Ветка препроцессора — #else
442     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a);
443     Объявляет — simde_int64x1_private r_;
445     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FAST_CONVERSION_RANGE)
446       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
447       Ветка препроцессора — #else
448         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
449         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
449         Фрагмент с неоднозначным синтаксисом — i++)
450         Записывает в r_.values[i] значение simde_vcvtd_s64_f64(a_.values[i])
454     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2099556"></a>

## simde_vcvt_u64_f64

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 464 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vcvt_u64_f64(simde_float64x1_t a)
```

AST с фрагментами · строки 464–483

```
465 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && !defined(SIMDE_BUG_CLANG_46844)
466   Возвращает vcvt_u64_f64(a)
467   Ветка препроцессора — #else
468     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a);
469     Объявляет — simde_uint64x1_private r_;
471     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FAST_CONVERSION_RANGE)
472       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
473       Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values >= SIMDE_FLOAT64_C(0.0)))
474       Ветка препроцессора — #else
475         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
476         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
476         Фрагмент с неоднозначным синтаксисом — i++)
477         Записывает в r_.values[i] значение simde_vcvtd_u64_f64(a_.values[i])
481     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099557"></a>

## simde_vcvtq_s16_f16

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 492 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vcvtq_s16_f16(simde_float16x8_t a)
```

AST с фрагментами · строки 492–510

```
493 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
494   Возвращает vcvtq_s16_f16(a)
495   Ветка препроцессора — #else
496     Объявляет — simde_float16x8_private a_ = simde_float16x8_to_private(a);
497     Объявляет — simde_int16x8_private r_;
499     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FAST_CONVERSION_RANGE) && defined(SIMDE_FLOAT16_VECTOR)
500       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
501       Ветка препроцессора — #else
502         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
503         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
503         Фрагмент с неоднозначным синтаксисом — i++)
504         Записывает в r_.values[i] значение simde_x_vcvts_s16_f16(a_.values[i])
508     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2099558"></a>

## simde_vcvtq_s32_f32

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 518 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vcvtq_s32_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 518–588

```
519 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
520   Возвращает vcvtq_s32_f32(a)
521   Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE) && defined(SIMDE_FAST_NANS)
522     Возвращает vec_signed(a)
523     Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE) && !defined(SIMDE_BUG_GCC_101614)
524       Возвращает (a == a) & vec_signed(a)
525       Ветка препроцессора — #else
526         Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
527         Объявляет — simde_int32x4_private r_;
529         Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
530           Записывает в r_.v128 значение wasm_i32x4_trunc_sat_f32x4(a_.v128)
531           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
532             Ветка препроцессора — #if !defined(SIMDE_FAST_CONVERSION_RANGE)
533               Объявляет — const __m128i i32_max_mask = _mm_castps_si128(_mm_cmpgt_ps(a_.m128, _mm_set1_ps(SIMDE_FLOAT32_C(2147483520.0))));
534               Объявляет — const __m128 clamped = _mm_max_ps(a_.m128, _mm_set1_ps(HEDLEY_STATIC_CAST(simde_float32, INT32_MIN)));
535               Ветка препроцессора — #else
536                 Объявляет — const __m128 clamped = a_.m128;
539             Записывает в r_.m128i значение _mm_cvttps_epi32(clamped)
541             Ветка препроцессора — #if !defined(SIMDE_FAST_CONVERSION_RANGE)
542               Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
543                 Записывает в r_.m128i значение _mm_castps_si128( _mm_blendv_ps( _mm_castsi128_ps(r_.m128i), _mm_castsi128_ps(_mm_set1_epi32(INT32_MAX)), _mm_castsi128_ps(i32_max_mask) ) )
551                 Ветка препроцессора — #else
552                   Записывает в r_.m128i значение _mm_or_si128( _mm_and_si128(i32_max_mask, _mm_set1_epi32(INT32_MAX)), _mm_andnot_si128(i32_max_mask, r_.m128i) )
560             Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
561               Записывает в r_.m128i значение _mm_and_si128(r_.m128i, _mm_castps_si128(_mm_cmpord_ps(a_.m128, a_.m128)))
563             Ветка препроцессора — #elif defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FAST_CONVERSION_RANGE) && !defined(SIMDE_FAST_NANS)
564               Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
565               Ветка препроцессора — #elif defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_IEEE754_STORAGE)
566                 Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
568                 Объявляет — static const float SIMDE_VECTOR(16)
568                 Записывает в max_representable значение { SIMDE_FLOAT32_C(2147483520.0), SIMDE_FLOAT32_C(2147483520.0), SIMDE_FLOAT32_C(2147483520.0), SIMDE_FLOAT32_C(2147483520.0) }
569                 Объявляет — int32_t SIMDE_VECTOR(16)
569                 Записывает в max_mask значение HEDLEY_REINTERPRET_CAST(__typeof__(max_mask), a_.values > max_representable)
570                 Объявляет — int32_t SIMDE_VECTOR(16)
570                 Записывает в max_i32 значение { INT32_MAX, INT32_MAX, INT32_MAX, INT32_MAX }
571                 Записывает в r_.values значение (max_i32 & max_mask) | (r_.values & ~max_mask)
573                 Объявляет — static const float SIMDE_VECTOR(16)
573                 Записывает в min_representable значение { HEDLEY_STATIC_CAST(simde_float32, INT32_MIN), HEDLEY_STATIC_CAST(simde_float32, INT32_MIN), HEDLEY_STATIC_CAST(simde_float32, INT32_MIN), HEDLEY_STATIC_CAST(simde_float32, INT32_MIN) }
574                 Объявляет — int32_t SIMDE_VECTOR(16)
574                 Записывает в min_mask значение HEDLEY_REINTERPRET_CAST(__typeof__(min_mask), a_.values < min_representable)
575                 Объявляет — int32_t SIMDE_VECTOR(16)
575                 Записывает в min_i32 значение { INT32_MIN, INT32_MIN, INT32_MIN, INT32_MIN }
576                 Записывает в r_.values значение (min_i32 & min_mask) | (r_.values & ~min_mask)
578                 Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == a_.values)
579                 Ветка препроцессора — #else
580                   Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
581                   Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
581                   Фрагмент с неоднозначным синтаксисом — i++)
582                   Записывает в r_.values[i] значение simde_vcvts_s32_f32(a_.values[i])
586         Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099559"></a>

## simde_vcvtq_u16_f16

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 596 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vcvtq_u16_f16(simde_float16x8_t a)
```

AST с фрагментами · строки 596–614

```
597 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
598   Возвращает vcvtq_u16_f16(a)
599   Ветка препроцессора — #else
600     Объявляет — simde_float16x8_private a_ = simde_float16x8_to_private(a);
601     Объявляет — simde_uint16x8_private r_;
603     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FAST_CONVERSION_RANGE) && defined(SIMDE_FLOAT16_VECTOR)
604       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
605       Ветка препроцессора — #else
606         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
607         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
607         Фрагмент с неоднозначным синтаксисом — i++)
608         Записывает в r_.values[i] значение simde_x_vcvts_u16_f16(a_.values[i])
612     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099560"></a>

## simde_vcvtq_u32_f32

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 622 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcvtq_u32_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 622–681

```
623 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && !defined(SIMDE_BUG_CLANG_46844)
624   Возвращает vcvtq_u32_f32(a)
625   Ветка препроцессора — #else
626     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
627     Объявляет — simde_uint32x4_private r_;
629     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
630       Записывает в r_.v128 значение wasm_u32x4_trunc_sat_f32x4(a_.v128)
631       Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
632         Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
633           Записывает в r_.m128i значение _mm_cvttps_epu32(a_.m128)
634           Ветка препроцессора — #else
635             Объявляет — __m128 first_oob_high = _mm_set1_ps(SIMDE_FLOAT32_C(4294967296.0));
636             Объявляет — __m128 neg_zero_if_too_high = _mm_castsi128_ps( _mm_slli_epi32( _mm_castps_si128(_mm_cmple_ps(first_oob_high, a_.m128)), 31 ) );
643             Записывает в r_.m128i значение _mm_xor_si128( _mm_cvttps_epi32( _mm_sub_ps(a_.m128, _mm_and_ps(neg_zero_if_too_high, first_oob_high)) ), _mm_castps_si128(neg_zero_if_too_high) )
652         Ветка препроцессора — #if !defined(SIMDE_FAST_CONVERSION_RANGE)
653           Записывает в r_.m128i значение _mm_and_si128(r_.m128i, _mm_castps_si128(_mm_cmpgt_ps(a_.m128, _mm_set1_ps(SIMDE_FLOAT32_C(0.0)))))
654           Записывает в r_.m128i значение _mm_or_si128 (r_.m128i, _mm_castps_si128(_mm_cmpge_ps(a_.m128, _mm_set1_ps(SIMDE_FLOAT32_C(4294967296.0)))))
657         Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
658           Записывает в r_.m128i значение _mm_and_si128(r_.m128i, _mm_castps_si128(_mm_cmpord_ps(a_.m128, a_.m128)))
660         Ветка препроцессора — #elif defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FAST_CONVERSION_RANGE)
661           Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
662           Ветка препроцессора — #elif defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_IEEE754_STORAGE)
663             Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
665             Объявляет — const __typeof__(a_.values)
665             Записывает в max_representable значение { SIMDE_FLOAT32_C(4294967040.0), SIMDE_FLOAT32_C(4294967040.0), SIMDE_FLOAT32_C(4294967040.0), SIMDE_FLOAT32_C(4294967040.0) }
666             Обновляет r_.values операцией |= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > max_representable)
668             Объявляет — const __typeof__(a_.values)
668             Записывает в min_representable значение { SIMDE_FLOAT32_C(0.0), }
669             Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > min_representable)
671             Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == a_.values)
672             Ветка препроцессора — #else
673               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
674               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
674               Фрагмент с неоднозначным синтаксисом — i++)
675               Записывает в r_.values[i] значение simde_vcvts_u32_f32(a_.values[i])
679     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099561"></a>

## simde_vcvtq_s64_f64

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 689 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vcvtq_s64_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 689–767

```
690 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
691   Возвращает vcvtq_s64_f64(a)
692   Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE) && defined(SIMDE_FAST_NANS)
693     Возвращает vec_signed(a)
694     Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
695       Возвращает (a == a) & vec_signed(a)
696       Ветка препроцессора — #else
697         Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
698         Объявляет — simde_int64x2_private r_;
700         Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE) && (defined(SIMDE_ARCH_AMD64) || (defined(SIMDE_X86_AVX512DQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)))
701           Ветка препроцессора — #if !defined(SIMDE_FAST_CONVERSION_RANGE)
702             Объявляет — const __m128i i64_max_mask = _mm_castpd_si128(_mm_cmpge_pd(a_.m128d, _mm_set1_pd(HEDLEY_STATIC_CAST(simde_float64, INT64_MAX))));
703             Объявляет — const __m128d clamped_low = _mm_max_pd(a_.m128d, _mm_set1_pd(HEDLEY_STATIC_CAST(simde_float64, INT64_MIN)));
704             Ветка препроцессора — #else
705               Объявляет — const __m128d clamped_low = a_.m128d;
708           Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
709             Записывает в r_.m128i значение _mm_cvttpd_epi64(clamped_low)
710             Ветка препроцессора — #else
711               Записывает в r_.m128i значение _mm_set_epi64x( _mm_cvttsd_si64(_mm_unpackhi_pd(clamped_low, clamped_low)), _mm_cvttsd_si64(clamped_low) )
718           Ветка препроцессора — #if !defined(SIMDE_FAST_CONVERSION_RANGE)
719             Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
720               Записывает в r_.m128i значение _mm_castpd_si128( _mm_blendv_pd( _mm_castsi128_pd(r_.m128i), _mm_castsi128_pd(_mm_set1_epi64x(INT64_MAX)), _mm_castsi128_pd(i64_max_mask) ) )
728               Ветка препроцессора — #else
729                 Записывает в r_.m128i значение _mm_or_si128( _mm_and_si128(i64_max_mask, _mm_set1_epi64x(INT64_MAX)), _mm_andnot_si128(i64_max_mask, r_.m128i) )
737           Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
738             Записывает в r_.m128i значение _mm_and_si128(r_.m128i, _mm_castpd_si128(_mm_cmpord_pd(a_.m128d, a_.m128d)))
740           Ветка препроцессора — #elif defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FAST_CONVERSION_RANGE)
741             Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
742             Ветка препроцессора — #elif defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_IEEE754_STORAGE)
743               Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
745               Объявляет — const __typeof__((a_.values))
745               Записывает в max_representable значение { SIMDE_FLOAT64_C(9223372036854774784.0), SIMDE_FLOAT64_C(9223372036854774784.0) }
746               Обновляет __typeof__(r_.values) операцией max_mask = с HEDLEY_REINTERPRET_CAST(__typeof__(max_mask), a_.values > max_representable)
747               Обновляет __typeof__(r_.values) операцией max_i64 = с { INT64_MAX, INT64_MAX }
748               Записывает в r_.values значение (max_i64 & max_mask) | (r_.values & ~max_mask)
750               Объявляет — const __typeof__((a_.values))
750               Записывает в min_representable значение { HEDLEY_STATIC_CAST(simde_float64, INT64_MIN), HEDLEY_STATIC_CAST(simde_float64, INT64_MIN) }
751               Обновляет __typeof__(r_.values) операцией min_mask = с HEDLEY_REINTERPRET_CAST(__typeof__(min_mask), a_.values < min_representable)
752               Обновляет __typeof__(r_.values) операцией min_i64 = с { INT64_MIN, INT64_MIN }
753               Записывает в r_.values значение (min_i64 & min_mask) | (r_.values & ~min_mask)
755               Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
756                 Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values == a_.values)
758               Ветка препроцессора — #else
759                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
760                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
760                 Фрагмент с неоднозначным синтаксисом — i++)
761                 Записывает в r_.values[i] значение simde_vcvtd_s64_f64(a_.values[i])
765         Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2099562"></a>

## simde_vcvtq_u64_f64

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 775 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcvtq_u64_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 775–838

```
776 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && !defined(SIMDE_BUG_CLANG_46844)
777   Возвращает vcvtq_u64_f64(a)
778   Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE) && defined(SIMDE_FAST_NANS)
779     Возвращает vec_unsigned(a)
780     Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
781       Возвращает HEDLEY_REINTERPRET_CAST(simde_uint64x2_t, (a == a)) & vec_unsigned(a)
782       Ветка препроцессора — #else
783         Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
784         Объявляет — simde_uint64x2_private r_;
786         Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FAST_CONVERSION_RANGE)
787           Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
788           Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE) && (defined(SIMDE_ARCH_AMD64) || (defined(SIMDE_X86_AVX512DQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)))
789             Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
790               Записывает в r_.m128i значение _mm_cvttpd_epu64(a_.m128d)
791               Ветка препроцессора — #else
792                 Объявляет — __m128d first_oob_high = _mm_set1_pd(SIMDE_FLOAT64_C(18446744073709551616.0));
793                 Объявляет — __m128d neg_zero_if_too_high = _mm_castsi128_pd( _mm_slli_epi64( _mm_castpd_si128(_mm_cmple_pd(first_oob_high, a_.m128d)), 63 ) );
800                 Объявляет — __m128d tmp = _mm_sub_pd(a_.m128d, _mm_and_pd(neg_zero_if_too_high, first_oob_high));
801                 Записывает в r_.m128i значение _mm_xor_si128( _mm_set_epi64x( _mm_cvttsd_si64(_mm_unpackhi_pd(tmp, tmp)), _mm_cvttsd_si64(tmp) ), _mm_castpd_si128(neg_zero_if_too_high) )
811             Ветка препроцессора — #if !defined(SIMDE_FAST_CONVERSION_RANGE)
812               Записывает в r_.m128i значение _mm_and_si128(r_.m128i, _mm_castpd_si128(_mm_cmpgt_pd(a_.m128d, _mm_set1_pd(SIMDE_FLOAT64_C(0.0)))))
813               Записывает в r_.m128i значение _mm_or_si128 (r_.m128i, _mm_castpd_si128(_mm_cmpge_pd(a_.m128d, _mm_set1_pd(SIMDE_FLOAT64_C(18446744073709551616.0)))))
816             Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
817               Записывает в r_.m128i значение _mm_and_si128(r_.m128i, _mm_castpd_si128(_mm_cmpord_pd(a_.m128d, a_.m128d)))
819             Ветка препроцессора — #elif defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_IEEE754_STORAGE)
820               Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
822               Объявляет — const __typeof__(a_.values)
822               Записывает в max_representable значение { SIMDE_FLOAT64_C(18446744073709549568.0), SIMDE_FLOAT64_C(18446744073709549568.0) }
823               Обновляет r_.values операцией |= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > max_representable)
825               Объявляет — const __typeof__(a_.values)
825               Записывает в min_representable значение { SIMDE_FLOAT64_C(0.0), }
826               Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), a_.values > min_representable)
828               Обновляет r_.values операцией &= с HEDLEY_REINTERPRET_CAST(__typeof__(r_.values), (a_.values == a_.values))
829               Ветка препроцессора — #else
830                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
831                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
831                 Фрагмент с неоднозначным синтаксисом — i++)
832                 Записывает в r_.values[i] значение simde_vcvtd_u64_f64(a_.values[i])
836         Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099563"></a>

## simde_vcvt_f16_s16

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 846 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float16x4_t simde_vcvt_f16_s16(simde_int16x4_t a)
```

AST с фрагментами · строки 846–868

```
847 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
848   Возвращает vcvt_f16_s16(a)
849   Ветка препроцессора — #else
850     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
851     Объявляет — simde_float16x4_private r_;
853     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FLOAT16_VECTOR)
854       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
855       Ветка препроцессора — #else
856         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
857         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
857         Фрагмент с неоднозначным синтаксисом — i++)
858         Ветка препроцессора — #if SIMDE_FLOAT16_API != SIMDE_FLOAT16_API_PORTABLE && SIMDE_FLOAT16_API != SIMDE_FLOAT16_API_FP16_NO_ABI
859           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(simde_float16_t, a_.values[i])
860           Ветка препроцессора — #else
861             Записывает в r_.values[i] значение simde_float16_from_float32(HEDLEY_STATIC_CAST(simde_float32_t, a_.values[i]))
866     Возвращает simde_float16x4_from_private(r_)
```

<a id="sym-2099564"></a>

## simde_vcvt_f32_s32

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 876 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vcvt_f32_s32(simde_int32x2_t a)
```

AST с фрагментами · строки 876–894

```
877 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
878   Возвращает vcvt_f32_s32(a)
879   Ветка препроцессора — #else
880     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
881     Объявляет — simde_float32x2_private r_;
883     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
884       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
885       Ветка препроцессора — #else
886         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
887         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
887         Фрагмент с неоднозначным синтаксисом — i++)
888         Записывает в r_.values[i] значение simde_vcvts_f32_s32(a_.values[i])
892     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2099565"></a>

## simde_vcvt_f16_u16

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 902 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float16x4_t simde_vcvt_f16_u16(simde_uint16x4_t a)
```

AST с фрагментами · строки 902–920

```
903 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
904   Возвращает vcvt_f16_u16(a)
905   Ветка препроцессора — #else
906     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
907     Объявляет — simde_float16x4_private r_;
909     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
910     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
910     Фрагмент с неоднозначным синтаксисом — i++)
911     Ветка препроцессора — #if SIMDE_FLOAT16_API != SIMDE_FLOAT16_API_PORTABLE && SIMDE_FLOAT16_API != SIMDE_FLOAT16_API_FP16_NO_ABI
912       Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(simde_float16_t, a_.values[i])
913       Ветка препроцессора — #else
914         Записывает в r_.values[i] значение simde_float16_from_float32(HEDLEY_STATIC_CAST(simde_float32_t, a_.values[i]))
918     Возвращает simde_float16x4_from_private(r_)
```

<a id="sym-2099566"></a>

## simde_vcvt_f32_u32

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 928 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vcvt_f32_u32(simde_uint32x2_t a)
```

AST с фрагментами · строки 928–946

```
929 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && !defined(SIMDE_BUG_CLANG_46844)
930   Возвращает vcvt_f32_u32(a)
931   Ветка препроцессора — #else
932     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
933     Объявляет — simde_float32x2_private r_;
935     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
936       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
937       Ветка препроцессора — #else
938         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
939         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
939         Фрагмент с неоднозначным синтаксисом — i++)
940         Записывает в r_.values[i] значение simde_vcvts_f32_u32(a_.values[i])
944     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2099567"></a>

## simde_vcvt_f64_s64

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 954 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vcvt_f64_s64(simde_int64x1_t a)
```

AST с фрагментами · строки 954–972

```
955 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
956   Возвращает vcvt_f64_s64(a)
957   Ветка препроцессора — #else
958     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a);
959     Объявляет — simde_float64x1_private r_;
961     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
962       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
963       Ветка препроцессора — #else
964         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
965         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
965         Фрагмент с неоднозначным синтаксисом — i++)
966         Записывает в r_.values[i] значение simde_vcvtd_f64_s64(a_.values[i])
970     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2099568"></a>

## simde_vcvt_f64_u64

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 980 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vcvt_f64_u64(simde_uint64x1_t a)
```

AST с фрагментами · строки 980–998

```
981 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && !defined(SIMDE_BUG_CLANG_46844)
982   Возвращает vcvt_f64_u64(a)
983   Ветка препроцессора — #else
984     Объявляет — simde_uint64x1_private a_ = simde_uint64x1_to_private(a);
985     Объявляет — simde_float64x1_private r_;
987     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
988       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
989       Ветка препроцессора — #else
990         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
991         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
991         Фрагмент с неоднозначным синтаксисом — i++)
992         Записывает в r_.values[i] значение simde_vcvtd_f64_u64(a_.values[i])
996     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2099569"></a>

## simde_vcvtq_f16_s16

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 1006 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float16x8_t simde_vcvtq_f16_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 1006–1028

```
1007 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
1008   Возвращает vcvtq_f16_s16(a)
1009   Ветка препроцессора — #else
1010     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
1011     Объявляет — simde_float16x8_private r_;
1013     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FLOAT16_VECTOR)
1014       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
1015       Ветка препроцессора — #else
1016         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1017         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
1017         Фрагмент с неоднозначным синтаксисом — i++)
1018         Ветка препроцессора — #if SIMDE_FLOAT16_API != SIMDE_FLOAT16_API_PORTABLE && SIMDE_FLOAT16_API != SIMDE_FLOAT16_API_FP16_NO_ABI
1019           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(simde_float16_t, a_.values[i])
1020           Ветка препроцессора — #else
1021             Записывает в r_.values[i] значение simde_float16_from_float32(HEDLEY_STATIC_CAST(simde_float32_t, a_.values[i]))
1026     Возвращает simde_float16x8_from_private(r_)
```

<a id="sym-2099570"></a>

## simde_vcvtq_f32_s32

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 1036 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vcvtq_f32_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 1036–1054

```
1037 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
1038   Возвращает vcvtq_f32_s32(a)
1039   Ветка препроцессора — #else
1040     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
1041     Объявляет — simde_float32x4_private r_;
1043     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
1044       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
1045       Ветка препроцессора — #else
1046         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1047         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
1047         Фрагмент с неоднозначным синтаксисом — i++)
1048         Записывает в r_.values[i] значение simde_vcvts_f32_s32(a_.values[i])
1052     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2099571"></a>

## simde_vcvtq_f16_u16

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 1062 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float16x8_t simde_vcvtq_f16_u16(simde_uint16x8_t a)
```

AST с фрагментами · строки 1062–1084

```
1063 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && !defined(SIMDE_BUG_CLANG_46844) && defined(SIMDE_ARM_NEON_FP16)
1064   Возвращает vcvtq_f16_u16(a)
1065   Ветка препроцессора — #else
1066     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
1067     Объявляет — simde_float16x8_private r_;
1069     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_) && defined(SIMDE_FLOAT16_VECTOR)
1070       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
1071       Ветка препроцессора — #else
1072         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1073         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
1073         Фрагмент с неоднозначным синтаксисом — i++)
1074         Ветка препроцессора — #if SIMDE_FLOAT16_API != SIMDE_FLOAT16_API_PORTABLE && SIMDE_FLOAT16_API != SIMDE_FLOAT16_API_FP16_NO_ABI
1075           Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(simde_float16_t, a_.values[i])
1076           Ветка препроцессора — #else
1077             Записывает в r_.values[i] значение simde_float16_from_float32(HEDLEY_STATIC_CAST(simde_float32_t, a_.values[i]))
1082     Возвращает simde_float16x8_from_private(r_)
```

<a id="sym-2099572"></a>

## simde_vcvtq_f32_u32

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 1092 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vcvtq_f32_u32(simde_uint32x4_t a)
```

AST с фрагментами · строки 1092–1110

```
1093 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && !defined(SIMDE_BUG_CLANG_46844)
1094   Возвращает vcvtq_f32_u32(a)
1095   Ветка препроцессора — #else
1096     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
1097     Объявляет — simde_float32x4_private r_;
1099     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
1100       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
1101       Ветка препроцессора — #else
1102         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1103         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
1103         Фрагмент с неоднозначным синтаксисом — i++)
1104         Записывает в r_.values[i] значение simde_vcvts_f32_u32(a_.values[i])
1108     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2099573"></a>

## simde_vcvtq_f64_s64

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 1118 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vcvtq_f64_s64(simde_int64x2_t a)
```

AST с фрагментами · строки 1118–1140

```
1119 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
1120   Возвращает vcvtq_f64_s64(a)
1121   Ветка препроцессора — #elif defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
1122     Возвращает vec_ctd(a, 0)
1123     Ветка препроцессора — #else
1124       Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
1125       Объявляет — simde_float64x2_private r_;
1127       Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512DQ_NATIVE)
1128         Записывает в r_.m128d значение _mm_cvtepi64_pd(a_.m128i)
1129         Ветка препроцессора — #elif defined(SIMDE_CONVERT_VECTOR_)
1130           Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
1131           Ветка препроцессора — #else
1132             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1133             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
1133             Фрагмент с неоднозначным синтаксисом — i++)
1134             Записывает в r_.values[i] значение simde_vcvtd_f64_s64(a_.values[i])
1138       Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2099574"></a>

## simde_vcvtq_f64_u64

Source/ThirdParty/simde/include/simde/arm/neon/cvt.h, строка 1148 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vcvtq_f64_u64(simde_uint64x2_t a)
```

AST с фрагментами · строки 1148–1166

```
1149 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && !defined(SIMDE_BUG_CLANG_46844)
1150   Возвращает vcvtq_f64_u64(a)
1151   Ветка препроцессора — #else
1152     Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
1153     Объявляет — simde_float64x2_private r_;
1155     Ветка препроцессора — #if defined(SIMDE_CONVERT_VECTOR_)
1156       Вызывает SIMDE_CONVERT_VECTOR_(r_.values, a_.values)
1157       Ветка препроцессора — #else
1158         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
1159         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
1159         Фрагмент с неоднозначным синтаксисом — i++)
1160         Записывает в r_.values[i] значение simde_vcvtd_f64_u64(a_.values[i])
1164     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2099575"></a>

## simde_vcvtnq_s32_f32

Source/ThirdParty/simde/include/simde/arm/neon/cvtn.h, строка 38 · function

```
simde_vcvtnq_s32_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 38–63

```
39 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE)
40   Возвращает vcvtnq_s32_f32(a)
41   Ветка препроцессора — #else
42     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
43     Объявляет — simde_int32x4_private r_;
45     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
46       Если (HEDLEY_UNLIKELY(_MM_GET_ROUNDING_MODE() != _MM_ROUND_NEAREST))
47         Объявляет — unsigned int rounding_mode = _MM_GET_ROUNDING_MODE();
48         Вызывает _MM_SET_ROUNDING_MODE(_MM_ROUND_NEAREST)
49         Записывает в r_.m128i значение _mm_cvtps_epi32(a_.m128)
50         Вызывает _MM_SET_ROUNDING_MODE(rounding_mode)
51       Иначе
52         Записывает в r_.m128i значение _mm_cvtps_epi32(a_.m128)
54       Ветка препроцессора — #else
55         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
56         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
56         Фрагмент с неоднозначным синтаксисом — i++)
57         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int32_t, simde_math_roundevenf(a_.values[i]))
61     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099576"></a>

## simde_vcvtnq_s64_f64

Source/ThirdParty/simde/include/simde/arm/neon/cvtn.h, строка 71 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vcvtnq_s64_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 71–96

```
72 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
73   Возвращает vcvtnq_s64_f64(a)
74   Ветка препроцессора — #else
75     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
76     Объявляет — simde_int64x2_private r_;
78     Ветка препроцессора — #if defined(SIMDE_X86_AVX512DQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
79       Если (HEDLEY_UNLIKELY(_MM_GET_ROUNDING_MODE() != _MM_ROUND_NEAREST))
80         Объявляет — unsigned int rounding_mode = _MM_GET_ROUNDING_MODE();
81         Вызывает _MM_SET_ROUNDING_MODE(_MM_ROUND_NEAREST)
82         Записывает в r_.m128i значение _mm_cvtpd_epi64(a_.m128d)
83         Вызывает _MM_SET_ROUNDING_MODE(rounding_mode)
84       Иначе
85         Записывает в r_.m128i значение _mm_cvtpd_epi64(a_.m128d)
87       Ветка препроцессора — #else
88         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
89         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
89         Фрагмент с неоднозначным синтаксисом — i++)
90         Записывает в r_.values[i] значение HEDLEY_STATIC_CAST(int64_t, simde_math_roundeven(a_.values[i]))
94     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2099577"></a>

## simde_vcvtns_u32_f32

Source/ThirdParty/simde/include/simde/arm/neon/cvtn.h, строка 104 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vcvtns_u32_f32(simde_float32 a)
```

AST с фрагментами · строки 104–120

```
105 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
106   Возвращает vcvtns_u32_f32(a)
107   Ветка препроцессора — #elif defined(SIMDE_FAST_CONVERSION_RANGE)
108     Возвращает HEDLEY_STATIC_CAST(uint32_t, simde_math_roundevenf(a))
109     Ветка препроцессора — #else
110       Если (HEDLEY_UNLIKELY(a < SIMDE_FLOAT32_C(0.0)))
111         Возвращает 0
112       Иначе
112         Если (HEDLEY_UNLIKELY(a > HEDLEY_STATIC_CAST(simde_float32, UINT32_MAX)))
113           Возвращает UINT32_MAX
114         Иначе
114           Если (simde_math_isnanf(a))
115             Возвращает 0
116           Иначе
117             Возвращает HEDLEY_STATIC_CAST(uint32_t, simde_math_roundevenf(a))
```

<a id="sym-2099578"></a>

## simde_vcvtnq_u32_f32

Source/ThirdParty/simde/include/simde/arm/neon/cvtn.h, строка 128 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vcvtnq_u32_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 128–154

```
129 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && !defined(SIMDE_BUG_CLANG_46844)
130   Возвращает vcvtnq_u32_f32(a)
131   Ветка препроцессора — #else
132     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
133     Объявляет — simde_uint32x4_private r_;
135     Ветка препроцессора — #if 0 && defined(SIMDE_X86_AVX512F_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
137       Если (HEDLEY_UNLIKELY(_MM_GET_ROUNDING_MODE() != _MM_ROUND_NEAREST))
138         Объявляет — unsigned int rounding_mode = _MM_GET_ROUNDING_MODE();
139         Вызывает _MM_SET_ROUNDING_MODE(_MM_ROUND_NEAREST)
140         Записывает в r_.m128i значение _mm_cvtps_epu32(a_.m128)
141         Вызывает _MM_SET_ROUNDING_MODE(rounding_mode)
142       Иначе
143         Записывает в r_.m128i значение _mm_cvtps_epu32(a_.m128)
145       Ветка препроцессора — #else
146         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
147         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
147         Фрагмент с неоднозначным синтаксисом — i++)
148         Записывает в r_.values[i] значение simde_vcvtns_u32_f32(a_.values[i])
152     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099579"></a>

## simde_vcvtnd_u64_f64

Source/ThirdParty/simde/include/simde/arm/neon/cvtn.h, строка 162 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vcvtnd_u64_f64(simde_float64 a)
```

AST с фрагментами · строки 162–178

```
163 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
164   Возвращает vcvtnd_u64_f64(a)
165   Ветка препроцессора — #elif defined(SIMDE_FAST_CONVERSION_RANGE)
166     Возвращает HEDLEY_STATIC_CAST(uint64_t, simde_math_roundeven(a))
167     Ветка препроцессора — #else
168       Если (HEDLEY_UNLIKELY(a < SIMDE_FLOAT64_C(0.0)))
169         Возвращает 0
170       Иначе
170         Если (HEDLEY_UNLIKELY(a > HEDLEY_STATIC_CAST(simde_float64, UINT64_MAX)))
171           Возвращает UINT64_MAX
172         Иначе
172           Если (simde_math_isnan(a))
173             Возвращает 0
174           Иначе
175             Возвращает HEDLEY_STATIC_CAST(uint64_t, simde_math_roundeven(a))
```

<a id="sym-2099580"></a>

## simde_vcvtnq_u64_f64

Source/ThirdParty/simde/include/simde/arm/neon/cvtn.h, строка 186 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vcvtnq_u64_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 186–212

```
187 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
188   Возвращает vcvtnq_u64_f64(a)
189   Ветка препроцессора — #else
190     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
191     Объявляет — simde_uint64x2_private r_;
193     Ветка препроцессора — #if 0 && defined(SIMDE_X86_AVX512DQ_NATIVE) && defined(SIMDE_X86_AVX512VL_NATIVE)
195       Если (HEDLEY_UNLIKELY(_MM_GET_ROUNDING_MODE() != _MM_ROUND_NEAREST))
196         Объявляет — unsigned int rounding_mode = _MM_GET_ROUNDING_MODE();
197         Вызывает _MM_SET_ROUNDING_MODE(_MM_ROUND_NEAREST)
198         Записывает в r_.m128i значение _mm_cvtpd_epu64(a_.m128d)
199         Вызывает _MM_SET_ROUNDING_MODE(rounding_mode)
200       Иначе
201         Записывает в r_.m128i значение _mm_cvtpd_epu64(a_.m128d)
203       Ветка препроцессора — #else
204         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
205         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
205         Фрагмент с неоднозначным синтаксисом — i++)
206         Записывает в r_.values[i] значение simde_vcvtnd_u64_f64(a_.values[i])
210     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099581"></a>

## simde_vdot_s32

Source/ThirdParty/simde/include/simde/arm/neon/dot.h, строка 48 · function

```
simde_vdot_s32(simde_int32x2_t r,simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 48–69

```
49 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(__ARM_FEATURE_DOTPROD)
50   Возвращает vdot_s32(r, a, b)
51   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
52     Возвращает simde_vadd_s32(r, simde_vmovn_s64(simde_vpaddlq_s32(simde_vpaddlq_s16(simde_vmull_s8(a, b)))))
53     Ветка препроцессора — #else
54       Объявляет — simde_int32x2_private r_;
55       Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
58       Цикл — for (int i = 0 ; i < 2 ; i++)
59         Объявляет — int32_t acc = 0;
60         Вызывает SIMDE_VECTORIZE_REDUCTION(+:acc)
61         Цикл — for (int j = 0 ; j < 4 ; j++)
62           Объявляет — const int idx = j + (i << 2);
63           Обновляет acc операцией += с HEDLEY_STATIC_CAST(int32_t, a_.values[idx]) * HEDLEY_STATIC_CAST(int32_t, b_.values[idx])
65         Записывает в r_.values[i] значение acc
67       Возвращает simde_vadd_s32(r, simde_int32x2_from_private(r_))
```

<a id="sym-2099582"></a>

## simde_vdot_u32

Source/ThirdParty/simde/include/simde/arm/neon/dot.h, строка 77 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vdot_u32(simde_uint32x2_t r,simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 77–99

```
78 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(__ARM_FEATURE_DOTPROD)
79   Возвращает vdot_u32(r, a, b)
80   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
81     Возвращает simde_vadd_u32(r, simde_vmovn_u64(simde_vpaddlq_u32(simde_vpaddlq_u16(simde_vmull_u8(a, b)))))
82     Ветка препроцессора — #else
83       Объявляет — simde_uint32x2_private r_;
84       Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
88       Цикл — for (int i = 0 ; i < 2 ; i++)
89         Объявляет — uint32_t acc = 0;
90         Вызывает SIMDE_VECTORIZE_REDUCTION(+:acc)
91         Цикл — for (int j = 0 ; j < 4 ; j++)
92           Объявляет — const int idx = j + (i << 2);
93           Обновляет acc операцией += с HEDLEY_STATIC_CAST(uint32_t, a_.values[idx]) * HEDLEY_STATIC_CAST(uint32_t, b_.values[idx])
95         Записывает в r_.values[i] значение acc
97       Возвращает simde_vadd_u32(r, simde_uint32x2_from_private(r_))
```

<a id="sym-2099583"></a>

## simde_vdotq_s32

Source/ThirdParty/simde/include/simde/arm/neon/dot.h, строка 107 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vdotq_s32(simde_int32x4_t r,simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 107–130

```
108 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(__ARM_FEATURE_DOTPROD)
109   Возвращает vdotq_s32(r, a, b)
110   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
111     Возвращает simde_vaddq_s32(r, simde_vcombine_s32(simde_vmovn_s64(simde_vpaddlq_s32(simde_vpaddlq_s16(simde_vmull_s8(simde_vget_low_s8(a), simde_vget_low_s8(b))))), simde_vmovn_s64(simde_vpaddlq_s32(simde_vpaddlq_s16(simde_vmull_s8(simde_vget_high_s8(a), simde_vget_high_s8(b)))))))
114     Ветка препроцессора — #else
115       Объявляет — simde_int32x4_private r_;
116       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
119       Цикл — for (int i = 0 ; i < 4 ; i++)
120         Объявляет — int32_t acc = 0;
121         Вызывает SIMDE_VECTORIZE_REDUCTION(+:acc)
122         Цикл — for (int j = 0 ; j < 4 ; j++)
123           Объявляет — const int idx = j + (i << 2);
124           Обновляет acc операцией += с HEDLEY_STATIC_CAST(int32_t, a_.values[idx]) * HEDLEY_STATIC_CAST(int32_t, b_.values[idx])
126         Записывает в r_.values[i] значение acc
128       Возвращает simde_vaddq_s32(r, simde_int32x4_from_private(r_))
```

<a id="sym-2099584"></a>

## simde_vdotq_u32

Source/ThirdParty/simde/include/simde/arm/neon/dot.h, строка 138 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vdotq_u32(simde_uint32x4_t r,simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 138–161

```
139 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && defined(__ARM_FEATURE_DOTPROD)
140   Возвращает vdotq_u32(r, a, b)
141   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
142     Возвращает simde_vaddq_u32(r, simde_vcombine_u32(simde_vmovn_u64(simde_vpaddlq_u32(simde_vpaddlq_u16(simde_vmull_u8(simde_vget_low_u8(a), simde_vget_low_u8(b))))), simde_vmovn_u64(simde_vpaddlq_u32(simde_vpaddlq_u16(simde_vmull_u8(simde_vget_high_u8(a), simde_vget_high_u8(b)))))))
145     Ветка препроцессора — #else
146       Объявляет — simde_uint32x4_private r_;
147       Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
150       Цикл — for (int i = 0 ; i < 4 ; i++)
151         Объявляет — uint32_t acc = 0;
152         Вызывает SIMDE_VECTORIZE_REDUCTION(+:acc)
153         Цикл — for (int j = 0 ; j < 4 ; j++)
154           Объявляет — const int idx = j + (i << 2);
155           Обновляет acc операцией += с HEDLEY_STATIC_CAST(uint32_t, a_.values[idx]) * HEDLEY_STATIC_CAST(uint32_t, b_.values[idx])
157         Записывает в r_.values[i] значение acc
159       Возвращает simde_vaddq_u32(r, simde_uint32x4_from_private(r_))
```

<a id="sym-2099585"></a>

## simde_vdot_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/dot_lane.h, строка 45 · function

```
simde_vdot_lane_s32(simde_int32x2_t r,simde_int8x8_t a,simde_int8x8_t b,const int lane)
```

Границы Ctags с фрагментами · строки 45–88

```
47 Объявляет — simde_int32x2_t result;
48 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(__ARM_FEATURE_DOTPROD)
49   Вызывает SIMDE_CONSTIFY_2_(vdot_lane_s32, result, (HEDLEY_UNREACHABLE(), result), lane, r, a, b)
50   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
51     Объявляет — simde_int32x2_t b_lane, b_32 = vreinterpret_s32_s8(b);
55     Вызывает SIMDE_CONSTIFY_2_(vdup_lane_s32, b_lane, (HEDLEY_UNREACHABLE(), b_lane), lane, b_32)
56     Записывает в result значение vadd_s32( r, vmovn_s64( vpaddlq_s32( vpaddlq_s16( vmull_s8(a, vreinterpret_s8_s32(b_lane)) ) ) ) )
67     Ветка препроцессора — #else
68       Объявляет — simde_int32x2_private r_ = simde_int32x2_to_private(r);
69       Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
73       Цикл — for (int i = 0 ; i < 2 ; i++)
74         Объявляет — int32_t acc = 0;
75         Вызывает SIMDE_VECTORIZE_REDUCTION(+:acc)
76         Цикл — for (int j = 0 ; j < 4 ; j++)
77           Объявляет — const int idx_b = j + (lane << 2);
78           Объявляет — const int idx_a = j + (i << 2);
79           Обновляет acc операцией += с HEDLEY_STATIC_CAST(int32_t, a_.values[idx_a]) * HEDLEY_STATIC_CAST(int32_t, b_.values[idx_b])
81         Обновляет r_.values[i] операцией += с acc
84       Записывает в result значение simde_int32x2_from_private(r_)
87 Возвращает result
```

<a id="sym-2099586"></a>

## simde_vdot_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/dot_lane.h, строка 96 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vdot_lane_u32(simde_uint32x2_t r,simde_uint8x8_t a,simde_uint8x8_t b,const int lane)
```

Границы Ctags с фрагментами · строки 96–139

```
98 Объявляет — simde_uint32x2_t result;
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(__ARM_FEATURE_DOTPROD)
100   Вызывает SIMDE_CONSTIFY_2_(vdot_lane_u32, result, (HEDLEY_UNREACHABLE(), result), lane, r, a, b)
101   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
102     Объявляет — simde_uint32x2_t b_lane, b_32 = vreinterpret_u32_u8(b);
106     Вызывает SIMDE_CONSTIFY_2_(vdup_lane_u32, b_lane, (HEDLEY_UNREACHABLE(), b_lane), lane, b_32)
107     Записывает в result значение vadd_u32( r, vmovn_u64( vpaddlq_u32( vpaddlq_u16( vmull_u8(a, vreinterpret_u8_u32(b_lane)) ) ) ) )
118     Ветка препроцессора — #else
119       Объявляет — simde_uint32x2_private r_ = simde_uint32x2_to_private(r);
120       Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
124       Цикл — for (int i = 0 ; i < 2 ; i++)
125         Объявляет — uint32_t acc = 0;
126         Вызывает SIMDE_VECTORIZE_REDUCTION(+:acc)
127         Цикл — for (int j = 0 ; j < 4 ; j++)
128           Объявляет — const int idx_b = j + (lane << 2);
129           Объявляет — const int idx_a = j + (i << 2);
130           Обновляет acc операцией += с HEDLEY_STATIC_CAST(uint32_t, a_.values[idx_a]) * HEDLEY_STATIC_CAST(uint32_t, b_.values[idx_b])
132         Обновляет r_.values[i] операцией += с acc
135       Записывает в result значение simde_uint32x2_from_private(r_)
138 Возвращает result
```

<a id="sym-2099587"></a>

## simde_vdot_laneq_s32

Source/ThirdParty/simde/include/simde/arm/neon/dot_lane.h, строка 147 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vdot_laneq_s32(simde_int32x2_t r,simde_int8x8_t a,simde_int8x16_t b,const int lane)
```

Границы Ctags с фрагментами · строки 147–188

```
149 Объявляет — simde_int32x2_t result;
150 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(__ARM_FEATURE_DOTPROD)
151   Вызывает SIMDE_CONSTIFY_4_(vdot_laneq_s32, result, (HEDLEY_UNREACHABLE(), result), lane, r, a, b)
152   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
153     Объявляет — simde_int32x2_t b_lane;
154     Объявляет — simde_int32x4_t b_32 = vreinterpretq_s32_s8(b);
156     Вызывает SIMDE_CONSTIFY_4_(simde_vdup_laneq_s32, b_lane, (HEDLEY_UNREACHABLE(), b_lane), lane, b_32)
157     Записывает в result значение vadd_s32( r, vmovn_s64( vpaddlq_s32( vpaddlq_s16( vmull_s8(a, vreinterpret_s8_s32(b_lane)) ) ) ) )
168     Ветка препроцессора — #else
169       Объявляет — simde_int32x2_private r_ = simde_int32x2_to_private(r);
170       Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
171       Объявляет — simde_int8x16_private b_ = simde_int8x16_to_private(b);
173       Цикл — for (int i = 0 ; i < 2 ; i++)
174         Объявляет — int32_t acc = 0;
175         Вызывает SIMDE_VECTORIZE_REDUCTION(+:acc)
176         Цикл — for (int j = 0 ; j < 4 ; j++)
177           Объявляет — const int idx_b = j + (lane << 2);
178           Объявляет — const int idx_a = j + (i << 2);
179           Обновляет acc операцией += с HEDLEY_STATIC_CAST(int32_t, a_.values[idx_a]) * HEDLEY_STATIC_CAST(int32_t, b_.values[idx_b])
181         Обновляет r_.values[i] операцией += с acc
184       Записывает в result значение simde_int32x2_from_private(r_)
187 Возвращает result
```

<a id="sym-2099588"></a>

## simde_vdot_laneq_u32

Source/ThirdParty/simde/include/simde/arm/neon/dot_lane.h, строка 196 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vdot_laneq_u32(simde_uint32x2_t r,simde_uint8x8_t a,simde_uint8x16_t b,const int lane)
```

Границы Ctags с фрагментами · строки 196–236

```
198 Объявляет — simde_uint32x2_t result;
199 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(__ARM_FEATURE_DOTPROD)
200   Вызывает SIMDE_CONSTIFY_4_(vdot_laneq_u32, result, (HEDLEY_UNREACHABLE(), result), lane, r, a, b)
201   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
202     Объявляет — simde_uint32x2_t b_lane;
203     Объявляет — simde_uint32x4_t b_32 = vreinterpretq_u32_u8(b);
205     Вызывает SIMDE_CONSTIFY_4_(simde_vdup_laneq_u32, b_lane, (HEDLEY_UNREACHABLE(), b_lane), lane, b_32)
206     Записывает в result значение vadd_u32( r, vmovn_u64( vpaddlq_u32( vpaddlq_u16( vmull_u8(a, vreinterpret_u8_u32(b_lane)) ) ) ) )
217     Ветка препроцессора — #else
218       Объявляет — simde_uint32x2_private r_ = simde_uint32x2_to_private(r);
219       Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a);
220       Объявляет — simde_uint8x16_private b_ = simde_uint8x16_to_private(b);
222       Цикл — for (int i = 0 ; i < 2 ; i++)
223         Объявляет — uint32_t acc = 0;
224         Вызывает SIMDE_VECTORIZE_REDUCTION(+:acc)
225         Цикл — for (int j = 0 ; j < 4 ; j++)
226           Объявляет — const int idx_b = j + (lane << 2);
227           Объявляет — const int idx_a = j + (i << 2);
228           Обновляет acc операцией += с HEDLEY_STATIC_CAST(uint32_t, a_.values[idx_a]) * HEDLEY_STATIC_CAST(uint32_t, b_.values[idx_b])
230         Обновляет r_.values[i] операцией += с acc
233       Записывает в result значение simde_uint32x2_from_private(r_)
235 Возвращает result
```

<a id="sym-2099589"></a>

## simde_vdotq_laneq_u32

Source/ThirdParty/simde/include/simde/arm/neon/dot_lane.h, строка 244 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vdotq_laneq_u32(simde_uint32x4_t r,simde_uint8x16_t a,simde_uint8x16_t b,const int lane)
```

Границы Ctags с фрагментами · строки 244–298

```
246 Объявляет — simde_uint32x4_t result;
247 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(__ARM_FEATURE_DOTPROD)
248   Вызывает SIMDE_CONSTIFY_4_(vdotq_laneq_u32, result, (HEDLEY_UNREACHABLE(), result), lane, r, a, b)
249   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
250     Объявляет — simde_uint32x4_t b_lane, b_32 = vreinterpretq_u32_u8(b);
253     Вызывает SIMDE_CONSTIFY_4_(simde_vdupq_laneq_u32, b_lane, (HEDLEY_UNREACHABLE(), b_lane), lane, b_32)
255     Записывает в result значение vcombine_u32( vadd_u32( vget_low_u32(r), vmovn_u64( vpaddlq_u32( vpaddlq_u16( vmull_u8(vget_low_u8(a), vget_low_u8(vreinterpretq_u8_u32(b_lane))) ) ) ) ), vadd_u32( vget_high_u32(r), vmovn_u64( vpaddlq_u32( vpaddlq_u16( vmull_u8(vget_high_u8(a), vget_high_u8(vreinterpretq_u8_u32(b_lane))) ) ) ) ) )
278     Ветка препроцессора — #else
279       Объявляет — simde_uint32x4_private r_ = simde_uint32x4_to_private(r);
280       Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
284       Цикл — for(int i = 0 ; i < 4 ; i++)
285         Объявляет — uint32_t acc = 0;
286         Вызывает SIMDE_VECTORIZE_REDUCTION(+:acc)
287         Цикл — for(int j = 0 ; j < 4 ; j++)
288           Объявляет — const int idx_b = j + (lane << 2);
289           Объявляет — const int idx_a = j + (i << 2);
290           Обновляет acc операцией += с HEDLEY_STATIC_CAST(uint32_t, a_.values[idx_a]) * HEDLEY_STATIC_CAST(uint32_t, b_.values[idx_b])
292         Обновляет r_.values[i] операцией += с acc
295       Записывает в result значение simde_uint32x4_from_private(r_)
297 Возвращает result
```

<a id="sym-2099590"></a>

## simde_vdotq_laneq_s32

Source/ThirdParty/simde/include/simde/arm/neon/dot_lane.h, строка 306 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vdotq_laneq_s32(simde_int32x4_t r,simde_int8x16_t a,simde_int8x16_t b,const int lane)
```

Границы Ctags с фрагментами · строки 306–360

```
308 Объявляет — simde_int32x4_t result;
309 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(__ARM_FEATURE_DOTPROD)
310   Вызывает SIMDE_CONSTIFY_4_(vdotq_laneq_s32, result, (HEDLEY_UNREACHABLE(), result), lane, r, a, b)
311   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
312     Объявляет — simde_int32x4_t b_lane, b_32 = vreinterpretq_s32_s8(b);
315     Вызывает SIMDE_CONSTIFY_4_(simde_vdupq_laneq_s32, b_lane, (HEDLEY_UNREACHABLE(), b_lane), lane, b_32)
317     Записывает в result значение vcombine_s32( vadd_s32( vget_low_s32(r), vmovn_s64( vpaddlq_s32( vpaddlq_s16( vmull_s8(vget_low_s8(a), vget_low_s8(vreinterpretq_s8_s32(b_lane))) ) ) ) ), vadd_s32( vget_high_s32(r), vmovn_s64( vpaddlq_s32( vpaddlq_s16( vmull_s8(vget_high_s8(a), vget_high_s8(vreinterpretq_s8_s32(b_lane))) ) ) ) ) )
340     Ветка препроцессора — #else
341       Объявляет — simde_int32x4_private r_ = simde_int32x4_to_private(r);
342       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
346       Цикл — for(int i = 0 ; i < 4 ; i++)
347         Объявляет — int32_t acc = 0;
348         Вызывает SIMDE_VECTORIZE_REDUCTION(+:acc)
349         Цикл — for(int j = 0 ; j < 4 ; j++)
350           Объявляет — const int idx_b = j + (lane << 2);
351           Объявляет — const int idx_a = j + (i << 2);
352           Обновляет acc операцией += с HEDLEY_STATIC_CAST(int32_t, a_.values[idx_a]) * HEDLEY_STATIC_CAST(int32_t, b_.values[idx_b])
354         Обновляет r_.values[i] операцией += с acc
357       Записывает в result значение simde_int32x4_from_private(r_)
359 Возвращает result
```

<a id="sym-2099591"></a>

## simde_vdotq_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/dot_lane.h, строка 368 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vdotq_lane_u32(simde_uint32x4_t r,simde_uint8x16_t a,simde_uint8x8_t b,const int lane)
```

Границы Ctags с фрагментами · строки 368–421

```
370 Объявляет — simde_uint32x4_t result;
371 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(__ARM_FEATURE_DOTPROD)
372   Вызывает SIMDE_CONSTIFY_2_(vdotq_lane_u32, result, (HEDLEY_UNREACHABLE(), result), lane, r, a, b)
373   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
374     Объявляет — simde_uint32x2_t b_lane, b_32 = vreinterpret_u32_u8(b);
377     Вызывает SIMDE_CONSTIFY_2_(simde_vdup_lane_u32, b_lane, (HEDLEY_UNREACHABLE(), b_lane), lane, b_32)
379     Записывает в result значение vcombine_u32( vadd_u32( vget_low_u32(r), vmovn_u64( vpaddlq_u32( vpaddlq_u16( vmull_u8(vget_low_u8(a), vreinterpret_u8_u32(b_lane)) ) ) ) ), vadd_u32( vget_high_u32(r), vmovn_u64( vpaddlq_u32( vpaddlq_u16( vmull_u8(vget_high_u8(a), vreinterpret_u8_u32(b_lane)) ) ) ) ) )
402     Ветка препроцессора — #else
403       Объявляет — simde_uint32x4_private r_ = simde_uint32x4_to_private(r);
404       Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
405       Объявляет — simde_uint8x8_private b_ = simde_uint8x8_to_private(b);
407       Цикл — for(int i = 0 ; i < 4 ; i++)
408         Объявляет — uint32_t acc = 0;
409         Вызывает SIMDE_VECTORIZE_REDUCTION(+:acc)
410         Цикл — for(int j = 0 ; j < 4 ; j++)
411           Объявляет — const int idx_b = j + (lane << 2);
412           Объявляет — const int idx_a = j + (i << 2);
413           Обновляет acc операцией += с HEDLEY_STATIC_CAST(uint32_t, a_.values[idx_a]) * HEDLEY_STATIC_CAST(uint32_t, b_.values[idx_b])
415         Обновляет r_.values[i] операцией += с acc
418       Записывает в result значение simde_uint32x4_from_private(r_)
420 Возвращает result
```

<a id="sym-2099592"></a>

## simde_vdotq_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/dot_lane.h, строка 429 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vdotq_lane_s32(simde_int32x4_t r,simde_int8x16_t a,simde_int8x8_t b,const int lane)
```

Границы Ctags с фрагментами · строки 429–482

```
431 Объявляет — simde_int32x4_t result;
432 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && defined(__ARM_FEATURE_DOTPROD)
433   Вызывает SIMDE_CONSTIFY_2_(vdotq_lane_s32, result, (HEDLEY_UNREACHABLE(), result), lane, r, a, b)
434   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
435     Объявляет — simde_int32x2_t b_lane, b_32 = vreinterpret_s32_s8(b);
438     Вызывает SIMDE_CONSTIFY_2_(simde_vdup_lane_s32, b_lane, (HEDLEY_UNREACHABLE(), b_lane), lane, b_32)
440     Записывает в result значение vcombine_s32( vadd_s32( vget_low_s32(r), vmovn_s64( vpaddlq_s32( vpaddlq_s16( vmull_s8(vget_low_s8(a), vreinterpret_s8_s32(b_lane)) ) ) ) ), vadd_s32( vget_high_s32(r), vmovn_s64( vpaddlq_s32( vpaddlq_s16( vmull_s8(vget_high_s8(a), vreinterpret_s8_s32(b_lane)) ) ) ) ) )
463     Ветка препроцессора — #else
464       Объявляет — simde_int32x4_private r_ = simde_int32x4_to_private(r);
465       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
466       Объявляет — simde_int8x8_private b_ = simde_int8x8_to_private(b);
468       Цикл — for(int i = 0 ; i < 4 ; i++)
469         Объявляет — int32_t acc = 0;
470         Вызывает SIMDE_VECTORIZE_REDUCTION(+:acc)
471         Цикл — for(int j = 0 ; j < 4 ; j++)
472           Объявляет — const int idx_b = j + (lane << 2);
473           Объявляет — const int idx_a = j + (i << 2);
474           Обновляет acc операцией += с HEDLEY_STATIC_CAST(int32_t, a_.values[idx_a]) * HEDLEY_STATIC_CAST(int32_t, b_.values[idx_b])
476         Обновляет r_.values[i] операцией += с acc
479       Записывает в result значение simde_int32x4_from_private(r_)
481 Возвращает result
```

<a id="sym-2099593"></a>

## simde_vdups_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 39 · function

```
simde_vdups_lane_s32(simde_int32x2_t vec,const int lane)
```

Границы Ctags · строки 39–42

```
41 Возвращает simde_int32x2_to_private(vec).values[lane]
```

<a id="sym-2099594"></a>

## simde_vdups_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vdups_lane_u32(simde_uint32x2_t vec,const int lane)
```

Границы Ctags · строки 53–56

```
55 Возвращает simde_uint32x2_to_private(vec).values[lane]
```

<a id="sym-2099595"></a>

## simde_vdups_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32_t simde_vdups_lane_f32(simde_float32x2_t vec,const int lane)
```

Границы Ctags · строки 67–70

```
69 Возвращает simde_float32x2_to_private(vec).values[lane]
```

<a id="sym-2099596"></a>

## simde_vdups_laneq_s32

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 81 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vdups_laneq_s32(simde_int32x4_t vec,const int lane)
```

Границы Ctags · строки 81–84

```
83 Возвращает simde_int32x4_to_private(vec).values[lane]
```

<a id="sym-2099597"></a>

## simde_vdups_laneq_u32

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 95 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vdups_laneq_u32(simde_uint32x4_t vec,const int lane)
```

Границы Ctags · строки 95–98

```
97 Возвращает simde_uint32x4_to_private(vec).values[lane]
```

<a id="sym-2099598"></a>

## simde_vdups_laneq_f32

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 109 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32_t simde_vdups_laneq_f32(simde_float32x4_t vec,const int lane)
```

Границы Ctags · строки 109–112

```
111 Возвращает simde_float32x4_to_private(vec).values[lane]
```

<a id="sym-2099599"></a>

## simde_vdupd_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 123 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vdupd_lane_s64(simde_int64x1_t vec,const int lane)
```

Границы Ctags · строки 123–126

```
125 Возвращает simde_int64x1_to_private(vec).values[lane]
```

<a id="sym-2099600"></a>

## simde_vdupd_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 137 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vdupd_lane_u64(simde_uint64x1_t vec,const int lane)
```

Границы Ctags · строки 137–140

```
139 Возвращает simde_uint64x1_to_private(vec).values[lane]
```

<a id="sym-2099601"></a>

## simde_vdupd_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 151 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64_t simde_vdupd_lane_f64(simde_float64x1_t vec,const int lane)
```

Границы Ctags · строки 151–154

```
153 Возвращает simde_float64x1_to_private(vec).values[lane]
```

<a id="sym-2099602"></a>

## simde_vdupd_laneq_s64

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 165 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vdupd_laneq_s64(simde_int64x2_t vec,const int lane)
```

Границы Ctags · строки 165–168

```
167 Возвращает simde_int64x2_to_private(vec).values[lane]
```

<a id="sym-2099603"></a>

## simde_vdupd_laneq_u64

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 179 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vdupd_laneq_u64(simde_uint64x2_t vec,const int lane)
```

Границы Ctags · строки 179–182

```
181 Возвращает simde_uint64x2_to_private(vec).values[lane]
```

<a id="sym-2099604"></a>

## simde_vdupd_laneq_f64

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 193 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64_t simde_vdupd_laneq_f64(simde_float64x2_t vec,const int lane)
```

Границы Ctags · строки 193–196

```
195 Возвращает simde_float64x2_to_private(vec).values[lane]
```

<a id="sym-2099605"></a>

## simde_vdup_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 242 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vdup_lane_s8(simde_int8x8_t vec,const int lane)
```

Границы Ctags · строки 242–245

```
244 Возвращает simde_vdup_n_s8(simde_int8x8_to_private(vec).values[lane])
```

<a id="sym-2099606"></a>

## simde_vdup_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 269 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vdup_lane_s16(simde_int16x4_t vec,const int lane)
```

Границы Ctags · строки 269–272

```
271 Возвращает simde_vdup_n_s16(simde_int16x4_to_private(vec).values[lane])
```

<a id="sym-2099607"></a>

## simde_vdup_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 331 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vdup_lane_u8(simde_uint8x8_t vec,const int lane)
```

Границы Ctags · строки 331–334

```
333 Возвращает simde_vdup_n_u8(simde_uint8x8_to_private(vec).values[lane])
```

<a id="sym-2099608"></a>

## simde_vdup_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 358 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vdup_lane_u16(simde_uint16x4_t vec,const int lane)
```

Границы Ctags · строки 358–361

```
360 Возвращает simde_vdup_n_u16(simde_uint16x4_to_private(vec).values[lane])
```

<a id="sym-2099609"></a>

## simde_vdup_laneq_s8

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 465 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vdup_laneq_s8(simde_int8x16_t vec,const int lane)
```

Границы Ctags · строки 465–468

```
467 Возвращает simde_vdup_n_s8(simde_int8x16_to_private(vec).values[lane])
```

<a id="sym-2099610"></a>

## simde_vdup_laneq_s16

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 491 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vdup_laneq_s16(simde_int16x8_t vec,const int lane)
```

Границы Ctags · строки 491–494

```
493 Возвращает simde_vdup_n_s16(simde_int16x8_to_private(vec).values[lane])
```

<a id="sym-2099611"></a>

## simde_vdup_laneq_u8

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 563 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vdup_laneq_u8(simde_uint8x16_t vec,const int lane)
```

Границы Ctags · строки 563–566

```
565 Возвращает simde_vdup_n_u8(simde_uint8x16_to_private(vec).values[lane])
```

<a id="sym-2099612"></a>

## simde_vdup_laneq_u16

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 589 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vdup_laneq_u16(simde_uint16x8_t vec,const int lane)
```

Границы Ctags · строки 589–592

```
591 Возвращает simde_vdup_n_u16(simde_uint16x8_to_private(vec).values[lane])
```

<a id="sym-2099613"></a>

## simde_vdupq_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 661 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vdupq_lane_f32(simde_float32x2_t vec,const int lane)
```

Границы Ctags · строки 661–664

```
663 Возвращает simde_vdupq_n_f32(simde_float32x2_to_private(vec).values[lane])
```

<a id="sym-2099614"></a>

## simde_vdupq_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 687 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vdupq_lane_f64(simde_float64x1_t vec,const int lane)
```

Границы Ctags · строки 687–690

```
689 Возвращает simde_vdupq_n_f64(simde_float64x1_to_private(vec).values[lane])
```

<a id="sym-2099615"></a>

## simde_vdupq_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 713 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vdupq_lane_s8(simde_int8x8_t vec,const int lane)
```

Границы Ctags · строки 713–716

```
715 Возвращает simde_vdupq_n_s8(simde_int8x8_to_private(vec).values[lane])
```

<a id="sym-2099616"></a>

## simde_vdupq_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 742 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vdupq_lane_s16(simde_int16x4_t vec,const int lane)
```

Границы Ctags · строки 742–745

```
744 Возвращает simde_vdupq_n_s16(simde_int16x4_to_private(vec).values[lane])
```

<a id="sym-2099617"></a>

## simde_vdupq_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 769 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vdupq_lane_s32(simde_int32x2_t vec,const int lane)
```

Границы Ctags · строки 769–772

```
771 Возвращает simde_vdupq_n_s32(simde_int32x2_to_private(vec).values[lane])
```

<a id="sym-2099618"></a>

## simde_vdupq_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 795 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vdupq_lane_s64(simde_int64x1_t vec,const int lane)
```

Границы Ctags · строки 795–798

```
797 Возвращает simde_vdupq_n_s64(simde_int64x1_to_private(vec).values[lane])
```

<a id="sym-2099619"></a>

## simde_vdupq_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 821 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vdupq_lane_u8(simde_uint8x8_t vec,const int lane)
```

Границы Ctags · строки 821–824

```
823 Возвращает simde_vdupq_n_u8(simde_uint8x8_to_private(vec).values[lane])
```

<a id="sym-2099620"></a>

## simde_vdupq_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 850 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vdupq_lane_u16(simde_uint16x4_t vec,const int lane)
```

Границы Ctags · строки 850–853

```
852 Возвращает simde_vdupq_n_u16(simde_uint16x4_to_private(vec).values[lane])
```

<a id="sym-2099621"></a>

## simde_vdupq_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 877 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vdupq_lane_u32(simde_uint32x2_t vec,const int lane)
```

Границы Ctags · строки 877–880

```
879 Возвращает simde_vdupq_n_u32(simde_uint32x2_to_private(vec).values[lane])
```

<a id="sym-2099622"></a>

## simde_vdupq_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 903 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vdupq_lane_u64(simde_uint64x1_t vec,const int lane)
```

Границы Ctags · строки 903–906

```
905 Возвращает simde_vdupq_n_u64(simde_uint64x1_to_private(vec).values[lane])
```

<a id="sym-2099623"></a>

## simde_vdupq_laneq_f32

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 929 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vdupq_laneq_f32(simde_float32x4_t vec,const int lane)
```

Границы Ctags · строки 929–932

```
931 Возвращает simde_vdupq_n_f32(simde_float32x4_to_private(vec).values[lane])
```

<a id="sym-2099624"></a>

## simde_vdupq_laneq_f64

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 956 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vdupq_laneq_f64(simde_float64x2_t vec,const int lane)
```

Границы Ctags · строки 956–959

```
958 Возвращает simde_vdupq_n_f64(simde_float64x2_to_private(vec).values[lane])
```

<a id="sym-2099625"></a>

## simde_vdupq_laneq_s8

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 983 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vdupq_laneq_s8(simde_int8x16_t vec,const int lane)
```

Границы Ctags · строки 983–986

```
985 Возвращает simde_vdupq_n_s8(simde_int8x16_to_private(vec).values[lane])
```

<a id="sym-2099626"></a>

## simde_vdupq_laneq_s16

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 1010 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vdupq_laneq_s16(simde_int16x8_t vec,const int lane)
```

Границы Ctags · строки 1010–1013

```
1012 Возвращает simde_vdupq_n_s16(simde_int16x8_to_private(vec).values[lane])
```

<a id="sym-2099627"></a>

## simde_vdupq_laneq_s32

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 1037 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vdupq_laneq_s32(simde_int32x4_t vec,const int lane)
```

Границы Ctags · строки 1037–1040

```
1039 Возвращает simde_vdupq_n_s32(simde_int32x4_to_private(vec).values[lane])
```

<a id="sym-2099628"></a>

## simde_vdupq_laneq_s64

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 1064 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vdupq_laneq_s64(simde_int64x2_t vec,const int lane)
```

Границы Ctags · строки 1064–1067

```
1066 Возвращает simde_vdupq_n_s64(simde_int64x2_to_private(vec).values[lane])
```

<a id="sym-2099629"></a>

## simde_vdupq_laneq_u8

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 1091 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vdupq_laneq_u8(simde_uint8x16_t vec,const int lane)
```

Границы Ctags · строки 1091–1094

```
1093 Возвращает simde_vdupq_n_u8(simde_uint8x16_to_private(vec).values[lane])
```

<a id="sym-2099630"></a>

## simde_vdupq_laneq_u16

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 1118 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vdupq_laneq_u16(simde_uint16x8_t vec,const int lane)
```

Границы Ctags · строки 1118–1121

```
1120 Возвращает simde_vdupq_n_u16(simde_uint16x8_to_private(vec).values[lane])
```

<a id="sym-2099631"></a>

## simde_vdupq_laneq_u32

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 1145 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vdupq_laneq_u32(simde_uint32x4_t vec,const int lane)
```

Границы Ctags · строки 1145–1148

```
1147 Возвращает simde_vdupq_n_u32(simde_uint32x4_to_private(vec).values[lane])
```

<a id="sym-2099632"></a>

## simde_vdupq_laneq_u64

Source/ThirdParty/simde/include/simde/arm/neon/dup_lane.h, строка 1172 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vdupq_laneq_u64(simde_uint64x2_t vec,const int lane)
```

Границы Ctags · строки 1172–1175

```
1174 Возвращает simde_vdupq_n_u64(simde_uint64x2_to_private(vec).values[lane])
```

<a id="sym-2099633"></a>

## simde_vdup_n_f16

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 39 · function

```
simde_vdup_n_f16(simde_float16 value)
```

AST с фрагментами · строки 39–52

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
41   Возвращает vdup_n_f16(value)
42   Ветка препроцессора — #else
43     Объявляет — simde_float16x4_private r_;
45     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
46     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
46     Фрагмент с неоднозначным синтаксисом — i++)
47     Записывает в r_.values[i] значение value
50     Возвращает simde_float16x4_from_private(r_)
```

<a id="sym-2099634"></a>

## simde_vdup_n_f32

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 63 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vdup_n_f32(float value)
```

AST с фрагментами · строки 63–76

```
64 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
65   Возвращает vdup_n_f32(value)
66   Ветка препроцессора — #else
67     Объявляет — simde_float32x2_private r_;
69     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
70     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
70     Фрагмент с неоднозначным синтаксисом — i++)
71     Записывает в r_.values[i] значение value
74     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2099635"></a>

## simde_vdup_n_f64

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 87 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vdup_n_f64(double value)
```

AST с фрагментами · строки 87–100

```
88 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
89   Возвращает vdup_n_f64(value)
90   Ветка препроцессора — #else
91     Объявляет — simde_float64x1_private r_;
93     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
94     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
94     Фрагмент с неоднозначным синтаксисом — i++)
95     Записывает в r_.values[i] значение value
98     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2099636"></a>

## simde_vdup_n_s8

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vdup_n_s8(int8_t value)
```

AST с фрагментами · строки 111–128

```
112 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
113   Возвращает vdup_n_s8(value)
114   Ветка препроцессора — #else
115     Объявляет — simde_int8x8_private r_;
117     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
118       Записывает в r_.m64 значение _mm_set1_pi8(value)
119       Ветка препроцессора — #else
120         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
121         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
121         Фрагмент с неоднозначным синтаксисом — i++)
122         Записывает в r_.values[i] значение value
126     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2099637"></a>

## simde_vdup_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 139 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vdup_n_s16(int16_t value)
```

AST с фрагментами · строки 139–156

```
140 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
141   Возвращает vdup_n_s16(value)
142   Ветка препроцессора — #else
143     Объявляет — simde_int16x4_private r_;
145     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
146       Записывает в r_.m64 значение _mm_set1_pi16(value)
147       Ветка препроцессора — #else
148         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
149         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
149         Фрагмент с неоднозначным синтаксисом — i++)
150         Записывает в r_.values[i] значение value
154     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2099638"></a>

## simde_vdup_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 167 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vdup_n_s32(int32_t value)
```

AST с фрагментами · строки 167–184

```
168 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
169   Возвращает vdup_n_s32(value)
170   Ветка препроцессора — #else
171     Объявляет — simde_int32x2_private r_;
173     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
174       Записывает в r_.m64 значение _mm_set1_pi32(value)
175       Ветка препроцессора — #else
176         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
177         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
177         Фрагмент с неоднозначным синтаксисом — i++)
178         Записывает в r_.values[i] значение value
182     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2099639"></a>

## simde_vdup_n_s64

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 195 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vdup_n_s64(int64_t value)
```

AST с фрагментами · строки 195–208

```
196 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
197   Возвращает vdup_n_s64(value)
198   Ветка препроцессора — #else
199     Объявляет — simde_int64x1_private r_;
201     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
202     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
202     Фрагмент с неоднозначным синтаксисом — i++)
203     Записывает в r_.values[i] значение value
206     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2099640"></a>

## simde_vdup_n_u8

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 219 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vdup_n_u8(uint8_t value)
```

AST с фрагментами · строки 219–236

```
220 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
221   Возвращает vdup_n_u8(value)
222   Ветка препроцессора — #else
223     Объявляет — simde_uint8x8_private r_;
225     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
226       Записывает в r_.m64 значение _mm_set1_pi8(HEDLEY_STATIC_CAST(int8_t, value))
227       Ветка препроцессора — #else
228         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
229         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
229         Фрагмент с неоднозначным синтаксисом — i++)
230         Записывает в r_.values[i] значение value
234     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099641"></a>

## simde_vdup_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 247 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vdup_n_u16(uint16_t value)
```

AST с фрагментами · строки 247–264

```
248 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
249   Возвращает vdup_n_u16(value)
250   Ветка препроцессора — #else
251     Объявляет — simde_uint16x4_private r_;
253     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
254       Записывает в r_.m64 значение _mm_set1_pi16(HEDLEY_STATIC_CAST(int16_t, value))
255       Ветка препроцессора — #else
256         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
257         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
257         Фрагмент с неоднозначным синтаксисом — i++)
258         Записывает в r_.values[i] значение value
262     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099642"></a>

## simde_vdup_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 275 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vdup_n_u32(uint32_t value)
```

AST с фрагментами · строки 275–292

```
276 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
277   Возвращает vdup_n_u32(value)
278   Ветка препроцессора — #else
279     Объявляет — simde_uint32x2_private r_;
281     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
282       Записывает в r_.m64 значение _mm_set1_pi32(HEDLEY_STATIC_CAST(int32_t, value))
283       Ветка препроцессора — #else
284         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
285         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
285         Фрагмент с неоднозначным синтаксисом — i++)
286         Записывает в r_.values[i] значение value
290     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099643"></a>

## simde_vdup_n_u64

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 303 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vdup_n_u64(uint64_t value)
```

AST с фрагментами · строки 303–316

```
304 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
305   Возвращает vdup_n_u64(value)
306   Ветка препроцессора — #else
307     Объявляет — simde_uint64x1_private r_;
309     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
310     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
310     Фрагмент с неоднозначным синтаксисом — i++)
311     Записывает в r_.values[i] значение value
314     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099644"></a>

## simde_vdupq_n_f16

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 327 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float16x8_t simde_vdupq_n_f16(simde_float16 value)
```

AST с фрагментами · строки 327–340

```
328 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
329   Возвращает vdupq_n_f16(value)
330   Ветка препроцессора — #else
331     Объявляет — simde_float16x8_private r_;
333     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
334     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
334     Фрагмент с неоднозначным синтаксисом — i++)
335     Записывает в r_.values[i] значение value
338     Возвращает simde_float16x8_from_private(r_)
```

<a id="sym-2099645"></a>

## simde_vdupq_n_f32

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 351 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vdupq_n_f32(float value)
```

AST с фрагментами · строки 351–373

```
352 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
353   Возвращает vdupq_n_f32(value)
354   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_14_NATIVE)
355     Операция — (void) value
356     Возвращает vec_splats(value)
357     Ветка препроцессора — #else
358       Объявляет — simde_float32x4_private r_;
360       Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
361         Записывает в r_.m128 значение _mm_set1_ps(value)
362         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
363           Записывает в r_.v128 значение wasm_f32x4_splat(value)
364           Ветка препроцессора — #else
365             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
366             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
366             Фрагмент с неоднозначным синтаксисом — i++)
367             Записывает в r_.values[i] значение value
371       Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2099646"></a>

## simde_vdupq_n_f64

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 384 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vdupq_n_f64(double value)
```

AST с фрагментами · строки 384–406

```
385 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
386   Возвращает vdupq_n_f64(value)
387   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
388     Операция — (void) value
389     Возвращает vec_splats(value)
390     Ветка препроцессора — #else
391       Объявляет — simde_float64x2_private r_;
393       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
394         Записывает в r_.m128d значение _mm_set1_pd(value)
395         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
396           Записывает в r_.v128 значение wasm_f64x2_splat(value)
397           Ветка препроцессора — #else
398             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
399             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
399             Фрагмент с неоднозначным синтаксисом — i++)
400             Записывает в r_.values[i] значение value
404       Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2099647"></a>

## simde_vdupq_n_s8

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 417 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vdupq_n_s8(int8_t value)
```

AST с фрагментами · строки 417–438

```
418 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
419   Возвращает vdupq_n_s8(value)
420   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
421     Возвращает vec_splats(value)
422     Ветка препроцессора — #else
423       Объявляет — simde_int8x16_private r_;
425       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
426         Записывает в r_.m128i значение _mm_set1_epi8(value)
427         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
428           Записывает в r_.v128 значение wasm_i8x16_splat(value)
429           Ветка препроцессора — #else
430             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
431             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
431             Фрагмент с неоднозначным синтаксисом — i++)
432             Записывает в r_.values[i] значение value
436       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2099648"></a>

## simde_vdupq_n_s16

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 449 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vdupq_n_s16(int16_t value)
```

AST с фрагментами · строки 449–470

```
450 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
451   Возвращает vdupq_n_s16(value)
452   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
453     Возвращает vec_splats(value)
454     Ветка препроцессора — #else
455       Объявляет — simde_int16x8_private r_;
457       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
458         Записывает в r_.m128i значение _mm_set1_epi16(value)
459         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
460           Записывает в r_.v128 значение wasm_i16x8_splat(value)
461           Ветка препроцессора — #else
462             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
463             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
463             Фрагмент с неоднозначным синтаксисом — i++)
464             Записывает в r_.values[i] значение value
468       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2099649"></a>

## simde_vdupq_n_s32

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 481 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vdupq_n_s32(int32_t value)
```

AST с фрагментами · строки 481–502

```
482 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
483   Возвращает vdupq_n_s32(value)
484   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
485     Возвращает vec_splats(value)
486     Ветка препроцессора — #else
487       Объявляет — simde_int32x4_private r_;
489       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
490         Записывает в r_.m128i значение _mm_set1_epi32(value)
491         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
492           Записывает в r_.v128 значение wasm_i32x4_splat(value)
493           Ветка препроцессора — #else
494             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
495             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
495             Фрагмент с неоднозначным синтаксисом — i++)
496             Записывает в r_.values[i] значение value
500       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099650"></a>

## simde_vdupq_n_s64

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 513 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vdupq_n_s64(int64_t value)
```

AST с фрагментами · строки 513–534

```
514 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
515   Возвращает vdupq_n_s64(value)
516   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
517     Возвращает vec_splats(HEDLEY_STATIC_CAST(signed long long, value))
518     Ветка препроцессора — #else
519       Объявляет — simde_int64x2_private r_;
521       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE) && (!defined(HEDLEY_MSVC_VERSION) || HEDLEY_MSVC_VERSION_CHECK(19,0,0))
522         Записывает в r_.m128i значение _mm_set1_epi64x(value)
523         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
524           Записывает в r_.v128 значение wasm_i64x2_splat(value)
525           Ветка препроцессора — #else
526             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
527             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
527             Фрагмент с неоднозначным синтаксисом — i++)
528             Записывает в r_.values[i] значение value
532       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2099651"></a>

## simde_vdupq_n_u8

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 545 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vdupq_n_u8(uint8_t value)
```

AST с фрагментами · строки 545–566

```
546 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
547   Возвращает vdupq_n_u8(value)
548   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
549     Возвращает vec_splats(value)
550     Ветка препроцессора — #else
551       Объявляет — simde_uint8x16_private r_;
553       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
554         Записывает в r_.m128i значение _mm_set1_epi8(HEDLEY_STATIC_CAST(int8_t, value))
555         Ветка препроцессора — #elif defined (SIMDE_WASM_SIMD128_NATIVE)
556           Записывает в r_.v128 значение wasm_i8x16_splat(HEDLEY_STATIC_CAST(int8_t, value))
557           Ветка препроцессора — #else
558             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
559             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
559             Фрагмент с неоднозначным синтаксисом — i++)
560             Записывает в r_.values[i] значение value
564       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099652"></a>

## simde_vdupq_n_u16

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 577 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vdupq_n_u16(uint16_t value)
```

AST с фрагментами · строки 577–598

```
578 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
579   Возвращает vdupq_n_u16(value)
580   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
581     Возвращает vec_splats(value)
582     Ветка препроцессора — #else
583       Объявляет — simde_uint16x8_private r_;
585       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
586         Записывает в r_.m128i значение _mm_set1_epi16(HEDLEY_STATIC_CAST(int16_t, value))
587         Ветка препроцессора — #elif defined (SIMDE_WASM_SIMD128_NATIVE)
588           Записывает в r_.v128 значение wasm_i16x8_splat(HEDLEY_STATIC_CAST(int16_t, value))
589           Ветка препроцессора — #else
590             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
591             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
591             Фрагмент с неоднозначным синтаксисом — i++)
592             Записывает в r_.values[i] значение value
596       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099653"></a>

## simde_vdupq_n_u32

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 609 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vdupq_n_u32(uint32_t value)
```

AST с фрагментами · строки 609–630

```
610 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
611   Возвращает vdupq_n_u32(value)
612   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
613     Возвращает vec_splats(value)
614     Ветка препроцессора — #else
615       Объявляет — simde_uint32x4_private r_;
617       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
618         Записывает в r_.m128i значение _mm_set1_epi32(HEDLEY_STATIC_CAST(int32_t, value))
619         Ветка препроцессора — #elif defined (SIMDE_WASM_SIMD128_NATIVE)
620           Записывает в r_.v128 значение wasm_i32x4_splat(HEDLEY_STATIC_CAST(int32_t, value))
621           Ветка препроцессора — #else
622             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
623             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
623             Фрагмент с неоднозначным синтаксисом — i++)
624             Записывает в r_.values[i] значение value
628       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099654"></a>

## simde_vdupq_n_u64

Source/ThirdParty/simde/include/simde/arm/neon/dup_n.h, строка 641 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vdupq_n_u64(uint64_t value)
```

AST с фрагментами · строки 641–662

```
642 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
643   Возвращает vdupq_n_u64(value)
644   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
645     Возвращает vec_splats(HEDLEY_STATIC_CAST(unsigned long long, value))
646     Ветка препроцессора — #else
647       Объявляет — simde_uint64x2_private r_;
649       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE) && (!defined(HEDLEY_MSVC_VERSION) || HEDLEY_MSVC_VERSION_CHECK(19,0,0))
650         Записывает в r_.m128i значение _mm_set1_epi64x(HEDLEY_STATIC_CAST(int64_t, value))
651         Ветка препроцессора — #elif defined (SIMDE_WASM_SIMD128_NATIVE)
652           Записывает в r_.v128 значение wasm_i64x2_splat(HEDLEY_STATIC_CAST(int64_t, value))
653           Ветка препроцессора — #else
654             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
655             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
655             Фрагмент с неоднозначным синтаксисом — i++)
656             Записывает в r_.values[i] значение value
660       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099655"></a>

## simde_veor_s8

Source/ThirdParty/simde/include/simde/arm/neon/eor.h, строка 39 · function

```
simde_veor_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 39–61

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
41   Возвращает veor_s8(a, b)
42   Ветка препроцессора — #else
43     Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
48     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
49       Записывает в r_.m64 значение _mm_xor_si64(a_.m64, b_.m64)
50       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
51         Записывает в r_.values значение a_.values ^ b_.values
52         Ветка препроцессора — #else
53           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
54           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
54           Фрагмент с неоднозначным синтаксисом — i++)
55           Записывает в r_.values[i] значение a_.values[i] ^ b_.values[i]
59     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2099656"></a>

## simde_veor_s16

Source/ThirdParty/simde/include/simde/arm/neon/eor.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_veor_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 69–91

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
71   Возвращает veor_s16(a, b)
72   Ветка препроцессора — #else
73     Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
78     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
79       Записывает в r_.m64 значение _mm_xor_si64(a_.m64, b_.m64)
80       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
81         Записывает в r_.values значение a_.values ^ b_.values
82         Ветка препроцессора — #else
83           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
84           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
84           Фрагмент с неоднозначным синтаксисом — i++)
85           Записывает в r_.values[i] значение a_.values[i] ^ b_.values[i]
89     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2099657"></a>

## simde_veor_s32

Source/ThirdParty/simde/include/simde/arm/neon/eor.h, строка 99 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_veor_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 99–121

```
100 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
101   Возвращает veor_s32(a, b)
102   Ветка препроцессора — #else
103     Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
108     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
109       Записывает в r_.m64 значение _mm_xor_si64(a_.m64, b_.m64)
110       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
111         Записывает в r_.values значение a_.values ^ b_.values
112         Ветка препроцессора — #else
113           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
114           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
114           Фрагмент с неоднозначным синтаксисом — i++)
115           Записывает в r_.values[i] значение a_.values[i] ^ b_.values[i]
119     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2099658"></a>

## simde_veor_s64

Source/ThirdParty/simde/include/simde/arm/neon/eor.h, строка 129 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_veor_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 129–151

```
130 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
131   Возвращает veor_s64(a, b)
132   Ветка препроцессора — #else
133     Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
138     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
139       Записывает в r_.m64 значение _mm_xor_si64(a_.m64, b_.m64)
140       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
141         Записывает в r_.values значение a_.values ^ b_.values
142         Ветка препроцессора — #else
143           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
144           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
144           Фрагмент с неоднозначным синтаксисом — i++)
145           Записывает в r_.values[i] значение a_.values[i] ^ b_.values[i]
149     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2099659"></a>

## simde_veor_u8

Source/ThirdParty/simde/include/simde/arm/neon/eor.h, строка 159 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_veor_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 159–181

```
160 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
161   Возвращает veor_u8(a, b)
162   Ветка препроцессора — #else
163     Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
168     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
169       Записывает в r_.m64 значение _mm_xor_si64(a_.m64, b_.m64)
170       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
171         Записывает в r_.values значение a_.values ^ b_.values
172         Ветка препроцессора — #else
173           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
174           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
174           Фрагмент с неоднозначным синтаксисом — i++)
175           Записывает в r_.values[i] значение a_.values[i] ^ b_.values[i]
179     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099660"></a>

## simde_veor_u16

Source/ThirdParty/simde/include/simde/arm/neon/eor.h, строка 189 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_veor_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 189–211

```
190 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
191   Возвращает veor_u16(a, b)
192   Ветка препроцессора — #else
193     Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
198     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
199       Записывает в r_.m64 значение _mm_xor_si64(a_.m64, b_.m64)
200       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
201         Записывает в r_.values значение a_.values ^ b_.values
202         Ветка препроцессора — #else
203           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
204           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
204           Фрагмент с неоднозначным синтаксисом — i++)
205           Записывает в r_.values[i] значение a_.values[i] ^ b_.values[i]
209     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099661"></a>

## simde_veor_u32

Source/ThirdParty/simde/include/simde/arm/neon/eor.h, строка 219 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_veor_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 219–241

```
220 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
221   Возвращает veor_u32(a, b)
222   Ветка препроцессора — #else
223     Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
228     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
229       Записывает в r_.m64 значение _mm_xor_si64(a_.m64, b_.m64)
230       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
231         Записывает в r_.values значение a_.values ^ b_.values
232         Ветка препроцессора — #else
233           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
234           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
234           Фрагмент с неоднозначным синтаксисом — i++)
235           Записывает в r_.values[i] значение a_.values[i] ^ b_.values[i]
239     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099662"></a>

## simde_veor_u64

Source/ThirdParty/simde/include/simde/arm/neon/eor.h, строка 249 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_veor_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 249–271

```
250 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
251   Возвращает veor_u64(a, b)
252   Ветка препроцессора — #else
253     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b);
258     Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
259       Записывает в r_.m64 значение _mm_xor_si64(a_.m64, b_.m64)
260       Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
261         Записывает в r_.values значение a_.values ^ b_.values
262         Ветка препроцессора — #else
263           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
264           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
264           Фрагмент с неоднозначным синтаксисом — i++)
265           Записывает в r_.values[i] значение a_.values[i] ^ b_.values[i]
269     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099663"></a>

## simde_veorq_s8

Source/ThirdParty/simde/include/simde/arm/neon/eor.h, строка 279 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_veorq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 279–305

```
280 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
281   Возвращает veorq_s8(a, b)
282   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
283     Возвращает vec_xor(a, b)
284     Ветка препроцессора — #else
285       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
290       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
291         Записывает в r_.m128i значение _mm_xor_si128(a_.m128i, b_.m128i)
292         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
293           Записывает в r_.v128 значение wasm_v128_xor(a_.v128, b_.v128)
294           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
295             Записывает в r_.values значение a_.values ^ b_.values
296             Ветка препроцессора — #else
297               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
298               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
298               Фрагмент с неоднозначным синтаксисом — i++)
299               Записывает в r_.values[i] значение a_.values[i] ^ b_.values[i]
303       Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2099664"></a>

## simde_veorq_s16

Source/ThirdParty/simde/include/simde/arm/neon/eor.h, строка 313 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_veorq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 313–339

```
314 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
315   Возвращает veorq_s16(a, b)
316   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
317     Возвращает vec_xor(a, b)
318     Ветка препроцессора — #else
319       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
324       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
325         Записывает в r_.m128i значение _mm_xor_si128(a_.m128i, b_.m128i)
326         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
327           Записывает в r_.v128 значение wasm_v128_xor(a_.v128, b_.v128)
328           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
329             Записывает в r_.values значение a_.values ^ b_.values
330             Ветка препроцессора — #else
331               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
332               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
332               Фрагмент с неоднозначным синтаксисом — i++)
333               Записывает в r_.values[i] значение a_.values[i] ^ b_.values[i]
337       Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2099665"></a>

## simde_veorq_s32

Source/ThirdParty/simde/include/simde/arm/neon/eor.h, строка 347 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_veorq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 347–373

```
348 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
349   Возвращает veorq_s32(a, b)
350   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
351     Возвращает vec_xor(a, b)
352     Ветка препроцессора — #else
353       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
358       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
359         Записывает в r_.m128i значение _mm_xor_si128(a_.m128i, b_.m128i)
360         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
361           Записывает в r_.v128 значение wasm_v128_xor(a_.v128, b_.v128)
362           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
363             Записывает в r_.values значение a_.values ^ b_.values
364             Ветка препроцессора — #else
365               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
366               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
366               Фрагмент с неоднозначным синтаксисом — i++)
367               Записывает в r_.values[i] значение a_.values[i] ^ b_.values[i]
371       Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099666"></a>

## simde_veorq_s64

Source/ThirdParty/simde/include/simde/arm/neon/eor.h, строка 381 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_veorq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST с фрагментами · строки 381–407

```
382 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
383   Возвращает veorq_s64(a, b)
384   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
385     Возвращает vec_xor(a, b)
386     Ветка препроцессора — #else
387       Объявляет — simde_int64x2_private r_, a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b);
392       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
393         Записывает в r_.m128i значение _mm_xor_si128(a_.m128i, b_.m128i)
394         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
395           Записывает в r_.v128 значение wasm_v128_xor(a_.v128, b_.v128)
396           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
397             Записывает в r_.values значение a_.values ^ b_.values
398             Ветка препроцессора — #else
399               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
400               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
400               Фрагмент с неоднозначным синтаксисом — i++)
401               Записывает в r_.values[i] значение a_.values[i] ^ b_.values[i]
405       Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2099667"></a>

## simde_veorq_u8

Source/ThirdParty/simde/include/simde/arm/neon/eor.h, строка 415 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_veorq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 415–441

```
416 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
417   Возвращает veorq_u8(a, b)
418   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
419     Возвращает vec_xor(a, b)
420     Ветка препроцессора — #else
421       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
426       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
427         Записывает в r_.m128i значение _mm_xor_si128(a_.m128i, b_.m128i)
428         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
429           Записывает в r_.v128 значение wasm_v128_xor(a_.v128, b_.v128)
430           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
431             Записывает в r_.values значение a_.values ^ b_.values
432             Ветка препроцессора — #else
433               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
434               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
434               Фрагмент с неоднозначным синтаксисом — i++)
435               Записывает в r_.values[i] значение a_.values[i] ^ b_.values[i]
439       Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099668"></a>

## simde_veorq_u16

Source/ThirdParty/simde/include/simde/arm/neon/eor.h, строка 449 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_veorq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 449–475

```
450 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
451   Возвращает veorq_u16(a, b)
452   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
453     Возвращает vec_xor(a, b)
454     Ветка препроцессора — #else
455       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
460       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
461         Записывает в r_.m128i значение _mm_xor_si128(a_.m128i, b_.m128i)
462         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
463           Записывает в r_.v128 значение wasm_v128_xor(a_.v128, b_.v128)
464           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
465             Записывает в r_.values значение a_.values ^ b_.values
466             Ветка препроцессора — #else
467               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
468               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
468               Фрагмент с неоднозначным синтаксисом — i++)
469               Записывает в r_.values[i] значение a_.values[i] ^ b_.values[i]
473       Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099669"></a>

## simde_veorq_u32

Source/ThirdParty/simde/include/simde/arm/neon/eor.h, строка 483 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_veorq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 483–509

```
484 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
485   Возвращает veorq_u32(a, b)
486   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
487     Возвращает vec_xor(a, b)
488     Ветка препроцессора — #else
489       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
494       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
495         Записывает в r_.m128i значение _mm_xor_si128(a_.m128i, b_.m128i)
496         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
497           Записывает в r_.v128 значение wasm_v128_xor(a_.v128, b_.v128)
498           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
499             Записывает в r_.values значение a_.values ^ b_.values
500             Ветка препроцессора — #else
501               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
502               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
502               Фрагмент с неоднозначным синтаксисом — i++)
503               Записывает в r_.values[i] значение a_.values[i] ^ b_.values[i]
507       Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099670"></a>

## simde_veorq_u64

Source/ThirdParty/simde/include/simde/arm/neon/eor.h, строка 517 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_veorq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST с фрагментами · строки 517–543

```
518 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
519   Возвращает veorq_u64(a, b)
520   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
521     Возвращает vec_xor(a, b)
522     Ветка препроцессора — #else
523       Объявляет — simde_uint64x2_private r_, a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b);
528       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
529         Записывает в r_.m128i значение _mm_xor_si128(a_.m128i, b_.m128i)
530         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
531           Записывает в r_.v128 значение wasm_v128_xor(a_.v128, b_.v128)
532           Ветка препроцессора — #elif defined(SIMDE_VECTOR_SUBSCRIPT_OPS)
533             Записывает в r_.values значение a_.values ^ b_.values
534             Ветка препроцессора — #else
535               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
536               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
536               Фрагмент с неоднозначным синтаксисом — i++)
537               Записывает в r_.values[i] значение a_.values[i] ^ b_.values[i]
541       Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099671"></a>

## simde_vext_f32

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 38 · function

```
simde_vext_f32(simde_float32x2_t a,simde_float32x2_t b,const int n)
```

Границы Ctags с фрагментами · строки 38–56

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
41   Объявляет — simde_float32x2_t r;
42   Вызывает SIMDE_CONSTIFY_2_(vext_f32, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
43   Возвращает r
44   Ветка препроцессора — #else
45     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b), r_ = a_;
49     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
50     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
51       Объявляет — size_t src = i + n_;
52       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 1]
54     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2099672"></a>

## simde_vext_f64

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vext_f64(simde_float64x1_t a,simde_float64x1_t b,const int n)
```

Границы Ctags с фрагментами · строки 74–91

```
76 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
77   Операция — (void) n
78   Возвращает vext_f64(a, b, 0)
79   Ветка препроцессора — #else
80     Объявляет — simde_float64x1_private a_ = simde_float64x1_to_private(a), b_ = simde_float64x1_to_private(b), r_ = a_;
84     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
85     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
86       Объявляет — size_t src = i + n_;
87       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 0]
89     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2099673"></a>

## simde_vext_s8

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 109 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vext_s8(simde_int8x8_t a,simde_int8x8_t b,const int n)
```

Границы Ctags с фрагментами · строки 109–127

```
111 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
112   Объявляет — simde_int8x8_t r;
113   Вызывает SIMDE_CONSTIFY_8_(vext_s8, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
114   Возвращает r
115   Ветка препроцессора — #else
116     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b), r_ = a_;
120     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
121     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
122       Объявляет — size_t src = i + n_;
123       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 7]
125     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2099674"></a>

## simde_vext_s16

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 148 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vext_s16(simde_int16x4_t a,simde_int16x4_t b,const int n)
```

Границы Ctags с фрагментами · строки 148–166

```
150 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
151   Объявляет — simde_int16x4_t r;
152   Вызывает SIMDE_CONSTIFY_4_(vext_s16, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
153   Возвращает r
154   Ветка препроцессора — #else
155     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b), r_ = a_;
159     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
160     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
161       Объявляет — size_t src = i + n_;
162       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 3]
164     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2099675"></a>

## simde_vext_s32

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 185 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vext_s32(simde_int32x2_t a,simde_int32x2_t b,const int n)
```

Границы Ctags с фрагментами · строки 185–203

```
187 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
188   Объявляет — simde_int32x2_t r;
189   Вызывает SIMDE_CONSTIFY_2_(vext_s32, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
190   Возвращает r
191   Ветка препроцессора — #else
192     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b), r_ = a_;
196     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
197     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
198       Объявляет — size_t src = i + n_;
199       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 1]
201     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2099676"></a>

## simde_vext_s64

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 221 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vext_s64(simde_int64x1_t a,simde_int64x1_t b,const int n)
```

Границы Ctags с фрагментами · строки 221–238

```
223 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
224   Операция — (void) n
225   Возвращает vext_s64(a, b, 0)
226   Ветка препроцессора — #else
227     Объявляет — simde_int64x1_private a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b), r_ = a_;
231     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
232     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
233       Объявляет — size_t src = i + n_;
234       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 0]
236     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2099677"></a>

## simde_vext_u8

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 256 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vext_u8(simde_uint8x8_t a,simde_uint8x8_t b,const int n)
```

Границы Ctags с фрагментами · строки 256–274

```
258 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
259   Объявляет — simde_uint8x8_t r;
260   Вызывает SIMDE_CONSTIFY_8_(vext_u8, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
261   Возвращает r
262   Ветка препроцессора — #else
263     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b), r_ = a_;
267     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
268     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
269       Объявляет — size_t src = i + n_;
270       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 7]
272     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099678"></a>

## simde_vext_u16

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 295 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vext_u16(simde_uint16x4_t a,simde_uint16x4_t b,const int n)
```

Границы Ctags с фрагментами · строки 295–313

```
297 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
298   Объявляет — simde_uint16x4_t r;
299   Вызывает SIMDE_CONSTIFY_4_(vext_u16, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
300   Возвращает r
301   Ветка препроцессора — #else
302     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b), r_ = a_;
306     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
307     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
308       Объявляет — size_t src = i + n_;
309       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 3]
311     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099679"></a>

## simde_vext_u32

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 332 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vext_u32(simde_uint32x2_t a,simde_uint32x2_t b,const int n)
```

Границы Ctags с фрагментами · строки 332–350

```
334 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
335   Объявляет — simde_uint32x2_t r;
336   Вызывает SIMDE_CONSTIFY_2_(vext_u32, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
337   Возвращает r
338   Ветка препроцессора — #else
339     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b), r_ = a_;
343     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
344     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
345       Объявляет — size_t src = i + n_;
346       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 1]
348     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099680"></a>

## simde_vext_u64

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 368 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vext_u64(simde_uint64x1_t a,simde_uint64x1_t b,const int n)
```

Границы Ctags с фрагментами · строки 368–385

```
370 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
371   Операция — (void) n
372   Возвращает vext_u64(a, b, 0)
373   Ветка препроцессора — #else
374     Объявляет — simde_uint64x1_private a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b), r_ = a_;
378     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
379     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
380       Объявляет — size_t src = i + n_;
381       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 0]
383     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099681"></a>

## simde_vextq_f32

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 403 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vextq_f32(simde_float32x4_t a,simde_float32x4_t b,const int n)
```

Границы Ctags с фрагментами · строки 403–421

```
405 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
406   Объявляет — simde_float32x4_t r;
407   Вызывает SIMDE_CONSTIFY_4_(vextq_f32, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
408   Возвращает r
409   Ветка препроцессора — #else
410     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b), r_ = a_;
414     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
415     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
416       Объявляет — size_t src = i + n_;
417       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 3]
419     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2099682"></a>

## simde_vextq_f64

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 448 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vextq_f64(simde_float64x2_t a,simde_float64x2_t b,const int n)
```

Границы Ctags с фрагментами · строки 448–466

```
450 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
451   Объявляет — simde_float64x2_t r;
452   Вызывает SIMDE_CONSTIFY_2_(vextq_f64, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
453   Возвращает r
454   Ветка препроцессора — #else
455     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b), r_ = a_;
459     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
460     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
461       Объявляет — size_t src = i + n_;
462       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 1]
464     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2099683"></a>

## simde_vextq_s8

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 491 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vextq_s8(simde_int8x16_t a,simde_int8x16_t b,const int n)
```

Границы Ctags с фрагментами · строки 491–509

```
493 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
494   Объявляет — simde_int8x16_t r;
495   Вызывает SIMDE_CONSTIFY_16_(vextq_s8, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
496   Возвращает r
497   Ветка препроцессора — #else
498     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b), r_ = a_;
502     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
503     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
504       Объявляет — size_t src = i + n_;
505       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 15]
507     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2099684"></a>

## simde_vextq_s16

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 548 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vextq_s16(simde_int16x8_t a,simde_int16x8_t b,const int n)
```

Границы Ctags с фрагментами · строки 548–566

```
550 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
551   Объявляет — simde_int16x8_t r;
552   Вызывает SIMDE_CONSTIFY_8_(vextq_s16, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
553   Возвращает r
554   Ветка препроцессора — #else
555     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b), r_ = a_;
559     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
560     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
561       Объявляет — size_t src = i + n_;
562       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 7]
564     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2099685"></a>

## simde_vextq_s32

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 597 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vextq_s32(simde_int32x4_t a,simde_int32x4_t b,const int n)
```

Границы Ctags с фрагментами · строки 597–615

```
599 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
600   Объявляет — simde_int32x4_t r;
601   Вызывает SIMDE_CONSTIFY_4_(vextq_s32, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
602   Возвращает r
603   Ветка препроцессора — #else
604     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b), r_ = a_;
608     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
609     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
610       Объявляет — size_t src = i + n_;
611       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 3]
613     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099686"></a>

## simde_vextq_s64

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 642 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vextq_s64(simde_int64x2_t a,simde_int64x2_t b,const int n)
```

Границы Ctags с фрагментами · строки 642–660

```
644 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
645   Объявляет — simde_int64x2_t r;
646   Вызывает SIMDE_CONSTIFY_2_(vextq_s64, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
647   Возвращает r
648   Ветка препроцессора — #else
649     Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a), b_ = simde_int64x2_to_private(b), r_ = a_;
653     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
654     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
655       Объявляет — size_t src = i + n_;
656       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 1]
658     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2099687"></a>

## simde_vextq_u8

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 685 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vextq_u8(simde_uint8x16_t a,simde_uint8x16_t b,const int n)
```

Границы Ctags с фрагментами · строки 685–703

```
687 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
688   Объявляет — simde_uint8x16_t r;
689   Вызывает SIMDE_CONSTIFY_16_(vextq_u8, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
690   Возвращает r
691   Ветка препроцессора — #else
692     Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b), r_ = a_;
696     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
697     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
698       Объявляет — size_t src = i + n_;
699       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 15]
701     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099688"></a>

## simde_vextq_u16

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 728 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vextq_u16(simde_uint16x8_t a,simde_uint16x8_t b,const int n)
```

Границы Ctags с фрагментами · строки 728–746

```
730 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
731   Объявляет — simde_uint16x8_t r;
732   Вызывает SIMDE_CONSTIFY_8_(vextq_u16, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
733   Возвращает r
734   Ветка препроцессора — #else
735     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b), r_ = a_;
739     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
740     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
741       Объявляет — size_t src = i + n_;
742       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 7]
744     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099689"></a>

## simde_vextq_u32

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 776 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vextq_u32(simde_uint32x4_t a,simde_uint32x4_t b,const int n)
```

Границы Ctags с фрагментами · строки 776–794

```
778 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
779   Объявляет — simde_uint32x4_t r;
780   Вызывает SIMDE_CONSTIFY_4_(vextq_u32, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
781   Возвращает r
782   Ветка препроцессора — #else
783     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b), r_ = a_;
787     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
788     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
789       Объявляет — size_t src = i + n_;
790       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 3]
792     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099690"></a>

## simde_vextq_u64

Source/ThirdParty/simde/include/simde/arm/neon/ext.h, строка 813 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vextq_u64(simde_uint64x2_t a,simde_uint64x2_t b,const int n)
```

Границы Ctags с фрагментами · строки 813–831

```
815 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
816   Объявляет — simde_uint64x2_t r;
817   Вызывает SIMDE_CONSTIFY_2_(vextq_u64, r, (HEDLEY_UNREACHABLE(), a), n, a, b)
818   Возвращает r
819   Ветка препроцессора — #else
820     Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a), b_ = simde_uint64x2_to_private(b), r_ = a_;
824     Объявляет — const size_t n_ = HEDLEY_STATIC_CAST(size_t, n);
825     Цикл — for (size_t i = 0 ; i < (sizeof(r_.values) / sizeof(r_.values[0])) ; i++)
826       Объявляет — size_t src = i + n_;
827       Записывает в r_.values[i] значение (src < (sizeof(r_.values) / sizeof(r_.values[0]))) ? a_.values[src] : b_.values[src & 1]
829     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099691"></a>

## simde_vfma_f32

Source/ThirdParty/simde/include/simde/arm/neon/fma.h, строка 39 · function

```
simde_vfma_f32(simde_float32x2_t a,simde_float32x2_t b,simde_float32x2_t c)
```

AST · строки 39–45

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && (defined(__ARM_FEATURE_FMA) && __ARM_FEATURE_FMA)
41   Возвращает vfma_f32(a, b, c)
42   Ветка препроцессора — #else
43     Возвращает simde_vadd_f32(a, simde_vmul_f32(b, c))
```

<a id="sym-2099692"></a>

## simde_vfma_f64

Source/ThirdParty/simde/include/simde/arm/neon/fma.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vfma_f64(simde_float64x1_t a,simde_float64x1_t b,simde_float64x1_t c)
```

AST · строки 53–59

```
54 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && (defined(__ARM_FEATURE_FMA) && __ARM_FEATURE_FMA)
55   Возвращает vfma_f64(a, b, c)
56   Ветка препроцессора — #else
57     Возвращает simde_vadd_f64(a, simde_vmul_f64(b, c))
```

<a id="sym-2099693"></a>

## simde_vfmaq_f32

Source/ThirdParty/simde/include/simde/arm/neon/fma.h, строка 67 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vfmaq_f32(simde_float32x4_t a,simde_float32x4_t b,simde_float32x4_t c)
```

AST · строки 67–88

```
68 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && (defined(__ARM_FEATURE_FMA) && __ARM_FEATURE_FMA)
69   Возвращает vfmaq_f32(a, b, c)
70   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
71     Возвращает vec_madd(b, c, a)
72     Ветка препроцессора — #elif \
73       Операция — defined(SIMDE_X86_FMA_NATIVE)
74       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b), c_ = simde_float32x4_to_private(c);
80       Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
81         Записывает в r_.m128 значение _mm_fmadd_ps(b_.m128, c_.m128, a_.m128)
84       Возвращает simde_float32x4_from_private(r_)
85       Ветка препроцессора — #else
86         Возвращает simde_vaddq_f32(a, simde_vmulq_f32(b, c))
```

<a id="sym-2099694"></a>

## simde_vfmaq_f64

Source/ThirdParty/simde/include/simde/arm/neon/fma.h, строка 96 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vfmaq_f64(simde_float64x2_t a,simde_float64x2_t b,simde_float64x2_t c)
```

AST · строки 96–117

```
97 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && (defined(__ARM_FEATURE_FMA) && __ARM_FEATURE_FMA)
98   Возвращает vfmaq_f64(a, b, c)
99   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
100     Возвращает vec_madd(b, c, a)
101     Ветка препроцессора — #elif \
102       Операция — defined(SIMDE_X86_FMA_NATIVE)
103       Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b), c_ = simde_float64x2_to_private(c);
109       Ветка препроцессора — #if defined(SIMDE_X86_FMA_NATIVE)
110         Записывает в r_.m128d значение _mm_fmadd_pd(b_.m128d, c_.m128d, a_.m128d)
113       Возвращает simde_float64x2_from_private(r_)
114       Ветка препроцессора — #else
115         Возвращает simde_vaddq_f64(a, simde_vmulq_f64(b, c))
```

<a id="sym-2099695"></a>

## simde_vfma_n_f32

Source/ThirdParty/simde/include/simde/arm/neon/fma_n.h, строка 40 · function

```
simde_vfma_n_f32(simde_float32x2_t a,simde_float32x2_t b,simde_float32_t c)
```

AST · строки 40–46

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && (defined(__ARM_FEATURE_FMA) && __ARM_FEATURE_FMA) && (!defined(__clang__) || SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0)) && !defined(SIMDE_BUG_GCC_95399)
42   Возвращает vfma_n_f32(a, b, c)
43   Ветка препроцессора — #else
44     Возвращает simde_vfma_f32(a, b, simde_vdup_n_f32(c))
```

<a id="sym-2099696"></a>

## simde_vfma_n_f64

Source/ThirdParty/simde/include/simde/arm/neon/fma_n.h, строка 54 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vfma_n_f64(simde_float64x1_t a,simde_float64x1_t b,simde_float64_t c)
```

AST · строки 54–60

```
55 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && (defined(__ARM_FEATURE_FMA) && __ARM_FEATURE_FMA) && (!defined(__clang__) || SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0))
56   Возвращает vfma_n_f64(a, b, c)
57   Ветка препроцессора — #else
58     Возвращает simde_vfma_f64(a, b, simde_vdup_n_f64(c))
```

<a id="sym-2099697"></a>

## simde_vfmaq_n_f32

Source/ThirdParty/simde/include/simde/arm/neon/fma_n.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vfmaq_n_f32(simde_float32x4_t a,simde_float32x4_t b,simde_float32_t c)
```

AST · строки 68–74

```
69 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && (defined(__ARM_FEATURE_FMA) && __ARM_FEATURE_FMA) && (!defined(__clang__) || SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0)) && !defined(SIMDE_BUG_GCC_95399)
70   Возвращает vfmaq_n_f32(a, b, c)
71   Ветка препроцессора — #else
72     Возвращает simde_vfmaq_f32(a, b, simde_vdupq_n_f32(c))
```

<a id="sym-2099698"></a>

## simde_vfmaq_n_f64

Source/ThirdParty/simde/include/simde/arm/neon/fma_n.h, строка 82 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vfmaq_n_f64(simde_float64x2_t a,simde_float64x2_t b,simde_float64_t c)
```

AST · строки 82–88

```
83 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE) && (defined(__ARM_FEATURE_FMA) && __ARM_FEATURE_FMA) && (!defined(__clang__) || SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0))
84   Возвращает vfmaq_n_f64(a, b, c)
85   Ветка препроцессора — #else
86     Возвращает simde_vfmaq_f64(a, b, simde_vdupq_n_f64(c))
```

<a id="sym-2099699"></a>

## simde_vget_high_f32

Source/ThirdParty/simde/include/simde/arm/neon/get_high.h, строка 39 · function

```
simde_vget_high_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 39–57

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
41   Возвращает vget_high_f32(a)
42   Ветка препроцессора — #else
43     Объявляет — simde_float32x2_private r_;
44     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
46     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
47       Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 2, 3)
48       Ветка препроцессора — #else
49         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
50         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
50         Фрагмент с неоднозначным синтаксисом — i++)
51         Записывает в r_.values[i] значение a_.values[i + (sizeof(r_.values) / sizeof(r_.values[0]))]
55     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2099700"></a>

## simde_vget_high_f64

Source/ThirdParty/simde/include/simde/arm/neon/get_high.h, строка 65 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vget_high_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 65–83

```
66 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
67   Возвращает vget_high_f64(a)
68   Ветка препроцессора — #else
69     Объявляет — simde_float64x1_private r_;
70     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
72     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
73       Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 1)
74       Ветка препроцессора — #else
75         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
76         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
76         Фрагмент с неоднозначным синтаксисом — i++)
77         Записывает в r_.values[i] значение a_.values[i + (sizeof(r_.values) / sizeof(r_.values[0]))]
81     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2099701"></a>

## simde_vget_high_s8

Source/ThirdParty/simde/include/simde/arm/neon/get_high.h, строка 91 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vget_high_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 91–109

```
92 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
93   Возвращает vget_high_s8(a)
94   Ветка препроцессора — #else
95     Объявляет — simde_int8x8_private r_;
96     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
98     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
99       Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 8, 9, 10, 11, 12, 13, 14, 15)
100       Ветка препроцессора — #else
101         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
102         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
102         Фрагмент с неоднозначным синтаксисом — i++)
103         Записывает в r_.values[i] значение a_.values[i + (sizeof(r_.values) / sizeof(r_.values[0]))]
107     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2099702"></a>

## simde_vget_high_s16

Source/ThirdParty/simde/include/simde/arm/neon/get_high.h, строка 117 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vget_high_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 117–135

```
118 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
119   Возвращает vget_high_s16(a)
120   Ветка препроцессора — #else
121     Объявляет — simde_int16x4_private r_;
122     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
124     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
125       Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 4, 5, 6, 7)
126       Ветка препроцессора — #else
127         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
128         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
128         Фрагмент с неоднозначным синтаксисом — i++)
129         Записывает в r_.values[i] значение a_.values[i + (sizeof(r_.values) / sizeof(r_.values[0]))]
133     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2099703"></a>

## simde_vget_high_s32

Source/ThirdParty/simde/include/simde/arm/neon/get_high.h, строка 143 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vget_high_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 143–161

```
144 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
145   Возвращает vget_high_s32(a)
146   Ветка препроцессора — #else
147     Объявляет — simde_int32x2_private r_;
148     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
150     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
151       Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 2, 3)
152       Ветка препроцессора — #else
153         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
154         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
154         Фрагмент с неоднозначным синтаксисом — i++)
155         Записывает в r_.values[i] значение a_.values[i + (sizeof(r_.values) / sizeof(r_.values[0]))]
159     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2099704"></a>

## simde_vget_high_s64

Source/ThirdParty/simde/include/simde/arm/neon/get_high.h, строка 169 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vget_high_s64(simde_int64x2_t a)
```

AST с фрагментами · строки 169–187

```
170 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
171   Возвращает vget_high_s64(a)
172   Ветка препроцессора — #else
173     Объявляет — simde_int64x1_private r_;
174     Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
176     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
177       Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 1)
178       Ветка препроцессора — #else
179         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
180         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
180         Фрагмент с неоднозначным синтаксисом — i++)
181         Записывает в r_.values[i] значение a_.values[i + (sizeof(r_.values) / sizeof(r_.values[0]))]
185     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2099705"></a>

## simde_vget_high_u8

Source/ThirdParty/simde/include/simde/arm/neon/get_high.h, строка 195 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vget_high_u8(simde_uint8x16_t a)
```

AST с фрагментами · строки 195–213

```
196 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
197   Возвращает vget_high_u8(a)
198   Ветка препроцессора — #else
199     Объявляет — simde_uint8x8_private r_;
200     Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
202     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
203       Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 8, 9, 10, 11, 12, 13, 14,15)
204       Ветка препроцессора — #else
205         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
206         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
206         Фрагмент с неоднозначным синтаксисом — i++)
207         Записывает в r_.values[i] значение a_.values[i + (sizeof(r_.values) / sizeof(r_.values[0]))]
211     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099706"></a>

## simde_vget_high_u16

Source/ThirdParty/simde/include/simde/arm/neon/get_high.h, строка 221 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vget_high_u16(simde_uint16x8_t a)
```

AST с фрагментами · строки 221–239

```
222 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
223   Возвращает vget_high_u16(a)
224   Ветка препроцессора — #else
225     Объявляет — simde_uint16x4_private r_;
226     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
228     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
229       Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 4, 5, 6, 7)
230       Ветка препроцессора — #else
231         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
232         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
232         Фрагмент с неоднозначным синтаксисом — i++)
233         Записывает в r_.values[i] значение a_.values[i + (sizeof(r_.values) / sizeof(r_.values[0]))]
237     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099707"></a>

## simde_vget_high_u32

Source/ThirdParty/simde/include/simde/arm/neon/get_high.h, строка 247 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vget_high_u32(simde_uint32x4_t a)
```

AST с фрагментами · строки 247–265

```
248 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
249   Возвращает vget_high_u32(a)
250   Ветка препроцессора — #else
251     Объявляет — simde_uint32x2_private r_;
252     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
254     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
255       Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 2, 3)
256       Ветка препроцессора — #else
257         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
258         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
258         Фрагмент с неоднозначным синтаксисом — i++)
259         Записывает в r_.values[i] значение a_.values[i + (sizeof(r_.values) / sizeof(r_.values[0]))]
263     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099708"></a>

## simde_vget_high_u64

Source/ThirdParty/simde/include/simde/arm/neon/get_high.h, строка 273 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vget_high_u64(simde_uint64x2_t a)
```

AST с фрагментами · строки 273–291

```
274 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
275   Возвращает vget_high_u64(a)
276   Ветка препроцессора — #else
277     Объявляет — simde_uint64x1_private r_;
278     Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
280     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
281       Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 1)
282       Ветка препроцессора — #else
283         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
284         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
284         Фрагмент с неоднозначным синтаксисом — i++)
285         Записывает в r_.values[i] значение a_.values[i + (sizeof(r_.values) / sizeof(r_.values[0]))]
289     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099709"></a>

## simde_vget_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 39 · function

```
simde_vget_lane_f32(simde_float32x2_t v,const int lane)
```

Границы Ctags · строки 39–52

```
41 Объявляет — simde_float32_t r;
43 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
44   Вызывает SIMDE_CONSTIFY_2_(vget_lane_f32, r, (HEDLEY_UNREACHABLE(), SIMDE_FLOAT32_C(0.0)), lane, v)
45   Ветка препроцессора — #else
46     Объявляет — simde_float32x2_private v_ = simde_float32x2_to_private(v);
48     Записывает в r значение v_.values[lane]
51 Возвращает r
```

<a id="sym-2099710"></a>

## simde_vget_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 60 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64_t simde_vget_lane_f64(simde_float64x1_t v,const int lane)
```

Границы Ctags · строки 60–74

```
62 Объявляет — simde_float64_t r;
64 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
65   Операция — (void) lane
66   Возвращает vget_lane_f64(v, 0)
67   Ветка препроцессора — #else
68     Объявляет — simde_float64x1_private v_ = simde_float64x1_to_private(v);
70     Записывает в r значение v_.values[lane]
73 Возвращает r
```

<a id="sym-2099711"></a>

## simde_vget_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 82 · function

```
SIMDE_FUNCTION_ATTRIBUTES int8_t simde_vget_lane_s8(simde_int8x8_t v,const int lane)
```

Границы Ctags · строки 82–95

```
84 Объявляет — int8_t r;
86 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
87   Вызывает SIMDE_CONSTIFY_8_(vget_lane_s8, r, (HEDLEY_UNREACHABLE(), INT8_C(0)), lane, v)
88   Ветка препроцессора — #else
89     Объявляет — simde_int8x8_private v_ = simde_int8x8_to_private(v);
91     Записывает в r значение v_.values[lane]
94 Возвращает r
```

<a id="sym-2099712"></a>

## simde_vget_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 103 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_vget_lane_s16(simde_int16x4_t v,const int lane)
```

Границы Ctags · строки 103–116

```
105 Объявляет — int16_t r;
107 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
108   Вызывает SIMDE_CONSTIFY_4_(vget_lane_s16, r, (HEDLEY_UNREACHABLE(), INT16_C(0)), lane, v)
109   Ветка препроцессора — #else
110     Объявляет — simde_int16x4_private v_ = simde_int16x4_to_private(v);
112     Записывает в r значение v_.values[lane]
115 Возвращает r
```

<a id="sym-2099713"></a>

## simde_vget_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 124 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vget_lane_s32(simde_int32x2_t v,const int lane)
```

Границы Ctags · строки 124–137

```
126 Объявляет — int32_t r;
128 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
129   Вызывает SIMDE_CONSTIFY_2_(vget_lane_s32, r, (HEDLEY_UNREACHABLE(), INT32_C(0)), lane, v)
130   Ветка препроцессора — #else
131     Объявляет — simde_int32x2_private v_ = simde_int32x2_to_private(v);
133     Записывает в r значение v_.values[lane]
136 Возвращает r
```

<a id="sym-2099714"></a>

## simde_vget_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 145 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vget_lane_s64(simde_int64x1_t v,const int lane)
```

Границы Ctags · строки 145–159

```
147 Объявляет — int64_t r;
149 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
150   Операция — (void) lane
151   Возвращает vget_lane_s64(v, 0)
152   Ветка препроцессора — #else
153     Объявляет — simde_int64x1_private v_ = simde_int64x1_to_private(v);
155     Записывает в r значение v_.values[lane]
158 Возвращает r
```

<a id="sym-2099715"></a>

## simde_vget_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 167 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint8_t simde_vget_lane_u8(simde_uint8x8_t v,const int lane)
```

Границы Ctags · строки 167–180

```
169 Объявляет — uint8_t r;
171 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
172   Вызывает SIMDE_CONSTIFY_8_(vget_lane_u8, r, (HEDLEY_UNREACHABLE(), UINT8_C(0)), lane, v)
173   Ветка препроцессора — #else
174     Объявляет — simde_uint8x8_private v_ = simde_uint8x8_to_private(v);
176     Записывает в r значение v_.values[lane]
179 Возвращает r
```

<a id="sym-2099716"></a>

## simde_vget_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 188 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vget_lane_u16(simde_uint16x4_t v,const int lane)
```

Границы Ctags · строки 188–201

```
190 Объявляет — uint16_t r;
192 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
193   Вызывает SIMDE_CONSTIFY_4_(vget_lane_u16, r, (HEDLEY_UNREACHABLE(), UINT16_C(0)), lane, v)
194   Ветка препроцессора — #else
195     Объявляет — simde_uint16x4_private v_ = simde_uint16x4_to_private(v);
197     Записывает в r значение v_.values[lane]
200 Возвращает r
```

<a id="sym-2099717"></a>

## simde_vget_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 209 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vget_lane_u32(simde_uint32x2_t v,const int lane)
```

Границы Ctags · строки 209–222

```
211 Объявляет — uint32_t r;
213 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
214   Вызывает SIMDE_CONSTIFY_2_(vget_lane_u32, r, (HEDLEY_UNREACHABLE(), UINT32_C(0)), lane, v)
215   Ветка препроцессора — #else
216     Объявляет — simde_uint32x2_private v_ = simde_uint32x2_to_private(v);
218     Записывает в r значение v_.values[lane]
221 Возвращает r
```

<a id="sym-2099718"></a>

## simde_vget_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 230 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vget_lane_u64(simde_uint64x1_t v,const int lane)
```

Границы Ctags · строки 230–244

```
232 Объявляет — uint64_t r;
234 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
235   Операция — (void) lane
236   Возвращает vget_lane_u64(v, 0)
237   Ветка препроцессора — #else
238     Объявляет — simde_uint64x1_private v_ = simde_uint64x1_to_private(v);
240     Записывает в r значение v_.values[lane]
243 Возвращает r
```

<a id="sym-2099719"></a>

## simde_vgetq_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 252 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32_t simde_vgetq_lane_f32(simde_float32x4_t v,const int lane)
```

Границы Ctags · строки 252–269

```
254 Объявляет — simde_float32_t r;
256 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
257   Вызывает SIMDE_CONSTIFY_4_(vgetq_lane_f32, r, (HEDLEY_UNREACHABLE(), SIMDE_FLOAT32_C(0.0)), lane, v)
258   Ветка препроцессора — #else
259     Объявляет — simde_float32x4_private v_ = simde_float32x4_to_private(v);
261     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
262       Вызывает SIMDE_CONSTIFY_4_(wasm_f32x4_extract_lane, r, (HEDLEY_UNREACHABLE(), SIMDE_FLOAT32_C(0.0)), lane, v_.v128)
263       Ветка препроцессора — #else
264         Записывает в r значение v_.values[lane]
268 Возвращает r
```

<a id="sym-2099720"></a>

## simde_vgetq_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 277 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64_t simde_vgetq_lane_f64(simde_float64x2_t v,const int lane)
```

Границы Ctags · строки 277–294

```
279 Объявляет — simde_float64_t r;
281 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
282   Вызывает SIMDE_CONSTIFY_2_(vgetq_lane_f64, r, (HEDLEY_UNREACHABLE(), SIMDE_FLOAT64_C(0.0)), lane, v)
283   Ветка препроцессора — #else
284     Объявляет — simde_float64x2_private v_ = simde_float64x2_to_private(v);
286     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
287       Вызывает SIMDE_CONSTIFY_2_(wasm_f64x2_extract_lane, r, (HEDLEY_UNREACHABLE(), SIMDE_FLOAT64_C(0.0)), lane, v_.v128)
288       Ветка препроцессора — #else
289         Записывает в r значение v_.values[lane]
293 Возвращает r
```

<a id="sym-2099721"></a>

## simde_vgetq_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 302 · function

```
SIMDE_FUNCTION_ATTRIBUTES int8_t simde_vgetq_lane_s8(simde_int8x16_t v,const int lane)
```

Границы Ctags с фрагментами · строки 302–321

```
304 Объявляет — int8_t r;
306 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
307   Вызывает SIMDE_CONSTIFY_16_(vgetq_lane_s8, r, (HEDLEY_UNREACHABLE(), INT8_C(0)), lane, v)
308   Ветка препроцессора — #else
309     Объявляет — simde_int8x16_private v_ = simde_int8x16_to_private(v);
311     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
312       Объявляет — int r_;
313       Вызывает SIMDE_CONSTIFY_16_(wasm_i8x16_extract_lane, r_, (HEDLEY_UNREACHABLE(), INT8_C(0)), lane, v_.v128)
314       Записывает в r значение HEDLEY_STATIC_CAST(int8_t, r_)
315       Ветка препроцессора — #else
316         Записывает в r значение v_.values[lane]
320 Возвращает r
```

<a id="sym-2099722"></a>

## simde_vgetq_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 329 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_vgetq_lane_s16(simde_int16x8_t v,const int lane)
```

Границы Ctags с фрагментами · строки 329–348

```
331 Объявляет — int16_t r;
333 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
334   Вызывает SIMDE_CONSTIFY_8_(vgetq_lane_s16, r, (HEDLEY_UNREACHABLE(), INT16_C(0)), lane, v)
335   Ветка препроцессора — #else
336     Объявляет — simde_int16x8_private v_ = simde_int16x8_to_private(v);
338     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
339       Объявляет — int r_;
340       Вызывает SIMDE_CONSTIFY_8_(wasm_i16x8_extract_lane, r_, (HEDLEY_UNREACHABLE(), INT16_C(0)), lane, v_.v128)
341       Записывает в r значение HEDLEY_STATIC_CAST(int16_t, r_)
342       Ветка препроцессора — #else
343         Записывает в r значение v_.values[lane]
347 Возвращает r
```

<a id="sym-2099723"></a>

## simde_vgetq_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 356 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vgetq_lane_s32(simde_int32x4_t v,const int lane)
```

Границы Ctags с фрагментами · строки 356–375

```
358 Объявляет — int32_t r;
360 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
361   Вызывает SIMDE_CONSTIFY_4_(vgetq_lane_s32, r, (HEDLEY_UNREACHABLE(), INT32_C(0)), lane, v)
362   Ветка препроцессора — #else
363     Объявляет — simde_int32x4_private v_ = simde_int32x4_to_private(v);
365     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
366       Объявляет — int r_;
367       Вызывает SIMDE_CONSTIFY_4_(wasm_i32x4_extract_lane, r_, (HEDLEY_UNREACHABLE(), INT32_C(0)), lane, v_.v128)
368       Записывает в r значение HEDLEY_STATIC_CAST(int32_t, r_)
369       Ветка препроцессора — #else
370         Записывает в r значение v_.values[lane]
374 Возвращает r
```

<a id="sym-2099724"></a>

## simde_vgetq_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 383 · function

```
SIMDE_FUNCTION_ATTRIBUTES int64_t simde_vgetq_lane_s64(simde_int64x2_t v,const int lane)
```

Границы Ctags с фрагментами · строки 383–402

```
385 Объявляет — int64_t r;
387 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
388   Вызывает SIMDE_CONSTIFY_2_(vgetq_lane_s64, r, (HEDLEY_UNREACHABLE(), INT64_C(0)), lane, v)
389   Ветка препроцессора — #else
390     Объявляет — simde_int64x2_private v_ = simde_int64x2_to_private(v);
392     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
393       Объявляет — int64_t r_;
394       Вызывает SIMDE_CONSTIFY_2_(wasm_i64x2_extract_lane, r_, (HEDLEY_UNREACHABLE(), INT64_C(0)), lane, v_.v128)
395       Записывает в r значение HEDLEY_STATIC_CAST(int64_t, r_)
396       Ветка препроцессора — #else
397         Записывает в r значение v_.values[lane]
401 Возвращает r
```

<a id="sym-2099725"></a>

## simde_vgetq_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 410 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint8_t simde_vgetq_lane_u8(simde_uint8x16_t v,const int lane)
```

Границы Ctags с фрагментами · строки 410–429

```
412 Объявляет — uint8_t r;
414 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
415   Вызывает SIMDE_CONSTIFY_16_(vgetq_lane_u8, r, (HEDLEY_UNREACHABLE(), UINT8_C(0)), lane, v)
416   Ветка препроцессора — #else
417     Объявляет — simde_uint8x16_private v_ = simde_uint8x16_to_private(v);
419     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
420       Объявляет — int r_;
421       Вызывает SIMDE_CONSTIFY_16_(wasm_i8x16_extract_lane, r_, (HEDLEY_UNREACHABLE(), UINT8_C(0)), lane, v_.v128)
422       Записывает в r значение HEDLEY_STATIC_CAST(uint8_t, r_)
423       Ветка препроцессора — #else
424         Записывает в r значение v_.values[lane]
428 Возвращает r
```

<a id="sym-2099726"></a>

## simde_vgetq_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 437 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vgetq_lane_u16(simde_uint16x8_t v,const int lane)
```

Границы Ctags с фрагментами · строки 437–456

```
439 Объявляет — uint16_t r;
441 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
442   Вызывает SIMDE_CONSTIFY_8_(vgetq_lane_u16, r, (HEDLEY_UNREACHABLE(), UINT16_C(0)), lane, v)
443   Ветка препроцессора — #else
444     Объявляет — simde_uint16x8_private v_ = simde_uint16x8_to_private(v);
446     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
447       Объявляет — int r_;
448       Вызывает SIMDE_CONSTIFY_8_(wasm_i16x8_extract_lane, r_, (HEDLEY_UNREACHABLE(), UINT16_C(0)), lane, v_.v128)
449       Записывает в r значение HEDLEY_STATIC_CAST(uint16_t, r_)
450       Ветка препроцессора — #else
451         Записывает в r значение v_.values[lane]
455 Возвращает r
```

<a id="sym-2099727"></a>

## simde_vgetq_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 464 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vgetq_lane_u32(simde_uint32x4_t v,const int lane)
```

Границы Ctags с фрагментами · строки 464–483

```
466 Объявляет — uint32_t r;
468 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
469   Вызывает SIMDE_CONSTIFY_4_(vgetq_lane_u32, r, (HEDLEY_UNREACHABLE(), UINT32_C(0)), lane, v)
470   Ветка препроцессора — #else
471     Объявляет — simde_uint32x4_private v_ = simde_uint32x4_to_private(v);
473     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
474       Объявляет — int32_t r_;
475       Вызывает SIMDE_CONSTIFY_4_(wasm_i32x4_extract_lane, r_, (HEDLEY_UNREACHABLE(), UINT32_C(0)), lane, v_.v128)
476       Записывает в r значение HEDLEY_STATIC_CAST(uint32_t, r_)
477       Ветка препроцессора — #else
478         Записывает в r значение v_.values[lane]
482 Возвращает r
```

<a id="sym-2099728"></a>

## simde_vgetq_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/get_lane.h, строка 491 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint64_t simde_vgetq_lane_u64(simde_uint64x2_t v,const int lane)
```

Границы Ctags с фрагментами · строки 491–510

```
493 Объявляет — uint64_t r;
495 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
496   Вызывает SIMDE_CONSTIFY_2_(vgetq_lane_u64, r, (HEDLEY_UNREACHABLE(), UINT64_C(0)), lane, v)
497   Ветка препроцессора — #else
498     Объявляет — simde_uint64x2_private v_ = simde_uint64x2_to_private(v);
500     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
501       Объявляет — int64_t r_;
502       Вызывает SIMDE_CONSTIFY_2_(wasm_i64x2_extract_lane, r_, (HEDLEY_UNREACHABLE(), UINT64_C(0)), lane, v_.v128)
503       Записывает в r значение HEDLEY_STATIC_CAST(uint64_t, r_)
504       Ветка препроцессора — #else
505         Записывает в r значение v_.values[lane]
509 Возвращает r
```

<a id="sym-2099729"></a>

## simde_vget_low_f32

Source/ThirdParty/simde/include/simde/arm/neon/get_low.h, строка 39 · function

```
simde_vget_low_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 39–57

```
40 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
41   Возвращает vget_low_f32(a)
42   Ветка препроцессора — #else
43     Объявляет — simde_float32x2_private r_;
44     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
46     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
47       Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 0, 1)
48       Ветка препроцессора — #else
49         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
50         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
50         Фрагмент с неоднозначным синтаксисом — i++)
51         Записывает в r_.values[i] значение a_.values[i]
55     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2099730"></a>

## simde_vget_low_f64

Source/ThirdParty/simde/include/simde/arm/neon/get_low.h, строка 65 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vget_low_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 65–83

```
66 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
67   Возвращает vget_low_f64(a)
68   Ветка препроцессора — #else
69     Объявляет — simde_float64x1_private r_;
70     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
72     Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
73       Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 0)
74       Ветка препроцессора — #else
75         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
76         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
76         Фрагмент с неоднозначным синтаксисом — i++)
77         Записывает в r_.values[i] значение a_.values[i]
81     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2099731"></a>

## simde_vget_low_s8

Source/ThirdParty/simde/include/simde/arm/neon/get_low.h, строка 91 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vget_low_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 91–113

```
92 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
93   Возвращает vget_low_s8(a)
94   Ветка препроцессора — #else
95     Объявляет — simde_int8x8_private r_;
96     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
98     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
99       Записывает в r_.m64 значение _mm_movepi64_pi64(a_.m128i)
100       Ветка препроцессора — #else
101         Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
102           Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 0, 1, 2, 3, 4, 5, 6, 7)
103           Ветка препроцессора — #else
104             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
105             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
105             Фрагмент с неоднозначным синтаксисом — i++)
106             Записывает в r_.values[i] значение a_.values[i]
111     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2099732"></a>

## simde_vget_low_s16

Source/ThirdParty/simde/include/simde/arm/neon/get_low.h, строка 121 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vget_low_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 121–143

```
122 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
123   Возвращает vget_low_s16(a)
124   Ветка препроцессора — #else
125     Объявляет — simde_int16x4_private r_;
126     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
128     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
129       Записывает в r_.m64 значение _mm_movepi64_pi64(a_.m128i)
130       Ветка препроцессора — #else
131         Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
132           Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 0, 1, 2, 3)
133           Ветка препроцессора — #else
134             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
135             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
135             Фрагмент с неоднозначным синтаксисом — i++)
136             Записывает в r_.values[i] значение a_.values[i]
141     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2099733"></a>

## simde_vget_low_s32

Source/ThirdParty/simde/include/simde/arm/neon/get_low.h, строка 151 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vget_low_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 151–173

```
152 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
153   Возвращает vget_low_s32(a)
154   Ветка препроцессора — #else
155     Объявляет — simde_int32x2_private r_;
156     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
158     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
159       Записывает в r_.m64 значение _mm_movepi64_pi64(a_.m128i)
160       Ветка препроцессора — #else
161         Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
162           Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 0, 1)
163           Ветка препроцессора — #else
164             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
165             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
165             Фрагмент с неоднозначным синтаксисом — i++)
166             Записывает в r_.values[i] значение a_.values[i]
171     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2099734"></a>

## simde_vget_low_s64

Source/ThirdParty/simde/include/simde/arm/neon/get_low.h, строка 181 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vget_low_s64(simde_int64x2_t a)
```

AST с фрагментами · строки 181–203

```
182 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
183   Возвращает vget_low_s64(a)
184   Ветка препроцессора — #else
185     Объявляет — simde_int64x1_private r_;
186     Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(a);
188     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
189       Записывает в r_.m64 значение _mm_movepi64_pi64(a_.m128i)
190       Ветка препроцессора — #else
191         Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
192           Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 0)
193           Ветка препроцессора — #else
194             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
195             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
195             Фрагмент с неоднозначным синтаксисом — i++)
196             Записывает в r_.values[i] значение a_.values[i]
201     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2099735"></a>

## simde_vget_low_u8

Source/ThirdParty/simde/include/simde/arm/neon/get_low.h, строка 211 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vget_low_u8(simde_uint8x16_t a)
```

AST с фрагментами · строки 211–233

```
212 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
213   Возвращает vget_low_u8(a)
214   Ветка препроцессора — #else
215     Объявляет — simde_uint8x8_private r_;
216     Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(a);
218     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
219       Записывает в r_.m64 значение _mm_movepi64_pi64(a_.m128i)
220       Ветка препроцессора — #else
221         Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
222           Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 0, 1, 2, 3, 4, 5, 6, 7)
223           Ветка препроцессора — #else
224             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
225             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
225             Фрагмент с неоднозначным синтаксисом — i++)
226             Записывает в r_.values[i] значение a_.values[i]
231     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099736"></a>

## simde_vget_low_u16

Source/ThirdParty/simde/include/simde/arm/neon/get_low.h, строка 241 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vget_low_u16(simde_uint16x8_t a)
```

AST с фрагментами · строки 241–263

```
242 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
243   Возвращает vget_low_u16(a)
244   Ветка препроцессора — #else
245     Объявляет — simde_uint16x4_private r_;
246     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(a);
248     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
249       Записывает в r_.m64 значение _mm_movepi64_pi64(a_.m128i)
250       Ветка препроцессора — #else
251         Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
252           Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 0, 1, 2, 3)
253           Ветка препроцессора — #else
254             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
255             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
255             Фрагмент с неоднозначным синтаксисом — i++)
256             Записывает в r_.values[i] значение a_.values[i]
261     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099737"></a>

## simde_vget_low_u32

Source/ThirdParty/simde/include/simde/arm/neon/get_low.h, строка 271 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vget_low_u32(simde_uint32x4_t a)
```

AST с фрагментами · строки 271–293

```
272 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
273   Возвращает vget_low_u32(a)
274   Ветка препроцессора — #else
275     Объявляет — simde_uint32x2_private r_;
276     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(a);
278     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
279       Записывает в r_.m64 значение _mm_movepi64_pi64(a_.m128i)
280       Ветка препроцессора — #else
281         Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
282           Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 0, 1)
283           Ветка препроцессора — #else
284             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
285             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
285             Фрагмент с неоднозначным синтаксисом — i++)
286             Записывает в r_.values[i] значение a_.values[i]
291     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099738"></a>

## simde_vget_low_u64

Source/ThirdParty/simde/include/simde/arm/neon/get_low.h, строка 301 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vget_low_u64(simde_uint64x2_t a)
```

AST с фрагментами · строки 301–323

```
302 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
303   Возвращает vget_low_u64(a)
304   Ветка препроцессора — #else
305     Объявляет — simde_uint64x1_private r_;
306     Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(a);
308     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE) && defined(SIMDE_X86_MMX_NATIVE)
309       Записывает в r_.m64 значение _mm_movepi64_pi64(a_.m128i)
310       Ветка препроцессора — #else
311         Ветка препроцессора — #if HEDLEY_HAS_BUILTIN(__builtin_shufflevector)
312           Записывает в r_.values значение __builtin_shufflevector(a_.values, a_.values, 0)
313           Ветка препроцессора — #else
314             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
315             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
315             Фрагмент с неоднозначным синтаксисом — i++)
316             Записывает в r_.values[i] значение a_.values[i]
321     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099739"></a>

## simde_vhadd_s8

Source/ThirdParty/simde/include/simde/arm/neon/hadd.h, строка 46 · function

```
simde_vhadd_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST · строки 46–52

```
47 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
48   Возвращает vhadd_s8(a, b)
49   Ветка препроцессора — #else
50     Возвращает simde_vmovn_s16(simde_vshrq_n_s16(simde_vaddl_s8(a, b), 1))
```

<a id="sym-2099740"></a>

## simde_vhadd_s16

Source/ThirdParty/simde/include/simde/arm/neon/hadd.h, строка 60 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vhadd_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST · строки 60–66

```
61 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
62   Возвращает vhadd_s16(a, b)
63   Ветка препроцессора — #else
64     Возвращает simde_vmovn_s32(simde_vshrq_n_s32(simde_vaddl_s16(a, b), 1))
```

<a id="sym-2099741"></a>

## simde_vhadd_s32

Source/ThirdParty/simde/include/simde/arm/neon/hadd.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vhadd_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST · строки 74–80

```
75 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
76   Возвращает vhadd_s32(a, b)
77   Ветка препроцессора — #else
78     Возвращает simde_vmovn_s64(simde_vshrq_n_s64(simde_vaddl_s32(a, b), 1))
```

<a id="sym-2099742"></a>

## simde_vhadd_u8

Source/ThirdParty/simde/include/simde/arm/neon/hadd.h, строка 88 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vhadd_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST · строки 88–94

```
89 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
90   Возвращает vhadd_u8(a, b)
91   Ветка препроцессора — #else
92     Возвращает simde_vmovn_u16(simde_vshrq_n_u16(simde_vaddl_u8(a, b), 1))
```

<a id="sym-2099743"></a>

## simde_vhadd_u16

Source/ThirdParty/simde/include/simde/arm/neon/hadd.h, строка 102 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vhadd_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST · строки 102–108

```
103 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
104   Возвращает vhadd_u16(a, b)
105   Ветка препроцессора — #else
106     Возвращает simde_vmovn_u32(simde_vshrq_n_u32(simde_vaddl_u16(a, b), 1))
```

<a id="sym-2099744"></a>

## simde_vhadd_u32

Source/ThirdParty/simde/include/simde/arm/neon/hadd.h, строка 116 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vhadd_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST · строки 116–122

```
117 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
118   Возвращает vhadd_u32(a, b)
119   Ветка препроцессора — #else
120     Возвращает simde_vmovn_u64(simde_vshrq_n_u64(simde_vaddl_u32(a, b), 1))
```

<a id="sym-2099745"></a>

## simde_vhaddq_s8

Source/ThirdParty/simde/include/simde/arm/neon/hadd.h, строка 130 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vhaddq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 130–150

```
131 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
132   Возвращает vhaddq_s8(a, b)
133   Ветка препроцессора — #else
134     Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
139     Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
140       Записывает в r_.m128i значение _mm256_cvtepi16_epi8(_mm256_srai_epi16(_mm256_add_epi16(_mm256_cvtepi8_epi16(a_.m128i), _mm256_cvtepi8_epi16(b_.m128i)), 1))
141       Ветка препроцессора — #else
142         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
143         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
143         Фрагмент с неоднозначным синтаксисом — i++)
144         Операция — r_.values[i] = HEDLEY_STATIC_CAST(int8_t, (HEDLEY_STATIC_CAST(int16_t, a_.values[i]) + HEDLEY_STATIC_CAST(int16_t, b_.values[i])) >> 1
148     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2099746"></a>

## simde_vhaddq_s16

Source/ThirdParty/simde/include/simde/arm/neon/hadd.h, строка 158 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vhaddq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 158–178

```
159 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
160   Возвращает vhaddq_s16(a, b)
161   Ветка препроцессора — #else
162     Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
167     Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
168       Записывает в r_.m128i значение _mm256_cvtepi32_epi16(_mm256_srai_epi32(_mm256_add_epi32(_mm256_cvtepi16_epi32(a_.m128i), _mm256_cvtepi16_epi32(b_.m128i)), 1))
169       Ветка препроцессора — #else
170         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
171         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
171         Фрагмент с неоднозначным синтаксисом — i++)
172         Операция — r_.values[i] = HEDLEY_STATIC_CAST(int16_t, (HEDLEY_STATIC_CAST(int32_t, a_.values[i]) + HEDLEY_STATIC_CAST(int32_t, b_.values[i])) >> 1
176     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2099747"></a>

## simde_vhaddq_s32

Source/ThirdParty/simde/include/simde/arm/neon/hadd.h, строка 186 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vhaddq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 186–206

```
187 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
188   Возвращает vhaddq_s32(a, b)
189   Ветка препроцессора — #else
190     Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
195     Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
196       Записывает в r_.m128i значение _mm256_cvtepi64_epi32(_mm256_srai_epi64(_mm256_add_epi64(_mm256_cvtepi32_epi64(a_.m128i), _mm256_cvtepi32_epi64(b_.m128i)), 1))
197       Ветка препроцессора — #else
198         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
199         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
199         Фрагмент с неоднозначным синтаксисом — i++)
200         Операция — r_.values[i] = HEDLEY_STATIC_CAST(int32_t, (HEDLEY_STATIC_CAST(int64_t, a_.values[i]) + HEDLEY_STATIC_CAST(int64_t, b_.values[i])) >> 1
204     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099748"></a>

## simde_vhaddq_u8

Source/ThirdParty/simde/include/simde/arm/neon/hadd.h, строка 214 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vhaddq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 214–245

```
215 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
216   Возвращает vhaddq_u8(a, b)
217   Ветка препроцессора — #else
218     Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
223     Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
224       Записывает в r_.m128i значение _mm256_cvtepi16_epi8(_mm256_srli_epi16(_mm256_add_epi16(_mm256_cvtepu8_epi16(a_.m128i), _mm256_cvtepu8_epi16(b_.m128i)), 1))
225       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
226         Объявляет — v128_t lo = wasm_u16x8_shr(wasm_i16x8_add(wasm_u16x8_extend_low_u8x16(a_.v128), wasm_u16x8_extend_low_u8x16(b_.v128)), 1);
230         Объявляет — v128_t hi = wasm_u16x8_shr(wasm_i16x8_add(wasm_u16x8_extend_high_u8x16(a_.v128), wasm_u16x8_extend_high_u8x16(b_.v128)), 1);
234         Записывает в r_.v128 значение wasm_i8x16_shuffle(lo, hi, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30)
236         Ветка препроцессора — #else
237           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
238           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
238           Фрагмент с неоднозначным синтаксисом — i++)
239           Операция — r_.values[i] = HEDLEY_STATIC_CAST(uint8_t, (HEDLEY_STATIC_CAST(uint16_t, a_.values[i]) + HEDLEY_STATIC_CAST(uint16_t, b_.values[i])) >> 1
243     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099749"></a>

## simde_vhaddq_u16

Source/ThirdParty/simde/include/simde/arm/neon/hadd.h, строка 253 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vhaddq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 253–273

```
254 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
255   Возвращает vhaddq_u16(a, b)
256   Ветка препроцессора — #else
257     Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
262     Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
263       Записывает в r_.m128i значение _mm256_cvtepi32_epi16(_mm256_srli_epi32(_mm256_add_epi32(_mm256_cvtepu16_epi32(a_.m128i), _mm256_cvtepu16_epi32(b_.m128i)), 1))
264       Ветка препроцессора — #else
265         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
266         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
266         Фрагмент с неоднозначным синтаксисом — i++)
267         Операция — r_.values[i] = HEDLEY_STATIC_CAST(uint16_t, (HEDLEY_STATIC_CAST(uint32_t, a_.values[i]) + HEDLEY_STATIC_CAST(uint32_t, b_.values[i])) >> 1
271     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099750"></a>

## simde_vhaddq_u32

Source/ThirdParty/simde/include/simde/arm/neon/hadd.h, строка 281 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vhaddq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 281–301

```
282 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
283   Возвращает vhaddq_u32(a, b)
284   Ветка препроцессора — #else
285     Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
290     Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
291       Записывает в r_.m128i значение _mm256_cvtepi64_epi32(_mm256_srli_epi64(_mm256_add_epi64(_mm256_cvtepu32_epi64(a_.m128i), _mm256_cvtepu32_epi64(b_.m128i)), 1))
292       Ветка препроцессора — #else
293         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
294         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
294         Фрагмент с неоднозначным синтаксисом — i++)
295         Операция — r_.values[i] = HEDLEY_STATIC_CAST(uint32_t, (HEDLEY_STATIC_CAST(uint64_t, a_.values[i]) + HEDLEY_STATIC_CAST(uint64_t, b_.values[i])) >> 1
299     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099751"></a>

## simde_vhsub_s8

Source/ThirdParty/simde/include/simde/arm/neon/hsub.h, строка 46 · function

```
simde_vhsub_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST · строки 46–52

```
47 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
48   Возвращает vhsub_s8(a, b)
49   Ветка препроцессора — #else
50     Возвращает simde_vmovn_s16(simde_vshrq_n_s16(simde_vsubl_s8(a, b), 1))
```

<a id="sym-2099752"></a>

## simde_vhsub_s16

Source/ThirdParty/simde/include/simde/arm/neon/hsub.h, строка 60 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vhsub_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST · строки 60–66

```
61 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
62   Возвращает vhsub_s16(a, b)
63   Ветка препроцессора — #else
64     Возвращает simde_vmovn_s32(simde_vshrq_n_s32(simde_vsubl_s16(a, b), 1))
```

<a id="sym-2099753"></a>

## simde_vhsub_s32

Source/ThirdParty/simde/include/simde/arm/neon/hsub.h, строка 74 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vhsub_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST · строки 74–80

```
75 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
76   Возвращает vhsub_s32(a, b)
77   Ветка препроцессора — #else
78     Возвращает simde_vmovn_s64(simde_vshrq_n_s64(simde_vsubl_s32(a, b), 1))
```

<a id="sym-2099754"></a>

## simde_vhsub_u8

Source/ThirdParty/simde/include/simde/arm/neon/hsub.h, строка 88 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vhsub_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST · строки 88–94

```
89 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
90   Возвращает vhsub_u8(a, b)
91   Ветка препроцессора — #else
92     Возвращает simde_vmovn_u16(simde_vshrq_n_u16(simde_vsubl_u8(a, b), 1))
```

<a id="sym-2099755"></a>

## simde_vhsub_u16

Source/ThirdParty/simde/include/simde/arm/neon/hsub.h, строка 102 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vhsub_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST · строки 102–108

```
103 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
104   Возвращает vhsub_u16(a, b)
105   Ветка препроцессора — #else
106     Возвращает simde_vmovn_u32(simde_vshrq_n_u32(simde_vsubl_u16(a, b), 1))
```

<a id="sym-2099756"></a>

## simde_vhsub_u32

Source/ThirdParty/simde/include/simde/arm/neon/hsub.h, строка 116 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vhsub_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST · строки 116–122

```
117 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
118   Возвращает vhsub_u32(a, b)
119   Ветка препроцессора — #else
120     Возвращает simde_vmovn_u64(simde_vshrq_n_u64(simde_vsubl_u32(a, b), 1))
```

<a id="sym-2099757"></a>

## simde_vhsubq_s8

Source/ThirdParty/simde/include/simde/arm/neon/hsub.h, строка 130 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vhsubq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST с фрагментами · строки 130–150

```
131 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
132   Возвращает vhsubq_s8(a, b)
133   Ветка препроцессора — #else
134     Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
139     Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
140       Записывает в r_.m128i значение _mm256_cvtepi16_epi8(_mm256_srai_epi16(_mm256_sub_epi16(_mm256_cvtepi8_epi16(a_.m128i), _mm256_cvtepi8_epi16(b_.m128i)), 1))
141       Ветка препроцессора — #else
142         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
143         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
143         Фрагмент с неоднозначным синтаксисом — i++)
144         Операция — r_.values[i] = HEDLEY_STATIC_CAST(int8_t, (HEDLEY_STATIC_CAST(int16_t, a_.values[i]) - HEDLEY_STATIC_CAST(int16_t, b_.values[i])) >> 1
148     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2099758"></a>

## simde_vhsubq_s16

Source/ThirdParty/simde/include/simde/arm/neon/hsub.h, строка 158 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vhsubq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST с фрагментами · строки 158–178

```
159 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
160   Возвращает vhsubq_s16(a, b)
161   Ветка препроцессора — #else
162     Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
167     Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
168       Записывает в r_.m128i значение _mm256_cvtepi32_epi16(_mm256_srai_epi32(_mm256_sub_epi32(_mm256_cvtepi16_epi32(a_.m128i), _mm256_cvtepi16_epi32(b_.m128i)), 1))
169       Ветка препроцессора — #else
170         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
171         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
171         Фрагмент с неоднозначным синтаксисом — i++)
172         Операция — r_.values[i] = HEDLEY_STATIC_CAST(int16_t, (HEDLEY_STATIC_CAST(int32_t, a_.values[i]) - HEDLEY_STATIC_CAST(int32_t, b_.values[i])) >> 1
176     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2099759"></a>

## simde_vhsubq_s32

Source/ThirdParty/simde/include/simde/arm/neon/hsub.h, строка 186 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vhsubq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST с фрагментами · строки 186–206

```
187 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
188   Возвращает vhsubq_s32(a, b)
189   Ветка препроцессора — #else
190     Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
195     Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
196       Записывает в r_.m128i значение _mm256_cvtepi64_epi32(_mm256_srai_epi64(_mm256_sub_epi64(_mm256_cvtepi32_epi64(a_.m128i), _mm256_cvtepi32_epi64(b_.m128i)), 1))
197       Ветка препроцессора — #else
198         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
199         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
199         Фрагмент с неоднозначным синтаксисом — i++)
200         Операция — r_.values[i] = HEDLEY_STATIC_CAST(int32_t, (HEDLEY_STATIC_CAST(int64_t, a_.values[i]) - HEDLEY_STATIC_CAST(int64_t, b_.values[i])) >> 1
204     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099760"></a>

## simde_vhsubq_u8

Source/ThirdParty/simde/include/simde/arm/neon/hsub.h, строка 214 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vhsubq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST с фрагментами · строки 214–245

```
215 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
216   Возвращает vhsubq_u8(a, b)
217   Ветка препроцессора — #else
218     Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
223     Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE) && defined(SIMDE_X86_AVX512BW_NATIVE)
224       Записывает в r_.m128i значение _mm256_cvtepi16_epi8(_mm256_srli_epi16(_mm256_sub_epi16(_mm256_cvtepu8_epi16(a_.m128i), _mm256_cvtepu8_epi16(b_.m128i)), 1))
225       Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
226         Объявляет — v128_t lo = wasm_u16x8_shr(wasm_i16x8_sub(wasm_u16x8_extend_low_u8x16(a_.v128), wasm_u16x8_extend_low_u8x16(b_.v128)), 1);
230         Объявляет — v128_t hi = wasm_u16x8_shr(wasm_i16x8_sub(wasm_u16x8_extend_high_u8x16(a_.v128), wasm_u16x8_extend_high_u8x16(b_.v128)), 1);
234         Записывает в r_.v128 значение wasm_i8x16_shuffle(lo, hi, 0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30)
236         Ветка препроцессора — #else
237           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
238           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
238           Фрагмент с неоднозначным синтаксисом — i++)
239           Операция — r_.values[i] = HEDLEY_STATIC_CAST(uint8_t, (HEDLEY_STATIC_CAST(uint16_t, a_.values[i]) - HEDLEY_STATIC_CAST(uint16_t, b_.values[i])) >> 1
243     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099761"></a>

## simde_vhsubq_u16

Source/ThirdParty/simde/include/simde/arm/neon/hsub.h, строка 253 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vhsubq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST с фрагментами · строки 253–273

```
254 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
255   Возвращает vhsubq_u16(a, b)
256   Ветка препроцессора — #else
257     Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
262     Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
263       Записывает в r_.m128i значение _mm256_cvtepi32_epi16(_mm256_srli_epi32(_mm256_sub_epi32(_mm256_cvtepu16_epi32(a_.m128i), _mm256_cvtepu16_epi32(b_.m128i)), 1))
264       Ветка препроцессора — #else
265         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
266         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
266         Фрагмент с неоднозначным синтаксисом — i++)
267         Операция — r_.values[i] = HEDLEY_STATIC_CAST(uint16_t, (HEDLEY_STATIC_CAST(uint32_t, a_.values[i]) - HEDLEY_STATIC_CAST(uint32_t, b_.values[i])) >> 1
271     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099762"></a>

## simde_vhsubq_u32

Source/ThirdParty/simde/include/simde/arm/neon/hsub.h, строка 281 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vhsubq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST с фрагментами · строки 281–301

```
282 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
283   Возвращает vhsubq_u32(a, b)
284   Ветка препроцессора — #else
285     Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
290     Ветка препроцессора — #if defined(SIMDE_X86_AVX512VL_NATIVE)
291       Записывает в r_.m128i значение _mm256_cvtepi64_epi32(_mm256_srli_epi64(_mm256_sub_epi64(_mm256_cvtepu32_epi64(a_.m128i), _mm256_cvtepu32_epi64(b_.m128i)), 1))
292       Ветка препроцессора — #else
293         Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
294         Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
294         Фрагмент с неоднозначным синтаксисом — i++)
295         Операция — r_.values[i] = HEDLEY_STATIC_CAST(uint32_t, (HEDLEY_STATIC_CAST(uint64_t, a_.values[i]) - HEDLEY_STATIC_CAST(uint64_t, b_.values[i])) >> 1
299     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099763"></a>

## simde_vld1_f16

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 40 · function

```
simde_vld1_f16(simde_float16 const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 40–48

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
42   Возвращает vld1_f16(ptr)
43   Ветка препроцессора — #else
44     Объявляет — simde_float16x4_private r_;
45     Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
46     Возвращает simde_float16x4_from_private(r_)
```

<a id="sym-2099764"></a>

## simde_vld1_f32

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 56 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vld1_f32(simde_float32 const ptr[HEDLEY_ARRAY_PARAM (2)])
```

AST · строки 56–64

```
57 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
58   Возвращает vld1_f32(ptr)
59   Ветка препроцессора — #else
60     Объявляет — simde_float32x2_private r_;
61     Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
62     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2099765"></a>

## simde_vld1_f64

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 72 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vld1_f64(simde_float64 const ptr[HEDLEY_ARRAY_PARAM (1)])
```

AST · строки 72–80

```
73 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
74   Возвращает vld1_f64(ptr)
75   Ветка препроцессора — #else
76     Объявляет — simde_float64x1_private r_;
77     Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
78     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2099766"></a>

## simde_vld1_s8

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 88 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vld1_s8(int8_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 88–96

```
89 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
90   Возвращает vld1_s8(ptr)
91   Ветка препроцессора — #else
92     Объявляет — simde_int8x8_private r_;
93     Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
94     Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2099767"></a>

## simde_vld1_s16

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 104 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vld1_s16(int16_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 104–112

```
105 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
106   Возвращает vld1_s16(ptr)
107   Ветка препроцессора — #else
108     Объявляет — simde_int16x4_private r_;
109     Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
110     Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2099768"></a>

## simde_vld1_s32

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 120 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vld1_s32(int32_t const ptr[HEDLEY_ARRAY_PARAM (2)])
```

AST · строки 120–128

```
121 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
122   Возвращает vld1_s32(ptr)
123   Ветка препроцессора — #else
124     Объявляет — simde_int32x2_private r_;
125     Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
126     Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2099769"></a>

## simde_vld1_s64

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 136 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vld1_s64(int64_t const ptr[HEDLEY_ARRAY_PARAM (1)])
```

AST · строки 136–144

```
137 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
138   Возвращает vld1_s64(ptr)
139   Ветка препроцессора — #else
140     Объявляет — simde_int64x1_private r_;
141     Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
142     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2099770"></a>

## simde_vld1_u8

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 152 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vld1_u8(uint8_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 152–160

```
153 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
154   Возвращает vld1_u8(ptr)
155   Ветка препроцессора — #else
156     Объявляет — simde_uint8x8_private r_;
157     Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
158     Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099771"></a>

## simde_vld1_u16

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 168 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vld1_u16(uint16_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 168–176

```
169 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
170   Возвращает vld1_u16(ptr)
171   Ветка препроцессора — #else
172     Объявляет — simde_uint16x4_private r_;
173     Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
174     Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099772"></a>

## simde_vld1_u32

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 184 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vld1_u32(uint32_t const ptr[HEDLEY_ARRAY_PARAM (2)])
```

AST · строки 184–192

```
185 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
186   Возвращает vld1_u32(ptr)
187   Ветка препроцессора — #else
188     Объявляет — simde_uint32x2_private r_;
189     Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
190     Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099773"></a>

## simde_vld1_u64

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 200 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vld1_u64(uint64_t const ptr[HEDLEY_ARRAY_PARAM (1)])
```

AST · строки 200–208

```
201 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
202   Возвращает vld1_u64(ptr)
203   Ветка препроцессора — #else
204     Объявляет — simde_uint64x1_private r_;
205     Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
206     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099774"></a>

## simde_vld1q_f16

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 216 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float16x8_t simde_vld1q_f16(simde_float16 const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 216–228

```
217 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE) && defined(SIMDE_ARM_NEON_FP16)
218   Возвращает vld1q_f16(ptr)
219   Ветка препроцессора — #else
220     Объявляет — simde_float16x8_private r_;
221     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
222       Записывает в r_.v128 значение wasm_v128_load(ptr)
223       Ветка препроцессора — #else
224         Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
226     Возвращает simde_float16x8_from_private(r_)
```

<a id="sym-2099775"></a>

## simde_vld1q_f32

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 236 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vld1q_f32(simde_float32 const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 236–248

```
237 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
238   Возвращает vld1q_f32(ptr)
239   Ветка препроцессора — #else
240     Объявляет — simde_float32x4_private r_;
241     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
242       Записывает в r_.v128 значение wasm_v128_load(ptr)
243       Ветка препроцессора — #else
244         Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
246     Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2099776"></a>

## simde_vld1q_f64

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 256 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vld1q_f64(simde_float64 const ptr[HEDLEY_ARRAY_PARAM (2)])
```

AST · строки 256–268

```
257 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
258   Возвращает vld1q_f64(ptr)
259   Ветка препроцессора — #else
260     Объявляет — simde_float64x2_private r_;
261     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
262       Записывает в r_.v128 значение wasm_v128_load(ptr)
263       Ветка препроцессора — #else
264         Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
266     Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2099777"></a>

## simde_vld1q_s8

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 276 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vld1q_s8(int8_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 276–288

```
277 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
278   Возвращает vld1q_s8(ptr)
279   Ветка препроцессора — #else
280     Объявляет — simde_int8x16_private r_;
281     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
282       Записывает в r_.v128 значение wasm_v128_load(ptr)
283       Ветка препроцессора — #else
284         Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
286     Возвращает simde_int8x16_from_private(r_)
```

<a id="sym-2099778"></a>

## simde_vld1q_s16

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 296 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vld1q_s16(int16_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 296–308

```
297 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
298   Возвращает vld1q_s16(ptr)
299   Ветка препроцессора — #else
300     Объявляет — simde_int16x8_private r_;
301     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
302       Записывает в r_.v128 значение wasm_v128_load(ptr)
303       Ветка препроцессора — #else
304         Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
306     Возвращает simde_int16x8_from_private(r_)
```

<a id="sym-2099779"></a>

## simde_vld1q_s32

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 316 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vld1q_s32(int32_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 316–328

```
317 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
318   Возвращает vld1q_s32(ptr)
319   Ветка препроцессора — #else
320     Объявляет — simde_int32x4_private r_;
321     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
322       Записывает в r_.v128 значение wasm_v128_load(ptr)
323       Ветка препроцессора — #else
324         Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
326     Возвращает simde_int32x4_from_private(r_)
```

<a id="sym-2099780"></a>

## simde_vld1q_s64

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 336 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vld1q_s64(int64_t const ptr[HEDLEY_ARRAY_PARAM (2)])
```

AST · строки 336–348

```
337 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
338   Возвращает vld1q_s64(ptr)
339   Ветка препроцессора — #else
340     Объявляет — simde_int64x2_private r_;
341     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
342       Записывает в r_.v128 значение wasm_v128_load(ptr)
343       Ветка препроцессора — #else
344         Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
346     Возвращает simde_int64x2_from_private(r_)
```

<a id="sym-2099781"></a>

## simde_vld1q_u8

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 356 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vld1q_u8(uint8_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 356–368

```
357 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
358   Возвращает vld1q_u8(ptr)
359   Ветка препроцессора — #else
360     Объявляет — simde_uint8x16_private r_;
361     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
362       Записывает в r_.v128 значение wasm_v128_load(ptr)
363       Ветка препроцессора — #else
364         Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
366     Возвращает simde_uint8x16_from_private(r_)
```

<a id="sym-2099782"></a>

## simde_vld1q_u16

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 376 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vld1q_u16(uint16_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 376–388

```
377 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
378   Возвращает vld1q_u16(ptr)
379   Ветка препроцессора — #else
380     Объявляет — simde_uint16x8_private r_;
381     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
382       Записывает в r_.v128 значение wasm_v128_load(ptr)
383       Ветка препроцессора — #else
384         Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
386     Возвращает simde_uint16x8_from_private(r_)
```

<a id="sym-2099783"></a>

## simde_vld1q_u32

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 396 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vld1q_u32(uint32_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 396–408

```
397 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
398   Возвращает vld1q_u32(ptr)
399   Ветка препроцессора — #else
400     Объявляет — simde_uint32x4_private r_;
401     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
402       Записывает в r_.v128 значение wasm_v128_load(ptr)
403       Ветка препроцессора — #else
404         Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
406     Возвращает simde_uint32x4_from_private(r_)
```

<a id="sym-2099784"></a>

## simde_vld1q_u64

Source/ThirdParty/simde/include/simde/arm/neon/ld1.h, строка 416 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vld1q_u64(uint64_t const ptr[HEDLEY_ARRAY_PARAM (2)])
```

AST · строки 416–428

```
417 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
418   Возвращает vld1q_u64(ptr)
419   Ветка препроцессора — #else
420     Объявляет — simde_uint64x2_private r_;
421     Ветка препроцессора — #if defined(SIMDE_WASM_SIMD128_NATIVE)
422       Записывает в r_.v128 значение wasm_v128_load(ptr)
423       Ветка препроцессора — #else
424         Вызывает simde_memcpy(&r_, ptr, sizeof(r_))
426     Возвращает simde_uint64x2_from_private(r_)
```

<a id="sym-2099785"></a>

## simde_vld1_dup_f32

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 40 · function

```
simde_vld1_dup_f32(simde_float32 const * ptr)
```

AST · строки 40–46

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
42   Возвращает vld1_dup_f32(ptr)
43   Ветка препроцессора — #else
44     Возвращает simde_vdup_n_f32(*ptr)
```

<a id="sym-2099786"></a>

## simde_vld1_dup_f64

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 54 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vld1_dup_f64(simde_float64 const * ptr)
```

AST с фрагментами · строки 54–62

```
55 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
56   Возвращает vld1_dup_f64(ptr)
57   Ветка препроцессора — #elif defined(SIMDE_ARM_NEON_A32V7_NATIVE)
58     Возвращает simde_vreinterpret_f64_s64(vld1_dup_s64(HEDLEY_REINTERPRET_CAST(int64_t const*, ptr)))
59     Ветка препроцессора — #else
60       Возвращает simde_vdup_n_f64(*ptr)
```

<a id="sym-2099787"></a>

## simde_vld1_dup_s8

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vld1_dup_s8(int8_t const * ptr)
```

AST · строки 70–76

```
71 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
72   Возвращает vld1_dup_s8(ptr)
73   Ветка препроцессора — #else
74     Возвращает simde_vdup_n_s8(*ptr)
```

<a id="sym-2099788"></a>

## simde_vld1_dup_s16

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vld1_dup_s16(int16_t const * ptr)
```

AST · строки 84–90

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
86   Возвращает vld1_dup_s16(ptr)
87   Ветка препроцессора — #else
88     Возвращает simde_vdup_n_s16(*ptr)
```

<a id="sym-2099789"></a>

## simde_vld1_dup_s32

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 98 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vld1_dup_s32(int32_t const * ptr)
```

AST · строки 98–104

```
99 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
100   Возвращает vld1_dup_s32(ptr)
101   Ветка препроцессора — #else
102     Возвращает simde_vdup_n_s32(*ptr)
```

<a id="sym-2099790"></a>

## simde_vld1_dup_s64

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vld1_dup_s64(int64_t const * ptr)
```

AST · строки 112–118

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
114   Возвращает vld1_dup_s64(ptr)
115   Ветка препроцессора — #else
116     Возвращает simde_vdup_n_s64(*ptr)
```

<a id="sym-2099791"></a>

## simde_vld1_dup_u8

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 126 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vld1_dup_u8(uint8_t const * ptr)
```

AST · строки 126–132

```
127 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
128   Возвращает vld1_dup_u8(ptr)
129   Ветка препроцессора — #else
130     Возвращает simde_vdup_n_u8(*ptr)
```

<a id="sym-2099792"></a>

## simde_vld1_dup_u16

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 140 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vld1_dup_u16(uint16_t const * ptr)
```

AST · строки 140–146

```
141 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
142   Возвращает vld1_dup_u16(ptr)
143   Ветка препроцессора — #else
144     Возвращает simde_vdup_n_u16(*ptr)
```

<a id="sym-2099793"></a>

## simde_vld1_dup_u32

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 154 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vld1_dup_u32(uint32_t const * ptr)
```

AST · строки 154–160

```
155 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
156   Возвращает vld1_dup_u32(ptr)
157   Ветка препроцессора — #else
158     Возвращает simde_vdup_n_u32(*ptr)
```

<a id="sym-2099794"></a>

## simde_vld1_dup_u64

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 168 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vld1_dup_u64(uint64_t const * ptr)
```

AST · строки 168–174

```
169 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
170   Возвращает vld1_dup_u64(ptr)
171   Ветка препроцессора — #else
172     Возвращает simde_vdup_n_u64(*ptr)
```

<a id="sym-2099795"></a>

## simde_vld1q_dup_f32

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 182 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vld1q_dup_f32(simde_float32 const * ptr)
```

AST · строки 182–200

```
183 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
184   Возвращает vld1q_dup_f32(ptr)
185   Ветка препроцессора — #elif \
186     Операция — defined(SIMDE_X86_SSE_NATIVE) || \ defined(SIMDE_WASM_SIMD128_NATIVE)
188     Объявляет — simde_float32x4_private r_;
190     Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
191       Записывает в r_.m128 значение _mm_load_ps1(ptr)
192       Ветка препроцессора — #else
193         Записывает в r_.v128 значение wasm_v128_load32_splat(ptr)
196     Возвращает simde_float32x4_from_private(r_)
197     Ветка препроцессора — #else
198       Возвращает simde_vdupq_n_f32(*ptr)
```

<a id="sym-2099796"></a>

## simde_vld1q_dup_f64

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 208 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vld1q_dup_f64(simde_float64 const * ptr)
```

AST · строки 208–214

```
209 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
210   Возвращает vld1q_dup_f64(ptr)
211   Ветка препроцессора — #else
212     Возвращает simde_vdupq_n_f64(*ptr)
```

<a id="sym-2099797"></a>

## simde_vld1q_dup_s8

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 222 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vld1q_dup_s8(int8_t const * ptr)
```

AST · строки 222–234

```
223 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
224   Возвращает vld1q_dup_s8(ptr)
225   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
226     Объявляет — simde_int8x16_private r_;
228     Записывает в r_.v128 значение wasm_v128_load8_splat(ptr)
230     Возвращает simde_int8x16_from_private(r_)
231     Ветка препроцессора — #else
232       Возвращает simde_vdupq_n_s8(*ptr)
```

<a id="sym-2099798"></a>

## simde_vld1q_dup_s16

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 242 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vld1q_dup_s16(int16_t const * ptr)
```

AST · строки 242–254

```
243 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
244   Возвращает vld1q_dup_s16(ptr)
245   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
246     Объявляет — simde_int16x8_private r_;
248     Записывает в r_.v128 значение wasm_v128_load16_splat(ptr)
250     Возвращает simde_int16x8_from_private(r_)
251     Ветка препроцессора — #else
252       Возвращает simde_vdupq_n_s16(*ptr)
```

<a id="sym-2099799"></a>

## simde_vld1q_dup_s32

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 262 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vld1q_dup_s32(int32_t const * ptr)
```

AST с фрагментами · строки 262–280

```
263 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
264   Возвращает vld1q_dup_s32(ptr)
265   Ветка препроцессора — #elif \
266     Операция — defined(SIMDE_X86_SSE2_NATIVE) || \ defined(SIMDE_WASM_SIMD128_NATIVE)
268     Объявляет — simde_int32x4_private r_;
270     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
271       Записывает в r_.m128i значение _mm_castps_si128(_mm_load_ps1(HEDLEY_REINTERPRET_CAST(float const *, ptr)))
272       Ветка препроцессора — #else
273         Записывает в r_.v128 значение wasm_v128_load32_splat(ptr)
276     Возвращает simde_int32x4_from_private(r_)
277     Ветка препроцессора — #else
278       Возвращает simde_vdupq_n_s32(*ptr)
```

<a id="sym-2099800"></a>

## simde_vld1q_dup_s64

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 288 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vld1q_dup_s64(int64_t const * ptr)
```

AST · строки 288–306

```
289 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
290   Возвращает vld1q_dup_s64(ptr)
291   Ветка препроцессора — #elif \
292     Операция — defined(SIMDE_X86_SSE2_NATIVE) || \ defined(SIMDE_WASM_SIMD128_NATIVE)
294     Объявляет — simde_int64x2_private r_;
296     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
297       Записывает в r_.m128i значение _mm_set1_epi64x(*ptr)
298       Ветка препроцессора — #else
299         Записывает в r_.v128 значение wasm_v128_load64_splat(ptr)
302     Возвращает simde_int64x2_from_private(r_)
303     Ветка препроцессора — #else
304       Возвращает simde_vdupq_n_s64(*ptr)
```

<a id="sym-2099801"></a>

## simde_vld1q_dup_u8

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 314 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vld1q_dup_u8(uint8_t const * ptr)
```

AST · строки 314–326

```
315 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
316   Возвращает vld1q_dup_u8(ptr)
317   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
318     Объявляет — simde_uint8x16_private r_;
320     Записывает в r_.v128 значение wasm_v128_load8_splat(ptr)
322     Возвращает simde_uint8x16_from_private(r_)
323     Ветка препроцессора — #else
324       Возвращает simde_vdupq_n_u8(*ptr)
```

<a id="sym-2099802"></a>

## simde_vld1q_dup_u16

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 334 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vld1q_dup_u16(uint16_t const * ptr)
```

AST · строки 334–346

```
335 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
336   Возвращает vld1q_dup_u16(ptr)
337   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
338     Объявляет — simde_uint16x8_private r_;
340     Записывает в r_.v128 значение wasm_v128_load16_splat(ptr)
342     Возвращает simde_uint16x8_from_private(r_)
343     Ветка препроцессора — #else
344       Возвращает simde_vdupq_n_u16(*ptr)
```

<a id="sym-2099803"></a>

## simde_vld1q_dup_u32

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 354 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vld1q_dup_u32(uint32_t const * ptr)
```

AST с фрагментами · строки 354–372

```
355 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
356   Возвращает vld1q_dup_u32(ptr)
357   Ветка препроцессора — #elif \
358     Операция — defined(SIMDE_X86_SSE2_NATIVE) || \ defined(SIMDE_WASM_SIMD128_NATIVE)
360     Объявляет — simde_uint32x4_private r_;
362     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
363       Записывает в r_.m128i значение _mm_castps_si128(_mm_load_ps1(HEDLEY_REINTERPRET_CAST(float const *, ptr)))
364       Ветка препроцессора — #else
365         Записывает в r_.v128 значение wasm_v128_load32_splat(ptr)
368     Возвращает simde_uint32x4_from_private(r_)
369     Ветка препроцессора — #else
370       Возвращает simde_vdupq_n_u32(*ptr)
```

<a id="sym-2099804"></a>

## simde_vld1q_dup_u64

Source/ThirdParty/simde/include/simde/arm/neon/ld1_dup.h, строка 380 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vld1q_dup_u64(uint64_t const * ptr)
```

AST с фрагментами · строки 380–398

```
381 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
382   Возвращает vld1q_dup_u64(ptr)
383   Ветка препроцессора — #elif \
384     Операция — defined(SIMDE_X86_SSE2_NATIVE) || \ defined(SIMDE_WASM_SIMD128_NATIVE)
386     Объявляет — simde_uint64x2_private r_;
388     Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
389       Записывает в r_.m128i значение _mm_set1_epi64x(*HEDLEY_REINTERPRET_CAST(int64_t const *, ptr))
390       Ветка препроцессора — #else
391         Записывает в r_.v128 значение wasm_v128_load64_splat(ptr)
394     Возвращает simde_uint64x2_from_private(r_)
395     Ветка препроцессора — #else
396       Возвращает simde_vdupq_n_u64(*ptr)
```

<a id="sym-2099805"></a>

## simde_vld1_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 37 · function

```
simde_vld1_lane_s8(int8_t const * ptr,simde_int8x8_t src,const int lane)
```

Границы Ctags · строки 37–43

```
40 Объявляет — simde_int8x8_private r = simde_int8x8_to_private(src);
41 Записывает в r.values[lane] значение *ptr
42 Возвращает simde_int8x8_from_private(r)
```

<a id="sym-2099806"></a>

## simde_vld1_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 53 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vld1_lane_s16(int16_t const * ptr,simde_int16x4_t src,const int lane)
```

Границы Ctags · строки 53–59

```
56 Объявляет — simde_int16x4_private r = simde_int16x4_to_private(src);
57 Записывает в r.values[lane] значение *ptr
58 Возвращает simde_int16x4_from_private(r)
```

<a id="sym-2099807"></a>

## simde_vld1_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vld1_lane_s32(int32_t const * ptr,simde_int32x2_t src,const int lane)
```

Границы Ctags · строки 69–75

```
72 Объявляет — simde_int32x2_private r = simde_int32x2_to_private(src);
73 Записывает в r.values[lane] значение *ptr
74 Возвращает simde_int32x2_from_private(r)
```

<a id="sym-2099808"></a>

## simde_vld1_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 85 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_vld1_lane_s64(int64_t const * ptr,simde_int64x1_t src,const int lane)
```

Границы Ctags · строки 85–91

```
88 Объявляет — simde_int64x1_private r = simde_int64x1_to_private(src);
89 Записывает в r.values[lane] значение *ptr
90 Возвращает simde_int64x1_from_private(r)
```

<a id="sym-2099809"></a>

## simde_vld1_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vld1_lane_u8(uint8_t const * ptr,simde_uint8x8_t src,const int lane)
```

Границы Ctags · строки 101–107

```
104 Объявляет — simde_uint8x8_private r = simde_uint8x8_to_private(src);
105 Записывает в r.values[lane] значение *ptr
106 Возвращает simde_uint8x8_from_private(r)
```

<a id="sym-2099810"></a>

## simde_vld1_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 117 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vld1_lane_u16(uint16_t const * ptr,simde_uint16x4_t src,const int lane)
```

Границы Ctags · строки 117–123

```
120 Объявляет — simde_uint16x4_private r = simde_uint16x4_to_private(src);
121 Записывает в r.values[lane] значение *ptr
122 Возвращает simde_uint16x4_from_private(r)
```

<a id="sym-2099811"></a>

## simde_vld1_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 133 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vld1_lane_u32(uint32_t const * ptr,simde_uint32x2_t src,const int lane)
```

Границы Ctags · строки 133–139

```
136 Объявляет — simde_uint32x2_private r = simde_uint32x2_to_private(src);
137 Записывает в r.values[lane] значение *ptr
138 Возвращает simde_uint32x2_from_private(r)
```

<a id="sym-2099812"></a>

## simde_vld1_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 149 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_vld1_lane_u64(uint64_t const * ptr,simde_uint64x1_t src,const int lane)
```

Границы Ctags · строки 149–155

```
152 Объявляет — simde_uint64x1_private r = simde_uint64x1_to_private(src);
153 Записывает в r.values[lane] значение *ptr
154 Возвращает simde_uint64x1_from_private(r)
```

<a id="sym-2099813"></a>

## simde_vld1_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 165 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2_t simde_vld1_lane_f32(simde_float32_t const * ptr,simde_float32x2_t src,const int lane)
```

Границы Ctags · строки 165–171

```
168 Объявляет — simde_float32x2_private r = simde_float32x2_to_private(src);
169 Записывает в r.values[lane] значение *ptr
170 Возвращает simde_float32x2_from_private(r)
```

<a id="sym-2099814"></a>

## simde_vld1_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 181 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vld1_lane_f64(simde_float64_t const * ptr,simde_float64x1_t src,const int lane)
```

Границы Ctags · строки 181–187

```
184 Объявляет — simde_float64x1_private r = simde_float64x1_to_private(src);
185 Записывает в r.values[lane] значение *ptr
186 Возвращает simde_float64x1_from_private(r)
```

<a id="sym-2099815"></a>

## simde_vld1q_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 197 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vld1q_lane_s8(int8_t const * ptr,simde_int8x16_t src,const int lane)
```

Границы Ctags · строки 197–203

```
200 Объявляет — simde_int8x16_private r = simde_int8x16_to_private(src);
201 Записывает в r.values[lane] значение *ptr
202 Возвращает simde_int8x16_from_private(r)
```

<a id="sym-2099816"></a>

## simde_vld1q_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 213 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vld1q_lane_s16(int16_t const * ptr,simde_int16x8_t src,const int lane)
```

Границы Ctags · строки 213–219

```
216 Объявляет — simde_int16x8_private r = simde_int16x8_to_private(src);
217 Записывает в r.values[lane] значение *ptr
218 Возвращает simde_int16x8_from_private(r)
```

<a id="sym-2099817"></a>

## simde_vld1q_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 229 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vld1q_lane_s32(int32_t const * ptr,simde_int32x4_t src,const int lane)
```

Границы Ctags · строки 229–235

```
232 Объявляет — simde_int32x4_private r = simde_int32x4_to_private(src);
233 Записывает в r.values[lane] значение *ptr
234 Возвращает simde_int32x4_from_private(r)
```

<a id="sym-2099818"></a>

## simde_vld1q_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 245 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_vld1q_lane_s64(int64_t const * ptr,simde_int64x2_t src,const int lane)
```

Границы Ctags · строки 245–251

```
248 Объявляет — simde_int64x2_private r = simde_int64x2_to_private(src);
249 Записывает в r.values[lane] значение *ptr
250 Возвращает simde_int64x2_from_private(r)
```

<a id="sym-2099819"></a>

## simde_vld1q_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 261 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vld1q_lane_u8(uint8_t const * ptr,simde_uint8x16_t src,const int lane)
```

Границы Ctags · строки 261–267

```
264 Объявляет — simde_uint8x16_private r = simde_uint8x16_to_private(src);
265 Записывает в r.values[lane] значение *ptr
266 Возвращает simde_uint8x16_from_private(r)
```

<a id="sym-2099820"></a>

## simde_vld1q_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 277 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vld1q_lane_u16(uint16_t const * ptr,simde_uint16x8_t src,const int lane)
```

Границы Ctags · строки 277–283

```
280 Объявляет — simde_uint16x8_private r = simde_uint16x8_to_private(src);
281 Записывает в r.values[lane] значение *ptr
282 Возвращает simde_uint16x8_from_private(r)
```

<a id="sym-2099821"></a>

## simde_vld1q_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 293 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vld1q_lane_u32(uint32_t const * ptr,simde_uint32x4_t src,const int lane)
```

Границы Ctags · строки 293–299

```
296 Объявляет — simde_uint32x4_private r = simde_uint32x4_to_private(src);
297 Записывает в r.values[lane] значение *ptr
298 Возвращает simde_uint32x4_from_private(r)
```

<a id="sym-2099822"></a>

## simde_vld1q_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 309 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_vld1q_lane_u64(uint64_t const * ptr,simde_uint64x2_t src,const int lane)
```

Границы Ctags · строки 309–315

```
312 Объявляет — simde_uint64x2_private r = simde_uint64x2_to_private(src);
313 Записывает в r.values[lane] значение *ptr
314 Возвращает simde_uint64x2_from_private(r)
```

<a id="sym-2099823"></a>

## simde_vld1q_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 325 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vld1q_lane_f32(simde_float32_t const * ptr,simde_float32x4_t src,const int lane)
```

Границы Ctags · строки 325–331

```
328 Объявляет — simde_float32x4_private r = simde_float32x4_to_private(src);
329 Записывает в r.values[lane] значение *ptr
330 Возвращает simde_float32x4_from_private(r)
```

<a id="sym-2099824"></a>

## simde_vld1q_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/ld1_lane.h, строка 341 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vld1q_lane_f64(simde_float64_t const * ptr,simde_float64x2_t src,const int lane)
```

Границы Ctags · строки 341–347

```
344 Объявляет — simde_float64x2_private r = simde_float64x2_to_private(src);
345 Записывает в r.values[lane] значение *ptr
346 Возвращает simde_float64x2_from_private(r)
```

<a id="sym-2099825"></a>

## simde_vld1_f32_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x2.h, строка 45 · function

```
simde_vld1_f32_x2(simde_float32 const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 45–60

```
46 Ветка препроцессора — #if \
47   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
50   Возвращает vld1_f32_x2(ptr)
51   Ветка препроцессора — #else
52     Объявляет — simde_float32x2_private a_[2];
53     Цикл — for (size_t i = 0; i < 4; i++)
54       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
56     Объявляет — simde_float32x2x2_t s_ = { { simde_float32x2_from_private(a_[0]), simde_float32x2_from_private(a_[1]) } };
58     Возвращает s_
```

<a id="sym-2099826"></a>

## simde_vld1_f64_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x2.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1x2_t simde_vld1_f64_x2(simde_float64 const ptr[HEDLEY_ARRAY_PARAM (2)])
```

AST · строки 68–83

```
69 Ветка препроцессора — #if \
70   Операция — defined(SIMDE_ARM_NEON_A64V8_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,0,0)) && \ (!defined(__clang__) || SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0))
73   Возвращает vld1_f64_x2(ptr)
74   Ветка препроцессора — #else
75     Объявляет — simde_float64x1_private a_[2];
76     Цикл — for (size_t i = 0; i < 2; i++)
77       Записывает в a_[i].values[0] значение ptr[i]
79     Объявляет — simde_float64x1x2_t s_ = { { simde_float64x1_from_private(a_[0]), simde_float64x1_from_private(a_[1]) } };
81     Возвращает s_
```

<a id="sym-2099827"></a>

## simde_vld1_s8_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x2.h, строка 91 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8x2_t simde_vld1_s8_x2(int8_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 91–106

```
92 Ветка препроцессора — #if \
93   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
96   Возвращает vld1_s8_x2(ptr)
97   Ветка препроцессора — #else
98     Объявляет — simde_int8x8_private a_[2];
99     Цикл — for (size_t i = 0; i < 16; i++)
100       Записывает в a_[i / 8].values[i % 8] значение ptr[i]
102     Объявляет — simde_int8x8x2_t s_ = { { simde_int8x8_from_private(a_[0]), simde_int8x8_from_private(a_[1]) } };
104     Возвращает s_
```

<a id="sym-2099828"></a>

## simde_vld1_s16_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x2.h, строка 114 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4x2_t simde_vld1_s16_x2(int16_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 114–129

```
115 Ветка препроцессора — #if \
116   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
119   Возвращает vld1_s16_x2(ptr)
120   Ветка препроцессора — #else
121     Объявляет — simde_int16x4_private a_[2];
122     Цикл — for (size_t i = 0; i < 8; i++)
123       Записывает в a_[i / 4].values[i % 4] значение ptr[i]
125     Объявляет — simde_int16x4x2_t s_ = { { simde_int16x4_from_private(a_[0]), simde_int16x4_from_private(a_[1]) } };
127     Возвращает s_
```

<a id="sym-2099829"></a>

## simde_vld1_s32_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x2.h, строка 137 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2x2_t simde_vld1_s32_x2(int32_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 137–152

```
138 Ветка препроцессора — #if \
139   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
142   Возвращает vld1_s32_x2(ptr)
143   Ветка препроцессора — #else
144     Объявляет — simde_int32x2_private a_[2];
145     Цикл — for (size_t i = 0; i < 4; i++)
146       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
148     Объявляет — simde_int32x2x2_t s_ = { { simde_int32x2_from_private(a_[0]), simde_int32x2_from_private(a_[1]) } };
150     Возвращает s_
```

<a id="sym-2099830"></a>

## simde_vld1_s64_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x2.h, строка 160 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1x2_t simde_vld1_s64_x2(int64_t const ptr[HEDLEY_ARRAY_PARAM (2)])
```

AST · строки 160–175

```
161 Ветка препроцессора — #if \
162   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
165   Возвращает vld1_s64_x2(ptr)
166   Ветка препроцессора — #else
167     Объявляет — simde_int64x1_private a_[2];
168     Цикл — for (size_t i = 0; i < 2; i++)
169       Записывает в a_[i].values[0] значение ptr[i]
171     Объявляет — simde_int64x1x2_t s_ = { { simde_int64x1_from_private(a_[0]), simde_int64x1_from_private(a_[1]) } };
173     Возвращает s_
```

<a id="sym-2099831"></a>

## simde_vld1_u8_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x2.h, строка 183 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8x2_t simde_vld1_u8_x2(uint8_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 183–198

```
184 Ветка препроцессора — #if \
185   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
188   Возвращает vld1_u8_x2(ptr)
189   Ветка препроцессора — #else
190     Объявляет — simde_uint8x8_private a_[2];
191     Цикл — for (size_t i = 0; i < 16; i++)
192       Записывает в a_[i / 8].values[i % 8] значение ptr[i]
194     Объявляет — simde_uint8x8x2_t s_ = { { simde_uint8x8_from_private(a_[0]), simde_uint8x8_from_private(a_[1]) } };
196     Возвращает s_
```

<a id="sym-2099832"></a>

## simde_vld1_u16_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x2.h, строка 206 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4x2_t simde_vld1_u16_x2(uint16_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 206–221

```
207 Ветка препроцессора — #if \
208   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
211   Возвращает vld1_u16_x2(ptr)
212   Ветка препроцессора — #else
213     Объявляет — simde_uint16x4_private a_[2];
214     Цикл — for (size_t i = 0; i < 8; i++)
215       Записывает в a_[i / 4].values[i % 4] значение ptr[i]
217     Объявляет — simde_uint16x4x2_t s_ = { { simde_uint16x4_from_private(a_[0]), simde_uint16x4_from_private(a_[1]) } };
219     Возвращает s_
```

<a id="sym-2099833"></a>

## simde_vld1_u32_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x2.h, строка 229 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2x2_t simde_vld1_u32_x2(uint32_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 229–244

```
230 Ветка препроцессора — #if \
231   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
234   Возвращает vld1_u32_x2(ptr)
235   Ветка препроцессора — #else
236     Объявляет — simde_uint32x2_private a_[2];
237     Цикл — for (size_t i = 0; i < 4; i++)
238       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
240     Объявляет — simde_uint32x2x2_t s_ = { { simde_uint32x2_from_private(a_[0]), simde_uint32x2_from_private(a_[1]) } };
242     Возвращает s_
```

<a id="sym-2099834"></a>

## simde_vld1_u64_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x2.h, строка 252 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1x2_t simde_vld1_u64_x2(uint64_t const ptr[HEDLEY_ARRAY_PARAM (2)])
```

AST · строки 252–267

```
253 Ветка препроцессора — #if \
254   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
257   Возвращает vld1_u64_x2(ptr)
258   Ветка препроцессора — #else
259     Объявляет — simde_uint64x1_private a_[2];
260     Цикл — for (size_t i = 0; i < 2; i++)
261       Записывает в a_[i].values[0] значение ptr[i]
263     Объявляет — simde_uint64x1x2_t s_ = { { simde_uint64x1_from_private(a_[0]), simde_uint64x1_from_private(a_[1]) } };
265     Возвращает s_
```

<a id="sym-2099835"></a>

## simde_vld1_f32_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x3.h, строка 44 · function

```
simde_vld1_f32_x3(simde_float32 const ptr[HEDLEY_ARRAY_PARAM (6)])
```

AST · строки 44–60

```
45 Ветка препроцессора — #if \
46   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
49   Возвращает vld1_f32_x3(ptr)
50   Ветка препроцессора — #else
51     Объявляет — simde_float32x2_private a_[3];
52     Цикл — for (size_t i = 0; i < 6; i++)
53       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
55     Объявляет — simde_float32x2x3_t s_ = { { simde_float32x2_from_private(a_[0]), simde_float32x2_from_private(a_[1]), simde_float32x2_from_private(a_[2]) } };
58     Возвращает s_
```

<a id="sym-2099836"></a>

## simde_vld1_f64_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x3.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1x3_t simde_vld1_f64_x3(simde_float64 const ptr[HEDLEY_ARRAY_PARAM (3)])
```

AST · строки 68–84

```
69 Ветка препроцессора — #if \
70   Операция — defined(SIMDE_ARM_NEON_A64V8_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,0,0)) && \ (!defined(__clang__) || SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0))
73   Возвращает vld1_f64_x3(ptr)
74   Ветка препроцессора — #else
75     Объявляет — simde_float64x1_private a_[3];
76     Цикл — for (size_t i = 0; i < 3; i++)
77       Записывает в a_[i].values[0] значение ptr[i]
79     Объявляет — simde_float64x1x3_t s_ = { { simde_float64x1_from_private(a_[0]), simde_float64x1_from_private(a_[1]), simde_float64x1_from_private(a_[2]) } };
82     Возвращает s_
```

<a id="sym-2099837"></a>

## simde_vld1_s8_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x3.h, строка 92 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8x3_t simde_vld1_s8_x3(int8_t const ptr[HEDLEY_ARRAY_PARAM (24)])
```

AST · строки 92–108

```
93 Ветка препроцессора — #if \
94   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(12,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
97   Возвращает vld1_s8_x3(ptr)
98   Ветка препроцессора — #else
99     Объявляет — simde_int8x8_private a_[3];
100     Цикл — for (size_t i = 0; i < 24; i++)
101       Записывает в a_[i / 8].values[i % 8] значение ptr[i]
103     Объявляет — simde_int8x8x3_t s_ = { { simde_int8x8_from_private(a_[0]), simde_int8x8_from_private(a_[1]), simde_int8x8_from_private(a_[2]) } };
106     Возвращает s_
```

<a id="sym-2099838"></a>

## simde_vld1_s16_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x3.h, строка 116 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4x3_t simde_vld1_s16_x3(int16_t const ptr[HEDLEY_ARRAY_PARAM (12)])
```

AST · строки 116–132

```
117 Ветка препроцессора — #if \
118   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
121   Возвращает vld1_s16_x3(ptr)
122   Ветка препроцессора — #else
123     Объявляет — simde_int16x4_private a_[3];
124     Цикл — for (size_t i = 0; i < 12; i++)
125       Записывает в a_[i / 4].values[i % 4] значение ptr[i]
127     Объявляет — simde_int16x4x3_t s_ = { { simde_int16x4_from_private(a_[0]), simde_int16x4_from_private(a_[1]), simde_int16x4_from_private(a_[2]) } };
130     Возвращает s_
```

<a id="sym-2099839"></a>

## simde_vld1_s32_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x3.h, строка 140 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2x3_t simde_vld1_s32_x3(int32_t const ptr[HEDLEY_ARRAY_PARAM (6)])
```

AST · строки 140–156

```
141 Ветка препроцессора — #if \
142   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(12,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
145   Возвращает vld1_s32_x3(ptr)
146   Ветка препроцессора — #else
147     Объявляет — simde_int32x2_private a_[3];
148     Цикл — for (size_t i = 0; i < 6; i++)
149       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
151     Объявляет — simde_int32x2x3_t s_ = { { simde_int32x2_from_private(a_[0]), simde_int32x2_from_private(a_[1]), simde_int32x2_from_private(a_[2]) } };
154     Возвращает s_
```

<a id="sym-2099840"></a>

## simde_vld1_s64_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x3.h, строка 164 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1x3_t simde_vld1_s64_x3(int64_t const ptr[HEDLEY_ARRAY_PARAM (3)])
```

AST · строки 164–180

```
165 Ветка препроцессора — #if \
166   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
169   Возвращает vld1_s64_x3(ptr)
170   Ветка препроцессора — #else
171     Объявляет — simde_int64x1_private a_[3];
172     Цикл — for (size_t i = 0; i < 3; i++)
173       Записывает в a_[i].values[0] значение ptr[i]
175     Объявляет — simde_int64x1x3_t s_ = { { simde_int64x1_from_private(a_[0]), simde_int64x1_from_private(a_[1]), simde_int64x1_from_private(a_[2]) } };
178     Возвращает s_
```

<a id="sym-2099841"></a>

## simde_vld1_u8_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x3.h, строка 188 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8x3_t simde_vld1_u8_x3(uint8_t const ptr[HEDLEY_ARRAY_PARAM (24)])
```

AST · строки 188–204

```
189 Ветка препроцессора — #if \
190   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
193   Возвращает vld1_u8_x3(ptr)
194   Ветка препроцессора — #else
195     Объявляет — simde_uint8x8_private a_[3];
196     Цикл — for (size_t i = 0; i < 24; i++)
197       Записывает в a_[i / 8].values[i % 8] значение ptr[i]
199     Объявляет — simde_uint8x8x3_t s_ = { { simde_uint8x8_from_private(a_[0]), simde_uint8x8_from_private(a_[1]), simde_uint8x8_from_private(a_[2]) } };
202     Возвращает s_
```

<a id="sym-2099842"></a>

## simde_vld1_u16_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x3.h, строка 212 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4x3_t simde_vld1_u16_x3(uint16_t const ptr[HEDLEY_ARRAY_PARAM (12)])
```

AST · строки 212–228

```
213 Ветка препроцессора — #if \
214   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
217   Возвращает vld1_u16_x3(ptr)
218   Ветка препроцессора — #else
219     Объявляет — simde_uint16x4_private a_[3];
220     Цикл — for (size_t i = 0; i < 12; i++)
221       Записывает в a_[i / 4].values[i % 4] значение ptr[i]
223     Объявляет — simde_uint16x4x3_t s_ = { { simde_uint16x4_from_private(a_[0]), simde_uint16x4_from_private(a_[1]), simde_uint16x4_from_private(a_[2]) } };
226     Возвращает s_
```

<a id="sym-2099843"></a>

## simde_vld1_u32_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x3.h, строка 236 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2x3_t simde_vld1_u32_x3(uint32_t const ptr[HEDLEY_ARRAY_PARAM (6)])
```

AST · строки 236–252

```
237 Ветка препроцессора — #if \
238   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
241   Возвращает vld1_u32_x3(ptr)
242   Ветка препроцессора — #else
243     Объявляет — simde_uint32x2_private a_[3];
244     Цикл — for (size_t i = 0; i < 6; i++)
245       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
247     Объявляет — simde_uint32x2x3_t s_ = { { simde_uint32x2_from_private(a_[0]), simde_uint32x2_from_private(a_[1]), simde_uint32x2_from_private(a_[2]) } };
250     Возвращает s_
```

<a id="sym-2099844"></a>

## simde_vld1_u64_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x3.h, строка 260 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1x3_t simde_vld1_u64_x3(uint64_t const ptr[HEDLEY_ARRAY_PARAM (3)])
```

AST · строки 260–276

```
261 Ветка препроцессора — #if \
262   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
265   Возвращает vld1_u64_x3(ptr)
266   Ветка препроцессора — #else
267     Объявляет — simde_uint64x1_private a_[3];
268     Цикл — for (size_t i = 0; i < 3; i++)
269       Записывает в a_[i].values[0] значение ptr[i]
271     Объявляет — simde_uint64x1x3_t s_ = { { simde_uint64x1_from_private(a_[0]), simde_uint64x1_from_private(a_[1]), simde_uint64x1_from_private(a_[2]) } };
274     Возвращает s_
```

<a id="sym-2099845"></a>

## simde_vld1_f32_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x4.h, строка 45 · function

```
simde_vld1_f32_x4(simde_float32 const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 45–62

```
46 Ветка препроцессора — #if \
47   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
50   Возвращает vld1_f32_x4(ptr)
51   Ветка препроцессора — #else
52     Объявляет — simde_float32x2_private a_[4];
53     Цикл — for (size_t i = 0; i < 8; i++)
54       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
56     Объявляет — simde_float32x2x4_t s_ = { { simde_float32x2_from_private(a_[0]), simde_float32x2_from_private(a_[1]), simde_float32x2_from_private(a_[2]), simde_float32x2_from_private(a_[3]) } };
60     Возвращает s_
```

<a id="sym-2099846"></a>

## simde_vld1_f64_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x4.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1x4_t simde_vld1_f64_x4(simde_float64 const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 70–87

```
71 Ветка препроцессора — #if \
72   Операция — defined(SIMDE_ARM_NEON_A64V8_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,0,0)) && \ (!defined(__clang__) || SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0))
75   Возвращает vld1_f64_x4(ptr)
76   Ветка препроцессора — #else
77     Объявляет — simde_float64x1_private a_[4];
78     Цикл — for (size_t i = 0; i < 4; i++)
79       Записывает в a_[i].values[0] значение ptr[i]
81     Объявляет — simde_float64x1x4_t s_ = { { simde_float64x1_from_private(a_[0]), simde_float64x1_from_private(a_[1]), simde_float64x1_from_private(a_[2]), simde_float64x1_from_private(a_[3]) } };
85     Возвращает s_
```

<a id="sym-2099847"></a>

## simde_vld1_s8_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x4.h, строка 95 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8x4_t simde_vld1_s8_x4(int8_t const ptr[HEDLEY_ARRAY_PARAM (32)])
```

AST · строки 95–112

```
96 Ветка препроцессора — #if \
97   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
100   Возвращает vld1_s8_x4(ptr)
101   Ветка препроцессора — #else
102     Объявляет — simde_int8x8_private a_[4];
103     Цикл — for (size_t i = 0; i < 32; i++)
104       Записывает в a_[i / 8].values[i % 8] значение ptr[i]
106     Объявляет — simde_int8x8x4_t s_ = { { simde_int8x8_from_private(a_[0]), simde_int8x8_from_private(a_[1]), simde_int8x8_from_private(a_[2]), simde_int8x8_from_private(a_[3]) } };
110     Возвращает s_
```

<a id="sym-2099848"></a>

## simde_vld1_s16_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x4.h, строка 120 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4x4_t simde_vld1_s16_x4(int16_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 120–137

```
121 Ветка препроцессора — #if \
122   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
125   Возвращает vld1_s16_x4(ptr)
126   Ветка препроцессора — #else
127     Объявляет — simde_int16x4_private a_[4];
128     Цикл — for (size_t i = 0; i < 16; i++)
129       Записывает в a_[i / 4].values[i % 4] значение ptr[i]
131     Объявляет — simde_int16x4x4_t s_ = { { simde_int16x4_from_private(a_[0]), simde_int16x4_from_private(a_[1]), simde_int16x4_from_private(a_[2]), simde_int16x4_from_private(a_[3]) } };
135     Возвращает s_
```

<a id="sym-2099849"></a>

## simde_vld1_s32_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x4.h, строка 145 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2x4_t simde_vld1_s32_x4(int32_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 145–162

```
146 Ветка препроцессора — #if \
147   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
150   Возвращает vld1_s32_x4(ptr)
151   Ветка препроцессора — #else
152     Объявляет — simde_int32x2_private a_[4];
153     Цикл — for (size_t i = 0; i < 8; i++)
154       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
156     Объявляет — simde_int32x2x4_t s_ = { { simde_int32x2_from_private(a_[0]), simde_int32x2_from_private(a_[1]), simde_int32x2_from_private(a_[2]), simde_int32x2_from_private(a_[3]) } };
160     Возвращает s_
```

<a id="sym-2099850"></a>

## simde_vld1_s64_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x4.h, строка 170 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1x4_t simde_vld1_s64_x4(int64_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 170–187

```
171 Ветка препроцессора — #if \
172   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
175   Возвращает vld1_s64_x4(ptr)
176   Ветка препроцессора — #else
177     Объявляет — simde_int64x1_private a_[4];
178     Цикл — for (size_t i = 0; i < 4; i++)
179       Записывает в a_[i].values[0] значение ptr[i]
181     Объявляет — simde_int64x1x4_t s_ = { { simde_int64x1_from_private(a_[0]), simde_int64x1_from_private(a_[1]), simde_int64x1_from_private(a_[2]), simde_int64x1_from_private(a_[3]) } };
185     Возвращает s_
```

<a id="sym-2099851"></a>

## simde_vld1_u8_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x4.h, строка 195 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8x4_t simde_vld1_u8_x4(uint8_t const ptr[HEDLEY_ARRAY_PARAM (32)])
```

AST · строки 195–212

```
196 Ветка препроцессора — #if \
197   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
200   Возвращает vld1_u8_x4(ptr)
201   Ветка препроцессора — #else
202     Объявляет — simde_uint8x8_private a_[4];
203     Цикл — for (size_t i = 0; i < 32; i++)
204       Записывает в a_[i / 8].values[i % 8] значение ptr[i]
206     Объявляет — simde_uint8x8x4_t s_ = { { simde_uint8x8_from_private(a_[0]), simde_uint8x8_from_private(a_[1]), simde_uint8x8_from_private(a_[2]), simde_uint8x8_from_private(a_[3]) } };
210     Возвращает s_
```

<a id="sym-2099852"></a>

## simde_vld1_u16_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x4.h, строка 220 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4x4_t simde_vld1_u16_x4(uint16_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 220–237

```
221 Ветка препроцессора — #if \
222   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
225   Возвращает vld1_u16_x4(ptr)
226   Ветка препроцессора — #else
227     Объявляет — simde_uint16x4_private a_[4];
228     Цикл — for (size_t i = 0; i < 16; i++)
229       Записывает в a_[i / 4].values[i % 4] значение ptr[i]
231     Объявляет — simde_uint16x4x4_t s_ = { { simde_uint16x4_from_private(a_[0]), simde_uint16x4_from_private(a_[1]), simde_uint16x4_from_private(a_[2]), simde_uint16x4_from_private(a_[3]) } };
235     Возвращает s_
```

<a id="sym-2099853"></a>

## simde_vld1_u32_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x4.h, строка 245 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2x4_t simde_vld1_u32_x4(uint32_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 245–262

```
246 Ветка препроцессора — #if \
247   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
250   Возвращает vld1_u32_x4(ptr)
251   Ветка препроцессора — #else
252     Объявляет — simde_uint32x2_private a_[4];
253     Цикл — for (size_t i = 0; i < 8; i++)
254       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
256     Объявляет — simde_uint32x2x4_t s_ = { { simde_uint32x2_from_private(a_[0]), simde_uint32x2_from_private(a_[1]), simde_uint32x2_from_private(a_[2]), simde_uint32x2_from_private(a_[3]) } };
260     Возвращает s_
```

<a id="sym-2099854"></a>

## simde_vld1_u64_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1_x4.h, строка 270 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1x4_t simde_vld1_u64_x4(uint64_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 270–287

```
271 Ветка препроцессора — #if \
272   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
275   Возвращает vld1_u64_x4(ptr)
276   Ветка препроцессора — #else
277     Объявляет — simde_uint64x1_private a_[4];
278     Цикл — for (size_t i = 0; i < 4; i++)
279       Записывает в a_[i].values[0] значение ptr[i]
281     Объявляет — simde_uint64x1x4_t s_ = { { simde_uint64x1_from_private(a_[0]), simde_uint64x1_from_private(a_[1]), simde_uint64x1_from_private(a_[2]), simde_uint64x1_from_private(a_[3]) } };
285     Возвращает s_
```

<a id="sym-2099855"></a>

## simde_vld1q_f32_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x2.h, строка 45 · function

```
simde_vld1q_f32_x2(simde_float32 const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 45–60

```
46 Ветка препроцессора — #if \
47   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
50   Возвращает vld1q_f32_x2(ptr)
51   Ветка препроцессора — #else
52     Объявляет — simde_float32x4_private a_[2];
53     Цикл — for (size_t i = 0; i < 8; i++)
54       Записывает в a_[i / 4].values[i % 4] значение ptr[i]
56     Объявляет — simde_float32x4x2_t s_ = { { simde_float32x4_from_private(a_[0]), simde_float32x4_from_private(a_[1]) } };
58     Возвращает s_
```

<a id="sym-2099856"></a>

## simde_vld1q_f64_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x2.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2x2_t simde_vld1q_f64_x2(simde_float64 const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 68–83

```
69 Ветка препроцессора — #if \
70   Операция — defined(SIMDE_ARM_NEON_A64V8_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,0,0)) && \ (!defined(__clang__) || SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0))
73   Возвращает vld1q_f64_x2(ptr)
74   Ветка препроцессора — #else
75     Объявляет — simde_float64x2_private a_[2];
76     Цикл — for (size_t i = 0; i < 4; i++)
77       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
79     Объявляет — simde_float64x2x2_t s_ = { { simde_float64x2_from_private(a_[0]), simde_float64x2_from_private(a_[1]) } };
81     Возвращает s_
```

<a id="sym-2099857"></a>

## simde_vld1q_s8_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x2.h, строка 91 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16x2_t simde_vld1q_s8_x2(int8_t const ptr[HEDLEY_ARRAY_PARAM (32)])
```

AST · строки 91–106

```
92 Ветка препроцессора — #if \
93   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
96   Возвращает vld1q_s8_x2(ptr)
97   Ветка препроцессора — #else
98     Объявляет — simde_int8x16_private a_[2];
99     Цикл — for (size_t i = 0; i < 32; i++)
100       Записывает в a_[i / 16].values[i % 16] значение ptr[i]
102     Объявляет — simde_int8x16x2_t s_ = { { simde_int8x16_from_private(a_[0]), simde_int8x16_from_private(a_[1]) } };
104     Возвращает s_
```

<a id="sym-2099858"></a>

## simde_vld1q_s16_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x2.h, строка 114 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8x2_t simde_vld1q_s16_x2(int16_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 114–129

```
115 Ветка препроцессора — #if \
116   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
119   Возвращает vld1q_s16_x2(ptr)
120   Ветка препроцессора — #else
121     Объявляет — simde_int16x8_private a_[2];
122     Цикл — for (size_t i = 0; i < 16; i++)
123       Записывает в a_[i / 8].values[i % 8] значение ptr[i]
125     Объявляет — simde_int16x8x2_t s_ = { { simde_int16x8_from_private(a_[0]), simde_int16x8_from_private(a_[1]) } };
127     Возвращает s_
```

<a id="sym-2099859"></a>

## simde_vld1q_s32_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x2.h, строка 137 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4x2_t simde_vld1q_s32_x2(int32_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 137–152

```
138 Ветка препроцессора — #if \
139   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
142   Возвращает vld1q_s32_x2(ptr)
143   Ветка препроцессора — #else
144     Объявляет — simde_int32x4_private a_[2];
145     Цикл — for (size_t i = 0; i < 8; i++)
146       Записывает в a_[i / 4].values[i % 4] значение ptr[i]
148     Объявляет — simde_int32x4x2_t s_ = { { simde_int32x4_from_private(a_[0]), simde_int32x4_from_private(a_[1]) } };
150     Возвращает s_
```

<a id="sym-2099860"></a>

## simde_vld1q_s64_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x2.h, строка 160 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2x2_t simde_vld1q_s64_x2(int64_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 160–175

```
161 Ветка препроцессора — #if \
162   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
165   Возвращает vld1q_s64_x2(ptr)
166   Ветка препроцессора — #else
167     Объявляет — simde_int64x2_private a_[2];
168     Цикл — for (size_t i = 0; i < 4; i++)
169       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
171     Объявляет — simde_int64x2x2_t s_ = { { simde_int64x2_from_private(a_[0]), simde_int64x2_from_private(a_[1]) } };
173     Возвращает s_
```

<a id="sym-2099861"></a>

## simde_vld1q_u8_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x2.h, строка 183 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16x2_t simde_vld1q_u8_x2(uint8_t const ptr[HEDLEY_ARRAY_PARAM (32)])
```

AST · строки 183–198

```
184 Ветка препроцессора — #if \
185   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
188   Возвращает vld1q_u8_x2(ptr)
189   Ветка препроцессора — #else
190     Объявляет — simde_uint8x16_private a_[2];
191     Цикл — for (size_t i = 0; i < 32; i++)
192       Записывает в a_[i / 16].values[i % 16] значение ptr[i]
194     Объявляет — simde_uint8x16x2_t s_ = { { simde_uint8x16_from_private(a_[0]), simde_uint8x16_from_private(a_[1]) } };
196     Возвращает s_
```

<a id="sym-2099862"></a>

## simde_vld1q_u16_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x2.h, строка 206 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8x2_t simde_vld1q_u16_x2(uint16_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 206–221

```
207 Ветка препроцессора — #if \
208   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
211   Возвращает vld1q_u16_x2(ptr)
212   Ветка препроцессора — #else
213     Объявляет — simde_uint16x8_private a_[2];
214     Цикл — for (size_t i = 0; i < 16; i++)
215       Записывает в a_[i / 8].values[i % 8] значение ptr[i]
217     Объявляет — simde_uint16x8x2_t s_ = { { simde_uint16x8_from_private(a_[0]), simde_uint16x8_from_private(a_[1]) } };
219     Возвращает s_
```

<a id="sym-2099863"></a>

## simde_vld1q_u32_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x2.h, строка 229 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4x2_t simde_vld1q_u32_x2(uint32_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 229–244

```
230 Ветка препроцессора — #if \
231   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
234   Возвращает vld1q_u32_x2(ptr)
235   Ветка препроцессора — #else
236     Объявляет — simde_uint32x4_private a_[2];
237     Цикл — for (size_t i = 0; i < 8; i++)
238       Записывает в a_[i / 4].values[i % 4] значение ptr[i]
240     Объявляет — simde_uint32x4x2_t s_ = { { simde_uint32x4_from_private(a_[0]), simde_uint32x4_from_private(a_[1]) } };
242     Возвращает s_
```

<a id="sym-2099864"></a>

## simde_vld1q_u64_x2

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x2.h, строка 252 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2x2_t simde_vld1q_u64_x2(uint64_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 252–267

```
253 Ветка препроцессора — #if \
254   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
257   Возвращает vld1q_u64_x2(ptr)
258   Ветка препроцессора — #else
259     Объявляет — simde_uint64x2_private a_[2];
260     Цикл — for (size_t i = 0; i < 4; i++)
261       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
263     Объявляет — simde_uint64x2x2_t s_ = { { simde_uint64x2_from_private(a_[0]), simde_uint64x2_from_private(a_[1]) } };
265     Возвращает s_
```

<a id="sym-2099865"></a>

## simde_vld1q_f32_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x3.h, строка 44 · function

```
simde_vld1q_f32_x3(simde_float32 const ptr[HEDLEY_ARRAY_PARAM (12)])
```

AST · строки 44–60

```
45 Ветка препроцессора — #if \
46   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
49   Возвращает vld1q_f32_x3(ptr)
50   Ветка препроцессора — #else
51     Объявляет — simde_float32x4_private a_[3];
52     Цикл — for (size_t i = 0; i < 12; i++)
53       Записывает в a_[i / 4].values[i % 4] значение ptr[i]
55     Объявляет — simde_float32x4x3_t s_ = { { simde_float32x4_from_private(a_[0]), simde_float32x4_from_private(a_[1]), simde_float32x4_from_private(a_[2]) } };
58     Возвращает s_
```

<a id="sym-2099866"></a>

## simde_vld1q_f64_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x3.h, строка 68 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2x3_t simde_vld1q_f64_x3(simde_float64 const ptr[HEDLEY_ARRAY_PARAM (6)])
```

AST · строки 68–84

```
69 Ветка препроцессора — #if \
70   Операция — defined(SIMDE_ARM_NEON_A64V8_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,0,0)) && \ (!defined(__clang__) || SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0))
73   Возвращает vld1q_f64_x3(ptr)
74   Ветка препроцессора — #else
75     Объявляет — simde_float64x2_private a_[3];
76     Цикл — for (size_t i = 0; i < 6; i++)
77       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
79     Объявляет — simde_float64x2x3_t s_ = { { simde_float64x2_from_private(a_[0]), simde_float64x2_from_private(a_[1]), simde_float64x2_from_private(a_[2]) } };
82     Возвращает s_
```

<a id="sym-2099867"></a>

## simde_vld1q_s8_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x3.h, строка 92 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16x3_t simde_vld1q_s8_x3(int8_t const ptr[HEDLEY_ARRAY_PARAM (48)])
```

AST · строки 92–108

```
93 Ветка препроцессора — #if \
94   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
97   Возвращает vld1q_s8_x3(ptr)
98   Ветка препроцессора — #else
99     Объявляет — simde_int8x16_private a_[3];
100     Цикл — for (size_t i = 0; i < 48; i++)
101       Записывает в a_[i / 16].values[i % 16] значение ptr[i]
103     Объявляет — simde_int8x16x3_t s_ = { { simde_int8x16_from_private(a_[0]), simde_int8x16_from_private(a_[1]), simde_int8x16_from_private(a_[2]) } };
106     Возвращает s_
```

<a id="sym-2099868"></a>

## simde_vld1q_s16_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x3.h, строка 116 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8x3_t simde_vld1q_s16_x3(int16_t const ptr[HEDLEY_ARRAY_PARAM (12)])
```

AST · строки 116–132

```
117 Ветка препроцессора — #if \
118   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
121   Возвращает vld1q_s16_x3(ptr)
122   Ветка препроцессора — #else
123     Объявляет — simde_int16x8_private a_[3];
124     Цикл — for (size_t i = 0; i < 24; i++)
125       Записывает в a_[i / 8].values[i % 8] значение ptr[i]
127     Объявляет — simde_int16x8x3_t s_ = { { simde_int16x8_from_private(a_[0]), simde_int16x8_from_private(a_[1]), simde_int16x8_from_private(a_[2]) } };
130     Возвращает s_
```

<a id="sym-2099869"></a>

## simde_vld1q_s32_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x3.h, строка 140 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4x3_t simde_vld1q_s32_x3(int32_t const ptr[HEDLEY_ARRAY_PARAM (6)])
```

AST · строки 140–156

```
141 Ветка препроцессора — #if \
142   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
145   Возвращает vld1q_s32_x3(ptr)
146   Ветка препроцессора — #else
147     Объявляет — simde_int32x4_private a_[3];
148     Цикл — for (size_t i = 0; i < 12; i++)
149       Записывает в a_[i / 4].values[i % 4] значение ptr[i]
151     Объявляет — simde_int32x4x3_t s_ = { { simde_int32x4_from_private(a_[0]), simde_int32x4_from_private(a_[1]), simde_int32x4_from_private(a_[2]) } };
154     Возвращает s_
```

<a id="sym-2099870"></a>

## simde_vld1q_s64_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x3.h, строка 164 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2x3_t simde_vld1q_s64_x3(int64_t const ptr[HEDLEY_ARRAY_PARAM (3)])
```

AST · строки 164–180

```
165 Ветка препроцессора — #if \
166   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
169   Возвращает vld1q_s64_x3(ptr)
170   Ветка препроцессора — #else
171     Объявляет — simde_int64x2_private a_[3];
172     Цикл — for (size_t i = 0; i < 6; i++)
173       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
175     Объявляет — simde_int64x2x3_t s_ = { { simde_int64x2_from_private(a_[0]), simde_int64x2_from_private(a_[1]), simde_int64x2_from_private(a_[2]) } };
178     Возвращает s_
```

<a id="sym-2099871"></a>

## simde_vld1q_u8_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x3.h, строка 188 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16x3_t simde_vld1q_u8_x3(uint8_t const ptr[HEDLEY_ARRAY_PARAM (48)])
```

AST · строки 188–204

```
189 Ветка препроцессора — #if \
190   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
193   Возвращает vld1q_u8_x3(ptr)
194   Ветка препроцессора — #else
195     Объявляет — simde_uint8x16_private a_[3];
196     Цикл — for (size_t i = 0; i < 48; i++)
197       Записывает в a_[i / 16].values[i % 16] значение ptr[i]
199     Объявляет — simde_uint8x16x3_t s_ = { { simde_uint8x16_from_private(a_[0]), simde_uint8x16_from_private(a_[1]), simde_uint8x16_from_private(a_[2]) } };
202     Возвращает s_
```

<a id="sym-2099872"></a>

## simde_vld1q_u16_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x3.h, строка 212 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8x3_t simde_vld1q_u16_x3(uint16_t const ptr[HEDLEY_ARRAY_PARAM (24)])
```

AST · строки 212–228

```
213 Ветка препроцессора — #if \
214   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
217   Возвращает vld1q_u16_x3(ptr)
218   Ветка препроцессора — #else
219     Объявляет — simde_uint16x8_private a_[3];
220     Цикл — for (size_t i = 0; i < 24; i++)
221       Записывает в a_[i / 8].values[i % 8] значение ptr[i]
223     Объявляет — simde_uint16x8x3_t s_ = { { simde_uint16x8_from_private(a_[0]), simde_uint16x8_from_private(a_[1]), simde_uint16x8_from_private(a_[2]) } };
226     Возвращает s_
```

<a id="sym-2099873"></a>

## simde_vld1q_u32_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x3.h, строка 236 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4x3_t simde_vld1q_u32_x3(uint32_t const ptr[HEDLEY_ARRAY_PARAM (6)])
```

AST · строки 236–252

```
237 Ветка препроцессора — #if \
238   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
241   Возвращает vld1q_u32_x3(ptr)
242   Ветка препроцессора — #else
243     Объявляет — simde_uint32x4_private a_[3];
244     Цикл — for (size_t i = 0; i < 12; i++)
245       Записывает в a_[i / 4].values[i % 4] значение ptr[i]
247     Объявляет — simde_uint32x4x3_t s_ = { { simde_uint32x4_from_private(a_[0]), simde_uint32x4_from_private(a_[1]), simde_uint32x4_from_private(a_[2]) } };
250     Возвращает s_
```

<a id="sym-2099874"></a>

## simde_vld1q_u64_x3

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x3.h, строка 260 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2x3_t simde_vld1q_u64_x3(uint64_t const ptr[HEDLEY_ARRAY_PARAM (3)])
```

AST · строки 260–276

```
261 Ветка препроцессора — #if \
262   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
265   Возвращает vld1q_u64_x3(ptr)
266   Ветка препроцессора — #else
267     Объявляет — simde_uint64x2_private a_[3];
268     Цикл — for (size_t i = 0; i < 6; i++)
269       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
271     Объявляет — simde_uint64x2x3_t s_ = { { simde_uint64x2_from_private(a_[0]), simde_uint64x2_from_private(a_[1]), simde_uint64x2_from_private(a_[2]) } };
274     Возвращает s_
```

<a id="sym-2099875"></a>

## simde_vld1q_f32_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x4.h, строка 45 · function

```
simde_vld1q_f32_x4(simde_float32 const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 45–62

```
46 Ветка препроцессора — #if \
47   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
50   Возвращает vld1q_f32_x4(ptr)
51   Ветка препроцессора — #else
52     Объявляет — simde_float32x4_private a_[4];
53     Цикл — for (size_t i = 0; i < 16; i++)
54       Записывает в a_[i / 4].values[i % 4] значение ptr[i]
56     Объявляет — simde_float32x4x4_t s_ = { { simde_float32x4_from_private(a_[0]), simde_float32x4_from_private(a_[1]), simde_float32x4_from_private(a_[2]), simde_float32x4_from_private(a_[3]) } };
60     Возвращает s_
```

<a id="sym-2099876"></a>

## simde_vld1q_f64_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x4.h, строка 70 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2x4_t simde_vld1q_f64_x4(simde_float64 const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 70–87

```
71 Ветка препроцессора — #if \
72   Операция — defined(SIMDE_ARM_NEON_A64V8_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || HEDLEY_GCC_VERSION_CHECK(8,0,0)) && \ (!defined(__clang__) || SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0))
75   Возвращает vld1q_f64_x4(ptr)
76   Ветка препроцессора — #else
77     Объявляет — simde_float64x2_private a_[4];
78     Цикл — for (size_t i = 0; i < 8; i++)
79       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
81     Объявляет — simde_float64x2x4_t s_ = { { simde_float64x2_from_private(a_[0]), simde_float64x2_from_private(a_[1]), simde_float64x2_from_private(a_[2]), simde_float64x2_from_private(a_[3]) } };
85     Возвращает s_
```

<a id="sym-2099877"></a>

## simde_vld1q_s8_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x4.h, строка 95 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16x4_t simde_vld1q_s8_x4(int8_t const ptr[HEDLEY_ARRAY_PARAM (64)])
```

AST · строки 95–112

```
96 Ветка препроцессора — #if \
97   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
100   Возвращает vld1q_s8_x4(ptr)
101   Ветка препроцессора — #else
102     Объявляет — simde_int8x16_private a_[4];
103     Цикл — for (size_t i = 0; i < 64; i++)
104       Записывает в a_[i / 16].values[i % 16] значение ptr[i]
106     Объявляет — simde_int8x16x4_t s_ = { { simde_int8x16_from_private(a_[0]), simde_int8x16_from_private(a_[1]), simde_int8x16_from_private(a_[2]), simde_int8x16_from_private(a_[3]) } };
110     Возвращает s_
```

<a id="sym-2099878"></a>

## simde_vld1q_s16_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x4.h, строка 120 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8x4_t simde_vld1q_s16_x4(int16_t const ptr[HEDLEY_ARRAY_PARAM (32)])
```

AST · строки 120–137

```
121 Ветка препроцессора — #if \
122   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
125   Возвращает vld1q_s16_x4(ptr)
126   Ветка препроцессора — #else
127     Объявляет — simde_int16x8_private a_[4];
128     Цикл — for (size_t i = 0; i < 32; i++)
129       Записывает в a_[i / 8].values[i % 8] значение ptr[i]
131     Объявляет — simde_int16x8x4_t s_ = { { simde_int16x8_from_private(a_[0]), simde_int16x8_from_private(a_[1]), simde_int16x8_from_private(a_[2]), simde_int16x8_from_private(a_[3]) } };
135     Возвращает s_
```

<a id="sym-2099879"></a>

## simde_vld1q_s32_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x4.h, строка 145 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4x4_t simde_vld1q_s32_x4(int32_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 145–162

```
146 Ветка препроцессора — #if \
147   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
150   Возвращает vld1q_s32_x4(ptr)
151   Ветка препроцессора — #else
152     Объявляет — simde_int32x4_private a_[4];
153     Цикл — for (size_t i = 0; i < 16; i++)
154       Записывает в a_[i / 4].values[i % 4] значение ptr[i]
156     Объявляет — simde_int32x4x4_t s_ = { { simde_int32x4_from_private(a_[0]), simde_int32x4_from_private(a_[1]), simde_int32x4_from_private(a_[2]), simde_int32x4_from_private(a_[3]) } };
160     Возвращает s_
```

<a id="sym-2099880"></a>

## simde_vld1q_s64_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x4.h, строка 170 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2x4_t simde_vld1q_s64_x4(int64_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 170–187

```
171 Ветка препроцессора — #if \
172   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
175   Возвращает vld1q_s64_x4(ptr)
176   Ветка препроцессора — #else
177     Объявляет — simde_int64x2_private a_[4];
178     Цикл — for (size_t i = 0; i < 8; i++)
179       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
181     Объявляет — simde_int64x2x4_t s_ = { { simde_int64x2_from_private(a_[0]), simde_int64x2_from_private(a_[1]), simde_int64x2_from_private(a_[1]), simde_int64x2_from_private(a_[1]) } };
185     Возвращает s_
```

<a id="sym-2099881"></a>

## simde_vld1q_u8_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x4.h, строка 195 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16x4_t simde_vld1q_u8_x4(uint8_t const ptr[HEDLEY_ARRAY_PARAM (64)])
```

AST · строки 195–212

```
196 Ветка препроцессора — #if \
197   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
200   Возвращает vld1q_u8_x4(ptr)
201   Ветка препроцессора — #else
202     Объявляет — simde_uint8x16_private a_[4];
203     Цикл — for (size_t i = 0; i < 64; i++)
204       Записывает в a_[i / 16].values[i % 16] значение ptr[i]
206     Объявляет — simde_uint8x16x4_t s_ = { { simde_uint8x16_from_private(a_[0]), simde_uint8x16_from_private(a_[1]), simde_uint8x16_from_private(a_[2]), simde_uint8x16_from_private(a_[3]) } };
210     Возвращает s_
```

<a id="sym-2099882"></a>

## simde_vld1q_u16_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x4.h, строка 220 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8x4_t simde_vld1q_u16_x4(uint16_t const ptr[HEDLEY_ARRAY_PARAM (32)])
```

AST · строки 220–237

```
221 Ветка препроцессора — #if \
222   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
225   Возвращает vld1q_u16_x4(ptr)
226   Ветка препроцессора — #else
227     Объявляет — simde_uint16x8_private a_[4];
228     Цикл — for (size_t i = 0; i < 32; i++)
229       Записывает в a_[i / 8].values[i % 8] значение ptr[i]
231     Объявляет — simde_uint16x8x4_t s_ = { { simde_uint16x8_from_private(a_[0]), simde_uint16x8_from_private(a_[1]), simde_uint16x8_from_private(a_[2]), simde_uint16x8_from_private(a_[3]) } };
235     Возвращает s_
```

<a id="sym-2099883"></a>

## simde_vld1q_u32_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x4.h, строка 245 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4x4_t simde_vld1q_u32_x4(uint32_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 245–262

```
246 Ветка препроцессора — #if \
247   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
250   Возвращает vld1q_u32_x4(ptr)
251   Ветка препроцессора — #else
252     Объявляет — simde_uint32x4_private a_[4];
253     Цикл — for (size_t i = 0; i < 16; i++)
254       Записывает в a_[i / 4].values[i % 4] значение ptr[i]
256     Объявляет — simde_uint32x4x4_t s_ = { { simde_uint32x4_from_private(a_[0]), simde_uint32x4_from_private(a_[1]), simde_uint32x4_from_private(a_[2]), simde_uint32x4_from_private(a_[3]) } };
260     Возвращает s_
```

<a id="sym-2099884"></a>

## simde_vld1q_u64_x4

Source/ThirdParty/simde/include/simde/arm/neon/ld1q_x4.h, строка 270 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2x4_t simde_vld1q_u64_x4(uint64_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 270–287

```
271 Ветка препроцессора — #if \
272   Операция — defined(SIMDE_ARM_NEON_A32V7_NATIVE) && \ (!defined(HEDLEY_GCC_VERSION) || (HEDLEY_GCC_VERSION_CHECK(8,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE))) && \ (!defined(__clang__) || (SIMDE_DETECT_CLANG_VERSION_CHECK(7,0,0) && defined(SIMDE_ARM_NEON_A64V8_NATIVE)))
275   Возвращает vld1q_u64_x4(ptr)
276   Ветка препроцессора — #else
277     Объявляет — simde_uint64x2_private a_[4];
278     Цикл — for (size_t i = 0; i < 8; i++)
279       Записывает в a_[i / 2].values[i % 2] значение ptr[i]
281     Объявляет — simde_uint64x2x4_t s_ = { { simde_uint64x2_from_private(a_[0]), simde_uint64x2_from_private(a_[1]), simde_uint64x2_from_private(a_[2]), simde_uint64x2_from_private(a_[3]) } };
285     Возвращает s_
```

<a id="sym-2099885"></a>

## simde_vld2_s8

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 46 · function

```
simde_vld2_s8(int8_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 46–82

```
47 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
48   Возвращает vld2_s8(ptr)
49   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
50     Объявляет — v128_t a = wasm_v128_load(ptr);
51     Объявляет — simde_int8x16_private q_;
52     Записывает в q_.v128 значение wasm_i8x16_shuffle(a, a, 0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15)
53     Объявляет — simde_int8x16_t q = simde_int8x16_from_private(q_);
55     Объявляет — simde_int8x8x2_t u = { simde_vget_low_s8(q), simde_vget_high_s8(q) };
59     Возвращает u
60     Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128) && defined(SIMDE_SHUFFLE_VECTOR_)
61       Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(simde_vld1q_s8(ptr));
62       Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(8, 16, a_.values, a_.values, 0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15)
63       Объявляет — simde_int8x8x2_t r;
64       Вызывает simde_memcpy(&r, &a_, sizeof(r))
65       Возвращает r
66       Ветка препроцессора — #else
67         Объявляет — simde_int8x8_private r_[2];
69         Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
70           Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
71             Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
75         Объявляет — simde_int8x8x2_t r = { { simde_int8x8_from_private(r_[0]), simde_int8x8_from_private(r_[1]), } };
80         Возвращает r
```

<a id="sym-2099886"></a>

## simde_vld2_s16

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 90 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4x2_t simde_vld2_s16(int16_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST с фрагментами · строки 90–122

```
91 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
92   Возвращает vld2_s16(ptr)
93   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128) && defined(SIMDE_SHUFFLE_VECTOR_)
94     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(simde_vld1q_s16(ptr));
95     Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(16, 16, a_.values, a_.values, 0, 2, 4, 6, 1, 3, 5, 7)
96     Объявляет — simde_int16x4x2_t r;
97     Вызывает simde_memcpy(&r, &a_, sizeof(r))
98     Возвращает r
99     Ветка препроцессора — #else
100       Ветка препроцессора — #if defined(SIMDE_DIAGNOSTIC_DISABLE_UNINITIALIZED_) && HEDLEY_GCC_VERSION_CHECK(12,0,0)
101         Объявляет — HEDLEY_DIAGNOSTIC_PUSH SIMDE_DIAGNOSTIC_DISABLE_UNINITIALIZED_
104       Объявляет — simde_int16x4_private r_[2];
106       Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
107         Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
108           Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
111       Ветка препроцессора — #if defined(SIMDE_DIAGNOSTIC_DISABLE_UNINITIALIZED_) && HEDLEY_GCC_VERSION_CHECK(12,0,0)
112         Операция — HEDLEY_DIAGNOSTIC_POP
115       Объявляет — simde_int16x4x2_t r = { { simde_int16x4_from_private(r_[0]), simde_int16x4_from_private(r_[1]), } };
120       Возвращает r
```

<a id="sym-2099887"></a>

## simde_vld2_s32

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 130 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2x2_t simde_vld2_s32(int32_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 130–155

```
131 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
132   Возвращает vld2_s32(ptr)
133   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128) && defined(SIMDE_SHUFFLE_VECTOR_)
134     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(simde_vld1q_s32(ptr));
135     Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, a_.values, 0, 2, 1, 3)
136     Объявляет — simde_int32x2x2_t r;
137     Вызывает simde_memcpy(&r, &a_, sizeof(r))
138     Возвращает r
139     Ветка препроцессора — #else
140       Объявляет — simde_int32x2_private r_[2];
142       Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
143         Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
144           Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
148       Объявляет — simde_int32x2x2_t r = { { simde_int32x2_from_private(r_[0]), simde_int32x2_from_private(r_[1]), } };
153       Возвращает r
```

<a id="sym-2099888"></a>

## simde_vld2_s64

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 163 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1x2_t simde_vld2_s64(int64_t const ptr[HEDLEY_ARRAY_PARAM (2)])
```

AST · строки 163–188

```
164 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
165   Возвращает vld2_s64(ptr)
166   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128) && defined(SIMDE_SHUFFLE_VECTOR_)
167     Объявляет — simde_int64x2_private a_ = simde_int64x2_to_private(simde_vld1q_s64(ptr));
168     Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, a_.values, 0, 1)
169     Объявляет — simde_int64x1x2_t r;
170     Вызывает simde_memcpy(&r, &a_, sizeof(r))
171     Возвращает r
172     Ветка препроцессора — #else
173       Объявляет — simde_int64x1_private r_[2];
175       Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
176         Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
177           Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
181       Объявляет — simde_int64x1x2_t r = { { simde_int64x1_from_private(r_[0]), simde_int64x1_from_private(r_[1]), } };
186       Возвращает r
```

<a id="sym-2099889"></a>

## simde_vld2_u8

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 196 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8x2_t simde_vld2_u8(uint8_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 196–232

```
197 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
198   Возвращает vld2_u8(ptr)
199   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
200     Объявляет — v128_t a = wasm_v128_load(ptr);
201     Объявляет — simde_uint8x16_private q_;
202     Записывает в q_.v128 значение wasm_i8x16_shuffle(a, a, 0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15)
203     Объявляет — simde_uint8x16_t q = simde_uint8x16_from_private(q_);
205     Объявляет — simde_uint8x8x2_t u = { simde_vget_low_u8(q), simde_vget_high_u8(q) };
209     Возвращает u
210     Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128) && defined(SIMDE_SHUFFLE_VECTOR_)
211       Объявляет — simde_uint8x16_private a_ = simde_uint8x16_to_private(simde_vld1q_u8(ptr));
212       Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(8, 16, a_.values, a_.values, 0, 2, 4, 6, 8, 10, 12, 14, 1, 3, 5, 7, 9, 11, 13, 15)
213       Объявляет — simde_uint8x8x2_t r;
214       Вызывает simde_memcpy(&r, &a_, sizeof(r))
215       Возвращает r
216       Ветка препроцессора — #else
217         Объявляет — simde_uint8x8_private r_[2];
219         Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
220           Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
221             Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
225         Объявляет — simde_uint8x8x2_t r = { { simde_uint8x8_from_private(r_[0]), simde_uint8x8_from_private(r_[1]), } };
230         Возвращает r
```

<a id="sym-2099890"></a>

## simde_vld2_u16

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 240 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4x2_t simde_vld2_u16(uint16_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST с фрагментами · строки 240–272

```
241 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
242   Возвращает vld2_u16(ptr)
243   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128) && defined(SIMDE_SHUFFLE_VECTOR_)
244     Объявляет — simde_uint16x8_private a_ = simde_uint16x8_to_private(simde_vld1q_u16(ptr));
245     Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(16, 16, a_.values, a_.values, 0, 2, 4, 6, 1, 3, 5, 7)
246     Объявляет — simde_uint16x4x2_t r;
247     Вызывает simde_memcpy(&r, &a_, sizeof(r))
248     Возвращает r
249     Ветка препроцессора — #else
250       Ветка препроцессора — #if defined(SIMDE_DIAGNOSTIC_DISABLE_UNINITIALIZED_) && HEDLEY_GCC_VERSION_CHECK(12,0,0)
251         Объявляет — HEDLEY_DIAGNOSTIC_PUSH SIMDE_DIAGNOSTIC_DISABLE_UNINITIALIZED_
254       Объявляет — simde_uint16x4_private r_[2];
256       Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
257         Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
258           Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
261       Ветка препроцессора — #if defined(SIMDE_DIAGNOSTIC_DISABLE_UNINITIALIZED_) && HEDLEY_GCC_VERSION_CHECK(12,0,0)
262         Операция — HEDLEY_DIAGNOSTIC_POP
265       Объявляет — simde_uint16x4x2_t r = { { simde_uint16x4_from_private(r_[0]), simde_uint16x4_from_private(r_[1]), } };
270       Возвращает r
```

<a id="sym-2099891"></a>

## simde_vld2_u32

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 280 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2x2_t simde_vld2_u32(uint32_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 280–305

```
281 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
282   Возвращает vld2_u32(ptr)
283   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128) && defined(SIMDE_SHUFFLE_VECTOR_)
284     Объявляет — simde_uint32x4_private a_ = simde_uint32x4_to_private(simde_vld1q_u32(ptr));
285     Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, a_.values, 0, 2, 1, 3)
286     Объявляет — simde_uint32x2x2_t r;
287     Вызывает simde_memcpy(&r, &a_, sizeof(r))
288     Возвращает r
289     Ветка препроцессора — #else
290       Объявляет — simde_uint32x2_private r_[2];
292       Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
293         Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
294           Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
298       Объявляет — simde_uint32x2x2_t r = { { simde_uint32x2_from_private(r_[0]), simde_uint32x2_from_private(r_[1]), } };
303       Возвращает r
```

<a id="sym-2099892"></a>

## simde_vld2_u64

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 313 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1x2_t simde_vld2_u64(uint64_t const ptr[HEDLEY_ARRAY_PARAM (2)])
```

AST · строки 313–338

```
314 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
315   Возвращает vld2_u64(ptr)
316   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128) && defined(SIMDE_SHUFFLE_VECTOR_)
317     Объявляет — simde_uint64x2_private a_ = simde_uint64x2_to_private(simde_vld1q_u64(ptr));
318     Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, a_.values, 0, 1)
319     Объявляет — simde_uint64x1x2_t r;
320     Вызывает simde_memcpy(&r, &a_, sizeof(r))
321     Возвращает r
322     Ветка препроцессора — #else
323       Объявляет — simde_uint64x1_private r_[2];
325       Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
326         Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
327           Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
331       Объявляет — simde_uint64x1x2_t r = { { simde_uint64x1_from_private(r_[0]), simde_uint64x1_from_private(r_[1]), } };
336       Возвращает r
```

<a id="sym-2099893"></a>

## simde_vld2_f32

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 346 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2x2_t simde_vld2_f32(simde_float32_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 346–371

```
347 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
348   Возвращает vld2_f32(ptr)
349   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128) && defined(SIMDE_SHUFFLE_VECTOR_)
350     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(simde_vld1q_f32(ptr));
351     Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(32, 16, a_.values, a_.values, 0, 2, 1, 3)
352     Объявляет — simde_float32x2x2_t r;
353     Вызывает simde_memcpy(&r, &a_, sizeof(r))
354     Возвращает r
355     Ветка препроцессора — #else
356       Объявляет — simde_float32x2_private r_[2];
358       Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
359         Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
360           Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
364       Объявляет — simde_float32x2x2_t r = { { simde_float32x2_from_private(r_[0]), simde_float32x2_from_private(r_[1]), } };
369       Возвращает r
```

<a id="sym-2099894"></a>

## simde_vld2_f64

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 379 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1x2_t simde_vld2_f64(simde_float64_t const ptr[HEDLEY_ARRAY_PARAM (2)])
```

AST · строки 379–404

```
380 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
381   Возвращает vld2_f64(ptr)
382   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128) && defined(SIMDE_SHUFFLE_VECTOR_)
383     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(simde_vld1q_f64(ptr));
384     Записывает в a_.values значение SIMDE_SHUFFLE_VECTOR_(64, 16, a_.values, a_.values, 0, 1)
385     Объявляет — simde_float64x1x2_t r;
386     Вызывает simde_memcpy(&r, &a_, sizeof(r))
387     Возвращает r
388     Ветка препроцессора — #else
389       Объявляет — simde_float64x1_private r_[2];
391       Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
392         Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
393           Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
397       Объявляет — simde_float64x1x2_t r = { { simde_float64x1_from_private(r_[0]), simde_float64x1_from_private(r_[1]), } };
402       Возвращает r
```

<a id="sym-2099895"></a>

## simde_vld2q_s8

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 412 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16x2_t simde_vld2q_s8(int8_t const ptr[HEDLEY_ARRAY_PARAM (32)])
```

AST · строки 412–437

```
413 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
414   Возвращает vld2q_s8(ptr)
415   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
416     Возвращает simde_vuzpq_s8( simde_vld1q_s8(&(ptr[0])), simde_vld1q_s8(&(ptr[16])) )
421     Ветка препроцессора — #else
422       Объявляет — simde_int8x16_private r_[2];
424       Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
425         Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
426           Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
430       Объявляет — simde_int8x16x2_t r = { { simde_int8x16_from_private(r_[0]), simde_int8x16_from_private(r_[1]), } };
435       Возвращает r
```

<a id="sym-2099896"></a>

## simde_vld2q_s32

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 445 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4x2_t simde_vld2q_s32(int32_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST с фрагментами · строки 445–477

```
446 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
447   Возвращает vld2q_s32(ptr)
448   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
449     Возвращает simde_vuzpq_s32( simde_vld1q_s32(&(ptr[0])), simde_vld1q_s32(&(ptr[4])) )
454     Ветка препроцессора — #else
455       Ветка препроцессора — #if defined(SIMDE_DIAGNOSTIC_DISABLE_UNINITIALIZED_) && HEDLEY_GCC_VERSION_CHECK(12,0,0)
456         Объявляет — HEDLEY_DIAGNOSTIC_PUSH SIMDE_DIAGNOSTIC_DISABLE_UNINITIALIZED_
459       Объявляет — simde_int32x4_private r_[2];
461       Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
462         Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
463           Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
466       Ветка препроцессора — #if defined(SIMDE_DIAGNOSTIC_DISABLE_UNINITIALIZED_) && HEDLEY_GCC_VERSION_CHECK(12,0,0)
467         Операция — HEDLEY_DIAGNOSTIC_POP
470       Объявляет — simde_int32x4x2_t r = { { simde_int32x4_from_private(r_[0]), simde_int32x4_from_private(r_[1]), } };
475       Возвращает r
```

<a id="sym-2099897"></a>

## simde_vld2q_s16

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 485 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8x2_t simde_vld2q_s16(int16_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 485–510

```
486 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
487   Возвращает vld2q_s16(ptr)
488   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
489     Возвращает simde_vuzpq_s16( simde_vld1q_s16(&(ptr[0])), simde_vld1q_s16(&(ptr[8])) )
494     Ветка препроцессора — #else
495       Объявляет — simde_int16x8_private r_[2];
497       Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
498         Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
499           Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
503       Объявляет — simde_int16x8x2_t r = { { simde_int16x8_from_private(r_[0]), simde_int16x8_from_private(r_[1]), } };
508       Возвращает r
```

<a id="sym-2099898"></a>

## simde_vld2q_s64

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 518 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2x2_t simde_vld2q_s64(int64_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 518–537

```
519 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
520   Возвращает vld2q_s64(ptr)
521   Ветка препроцессора — #else
522     Объявляет — simde_int64x2_private r_[2];
524     Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
525       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
526         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
530     Объявляет — simde_int64x2x2_t r = { { simde_int64x2_from_private(r_[0]), simde_int64x2_from_private(r_[1]), } };
535     Возвращает r
```

<a id="sym-2099899"></a>

## simde_vld2q_u8

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 545 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16x2_t simde_vld2q_u8(uint8_t const ptr[HEDLEY_ARRAY_PARAM (32)])
```

AST · строки 545–570

```
546 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
547   Возвращает vld2q_u8(ptr)
548   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
549     Возвращает simde_vuzpq_u8( simde_vld1q_u8(&(ptr[ 0])), simde_vld1q_u8(&(ptr[16])) )
554     Ветка препроцессора — #else
555       Объявляет — simde_uint8x16_private r_[2];
557       Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
558         Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
559           Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
563       Объявляет — simde_uint8x16x2_t r = { { simde_uint8x16_from_private(r_[0]), simde_uint8x16_from_private(r_[1]), } };
568       Возвращает r
```

<a id="sym-2099900"></a>

## simde_vld2q_u16

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 578 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8x2_t simde_vld2q_u16(uint16_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 578–603

```
579 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
580   Возвращает vld2q_u16(ptr)
581   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
582     Возвращает simde_vuzpq_u16( simde_vld1q_u16(&(ptr[0])), simde_vld1q_u16(&(ptr[8])) )
587     Ветка препроцессора — #else
588       Объявляет — simde_uint16x8_private r_[2];
590       Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
591         Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
592           Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
596       Объявляет — simde_uint16x8x2_t r = { { simde_uint16x8_from_private(r_[0]), simde_uint16x8_from_private(r_[1]), } };
601       Возвращает r
```

<a id="sym-2099901"></a>

## simde_vld2q_u32

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 611 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4x2_t simde_vld2q_u32(uint32_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST с фрагментами · строки 611–643

```
612 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
613   Возвращает vld2q_u32(ptr)
614   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
615     Возвращает simde_vuzpq_u32( simde_vld1q_u32(&(ptr[0])), simde_vld1q_u32(&(ptr[4])) )
620     Ветка препроцессора — #else
621       Ветка препроцессора — #if defined(SIMDE_DIAGNOSTIC_DISABLE_UNINITIALIZED_) && HEDLEY_GCC_VERSION_CHECK(12,0,0)
622         Объявляет — HEDLEY_DIAGNOSTIC_PUSH SIMDE_DIAGNOSTIC_DISABLE_UNINITIALIZED_
625       Объявляет — simde_uint32x4_private r_[2];
627       Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
628         Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
629           Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
632       Ветка препроцессора — #if defined(SIMDE_DIAGNOSTIC_DISABLE_UNINITIALIZED_) && HEDLEY_GCC_VERSION_CHECK(12,0,0)
633         Операция — HEDLEY_DIAGNOSTIC_POP
636       Объявляет — simde_uint32x4x2_t r = { { simde_uint32x4_from_private(r_[0]), simde_uint32x4_from_private(r_[1]), } };
641       Возвращает r
```

<a id="sym-2099902"></a>

## simde_vld2q_u64

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 651 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2x2_t simde_vld2q_u64(uint64_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 651–670

```
652 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
653   Возвращает vld2q_u64(ptr)
654   Ветка препроцессора — #else
655     Объявляет — simde_uint64x2_private r_[2];
657     Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
658       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
659         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
663     Объявляет — simde_uint64x2x2_t r = { { simde_uint64x2_from_private(r_[0]), simde_uint64x2_from_private(r_[1]), } };
668     Возвращает r
```

<a id="sym-2099903"></a>

## simde_vld2q_f32

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 678 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4x2_t simde_vld2q_f32(simde_float32_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST с фрагментами · строки 678–710

```
679 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
680   Возвращает vld2q_f32(ptr)
681   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE_GE(128)
682     Возвращает simde_vuzpq_f32( simde_vld1q_f32(&(ptr[0])), simde_vld1q_f32(&(ptr[4])) )
687     Ветка препроцессора — #else
688       Ветка препроцессора — #if defined(SIMDE_DIAGNOSTIC_DISABLE_UNINITIALIZED_) && HEDLEY_GCC_VERSION_CHECK(12,0,0)
689         Объявляет — HEDLEY_DIAGNOSTIC_PUSH SIMDE_DIAGNOSTIC_DISABLE_UNINITIALIZED_
692       Объявляет — simde_float32x4_private r_[2];
694       Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])); i++)
695         Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
696           Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
699       Ветка препроцессора — #if defined(SIMDE_DIAGNOSTIC_DISABLE_UNINITIALIZED_) && HEDLEY_GCC_VERSION_CHECK(12,0,0)
700         Операция — HEDLEY_DIAGNOSTIC_POP
703       Объявляет — simde_float32x4x2_t r = { { simde_float32x4_from_private(r_[0]), simde_float32x4_from_private(r_[1]), } };
708       Возвращает r
```

<a id="sym-2099904"></a>

## simde_vld2q_f64

Source/ThirdParty/simde/include/simde/arm/neon/ld2.h, строка 718 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2x2_t simde_vld2q_f64(simde_float64_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 718–737

```
719 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
720   Возвращает vld2q_f64(ptr)
721   Ветка препроцессора — #else
722     Объявляет — simde_float64x2_private r_[2];
724     Цикл — for (size_t i = 0 ; i < (sizeof(r_) / sizeof(r_[0])) ; i++)
725       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
726         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
730     Объявляет — simde_float64x2x2_t r = { { simde_float64x2_from_private(r_[0]), simde_float64x2_from_private(r_[1]), } };
735     Возвращает r
```

<a id="sym-2099905"></a>

## simde_vld3_f32

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 45 · function

```
simde_vld3_f32(simde_float32 const * ptr)
```

AST · строки 45–65

```
46 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
47   Возвращает vld3_f32(ptr)
48   Ветка препроцессора — #else
49     Объявляет — simde_float32x2_private r_[3];
51     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
52       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
53         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
57     Объявляет — simde_float32x2x3_t r = { { simde_float32x2_from_private(r_[0]), simde_float32x2_from_private(r_[1]), simde_float32x2_from_private(r_[2]) } };
63     Возвращает r
```

<a id="sym-2099906"></a>

## simde_vld3_f64

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 73 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1x3_t simde_vld3_f64(simde_float64 const * ptr)
```

AST · строки 73–93

```
74 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
75   Возвращает vld3_f64(ptr)
76   Ветка препроцессора — #else
77     Объявляет — simde_float64x1_private r_[3];
79     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
80       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
81         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
85     Объявляет — simde_float64x1x3_t r = { { simde_float64x1_from_private(r_[0]), simde_float64x1_from_private(r_[1]), simde_float64x1_from_private(r_[2]) } };
91     Возвращает r
```

<a id="sym-2099907"></a>

## simde_vld3_s8

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 101 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8x3_t simde_vld3_s8(int8_t const * ptr)
```

AST · строки 101–121

```
102 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
103   Возвращает vld3_s8(ptr)
104   Ветка препроцессора — #else
105     Объявляет — simde_int8x8_private r_[3];
107     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
108       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
109         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
113     Объявляет — simde_int8x8x3_t r = { { simde_int8x8_from_private(r_[0]), simde_int8x8_from_private(r_[1]), simde_int8x8_from_private(r_[2]) } };
119     Возвращает r
```

<a id="sym-2099908"></a>

## simde_vld3_s16

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 129 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4x3_t simde_vld3_s16(int16_t const * ptr)
```

AST · строки 129–149

```
130 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
131   Возвращает vld3_s16(ptr)
132   Ветка препроцессора — #else
133     Объявляет — simde_int16x4_private r_[3];
135     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
136       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
137         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
141     Объявляет — simde_int16x4x3_t r = { { simde_int16x4_from_private(r_[0]), simde_int16x4_from_private(r_[1]), simde_int16x4_from_private(r_[2]) } };
147     Возвращает r
```

<a id="sym-2099909"></a>

## simde_vld3_s32

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 157 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2x3_t simde_vld3_s32(int32_t const * ptr)
```

AST · строки 157–177

```
158 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
159   Возвращает vld3_s32(ptr)
160   Ветка препроцессора — #else
161     Объявляет — simde_int32x2_private r_[3];
163     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
164       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
165         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
169     Объявляет — simde_int32x2x3_t r = { { simde_int32x2_from_private(r_[0]), simde_int32x2_from_private(r_[1]), simde_int32x2_from_private(r_[2]) } };
175     Возвращает r
```

<a id="sym-2099910"></a>

## simde_vld3_s64

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 185 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1x3_t simde_vld3_s64(int64_t const * ptr)
```

AST · строки 185–205

```
186 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
187   Возвращает vld3_s64(ptr)
188   Ветка препроцессора — #else
189     Объявляет — simde_int64x1_private r_[3];
191     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
192       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
193         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
197     Объявляет — simde_int64x1x3_t r = { { simde_int64x1_from_private(r_[0]), simde_int64x1_from_private(r_[1]), simde_int64x1_from_private(r_[2]) } };
203     Возвращает r
```

<a id="sym-2099911"></a>

## simde_vld3_u8

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 213 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8x3_t simde_vld3_u8(uint8_t const * ptr)
```

AST · строки 213–233

```
214 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
215   Возвращает vld3_u8(ptr)
216   Ветка препроцессора — #else
217     Объявляет — simde_uint8x8_private r_[3];
219     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
220       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
221         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
225     Объявляет — simde_uint8x8x3_t r = { { simde_uint8x8_from_private(r_[0]), simde_uint8x8_from_private(r_[1]), simde_uint8x8_from_private(r_[2]) } };
231     Возвращает r
```

<a id="sym-2099912"></a>

## simde_vld3_u16

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 241 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4x3_t simde_vld3_u16(uint16_t const * ptr)
```

AST · строки 241–261

```
242 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
243   Возвращает vld3_u16(ptr)
244   Ветка препроцессора — #else
245     Объявляет — simde_uint16x4_private r_[3];
247     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
248       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
249         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
253     Объявляет — simde_uint16x4x3_t r = { { simde_uint16x4_from_private(r_[0]), simde_uint16x4_from_private(r_[1]), simde_uint16x4_from_private(r_[2]) } };
259     Возвращает r
```

<a id="sym-2099913"></a>

## simde_vld3_u32

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 269 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2x3_t simde_vld3_u32(uint32_t const * ptr)
```

AST · строки 269–289

```
270 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
271   Возвращает vld3_u32(ptr)
272   Ветка препроцессора — #else
273     Объявляет — simde_uint32x2_private r_[3];
275     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
276       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
277         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
281     Объявляет — simde_uint32x2x3_t r = { { simde_uint32x2_from_private(r_[0]), simde_uint32x2_from_private(r_[1]), simde_uint32x2_from_private(r_[2]) } };
287     Возвращает r
```

<a id="sym-2099914"></a>

## simde_vld3_u64

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 297 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1x3_t simde_vld3_u64(uint64_t const * ptr)
```

AST · строки 297–317

```
298 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
299   Возвращает vld3_u64(ptr)
300   Ветка препроцессора — #else
301     Объявляет — simde_uint64x1_private r_[3];
303     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
304       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
305         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
309     Объявляет — simde_uint64x1x3_t r = { { simde_uint64x1_from_private(r_[0]), simde_uint64x1_from_private(r_[1]), simde_uint64x1_from_private(r_[2]) } };
315     Возвращает r
```

<a id="sym-2099915"></a>

## simde_vld3q_f32

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 325 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4x3_t simde_vld3q_f32(simde_float32 const * ptr)
```

AST · строки 325–345

```
326 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
327   Возвращает vld3q_f32(ptr)
328   Ветка препроцессора — #else
329     Объявляет — simde_float32x4_private r_[3];
331     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
332       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
333         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
337     Объявляет — simde_float32x4x3_t r = { { simde_float32x4_from_private(r_[0]), simde_float32x4_from_private(r_[1]), simde_float32x4_from_private(r_[2]) } };
343     Возвращает r
```

<a id="sym-2099916"></a>

## simde_vld3q_f64

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 353 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2x3_t simde_vld3q_f64(simde_float64 const * ptr)
```

AST · строки 353–373

```
354 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
355   Возвращает vld3q_f64(ptr)
356   Ветка препроцессора — #else
357     Объявляет — simde_float64x2_private r_[3];
359     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
360       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
361         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
365     Объявляет — simde_float64x2x3_t r = { { simde_float64x2_from_private(r_[0]), simde_float64x2_from_private(r_[1]), simde_float64x2_from_private(r_[2]) } };
371     Возвращает r
```

<a id="sym-2099917"></a>

## simde_vld3q_s8

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 381 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16x3_t simde_vld3q_s8(int8_t const * ptr)
```

AST · строки 381–401

```
382 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
383   Возвращает vld3q_s8(ptr)
384   Ветка препроцессора — #else
385     Объявляет — simde_int8x16_private r_[3];
387     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
388       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
389         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
393     Объявляет — simde_int8x16x3_t r = { { simde_int8x16_from_private(r_[0]), simde_int8x16_from_private(r_[1]), simde_int8x16_from_private(r_[2]) } };
399     Возвращает r
```

<a id="sym-2099918"></a>

## simde_vld3q_s16

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 409 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8x3_t simde_vld3q_s16(int16_t const * ptr)
```

AST · строки 409–429

```
410 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
411   Возвращает vld3q_s16(ptr)
412   Ветка препроцессора — #else
413     Объявляет — simde_int16x8_private r_[3];
415     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
416       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
417         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
421     Объявляет — simde_int16x8x3_t r = { { simde_int16x8_from_private(r_[0]), simde_int16x8_from_private(r_[1]), simde_int16x8_from_private(r_[2]) } };
427     Возвращает r
```

<a id="sym-2099919"></a>

## simde_vld3q_s32

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 437 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4x3_t simde_vld3q_s32(int32_t const * ptr)
```

AST · строки 437–457

```
438 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
439   Возвращает vld3q_s32(ptr)
440   Ветка препроцессора — #else
441     Объявляет — simde_int32x4_private r_[3];
443     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
444       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
445         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
449     Объявляет — simde_int32x4x3_t r = { { simde_int32x4_from_private(r_[0]), simde_int32x4_from_private(r_[1]), simde_int32x4_from_private(r_[2]) } };
455     Возвращает r
```

<a id="sym-2099920"></a>

## simde_vld3q_s64

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 465 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2x3_t simde_vld3q_s64(int64_t const * ptr)
```

AST · строки 465–485

```
466 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
467   Возвращает vld3q_s64(ptr)
468   Ветка препроцессора — #else
469     Объявляет — simde_int64x2_private r_[3];
471     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
472       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
473         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
477     Объявляет — simde_int64x2x3_t r = { { simde_int64x2_from_private(r_[0]), simde_int64x2_from_private(r_[1]), simde_int64x2_from_private(r_[2]) } };
483     Возвращает r
```

<a id="sym-2099921"></a>

## simde_vld3q_u8

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 494 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16x3_t simde_vld3q_u8(uint8_t const * ptr)
```

AST · строки 494–514

```
495 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
496   Возвращает vld3q_u8(ptr)
497   Ветка препроцессора — #else
498     Объявляет — simde_uint8x16_private r_[3];
500     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
501       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
502         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
506     Объявляет — simde_uint8x16x3_t r = { { simde_uint8x16_from_private(r_[0]), simde_uint8x16_from_private(r_[1]), simde_uint8x16_from_private(r_[2]) } };
512     Возвращает r
```

<a id="sym-2099922"></a>

## simde_vld3q_u16

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 522 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8x3_t simde_vld3q_u16(uint16_t const * ptr)
```

AST · строки 522–542

```
523 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
524   Возвращает vld3q_u16(ptr)
525   Ветка препроцессора — #else
526     Объявляет — simde_uint16x8_private r_[3];
528     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
529       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
530         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
534     Объявляет — simde_uint16x8x3_t r = { { simde_uint16x8_from_private(r_[0]), simde_uint16x8_from_private(r_[1]), simde_uint16x8_from_private(r_[2]) } };
540     Возвращает r
```

<a id="sym-2099923"></a>

## simde_vld3q_u32

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 550 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4x3_t simde_vld3q_u32(uint32_t const * ptr)
```

AST · строки 550–570

```
551 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
552   Возвращает vld3q_u32(ptr)
553   Ветка препроцессора — #else
554     Объявляет — simde_uint32x4_private r_[3];
556     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
557       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
558         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
562     Объявляет — simde_uint32x4x3_t r = { { simde_uint32x4_from_private(r_[0]), simde_uint32x4_from_private(r_[1]), simde_uint32x4_from_private(r_[2]) } };
568     Возвращает r
```

<a id="sym-2099924"></a>

## simde_vld3q_u64

Source/ThirdParty/simde/include/simde/arm/neon/ld3.h, строка 578 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2x3_t simde_vld3q_u64(uint64_t const * ptr)
```

AST · строки 578–598

```
579 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
580   Возвращает vld3q_u64(ptr)
581   Ветка препроцессора — #else
582     Объявляет — simde_uint64x2_private r_[3];
584     Цикл — for (size_t i = 0; i < (sizeof(r_) / sizeof(r_[0])); i++)
585       Цикл — for (size_t j = 0 ; j < (sizeof(r_[0].values) / sizeof(r_[0].values[0])) ; j++)
586         Записывает в r_[i].values[j] значение ptr[i + (j * (sizeof(r_) / sizeof(r_[0])))]
590     Объявляет — simde_uint64x2x3_t r = { { simde_uint64x2_from_private(r_[0]), simde_uint64x2_from_private(r_[1]), simde_uint64x2_from_private(r_[2]) } };
596     Возвращает r
```

<a id="sym-2099925"></a>

## simde_vld4_f32

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 44 · function

```
simde_vld4_f32(simde_float32 const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 44–56

```
45 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
46   Возвращает vld4_f32(ptr)
47   Ветка препроцессора — #else
48     Объявляет — simde_float32x2_private a_[4];
49     Цикл — for (size_t i = 0; i < (sizeof(simde_float32x2_t) / sizeof(*ptr)) * 4 ; i++)
50       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
52     Объявляет — simde_float32x2x4_t s_ = { { simde_float32x2_from_private(a_[0]), simde_float32x2_from_private(a_[1]), simde_float32x2_from_private(a_[2]), simde_float32x2_from_private(a_[3]) } };
54     Возвращает (s_)
```

<a id="sym-2099926"></a>

## simde_vld4_f64

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 64 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1x4_t simde_vld4_f64(simde_float64 const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 64–76

```
65 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
66   Возвращает vld4_f64(ptr)
67   Ветка препроцессора — #else
68     Объявляет — simde_float64x1_private a_[4];
69     Цикл — for (size_t i = 0; i < (sizeof(simde_float64x1_t) / sizeof(*ptr)) * 4 ; i++)
70       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
72     Объявляет — simde_float64x1x4_t s_ = { { simde_float64x1_from_private(a_[0]), simde_float64x1_from_private(a_[1]), simde_float64x1_from_private(a_[2]), simde_float64x1_from_private(a_[3]) } };
74     Возвращает s_
```

<a id="sym-2099927"></a>

## simde_vld4_s8

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 84 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8x4_t simde_vld4_s8(int8_t const ptr[HEDLEY_ARRAY_PARAM (32)])
```

AST · строки 84–96

```
85 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
86   Возвращает vld4_s8(ptr)
87   Ветка препроцессора — #else
88     Объявляет — simde_int8x8_private a_[4];
89     Цикл — for (size_t i = 0; i < (sizeof(simde_int8x8_t) / sizeof(*ptr)) * 4 ; i++)
90       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
92     Объявляет — simde_int8x8x4_t s_ = { { simde_int8x8_from_private(a_[0]), simde_int8x8_from_private(a_[1]), simde_int8x8_from_private(a_[2]), simde_int8x8_from_private(a_[3]) } };
94     Возвращает s_
```

<a id="sym-2099928"></a>

## simde_vld4_s16

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 104 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4x4_t simde_vld4_s16(int16_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 104–116

```
105 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
106   Возвращает vld4_s16(ptr)
107   Ветка препроцессора — #else
108     Объявляет — simde_int16x4_private a_[4];
109     Цикл — for (size_t i = 0; i < (sizeof(simde_int16x4_t) / sizeof(*ptr)) * 4 ; i++)
110       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
112     Объявляет — simde_int16x4x4_t s_ = { { simde_int16x4_from_private(a_[0]), simde_int16x4_from_private(a_[1]), simde_int16x4_from_private(a_[2]), simde_int16x4_from_private(a_[3]) } };
114     Возвращает s_
```

<a id="sym-2099929"></a>

## simde_vld4_s32

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 124 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2x4_t simde_vld4_s32(int32_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 124–136

```
125 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
126   Возвращает vld4_s32(ptr)
127   Ветка препроцессора — #else
128     Объявляет — simde_int32x2_private a_[4];
129     Цикл — for (size_t i = 0; i < (sizeof(simde_int32x2_t) / sizeof(*ptr)) * 4 ; i++)
130       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
132     Объявляет — simde_int32x2x4_t s_ = { { simde_int32x2_from_private(a_[0]), simde_int32x2_from_private(a_[1]), simde_int32x2_from_private(a_[2]), simde_int32x2_from_private(a_[3]) } };
134     Возвращает s_
```

<a id="sym-2099930"></a>

## simde_vld4_s64

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 144 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1x4_t simde_vld4_s64(int64_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 144–156

```
145 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
146   Возвращает vld4_s64(ptr)
147   Ветка препроцессора — #else
148     Объявляет — simde_int64x1_private a_[4];
149     Цикл — for (size_t i = 0; i < (sizeof(simde_int64x1_t) / sizeof(*ptr)) * 4 ; i++)
150       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
152     Объявляет — simde_int64x1x4_t s_ = { { simde_int64x1_from_private(a_[0]), simde_int64x1_from_private(a_[1]), simde_int64x1_from_private(a_[2]), simde_int64x1_from_private(a_[3]) } };
154     Возвращает s_
```

<a id="sym-2099931"></a>

## simde_vld4_u8

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 164 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8x4_t simde_vld4_u8(uint8_t const ptr[HEDLEY_ARRAY_PARAM (32)])
```

AST · строки 164–176

```
165 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
166   Возвращает vld4_u8(ptr)
167   Ветка препроцессора — #else
168     Объявляет — simde_uint8x8_private a_[4];
169     Цикл — for (size_t i = 0; i < (sizeof(simde_uint8x8_t) / sizeof(*ptr)) * 4 ; i++)
170       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
172     Объявляет — simde_uint8x8x4_t s_ = { { simde_uint8x8_from_private(a_[0]), simde_uint8x8_from_private(a_[1]), simde_uint8x8_from_private(a_[2]), simde_uint8x8_from_private(a_[3]) } };
174     Возвращает s_
```

<a id="sym-2099932"></a>

## simde_vld4_u16

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 184 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4x4_t simde_vld4_u16(uint16_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 184–196

```
185 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
186   Возвращает vld4_u16(ptr)
187   Ветка препроцессора — #else
188     Объявляет — simde_uint16x4_private a_[4];
189     Цикл — for (size_t i = 0; i < (sizeof(simde_uint16x4_t) / sizeof(*ptr)) * 4 ; i++)
190       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
192     Объявляет — simde_uint16x4x4_t s_ = { { simde_uint16x4_from_private(a_[0]), simde_uint16x4_from_private(a_[1]), simde_uint16x4_from_private(a_[2]), simde_uint16x4_from_private(a_[3]) } };
194     Возвращает s_
```

<a id="sym-2099933"></a>

## simde_vld4_u32

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 204 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2x4_t simde_vld4_u32(uint32_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 204–216

```
205 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
206   Возвращает vld4_u32(ptr)
207   Ветка препроцессора — #else
208     Объявляет — simde_uint32x2_private a_[4];
209     Цикл — for (size_t i = 0; i < (sizeof(simde_uint32x2_t) / sizeof(*ptr)) * 4 ; i++)
210       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
212     Объявляет — simde_uint32x2x4_t s_ = { { simde_uint32x2_from_private(a_[0]), simde_uint32x2_from_private(a_[1]), simde_uint32x2_from_private(a_[2]), simde_uint32x2_from_private(a_[3]) } };
214     Возвращает s_
```

<a id="sym-2099934"></a>

## simde_vld4_u64

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 224 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1x4_t simde_vld4_u64(uint64_t const ptr[HEDLEY_ARRAY_PARAM (4)])
```

AST · строки 224–236

```
225 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
226   Возвращает vld4_u64(ptr)
227   Ветка препроцессора — #else
228     Объявляет — simde_uint64x1_private a_[4];
229     Цикл — for (size_t i = 0; i < (sizeof(simde_uint64x1_t) / sizeof(*ptr)) * 4 ; i++)
230       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
232     Объявляет — simde_uint64x1x4_t s_ = { { simde_uint64x1_from_private(a_[0]), simde_uint64x1_from_private(a_[1]), simde_uint64x1_from_private(a_[2]), simde_uint64x1_from_private(a_[3]) } };
234     Возвращает s_
```

<a id="sym-2099935"></a>

## simde_vld4q_f32

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 244 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4x4_t simde_vld4q_f32(simde_float32 const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 244–256

```
245 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
246   Возвращает vld4q_f32(ptr)
247   Ветка препроцессора — #else
248     Объявляет — simde_float32x4_private a_[4];
249     Цикл — for (size_t i = 0; i < (sizeof(simde_float32x4_t) / sizeof(*ptr)) * 4 ; i++)
250       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
252     Объявляет — simde_float32x4x4_t s_ = { { simde_float32x4_from_private(a_[0]), simde_float32x4_from_private(a_[1]), simde_float32x4_from_private(a_[2]), simde_float32x4_from_private(a_[3]) } };
254     Возвращает s_
```

<a id="sym-2099936"></a>

## simde_vld4q_f64

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 264 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2x4_t simde_vld4q_f64(simde_float64 const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 264–276

```
265 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
266   Возвращает vld4q_f64(ptr)
267   Ветка препроцессора — #else
268     Объявляет — simde_float64x2_private a_[4];
269     Цикл — for (size_t i = 0; i < (sizeof(simde_float64x2_t) / sizeof(*ptr)) * 4 ; i++)
270       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
272     Объявляет — simde_float64x2x4_t s_ = { { simde_float64x2_from_private(a_[0]), simde_float64x2_from_private(a_[1]), simde_float64x2_from_private(a_[2]), simde_float64x2_from_private(a_[3]) } };
274     Возвращает s_
```

<a id="sym-2099937"></a>

## simde_vld4q_s8

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 284 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16x4_t simde_vld4q_s8(int8_t const ptr[HEDLEY_ARRAY_PARAM (64)])
```

AST · строки 284–296

```
285 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
286   Возвращает vld4q_s8(ptr)
287   Ветка препроцессора — #else
288     Объявляет — simde_int8x16_private a_[4];
289     Цикл — for (size_t i = 0; i < (sizeof(simde_int8x16_t) / sizeof(*ptr)) * 4 ; i++)
290       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
292     Объявляет — simde_int8x16x4_t s_ = { { simde_int8x16_from_private(a_[0]), simde_int8x16_from_private(a_[1]), simde_int8x16_from_private(a_[2]), simde_int8x16_from_private(a_[3]) } };
294     Возвращает s_
```

<a id="sym-2099938"></a>

## simde_vld4q_s16

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 304 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8x4_t simde_vld4q_s16(int16_t const ptr[HEDLEY_ARRAY_PARAM (32)])
```

AST · строки 304–316

```
305 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
306   Возвращает vld4q_s16(ptr)
307   Ветка препроцессора — #else
308     Объявляет — simde_int16x8_private a_[4];
309     Цикл — for (size_t i = 0; i < (sizeof(simde_int16x8_t) / sizeof(*ptr)) * 4 ; i++)
310       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
312     Объявляет — simde_int16x8x4_t s_ = { { simde_int16x8_from_private(a_[0]), simde_int16x8_from_private(a_[1]), simde_int16x8_from_private(a_[2]), simde_int16x8_from_private(a_[3]) } };
314     Возвращает s_
```

<a id="sym-2099939"></a>

## simde_vld4q_s32

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 324 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4x4_t simde_vld4q_s32(int32_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 324–336

```
325 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
326   Возвращает vld4q_s32(ptr)
327   Ветка препроцессора — #else
328     Объявляет — simde_int32x4_private a_[4];
329     Цикл — for (size_t i = 0; i < (sizeof(simde_int32x4_t) / sizeof(*ptr)) * 4 ; i++)
330       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
332     Объявляет — simde_int32x4x4_t s_ = { { simde_int32x4_from_private(a_[0]), simde_int32x4_from_private(a_[1]), simde_int32x4_from_private(a_[2]), simde_int32x4_from_private(a_[3]) } };
334     Возвращает s_
```

<a id="sym-2099940"></a>

## simde_vld4q_s64

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 344 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2x4_t simde_vld4q_s64(int64_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 344–356

```
345 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
346   Возвращает vld4q_s64(ptr)
347   Ветка препроцессора — #else
348     Объявляет — simde_int64x2_private a_[4];
349     Цикл — for (size_t i = 0; i < (sizeof(simde_int64x2_t) / sizeof(*ptr)) * 4 ; i++)
350       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
352     Объявляет — simde_int64x2x4_t s_ = { { simde_int64x2_from_private(a_[0]), simde_int64x2_from_private(a_[1]), simde_int64x2_from_private(a_[2]), simde_int64x2_from_private(a_[3]) } };
354     Возвращает s_
```

<a id="sym-2099941"></a>

## simde_vld4q_u8

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 364 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16x4_t simde_vld4q_u8(uint8_t const ptr[HEDLEY_ARRAY_PARAM (64)])
```

AST · строки 364–415

```
365 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
366   Возвращает vld4q_u8(ptr)
367   Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
373     Объявляет — v128_t a_ = wasm_v128_load(&ptr[0]);
374     Объявляет — v128_t b_ = wasm_v128_load(&ptr[16]);
375     Объявляет — v128_t c_ = wasm_v128_load(&ptr[32]);
376     Объявляет — v128_t d_ = wasm_v128_load(&ptr[48]);
378     Объявляет — v128_t a_low_b_low = wasm_i8x16_shuffle(a_, b_, 0, 4, 8, 12, 16, 20, 24, 28, 1, 5, 9, 13, 17, 21, 25, 29);
380     Объявляет — v128_t a_high_b_high = wasm_i8x16_shuffle(c_, d_, 0, 4, 8, 12, 16, 20, 24, 28, 1, 5, 9, 13, 17, 21, 25, 29);
382     Объявляет — v128_t a = wasm_i8x16_shuffle(a_low_b_low, a_high_b_high, 0, 1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23);
384     Объявляет — v128_t b = wasm_i8x16_shuffle(a_low_b_low, a_high_b_high, 8, 9, 10, 11, 12, 13, 14, 15, 24, 25, 26, 27, 28, 29, 30, 31);
387     Объявляет — v128_t c_low_d_low = wasm_i8x16_shuffle(a_, b_, 2, 6, 10, 14, 18, 22, 26, 30, 3, 7, 11, 15, 19, 23, 27, 31);
389     Объявляет — v128_t c_high_d_high = wasm_i8x16_shuffle(c_, d_, 2, 6, 10, 14, 18, 22, 26, 30, 3, 7, 11, 15, 19, 23, 27, 31);
391     Объявляет — v128_t c = wasm_i8x16_shuffle(c_low_d_low, c_high_d_high, 0, 1, 2, 3, 4, 5, 6, 7, 16, 17, 18, 19, 20, 21, 22, 23);
393     Объявляет — v128_t d = wasm_i8x16_shuffle(c_low_d_low, c_high_d_high, 8, 9, 10, 11, 12, 13, 14, 15, 24, 25, 26, 27, 28, 29, 30, 31);
396     Объявляет — simde_uint8x16_private r_[4];
397     Записывает в r_[0].v128 значение a
398     Записывает в r_[1].v128 значение b
399     Записывает в r_[2].v128 значение c
400     Записывает в r_[3].v128 значение d
401     Объявляет — simde_uint8x16x4_t s_ = {{simde_uint8x16_from_private(r_[0]), simde_uint8x16_from_private(r_[1]), simde_uint8x16_from_private(r_[2]), simde_uint8x16_from_private(r_[3])}};
405     Возвращает s_
406     Ветка препроцессора — #else
407       Объявляет — simde_uint8x16_private a_[4];
408       Цикл — for (size_t i = 0; i < (sizeof(simde_uint8x16_t) / sizeof(*ptr)) * 4 ; i++)
409         Записывает в a_[i % 4].values[i / 4] значение ptr[i]
411       Объявляет — simde_uint8x16x4_t s_ = { { simde_uint8x16_from_private(a_[0]), simde_uint8x16_from_private(a_[1]), simde_uint8x16_from_private(a_[2]), simde_uint8x16_from_private(a_[3]) } };
413       Возвращает s_
```

<a id="sym-2099942"></a>

## simde_vld4q_u16

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 423 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8x4_t simde_vld4q_u16(uint16_t const ptr[HEDLEY_ARRAY_PARAM (32)])
```

AST · строки 423–435

```
424 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
425   Возвращает vld4q_u16(ptr)
426   Ветка препроцессора — #else
427     Объявляет — simde_uint16x8_private a_[4];
428     Цикл — for (size_t i = 0; i < (sizeof(simde_uint16x8_t) / sizeof(*ptr)) * 4 ; i++)
429       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
431     Объявляет — simde_uint16x8x4_t s_ = { { simde_uint16x8_from_private(a_[0]), simde_uint16x8_from_private(a_[1]), simde_uint16x8_from_private(a_[2]), simde_uint16x8_from_private(a_[3]) } };
433     Возвращает s_
```

<a id="sym-2099943"></a>

## simde_vld4q_u32

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 443 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4x4_t simde_vld4q_u32(uint32_t const ptr[HEDLEY_ARRAY_PARAM (16)])
```

AST · строки 443–455

```
444 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
445   Возвращает vld4q_u32(ptr)
446   Ветка препроцессора — #else
447     Объявляет — simde_uint32x4_private a_[4];
448     Цикл — for (size_t i = 0; i < (sizeof(simde_uint32x4_t) / sizeof(*ptr)) * 4 ; i++)
449       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
451     Объявляет — simde_uint32x4x4_t s_ = { { simde_uint32x4_from_private(a_[0]), simde_uint32x4_from_private(a_[1]), simde_uint32x4_from_private(a_[2]), simde_uint32x4_from_private(a_[3]) } };
453     Возвращает s_
```

<a id="sym-2099944"></a>

## simde_vld4q_u64

Source/ThirdParty/simde/include/simde/arm/neon/ld4.h, строка 463 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2x4_t simde_vld4q_u64(uint64_t const ptr[HEDLEY_ARRAY_PARAM (8)])
```

AST · строки 463–475

```
464 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
465   Возвращает vld4q_u64(ptr)
466   Ветка препроцессора — #else
467     Объявляет — simde_uint64x2_private a_[4];
468     Цикл — for (size_t i = 0; i < (sizeof(simde_uint64x2_t) / sizeof(*ptr)) * 4 ; i++)
469       Записывает в a_[i % 4].values[i / 4] значение ptr[i]
471     Объявляет — simde_uint64x2x4_t s_ = { { simde_uint64x2_from_private(a_[0]), simde_uint64x2_from_private(a_[1]), simde_uint64x2_from_private(a_[2]), simde_uint64x2_from_private(a_[3]) } };
473     Возвращает s_
```

<a id="sym-2099945"></a>

## simde_vld4_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 50 · function

```
simde_vld4_lane_s8(int8_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_int8x8x4_t src,const int lane)
```

Границы Ctags · строки 50–61

```
52 Объявляет — simde_int8x8x4_t r;
54 Цикл — for (size_t i = 0 ; i < 4 ; i++)
55   Объявляет — simde_int8x8_private tmp_ = simde_int8x8_to_private(src.val[i]);
56   Записывает в tmp_.values[lane] значение ptr[i]
57   Записывает в r.val[i] значение simde_int8x8_from_private(tmp_)
60 Возвращает r
```

<a id="sym-2099946"></a>

## simde_vld4_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 77 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4x4_t simde_vld4_lane_s16(int16_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_int16x4x4_t src,const int lane)
```

Границы Ctags · строки 77–88

```
79 Объявляет — simde_int16x4x4_t r;
81 Цикл — for (size_t i = 0 ; i < 4 ; i++)
82   Объявляет — simde_int16x4_private tmp_ = simde_int16x4_to_private(src.val[i]);
83   Записывает в tmp_.values[lane] значение ptr[i]
84   Записывает в r.val[i] значение simde_int16x4_from_private(tmp_)
87 Возвращает r
```

<a id="sym-2099947"></a>

## simde_vld4_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 104 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2x4_t simde_vld4_lane_s32(int32_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_int32x2x4_t src,const int lane)
```

Границы Ctags · строки 104–115

```
106 Объявляет — simde_int32x2x4_t r;
108 Цикл — for (size_t i = 0 ; i < 4 ; i++)
109   Объявляет — simde_int32x2_private tmp_ = simde_int32x2_to_private(src.val[i]);
110   Записывает в tmp_.values[lane] значение ptr[i]
111   Записывает в r.val[i] значение simde_int32x2_from_private(tmp_)
114 Возвращает r
```

<a id="sym-2099948"></a>

## simde_vld4_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 131 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1x4_t simde_vld4_lane_s64(int64_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_int64x1x4_t src,const int lane)
```

Границы Ctags · строки 131–142

```
133 Объявляет — simde_int64x1x4_t r;
135 Цикл — for (size_t i = 0 ; i < 4 ; i++)
136   Объявляет — simde_int64x1_private tmp_ = simde_int64x1_to_private(src.val[i]);
137   Записывает в tmp_.values[lane] значение ptr[i]
138   Записывает в r.val[i] значение simde_int64x1_from_private(tmp_)
141 Возвращает r
```

<a id="sym-2099949"></a>

## simde_vld4_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 158 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8x4_t simde_vld4_lane_u8(uint8_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint8x8x4_t src,const int lane)
```

Границы Ctags · строки 158–169

```
160 Объявляет — simde_uint8x8x4_t r;
162 Цикл — for (size_t i = 0 ; i < 4 ; i++)
163   Объявляет — simde_uint8x8_private tmp_ = simde_uint8x8_to_private(src.val[i]);
164   Записывает в tmp_.values[lane] значение ptr[i]
165   Записывает в r.val[i] значение simde_uint8x8_from_private(tmp_)
168 Возвращает r
```

<a id="sym-2099950"></a>

## simde_vld4_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 185 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4x4_t simde_vld4_lane_u16(uint16_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint16x4x4_t src,const int lane)
```

Границы Ctags · строки 185–196

```
187 Объявляет — simde_uint16x4x4_t r;
189 Цикл — for (size_t i = 0 ; i < 4 ; i++)
190   Объявляет — simde_uint16x4_private tmp_ = simde_uint16x4_to_private(src.val[i]);
191   Записывает в tmp_.values[lane] значение ptr[i]
192   Записывает в r.val[i] значение simde_uint16x4_from_private(tmp_)
195 Возвращает r
```

<a id="sym-2099951"></a>

## simde_vld4_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 212 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2x4_t simde_vld4_lane_u32(uint32_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint32x2x4_t src,const int lane)
```

Границы Ctags · строки 212–223

```
214 Объявляет — simde_uint32x2x4_t r;
216 Цикл — for (size_t i = 0 ; i < 4 ; i++)
217   Объявляет — simde_uint32x2_private tmp_ = simde_uint32x2_to_private(src.val[i]);
218   Записывает в tmp_.values[lane] значение ptr[i]
219   Записывает в r.val[i] значение simde_uint32x2_from_private(tmp_)
222 Возвращает r
```

<a id="sym-2099952"></a>

## simde_vld4_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 239 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1x4_t simde_vld4_lane_u64(uint64_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint64x1x4_t src,const int lane)
```

Границы Ctags · строки 239–250

```
241 Объявляет — simde_uint64x1x4_t r;
243 Цикл — for (size_t i = 0 ; i < 4 ; i++)
244   Объявляет — simde_uint64x1_private tmp_ = simde_uint64x1_to_private(src.val[i]);
245   Записывает в tmp_.values[lane] значение ptr[i]
246   Записывает в r.val[i] значение simde_uint64x1_from_private(tmp_)
249 Возвращает r
```

<a id="sym-2099953"></a>

## simde_vld4_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 266 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x2x4_t simde_vld4_lane_f32(simde_float32_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_float32x2x4_t src,const int lane)
```

Границы Ctags · строки 266–277

```
268 Объявляет — simde_float32x2x4_t r;
270 Цикл — for (size_t i = 0 ; i < 4 ; i++)
271   Объявляет — simde_float32x2_private tmp_ = simde_float32x2_to_private(src.val[i]);
272   Записывает в tmp_.values[lane] значение ptr[i]
273   Записывает в r.val[i] значение simde_float32x2_from_private(tmp_)
276 Возвращает r
```

<a id="sym-2099954"></a>

## simde_vld4_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 293 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1x4_t simde_vld4_lane_f64(simde_float64_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_float64x1x4_t src,const int lane)
```

Границы Ctags · строки 293–304

```
295 Объявляет — simde_float64x1x4_t r;
297 Цикл — for (size_t i = 0 ; i < 4 ; i++)
298   Объявляет — simde_float64x1_private tmp_ = simde_float64x1_to_private(src.val[i]);
299   Записывает в tmp_.values[lane] значение ptr[i]
300   Записывает в r.val[i] значение simde_float64x1_from_private(tmp_)
303 Возвращает r
```

<a id="sym-2099955"></a>

## simde_vld4q_lane_s8

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 320 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16x4_t simde_vld4q_lane_s8(int8_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_int8x16x4_t src,const int lane)
```

Границы Ctags · строки 320–331

```
322 Объявляет — simde_int8x16x4_t r;
324 Цикл — for (size_t i = 0 ; i < 4 ; i++)
325   Объявляет — simde_int8x16_private tmp_ = simde_int8x16_to_private(src.val[i]);
326   Записывает в tmp_.values[lane] значение ptr[i]
327   Записывает в r.val[i] значение simde_int8x16_from_private(tmp_)
330 Возвращает r
```

<a id="sym-2099956"></a>

## simde_vld4q_lane_s16

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 347 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8x4_t simde_vld4q_lane_s16(int16_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_int16x8x4_t src,const int lane)
```

Границы Ctags · строки 347–358

```
349 Объявляет — simde_int16x8x4_t r;
351 Цикл — for (size_t i = 0 ; i < 4 ; i++)
352   Объявляет — simde_int16x8_private tmp_ = simde_int16x8_to_private(src.val[i]);
353   Записывает в tmp_.values[lane] значение ptr[i]
354   Записывает в r.val[i] значение simde_int16x8_from_private(tmp_)
357 Возвращает r
```

<a id="sym-2099957"></a>

## simde_vld4q_lane_s32

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 374 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4x4_t simde_vld4q_lane_s32(int32_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_int32x4x4_t src,const int lane)
```

Границы Ctags · строки 374–385

```
376 Объявляет — simde_int32x4x4_t r;
378 Цикл — for (size_t i = 0 ; i < 4 ; i++)
379   Объявляет — simde_int32x4_private tmp_ = simde_int32x4_to_private(src.val[i]);
380   Записывает в tmp_.values[lane] значение ptr[i]
381   Записывает в r.val[i] значение simde_int32x4_from_private(tmp_)
384 Возвращает r
```

<a id="sym-2099958"></a>

## simde_vld4q_lane_s64

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 401 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2x4_t simde_vld4q_lane_s64(int64_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_int64x2x4_t src,const int lane)
```

Границы Ctags · строки 401–412

```
403 Объявляет — simde_int64x2x4_t r;
405 Цикл — for (size_t i = 0 ; i < 4 ; i++)
406   Объявляет — simde_int64x2_private tmp_ = simde_int64x2_to_private(src.val[i]);
407   Записывает в tmp_.values[lane] значение ptr[i]
408   Записывает в r.val[i] значение simde_int64x2_from_private(tmp_)
411 Возвращает r
```

<a id="sym-2099959"></a>

## simde_vld4q_lane_u8

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 428 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16x4_t simde_vld4q_lane_u8(uint8_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint8x16x4_t src,const int lane)
```

Границы Ctags · строки 428–439

```
430 Объявляет — simde_uint8x16x4_t r;
432 Цикл — for (size_t i = 0 ; i < 4 ; i++)
433   Объявляет — simde_uint8x16_private tmp_ = simde_uint8x16_to_private(src.val[i]);
434   Записывает в tmp_.values[lane] значение ptr[i]
435   Записывает в r.val[i] значение simde_uint8x16_from_private(tmp_)
438 Возвращает r
```

<a id="sym-2099960"></a>

## simde_vld4q_lane_u16

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 455 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8x4_t simde_vld4q_lane_u16(uint16_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint16x8x4_t src,const int lane)
```

Границы Ctags · строки 455–466

```
457 Объявляет — simde_uint16x8x4_t r;
459 Цикл — for (size_t i = 0 ; i < 4 ; i++)
460   Объявляет — simde_uint16x8_private tmp_ = simde_uint16x8_to_private(src.val[i]);
461   Записывает в tmp_.values[lane] значение ptr[i]
462   Записывает в r.val[i] значение simde_uint16x8_from_private(tmp_)
465 Возвращает r
```

<a id="sym-2099961"></a>

## simde_vld4q_lane_u32

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 482 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4x4_t simde_vld4q_lane_u32(uint32_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint32x4x4_t src,const int lane)
```

Границы Ctags · строки 482–493

```
484 Объявляет — simde_uint32x4x4_t r;
486 Цикл — for (size_t i = 0 ; i < 4 ; i++)
487   Объявляет — simde_uint32x4_private tmp_ = simde_uint32x4_to_private(src.val[i]);
488   Записывает в tmp_.values[lane] значение ptr[i]
489   Записывает в r.val[i] значение simde_uint32x4_from_private(tmp_)
492 Возвращает r
```

<a id="sym-2099962"></a>

## simde_vld4q_lane_u64

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 509 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2x4_t simde_vld4q_lane_u64(uint64_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_uint64x2x4_t src,const int lane)
```

Границы Ctags · строки 509–520

```
511 Объявляет — simde_uint64x2x4_t r;
513 Цикл — for (size_t i = 0 ; i < 4 ; i++)
514   Объявляет — simde_uint64x2_private tmp_ = simde_uint64x2_to_private(src.val[i]);
515   Записывает в tmp_.values[lane] значение ptr[i]
516   Записывает в r.val[i] значение simde_uint64x2_from_private(tmp_)
519 Возвращает r
```

<a id="sym-2099963"></a>

## simde_vld4q_lane_f32

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 536 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4x4_t simde_vld4q_lane_f32(simde_float32_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_float32x4x4_t src,const int lane)
```

Границы Ctags · строки 536–547

```
538 Объявляет — simde_float32x4x4_t r;
540 Цикл — for (size_t i = 0 ; i < 4 ; i++)
541   Объявляет — simde_float32x4_private tmp_ = simde_float32x4_to_private(src.val[i]);
542   Записывает в tmp_.values[lane] значение ptr[i]
543   Записывает в r.val[i] значение simde_float32x4_from_private(tmp_)
546 Возвращает r
```

<a id="sym-2099964"></a>

## simde_vld4q_lane_f64

Source/ThirdParty/simde/include/simde/arm/neon/ld4_lane.h, строка 563 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2x4_t simde_vld4q_lane_f64(simde_float64_t const ptr[HEDLEY_ARRAY_PARAM (4)],simde_float64x2x4_t src,const int lane)
```

Границы Ctags · строки 563–574

```
565 Объявляет — simde_float64x2x4_t r;
567 Цикл — for (size_t i = 0 ; i < 4 ; i++)
568   Объявляет — simde_float64x2_private tmp_ = simde_float64x2_to_private(src.val[i]);
569   Записывает в tmp_.values[lane] значение ptr[i]
570   Записывает в r.val[i] значение simde_float64x2_from_private(tmp_)
573 Возвращает r
```

<a id="sym-2099965"></a>

## simde_vmax_f32

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 41 · function

```
simde_vmax_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 41–61

```
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
43   Возвращает vmax_f32(a, b)
44   Ветка препроцессора — #else
45     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
50     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
51     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
51     Фрагмент с неоднозначным синтаксисом — i++)
52     Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
53       Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? a_.values[i] : ((a_.values[i] < b_.values[i]) ? b_.values[i] : SIMDE_MATH_NANF)
54       Ветка препроцессора — #else
55         Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? a_.values[i] : b_.values[i]
59     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2099966"></a>

## simde_vmax_f64

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 69 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vmax_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST с фрагментами · строки 69–89

```
70 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
71   Возвращает vmax_f64(a, b)
72   Ветка препроцессора — #else
73     Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a), b_ = simde_float64x1_to_private(b);
78     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
79     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
79     Фрагмент с неоднозначным синтаксисом — i++)
80     Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
81       Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? a_.values[i] : ((a_.values[i] < b_.values[i]) ? b_.values[i] : SIMDE_MATH_NAN)
82       Ветка препроцессора — #else
83         Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? a_.values[i] : b_.values[i]
87     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2099967"></a>

## simde_vmax_s8

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 97 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x8_t simde_vmax_s8(simde_int8x8_t a,simde_int8x8_t b)
```

AST с фрагментами · строки 97–115

```
98 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
99   Возвращает vmax_s8(a, b)
100   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
101     Возвращает simde_vbsl_s8(simde_vcgt_s8(a, b), a, b)
102     Ветка препроцессора — #else
103       Объявляет — simde_int8x8_private r_, a_ = simde_int8x8_to_private(a), b_ = simde_int8x8_to_private(b);
108       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
109       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
109       Фрагмент с неоднозначным синтаксисом — i++)
110       Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? a_.values[i] : b_.values[i]
113       Возвращает simde_int8x8_from_private(r_)
```

<a id="sym-2099968"></a>

## simde_vmax_s16

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 123 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x4_t simde_vmax_s16(simde_int16x4_t a,simde_int16x4_t b)
```

AST с фрагментами · строки 123–141

```
124 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
125   Возвращает vmax_s16(a, b)
126   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
127     Возвращает simde_vbsl_s16(simde_vcgt_s16(a, b), a, b)
128     Ветка препроцессора — #else
129       Объявляет — simde_int16x4_private r_, a_ = simde_int16x4_to_private(a), b_ = simde_int16x4_to_private(b);
134       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
135       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
135       Фрагмент с неоднозначным синтаксисом — i++)
136       Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? a_.values[i] : b_.values[i]
139       Возвращает simde_int16x4_from_private(r_)
```

<a id="sym-2099969"></a>

## simde_vmax_s32

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 149 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x2_t simde_vmax_s32(simde_int32x2_t a,simde_int32x2_t b)
```

AST с фрагментами · строки 149–167

```
150 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
151   Возвращает vmax_s32(a, b)
152   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
153     Возвращает simde_vbsl_s32(simde_vcgt_s32(a, b), a, b)
154     Ветка препроцессора — #else
155       Объявляет — simde_int32x2_private r_, a_ = simde_int32x2_to_private(a), b_ = simde_int32x2_to_private(b);
160       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
161       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
161       Фрагмент с неоднозначным синтаксисом — i++)
162       Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? a_.values[i] : b_.values[i]
165       Возвращает simde_int32x2_from_private(r_)
```

<a id="sym-2099970"></a>

## simde_x_vmax_s64

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 175 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x1_t simde_x_vmax_s64(simde_int64x1_t a,simde_int64x1_t b)
```

AST с фрагментами · строки 175–191

```
176 Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE > 0
177   Возвращает simde_vbsl_s64(simde_vcgt_s64(a, b), a, b)
178   Ветка препроцессора — #else
179     Объявляет — simde_int64x1_private r_, a_ = simde_int64x1_to_private(a), b_ = simde_int64x1_to_private(b);
184     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
185     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
185     Фрагмент с неоднозначным синтаксисом — i++)
186     Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? a_.values[i] : b_.values[i]
189     Возвращает simde_int64x1_from_private(r_)
```

<a id="sym-2099971"></a>

## simde_vmax_u8

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 195 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x8_t simde_vmax_u8(simde_uint8x8_t a,simde_uint8x8_t b)
```

AST с фрагментами · строки 195–213

```
196 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
197   Возвращает vmax_u8(a, b)
198   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
199     Возвращает simde_vbsl_u8(simde_vcgt_u8(a, b), a, b)
200     Ветка препроцессора — #else
201       Объявляет — simde_uint8x8_private r_, a_ = simde_uint8x8_to_private(a), b_ = simde_uint8x8_to_private(b);
206       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
207       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
207       Фрагмент с неоднозначным синтаксисом — i++)
208       Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? a_.values[i] : b_.values[i]
211       Возвращает simde_uint8x8_from_private(r_)
```

<a id="sym-2099972"></a>

## simde_vmax_u16

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 221 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x4_t simde_vmax_u16(simde_uint16x4_t a,simde_uint16x4_t b)
```

AST с фрагментами · строки 221–244

```
222 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
223   Возвращает vmax_u16(a, b)
224   Ветка препроцессора — #elif (SIMDE_NATURAL_VECTOR_SIZE > 0) && !defined(SIMDE_X86_SSE2_NATIVE)
225     Возвращает simde_vbsl_u16(simde_vcgt_u16(a, b), a, b)
226     Ветка препроцессора — #else
227       Объявляет — simde_uint16x4_private r_, a_ = simde_uint16x4_to_private(a), b_ = simde_uint16x4_to_private(b);
232       Ветка препроцессора — #if defined(SIMDE_X86_MMX_NATIVE)
234         Записывает в r_.m64 значение _mm_add_pi16(b_.m64, _mm_subs_pu16(a_.m64, b_.m64))
235         Ветка препроцессора — #else
236           Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
237           Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
237           Фрагмент с неоднозначным синтаксисом — i++)
238           Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? a_.values[i] : b_.values[i]
242       Возвращает simde_uint16x4_from_private(r_)
```

<a id="sym-2099973"></a>

## simde_vmax_u32

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 252 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x2_t simde_vmax_u32(simde_uint32x2_t a,simde_uint32x2_t b)
```

AST с фрагментами · строки 252–270

```
253 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
254   Возвращает vmax_u32(a, b)
255   Ветка препроцессора — #elif SIMDE_NATURAL_VECTOR_SIZE > 0
256     Возвращает simde_vbsl_u32(simde_vcgt_u32(a, b), a, b)
257     Ветка препроцессора — #else
258       Объявляет — simde_uint32x2_private r_, a_ = simde_uint32x2_to_private(a), b_ = simde_uint32x2_to_private(b);
263       Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
264       Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
264       Фрагмент с неоднозначным синтаксисом — i++)
265       Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? a_.values[i] : b_.values[i]
268       Возвращает simde_uint32x2_from_private(r_)
```

<a id="sym-2099974"></a>

## simde_x_vmax_u64

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 278 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x1_t simde_x_vmax_u64(simde_uint64x1_t a,simde_uint64x1_t b)
```

AST с фрагментами · строки 278–294

```
279 Ветка препроцессора — #if SIMDE_NATURAL_VECTOR_SIZE > 0
280   Возвращает simde_vbsl_u64(simde_vcgt_u64(a, b), a, b)
281   Ветка препроцессора — #else
282     Объявляет — simde_uint64x1_private r_, a_ = simde_uint64x1_to_private(a), b_ = simde_uint64x1_to_private(b);
287     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
288     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
288     Фрагмент с неоднозначным синтаксисом — i++)
289     Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? a_.values[i] : b_.values[i]
292     Возвращает simde_uint64x1_from_private(r_)
```

<a id="sym-2099975"></a>

## simde_vmaxq_f32

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 298 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vmaxq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 298–356

```
299 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
300   Возвращает vmaxq_f32(a, b)
301   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P8_NATIVE)
302     Возвращает vec_sel( b, a, vec_orc( vec_cmpgt(a, b), vec_cmpeq(a, a) ) )
311     Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
312       Фрагмент с неоднозначным синтаксисом — SIMDE_POWER_ALTIVEC_VECTOR(SIMDE_POWER_ALTIVEC_BOOL int)
312       Записывает в cmpres значение vec_cmpeq(a, a)
313       Возвращает vec_sel( b, a, vec_or( vec_cmpgt(a, b), vec_nor(cmpres, cmpres) ) )
322       Ветка препроцессора — #else
323         Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
328         Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE) && defined(SIMDE_FAST_NANS)
329           Записывает в r_.m128 значение _mm_max_ps(a_.m128, b_.m128)
330           Ветка препроцессора — #elif defined(SIMDE_X86_SSE_NATIVE)
331             Объявляет — __m128 m = _mm_or_ps(_mm_cmpneq_ps(a_.m128, a_.m128), _mm_cmpgt_ps(a_.m128, b_.m128));
332             Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
333               Записывает в r_.m128 значение _mm_blendv_ps(b_.m128, a_.m128, m)
334               Ветка препроцессора — #else
335                 Записывает в r_.m128 значение _mm_or_ps( _mm_and_ps(m, a_.m128), _mm_andnot_ps(m, b_.m128) )
341             Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
342               Записывает в r_.v128 значение wasm_f32x4_max(a_.v128, b_.v128)
343               Ветка препроцессора — #else
344                 Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
345                 Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
345                 Фрагмент с неоднозначным синтаксисом — i++)
346                 Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
347                   Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? a_.values[i] : ((a_.values[i] < b_.values[i]) ? b_.values[i] : SIMDE_MATH_NANF)
348                   Ветка препроцессора — #else
349                     Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? a_.values[i] : b_.values[i]
354         Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2099976"></a>

## simde_vmaxq_f64

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 364 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vmaxq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 364–403

```
365 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
366   Возвращает vmaxq_f64(a, b)
367   Ветка препроцессора — #elif (defined(SIMDE_POWER_ALTIVEC_P7_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)) && defined(SIMDE_FAST_NANS)
368     Возвращает vec_max(a, b)
369     Ветка препроцессора — #else
370       Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
375       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE) && defined(SIMDE_FAST_NANS)
376         Записывает в r_.m128d значение _mm_max_pd(a_.m128d, b_.m128d)
377         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
378           Объявляет — __m128d m = _mm_or_pd(_mm_cmpneq_pd(a_.m128d, a_.m128d), _mm_cmpgt_pd(a_.m128d, b_.m128d));
379           Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
380             Записывает в r_.m128d значение _mm_blendv_pd(b_.m128d, a_.m128d, m)
381             Ветка препроцессора — #else
382               Записывает в r_.m128d значение _mm_or_pd( _mm_and_pd(m, a_.m128d), _mm_andnot_pd(m, b_.m128d) )
388           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
389             Записывает в r_.v128 значение wasm_f64x2_max(a_.v128, b_.v128)
390             Ветка препроцессора — #else
391               Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
392               Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
392               Фрагмент с неоднозначным синтаксисом — i++)
393               Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
394                 Записывает в r_.values[i] значение (a_.values[i] >= b_.values[i]) ? a_.values[i] : ((a_.values[i] < b_.values[i]) ? b_.values[i] : SIMDE_MATH_NAN)
395                 Ветка препроцессора — #else
396                   Записывает в r_.values[i] значение (a_.values[i] > b_.values[i]) ? a_.values[i] : b_.values[i]
401       Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2099977"></a>

## simde_vmaxq_s8

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 411 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int8x16_t simde_vmaxq_s8(simde_int8x16_t a,simde_int8x16_t b)
```

AST · строки 411–437

```
412 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
413   Возвращает vmaxq_s8(a, b)
414   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
415     Возвращает vec_max(a, b)
416     Ветка препроцессора — #elif \
417       Операция — defined(SIMDE_X86_SSE2_NATIVE) || \ defined(SIMDE_WASM_SIMD128_NATIVE)
419       Объявляет — simde_int8x16_private r_, a_ = simde_int8x16_to_private(a), b_ = simde_int8x16_to_private(b);
424       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
425         Записывает в r_.m128i значение _mm_max_epi8(a_.m128i, b_.m128i)
426         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
427           Объявляет — __m128i m = _mm_cmpgt_epi8(a_.m128i, b_.m128i);
428           Записывает в r_.m128i значение _mm_or_si128(_mm_and_si128(m, a_.m128i), _mm_andnot_si128(m, b_.m128i))
429           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
430             Записывает в r_.v128 значение wasm_i8x16_max(a_.v128, b_.v128)
433       Возвращает simde_int8x16_from_private(r_)
434       Ветка препроцессора — #else
435         Возвращает simde_vbslq_s8(simde_vcgtq_s8(a, b), a, b)
```

<a id="sym-2099978"></a>

## simde_vmaxq_s16

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 445 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int16x8_t simde_vmaxq_s16(simde_int16x8_t a,simde_int16x8_t b)
```

AST · строки 445–468

```
446 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
447   Возвращает vmaxq_s16(a, b)
448   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
449     Возвращает vec_max(a, b)
450     Ветка препроцессора — #elif \
451       Операция — defined(SIMDE_X86_SSE2_NATIVE) || \ defined(SIMDE_WASM_SIMD128_NATIVE)
453       Объявляет — simde_int16x8_private r_, a_ = simde_int16x8_to_private(a), b_ = simde_int16x8_to_private(b);
458       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
459         Записывает в r_.m128i значение _mm_max_epi16(a_.m128i, b_.m128i)
460         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
461           Записывает в r_.v128 значение wasm_i16x8_max(a_.v128, b_.v128)
464       Возвращает simde_int16x8_from_private(r_)
465       Ветка препроцессора — #else
466         Возвращает simde_vbslq_s16(simde_vcgtq_s16(a, b), a, b)
```

<a id="sym-2099979"></a>

## simde_vmaxq_s32

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 476 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int32x4_t simde_vmaxq_s32(simde_int32x4_t a,simde_int32x4_t b)
```

AST · строки 476–499

```
477 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
478   Возвращает vmaxq_s32(a, b)
479   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
480     Возвращает vec_max(a, b)
481     Ветка препроцессора — #elif \
482       Операция — defined(SIMDE_X86_SSE4_1_NATIVE) || \ defined(SIMDE_WASM_SIMD128_NATIVE)
484       Объявляет — simde_int32x4_private r_, a_ = simde_int32x4_to_private(a), b_ = simde_int32x4_to_private(b);
489       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
490         Записывает в r_.m128i значение _mm_max_epi32(a_.m128i, b_.m128i)
491         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
492           Записывает в r_.v128 значение wasm_i32x4_max(a_.v128, b_.v128)
495       Возвращает simde_int32x4_from_private(r_)
496       Ветка препроцессора — #else
497         Возвращает simde_vbslq_s32(simde_vcgtq_s32(a, b), a, b)
```

<a id="sym-2099980"></a>

## simde_x_vmaxq_s64

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 507 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_int64x2_t simde_x_vmaxq_s64(simde_int64x2_t a,simde_int64x2_t b)
```

AST · строки 507–513

```
508 Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P8_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
509   Возвращает vec_max(a, b)
510   Ветка препроцессора — #else
511     Возвращает simde_vbslq_s64(simde_vcgtq_s64(a, b), a, b)
```

<a id="sym-2099981"></a>

## simde_vmaxq_u8

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 517 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint8x16_t simde_vmaxq_u8(simde_uint8x16_t a,simde_uint8x16_t b)
```

AST · строки 517–540

```
518 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
519   Возвращает vmaxq_u8(a, b)
520   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
521     Возвращает vec_max(a, b)
522     Ветка препроцессора — #elif \
523       Операция — defined(SIMDE_X86_SSE2_NATIVE) || \ defined(SIMDE_WASM_SIMD128_NATIVE)
525       Объявляет — simde_uint8x16_private r_, a_ = simde_uint8x16_to_private(a), b_ = simde_uint8x16_to_private(b);
530       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
531         Записывает в r_.m128i значение _mm_max_epu8(a_.m128i, b_.m128i)
532         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
533           Записывает в r_.v128 значение wasm_u8x16_max(a_.v128, b_.v128)
536       Возвращает simde_uint8x16_from_private(r_)
537       Ветка препроцессора — #else
538         Возвращает simde_vbslq_u8(simde_vcgtq_u8(a, b), a, b)
```

<a id="sym-2099982"></a>

## simde_vmaxq_u16

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 548 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint16x8_t simde_vmaxq_u16(simde_uint16x8_t a,simde_uint16x8_t b)
```

AST · строки 548–574

```
549 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
550   Возвращает vmaxq_u16(a, b)
551   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
552     Возвращает vec_max(a, b)
553     Ветка препроцессора — #elif \
554       Операция — defined(SIMDE_X86_SSE2_NATIVE) || \ defined(SIMDE_WASM_SIMD128_NATIVE)
556       Объявляет — simde_uint16x8_private r_, a_ = simde_uint16x8_to_private(a), b_ = simde_uint16x8_to_private(b);
561       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
562         Записывает в r_.m128i значение _mm_max_epu16(a_.m128i, b_.m128i)
563         Ветка препроцессора — #elif defined(SIMDE_X86_SSE2_NATIVE)
565           Записывает в r_.m128i значение _mm_add_epi16(b_.m128i, _mm_subs_epu16(a_.m128i, b_.m128i))
566           Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
567             Записывает в r_.v128 значение wasm_u16x8_max(a_.v128, b_.v128)
570       Возвращает simde_uint16x8_from_private(r_)
571       Ветка препроцессора — #else
572         Возвращает simde_vbslq_u16(simde_vcgtq_u16(a, b), a, b)
```

<a id="sym-2099983"></a>

## simde_vmaxq_u32

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 582 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint32x4_t simde_vmaxq_u32(simde_uint32x4_t a,simde_uint32x4_t b)
```

AST · строки 582–605

```
583 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V7_NATIVE)
584   Возвращает vmaxq_u32(a, b)
585   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
586     Возвращает vec_max(a, b)
587     Ветка препроцессора — #elif \
588       Операция — defined(SIMDE_X86_SSE4_1_NATIVE) || \ defined(SIMDE_WASM_SIMD128_NATIVE)
590       Объявляет — simde_uint32x4_private r_, a_ = simde_uint32x4_to_private(a), b_ = simde_uint32x4_to_private(b);
595       Ветка препроцессора — #if defined(SIMDE_X86_SSE4_1_NATIVE)
596         Записывает в r_.m128i значение _mm_max_epu32(a_.m128i, b_.m128i)
597         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE)
598           Записывает в r_.v128 значение wasm_u32x4_max(a_.v128, b_.v128)
601       Возвращает simde_uint32x4_from_private(r_)
602       Ветка препроцессора — #else
603         Возвращает simde_vbslq_u32(simde_vcgtq_u32(a, b), a, b)
```

<a id="sym-2099984"></a>

## simde_x_vmaxq_u64

Source/ThirdParty/simde/include/simde/arm/neon/max.h, строка 613 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_uint64x2_t simde_x_vmaxq_u64(simde_uint64x2_t a,simde_uint64x2_t b)
```

AST · строки 613–619

```
614 Ветка препроцессора — #if defined(SIMDE_POWER_ALTIVEC_P8_NATIVE) || defined(SIMDE_ZARCH_ZVECTOR_13_NATIVE)
615   Возвращает vec_max(a, b)
616   Ветка препроцессора — #else
617     Возвращает simde_vbslq_u64(simde_vcgtq_u64(a, b), a, b)
```

<a id="sym-2099985"></a>

## simde_vmaxnm_f32

Source/ThirdParty/simde/include/simde/arm/neon/maxnm.h, строка 40 · function

```
simde_vmaxnm_f32(simde_float32x2_t a,simde_float32x2_t b)
```

AST с фрагментами · строки 40–68

```
41 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && (__ARM_NEON_FP >= 6)
42   Возвращает vmaxnm_f32(a, b)
43   Ветка препроцессора — #else
44     Объявляет — simde_float32x2_private r_, a_ = simde_float32x2_to_private(a), b_ = simde_float32x2_to_private(b);
49     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
50     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
50     Фрагмент с неоднозначным синтаксисом — i++)
51     Ветка препроцессора — #if defined(simde_math_fmaxf)
52       Записывает в r_.values[i] значение simde_math_fmaxf(a_.values[i], b_.values[i])
53       Ветка препроцессора — #else
54         Если (a_.values[i] > b_.values[i])
55           Записывает в r_.values[i] значение a_.values[i]
56         Иначе
56           Если (a_.values[i] < b_.values[i])
57             Записывает в r_.values[i] значение b_.values[i]
58           Иначе
58             Если (a_.values[i] == a_.values[i])
59               Записывает в r_.values[i] значение a_.values[i]
60             Иначе
61               Записывает в r_.values[i] значение b_.values[i]
66     Возвращает simde_float32x2_from_private(r_)
```

<a id="sym-2099986"></a>

## simde_vmaxnm_f64

Source/ThirdParty/simde/include/simde/arm/neon/maxnm.h, строка 76 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x1_t simde_vmaxnm_f64(simde_float64x1_t a,simde_float64x1_t b)
```

AST с фрагментами · строки 76–104

```
77 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
78   Возвращает vmaxnm_f64(a, b)
79   Ветка препроцессора — #else
80     Объявляет — simde_float64x1_private r_, a_ = simde_float64x1_to_private(a), b_ = simde_float64x1_to_private(b);
85     Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
86     Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
86     Фрагмент с неоднозначным синтаксисом — i++)
87     Ветка препроцессора — #if defined(simde_math_fmax)
88       Записывает в r_.values[i] значение simde_math_fmax(a_.values[i], b_.values[i])
89       Ветка препроцессора — #else
90         Если (a_.values[i] > b_.values[i])
91           Записывает в r_.values[i] значение a_.values[i]
92         Иначе
92           Если (a_.values[i] < b_.values[i])
93             Записывает в r_.values[i] значение b_.values[i]
94           Иначе
94             Если (a_.values[i] == a_.values[i])
95               Записывает в r_.values[i] значение a_.values[i]
96             Иначе
97               Записывает в r_.values[i] значение b_.values[i]
102     Возвращает simde_float64x1_from_private(r_)
```

<a id="sym-2099987"></a>

## simde_vmaxnmq_f32

Source/ThirdParty/simde/include/simde/arm/neon/maxnm.h, строка 112 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32x4_t simde_vmaxnmq_f32(simde_float32x4_t a,simde_float32x4_t b)
```

AST с фрагментами · строки 112–156

```
113 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A32V8_NATIVE) && (__ARM_NEON_FP >= 6)
114   Возвращает vmaxnmq_f32(a, b)
115   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P6_NATIVE)
116     Возвращает vec_max(a, b)
117     Ветка препроцессора — #else
118       Объявляет — simde_float32x4_private r_, a_ = simde_float32x4_to_private(a), b_ = simde_float32x4_to_private(b);
123       Ветка препроцессора — #if defined(SIMDE_X86_SSE_NATIVE)
124         Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
125           Объявляет — __m128 r = _mm_max_ps(a_.m128, b_.m128);
126           Объявляет — __m128 bnan = _mm_cmpunord_ps(b_.m128, b_.m128);
127           Записывает в r значение _mm_andnot_ps(bnan, r)
128           Записывает в r значение _mm_or_ps(r, _mm_and_ps(a_.m128, bnan))
129           Записывает в r_.m128 значение r
130           Ветка препроцессора — #else
131             Записывает в r_.m128 значение _mm_max_ps(a_.m128, b_.m128)
133         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE) && defined(SIMDE_FAST_NANS)
134           Записывает в r_.v128 значение wasm_f32x4_max(a_.v128, b_.v128)
135           Ветка препроцессора — #else
136             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
137             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
137             Фрагмент с неоднозначным синтаксисом — i++)
138             Ветка препроцессора — #if defined(simde_math_fmaxf)
139               Записывает в r_.values[i] значение simde_math_fmaxf(a_.values[i], b_.values[i])
140               Ветка препроцессора — #else
141                 Если (a_.values[i] > b_.values[i])
142                   Записывает в r_.values[i] значение a_.values[i]
143                 Иначе
143                   Если (a_.values[i] < b_.values[i])
144                     Записывает в r_.values[i] значение b_.values[i]
145                   Иначе
145                     Если (a_.values[i] == a_.values[i])
146                       Записывает в r_.values[i] значение a_.values[i]
147                     Иначе
148                       Записывает в r_.values[i] значение b_.values[i]
154       Возвращает simde_float32x4_from_private(r_)
```

<a id="sym-2099988"></a>

## simde_vmaxnmq_f64

Source/ThirdParty/simde/include/simde/arm/neon/maxnm.h, строка 164 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64x2_t simde_vmaxnmq_f64(simde_float64x2_t a,simde_float64x2_t b)
```

AST с фрагментами · строки 164–208

```
165 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
166   Возвращает vmaxnmq_f64(a, b)
167   Ветка препроцессора — #elif defined(SIMDE_POWER_ALTIVEC_P7_NATIVE)
168     Возвращает vec_max(a, b)
169     Ветка препроцессора — #else
170       Объявляет — simde_float64x2_private r_, a_ = simde_float64x2_to_private(a), b_ = simde_float64x2_to_private(b);
175       Ветка препроцессора — #if defined(SIMDE_X86_SSE2_NATIVE)
176         Ветка препроцессора — #if !defined(SIMDE_FAST_NANS)
177           Объявляет — __m128d r = _mm_max_pd(a_.m128d, b_.m128d);
178           Объявляет — __m128d bnan = _mm_cmpunord_pd(b_.m128d, b_.m128d);
179           Записывает в r значение _mm_andnot_pd(bnan, r)
180           Записывает в r значение _mm_or_pd(r, _mm_and_pd(a_.m128d, bnan))
181           Записывает в r_.m128d значение r
182           Ветка препроцессора — #else
183             Записывает в r_.m128d значение _mm_max_pd(a_.m128d, b_.m128d)
185         Ветка препроцессора — #elif defined(SIMDE_WASM_SIMD128_NATIVE) && defined(SIMDE_FAST_NANS)
186           Записывает в r_.v128 значение wasm_f64x2_max(a_.v128, b_.v128)
187           Ветка препроцессора — #else
188             Объявляет — SIMDE_VECTORIZE for (size_t i = 0 ;
189             Операция — i < (sizeof(r_.values) / sizeof(r_.values[0]))
189             Фрагмент с неоднозначным синтаксисом — i++)
190             Ветка препроцессора — #if defined(simde_math_fmax)
191               Записывает в r_.values[i] значение simde_math_fmax(a_.values[i], b_.values[i])
192               Ветка препроцессора — #else
193                 Если (a_.values[i] > b_.values[i])
194                   Записывает в r_.values[i] значение a_.values[i]
195                 Иначе
195                   Если (a_.values[i] < b_.values[i])
196                     Записывает в r_.values[i] значение b_.values[i]
197                   Иначе
197                     Если (a_.values[i] == a_.values[i])
198                       Записывает в r_.values[i] значение a_.values[i]
199                     Иначе
200                       Записывает в r_.values[i] значение b_.values[i]
206       Возвращает simde_float64x2_from_private(r_)
```

<a id="sym-2099989"></a>

## simde_vmaxv_f32

Source/ThirdParty/simde/include/simde/arm/neon/maxv.h, строка 39 · function

```
simde_vmaxv_f32(simde_float32x2_t a)
```

AST с фрагментами · строки 39–55

```
40 Объявляет — simde_float32_t r;
42 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
43   Записывает в r значение vmaxv_f32(a)
44   Ветка препроцессора — #else
45     Объявляет — simde_float32x2_private a_ = simde_float32x2_to_private(a);
47     Записывает в r значение -SIMDE_MATH_INFINITYF
48     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
49     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
50       Записывает в r значение a_.values[i] > r ? a_.values[i] : r
54 Возвращает r
```

<a id="sym-2099990"></a>

## simde_vmaxv_s8

Source/ThirdParty/simde/include/simde/arm/neon/maxv.h, строка 63 · function

```
SIMDE_FUNCTION_ATTRIBUTES int8_t simde_vmaxv_s8(simde_int8x8_t a)
```

AST с фрагментами · строки 63–79

```
64 Объявляет — int8_t r;
66 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
67   Записывает в r значение vmaxv_s8(a)
68   Ветка препроцессора — #else
69     Объявляет — simde_int8x8_private a_ = simde_int8x8_to_private(a);
71     Записывает в r значение INT8_MIN
72     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
73     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
74       Записывает в r значение a_.values[i] > r ? a_.values[i] : r
78 Возвращает r
```

<a id="sym-2099991"></a>

## simde_vmaxv_s16

Source/ThirdParty/simde/include/simde/arm/neon/maxv.h, строка 87 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_vmaxv_s16(simde_int16x4_t a)
```

AST с фрагментами · строки 87–103

```
88 Объявляет — int16_t r;
90 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
91   Записывает в r значение vmaxv_s16(a)
92   Ветка препроцессора — #else
93     Объявляет — simde_int16x4_private a_ = simde_int16x4_to_private(a);
95     Записывает в r значение INT16_MIN
96     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
97     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
98       Записывает в r значение a_.values[i] > r ? a_.values[i] : r
102 Возвращает r
```

<a id="sym-2099992"></a>

## simde_vmaxv_s32

Source/ThirdParty/simde/include/simde/arm/neon/maxv.h, строка 111 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vmaxv_s32(simde_int32x2_t a)
```

AST с фрагментами · строки 111–127

```
112 Объявляет — int32_t r;
114 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
115   Записывает в r значение vmaxv_s32(a)
116   Ветка препроцессора — #else
117     Объявляет — simde_int32x2_private a_ = simde_int32x2_to_private(a);
119     Записывает в r значение INT32_MIN
120     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
121     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
122       Записывает в r значение a_.values[i] > r ? a_.values[i] : r
126 Возвращает r
```

<a id="sym-2099993"></a>

## simde_vmaxv_u8

Source/ThirdParty/simde/include/simde/arm/neon/maxv.h, строка 135 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint8_t simde_vmaxv_u8(simde_uint8x8_t a)
```

AST с фрагментами · строки 135–151

```
136 Объявляет — uint8_t r;
138 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
139   Записывает в r значение vmaxv_u8(a)
140   Ветка препроцессора — #else
141     Объявляет — simde_uint8x8_private a_ = simde_uint8x8_to_private(a);
143     Записывает в r значение 0
144     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
145     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
146       Записывает в r значение a_.values[i] > r ? a_.values[i] : r
150 Возвращает r
```

<a id="sym-2099994"></a>

## simde_vmaxv_u16

Source/ThirdParty/simde/include/simde/arm/neon/maxv.h, строка 159 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint16_t simde_vmaxv_u16(simde_uint16x4_t a)
```

AST с фрагментами · строки 159–175

```
160 Объявляет — uint16_t r;
162 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
163   Записывает в r значение vmaxv_u16(a)
164   Ветка препроцессора — #else
165     Объявляет — simde_uint16x4_private a_ = simde_uint16x4_to_private(a);
167     Записывает в r значение 0
168     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
169     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
170       Записывает в r значение a_.values[i] > r ? a_.values[i] : r
174 Возвращает r
```

<a id="sym-2099995"></a>

## simde_vmaxv_u32

Source/ThirdParty/simde/include/simde/arm/neon/maxv.h, строка 183 · function

```
SIMDE_FUNCTION_ATTRIBUTES uint32_t simde_vmaxv_u32(simde_uint32x2_t a)
```

AST с фрагментами · строки 183–199

```
184 Объявляет — uint32_t r;
186 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
187   Записывает в r значение vmaxv_u32(a)
188   Ветка препроцессора — #else
189     Объявляет — simde_uint32x2_private a_ = simde_uint32x2_to_private(a);
191     Записывает в r значение 0
192     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
193     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
194       Записывает в r значение a_.values[i] > r ? a_.values[i] : r
198 Возвращает r
```

<a id="sym-2099996"></a>

## simde_vmaxvq_f32

Source/ThirdParty/simde/include/simde/arm/neon/maxv.h, строка 207 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float32_t simde_vmaxvq_f32(simde_float32x4_t a)
```

AST с фрагментами · строки 207–223

```
208 Объявляет — simde_float32_t r;
210 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
211   Записывает в r значение vmaxvq_f32(a)
212   Ветка препроцессора — #else
213     Объявляет — simde_float32x4_private a_ = simde_float32x4_to_private(a);
215     Записывает в r значение -SIMDE_MATH_INFINITYF
216     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
217     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
218       Записывает в r значение a_.values[i] > r ? a_.values[i] : r
222 Возвращает r
```

<a id="sym-2099997"></a>

## simde_vmaxvq_f64

Source/ThirdParty/simde/include/simde/arm/neon/maxv.h, строка 231 · function

```
SIMDE_FUNCTION_ATTRIBUTES simde_float64_t simde_vmaxvq_f64(simde_float64x2_t a)
```

AST с фрагментами · строки 231–247

```
232 Объявляет — simde_float64_t r;
234 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
235   Записывает в r значение vmaxvq_f64(a)
236   Ветка препроцессора — #else
237     Объявляет — simde_float64x2_private a_ = simde_float64x2_to_private(a);
239     Записывает в r значение -SIMDE_MATH_INFINITY
240     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
241     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
242       Записывает в r значение a_.values[i] > r ? a_.values[i] : r
246 Возвращает r
```

<a id="sym-2099998"></a>

## simde_vmaxvq_s8

Source/ThirdParty/simde/include/simde/arm/neon/maxv.h, строка 255 · function

```
SIMDE_FUNCTION_ATTRIBUTES int8_t simde_vmaxvq_s8(simde_int8x16_t a)
```

AST с фрагментами · строки 255–271

```
256 Объявляет — int8_t r;
258 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
259   Записывает в r значение vmaxvq_s8(a)
260   Ветка препроцессора — #else
261     Объявляет — simde_int8x16_private a_ = simde_int8x16_to_private(a);
263     Записывает в r значение INT8_MIN
264     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
265     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
266       Записывает в r значение a_.values[i] > r ? a_.values[i] : r
270 Возвращает r
```

<a id="sym-2099999"></a>

## simde_vmaxvq_s16

Source/ThirdParty/simde/include/simde/arm/neon/maxv.h, строка 279 · function

```
SIMDE_FUNCTION_ATTRIBUTES int16_t simde_vmaxvq_s16(simde_int16x8_t a)
```

AST с фрагментами · строки 279–295

```
280 Объявляет — int16_t r;
282 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
283   Записывает в r значение vmaxvq_s16(a)
284   Ветка препроцессора — #else
285     Объявляет — simde_int16x8_private a_ = simde_int16x8_to_private(a);
287     Записывает в r значение INT16_MIN
288     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
289     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
290       Записывает в r значение a_.values[i] > r ? a_.values[i] : r
294 Возвращает r
```

<a id="sym-2100000"></a>

## simde_vmaxvq_s32

Source/ThirdParty/simde/include/simde/arm/neon/maxv.h, строка 303 · function

```
SIMDE_FUNCTION_ATTRIBUTES int32_t simde_vmaxvq_s32(simde_int32x4_t a)
```

AST с фрагментами · строки 303–319

```
304 Объявляет — int32_t r;
306 Ветка препроцессора — #if defined(SIMDE_ARM_NEON_A64V8_NATIVE)
307   Записывает в r значение vmaxvq_s32(a)
308   Ветка препроцессора — #else
309     Объявляет — simde_int32x4_private a_ = simde_int32x4_to_private(a);
311     Записывает в r значение INT32_MIN
312     Вызывает SIMDE_VECTORIZE_REDUCTION(max:r)
313     Цикл — for (size_t i = 0 ; i < (sizeof(a_.values) / sizeof(a_.values[0])) ; i++)
314       Записывает в r значение a_.values[i] > r ? a_.values[i] : r
318 Возвращает r
```

