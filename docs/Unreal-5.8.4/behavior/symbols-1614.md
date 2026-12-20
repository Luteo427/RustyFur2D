# Записи 1613001–1614000

[По модулям](README.md) · [Предыдущий том](symbols-1613.md) · [Следующий том](symbols-1615.md)

<a id="sym-1613001"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 297 · function

```
auto boost::asio::associator::get(const detail::composed_op<Impl,Work,Handler,Signature> & h,const DefaultCandidate & c)
```

AST · строки 297–302

```
301 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1613002"></a>

## boost::asio::composed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/composed.hpp, строка 392 · function

```
decltype(detail::make_initiate_composed<Signatures...> (static_cast<Implementation &&> (implementation),detail::make_composed_io_executors (detail::get_composed_io_executor (static_cast<IoObjectsOrExecutors &&> (io_objects_or_executors))...))) boost::asio::composed(Implementation && implementation,IoObjectsOrExecutors &&...io_objects_or_executors)
```

AST · строки 392–408

```
402 Возвращает detail::make_initiate_composed<Signatures...>( static_cast<Implementation&&>(implementation), detail::make_composed_io_executors( detail::get_composed_io_executor( static_cast<IoObjectsOrExecutors&&>( io_objects_or_executors))...))
```

<a id="sym-1613003"></a>

## boost::asio::config_service::config_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/config.hpp, строка 44 · prototype

```
BOOST_ASIO_DECL boost::asio::config_service::config_service(execution_context & ctx)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1613004"></a>

## boost::asio::config_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/config.hpp, строка 47 · prototype

```
BOOST_ASIO_DECL void boost::asio::config_service::shutdown()
```

Комментарий исходника

```
Shutdown the service.
```

<a id="sym-1613005"></a>

## boost::asio::config_service::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/config.hpp, строка 50 · prototype

```
BOOST_ASIO_DECL const char * boost::asio::config_service::get_value(const char * section,const char * key,char * value,std::size_t value_len) const
```

Комментарий исходника

```
Retrieve a configuration value.
```

<a id="sym-1613006"></a>

## boost::asio::config::config

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/config.hpp, строка 64 · function

```
boost::asio::config::config(execution_context & context)
```

AST · строки 64–67

```
65 Инициализирует — : service_(use_service<config_service>(context))
66 Пустое тело функции.
```

<a id="sym-1613007"></a>

## boost::asio::config::config

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/config.hpp, строка 70 · function

```
boost::asio::config::config(const config & other)
```

AST · строки 70–73

```
71 Инициализирует — : service_(other.service_)
72 Пустое тело функции.
```

<a id="sym-1613008"></a>

## boost::asio::config::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/config.hpp, строка 78 · prototype

```
constraint_t<is_integral<T>::value,T> boost::asio::config::get(const char * section,const char * key,T default_value) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617308)

<a id="sym-1613009"></a>

## boost::asio::config_from_concurrency_hint::config_from_concurrency_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/config.hpp, строка 97 · prototype

```
BOOST_ASIO_DECL boost::asio::config_from_concurrency_hint::config_from_concurrency_hint()
```

Комментарий исходника

```
Construct with a default concurrency hint.
```

<a id="sym-1613010"></a>

## boost::asio::config_from_concurrency_hint::config_from_concurrency_hint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/config.hpp, строка 100 · function

```
boost::asio::config_from_concurrency_hint::config_from_concurrency_hint(int concurrency_hint)
```

AST · строки 100–103

```
101 Инициализирует — : concurrency_hint_(concurrency_hint)
102 Пустое тело функции.
```

<a id="sym-1613011"></a>

## boost::asio::config_from_concurrency_hint::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/config.hpp, строка 106 · prototype

```
BOOST_ASIO_DECL void boost::asio::config_from_concurrency_hint::make(execution_context & ctx) const
```

Комментарий исходника

```
Add a concrete service to the specified execution context.
```

<a id="sym-1613012"></a>

## boost::asio::config_from_string::config_from_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/config.hpp, строка 135 · function

```
boost::asio::config_from_string::config_from_string(std::string s)
```

AST · строки 135–139

```
136 Инициализирует — : string_(static_cast<std::string&&>(s)), prefix_()
138 Пустое тело функции.
```

<a id="sym-1613013"></a>

## boost::asio::config_from_string::config_from_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/config.hpp, строка 142 · function

```
boost::asio::config_from_string::config_from_string(std::string s,std::string prefix)
```

AST · строки 142–146

```
143 Инициализирует — : string_(static_cast<std::string&&>(s)), prefix_(static_cast<std::string&&>(prefix))
145 Пустое тело функции.
```

<a id="sym-1613014"></a>

## boost::asio::config_from_string::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/config.hpp, строка 149 · prototype

```
BOOST_ASIO_DECL void boost::asio::config_from_string::make(execution_context & ctx) const
```

Комментарий исходника

```
Add a concrete service to the specified execution context.
```

<a id="sym-1613015"></a>

## boost::asio::config_from_env::config_from_env

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/config.hpp, строка 170 · prototype

```
BOOST_ASIO_DECL boost::asio::config_from_env::config_from_env()
```

Комментарий исходника

```
Construct with the default prefix "asio".
```

<a id="sym-1613016"></a>

## boost::asio::config_from_env::config_from_env

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/config.hpp, строка 173 · function

```
boost::asio::config_from_env::config_from_env(std::string prefix)
```

AST · строки 173–176

```
174 Инициализирует — : prefix_(static_cast<std::string&&>(prefix))
175 Пустое тело функции.
```

<a id="sym-1613017"></a>

## boost::asio::config_from_env::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/config.hpp, строка 179 · prototype

```
BOOST_ASIO_DECL void boost::asio::config_from_env::make(execution_context & ctx) const
```

Комментарий исходника

```
Add a concrete service to the specified execution context.
```

<a id="sym-1613018"></a>

## boost::asio::detail::default_connect_condition::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect.hpp, строка 85 · function

```
bool boost::asio::detail::default_connect_condition::operator ()(const boost::system::error_code &,const Endpoint &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–88

```
87 Возвращает true
```

<a id="sym-1613019"></a>

## boost::asio::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect.hpp, строка 159 · prototype

```
Protocol::endpoint boost::asio::connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,constraint_t<is_endpoint_sequence<EndpointSequence>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617326)

Комментарий исходника

```
This function attempts to connect a socket to one of a sequence of
endpoints. It does this by repeated calls to the socket's @c connect member
function, once for each endpoint in the sequence, until a connection is
successfully established.

@param s The socket to be connected. If the socket is already open, it will
be closed.

@param endpoints A sequence of endpoints.

@returns The successfully connected endpoint.

@throws boost::system::system_error Thrown on failure. If the sequence is
empty, the associated @c error_code is boost::asio::error::not_found.
Otherwise, contains the error from the last connection attempt.

@par Example
@code tcp::resolver r(my_context);
tcp::resolver::query q("host", "service");
tcp::socket s(my_context);
boost::asio::connect(s, r.resolve(q)); @endcode
```

<a id="sym-1613020"></a>

## boost::asio::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect.hpp, строка 196 · prototype

```
Protocol::endpoint boost::asio::connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,boost::system::error_code & ec,constraint_t<is_endpoint_sequence<EndpointSequence>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617327)

Комментарий исходника

```
This function attempts to connect a socket to one of a sequence of
endpoints. It does this by repeated calls to the socket's @c connect member
function, once for each endpoint in the sequence, until a connection is
successfully established.

@param s The socket to be connected. If the socket is already open, it will
be closed.

@param endpoints A sequence of endpoints.

@param ec Set to indicate what error occurred, if any. If the sequence is
empty, set to boost::asio::error::not_found. Otherwise, contains the error
from the last connection attempt.

@returns On success, the successfully connected endpoint. Otherwise, a
default-constructed endpoint.

@par Example
@code tcp::resolver r(my_context);
tcp::resolver::query q("host", "service");
tcp::socket s(my_context);
boost::system::error_code ec;
boost::asio::connect(s, r.resolve(q), ec);
if (ec)
{
  // An error occurred.
} @endcode
```

<a id="sym-1613021"></a>

## boost::asio::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect.hpp, строка 230 · prototype

```
Iterator boost::asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617328)

Комментарий исходника

```
This function attempts to connect a socket to one of a sequence of
endpoints. It does this by repeated calls to the socket's @c connect member
function, once for each endpoint in the sequence, until a connection is
successfully established.

@param s The socket to be connected. If the socket is already open, it will
be closed.

@param begin An iterator pointing to the start of a sequence of endpoints.

@param end An iterator pointing to the end of a sequence of endpoints.

@returns An iterator denoting the successfully connected endpoint.

@throws boost::system::system_error Thrown on failure. If the sequence is
empty, the associated @c error_code is boost::asio::error::not_found.
Otherwise, contains the error from the last connection attempt.

@par Example
@code tcp::resolver r(my_context);
tcp::resolver::query q("host", "service");
tcp::resolver::results_type e = r.resolve(q);
tcp::socket s(my_context);
boost::asio::connect(s, e.begin(), e.end()); @endcode
```

<a id="sym-1613022"></a>

## boost::asio::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect.hpp, строка 267 · prototype

```
Iterator boost::asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,boost::system::error_code & ec)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617329)

Комментарий исходника

```
This function attempts to connect a socket to one of a sequence of
endpoints. It does this by repeated calls to the socket's @c connect member
function, once for each endpoint in the sequence, until a connection is
successfully established.

@param s The socket to be connected. If the socket is already open, it will
be closed.

@param begin An iterator pointing to the start of a sequence of endpoints.

@param end An iterator pointing to the end of a sequence of endpoints.

@param ec Set to indicate what error occurred, if any. If the sequence is
empty, set to boost::asio::error::not_found. Otherwise, contains the error
from the last connection attempt.

@returns On success, an iterator denoting the successfully connected
endpoint. Otherwise, the end iterator.

@par Example
@code tcp::resolver r(my_context);
tcp::resolver::query q("host", "service");
tcp::resolver::results_type e = r.resolve(q);
tcp::socket s(my_context);
boost::system::error_code ec;
boost::asio::connect(s, e.begin(), e.end(), ec);
if (ec)
{
  // An error occurred.
} @endcode
```

<a id="sym-1613023"></a>

## boost::asio::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect.hpp, строка 323 · prototype

```
Protocol::endpoint boost::asio::connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,ConnectCondition connect_condition,constraint_t<is_endpoint_sequence<EndpointSequence>::value>=0,constraint_t<is_connect_condition<ConnectCondition,decltype(declval<const EndpointSequence &> ().begin ()) >::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617330)

<a id="sym-1613024"></a>

## boost::asio::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect.hpp, строка 395 · prototype

```
Protocol::endpoint boost::asio::connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,ConnectCondition connect_condition,boost::system::error_code & ec,constraint_t<is_endpoint_sequence<EndpointSequence>::value>=0,constraint_t<is_connect_condition<ConnectCondition,decltype(declval<const EndpointSequence &> ().begin ()) >::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617331)

<a id="sym-1613025"></a>

## boost::asio::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect.hpp, строка 462 · prototype

```
Iterator boost::asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,ConnectCondition connect_condition,constraint_t<is_connect_condition<ConnectCondition,Iterator>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617332)

<a id="sym-1613026"></a>

## boost::asio::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect.hpp, строка 533 · prototype

```
Iterator boost::asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,ConnectCondition connect_condition,boost::system::error_code & ec,constraint_t<is_connect_condition<ConnectCondition,Iterator>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617333)

<a id="sym-1613027"></a>

## boost::asio::async_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect.hpp, строка 631 · function

```
decltype(async_initiate<RangeConnectToken,void (boost::system::error_code,typename Protocol::endpoint)> (declval<detail::initiate_async_range_connect<Protocol,Executor>> (),token,endpoints,declval<detail::default_connect_condition> ())) boost::asio::async_connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,RangeConnectToken && token=default_completion_token_t<Executor> (),constraint_t<is_endpoint_sequence<EndpointSequence>::value>=0,constraint_t<!is_connect_condition<RangeConnectToken,decltype(declval<const EndpointSequence &> ().begin ()) >::value>=0)
```

AST · строки 631–651

```
647 Возвращает async_initiate<RangeConnectToken, void (boost::system::error_code, typename Protocol::endpoint)>( detail::initiate_async_range_connect<Protocol, Executor>(s), token, endpoints, detail::default_connect_condition())
```

<a id="sym-1613028"></a>

## boost::asio::async_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect.hpp, строка 721 · function

```
decltype(async_initiate<IteratorConnectToken,void (boost::system::error_code,Iterator)> (declval<detail::initiate_async_iterator_connect<Protocol,Executor>> (),token,begin,end,declval<detail::default_connect_condition> ())) boost::asio::async_connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,IteratorConnectToken && token=default_completion_token_t<Executor> (),constraint_t<!is_connect_condition<IteratorConnectToken,Iterator>::value>=0)
```

AST · строки 721–737

```
733 Возвращает async_initiate<IteratorConnectToken, void (boost::system::error_code, Iterator)>( detail::initiate_async_iterator_connect<Protocol, Executor>(s), token, begin, end, detail::default_connect_condition())
```

<a id="sym-1613029"></a>

## boost::asio::async_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect.hpp, строка 855 · function

```
decltype(async_initiate<RangeConnectToken,void (boost::system::error_code,typename Protocol::endpoint)> (declval<detail::initiate_async_range_connect<Protocol,Executor>> (),token,endpoints,connect_condition)) boost::asio::async_connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,ConnectCondition connect_condition,RangeConnectToken && token=default_completion_token_t<Executor> (),constraint_t<is_endpoint_sequence<EndpointSequence>::value>=0,constraint_t<is_connect_condition<ConnectCondition,decltype(declval<const EndpointSequence &> ().begin ()) >::value>=0)
```

AST · строки 855–875

```
871 Возвращает async_initiate<RangeConnectToken, void (boost::system::error_code, typename Protocol::endpoint)>( detail::initiate_async_range_connect<Protocol, Executor>(s), token, endpoints, connect_condition)
```

<a id="sym-1613030"></a>

## boost::asio::async_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect.hpp, строка 995 · function

```
decltype(async_initiate<IteratorConnectToken,void (boost::system::error_code,Iterator)> (declval<detail::initiate_async_iterator_connect<Protocol,Executor>> (),token,begin,end,connect_condition)) boost::asio::async_connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,ConnectCondition connect_condition,IteratorConnectToken && token=default_completion_token_t<Executor> (),constraint_t<is_connect_condition<ConnectCondition,Iterator>::value>=0)
```

AST · строки 995–1011

```
1007 Возвращает async_initiate<IteratorConnectToken, void (boost::system::error_code, Iterator)>( detail::initiate_async_iterator_connect<Protocol, Executor>(s), token, begin, end, connect_condition)
```

<a id="sym-1613031"></a>

## boost::asio::detail::create_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect_pipe.hpp, строка 39 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::create_pipe(native_pipe_handle p[2],boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613032"></a>

## boost::asio::detail::close_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect_pipe.hpp, строка 42 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::close_pipe(native_pipe_handle p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613033"></a>

## boost::asio::connect_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect_pipe.hpp, строка 55 · prototype

```
void boost::asio::connect_pipe(basic_readable_pipe<Executor1> & read_end,basic_writable_pipe<Executor2> & write_end)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617359)

Комментарий исходника

```
@param read_end The read end of the pipe.

@param write_end The write end of the pipe.

@throws boost::system::system_error Thrown on failure.
```

<a id="sym-1613034"></a>

## boost::asio::connect_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/connect_pipe.hpp, строка 69 · prototype

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::connect_pipe(basic_readable_pipe<Executor1> & read_end,basic_writable_pipe<Executor2> & write_end,boost::system::error_code & ec)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617360)

Комментарий исходника

```
@param read_end The read end of the pipe.

@param write_end The write end of the pipe.

@throws boost::system::system_error Thrown on failure.

@param ec Set to indicate what error occurred, if any.
```

<a id="sym-1613035"></a>

## boost::asio::consign_t::consign_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/consign.hpp, строка 40 · function

```
boost::asio::consign_t::consign_t(T && completion_token,V &&...values)
```

AST · строки 40–44

```
41 Инициализирует — : token_(static_cast<T&&>(completion_token)), values_(static_cast<V&&>(values)...)
43 Пустое тело функции.
```

<a id="sym-1613036"></a>

## boost::asio::consign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/consign.hpp, строка 63 · function

```
BOOST_ASIO_NODISCARD consign_t<decay_t<CompletionToken>,decay_t<Values>...> boost::asio::consign(CompletionToken && completion_token,Values &&...values)
```

AST · строки 63–68

```
65 Возвращает consign_t<decay_t<CompletionToken>, decay_t<Values>...>( static_cast<CompletionToken&&>(completion_token), static_cast<Values&&>(values)...)
```

<a id="sym-1613037"></a>

## boost::asio::coroutine::coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/coroutine.hpp, строка 246 · function

```
boost::asio::coroutine::coroutine()
```

AST · строки 246–246

```
246 Инициализирует — : value_(0)
246 Пустое тело функции.
```

<a id="sym-1613038"></a>

## boost::asio::coroutine::is_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/coroutine.hpp, строка 249 · function

```
bool boost::asio::coroutine::is_child() const
```

Результат определяет оператор < для левого операнда value_ и правого операнда 0.

AST · строки 249–249

```
249 Возвращает value_ < 0
```

<a id="sym-1613039"></a>

## boost::asio::coroutine::is_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/coroutine.hpp, строка 252 · function

```
bool boost::asio::coroutine::is_parent() const
```

AST · строки 252–252

```
252 Возвращает !is_child()
```

<a id="sym-1613040"></a>

## boost::asio::coroutine::is_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/coroutine.hpp, строка 255 · function

```
bool boost::asio::coroutine::is_complete() const
```

Результат определяет оператор == для левого операнда value_ и правого операнда -1.

AST · строки 255–255

```
255 Возвращает value_ == -1
```

<a id="sym-1613041"></a>

## boost::asio::detail::coroutine_ref::coroutine_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/coroutine.hpp, строка 267 · function

```
boost::asio::detail::coroutine_ref::coroutine_ref(coroutine & c)
```

AST · строки 267–267

```
267 Инициализирует — : value_(c.value_), modified_(false)
267 Пустое тело функции.
```

<a id="sym-1613042"></a>

## boost::asio::detail::coroutine_ref::coroutine_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/coroutine.hpp, строка 268 · function

```
boost::asio::detail::coroutine_ref::coroutine_ref(coroutine * c)
```

AST · строки 268–268

```
268 Инициализирует — : value_(c->value_), modified_(false)
268 Пустое тело функции.
```

<a id="sym-1613043"></a>

## boost::asio::detail::coroutine_ref::coroutine_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/coroutine.hpp, строка 269 · prototype

```
boost::asio::detail::coroutine_ref::coroutine_ref(const coroutine_ref &)
```

Явное объявление · строки 269–269

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1613044"></a>

## boost::asio::detail::coroutine_ref::~coroutine_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/coroutine.hpp, строка 270 · function

```
boost::asio::detail::coroutine_ref::~coroutine_ref()
```

AST · строки 270–270

```
270 Если (!modified_)
270   Записывает в value_ значение -1
```

<a id="sym-1613045"></a>

## boost::asio::detail::coroutine_ref::operator int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/coroutine.hpp, строка 271 · function

```
boost::asio::detail::coroutine_ref::operator int() const
```

Границы Ctags · строки 271–271

```
271 Возвращает value_
```

<a id="sym-1613046"></a>

## boost::asio::detail::coroutine_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/coroutine.hpp, строка 272 · function

```
int & boost::asio::detail::coroutine_ref::operator =(int v)
```

Границы Ctags · строки 272–272

```
272 Записывает в modified_ значение true
272 Возвращает value_ = v
```

<a id="sym-1613047"></a>

## boost::asio::detail::coroutine_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/coroutine.hpp, строка 274 · prototype

```
void boost::asio::detail::coroutine_ref::operator =(const coroutine_ref &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613048"></a>

## boost::asio::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/defer.hpp, строка 83 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_defer> (),token)) boost::asio::defer(NullaryToken && token)
```

AST · строки 83–90

```
88 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_defer(), token)
```

<a id="sym-1613049"></a>

## boost::asio::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/defer.hpp, строка 166 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_defer_with_executor<Executor>> (),token)) boost::asio::defer(const Executor & ex,NullaryToken && token=default_completion_token_t<Executor> (),constraint_t<(execution::is_executor<Executor>::value && can_require<Executor,execution::blocking_t::never_t>::value)||is_executor<Executor>::value>=0)
```

AST · строки 166–180

```
178 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_defer_with_executor<Executor>(ex), token)
```

<a id="sym-1613050"></a>

## boost::asio::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/defer.hpp, строка 198 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_defer_with_executor<typename ExecutionContext::executor_type>> (),token)) boost::asio::defer(ExecutionContext & ctx,NullaryToken && token=default_completion_token_t<typename ExecutionContext::executor_type> (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 198–213

```
209 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_defer_with_executor< typename ExecutionContext::executor_type>( ctx.get_executor()), token)
```

<a id="sym-1613051"></a>

## boost::asio::detail::deferred_sequence_handler::deferred_sequence_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 65 · function

```
boost::asio::detail::deferred_sequence_handler::deferred_sequence_handler(H && handler,T && tail)
```

AST · строки 65–69

```
66 Инициализирует — : handler_(static_cast<H&&>(handler)), tail_(static_cast<T&&>(tail))
68 Пустое тело функции.
```

<a id="sym-1613052"></a>

## boost::asio::detail::deferred_sequence_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 72 · function

```
void boost::asio::detail::deferred_sequence_handler::operator ()(Args &&...args)
```

AST · строки 72–77

```
74 Вызывает static_cast<Tail&&>(tail_)( static_cast<Args&&>(args)...)( static_cast<Handler&&>(handler_))
```

<a id="sym-1613053"></a>

## boost::asio::detail::deferred_sequence_base::initiate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 91 · function

```
void boost::asio::detail::deferred_sequence_base::initiate::operator ()(Handler && handler,Head head,Tail && tail)
```

AST · строки 91–96

```
93 Вызывает static_cast<Head&&>(head)( deferred_sequence_handler<decay_t<Handler>, decay_t<Tail>>( static_cast<Handler&&>(handler), static_cast<Tail&&>(tail)))
```

<a id="sym-1613054"></a>

## boost::asio::detail::deferred_sequence_base::deferred_sequence_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 104 · function

```
boost::asio::detail::deferred_sequence_base::deferred_sequence_base(H && head,T && tail)
```

AST · строки 104–108

```
105 Инициализирует — : head_(static_cast<H&&>(head)), tail_(static_cast<T&&>(tail))
107 Пустое тело функции.
```

<a id="sym-1613055"></a>

## boost::asio::detail::deferred_sequence_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 111 · function

```
auto boost::asio::detail::deferred_sequence_base::operator ()(CompletionToken && token)
```

AST · строки 111–119

```
117 Возвращает async_initiate<CompletionToken, Signatures...>(initiate(), token, static_cast<Head&&>(head_), static_cast<Tail&&>(tail_))
```

<a id="sym-1613056"></a>

## boost::asio::detail::deferred_sequence_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 122 · function

```
auto boost::asio::detail::deferred_sequence_base::operator ()(CompletionToken && token) const
```

AST · строки 122–129

```
127 Возвращает async_initiate<CompletionToken, Signatures...>( initiate(), token, head_, tail_)
```

<a id="sym-1613057"></a>

## boost::asio::deferred_noop::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 161 · function

```
void boost::asio::deferred_noop::operator ()(Args &&...)
```

AST · строки 161–163

```
162 Пустое тело функции.
```

<a id="sym-1613058"></a>

## boost::asio::deferred_noop::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 167 · function

```
void boost::asio::deferred_noop::operator ()(Args &&...) const
```

AST · строки 167–169

```
168 Пустое тело функции.
```

<a id="sym-1613059"></a>

## boost::asio::deferred_function::deferred_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 190 · function

```
boost::asio::deferred_function::deferred_function(deferred_init_tag,F && function)
```

AST · строки 190–193

```
191 Инициализирует — : function_(static_cast<F&&>(function))
192 Пустое тело функции.
```

<a id="sym-1613060"></a>

## boost::asio::deferred_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 200 · function

```
auto boost::asio::deferred_function::operator ()(Args &&...args)
```

AST · строки 200–205

```
204 Возвращает static_cast<Function&&>(function_)(static_cast<Args&&>(args)...)
```

<a id="sym-1613061"></a>

## boost::asio::deferred_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 208 · function

```
auto boost::asio::deferred_function::operator ()(Args &&...args) const
```

AST · строки 208–212

```
211 Возвращает Function(function_)(static_cast<Args&&>(args)...)
```

<a id="sym-1613062"></a>

## boost::asio::deferred_values::initiate::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 232 · function

```
void boost::asio::deferred_values::initiate::operator ()(Handler handler,V &&...values)
```

AST · строки 232–235

```
234 Вызывает static_cast<Handler&&>(handler)(static_cast<V&&>(values)...)
```

<a id="sym-1613063"></a>

## boost::asio::deferred_values::invoke_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 239 · function

```
decltype(async_initiate<CompletionToken,void (Values...)> (initiate (),token,std::get<I> (static_cast<std::tuple<Values...> &&> (this->values_))...)) boost::asio::deferred_values::invoke_helper(CompletionToken && token,detail::index_sequence<I...>)
```

AST · строки 239–246

```
244 Возвращает async_initiate<CompletionToken, void(Values...)>(initiate(), token, std::get<I>(static_cast<std::tuple<Values...>&&>(values_))...)
```

<a id="sym-1613064"></a>

## boost::asio::deferred_values::const_invoke_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 249 · function

```
decltype(async_initiate<CompletionToken,void (Values...)> (initiate (),token,std::get<I> (values_)...)) boost::asio::deferred_values::const_invoke_helper(CompletionToken && token,detail::index_sequence<I...>)
```

AST · строки 249–257

```
255 Возвращает async_initiate<CompletionToken, void(Values...)>( initiate(), token, std::get<I>(values_)...)
```

<a id="sym-1613065"></a>

## boost::asio::deferred_values::deferred_values

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 263 · function

```
boost::asio::deferred_values::deferred_values(deferred_init_tag,V &&...values)
```

AST · строки 263–267

```
265 Инициализирует — : values_(static_cast<V&&>(values)...)
266 Пустое тело функции.
```

<a id="sym-1613066"></a>

## boost::asio::deferred_values::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 271 · function

```
auto boost::asio::deferred_values::operator ()(CompletionToken && token)
```

AST · строки 271–280

```
277 Возвращает this->invoke_helper( static_cast<CompletionToken&&>(token), detail::index_sequence_for<Values...>())
```

<a id="sym-1613067"></a>

## boost::asio::deferred_values::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 283 · function

```
auto boost::asio::deferred_values::operator ()(CompletionToken && token) const
```

AST · строки 283–292

```
289 Возвращает this->const_invoke_helper( static_cast<CompletionToken&&>(token), detail::index_sequence_for<Values...>())
```

<a id="sym-1613068"></a>

## boost::asio::deferred_async_operation::invoke_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 313 · function

```
decltype(async_initiate<CompletionToken,Signature> (static_cast<initiation_t &&> (initiation_),token,std::get<I> (static_cast<init_args_t &&> (init_args_))...)) boost::asio::deferred_async_operation::invoke_helper(CompletionToken && token,detail::index_sequence<I...>)
```

AST · строки 313–322

```
319 Возвращает async_initiate<CompletionToken, Signature>( static_cast<initiation_t&&>(initiation_), token, std::get<I>(static_cast<init_args_t&&>(init_args_))...)
```

<a id="sym-1613069"></a>

## boost::asio::deferred_async_operation::const_invoke_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 325 · function

```
auto boost::asio::deferred_async_operation::const_invoke_helper(CompletionToken && token,detail::index_sequence<I...>) const
```

AST · строки 325–334

```
332 Возвращает async_initiate<CompletionToken, Signature>( initiation_t(initiation_), token, std::get<I>(init_args_)...)
```

<a id="sym-1613070"></a>

## boost::asio::deferred_async_operation::deferred_async_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 340 · function

```
boost::asio::deferred_async_operation::deferred_async_operation(deferred_init_tag,I && initiation,A &&...init_args)
```

AST · строки 340–345

```
342 Инициализирует — : initiation_(static_cast<I&&>(initiation)), init_args_(static_cast<A&&>(init_args)...)
344 Пустое тело функции.
```

<a id="sym-1613071"></a>

## boost::asio::deferred_async_operation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 349 · function

```
auto boost::asio::deferred_async_operation::operator ()(CompletionToken && token)
```

AST · строки 349–358

```
355 Возвращает this->invoke_helper( static_cast<CompletionToken&&>(token), detail::index_sequence_for<InitArgs...>())
```

<a id="sym-1613072"></a>

## boost::asio::deferred_async_operation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 361 · function

```
auto boost::asio::deferred_async_operation::operator ()(CompletionToken && token) const
```

AST · строки 361–370

```
367 Возвращает this->const_invoke_helper( static_cast<CompletionToken&&>(token), detail::index_sequence_for<InitArgs...>())
```

<a id="sym-1613073"></a>

## boost::asio::deferred_async_operation::invoke_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 386 · function

```
decltype(async_initiate<CompletionToken,Signatures...> (static_cast<initiation_t &&> (initiation_),token,std::get<I> (static_cast<init_args_t &&> (init_args_))...)) boost::asio::deferred_async_operation::invoke_helper(CompletionToken && token,detail::index_sequence<I...>)
```

AST · строки 386–395

```
392 Возвращает async_initiate<CompletionToken, Signatures...>( static_cast<initiation_t&&>(initiation_), token, std::get<I>(static_cast<init_args_t&&>(init_args_))...)
```

<a id="sym-1613074"></a>

## boost::asio::deferred_async_operation::const_invoke_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 398 · function

```
auto boost::asio::deferred_async_operation::const_invoke_helper(CompletionToken && token,detail::index_sequence<I...>) const
```

AST · строки 398–406

```
404 Возвращает async_initiate<CompletionToken, Signatures...>( initiation_t(initiation_), token, std::get<I>(init_args_)...)
```

<a id="sym-1613075"></a>

## boost::asio::deferred_async_operation::deferred_async_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 412 · function

```
boost::asio::deferred_async_operation::deferred_async_operation(deferred_init_tag,I && initiation,A &&...init_args)
```

AST · строки 412–417

```
414 Инициализирует — : initiation_(static_cast<I&&>(initiation)), init_args_(static_cast<A&&>(init_args)...)
416 Пустое тело функции.
```

<a id="sym-1613076"></a>

## boost::asio::deferred_async_operation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 421 · function

```
auto boost::asio::deferred_async_operation::operator ()(CompletionToken && token)
```

AST · строки 421–430

```
427 Возвращает this->invoke_helper( static_cast<CompletionToken&&>(token), detail::index_sequence_for<InitArgs...>())
```

<a id="sym-1613077"></a>

## boost::asio::deferred_async_operation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 433 · function

```
auto boost::asio::deferred_async_operation::operator ()(CompletionToken && token) const
```

AST · строки 433–442

```
439 Возвращает this->const_invoke_helper( static_cast<CompletionToken&&>(token), detail::index_sequence_for<InitArgs...>())
```

<a id="sym-1613078"></a>

## boost::asio::deferred_sequence::deferred_sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 460 · function

```
boost::asio::deferred_sequence::deferred_sequence(deferred_init_tag,H && head,T && tail)
```

AST · строки 460–464

```
461 Инициализирует — : detail::deferred_sequence_types<Head, Tail>::base( static_cast<H&&>(head), static_cast<T&&>(tail))
463 Пустое тело функции.
```

<a id="sym-1613079"></a>

## boost::asio::deferred_sequence::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 468 · prototype

```
auto boost::asio::deferred_sequence::operator ()(CompletionToken && token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613080"></a>

## boost::asio::deferred_sequence::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 471 · prototype

```
auto boost::asio::deferred_sequence::operator ()(CompletionToken && token) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1613081"></a>

## boost::asio::deferred_conditional::deferred_conditional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 491 · function

```
boost::asio::deferred_conditional::deferred_conditional(bool b,T && on_true,F && on_false)
```

AST · строки 491–496

```
492 Инициализирует — : on_true_(static_cast<T&&>(on_true)), on_false_(static_cast<F&&>(on_false)), bool_(b)
495 Пустое тело функции.
```

<a id="sym-1613082"></a>

## boost::asio::deferred_conditional::deferred_conditional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 505 · function

```
boost::asio::deferred_conditional::deferred_conditional(bool b)
```

AST · строки 505–510

```
506 Инициализирует — : on_true_(), on_false_(), bool_(b)
509 Пустое тело функции.
```

<a id="sym-1613083"></a>

## boost::asio::deferred_conditional::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 514 · function

```
auto boost::asio::deferred_conditional::operator ()(Args &&...args)
```

AST · строки 514–525

```
517 Если (bool_)
519   Возвращает static_cast<OnTrue&&>(on_true_)(static_cast<Args&&>(args)...)
521 Иначе
523   Возвращает static_cast<OnFalse&&>(on_false_)(static_cast<Args&&>(args)...)
```

<a id="sym-1613084"></a>

## boost::asio::deferred_conditional::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 528 · function

```
auto boost::asio::deferred_conditional::operator ()(Args &&...args) const
```

AST · строки 528–539

```
531 Если (bool_)
533   Возвращает on_true_(static_cast<Args&&>(args)...)
535 Иначе
537   Возвращает on_false_(static_cast<Args&&>(args)...)
```

<a id="sym-1613085"></a>

## boost::asio::deferred_conditional::then

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 543 · function

```
deferred_conditional<T,OnFalse> boost::asio::deferred_conditional::then(T on_true,constraint_t<is_deferred<T>::value> * =0,constraint_t<is_same<conditional_t<true,OnTrue,T>,deferred_noop>::value> * =0)
```

AST · строки 543–557

```
554 Возвращает deferred_conditional<T, OnFalse>( bool_, static_cast<T&&>(on_true), static_cast<OnFalse&&>(on_false_))
```

<a id="sym-1613086"></a>

## boost::asio::deferred_conditional::otherwise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 561 · function

```
deferred_conditional<OnTrue,T> boost::asio::deferred_conditional::otherwise(T on_false,constraint_t<is_deferred<T>::value> * =0,constraint_t<!is_same<conditional_t<true,OnTrue,T>,deferred_noop>::value> * =0,constraint_t<is_same<conditional_t<true,OnFalse,T>,deferred_noop>::value> * =0)
```

AST · строки 561–581

```
578 Возвращает deferred_conditional<OnTrue, T>( bool_, static_cast<OnTrue&&>(on_true_), static_cast<T&&>(on_false))
```

<a id="sym-1613087"></a>

## boost::asio::deferred_t::deferred_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 614 · function

```
boost::asio::deferred_t::deferred_t()
```

AST · строки 614–616

```
615 Пустое тело функции.
```

<a id="sym-1613088"></a>

## boost::asio::deferred_t::executor_with_default::executor_with_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 628 · function

```
boost::asio::deferred_t::executor_with_default::executor_with_default(const InnerExecutor1 & ex,constraint_t<conditional_t<!is_same<InnerExecutor1,executor_with_default>::value,is_convertible<InnerExecutor1,InnerExecutor>,false_type>::value>=0)
```

AST · строки 628–638

```
636 Инициализирует — : InnerExecutor(ex)
637 Пустое тело функции.
```

<a id="sym-1613089"></a>

## boost::asio::deferred_t::as_default_on

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 653 · function

```
decay_t<T>::rebind_executor::other boost::asio::deferred_t::as_default_on(T && object)
```

AST с фрагментами · строки 653–658

```
655 Возвращает typename decay_t<T>::template rebind_executor< executor_with_default<typename decay_t<T>::executor_type> >::other(static_cast<T&&>(object))
```

<a id="sym-1613090"></a>

## boost::asio::deferred_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 665 · function

```
constraint_t<!is_deferred<decay_t<Function>>::value,deferred_function<decay_t<Function>>> boost::asio::deferred_t::operator ()(Function && function) const
```

AST · строки 665–669

```
667 Возвращает deferred_function<decay_t<Function>>( deferred_init_tag{}, static_cast<Function&&>(function))
```

<a id="sym-1613091"></a>

## boost::asio::deferred_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 676 · function

```
constraint_t<is_deferred<decay_t<T>>::value,decay_t<T>> boost::asio::deferred_t::operator ()(T && t) const
```

AST · строки 676–679

```
678 Возвращает static_cast<T&&>(t)
```

<a id="sym-1613092"></a>

## boost::asio::deferred_t::values

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 683 · function

```
deferred_values<decay_t<Args>...> boost::asio::deferred_t::values(Args &&...args)
```

AST · строки 683–687

```
685 Возвращает deferred_values<decay_t<Args>...>( deferred_init_tag{}, static_cast<Args&&>(args)...)
```

<a id="sym-1613093"></a>

## boost::asio::deferred_t::when

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 690 · function

```
deferred_conditional<> boost::asio::deferred_t::when(bool b)
```

AST · строки 690–693

```
692 Возвращает deferred_conditional<>(b)
```

<a id="sym-1613094"></a>

## boost::asio::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/deferred.hpp, строка 698 · function

```
constraint_t<is_deferred<Head>::value,decltype(static_cast<Head &&> (head)(static_cast<Tail &&> (tail))) > boost::asio::operator |(Head head,Tail && tail)
```

AST · строки 698–705

```
704 Возвращает static_cast<Head&&>(head)(static_cast<Tail&&>(tail))
```

<a id="sym-1613095"></a>

## boost::asio::detached_t::detached_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detached.hpp, строка 43 · function

```
boost::asio::detached_t::detached_t()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1613096"></a>

## boost::asio::detached_t::executor_with_default::executor_with_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detached.hpp, строка 56 · function

```
boost::asio::detached_t::executor_with_default::executor_with_default(const InnerExecutor & ex)
```

AST · строки 56–59

```
57 Инициализирует — : InnerExecutor(ex)
58 Пустое тело функции.
```

<a id="sym-1613097"></a>

## boost::asio::detached_t::executor_with_default::executor_with_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detached.hpp, строка 64 · function

```
boost::asio::detached_t::executor_with_default::executor_with_default(const OtherExecutor & ex,constraint_t<is_convertible<OtherExecutor,InnerExecutor>::value>=0)
```

AST · строки 64–70

```
68 Инициализирует — : InnerExecutor(ex)
69 Пустое тело функции.
```

<a id="sym-1613098"></a>

## boost::asio::detached_t::as_default_on

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detached.hpp, строка 85 · function

```
decay_t<T>::rebind_executor::other boost::asio::detached_t::as_default_on(T && object)
```

AST с фрагментами · строки 85–90

```
87 Возвращает typename decay_t<T>::template rebind_executor< executor_with_default<typename decay_t<T>::executor_type> >::other(static_cast<T&&>(object))
```

<a id="sym-1613099"></a>

## boost::asio::detail::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/atomic_count.hpp, строка 32 · function

```
void boost::asio::detail::increment(atomic_count & a,long b)
```

AST · строки 32–32

```
32 Обновляет a операцией += с b
```

<a id="sym-1613100"></a>

## boost::asio::detail::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/atomic_count.hpp, строка 33 · function

```
void boost::asio::detail::decrement(atomic_count & a,long b)
```

AST · строки 33–33

```
33 Обновляет a операцией -= с b
```

<a id="sym-1613101"></a>

## boost::asio::detail::ref_count_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/atomic_count.hpp, строка 34 · function

```
void boost::asio::detail::ref_count_up(atomic_count & a)
```

AST · строки 34–34

```
34 Операция — ++a
```

<a id="sym-1613102"></a>

## boost::asio::detail::ref_count_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/atomic_count.hpp, строка 35 · function

```
bool boost::asio::detail::ref_count_down(atomic_count & a)
```

AST · строки 35–35

```
35 Возвращает --a == 0
```

<a id="sym-1613103"></a>

## boost::asio::detail::base_from_cancellation_state::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 35 · function

```
cancellation_slot_type boost::asio::detail::base_from_cancellation_state::get_cancellation_slot() const
```

Возвращает результат cancellation_state_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает cancellation_state_.slot()
```

<a id="sym-1613104"></a>

## boost::asio::detail::base_from_cancellation_state::get_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 40 · function

```
cancellation_state boost::asio::detail::base_from_cancellation_state::get_cancellation_state() const
```

AST · строки 40–43

```
42 Возвращает cancellation_state_
```

<a id="sym-1613105"></a>

## boost::asio::detail::base_from_cancellation_state::base_from_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 46 · function

```
boost::asio::detail::base_from_cancellation_state::base_from_cancellation_state(const Handler & handler)
```

AST · строки 46–50

```
47 Инициализирует — : cancellation_state_( boost::asio::get_associated_cancellation_slot(handler))
49 Пустое тело функции.
```

<a id="sym-1613106"></a>

## boost::asio::detail::base_from_cancellation_state::base_from_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 53 · function

```
boost::asio::detail::base_from_cancellation_state::base_from_cancellation_state(const Handler & handler,Filter filter)
```

AST · строки 53–57

```
54 Инициализирует — : cancellation_state_( boost::asio::get_associated_cancellation_slot(handler), filter, filter)
56 Пустое тело функции.
```

<a id="sym-1613107"></a>

## boost::asio::detail::base_from_cancellation_state::base_from_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 60 · function

```
boost::asio::detail::base_from_cancellation_state::base_from_cancellation_state(const Handler & handler,InFilter && in_filter,OutFilter && out_filter)
```

AST · строки 60–68

```
63 Инициализирует — : cancellation_state_( boost::asio::get_associated_cancellation_slot(handler), static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter))
67 Пустое тело функции.
```

<a id="sym-1613108"></a>

## boost::asio::detail::base_from_cancellation_state::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 70 · function

```
void boost::asio::detail::base_from_cancellation_state::reset_cancellation_state(const Handler & handler)
```

AST · строки 70–74

```
72 Записывает в cancellation_state_ значение cancellation_state( boost::asio::get_associated_cancellation_slot(handler))
```

<a id="sym-1613109"></a>

## boost::asio::detail::base_from_cancellation_state::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 77 · function

```
void boost::asio::detail::base_from_cancellation_state::reset_cancellation_state(const Handler & handler,Filter filter)
```

AST · строки 77–81

```
79 Записывает в cancellation_state_ значение cancellation_state( boost::asio::get_associated_cancellation_slot(handler), filter, filter)
```

<a id="sym-1613110"></a>

## boost::asio::detail::base_from_cancellation_state::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 84 · function

```
void boost::asio::detail::base_from_cancellation_state::reset_cancellation_state(const Handler & handler,InFilter && in_filter,OutFilter && out_filter)
```

AST · строки 84–92

```
88 Записывает в cancellation_state_ значение cancellation_state( boost::asio::get_associated_cancellation_slot(handler), static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter))
```

<a id="sym-1613111"></a>

## boost::asio::detail::base_from_cancellation_state::cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 94 · function

```
cancellation_type_t boost::asio::detail::base_from_cancellation_state::cancelled() const
```

Возвращает результат cancellation_state_.cancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает cancellation_state_.cancelled()
```

<a id="sym-1613112"></a>

## boost::asio::detail::base_from_cancellation_state::get_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 116 · function

```
cancellation_state boost::asio::detail::base_from_cancellation_state::get_cancellation_state() const
```

Возвращает результат cancellation_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает cancellation_state()
```

<a id="sym-1613113"></a>

## boost::asio::detail::base_from_cancellation_state::base_from_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 122 · function

```
boost::asio::detail::base_from_cancellation_state::base_from_cancellation_state(const Handler &)
```

AST · строки 122–124

```
123 Пустое тело функции.
```

<a id="sym-1613114"></a>

## boost::asio::detail::base_from_cancellation_state::base_from_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 127 · function

```
boost::asio::detail::base_from_cancellation_state::base_from_cancellation_state(const Handler &,Filter)
```

AST · строки 127–129

```
128 Пустое тело функции.
```

<a id="sym-1613115"></a>

## boost::asio::detail::base_from_cancellation_state::base_from_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 132 · function

```
boost::asio::detail::base_from_cancellation_state::base_from_cancellation_state(const Handler &,InFilter &&,OutFilter &&)
```

AST · строки 132–136

```
135 Пустое тело функции.
```

<a id="sym-1613116"></a>

## boost::asio::detail::base_from_cancellation_state::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 138 · function

```
void boost::asio::detail::base_from_cancellation_state::reset_cancellation_state(const Handler &)
```

AST · строки 138–140

```
139 Пустое тело функции.
```

<a id="sym-1613117"></a>

## boost::asio::detail::base_from_cancellation_state::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 143 · function

```
void boost::asio::detail::base_from_cancellation_state::reset_cancellation_state(const Handler &,Filter)
```

AST · строки 143–145

```
144 Пустое тело функции.
```

<a id="sym-1613118"></a>

## boost::asio::detail::base_from_cancellation_state::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 148 · function

```
void boost::asio::detail::base_from_cancellation_state::reset_cancellation_state(const Handler &,InFilter &&,OutFilter &&)
```

AST · строки 148–152

```
151 Пустое тело функции.
```

<a id="sym-1613119"></a>

## boost::asio::detail::base_from_cancellation_state::cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_cancellation_state.hpp, строка 154 · function

```
cancellation_type_t boost::asio::detail::base_from_cancellation_state::cancelled() const
```

AST · строки 154–157

```
156 Возвращает cancellation_type::none
```

<a id="sym-1613120"></a>

## boost::asio::detail::base_from_completion_cond::base_from_completion_cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_completion_cond.hpp, строка 31 · function

```
boost::asio::detail::base_from_completion_cond::base_from_completion_cond(CompletionCondition & completion_condition)
```

AST · строки 31–35

```
32 Инициализирует — : completion_condition_( static_cast<CompletionCondition&&>(completion_condition))
34 Пустое тело функции.
```

<a id="sym-1613121"></a>

## boost::asio::detail::base_from_completion_cond::check_for_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_completion_cond.hpp, строка 37 · function

```
std::size_t boost::asio::detail::base_from_completion_cond::check_for_completion(const boost::system::error_code & ec,std::size_t total_transferred)
```

AST · строки 37–43

```
41 Возвращает detail::adapt_completion_condition_result( completion_condition_(ec, total_transferred))
```

<a id="sym-1613122"></a>

## boost::asio::detail::base_from_completion_cond::base_from_completion_cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_completion_cond.hpp, строка 53 · function

```
boost::asio::detail::base_from_completion_cond::base_from_completion_cond(transfer_all_t)
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1613123"></a>

## boost::asio::detail::base_from_completion_cond::check_for_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/base_from_completion_cond.hpp, строка 57 · function

```
std::size_t boost::asio::detail::base_from_completion_cond::check_for_completion(const boost::system::error_code & ec,std::size_t total_transferred)
```

AST · строки 57–62

```
61 Возвращает transfer_all_t()(ec, total_transferred)
```

<a id="sym-1613124"></a>

## boost::asio::detail::binder0::binder0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 34 · function

```
boost::asio::detail::binder0::binder0(int,T && handler)
```

AST · строки 34–37

```
35 Инициализирует — : handler_(static_cast<T&&>(handler))
36 Пустое тело функции.
```

<a id="sym-1613125"></a>

## boost::asio::detail::binder0::binder0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 39 · function

```
boost::asio::detail::binder0::binder0(Handler & handler)
```

AST · строки 39–42

```
40 Инициализирует — : handler_(static_cast<Handler&&>(handler))
41 Пустое тело функции.
```

<a id="sym-1613126"></a>

## boost::asio::detail::binder0::binder0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 44 · function

```
boost::asio::detail::binder0::binder0(const binder0 & other)
```

AST · строки 44–47

```
45 Инициализирует — : handler_(other.handler_)
46 Пустое тело функции.
```

<a id="sym-1613127"></a>

## boost::asio::detail::binder0::binder0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 49 · function

```
boost::asio::detail::binder0::binder0(binder0 && other)
```

AST · строки 49–52

```
50 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_))
51 Пустое тело функции.
```

<a id="sym-1613128"></a>

## boost::asio::detail::binder0::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 54 · function

```
void boost::asio::detail::binder0::operator ()()
```

AST · строки 54–57

```
56 Вызывает static_cast<Handler&&>(handler_)()
```

<a id="sym-1613129"></a>

## boost::asio::detail::binder0::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 59 · function

```
void boost::asio::detail::binder0::operator ()() const
```

Передаёт управление handler_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает handler_()
```

<a id="sym-1613130"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 69 · function

```
bool boost::asio::detail::asio_handler_is_continuation(binder0<Handler> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–74

```
72 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1613131"></a>

## boost::asio::detail::bind_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 77 · function

```
binder0<decay_t<Handler>> boost::asio::detail::bind_handler(Handler && handler)
```

AST · строки 77–82

```
80 Возвращает binder0<decay_t<Handler>>( 0, static_cast<Handler&&>(handler))
```

<a id="sym-1613132"></a>

## boost::asio::detail::binder1::binder1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 89 · function

```
boost::asio::detail::binder1::binder1(int,T && handler,const Arg1 & arg1)
```

AST · строки 89–93

```
90 Инициализирует — : handler_(static_cast<T&&>(handler)), arg1_(arg1)
92 Пустое тело функции.
```

<a id="sym-1613133"></a>

## boost::asio::detail::binder1::binder1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 95 · function

```
boost::asio::detail::binder1::binder1(Handler & handler,const Arg1 & arg1)
```

AST · строки 95–99

```
96 Инициализирует — : handler_(static_cast<Handler&&>(handler)), arg1_(arg1)
98 Пустое тело функции.
```

<a id="sym-1613134"></a>

## boost::asio::detail::binder1::binder1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 101 · function

```
boost::asio::detail::binder1::binder1(const binder1 & other)
```

AST · строки 101–105

```
102 Инициализирует — : handler_(other.handler_), arg1_(other.arg1_)
104 Пустое тело функции.
```

<a id="sym-1613135"></a>

## boost::asio::detail::binder1::binder1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 107 · function

```
boost::asio::detail::binder1::binder1(binder1 && other)
```

AST · строки 107–111

```
108 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_)), arg1_(static_cast<Arg1&&>(other.arg1_))
110 Пустое тело функции.
```

<a id="sym-1613136"></a>

## boost::asio::detail::binder1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 113 · function

```
void boost::asio::detail::binder1::operator ()()
```

AST · строки 113–117

```
115 Вызывает static_cast<Handler&&>(handler_)( static_cast<const Arg1&>(arg1_))
```

<a id="sym-1613137"></a>

## boost::asio::detail::binder1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 119 · function

```
void boost::asio::detail::binder1::operator ()() const
```

Передаёт управление handler_ с аргументами arg1_. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает handler_(arg1_)
```

<a id="sym-1613138"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 130 · function

```
bool boost::asio::detail::asio_handler_is_continuation(binder1<Handler,Arg1> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–135

```
133 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1613139"></a>

## boost::asio::detail::bind_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 138 · function

```
binder1<decay_t<Handler>,Arg1> boost::asio::detail::bind_handler(Handler && handler,const Arg1 & arg1)
```

AST · строки 138–143

```
141 Возвращает binder1<decay_t<Handler>, Arg1>(0, static_cast<Handler&&>(handler), arg1)
```

<a id="sym-1613140"></a>

## boost::asio::detail::binder2::binder2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 150 · function

```
boost::asio::detail::binder2::binder2(int,T && handler,const Arg1 & arg1,const Arg2 & arg2)
```

AST · строки 150–156

```
152 Инициализирует — : handler_(static_cast<T&&>(handler)), arg1_(arg1), arg2_(arg2)
155 Пустое тело функции.
```

<a id="sym-1613141"></a>

## boost::asio::detail::binder2::binder2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 158 · function

```
boost::asio::detail::binder2::binder2(Handler & handler,const Arg1 & arg1,const Arg2 & arg2)
```

AST · строки 158–163

```
159 Инициализирует — : handler_(static_cast<Handler&&>(handler)), arg1_(arg1), arg2_(arg2)
162 Пустое тело функции.
```

<a id="sym-1613142"></a>

## boost::asio::detail::binder2::binder2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 165 · function

```
boost::asio::detail::binder2::binder2(const binder2 & other)
```

AST · строки 165–170

```
166 Инициализирует — : handler_(other.handler_), arg1_(other.arg1_), arg2_(other.arg2_)
169 Пустое тело функции.
```

<a id="sym-1613143"></a>

## boost::asio::detail::binder2::binder2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 172 · function

```
boost::asio::detail::binder2::binder2(binder2 && other)
```

AST · строки 172–177

```
173 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_)), arg1_(static_cast<Arg1&&>(other.arg1_)), arg2_(static_cast<Arg2&&>(other.arg2_))
176 Пустое тело функции.
```

<a id="sym-1613144"></a>

## boost::asio::detail::binder2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 179 · function

```
void boost::asio::detail::binder2::operator ()()
```

AST · строки 179–184

```
181 Вызывает static_cast<Handler&&>(handler_)( static_cast<const Arg1&>(arg1_), static_cast<const Arg2&>(arg2_))
```

<a id="sym-1613145"></a>

## boost::asio::detail::binder2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 186 · function

```
void boost::asio::detail::binder2::operator ()() const
```

Передаёт управление handler_ с аргументами arg1_, arg2_. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает handler_(arg1_, arg2_)
```

<a id="sym-1613146"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 198 · function

```
bool boost::asio::detail::asio_handler_is_continuation(binder2<Handler,Arg1,Arg2> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–203

```
201 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1613147"></a>

## boost::asio::detail::bind_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 206 · function

```
binder2<decay_t<Handler>,Arg1,Arg2> boost::asio::detail::bind_handler(Handler && handler,const Arg1 & arg1,const Arg2 & arg2)
```

AST · строки 206–211

```
209 Возвращает binder2<decay_t<Handler>, Arg1, Arg2>(0, static_cast<Handler&&>(handler), arg1, arg2)
```

<a id="sym-1613148"></a>

## boost::asio::detail::binder3::binder3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 218 · function

```
boost::asio::detail::binder3::binder3(int,T && handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3)
```

AST · строки 218–225

```
220 Инициализирует — : handler_(static_cast<T&&>(handler)), arg1_(arg1), arg2_(arg2), arg3_(arg3)
224 Пустое тело функции.
```

<a id="sym-1613149"></a>

## boost::asio::detail::binder3::binder3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 227 · function

```
boost::asio::detail::binder3::binder3(Handler & handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3)
```

AST · строки 227–234

```
229 Инициализирует — : handler_(static_cast<Handler&&>(handler)), arg1_(arg1), arg2_(arg2), arg3_(arg3)
233 Пустое тело функции.
```

<a id="sym-1613150"></a>

## boost::asio::detail::binder3::binder3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 236 · function

```
boost::asio::detail::binder3::binder3(const binder3 & other)
```

AST · строки 236–242

```
237 Инициализирует — : handler_(other.handler_), arg1_(other.arg1_), arg2_(other.arg2_), arg3_(other.arg3_)
241 Пустое тело функции.
```

<a id="sym-1613151"></a>

## boost::asio::detail::binder3::binder3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 244 · function

```
boost::asio::detail::binder3::binder3(binder3 && other)
```

AST · строки 244–250

```
245 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_)), arg1_(static_cast<Arg1&&>(other.arg1_)), arg2_(static_cast<Arg2&&>(other.arg2_)), arg3_(static_cast<Arg3&&>(other.arg3_))
249 Пустое тело функции.
```

<a id="sym-1613152"></a>

## boost::asio::detail::binder3::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 252 · function

```
void boost::asio::detail::binder3::operator ()()
```

AST · строки 252–258

```
254 Вызывает static_cast<Handler&&>(handler_)( static_cast<const Arg1&>(arg1_), static_cast<const Arg2&>(arg2_), static_cast<const Arg3&>(arg3_))
```

<a id="sym-1613153"></a>

## boost::asio::detail::binder3::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 260 · function

```
void boost::asio::detail::binder3::operator ()() const
```

Передаёт управление handler_ с аргументами arg1_, arg2_, arg3_. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает handler_(arg1_, arg2_, arg3_)
```

<a id="sym-1613154"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 273 · function

```
bool boost::asio::detail::asio_handler_is_continuation(binder3<Handler,Arg1,Arg2,Arg3> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–278

```
276 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1613155"></a>

## boost::asio::detail::bind_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 281 · function

```
binder3<decay_t<Handler>,Arg1,Arg2,Arg3> boost::asio::detail::bind_handler(Handler && handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3)
```

AST · строки 281–287

```
285 Возвращает binder3<decay_t<Handler>, Arg1, Arg2, Arg3>(0, static_cast<Handler&&>(handler), arg1, arg2, arg3)
```

<a id="sym-1613156"></a>

## boost::asio::detail::binder4::binder4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 295 · function

```
boost::asio::detail::binder4::binder4(int,T && handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4)
```

AST · строки 295–303

```
297 Инициализирует — : handler_(static_cast<T&&>(handler)), arg1_(arg1), arg2_(arg2), arg3_(arg3), arg4_(arg4)
302 Пустое тело функции.
```

<a id="sym-1613157"></a>

## boost::asio::detail::binder4::binder4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 305 · function

```
boost::asio::detail::binder4::binder4(Handler & handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4)
```

AST · строки 305–313

```
307 Инициализирует — : handler_(static_cast<Handler&&>(handler)), arg1_(arg1), arg2_(arg2), arg3_(arg3), arg4_(arg4)
312 Пустое тело функции.
```

<a id="sym-1613158"></a>

## boost::asio::detail::binder4::binder4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 315 · function

```
boost::asio::detail::binder4::binder4(const binder4 & other)
```

AST · строки 315–322

```
316 Инициализирует — : handler_(other.handler_), arg1_(other.arg1_), arg2_(other.arg2_), arg3_(other.arg3_), arg4_(other.arg4_)
321 Пустое тело функции.
```

<a id="sym-1613159"></a>

## boost::asio::detail::binder4::binder4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 324 · function

```
boost::asio::detail::binder4::binder4(binder4 && other)
```

AST · строки 324–331

```
325 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_)), arg1_(static_cast<Arg1&&>(other.arg1_)), arg2_(static_cast<Arg2&&>(other.arg2_)), arg3_(static_cast<Arg3&&>(other.arg3_)), arg4_(static_cast<Arg4&&>(other.arg4_))
330 Пустое тело функции.
```

<a id="sym-1613160"></a>

## boost::asio::detail::binder4::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 333 · function

```
void boost::asio::detail::binder4::operator ()()
```

AST · строки 333–340

```
335 Вызывает static_cast<Handler&&>(handler_)( static_cast<const Arg1&>(arg1_), static_cast<const Arg2&>(arg2_), static_cast<const Arg3&>(arg3_), static_cast<const Arg4&>(arg4_))
```

<a id="sym-1613161"></a>

## boost::asio::detail::binder4::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 342 · function

```
void boost::asio::detail::binder4::operator ()() const
```

Передаёт управление handler_ с аргументами arg1_, arg2_, arg3_, arg4_. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает handler_(arg1_, arg2_, arg3_, arg4_)
```

<a id="sym-1613162"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 357 · function

```
bool boost::asio::detail::asio_handler_is_continuation(binder4<Handler,Arg1,Arg2,Arg3,Arg4> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–362

```
360 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1613163"></a>

## boost::asio::detail::bind_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 367 · function

```
binder4<decay_t<Handler>,Arg1,Arg2,Arg3,Arg4> boost::asio::detail::bind_handler(Handler && handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4)
```

AST · строки 367–372

```
370 Возвращает binder4<decay_t<Handler>, Arg1, Arg2, Arg3, Arg4>(0, static_cast<Handler&&>(handler), arg1, arg2, arg3, arg4)
```

<a id="sym-1613164"></a>

## boost::asio::detail::binder5::binder5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 380 · function

```
boost::asio::detail::binder5::binder5(int,T && handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4,const Arg5 & arg5)
```

AST · строки 380–389

```
382 Инициализирует — : handler_(static_cast<T&&>(handler)), arg1_(arg1), arg2_(arg2), arg3_(arg3), arg4_(arg4), arg5_(arg5)
388 Пустое тело функции.
```

<a id="sym-1613165"></a>

## boost::asio::detail::binder5::binder5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 391 · function

```
boost::asio::detail::binder5::binder5(Handler & handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4,const Arg5 & arg5)
```

AST · строки 391–400

```
393 Инициализирует — : handler_(static_cast<Handler&&>(handler)), arg1_(arg1), arg2_(arg2), arg3_(arg3), arg4_(arg4), arg5_(arg5)
399 Пустое тело функции.
```

<a id="sym-1613166"></a>

## boost::asio::detail::binder5::binder5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 402 · function

```
boost::asio::detail::binder5::binder5(const binder5 & other)
```

AST · строки 402–410

```
403 Инициализирует — : handler_(other.handler_), arg1_(other.arg1_), arg2_(other.arg2_), arg3_(other.arg3_), arg4_(other.arg4_), arg5_(other.arg5_)
409 Пустое тело функции.
```

<a id="sym-1613167"></a>

## boost::asio::detail::binder5::binder5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 412 · function

```
boost::asio::detail::binder5::binder5(binder5 && other)
```

AST · строки 412–420

```
413 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_)), arg1_(static_cast<Arg1&&>(other.arg1_)), arg2_(static_cast<Arg2&&>(other.arg2_)), arg3_(static_cast<Arg3&&>(other.arg3_)), arg4_(static_cast<Arg4&&>(other.arg4_)), arg5_(static_cast<Arg5&&>(other.arg5_))
419 Пустое тело функции.
```

<a id="sym-1613168"></a>

## boost::asio::detail::binder5::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 422 · function

```
void boost::asio::detail::binder5::operator ()()
```

AST · строки 422–430

```
424 Вызывает static_cast<Handler&&>(handler_)( static_cast<const Arg1&>(arg1_), static_cast<const Arg2&>(arg2_), static_cast<const Arg3&>(arg3_), static_cast<const Arg4&>(arg4_), static_cast<const Arg5&>(arg5_))
```

<a id="sym-1613169"></a>

## boost::asio::detail::binder5::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 432 · function

```
void boost::asio::detail::binder5::operator ()() const
```

Передаёт управление handler_ с аргументами arg1_, arg2_, arg3_, arg4_, arg5_. Сам вызов записан как отдельная инструкция.

AST · строки 432–435

```
434 Вызывает handler_(arg1_, arg2_, arg3_, arg4_, arg5_)
```

<a id="sym-1613170"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 448 · function

```
bool boost::asio::detail::asio_handler_is_continuation(binder5<Handler,Arg1,Arg2,Arg3,Arg4,Arg5> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–453

```
451 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1613171"></a>

## boost::asio::detail::bind_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 458 · function

```
binder5<decay_t<Handler>,Arg1,Arg2,Arg3,Arg4,Arg5> boost::asio::detail::bind_handler(Handler && handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4,const Arg5 & arg5)
```

AST · строки 458–463

```
461 Возвращает binder5<decay_t<Handler>, Arg1, Arg2, Arg3, Arg4, Arg5>(0, static_cast<Handler&&>(handler), arg1, arg2, arg3, arg4, arg5)
```

<a id="sym-1613172"></a>

## boost::asio::detail::move_binder1::move_binder1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 469 · function

```
boost::asio::detail::move_binder1::move_binder1(int,Handler && handler,Arg1 && arg1)
```

AST · строки 469–474

```
471 Инициализирует — : handler_(static_cast<Handler&&>(handler)), arg1_(static_cast<Arg1&&>(arg1))
473 Пустое тело функции.
```

<a id="sym-1613173"></a>

## boost::asio::detail::move_binder1::move_binder1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 476 · function

```
boost::asio::detail::move_binder1::move_binder1(move_binder1 && other)
```

AST · строки 476–480

```
477 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_)), arg1_(static_cast<Arg1&&>(other.arg1_))
479 Пустое тело функции.
```

<a id="sym-1613174"></a>

## boost::asio::detail::move_binder1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 482 · function

```
void boost::asio::detail::move_binder1::operator ()()
```

AST · строки 482–486

```
484 Вызывает static_cast<Handler&&>(handler_)( static_cast<Arg1&&>(arg1_))
```

<a id="sym-1613175"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 494 · function

```
bool boost::asio::detail::asio_handler_is_continuation(move_binder1<Handler,Arg1> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 494–499

```
497 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1613176"></a>

## boost::asio::detail::move_binder2::move_binder2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 505 · function

```
boost::asio::detail::move_binder2::move_binder2(int,Handler && handler,const Arg1 & arg1,Arg2 && arg2)
```

AST · строки 505–511

```
507 Инициализирует — : handler_(static_cast<Handler&&>(handler)), arg1_(arg1), arg2_(static_cast<Arg2&&>(arg2))
510 Пустое тело функции.
```

<a id="sym-1613177"></a>

## boost::asio::detail::move_binder2::move_binder2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 513 · function

```
boost::asio::detail::move_binder2::move_binder2(move_binder2 && other)
```

AST · строки 513–518

```
514 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_)), arg1_(static_cast<Arg1&&>(other.arg1_)), arg2_(static_cast<Arg2&&>(other.arg2_))
517 Пустое тело функции.
```

<a id="sym-1613178"></a>

## boost::asio::detail::move_binder2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 520 · function

```
void boost::asio::detail::move_binder2::operator ()()
```

AST · строки 520–525

```
522 Вызывает static_cast<Handler&&>(handler_)( static_cast<const Arg1&>(arg1_), static_cast<Arg2&&>(arg2_))
```

<a id="sym-1613179"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 534 · function

```
bool boost::asio::detail::asio_handler_is_continuation(move_binder2<Handler,Arg1,Arg2> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–539

```
537 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1613180"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 549 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::binder0<Handler> & h)
```

AST · строки 549–553

```
552 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1613181"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 555 · function

```
auto boost::asio::associator::get(const detail::binder0<Handler> & h,const DefaultCandidate & c)
```

AST · строки 555–560

```
559 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1613182"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 569 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::binder1<Handler,Arg1> & h)
```

AST · строки 569–573

```
572 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1613183"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 575 · function

```
auto boost::asio::associator::get(const detail::binder1<Handler,Arg1> & h,const DefaultCandidate & c)
```

AST · строки 575–580

```
579 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1613184"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 590 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::binder2<Handler,Arg1,Arg2> & h)
```

AST · строки 590–594

```
593 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1613185"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 596 · function

```
auto boost::asio::associator::get(const detail::binder2<Handler,Arg1,Arg2> & h,const DefaultCandidate & c)
```

AST · строки 596–601

```
600 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1613186"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 611 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::binder3<Handler,Arg1,Arg2,Arg3> & h)
```

AST · строки 611–615

```
614 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1613187"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 617 · function

```
auto boost::asio::associator::get(const detail::binder3<Handler,Arg1,Arg2,Arg3> & h,const DefaultCandidate & c)
```

AST · строки 617–622

```
621 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1613188"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 632 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::binder4<Handler,Arg1,Arg2,Arg3,Arg4> & h)
```

AST · строки 632–636

```
635 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1613189"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 638 · function

```
auto boost::asio::associator::get(const detail::binder4<Handler,Arg1,Arg2,Arg3,Arg4> & h,const DefaultCandidate & c)
```

AST · строки 638–643

```
642 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1613190"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 653 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::binder5<Handler,Arg1,Arg2,Arg3,Arg4,Arg5> & h)
```

AST · строки 653–657

```
656 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1613191"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 659 · function

```
auto boost::asio::associator::get(const detail::binder5<Handler,Arg1,Arg2,Arg3,Arg4,Arg5> & h,const DefaultCandidate & c)
```

AST · строки 659–665

```
664 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1613192"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 674 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::move_binder1<Handler,Arg1> & h)
```

AST · строки 674–678

```
677 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1613193"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 680 · function

```
auto boost::asio::associator::get(const detail::move_binder1<Handler,Arg1> & h,const DefaultCandidate & c)
```

AST · строки 680–685

```
684 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1613194"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 694 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::move_binder2<Handler,Arg1,Arg2> & h)
```

AST · строки 694–698

```
697 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1613195"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/bind_handler.hpp, строка 700 · function

```
auto boost::asio::associator::get(const detail::move_binder2<Handler,Arg1,Arg2> & h,const DefaultCandidate & c)
```

AST · строки 700–705

```
704 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1613196"></a>

## boost::asio::detail::blocking_executor_op_base::blocking_executor_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/blocking_executor_op.hpp, строка 34 · function

```
boost::asio::detail::blocking_executor_op_base::blocking_executor_op_base(typename Operation::func_type complete_func)
```

AST · строки 34–38

```
35 Инициализирует — : Operation(complete_func), is_complete_(false)
37 Пустое тело функции.
```

<a id="sym-1613197"></a>

## boost::asio::detail::blocking_executor_op_base::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/blocking_executor_op.hpp, строка 40 · function

```
void boost::asio::detail::blocking_executor_op_base::wait()
```

AST · строки 40–45

```
42 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
43 Цикл с условием — while (!is_complete_)
44   Вызывает event_.wait(lock)
```

<a id="sym-1613198"></a>

## boost::asio::detail::blocking_executor_op_base::do_complete_cleanup::~do_complete_cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/blocking_executor_op.hpp, строка 50 · function

```
boost::asio::detail::blocking_executor_op_base::do_complete_cleanup::~do_complete_cleanup()
```

AST · строки 50–55

```
52 Объявляет — boost::asio::detail::mutex::scoped_lock lock(op_->mutex_);
53 Записывает в op_->is_complete_ значение true
54 Вызывает op_->event_.unlock_and_signal_one_for_destruction(lock)
```

<a id="sym-1613199"></a>

## boost::asio::detail::blocking_executor_op::blocking_executor_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/blocking_executor_op.hpp, строка 70 · function

```
boost::asio::detail::blocking_executor_op::blocking_executor_op(Handler & h)
```

AST · строки 70–74

```
71 Инициализирует — : blocking_executor_op_base<Operation>(&blocking_executor_op::do_complete), handler_(h)
73 Пустое тело функции.
```

<a id="sym-1613200"></a>

## boost::asio::detail::blocking_executor_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/blocking_executor_op.hpp, строка 76 · function

```
void boost::asio::detail::blocking_executor_op::do_complete(void * owner,Operation * base,const boost::system::error_code &,std::size_t)
```

AST с фрагментами · строки 76–97

```
80 Вызывает BOOST_ASIO_ASSUME(base != 0)
81 Объявляет — blocking_executor_op* o(static_cast<blocking_executor_op*>(base));
83 Объявляет — typename blocking_executor_op_base<Operation>::do_complete_cleanup on_exit = { o };
85 Операция — (void)on_exit
87 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
90 Если (owner)
92   Объявляет — fenced_block b(fenced_block::half);
93   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN(())
94   Вызывает static_cast<Handler&&>(o->handler_)()
95   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1613201"></a>

## boost::asio::detail::buffer_resize_guard::buffer_resize_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_resize_guard.hpp, строка 33 · function

```
boost::asio::detail::buffer_resize_guard::buffer_resize_guard(Buffer & buffer)
```

AST · строки 33–37

```
34 Инициализирует — : buffer_(buffer), old_size_(buffer.size())
36 Пустое тело функции.
```

<a id="sym-1613202"></a>

## boost::asio::detail::buffer_resize_guard::~buffer_resize_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_resize_guard.hpp, строка 40 · function

```
boost::asio::detail::buffer_resize_guard::~buffer_resize_guard()
```

AST · строки 40–46

```
42 Если (old_size_ != (std::numeric_limits<size_t>::max)())
44   Вызывает buffer_.resize(old_size_)
```

<a id="sym-1613203"></a>

## boost::asio::detail::buffer_resize_guard::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_resize_guard.hpp, строка 49 · function

```
void boost::asio::detail::buffer_resize_guard::commit()
```

AST · строки 49–52

```
51 Записывает в old_size_ значение (std::numeric_limits<size_t>::max)()
```

<a id="sym-1613204"></a>

## boost::asio::detail::buffer_sequence_adapter_base::init_native_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 40 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::buffer_sequence_adapter_base::init_native_buffer(native_buffer_type & buf,const boost::asio::mutable_buffer & buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613205"></a>

## boost::asio::detail::buffer_sequence_adapter_base::init_native_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 44 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::buffer_sequence_adapter_base::init_native_buffer(native_buffer_type & buf,const boost::asio::const_buffer & buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613206"></a>

## boost::asio::detail::buffer_sequence_adapter::buffer_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 112 · function

```
boost::asio::detail::buffer_sequence_adapter::buffer_sequence_adapter(const Buffers & buffer_sequence)
```

AST · строки 112–118

```
113 Инициализирует — : count_(0), total_buffer_size_(0)
115 Вызывает buffer_sequence_adapter::init( boost::asio::buffer_sequence_begin(buffer_sequence), boost::asio::buffer_sequence_end(buffer_sequence))
```

<a id="sym-1613207"></a>

## boost::asio::detail::buffer_sequence_adapter::buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 120 · function

```
native_buffer_type * boost::asio::detail::buffer_sequence_adapter::buffers()
```

AST · строки 120–123

```
122 Возвращает buffers_
```

<a id="sym-1613208"></a>

## boost::asio::detail::buffer_sequence_adapter::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 125 · function

```
std::size_t boost::asio::detail::buffer_sequence_adapter::count() const
```

AST · строки 125–128

```
127 Возвращает count_
```

<a id="sym-1613209"></a>

## boost::asio::detail::buffer_sequence_adapter::total_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 130 · function

```
std::size_t boost::asio::detail::buffer_sequence_adapter::total_size() const
```

AST · строки 130–133

```
132 Возвращает total_buffer_size_
```

<a id="sym-1613210"></a>

## boost::asio::detail::buffer_sequence_adapter::registered_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 135 · function

```
registered_buffer_id boost::asio::detail::buffer_sequence_adapter::registered_id() const
```

Возвращает результат registered_buffer_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает registered_buffer_id()
```

<a id="sym-1613211"></a>

## boost::asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 140 · function

```
bool boost::asio::detail::buffer_sequence_adapter::all_empty() const
```

Результат определяет оператор == для левого операнда total_buffer_size_ и правого операнда 0.

AST · строки 140–143

```
142 Возвращает total_buffer_size_ == 0
```

<a id="sym-1613212"></a>

## boost::asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 145 · function

```
bool boost::asio::detail::buffer_sequence_adapter::all_empty(const Buffers & buffer_sequence)
```

AST · строки 145–150

```
147 Возвращает buffer_sequence_adapter::all_empty( boost::asio::buffer_sequence_begin(buffer_sequence), boost::asio::buffer_sequence_end(buffer_sequence))
```

<a id="sym-1613213"></a>

## boost::asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 152 · function

```
void boost::asio::detail::buffer_sequence_adapter::validate(const Buffers & buffer_sequence)
```

AST · строки 152–157

```
154 Вызывает buffer_sequence_adapter::validate( boost::asio::buffer_sequence_begin(buffer_sequence), boost::asio::buffer_sequence_end(buffer_sequence))
```

<a id="sym-1613214"></a>

## boost::asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 159 · function

```
Buffer boost::asio::detail::buffer_sequence_adapter::first(const Buffers & buffer_sequence)
```

AST · строки 159–164

```
161 Возвращает buffer_sequence_adapter::first( boost::asio::buffer_sequence_begin(buffer_sequence), boost::asio::buffer_sequence_end(buffer_sequence))
```

<a id="sym-1613215"></a>

## boost::asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 168 · function

```
Buffer boost::asio::detail::buffer_sequence_adapter::linearise(const Buffers & buffer_sequence,const boost::asio::mutable_buffer & storage)
```

AST · строки 168–174

```
171 Возвращает buffer_sequence_adapter::linearise( boost::asio::buffer_sequence_begin(buffer_sequence), boost::asio::buffer_sequence_end(buffer_sequence), storage)
```

<a id="sym-1613216"></a>

## boost::asio::detail::buffer_sequence_adapter::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 178 · function

```
void boost::asio::detail::buffer_sequence_adapter::init(Iterator begin,Iterator end)
```

AST · строки 178–187

```
180 Объявляет — Iterator iter = begin;
181 Цикл — for (; iter != end && count_ < max_buffers; ++iter, ++count_)
183   Объявляет — Buffer buffer(*iter);
184   Вызывает init_native_buffer(buffers_[count_], buffer)
185   Обновляет total_buffer_size_ операцией += с buffer.size()
```

<a id="sym-1613217"></a>

## boost::asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 190 · function

```
bool boost::asio::detail::buffer_sequence_adapter::all_empty(Iterator begin,Iterator end)
```

AST · строки 190–198

```
192 Объявляет — Iterator iter = begin;
193 Объявляет — std::size_t i = 0;
194 Цикл — for (; iter != end && i < max_buffers; ++iter, ++i)
195   Если (Buffer(*iter).size() > 0)
196     Возвращает false
197 Возвращает true
```

<a id="sym-1613218"></a>

## boost::asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 201 · function

```
void boost::asio::detail::buffer_sequence_adapter::validate(Iterator begin,Iterator end)
```

AST · строки 201–209

```
203 Объявляет — Iterator iter = begin;
204 Цикл — for (; iter != end; ++iter)
206   Объявляет — Buffer buffer(*iter);
207   Вызывает buffer.data()
```

<a id="sym-1613219"></a>

## boost::asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 212 · function

```
Buffer boost::asio::detail::buffer_sequence_adapter::first(Iterator begin,Iterator end)
```

AST · строки 212–222

```
214 Объявляет — Iterator iter = begin;
215 Цикл — for (; iter != end; ++iter)
217   Объявляет — Buffer buffer(*iter);
218   Если (buffer.size() != 0)
219     Возвращает buffer
221 Возвращает Buffer()
```

<a id="sym-1613220"></a>

## boost::asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 225 · function

```
Buffer boost::asio::detail::buffer_sequence_adapter::linearise(Iterator begin,Iterator end,const boost::asio::mutable_buffer & storage)
```

AST · строки 225–246

```
228 Объявляет — boost::asio::mutable_buffer unused_storage = storage;
229 Объявляет — Iterator iter = begin;
230 Цикл с условием — while (iter != end && unused_storage.size() != 0)
232   Объявляет — Buffer buffer(*iter);
233   Операция — ++iter
234   Если (buffer.size() == 0)
235     Переходит к следующей итерации — continue;
236   Если (unused_storage.size() == storage.size())
238     Если (iter == end)
239       Возвращает buffer
240     Если (buffer.size() >= unused_storage.size())
241       Возвращает buffer
243   Обновляет unused_storage операцией += с boost::asio::buffer_copy(unused_storage, buffer)
245 Возвращает Buffer(storage.data(), storage.size() - unused_storage.size())
```

<a id="sym-1613221"></a>

## boost::asio::detail::buffer_sequence_adapter::buffer_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 261 · function

```
boost::asio::detail::buffer_sequence_adapter::buffer_sequence_adapter(const boost::asio::mutable_buffer & buffer_sequence)
```

AST · строки 261–266

```
264 Вызывает init_native_buffer(buffer_, Buffer(buffer_sequence))
265 Записывает в total_buffer_size_ значение buffer_sequence.size()
```

<a id="sym-1613222"></a>

## boost::asio::detail::buffer_sequence_adapter::buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 268 · function

```
native_buffer_type * boost::asio::detail::buffer_sequence_adapter::buffers()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 268–271

```
270 Возвращает &buffer_
```

<a id="sym-1613223"></a>

## boost::asio::detail::buffer_sequence_adapter::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 273 · function

```
std::size_t boost::asio::detail::buffer_sequence_adapter::count() const
```

AST · строки 273–276

```
275 Возвращает 1
```

<a id="sym-1613224"></a>

## boost::asio::detail::buffer_sequence_adapter::total_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 278 · function

```
std::size_t boost::asio::detail::buffer_sequence_adapter::total_size() const
```

AST · строки 278–281

```
280 Возвращает total_buffer_size_
```

<a id="sym-1613225"></a>

## boost::asio::detail::buffer_sequence_adapter::registered_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 283 · function

```
registered_buffer_id boost::asio::detail::buffer_sequence_adapter::registered_id() const
```

Возвращает результат registered_buffer_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает registered_buffer_id()
```

<a id="sym-1613226"></a>

## boost::asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 288 · function

```
bool boost::asio::detail::buffer_sequence_adapter::all_empty() const
```

Результат определяет оператор == для левого операнда total_buffer_size_ и правого операнда 0.

AST · строки 288–291

```
290 Возвращает total_buffer_size_ == 0
```

<a id="sym-1613227"></a>

## boost::asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 293 · function

```
bool boost::asio::detail::buffer_sequence_adapter::all_empty(const boost::asio::mutable_buffer & buffer_sequence)
```

AST · строки 293–296

```
295 Возвращает buffer_sequence.size() == 0
```

<a id="sym-1613228"></a>

## boost::asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 298 · function

```
void boost::asio::detail::buffer_sequence_adapter::validate(const boost::asio::mutable_buffer & buffer_sequence)
```

Передаёт управление buffer_sequence.data без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает buffer_sequence.data()
```

<a id="sym-1613229"></a>

## boost::asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 303 · function

```
Buffer boost::asio::detail::buffer_sequence_adapter::first(const boost::asio::mutable_buffer & buffer_sequence)
```

Возвращает результат Buffer с аргументами buffer_sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает Buffer(buffer_sequence)
```

<a id="sym-1613230"></a>

## boost::asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 310 · function

```
Buffer boost::asio::detail::buffer_sequence_adapter::linearise(const boost::asio::mutable_buffer & buffer_sequence,const Buffer &)
```

Возвращает результат Buffer с аргументами buffer_sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–314

```
313 Возвращает Buffer(buffer_sequence)
```

<a id="sym-1613231"></a>

## boost::asio::detail::buffer_sequence_adapter::buffer_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 329 · function

```
boost::asio::detail::buffer_sequence_adapter::buffer_sequence_adapter(const boost::asio::const_buffer & buffer_sequence)
```

AST · строки 329–334

```
332 Вызывает init_native_buffer(buffer_, Buffer(buffer_sequence))
333 Записывает в total_buffer_size_ значение buffer_sequence.size()
```

<a id="sym-1613232"></a>

## boost::asio::detail::buffer_sequence_adapter::buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 336 · function

```
native_buffer_type * boost::asio::detail::buffer_sequence_adapter::buffers()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 336–339

```
338 Возвращает &buffer_
```

<a id="sym-1613233"></a>

## boost::asio::detail::buffer_sequence_adapter::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 341 · function

```
std::size_t boost::asio::detail::buffer_sequence_adapter::count() const
```

AST · строки 341–344

```
343 Возвращает 1
```

<a id="sym-1613234"></a>

## boost::asio::detail::buffer_sequence_adapter::total_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 346 · function

```
std::size_t boost::asio::detail::buffer_sequence_adapter::total_size() const
```

AST · строки 346–349

```
348 Возвращает total_buffer_size_
```

<a id="sym-1613235"></a>

## boost::asio::detail::buffer_sequence_adapter::registered_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 351 · function

```
registered_buffer_id boost::asio::detail::buffer_sequence_adapter::registered_id() const
```

Возвращает результат registered_buffer_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает registered_buffer_id()
```

<a id="sym-1613236"></a>

## boost::asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 356 · function

```
bool boost::asio::detail::buffer_sequence_adapter::all_empty() const
```

Результат определяет оператор == для левого операнда total_buffer_size_ и правого операнда 0.

AST · строки 356–359

```
358 Возвращает total_buffer_size_ == 0
```

<a id="sym-1613237"></a>

## boost::asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 361 · function

```
bool boost::asio::detail::buffer_sequence_adapter::all_empty(const boost::asio::const_buffer & buffer_sequence)
```

AST · строки 361–364

```
363 Возвращает buffer_sequence.size() == 0
```

<a id="sym-1613238"></a>

## boost::asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 366 · function

```
void boost::asio::detail::buffer_sequence_adapter::validate(const boost::asio::const_buffer & buffer_sequence)
```

Передаёт управление buffer_sequence.data без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает buffer_sequence.data()
```

<a id="sym-1613239"></a>

## boost::asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 371 · function

```
Buffer boost::asio::detail::buffer_sequence_adapter::first(const boost::asio::const_buffer & buffer_sequence)
```

Возвращает результат Buffer с аргументами buffer_sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает Buffer(buffer_sequence)
```

<a id="sym-1613240"></a>

## boost::asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 378 · function

```
Buffer boost::asio::detail::buffer_sequence_adapter::linearise(const boost::asio::const_buffer & buffer_sequence,const Buffer &)
```

Возвращает результат Buffer с аргументами buffer_sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–382

```
381 Возвращает Buffer(buffer_sequence)
```

<a id="sym-1613241"></a>

## boost::asio::detail::buffer_sequence_adapter::buffer_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 397 · function

```
boost::asio::detail::buffer_sequence_adapter::buffer_sequence_adapter(const boost::asio::mutable_registered_buffer & buffer_sequence)
```

AST · строки 397–403

```
400 Вызывает init_native_buffer(buffer_, buffer_sequence.buffer())
401 Записывает в total_buffer_size_ значение buffer_sequence.size()
402 Записывает в registered_id_ значение buffer_sequence.id()
```

<a id="sym-1613242"></a>

## boost::asio::detail::buffer_sequence_adapter::buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 405 · function

```
native_buffer_type * boost::asio::detail::buffer_sequence_adapter::buffers()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 405–408

```
407 Возвращает &buffer_
```

<a id="sym-1613243"></a>

## boost::asio::detail::buffer_sequence_adapter::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 410 · function

```
std::size_t boost::asio::detail::buffer_sequence_adapter::count() const
```

AST · строки 410–413

```
412 Возвращает 1
```

<a id="sym-1613244"></a>

## boost::asio::detail::buffer_sequence_adapter::total_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 415 · function

```
std::size_t boost::asio::detail::buffer_sequence_adapter::total_size() const
```

AST · строки 415–418

```
417 Возвращает total_buffer_size_
```

<a id="sym-1613245"></a>

## boost::asio::detail::buffer_sequence_adapter::registered_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 420 · function

```
registered_buffer_id boost::asio::detail::buffer_sequence_adapter::registered_id() const
```

AST · строки 420–423

```
422 Возвращает registered_id_
```

<a id="sym-1613246"></a>

## boost::asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 425 · function

```
bool boost::asio::detail::buffer_sequence_adapter::all_empty() const
```

Результат определяет оператор == для левого операнда total_buffer_size_ и правого операнда 0.

AST · строки 425–428

```
427 Возвращает total_buffer_size_ == 0
```

<a id="sym-1613247"></a>

## boost::asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 430 · function

```
bool boost::asio::detail::buffer_sequence_adapter::all_empty(const boost::asio::mutable_registered_buffer & buffer_sequence)
```

AST · строки 430–434

```
433 Возвращает buffer_sequence.size() == 0
```

<a id="sym-1613248"></a>

## boost::asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 436 · function

```
void boost::asio::detail::buffer_sequence_adapter::validate(const boost::asio::mutable_registered_buffer & buffer_sequence)
```

Передаёт управление buffer_sequence.data без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 436–440

```
439 Вызывает buffer_sequence.data()
```

<a id="sym-1613249"></a>

## boost::asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 442 · function

```
Buffer boost::asio::detail::buffer_sequence_adapter::first(const boost::asio::mutable_registered_buffer & buffer_sequence)
```

AST · строки 442–446

```
445 Возвращает Buffer(buffer_sequence.buffer())
```

<a id="sym-1613250"></a>

## boost::asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 450 · function

```
Buffer boost::asio::detail::buffer_sequence_adapter::linearise(const boost::asio::mutable_registered_buffer & buffer_sequence,const Buffer &)
```

AST · строки 450–455

```
454 Возвращает Buffer(buffer_sequence.buffer())
```

<a id="sym-1613251"></a>

## boost::asio::detail::buffer_sequence_adapter::buffer_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 471 · function

```
boost::asio::detail::buffer_sequence_adapter::buffer_sequence_adapter(const boost::asio::const_registered_buffer & buffer_sequence)
```

AST · строки 471–477

```
474 Вызывает init_native_buffer(buffer_, buffer_sequence.buffer())
475 Записывает в total_buffer_size_ значение buffer_sequence.size()
476 Записывает в registered_id_ значение buffer_sequence.id()
```

<a id="sym-1613252"></a>

## boost::asio::detail::buffer_sequence_adapter::buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 479 · function

```
native_buffer_type * boost::asio::detail::buffer_sequence_adapter::buffers()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 479–482

```
481 Возвращает &buffer_
```

<a id="sym-1613253"></a>

## boost::asio::detail::buffer_sequence_adapter::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 484 · function

```
std::size_t boost::asio::detail::buffer_sequence_adapter::count() const
```

AST · строки 484–487

```
486 Возвращает 1
```

<a id="sym-1613254"></a>

## boost::asio::detail::buffer_sequence_adapter::total_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 489 · function

```
std::size_t boost::asio::detail::buffer_sequence_adapter::total_size() const
```

AST · строки 489–492

```
491 Возвращает total_buffer_size_
```

<a id="sym-1613255"></a>

## boost::asio::detail::buffer_sequence_adapter::registered_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 494 · function

```
registered_buffer_id boost::asio::detail::buffer_sequence_adapter::registered_id() const
```

AST · строки 494–497

```
496 Возвращает registered_id_
```

<a id="sym-1613256"></a>

## boost::asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 499 · function

```
bool boost::asio::detail::buffer_sequence_adapter::all_empty() const
```

Результат определяет оператор == для левого операнда total_buffer_size_ и правого операнда 0.

AST · строки 499–502

```
501 Возвращает total_buffer_size_ == 0
```

<a id="sym-1613257"></a>

## boost::asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 504 · function

```
bool boost::asio::detail::buffer_sequence_adapter::all_empty(const boost::asio::const_registered_buffer & buffer_sequence)
```

AST · строки 504–508

```
507 Возвращает buffer_sequence.size() == 0
```

<a id="sym-1613258"></a>

## boost::asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 510 · function

```
void boost::asio::detail::buffer_sequence_adapter::validate(const boost::asio::const_registered_buffer & buffer_sequence)
```

Передаёт управление buffer_sequence.data без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 510–514

```
513 Вызывает buffer_sequence.data()
```

<a id="sym-1613259"></a>

## boost::asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 516 · function

```
Buffer boost::asio::detail::buffer_sequence_adapter::first(const boost::asio::const_registered_buffer & buffer_sequence)
```

AST · строки 516–520

```
519 Возвращает Buffer(buffer_sequence.buffer())
```

<a id="sym-1613260"></a>

## boost::asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 524 · function

```
Buffer boost::asio::detail::buffer_sequence_adapter::linearise(const boost::asio::const_registered_buffer & buffer_sequence,const Buffer &)
```

AST · строки 524–529

```
528 Возвращает Buffer(buffer_sequence.buffer())
```

<a id="sym-1613261"></a>

## boost::asio::detail::buffer_sequence_adapter::buffer_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 545 · function

```
boost::asio::detail::buffer_sequence_adapter::buffer_sequence_adapter(const boost::array<Elem,2> & buffer_sequence)
```

AST · строки 545–551

```
548 Вызывает init_native_buffer(buffers_[0], Buffer(buffer_sequence[0]))
549 Вызывает init_native_buffer(buffers_[1], Buffer(buffer_sequence[1]))
550 Записывает в total_buffer_size_ значение buffer_sequence[0].size() + buffer_sequence[1].size()
```

<a id="sym-1613262"></a>

## boost::asio::detail::buffer_sequence_adapter::buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 553 · function

```
native_buffer_type * boost::asio::detail::buffer_sequence_adapter::buffers()
```

AST · строки 553–556

```
555 Возвращает buffers_
```

<a id="sym-1613263"></a>

## boost::asio::detail::buffer_sequence_adapter::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 558 · function

```
std::size_t boost::asio::detail::buffer_sequence_adapter::count() const
```

AST · строки 558–561

```
560 Возвращает 2
```

<a id="sym-1613264"></a>

## boost::asio::detail::buffer_sequence_adapter::total_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 563 · function

```
std::size_t boost::asio::detail::buffer_sequence_adapter::total_size() const
```

AST · строки 563–566

```
565 Возвращает total_buffer_size_
```

<a id="sym-1613265"></a>

## boost::asio::detail::buffer_sequence_adapter::registered_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 568 · function

```
registered_buffer_id boost::asio::detail::buffer_sequence_adapter::registered_id() const
```

Возвращает результат registered_buffer_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–571

```
570 Возвращает registered_buffer_id()
```

<a id="sym-1613266"></a>

## boost::asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 573 · function

```
bool boost::asio::detail::buffer_sequence_adapter::all_empty() const
```

Результат определяет оператор == для левого операнда total_buffer_size_ и правого операнда 0.

AST · строки 573–576

```
575 Возвращает total_buffer_size_ == 0
```

<a id="sym-1613267"></a>

## boost::asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 578 · function

```
bool boost::asio::detail::buffer_sequence_adapter::all_empty(const boost::array<Elem,2> & buffer_sequence)
```

AST · строки 578–581

```
580 Возвращает buffer_sequence[0].size() == 0 && buffer_sequence[1].size() == 0
```

<a id="sym-1613268"></a>

## boost::asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 583 · function

```
void boost::asio::detail::buffer_sequence_adapter::validate(const boost::array<Elem,2> & buffer_sequence)
```

AST · строки 583–587

```
585 Вызывает buffer_sequence[0].data()
586 Вызывает buffer_sequence[1].data()
```

<a id="sym-1613269"></a>

## boost::asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 589 · function

```
Buffer boost::asio::detail::buffer_sequence_adapter::first(const boost::array<Elem,2> & buffer_sequence)
```

AST · строки 589–593

```
591 Возвращает Buffer(buffer_sequence[0].size() != 0 ? buffer_sequence[0] : buffer_sequence[1])
```

<a id="sym-1613270"></a>

## boost::asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 597 · function

```
Buffer boost::asio::detail::buffer_sequence_adapter::linearise(const boost::array<Elem,2> & buffer_sequence,const boost::asio::mutable_buffer & storage)
```

AST · строки 597–606

```
600 Если (buffer_sequence[0].size() == 0)
601   Возвращает Buffer(buffer_sequence[1])
602 Если (buffer_sequence[1].size() == 0)
603   Возвращает Buffer(buffer_sequence[0])
604 Возвращает Buffer(storage.data(), boost::asio::buffer_copy(storage, buffer_sequence))
```

<a id="sym-1613271"></a>

## boost::asio::detail::buffer_sequence_adapter::buffer_sequence_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 621 · function

```
boost::asio::detail::buffer_sequence_adapter::buffer_sequence_adapter(const std::array<Elem,2> & buffer_sequence)
```

AST · строки 621–627

```
624 Вызывает init_native_buffer(buffers_[0], Buffer(buffer_sequence[0]))
625 Вызывает init_native_buffer(buffers_[1], Buffer(buffer_sequence[1]))
626 Записывает в total_buffer_size_ значение buffer_sequence[0].size() + buffer_sequence[1].size()
```

<a id="sym-1613272"></a>

## boost::asio::detail::buffer_sequence_adapter::buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 629 · function

```
native_buffer_type * boost::asio::detail::buffer_sequence_adapter::buffers()
```

AST · строки 629–632

```
631 Возвращает buffers_
```

<a id="sym-1613273"></a>

## boost::asio::detail::buffer_sequence_adapter::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 634 · function

```
std::size_t boost::asio::detail::buffer_sequence_adapter::count() const
```

AST · строки 634–637

```
636 Возвращает 2
```

<a id="sym-1613274"></a>

## boost::asio::detail::buffer_sequence_adapter::total_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 639 · function

```
std::size_t boost::asio::detail::buffer_sequence_adapter::total_size() const
```

AST · строки 639–642

```
641 Возвращает total_buffer_size_
```

<a id="sym-1613275"></a>

## boost::asio::detail::buffer_sequence_adapter::registered_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 644 · function

```
registered_buffer_id boost::asio::detail::buffer_sequence_adapter::registered_id() const
```

Возвращает результат registered_buffer_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–647

```
646 Возвращает registered_buffer_id()
```

<a id="sym-1613276"></a>

## boost::asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 649 · function

```
bool boost::asio::detail::buffer_sequence_adapter::all_empty() const
```

Результат определяет оператор == для левого операнда total_buffer_size_ и правого операнда 0.

AST · строки 649–652

```
651 Возвращает total_buffer_size_ == 0
```

<a id="sym-1613277"></a>

## boost::asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 654 · function

```
bool boost::asio::detail::buffer_sequence_adapter::all_empty(const std::array<Elem,2> & buffer_sequence)
```

AST · строки 654–657

```
656 Возвращает buffer_sequence[0].size() == 0 && buffer_sequence[1].size() == 0
```

<a id="sym-1613278"></a>

## boost::asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 659 · function

```
void boost::asio::detail::buffer_sequence_adapter::validate(const std::array<Elem,2> & buffer_sequence)
```

AST · строки 659–663

```
661 Вызывает buffer_sequence[0].data()
662 Вызывает buffer_sequence[1].data()
```

<a id="sym-1613279"></a>

## boost::asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 665 · function

```
Buffer boost::asio::detail::buffer_sequence_adapter::first(const std::array<Elem,2> & buffer_sequence)
```

AST · строки 665–669

```
667 Возвращает Buffer(buffer_sequence[0].size() != 0 ? buffer_sequence[0] : buffer_sequence[1])
```

<a id="sym-1613280"></a>

## boost::asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffer_sequence_adapter.hpp, строка 673 · function

```
Buffer boost::asio::detail::buffer_sequence_adapter::linearise(const std::array<Elem,2> & buffer_sequence,const boost::asio::mutable_buffer & storage)
```

AST · строки 673–682

```
676 Если (buffer_sequence[0].size() == 0)
677   Возвращает Buffer(buffer_sequence[1])
678 Если (buffer_sequence[1].size() == 0)
679   Возвращает Buffer(buffer_sequence[0])
680 Возвращает Buffer(storage.data(), boost::asio::buffer_copy(storage, buffer_sequence))
```

<a id="sym-1613281"></a>

## boost::asio::detail::buffered_stream_storage::buffered_stream_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffered_stream_storage.hpp, строка 41 · function

```
boost::asio::detail::buffered_stream_storage::buffered_stream_storage(std::size_t buffer_capacity)
```

AST · строки 41–46

```
42 Инициализирует — : begin_offset_(0), end_offset_(0), buffer_(buffer_capacity)
45 Пустое тело функции.
```

<a id="sym-1613282"></a>

## boost::asio::detail::buffered_stream_storage::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffered_stream_storage.hpp, строка 49 · function

```
void boost::asio::detail::buffered_stream_storage::clear()
```

AST · строки 49–53

```
51 Записывает в begin_offset_ значение 0
52 Записывает в end_offset_ значение 0
```

<a id="sym-1613283"></a>

## boost::asio::detail::buffered_stream_storage::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffered_stream_storage.hpp, строка 56 · function

```
mutable_buffer boost::asio::detail::buffered_stream_storage::data()
```

AST · строки 56–59

```
58 Возвращает boost::asio::buffer(buffer_) + begin_offset_
```

<a id="sym-1613284"></a>

## boost::asio::detail::buffered_stream_storage::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffered_stream_storage.hpp, строка 62 · function

```
const_buffer boost::asio::detail::buffered_stream_storage::data() const
```

AST · строки 62–65

```
64 Возвращает boost::asio::buffer(buffer_) + begin_offset_
```

<a id="sym-1613285"></a>

## boost::asio::detail::buffered_stream_storage::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffered_stream_storage.hpp, строка 68 · function

```
bool boost::asio::detail::buffered_stream_storage::empty() const
```

Результат определяет оператор == для левого операнда begin_offset_ и правого операнда end_offset_.

AST · строки 68–71

```
70 Возвращает begin_offset_ == end_offset_
```

<a id="sym-1613286"></a>

## boost::asio::detail::buffered_stream_storage::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffered_stream_storage.hpp, строка 74 · function

```
size_type boost::asio::detail::buffered_stream_storage::size() const
```

AST · строки 74–77

```
76 Возвращает end_offset_ - begin_offset_
```

<a id="sym-1613287"></a>

## boost::asio::detail::buffered_stream_storage::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffered_stream_storage.hpp, строка 80 · function

```
void boost::asio::detail::buffered_stream_storage::resize(size_type length)
```

AST · строки 80–94

```
82 Вызывает BOOST_ASIO_ASSERT(length <= capacity())
83 Если (begin_offset_ + length <= capacity())
85   Записывает в end_offset_ значение begin_offset_ + length
87 Иначе
89   Объявляет — using namespace std;
90   Вызывает memmove(&buffer_[0], &buffer_[0] + begin_offset_, size())
91   Записывает в end_offset_ значение length
92   Записывает в begin_offset_ значение 0
```

<a id="sym-1613288"></a>

## boost::asio::detail::buffered_stream_storage::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffered_stream_storage.hpp, строка 97 · function

```
size_type boost::asio::detail::buffered_stream_storage::capacity() const
```

Возвращает результат buffer_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает buffer_.size()
```

<a id="sym-1613289"></a>

## boost::asio::detail::buffered_stream_storage::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/buffered_stream_storage.hpp, строка 103 · function

```
void boost::asio::detail::buffered_stream_storage::consume(size_type count)
```

AST · строки 103–109

```
105 Вызывает BOOST_ASIO_ASSERT(begin_offset_ + count <= end_offset_)
106 Обновляет begin_offset_ операцией += с count
107 Если (empty())
108   Вызывает clear()
```

<a id="sym-1613290"></a>

## boost::asio::detail::call_stack::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/call_stack.hpp, строка 40 · function

```
boost::asio::detail::call_stack::context::context(Key * k)
```

AST · строки 40–46

```
41 Инициализирует — : key_(k), next_(call_stack<Key, Value>::top_)
44 Записывает в value_ значение reinterpret_cast<unsigned char*>(this)
45 Записывает в call_stack<Key, Value>::top_ значение this
```

<a id="sym-1613291"></a>

## boost::asio::detail::call_stack::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/call_stack.hpp, строка 49 · function

```
boost::asio::detail::call_stack::context::context(Key * k,Value & v)
```

AST · строки 49–55

```
50 Инициализирует — : key_(k), value_(&v), next_(call_stack<Key, Value>::top_)
54 Записывает в call_stack<Key, Value>::top_ значение this
```

<a id="sym-1613292"></a>

## boost::asio::detail::call_stack::context::~context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/call_stack.hpp, строка 58 · function

```
boost::asio::detail::call_stack::context::~context()
```

AST · строки 58–61

```
60 Записывает в call_stack<Key, Value>::top_ значение next_
```

<a id="sym-1613293"></a>

## boost::asio::detail::call_stack::context::next_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/call_stack.hpp, строка 64 · function

```
Value * boost::asio::detail::call_stack::context::next_by_key() const
```

AST · строки 64–74

```
66 Объявляет — context* elem = next_;
67 Цикл с условием — while (elem)
69   Если (elem->key_ == key_)
70     Возвращает elem->value_
71   Записывает в elem значение elem->next_
73 Возвращает 0
```

<a id="sym-1613294"></a>

## boost::asio::detail::call_stack::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/call_stack.hpp, строка 93 · function

```
Value * boost::asio::detail::call_stack::contains(Key * k)
```

AST · строки 93–103

```
95 Объявляет — context* elem = top_;
96 Цикл с условием — while (elem)
98   Если (elem->key_ == k)
99     Возвращает elem->value_
100   Записывает в elem значение elem->next_
102 Возвращает 0
```

<a id="sym-1613295"></a>

## boost::asio::detail::call_stack::top

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/call_stack.hpp, строка 106 · function

```
Value * boost::asio::detail::call_stack::top()
```

AST · строки 106–110

```
108 Объявляет — context* elem = top_;
109 Возвращает elem ? elem->value_ : 0
```

<a id="sym-1613296"></a>

## boost::asio::detail::chrono_time_traits::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/chrono_time_traits.hpp, строка 50 · function

```
time_type boost::asio::detail::chrono_time_traits::now()
```

Возвращает результат clock_type::now без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает clock_type::now()
```

<a id="sym-1613297"></a>

## boost::asio::detail::chrono_time_traits::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/chrono_time_traits.hpp, строка 56 · function

```
time_type boost::asio::detail::chrono_time_traits::add(const time_type & t,const duration_type & d)
```

AST · строки 56–71

```
58 Объявляет — const time_type epoch;
59 Если (t >= epoch)
61   Если ((time_type::max)() - t < d)
62     Возвращает (time_type::max)()
64 Иначе
66   Если (-(t - (time_type::min)()) > d)
67     Возвращает (time_type::min)()
70 Возвращает t + d
```

<a id="sym-1613298"></a>

## boost::asio::detail::chrono_time_traits::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/chrono_time_traits.hpp, строка 74 · function

```
duration_type boost::asio::detail::chrono_time_traits::subtract(const time_type & t1,const time_type & t2)
```

AST · строки 74–115

```
76 Объявляет — const time_type epoch;
77 Если (t1 >= epoch)
79   Если (t2 >= epoch)
81     Возвращает t1 - t2
83   Иначе
83     Если (t2 == (time_type::min)())
85       Возвращает (duration_type::max)()
87     Иначе
87       Если ((time_type::max)() - t1 < epoch - t2)
89         Возвращает (duration_type::max)()
91       Иначе
93         Возвращает t1 - t2
96 Иначе
98   Если (t2 < epoch)
100     Возвращает t1 - t2
102   Иначе
102     Если (t1 == (time_type::min)())
104       Возвращает (duration_type::min)()
106     Иначе
106       Если ((time_type::max)() - t2 < epoch - t1)
108         Возвращает (duration_type::min)()
110       Иначе
112         Возвращает -(t2 - t1)
```

<a id="sym-1613299"></a>

## boost::asio::detail::chrono_time_traits::less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/chrono_time_traits.hpp, строка 118 · function

```
bool boost::asio::detail::chrono_time_traits::less_than(const time_type & t1,const time_type & t2)
```

Результат определяет оператор < для левого операнда t1 и правого операнда t2.

AST · строки 118–121

```
120 Возвращает t1 < t2
```

<a id="sym-1613300"></a>

## boost::asio::detail::chrono_time_traits::posix_time_duration::posix_time_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/chrono_time_traits.hpp, строка 128 · function

```
boost::asio::detail::chrono_time_traits::posix_time_duration::posix_time_duration(const duration_type & d)
```

AST · строки 128–131

```
129 Инициализирует — : d_(d)
130 Пустое тело функции.
```

<a id="sym-1613301"></a>

## boost::asio::detail::chrono_time_traits::posix_time_duration::ticks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/chrono_time_traits.hpp, строка 133 · function

```
int64_t boost::asio::detail::chrono_time_traits::posix_time_duration::ticks() const
```

Возвращает результат d_.count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает d_.count()
```

<a id="sym-1613302"></a>

## boost::asio::detail::chrono_time_traits::posix_time_duration::total_seconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/chrono_time_traits.hpp, строка 138 · function

```
int64_t boost::asio::detail::chrono_time_traits::posix_time_duration::total_seconds() const
```

AST · строки 138–141

```
140 Возвращает duration_cast<1, 1>()
```

<a id="sym-1613303"></a>

## boost::asio::detail::chrono_time_traits::posix_time_duration::total_milliseconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/chrono_time_traits.hpp, строка 143 · function

```
int64_t boost::asio::detail::chrono_time_traits::posix_time_duration::total_milliseconds() const
```

AST · строки 143–146

```
145 Возвращает duration_cast<1, 1000>()
```

<a id="sym-1613304"></a>

## boost::asio::detail::chrono_time_traits::posix_time_duration::total_microseconds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/chrono_time_traits.hpp, строка 148 · function

```
int64_t boost::asio::detail::chrono_time_traits::posix_time_duration::total_microseconds() const
```

AST · строки 148–151

```
150 Возвращает duration_cast<1, 1000000>()
```

<a id="sym-1613305"></a>

## boost::asio::detail::chrono_time_traits::posix_time_duration::duration_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/chrono_time_traits.hpp, строка 155 · function

```
int64_t boost::asio::detail::chrono_time_traits::posix_time_duration::duration_cast() const
```

AST · строки 155–174

```
157 Объявляет — const int64_t num1 = period_type::num / gcd<period_type::num, Num>::value;
158 Объявляет — const int64_t num2 = Num / gcd<period_type::num, Num>::value;
160 Объявляет — const int64_t den1 = period_type::den / gcd<period_type::den, Den>::value;
161 Объявляет — const int64_t den2 = Den / gcd<period_type::den, Den>::value;
163 Объявляет — const int64_t num = num1 * den2;
164 Объявляет — const int64_t den = num2 * den1;
166 Если (num == 1 && den == 1)
167   Возвращает ticks()
168 Иначе
168   Если (num != 1 && den == 1)
169     Возвращает ticks() * num
170   Иначе
170     Если (num == 1 && period_type::den != 1)
171       Возвращает ticks() / den
172     Иначе
173       Возвращает ticks() * num / den
```

<a id="sym-1613306"></a>

## boost::asio::detail::chrono_time_traits::to_posix_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/chrono_time_traits.hpp, строка 180 · function

```
posix_time_duration boost::asio::detail::chrono_time_traits::to_posix_duration(const duration_type & d)
```

AST · строки 180–183

```
182 Возвращает posix_time_duration(WaitTraits::to_wait_duration(d))
```

<a id="sym-1613307"></a>

## boost::asio::detail::completion_handler::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_handler.hpp, строка 35 · prototype

```
boost::asio::detail::completion_handler::BOOST_ASIO_DEFINE_HANDLER_PTR(completion_handler)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1613308"></a>

## boost::asio::detail::completion_handler::completion_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_handler.hpp, строка 37 · function

```
boost::asio::detail::completion_handler::completion_handler(Handler & h,const IoExecutor & io_ex)
```

AST · строки 37–42

```
38 Инициализирует — : operation(&completion_handler::do_complete), handler_(static_cast<Handler&&>(h)), work_(handler_, io_ex)
41 Пустое тело функции.
```

<a id="sym-1613309"></a>

## boost::asio::detail::completion_handler::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_handler.hpp, строка 44 · function

```
void boost::asio::detail::completion_handler::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST с фрагментами · строки 44–77

```
49 Объявляет — completion_handler* h(static_cast<completion_handler*>(base));
50 Объявляет — ptr p = { boost::asio::detail::addressof(h->handler_), h, h };
52 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*h))
55 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( h->work_));
65 Объявляет — Handler handler(static_cast<Handler&&>(h->handler_));
66 Записывает в p.h значение boost::asio::detail::addressof(handler)
67 Вызывает p.reset()
70 Если (owner)
72   Объявляет — fenced_block b(fenced_block::half);
73   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN(())
74   Вызывает w.complete(handler, handler)
75   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1613310"></a>

## boost::asio::detail::completion_message::completion_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_message.hpp, строка 36 · function

```
boost::asio::detail::completion_message::completion_message(int)
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1613311"></a>

## boost::asio::detail::completion_message::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_message.hpp, строка 41 · function

```
void boost::asio::detail::completion_message::receive(Handler & handler)
```

AST · строки 41–44

```
43 Вызывает static_cast<Handler&&>(handler)()
```

<a id="sym-1613312"></a>

## boost::asio::detail::completion_message::completion_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_message.hpp, строка 52 · function

```
boost::asio::detail::completion_message::completion_message(int,T0 && t0)
```

AST · строки 52–55

```
53 Инициализирует — : arg0_(static_cast<T0&&>(t0))
54 Пустое тело функции.
```

<a id="sym-1613313"></a>

## boost::asio::detail::completion_message::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_message.hpp, строка 58 · function

```
void boost::asio::detail::completion_message::receive(Handler & handler)
```

AST · строки 58–62

```
60 Вызывает static_cast<Handler&&>(handler)( static_cast<arg0_type&&>(arg0_))
```

<a id="sym-1613314"></a>

## boost::asio::detail::completion_message::completion_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_message.hpp, строка 74 · function

```
boost::asio::detail::completion_message::completion_message(int,T0 && t0,T1 && t1)
```

AST · строки 74–78

```
75 Инициализирует — : arg0_(static_cast<T0&&>(t0)), arg1_(static_cast<T1&&>(t1))
77 Пустое тело функции.
```

<a id="sym-1613315"></a>

## boost::asio::detail::completion_message::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_message.hpp, строка 81 · function

```
void boost::asio::detail::completion_message::receive(Handler & handler)
```

AST · строки 81–86

```
83 Вызывает static_cast<Handler&&>(handler)( static_cast<arg0_type&&>(arg0_), static_cast<arg1_type&&>(arg1_))
```

<a id="sym-1613316"></a>

## boost::asio::detail::completion_message::completion_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_message.hpp, строка 100 · function

```
boost::asio::detail::completion_message::completion_message(int,T &&...t)
```

AST · строки 100–103

```
101 Инициализирует — : args_(static_cast<T&&>(t)...)
102 Пустое тело функции.
```

<a id="sym-1613317"></a>

## boost::asio::detail::completion_message::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_message.hpp, строка 106 · function

```
void boost::asio::detail::completion_message::receive(Handler & h)
```

AST · строки 106–109

```
108 Вызывает this->do_receive(h, boost::asio::detail::index_sequence_for<Args...>())
```

<a id="sym-1613318"></a>

## boost::asio::detail::completion_message::do_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_message.hpp, строка 113 · function

```
void boost::asio::detail::completion_message::do_receive(Handler & h,boost::asio::detail::index_sequence<I...>)
```

AST · строки 113–117

```
115 Вызывает static_cast<Handler&&>(h)( std::get<I>(static_cast<args_type&&>(args_))...)
```

<a id="sym-1613319"></a>

## boost::asio::detail::completion_payload::completion_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 42 · function

```
boost::asio::detail::completion_payload::completion_payload(completion_message<R ()>)
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1613320"></a>

## boost::asio::detail::completion_payload::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 47 · function

```
void boost::asio::detail::completion_payload::receive(Handler & handler)
```

AST · строки 47–50

```
49 Вызывает static_cast<Handler&&>(handler)()
```

<a id="sym-1613321"></a>

## boost::asio::detail::completion_payload::completion_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 57 · function

```
boost::asio::detail::completion_payload::completion_payload(completion_message<Signature> && m)
```

AST · строки 57–60

```
58 Инициализирует — : message_(static_cast<completion_message<Signature>&&>(m))
59 Пустое тело функции.
```

<a id="sym-1613322"></a>

## boost::asio::detail::completion_payload::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 63 · function

```
void boost::asio::detail::completion_payload::receive(Handler & handler)
```

Передаёт управление message_.receive с аргументами handler. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает message_.receive(handler)
```

<a id="sym-1613323"></a>

## boost::asio::detail::completion_payload::completion_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 79 · function

```
boost::asio::detail::completion_payload::completion_payload(completion_message<Signature> && m)
```

AST · строки 79–82

```
80 Инициализирует — : message_(static_cast<completion_message<Signature>&&>(m))
81 Пустое тело функции.
```

<a id="sym-1613324"></a>

## boost::asio::detail::completion_payload::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 85 · function

```
void boost::asio::detail::completion_payload::receive(Handler & handler)
```

AST · строки 85–92

```
87 Вызывает std::visit( [&](auto& message) { message.receive(handler); }, message_)
```

<a id="sym-1613325"></a>

## boost::asio::detail::completion_payload::receive::__anonedfd6f600102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 89 · function

```
boost::asio::detail::completion_payload::receive::__anonedfd6f600102(auto& message)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [&]
90 Вызывает message.receive(handler)
```

<a id="sym-1613326"></a>

## boost::asio::detail::completion_payload::completion_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 107 · function

```
boost::asio::detail::completion_payload::completion_payload(void_message_type &&)
```

AST · строки 107–111

```
108 Инициализирует — : message_(0, boost::system::error_code()), empty_(true)
110 Пустое тело функции.
```

<a id="sym-1613327"></a>

## boost::asio::detail::completion_payload::completion_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 113 · function

```
boost::asio::detail::completion_payload::completion_payload(error_message_type && m)
```

AST · строки 113–117

```
114 Инициализирует — : message_(static_cast<error_message_type&&>(m)), empty_(false)
116 Пустое тело функции.
```

<a id="sym-1613328"></a>

## boost::asio::detail::completion_payload::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 120 · function

```
void boost::asio::detail::completion_payload::receive(Handler & handler)
```

AST · строки 120–126

```
122 Если (empty_)
123   Вызывает completion_message<R1()>(0).receive(handler)
124 Иначе
125   Вызывает message_.receive(handler)
```

<a id="sym-1613329"></a>

## boost::asio::detail::completion_payload::completion_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 140 · function

```
boost::asio::detail::completion_payload::completion_payload(message_1_type && m)
```

AST · строки 140–144

```
141 Инициализирует — : index_(1)
143 Операция — new (&storage_.message_1_) message_1_type(static_cast<message_1_type&&>(m))
```

<a id="sym-1613330"></a>

## boost::asio::detail::completion_payload::completion_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 146 · function

```
boost::asio::detail::completion_payload::completion_payload(message_2_type && m)
```

AST · строки 146–150

```
147 Инициализирует — : index_(2)
149 Операция — new (&storage_.message_2_) message_2_type(static_cast<message_2_type&&>(m))
```

<a id="sym-1613331"></a>

## boost::asio::detail::completion_payload::completion_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 152 · function

```
boost::asio::detail::completion_payload::completion_payload(completion_payload && other)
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

<a id="sym-1613332"></a>

## boost::asio::detail::completion_payload::~completion_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 170 · function

```
boost::asio::detail::completion_payload::~completion_payload()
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

<a id="sym-1613333"></a>

## boost::asio::detail::completion_payload::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 186 · function

```
void boost::asio::detail::completion_payload::receive(Handler & handler)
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

<a id="sym-1613334"></a>

## boost::asio::detail::completion_payload::storage::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 204 · function

```
boost::asio::detail::completion_payload::storage::storage()
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-1613335"></a>

## boost::asio::detail::completion_payload::storage::~storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload.hpp, строка 205 · function

```
boost::asio::detail::completion_payload::storage::~storage()
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-1613336"></a>

## boost::asio::detail::completion_payload_handler::completion_payload_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload_handler.hpp, строка 31 · function

```
boost::asio::detail::completion_payload_handler::completion_payload_handler(Payload && p,Handler & h)
```

AST · строки 31–35

```
32 Инициализирует — : payload_(static_cast<Payload&&>(p)), handler_(static_cast<Handler&&>(h))
34 Пустое тело функции.
```

<a id="sym-1613337"></a>

## boost::asio::detail::completion_payload_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload_handler.hpp, строка 37 · function

```
void boost::asio::detail::completion_payload_handler::operator ()()
```

Передаёт управление payload_.receive с аргументами handler_. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает payload_.receive(handler_)
```

<a id="sym-1613338"></a>

## boost::asio::detail::completion_payload_handler::handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload_handler.hpp, строка 42 · function

```
Handler & boost::asio::detail::completion_payload_handler::handler()
```

Границы Ctags · строки 42–45

```
44 Возвращает handler_
```

<a id="sym-1613339"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload_handler.hpp, строка 61 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const detail::completion_payload_handler<Payload,Handler> & h)
```

AST · строки 61–65

```
64 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1613340"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/completion_payload_handler.hpp, строка 67 · function

```
auto boost::asio::associator::get(const detail::completion_payload_handler<Payload,Handler> & h,const DefaultCandidate & c)
```

AST · строки 67–73

```
72 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1613341"></a>

## boost::asio::detail::composed_work_guard::composed_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 40 · function

```
boost::asio::detail::composed_work_guard::composed_work_guard(const Executor & ex)
```

AST · строки 40–43

```
41 Инициализирует — : executor_(boost::asio::prefer(ex, execution::outstanding_work.tracked))
42 Пустое тело функции.
```

<a id="sym-1613342"></a>

## boost::asio::detail::composed_work_guard::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 45 · function

```
void boost::asio::detail::composed_work_guard::reset()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1613343"></a>

## boost::asio::detail::composed_work_guard::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 49 · function

```
executor_type boost::asio::detail::composed_work_guard::get_executor() const
```

AST · строки 49–52

```
51 Возвращает executor_
```

<a id="sym-1613344"></a>

## boost::asio::detail::composed_work_guard::composed_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 64 · function

```
boost::asio::detail::composed_work_guard::composed_work_guard(const system_executor &)
```

AST · строки 64–66

```
65 Пустое тело функции.
```

<a id="sym-1613345"></a>

## boost::asio::detail::composed_work_guard::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 68 · function

```
void boost::asio::detail::composed_work_guard::reset()
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-1613346"></a>

## boost::asio::detail::composed_work_guard::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 72 · function

```
executor_type boost::asio::detail::composed_work_guard::get_executor() const
```

Возвращает результат system_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает system_executor()
```

<a id="sym-1613347"></a>

## boost::asio::detail::composed_work_guard::composed_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 87 · function

```
boost::asio::detail::composed_work_guard::composed_work_guard(const Executor & ex)
```

AST · строки 87–90

```
88 Инициализирует — : executor_work_guard<Executor>(ex)
89 Пустое тело функции.
```

<a id="sym-1613348"></a>

## boost::asio::detail::composed_io_executors::composed_io_executors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 101 · function

```
boost::asio::detail::composed_io_executors::composed_io_executors()
```

AST · строки 101–104

```
102 Инициализирует — : head_(system_executor())
103 Пустое тело функции.
```

<a id="sym-1613349"></a>

## boost::asio::detail::make_composed_io_executors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 110 · function

```
composed_io_executors<void ()> boost::asio::detail::make_composed_io_executors()
```

AST · строки 110–113

```
112 Возвращает composed_io_executors<void()>()
```

<a id="sym-1613350"></a>

## boost::asio::detail::composed_io_executors::composed_io_executors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 118 · function

```
boost::asio::detail::composed_io_executors::composed_io_executors(const Head & ex)
```

AST · строки 118–121

```
119 Инициализирует — : head_(ex)
120 Пустое тело функции.
```

<a id="sym-1613351"></a>

## boost::asio::detail::make_composed_io_executors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 129 · function

```
composed_io_executors<void (Head)> boost::asio::detail::make_composed_io_executors(const Head & head)
```

AST · строки 129–132

```
131 Возвращает composed_io_executors<void(Head)>(head)
```

<a id="sym-1613352"></a>

## boost::asio::detail::composed_io_executors::composed_io_executors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 137 · function

```
boost::asio::detail::composed_io_executors::composed_io_executors(const Head & head,const Tail &...tail)
```

AST · строки 137–142

```
139 Инициализирует — : head_(head), tail_(tail...)
141 Пустое тело функции.
```

<a id="sym-1613353"></a>

## boost::asio::detail::composed_io_executors::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 144 · function

```
void boost::asio::detail::composed_io_executors::reset()
```

AST · строки 144–148

```
146 Вызывает head_.reset()
147 Вызывает tail_.reset()
```

<a id="sym-1613354"></a>

## boost::asio::detail::make_composed_io_executors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 157 · function

```
composed_io_executors<void (Head,Tail...)> boost::asio::detail::make_composed_io_executors(const Head & head,const Tail &...tail)
```

AST · строки 157–160

```
159 Возвращает composed_io_executors<void(Head, Tail...)>(head, tail...)
```

<a id="sym-1613355"></a>

## boost::asio::detail::composed_work::composed_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 170 · function

```
boost::asio::detail::composed_work::composed_work(const executors_type &)
```

AST · строки 170–173

```
171 Инициализирует — : head_(system_executor())
172 Пустое тело функции.
```

<a id="sym-1613356"></a>

## boost::asio::detail::composed_work::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 175 · function

```
void boost::asio::detail::composed_work::reset()
```

Передаёт управление head_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает head_.reset()
```

<a id="sym-1613357"></a>

## boost::asio::detail::composed_work::composed_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 189 · function

```
boost::asio::detail::composed_work::composed_work(const executors_type & ex)
```

AST · строки 189–192

```
190 Инициализирует — : head_(ex.head_)
191 Пустое тело функции.
```

<a id="sym-1613358"></a>

## boost::asio::detail::composed_work::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 194 · function

```
void boost::asio::detail::composed_work::reset()
```

Передаёт управление head_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает head_.reset()
```

<a id="sym-1613359"></a>

## boost::asio::detail::composed_work::composed_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 208 · function

```
boost::asio::detail::composed_work::composed_work(const executors_type & ex)
```

AST · строки 208–212

```
209 Инициализирует — : head_(ex.head_), tail_(ex.tail_)
211 Пустое тело функции.
```

<a id="sym-1613360"></a>

## boost::asio::detail::composed_work::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 214 · function

```
void boost::asio::detail::composed_work::reset()
```

AST · строки 214–218

```
216 Вызывает head_.reset()
217 Вызывает tail_.reset()
```

<a id="sym-1613361"></a>

## boost::asio::detail::get_composed_io_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 227 · function

```
IoObject::executor_type boost::asio::detail::get_composed_io_executor(IoObject & io_object,enable_if_t<!is_executor<IoObject>::value> * =0,enable_if_t<!execution::is_executor<IoObject>::value> * =0)
```

Возвращает результат io_object.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–236

```
235 Возвращает io_object.get_executor()
```

<a id="sym-1613362"></a>

## boost::asio::detail::get_composed_io_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/composed_work.hpp, строка 239 · function

```
const Executor & boost::asio::detail::get_composed_io_executor(const Executor & ex,enable_if_t<is_executor<Executor>::value||execution::is_executor<Executor>::value> * =0)
```

Границы Ctags · строки 239–246

```
245 Возвращает ex
```

<a id="sym-1613363"></a>

## boost::asio::detail::conditionally_enabled_event::conditionally_enabled_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_event.hpp, строка 37 · function

```
boost::asio::detail::conditionally_enabled_event::conditionally_enabled_event()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1613364"></a>

## boost::asio::detail::conditionally_enabled_event::~conditionally_enabled_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_event.hpp, строка 42 · function

```
boost::asio::detail::conditionally_enabled_event::~conditionally_enabled_event()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1613365"></a>

## boost::asio::detail::conditionally_enabled_event::signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_event.hpp, строка 47 · function

```
void boost::asio::detail::conditionally_enabled_event::signal(conditionally_enabled_mutex::scoped_lock & lock)
```

AST · строки 47–51

```
49 Если (lock.mutex_.enabled_)
50   Вызывает event_.signal(lock)
```

<a id="sym-1613366"></a>

## boost::asio::detail::conditionally_enabled_event::signal_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_event.hpp, строка 54 · function

```
void boost::asio::detail::conditionally_enabled_event::signal_all(conditionally_enabled_mutex::scoped_lock & lock)
```

AST · строки 54–58

```
56 Если (lock.mutex_.enabled_)
57   Вызывает event_.signal_all(lock)
```

<a id="sym-1613367"></a>

## boost::asio::detail::conditionally_enabled_event::unlock_and_signal_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_event.hpp, строка 61 · function

```
void boost::asio::detail::conditionally_enabled_event::unlock_and_signal_one(conditionally_enabled_mutex::scoped_lock & lock)
```

AST · строки 61–66

```
64 Если (lock.mutex_.enabled_)
65   Вызывает event_.unlock_and_signal_one(lock)
```

<a id="sym-1613368"></a>

## boost::asio::detail::conditionally_enabled_event::unlock_and_signal_one_for_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_event.hpp, строка 69 · function

```
void boost::asio::detail::conditionally_enabled_event::unlock_and_signal_one_for_destruction(conditionally_enabled_mutex::scoped_lock & lock)
```

AST · строки 69–74

```
72 Если (lock.mutex_.enabled_)
73   Вызывает event_.unlock_and_signal_one(lock)
```

<a id="sym-1613369"></a>

## boost::asio::detail::conditionally_enabled_event::maybe_unlock_and_signal_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_event.hpp, строка 77 · function

```
bool boost::asio::detail::conditionally_enabled_event::maybe_unlock_and_signal_one(conditionally_enabled_mutex::scoped_lock & lock)
```

AST · строки 77–84

```
80 Если (lock.mutex_.enabled_)
81   Возвращает event_.maybe_unlock_and_signal_one(lock)
82 Иначе
83   Возвращает false
```

<a id="sym-1613370"></a>

## boost::asio::detail::conditionally_enabled_event::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_event.hpp, строка 87 · function

```
void boost::asio::detail::conditionally_enabled_event::clear(conditionally_enabled_mutex::scoped_lock & lock)
```

AST · строки 87–91

```
89 Если (lock.mutex_.enabled_)
90   Вызывает event_.clear(lock)
```

<a id="sym-1613371"></a>

## boost::asio::detail::conditionally_enabled_event::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_event.hpp, строка 94 · function

```
void boost::asio::detail::conditionally_enabled_event::wait(conditionally_enabled_mutex::scoped_lock & lock)
```

AST · строки 94–100

```
96 Если (lock.mutex_.enabled_)
97   Вызывает event_.wait(lock)
98 Иначе
99   Вызывает null_event().wait(lock)
```

<a id="sym-1613372"></a>

## boost::asio::detail::conditionally_enabled_event::wait_for_usec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_event.hpp, строка 103 · function

```
bool boost::asio::detail::conditionally_enabled_event::wait_for_usec(conditionally_enabled_mutex::scoped_lock & lock,long usec)
```

AST · строки 103–110

```
106 Если (lock.mutex_.enabled_)
107   Возвращает event_.wait_for_usec(lock, usec)
108 Иначе
109   Возвращает null_event().wait_for_usec(lock, usec)
```

<a id="sym-1613373"></a>

## boost::asio::detail::conditionally_enabled_mutex::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_mutex.hpp, строка 43 · function

```
boost::asio::detail::conditionally_enabled_mutex::scoped_lock::scoped_lock(conditionally_enabled_mutex & m,adopt_lock_t)
```

AST · строки 43–47

```
44 Инициализирует — : mutex_(m), locked_(m.enabled_)
46 Пустое тело функции.
```

<a id="sym-1613374"></a>

## boost::asio::detail::conditionally_enabled_mutex::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_mutex.hpp, строка 50 · function

```
boost::asio::detail::conditionally_enabled_mutex::scoped_lock::scoped_lock(conditionally_enabled_mutex & m)
```

AST · строки 50–60

```
51 Инициализирует — : mutex_(m)
53 Если (m.enabled_)
55   Вызывает mutex_.mutex_.lock()
56   Записывает в locked_ значение true
58 Иначе
59   Записывает в locked_ значение false
```

<a id="sym-1613375"></a>

## boost::asio::detail::conditionally_enabled_mutex::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_mutex.hpp, строка 63 · function

```
boost::asio::detail::conditionally_enabled_mutex::scoped_lock::~scoped_lock()
```

AST · строки 63–67

```
65 Если (locked_)
66   Вызывает mutex_.mutex_.unlock()
```

<a id="sym-1613376"></a>

## boost::asio::detail::conditionally_enabled_mutex::scoped_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_mutex.hpp, строка 70 · function

```
void boost::asio::detail::conditionally_enabled_mutex::scoped_lock::lock()
```

AST · строки 70–85

```
72 Если (mutex_.enabled_ && !locked_)
74   Цикл — for (int n = mutex_.spin_count_; n != 0; n -= (n > 0) ? 1 : 0)
76     Если (mutex_.mutex_.try_lock())
78       Записывает в locked_ значение true
79       Завершает вызов без значения
82   Вызывает mutex_.mutex_.lock()
83   Записывает в locked_ значение true
```

<a id="sym-1613377"></a>

## boost::asio::detail::conditionally_enabled_mutex::scoped_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_mutex.hpp, строка 88 · function

```
void boost::asio::detail::conditionally_enabled_mutex::scoped_lock::unlock()
```

AST · строки 88–95

```
90 Если (locked_)
92   Вызывает mutex_.unlock()
93   Записывает в locked_ значение false
```

<a id="sym-1613378"></a>

## boost::asio::detail::conditionally_enabled_mutex::scoped_lock::locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_mutex.hpp, строка 98 · function

```
bool boost::asio::detail::conditionally_enabled_mutex::scoped_lock::locked() const
```

AST · строки 98–101

```
100 Возвращает locked_
```

<a id="sym-1613379"></a>

## boost::asio::detail::conditionally_enabled_mutex::scoped_lock::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_mutex.hpp, строка 104 · function

```
boost::asio::detail::mutex & boost::asio::detail::conditionally_enabled_mutex::scoped_lock::mutex()
```

Границы Ctags · строки 104–107

```
106 Возвращает mutex_.mutex_
```

<a id="sym-1613380"></a>

## boost::asio::detail::conditionally_enabled_mutex::conditionally_enabled_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_mutex.hpp, строка 116 · function

```
boost::asio::detail::conditionally_enabled_mutex::conditionally_enabled_mutex(bool enabled,int spin_count=0)
```

AST · строки 116–120

```
117 Инициализирует — : spin_count_(spin_count), enabled_(enabled)
119 Пустое тело функции.
```

<a id="sym-1613381"></a>

## boost::asio::detail::conditionally_enabled_mutex::~conditionally_enabled_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_mutex.hpp, строка 123 · function

```
boost::asio::detail::conditionally_enabled_mutex::~conditionally_enabled_mutex()
```

AST · строки 123–125

```
124 Пустое тело функции.
```

<a id="sym-1613382"></a>

## boost::asio::detail::conditionally_enabled_mutex::enabled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_mutex.hpp, строка 128 · function

```
bool boost::asio::detail::conditionally_enabled_mutex::enabled() const
```

AST · строки 128–131

```
130 Возвращает enabled_
```

<a id="sym-1613383"></a>

## boost::asio::detail::conditionally_enabled_mutex::spin_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_mutex.hpp, строка 134 · function

```
int boost::asio::detail::conditionally_enabled_mutex::spin_count() const
```

AST · строки 134–137

```
136 Возвращает spin_count_
```

<a id="sym-1613384"></a>

## boost::asio::detail::conditionally_enabled_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_mutex.hpp, строка 140 · function

```
void boost::asio::detail::conditionally_enabled_mutex::lock()
```

AST · строки 140–149

```
142 Если (enabled_)
144   Цикл — for (int n = spin_count_; n != 0; n -= (n > 0) ? 1 : 0)
145     Если (mutex_.try_lock())
146       Завершает вызов без значения
147   Вызывает mutex_.lock()
```

<a id="sym-1613385"></a>

## boost::asio::detail::conditionally_enabled_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/conditionally_enabled_mutex.hpp, строка 152 · function

```
void boost::asio::detail::conditionally_enabled_mutex::unlock()
```

AST · строки 152–156

```
154 Если (enabled_)
155   Вызывает mutex_.unlock()
```

<a id="sym-1613386"></a>

## boost::asio::detail::prepared_buffers::prepared_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 59 · function

```
boost::asio::detail::prepared_buffers::prepared_buffers()
```

AST · строки 59–59

```
59 Инициализирует — : count(0)
59 Пустое тело функции.
```

<a id="sym-1613387"></a>

## boost::asio::detail::prepared_buffers::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 60 · function

```
const_iterator boost::asio::detail::prepared_buffers::begin() const
```

AST · строки 60–60

```
60 Возвращает elems
```

<a id="sym-1613388"></a>

## boost::asio::detail::prepared_buffers::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 61 · function

```
const_iterator boost::asio::detail::prepared_buffers::end() const
```

AST · строки 61–61

```
61 Возвращает elems + count
```

<a id="sym-1613389"></a>

## boost::asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 76 · function

```
boost::asio::detail::consuming_buffers::consuming_buffers(const Buffers & buffers)
```

AST · строки 76–84

```
77 Инициализирует — : buffers_(buffers), total_consumed_(0), next_elem_(0), next_elem_offset_(0)
82 Объявляет — using boost::asio::buffer_size;
83 Записывает в total_size_ значение buffer_size(buffers)
```

<a id="sym-1613390"></a>

## boost::asio::detail::consuming_buffers::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 87 · function

```
bool boost::asio::detail::consuming_buffers::empty() const
```

Результат определяет оператор >= для левого операнда total_consumed_ и правого операнда total_size_.

AST · строки 87–90

```
89 Возвращает total_consumed_ >= total_size_
```

<a id="sym-1613391"></a>

## boost::asio::detail::consuming_buffers::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 93 · function

```
prepared_buffers_type boost::asio::detail::consuming_buffers::prepare(std::size_t max_size)
```

AST · строки 93–114

```
95 Объявляет — prepared_buffers_type result;
97 Объявляет — Buffer_Iterator next = boost::asio::buffer_sequence_begin(buffers_);
98 Объявляет — Buffer_Iterator end = boost::asio::buffer_sequence_end(buffers_);
100 Вызывает std::advance(next, next_elem_)
101 Объявляет — std::size_t elem_offset = next_elem_offset_;
102 Цикл с условием — while (next != end && max_size > 0 && (result.count) < result.max_buffers)
104   Объявляет — Buffer next_buf = Buffer(*next) + elem_offset;
105   Записывает в result.elems[result.count] значение boost::asio::buffer(next_buf, max_size)
106   Обновляет max_size операцией -= с result.elems[result.count].size()
107   Записывает в elem_offset значение 0
108   Если (result.elems[result.count].size() > 0)
109     Операция — ++result.count
110   Операция — ++next
113 Возвращает result
```

<a id="sym-1613392"></a>

## boost::asio::detail::consuming_buffers::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 117 · function

```
void boost::asio::detail::consuming_buffers::consume(std::size_t size)
```

AST · строки 117–141

```
119 Обновляет total_consumed_ операцией += с size
121 Объявляет — Buffer_Iterator next = boost::asio::buffer_sequence_begin(buffers_);
122 Объявляет — Buffer_Iterator end = boost::asio::buffer_sequence_end(buffers_);
124 Вызывает std::advance(next, next_elem_)
125 Цикл с условием — while (next != end && size > 0)
127   Объявляет — Buffer next_buf = Buffer(*next) + next_elem_offset_;
128   Если (size < next_buf.size())
130     Обновляет next_elem_offset_ операцией += с size
131     Записывает в size значение 0
133   Иначе
135     Обновляет size операцией -= с next_buf.size()
136     Записывает в next_elem_offset_ значение 0
137     Операция — ++next_elem_
138     Операция — ++next
```

<a id="sym-1613393"></a>

## boost::asio::detail::consuming_buffers::total_consumed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 144 · function

```
std::size_t boost::asio::detail::consuming_buffers::total_consumed() const
```

AST · строки 144–147

```
146 Возвращает total_consumed_
```

<a id="sym-1613394"></a>

## boost::asio::detail::consuming_single_buffer::consuming_single_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 164 · function

```
boost::asio::detail::consuming_single_buffer::consuming_single_buffer(const Buffer1 & buffer)
```

AST · строки 164–168

```
165 Инициализирует — : buffer_(buffer), total_consumed_(0)
167 Пустое тело функции.
```

<a id="sym-1613395"></a>

## boost::asio::detail::consuming_single_buffer::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 171 · function

```
bool boost::asio::detail::consuming_single_buffer::empty() const
```

AST · строки 171–174

```
173 Возвращает total_consumed_ >= buffer_.size()
```

<a id="sym-1613396"></a>

## boost::asio::detail::consuming_single_buffer::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 177 · function

```
Buffer boost::asio::detail::consuming_single_buffer::prepare(std::size_t max_size)
```

Возвращает результат boost::asio::buffer с аргументами buffer_ + total_consumed_, max_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает boost::asio::buffer(buffer_ + total_consumed_, max_size)
```

<a id="sym-1613397"></a>

## boost::asio::detail::consuming_single_buffer::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 183 · function

```
void boost::asio::detail::consuming_single_buffer::consume(std::size_t size)
```

AST · строки 183–186

```
185 Обновляет total_consumed_ операцией += с size
```

<a id="sym-1613398"></a>

## boost::asio::detail::consuming_single_buffer::total_consumed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 189 · function

```
std::size_t boost::asio::detail::consuming_single_buffer::total_consumed() const
```

AST · строки 189–192

```
191 Возвращает total_consumed_
```

<a id="sym-1613399"></a>

## boost::asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 204 · function

```
boost::asio::detail::consuming_buffers::consuming_buffers(const mutable_buffer & buffer)
```

AST · строки 204–207

```
205 Инициализирует — : consuming_single_buffer<mutable_buffer>(buffer)
206 Пустое тело функции.
```

<a id="sym-1613400"></a>

## boost::asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 215 · function

```
boost::asio::detail::consuming_buffers::consuming_buffers(const mutable_buffer & buffer)
```

AST · строки 215–218

```
216 Инициализирует — : consuming_single_buffer<const_buffer>(buffer)
217 Пустое тело функции.
```

<a id="sym-1613401"></a>

## boost::asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 226 · function

```
boost::asio::detail::consuming_buffers::consuming_buffers(const const_buffer & buffer)
```

AST · строки 226–229

```
227 Инициализирует — : consuming_single_buffer<const_buffer>(buffer)
228 Пустое тело функции.
```

<a id="sym-1613402"></a>

## boost::asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 238 · function

```
boost::asio::detail::consuming_buffers::consuming_buffers(const mutable_registered_buffer & buffer)
```

AST · строки 238–241

```
239 Инициализирует — : consuming_single_buffer<mutable_registered_buffer>(buffer)
240 Пустое тело функции.
```

<a id="sym-1613403"></a>

## boost::asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 250 · function

```
boost::asio::detail::consuming_buffers::consuming_buffers(const mutable_registered_buffer & buffer)
```

AST · строки 250–253

```
251 Инициализирует — : consuming_single_buffer<mutable_registered_buffer>(buffer)
252 Пустое тело функции.
```

<a id="sym-1613404"></a>

## boost::asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 262 · function

```
boost::asio::detail::consuming_buffers::consuming_buffers(const const_registered_buffer & buffer)
```

AST · строки 262–265

```
263 Инициализирует — : consuming_single_buffer<const_registered_buffer>(buffer)
264 Пустое тело функции.
```

<a id="sym-1613405"></a>

## boost::asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 274 · function

```
boost::asio::detail::consuming_buffers::consuming_buffers(const boost::array<Elem,2> & buffers)
```

AST · строки 274–278

```
275 Инициализирует — : buffers_(buffers), total_consumed_(0)
277 Пустое тело функции.
```

<a id="sym-1613406"></a>

## boost::asio::detail::consuming_buffers::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 281 · function

```
bool boost::asio::detail::consuming_buffers::empty() const
```

AST · строки 281–285

```
283 Возвращает total_consumed_ >= Buffer(buffers_[0]).size() + Buffer(buffers_[1]).size()
```

<a id="sym-1613407"></a>

## boost::asio::detail::consuming_buffers::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 288 · function

```
boost::array<Buffer,2> boost::asio::detail::consuming_buffers::prepare(std::size_t max_size)
```

AST · строки 288–299

```
290 Объявляет — boost::array<Buffer, 2> result = {{ Buffer(buffers_[0]), Buffer(buffers_[1]) }};
292 Объявляет — std::size_t buffer0_size = result[0].size();
293 Записывает в result[0] значение boost::asio::buffer(result[0] + total_consumed_, max_size)
294 Записывает в result[1] значение boost::asio::buffer( result[1] + (total_consumed_ < buffer0_size ? 0 : total_consumed_ - buffer0_size), max_size - result[0].size())
298 Возвращает result
```

<a id="sym-1613408"></a>

## boost::asio::detail::consuming_buffers::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 302 · function

```
void boost::asio::detail::consuming_buffers::consume(std::size_t size)
```

AST · строки 302–305

```
304 Обновляет total_consumed_ операцией += с size
```

<a id="sym-1613409"></a>

## boost::asio::detail::consuming_buffers::total_consumed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 308 · function

```
std::size_t boost::asio::detail::consuming_buffers::total_consumed() const
```

AST · строки 308–311

```
310 Возвращает total_consumed_
```

<a id="sym-1613410"></a>

## boost::asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 324 · function

```
boost::asio::detail::consuming_buffers::consuming_buffers(const std::array<Elem,2> & buffers)
```

AST · строки 324–328

```
325 Инициализирует — : buffers_(buffers), total_consumed_(0)
327 Пустое тело функции.
```

<a id="sym-1613411"></a>

## boost::asio::detail::consuming_buffers::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 331 · function

```
bool boost::asio::detail::consuming_buffers::empty() const
```

AST · строки 331–335

```
333 Возвращает total_consumed_ >= Buffer(buffers_[0]).size() + Buffer(buffers_[1]).size()
```

<a id="sym-1613412"></a>

## boost::asio::detail::consuming_buffers::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 338 · function

```
std::array<Buffer,2> boost::asio::detail::consuming_buffers::prepare(std::size_t max_size)
```

AST · строки 338–349

```
340 Объявляет — std::array<Buffer, 2> result = {{ Buffer(buffers_[0]), Buffer(buffers_[1]) }};
342 Объявляет — std::size_t buffer0_size = result[0].size();
343 Записывает в result[0] значение boost::asio::buffer(result[0] + total_consumed_, max_size)
344 Записывает в result[1] значение boost::asio::buffer( result[1] + (total_consumed_ < buffer0_size ? 0 : total_consumed_ - buffer0_size), max_size - result[0].size())
348 Возвращает result
```

<a id="sym-1613413"></a>

## boost::asio::detail::consuming_buffers::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 352 · function

```
void boost::asio::detail::consuming_buffers::consume(std::size_t size)
```

AST · строки 352–355

```
354 Обновляет total_consumed_ операцией += с size
```

<a id="sym-1613414"></a>

## boost::asio::detail::consuming_buffers::total_consumed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 358 · function

```
std::size_t boost::asio::detail::consuming_buffers::total_consumed() const
```

AST · строки 358–361

```
360 Возвращает total_consumed_
```

<a id="sym-1613415"></a>

## boost::asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 375 · function

```
boost::asio::detail::consuming_buffers::consuming_buffers(const null_buffers &)
```

AST · строки 375–378

```
376 Пустое тело функции.
```

<a id="sym-1613416"></a>

## boost::asio::detail::consuming_buffers::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 380 · function

```
bool boost::asio::detail::consuming_buffers::empty()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 380–383

```
382 Возвращает false
```

<a id="sym-1613417"></a>

## boost::asio::detail::consuming_buffers::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 385 · function

```
null_buffers boost::asio::detail::consuming_buffers::prepare(std::size_t)
```

Возвращает результат null_buffers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 385–388

```
387 Возвращает null_buffers()
```

<a id="sym-1613418"></a>

## boost::asio::detail::consuming_buffers::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 390 · function

```
void boost::asio::detail::consuming_buffers::consume(std::size_t)
```

AST · строки 390–393

```
391 Пустое тело функции.
```

<a id="sym-1613419"></a>

## boost::asio::detail::consuming_buffers::total_consumed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/consuming_buffers.hpp, строка 395 · function

```
std::size_t boost::asio::detail::consuming_buffers::total_consumed() const
```

AST · строки 395–398

```
397 Возвращает 0
```

<a id="sym-1613420"></a>

## boost::asio::detail::deadline_timer_service::deadline_timer_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 69 · function

```
boost::asio::detail::deadline_timer_service::deadline_timer_service(execution_context & context)
```

AST · строки 69–76

```
70 Инициализирует — : execution_context_service_base< deadline_timer_service<Time_Traits>>(context), scheduler_(boost::asio::use_service<timer_scheduler>(context))
74 Вызывает scheduler_.init_task()
75 Вызывает scheduler_.add_timer_queue(timer_queue_)
```

<a id="sym-1613421"></a>

## boost::asio::detail::deadline_timer_service::~deadline_timer_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 79 · function

```
boost::asio::detail::deadline_timer_service::~deadline_timer_service()
```

Передаёт управление scheduler_.remove_timer_queue с аргументами timer_queue_. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает scheduler_.remove_timer_queue(timer_queue_)
```

<a id="sym-1613422"></a>

## boost::asio::detail::deadline_timer_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 85 · function

```
void boost::asio::detail::deadline_timer_service::shutdown()
```

AST · строки 85–87

```
86 Пустое тело функции.
```

<a id="sym-1613423"></a>

## boost::asio::detail::deadline_timer_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 90 · function

```
void boost::asio::detail::deadline_timer_service::construct(implementation_type & impl)
```

AST · строки 90–94

```
92 Записывает в impl.expiry значение time_type()
93 Записывает в impl.might_have_pending_waits значение false
```

<a id="sym-1613424"></a>

## boost::asio::detail::deadline_timer_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 97 · function

```
void boost::asio::detail::deadline_timer_service::destroy(implementation_type & impl)
```

AST · строки 97–101

```
99 Объявляет — boost::system::error_code ec;
100 Вызывает cancel(impl, ec)
```

<a id="sym-1613425"></a>

## boost::asio::detail::deadline_timer_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 104 · function

```
void boost::asio::detail::deadline_timer_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

AST · строки 104–118

```
107 Если (other_impl.might_have_pending_waits)
109   Вызывает scheduler_.move_timer(timer_queue_, impl.timer_data, other_impl.timer_data)
113 Записывает в impl.expiry значение other_impl.expiry
114 Записывает в other_impl.expiry значение time_type()
116 Записывает в impl.might_have_pending_waits значение other_impl.might_have_pending_waits
117 Записывает в other_impl.might_have_pending_waits значение false
```

<a id="sym-1613426"></a>

## boost::asio::detail::deadline_timer_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 121 · function

```
void boost::asio::detail::deadline_timer_service::move_assign(implementation_type & impl,deadline_timer_service & other_service,implementation_type & other_impl)
```

AST · строки 121–137

```
125 Если (this != &other_service)
126   Если (impl.might_have_pending_waits)
127     Вызывает scheduler_.cancel_timer(timer_queue_, impl.timer_data)
129 Вызывает other_service.scheduler_.move_timer(other_service.timer_queue_, impl.timer_data, other_impl.timer_data)
132 Записывает в impl.expiry значение other_impl.expiry
133 Записывает в other_impl.expiry значение time_type()
135 Записывает в impl.might_have_pending_waits значение other_impl.might_have_pending_waits
136 Записывает в other_impl.might_have_pending_waits значение false
```

<a id="sym-1613427"></a>

## boost::asio::detail::deadline_timer_service::converting_move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 140 · function

```
void boost::asio::detail::deadline_timer_service::converting_move_construct(implementation_type & impl,deadline_timer_service &,implementation_type & other_impl)
```

Передаёт управление move_construct с аргументами impl, other_impl. Сам вызов записан как отдельная инструкция.

AST · строки 140–144

```
143 Вызывает move_construct(impl, other_impl)
```

<a id="sym-1613428"></a>

## boost::asio::detail::deadline_timer_service::converting_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 147 · function

```
void boost::asio::detail::deadline_timer_service::converting_move_assign(implementation_type & impl,deadline_timer_service & other_service,implementation_type & other_impl)
```

Передаёт управление move_assign с аргументами impl, other_service, other_impl. Сам вызов записан как отдельная инструкция.

AST · строки 147–152

```
151 Вызывает move_assign(impl, other_service, other_impl)
```

<a id="sym-1613429"></a>

## boost::asio::detail::deadline_timer_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 155 · function

```
std::size_t boost::asio::detail::deadline_timer_service::cancel(implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 155–170

```
157 Если (!impl.might_have_pending_waits)
159   Записывает в ec значение boost::system::error_code()
160   Возвращает 0
163 Вызывает BOOST_ASIO_HANDLER_OPERATION((scheduler_.context(), "deadline_timer", &impl, 0, "cancel"))
166 Объявляет — std::size_t count = scheduler_.cancel_timer(timer_queue_, impl.timer_data);
167 Записывает в impl.might_have_pending_waits значение false
168 Записывает в ec значение boost::system::error_code()
169 Возвращает count
```

<a id="sym-1613430"></a>

## boost::asio::detail::deadline_timer_service::cancel_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 173 · function

```
std::size_t boost::asio::detail::deadline_timer_service::cancel_one(implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 173–191

```
176 Если (!impl.might_have_pending_waits)
178   Записывает в ec значение boost::system::error_code()
179   Возвращает 0
182 Вызывает BOOST_ASIO_HANDLER_OPERATION((scheduler_.context(), "deadline_timer", &impl, 0, "cancel_one"))
185 Объявляет — std::size_t count = scheduler_.cancel_timer( timer_queue_, impl.timer_data, 1);
187 Если (count == 0)
188   Записывает в impl.might_have_pending_waits значение false
189 Записывает в ec значение boost::system::error_code()
190 Возвращает count
```

<a id="sym-1613431"></a>

## boost::asio::detail::deadline_timer_service::expiry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 194 · function

```
time_type boost::asio::detail::deadline_timer_service::expiry(const implementation_type & impl) const
```

AST · строки 194–197

```
196 Возвращает impl.expiry
```

<a id="sym-1613432"></a>

## boost::asio::detail::deadline_timer_service::expires_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 200 · function

```
time_type boost::asio::detail::deadline_timer_service::expires_at(const implementation_type & impl) const
```

AST · строки 200–203

```
202 Возвращает impl.expiry
```

<a id="sym-1613433"></a>

## boost::asio::detail::deadline_timer_service::expires_from_now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 206 · function

```
duration_type boost::asio::detail::deadline_timer_service::expires_from_now(const implementation_type & impl) const
```

AST · строки 206–209

```
208 Возвращает Time_Traits::subtract(this->expiry(impl), Time_Traits::now())
```

<a id="sym-1613434"></a>

## boost::asio::detail::deadline_timer_service::expires_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 212 · function

```
std::size_t boost::asio::detail::deadline_timer_service::expires_at(implementation_type & impl,const time_type & expiry_time,boost::system::error_code & ec)
```

AST · строки 212–219

```
215 Объявляет — std::size_t count = cancel(impl, ec);
216 Записывает в impl.expiry значение expiry_time
217 Записывает в ec значение boost::system::error_code()
218 Возвращает count
```

<a id="sym-1613435"></a>

## boost::asio::detail::deadline_timer_service::expires_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 222 · function

```
std::size_t boost::asio::detail::deadline_timer_service::expires_after(implementation_type & impl,const duration_type & expiry_time,boost::system::error_code & ec)
```

AST · строки 222–227

```
225 Возвращает expires_at(impl, Time_Traits::add(Time_Traits::now(), expiry_time), ec)
```

<a id="sym-1613436"></a>

## boost::asio::detail::deadline_timer_service::expires_from_now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 230 · function

```
std::size_t boost::asio::detail::deadline_timer_service::expires_from_now(implementation_type & impl,const duration_type & expiry_time,boost::system::error_code & ec)
```

AST · строки 230–235

```
233 Возвращает expires_at(impl, Time_Traits::add(Time_Traits::now(), expiry_time), ec)
```

<a id="sym-1613437"></a>

## boost::asio::detail::deadline_timer_service::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 238 · function

```
void boost::asio::detail::deadline_timer_service::wait(implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 238–248

```
240 Объявляет — time_type now = Time_Traits::now();
241 Записывает в ec значение boost::system::error_code()
242 Цикл с условием — while (Time_Traits::less_than(now, impl.expiry) && !ec)
244   Вызывает this->do_wait(Time_Traits::to_posix_duration( Time_Traits::subtract(impl.expiry, now)), ec)
246   Записывает в now значение Time_Traits::now()
```

<a id="sym-1613438"></a>

## boost::asio::detail::deadline_timer_service::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 252 · function

```
void boost::asio::detail::deadline_timer_service::async_wait(implementation_type & impl,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 252–278

```
255 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
259 Операция — typedef wait_handler<Handler, IoExecutor> op;
260 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
262 Записывает в p.p значение new (p.v) op(handler, io_ex)
265 Если (slot.is_connected())
267   Записывает в p.p->cancellation_key_ значение &slot.template emplace<op_cancellation>(this, &impl.timer_data)
271 Записывает в impl.might_have_pending_waits значение true
273 Вызывает BOOST_ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "deadline_timer", &impl, 0, "async_wait"))
276 Вызывает scheduler_.schedule_timer(timer_queue_, impl.expiry, impl.timer_data, p.p)
277 Записывает в p.v значение p.p = 0
```

<a id="sym-1613439"></a>

## boost::asio::detail::deadline_timer_service::do_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 285 · function

```
void boost::asio::detail::deadline_timer_service::do_wait(const Duration & timeout,boost::system::error_code & ec)
```

AST · строки 285–298

```
287 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_RUNTIME)
288   Вызывает std::this_thread::sleep_for( std::chrono::seconds(timeout.total_seconds()) + std::chrono::microseconds(timeout.total_microseconds()))
291   Записывает в ec значение boost::system::error_code()
292   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS_RUNTIME)
293     Объявляет — ::timeval tv;
294     Записывает в tv.tv_sec значение timeout.total_seconds()
295     Записывает в tv.tv_usec значение timeout.total_microseconds() % 1000000
296     Вызывает socket_ops::select(0, 0, 0, 0, &tv, ec)
```

<a id="sym-1613440"></a>

## boost::asio::detail::deadline_timer_service::op_cancellation::op_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 304 · function

```
boost::asio::detail::deadline_timer_service::op_cancellation::op_cancellation(deadline_timer_service * s,typename timer_queue<Time_Traits>::per_timer_data * p)
```

AST · строки 304–309

```
306 Инициализирует — : service_(s), timer_data_(p)
308 Пустое тело функции.
```

<a id="sym-1613441"></a>

## boost::asio::detail::deadline_timer_service::op_cancellation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/deadline_timer_service.hpp, строка 311 · function

```
void boost::asio::detail::deadline_timer_service::op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 311–321

```
313 Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
318   Вызывает service_->scheduler_.cancel_timer_by_key( service_->timer_queue_, timer_data_, this)
```

<a id="sym-1613442"></a>

## boost::asio::detail::descriptor_ops::get_last_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 55 · function

```
void boost::asio::detail::descriptor_ops::get_last_error(boost::system::error_code & ec,bool is_error_condition)
```

AST · строки 55–67

```
58 Если (!is_error_condition)
60   Вызывает boost::asio::error::clear(ec)
62 Иначе
64   Записывает в ec значение boost::system::error_code(errno, boost::asio::error::get_system_category())
```

<a id="sym-1613443"></a>

## boost::asio::detail::descriptor_ops::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 69 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::descriptor_ops::open(const char * path,int flags,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613444"></a>

## boost::asio::detail::descriptor_ops::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 72 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::descriptor_ops::open(const char * path,int flags,unsigned mode,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613445"></a>

## boost::asio::detail::descriptor_ops::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 75 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::descriptor_ops::close(int d,state_type & state,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613446"></a>

## boost::asio::detail::descriptor_ops::set_user_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 78 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::descriptor_ops::set_user_non_blocking(int d,state_type & state,bool value,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613447"></a>

## boost::asio::detail::descriptor_ops::set_internal_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 81 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::descriptor_ops::set_internal_non_blocking(int d,state_type & state,bool value,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613448"></a>

## boost::asio::detail::descriptor_ops::sync_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 86 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::descriptor_ops::sync_read(int d,state_type state,buf * bufs,std::size_t count,bool all_empty,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613449"></a>

## boost::asio::detail::descriptor_ops::sync_read1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 89 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::descriptor_ops::sync_read1(int d,state_type state,void * data,std::size_t size,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613450"></a>

## boost::asio::detail::descriptor_ops::non_blocking_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 92 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::descriptor_ops::non_blocking_read(int d,buf * bufs,std::size_t count,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613451"></a>

## boost::asio::detail::descriptor_ops::non_blocking_read1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 95 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::descriptor_ops::non_blocking_read1(int d,void * data,std::size_t size,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613452"></a>

## boost::asio::detail::descriptor_ops::sync_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 98 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::descriptor_ops::sync_write(int d,state_type state,const buf * bufs,std::size_t count,bool all_empty,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613453"></a>

## boost::asio::detail::descriptor_ops::sync_write1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 102 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::descriptor_ops::sync_write1(int d,state_type state,const void * data,std::size_t size,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613454"></a>

## boost::asio::detail::descriptor_ops::non_blocking_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 105 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::descriptor_ops::non_blocking_write(int d,const buf * bufs,std::size_t count,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613455"></a>

## boost::asio::detail::descriptor_ops::non_blocking_write1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 109 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::descriptor_ops::non_blocking_write1(int d,const void * data,std::size_t size,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613456"></a>

## boost::asio::detail::descriptor_ops::sync_read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 115 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::descriptor_ops::sync_read_at(int d,state_type state,uint64_t offset,buf * bufs,std::size_t count,bool all_empty,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613457"></a>

## boost::asio::detail::descriptor_ops::sync_read_at1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 119 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::descriptor_ops::sync_read_at1(int d,state_type state,uint64_t offset,void * data,std::size_t size,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613458"></a>

## boost::asio::detail::descriptor_ops::non_blocking_read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 123 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::descriptor_ops::non_blocking_read_at(int d,uint64_t offset,buf * bufs,std::size_t count,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613459"></a>

## boost::asio::detail::descriptor_ops::non_blocking_read_at1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 127 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::descriptor_ops::non_blocking_read_at1(int d,uint64_t offset,void * data,std::size_t size,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613460"></a>

## boost::asio::detail::descriptor_ops::sync_write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 131 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::descriptor_ops::sync_write_at(int d,state_type state,uint64_t offset,const buf * bufs,std::size_t count,bool all_empty,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613461"></a>

## boost::asio::detail::descriptor_ops::sync_write_at1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 135 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::descriptor_ops::sync_write_at1(int d,state_type state,uint64_t offset,const void * data,std::size_t size,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613462"></a>

## boost::asio::detail::descriptor_ops::non_blocking_write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 139 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::descriptor_ops::non_blocking_write_at(int d,uint64_t offset,const buf * bufs,std::size_t count,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613463"></a>

## boost::asio::detail::descriptor_ops::non_blocking_write_at1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 143 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::descriptor_ops::non_blocking_write_at1(int d,uint64_t offset,const void * data,std::size_t size,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613464"></a>

## boost::asio::detail::descriptor_ops::ioctl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 149 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::descriptor_ops::ioctl(int d,state_type & state,long cmd,ioctl_arg_type * arg,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613465"></a>

## boost::asio::detail::descriptor_ops::fcntl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 152 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::descriptor_ops::fcntl(int d,int cmd,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613466"></a>

## boost::asio::detail::descriptor_ops::fcntl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 154 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::descriptor_ops::fcntl(int d,int cmd,long arg,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613467"></a>

## boost::asio::detail::descriptor_ops::poll_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 157 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::descriptor_ops::poll_read(int d,state_type state,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613468"></a>

## boost::asio::detail::descriptor_ops::poll_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 160 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::descriptor_ops::poll_write(int d,state_type state,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613469"></a>

## boost::asio::detail::descriptor_ops::poll_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_ops.hpp, строка 163 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::descriptor_ops::poll_error(int d,state_type state,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613470"></a>

## boost::asio::detail::descriptor_read_op_base::descriptor_read_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_read_op.hpp, строка 41 · function

```
boost::asio::detail::descriptor_read_op_base::descriptor_read_op_base(const boost::system::error_code & success_ec,int descriptor,const MutableBufferSequence & buffers,func_type complete_func)
```

AST · строки 41–49

```
44 Инициализирует — : reactor_op(success_ec, &descriptor_read_op_base::do_perform, complete_func), descriptor_(descriptor), buffers_(buffers)
48 Пустое тело функции.
```

<a id="sym-1613471"></a>

## boost::asio::detail::descriptor_read_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_read_op.hpp, строка 51 · function

```
status boost::asio::detail::descriptor_read_op_base::do_perform(reactor_op * base)
```

AST · строки 51–79

```
53 Вызывает BOOST_ASIO_ASSUME(base != 0)
54 Объявляет — descriptor_read_op_base* o(static_cast<descriptor_read_op_base*>(base));
56 Операция — typedef buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs_type;
59 Объявляет — status result;
60 Если (bufs_type::is_single_buffer)
62   Записывает в result значение descriptor_ops::non_blocking_read1(o->descriptor_, bufs_type::first(o->buffers_).data(), bufs_type::first(o->buffers_).size(), o->ec_, o->bytes_transferred_) ? done : not_done
67 Иначе
69   Объявляет — bufs_type bufs(o->buffers_);
70   Записывает в result значение descriptor_ops::non_blocking_read(o->descriptor_, bufs.buffers(), bufs.count(), o->ec_, o->bytes_transferred_) ? done : not_done
75 Вызывает BOOST_ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_read", o->ec_, o->bytes_transferred_))
78 Возвращает result
```

<a id="sym-1613472"></a>

## boost::asio::detail::descriptor_read_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_read_op.hpp, строка 94 · prototype

```
boost::asio::detail::descriptor_read_op::BOOST_ASIO_DEFINE_HANDLER_PTR(descriptor_read_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1613473"></a>

## boost::asio::detail::descriptor_read_op::descriptor_read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_read_op.hpp, строка 96 · function

```
boost::asio::detail::descriptor_read_op::descriptor_read_op(const boost::system::error_code & success_ec,int descriptor,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 96–104

```
99 Инициализирует — : descriptor_read_op_base<MutableBufferSequence>(success_ec, descriptor, buffers, &descriptor_read_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
103 Пустое тело функции.
```

<a id="sym-1613474"></a>

## boost::asio::detail::descriptor_read_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_read_op.hpp, строка 106 · function

```
void boost::asio::detail::descriptor_read_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 106–143

```
111 Вызывает BOOST_ASIO_ASSUME(base != 0)
112 Объявляет — descriptor_read_op* o(static_cast<descriptor_read_op*>(base));
113 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
115 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
118 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
122 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
130 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
132 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
133 Вызывает p.reset()
136 Если (owner)
138   Объявляет — fenced_block b(fenced_block::half);
139   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
140   Вызывает w.complete(handler, handler.handler_)
141   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1613475"></a>

## boost::asio::detail::descriptor_read_op::do_immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_read_op.hpp, строка 145 · function

```
void boost::asio::detail::descriptor_read_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 145–175

```
148 Вызывает BOOST_ASIO_ASSUME(base != 0)
149 Объявляет — descriptor_read_op* o(static_cast<descriptor_read_op*>(base));
150 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
152 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
155 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
159 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
167 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
169 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
170 Вызывает p.reset()
172 Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
173 Вызывает w.complete(handler, handler.handler_, io_ex)
174 Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1613476"></a>

## boost::asio::detail::descriptor_write_op_base::descriptor_write_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_write_op.hpp, строка 40 · function

```
boost::asio::detail::descriptor_write_op_base::descriptor_write_op_base(const boost::system::error_code & success_ec,int descriptor,const ConstBufferSequence & buffers,func_type complete_func)
```

AST · строки 40–48

```
43 Инициализирует — : reactor_op(success_ec, &descriptor_write_op_base::do_perform, complete_func), descriptor_(descriptor), buffers_(buffers)
47 Пустое тело функции.
```

<a id="sym-1613477"></a>

## boost::asio::detail::descriptor_write_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_write_op.hpp, строка 50 · function

```
status boost::asio::detail::descriptor_write_op_base::do_perform(reactor_op * base)
```

AST · строки 50–78

```
52 Вызывает BOOST_ASIO_ASSUME(base != 0)
53 Объявляет — descriptor_write_op_base* o(static_cast<descriptor_write_op_base*>(base));
55 Операция — typedef buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence> bufs_type;
58 Объявляет — status result;
59 Если (bufs_type::is_single_buffer)
61   Записывает в result значение descriptor_ops::non_blocking_write1(o->descriptor_, bufs_type::first(o->buffers_).data(), bufs_type::first(o->buffers_).size(), o->ec_, o->bytes_transferred_) ? done : not_done
66 Иначе
68   Объявляет — bufs_type bufs(o->buffers_);
69   Записывает в result значение descriptor_ops::non_blocking_write(o->descriptor_, bufs.buffers(), bufs.count(), o->ec_, o->bytes_transferred_) ? done : not_done
74 Вызывает BOOST_ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_write", o->ec_, o->bytes_transferred_))
77 Возвращает result
```

<a id="sym-1613478"></a>

## boost::asio::detail::descriptor_write_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_write_op.hpp, строка 93 · prototype

```
boost::asio::detail::descriptor_write_op::BOOST_ASIO_DEFINE_HANDLER_PTR(descriptor_write_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1613479"></a>

## boost::asio::detail::descriptor_write_op::descriptor_write_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_write_op.hpp, строка 95 · function

```
boost::asio::detail::descriptor_write_op::descriptor_write_op(const boost::system::error_code & success_ec,int descriptor,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 95–103

```
98 Инициализирует — : descriptor_write_op_base<ConstBufferSequence>(success_ec, descriptor, buffers, &descriptor_write_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
102 Пустое тело функции.
```

<a id="sym-1613480"></a>

## boost::asio::detail::descriptor_write_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_write_op.hpp, строка 105 · function

```
void boost::asio::detail::descriptor_write_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 105–142

```
110 Вызывает BOOST_ASIO_ASSUME(base != 0)
111 Объявляет — descriptor_write_op* o(static_cast<descriptor_write_op*>(base));
112 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
114 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
117 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
121 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
129 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
131 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
132 Вызывает p.reset()
135 Если (owner)
137   Объявляет — fenced_block b(fenced_block::half);
138   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
139   Вызывает w.complete(handler, handler.handler_)
140   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1613481"></a>

## boost::asio::detail::descriptor_write_op::do_immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/descriptor_write_op.hpp, строка 144 · function

```
void boost::asio::detail::descriptor_write_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 144–174

```
147 Вызывает BOOST_ASIO_ASSUME(base != 0)
148 Объявляет — descriptor_write_op* o(static_cast<descriptor_write_op*>(base));
149 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
151 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
154 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
158 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
166 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
168 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
169 Вызывает p.reset()
171 Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
172 Вызывает w.complete(handler, handler.handler_, io_ex)
173 Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1613482"></a>

## boost::asio::detail::dev_poll_reactor::dev_poll_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 59 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::dev_poll_reactor::dev_poll_reactor(boost::asio::execution_context & ctx)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1613483"></a>

## boost::asio::detail::dev_poll_reactor::~dev_poll_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 62 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::dev_poll_reactor::~dev_poll_reactor()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1613484"></a>

## boost::asio::detail::dev_poll_reactor::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 65 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::dev_poll_reactor::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1613485"></a>

## boost::asio::detail::dev_poll_reactor::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 68 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::dev_poll_reactor::notify_fork(boost::asio::execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Recreate internal descriptors following a fork.
```

<a id="sym-1613486"></a>

## boost::asio::detail::dev_poll_reactor::init_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 72 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::dev_poll_reactor::init_task()
```

Комментарий исходника

```
Initialise the task.
```

<a id="sym-1613487"></a>

## boost::asio::detail::dev_poll_reactor::register_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 76 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::dev_poll_reactor::register_descriptor(socket_type,per_descriptor_data &)
```

Комментарий исходника

```
Register a socket with the reactor. Returns 0 on success, system error
code on failure.
```

<a id="sym-1613488"></a>

## boost::asio::detail::dev_poll_reactor::register_internal_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 80 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::dev_poll_reactor::register_internal_descriptor(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op)
```

Комментарий исходника

```
Register a descriptor with an associated single operation. Returns 0 on
success, system error code on failure.
```

<a id="sym-1613489"></a>

## boost::asio::detail::dev_poll_reactor::move_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 85 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::dev_poll_reactor::move_descriptor(socket_type descriptor,per_descriptor_data & target_descriptor_data,per_descriptor_data & source_descriptor_data)
```

Комментарий исходника

```
Move descriptor registration from one descriptor_data object to another.
```

<a id="sym-1613490"></a>

## boost::asio::detail::dev_poll_reactor::post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 90 · prototype

```
void boost::asio::detail::dev_poll_reactor::post_immediate_completion(operation * op,bool is_continuation) const
```

[Разбор связанной реализации](symbols-1614.md#sym-1613692)

Комментарий исходника

```
Post a reactor operation for immediate completion.
```

<a id="sym-1613491"></a>

## boost::asio::detail::dev_poll_reactor::call_post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 93 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::dev_poll_reactor::call_post_immediate_completion(operation * op,bool is_continuation,const void * self)
```

Комментарий исходника

```
Post a reactor operation for immediate completion.
```

<a id="sym-1613492"></a>

## boost::asio::detail::dev_poll_reactor::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 98 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::dev_poll_reactor::start_op(int op_type,socket_type descriptor,per_descriptor_data &,reactor_op * op,bool is_continuation,bool allow_speculative,void (* on_immediate)(operation *,bool,const void *),const void * immediate_arg)
```

Комментарий исходника

```
Start a new operation. The reactor operation will be performed when the
given descriptor is flagged as ready, or an error has occurred.
```

<a id="sym-1613493"></a>

## boost::asio::detail::dev_poll_reactor::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 106 · function

```
void boost::asio::detail::dev_poll_reactor::start_op(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op,bool is_continuation,bool allow_speculative)
```

Передаёт управление start_op с аргументами op_type, descriptor, descriptor_data, op, is_continuation, allow_speculative, &dev_poll_reactor::call_post_immediate_completion, this. Сам вызов записан как отдельная инструкция.

AST · строки 106–113

```
110 Вызывает start_op(op_type, descriptor, descriptor_data, op, is_continuation, allow_speculative, &dev_poll_reactor::call_post_immediate_completion, this)
```

<a id="sym-1613494"></a>

## boost::asio::detail::dev_poll_reactor::cancel_ops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 118 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::dev_poll_reactor::cancel_ops(socket_type descriptor,per_descriptor_data &)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor. The
handlers associated with the descriptor will be invoked with the
operation_aborted error.
```

<a id="sym-1613495"></a>

## boost::asio::detail::dev_poll_reactor::cancel_ops_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 123 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::dev_poll_reactor::cancel_ops_by_key(socket_type descriptor,per_descriptor_data & descriptor_data,int op_type,void * cancellation_key)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor and key. The
handlers associated with the descriptor will be invoked with the
operation_aborted error.
```

<a id="sym-1613496"></a>

## boost::asio::detail::dev_poll_reactor::deregister_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 130 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::dev_poll_reactor::deregister_descriptor(socket_type descriptor,per_descriptor_data &,bool closing)
```

Комментарий исходника

```
Cancel any operations that are running against the descriptor and remove
its registration from the reactor. The reactor resources associated with
the descriptor must be released by calling cleanup_descriptor_data.
```

<a id="sym-1613497"></a>

## boost::asio::detail::dev_poll_reactor::deregister_internal_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 136 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::dev_poll_reactor::deregister_internal_descriptor(socket_type descriptor,per_descriptor_data &)
```

Комментарий исходника

```
Remove the descriptor's registration from the reactor. The reactor
resources associated with the descriptor must be released by calling
cleanup_descriptor_data.
```

<a id="sym-1613498"></a>

## boost::asio::detail::dev_poll_reactor::cleanup_descriptor_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 141 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::dev_poll_reactor::cleanup_descriptor_data(per_descriptor_data &)
```

Комментарий исходника

```
Perform any post-deregistration cleanup tasks associated with the
descriptor data.
```

<a id="sym-1613499"></a>

## boost::asio::detail::dev_poll_reactor::add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 145 · prototype

```
void boost::asio::detail::dev_poll_reactor::add_timer_queue(timer_queue<Time_Traits> & queue)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613693)

Комментарий исходника

```
Add a new timer queue to the reactor.
```

<a id="sym-1613500"></a>

## boost::asio::detail::dev_poll_reactor::remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 149 · prototype

```
void boost::asio::detail::dev_poll_reactor::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613694)

Комментарий исходника

```
Remove a timer queue from the reactor.
```

<a id="sym-1613501"></a>

## boost::asio::detail::dev_poll_reactor::schedule_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 154 · prototype

```
void boost::asio::detail::dev_poll_reactor::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613695)

Комментарий исходника

```
Schedule a new operation in the given timer queue to expire at the
specified absolute time.
```

<a id="sym-1613502"></a>

## boost::asio::detail::dev_poll_reactor::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 161 · prototype

```
std::size_t boost::asio::detail::dev_poll_reactor::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-1614.md#sym-1613696)

Комментарий исходника

```
Cancel the timer operations associated with the given token. Returns the
number of operations that have been posted or dispatched.
```

<a id="sym-1613503"></a>

## boost::asio::detail::dev_poll_reactor::cancel_timer_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 167 · prototype

```
void boost::asio::detail::dev_poll_reactor::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613697)

Комментарий исходника

```
Cancel the timer operations associated with the given key.
```

<a id="sym-1613504"></a>

## boost::asio::detail::dev_poll_reactor::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 173 · prototype

```
void boost::asio::detail::dev_poll_reactor::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613698)

Комментарий исходника

```
Move the timer operations associated with the given timer.
```

<a id="sym-1613505"></a>

## boost::asio::detail::dev_poll_reactor::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 178 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::dev_poll_reactor::run(long usec,op_queue<operation> & ops)
```

Комментарий исходника

```
Run /dev/poll once until interrupted or events are ready to be dispatched.
```

<a id="sym-1613506"></a>

## boost::asio::detail::dev_poll_reactor::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 181 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::dev_poll_reactor::interrupt()
```

Комментарий исходника

```
Interrupt the select loop.
```

<a id="sym-1613507"></a>

## boost::asio::detail::dev_poll_reactor::do_dev_poll_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 186 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::dev_poll_reactor::do_dev_poll_create()
```

Комментарий исходника

```
Create the /dev/poll file descriptor. Throws an exception if the descriptor
cannot be created.
```

<a id="sym-1613508"></a>

## boost::asio::detail::dev_poll_reactor::do_add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 189 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::dev_poll_reactor::do_add_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to add a new timer queue.
```

<a id="sym-1613509"></a>

## boost::asio::detail::dev_poll_reactor::do_remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 192 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::dev_poll_reactor::do_remove_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to remove a timer queue.
```

<a id="sym-1613510"></a>

## boost::asio::detail::dev_poll_reactor::get_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 197 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::dev_poll_reactor::get_timeout(int msec)
```

Комментарий исходника

```
Get the timeout value for the /dev/poll DP_POLL operation. The timeout
value is returned as a number of milliseconds. A return value of -1
indicates that the poll should block indefinitely.
```

<a id="sym-1613511"></a>

## boost::asio::detail::dev_poll_reactor::cancel_ops_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 202 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::dev_poll_reactor::cancel_ops_unlocked(socket_type descriptor,const boost::system::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor. The do_cancel
function of the handler objects will be invoked. This function does not
acquire the dev_poll_reactor's mutex.
```

<a id="sym-1613512"></a>

## boost::asio::detail::dev_poll_reactor::add_pending_event_change

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/dev_poll_reactor.hpp, строка 206 · prototype

```
BOOST_ASIO_DECL::pollfd & boost::asio::detail::dev_poll_reactor::add_pending_event_change(int descriptor)
```

Комментарий исходника

```
Add a pending event entry for the given descriptor.
```

<a id="sym-1613513"></a>

## boost::asio::detail::epoll_reactor::descriptor_state::descriptor_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 75 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::epoll_reactor::descriptor_state::descriptor_state(bool locking,int spin_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613514"></a>

## boost::asio::detail::epoll_reactor::descriptor_state::set_ready_events

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 76 · function

```
void boost::asio::detail::epoll_reactor::descriptor_state::set_ready_events(uint32_t events)
```

Выполняет присваивание task_result_ из events. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–76

```
76 Записывает в task_result_ значение events
```

<a id="sym-1613515"></a>

## boost::asio::detail::epoll_reactor::descriptor_state::add_ready_events

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 77 · function

```
void boost::asio::detail::epoll_reactor::descriptor_state::add_ready_events(uint32_t events)
```

AST · строки 77–77

```
77 Обновляет task_result_ операцией |= с events
```

<a id="sym-1613516"></a>

## boost::asio::detail::epoll_reactor::descriptor_state::perform_io

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 78 · prototype

```
BOOST_ASIO_DECL operation * boost::asio::detail::epoll_reactor::descriptor_state::perform_io(uint32_t events)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613517"></a>

## boost::asio::detail::epoll_reactor::descriptor_state::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 79 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::descriptor_state::do_complete(void * owner,operation * base,const boost::system::error_code & ec,std::size_t bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613518"></a>

## boost::asio::detail::epoll_reactor::epoll_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 88 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::epoll_reactor::epoll_reactor(boost::asio::execution_context & ctx)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1613519"></a>

## boost::asio::detail::epoll_reactor::~epoll_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 91 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::epoll_reactor::~epoll_reactor()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1613520"></a>

## boost::asio::detail::epoll_reactor::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 94 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1613521"></a>

## boost::asio::detail::epoll_reactor::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 97 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::notify_fork(boost::asio::execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Recreate internal descriptors following a fork.
```

<a id="sym-1613522"></a>

## boost::asio::detail::epoll_reactor::init_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 101 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::init_task()
```

Комментарий исходника

```
Initialise the task.
```

<a id="sym-1613523"></a>

## boost::asio::detail::epoll_reactor::register_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 105 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::epoll_reactor::register_descriptor(socket_type descriptor,per_descriptor_data & descriptor_data)
```

Комментарий исходника

```
Register a socket with the reactor. Returns 0 on success, system error
code on failure.
```

<a id="sym-1613524"></a>

## boost::asio::detail::epoll_reactor::register_internal_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 110 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::epoll_reactor::register_internal_descriptor(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op)
```

Комментарий исходника

```
Register a descriptor with an associated single operation. Returns 0 on
success, system error code on failure.
```

<a id="sym-1613525"></a>

## boost::asio::detail::epoll_reactor::move_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 115 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::move_descriptor(socket_type descriptor,per_descriptor_data & target_descriptor_data,per_descriptor_data & source_descriptor_data)
```

Комментарий исходника

```
Move descriptor registration from one descriptor_data object to another.
```

<a id="sym-1613526"></a>

## boost::asio::detail::epoll_reactor::post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 120 · prototype

```
void boost::asio::detail::epoll_reactor::post_immediate_completion(operation * op,bool is_continuation) const
```

[Разбор связанной реализации](symbols-1614.md#sym-1613722)

Комментарий исходника

```
Post a reactor operation for immediate completion.
```

<a id="sym-1613527"></a>

## boost::asio::detail::epoll_reactor::call_post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 123 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::call_post_immediate_completion(operation * op,bool is_continuation,const void * self)
```

Комментарий исходника

```
Post a reactor operation for immediate completion.
```

<a id="sym-1613528"></a>

## boost::asio::detail::epoll_reactor::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 128 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::start_op(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op,bool is_continuation,bool allow_speculative,void (* on_immediate)(operation *,bool,const void *),const void * immediate_arg)
```

Комментарий исходника

```
Start a new operation. The reactor operation will be performed when the
given descriptor is flagged as ready, or an error has occurred.
```

<a id="sym-1613529"></a>

## boost::asio::detail::epoll_reactor::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 136 · function

```
void boost::asio::detail::epoll_reactor::start_op(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op,bool is_continuation,bool allow_speculative)
```

Передаёт управление start_op с аргументами op_type, descriptor, descriptor_data, op, is_continuation, allow_speculative, &epoll_reactor::call_post_immediate_completion, this. Сам вызов записан как отдельная инструкция.

AST · строки 136–143

```
140 Вызывает start_op(op_type, descriptor, descriptor_data, op, is_continuation, allow_speculative, &epoll_reactor::call_post_immediate_completion, this)
```

<a id="sym-1613530"></a>

## boost::asio::detail::epoll_reactor::cancel_ops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 148 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::cancel_ops(socket_type descriptor,per_descriptor_data & descriptor_data)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor. The
handlers associated with the descriptor will be invoked with the
operation_aborted error.
```

<a id="sym-1613531"></a>

## boost::asio::detail::epoll_reactor::cancel_ops_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 154 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::cancel_ops_by_key(socket_type descriptor,per_descriptor_data & descriptor_data,int op_type,void * cancellation_key)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor and key. The
handlers associated with the descriptor will be invoked with the
operation_aborted error.
```

<a id="sym-1613532"></a>

## boost::asio::detail::epoll_reactor::deregister_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 161 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::deregister_descriptor(socket_type descriptor,per_descriptor_data & descriptor_data,bool closing)
```

Комментарий исходника

```
Cancel any operations that are running against the descriptor and remove
its registration from the reactor. The reactor resources associated with
the descriptor must be released by calling cleanup_descriptor_data.
```

<a id="sym-1613533"></a>

## boost::asio::detail::epoll_reactor::deregister_internal_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 167 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::deregister_internal_descriptor(socket_type descriptor,per_descriptor_data & descriptor_data)
```

Комментарий исходника

```
Remove the descriptor's registration from the reactor. The reactor
resources associated with the descriptor must be released by calling
cleanup_descriptor_data.
```

<a id="sym-1613534"></a>

## boost::asio::detail::epoll_reactor::cleanup_descriptor_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 172 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::cleanup_descriptor_data(per_descriptor_data & descriptor_data)
```

Комментарий исходника

```
Perform any post-deregistration cleanup tasks associated with the
descriptor data.
```

<a id="sym-1613535"></a>

## boost::asio::detail::epoll_reactor::add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 177 · prototype

```
void boost::asio::detail::epoll_reactor::add_timer_queue(timer_queue<Time_Traits> & timer_queue)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613723)

Комментарий исходника

```
Add a new timer queue to the reactor.
```

<a id="sym-1613536"></a>

## boost::asio::detail::epoll_reactor::remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 181 · prototype

```
void boost::asio::detail::epoll_reactor::remove_timer_queue(timer_queue<Time_Traits> & timer_queue)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613724)

Комментарий исходника

```
Remove a timer queue from the reactor.
```

<a id="sym-1613537"></a>

## boost::asio::detail::epoll_reactor::schedule_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 186 · prototype

```
void boost::asio::detail::epoll_reactor::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613725)

Комментарий исходника

```
Schedule a new operation in the given timer queue to expire at the
specified absolute time.
```

<a id="sym-1613538"></a>

## boost::asio::detail::epoll_reactor::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 193 · prototype

```
std::size_t boost::asio::detail::epoll_reactor::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-1614.md#sym-1613726)

Комментарий исходника

```
Cancel the timer operations associated with the given token. Returns the
number of operations that have been posted or dispatched.
```

<a id="sym-1613539"></a>

## boost::asio::detail::epoll_reactor::cancel_timer_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 199 · prototype

```
void boost::asio::detail::epoll_reactor::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613727)

Комментарий исходника

```
Cancel the timer operations associated with the given key.
```

<a id="sym-1613540"></a>

## boost::asio::detail::epoll_reactor::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 205 · prototype

```
void boost::asio::detail::epoll_reactor::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613728)

Комментарий исходника

```
Move the timer operations associated with the given timer.
```

<a id="sym-1613541"></a>

## boost::asio::detail::epoll_reactor::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 210 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::run(long usec,op_queue<operation> & ops)
```

Комментарий исходника

```
Run epoll once until interrupted or events are ready to be dispatched.
```

<a id="sym-1613542"></a>

## boost::asio::detail::epoll_reactor::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 213 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::interrupt()
```

Комментарий исходника

```
Interrupt the select loop.
```

<a id="sym-1613543"></a>

## boost::asio::detail::epoll_reactor::do_epoll_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 221 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::epoll_reactor::do_epoll_create()
```

Комментарий исходника

```
Create the epoll file descriptor. Throws an exception if the descriptor
cannot be created.
```

<a id="sym-1613544"></a>

## boost::asio::detail::epoll_reactor::do_timerfd_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 224 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::epoll_reactor::do_timerfd_create()
```

Комментарий исходника

```
Create the timerfd file descriptor. Does not throw.
```

<a id="sym-1613545"></a>

## boost::asio::detail::epoll_reactor::allocate_descriptor_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 227 · prototype

```
BOOST_ASIO_DECL descriptor_state * boost::asio::detail::epoll_reactor::allocate_descriptor_state()
```

Комментарий исходника

```
Allocate a new descriptor state object.
```

<a id="sym-1613546"></a>

## boost::asio::detail::epoll_reactor::free_descriptor_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 230 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::free_descriptor_state(descriptor_state * s)
```

Комментарий исходника

```
Free an existing descriptor state object.
```

<a id="sym-1613547"></a>

## boost::asio::detail::epoll_reactor::do_add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 233 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::do_add_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to add a new timer queue.
```

<a id="sym-1613548"></a>

## boost::asio::detail::epoll_reactor::do_remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 236 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::do_remove_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to remove a timer queue.
```

<a id="sym-1613549"></a>

## boost::asio::detail::epoll_reactor::update_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 239 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::epoll_reactor::update_timeout()
```

Комментарий исходника

```
Called to recalculate and update the timeout.
```

<a id="sym-1613550"></a>

## boost::asio::detail::epoll_reactor::get_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 244 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::epoll_reactor::get_timeout(int msec)
```

Комментарий исходника

```
Get the timeout value for the epoll_wait call. The timeout value is
returned as a number of milliseconds. A return value of -1 indicates
that epoll_wait should block indefinitely.
```

<a id="sym-1613551"></a>

## boost::asio::detail::epoll_reactor::get_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/epoll_reactor.hpp, строка 249 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::epoll_reactor::get_timeout(itimerspec & ts)
```

Комментарий исходника

```
Get the timeout value for the timer descriptor. The return value is the
flag argument to be used when calling timerfd_settime.
```

<a id="sym-1613552"></a>

## boost::asio::detail::eventfd_select_interrupter::eventfd_select_interrupter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/eventfd_select_interrupter.hpp, строка 33 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::eventfd_select_interrupter::eventfd_select_interrupter()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1613553"></a>

## boost::asio::detail::eventfd_select_interrupter::~eventfd_select_interrupter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/eventfd_select_interrupter.hpp, строка 36 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::eventfd_select_interrupter::~eventfd_select_interrupter()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1613554"></a>

## boost::asio::detail::eventfd_select_interrupter::recreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/eventfd_select_interrupter.hpp, строка 39 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::eventfd_select_interrupter::recreate()
```

Комментарий исходника

```
Recreate the interrupter's descriptors. Used after a fork.
```

<a id="sym-1613555"></a>

## boost::asio::detail::eventfd_select_interrupter::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/eventfd_select_interrupter.hpp, строка 42 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::eventfd_select_interrupter::interrupt()
```

Комментарий исходника

```
Interrupt the select call.
```

<a id="sym-1613556"></a>

## boost::asio::detail::eventfd_select_interrupter::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/eventfd_select_interrupter.hpp, строка 45 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::eventfd_select_interrupter::reset()
```

Комментарий исходника

```
Reset the select interrupter. Returns true if the reset was successful.
```

<a id="sym-1613557"></a>

## boost::asio::detail::eventfd_select_interrupter::read_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/eventfd_select_interrupter.hpp, строка 48 · function

```
int boost::asio::detail::eventfd_select_interrupter::read_descriptor() const
```

AST · строки 48–51

```
50 Возвращает read_descriptor_
```

<a id="sym-1613558"></a>

## boost::asio::detail::eventfd_select_interrupter::open_descriptors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/eventfd_select_interrupter.hpp, строка 55 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::eventfd_select_interrupter::open_descriptors()
```

Комментарий исходника

```
Open the descriptors. Throws on error.
```

<a id="sym-1613559"></a>

## boost::asio::detail::eventfd_select_interrupter::close_descriptors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/eventfd_select_interrupter.hpp, строка 58 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::eventfd_select_interrupter::close_descriptors()
```

Комментарий исходника

```
Close the descriptors.
```

<a id="sym-1613560"></a>

## boost::asio::detail::executor_function::executor_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/executor_function.hpp, строка 33 · function

```
boost::asio::detail::executor_function::executor_function(F f,const Alloc & a)
```

AST · строки 33–41

```
36 Операция — typedef impl<F, Alloc> impl_type;
37 Объявляет — typename impl_type::ptr p = { detail::addressof(a), impl_type::ptr::allocate(a), 0 };
39 Записывает в impl_ значение new (p.v) impl_type(static_cast<F&&>(f), a)
40 Записывает в p.v значение 0
```

<a id="sym-1613561"></a>

## boost::asio::detail::executor_function::executor_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/executor_function.hpp, строка 43 · function

```
boost::asio::detail::executor_function::executor_function(executor_function && other)
```

AST · строки 43–47

```
44 Инициализирует — : impl_(other.impl_)
46 Записывает в other.impl_ значение 0
```

<a id="sym-1613562"></a>

## boost::asio::detail::executor_function::~executor_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/executor_function.hpp, строка 49 · function

```
boost::asio::detail::executor_function::~executor_function()
```

AST · строки 49–53

```
51 Если (impl_)
52   Вызывает impl_->complete_(impl_, false)
```

<a id="sym-1613563"></a>

## boost::asio::detail::executor_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/executor_function.hpp, строка 55 · function

```
void boost::asio::detail::executor_function::operator ()()
```

AST · строки 55–63

```
57 Если (impl_)
59   Объявляет — impl_base* i = impl_;
60   Записывает в impl_ значение 0
61   Вызывает i->complete_(i, true)
```

<a id="sym-1613564"></a>

## boost::asio::detail::executor_function::impl::BOOST_ASIO_DEFINE_TAGGED_HANDLER_ALLOCATOR_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/executor_function.hpp, строка 76 · prototype

```
boost::asio::detail::executor_function::impl::BOOST_ASIO_DEFINE_TAGGED_HANDLER_ALLOCATOR_PTR(thread_info_base::executor_function_tag,impl)
```

[Одноимённые определения макроса](macros.md#macro-48)

<a id="sym-1613565"></a>

## boost::asio::detail::executor_function::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/executor_function.hpp, строка 80 · function

```
boost::asio::detail::executor_function::impl::impl(F && f,const Alloc & a)
```

AST · строки 80–85

```
81 Инициализирует — : function_(static_cast<F&&>(f)), allocator_(a)
84 Записывает в complete_ значение &executor_function::complete<Function, Alloc>
```

<a id="sym-1613566"></a>

## boost::asio::detail::executor_function::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/executor_function.hpp, строка 93 · function

```
void boost::asio::detail::executor_function::complete(impl_base * base,bool call)
```

AST · строки 93–115

```
96 Объявляет — impl<Function, Alloc>* i(static_cast<impl<Function, Alloc>*>(base));
97 Объявляет — Alloc allocator(i->allocator_);
98 Объявляет — typename impl<Function, Alloc>::ptr p = { detail::addressof(allocator), i, i };
107 Объявляет — Function function(static_cast<Function&&>(i->function_));
108 Вызывает p.reset()
111 Если (call)
113   Вызывает static_cast<Function&&>(function)()
```

<a id="sym-1613567"></a>

## boost::asio::detail::executor_function_view::executor_function_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/executor_function.hpp, строка 125 · function

```
boost::asio::detail::executor_function_view::executor_function_view(F & f)
```

AST · строки 125–129

```
126 Инициализирует — : complete_(&executor_function_view::complete<F>), function_(&f)
128 Пустое тело функции.
```

<a id="sym-1613568"></a>

## boost::asio::detail::executor_function_view::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/executor_function.hpp, строка 131 · function

```
void boost::asio::detail::executor_function_view::operator ()()
```

Передаёт управление complete_ с аргументами function_. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает complete_(function_)
```

<a id="sym-1613569"></a>

## boost::asio::detail::executor_function_view::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/executor_function.hpp, строка 139 · function

```
void boost::asio::detail::executor_function_view::complete(void * f)
```

AST · строки 139–142

```
141 Вызывает (*static_cast<F*>(f))()
```

<a id="sym-1613570"></a>

## boost::asio::detail::executor_op::BOOST_ASIO_DEFINE_HANDLER_ALLOCATOR_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/executor_op.hpp, строка 34 · prototype

```
boost::asio::detail::executor_op::BOOST_ASIO_DEFINE_HANDLER_ALLOCATOR_PTR(executor_op)
```

[Одноимённые определения макроса](macros.md#macro-46)

<a id="sym-1613571"></a>

## boost::asio::detail::executor_op::executor_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/executor_op.hpp, строка 37 · function

```
boost::asio::detail::executor_op::executor_op(H && h,const Alloc & allocator)
```

AST · строки 37–42

```
38 Инициализирует — : Operation(&executor_op::do_complete), handler_(static_cast<H&&>(h)), allocator_(allocator)
41 Пустое тело функции.
```

<a id="sym-1613572"></a>

## boost::asio::detail::executor_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/executor_op.hpp, строка 44 · function

```
void boost::asio::detail::executor_op::do_complete(void * owner,Operation * base,const boost::system::error_code &,std::size_t)
```

AST с фрагментами · строки 44–73

```
49 Вызывает BOOST_ASIO_ASSUME(base != 0)
50 Объявляет — executor_op* o(static_cast<executor_op*>(base));
51 Объявляет — Alloc allocator(o->allocator_);
52 Объявляет — ptr p = { detail::addressof(allocator), o, o };
54 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
62 Объявляет — Handler handler(static_cast<Handler&&>(o->handler_));
63 Вызывает p.reset()
66 Если (owner)
68   Объявляет — fenced_block b(fenced_block::half);
69   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN(())
70   Вызывает static_cast<Handler&&>(handler)()
71   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1613573"></a>

## boost::asio::detail::global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/global.hpp, строка 35 · function

```
T & boost::asio::detail::global()
```

Границы Ctags · строки 35–46

```
37 Ветка препроцессора — #if !defined(BOOST_ASIO_HAS_THREADS)
38   Возвращает null_global<T>()
39   Ветка препроцессора — #elif defined(BOOST_ASIO_WINDOWS)
40     Возвращает win_global<T>()
41     Ветка препроцессора — #elif defined(BOOST_ASIO_HAS_PTHREADS)
42       Возвращает posix_global<T>()
43       Ветка препроцессора — #else
44         Возвращает std_global<T>()
```

<a id="sym-1613574"></a>

## boost_asio_handler_cont_helpers::is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_cont_helpers.hpp, строка 30 · function

```
bool boost_asio_handler_cont_helpers::is_continuation(Context & context)
```

AST · строки 30–39

```
32 Ветка препроцессора — #if !defined(BOOST_ASIO_HAS_HANDLER_HOOKS)
33   Возвращает false
34   Ветка препроцессора — #else
35     Объявляет — using boost::asio::asio_handler_is_continuation;
36     Возвращает asio_handler_is_continuation( boost::asio::detail::addressof(context))
```

<a id="sym-1613575"></a>

## boost::asio::detail::zero_arg_copyable_handler_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_type_requirements.hpp, строка 65 · prototype

```
decltype(sizeof (Handler (static_cast<const Handler &> (h))),(static_cast<Handler &&> (h)()),char (0)) boost::asio::detail::zero_arg_copyable_handler_test(Handler h,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613576"></a>

## boost::asio::detail::zero_arg_copyable_handler_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_type_requirements.hpp, строка 72 · prototype

```
char (&)[2] boost::asio::detail::zero_arg_copyable_handler_test(Handler,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613577"></a>

## boost::asio::detail::one_arg_handler_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_type_requirements.hpp, строка 75 · prototype

```
decltype(sizeof (Handler (static_cast<Handler &&> (h))),(static_cast<Handler &&> (h)(* a1)),char (0)) boost::asio::detail::one_arg_handler_test(Handler h,Arg1 * a1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613578"></a>

## boost::asio::detail::one_arg_handler_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_type_requirements.hpp, строка 82 · prototype

```
char (&)[2] boost::asio::detail::one_arg_handler_test(Handler h,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613579"></a>

## boost::asio::detail::two_arg_handler_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_type_requirements.hpp, строка 85 · prototype

```
decltype(sizeof (Handler (static_cast<Handler &&> (h))),(static_cast<Handler &&> (h)(* a1,* a2)),char (0)) boost::asio::detail::two_arg_handler_test(Handler h,Arg1 * a1,Arg2 * a2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613580"></a>

## boost::asio::detail::two_arg_handler_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_type_requirements.hpp, строка 92 · prototype

```
char (&)[2] boost::asio::detail::two_arg_handler_test(Handler,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613581"></a>

## boost::asio::detail::two_arg_move_handler_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_type_requirements.hpp, строка 95 · prototype

```
decltype(sizeof (Handler (static_cast<Handler &&> (h))),(static_cast<Handler &&> (h)(* a1,static_cast<Arg2 &&> (* a2))),char (0)) boost::asio::detail::two_arg_move_handler_test(Handler h,Arg1 * a1,Arg2 * a2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613582"></a>

## boost::asio::detail::two_arg_move_handler_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_type_requirements.hpp, строка 103 · prototype

```
char (&)[2] boost::asio::detail::two_arg_move_handler_test(Handler,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613583"></a>

## boost::asio::detail::lvref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_type_requirements.hpp, строка 114 · prototype

```
T & boost::asio::detail::lvref()
```

Реализация для этой записи пока не установлена.

<a id="sym-1613584"></a>

## boost::asio::detail::lvref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_type_requirements.hpp, строка 115 · prototype

```
T & boost::asio::detail::lvref(T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613585"></a>

## boost::asio::detail::clvref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_type_requirements.hpp, строка 116 · prototype

```
const T & boost::asio::detail::clvref()
```

Реализация для этой записи пока не установлена.

<a id="sym-1613586"></a>

## boost::asio::detail::clvref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_type_requirements.hpp, строка 117 · prototype

```
const T & boost::asio::detail::clvref(T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613587"></a>

## boost::asio::detail::rvref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_type_requirements.hpp, строка 118 · prototype

```
T boost::asio::detail::rvref()
```

Реализация для этой записи пока не установлена.

<a id="sym-1613588"></a>

## boost::asio::detail::rvref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_type_requirements.hpp, строка 119 · prototype

```
T boost::asio::detail::rvref(T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613589"></a>

## boost::asio::detail::rorlvref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_type_requirements.hpp, строка 120 · prototype

```
T boost::asio::detail::rorlvref()
```

Реализация для этой записи пока не установлена.

<a id="sym-1613590"></a>

## boost::asio::detail::argbyv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_type_requirements.hpp, строка 121 · prototype

```
char boost::asio::detail::argbyv(T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1613591"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 60 · function

```
boost::asio::detail::handler_work_base::handler_work_base(int,int,const Executor & ex)
```

AST · строки 60–63

```
61 Инициализирует — : executor_(boost::asio::prefer(ex, execution::outstanding_work.tracked))
62 Пустое тело функции.
```

<a id="sym-1613592"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 66 · function

```
boost::asio::detail::handler_work_base::handler_work_base(bool,const Executor & ex,const OtherExecutor &)
```

AST · строки 66–70

```
68 Инициализирует — : executor_(boost::asio::prefer(ex, execution::outstanding_work.tracked))
69 Пустое тело функции.
```

<a id="sym-1613593"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 72 · function

```
boost::asio::detail::handler_work_base::handler_work_base(const handler_work_base & other)
```

AST · строки 72–75

```
73 Инициализирует — : executor_(other.executor_)
74 Пустое тело функции.
```

<a id="sym-1613594"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 77 · function

```
boost::asio::detail::handler_work_base::handler_work_base(handler_work_base && other)
```

AST · строки 77–80

```
78 Инициализирует — : executor_(static_cast<executor_type&&>(other.executor_))
79 Пустое тело функции.
```

<a id="sym-1613595"></a>

## boost::asio::detail::handler_work_base::owns_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 82 · function

```
bool boost::asio::detail::handler_work_base::owns_work() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–85

```
84 Возвращает true
```

<a id="sym-1613596"></a>

## boost::asio::detail::handler_work_base::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 88 · function

```
void boost::asio::detail::handler_work_base::dispatch(Function & function,Handler & handler)
```

AST · строки 88–93

```
90 Вызывает boost::asio::prefer(executor_, execution::allocator((get_associated_allocator)(handler)) ).execute(static_cast<Function&&>(function))
```

<a id="sym-1613597"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 115 · function

```
boost::asio::detail::handler_work_base::handler_work_base(int,int,const Executor & ex)
```

AST · строки 115–120

```
116 Инициализирует — : executor_(ex), owns_work_(true)
119 Вызывает executor_.on_work_started()
```

<a id="sym-1613598"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 122 · function

```
boost::asio::detail::handler_work_base::handler_work_base(bool,const Executor & ex,const Executor & candidate)
```

AST · строки 122–129

```
124 Инициализирует — : executor_(ex), owns_work_(ex != candidate)
127 Если (owns_work_)
128   Вызывает executor_.on_work_started()
```

<a id="sym-1613599"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 132 · function

```
boost::asio::detail::handler_work_base::handler_work_base(bool,const Executor & ex,const OtherExecutor &)
```

AST · строки 132–138

```
134 Инициализирует — : executor_(ex), owns_work_(true)
137 Вызывает executor_.on_work_started()
```

<a id="sym-1613600"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 140 · function

```
boost::asio::detail::handler_work_base::handler_work_base(const handler_work_base & other)
```

AST · строки 140–146

```
141 Инициализирует — : executor_(other.executor_), owns_work_(other.owns_work_)
144 Если (owns_work_)
145   Вызывает executor_.on_work_started()
```

<a id="sym-1613601"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 148 · function

```
boost::asio::detail::handler_work_base::handler_work_base(handler_work_base && other)
```

AST · строки 148–153

```
149 Инициализирует — : executor_(static_cast<Executor&&>(other.executor_)), owns_work_(other.owns_work_)
152 Записывает в other.owns_work_ значение false
```

<a id="sym-1613602"></a>

## boost::asio::detail::handler_work_base::~handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 155 · function

```
boost::asio::detail::handler_work_base::~handler_work_base()
```

AST · строки 155–159

```
157 Если (owns_work_)
158   Вызывает executor_.on_work_finished()
```

<a id="sym-1613603"></a>

## boost::asio::detail::handler_work_base::owns_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 161 · function

```
bool boost::asio::detail::handler_work_base::owns_work() const
```

AST · строки 161–164

```
163 Возвращает owns_work_
```

<a id="sym-1613604"></a>

## boost::asio::detail::handler_work_base::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 167 · function

```
void boost::asio::detail::handler_work_base::dispatch(Function & function,Handler & handler)
```

AST · строки 167–171

```
169 Вызывает executor_.dispatch(static_cast<Function&&>(function), boost::asio::get_associated_allocator(handler))
```

<a id="sym-1613605"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 189 · function

```
boost::asio::detail::handler_work_base::handler_work_base(int,int,const Executor &)
```

AST · строки 189–191

```
190 Пустое тело функции.
```

<a id="sym-1613606"></a>

## boost::asio::detail::handler_work_base::owns_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 193 · function

```
bool boost::asio::detail::handler_work_base::owns_work() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 193–196

```
195 Возвращает false
```

<a id="sym-1613607"></a>

## boost::asio::detail::handler_work_base::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 199 · function

```
void boost::asio::detail::handler_work_base::dispatch(Function & function,Handler &)
```

AST · строки 199–205

```
204 Вызывает static_cast<Function&&>(function)()
```

<a id="sym-1613608"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 212 · function

```
boost::asio::detail::handler_work_base::handler_work_base(int,int,const Executor & ex)
```

Границы Ctags · строки 212–223

```
221 Если (executor_)
222   Вызывает executor_.on_work_started()
```

<a id="sym-1613609"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 225 · function

```
boost::asio::detail::handler_work_base::handler_work_base(bool,const Executor & ex,const Executor & candidate)
```

AST · строки 225–231

```
227 Инициализирует — : executor_(ex != candidate ? ex : Executor())
229 Если (executor_)
230   Вызывает executor_.on_work_started()
```

<a id="sym-1613610"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 234 · function

```
boost::asio::detail::handler_work_base::handler_work_base(const Executor & ex,const OtherExecutor &)
```

AST · строки 234–239

```
236 Инициализирует — : executor_(ex)
238 Вызывает executor_.on_work_started()
```

<a id="sym-1613611"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 241 · function

```
boost::asio::detail::handler_work_base::handler_work_base(const handler_work_base & other)
```

AST · строки 241–246

```
242 Инициализирует — : executor_(other.executor_)
244 Если (executor_)
245   Вызывает executor_.on_work_started()
```

<a id="sym-1613612"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 248 · function

```
boost::asio::detail::handler_work_base::handler_work_base(handler_work_base && other)
```

AST · строки 248–251

```
249 Инициализирует — : executor_(static_cast<Executor&&>(other.executor_))
250 Пустое тело функции.
```

<a id="sym-1613613"></a>

## boost::asio::detail::handler_work_base::~handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 253 · function

```
boost::asio::detail::handler_work_base::~handler_work_base()
```

AST · строки 253–257

```
255 Если (executor_)
256   Вызывает executor_.on_work_finished()
```

<a id="sym-1613614"></a>

## boost::asio::detail::handler_work_base::owns_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 259 · function

```
bool boost::asio::detail::handler_work_base::owns_work() const
```

AST · строки 259–262

```
261 Возвращает !!executor_
```

<a id="sym-1613615"></a>

## boost::asio::detail::handler_work_base::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 265 · function

```
void boost::asio::detail::handler_work_base::dispatch(Function & function,Handler & handler)
```

AST · строки 265–269

```
267 Вызывает executor_.dispatch(static_cast<Function&&>(function), boost::asio::get_associated_allocator(handler))
```

<a id="sym-1613616"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 283 · function

```
boost::asio::detail::handler_work_base::handler_work_base(int,int,const executor_type & ex)
```

Границы Ctags · строки 283–293

```
292 Пустое тело функции.
```

<a id="sym-1613617"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 295 · function

```
boost::asio::detail::handler_work_base::handler_work_base(bool base1_owns_work,const executor_type & ex,const executor_type & candidate)
```

AST · строки 295–302

```
297 Инициализирует — : executor_( !base1_owns_work && ex == candidate ? executor_type() : boost::asio::prefer(ex, execution::outstanding_work.tracked))
301 Пустое тело функции.
```

<a id="sym-1613618"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 305 · function

```
boost::asio::detail::handler_work_base::handler_work_base(bool,const executor_type & ex,const OtherExecutor &)
```

AST · строки 305–309

```
307 Инициализирует — : executor_(boost::asio::prefer(ex, execution::outstanding_work.tracked))
308 Пустое тело функции.
```

<a id="sym-1613619"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 311 · function

```
boost::asio::detail::handler_work_base::handler_work_base(const handler_work_base & other)
```

AST · строки 311–314

```
312 Инициализирует — : executor_(other.executor_)
313 Пустое тело функции.
```

<a id="sym-1613620"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 316 · function

```
boost::asio::detail::handler_work_base::handler_work_base(handler_work_base && other)
```

AST · строки 316–319

```
317 Инициализирует — : executor_(static_cast<executor_type&&>(other.executor_))
318 Пустое тело функции.
```

<a id="sym-1613621"></a>

## boost::asio::detail::handler_work_base::owns_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 321 · function

```
bool boost::asio::detail::handler_work_base::owns_work() const
```

AST · строки 321–324

```
323 Возвращает !!executor_
```

<a id="sym-1613622"></a>

## boost::asio::detail::handler_work_base::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 327 · function

```
void boost::asio::detail::handler_work_base::dispatch(Function & function,Handler &)
```

AST · строки 327–330

```
329 Вызывает executor_.execute(static_cast<Function&&>(function))
```

<a id="sym-1613623"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 352 · function

```
boost::asio::detail::handler_work_base::handler_work_base(int,int,const executor_type & ex)
```

Границы Ctags · строки 352–363

```
362 Пустое тело функции.
```

<a id="sym-1613624"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 365 · function

```
boost::asio::detail::handler_work_base::handler_work_base(bool base1_owns_work,const executor_type & ex,const executor_type & candidate)
```

AST · строки 365–372

```
367 Инициализирует — : executor_( !base1_owns_work && ex == candidate ? executor_type() : boost::asio::prefer(ex, execution::outstanding_work.tracked))
371 Пустое тело функции.
```

<a id="sym-1613625"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 375 · function

```
boost::asio::detail::handler_work_base::handler_work_base(bool,const executor_type & ex,const OtherExecutor &)
```

AST · строки 375–379

```
377 Инициализирует — : executor_(boost::asio::prefer(ex, execution::outstanding_work.tracked))
378 Пустое тело функции.
```

<a id="sym-1613626"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 381 · function

```
boost::asio::detail::handler_work_base::handler_work_base(const handler_work_base & other)
```

AST · строки 381–384

```
382 Инициализирует — : executor_(other.executor_)
383 Пустое тело функции.
```

<a id="sym-1613627"></a>

## boost::asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 386 · function

```
boost::asio::detail::handler_work_base::handler_work_base(handler_work_base && other)
```

AST · строки 386–389

```
387 Инициализирует — : executor_(static_cast<executor_type&&>(other.executor_))
388 Пустое тело функции.
```

<a id="sym-1613628"></a>

## boost::asio::detail::handler_work_base::owns_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 391 · function

```
bool boost::asio::detail::handler_work_base::owns_work() const
```

AST · строки 391–394

```
393 Возвращает !!executor_
```

<a id="sym-1613629"></a>

## boost::asio::detail::handler_work_base::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 397 · function

```
void boost::asio::detail::handler_work_base::dispatch(Function & function,Handler &)
```

AST · строки 397–400

```
399 Вызывает executor_.execute(static_cast<Function&&>(function))
```

<a id="sym-1613630"></a>

## boost::asio::detail::handler_work::handler_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 418 · function

```
boost::asio::detail::handler_work::handler_work(Handler & handler,const IoExecutor & io_ex)
```

AST · строки 418–423

```
419 Инициализирует — : base1_type(0, 0, io_ex), base2_type(base1_type::owns_work(), boost::asio::get_associated_executor(handler, io_ex), io_ex)
422 Пустое тело функции.
```

<a id="sym-1613631"></a>

## boost::asio::detail::handler_work::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 426 · function

```
void boost::asio::detail::handler_work::complete(Function & function,Handler & handler)
```

AST · строки 426–439

```
428 Если (!base1_type::owns_work() && !base2_type::owns_work())
433   Вызывает static_cast<Function&&>(function)()
435 Иначе
437   Вызывает base2_type::dispatch(function, handler)
```

<a id="sym-1613632"></a>

## boost::asio::detail::handler_work::handler_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 457 · function

```
boost::asio::detail::handler_work::handler_work(Handler &,const IoExecutor & io_ex)
```

AST · строки 457–460

```
458 Инициализирует — : base1_type(0, 0, io_ex)
459 Пустое тело функции.
```

<a id="sym-1613633"></a>

## boost::asio::detail::handler_work::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 463 · function

```
void boost::asio::detail::handler_work::complete(Function & function,Handler & handler)
```

AST · строки 463–476

```
465 Если (!base1_type::owns_work())
470   Вызывает static_cast<Function&&>(function)()
472 Иначе
474   Вызывает base1_type::dispatch(function, handler)
```

<a id="sym-1613634"></a>

## boost::asio::detail::immediate_handler_work::immediate_handler_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 485 · function

```
boost::asio::detail::immediate_handler_work::immediate_handler_work(handler_work_type && w)
```

AST · строки 485–488

```
486 Инициализирует — : handler_work_(static_cast<handler_work_type&&>(w))
487 Пустое тело функции.
```

<a id="sym-1613635"></a>

## boost::asio::detail::immediate_handler_work::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/handler_work.hpp, строка 491 · function

```
void boost::asio::detail::immediate_handler_work::complete(Function & function,Handler & handler,const void * io_ex)
```

AST · строки 491–501

```
493 Операция — typedef associated_immediate_executor_t<Handler, IoExecutor> immediate_ex_type;
496 Объявляет — immediate_ex_type immediate_ex = (get_associated_immediate_executor)( handler, *static_cast<const IoExecutor*>(io_ex));
499 Вызывает (initiate_dispatch_with_executor<immediate_ex_type>(immediate_ex))( static_cast<Function&&>(function))
```

<a id="sym-1613636"></a>

## boost::asio::detail::calculate_hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 34 · function

```
std::size_t boost::asio::detail::calculate_hash_value(int i)
```

AST · строки 34–37

```
36 Возвращает static_cast<std::size_t>(i)
```

<a id="sym-1613637"></a>

## boost::asio::detail::calculate_hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 39 · function

```
std::size_t boost::asio::detail::calculate_hash_value(void * p)
```

AST · строки 39–43

```
41 Возвращает reinterpret_cast<std::size_t>(p) + (reinterpret_cast<std::size_t>(p) >> 3)
```

<a id="sym-1613638"></a>

## boost::asio::detail::calculate_hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 46 · function

```
std::size_t boost::asio::detail::calculate_hash_value(SOCKET s)
```

AST · строки 46–49

```
48 Возвращает static_cast<std::size_t>(s)
```

<a id="sym-1613639"></a>

## boost::asio::detail::hash_map::hash_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 68 · function

```
boost::asio::detail::hash_map::hash_map()
```

AST · строки 68–73

```
69 Инициализирует — : size_(0), buckets_(0), num_buckets_(0)
72 Пустое тело функции.
```

<a id="sym-1613640"></a>

## boost::asio::detail::hash_map::~hash_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 76 · function

```
boost::asio::detail::hash_map::~hash_map()
```

AST · строки 76–79

```
78 Операция — delete[] buckets_
```

<a id="sym-1613641"></a>

## boost::asio::detail::hash_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 82 · function

```
iterator boost::asio::detail::hash_map::begin()
```

Возвращает результат values_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает values_.begin()
```

<a id="sym-1613642"></a>

## boost::asio::detail::hash_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 88 · function

```
const_iterator boost::asio::detail::hash_map::begin() const
```

Возвращает результат values_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает values_.begin()
```

<a id="sym-1613643"></a>

## boost::asio::detail::hash_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 94 · function

```
iterator boost::asio::detail::hash_map::end()
```

Возвращает результат values_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает values_.end()
```

<a id="sym-1613644"></a>

## boost::asio::detail::hash_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 100 · function

```
const_iterator boost::asio::detail::hash_map::end() const
```

Возвращает результат values_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает values_.end()
```

<a id="sym-1613645"></a>

## boost::asio::detail::hash_map::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 106 · function

```
bool boost::asio::detail::hash_map::empty() const
```

Возвращает результат values_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает values_.empty()
```

<a id="sym-1613646"></a>

## boost::asio::detail::hash_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 112 · function

```
iterator boost::asio::detail::hash_map::find(const K & k)
```

AST · строки 112–130

```
114 Если (num_buckets_)
116   Объявляет — size_t bucket = calculate_hash_value(k) % num_buckets_;
117   Объявляет — iterator it = buckets_[bucket].first;
118   Если (it == values_.end())
119     Возвращает values_.end()
120   Объявляет — iterator end_it = buckets_[bucket].last;
121   Операция — ++end_it
122   Цикл с условием — while (it != end_it)
124     Если (it->first == k)
125       Возвращает it
126     Операция — ++it
129 Возвращает values_.end()
```

<a id="sym-1613647"></a>

## boost::asio::detail::hash_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 133 · function

```
const_iterator boost::asio::detail::hash_map::find(const K & k) const
```

AST · строки 133–151

```
135 Если (num_buckets_)
137   Объявляет — size_t bucket = calculate_hash_value(k) % num_buckets_;
138   Объявляет — const_iterator it = buckets_[bucket].first;
139   Если (it == values_.end())
140     Возвращает it
141   Объявляет — const_iterator end_it = buckets_[bucket].last;
142   Операция — ++end_it
143   Цикл с условием — while (it != end_it)
145     Если (it->first == k)
146       Возвращает it
147     Операция — ++it
150 Возвращает values_.end()
```

<a id="sym-1613648"></a>

## boost::asio::detail::hash_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 154 · function

```
std::pair<iterator,bool> boost::asio::detail::hash_map::insert(const value_type & v)
```

AST · строки 154–178

```
156 Если (size_ + 1 >= num_buckets_)
157   Вызывает rehash(hash_size(size_ + 1))
158 Объявляет — size_t bucket = calculate_hash_value(v.first) % num_buckets_;
159 Объявляет — iterator it = buckets_[bucket].first;
160 Если (it == values_.end())
162   Записывает в buckets_[bucket].first значение buckets_[bucket].last = values_insert(values_.end(), v)
164   Операция — ++size_
165   Возвращает std::pair<iterator, bool>(buckets_[bucket].last, true)
167 Объявляет — iterator end_it = buckets_[bucket].last;
168 Операция — ++end_it
169 Цикл с условием — while (it != end_it)
171   Если (it->first == v.first)
172     Возвращает std::pair<iterator, bool>(it, false)
173   Операция — ++it
175 Записывает в buckets_[bucket].last значение values_insert(end_it, v)
176 Операция — ++size_
177 Возвращает std::pair<iterator, bool>(buckets_[bucket].last, true)
```

<a id="sym-1613649"></a>

## boost::asio::detail::hash_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 181 · function

```
void boost::asio::detail::hash_map::erase(iterator it)
```

AST · строки 181–198

```
183 Вызывает BOOST_ASIO_ASSERT(it != values_.end())
184 Вызывает BOOST_ASIO_ASSERT(num_buckets_ != 0)
186 Объявляет — size_t bucket = calculate_hash_value(it->first) % num_buckets_;
187 Объявляет — bool is_first = (it == buckets_[bucket].first);
188 Объявляет — bool is_last = (it == buckets_[bucket].last);
189 Если (is_first && is_last)
190   Записывает в buckets_[bucket].first значение buckets_[bucket].last = values_.end()
191 Иначе
191   Если (is_first)
192     Операция — ++buckets_[bucket].first
193   Иначе
193     Если (is_last)
194       Операция — --buckets_[bucket].last
196 Вызывает values_erase(it)
197 Операция — --size_
```

<a id="sym-1613650"></a>

## boost::asio::detail::hash_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 201 · function

```
void boost::asio::detail::hash_map::erase(const K & k)
```

AST · строки 201–206

```
203 Объявляет — iterator it = find(k);
204 Если (it != values_.end())
205   Вызывает erase(it)
```

<a id="sym-1613651"></a>

## boost::asio::detail::hash_map::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 209 · function

```
void boost::asio::detail::hash_map::clear()
```

AST · строки 209–219

```
212 Вызывает values_.clear()
213 Записывает в size_ значение 0
216 Объявляет — iterator end_it = values_.end();
217 Цикл — for (size_t i = 0; i < num_buckets_; ++i)
218   Записывает в buckets_[i].first значение buckets_[i].last = end_it
```

<a id="sym-1613652"></a>

## boost::asio::detail::hash_map::hash_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 223 · function

```
std::size_t boost::asio::detail::hash_map::hash_size(std::size_t num_elems)
```

AST с фрагментами · строки 223–240

```
225 Фрагмент с неоднозначным синтаксисом — static std::size_t sizes[] = {
227 Ветка препроцессора — #if defined(BOOST_ASIO_HASH_MAP_BUCKETS)
228   Операция — BOOST_ASIO_HASH_MAP_BUCKETS
229   Ветка препроцессора — #else // BOOST_ASIO_HASH_MAP_BUCKETS
230     Операция — 3, 13, 23, 53, 97, 193, 389, 769, 1543, 3079, 6151, 12289, 24593, 49157, 98317, 196613, 393241, 786433, 1572869, 3145739, 6291469, 12582917, 25165843
235     Объявляет — const std::size_t nth_size = sizeof(sizes) / sizeof(std::size_t) - 1;
236     Цикл — for (std::size_t i = 0; i < nth_size; ++i)
237       Если (num_elems < sizes[i])
238         Возвращает sizes[i]
239     Возвращает sizes[nth_size]
```

<a id="sym-1613653"></a>

## boost::asio::detail::hash_map::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 243 · function

```
void boost::asio::detail::hash_map::rehash(std::size_t num_buckets)
```

AST · строки 243–278

```
245 Если (num_buckets == num_buckets_)
246   Завершает вызов без значения
247 Вызывает BOOST_ASIO_ASSERT(num_buckets != 0)
249 Объявляет — iterator end_iter = values_.end();
252 Объявляет — bucket_type* tmp = new bucket_type[num_buckets];
253 Операция — delete[] buckets_
254 Записывает в buckets_ значение tmp
255 Записывает в num_buckets_ значение num_buckets
256 Цикл — for (std::size_t i = 0; i < num_buckets_; ++i)
257   Записывает в buckets_[i].first значение buckets_[i].last = end_iter
260 Объявляет — iterator iter = values_.begin();
261 Цикл с условием — while (iter != end_iter)
263   Объявляет — std::size_t bucket = calculate_hash_value(iter->first) % num_buckets_;
264   Если (buckets_[bucket].last == end_iter)
266     Записывает в buckets_[bucket].first значение buckets_[bucket].last = iter++
268   Иначе
268     Если (++buckets_[bucket].last == iter)
270       Операция — ++iter
272     Иначе
274       Вызывает values_.splice(buckets_[bucket].last, values_, iter++)
275       Операция — --buckets_[bucket].last
```

<a id="sym-1613654"></a>

## boost::asio::detail::hash_map::values_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 282 · function

```
iterator boost::asio::detail::hash_map::values_insert(iterator it,const value_type & v)
```

AST · строки 282–294

```
284 Если (spares_.empty())
286   Возвращает values_.insert(it, v)
288 Иначе
290   Записывает в spares_.front() значение v
291   Вызывает values_.splice(it, spares_, spares_.begin())
292   Возвращает --it
```

<a id="sym-1613655"></a>

## boost::asio::detail::hash_map::values_erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/hash_map.hpp, строка 297 · function

```
void boost::asio::detail::hash_map::values_erase(iterator it)
```

AST · строки 297–301

```
299 Записывает в *it значение value_type()
300 Вызывает spares_.splice(spares_.begin(), values_, it)
```

<a id="sym-1613656"></a>

## boost::asio::detail::winrt_buffer_impl::winrt_buffer_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/buffer_sequence_adapter.ipp, строка 41 · function

```
boost::asio::detail::winrt_buffer_impl::winrt_buffer_impl(const boost::asio::const_buffer & b)
```

AST · строки 41–46

```
43 Записывает в bytes_ значение const_cast<byte*>(static_cast<const byte*>(b.data()))
44 Записывает в length_ значение b.size()
45 Записывает в capacity_ значение b.size()
```

<a id="sym-1613657"></a>

## boost::asio::detail::winrt_buffer_impl::winrt_buffer_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/buffer_sequence_adapter.ipp, строка 48 · function

```
boost::asio::detail::winrt_buffer_impl::winrt_buffer_impl(const boost::asio::mutable_buffer & b)
```

AST · строки 48–53

```
50 Записывает в bytes_ значение static_cast<byte*>(b.data())
51 Записывает в length_ значение 0
52 Записывает в capacity_ значение b.size()
```

<a id="sym-1613658"></a>

## boost::asio::detail::winrt_buffer_impl::~winrt_buffer_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/buffer_sequence_adapter.ipp, строка 55 · function

```
boost::asio::detail::winrt_buffer_impl::~winrt_buffer_impl()
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-1613659"></a>

## boost::asio::detail::winrt_buffer_impl::Buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/buffer_sequence_adapter.ipp, строка 59 · function

```
STDMETHODIMP boost::asio::detail::winrt_buffer_impl::Buffer(byte ** value)
```

AST · строки 59–63

```
61 Записывает в *value значение bytes_
62 Возвращает S_OK
```

<a id="sym-1613660"></a>

## boost::asio::detail::winrt_buffer_impl::get_Capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/buffer_sequence_adapter.ipp, строка 65 · function

```
STDMETHODIMP boost::asio::detail::winrt_buffer_impl::get_Capacity(UINT32 * value)
```

AST · строки 65–69

```
67 Записывает в *value значение capacity_
68 Возвращает S_OK
```

<a id="sym-1613661"></a>

## boost::asio::detail::winrt_buffer_impl::get_Length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/buffer_sequence_adapter.ipp, строка 71 · function

```
STDMETHODIMP boost::asio::detail::winrt_buffer_impl::get_Length(UINT32 * value)
```

AST · строки 71–75

```
73 Записывает в *value значение length_
74 Возвращает S_OK
```

<a id="sym-1613662"></a>

## boost::asio::detail::winrt_buffer_impl::put_Length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/buffer_sequence_adapter.ipp, строка 77 · function

```
STDMETHODIMP boost::asio::detail::winrt_buffer_impl::put_Length(UINT32 value)
```

AST · строки 77–83

```
79 Если (value > capacity_)
80   Возвращает E_INVALIDARG
81 Записывает в length_ значение value
82 Возвращает S_OK
```

<a id="sym-1613663"></a>

## boost::asio::detail::buffer_sequence_adapter_base::init_native_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/buffer_sequence_adapter.ipp, строка 91 · function

```
void boost::asio::detail::buffer_sequence_adapter_base::init_native_buffer(buffer_sequence_adapter_base::native_buffer_type & buf,const boost::asio::mutable_buffer & buffer)
```

AST с фрагментами · строки 91–99

```
95 Вызывает std::memset(&buf, 0, sizeof(native_buffer_type))
96 Объявляет — Microsoft::WRL::ComPtr<IInspectable> insp = Microsoft::WRL::Make<winrt_buffer_impl>(buffer);
98 Записывает в buf значение reinterpret_cast<Windows::Storage::Streams::IBuffer^>(insp.Get())
```

<a id="sym-1613664"></a>

## boost::asio::detail::buffer_sequence_adapter_base::init_native_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/buffer_sequence_adapter.ipp, строка 101 · function

```
void boost::asio::detail::buffer_sequence_adapter_base::init_native_buffer(buffer_sequence_adapter_base::native_buffer_type & buf,const boost::asio::const_buffer & buffer)
```

AST с фрагментами · строки 101–110

```
105 Вызывает std::memset(&buf, 0, sizeof(native_buffer_type))
106 Объявляет — Microsoft::WRL::ComPtr<IInspectable> insp = Microsoft::WRL::Make<winrt_buffer_impl>(buffer);
108 Операция — Platform::Object^ buf_obj = reinterpret_cast<Platform::Object^>(insp.Get())
109 Записывает в buf значение reinterpret_cast<Windows::Storage::Streams::IBuffer^>(insp.Get())
```

<a id="sym-1613665"></a>

## boost::asio::detail::descriptor_ops::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 34 · function

```
int boost::asio::detail::descriptor_ops::open(const char * path,int flags,boost::system::error_code & ec)
```

AST · строки 34–39

```
36 Объявляет — int result = ::open(path, flags);
37 Вызывает get_last_error(ec, result < 0)
38 Возвращает result
```

<a id="sym-1613666"></a>

## boost::asio::detail::descriptor_ops::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 41 · function

```
int boost::asio::detail::descriptor_ops::open(const char * path,int flags,unsigned mode,boost::system::error_code & ec)
```

AST · строки 41–47

```
44 Объявляет — int result = ::open(path, flags, mode);
45 Вызывает get_last_error(ec, result < 0)
46 Возвращает result
```

<a id="sym-1613667"></a>

## boost::asio::detail::descriptor_ops::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 49 · function

```
int boost::asio::detail::descriptor_ops::close(int d,state_type & state,boost::system::error_code & ec)
```

AST с фрагментами · строки 49–100

```
51 Объявляет — int result = 0;
52 Если (d != -1)
54   Записывает в result значение ::close(d)
55   Вызывает get_last_error(ec, result < 0)
57   Если (result != 0 && (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again))
67     Ветка препроцессора — #if defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
68       Объявляет — int flags = ::fcntl(d, F_GETFL, 0);
69       Если (flags >= 0)
70         Вызывает ::fcntl(d, F_SETFL, flags & ~O_NONBLOCK)
71       Ветка препроцессора — #else // defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
72         Объявляет — ioctl_arg_type arg = 0;
73         Если ((state & possible_dup) == 0)
75           Записывает в result значение ::ioctl(d, FIONBIO, &arg)
76           Вызывает get_last_error(ec, result < 0)
78         Фрагмент с неоднозначным синтаксисом — if ((state & possible_dup) != 0
79         Ветка препроцессора — # if defined(ENOTTY)
80           Операция — || ec.value() == ENOTTY
82         Ветка препроцессора — # if defined(ENOTCAPABLE)
83           Операция — || ec.value() == ENOTCAPABLE # endif // defined(ENOTCAPABLE) ) { int flags = ::fcntl(d, F_GETFL, 0)
88           Если (flags >= 0)
89             Вызывает ::fcntl(d, F_SETFL, flags & ~O_NONBLOCK)
90           Фрагмент с неоднозначным синтаксисом — }
92         Обновляет state операцией &= с ~non_blocking
94         Записывает в result значение ::close(d)
95         Вызывает get_last_error(ec, result < 0)
99 Возвращает result
```

<a id="sym-1613668"></a>

## boost::asio::detail::descriptor_ops::set_user_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 102 · function

```
bool boost::asio::detail::descriptor_ops::set_user_non_blocking(int d,state_type & state,bool value,boost::system::error_code & ec)
```

AST с фрагментами · строки 102–163

```
105 Если (d == -1)
107   Записывает в ec значение boost::asio::error::bad_descriptor
108   Возвращает false
111 Ветка препроцессора — #if defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
112   Объявляет — int result = ::fcntl(d, F_GETFL, 0);
113   Вызывает get_last_error(ec, result < 0)
114   Если (result >= 0)
116     Объявляет — int flag = (value ? (result | O_NONBLOCK) : (result & ~O_NONBLOCK));
117     Записывает в result значение (flag != result) ? ::fcntl(d, F_SETFL, flag) : 0
118     Вызывает get_last_error(ec, result < 0)
120   Ветка препроцессора — #else // defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
121     Объявляет — ioctl_arg_type arg = (value ? 1 : 0);
122     Объявляет — int result = 0;
123     Если ((state & possible_dup) == 0)
125       Записывает в result значение ::ioctl(d, FIONBIO, &arg)
126       Вызывает get_last_error(ec, result < 0)
128     Фрагмент с неоднозначным синтаксисом — if ((state & possible_dup) != 0
129     Ветка препроцессора — # if defined(ENOTTY)
130       Операция — || ec.value() == ENOTTY
132     Ветка препроцессора — # if defined(ENOTCAPABLE)
133       Операция — || ec.value() == ENOTCAPABLE # endif // defined(ENOTCAPABLE) ) { result = ::fcntl(d, F_GETFL, 0)
138       Вызывает get_last_error(ec, result < 0)
139       Если (result >= 0)
141         Объявляет — int flag = (value ? (result | O_NONBLOCK) : (result & ~O_NONBLOCK));
142         Записывает в result значение (flag != result) ? ::fcntl(d, F_SETFL, flag) : 0
143         Вызывает get_last_error(ec, result < 0)
145       Фрагмент с неоднозначным синтаксисом — }
148     Если (result >= 0)
150       Если (value)
151         Обновляет state операцией |= с user_set_non_blocking
152       Иначе
157         Обновляет state операцией &= с ~(user_set_non_blocking | internal_non_blocking)
159       Возвращает true
162     Возвращает false
```

<a id="sym-1613669"></a>

## boost::asio::detail::descriptor_ops::set_internal_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 165 · function

```
bool boost::asio::detail::descriptor_ops::set_internal_non_blocking(int d,state_type & state,bool value,boost::system::error_code & ec)
```

AST с фрагментами · строки 165–230

```
168 Если (d == -1)
170   Записывает в ec значение boost::asio::error::bad_descriptor
171   Возвращает false
174 Если (!value && (state & user_set_non_blocking))
179   Записывает в ec значение boost::asio::error::invalid_argument
180   Возвращает false
183 Ветка препроцессора — #if defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
184   Объявляет — int result = ::fcntl(d, F_GETFL, 0);
185   Вызывает get_last_error(ec, result < 0)
186   Если (result >= 0)
188     Объявляет — int flag = (value ? (result | O_NONBLOCK) : (result & ~O_NONBLOCK));
189     Записывает в result значение (flag != result) ? ::fcntl(d, F_SETFL, flag) : 0
190     Вызывает get_last_error(ec, result < 0)
192   Ветка препроцессора — #else // defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
193     Объявляет — ioctl_arg_type arg = (value ? 1 : 0);
194     Объявляет — int result = 0;
195     Если ((state & possible_dup) == 0)
197       Записывает в result значение ::ioctl(d, FIONBIO, &arg)
198       Вызывает get_last_error(ec, result < 0)
200     Фрагмент с неоднозначным синтаксисом — if ((state & possible_dup) != 0
201     Ветка препроцессора — # if defined(ENOTTY)
202       Операция — || ec.value() == ENOTTY
204     Ветка препроцессора — # if defined(ENOTCAPABLE)
205       Операция — || ec.value() == ENOTCAPABLE # endif // defined(ENOTCAPABLE) ) { result = ::fcntl(d, F_GETFL, 0)
210       Вызывает get_last_error(ec, result < 0)
211       Если (result >= 0)
213         Объявляет — int flag = (value ? (result | O_NONBLOCK) : (result & ~O_NONBLOCK));
214         Записывает в result значение (flag != result) ? ::fcntl(d, F_SETFL, flag) : 0
215         Вызывает get_last_error(ec, result < 0)
217       Фрагмент с неоднозначным синтаксисом — }
220     Если (result >= 0)
222       Если (value)
223         Обновляет state операцией |= с internal_non_blocking
224       Иначе
225         Обновляет state операцией &= с ~internal_non_blocking
226       Возвращает true
229     Возвращает false
```

<a id="sym-1613670"></a>

## boost::asio::detail::descriptor_ops::sync_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 232 · function

```
std::size_t boost::asio::detail::descriptor_ops::sync_read(int d,state_type state,buf * bufs,std::size_t count,bool all_empty,boost::system::error_code & ec)
```

AST · строки 232–276

```
235 Если (d == -1)
237   Записывает в ec значение boost::asio::error::bad_descriptor
238   Возвращает 0
242 Если (all_empty)
244   Вызывает boost::asio::error::clear(ec)
245   Возвращает 0
249 Цикл — for (;;)
252   Объявляет — signed_size_type bytes = ::readv(d, bufs, static_cast<int>(count));
253   Вызывает get_last_error(ec, bytes < 0)
256   Если (bytes > 0)
257     Возвращает bytes
260   Если (bytes == 0)
262     Записывает в ec значение boost::asio::error::eof
263     Возвращает 0
267   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
270     Возвращает 0
273   Если (descriptor_ops::poll_read(d, 0, ec) < 0)
274     Возвращает 0
```

<a id="sym-1613671"></a>

## boost::asio::detail::descriptor_ops::sync_read1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 278 · function

```
std::size_t boost::asio::detail::descriptor_ops::sync_read1(int d,state_type state,void * data,std::size_t size,boost::system::error_code & ec)
```

AST · строки 278–322

```
281 Если (d == -1)
283   Записывает в ec значение boost::asio::error::bad_descriptor
284   Возвращает 0
288 Если (size == 0)
290   Вызывает boost::asio::error::clear(ec)
291   Возвращает 0
295 Цикл — for (;;)
298   Объявляет — signed_size_type bytes = ::read(d, data, size);
299   Вызывает get_last_error(ec, bytes < 0)
302   Если (bytes > 0)
303     Возвращает bytes
306   Если (bytes == 0)
308     Записывает в ec значение boost::asio::error::eof
309     Возвращает 0
313   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
316     Возвращает 0
319   Если (descriptor_ops::poll_read(d, 0, ec) < 0)
320     Возвращает 0
```

<a id="sym-1613672"></a>

## boost::asio::detail::descriptor_ops::non_blocking_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 324 · function

```
bool boost::asio::detail::descriptor_ops::non_blocking_read(int d,buf * bufs,std::size_t count,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 324–360

```
327 Цикл — for (;;)
330   Объявляет — signed_size_type bytes = ::readv(d, bufs, static_cast<int>(count));
331   Вызывает get_last_error(ec, bytes < 0)
334   Если (bytes == 0)
336     Записывает в ec значение boost::asio::error::eof
337     Возвращает true
341   Если (bytes > 0)
343     Записывает в bytes_transferred значение bytes
344     Возвращает true
348   Если (ec == boost::asio::error::interrupted)
349     Переходит к следующей итерации — continue;
352   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
354     Возвращает false
357   Записывает в bytes_transferred значение 0
358   Возвращает true
```

<a id="sym-1613673"></a>

## boost::asio::detail::descriptor_ops::non_blocking_read1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 362 · function

```
bool boost::asio::detail::descriptor_ops::non_blocking_read1(int d,void * data,std::size_t size,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 362–398

```
365 Цикл — for (;;)
368   Объявляет — signed_size_type bytes = ::read(d, data, size);
369   Вызывает get_last_error(ec, bytes < 0)
372   Если (bytes == 0)
374     Записывает в ec значение boost::asio::error::eof
375     Возвращает true
379   Если (bytes > 0)
381     Записывает в bytes_transferred значение bytes
382     Возвращает true
386   Если (ec == boost::asio::error::interrupted)
387     Переходит к следующей итерации — continue;
390   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
392     Возвращает false
395   Записывает в bytes_transferred значение 0
396   Возвращает true
```

<a id="sym-1613674"></a>

## boost::asio::detail::descriptor_ops::sync_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 400 · function

```
std::size_t boost::asio::detail::descriptor_ops::sync_write(int d,state_type state,const buf * bufs,std::size_t count,bool all_empty,boost::system::error_code & ec)
```

AST · строки 400–437

```
403 Если (d == -1)
405   Записывает в ec значение boost::asio::error::bad_descriptor
406   Возвращает 0
410 Если (all_empty)
412   Вызывает boost::asio::error::clear(ec)
413   Возвращает 0
417 Цикл — for (;;)
420   Объявляет — signed_size_type bytes = ::writev(d, bufs, static_cast<int>(count));
421   Вызывает get_last_error(ec, bytes < 0)
424   Если (bytes > 0)
425     Возвращает bytes
428   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
431     Возвращает 0
434   Если (descriptor_ops::poll_write(d, 0, ec) < 0)
435     Возвращает 0
```

<a id="sym-1613675"></a>

## boost::asio::detail::descriptor_ops::sync_write1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 439 · function

```
std::size_t boost::asio::detail::descriptor_ops::sync_write1(int d,state_type state,const void * data,std::size_t size,boost::system::error_code & ec)
```

AST · строки 439–476

```
442 Если (d == -1)
444   Записывает в ec значение boost::asio::error::bad_descriptor
445   Возвращает 0
449 Если (size == 0)
451   Вызывает boost::asio::error::clear(ec)
452   Возвращает 0
456 Цикл — for (;;)
459   Объявляет — signed_size_type bytes = ::write(d, data, size);
460   Вызывает get_last_error(ec, bytes < 0)
463   Если (bytes > 0)
464     Возвращает bytes
467   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
470     Возвращает 0
473   Если (descriptor_ops::poll_write(d, 0, ec) < 0)
474     Возвращает 0
```

<a id="sym-1613676"></a>

## boost::asio::detail::descriptor_ops::non_blocking_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 478 · function

```
bool boost::asio::detail::descriptor_ops::non_blocking_write(int d,const buf * bufs,std::size_t count,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 478–507

```
481 Цикл — for (;;)
484   Объявляет — signed_size_type bytes = ::writev(d, bufs, static_cast<int>(count));
485   Вызывает get_last_error(ec, bytes < 0)
488   Если (bytes >= 0)
490     Записывает в bytes_transferred значение bytes
491     Возвращает true
495   Если (ec == boost::asio::error::interrupted)
496     Переходит к следующей итерации — continue;
499   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
501     Возвращает false
504   Записывает в bytes_transferred значение 0
505   Возвращает true
```

<a id="sym-1613677"></a>

## boost::asio::detail::descriptor_ops::non_blocking_write1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 509 · function

```
bool boost::asio::detail::descriptor_ops::non_blocking_write1(int d,const void * data,std::size_t size,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 509–538

```
512 Цикл — for (;;)
515   Объявляет — signed_size_type bytes = ::write(d, data, size);
516   Вызывает get_last_error(ec, bytes < 0)
519   Если (bytes >= 0)
521     Записывает в bytes_transferred значение bytes
522     Возвращает true
526   Если (ec == boost::asio::error::interrupted)
527     Переходит к следующей итерации — continue;
530   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
532     Возвращает false
535   Записывает в bytes_transferred значение 0
536   Возвращает true
```

<a id="sym-1613678"></a>

## boost::asio::detail::descriptor_ops::sync_read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 542 · function

```
std::size_t boost::asio::detail::descriptor_ops::sync_read_at(int d,state_type state,uint64_t offset,buf * bufs,std::size_t count,bool all_empty,boost::system::error_code & ec)
```

AST · строки 542–586

```
545 Если (d == -1)
547   Записывает в ec значение boost::asio::error::bad_descriptor
548   Возвращает 0
552 Если (all_empty)
554   Вызывает boost::asio::error::clear(ec)
555   Возвращает 0
559 Цикл — for (;;)
562   Объявляет — signed_size_type bytes = ::preadv(d, bufs, static_cast<int>(count), offset);
563   Вызывает get_last_error(ec, bytes < 0)
566   Если (bytes > 0)
567     Возвращает bytes
570   Если (bytes == 0)
572     Записывает в ec значение boost::asio::error::eof
573     Возвращает 0
577   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
580     Возвращает 0
583   Если (descriptor_ops::poll_read(d, 0, ec) < 0)
584     Возвращает 0
```

<a id="sym-1613679"></a>

## boost::asio::detail::descriptor_ops::sync_read_at1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 588 · function

```
std::size_t boost::asio::detail::descriptor_ops::sync_read_at1(int d,state_type state,uint64_t offset,void * data,std::size_t size,boost::system::error_code & ec)
```

AST · строки 588–632

```
591 Если (d == -1)
593   Записывает в ec значение boost::asio::error::bad_descriptor
594   Возвращает 0
598 Если (size == 0)
600   Вызывает boost::asio::error::clear(ec)
601   Возвращает 0
605 Цикл — for (;;)
608   Объявляет — signed_size_type bytes = ::pread(d, data, size, offset);
609   Вызывает get_last_error(ec, bytes < 0)
612   Если (bytes > 0)
613     Возвращает bytes
616   Если (bytes == 0)
618     Записывает в ec значение boost::asio::error::eof
619     Возвращает 0
623   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
626     Возвращает 0
629   Если (descriptor_ops::poll_read(d, 0, ec) < 0)
630     Возвращает 0
```

<a id="sym-1613680"></a>

## boost::asio::detail::descriptor_ops::non_blocking_read_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 634 · function

```
bool boost::asio::detail::descriptor_ops::non_blocking_read_at(int d,uint64_t offset,buf * bufs,std::size_t count,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 634–670

```
637 Цикл — for (;;)
640   Объявляет — signed_size_type bytes = ::preadv(d, bufs, static_cast<int>(count), offset);
641   Вызывает get_last_error(ec, bytes < 0)
644   Если (bytes == 0)
646     Записывает в ec значение boost::asio::error::eof
647     Возвращает true
651   Если (bytes > 0)
653     Записывает в bytes_transferred значение bytes
654     Возвращает true
658   Если (ec == boost::asio::error::interrupted)
659     Переходит к следующей итерации — continue;
662   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
664     Возвращает false
667   Записывает в bytes_transferred значение 0
668   Возвращает true
```

<a id="sym-1613681"></a>

## boost::asio::detail::descriptor_ops::non_blocking_read_at1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 672 · function

```
bool boost::asio::detail::descriptor_ops::non_blocking_read_at1(int d,uint64_t offset,void * data,std::size_t size,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 672–708

```
675 Цикл — for (;;)
678   Объявляет — signed_size_type bytes = ::pread(d, data, size, offset);
679   Вызывает get_last_error(ec, bytes < 0)
682   Если (bytes == 0)
684     Записывает в ec значение boost::asio::error::eof
685     Возвращает true
689   Если (bytes > 0)
691     Записывает в bytes_transferred значение bytes
692     Возвращает true
696   Если (ec == boost::asio::error::interrupted)
697     Переходит к следующей итерации — continue;
700   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
702     Возвращает false
705   Записывает в bytes_transferred значение 0
706   Возвращает true
```

<a id="sym-1613682"></a>

## boost::asio::detail::descriptor_ops::sync_write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 710 · function

```
std::size_t boost::asio::detail::descriptor_ops::sync_write_at(int d,state_type state,uint64_t offset,const buf * bufs,std::size_t count,bool all_empty,boost::system::error_code & ec)
```

AST · строки 710–749

```
714 Если (d == -1)
716   Записывает в ec значение boost::asio::error::bad_descriptor
717   Возвращает 0
721 Если (all_empty)
723   Вызывает boost::asio::error::clear(ec)
724   Возвращает 0
728 Цикл — for (;;)
731   Объявляет — signed_size_type bytes = ::pwritev(d, bufs, static_cast<int>(count), offset);
733   Вызывает get_last_error(ec, bytes < 0)
736   Если (bytes > 0)
737     Возвращает bytes
740   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
743     Возвращает 0
746   Если (descriptor_ops::poll_write(d, 0, ec) < 0)
747     Возвращает 0
```

<a id="sym-1613683"></a>

## boost::asio::detail::descriptor_ops::sync_write_at1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 751 · function

```
std::size_t boost::asio::detail::descriptor_ops::sync_write_at1(int d,state_type state,uint64_t offset,const void * data,std::size_t size,boost::system::error_code & ec)
```

AST · строки 751–788

```
754 Если (d == -1)
756   Записывает в ec значение boost::asio::error::bad_descriptor
757   Возвращает 0
761 Если (size == 0)
763   Вызывает boost::asio::error::clear(ec)
764   Возвращает 0
768 Цикл — for (;;)
771   Объявляет — signed_size_type bytes = ::pwrite(d, data, size, offset);
772   Вызывает get_last_error(ec, bytes < 0)
775   Если (bytes > 0)
776     Возвращает bytes
779   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
782     Возвращает 0
785   Если (descriptor_ops::poll_write(d, 0, ec) < 0)
786     Возвращает 0
```

<a id="sym-1613684"></a>

## boost::asio::detail::descriptor_ops::non_blocking_write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 790 · function

```
bool boost::asio::detail::descriptor_ops::non_blocking_write_at(int d,uint64_t offset,const buf * bufs,std::size_t count,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 790–821

```
794 Цикл — for (;;)
797   Объявляет — signed_size_type bytes = ::pwritev(d, bufs, static_cast<int>(count), offset);
799   Вызывает get_last_error(ec, bytes < 0)
802   Если (bytes >= 0)
804     Записывает в bytes_transferred значение bytes
805     Возвращает true
809   Если (ec == boost::asio::error::interrupted)
810     Переходит к следующей итерации — continue;
813   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
815     Возвращает false
818   Записывает в bytes_transferred значение 0
819   Возвращает true
```

<a id="sym-1613685"></a>

## boost::asio::detail::descriptor_ops::non_blocking_write_at1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 823 · function

```
bool boost::asio::detail::descriptor_ops::non_blocking_write_at1(int d,uint64_t offset,const void * data,std::size_t size,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 823–853

```
827 Цикл — for (;;)
830   Объявляет — signed_size_type bytes = ::pwrite(d, data, size, offset);
831   Вызывает get_last_error(ec, bytes < 0)
834   Если (bytes >= 0)
836     Записывает в bytes_transferred значение bytes
837     Возвращает true
841   Если (ec == boost::asio::error::interrupted)
842     Переходит к следующей итерации — continue;
845   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
847     Возвращает false
850   Записывает в bytes_transferred значение 0
851   Возвращает true
```

<a id="sym-1613686"></a>

## boost::asio::detail::descriptor_ops::ioctl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 857 · function

```
int boost::asio::detail::descriptor_ops::ioctl(int d,state_type & state,long cmd,ioctl_arg_type * arg,boost::system::error_code & ec)
```

AST · строки 857–894

```
860 Если (d == -1)
862   Записывает в ec значение boost::asio::error::bad_descriptor
863   Возвращает -1
866 Объявляет — int result = ::ioctl(d, cmd, arg);
867 Вызывает get_last_error(ec, result < 0)
869 Если (result >= 0)
877   Если (cmd == static_cast<long>(FIONBIO))
879     Если (*arg)
881       Обновляет state операцией |= с user_set_non_blocking
883     Иначе
888       Обновляет state операцией &= с ~(user_set_non_blocking | internal_non_blocking)
893 Возвращает result
```

<a id="sym-1613687"></a>

## boost::asio::detail::descriptor_ops::fcntl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 896 · function

```
int boost::asio::detail::descriptor_ops::fcntl(int d,int cmd,boost::system::error_code & ec)
```

AST · строки 896–907

```
898 Если (d == -1)
900   Записывает в ec значение boost::asio::error::bad_descriptor
901   Возвращает -1
904 Объявляет — int result = ::fcntl(d, cmd);
905 Вызывает get_last_error(ec, result < 0)
906 Возвращает result
```

<a id="sym-1613688"></a>

## boost::asio::detail::descriptor_ops::fcntl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 909 · function

```
int boost::asio::detail::descriptor_ops::fcntl(int d,int cmd,long arg,boost::system::error_code & ec)
```

AST · строки 909–920

```
911 Если (d == -1)
913   Записывает в ec значение boost::asio::error::bad_descriptor
914   Возвращает -1
917 Объявляет — int result = ::fcntl(d, cmd, arg);
918 Вызывает get_last_error(ec, result < 0)
919 Возвращает result
```

<a id="sym-1613689"></a>

## boost::asio::detail::descriptor_ops::poll_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 922 · function

```
int boost::asio::detail::descriptor_ops::poll_read(int d,state_type state,boost::system::error_code & ec)
```

AST · строки 922–941

```
924 Если (d == -1)
926   Записывает в ec значение boost::asio::error::bad_descriptor
927   Возвращает -1
930 Объявляет — pollfd fds;
931 Записывает в fds.fd значение d
932 Записывает в fds.events значение POLLIN
933 Записывает в fds.revents значение 0
934 Объявляет — int timeout = (state & user_set_non_blocking) ? 0 : -1;
935 Объявляет — int result = ::poll(&fds, 1, timeout);
936 Вызывает get_last_error(ec, result < 0)
937 Если (result == 0)
938   Если (state & user_set_non_blocking)
939     Записывает в ec значение boost::asio::error::would_block
940 Возвращает result
```

<a id="sym-1613690"></a>

## boost::asio::detail::descriptor_ops::poll_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 943 · function

```
int boost::asio::detail::descriptor_ops::poll_write(int d,state_type state,boost::system::error_code & ec)
```

AST · строки 943–962

```
945 Если (d == -1)
947   Записывает в ec значение boost::asio::error::bad_descriptor
948   Возвращает -1
951 Объявляет — pollfd fds;
952 Записывает в fds.fd значение d
953 Записывает в fds.events значение POLLOUT
954 Записывает в fds.revents значение 0
955 Объявляет — int timeout = (state & user_set_non_blocking) ? 0 : -1;
956 Объявляет — int result = ::poll(&fds, 1, timeout);
957 Вызывает get_last_error(ec, result < 0)
958 Если (result == 0)
959   Если (state & user_set_non_blocking)
960     Записывает в ec значение boost::asio::error::would_block
961 Возвращает result
```

<a id="sym-1613691"></a>

## boost::asio::detail::descriptor_ops::poll_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/descriptor_ops.ipp, строка 964 · function

```
int boost::asio::detail::descriptor_ops::poll_error(int d,state_type state,boost::system::error_code & ec)
```

AST · строки 964–983

```
966 Если (d == -1)
968   Записывает в ec значение boost::asio::error::bad_descriptor
969   Возвращает -1
972 Объявляет — pollfd fds;
973 Записывает в fds.fd значение d
974 Записывает в fds.events значение POLLPRI | POLLERR | POLLHUP
975 Записывает в fds.revents значение 0
976 Объявляет — int timeout = (state & user_set_non_blocking) ? 0 : -1;
977 Объявляет — int result = ::poll(&fds, 1, timeout);
978 Вызывает get_last_error(ec, result < 0)
979 Если (result == 0)
980   Если (state & user_set_non_blocking)
981     Записывает в ec значение boost::asio::error::would_block
982 Возвращает result
```

<a id="sym-1613692"></a>

## boost::asio::detail::dev_poll_reactor::post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.hpp, строка 30 · function

```
void boost::asio::detail::dev_poll_reactor::post_immediate_completion(operation * op,bool is_continuation) const
```

Передаёт управление scheduler_.post_immediate_completion с аргументами op, is_continuation. Сам вызов записан как отдельная инструкция.

AST · строки 30–34

```
33 Вызывает scheduler_.post_immediate_completion(op, is_continuation)
```

<a id="sym-1613693"></a>

## boost::asio::detail::dev_poll_reactor::add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.hpp, строка 37 · function

```
void boost::asio::detail::dev_poll_reactor::add_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_add_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает do_add_timer_queue(queue)
```

<a id="sym-1613694"></a>

## boost::asio::detail::dev_poll_reactor::remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.hpp, строка 43 · function

```
void boost::asio::detail::dev_poll_reactor::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_remove_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает do_remove_timer_queue(queue)
```

<a id="sym-1613695"></a>

## boost::asio::detail::dev_poll_reactor::schedule_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.hpp, строка 49 · function

```
void boost::asio::detail::dev_poll_reactor::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

AST · строки 49–65

```
53 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
55 Если (shutdown_)
57   Вызывает scheduler_.post_immediate_completion(op, false)
58   Завершает вызов без значения
61 Объявляет — bool earliest = queue.enqueue_timer(time, timer, op);
62 Вызывает scheduler_.work_started()
63 Если (earliest)
64   Вызывает interrupter_.interrupt()
```

<a id="sym-1613696"></a>

## boost::asio::detail::dev_poll_reactor::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.hpp, строка 68 · function

```
std::size_t boost::asio::detail::dev_poll_reactor::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled)
```

AST · строки 68–78

```
72 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
73 Объявляет — op_queue<operation> ops;
74 Объявляет — std::size_t n = queue.cancel_timer(timer, ops, max_cancelled);
75 Вызывает lock.unlock()
76 Вызывает scheduler_.post_deferred_completions(ops)
77 Возвращает n
```

<a id="sym-1613697"></a>

## boost::asio::detail::dev_poll_reactor::cancel_timer_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.hpp, строка 81 · function

```
void boost::asio::detail::dev_poll_reactor::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

AST · строки 81–90

```
85 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
86 Объявляет — op_queue<operation> ops;
87 Вызывает queue.cancel_timer_by_key(timer, ops, cancellation_key)
88 Вызывает lock.unlock()
89 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1613698"></a>

## boost::asio::detail::dev_poll_reactor::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.hpp, строка 93 · function

```
void boost::asio::detail::dev_poll_reactor::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

AST · строки 93–103

```
97 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
98 Объявляет — op_queue<operation> ops;
99 Вызывает queue.cancel_timer(target, ops)
100 Вызывает queue.move_timer(target, source)
101 Вызывает lock.unlock()
102 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1613699"></a>

## boost::asio::detail::dev_poll_reactor::dev_poll_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 34 · function

```
boost::asio::detail::dev_poll_reactor::dev_poll_reactor(boost::asio::execution_context & ctx)
```

AST · строки 34–48

```
35 Инициализирует — : boost::asio::detail::execution_context_service_base<dev_poll_reactor>(ctx), scheduler_(use_service<scheduler>(ctx)), mutex_(), dev_poll_fd_(do_dev_poll_create()), interrupter_(), shutdown_(false)
43 Объявляет — ::pollfd ev = { 0, 0, 0 };
44 Записывает в ev.fd значение interrupter_.read_descriptor()
45 Записывает в ev.events значение POLLIN | POLLERR
46 Записывает в ev.revents значение 0
47 Вызывает ::write(dev_poll_fd_, &ev, sizeof(ev))
```

<a id="sym-1613700"></a>

## boost::asio::detail::dev_poll_reactor::~dev_poll_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 50 · function

```
boost::asio::detail::dev_poll_reactor::~dev_poll_reactor()
```

AST · строки 50–54

```
52 Вызывает shutdown()
53 Вызывает ::close(dev_poll_fd_)
```

<a id="sym-1613701"></a>

## boost::asio::detail::dev_poll_reactor::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 56 · function

```
void boost::asio::detail::dev_poll_reactor::shutdown()
```

AST · строки 56–70

```
58 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
59 Записывает в shutdown_ значение true
60 Вызывает lock.unlock()
62 Объявляет — op_queue<operation> ops;
64 Цикл — for (int i = 0; i < max_ops; ++i)
65   Вызывает op_queue_[i].get_all_operations(ops)
67 Вызывает timer_queues_.get_all_timers(ops)
69 Вызывает scheduler_.abandon_operations(ops)
```

<a id="sym-1613702"></a>

## boost::asio::detail::dev_poll_reactor::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 72 · function

```
void boost::asio::detail::dev_poll_reactor::notify_fork(boost::asio::execution_context::fork_event fork_ev)
```

AST · строки 72–114

```
75 Если (fork_ev == boost::asio::execution_context::fork_child)
77   Объявляет — detail::mutex::scoped_lock lock(mutex_);
79   Если (dev_poll_fd_ != -1)
80     Вызывает ::close(dev_poll_fd_)
81   Записывает в dev_poll_fd_ значение -1
82   Записывает в dev_poll_fd_ значение do_dev_poll_create()
84   Вызывает interrupter_.recreate()
87   Объявляет — ::pollfd ev = { 0, 0, 0 };
88   Записывает в ev.fd значение interrupter_.read_descriptor()
89   Записывает в ev.events значение POLLIN | POLLERR
90   Записывает в ev.revents значение 0
91   Вызывает ::write(dev_poll_fd_, &ev, sizeof(ev))
95   Цикл — for (int i = 0; i < max_ops; ++i)
97     Объявляет — reactor_op_queue<socket_type>::iterator iter = op_queue_[i].begin();
98     Объявляет — reactor_op_queue<socket_type>::iterator end = op_queue_[i].end();
99     Цикл — for (; iter != end; ++iter)
101       Объявляет — ::pollfd& pending_ev = add_pending_event_change(iter->first);
102       Обновляет pending_ev.events операцией |= с POLLERR | POLLHUP
103       Выбор ветви — switch (i)
105         Ветка read_op
105           Обновляет pending_ev.events операцией |= с POLLIN
105           Выходит из ближайшего цикла или switch — break;
106         Ветка write_op
106           Обновляет pending_ev.events операцией |= с POLLOUT
106           Выходит из ближайшего цикла или switch — break;
107         Ветка except_op
107           Обновляет pending_ev.events операцией |= с POLLPRI
107           Выходит из ближайшего цикла или switch — break;
108         Ветка default
108           Выходит из ближайшего цикла или switch — break;
112   Вызывает interrupter_.interrupt()
```

<a id="sym-1613703"></a>

## boost::asio::detail::dev_poll_reactor::init_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 116 · function

```
void boost::asio::detail::dev_poll_reactor::init_task()
```

Передаёт управление scheduler_.init_task без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает scheduler_.init_task()
```

<a id="sym-1613704"></a>

## boost::asio::detail::dev_poll_reactor::register_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 121 · function

```
int boost::asio::detail::dev_poll_reactor::register_descriptor(socket_type,per_descriptor_data &)
```

AST · строки 121–124

```
123 Возвращает 0
```

<a id="sym-1613705"></a>

## boost::asio::detail::dev_poll_reactor::register_internal_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 126 · function

```
int boost::asio::detail::dev_poll_reactor::register_internal_descriptor(int op_type,socket_type descriptor,per_descriptor_data &,reactor_op * op)
```

AST · строки 126–144

```
129 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
131 Вызывает op_queue_[op_type].enqueue_operation(descriptor, op)
132 Объявляет — ::pollfd& ev = add_pending_event_change(descriptor);
133 Записывает в ev.events значение POLLERR | POLLHUP
134 Выбор ветви — switch (op_type)
136   Ветка read_op
136     Обновляет ev.events операцией |= с POLLIN
136     Выходит из ближайшего цикла или switch — break;
137   Ветка write_op
137     Обновляет ev.events операцией |= с POLLOUT
137     Выходит из ближайшего цикла или switch — break;
138   Ветка except_op
138     Обновляет ev.events операцией |= с POLLPRI
138     Выходит из ближайшего цикла или switch — break;
139   Ветка default
139     Выходит из ближайшего цикла или switch — break;
141 Вызывает interrupter_.interrupt()
143 Возвращает 0
```

<a id="sym-1613706"></a>

## boost::asio::detail::dev_poll_reactor::move_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 146 · function

```
void boost::asio::detail::dev_poll_reactor::move_descriptor(socket_type,dev_poll_reactor::per_descriptor_data &,dev_poll_reactor::per_descriptor_data &)
```

AST · строки 146–150

```
149 Пустое тело функции.
```

<a id="sym-1613707"></a>

## boost::asio::detail::dev_poll_reactor::call_post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 152 · function

```
void boost::asio::detail::dev_poll_reactor::call_post_immediate_completion(operation * op,bool is_continuation,const void * self)
```

AST · строки 152–157

```
155 Вызывает static_cast<const dev_poll_reactor*>(self)->post_immediate_completion( op, is_continuation)
```

<a id="sym-1613708"></a>

## boost::asio::detail::dev_poll_reactor::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 159 · function

```
void boost::asio::detail::dev_poll_reactor::start_op(int op_type,socket_type descriptor,dev_poll_reactor::per_descriptor_data &,reactor_op * op,bool is_continuation,bool allow_speculative,void (* on_immediate)(operation *,bool,const void *),const void * immediate_arg)
```

AST · строки 159–206

```
165 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
167 Если (shutdown_)
169   Вызывает on_immediate(op, is_continuation, immediate_arg)
170   Завершает вызов без значения
173 Если (allow_speculative)
175   Если (op_type != read_op || !op_queue_[except_op].has_operation(descriptor))
177     Если (!op_queue_[op_type].has_operation(descriptor))
179       Если (op->perform())
181         Вызывает lock.unlock()
182         Вызывает on_immediate(op, is_continuation, immediate_arg)
183         Завершает вызов без значения
189 Объявляет — bool first = op_queue_[op_type].enqueue_operation(descriptor, op);
190 Вызывает scheduler_.work_started()
191 Если (first)
193   Объявляет — ::pollfd& ev = add_pending_event_change(descriptor);
194   Записывает в ev.events значение POLLERR | POLLHUP
195   Если (op_type == read_op || op_queue_[read_op].has_operation(descriptor))
197     Обновляет ev.events операцией |= с POLLIN
198   Если (op_type == write_op || op_queue_[write_op].has_operation(descriptor))
200     Обновляет ev.events операцией |= с POLLOUT
201   Если (op_type == except_op || op_queue_[except_op].has_operation(descriptor))
203     Обновляет ev.events операцией |= с POLLPRI
204   Вызывает interrupter_.interrupt()
```

<a id="sym-1613709"></a>

## boost::asio::detail::dev_poll_reactor::cancel_ops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 208 · function

```
void boost::asio::detail::dev_poll_reactor::cancel_ops(socket_type descriptor,dev_poll_reactor::per_descriptor_data &)
```

AST · строки 208–213

```
211 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
212 Вызывает cancel_ops_unlocked(descriptor, boost::asio::error::operation_aborted)
```

<a id="sym-1613710"></a>

## boost::asio::detail::dev_poll_reactor::cancel_ops_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 215 · function

```
void boost::asio::detail::dev_poll_reactor::cancel_ops_by_key(socket_type descriptor,dev_poll_reactor::per_descriptor_data &,int op_type,void * cancellation_key)
```

AST · строки 215–226

```
219 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
220 Объявляет — op_queue<operation> ops;
221 Объявляет — bool need_interrupt = op_queue_[op_type].cancel_operations_by_key( descriptor, ops, cancellation_key, boost::asio::error::operation_aborted);
223 Вызывает scheduler_.post_deferred_completions(ops)
224 Если (need_interrupt)
225   Вызывает interrupter_.interrupt()
```

<a id="sym-1613711"></a>

## boost::asio::detail::dev_poll_reactor::deregister_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 228 · function

```
void boost::asio::detail::dev_poll_reactor::deregister_descriptor(socket_type descriptor,dev_poll_reactor::per_descriptor_data &,bool)
```

AST · строки 228–240

```
231 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
234 Объявляет — ::pollfd& ev = add_pending_event_change(descriptor);
235 Записывает в ev.events значение POLLREMOVE
236 Вызывает interrupter_.interrupt()
239 Вызывает cancel_ops_unlocked(descriptor, boost::asio::error::operation_aborted)
```

<a id="sym-1613712"></a>

## boost::asio::detail::dev_poll_reactor::deregister_internal_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 242 · function

```
void boost::asio::detail::dev_poll_reactor::deregister_internal_descriptor(socket_type descriptor,dev_poll_reactor::per_descriptor_data &)
```

AST · строки 242–260

```
245 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
249 Объявляет — ::pollfd ev = { 0, 0, 0 };
250 Записывает в ev.fd значение descriptor
251 Записывает в ev.events значение POLLREMOVE
252 Записывает в ev.revents значение 0
253 Вызывает ::write(dev_poll_fd_, &ev, sizeof(ev))
256 Объявляет — op_queue<operation> ops;
257 Объявляет — boost::system::error_code ec;
258 Цикл — for (int i = 0; i < max_ops; ++i)
259   Вызывает op_queue_[i].cancel_operations(descriptor, ops, ec)
```

<a id="sym-1613713"></a>

## boost::asio::detail::dev_poll_reactor::cleanup_descriptor_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 262 · function

```
void boost::asio::detail::dev_poll_reactor::cleanup_descriptor_data(dev_poll_reactor::per_descriptor_data &)
```

AST · строки 262–265

```
264 Пустое тело функции.
```

<a id="sym-1613714"></a>

## boost::asio::detail::dev_poll_reactor::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 267 · function

```
void boost::asio::detail::dev_poll_reactor::run(long usec,op_queue<operation> & ops)
```

AST · строки 267–390

```
269 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
273 Если (usec == 0 && op_queue_[read_op].empty() && op_queue_[write_op].empty() && op_queue_[except_op].empty() && timer_queues_.all_empty())
275   Завершает вызов без значения
278 Объявляет — std::size_t events_size = sizeof(::pollfd) * pending_event_changes_.size();
279 Если (events_size > 0)
281   Записывает в errno значение 0
282   Объявляет — int result = ::write(dev_poll_fd_, &pending_event_changes_[0], events_size);
284   Если (result != static_cast<int>(events_size))
286     Объявляет — boost::system::error_code ec = boost::system::error_code( errno, boost::asio::error::get_system_category());
288     Цикл — for (std::size_t i = 0; i < pending_event_changes_.size(); ++i)
290       Объявляет — int descriptor = pending_event_changes_[i].fd;
291       Цикл — for (int j = 0; j < max_ops; ++j)
292         Вызывает op_queue_[j].cancel_operations(descriptor, ops, ec)
295   Вызывает pending_event_changes_.clear()
296   Вызывает pending_event_change_index_.clear()
300 Объявляет — int timeout;
301 Если (usec == 0)
302   Записывает в timeout значение 0
303 Иначе
305   Записывает в timeout значение (usec < 0) ? -1 : ((usec - 1) / 1000 + 1)
306   Записывает в timeout значение get_timeout(timeout)
308 Вызывает lock.unlock()
311 Объявляет — ::pollfd events[128] = { { 0, 0, 0 } };
312 Объявляет — ::dvpoll dp = { 0, 0, 0 };
313 Записывает в dp.dp_fds значение events
314 Записывает в dp.dp_nfds значение 128
315 Записывает в dp.dp_timeout значение timeout
316 Объявляет — int num_events = ::ioctl(dev_poll_fd_, DP_POLL, &dp);
318 Вызывает lock.lock()
321 Цикл — for (int i = 0; i < num_events; ++i)
323   Объявляет — int descriptor = events[i].fd;
324   Если (descriptor == interrupter_.read_descriptor())
326     Вызывает interrupter_.reset()
328   Иначе
330     Объявляет — bool more_reads = false;
331     Объявляет — bool more_writes = false;
332     Объявляет — bool more_except = false;
336     Если (events[i].events & (POLLPRI | POLLERR | POLLHUP))
337       Записывает в more_except значение op_queue_[except_op].perform_operations(descriptor, ops)
339     Иначе
340       Записывает в more_except значение op_queue_[except_op].has_operation(descriptor)
342     Если (events[i].events & (POLLIN | POLLERR | POLLHUP))
343       Записывает в more_reads значение op_queue_[read_op].perform_operations(descriptor, ops)
344     Иначе
345       Записывает в more_reads значение op_queue_[read_op].has_operation(descriptor)
347     Если (events[i].events & (POLLOUT | POLLERR | POLLHUP))
348       Записывает в more_writes значение op_queue_[write_op].perform_operations(descriptor, ops)
349     Иначе
350       Записывает в more_writes значение op_queue_[write_op].has_operation(descriptor)
352     Если ((events[i].events & (POLLERR | POLLHUP)) != 0 && !more_except && !more_reads && !more_writes)
360       Объявляет — ::pollfd ev = { 0, 0, 0 };
361       Записывает в ev.fd значение descriptor
362       Записывает в ev.events значение POLLREMOVE
363       Записывает в ev.revents значение 0
364       Вызывает ::write(dev_poll_fd_, &ev, sizeof(ev))
366     Иначе
368       Объявляет — ::pollfd ev = { 0, 0, 0 };
369       Записывает в ev.fd значение descriptor
370       Записывает в ev.events значение POLLERR | POLLHUP
371       Если (more_reads)
372         Обновляет ev.events операцией |= с POLLIN
373       Если (more_writes)
374         Обновляет ev.events операцией |= с POLLOUT
375       Если (more_except)
376         Обновляет ev.events операцией |= с POLLPRI
377       Записывает в ev.revents значение 0
378       Объявляет — int result = ::write(dev_poll_fd_, &ev, sizeof(ev));
379       Если (result != sizeof(ev))
381         Объявляет — boost::system::error_code ec(errno, boost::asio::error::get_system_category());
383         Цикл — for (int j = 0; j < max_ops; ++j)
384           Вызывает op_queue_[j].cancel_operations(descriptor, ops, ec)
389 Вызывает timer_queues_.get_ready_timers(ops)
```

<a id="sym-1613715"></a>

## boost::asio::detail::dev_poll_reactor::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 392 · function

```
void boost::asio::detail::dev_poll_reactor::interrupt()
```

Передаёт управление interrupter_.interrupt без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 392–395

```
394 Вызывает interrupter_.interrupt()
```

<a id="sym-1613716"></a>

## boost::asio::detail::dev_poll_reactor::do_dev_poll_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 397 · function

```
int boost::asio::detail::dev_poll_reactor::do_dev_poll_create()
```

AST · строки 397–407

```
399 Объявляет — int fd = ::open("/dev/poll", O_RDWR);
400 Если (fd == -1)
402   Объявляет — boost::system::error_code ec(errno, boost::asio::error::get_system_category());
404   Вызывает boost::asio::detail::throw_error(ec, "/dev/poll")
406 Возвращает fd
```

<a id="sym-1613717"></a>

## boost::asio::detail::dev_poll_reactor::do_add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 409 · function

```
void boost::asio::detail::dev_poll_reactor::do_add_timer_queue(timer_queue_base & queue)
```

AST · строки 409–413

```
411 Объявляет — mutex::scoped_lock lock(mutex_);
412 Вызывает timer_queues_.insert(&queue)
```

<a id="sym-1613718"></a>

## boost::asio::detail::dev_poll_reactor::do_remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 415 · function

```
void boost::asio::detail::dev_poll_reactor::do_remove_timer_queue(timer_queue_base & queue)
```

AST · строки 415–419

```
417 Объявляет — mutex::scoped_lock lock(mutex_);
418 Вызывает timer_queues_.erase(&queue)
```

<a id="sym-1613719"></a>

## boost::asio::detail::dev_poll_reactor::get_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 421 · function

```
int boost::asio::detail::dev_poll_reactor::get_timeout(int msec)
```

AST · строки 421–428

```
425 Объявляет — const int max_msec = 5 * 60 * 1000;
426 Возвращает timer_queues_.wait_duration_msec( (msec < 0 || max_msec < msec) ? max_msec : msec)
```

<a id="sym-1613720"></a>

## boost::asio::detail::dev_poll_reactor::cancel_ops_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 430 · function

```
void boost::asio::detail::dev_poll_reactor::cancel_ops_unlocked(socket_type descriptor,const boost::system::error_code & ec)
```

AST · строки 430–441

```
433 Объявляет — bool need_interrupt = false;
434 Объявляет — op_queue<operation> ops;
435 Цикл — for (int i = 0; i < max_ops; ++i)
436   Записывает в need_interrupt значение op_queue_[i].cancel_operations( descriptor, ops, ec) || need_interrupt
438 Вызывает scheduler_.post_deferred_completions(ops)
439 Если (need_interrupt)
440   Вызывает interrupter_.interrupt()
```

<a id="sym-1613721"></a>

## boost::asio::detail::dev_poll_reactor::add_pending_event_change

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/dev_poll_reactor.ipp, строка 443 · function

```
::pollfd & boost::asio::detail::dev_poll_reactor::add_pending_event_change(int descriptor)
```

Границы Ctags · строки 443–461

```
445 Объявляет — hash_map<int, std::size_t>::iterator iter = pending_event_change_index_.find(descriptor);
447 Если (iter == pending_event_change_index_.end())
449   Объявляет — std::size_t index = pending_event_changes_.size();
450   Вызывает pending_event_changes_.reserve(pending_event_changes_.size() + 1)
451   Вызывает pending_event_change_index_.insert(std::make_pair(descriptor, index))
452   Вызывает pending_event_changes_.push_back(::pollfd())
453   Записывает в pending_event_changes_[index].fd значение descriptor
454   Записывает в pending_event_changes_[index].revents значение 0
455   Возвращает pending_event_changes_[index]
457 Иначе
459   Возвращает pending_event_changes_[iter->second]
```

<a id="sym-1613722"></a>

## boost::asio::detail::epoll_reactor::post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.hpp, строка 28 · function

```
void boost::asio::detail::epoll_reactor::post_immediate_completion(operation * op,bool is_continuation) const
```

Передаёт управление scheduler_.post_immediate_completion с аргументами op, is_continuation. Сам вызов записан как отдельная инструкция.

AST · строки 28–32

```
31 Вызывает scheduler_.post_immediate_completion(op, is_continuation)
```

<a id="sym-1613723"></a>

## boost::asio::detail::epoll_reactor::add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.hpp, строка 35 · function

```
void boost::asio::detail::epoll_reactor::add_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_add_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает do_add_timer_queue(queue)
```

<a id="sym-1613724"></a>

## boost::asio::detail::epoll_reactor::remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.hpp, строка 41 · function

```
void boost::asio::detail::epoll_reactor::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_remove_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает do_remove_timer_queue(queue)
```

<a id="sym-1613725"></a>

## boost::asio::detail::epoll_reactor::schedule_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.hpp, строка 47 · function

```
void boost::asio::detail::epoll_reactor::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

AST · строки 47–63

```
51 Объявляет — mutex::scoped_lock lock(mutex_);
53 Если (shutdown_)
55   Вызывает scheduler_.post_immediate_completion(op, false)
56   Завершает вызов без значения
59 Объявляет — bool earliest = queue.enqueue_timer(time, timer, op);
60 Вызывает scheduler_.work_started()
61 Если (earliest)
62   Вызывает update_timeout()
```

<a id="sym-1613726"></a>

## boost::asio::detail::epoll_reactor::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.hpp, строка 66 · function

```
std::size_t boost::asio::detail::epoll_reactor::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled)
```

AST · строки 66–76

```
70 Объявляет — mutex::scoped_lock lock(mutex_);
71 Объявляет — op_queue<operation> ops;
72 Объявляет — std::size_t n = queue.cancel_timer(timer, ops, max_cancelled);
73 Вызывает lock.unlock()
74 Вызывает scheduler_.post_deferred_completions(ops)
75 Возвращает n
```

<a id="sym-1613727"></a>

## boost::asio::detail::epoll_reactor::cancel_timer_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.hpp, строка 79 · function

```
void boost::asio::detail::epoll_reactor::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

AST · строки 79–88

```
83 Объявляет — mutex::scoped_lock lock(mutex_);
84 Объявляет — op_queue<operation> ops;
85 Вызывает queue.cancel_timer_by_key(timer, ops, cancellation_key)
86 Вызывает lock.unlock()
87 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1613728"></a>

## boost::asio::detail::epoll_reactor::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.hpp, строка 91 · function

```
void boost::asio::detail::epoll_reactor::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

AST · строки 91–101

```
95 Объявляет — mutex::scoped_lock lock(mutex_);
96 Объявляет — op_queue<operation> ops;
97 Вызывает queue.cancel_timer(target, ops)
98 Вызывает queue.move_timer(target, source)
99 Вызывает lock.unlock()
100 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1613729"></a>

## boost::asio::detail::epoll_reactor::epoll_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 40 · function

```
boost::asio::detail::epoll_reactor::epoll_reactor(boost::asio::execution_context & ctx)
```

AST · строки 40–71

```
41 Инициализирует — : execution_context_service_base<epoll_reactor>(ctx), scheduler_(use_service<scheduler>(ctx)), mutex_(config(ctx).get("reactor", "registration_locking", true), config(ctx).get("reactor", "registration_locking_spin_count", 0)), interrupter_(), epoll_fd_(do_epoll_create()), timer_fd_(do_timerfd_create()), shutdown_(false), io_locking_(config(ctx).get("reactor", "io_locking", true)), io_locking_spin_count_( config(ctx).get("reactor", "io_locking_spin_count", 0)), registered_descriptors_mutex_(mutex_.enabled(), mutex_.spin_count()), registered_descriptors_( config(ctx).get("reactor", "preallocated_io_objects", 0U), io_locking_, io_locking_spin_count_)
58 Объявляет — epoll_event ev = { 0, { 0 } };
59 Записывает в ev.events значение EPOLLIN | EPOLLERR | EPOLLET
60 Записывает в ev.data.ptr значение &interrupter_
61 Вызывает epoll_ctl(epoll_fd_, EPOLL_CTL_ADD, interrupter_.read_descriptor(), &ev)
62 Вызывает interrupter_.interrupt()
65 Если (timer_fd_ != -1)
67   Записывает в ev.events значение EPOLLIN | EPOLLERR
68   Записывает в ev.data.ptr значение &timer_fd_
69   Вызывает epoll_ctl(epoll_fd_, EPOLL_CTL_ADD, timer_fd_, &ev)
```

<a id="sym-1613730"></a>

## boost::asio::detail::epoll_reactor::~epoll_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 73 · function

```
boost::asio::detail::epoll_reactor::~epoll_reactor()
```

AST · строки 73–79

```
75 Если (epoll_fd_ != -1)
76   Вызывает close(epoll_fd_)
77 Если (timer_fd_ != -1)
78   Вызывает close(timer_fd_)
```

<a id="sym-1613731"></a>

## boost::asio::detail::epoll_reactor::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 81 · function

```
void boost::asio::detail::epoll_reactor::shutdown()
```

AST · строки 81–100

```
83 Объявляет — mutex::scoped_lock lock(mutex_);
84 Записывает в shutdown_ значение true
85 Вызывает lock.unlock()
87 Объявляет — op_queue<operation> ops;
89 Цикл с условием — while (descriptor_state* state = registered_descriptors_.first())
91   Цикл — for (int i = 0; i < max_ops; ++i)
92     Вызывает ops.push(state->op_queue_[i])
93   Записывает в state->shutdown_ значение true
94   Вызывает registered_descriptors_.free(state)
97 Вызывает timer_queues_.get_all_timers(ops)
99 Вызывает scheduler_.abandon_operations(ops)
```

<a id="sym-1613732"></a>

## boost::asio::detail::epoll_reactor::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 102 · function

```
void boost::asio::detail::epoll_reactor::notify_fork(boost::asio::execution_context::fork_event fork_ev)
```

AST · строки 102–156

```
105 Если (fork_ev == boost::asio::execution_context::fork_child)
107   Если (epoll_fd_ != -1)
108     Вызывает ::close(epoll_fd_)
109   Записывает в epoll_fd_ значение -1
110   Записывает в epoll_fd_ значение do_epoll_create()
112   Если (timer_fd_ != -1)
113     Вызывает ::close(timer_fd_)
114   Записывает в timer_fd_ значение -1
115   Записывает в timer_fd_ значение do_timerfd_create()
117   Вызывает interrupter_.recreate()
120   Объявляет — epoll_event ev = { 0, { 0 } };
121   Записывает в ev.events значение EPOLLIN | EPOLLERR | EPOLLET
122   Записывает в ev.data.ptr значение &interrupter_
123   Вызывает epoll_ctl(epoll_fd_, EPOLL_CTL_ADD, interrupter_.read_descriptor(), &ev)
124   Вызывает interrupter_.interrupt()
127   Если (timer_fd_ != -1)
129     Записывает в ev.events значение EPOLLIN | EPOLLERR
130     Записывает в ev.data.ptr значение &timer_fd_
131     Вызывает epoll_ctl(epoll_fd_, EPOLL_CTL_ADD, timer_fd_, &ev)
134   Вызывает update_timeout()
137   Объявляет — mutex::scoped_lock descriptors_lock(registered_descriptors_mutex_);
138   Цикл — for (descriptor_state* state = registered_descriptors_.first(); state != 0; state = state->next_)
141     Если (state->registered_events_ != 0)
143       Записывает в ev.events значение state->registered_events_
144       Записывает в ev.data.ptr значение state
145       Объявляет — int result = epoll_ctl(epoll_fd_, EPOLL_CTL_ADD, state->descriptor_, &ev);
147       Если (result != 0)
149         Объявляет — boost::system::error_code ec(errno, boost::asio::error::get_system_category());
151         Вызывает boost::asio::detail::throw_error(ec, "epoll re-registration")
```

<a id="sym-1613733"></a>

## boost::asio::detail::epoll_reactor::init_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 158 · function

```
void boost::asio::detail::epoll_reactor::init_task()
```

Передаёт управление scheduler_.init_task без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает scheduler_.init_task()
```

<a id="sym-1613734"></a>

## boost::asio::detail::epoll_reactor::register_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 163 · function

```
int boost::asio::detail::epoll_reactor::register_descriptor(socket_type descriptor,epoll_reactor::per_descriptor_data & descriptor_data)
```

AST · строки 163–202

```
166 Записывает в descriptor_data значение allocate_descriptor_state()
168 Вызывает BOOST_ASIO_HANDLER_REACTOR_REGISTRATION(( context(), static_cast<uintmax_t>(descriptor), reinterpret_cast<uintmax_t>(descriptor_data)))
173 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
175 Записывает в descriptor_data->reactor_ значение this
176 Записывает в descriptor_data->descriptor_ значение descriptor
177 Записывает в descriptor_data->shutdown_ значение false
178 Цикл — for (int i = 0; i < max_ops; ++i)
179   Записывает в descriptor_data->try_speculative_[i] значение true
182 Объявляет — epoll_event ev = { 0, { 0 } };
183 Записывает в ev.events значение EPOLLIN | EPOLLERR | EPOLLHUP | EPOLLPRI | EPOLLET
184 Записывает в descriptor_data->registered_events_ значение ev.events
185 Записывает в ev.data.ptr значение descriptor_data
186 Объявляет — int result = epoll_ctl(epoll_fd_, EPOLL_CTL_ADD, descriptor, &ev);
187 Если (result != 0)
189   Если (errno == EPERM)
195     Записывает в descriptor_data->registered_events_ значение 0
196     Возвращает 0
198   Возвращает errno
201 Возвращает 0
```

<a id="sym-1613735"></a>

## boost::asio::detail::epoll_reactor::register_internal_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 204 · function

```
int boost::asio::detail::epoll_reactor::register_internal_descriptor(int op_type,socket_type descriptor,epoll_reactor::per_descriptor_data & descriptor_data,reactor_op * op)
```

AST · строки 204–238

```
208 Записывает в descriptor_data значение allocate_descriptor_state()
210 Вызывает BOOST_ASIO_HANDLER_REACTOR_REGISTRATION(( context(), static_cast<uintmax_t>(descriptor), reinterpret_cast<uintmax_t>(descriptor_data)))
215 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
217 Записывает в descriptor_data->reactor_ значение this
218 Записывает в descriptor_data->descriptor_ значение descriptor
219 Записывает в descriptor_data->shutdown_ значение false
220 Вызывает descriptor_data->op_queue_[op_type].push(op)
221 Цикл — for (int i = 0; i < max_ops; ++i)
222   Записывает в descriptor_data->try_speculative_[i] значение true
225 Объявляет — epoll_event ev = { 0, { 0 } };
226 Записывает в ev.events значение EPOLLIN | EPOLLERR | EPOLLHUP | EPOLLPRI | EPOLLET
227 Записывает в descriptor_data->registered_events_ значение ev.events
228 Записывает в ev.data.ptr значение descriptor_data
229 Объявляет — int result = epoll_ctl(epoll_fd_, EPOLL_CTL_ADD, descriptor, &ev);
230 Если (result != 0)
233   Записывает в descriptor_data->registered_events_ значение 0
234   Возвращает errno
237 Возвращает 0
```

<a id="sym-1613736"></a>

## boost::asio::detail::epoll_reactor::move_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 240 · function

```
void boost::asio::detail::epoll_reactor::move_descriptor(socket_type,epoll_reactor::per_descriptor_data & target_descriptor_data,epoll_reactor::per_descriptor_data & source_descriptor_data)
```

AST · строки 240–246

```
244 Записывает в target_descriptor_data значение source_descriptor_data
245 Записывает в source_descriptor_data значение 0
```

<a id="sym-1613737"></a>

## boost::asio::detail::epoll_reactor::call_post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 248 · function

```
void boost::asio::detail::epoll_reactor::call_post_immediate_completion(operation * op,bool is_continuation,const void * self)
```

AST · строки 248–253

```
251 Вызывает static_cast<const epoll_reactor*>(self)->post_immediate_completion( op, is_continuation)
```

<a id="sym-1613738"></a>

## boost::asio::detail::epoll_reactor::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 255 · function

```
void boost::asio::detail::epoll_reactor::start_op(int op_type,socket_type descriptor,epoll_reactor::per_descriptor_data & descriptor_data,reactor_op * op,bool is_continuation,bool allow_speculative,void (* on_immediate)(operation *,bool,const void *),const void * immediate_arg)
```

AST · строки 255–345

```
261 Если (!descriptor_data)
263   Записывает в op->ec_ значение boost::asio::error::bad_descriptor
264   Вызывает on_immediate(op, is_continuation, immediate_arg)
265   Завершает вызов без значения
268 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
270 Если (descriptor_data->shutdown_)
272   Вызывает on_immediate(op, is_continuation, immediate_arg)
273   Завершает вызов без значения
276 Если (descriptor_data->op_queue_[op_type].empty())
278   Если (allow_speculative && (op_type != read_op || descriptor_data->op_queue_[except_op].empty()))
282     Если (descriptor_data->try_speculative_[op_type])
284       Если (reactor_op::status status = op->perform())
286         Если (status == reactor_op::done_and_exhausted)
287           Если (descriptor_data->registered_events_ != 0)
288             Записывает в descriptor_data->try_speculative_[op_type] значение false
289         Вызывает descriptor_lock.unlock()
290         Вызывает on_immediate(op, is_continuation, immediate_arg)
291         Завершает вызов без значения
295     Если (descriptor_data->registered_events_ == 0)
297       Записывает в op->ec_ значение boost::asio::error::operation_not_supported
298       Вызывает on_immediate(op, is_continuation, immediate_arg)
299       Завершает вызов без значения
302     Если (op_type == write_op)
304       Если ((descriptor_data->registered_events_ & EPOLLOUT) == 0)
306         Объявляет — epoll_event ev = { 0, { 0 } };
307         Записывает в ev.events значение descriptor_data->registered_events_ | EPOLLOUT
308         Записывает в ev.data.ptr значение descriptor_data
309         Если (epoll_ctl(epoll_fd_, EPOLL_CTL_MOD, descriptor, &ev) == 0)
311           Обновляет descriptor_data->registered_events_ операцией |= с ev.events
313         Иначе
315           Записывает в op->ec_ значение boost::system::error_code(errno, boost::asio::error::get_system_category())
317           Вызывает on_immediate(op, is_continuation, immediate_arg)
318           Завершает вызов без значения
323   Иначе
323     Если (descriptor_data->registered_events_ == 0)
325       Записывает в op->ec_ значение boost::asio::error::operation_not_supported
326       Вызывает on_immediate(op, is_continuation, immediate_arg)
327       Завершает вызов без значения
329     Иначе
331       Если (op_type == write_op)
333         Обновляет descriptor_data->registered_events_ операцией |= с EPOLLOUT
336       Объявляет — epoll_event ev = { 0, { 0 } };
337       Записывает в ev.events значение descriptor_data->registered_events_
338       Записывает в ev.data.ptr значение descriptor_data
339       Вызывает epoll_ctl(epoll_fd_, EPOLL_CTL_MOD, descriptor, &ev)
343 Вызывает descriptor_data->op_queue_[op_type].push(op)
344 Вызывает scheduler_.work_started()
```

<a id="sym-1613739"></a>

## boost::asio::detail::epoll_reactor::cancel_ops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 347 · function

```
void boost::asio::detail::epoll_reactor::cancel_ops(socket_type,epoll_reactor::per_descriptor_data & descriptor_data)
```

AST · строки 347–369

```
350 Если (!descriptor_data)
351   Завершает вызов без значения
353 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
355 Объявляет — op_queue<operation> ops;
356 Цикл — for (int i = 0; i < max_ops; ++i)
358   Цикл с условием — while (reactor_op* op = descriptor_data->op_queue_[i].front())
360     Записывает в op->ec_ значение boost::asio::error::operation_aborted
361     Вызывает descriptor_data->op_queue_[i].pop()
362     Вызывает ops.push(op)
366 Вызывает descriptor_lock.unlock()
368 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1613740"></a>

## boost::asio::detail::epoll_reactor::cancel_ops_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 371 · function

```
void boost::asio::detail::epoll_reactor::cancel_ops_by_key(socket_type,epoll_reactor::per_descriptor_data & descriptor_data,int op_type,void * cancellation_key)
```

AST · строки 371–398

```
375 Если (!descriptor_data)
376   Завершает вызов без значения
378 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
380 Объявляет — op_queue<operation> ops;
381 Объявляет — op_queue<reactor_op> other_ops;
382 Цикл с условием — while (reactor_op* op = descriptor_data->op_queue_[op_type].front())
384   Вызывает descriptor_data->op_queue_[op_type].pop()
385   Если (op->cancellation_key_ == cancellation_key)
387     Записывает в op->ec_ значение boost::asio::error::operation_aborted
388     Вызывает ops.push(op)
390   Иначе
391     Вызывает other_ops.push(op)
393 Вызывает descriptor_data->op_queue_[op_type].push(other_ops)
395 Вызывает descriptor_lock.unlock()
397 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1613741"></a>

## boost::asio::detail::epoll_reactor::deregister_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 400 · function

```
void boost::asio::detail::epoll_reactor::deregister_descriptor(socket_type descriptor,epoll_reactor::per_descriptor_data & descriptor_data,bool closing)
```

AST · строки 400–452

```
403 Если (!descriptor_data)
404   Завершает вызов без значения
406 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
408 Если (!descriptor_data->shutdown_)
410   Если (closing)
415   Иначе
415     Если (descriptor_data->registered_events_ != 0)
417       Объявляет — epoll_event ev = { 0, { 0 } };
418       Вызывает epoll_ctl(epoll_fd_, EPOLL_CTL_DEL, descriptor, &ev)
421   Объявляет — op_queue<operation> ops;
422   Цикл — for (int i = 0; i < max_ops; ++i)
424     Цикл с условием — while (reactor_op* op = descriptor_data->op_queue_[i].front())
426       Записывает в op->ec_ значение boost::asio::error::operation_aborted
427       Вызывает descriptor_data->op_queue_[i].pop()
428       Вызывает ops.push(op)
432   Записывает в descriptor_data->descriptor_ значение -1
433   Записывает в descriptor_data->shutdown_ значение true
435   Вызывает descriptor_lock.unlock()
437   Вызывает BOOST_ASIO_HANDLER_REACTOR_DEREGISTRATION(( context(), static_cast<uintmax_t>(descriptor), reinterpret_cast<uintmax_t>(descriptor_data)))
441   Вызывает scheduler_.post_deferred_completions(ops)
446 Иначе
450   Записывает в descriptor_data значение 0
```

<a id="sym-1613742"></a>

## boost::asio::detail::epoll_reactor::deregister_internal_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 454 · function

```
void boost::asio::detail::epoll_reactor::deregister_internal_descriptor(socket_type descriptor,epoll_reactor::per_descriptor_data & descriptor_data)
```

AST · строки 454–489

```
457 Если (!descriptor_data)
458   Завершает вызов без значения
460 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
462 Если (!descriptor_data->shutdown_)
464   Объявляет — epoll_event ev = { 0, { 0 } };
465   Вызывает epoll_ctl(epoll_fd_, EPOLL_CTL_DEL, descriptor, &ev)
467   Объявляет — op_queue<operation> ops;
468   Цикл — for (int i = 0; i < max_ops; ++i)
469     Вызывает ops.push(descriptor_data->op_queue_[i])
471   Записывает в descriptor_data->descriptor_ значение -1
472   Записывает в descriptor_data->shutdown_ значение true
474   Вызывает descriptor_lock.unlock()
476   Вызывает BOOST_ASIO_HANDLER_REACTOR_DEREGISTRATION(( context(), static_cast<uintmax_t>(descriptor), reinterpret_cast<uintmax_t>(descriptor_data)))
483 Иначе
487   Записывает в descriptor_data значение 0
```

<a id="sym-1613743"></a>

## boost::asio::detail::epoll_reactor::cleanup_descriptor_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 491 · function

```
void boost::asio::detail::epoll_reactor::cleanup_descriptor_data(per_descriptor_data & descriptor_data)
```

AST · строки 491–499

```
494 Если (descriptor_data)
496   Вызывает free_descriptor_state(descriptor_data)
497   Записывает в descriptor_data значение 0
```

<a id="sym-1613744"></a>

## boost::asio::detail::epoll_reactor::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 501 · function

```
void boost::asio::detail::epoll_reactor::run(long usec,op_queue<operation> & ops)
```

AST с фрагментами · строки 501–620

```
510 Объявляет — int timeout;
511 Если (usec == 0)
512   Записывает в timeout значение 0
513 Иначе
515   Записывает в timeout значение (usec < 0) ? -1 : ((usec - 1) / 1000 + 1)
516   Если (timer_fd_ == -1)
518     Объявляет — mutex::scoped_lock lock(mutex_);
519     Записывает в timeout значение get_timeout(timeout)
524 Объявляет — epoll_event events[128];
525 Объявляет — int num_events = epoll_wait(epoll_fd_, events, 128, timeout);
527 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
529   Цикл — for (int i = 0; i < num_events; ++i)
531     Объявляет — void* ptr = events[i].data.ptr;
532     Если (ptr == &interrupter_)
536     Ветка препроцессора — # if defined(BOOST_ASIO_HAS_TIMERFD)
537       Объявляет — else if (ptr == &timer_fd_)
542     Операция — else { unsigned event_mask = 0
545     Если ((events[i].events & EPOLLIN) != 0)
546       Обновляет event_mask операцией |= с BOOST_ASIO_HANDLER_REACTOR_READ_EVENT
547     Если ((events[i].events & EPOLLOUT))
548       Обновляет event_mask операцией |= с BOOST_ASIO_HANDLER_REACTOR_WRITE_EVENT
549     Если ((events[i].events & (EPOLLERR | EPOLLHUP)) != 0)
550       Обновляет event_mask операцией |= с BOOST_ASIO_HANDLER_REACTOR_ERROR_EVENT
551     Вызывает BOOST_ASIO_HANDLER_REACTOR_EVENTS((context(), reinterpret_cast<uintmax_t>(ptr), event_mask))
554   Фрагмент с неоднозначным синтаксисом — }
557 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_TIMERFD)
558   Объявляет — bool check_timers = (timer_fd_ == -1);
559   Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_TIMERFD)
560     Объявляет — bool check_timers = true;
564 Цикл — for (int i = 0; i < num_events; ++i)
566   Объявляет — void* ptr = events[i].data.ptr;
567   Если (ptr == &interrupter_)
574     Ветка препроцессора — #if defined(BOOST_ASIO_HAS_TIMERFD)
575       Если (timer_fd_ == -1)
576         Записывает в check_timers значение true
577       Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_TIMERFD)
578         Записывает в check_timers значение true
581   Ветка препроцессора — #if defined(BOOST_ASIO_HAS_TIMERFD)
582     Объявляет — else if (ptr == &timer_fd_)
584     Записывает в check_timers значение true
587   Операция — else { // The descriptor operation doesn't count as work in and of itself, so we
      // don't call work_started() here. This still allows the scheduler to // stop if the only remaining operations are descriptor operations. descriptor_state* descriptor_data = static_cast<descriptor_state*>(ptr)
593   Если (!ops.is_enqueued(descriptor_data))
595     Вызывает descriptor_data->set_ready_events(events[i].events)
596     Вызывает ops.push(descriptor_data)
598   Иначе
600     Вызывает descriptor_data->add_ready_events(events[i].events)
```

<a id="sym-1613745"></a>

## boost::asio::detail::epoll_reactor::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 622 · function

```
void boost::asio::detail::epoll_reactor::interrupt()
```

AST · строки 622–628

```
624 Объявляет — epoll_event ev = { 0, { 0 } };
625 Записывает в ev.events значение EPOLLIN | EPOLLERR | EPOLLET
626 Записывает в ev.data.ptr значение &interrupter_
627 Вызывает epoll_ctl(epoll_fd_, EPOLL_CTL_MOD, interrupter_.read_descriptor(), &ev)
```

<a id="sym-1613746"></a>

## boost::asio::detail::epoll_reactor::do_epoll_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 630 · function

```
int boost::asio::detail::epoll_reactor::do_epoll_create()
```

AST · строки 630–654

```
632 Ветка препроцессора — #if defined(EPOLL_CLOEXEC)
633   Объявляет — int fd = epoll_create1(EPOLL_CLOEXEC);
634   Ветка препроцессора — #else // defined(EPOLL_CLOEXEC)
635     Объявляет — int fd = -1;
636     Записывает в errno значение EINVAL
639 Если (fd == -1 && (errno == EINVAL || errno == ENOSYS))
641   Записывает в fd значение epoll_create(epoll_size)
642   Если (fd != -1)
643     Вызывает ::fcntl(fd, F_SETFD, FD_CLOEXEC)
646 Если (fd == -1)
648   Объявляет — boost::system::error_code ec(errno, boost::asio::error::get_system_category());
650   Вызывает boost::asio::detail::throw_error(ec, "epoll")
653 Возвращает fd
```

<a id="sym-1613747"></a>

## boost::asio::detail::epoll_reactor::do_timerfd_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 656 · function

```
int boost::asio::detail::epoll_reactor::do_timerfd_create()
```

AST · строки 656–677

```
658 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_TIMERFD)
659   Ветка препроцессора — # if defined(TFD_CLOEXEC)
660     Объявляет — int fd = timerfd_create(CLOCK_MONOTONIC, TFD_CLOEXEC);
661     Ветка препроцессора — # else // defined(TFD_CLOEXEC)
662       Объявляет — int fd = -1;
663       Записывает в errno значение EINVAL
666   Если (fd == -1 && errno == EINVAL)
668     Записывает в fd значение timerfd_create(CLOCK_MONOTONIC, 0)
669     Если (fd != -1)
670       Вызывает ::fcntl(fd, F_SETFD, FD_CLOEXEC)
673   Возвращает fd
674   Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_TIMERFD)
675     Возвращает -1
```

<a id="sym-1613748"></a>

## boost::asio::detail::epoll_reactor::allocate_descriptor_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 679 · function

```
epoll_reactor::descriptor_state * boost::asio::detail::epoll_reactor::allocate_descriptor_state()
```

AST · строки 679–683

```
681 Объявляет — mutex::scoped_lock descriptors_lock(registered_descriptors_mutex_);
682 Возвращает registered_descriptors_.alloc(io_locking_, io_locking_spin_count_)
```

<a id="sym-1613749"></a>

## boost::asio::detail::epoll_reactor::free_descriptor_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 685 · function

```
void boost::asio::detail::epoll_reactor::free_descriptor_state(epoll_reactor::descriptor_state * s)
```

AST · строки 685–689

```
687 Объявляет — mutex::scoped_lock descriptors_lock(registered_descriptors_mutex_);
688 Вызывает registered_descriptors_.free(s)
```

<a id="sym-1613750"></a>

## boost::asio::detail::epoll_reactor::do_add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 691 · function

```
void boost::asio::detail::epoll_reactor::do_add_timer_queue(timer_queue_base & queue)
```

AST · строки 691–695

```
693 Объявляет — mutex::scoped_lock lock(mutex_);
694 Вызывает timer_queues_.insert(&queue)
```

<a id="sym-1613751"></a>

## boost::asio::detail::epoll_reactor::do_remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 697 · function

```
void boost::asio::detail::epoll_reactor::do_remove_timer_queue(timer_queue_base & queue)
```

AST · строки 697–701

```
699 Объявляет — mutex::scoped_lock lock(mutex_);
700 Вызывает timer_queues_.erase(&queue)
```

<a id="sym-1613752"></a>

## boost::asio::detail::epoll_reactor::update_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 703 · function

```
void boost::asio::detail::epoll_reactor::update_timeout()
```

AST · строки 703–716

```
705 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_TIMERFD)
706   Если (timer_fd_ != -1)
708     Объявляет — itimerspec new_timeout;
709     Объявляет — itimerspec old_timeout;
710     Объявляет — int flags = get_timeout(new_timeout);
711     Вызывает timerfd_settime(timer_fd_, flags, &new_timeout, &old_timeout)
712     Завершает вызов без значения
715 Вызывает interrupt()
```

<a id="sym-1613753"></a>

## boost::asio::detail::epoll_reactor::get_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 718 · function

```
int boost::asio::detail::epoll_reactor::get_timeout(int msec)
```

AST · строки 718–725

```
722 Объявляет — const int max_msec = 5 * 60 * 1000;
723 Возвращает timer_queues_.wait_duration_msec( (msec < 0 || max_msec < msec) ? max_msec : msec)
```

<a id="sym-1613754"></a>

## boost::asio::detail::epoll_reactor::get_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 728 · function

```
int boost::asio::detail::epoll_reactor::get_timeout(itimerspec & ts)
```

AST · строки 728–738

```
730 Записывает в ts.it_interval.tv_sec значение 0
731 Записывает в ts.it_interval.tv_nsec значение 0
733 Объявляет — long usec = timer_queues_.wait_duration_usec(5 * 60 * 1000 * 1000);
734 Записывает в ts.it_value.tv_sec значение usec / 1000000
735 Записывает в ts.it_value.tv_nsec значение usec ? (usec % 1000000) * 1000 : 1
737 Возвращает usec ? 0 : TFD_TIMER_ABSTIME
```

<a id="sym-1613755"></a>

## boost::asio::detail::epoll_reactor::perform_io_cleanup_on_block_exit::perform_io_cleanup_on_block_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 743 · function

```
boost::asio::detail::epoll_reactor::perform_io_cleanup_on_block_exit::perform_io_cleanup_on_block_exit(epoll_reactor * r)
```

AST · строки 743–746

```
744 Инициализирует — : reactor_(r), first_op_(0)
745 Пустое тело функции.
```

<a id="sym-1613756"></a>

## boost::asio::detail::epoll_reactor::perform_io_cleanup_on_block_exit::~perform_io_cleanup_on_block_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 748 · function

```
boost::asio::detail::epoll_reactor::perform_io_cleanup_on_block_exit::~perform_io_cleanup_on_block_exit()
```

AST · строки 748–767

```
750 Если (first_op_)
753   Если (!ops_.empty())
754     Вызывает reactor_->scheduler_.post_deferred_completions(ops_)
760 Иначе
765   Вызывает reactor_->scheduler_.compensating_work_started()
```

<a id="sym-1613757"></a>

## boost::asio::detail::epoll_reactor::descriptor_state::descriptor_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 774 · function

```
boost::asio::detail::epoll_reactor::descriptor_state::descriptor_state(bool locking,int spin_count)
```

Границы Ctags · строки 774–778

```
777 Пустое тело функции.
```

<a id="sym-1613758"></a>

## boost::asio::detail::epoll_reactor::descriptor_state::perform_io

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 780 · function

```
operation * boost::asio::detail::epoll_reactor::descriptor_state::perform_io(uint32_t events)
```

Границы Ctags · строки 780–817

```
782 Вызывает mutex_.lock()
783 Объявляет — perform_io_cleanup_on_block_exit io_cleanup(reactor_);
784 Объявляет — mutex::scoped_lock descriptor_lock(mutex_, mutex::scoped_lock::adopt_lock);
788 Объявляет — static const int flag[max_ops] = { EPOLLIN, EPOLLOUT, EPOLLPRI };
789 Цикл — for (int j = max_ops - 1; j >= 0; --j)
791   Если (events & (flag[j] | EPOLLERR | EPOLLHUP))
793     Записывает в try_speculative_[j] значение true
794     Цикл с условием — while (reactor_op* op = op_queue_[j].front())
796       Если (reactor_op::status status = op->perform())
798         Вызывает op_queue_[j].pop()
799         Вызывает io_cleanup.ops_.push(op)
800         Если (status == reactor_op::done_and_exhausted)
802           Записывает в try_speculative_[j] значение false
803           Выходит из ближайшего цикла или switch — break;
806       Иначе
807         Выходит из ближайшего цикла или switch — break;
814 Записывает в io_cleanup.first_op_ значение io_cleanup.ops_.front()
815 Вызывает io_cleanup.ops_.pop()
816 Возвращает io_cleanup.first_op_
```

<a id="sym-1613759"></a>

## boost::asio::detail::epoll_reactor::descriptor_state::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/epoll_reactor.ipp, строка 819 · function

```
void boost::asio::detail::epoll_reactor::descriptor_state::do_complete(void * owner,operation * base,const boost::system::error_code & ec,std::size_t bytes_transferred)
```

Границы Ctags · строки 819–832

```
823 Если (owner)
825   Объявляет — descriptor_state* descriptor_data = static_cast<descriptor_state*>(base);
826   Объявляет — uint32_t events = static_cast<uint32_t>(bytes_transferred);
827   Если (operation* op = descriptor_data->perform_io(events))
829     Вызывает op->complete(owner, ec, 0)
```

<a id="sym-1613760"></a>

## boost::asio::detail::eventfd_select_interrupter::eventfd_select_interrupter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/eventfd_select_interrupter.ipp, строка 42 · function

```
boost::asio::detail::eventfd_select_interrupter::eventfd_select_interrupter()
```

Передаёт управление open_descriptors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает open_descriptors()
```

<a id="sym-1613761"></a>

## boost::asio::detail::eventfd_select_interrupter::open_descriptors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/eventfd_select_interrupter.ipp, строка 47 · function

```
void boost::asio::detail::eventfd_select_interrupter::open_descriptors()
```

AST · строки 47–94

```
49 Ветка препроцессора — #if __GLIBC__ == 2 && __GLIBC_MINOR__ < 8 && !defined(__UCLIBC__)
50   Записывает в write_descriptor_ значение read_descriptor_ = syscall(__NR_eventfd, 0)
51   Если (read_descriptor_ != -1)
53     Вызывает ::fcntl(read_descriptor_, F_SETFL, O_NONBLOCK)
54     Вызывает ::fcntl(read_descriptor_, F_SETFD, FD_CLOEXEC)
56   Ветка препроцессора — #else // __GLIBC__ == 2 && __GLIBC_MINOR__ < 8 && !defined(__UCLIBC__)
57     Ветка препроцессора — # if defined(EFD_CLOEXEC) && defined(EFD_NONBLOCK)
58       Записывает в write_descriptor_ значение read_descriptor_ = ::eventfd(0, EFD_CLOEXEC | EFD_NONBLOCK)
60       Ветка препроцессора — # else // defined(EFD_CLOEXEC) && defined(EFD_NONBLOCK)
61         Записывает в errno значение EINVAL
62         Записывает в write_descriptor_ значение read_descriptor_ = -1
64     Если (read_descriptor_ == -1 && errno == EINVAL)
66       Записывает в write_descriptor_ значение read_descriptor_ = ::eventfd(0, 0)
67       Если (read_descriptor_ != -1)
69         Вызывает ::fcntl(read_descriptor_, F_SETFL, O_NONBLOCK)
70         Вызывает ::fcntl(read_descriptor_, F_SETFD, FD_CLOEXEC)
75 Если (read_descriptor_ == -1)
77   Объявляет — int pipe_fds[2];
78   Если (pipe(pipe_fds) == 0)
80     Записывает в read_descriptor_ значение pipe_fds[0]
81     Вызывает ::fcntl(read_descriptor_, F_SETFL, O_NONBLOCK)
82     Вызывает ::fcntl(read_descriptor_, F_SETFD, FD_CLOEXEC)
83     Записывает в write_descriptor_ значение pipe_fds[1]
84     Вызывает ::fcntl(write_descriptor_, F_SETFL, O_NONBLOCK)
85     Вызывает ::fcntl(write_descriptor_, F_SETFD, FD_CLOEXEC)
87   Иначе
89     Объявляет — boost::system::error_code ec(errno, boost::asio::error::get_system_category());
91     Вызывает boost::asio::detail::throw_error(ec, "eventfd_select_interrupter")
```

<a id="sym-1613762"></a>

## boost::asio::detail::eventfd_select_interrupter::~eventfd_select_interrupter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/eventfd_select_interrupter.ipp, строка 96 · function

```
boost::asio::detail::eventfd_select_interrupter::~eventfd_select_interrupter()
```

Передаёт управление close_descriptors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает close_descriptors()
```

<a id="sym-1613763"></a>

## boost::asio::detail::eventfd_select_interrupter::close_descriptors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/eventfd_select_interrupter.ipp, строка 101 · function

```
void boost::asio::detail::eventfd_select_interrupter::close_descriptors()
```

AST · строки 101–107

```
103 Если (write_descriptor_ != -1 && write_descriptor_ != read_descriptor_)
104   Вызывает ::close(write_descriptor_)
105 Если (read_descriptor_ != -1)
106   Вызывает ::close(read_descriptor_)
```

<a id="sym-1613764"></a>

## boost::asio::detail::eventfd_select_interrupter::recreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/eventfd_select_interrupter.ipp, строка 109 · function

```
void boost::asio::detail::eventfd_select_interrupter::recreate()
```

AST · строки 109–117

```
111 Вызывает close_descriptors()
113 Записывает в write_descriptor_ значение -1
114 Записывает в read_descriptor_ значение -1
116 Вызывает open_descriptors()
```

<a id="sym-1613765"></a>

## boost::asio::detail::eventfd_select_interrupter::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/eventfd_select_interrupter.ipp, строка 119 · function

```
void boost::asio::detail::eventfd_select_interrupter::interrupt()
```

AST · строки 119–124

```
121 Объявляет — uint64_t counter(1UL);
122 Объявляет — int result = ::write(write_descriptor_, &counter, sizeof(uint64_t));
123 Операция — (void)result
```

<a id="sym-1613766"></a>

## boost::asio::detail::eventfd_select_interrupter::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/eventfd_select_interrupter.ipp, строка 126 · function

```
bool boost::asio::detail::eventfd_select_interrupter::reset()
```

AST · строки 126–163

```
128 Если (write_descriptor_ == read_descriptor_)
130   Цикл — for (;;)
133     Объявляет — uint64_t counter(0);
134     Записывает в errno значение 0
135     Объявляет — int bytes_read = ::read(read_descriptor_, &counter, sizeof(uint64_t));
136     Если (bytes_read < 0 && errno == EINTR)
137       Переходит к следующей итерации — continue;
138     Возвращает true
141 Иначе
143   Цикл — for (;;)
146     Объявляет — char data[1024];
147     Объявляет — int bytes_read = ::read(read_descriptor_, data, sizeof(data));
148     Если (bytes_read == sizeof(data))
149       Переходит к следующей итерации — continue;
150     Если (bytes_read > 0)
151       Возвращает true
152     Если (bytes_read == 0)
153       Возвращает false
154     Если (errno == EINTR)
155       Переходит к следующей итерации — continue;
156     Если (errno == EWOULDBLOCK)
157       Возвращает true
158     Если (errno == EAGAIN)
159       Возвращает true
160     Возвращает false
```

<a id="sym-1613767"></a>

## boost::asio::detail::handler_tracking_timestamp::handler_tracking_timestamp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 50 · function

```
boost::asio::detail::handler_tracking_timestamp::handler_tracking_timestamp()
```

AST · строки 50–58

```
52 Операция — typedef chrono_time_traits<chrono::system_clock, boost::asio::wait_traits<chrono::system_clock>> traits_helper;
54 Объявляет — traits_helper::posix_time_duration now( chrono::system_clock::now().time_since_epoch());
56 Записывает в seconds значение static_cast<uint64_t>(now.total_seconds())
57 Записывает в microseconds значение static_cast<uint64_t>(now.total_microseconds() % 1000000)
```

<a id="sym-1613768"></a>

## boost::asio::detail::handler_tracking::get_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 69 · function

```
handler_tracking::tracking_state * boost::asio::detail::handler_tracking::get_state()
```

AST · строки 69–73

```
71 Объявляет — static tracking_state state = { BOOST_ASIO_STATIC_MUTEX_INIT, 1, 0, 0 };
72 Возвращает &state
```

<a id="sym-1613769"></a>

## boost::asio::detail::handler_tracking::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 75 · function

```
void boost::asio::detail::handler_tracking::init()
```

AST · строки 75–86

```
77 Объявляет — static tracking_state* state = get_state();
79 Вызывает state->mutex_.init()
81 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
82 Если (state->current_completion_ == 0)
83   Записывает в state->current_completion_ значение new tss_ptr<completion>
84 Если (state->current_location_ == 0)
85   Записывает в state->current_location_ значение new tss_ptr<location>
```

<a id="sym-1613770"></a>

## boost::asio::detail::handler_tracking::location::location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 88 · function

```
boost::asio::detail::handler_tracking::location::location(const char * file,int line,const char * func)
```

Границы Ctags · строки 88–97

```
95 Если (file_)
96   Записывает в *get_state()->current_location_ значение this
```

<a id="sym-1613771"></a>

## boost::asio::detail::handler_tracking::location::~location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 99 · function

```
boost::asio::detail::handler_tracking::location::~location()
```

Границы Ctags · строки 99–103

```
101 Если (file_)
102   Записывает в *get_state()->current_location_ значение next_
```

<a id="sym-1613772"></a>

## boost::asio::detail::handler_tracking::creation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 105 · function

```
void boost::asio::detail::handler_tracking::creation(execution_context &,handler_tracking::tracked_handler & h,const char * object_type,void * object,uintmax_t,const char * op_name)
```

AST с фрагментами · строки 105–148

```
110 Объявляет — static tracking_state* state = get_state();
112 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
113 Записывает в h.id_ значение state->next_id_++
114 Вызывает lock.unlock()
116 Объявляет — handler_tracking_timestamp timestamp;
118 Объявляет — uint64_t current_id = 0;
119 Если (completion* current_completion = *state->current_completion_)
120   Записывает в current_id значение current_completion->id_
122 Цикл — for (location* current_location = *state->current_location_; current_location; current_location = current_location->next_)
125   Фрагмент с неоднозначным синтаксисом — write_line( #if defined(BOOST_ASIO_WINDOWS) "@asio|%I64u.%06I64u|%I64u^%I64u|%s%s%.80s%s(%.80s:%d)\n", #else // defined(BOOST_ASIO_WINDOWS) "@asio|%llu.%06llu|%llu^%llu|%s%s%.80s%s(%.80s:%d)\n", #endif // defined(BOOST_ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, current_id, h.id_, current_location == *state->current_location_ ? "in " : "called from ", current_location->func_ ? "'" : "", current_location->func_ ? current_location->func_ : "", current_location->func_ ? "' " : "", current_location->file_, current_location->line_); } write_line( #if defined(BOOST_ASIO_WINDOWS) "@asio|%I64u.%06I64u|%I64u*%I64u|%.20s@%p.%.50s\n", #else // defined(BOOST_ASIO_WINDOWS) "@asio|%llu.%06llu|%llu*%llu|%.20s@%p.%.50s\n", #endif // defined(BOOST_ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, current_id, h.id_, object_type, object, op_name);
```

<a id="sym-1613773"></a>

## boost::asio::detail::handler_tracking::completion::completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 150 · function

```
boost::asio::detail::handler_tracking::completion::completion(const handler_tracking::tracked_handler & h)
```

Границы Ctags · строки 150–157

```
156 Записывает в *get_state()->current_completion_ значение this
```

<a id="sym-1613774"></a>

## boost::asio::detail::handler_tracking::completion::~completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 159 · function

```
boost::asio::detail::handler_tracking::completion::~completion()
```

Границы Ctags с фрагментами · строки 159–176

```
161 Если (id_)
163   Объявляет — handler_tracking_timestamp timestamp;
165   Фрагмент с неоднозначным синтаксисом — write_line(
166   Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS)
167     Операция — "@asio|%I64u.%06I64u|%c%I64u|\n", #else // defined(BOOST_ASIO_WINDOWS) "@asio|%llu.%06llu|%c%llu|\n", #endif // defined(BOOST_ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, invoked_ ? '!' : '~', id_
175 Записывает в *get_state()->current_completion_ значение next_
```

<a id="sym-1613775"></a>

## boost::asio::detail::handler_tracking::completion::invocation_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 178 · function

```
void boost::asio::detail::handler_tracking::completion::invocation_begin()
```

Границы Ctags с фрагментами · строки 178–191

```
180 Объявляет — handler_tracking_timestamp timestamp;
182 Фрагмент с неоднозначным синтаксисом — write_line(
183 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS)
184   Операция — "@asio|%I64u.%06I64u|>%I64u|\n", #else // defined(BOOST_ASIO_WINDOWS) "@asio|%llu.%06llu|>%llu|\n", #endif // defined(BOOST_ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, id_
190   Записывает в invoked_ значение true
```

<a id="sym-1613776"></a>

## boost::asio::detail::handler_tracking::completion::invocation_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 193 · function

```
void boost::asio::detail::handler_tracking::completion::invocation_begin(const boost::system::error_code & ec)
```

Границы Ctags с фрагментами · строки 193–208

```
196 Объявляет — handler_tracking_timestamp timestamp;
198 Фрагмент с неоднозначным синтаксисом — write_line(
199 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS)
200   Операция — "@asio|%I64u.%06I64u|>%I64u|ec=%.20s:%d\n", #else // defined(BOOST_ASIO_WINDOWS) "@asio|%llu.%06llu|>%llu|ec=%.20s:%d\n", #endif // defined(BOOST_ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, id_, ec.category().name(), ec.value()
207   Записывает в invoked_ значение true
```

<a id="sym-1613777"></a>

## boost::asio::detail::handler_tracking::completion::invocation_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 210 · function

```
void boost::asio::detail::handler_tracking::completion::invocation_begin(const boost::system::error_code & ec,std::size_t bytes_transferred)
```

Границы Ctags с фрагментами · строки 210–226

```
213 Объявляет — handler_tracking_timestamp timestamp;
215 Фрагмент с неоднозначным синтаксисом — write_line(
216 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS)
217   Операция — "@asio|%I64u.%06I64u|>%I64u|ec=%.20s:%d,bytes_transferred=%I64u\n", #else // defined(BOOST_ASIO_WINDOWS) "@asio|%llu.%06llu|>%llu|ec=%.20s:%d,bytes_transferred=%llu\n", #endif // defined(BOOST_ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, id_, ec.category().name(), ec.value(), static_cast<uint64_t>(bytes_transferred)
225   Записывает в invoked_ значение true
```

<a id="sym-1613778"></a>

## boost::asio::detail::handler_tracking::completion::invocation_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 228 · function

```
void boost::asio::detail::handler_tracking::completion::invocation_begin(const boost::system::error_code & ec,int signal_number)
```

Границы Ctags с фрагментами · строки 228–243

```
231 Объявляет — handler_tracking_timestamp timestamp;
233 Фрагмент с неоднозначным синтаксисом — write_line(
234 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS)
235   Операция — "@asio|%I64u.%06I64u|>%I64u|ec=%.20s:%d,signal_number=%d\n", #else // defined(BOOST_ASIO_WINDOWS) "@asio|%llu.%06llu|>%llu|ec=%.20s:%d,signal_number=%d\n", #endif // defined(BOOST_ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, id_, ec.category().name(), ec.value(), signal_number
242   Записывает в invoked_ значение true
```

<a id="sym-1613779"></a>

## boost::asio::detail::handler_tracking::completion::invocation_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 245 · function

```
void boost::asio::detail::handler_tracking::completion::invocation_begin(const boost::system::error_code & ec,const char * arg)
```

Границы Ctags с фрагментами · строки 245–260

```
248 Объявляет — handler_tracking_timestamp timestamp;
250 Фрагмент с неоднозначным синтаксисом — write_line(
251 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS)
252   Операция — "@asio|%I64u.%06I64u|>%I64u|ec=%.20s:%d,%.50s\n", #else // defined(BOOST_ASIO_WINDOWS) "@asio|%llu.%06llu|>%llu|ec=%.20s:%d,%.50s\n", #endif // defined(BOOST_ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, id_, ec.category().name(), ec.value(), arg
259   Записывает в invoked_ значение true
```

<a id="sym-1613780"></a>

## boost::asio::detail::handler_tracking::completion::invocation_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 262 · function

```
void boost::asio::detail::handler_tracking::completion::invocation_end()
```

Границы Ctags с фрагментами · строки 262–278

```
264 Если (id_)
266   Объявляет — handler_tracking_timestamp timestamp;
268   Фрагмент с неоднозначным синтаксисом — write_line(
269   Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS)
270     Операция — "@asio|%I64u.%06I64u|<%I64u|\n", #else // defined(BOOST_ASIO_WINDOWS) "@asio|%llu.%06llu|<%llu|\n", #endif // defined(BOOST_ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, id_
276     Записывает в id_ значение 0
```

<a id="sym-1613781"></a>

## boost::asio::detail::handler_tracking::operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 280 · function

```
void boost::asio::detail::handler_tracking::operation(execution_context &,const char * object_type,void * object,uintmax_t,const char * op_name)
```

AST с фрагментами · строки 280–300

```
284 Объявляет — static tracking_state* state = get_state();
286 Объявляет — handler_tracking_timestamp timestamp;
288 Объявляет — unsigned long long current_id = 0;
289 Если (completion* current_completion = *state->current_completion_)
290   Записывает в current_id значение current_completion->id_
292 Фрагмент с неоднозначным синтаксисом — write_line(
293 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS)
294   Операция — "@asio|%I64u.%06I64u|%I64u|%.20s@%p.%.50s\n", #else // defined(BOOST_ASIO_WINDOWS) "@asio|%llu.%06llu|%llu|%.20s@%p.%.50s\n", #endif // defined(BOOST_ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, current_id, object_type, object, op_name
```

<a id="sym-1613782"></a>

## boost::asio::detail::handler_tracking::reactor_registration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 302 · function

```
void boost::asio::detail::handler_tracking::reactor_registration(execution_context &,uintmax_t,uintmax_t)
```

AST · строки 302–305

```
304 Пустое тело функции.
```

<a id="sym-1613783"></a>

## boost::asio::detail::handler_tracking::reactor_deregistration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 307 · function

```
void boost::asio::detail::handler_tracking::reactor_deregistration(execution_context &,uintmax_t,uintmax_t)
```

AST · строки 307–310

```
309 Пустое тело функции.
```

<a id="sym-1613784"></a>

## boost::asio::detail::handler_tracking::reactor_events

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 312 · function

```
void boost::asio::detail::handler_tracking::reactor_events(execution_context &,uintmax_t,unsigned)
```

AST · строки 312–315

```
314 Пустое тело функции.
```

<a id="sym-1613785"></a>

## boost::asio::detail::handler_tracking::reactor_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 317 · function

```
void boost::asio::detail::handler_tracking::reactor_operation(const tracked_handler & h,const char * op_name,const boost::system::error_code & ec)
```

AST с фрагментами · строки 317–331

```
321 Объявляет — handler_tracking_timestamp timestamp;
323 Фрагмент с неоднозначным синтаксисом — write_line(
324 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS)
325   Операция — "@asio|%I64u.%06I64u|.%I64u|%s,ec=%.20s:%d\n", #else // defined(BOOST_ASIO_WINDOWS) "@asio|%llu.%06llu|.%llu|%s,ec=%.20s:%d\n", #endif // defined(BOOST_ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, h.id_, op_name, ec.category().name(), ec.value()
```

<a id="sym-1613786"></a>

## boost::asio::detail::handler_tracking::reactor_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 333 · function

```
void boost::asio::detail::handler_tracking::reactor_operation(const tracked_handler & h,const char * op_name,const boost::system::error_code & ec,std::size_t bytes_transferred)
```

AST с фрагментами · строки 333–348

```
337 Объявляет — handler_tracking_timestamp timestamp;
339 Фрагмент с неоднозначным синтаксисом — write_line(
340 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS)
341   Операция — "@asio|%I64u.%06I64u|.%I64u|%s,ec=%.20s:%d,bytes_transferred=%I64u\n", #else // defined(BOOST_ASIO_WINDOWS) "@asio|%llu.%06llu|.%llu|%s,ec=%.20s:%d,bytes_transferred=%llu\n", #endif // defined(BOOST_ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, h.id_, op_name, ec.category().name(), ec.value(), static_cast<uint64_t>(bytes_transferred)
```

<a id="sym-1613787"></a>

## boost::asio::detail::handler_tracking::write_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/handler_tracking.ipp, строка 350 · function

```
void boost::asio::detail::handler_tracking::write_line(const char * format,...)
```

AST · строки 350–379

```
352 Объявляет — using namespace std;
354 Объявляет — va_list args;
355 Вызывает va_start(args, format)
357 Объявляет — char line[256] = "";
358 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_SNPRINTF)
359   Объявляет — int length = vsnprintf(line, sizeof(line), format, args);
360   Ветка препроцессора — #elif defined(BOOST_ASIO_HAS_SECURE_RTL)
361     Объявляет — int length = vsprintf_s(line, sizeof(line), format, args);
362     Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_SECURE_RTL)
363       Объявляет — int length = vsprintf(line, format, args);
366 Вызывает va_end(args)
368 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_RUNTIME)
369   Объявляет — wchar_t wline[256] = L"";
370   Вызывает mbstowcs_s(0, wline, sizeof(wline) / sizeof(wchar_t), line, length)
371   Вызывает ::OutputDebugStringW(wline)
372   Ветка препроцессора — #elif defined(BOOST_ASIO_WINDOWS)
373     Объявляет — HANDLE stderr_handle = ::GetStdHandle(STD_ERROR_HANDLE);
374     Объявляет — DWORD bytes_written = 0;
375     Вызывает ::WriteFile(stderr_handle, line, length, &bytes_written, 0)
376     Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS)
377       Вызывает ::write(STDERR_FILENO, line, length)
```

<a id="sym-1613788"></a>

## boost::asio::detail::io_uring_descriptor_service::io_uring_descriptor_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_descriptor_service.ipp, строка 31 · function

```
boost::asio::detail::io_uring_descriptor_service::io_uring_descriptor_service(execution_context & context)
```

AST · строки 31–37

```
33 Инициализирует — : execution_context_service_base<io_uring_descriptor_service>(context), io_uring_service_(boost::asio::use_service<io_uring_service>(context))
36 Вызывает io_uring_service_.init_task()
```

<a id="sym-1613789"></a>

## boost::asio::detail::io_uring_descriptor_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_descriptor_service.ipp, строка 39 · function

```
void boost::asio::detail::io_uring_descriptor_service::shutdown()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1613790"></a>

## boost::asio::detail::io_uring_descriptor_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_descriptor_service.ipp, строка 43 · function

```
void boost::asio::detail::io_uring_descriptor_service::construct(io_uring_descriptor_service::implementation_type & impl)
```

AST · строки 43–49

```
46 Записывает в impl.descriptor_ значение -1
47 Записывает в impl.state_ значение 0
48 Записывает в impl.io_object_data_ значение 0
```

<a id="sym-1613791"></a>

## boost::asio::detail::io_uring_descriptor_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_descriptor_service.ipp, строка 51 · function

```
void boost::asio::detail::io_uring_descriptor_service::move_construct(io_uring_descriptor_service::implementation_type & impl,io_uring_descriptor_service::implementation_type & other_impl)
```

AST · строки 51–64

```
56 Записывает в impl.descriptor_ значение other_impl.descriptor_
57 Записывает в other_impl.descriptor_ значение -1
59 Записывает в impl.state_ значение other_impl.state_
60 Записывает в other_impl.state_ значение 0
62 Записывает в impl.io_object_data_ значение other_impl.io_object_data_
63 Записывает в other_impl.io_object_data_ значение 0
```

<a id="sym-1613792"></a>

## boost::asio::detail::io_uring_descriptor_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_descriptor_service.ipp, строка 66 · function

```
void boost::asio::detail::io_uring_descriptor_service::move_assign(io_uring_descriptor_service::implementation_type & impl,io_uring_descriptor_service &,io_uring_descriptor_service::implementation_type & other_impl)
```

AST · строки 66–81

```
71 Вызывает destroy(impl)
73 Записывает в impl.descriptor_ значение other_impl.descriptor_
74 Записывает в other_impl.descriptor_ значение -1
76 Записывает в impl.state_ значение other_impl.state_
77 Записывает в other_impl.state_ значение 0
79 Записывает в impl.io_object_data_ значение other_impl.io_object_data_
80 Записывает в other_impl.io_object_data_ значение 0
```

<a id="sym-1613793"></a>

## boost::asio::detail::io_uring_descriptor_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_descriptor_service.ipp, строка 83 · function

```
void boost::asio::detail::io_uring_descriptor_service::destroy(io_uring_descriptor_service::implementation_type & impl)
```

AST · строки 83–96

```
86 Если (is_open(impl))
88   Вызывает BOOST_ASIO_HANDLER_OPERATION((io_uring_service_.context(), "descriptor", &impl, impl.descriptor_, "close"))
91   Вызывает io_uring_service_.deregister_io_object(impl.io_object_data_)
92   Объявляет — boost::system::error_code ignored_ec;
93   Вызывает descriptor_ops::close(impl.descriptor_, impl.state_, ignored_ec)
94   Вызывает io_uring_service_.cleanup_io_object(impl.io_object_data_)
```

<a id="sym-1613794"></a>

## boost::asio::detail::io_uring_descriptor_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_descriptor_service.ipp, строка 98 · function

```
boost::system::error_code boost::asio::detail::io_uring_descriptor_service::assign(io_uring_descriptor_service::implementation_type & impl,const native_handle_type & native_descriptor,boost::system::error_code & ec)
```

AST · строки 98–115

```
102 Если (is_open(impl))
104   Записывает в ec значение boost::asio::error::already_open
105   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
106   Возвращает ec
109 Вызывает io_uring_service_.register_io_object(impl.io_object_data_)
111 Записывает в impl.descriptor_ значение native_descriptor
112 Записывает в impl.state_ значение descriptor_ops::possible_dup
113 Записывает в ec значение success_ec_
114 Возвращает ec
```

<a id="sym-1613795"></a>

## boost::asio::detail::io_uring_descriptor_service::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_descriptor_service.ipp, строка 117 · function

```
boost::system::error_code boost::asio::detail::io_uring_descriptor_service::close(io_uring_descriptor_service::implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 117–144

```
121 Если (is_open(impl))
123   Вызывает BOOST_ASIO_HANDLER_OPERATION((io_uring_service_.context(), "descriptor", &impl, impl.descriptor_, "close"))
126   Вызывает io_uring_service_.deregister_io_object(impl.io_object_data_)
127   Вызывает descriptor_ops::close(impl.descriptor_, impl.state_, ec)
128   Вызывает io_uring_service_.cleanup_io_object(impl.io_object_data_)
130 Иначе
132   Записывает в ec значение success_ec_
140 Вызывает construct(impl)
142 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
143 Возвращает ec
```

<a id="sym-1613796"></a>

## boost::asio::detail::io_uring_descriptor_service::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_descriptor_service.ipp, строка 147 · function

```
io_uring_descriptor_service::native_handle_type boost::asio::detail::io_uring_descriptor_service::release(io_uring_descriptor_service::implementation_type & impl)
```

AST · строки 147–163

```
150 Объявляет — native_handle_type descriptor = impl.descriptor_;
152 Если (is_open(impl))
154   Вызывает BOOST_ASIO_HANDLER_OPERATION((io_uring_service_.context(), "descriptor", &impl, impl.descriptor_, "release"))
157   Вызывает io_uring_service_.deregister_io_object(impl.io_object_data_)
158   Вызывает io_uring_service_.cleanup_io_object(impl.io_object_data_)
159   Вызывает construct(impl)
162 Возвращает descriptor
```

<a id="sym-1613797"></a>

## boost::asio::detail::io_uring_descriptor_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_descriptor_service.ipp, строка 165 · function

```
boost::system::error_code boost::asio::detail::io_uring_descriptor_service::cancel(io_uring_descriptor_service::implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 165–182

```
169 Если (!is_open(impl))
171   Записывает в ec значение boost::asio::error::bad_descriptor
172   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
173   Возвращает ec
176 Вызывает BOOST_ASIO_HANDLER_OPERATION((io_uring_service_.context(), "descriptor", &impl, impl.descriptor_, "cancel"))
179 Вызывает io_uring_service_.cancel_ops(impl.io_object_data_)
180 Записывает в ec значение success_ec_
181 Возвращает ec
```

<a id="sym-1613798"></a>

## boost::asio::detail::io_uring_descriptor_service::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_descriptor_service.ipp, строка 184 · function

```
void boost::asio::detail::io_uring_descriptor_service::start_op(io_uring_descriptor_service::implementation_type & impl,int op_type,io_uring_operation * op,bool is_continuation,bool noop)
```

AST · строки 184–197

```
188 Если (!noop)
190   Вызывает io_uring_service_.start_op(op_type, impl.io_object_data_, op, is_continuation)
193 Иначе
195   Вызывает io_uring_service_.post_immediate_completion(op, is_continuation)
```

<a id="sym-1613799"></a>

## boost::asio::detail::io_uring_file_service::io_uring_file_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_file_service.ipp, строка 33 · function

```
boost::asio::detail::io_uring_file_service::io_uring_file_service(execution_context & context)
```

AST · строки 33–38

```
35 Инициализирует — : execution_context_service_base<io_uring_file_service>(context), descriptor_service_(context)
37 Пустое тело функции.
```

<a id="sym-1613800"></a>

## boost::asio::detail::io_uring_file_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_file_service.ipp, строка 40 · function

```
void boost::asio::detail::io_uring_file_service::shutdown()
```

Передаёт управление descriptor_service_.shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает descriptor_service_.shutdown()
```

<a id="sym-1613801"></a>

## boost::asio::detail::io_uring_file_service::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_file_service.ipp, строка 45 · function

```
boost::system::error_code boost::asio::detail::io_uring_file_service::open(io_uring_file_service::implementation_type & impl,const char * path,file_base::flags open_flags,boost::system::error_code & ec)
```

AST · строки 45–77

```
50 Если (is_open(impl))
52   Записывает в ec значение boost::asio::error::already_open
53   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
54   Возвращает ec
57 Объявляет — descriptor_ops::state_type state = 0;
58 Объявляет — int fd = descriptor_ops::open(path, static_cast<int>(open_flags), 0777, ec);
59 Если (fd < 0)
61   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
62   Возвращает ec
66 Если (descriptor_service_.assign(impl, fd, ec))
68   Объявляет — boost::system::error_code ignored_ec;
69   Вызывает descriptor_ops::close(fd, state, ignored_ec)
72 Операция — (void)::posix_fadvise(native_handle(impl), 0, 0, impl.is_stream_ ? POSIX_FADV_SEQUENTIAL : POSIX_FADV_RANDOM)
75 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
76 Возвращает ec
```

<a id="sym-1613802"></a>

## boost::asio::detail::io_uring_file_service::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_file_service.ipp, строка 79 · function

```
uint64_t boost::asio::detail::io_uring_file_service::size(const io_uring_file_service::implementation_type & impl,boost::system::error_code & ec) const
```

AST · строки 79–88

```
83 Объявляет — struct stat s;
84 Объявляет — int result = ::fstat(native_handle(impl), &s);
85 Вызывает descriptor_ops::get_last_error(ec, result != 0)
86 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
87 Возвращает !ec ? s.st_size : 0
```

<a id="sym-1613803"></a>

## boost::asio::detail::io_uring_file_service::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_file_service.ipp, строка 90 · function

```
boost::system::error_code boost::asio::detail::io_uring_file_service::resize(io_uring_file_service::implementation_type & impl,uint64_t n,boost::system::error_code & ec)
```

AST · строки 90–98

```
94 Объявляет — int result = ::ftruncate(native_handle(impl), n);
95 Вызывает descriptor_ops::get_last_error(ec, result != 0)
96 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
97 Возвращает ec
```

<a id="sym-1613804"></a>

## boost::asio::detail::io_uring_file_service::sync_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_file_service.ipp, строка 100 · function

```
boost::system::error_code boost::asio::detail::io_uring_file_service::sync_all(io_uring_file_service::implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 100–107

```
104 Объявляет — int result = ::fsync(native_handle(impl));
105 Вызывает descriptor_ops::get_last_error(ec, result != 0)
106 Возвращает ec
```

<a id="sym-1613805"></a>

## boost::asio::detail::io_uring_file_service::sync_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_file_service.ipp, строка 109 · function

```
boost::system::error_code boost::asio::detail::io_uring_file_service::sync_data(io_uring_file_service::implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 109–121

```
113 Ветка препроцессора — #if defined(_POSIX_SYNCHRONIZED_IO)
114   Объявляет — int result = ::fdatasync(native_handle(impl));
115   Ветка препроцессора — #else // defined(_POSIX_SYNCHRONIZED_IO)
116     Объявляет — int result = ::fsync(native_handle(impl));
118 Вызывает descriptor_ops::get_last_error(ec, result != 0)
119 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
120 Возвращает ec
```

<a id="sym-1613806"></a>

## boost::asio::detail::io_uring_file_service::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_file_service.ipp, строка 123 · function

```
uint64_t boost::asio::detail::io_uring_file_service::seek(io_uring_file_service::implementation_type & impl,int64_t offset,file_base::seek_basis whence,boost::system::error_code & ec)
```

AST · строки 123–131

```
127 Объявляет — int64_t result = ::lseek(native_handle(impl), offset, whence);
128 Вызывает descriptor_ops::get_last_error(ec, result < 0)
129 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
130 Возвращает !ec ? static_cast<uint64_t>(result) : 0
```

<a id="sym-1613807"></a>

## boost::asio::detail::io_uring_service::post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.hpp, строка 28 · function

```
void boost::asio::detail::io_uring_service::post_immediate_completion(operation * op,bool is_continuation)
```

Передаёт управление scheduler_.post_immediate_completion с аргументами op, is_continuation. Сам вызов записан как отдельная инструкция.

AST · строки 28–32

```
31 Вызывает scheduler_.post_immediate_completion(op, is_continuation)
```

<a id="sym-1613808"></a>

## boost::asio::detail::io_uring_service::add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.hpp, строка 35 · function

```
void boost::asio::detail::io_uring_service::add_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_add_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает do_add_timer_queue(queue)
```

<a id="sym-1613809"></a>

## boost::asio::detail::io_uring_service::remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.hpp, строка 41 · function

```
void boost::asio::detail::io_uring_service::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_remove_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает do_remove_timer_queue(queue)
```

<a id="sym-1613810"></a>

## boost::asio::detail::io_uring_service::schedule_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.hpp, строка 47 · function

```
void boost::asio::detail::io_uring_service::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

AST · строки 47–66

```
51 Объявляет — mutex::scoped_lock lock(mutex_);
53 Если (shutdown_)
55   Вызывает scheduler_.post_immediate_completion(op, false)
56   Завершает вызов без значения
59 Объявляет — bool earliest = queue.enqueue_timer(time, timer, op);
60 Вызывает scheduler_.work_started()
61 Если (earliest)
63   Вызывает update_timeout()
64   Вызывает post_submit_sqes_op(lock)
```

<a id="sym-1613811"></a>

## boost::asio::detail::io_uring_service::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.hpp, строка 69 · function

```
std::size_t boost::asio::detail::io_uring_service::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled)
```

AST · строки 69–79

```
73 Объявляет — mutex::scoped_lock lock(mutex_);
74 Объявляет — op_queue<operation> ops;
75 Объявляет — std::size_t n = queue.cancel_timer(timer, ops, max_cancelled);
76 Вызывает lock.unlock()
77 Вызывает scheduler_.post_deferred_completions(ops)
78 Возвращает n
```

<a id="sym-1613812"></a>

## boost::asio::detail::io_uring_service::cancel_timer_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.hpp, строка 82 · function

```
void boost::asio::detail::io_uring_service::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

AST · строки 82–91

```
86 Объявляет — mutex::scoped_lock lock(mutex_);
87 Объявляет — op_queue<operation> ops;
88 Вызывает queue.cancel_timer_by_key(timer, ops, cancellation_key)
89 Вызывает lock.unlock()
90 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1613813"></a>

## boost::asio::detail::io_uring_service::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.hpp, строка 94 · function

```
void boost::asio::detail::io_uring_service::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

AST · строки 94–104

```
98 Объявляет — mutex::scoped_lock lock(mutex_);
99 Объявляет — op_queue<operation> ops;
100 Вызывает queue.cancel_timer(target, ops)
101 Вызывает queue.move_timer(target, source)
102 Вызывает lock.unlock()
103 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1613814"></a>

## boost::asio::detail::io_uring_service::io_uring_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 36 · function

```
boost::asio::detail::io_uring_service::io_uring_service(boost::asio::execution_context & ctx)
```

AST · строки 36–61

```
37 Инициализирует — : execution_context_service_base<io_uring_service>(ctx), scheduler_(use_service<scheduler>(ctx)), mutex_(config(ctx).get("reactor", "registration_locking", true), config(ctx).get("reactor", "registration_locking_spin_count", 0)), outstanding_work_(0), submit_sqes_op_(this), pending_sqes_(0), pending_submit_sqes_op_(false), shutdown_(false), io_locking_(config(ctx).get("reactor", "io_locking", true)), io_locking_spin_count_( config(ctx).get("reactor", "io_locking_spin_count", 0)), timeout_(), registration_mutex_(mutex_.enabled()), registered_io_objects_( config(ctx).get("reactor", "preallocated_io_objects", 0U), io_locking_, io_locking_spin_count_), reactor_(use_service<reactor>(ctx)), reactor_data_(), event_fd_(-1)
58 Вызывает reactor_.init_task()
59 Вызывает init_ring()
60 Вызывает register_with_reactor()
```

<a id="sym-1613815"></a>

## boost::asio::detail::io_uring_service::~io_uring_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 63 · function

```
boost::asio::detail::io_uring_service::~io_uring_service()
```

AST · строки 63–69

```
65 Если (ring_.ring_fd != -1)
66   Вызывает ::io_uring_queue_exit(&ring_)
67 Если (event_fd_ != -1)
68   Вызывает ::close(event_fd_)
```

<a id="sym-1613816"></a>

## boost::asio::detail::io_uring_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 71 · function

```
void boost::asio::detail::io_uring_service::shutdown()
```

AST · строки 71–111

```
73 Объявляет — mutex::scoped_lock lock(mutex_);
74 Записывает в shutdown_ значение true
75 Вызывает lock.unlock()
77 Объявляет — op_queue<operation> ops;
80 Цикл с условием — while (io_object* io_obj = registered_io_objects_.first())
82   Цикл — for (int i = 0; i < max_ops; ++i)
84     Если (!io_obj->queues_[i].op_queue_.empty())
86       Вызывает ops.push(io_obj->queues_[i].op_queue_)
87       Если (::io_uring_sqe* sqe = get_sqe())
88         Вызывает ::io_uring_prep_cancel(sqe, &io_obj->queues_[i], 0)
91   Записывает в io_obj->shutdown_ значение true
92   Вызывает registered_io_objects_.free(io_obj)
96 Если (::io_uring_sqe* sqe = get_sqe())
97   Вызывает ::io_uring_prep_cancel(sqe, &timeout_, IOSQE_IO_DRAIN)
98 Вызывает submit_sqes()
101 Цикл — for (; outstanding_work_ > 0; --outstanding_work_)
103   Объявляет — ::io_uring_cqe* cqe = 0;
104   Если (::io_uring_wait_cqe(&ring_, &cqe) != 0)
105     Выходит из ближайшего цикла или switch — break;
108 Вызывает timer_queues_.get_all_timers(ops)
110 Вызывает scheduler_.abandon_operations(ops)
```

<a id="sym-1613817"></a>

## boost::asio::detail::io_uring_service::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 113 · function

```
void boost::asio::detail::io_uring_service::notify_fork(boost::asio::execution_context::fork_event fork_ev)
```

AST · строки 113–191

```
116 Выбор ветви — switch (fork_ev)
118   Ветка boost::asio::execution_context::fork_prepare
122     Объявляет — mutex::scoped_lock registration_lock(registration_mutex_);
123     Цикл — for (io_object* io_obj = registered_io_objects_.first(); io_obj != 0; io_obj = io_obj->next_)
126       Объявляет — mutex::scoped_lock io_object_lock(io_obj->mutex_);
127       Цикл — for (int i = 0; i < max_ops; ++i)
129         Если (!io_obj->queues_[i].op_queue_.empty() && !io_obj->queues_[i].cancel_requested_)
132           Объявляет — mutex::scoped_lock lock(mutex_);
133           Если (::io_uring_sqe* sqe = get_sqe())
134             Вызывает ::io_uring_prep_cancel(sqe, &io_obj->queues_[i], 0)
141     Объявляет — mutex::scoped_lock lock(mutex_);
142     Если (::io_uring_sqe* sqe = get_sqe())
143       Вызывает ::io_uring_prep_cancel(sqe, &timeout_, IOSQE_IO_DRAIN)
144     Вызывает submit_sqes()
151     Объявляет — op_queue<operation> ops;
152     Цикл — for (; outstanding_work_ > 0; --outstanding_work_)
154       Объявляет — ::io_uring_cqe* cqe = 0;
155       Если (::io_uring_wait_cqe(&ring_, &cqe) != 0)
156         Выходит из ближайшего цикла или switch — break;
157       Если (void* ptr = ::io_uring_cqe_get_data(cqe))
159         Если (ptr != this && ptr != &timer_queues_ && ptr != &timeout_)
161           Объявляет — io_queue* io_q = static_cast<io_queue*>(ptr);
162           Вызывает io_q->set_result(cqe->res)
163           Вызывает ops.push(io_q)
167     Вызывает scheduler_.post_deferred_completions(ops)
170     Вызывает register_with_reactor()
172     Выходит из ближайшего цикла или switch — break;
174   Ветка boost::asio::execution_context::fork_parent
176     Вызывает update_timeout()
177     Вызывает register_with_reactor()
178     Выходит из ближайшего цикла или switch — break;
180   Ветка boost::asio::execution_context::fork_child
183     Вызывает ::io_uring_queue_exit(&ring_)
184     Вызывает init_ring()
185     Вызывает register_with_reactor()
187     Выходит из ближайшего цикла или switch — break;
188   Ветка default
189     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1613818"></a>

## boost::asio::detail::io_uring_service::init_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 193 · function

```
void boost::asio::detail::io_uring_service::init_task()
```

Передаёт управление scheduler_.init_task без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает scheduler_.init_task()
```

<a id="sym-1613819"></a>

## boost::asio::detail::io_uring_service::register_io_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 198 · function

```
void boost::asio::detail::io_uring_service::register_io_object(io_uring_service::per_io_object_data & io_obj)
```

AST · строки 198–212

```
201 Записывает в io_obj значение allocate_io_object()
203 Объявляет — mutex::scoped_lock io_object_lock(io_obj->mutex_);
205 Записывает в io_obj->service_ значение this
206 Записывает в io_obj->shutdown_ значение false
207 Цикл — for (int i = 0; i < max_ops; ++i)
209   Записывает в io_obj->queues_[i].io_object_ значение io_obj
210   Записывает в io_obj->queues_[i].cancel_requested_ значение false
```

<a id="sym-1613820"></a>

## boost::asio::detail::io_uring_service::register_internal_io_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 214 · function

```
void boost::asio::detail::io_uring_service::register_internal_io_object(io_uring_service::per_io_object_data & io_obj,int op_type,io_uring_operation * op)
```

AST · строки 214–245

```
218 Записывает в io_obj значение allocate_io_object()
220 Объявляет — mutex::scoped_lock io_object_lock(io_obj->mutex_);
222 Записывает в io_obj->service_ значение this
223 Записывает в io_obj->shutdown_ значение false
224 Цикл — for (int i = 0; i < max_ops; ++i)
226   Записывает в io_obj->queues_[i].io_object_ значение io_obj
227   Записывает в io_obj->queues_[i].cancel_requested_ значение false
230 Вызывает io_obj->queues_[op_type].op_queue_.push(op)
231 Вызывает io_object_lock.unlock()
232 Объявляет — mutex::scoped_lock lock(mutex_);
233 Если (::io_uring_sqe* sqe = get_sqe())
235   Вызывает op->prepare(sqe)
236   Вызывает ::io_uring_sqe_set_data(sqe, &io_obj->queues_[op_type])
237   Вызывает post_submit_sqes_op(lock)
239 Иначе
241   Объявляет — boost::system::error_code ec(ENOBUFS, boost::asio::error::get_system_category());
243   Вызывает boost::asio::detail::throw_error(ec, "io_uring_get_sqe")
```

<a id="sym-1613821"></a>

## boost::asio::detail::io_uring_service::register_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 247 · function

```
void boost::asio::detail::io_uring_service::register_buffers(const::iovec * v,unsigned n)
```

AST · строки 247–256

```
249 Объявляет — int result = ::io_uring_register_buffers(&ring_, v, n);
250 Если (result < 0)
252   Объявляет — boost::system::error_code ec(-result, boost::asio::error::get_system_category());
254   Вызывает boost::asio::detail::throw_error(ec, "io_uring_register_buffers")
```

<a id="sym-1613822"></a>

## boost::asio::detail::io_uring_service::unregister_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 258 · function

```
void boost::asio::detail::io_uring_service::unregister_buffers()
```

AST · строки 258–261

```
260 Операция — (void)::io_uring_unregister_buffers(&ring_)
```

<a id="sym-1613823"></a>

## boost::asio::detail::io_uring_service::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 263 · function

```
void boost::asio::detail::io_uring_service::start_op(int op_type,io_uring_service::per_io_object_data & io_obj,io_uring_operation * op,bool is_continuation)
```

AST · строки 263–315

```
267 Если (!io_obj)
269   Записывает в op->ec_ значение boost::asio::error::bad_descriptor
270   Вызывает post_immediate_completion(op, is_continuation)
271   Завершает вызов без значения
274 Объявляет — mutex::scoped_lock io_object_lock(io_obj->mutex_);
276 Если (io_obj->shutdown_)
278   Вызывает io_object_lock.unlock()
279   Вызывает post_immediate_completion(op, is_continuation)
280   Завершает вызов без значения
283 Если (io_obj->queues_[op_type].op_queue_.empty())
285   Если (op->perform(false))
287     Вызывает io_object_lock.unlock()
288     Вызывает scheduler_.post_immediate_completion(op, is_continuation)
290   Иначе
292     Вызывает io_obj->queues_[op_type].op_queue_.push(op)
293     Вызывает io_object_lock.unlock()
294     Объявляет — mutex::scoped_lock lock(mutex_);
295     Если (::io_uring_sqe* sqe = get_sqe())
297       Вызывает op->prepare(sqe)
298       Вызывает ::io_uring_sqe_set_data(sqe, &io_obj->queues_[op_type])
299       Вызывает scheduler_.work_started()
300       Вызывает post_submit_sqes_op(lock)
302     Иначе
304       Вызывает lock.unlock()
305       Вызывает io_obj->queues_[op_type].set_result(-ENOBUFS)
306       Вызывает post_immediate_completion(&io_obj->queues_[op_type], is_continuation)
310 Иначе
312   Вызывает io_obj->queues_[op_type].op_queue_.push(op)
313   Вызывает scheduler_.work_started()
```

<a id="sym-1613824"></a>

## boost::asio::detail::io_uring_service::cancel_ops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 317 · function

```
void boost::asio::detail::io_uring_service::cancel_ops(io_uring_service::per_io_object_data & io_obj)
```

AST · строки 317–327

```
319 Если (!io_obj)
320   Завершает вызов без значения
322 Объявляет — mutex::scoped_lock io_object_lock(io_obj->mutex_);
323 Объявляет — op_queue<operation> ops;
324 Вызывает do_cancel_ops(io_obj, ops)
325 Вызывает io_object_lock.unlock()
326 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1613825"></a>

## boost::asio::detail::io_uring_service::cancel_ops_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 329 · function

```
void boost::asio::detail::io_uring_service::cancel_ops_by_key(io_uring_service::per_io_object_data & io_obj,int op_type,void * cancellation_key)
```

AST · строки 329–375

```
333 Если (!io_obj)
334   Завершает вызов без значения
336 Объявляет — mutex::scoped_lock io_object_lock(io_obj->mutex_);
338 Объявляет — bool first = true;
339 Объявляет — op_queue<operation> ops;
340 Объявляет — op_queue<io_uring_operation> other_ops;
341 Цикл с условием — while (io_uring_operation* op = io_obj->queues_[op_type].op_queue_.front())
343   Вызывает io_obj->queues_[op_type].op_queue_.pop()
344   Если (op->cancellation_key_ == cancellation_key)
346     Если (first)
348       Вызывает other_ops.push(op)
349       Если (!io_obj->queues_[op_type].cancel_requested_)
351         Записывает в io_obj->queues_[op_type].cancel_requested_ значение true
352         Объявляет — mutex::scoped_lock lock(mutex_);
353         Если (::io_uring_sqe* sqe = get_sqe())
355           Вызывает ::io_uring_prep_cancel(sqe, &io_obj->queues_[op_type], 0)
356           Вызывает submit_sqes()
360     Иначе
362       Записывает в op->ec_ значение boost::asio::error::operation_aborted
363       Вызывает ops.push(op)
366   Иначе
367     Вызывает other_ops.push(op)
368   Записывает в first значение false
370 Вызывает io_obj->queues_[op_type].op_queue_.push(other_ops)
372 Вызывает io_object_lock.unlock()
374 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1613826"></a>

## boost::asio::detail::io_uring_service::deregister_io_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 377 · function

```
void boost::asio::detail::io_uring_service::deregister_io_object(io_uring_service::per_io_object_data & io_obj)
```

AST · строки 377–409

```
380 Если (!io_obj)
381   Завершает вызов без значения
383 Объявляет — mutex::scoped_lock io_object_lock(io_obj->mutex_);
384 Если (!io_obj->shutdown_)
386   Объявляет — op_queue<operation> ops;
387   Объявляет — bool pending_cancelled_ops = do_cancel_ops(io_obj, ops);
388   Записывает в io_obj->shutdown_ значение true
389   Вызывает io_object_lock.unlock()
390   Вызывает scheduler_.post_deferred_completions(ops)
391   Если (pending_cancelled_ops)
395     Записывает в io_obj значение 0
397   Иначе
403 Иначе
407   Записывает в io_obj значение 0
```

<a id="sym-1613827"></a>

## boost::asio::detail::io_uring_service::cleanup_io_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 411 · function

```
void boost::asio::detail::io_uring_service::cleanup_io_object(io_uring_service::per_io_object_data & io_obj)
```

AST · строки 411–419

```
414 Если (io_obj)
416   Вызывает free_io_object(io_obj)
417   Записывает в io_obj значение 0
```

<a id="sym-1613828"></a>

## boost::asio::detail::io_uring_service::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 421 · function

```
void boost::asio::detail::io_uring_service::run(long usec,op_queue<operation> & ops)
```

AST · строки 421–517

```
423 Объявляет — __kernel_timespec ts;
424 Объявляет — int local_ops = 0;
426 Если (usec > 0)
428   Записывает в ts.tv_sec значение usec / 1000000
429   Записывает в ts.tv_nsec значение (usec % 1000000) * 1000
430   Объявляет — mutex::scoped_lock lock(mutex_);
431   Если (::io_uring_sqe* sqe = get_sqe())
433     Операция — ++local_ops
434     Вызывает ::io_uring_prep_timeout(sqe, &ts, 0, 0)
435     Вызывает ::io_uring_sqe_set_data(sqe, &ts)
436     Вызывает submit_sqes()
440 Объявляет — ::io_uring_cqe* cqe = 0;
441 Объявляет — int result = (usec == 0) ? ::io_uring_peek_cqe(&ring_, &cqe) : ::io_uring_wait_cqe(&ring_, &cqe);
445 Если (local_ops > 0)
447   Если (result != 0 || ::io_uring_cqe_get_data(cqe) != &ts)
449     Объявляет — mutex::scoped_lock lock(mutex_);
450     Если (::io_uring_sqe* sqe = get_sqe())
452       Операция — ++local_ops
453       Вызывает ::io_uring_prep_timeout_remove(sqe, reinterpret_cast<__u64>(&ts), 0)
454       Вызывает ::io_uring_sqe_set_data(sqe, &ts)
455       Вызывает submit_sqes()
460 Объявляет — bool check_timers = false;
461 Объявляет — int count = 0;
462 Цикл с условием — while (result == 0 || local_ops > 0)
464   Если (result == 0)
466     Если (void* ptr = ::io_uring_cqe_get_data(cqe))
468       Если (ptr == this)
472       Иначе
472         Если (ptr == &timer_queues_)
474           Записывает в check_timers значение true
476         Иначе
476           Если (ptr == &timeout_)
478             Записывает в check_timers значение true
479             Записывает в timeout_.tv_sec значение 0
480             Записывает в timeout_.tv_nsec значение 0
482           Иначе
482             Если (ptr == &ts)
484               Операция — --local_ops
486             Иначе
488               Объявляет — io_queue* io_q = static_cast<io_queue*>(ptr);
489               Вызывает io_q->set_result(cqe->res)
490               Вызывает ops.push(io_q)
493     Вызывает ::io_uring_cqe_seen(&ring_, cqe)
494     Операция — ++count
496   Записывает в result значение (count < complete_batch_size || local_ops > 0) ? ::io_uring_peek_cqe(&ring_, &cqe) : -EAGAIN
500 Вызывает decrement(outstanding_work_, count)
502 Если (check_timers)
504   Объявляет — mutex::scoped_lock lock(mutex_);
505   Вызывает timer_queues_.get_ready_timers(ops)
506   Если (timeout_.tv_sec == 0 && timeout_.tv_nsec == 0)
508     Записывает в timeout_ значение get_timeout()
509     Если (::io_uring_sqe* sqe = get_sqe())
511       Вызывает ::io_uring_prep_timeout(sqe, &timeout_, 0, 0)
512       Вызывает ::io_uring_sqe_set_data(sqe, &timeout_)
513       Вызывает push_submit_sqes_op(ops)
```

<a id="sym-1613829"></a>

## boost::asio::detail::io_uring_service::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 519 · function

```
void boost::asio::detail::io_uring_service::interrupt()
```

AST · строки 519–528

```
521 Объявляет — mutex::scoped_lock lock(mutex_);
522 Если (::io_uring_sqe* sqe = get_sqe())
524   Вызывает ::io_uring_prep_nop(sqe)
525   Вызывает ::io_uring_sqe_set_data(sqe, this)
527 Вызывает submit_sqes()
```

<a id="sym-1613830"></a>

## boost::asio::detail::io_uring_service::init_ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 530 · function

```
void boost::asio::detail::io_uring_service::init_ring()
```

AST · строки 530–561

```
532 Объявляет — int result = ::io_uring_queue_init(ring_size, &ring_, 0);
533 Если (result < 0)
535   Записывает в ring_.ring_fd значение -1
536   Объявляет — boost::system::error_code ec(-result, boost::asio::error::get_system_category());
538   Вызывает boost::asio::detail::throw_error(ec, "io_uring_queue_init")
541 Ветка препроцессора — #if !defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT)
542   Записывает в event_fd_ значение ::eventfd(0, EFD_CLOEXEC | EFD_NONBLOCK)
543   Если (event_fd_ < 0)
545     Объявляет — boost::system::error_code ec(-result, boost::asio::error::get_system_category());
547     Вызывает ::io_uring_queue_exit(&ring_)
548     Вызывает boost::asio::detail::throw_error(ec, "eventfd")
551   Записывает в result значение ::io_uring_register_eventfd(&ring_, event_fd_)
552   Если (result < 0)
554     Вызывает ::close(event_fd_)
555     Вызывает ::io_uring_queue_exit(&ring_)
556     Объявляет — boost::system::error_code ec(-result, boost::asio::error::get_system_category());
558     Вызывает boost::asio::detail::throw_error(ec, "io_uring_queue_init")
```

<a id="sym-1613831"></a>

## boost::asio::detail::io_uring_service::event_fd_read_op::event_fd_read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 568 · function

```
boost::asio::detail::io_uring_service::event_fd_read_op::event_fd_read_op(io_uring_service * s)
```

AST · строки 568–573

```
569 Инициализирует — : reactor_op(boost::system::error_code(), &event_fd_read_op::do_perform, event_fd_read_op::do_complete), service_(s)
572 Пустое тело функции.
```

<a id="sym-1613832"></a>

## boost::asio::detail::io_uring_service::event_fd_read_op::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 575 · function

```
status boost::asio::detail::io_uring_service::event_fd_read_op::do_perform(reactor_op * base)
```

AST · строки 575–596

```
577 Объявляет — event_fd_read_op* o(static_cast<event_fd_read_op*>(base));
579 Цикл — for (;;)
582   Объявляет — uint64_t counter(0);
583   Записывает в errno значение 0
584   Объявляет — int bytes_read = ::read(o->service_->event_fd_, &counter, sizeof(uint64_t));
586   Если (bytes_read < 0 && errno == EINTR)
587     Переходит к следующей итерации — continue;
588   Выходит из ближайшего цикла или switch — break;
591 Объявляет — op_queue<operation> ops;
592 Вызывает o->service_->run(0, ops)
593 Вызывает o->service_->scheduler_.post_deferred_completions(ops)
595 Возвращает not_done
```

<a id="sym-1613833"></a>

## boost::asio::detail::io_uring_service::event_fd_read_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 598 · function

```
void boost::asio::detail::io_uring_service::event_fd_read_op::do_complete(void *,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 598–604

```
602 Объявляет — event_fd_read_op* o(static_cast<event_fd_read_op*>(base));
603 Операция — delete o
```

<a id="sym-1613834"></a>

## boost::asio::detail::io_uring_service::register_with_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 611 · function

```
void boost::asio::detail::io_uring_service::register_with_reactor()
```

AST · строки 611–617

```
613 Ветка препроцессора — #if !defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT)
614   Вызывает reactor_.register_internal_descriptor(reactor::read_op, event_fd_, reactor_data_, new event_fd_read_op(this))
```

<a id="sym-1613835"></a>

## boost::asio::detail::io_uring_service::allocate_io_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 619 · function

```
io_uring_service::io_object * boost::asio::detail::io_uring_service::allocate_io_object()
```

AST · строки 619–623

```
621 Объявляет — mutex::scoped_lock registration_lock(registration_mutex_);
622 Возвращает registered_io_objects_.alloc(io_locking_, io_locking_spin_count_)
```

<a id="sym-1613836"></a>

## boost::asio::detail::io_uring_service::free_io_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 625 · function

```
void boost::asio::detail::io_uring_service::free_io_object(io_uring_service::io_object * io_obj)
```

AST · строки 625–629

```
627 Объявляет — mutex::scoped_lock registration_lock(registration_mutex_);
628 Вызывает registered_io_objects_.free(io_obj)
```

<a id="sym-1613837"></a>

## boost::asio::detail::io_uring_service::do_cancel_ops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 631 · function

```
bool boost::asio::detail::io_uring_service::do_cancel_ops(per_io_object_data & io_obj,op_queue<operation> & ops)
```

AST · строки 631–669

```
634 Объявляет — bool cancel_op = false;
636 Цикл — for (int i = 0; i < max_ops; ++i)
638   Если (io_uring_operation* first_op = io_obj->queues_[i].op_queue_.front())
640     Записывает в cancel_op значение true
641     Вызывает io_obj->queues_[i].op_queue_.pop()
642     Цикл с условием — while (io_uring_operation* op = io_obj->queues_[i].op_queue_.front())
644       Записывает в op->ec_ значение boost::asio::error::operation_aborted
645       Вызывает io_obj->queues_[i].op_queue_.pop()
646       Вызывает ops.push(op)
648     Вызывает io_obj->queues_[i].op_queue_.push(first_op)
652 Если (cancel_op)
654   Объявляет — mutex::scoped_lock lock(mutex_);
655   Цикл — for (int i = 0; i < max_ops; ++i)
657     Если (!io_obj->queues_[i].op_queue_.empty() && !io_obj->queues_[i].cancel_requested_)
660       Записывает в io_obj->queues_[i].cancel_requested_ значение true
661       Если (::io_uring_sqe* sqe = get_sqe())
662         Вызывает ::io_uring_prep_cancel(sqe, &io_obj->queues_[i], 0)
665   Вызывает submit_sqes()
668 Возвращает cancel_op
```

<a id="sym-1613838"></a>

## boost::asio::detail::io_uring_service::do_add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 671 · function

```
void boost::asio::detail::io_uring_service::do_add_timer_queue(timer_queue_base & queue)
```

AST · строки 671–675

```
673 Объявляет — mutex::scoped_lock lock(mutex_);
674 Вызывает timer_queues_.insert(&queue)
```

<a id="sym-1613839"></a>

## boost::asio::detail::io_uring_service::do_remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 677 · function

```
void boost::asio::detail::io_uring_service::do_remove_timer_queue(timer_queue_base & queue)
```

AST · строки 677–681

```
679 Объявляет — mutex::scoped_lock lock(mutex_);
680 Вызывает timer_queues_.erase(&queue)
```

<a id="sym-1613840"></a>

## boost::asio::detail::io_uring_service::update_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 683 · function

```
void boost::asio::detail::io_uring_service::update_timeout()
```

AST · строки 683–690

```
685 Если (::io_uring_sqe* sqe = get_sqe())
687   Вызывает ::io_uring_prep_timeout_remove(sqe, reinterpret_cast<__u64>(&timeout_), 0)
688   Вызывает ::io_uring_sqe_set_data(sqe, &timer_queues_)
```

<a id="sym-1613841"></a>

## boost::asio::detail::io_uring_service::get_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 692 · function

```
__kernel_timespec boost::asio::detail::io_uring_service::get_timeout() const
```

AST · строки 692–699

```
694 Объявляет — __kernel_timespec ts;
695 Объявляет — long usec = timer_queues_.wait_duration_usec(5 * 60 * 1000 * 1000);
696 Записывает в ts.tv_sec значение usec / 1000000
697 Записывает в ts.tv_nsec значение usec ? (usec % 1000000) * 1000 : 1
698 Возвращает ts
```

<a id="sym-1613842"></a>

## boost::asio::detail::io_uring_service::get_sqe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 701 · function

```
::io_uring_sqe * boost::asio::detail::io_uring_service::get_sqe()
```

AST · строки 701–715

```
703 Объявляет — ::io_uring_sqe* sqe = ::io_uring_get_sqe(&ring_);
704 Если (!sqe)
706   Вызывает submit_sqes()
707   Записывает в sqe значение ::io_uring_get_sqe(&ring_)
709 Если (sqe)
711   Вызывает ::io_uring_sqe_set_data(sqe, 0)
712   Операция — ++pending_sqes_
714 Возвращает sqe
```

<a id="sym-1613843"></a>

## boost::asio::detail::io_uring_service::submit_sqes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 717 · function

```
void boost::asio::detail::io_uring_service::submit_sqes()
```

AST · строки 717–728

```
719 Если (pending_sqes_ != 0)
721   Объявляет — int result = ::io_uring_submit(&ring_);
722   Если (result > 0)
724     Обновляет pending_sqes_ операцией -= с result
725     Вызывает increment(outstanding_work_, result)
```

<a id="sym-1613844"></a>

## boost::asio::detail::io_uring_service::post_submit_sqes_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 730 · function

```
void boost::asio::detail::io_uring_service::post_submit_sqes_op(mutex::scoped_lock & lock)
```

AST · строки 730–742

```
732 Если (pending_sqes_ >= submit_batch_size)
734   Вызывает submit_sqes()
736 Иначе
736   Если (pending_sqes_ != 0 && !pending_submit_sqes_op_)
738     Записывает в pending_submit_sqes_op_ значение true
739     Вызывает lock.unlock()
740     Вызывает scheduler_.post_immediate_completion(&submit_sqes_op_, false)
```

<a id="sym-1613845"></a>

## boost::asio::detail::io_uring_service::push_submit_sqes_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 744 · function

```
void boost::asio::detail::io_uring_service::push_submit_sqes_op(op_queue<operation> & ops)
```

AST · строки 744–752

```
746 Если (pending_sqes_ != 0 && !pending_submit_sqes_op_)
748   Записывает в pending_submit_sqes_op_ значение true
749   Вызывает ops.push(&submit_sqes_op_)
750   Вызывает scheduler_.compensating_work_started()
```

<a id="sym-1613846"></a>

## boost::asio::detail::io_uring_service::submit_sqes_op::submit_sqes_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 754 · function

```
boost::asio::detail::io_uring_service::submit_sqes_op::submit_sqes_op(io_uring_service * s)
```

Границы Ctags · строки 754–758

```
757 Пустое тело функции.
```

<a id="sym-1613847"></a>

## boost::asio::detail::io_uring_service::submit_sqes_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 760 · function

```
void boost::asio::detail::io_uring_service::submit_sqes_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

Границы Ctags · строки 760–773

```
763 Если (owner)
765   Объявляет — submit_sqes_op* o = static_cast<submit_sqes_op*>(base);
766   Объявляет — mutex::scoped_lock lock(o->service_->mutex_);
767   Вызывает o->service_->submit_sqes()
768   Если (o->service_->pending_sqes_ != 0)
769     Вызывает o->service_->scheduler_.post_immediate_completion(o, true)
770   Иначе
771     Записывает в o->service_->pending_submit_sqes_op_ значение false
```

<a id="sym-1613848"></a>

## boost::asio::detail::io_uring_service::io_queue::io_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 775 · function

```
boost::asio::detail::io_uring_service::io_queue::io_queue()
```

Границы Ctags · строки 775–778

```
777 Пустое тело функции.
```

<a id="sym-1613849"></a>

## boost::asio::detail::io_uring_service::perform_io_cleanup_on_block_exit::perform_io_cleanup_on_block_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 782 · function

```
boost::asio::detail::io_uring_service::perform_io_cleanup_on_block_exit::perform_io_cleanup_on_block_exit(io_uring_service * s)
```

AST · строки 782–785

```
783 Инициализирует — : service_(s), io_object_to_free_(0), first_op_(0)
784 Пустое тело функции.
```

<a id="sym-1613850"></a>

## boost::asio::detail::io_uring_service::perform_io_cleanup_on_block_exit::~perform_io_cleanup_on_block_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 787 · function

```
boost::asio::detail::io_uring_service::perform_io_cleanup_on_block_exit::~perform_io_cleanup_on_block_exit()
```

AST · строки 787–812

```
789 Если (io_object_to_free_)
791   Объявляет — mutex::scoped_lock lock(service_->mutex_);
792   Вызывает service_->free_io_object(io_object_to_free_)
795 Если (first_op_)
798   Если (!ops_.empty())
799     Вызывает service_->scheduler_.post_deferred_completions(ops_)
805 Иначе
810   Вызывает service_->scheduler_.compensating_work_started()
```

<a id="sym-1613851"></a>

## boost::asio::detail::io_uring_service::io_queue::perform_io

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 820 · function

```
operation * boost::asio::detail::io_uring_service::io_queue::perform_io(int result)
```

Границы Ctags · строки 820–891

```
822 Объявляет — perform_io_cleanup_on_block_exit io_cleanup(io_object_->service_);
823 Объявляет — mutex::scoped_lock io_object_lock(io_object_->mutex_);
825 Если (result != -ECANCELED || cancel_requested_)
827   Если (io_uring_operation* op = op_queue_.front())
829     Если (result < 0)
831       Вызывает op->ec_.assign(-result, boost::asio::error::get_system_category())
832       Записывает в op->bytes_transferred_ значение 0
834     Иначе
836       Вызывает op->ec_.assign(0, op->ec_.category())
837       Записывает в op->bytes_transferred_ значение static_cast<std::size_t>(result)
841   Цикл с условием — while (io_uring_operation* op = op_queue_.front())
843     Если (op->perform(io_cleanup.ops_.empty()))
845       Вызывает op_queue_.pop()
846       Вызывает io_cleanup.ops_.push(op)
848     Иначе
849       Выходит из ближайшего цикла или switch — break;
853 Записывает в cancel_requested_ значение false
855 Если (!op_queue_.empty())
857   Объявляет — io_uring_service* service = io_object_->service_;
858   Объявляет — mutex::scoped_lock lock(service->mutex_);
859   Если (::io_uring_sqe* sqe = service->get_sqe())
861     Вызывает op_queue_.front()->prepare(sqe)
862     Вызывает ::io_uring_sqe_set_data(sqe, this)
863     Вызывает service->post_submit_sqes_op(lock)
865   Иначе
867     Вызывает lock.unlock()
868     Цикл с условием — while (io_uring_operation* op = op_queue_.front())
870       Записывает в op->ec_ значение boost::asio::error::no_buffer_space
871       Вызывает op_queue_.pop()
872       Вызывает io_cleanup.ops_.push(op)
878 Если (io_object_->shutdown_)
880   Записывает в io_cleanup.io_object_to_free_ значение io_object_
881   Цикл — for (int i = 0; i < max_ops; ++i)
882     Если (!io_object_->queues_[i].op_queue_.empty())
883       Записывает в io_cleanup.io_object_to_free_ значение 0
888 Записывает в io_cleanup.first_op_ значение io_cleanup.ops_.front()
889 Вызывает io_cleanup.ops_.pop()
890 Возвращает io_cleanup.first_op_
```

<a id="sym-1613852"></a>

## boost::asio::detail::io_uring_service::io_queue::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 893 · function

```
void boost::asio::detail::io_uring_service::io_queue::do_complete(void * owner,operation * base,const boost::system::error_code & ec,std::size_t bytes_transferred)
```

Границы Ctags · строки 893–905

```
896 Если (owner)
898   Объявляет — io_queue* io_q = static_cast<io_queue*>(base);
899   Объявляет — int result = static_cast<int>(bytes_transferred);
900   Если (operation* op = io_q->perform_io(result))
902     Вызывает op->complete(owner, ec, 0)
```

<a id="sym-1613853"></a>

## boost::asio::detail::io_uring_service::io_object::io_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_service.ipp, строка 907 · function

```
boost::asio::detail::io_uring_service::io_object::io_object(bool locking,int spin_count)
```

Границы Ctags · строки 907–910

```
909 Пустое тело функции.
```

<a id="sym-1613854"></a>

## boost::asio::detail::io_uring_socket_service_base::io_uring_socket_service_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_socket_service_base.ipp, строка 30 · function

```
boost::asio::detail::io_uring_socket_service_base::io_uring_socket_service_base(execution_context & context)
```

AST · строки 30–35

```
32 Инициализирует — : io_uring_service_(boost::asio::use_service<io_uring_service>(context))
34 Вызывает io_uring_service_.init_task()
```

<a id="sym-1613855"></a>

## boost::asio::detail::io_uring_socket_service_base::base_shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_socket_service_base.ipp, строка 37 · function

```
void boost::asio::detail::io_uring_socket_service_base::base_shutdown()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1613856"></a>

## boost::asio::detail::io_uring_socket_service_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_socket_service_base.ipp, строка 41 · function

```
void boost::asio::detail::io_uring_socket_service_base::construct(io_uring_socket_service_base::base_implementation_type & impl)
```

AST · строки 41–47

```
44 Записывает в impl.socket_ значение invalid_socket
45 Записывает в impl.state_ значение 0
46 Записывает в impl.io_object_data_ значение 0
```

<a id="sym-1613857"></a>

## boost::asio::detail::io_uring_socket_service_base::base_move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_socket_service_base.ipp, строка 49 · function

```
void boost::asio::detail::io_uring_socket_service_base::base_move_construct(io_uring_socket_service_base::base_implementation_type & impl,io_uring_socket_service_base::base_implementation_type & other_impl)
```

AST · строки 49–62

```
54 Записывает в impl.socket_ значение other_impl.socket_
55 Записывает в other_impl.socket_ значение invalid_socket
57 Записывает в impl.state_ значение other_impl.state_
58 Записывает в other_impl.state_ значение 0
60 Записывает в impl.io_object_data_ значение other_impl.io_object_data_
61 Записывает в other_impl.io_object_data_ значение 0
```

<a id="sym-1613858"></a>

## boost::asio::detail::io_uring_socket_service_base::base_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_socket_service_base.ipp, строка 64 · function

```
void boost::asio::detail::io_uring_socket_service_base::base_move_assign(io_uring_socket_service_base::base_implementation_type & impl,io_uring_socket_service_base &,io_uring_socket_service_base::base_implementation_type & other_impl)
```

AST · строки 64–79

```
69 Вызывает destroy(impl)
71 Записывает в impl.socket_ значение other_impl.socket_
72 Записывает в other_impl.socket_ значение invalid_socket
74 Записывает в impl.state_ значение other_impl.state_
75 Записывает в other_impl.state_ значение 0
77 Записывает в impl.io_object_data_ значение other_impl.io_object_data_
78 Записывает в other_impl.io_object_data_ значение 0
```

<a id="sym-1613859"></a>

## boost::asio::detail::io_uring_socket_service_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_socket_service_base.ipp, строка 81 · function

```
void boost::asio::detail::io_uring_socket_service_base::destroy(io_uring_socket_service_base::base_implementation_type & impl)
```

AST · строки 81–94

```
84 Если (impl.socket_ != invalid_socket)
86   Вызывает BOOST_ASIO_HANDLER_OPERATION((io_uring_service_.context(), "socket", &impl, impl.socket_, "close"))
89   Вызывает io_uring_service_.deregister_io_object(impl.io_object_data_)
90   Объявляет — boost::system::error_code ignored_ec;
91   Вызывает socket_ops::close(impl.socket_, impl.state_, true, ignored_ec)
92   Вызывает io_uring_service_.cleanup_io_object(impl.io_object_data_)
```

<a id="sym-1613860"></a>

## boost::asio::detail::io_uring_socket_service_base::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_socket_service_base.ipp, строка 96 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service_base::close(io_uring_socket_service_base::base_implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 96–122

```
100 Если (is_open(impl))
102   Вызывает BOOST_ASIO_HANDLER_OPERATION((io_uring_service_.context(), "socket", &impl, impl.socket_, "close"))
105   Вызывает io_uring_service_.deregister_io_object(impl.io_object_data_)
106   Вызывает socket_ops::close(impl.socket_, impl.state_, false, ec)
107   Вызывает io_uring_service_.cleanup_io_object(impl.io_object_data_)
109 Иначе
111   Записывает в ec значение success_ec_
119 Вызывает construct(impl)
121 Возвращает ec
```

<a id="sym-1613861"></a>

## boost::asio::detail::io_uring_socket_service_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_socket_service_base.ipp, строка 124 · function

```
socket_type boost::asio::detail::io_uring_socket_service_base::release(io_uring_socket_service_base::base_implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 124–143

```
128 Если (!is_open(impl))
130   Записывает в ec значение boost::asio::error::bad_descriptor
131   Возвращает invalid_socket
134 Вызывает BOOST_ASIO_HANDLER_OPERATION((io_uring_service_.context(), "socket", &impl, impl.socket_, "release"))
137 Вызывает io_uring_service_.deregister_io_object(impl.io_object_data_)
138 Вызывает io_uring_service_.cleanup_io_object(impl.io_object_data_)
139 Объявляет — socket_type sock = impl.socket_;
140 Вызывает construct(impl)
141 Записывает в ec значение success_ec_
142 Возвращает sock
```

<a id="sym-1613862"></a>

## boost::asio::detail::io_uring_socket_service_base::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_socket_service_base.ipp, строка 145 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service_base::cancel(io_uring_socket_service_base::base_implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 145–161

```
149 Если (!is_open(impl))
151   Записывает в ec значение boost::asio::error::bad_descriptor
152   Возвращает ec
155 Вызывает BOOST_ASIO_HANDLER_OPERATION((io_uring_service_.context(), "socket", &impl, impl.socket_, "cancel"))
158 Вызывает io_uring_service_.cancel_ops(impl.io_object_data_)
159 Записывает в ec значение success_ec_
160 Возвращает ec
```

<a id="sym-1613863"></a>

## boost::asio::detail::io_uring_socket_service_base::do_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_socket_service_base.ipp, строка 163 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service_base::do_open(io_uring_socket_service_base::base_implementation_type & impl,int af,int type,int protocol,boost::system::error_code & ec)
```

AST · строки 163–188

```
167 Если (is_open(impl))
169   Записывает в ec значение boost::asio::error::already_open
170   Возвращает ec
173 Объявляет — socket_holder sock(socket_ops::socket(af, type, protocol, ec));
174 Если (sock.get() == invalid_socket)
175   Возвращает ec
177 Вызывает io_uring_service_.register_io_object(impl.io_object_data_)
179 Записывает в impl.socket_ значение sock.release()
180 Выбор ветви — switch (type)
182   Ветка SOCK_STREAM
182     Записывает в impl.state_ значение socket_ops::stream_oriented
182     Выходит из ближайшего цикла или switch — break;
183   Ветка SOCK_DGRAM
183     Записывает в impl.state_ значение socket_ops::datagram_oriented
183     Выходит из ближайшего цикла или switch — break;
184   Ветка default
184     Записывает в impl.state_ значение 0
184     Выходит из ближайшего цикла или switch — break;
186 Записывает в ec значение success_ec_
187 Возвращает ec
```

<a id="sym-1613864"></a>

## boost::asio::detail::io_uring_socket_service_base::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_socket_service_base.ipp, строка 190 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service_base::do_assign(io_uring_socket_service_base::base_implementation_type & impl,int type,const io_uring_socket_service_base::native_handle_type & native_socket,boost::system::error_code & ec)
```

AST · строки 190–213

```
195 Если (is_open(impl))
197   Записывает в ec значение boost::asio::error::already_open
198   Возвращает ec
201 Вызывает io_uring_service_.register_io_object(impl.io_object_data_)
203 Записывает в impl.socket_ значение native_socket
204 Выбор ветви — switch (type)
206   Ветка SOCK_STREAM
206     Записывает в impl.state_ значение socket_ops::stream_oriented
206     Выходит из ближайшего цикла или switch — break;
207   Ветка SOCK_DGRAM
207     Записывает в impl.state_ значение socket_ops::datagram_oriented
207     Выходит из ближайшего цикла или switch — break;
208   Ветка default
208     Записывает в impl.state_ значение 0
208     Выходит из ближайшего цикла или switch — break;
210 Обновляет impl.state_ операцией |= с socket_ops::possible_dup
211 Записывает в ec значение success_ec_
212 Возвращает ec
```

<a id="sym-1613865"></a>

## boost::asio::detail::io_uring_socket_service_base::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_socket_service_base.ipp, строка 215 · function

```
void boost::asio::detail::io_uring_socket_service_base::start_op(io_uring_socket_service_base::base_implementation_type & impl,int op_type,io_uring_operation * op,bool is_continuation,bool noop)
```

AST · строки 215–228

```
219 Если (!noop)
221   Вызывает io_uring_service_.start_op(op_type, impl.io_object_data_, op, is_continuation)
224 Иначе
226   Вызывает io_uring_service_.post_immediate_completion(op, is_continuation)
```

<a id="sym-1613866"></a>

## boost::asio::detail::io_uring_socket_service_base::start_accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/io_uring_socket_service_base.ipp, строка 230 · function

```
void boost::asio::detail::io_uring_socket_service_base::start_accept_op(io_uring_socket_service_base::base_implementation_type & impl,io_uring_operation * op,bool is_continuation,bool peer_is_open)
```

AST · строки 230–241

```
234 Если (!peer_is_open)
235   Вызывает start_op(impl, io_uring_service::read_op, op, is_continuation, false)
236 Иначе
238   Записывает в op->ec_ значение boost::asio::error::already_open
239   Вызывает io_uring_service_.post_immediate_completion(op, is_continuation)
```

<a id="sym-1613867"></a>

## boost::asio::detail::kqueue_reactor::post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.hpp, строка 31 · function

```
void boost::asio::detail::kqueue_reactor::post_immediate_completion(operation * op,bool is_continuation) const
```

Передаёт управление scheduler_.post_immediate_completion с аргументами op, is_continuation. Сам вызов записан как отдельная инструкция.

AST · строки 31–35

```
34 Вызывает scheduler_.post_immediate_completion(op, is_continuation)
```

<a id="sym-1613868"></a>

## boost::asio::detail::kqueue_reactor::add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.hpp, строка 38 · function

```
void boost::asio::detail::kqueue_reactor::add_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_add_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает do_add_timer_queue(queue)
```

<a id="sym-1613869"></a>

## boost::asio::detail::kqueue_reactor::remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.hpp, строка 45 · function

```
void boost::asio::detail::kqueue_reactor::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_remove_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает do_remove_timer_queue(queue)
```

<a id="sym-1613870"></a>

## boost::asio::detail::kqueue_reactor::schedule_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.hpp, строка 51 · function

```
void boost::asio::detail::kqueue_reactor::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

AST · строки 51–67

```
55 Объявляет — mutex::scoped_lock lock(mutex_);
57 Если (shutdown_)
59   Вызывает scheduler_.post_immediate_completion(op, false)
60   Завершает вызов без значения
63 Объявляет — bool earliest = queue.enqueue_timer(time, timer, op);
64 Вызывает scheduler_.work_started()
65 Если (earliest)
66   Вызывает interrupt()
```

<a id="sym-1613871"></a>

## boost::asio::detail::kqueue_reactor::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.hpp, строка 70 · function

```
std::size_t boost::asio::detail::kqueue_reactor::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled)
```

AST · строки 70–80

```
74 Объявляет — mutex::scoped_lock lock(mutex_);
75 Объявляет — op_queue<operation> ops;
76 Объявляет — std::size_t n = queue.cancel_timer(timer, ops, max_cancelled);
77 Вызывает lock.unlock()
78 Вызывает scheduler_.post_deferred_completions(ops)
79 Возвращает n
```

<a id="sym-1613872"></a>

## boost::asio::detail::kqueue_reactor::cancel_timer_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.hpp, строка 83 · function

```
void boost::asio::detail::kqueue_reactor::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

AST · строки 83–92

```
87 Объявляет — mutex::scoped_lock lock(mutex_);
88 Объявляет — op_queue<operation> ops;
89 Вызывает queue.cancel_timer_by_key(timer, ops, cancellation_key)
90 Вызывает lock.unlock()
91 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1613873"></a>

## boost::asio::detail::kqueue_reactor::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.hpp, строка 95 · function

```
void boost::asio::detail::kqueue_reactor::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

AST · строки 95–105

```
99 Объявляет — mutex::scoped_lock lock(mutex_);
100 Объявляет — op_queue<operation> ops;
101 Вызывает queue.cancel_timer(target, ops)
102 Вызывает queue.move_timer(target, source)
103 Вызывает lock.unlock()
104 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1613874"></a>

## boost::asio::detail::kqueue_reactor::kqueue_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 48 · function

```
boost::asio::detail::kqueue_reactor::kqueue_reactor(boost::asio::execution_context & ctx)
```

AST · строки 48–73

```
49 Инициализирует — : execution_context_service_base<kqueue_reactor>(ctx), scheduler_(use_service<scheduler>(ctx)), mutex_(config(ctx).get("reactor", "registration_locking", true), config(ctx).get("reactor", "registration_locking_spin_count", 0)), kqueue_fd_(do_kqueue_create()), interrupter_(), shutdown_(false), io_locking_(config(ctx).get("reactor", "io_locking", true)), io_locking_spin_count_( config(ctx).get("reactor", "io_locking_spin_count", 0)), registered_descriptors_mutex_(mutex_.enabled()), registered_descriptors_( config(ctx).get("reactor", "preallocated_io_objects", 0U), io_locking_, io_locking_spin_count_)
64 Объявляет — struct kevent events[1];
65 Вызывает BOOST_ASIO_KQUEUE_EV_SET(&events[0], interrupter_.read_descriptor(), EVFILT_READ, EV_ADD, 0, 0, &interrupter_)
67 Если (::kevent(kqueue_fd_, events, 1, 0, 0, 0) == -1)
69   Объявляет — boost::system::error_code error(errno, boost::asio::error::get_system_category());
71   Вызывает boost::asio::detail::throw_error(error)
```

<a id="sym-1613875"></a>

## boost::asio::detail::kqueue_reactor::~kqueue_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 75 · function

```
boost::asio::detail::kqueue_reactor::~kqueue_reactor()
```

Передаёт управление close с аргументами kqueue_fd_. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает close(kqueue_fd_)
```

<a id="sym-1613876"></a>

## boost::asio::detail::kqueue_reactor::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 80 · function

```
void boost::asio::detail::kqueue_reactor::shutdown()
```

AST · строки 80–99

```
82 Объявляет — mutex::scoped_lock lock(mutex_);
83 Записывает в shutdown_ значение true
84 Вызывает lock.unlock()
86 Объявляет — op_queue<operation> ops;
88 Цикл с условием — while (descriptor_state* state = registered_descriptors_.first())
90   Цикл — for (int i = 0; i < max_ops; ++i)
91     Вызывает ops.push(state->op_queue_[i])
92   Записывает в state->shutdown_ значение true
93   Вызывает registered_descriptors_.free(state)
96 Вызывает timer_queues_.get_all_timers(ops)
98 Вызывает scheduler_.abandon_operations(ops)
```

<a id="sym-1613877"></a>

## boost::asio::detail::kqueue_reactor::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 101 · function

```
void boost::asio::detail::kqueue_reactor::notify_fork(boost::asio::execution_context::fork_event fork_ev)
```

AST · строки 101–142

```
104 Если (fork_ev == boost::asio::execution_context::fork_child)
107   Записывает в kqueue_fd_ значение -1
108   Записывает в kqueue_fd_ значение do_kqueue_create()
110   Вызывает interrupter_.recreate()
112   Объявляет — struct kevent events[2];
113   Вызывает BOOST_ASIO_KQUEUE_EV_SET(&events[0], interrupter_.read_descriptor(), EVFILT_READ, EV_ADD, 0, 0, &interrupter_)
115   Если (::kevent(kqueue_fd_, events, 1, 0, 0, 0) == -1)
117     Объявляет — boost::system::error_code ec(errno, boost::asio::error::get_system_category());
119     Вызывает boost::asio::detail::throw_error(ec, "kqueue interrupter registration")
123   Объявляет — mutex::scoped_lock descriptors_lock(registered_descriptors_mutex_);
124   Цикл — for (descriptor_state* state = registered_descriptors_.first(); state != 0; state = state->next_)
127     Если (state->num_kevents_ > 0)
129       Вызывает BOOST_ASIO_KQUEUE_EV_SET(&events[0], state->descriptor_, EVFILT_READ, EV_ADD | EV_CLEAR, 0, 0, state)
131       Вызывает BOOST_ASIO_KQUEUE_EV_SET(&events[1], state->descriptor_, EVFILT_WRITE, EV_ADD | EV_CLEAR, 0, 0, state)
133       Если (::kevent(kqueue_fd_, events, state->num_kevents_, 0, 0, 0) == -1)
135         Объявляет — boost::system::error_code ec(errno, boost::asio::error::get_system_category());
137         Вызывает boost::asio::detail::throw_error(ec, "kqueue re-registration")
```

<a id="sym-1613878"></a>

## boost::asio::detail::kqueue_reactor::init_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 144 · function

```
void boost::asio::detail::kqueue_reactor::init_task()
```

Передаёт управление scheduler_.init_task без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает scheduler_.init_task()
```

<a id="sym-1613879"></a>

## boost::asio::detail::kqueue_reactor::register_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 149 · function

```
int boost::asio::detail::kqueue_reactor::register_descriptor(socket_type descriptor,kqueue_reactor::per_descriptor_data & descriptor_data)
```

AST · строки 149–165

```
152 Записывает в descriptor_data значение allocate_descriptor_state()
154 Вызывает BOOST_ASIO_HANDLER_REACTOR_REGISTRATION(( context(), static_cast<uintmax_t>(descriptor), reinterpret_cast<uintmax_t>(descriptor_data)))
158 Объявляет — mutex::scoped_lock lock(descriptor_data->mutex_);
160 Записывает в descriptor_data->descriptor_ значение descriptor
161 Записывает в descriptor_data->num_kevents_ значение 0
162 Записывает в descriptor_data->shutdown_ значение false
164 Возвращает 0
```

<a id="sym-1613880"></a>

## boost::asio::detail::kqueue_reactor::register_internal_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 167 · function

```
int boost::asio::detail::kqueue_reactor::register_internal_descriptor(int op_type,socket_type descriptor,kqueue_reactor::per_descriptor_data & descriptor_data,reactor_op * op)
```

AST · строки 167–191

```
171 Записывает в descriptor_data значение allocate_descriptor_state()
173 Вызывает BOOST_ASIO_HANDLER_REACTOR_REGISTRATION(( context(), static_cast<uintmax_t>(descriptor), reinterpret_cast<uintmax_t>(descriptor_data)))
177 Объявляет — mutex::scoped_lock lock(descriptor_data->mutex_);
179 Записывает в descriptor_data->descriptor_ значение descriptor
180 Записывает в descriptor_data->num_kevents_ значение 1
181 Записывает в descriptor_data->shutdown_ значение false
182 Вызывает descriptor_data->op_queue_[op_type].push(op)
184 Объявляет — struct kevent events[1];
185 Вызывает BOOST_ASIO_KQUEUE_EV_SET(&events[0], descriptor, EVFILT_READ, EV_ADD | EV_CLEAR, 0, 0, descriptor_data)
187 Если (::kevent(kqueue_fd_, events, 1, 0, 0, 0) == -1)
188   Возвращает errno
190 Возвращает 0
```

<a id="sym-1613881"></a>

## boost::asio::detail::kqueue_reactor::move_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 193 · function

```
void boost::asio::detail::kqueue_reactor::move_descriptor(socket_type,kqueue_reactor::per_descriptor_data & target_descriptor_data,kqueue_reactor::per_descriptor_data & source_descriptor_data)
```

AST · строки 193–199

```
197 Записывает в target_descriptor_data значение source_descriptor_data
198 Записывает в source_descriptor_data значение 0
```

<a id="sym-1613882"></a>

## boost::asio::detail::kqueue_reactor::call_post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 201 · function

```
void boost::asio::detail::kqueue_reactor::call_post_immediate_completion(operation * op,bool is_continuation,const void * self)
```

AST · строки 201–206

```
204 Вызывает static_cast<const kqueue_reactor*>(self)->post_immediate_completion( op, is_continuation)
```

<a id="sym-1613883"></a>

## boost::asio::detail::kqueue_reactor::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 208 · function

```
void boost::asio::detail::kqueue_reactor::start_op(int op_type,socket_type descriptor,kqueue_reactor::per_descriptor_data & descriptor_data,reactor_op * op,bool is_continuation,bool allow_speculative,void (* on_immediate)(operation *,bool,const void *),const void * immediate_arg)
```

AST · строки 208–280

```
214 Если (!descriptor_data)
216   Записывает в op->ec_ значение boost::asio::error::bad_descriptor
217   Вызывает on_immediate(op, is_continuation, immediate_arg)
218   Завершает вызов без значения
221 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
223 Если (descriptor_data->shutdown_)
225   Вызывает on_immediate(op, is_continuation, immediate_arg)
226   Завершает вызов без значения
229 Если (descriptor_data->op_queue_[op_type].empty())
231   Объявляет — static const int num_kevents[max_ops] = { 1, 2, 1 };
233   Если (allow_speculative && (op_type != read_op || descriptor_data->op_queue_[except_op].empty()))
237     Если (op->perform())
239       Вызывает descriptor_lock.unlock()
240       Вызывает on_immediate(op, is_continuation, immediate_arg)
241       Завершает вызов без значения
244     Если (descriptor_data->num_kevents_ < num_kevents[op_type])
246       Объявляет — struct kevent events[2];
247       Вызывает BOOST_ASIO_KQUEUE_EV_SET(&events[0], descriptor, EVFILT_READ, EV_ADD | EV_CLEAR, 0, 0, descriptor_data)
249       Вызывает BOOST_ASIO_KQUEUE_EV_SET(&events[1], descriptor, EVFILT_WRITE, EV_ADD | EV_CLEAR, 0, 0, descriptor_data)
251       Если (::kevent(kqueue_fd_, events, num_kevents[op_type], 0, 0, 0) != -1)
253         Записывает в descriptor_data->num_kevents_ значение num_kevents[op_type]
255       Иначе
257         Записывает в op->ec_ значение boost::system::error_code(errno, boost::asio::error::get_system_category())
259         Вызывает on_immediate(op, is_continuation, immediate_arg)
260         Завершает вызов без значения
264   Иначе
266     Если (descriptor_data->num_kevents_ < num_kevents[op_type])
267       Записывает в descriptor_data->num_kevents_ значение num_kevents[op_type]
269     Объявляет — struct kevent events[2];
270     Вызывает BOOST_ASIO_KQUEUE_EV_SET(&events[0], descriptor, EVFILT_READ, EV_ADD | EV_CLEAR, 0, 0, descriptor_data)
272     Вызывает BOOST_ASIO_KQUEUE_EV_SET(&events[1], descriptor, EVFILT_WRITE, EV_ADD | EV_CLEAR, 0, 0, descriptor_data)
274     Вызывает ::kevent(kqueue_fd_, events, descriptor_data->num_kevents_, 0, 0, 0)
278 Вызывает descriptor_data->op_queue_[op_type].push(op)
279 Вызывает scheduler_.work_started()
```

<a id="sym-1613884"></a>

## boost::asio::detail::kqueue_reactor::cancel_ops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 282 · function

```
void boost::asio::detail::kqueue_reactor::cancel_ops(socket_type,kqueue_reactor::per_descriptor_data & descriptor_data)
```

AST · строки 282–304

```
285 Если (!descriptor_data)
286   Завершает вызов без значения
288 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
290 Объявляет — op_queue<operation> ops;
291 Цикл — for (int i = 0; i < max_ops; ++i)
293   Цикл с условием — while (reactor_op* op = descriptor_data->op_queue_[i].front())
295     Записывает в op->ec_ значение boost::asio::error::operation_aborted
296     Вызывает descriptor_data->op_queue_[i].pop()
297     Вызывает ops.push(op)
301 Вызывает descriptor_lock.unlock()
303 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1613885"></a>

## boost::asio::detail::kqueue_reactor::cancel_ops_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 306 · function

```
void boost::asio::detail::kqueue_reactor::cancel_ops_by_key(socket_type,kqueue_reactor::per_descriptor_data & descriptor_data,int op_type,void * cancellation_key)
```

AST · строки 306–333

```
310 Если (!descriptor_data)
311   Завершает вызов без значения
313 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
315 Объявляет — op_queue<operation> ops;
316 Объявляет — op_queue<reactor_op> other_ops;
317 Цикл с условием — while (reactor_op* op = descriptor_data->op_queue_[op_type].front())
319   Вызывает descriptor_data->op_queue_[op_type].pop()
320   Если (op->cancellation_key_ == cancellation_key)
322     Записывает в op->ec_ значение boost::asio::error::operation_aborted
323     Вызывает ops.push(op)
325   Иначе
326     Вызывает other_ops.push(op)
328 Вызывает descriptor_data->op_queue_[op_type].push(other_ops)
330 Вызывает descriptor_lock.unlock()
332 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1613886"></a>

## boost::asio::detail::kqueue_reactor::deregister_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 335 · function

```
void boost::asio::detail::kqueue_reactor::deregister_descriptor(socket_type descriptor,kqueue_reactor::per_descriptor_data & descriptor_data,bool closing)
```

AST · строки 335–391

```
338 Если (!descriptor_data)
339   Завершает вызов без значения
341 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
343 Если (!descriptor_data->shutdown_)
345   Если (closing)
350   Иначе
352     Объявляет — struct kevent events[2];
353     Вызывает BOOST_ASIO_KQUEUE_EV_SET(&events[0], descriptor, EVFILT_READ, EV_DELETE, 0, 0, 0)
355     Вызывает BOOST_ASIO_KQUEUE_EV_SET(&events[1], descriptor, EVFILT_WRITE, EV_DELETE, 0, 0, 0)
357     Вызывает ::kevent(kqueue_fd_, events, descriptor_data->num_kevents_, 0, 0, 0)
360   Объявляет — op_queue<operation> ops;
361   Цикл — for (int i = 0; i < max_ops; ++i)
363     Цикл с условием — while (reactor_op* op = descriptor_data->op_queue_[i].front())
365       Записывает в op->ec_ значение boost::asio::error::operation_aborted
366       Вызывает descriptor_data->op_queue_[i].pop()
367       Вызывает ops.push(op)
371   Записывает в descriptor_data->descriptor_ значение -1
372   Записывает в descriptor_data->shutdown_ значение true
374   Вызывает descriptor_lock.unlock()
376   Вызывает BOOST_ASIO_HANDLER_REACTOR_DEREGISTRATION(( context(), static_cast<uintmax_t>(descriptor), reinterpret_cast<uintmax_t>(descriptor_data)))
380   Вызывает scheduler_.post_deferred_completions(ops)
385 Иначе
389   Записывает в descriptor_data значение 0
```

<a id="sym-1613887"></a>

## boost::asio::detail::kqueue_reactor::deregister_internal_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 393 · function

```
void boost::asio::detail::kqueue_reactor::deregister_internal_descriptor(socket_type descriptor,kqueue_reactor::per_descriptor_data & descriptor_data)
```

AST · строки 393–432

```
396 Если (!descriptor_data)
397   Завершает вызов без значения
399 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
401 Если (!descriptor_data->shutdown_)
403   Объявляет — struct kevent events[2];
404   Вызывает BOOST_ASIO_KQUEUE_EV_SET(&events[0], descriptor, EVFILT_READ, EV_DELETE, 0, 0, 0)
406   Вызывает BOOST_ASIO_KQUEUE_EV_SET(&events[1], descriptor, EVFILT_WRITE, EV_DELETE, 0, 0, 0)
408   Вызывает ::kevent(kqueue_fd_, events, descriptor_data->num_kevents_, 0, 0, 0)
410   Объявляет — op_queue<operation> ops;
411   Цикл — for (int i = 0; i < max_ops; ++i)
412     Вызывает ops.push(descriptor_data->op_queue_[i])
414   Записывает в descriptor_data->descriptor_ значение -1
415   Записывает в descriptor_data->shutdown_ значение true
417   Вызывает descriptor_lock.unlock()
419   Вызывает BOOST_ASIO_HANDLER_REACTOR_DEREGISTRATION(( context(), static_cast<uintmax_t>(descriptor), reinterpret_cast<uintmax_t>(descriptor_data)))
426 Иначе
430   Записывает в descriptor_data значение 0
```

<a id="sym-1613888"></a>

## boost::asio::detail::kqueue_reactor::cleanup_descriptor_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 434 · function

```
void boost::asio::detail::kqueue_reactor::cleanup_descriptor_data(per_descriptor_data & descriptor_data)
```

AST · строки 434–442

```
437 Если (descriptor_data)
439   Вызывает free_descriptor_state(descriptor_data)
440   Записывает в descriptor_data значение 0
```

<a id="sym-1613889"></a>

## boost::asio::detail::kqueue_reactor::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 444 · function

```
void boost::asio::detail::kqueue_reactor::run(long usec,op_queue<operation> & ops)
```

AST с фрагментами · строки 444–551

```
446 Объявляет — mutex::scoped_lock lock(mutex_);
449 Объявляет — timespec timeout_buf = { 0, 0 };
450 Объявляет — timespec* timeout = usec ? get_timeout(usec, timeout_buf) : &timeout_buf;
452 Вызывает lock.unlock()
455 Объявляет — struct kevent events[128];
456 Объявляет — int num_events = kevent(kqueue_fd_, 0, 0, events, 128, timeout);
458 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
460   Цикл — for (int i = 0; i < num_events; ++i)
462     Объявляет — void* ptr = reinterpret_cast<void*>(events[i].udata);
463     Если (ptr != &interrupter_)
465       Объявляет — unsigned event_mask = 0;
466       Выбор ветви — switch (events[i].filter)
468         Ветка EVFILT_READ
469           Обновляет event_mask операцией |= с BOOST_ASIO_HANDLER_REACTOR_READ_EVENT
470           Выходит из ближайшего цикла или switch — break;
471         Ветка EVFILT_WRITE
472           Обновляет event_mask операцией |= с BOOST_ASIO_HANDLER_REACTOR_WRITE_EVENT
473           Выходит из ближайшего цикла или switch — break;
475       Если ((events[i].flags & (EV_ERROR | EV_OOBAND)) != 0)
476         Обновляет event_mask операцией |= с BOOST_ASIO_HANDLER_REACTOR_ERROR_EVENT
477       Вызывает BOOST_ASIO_HANDLER_REACTOR_EVENTS((context(), reinterpret_cast<uintmax_t>(ptr), event_mask))
484 Цикл — for (int i = 0; i < num_events; ++i)
486   Объявляет — void* ptr = reinterpret_cast<void*>(events[i].udata);
487   Если (ptr == &interrupter_)
489     Вызывает interrupter_.reset()
491   Иначе
493     Объявляет — descriptor_state* descriptor_data = static_cast<descriptor_state*>(ptr);
494     Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
496     Если (events[i].filter == EVFILT_WRITE && descriptor_data->num_kevents_ == 2 && descriptor_data->op_queue_[write_op].empty())
504       Объявляет — struct kevent delete_events[1];
505       Вызывает BOOST_ASIO_KQUEUE_EV_SET(&delete_events[0], descriptor_data->descriptor_, EVFILT_WRITE, EV_DELETE, 0, 0, 0)
507       Вызывает ::kevent(kqueue_fd_, delete_events, 1, 0, 0, 0)
508       Записывает в descriptor_data->num_kevents_ значение 1
513     Ветка препроцессора — #if defined(__NetBSD__)
514       Фрагмент с неоднозначным синтаксисом — static const unsigned int filter[max_ops] =
515       Ветка препроцессора — #else
516         Объявляет — static const int filter[max_ops] = #endif { EVFILT_READ, EVFILT_WRITE, EVFILT_READ };
519         Цикл — for (int j = max_ops - 1; j >= 0; --j)
521           Если (events[i].filter == filter[j])
523             Если (j != except_op || events[i].flags & EV_OOBAND)
525               Цикл с условием — while (reactor_op* op = descriptor_data->op_queue_[j].front())
527                 Если (events[i].flags & EV_ERROR)
529                   Записывает в op->ec_ значение boost::system::error_code( static_cast<int>(events[i].data), boost::asio::error::get_system_category())
532                   Вызывает descriptor_data->op_queue_[j].pop()
533                   Вызывает ops.push(op)
535                 Если (op->perform())
537                   Вызывает descriptor_data->op_queue_[j].pop()
538                   Вызывает ops.push(op)
540                 Иначе
541                   Выходит из ближайшего цикла или switch — break;
549 Вызывает lock.lock()
550 Вызывает timer_queues_.get_ready_timers(ops)
```

<a id="sym-1613890"></a>

## boost::asio::detail::kqueue_reactor::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 553 · function

```
void boost::asio::detail::kqueue_reactor::interrupt()
```

Передаёт управление interrupter_.interrupt без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 553–556

```
555 Вызывает interrupter_.interrupt()
```

<a id="sym-1613891"></a>

## boost::asio::detail::kqueue_reactor::do_kqueue_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 558 · function

```
int boost::asio::detail::kqueue_reactor::do_kqueue_create()
```

AST · строки 558–568

```
560 Объявляет — int fd = ::kqueue();
561 Если (fd == -1)
563   Объявляет — boost::system::error_code ec(errno, boost::asio::error::get_system_category());
565   Вызывает boost::asio::detail::throw_error(ec, "kqueue")
567 Возвращает fd
```

<a id="sym-1613892"></a>

## boost::asio::detail::kqueue_reactor::allocate_descriptor_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 570 · function

```
kqueue_reactor::descriptor_state * boost::asio::detail::kqueue_reactor::allocate_descriptor_state()
```

AST · строки 570–574

```
572 Объявляет — mutex::scoped_lock descriptors_lock(registered_descriptors_mutex_);
573 Возвращает registered_descriptors_.alloc(io_locking_, io_locking_spin_count_)
```

<a id="sym-1613893"></a>

## boost::asio::detail::kqueue_reactor::free_descriptor_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 576 · function

```
void boost::asio::detail::kqueue_reactor::free_descriptor_state(kqueue_reactor::descriptor_state * s)
```

AST · строки 576–580

```
578 Объявляет — mutex::scoped_lock descriptors_lock(registered_descriptors_mutex_);
579 Вызывает registered_descriptors_.free(s)
```

<a id="sym-1613894"></a>

## boost::asio::detail::kqueue_reactor::do_add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 582 · function

```
void boost::asio::detail::kqueue_reactor::do_add_timer_queue(timer_queue_base & queue)
```

AST · строки 582–586

```
584 Объявляет — mutex::scoped_lock lock(mutex_);
585 Вызывает timer_queues_.insert(&queue)
```

<a id="sym-1613895"></a>

## boost::asio::detail::kqueue_reactor::do_remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 588 · function

```
void boost::asio::detail::kqueue_reactor::do_remove_timer_queue(timer_queue_base & queue)
```

AST · строки 588–592

```
590 Объявляет — mutex::scoped_lock lock(mutex_);
591 Вызывает timer_queues_.erase(&queue)
```

<a id="sym-1613896"></a>

## boost::asio::detail::kqueue_reactor::get_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/kqueue_reactor.ipp, строка 594 · function

```
timespec * boost::asio::detail::kqueue_reactor::get_timeout(long usec,timespec & ts)
```

AST · строки 594–604

```
598 Объявляет — const long max_usec = 5 * 60 * 1000 * 1000;
599 Записывает в usec значение timer_queues_.wait_duration_usec( (usec < 0 || max_usec < usec) ? max_usec : usec)
601 Записывает в ts.tv_sec значение usec / 1000000
602 Записывает в ts.tv_nsec значение (usec % 1000000) * 1000
603 Возвращает &ts
```

<a id="sym-1613897"></a>

## boost::asio::detail::null_event::do_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/null_event.ipp, строка 40 · function

```
void boost::asio::detail::null_event::do_wait()
```

AST · строки 40–49

```
42 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_RUNTIME)
43   Вызывает std::this_thread::sleep_until((std::chrono::steady_clock::time_point::max)())
44   Ветка препроцессора — #elif defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
45     Вызывает ::Sleep(INFINITE)
46     Ветка препроцессора — #else
47       Вызывает ::pause()
```

<a id="sym-1613898"></a>

## boost::asio::detail::null_event::do_wait_for_usec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/null_event.ipp, строка 51 · function

```
void boost::asio::detail::null_event::do_wait_for_usec(long usec)
```

AST · строки 51–68

```
53 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_RUNTIME)
54   Вызывает std::this_thread::sleep_for(std::chrono::microseconds(usec))
55   Ветка препроцессора — #elif defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
56     Вызывает ::Sleep(usec / 1000)
57     Ветка препроцессора — #elif defined(__hpux) && defined(__SELECT)
58       Объявляет — timespec ts;
59       Записывает в ts.tv_sec значение usec / 1000000
60       Записывает в ts.tv_nsec значение (usec % 1000000) * 1000
61       Вызывает ::pselect(0, 0, 0, 0, &ts, 0)
62       Ветка препроцессора — #else
63         Объявляет — timeval tv;
64         Записывает в tv.tv_sec значение usec / 1000000
65         Записывает в tv.tv_usec значение usec % 1000000
66         Вызывает ::select(0, 0, 0, 0, &tv)
```

<a id="sym-1613899"></a>

## boost::asio::detail::pipe_select_interrupter::pipe_select_interrupter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/pipe_select_interrupter.ipp, строка 41 · function

```
boost::asio::detail::pipe_select_interrupter::pipe_select_interrupter()
```

Передаёт управление open_descriptors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает open_descriptors()
```

<a id="sym-1613900"></a>

## boost::asio::detail::pipe_select_interrupter::open_descriptors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/pipe_select_interrupter.ipp, строка 46 · function

```
void boost::asio::detail::pipe_select_interrupter::open_descriptors()
```

AST · строки 46–67

```
48 Объявляет — int pipe_fds[2];
49 Если (pipe(pipe_fds) == 0)
51   Записывает в read_descriptor_ значение pipe_fds[0]
52   Вызывает ::fcntl(read_descriptor_, F_SETFL, O_NONBLOCK)
53   Записывает в write_descriptor_ значение pipe_fds[1]
54   Вызывает ::fcntl(write_descriptor_, F_SETFL, O_NONBLOCK)
56   Ветка препроцессора — #if defined(FD_CLOEXEC)
57     Вызывает ::fcntl(read_descriptor_, F_SETFD, FD_CLOEXEC)
58     Вызывает ::fcntl(write_descriptor_, F_SETFD, FD_CLOEXEC)
61 Иначе
63   Объявляет — boost::system::error_code ec(errno, boost::asio::error::get_system_category());
65   Вызывает boost::asio::detail::throw_error(ec, "pipe_select_interrupter")
```

<a id="sym-1613901"></a>

## boost::asio::detail::pipe_select_interrupter::~pipe_select_interrupter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/pipe_select_interrupter.ipp, строка 69 · function

```
boost::asio::detail::pipe_select_interrupter::~pipe_select_interrupter()
```

Передаёт управление close_descriptors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает close_descriptors()
```

<a id="sym-1613902"></a>

## boost::asio::detail::pipe_select_interrupter::close_descriptors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/pipe_select_interrupter.ipp, строка 74 · function

```
void boost::asio::detail::pipe_select_interrupter::close_descriptors()
```

AST · строки 74–80

```
76 Если (read_descriptor_ != -1)
77   Вызывает ::close(read_descriptor_)
78 Если (write_descriptor_ != -1)
79   Вызывает ::close(write_descriptor_)
```

<a id="sym-1613903"></a>

## boost::asio::detail::pipe_select_interrupter::recreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/pipe_select_interrupter.ipp, строка 82 · function

```
void boost::asio::detail::pipe_select_interrupter::recreate()
```

AST · строки 82–90

```
84 Вызывает close_descriptors()
86 Записывает в write_descriptor_ значение -1
87 Записывает в read_descriptor_ значение -1
89 Вызывает open_descriptors()
```

<a id="sym-1613904"></a>

## boost::asio::detail::pipe_select_interrupter::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/pipe_select_interrupter.ipp, строка 92 · function

```
void boost::asio::detail::pipe_select_interrupter::interrupt()
```

AST · строки 92–97

```
94 Объявляет — char byte = 0;
95 Объявляет — signed_size_type result = ::write(write_descriptor_, &byte, 1);
96 Операция — (void)result
```

<a id="sym-1613905"></a>

## boost::asio::detail::pipe_select_interrupter::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/pipe_select_interrupter.ipp, строка 99 · function

```
bool boost::asio::detail::pipe_select_interrupter::reset()
```

AST · строки 99–117

```
101 Цикл — for (;;)
103   Объявляет — char data[1024];
104   Объявляет — signed_size_type bytes_read = ::read(read_descriptor_, data, sizeof(data));
105   Если (bytes_read == sizeof(data))
106     Переходит к следующей итерации — continue;
107   Если (bytes_read > 0)
108     Возвращает true
109   Если (bytes_read == 0)
110     Возвращает false
111   Если (errno == EINTR)
112     Переходит к следующей итерации — continue;
113   Если (errno == EWOULDBLOCK || errno == EAGAIN)
114     Возвращает true
115   Возвращает false
```

<a id="sym-1613906"></a>

## boost::asio::detail::posix_event::posix_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/posix_event.ipp, строка 32 · function

```
boost::asio::detail::posix_event::posix_event()
```

AST · строки 32–55

```
33 Инициализирует — : state_(0)
35 Ветка препроцессора — #if (defined(__MACH__) && defined(__APPLE__)) \
37   Объявляет — int error = ::pthread_cond_init(&cond_, 0);
38   Ветка препроцессора — #else // (defined(__MACH__) && defined(__APPLE__))
40     Объявляет — ::pthread_condattr_t attr;
41     Объявляет — int error = ::pthread_condattr_init(&attr);
42     Если (error == 0)
44       Записывает в error значение ::pthread_condattr_setclock(&attr, CLOCK_MONOTONIC)
45       Если (error == 0)
46         Записывает в error значение ::pthread_cond_init(&cond_, &attr)
47       Вызывает ::pthread_condattr_destroy(&attr)
52 Объявляет — boost::system::error_code ec(error, boost::asio::error::get_system_category());
54 Вызывает boost::asio::detail::throw_error(ec, "event")
```

<a id="sym-1613907"></a>

## boost::asio::detail::posix_mutex::posix_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/posix_mutex.ipp, строка 32 · function

```
boost::asio::detail::posix_mutex::posix_mutex()
```

AST · строки 32–38

```
34 Объявляет — int error = ::pthread_mutex_init(&mutex_, 0);
35 Объявляет — boost::system::error_code ec(error, boost::asio::error::get_system_category());
37 Вызывает boost::asio::detail::throw_error(ec, "mutex")
```

<a id="sym-1613908"></a>

## boost::asio::detail::posix_serial_port_service::posix_serial_port_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/posix_serial_port_service.ipp, строка 33 · function

```
boost::asio::detail::posix_serial_port_service::posix_serial_port_service(execution_context & context)
```

AST · строки 33–38

```
35 Инициализирует — : execution_context_service_base<posix_serial_port_service>(context), descriptor_service_(context)
37 Пустое тело функции.
```

<a id="sym-1613909"></a>

## boost::asio::detail::posix_serial_port_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/posix_serial_port_service.ipp, строка 40 · function

```
void boost::asio::detail::posix_serial_port_service::shutdown()
```

Передаёт управление descriptor_service_.shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает descriptor_service_.shutdown()
```

<a id="sym-1613910"></a>

## boost::asio::detail::posix_serial_port_service::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/posix_serial_port_service.ipp, строка 45 · function

```
boost::system::error_code boost::asio::detail::posix_serial_port_service::open(posix_serial_port_service::implementation_type & impl,const std::string & device,boost::system::error_code & ec)
```

AST · строки 45–114

```
49 Если (is_open(impl))
51   Записывает в ec значение boost::asio::error::already_open
52   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
53   Возвращает ec
56 Объявляет — descriptor_ops::state_type state = 0;
57 Объявляет — int fd = descriptor_ops::open(device.c_str(), O_RDWR | O_NONBLOCK | O_NOCTTY, ec);
59 Если (fd < 0)
61   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
62   Возвращает ec
65 Объявляет — int s = descriptor_ops::fcntl(fd, F_GETFL, ec);
66 Если (s >= 0)
67   Записывает в s значение descriptor_ops::fcntl(fd, F_SETFL, s | O_NONBLOCK, ec)
68 Если (s < 0)
70   Объявляет — boost::system::error_code ignored_ec;
71   Вызывает descriptor_ops::close(fd, state, ignored_ec)
72   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
73   Возвращает ec
77 Объявляет — termios ios;
78 Записывает в s значение ::tcgetattr(fd, &ios)
79 Вызывает descriptor_ops::get_last_error(ec, s < 0)
80 Если (s >= 0)
82   Ветка препроцессора — #if defined(_BSD_SOURCE) || defined(_DEFAULT_SOURCE)
83     Вызывает ::cfmakeraw(&ios)
84     Ветка препроцессора — #else
85       Обновляет ios.c_iflag операцией &= с ~(IGNBRK | BRKINT | PARMRK | ISTRIP | INLCR | IGNCR | ICRNL | IXON)
87       Обновляет ios.c_oflag операцией &= с ~OPOST
88       Обновляет ios.c_lflag операцией &= с ~(ECHO | ECHONL | ICANON | ISIG | IEXTEN)
89       Обновляет ios.c_cflag операцией &= с ~(CSIZE | PARENB)
90       Обновляет ios.c_cflag операцией |= с CS8
92   Обновляет ios.c_iflag операцией |= с IGNPAR
93   Обновляет ios.c_cflag операцией |= с CREAD | CLOCAL
94   Записывает в s значение ::tcsetattr(fd, TCSANOW, &ios)
95   Вызывает descriptor_ops::get_last_error(ec, s < 0)
97 Если (s < 0)
99   Объявляет — boost::system::error_code ignored_ec;
100   Вызывает descriptor_ops::close(fd, state, ignored_ec)
101   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
102   Возвращает ec
106 Если (descriptor_service_.assign(impl, fd, ec))
108   Объявляет — boost::system::error_code ignored_ec;
109   Вызывает descriptor_ops::close(fd, state, ignored_ec)
112 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
113 Возвращает ec
```

<a id="sym-1613911"></a>

## boost::asio::detail::posix_serial_port_service::do_set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/posix_serial_port_service.ipp, строка 116 · function

```
boost::system::error_code boost::asio::detail::posix_serial_port_service::do_set_option(posix_serial_port_service::implementation_type & impl,posix_serial_port_service::store_function_type store,const void * option,boost::system::error_code & ec)
```

AST · строки 116–140

```
121 Объявляет — termios ios;
122 Объявляет — int s = ::tcgetattr(descriptor_service_.native_handle(impl), &ios);
123 Вызывает descriptor_ops::get_last_error(ec, s < 0)
124 Если (s < 0)
126   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
127   Возвращает ec
130 Если (store(option, ios, ec))
132   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
133   Возвращает ec
136 Записывает в s значение ::tcsetattr(descriptor_service_.native_handle(impl), TCSANOW, &ios)
137 Вызывает descriptor_ops::get_last_error(ec, s < 0)
138 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
139 Возвращает ec
```

<a id="sym-1613912"></a>

## boost::asio::detail::posix_serial_port_service::do_get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/posix_serial_port_service.ipp, строка 142 · function

```
boost::system::error_code boost::asio::detail::posix_serial_port_service::do_get_option(const posix_serial_port_service::implementation_type & impl,posix_serial_port_service::load_function_type load,void * option,boost::system::error_code & ec) const
```

AST · строки 142–159

```
147 Объявляет — termios ios;
148 Объявляет — int s = ::tcgetattr(descriptor_service_.native_handle(impl), &ios);
149 Вызывает descriptor_ops::get_last_error(ec, s < 0)
150 Если (s < 0)
152   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
153   Возвращает ec
156 Вызывает load(option, ios, ec)
157 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
158 Возвращает ec
```

<a id="sym-1613913"></a>

## boost::asio::detail::posix_thread::~posix_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/posix_thread.ipp, строка 32 · function

```
boost::asio::detail::posix_thread::~posix_thread()
```

AST · строки 32–36

```
34 Если (!joined_)
35   Вызывает ::pthread_detach(thread_)
```

<a id="sym-1613914"></a>

## boost::asio::detail::posix_thread::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/posix_thread.ipp, строка 38 · function

```
void boost::asio::detail::posix_thread::join()
```

AST · строки 38–45

```
40 Если (!joined_)
42   Вызывает ::pthread_join(thread_, 0)
43   Записывает в joined_ значение true
```

<a id="sym-1613915"></a>

## boost::asio::detail::posix_thread::hardware_concurrency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/posix_thread.ipp, строка 47 · function

```
std::size_t boost::asio::detail::posix_thread::hardware_concurrency()
```

AST · строки 47–55

```
49 Ветка препроцессора — #if defined(_SC_NPROCESSORS_ONLN)
50   Объявляет — long result = sysconf(_SC_NPROCESSORS_ONLN);
51   Если (result > 0)
52     Возвращает result
54 Возвращает 0
```

<a id="sym-1613916"></a>

## boost::asio::detail::posix_thread::start_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/posix_thread.ipp, строка 57 · function

```
void boost::asio::detail::posix_thread::start_thread(func_base * arg)
```

AST · строки 57–68

```
59 Объявляет — int error = ::pthread_create(&thread_, 0, boost_asio_detail_posix_thread_function, arg);
61 Если (error != 0)
63   Операция — delete arg
64   Объявляет — boost::system::error_code ec(error, boost::asio::error::get_system_category());
66   Вызывает boost::asio::detail::throw_error(ec, "thread")
```

<a id="sym-1613917"></a>

## boost::asio::detail::boost_asio_detail_posix_thread_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/posix_thread.ipp, строка 70 · function

```
void * boost::asio::detail::boost_asio_detail_posix_thread_function(void * arg)
```

AST · строки 70–76

```
72 Объявляет — posix_thread::auto_func_base_ptr func = { static_cast<posix_thread::func_base*>(arg) };
74 Вызывает func.ptr->run()
75 Возвращает 0
```

<a id="sym-1613918"></a>

## boost::asio::detail::posix_tss_ptr_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/posix_tss_ptr.ipp, строка 32 · function

```
void boost::asio::detail::posix_tss_ptr_create(pthread_key_t & key)
```

AST · строки 32–38

```
34 Объявляет — int error = ::pthread_key_create(&key, 0);
35 Объявляет — boost::system::error_code ec(error, boost::asio::error::get_system_category());
37 Вызывает boost::asio::detail::throw_error(ec, "tss")
```

<a id="sym-1613919"></a>

## boost::asio::detail::reactive_descriptor_service::reactive_descriptor_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_descriptor_service.ipp, строка 34 · function

```
boost::asio::detail::reactive_descriptor_service::reactive_descriptor_service(execution_context & context)
```

AST · строки 34–40

```
36 Инициализирует — : execution_context_service_base<reactive_descriptor_service>(context), reactor_(boost::asio::use_service<reactor>(context))
39 Вызывает reactor_.init_task()
```

<a id="sym-1613920"></a>

## boost::asio::detail::reactive_descriptor_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_descriptor_service.ipp, строка 42 · function

```
void boost::asio::detail::reactive_descriptor_service::shutdown()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1613921"></a>

## boost::asio::detail::reactive_descriptor_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_descriptor_service.ipp, строка 46 · function

```
void boost::asio::detail::reactive_descriptor_service::construct(reactive_descriptor_service::implementation_type & impl)
```

AST · строки 46–52

```
49 Записывает в impl.descriptor_ значение -1
50 Записывает в impl.state_ значение 0
51 Записывает в impl.reactor_data_ значение reactor::per_descriptor_data()
```

<a id="sym-1613922"></a>

## boost::asio::detail::reactive_descriptor_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_descriptor_service.ipp, строка 54 · function

```
void boost::asio::detail::reactive_descriptor_service::move_construct(reactive_descriptor_service::implementation_type & impl,reactive_descriptor_service::implementation_type & other_impl)
```

AST · строки 54–67

```
59 Записывает в impl.descriptor_ значение other_impl.descriptor_
60 Записывает в other_impl.descriptor_ значение -1
62 Записывает в impl.state_ значение other_impl.state_
63 Записывает в other_impl.state_ значение 0
65 Вызывает reactor_.move_descriptor(impl.descriptor_, impl.reactor_data_, other_impl.reactor_data_)
```

<a id="sym-1613923"></a>

## boost::asio::detail::reactive_descriptor_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_descriptor_service.ipp, строка 69 · function

```
void boost::asio::detail::reactive_descriptor_service::move_assign(reactive_descriptor_service::implementation_type & impl,reactive_descriptor_service & other_service,reactive_descriptor_service::implementation_type & other_impl)
```

AST · строки 69–84

```
74 Вызывает destroy(impl)
76 Записывает в impl.descriptor_ значение other_impl.descriptor_
77 Записывает в other_impl.descriptor_ значение -1
79 Записывает в impl.state_ значение other_impl.state_
80 Записывает в other_impl.state_ значение 0
82 Вызывает other_service.reactor_.move_descriptor(impl.descriptor_, impl.reactor_data_, other_impl.reactor_data_)
```

<a id="sym-1613924"></a>

## boost::asio::detail::reactive_descriptor_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_descriptor_service.ipp, строка 86 · function

```
void boost::asio::detail::reactive_descriptor_service::destroy(reactive_descriptor_service::implementation_type & impl)
```

AST · строки 86–102

```
89 Если (is_open(impl))
91   Вызывает BOOST_ASIO_HANDLER_OPERATION((reactor_.context(), "descriptor", &impl, impl.descriptor_, "close"))
94   Вызывает reactor_.deregister_descriptor(impl.descriptor_, impl.reactor_data_, (impl.state_ & descriptor_ops::possible_dup) == 0)
97   Объявляет — boost::system::error_code ignored_ec;
98   Вызывает descriptor_ops::close(impl.descriptor_, impl.state_, ignored_ec)
100   Вызывает reactor_.cleanup_descriptor_data(impl.reactor_data_)
```

<a id="sym-1613925"></a>

## boost::asio::detail::reactive_descriptor_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_descriptor_service.ipp, строка 104 · function

```
boost::system::error_code boost::asio::detail::reactive_descriptor_service::assign(reactive_descriptor_service::implementation_type & impl,const native_handle_type & native_descriptor,boost::system::error_code & ec)
```

AST · строки 104–128

```
108 Если (is_open(impl))
110   Записывает в ec значение boost::asio::error::already_open
111   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
112   Возвращает ec
115 Если (int err = reactor_.register_descriptor( native_descriptor, impl.reactor_data_))
118   Записывает в ec значение boost::system::error_code(err, boost::asio::error::get_system_category())
120   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
121   Возвращает ec
124 Записывает в impl.descriptor_ значение native_descriptor
125 Записывает в impl.state_ значение descriptor_ops::possible_dup
126 Записывает в ec значение boost::system::error_code()
127 Возвращает ec
```

<a id="sym-1613926"></a>

## boost::asio::detail::reactive_descriptor_service::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_descriptor_service.ipp, строка 130 · function

```
boost::system::error_code boost::asio::detail::reactive_descriptor_service::close(reactive_descriptor_service::implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 130–161

```
134 Если (is_open(impl))
136   Вызывает BOOST_ASIO_HANDLER_OPERATION((reactor_.context(), "descriptor", &impl, impl.descriptor_, "close"))
139   Вызывает reactor_.deregister_descriptor(impl.descriptor_, impl.reactor_data_, (impl.state_ & descriptor_ops::possible_dup) == 0)
142   Вызывает descriptor_ops::close(impl.descriptor_, impl.state_, ec)
144   Вызывает reactor_.cleanup_descriptor_data(impl.reactor_data_)
146 Иначе
148   Записывает в ec значение boost::system::error_code()
157 Вызывает construct(impl)
159 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
160 Возвращает ec
```

<a id="sym-1613927"></a>

## boost::asio::detail::reactive_descriptor_service::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_descriptor_service.ipp, строка 164 · function

```
reactive_descriptor_service::native_handle_type boost::asio::detail::reactive_descriptor_service::release(reactive_descriptor_service::implementation_type & impl)
```

AST · строки 164–180

```
167 Объявляет — native_handle_type descriptor = impl.descriptor_;
169 Если (is_open(impl))
171   Вызывает BOOST_ASIO_HANDLER_OPERATION((reactor_.context(), "descriptor", &impl, impl.descriptor_, "release"))
174   Вызывает reactor_.deregister_descriptor(impl.descriptor_, impl.reactor_data_, false)
175   Вызывает reactor_.cleanup_descriptor_data(impl.reactor_data_)
176   Вызывает construct(impl)
179 Возвращает descriptor
```

<a id="sym-1613928"></a>

## boost::asio::detail::reactive_descriptor_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_descriptor_service.ipp, строка 182 · function

```
boost::system::error_code boost::asio::detail::reactive_descriptor_service::cancel(reactive_descriptor_service::implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 182–199

```
186 Если (!is_open(impl))
188   Записывает в ec значение boost::asio::error::bad_descriptor
189   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
190   Возвращает ec
193 Вызывает BOOST_ASIO_HANDLER_OPERATION((reactor_.context(), "descriptor", &impl, impl.descriptor_, "cancel"))
196 Вызывает reactor_.cancel_ops(impl.descriptor_, impl.reactor_data_)
197 Записывает в ec значение boost::system::error_code()
198 Возвращает ec
```

<a id="sym-1613929"></a>

## boost::asio::detail::reactive_descriptor_service::do_start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_descriptor_service.ipp, строка 201 · function

```
void boost::asio::detail::reactive_descriptor_service::do_start_op(implementation_type & impl,int op_type,reactor_op * op,bool is_continuation,bool allow_speculative,bool noop,bool needs_non_blocking,void (* on_immediate)(operation * op,bool,const void *),const void * immediate_arg)
```

AST · строки 201–221

```
207 Если (!noop)
209   Если ((impl.state_ & descriptor_ops::non_blocking) || !needs_non_blocking || descriptor_ops::set_internal_non_blocking( impl.descriptor_, impl.state_, true, op->ec_))
214     Вызывает reactor_.start_op(op_type, impl.descriptor_, impl.reactor_data_, op, is_continuation, allow_speculative, on_immediate, immediate_arg)
216     Завершает вызов без значения
220 Вызывает on_immediate(op, is_continuation, immediate_arg)
```

<a id="sym-1613930"></a>

## boost::asio::detail::reactive_socket_service_base::reactive_socket_service_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_socket_service_base.ipp, строка 32 · function

```
boost::asio::detail::reactive_socket_service_base::reactive_socket_service_base(execution_context & context)
```

AST · строки 32–37

```
34 Инициализирует — : reactor_(use_service<reactor>(context))
36 Вызывает reactor_.init_task()
```

<a id="sym-1613931"></a>

## boost::asio::detail::reactive_socket_service_base::base_shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_socket_service_base.ipp, строка 39 · function

```
void boost::asio::detail::reactive_socket_service_base::base_shutdown()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1613932"></a>

## boost::asio::detail::reactive_socket_service_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_socket_service_base.ipp, строка 43 · function

```
void boost::asio::detail::reactive_socket_service_base::construct(reactive_socket_service_base::base_implementation_type & impl)
```

AST · строки 43–49

```
46 Записывает в impl.socket_ значение invalid_socket
47 Записывает в impl.state_ значение 0
48 Записывает в impl.reactor_data_ значение reactor::per_descriptor_data()
```

<a id="sym-1613933"></a>

## boost::asio::detail::reactive_socket_service_base::base_move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_socket_service_base.ipp, строка 51 · function

```
void boost::asio::detail::reactive_socket_service_base::base_move_construct(reactive_socket_service_base::base_implementation_type & impl,reactive_socket_service_base::base_implementation_type & other_impl)
```

AST · строки 51–64

```
56 Записывает в impl.socket_ значение other_impl.socket_
57 Записывает в other_impl.socket_ значение invalid_socket
59 Записывает в impl.state_ значение other_impl.state_
60 Записывает в other_impl.state_ значение 0
62 Вызывает reactor_.move_descriptor(impl.socket_, impl.reactor_data_, other_impl.reactor_data_)
```

<a id="sym-1613934"></a>

## boost::asio::detail::reactive_socket_service_base::base_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_socket_service_base.ipp, строка 66 · function

```
void boost::asio::detail::reactive_socket_service_base::base_move_assign(reactive_socket_service_base::base_implementation_type & impl,reactive_socket_service_base & other_service,reactive_socket_service_base::base_implementation_type & other_impl)
```

AST · строки 66–81

```
71 Вызывает destroy(impl)
73 Записывает в impl.socket_ значение other_impl.socket_
74 Записывает в other_impl.socket_ значение invalid_socket
76 Записывает в impl.state_ значение other_impl.state_
77 Записывает в other_impl.state_ значение 0
79 Вызывает other_service.reactor_.move_descriptor(impl.socket_, impl.reactor_data_, other_impl.reactor_data_)
```

<a id="sym-1613935"></a>

## boost::asio::detail::reactive_socket_service_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_socket_service_base.ipp, строка 83 · function

```
void boost::asio::detail::reactive_socket_service_base::destroy(reactive_socket_service_base::base_implementation_type & impl)
```

AST · строки 83–99

```
86 Если (impl.socket_ != invalid_socket)
88   Вызывает BOOST_ASIO_HANDLER_OPERATION((reactor_.context(), "socket", &impl, impl.socket_, "close"))
91   Вызывает reactor_.deregister_descriptor(impl.socket_, impl.reactor_data_, (impl.state_ & socket_ops::possible_dup) == 0)
94   Объявляет — boost::system::error_code ignored_ec;
95   Вызывает socket_ops::close(impl.socket_, impl.state_, true, ignored_ec)
97   Вызывает reactor_.cleanup_descriptor_data(impl.reactor_data_)
```

<a id="sym-1613936"></a>

## boost::asio::detail::reactive_socket_service_base::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_socket_service_base.ipp, строка 101 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service_base::close(reactive_socket_service_base::base_implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 101–133

```
105 Если (is_open(impl))
107   Вызывает BOOST_ASIO_HANDLER_OPERATION((reactor_.context(), "socket", &impl, impl.socket_, "close"))
110   Вызывает reactor_.deregister_descriptor(impl.socket_, impl.reactor_data_, (impl.state_ & socket_ops::possible_dup) == 0)
113   Вызывает socket_ops::close(impl.socket_, impl.state_, false, ec)
115   Вызывает reactor_.cleanup_descriptor_data(impl.reactor_data_)
117 Иначе
119   Записывает в ec значение boost::system::error_code()
130 Вызывает construct(impl)
132 Возвращает ec
```

<a id="sym-1613937"></a>

## boost::asio::detail::reactive_socket_service_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_socket_service_base.ipp, строка 135 · function

```
socket_type boost::asio::detail::reactive_socket_service_base::release(reactive_socket_service_base::base_implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 135–154

```
139 Если (!is_open(impl))
141   Записывает в ec значение boost::asio::error::bad_descriptor
142   Возвращает invalid_socket
145 Вызывает BOOST_ASIO_HANDLER_OPERATION((reactor_.context(), "socket", &impl, impl.socket_, "release"))
148 Вызывает reactor_.deregister_descriptor(impl.socket_, impl.reactor_data_, false)
149 Вызывает reactor_.cleanup_descriptor_data(impl.reactor_data_)
150 Объявляет — socket_type sock = impl.socket_;
151 Вызывает construct(impl)
152 Записывает в ec значение boost::system::error_code()
153 Возвращает sock
```

<a id="sym-1613938"></a>

## boost::asio::detail::reactive_socket_service_base::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_socket_service_base.ipp, строка 156 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service_base::cancel(reactive_socket_service_base::base_implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 156–172

```
160 Если (!is_open(impl))
162   Записывает в ec значение boost::asio::error::bad_descriptor
163   Возвращает ec
166 Вызывает BOOST_ASIO_HANDLER_OPERATION((reactor_.context(), "socket", &impl, impl.socket_, "cancel"))
169 Вызывает reactor_.cancel_ops(impl.socket_, impl.reactor_data_)
170 Записывает в ec значение boost::system::error_code()
171 Возвращает ec
```

<a id="sym-1613939"></a>

## boost::asio::detail::reactive_socket_service_base::do_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_socket_service_base.ipp, строка 174 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service_base::do_open(reactive_socket_service_base::base_implementation_type & impl,int af,int type,int protocol,boost::system::error_code & ec)
```

AST · строки 174–204

```
178 Если (is_open(impl))
180   Записывает в ec значение boost::asio::error::already_open
181   Возвращает ec
184 Объявляет — socket_holder sock(socket_ops::socket(af, type, protocol, ec));
185 Если (sock.get() == invalid_socket)
186   Возвращает ec
188 Если (int err = reactor_.register_descriptor(sock.get(), impl.reactor_data_))
190   Записывает в ec значение boost::system::error_code(err, boost::asio::error::get_system_category())
192   Возвращает ec
195 Записывает в impl.socket_ значение sock.release()
196 Выбор ветви — switch (type)
198   Ветка SOCK_STREAM
198     Записывает в impl.state_ значение socket_ops::stream_oriented
198     Выходит из ближайшего цикла или switch — break;
199   Ветка SOCK_DGRAM
199     Записывает в impl.state_ значение socket_ops::datagram_oriented
199     Выходит из ближайшего цикла или switch — break;
200   Ветка default
200     Записывает в impl.state_ значение 0
200     Выходит из ближайшего цикла или switch — break;
202 Записывает в ec значение boost::system::error_code()
203 Возвращает ec
```

<a id="sym-1613940"></a>

## boost::asio::detail::reactive_socket_service_base::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_socket_service_base.ipp, строка 206 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service_base::do_assign(reactive_socket_service_base::base_implementation_type & impl,int type,const reactive_socket_service_base::native_handle_type & native_socket,boost::system::error_code & ec)
```

AST · строки 206–235

```
211 Если (is_open(impl))
213   Записывает в ec значение boost::asio::error::already_open
214   Возвращает ec
217 Если (int err = reactor_.register_descriptor( native_socket, impl.reactor_data_))
220   Записывает в ec значение boost::system::error_code(err, boost::asio::error::get_system_category())
222   Возвращает ec
225 Записывает в impl.socket_ значение native_socket
226 Выбор ветви — switch (type)
228   Ветка SOCK_STREAM
228     Записывает в impl.state_ значение socket_ops::stream_oriented
228     Выходит из ближайшего цикла или switch — break;
229   Ветка SOCK_DGRAM
229     Записывает в impl.state_ значение socket_ops::datagram_oriented
229     Выходит из ближайшего цикла или switch — break;
230   Ветка default
230     Записывает в impl.state_ значение 0
230     Выходит из ближайшего цикла или switch — break;
232 Обновляет impl.state_ операцией |= с socket_ops::possible_dup
233 Записывает в ec значение boost::system::error_code()
234 Возвращает ec
```

<a id="sym-1613941"></a>

## boost::asio::detail::reactive_socket_service_base::do_start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_socket_service_base.ipp, строка 237 · function

```
void boost::asio::detail::reactive_socket_service_base::do_start_op(reactive_socket_service_base::base_implementation_type & impl,int op_type,reactor_op * op,bool is_continuation,bool allow_speculative,bool noop,bool needs_non_blocking,void (* on_immediate)(operation * op,bool,const void *),const void * immediate_arg)
```

AST · строки 237–258

```
244 Если (!noop)
246   Если ((impl.state_ & socket_ops::non_blocking) || !needs_non_blocking || socket_ops::set_internal_non_blocking( impl.socket_, impl.state_, true, op->ec_))
251     Вызывает reactor_.start_op(op_type, impl.socket_, impl.reactor_data_, op, is_continuation, allow_speculative, on_immediate, immediate_arg)
253     Завершает вызов без значения
257 Вызывает on_immediate(op, is_continuation, immediate_arg)
```

<a id="sym-1613942"></a>

## boost::asio::detail::reactive_socket_service_base::do_start_accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_socket_service_base.ipp, строка 260 · function

```
void boost::asio::detail::reactive_socket_service_base::do_start_accept_op(reactive_socket_service_base::base_implementation_type & impl,reactor_op * op,bool is_continuation,bool peer_is_open,void (* on_immediate)(operation * op,bool,const void *),const void * immediate_arg)
```

AST · строки 260–276

```
266 Если (!peer_is_open)
268   Вызывает do_start_op(impl, reactor::read_op, op, is_continuation, true, false, true, on_immediate, immediate_arg)
271 Иначе
273   Записывает в op->ec_ значение boost::asio::error::already_open
274   Вызывает on_immediate(op, is_continuation, immediate_arg)
```

<a id="sym-1613943"></a>

## boost::asio::detail::reactive_socket_service_base::do_start_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/reactive_socket_service_base.ipp, строка 278 · function

```
void boost::asio::detail::reactive_socket_service_base::do_start_connect_op(reactive_socket_service_base::base_implementation_type & impl,reactor_op * op,bool is_continuation,const void * addr,size_t addrlen,void (* on_immediate)(operation * op,bool,const void *),const void * immediate_arg)
```

AST · строки 278–302

```
284 Если ((impl.state_ & socket_ops::non_blocking) || socket_ops::set_internal_non_blocking( impl.socket_, impl.state_, true, op->ec_))
288   Если (socket_ops::connect(impl.socket_, addr, addrlen, op->ec_) != 0)
290     Если (op->ec_ == boost::asio::error::in_progress || op->ec_ == boost::asio::error::would_block)
293       Записывает в op->ec_ значение boost::system::error_code()
294       Вызывает reactor_.start_op(reactor::connect_op, impl.socket_, impl.reactor_data_, op, is_continuation, false, on_immediate, immediate_arg)
296       Завершает вызов без значения
301 Вызывает on_immediate(op, is_continuation, immediate_arg)
```

<a id="sym-1613944"></a>

## boost::asio::detail::resolver_service_base::work_scheduler_runner::work_scheduler_runner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/resolver_service_base.ipp, строка 31 · function

```
boost::asio::detail::resolver_service_base::work_scheduler_runner::work_scheduler_runner(scheduler_impl & work_scheduler)
```

AST · строки 31–34

```
32 Инициализирует — : work_scheduler_(work_scheduler)
33 Пустое тело функции.
```

<a id="sym-1613945"></a>

## boost::asio::detail::resolver_service_base::work_scheduler_runner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/resolver_service_base.ipp, строка 36 · function

```
void boost::asio::detail::resolver_service_base::work_scheduler_runner::operator ()()
```

AST · строки 36–40

```
38 Объявляет — boost::system::error_code ec;
39 Вызывает work_scheduler_.run(ec)
```

<a id="sym-1613946"></a>

## boost::asio::detail::resolver_service_base::resolver_service_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/resolver_service_base.ipp, строка 46 · function

```
boost::asio::detail::resolver_service_base::resolver_service_base(execution_context & context)
```

AST · строки 46–53

```
47 Инициализирует — : scheduler_(boost::asio::use_service<scheduler_impl>(context)), work_scheduler_(new scheduler_impl(context, false)), work_thread_(0), scheduler_locking_(config(context).get("scheduler", "locking", true))
52 Вызывает work_scheduler_->work_started()
```

<a id="sym-1613947"></a>

## boost::asio::detail::resolver_service_base::~resolver_service_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/resolver_service_base.ipp, строка 55 · function

```
boost::asio::detail::resolver_service_base::~resolver_service_base()
```

Передаёт управление base_shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает base_shutdown()
```

<a id="sym-1613948"></a>

## boost::asio::detail::resolver_service_base::base_shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/resolver_service_base.ipp, строка 60 · function

```
void boost::asio::detail::resolver_service_base::base_shutdown()
```

AST · строки 60–73

```
62 Если (work_scheduler_.get())
64   Вызывает work_scheduler_->work_finished()
65   Вызывает work_scheduler_->stop()
66   Если (work_thread_.get())
68     Вызывает work_thread_->join()
69     Вызывает work_thread_.reset()
71   Вызывает work_scheduler_.reset()
```

<a id="sym-1613949"></a>

## boost::asio::detail::resolver_service_base::base_notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/resolver_service_base.ipp, строка 75 · function

```
void boost::asio::detail::resolver_service_base::base_notify_fork(execution_context::fork_event fork_ev)
```

AST · строки 75–91

```
78 Если (work_thread_.get())
80   Если (fork_ev == execution_context::fork_prepare)
82     Вызывает work_scheduler_->stop()
83     Вызывает work_thread_->join()
84     Вызывает work_thread_.reset()
87 Иначе
87   Если (fork_ev != execution_context::fork_prepare)
89     Вызывает work_scheduler_->restart()
```

<a id="sym-1613950"></a>

## boost::asio::detail::resolver_service_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/resolver_service_base.ipp, строка 93 · function

```
void boost::asio::detail::resolver_service_base::construct(resolver_service_base::implementation_type & impl)
```

AST · строки 93–97

```
96 Вызывает impl.reset(static_cast<void*>(0), socket_ops::noop_deleter())
```

<a id="sym-1613951"></a>

## boost::asio::detail::resolver_service_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/resolver_service_base.ipp, строка 99 · function

```
void boost::asio::detail::resolver_service_base::destroy(resolver_service_base::implementation_type & impl)
```

AST · строки 99–106

```
102 Вызывает BOOST_ASIO_HANDLER_OPERATION((scheduler_.context(), "resolver", &impl, 0, "cancel"))
105 Вызывает impl.reset()
```

<a id="sym-1613952"></a>

## boost::asio::detail::resolver_service_base::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/resolver_service_base.ipp, строка 108 · function

```
void boost::asio::detail::resolver_service_base::move_construct(implementation_type & impl,implementation_type & other_impl)
```

AST · строки 108–112

```
111 Записывает в impl значение static_cast<implementation_type&&>(other_impl)
```

<a id="sym-1613953"></a>

## boost::asio::detail::resolver_service_base::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/resolver_service_base.ipp, строка 114 · function

```
void boost::asio::detail::resolver_service_base::move_assign(implementation_type & impl,resolver_service_base &,implementation_type & other_impl)
```

AST · строки 114–119

```
117 Вызывает destroy(impl)
118 Записывает в impl значение static_cast<implementation_type&&>(other_impl)
```

<a id="sym-1613954"></a>

## boost::asio::detail::resolver_service_base::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/resolver_service_base.ipp, строка 121 · function

```
void boost::asio::detail::resolver_service_base::cancel(resolver_service_base::implementation_type & impl)
```

AST · строки 121–128

```
124 Вызывает BOOST_ASIO_HANDLER_OPERATION((scheduler_.context(), "resolver", &impl, 0, "cancel"))
127 Вызывает impl.reset(static_cast<void*>(0), socket_ops::noop_deleter())
```

<a id="sym-1613955"></a>

## boost::asio::detail::resolver_service_base::start_resolve_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/resolver_service_base.ipp, строка 130 · function

```
void boost::asio::detail::resolver_service_base::start_resolve_op(resolve_op * op)
```

AST · строки 130–143

```
132 Если (scheduler_locking_)
134   Вызывает start_work_thread()
135   Вызывает scheduler_.work_started()
136   Вызывает work_scheduler_->post_immediate_completion(op, false)
138 Иначе
140   Записывает в op->ec_ значение boost::asio::error::operation_not_supported
141   Вызывает scheduler_.post_immediate_completion(op, false)
```

<a id="sym-1613956"></a>

## boost::asio::detail::resolver_service_base::start_work_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/resolver_service_base.ipp, строка 145 · function

```
void boost::asio::detail::resolver_service_base::start_work_thread()
```

AST · строки 145–153

```
147 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
148 Если (!work_thread_.get())
150   Вызывает work_thread_.reset(new boost::asio::detail::thread( work_scheduler_runner(*work_scheduler_)))
```

<a id="sym-1613957"></a>

## boost::asio::detail::scheduler::thread_function::thread_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 42 · function

```
boost::asio::detail::scheduler::thread_function::thread_function(scheduler * s)
```

AST · строки 42–45

```
43 Инициализирует — : this_(s)
44 Пустое тело функции.
```

<a id="sym-1613958"></a>

## boost::asio::detail::scheduler::thread_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 47 · function

```
void boost::asio::detail::scheduler::thread_function::operator ()()
```

AST · строки 47–51

```
49 Объявляет — boost::system::error_code ec;
50 Вызывает this_->run(ec)
```

<a id="sym-1613959"></a>

## boost::asio::detail::scheduler::task_cleanup::~task_cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 59 · function

```
boost::asio::detail::scheduler::task_cleanup::~task_cleanup()
```

AST · строки 59–75

```
61 Если (this_thread_->private_outstanding_work > 0)
63   Вызывает boost::asio::detail::increment( scheduler_->outstanding_work_, this_thread_->private_outstanding_work)
67 Записывает в this_thread_->private_outstanding_work значение 0
71 Вызывает lock_->lock()
72 Записывает в scheduler_->task_interrupted_ значение true
73 Вызывает scheduler_->op_queue_.push(this_thread_->private_op_queue)
74 Вызывает scheduler_->op_queue_.push(&scheduler_->task_operation_)
```

<a id="sym-1613960"></a>

## boost::asio::detail::scheduler::work_cleanup::~work_cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 84 · function

```
boost::asio::detail::scheduler::work_cleanup::~work_cleanup()
```

AST · строки 84–105

```
86 Если (this_thread_->private_outstanding_work > 1)
88   Вызывает boost::asio::detail::increment( scheduler_->outstanding_work_, this_thread_->private_outstanding_work - 1)
92 Иначе
92   Если (this_thread_->private_outstanding_work < 1)
94     Вызывает scheduler_->work_finished()
96 Записывает в this_thread_->private_outstanding_work значение 0
98 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_THREADS)
99   Если (!this_thread_->private_op_queue.empty())
101     Вызывает lock_->lock()
102     Вызывает scheduler_->op_queue_.push(this_thread_->private_op_queue)
```

<a id="sym-1613961"></a>

## boost::asio::detail::scheduler::scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 112 · function

```
boost::asio::detail::scheduler::scheduler(boost::asio::execution_context & ctx,bool own_thread,get_task_func_type get_task)
```

AST · строки 112–137

```
114 Инициализирует — : boost::asio::detail::execution_context_service_base<scheduler>(ctx), one_thread_(config(ctx).get("scheduler", "concurrency_hint", 0) == 1), mutex_(config(ctx).get("scheduler", "locking", true), config(ctx).get("scheduler", "locking_spin_count", 0)), task_(0), get_task_(get_task), task_interrupted_(true), outstanding_work_(0), stopped_(false), shutdown_(false), concurrency_hint_(config(ctx).get("scheduler", "concurrency_hint", 0)), task_usec_(config(ctx).get("scheduler", "task_usec", -1L)), wait_usec_(config(ctx).get("scheduler", "wait_usec", -1L)), thread_(0)
129 Операция — BOOST_ASIO_HANDLER_TRACKING_INIT
131 Если (own_thread)
133   Операция — ++outstanding_work_
134   Объявляет — boost::asio::detail::signal_blocker sb;
135   Записывает в thread_ значение new boost::asio::detail::thread(thread_function(this))
```

<a id="sym-1613962"></a>

## boost::asio::detail::scheduler::~scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 139 · function

```
boost::asio::detail::scheduler::~scheduler()
```

AST · строки 139–150

```
141 Если (thread_)
143   Объявляет — mutex::scoped_lock lock(mutex_);
144   Записывает в shutdown_ значение true
145   Вызывает stop_all_threads(lock)
146   Вызывает lock.unlock()
147   Вызывает thread_->join()
148   Операция — delete thread_
```

<a id="sym-1613963"></a>

## boost::asio::detail::scheduler::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 152 · function

```
void boost::asio::detail::scheduler::shutdown()
```

AST · строки 152–179

```
154 Объявляет — mutex::scoped_lock lock(mutex_);
155 Записывает в shutdown_ значение true
156 Если (thread_)
157   Вызывает stop_all_threads(lock)
158 Вызывает lock.unlock()
161 Если (thread_)
163   Вызывает thread_->join()
164   Операция — delete thread_
165   Записывает в thread_ значение 0
169 Цикл с условием — while (!op_queue_.empty())
171   Объявляет — operation* o = op_queue_.front();
172   Вызывает op_queue_.pop()
173   Если (o != &task_operation_)
174     Вызывает o->destroy()
178 Записывает в task_ значение 0
```

<a id="sym-1613964"></a>

## boost::asio::detail::scheduler::init_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 181 · function

```
void boost::asio::detail::scheduler::init_task()
```

AST · строки 181–190

```
183 Объявляет — mutex::scoped_lock lock(mutex_);
184 Если (!shutdown_ && !task_)
186   Записывает в task_ значение get_task_(this->context())
187   Вызывает op_queue_.push(&task_operation_)
188   Вызывает wake_one_thread_and_unlock(lock)
```

<a id="sym-1613965"></a>

## boost::asio::detail::scheduler::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 192 · function

```
std::size_t boost::asio::detail::scheduler::run(boost::system::error_code & ec)
```

AST · строки 192–212

```
194 Записывает в ec значение boost::system::error_code()
195 Если (outstanding_work_ == 0)
197   Вызывает stop()
198   Возвращает 0
201 Объявляет — thread_info this_thread;
202 Записывает в this_thread.private_outstanding_work значение 0
203 Объявляет — thread_call_stack::context ctx(this, this_thread);
205 Объявляет — mutex::scoped_lock lock(mutex_);
207 Объявляет — std::size_t n = 0;
208 Цикл — for (; do_run_one(lock, this_thread, ec); lock.lock())
209   Если (n != (std::numeric_limits<std::size_t>::max)())
210     Операция — ++n
211 Возвращает n
```

<a id="sym-1613966"></a>

## boost::asio::detail::scheduler::run_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 214 · function

```
std::size_t boost::asio::detail::scheduler::run_one(boost::system::error_code & ec)
```

AST · строки 214–230

```
216 Записывает в ec значение boost::system::error_code()
217 Если (outstanding_work_ == 0)
219   Вызывает stop()
220   Возвращает 0
223 Объявляет — thread_info this_thread;
224 Записывает в this_thread.private_outstanding_work значение 0
225 Объявляет — thread_call_stack::context ctx(this, this_thread);
227 Объявляет — mutex::scoped_lock lock(mutex_);
229 Возвращает do_run_one(lock, this_thread, ec)
```

<a id="sym-1613967"></a>

## boost::asio::detail::scheduler::wait_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 232 · function

```
std::size_t boost::asio::detail::scheduler::wait_one(long usec,boost::system::error_code & ec)
```

AST · строки 232–248

```
234 Записывает в ec значение boost::system::error_code()
235 Если (outstanding_work_ == 0)
237   Вызывает stop()
238   Возвращает 0
241 Объявляет — thread_info this_thread;
242 Записывает в this_thread.private_outstanding_work значение 0
243 Объявляет — thread_call_stack::context ctx(this, this_thread);
245 Объявляет — mutex::scoped_lock lock(mutex_);
247 Возвращает do_wait_one(lock, this_thread, usec, ec)
```

<a id="sym-1613968"></a>

## boost::asio::detail::scheduler::poll

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 250 · function

```
std::size_t boost::asio::detail::scheduler::poll(boost::system::error_code & ec)
```

AST · строки 250–279

```
252 Записывает в ec значение boost::system::error_code()
253 Если (outstanding_work_ == 0)
255   Вызывает stop()
256   Возвращает 0
259 Объявляет — thread_info this_thread;
260 Записывает в this_thread.private_outstanding_work значение 0
261 Объявляет — thread_call_stack::context ctx(this, this_thread);
263 Объявляет — mutex::scoped_lock lock(mutex_);
265 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_THREADS)
269   Если (one_thread_)
270     Если (thread_info* outer_info = static_cast<thread_info*>(ctx.next_by_key()))
271       Вызывает op_queue_.push(outer_info->private_op_queue)
274 Объявляет — std::size_t n = 0;
275 Цикл — for (; do_poll_one(lock, this_thread, ec); lock.lock())
276   Если (n != (std::numeric_limits<std::size_t>::max)())
277     Операция — ++n
278 Возвращает n
```

<a id="sym-1613969"></a>

## boost::asio::detail::scheduler::poll_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 281 · function

```
std::size_t boost::asio::detail::scheduler::poll_one(boost::system::error_code & ec)
```

AST · строки 281–306

```
283 Записывает в ec значение boost::system::error_code()
284 Если (outstanding_work_ == 0)
286   Вызывает stop()
287   Возвращает 0
290 Объявляет — thread_info this_thread;
291 Записывает в this_thread.private_outstanding_work значение 0
292 Объявляет — thread_call_stack::context ctx(this, this_thread);
294 Объявляет — mutex::scoped_lock lock(mutex_);
296 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_THREADS)
300   Если (one_thread_)
301     Если (thread_info* outer_info = static_cast<thread_info*>(ctx.next_by_key()))
302       Вызывает op_queue_.push(outer_info->private_op_queue)
305 Возвращает do_poll_one(lock, this_thread, ec)
```

<a id="sym-1613970"></a>

## boost::asio::detail::scheduler::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 308 · function

```
void boost::asio::detail::scheduler::stop()
```

AST · строки 308–312

```
310 Объявляет — mutex::scoped_lock lock(mutex_);
311 Вызывает stop_all_threads(lock)
```

<a id="sym-1613971"></a>

## boost::asio::detail::scheduler::stopped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 314 · function

```
bool boost::asio::detail::scheduler::stopped() const
```

AST · строки 314–318

```
316 Объявляет — mutex::scoped_lock lock(mutex_);
317 Возвращает stopped_
```

<a id="sym-1613972"></a>

## boost::asio::detail::scheduler::restart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 320 · function

```
void boost::asio::detail::scheduler::restart()
```

AST · строки 320–324

```
322 Объявляет — mutex::scoped_lock lock(mutex_);
323 Записывает в stopped_ значение false
```

<a id="sym-1613973"></a>

## boost::asio::detail::scheduler::compensating_work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 326 · function

```
void boost::asio::detail::scheduler::compensating_work_started()
```

AST · строки 326–331

```
328 Объявляет — thread_info_base* this_thread = thread_call_stack::contains(this);
329 Вызывает BOOST_ASIO_ASSUME(this_thread != 0)
330 Операция — ++static_cast<thread_info*>(this_thread)->private_outstanding_work
```

<a id="sym-1613974"></a>

## boost::asio::detail::scheduler::can_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 333 · function

```
bool boost::asio::detail::scheduler::can_dispatch()
```

AST · строки 333–336

```
335 Возвращает thread_call_stack::contains(this) != 0
```

<a id="sym-1613975"></a>

## boost::asio::detail::scheduler::capture_current_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 338 · function

```
void boost::asio::detail::scheduler::capture_current_exception()
```

AST · строки 338–342

```
340 Если (thread_info_base* this_thread = thread_call_stack::contains(this))
341   Вызывает this_thread->capture_current_exception()
```

<a id="sym-1613976"></a>

## boost::asio::detail::scheduler::post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 344 · function

```
void boost::asio::detail::scheduler::post_immediate_completion(scheduler::operation * op,bool is_continuation)
```

AST · строки 344–365

```
347 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_THREADS)
348   Если (one_thread_ || is_continuation)
350     Если (thread_info_base* this_thread = thread_call_stack::contains(this))
352       Операция — ++static_cast<thread_info*>(this_thread)->private_outstanding_work
353       Вызывает static_cast<thread_info*>(this_thread)->private_op_queue.push(op)
354       Завершает вызов без значения
357   Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_THREADS)
358     Операция — (void)is_continuation
361 Вызывает work_started()
362 Объявляет — mutex::scoped_lock lock(mutex_);
363 Вызывает op_queue_.push(op)
364 Вызывает wake_one_thread_and_unlock(lock)
```

<a id="sym-1613977"></a>

## boost::asio::detail::scheduler::post_immediate_completions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 367 · function

```
void boost::asio::detail::scheduler::post_immediate_completions(std::size_t n,op_queue<scheduler::operation> & ops,bool is_continuation)
```

AST · строки 367–389

```
370 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_THREADS)
371   Если (one_thread_ || is_continuation)
373     Если (thread_info_base* this_thread = thread_call_stack::contains(this))
375       Обновляет static_cast<thread_info*>(this_thread)->private_outstanding_work операцией += с static_cast<long>(n)
377       Вызывает static_cast<thread_info*>(this_thread)->private_op_queue.push(ops)
378       Завершает вызов без значения
381   Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_THREADS)
382     Операция — (void)is_continuation
385 Вызывает increment(outstanding_work_, static_cast<long>(n))
386 Объявляет — mutex::scoped_lock lock(mutex_);
387 Вызывает op_queue_.push(ops)
388 Вызывает wake_one_thread_and_unlock(lock)
```

<a id="sym-1613978"></a>

## boost::asio::detail::scheduler::post_deferred_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 391 · function

```
void boost::asio::detail::scheduler::post_deferred_completion(scheduler::operation * op)
```

AST · строки 391–407

```
393 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_THREADS)
394   Если (one_thread_)
396     Если (thread_info_base* this_thread = thread_call_stack::contains(this))
398       Вызывает static_cast<thread_info*>(this_thread)->private_op_queue.push(op)
399       Завершает вызов без значения
404 Объявляет — mutex::scoped_lock lock(mutex_);
405 Вызывает op_queue_.push(op)
406 Вызывает wake_one_thread_and_unlock(lock)
```

<a id="sym-1613979"></a>

## boost::asio::detail::scheduler::post_deferred_completions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 409 · function

```
void boost::asio::detail::scheduler::post_deferred_completions(op_queue<scheduler::operation> & ops)
```

AST · строки 409–429

```
412 Если (!ops.empty())
414   Ветка препроцессора — #if defined(BOOST_ASIO_HAS_THREADS)
415     Если (one_thread_)
417       Если (thread_info_base* this_thread = thread_call_stack::contains(this))
419         Вызывает static_cast<thread_info*>(this_thread)->private_op_queue.push(ops)
420         Завершает вызов без значения
425   Объявляет — mutex::scoped_lock lock(mutex_);
426   Вызывает op_queue_.push(ops)
427   Вызывает wake_one_thread_and_unlock(lock)
```

<a id="sym-1613980"></a>

## boost::asio::detail::scheduler::do_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 431 · function

```
void boost::asio::detail::scheduler::do_dispatch(scheduler::operation * op)
```

AST · строки 431–438

```
434 Вызывает work_started()
435 Объявляет — mutex::scoped_lock lock(mutex_);
436 Вызывает op_queue_.push(op)
437 Вызывает wake_one_thread_and_unlock(lock)
```

<a id="sym-1613981"></a>

## boost::asio::detail::scheduler::abandon_operations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 440 · function

```
void boost::asio::detail::scheduler::abandon_operations(op_queue<scheduler::operation> & ops)
```

AST · строки 440–445

```
443 Объявляет — op_queue<scheduler::operation> ops2;
444 Вызывает ops2.push(ops)
```

<a id="sym-1613982"></a>

## boost::asio::detail::scheduler::do_run_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 447 · function

```
std::size_t boost::asio::detail::scheduler::do_run_one(mutex::scoped_lock & lock,scheduler::thread_info & this_thread,const boost::system::error_code & ec)
```

AST · строки 447–517

```
451 Цикл с условием — while (!stopped_)
453   Если (!op_queue_.empty())
456     Объявляет — operation* o = op_queue_.front();
457     Вызывает op_queue_.pop()
458     Объявляет — bool more_handlers = (!op_queue_.empty());
460     Если (o == &task_operation_)
462       Записывает в task_interrupted_ значение more_handlers || task_usec_ == 0
464       Если (more_handlers && !one_thread_ && wait_usec_ != 0)
465         Вызывает wakeup_event_.unlock_and_signal_one(lock)
466       Иначе
467         Вызывает lock.unlock()
469       Объявляет — task_cleanup on_exit = { this, &lock, &this_thread };
470       Операция — (void)on_exit
475       Вызывает task_->run(more_handlers ? 0 : task_usec_, this_thread.private_op_queue)
478     Иначе
480       Объявляет — std::size_t task_result = o->task_result_;
482       Если (more_handlers && !one_thread_)
483         Вызывает wake_one_thread_and_unlock(lock)
484       Иначе
485         Вызывает lock.unlock()
488       Объявляет — work_cleanup on_exit = { this, &lock, &this_thread };
489       Операция — (void)on_exit
492       Вызывает o->complete(this, ec, task_result)
493       Вызывает this_thread.rethrow_pending_exception()
495       Возвращает 1
498   Иначе
500     Если (wait_usec_ == 0)
502       Вызывает lock.unlock()
503       Вызывает lock.lock()
505     Иначе
507       Вызывает wakeup_event_.clear(lock)
508       Если (wait_usec_ > 0)
509         Вызывает wakeup_event_.wait_for_usec(lock, wait_usec_)
510       Иначе
511         Вызывает wakeup_event_.wait(lock)
516 Возвращает 0
```

<a id="sym-1613983"></a>

## boost::asio::detail::scheduler::do_wait_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 519 · function

```
std::size_t boost::asio::detail::scheduler::do_wait_one(mutex::scoped_lock & lock,scheduler::thread_info & this_thread,long usec,const boost::system::error_code & ec)
```

AST · строки 519–590

```
523 Если (stopped_)
524   Возвращает 0
526 Объявляет — operation* o = op_queue_.front();
527 Если (o == 0)
529   Вызывает wakeup_event_.clear(lock)
530   Записывает в usec значение (wait_usec_ >= 0 && wait_usec_ < usec) ? wait_usec_ : usec
531   Вызывает wakeup_event_.wait_for_usec(lock, usec)
532   Записывает в usec значение 0
533   Записывает в o значение op_queue_.front()
536 Если (o == &task_operation_)
538   Вызывает op_queue_.pop()
539   Объявляет — bool more_handlers = (!op_queue_.empty());
541   Записывает в usec значение (task_usec_ >= 0 && task_usec_ < usec) ? task_usec_ : usec
542   Записывает в task_interrupted_ значение more_handlers || usec == 0
544   Если (more_handlers && !one_thread_ && wait_usec_ != 0)
545     Вызывает wakeup_event_.unlock_and_signal_one(lock)
546   Иначе
547     Вызывает lock.unlock()
550   Объявляет — task_cleanup on_exit = { this, &lock, &this_thread };
551   Операция — (void)on_exit
556   Вызывает task_->run(more_handlers ? 0 : usec, this_thread.private_op_queue)
559   Записывает в o значение op_queue_.front()
560   Если (o == &task_operation_)
562     Если (!one_thread_)
563       Вызывает wakeup_event_.maybe_unlock_and_signal_one(lock)
564     Возвращает 0
568 Если (o == 0)
569   Возвращает 0
571 Вызывает op_queue_.pop()
572 Объявляет — bool more_handlers = (!op_queue_.empty());
574 Объявляет — std::size_t task_result = o->task_result_;
576 Если (more_handlers && !one_thread_)
577   Вызывает wake_one_thread_and_unlock(lock)
578 Иначе
579   Вызывает lock.unlock()
582 Объявляет — work_cleanup on_exit = { this, &lock, &this_thread };
583 Операция — (void)on_exit
586 Вызывает o->complete(this, ec, task_result)
587 Вызывает this_thread.rethrow_pending_exception()
589 Возвращает 1
```

<a id="sym-1613984"></a>

## boost::asio::detail::scheduler::do_poll_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 592 · function

```
std::size_t boost::asio::detail::scheduler::do_poll_one(mutex::scoped_lock & lock,scheduler::thread_info & this_thread,const boost::system::error_code & ec)
```

AST · строки 592–645

```
596 Если (stopped_)
597   Возвращает 0
599 Объявляет — operation* o = op_queue_.front();
600 Если (o == &task_operation_)
602   Вызывает op_queue_.pop()
603   Вызывает lock.unlock()
606   Объявляет — task_cleanup c = { this, &lock, &this_thread };
607   Операция — (void)c
612   Вызывает task_->run(0, this_thread.private_op_queue)
615   Записывает в o значение op_queue_.front()
616   Если (o == &task_operation_)
618     Вызывает wakeup_event_.maybe_unlock_and_signal_one(lock)
619     Возвращает 0
623 Если (o == 0)
624   Возвращает 0
626 Вызывает op_queue_.pop()
627 Объявляет — bool more_handlers = (!op_queue_.empty());
629 Объявляет — std::size_t task_result = o->task_result_;
631 Если (more_handlers && !one_thread_)
632   Вызывает wake_one_thread_and_unlock(lock)
633 Иначе
634   Вызывает lock.unlock()
637 Объявляет — work_cleanup on_exit = { this, &lock, &this_thread };
638 Операция — (void)on_exit
641 Вызывает o->complete(this, ec, task_result)
642 Вызывает this_thread.rethrow_pending_exception()
644 Возвращает 1
```

<a id="sym-1613985"></a>

## boost::asio::detail::scheduler::stop_all_threads

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 647 · function

```
void boost::asio::detail::scheduler::stop_all_threads(mutex::scoped_lock & lock)
```

AST · строки 647–658

```
650 Записывает в stopped_ значение true
651 Вызывает wakeup_event_.signal_all(lock)
653 Если (!task_interrupted_ && task_)
655   Записывает в task_interrupted_ значение true
656   Вызывает task_->interrupt()
```

<a id="sym-1613986"></a>

## boost::asio::detail::scheduler::wake_one_thread_and_unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 660 · function

```
void boost::asio::detail::scheduler::wake_one_thread_and_unlock(mutex::scoped_lock & lock)
```

AST · строки 660–672

```
663 Если (wait_usec_ == 0 || !wakeup_event_.maybe_unlock_and_signal_one(lock))
665   Если (!task_interrupted_ && task_)
667     Записывает в task_interrupted_ значение true
668     Вызывает task_->interrupt()
670   Вызывает lock.unlock()
```

<a id="sym-1613987"></a>

## boost::asio::detail::scheduler::get_default_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/scheduler.ipp, строка 674 · function

```
scheduler_task * boost::asio::detail::scheduler::get_default_task(boost::asio::execution_context & ctx)
```

AST · строки 674–681

```
676 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT)
677   Возвращает &use_service<io_uring_service>(ctx)
678   Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT)
679     Возвращает &use_service<reactor>(ctx)
```

<a id="sym-1613988"></a>

## boost::asio::detail::select_reactor::post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.hpp, строка 38 · function

```
void boost::asio::detail::select_reactor::post_immediate_completion(operation * op,bool is_continuation) const
```

Передаёт управление scheduler_.post_immediate_completion с аргументами op, is_continuation. Сам вызов записан как отдельная инструкция.

AST · строки 38–42

```
41 Вызывает scheduler_.post_immediate_completion(op, is_continuation)
```

<a id="sym-1613989"></a>

## boost::asio::detail::select_reactor::add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.hpp, строка 45 · function

```
void boost::asio::detail::select_reactor::add_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_add_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает do_add_timer_queue(queue)
```

<a id="sym-1613990"></a>

## boost::asio::detail::select_reactor::remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.hpp, строка 52 · function

```
void boost::asio::detail::select_reactor::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_remove_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает do_remove_timer_queue(queue)
```

<a id="sym-1613991"></a>

## boost::asio::detail::select_reactor::schedule_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.hpp, строка 58 · function

```
void boost::asio::detail::select_reactor::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

AST · строки 58–74

```
62 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
64 Если (shutdown_)
66   Вызывает scheduler_.post_immediate_completion(op, false)
67   Завершает вызов без значения
70 Объявляет — bool earliest = queue.enqueue_timer(time, timer, op);
71 Вызывает scheduler_.work_started()
72 Если (earliest)
73   Вызывает interrupter_.interrupt()
```

<a id="sym-1613992"></a>

## boost::asio::detail::select_reactor::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.hpp, строка 77 · function

```
std::size_t boost::asio::detail::select_reactor::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled)
```

AST · строки 77–87

```
81 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
82 Объявляет — op_queue<operation> ops;
83 Объявляет — std::size_t n = queue.cancel_timer(timer, ops, max_cancelled);
84 Вызывает lock.unlock()
85 Вызывает scheduler_.post_deferred_completions(ops)
86 Возвращает n
```

<a id="sym-1613993"></a>

## boost::asio::detail::select_reactor::cancel_timer_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.hpp, строка 90 · function

```
void boost::asio::detail::select_reactor::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

AST · строки 90–99

```
94 Объявляет — mutex::scoped_lock lock(mutex_);
95 Объявляет — op_queue<operation> ops;
96 Вызывает queue.cancel_timer_by_key(timer, ops, cancellation_key)
97 Вызывает lock.unlock()
98 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1613994"></a>

## boost::asio::detail::select_reactor::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.hpp, строка 102 · function

```
void boost::asio::detail::select_reactor::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

AST · строки 102–112

```
106 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
107 Объявляет — op_queue<operation> ops;
108 Вызывает queue.cancel_timer(target, ops)
109 Вызывает queue.move_timer(target, source)
110 Вызывает lock.unlock()
111 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1613995"></a>

## boost::asio::detail::select_reactor::thread_function::thread_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 47 · function

```
boost::asio::detail::select_reactor::thread_function::thread_function(select_reactor * r)
```

AST · строки 47–50

```
48 Инициализирует — : this_(r)
49 Пустое тело функции.
```

<a id="sym-1613996"></a>

## boost::asio::detail::select_reactor::thread_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 52 · function

```
void boost::asio::detail::select_reactor::thread_function::operator ()()
```

Передаёт управление this_->run_thread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает this_->run_thread()
```

<a id="sym-1613997"></a>

## boost::asio::detail::select_reactor::select_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 62 · function

```
boost::asio::detail::select_reactor::select_reactor(boost::asio::execution_context & ctx)
```

AST · строки 62–78

```
63 Инициализирует — : execution_context_service_base<select_reactor>(ctx), scheduler_(use_service<scheduler_type>(ctx)), mutex_(), interrupter_(), #if defined(BOOST_ASIO_HAS_IOCP) stop_thread_(false), thread_(0), restart_reactor_(this), #endif // defined(BOOST_ASIO_HAS_IOCP) shutdown_(false)
74 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_IOCP)
75   Объявляет — boost::asio::detail::signal_blocker sb;
76   Записывает в thread_ значение new boost::asio::detail::thread(thread_function(this))
```

<a id="sym-1613998"></a>

## boost::asio::detail::select_reactor::~select_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 80 · function

```
boost::asio::detail::select_reactor::~select_reactor()
```

Передаёт управление shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает shutdown()
```

<a id="sym-1613999"></a>

## boost::asio::detail::select_reactor::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 85 · function

```
void boost::asio::detail::select_reactor::shutdown()
```

AST · строки 85–113

```
87 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
88 Записывает в shutdown_ значение true
89 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_IOCP)
90   Записывает в stop_thread_ значение true
91   Если (thread_)
92     Вызывает interrupter_.interrupt()
94 Вызывает lock.unlock()
96 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_IOCP)
97   Если (thread_)
99     Вызывает thread_->join()
100     Операция — delete thread_
101     Записывает в thread_ значение 0
105 Объявляет — op_queue<operation> ops;
107 Цикл — for (int i = 0; i < max_ops; ++i)
108   Вызывает op_queue_[i].get_all_operations(ops)
110 Вызывает timer_queues_.get_all_timers(ops)
112 Вызывает scheduler_.abandon_operations(ops)
```

<a id="sym-1614000"></a>

## boost::asio::detail::select_reactor::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 115 · function

```
void boost::asio::detail::select_reactor::notify_fork(boost::asio::execution_context::fork_event fork_ev)
```

AST · строки 115–124

```
118 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_IOCP)
119   Операция — (void)fork_ev
120   Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_IOCP)
121     Если (fork_ev == boost::asio::execution_context::fork_child)
122       Вызывает interrupter_.recreate()
```

