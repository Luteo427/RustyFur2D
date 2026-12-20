# Записи 1624001–1625000

[По модулям](README.md) · [Предыдущий том](symbols-1624.md) · [Следующий том](symbols-1626.md)

<a id="sym-1624001"></a>

## boost::beast::websocket::stream::compress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 695 · prototype

```
void boost::beast::websocket::stream::compress(bool value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623902)

<a id="sym-1624002"></a>

## boost::beast::websocket::stream::compress

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 699 · prototype

```
bool boost::beast::websocket::stream::compress() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623903)

<a id="sym-1624003"></a>

## boost::beast::websocket::stream::handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 764 · prototype

```
void boost::beast::websocket::stream::handshake(string_view host,string_view target)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623832)

<a id="sym-1624004"></a>

## boost::beast::websocket::stream::handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 821 · prototype

```
void boost::beast::websocket::stream::handshake(response_type & res,string_view host,string_view target)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623833)

<a id="sym-1624005"></a>

## boost::beast::websocket::stream::handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 870 · prototype

```
void boost::beast::websocket::stream::handshake(string_view host,string_view target,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623834)

<a id="sym-1624006"></a>

## boost::beast::websocket::stream::handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 926 · prototype

```
void boost::beast::websocket::stream::handshake(response_type & res,string_view host,string_view target,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623835)

<a id="sym-1624007"></a>

## boost::beast::websocket::stream::async_handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1004 · prototype

```
HandshakeHandler boost::beast::websocket::stream::async_handshake(string_view host,string_view target,HandshakeHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1624008"></a>

## boost::beast::websocket::stream::async_handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1092 · prototype

```
HandshakeHandler boost::beast::websocket::stream::async_handshake(response_type & res,string_view host,string_view target,HandshakeHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1624009"></a>

## boost::beast::websocket::stream::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1143 · prototype

```
void boost::beast::websocket::stream::accept()
```

[Разбор связанной реализации](symbols-1624.md#sym-1623795)

<a id="sym-1624010"></a>

## boost::beast::websocket::stream::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1182 · prototype

```
void boost::beast::websocket::stream::accept(error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623796)

<a id="sym-1624011"></a>

## boost::beast::websocket::stream::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1231 · prototype

```
void boost::beast::websocket::stream::accept(ConstBufferSequence const & buffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624012"></a>

## boost::beast::websocket::stream::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1280 · prototype

```
void boost::beast::websocket::stream::accept(ConstBufferSequence const & buffers,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624013"></a>

## boost::beast::websocket::stream::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1319 · prototype

```
void boost::beast::websocket::stream::accept(http::request<Body,http::basic_fields<Allocator>> const & req)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623799)

<a id="sym-1624014"></a>

## boost::beast::websocket::stream::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1357 · prototype

```
void boost::beast::websocket::stream::accept(http::request<Body,http::basic_fields<Allocator>> const & req,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623800)

<a id="sym-1624015"></a>

## boost::beast::websocket::stream::async_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1418 · prototype

```
AcceptHandler boost::beast::websocket::stream::async_accept(AcceptHandler && handler=net::default_completion_token_t<executor_type>{} ,typename std::enable_if<!net::is_const_buffer_sequence<AcceptHandler>::value>::type * =nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624016"></a>

## boost::beast::websocket::stream::async_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1494 · prototype

```
AcceptHandler boost::beast::websocket::stream::async_accept(ConstBufferSequence const & buffers,AcceptHandler && handler=net::default_completion_token_t<executor_type>{} ,typename std::enable_if<net::is_const_buffer_sequence<ConstBufferSequence>::value>::type * =0,typename std::enable_if<!http::detail::is_header<ConstBufferSequence>::value>::type * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624017"></a>

## boost::beast::websocket::stream::async_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1564 · prototype

```
AcceptHandler boost::beast::websocket::stream::async_accept(http::request<Body,http::basic_fields<Allocator>> const & req,AcceptHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1624018"></a>

## boost::beast::websocket::stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1610 · prototype

```
void boost::beast::websocket::stream::close(close_reason const & cr)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623808)

<a id="sym-1624019"></a>

## boost::beast::websocket::stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1645 · prototype

```
void boost::beast::websocket::stream::close(close_reason const & cr,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623809)

<a id="sym-1624020"></a>

## boost::beast::websocket::stream::async_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1721 · prototype

```
CloseHandler boost::beast::websocket::stream::async_close(close_reason const & cr,CloseHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1624021"></a>

## boost::beast::websocket::stream::ping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1754 · prototype

```
void boost::beast::websocket::stream::ping(ping_data const & payload)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623843)

<a id="sym-1624022"></a>

## boost::beast::websocket::stream::ping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1777 · prototype

```
void boost::beast::websocket::stream::ping(ping_data const & payload,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623844)

<a id="sym-1624023"></a>

## boost::beast::websocket::stream::async_ping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1842 · prototype

```
PingHandler boost::beast::websocket::stream::async_ping(ping_data const & payload,PingHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1624024"></a>

## boost::beast::websocket::stream::pong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1873 · prototype

```
void boost::beast::websocket::stream::pong(ping_data const & payload)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623845)

<a id="sym-1624025"></a>

## boost::beast::websocket::stream::pong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1900 · prototype

```
void boost::beast::websocket::stream::pong(ping_data const & payload,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623846)

<a id="sym-1624026"></a>

## boost::beast::websocket::stream::async_pong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 1969 · prototype

```
PongHandler boost::beast::websocket::stream::async_pong(ping_data const & payload,PongHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1624027"></a>

## boost::beast::websocket::stream::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2022 · prototype

```
std::size_t boost::beast::websocket::stream::read(DynamicBuffer & buffer)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623857)

<a id="sym-1624028"></a>

## boost::beast::websocket::stream::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2065 · prototype

```
std::size_t boost::beast::websocket::stream::read(DynamicBuffer & buffer,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623858)

<a id="sym-1624029"></a>

## boost::beast::websocket::stream::async_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2150 · prototype

```
ReadHandler boost::beast::websocket::stream::async_read(DynamicBuffer & buffer,ReadHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1624030"></a>

## boost::beast::websocket::stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2205 · prototype

```
std::size_t boost::beast::websocket::stream::read_some(DynamicBuffer & buffer,std::size_t limit)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623860)

<a id="sym-1624031"></a>

## boost::beast::websocket::stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2256 · prototype

```
std::size_t boost::beast::websocket::stream::read_some(DynamicBuffer & buffer,std::size_t limit,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623861)

<a id="sym-1624032"></a>

## boost::beast::websocket::stream::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2350 · prototype

```
ReadHandler boost::beast::websocket::stream::async_read_some(DynamicBuffer & buffer,std::size_t limit,ReadHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1624033"></a>

## boost::beast::websocket::stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2403 · prototype

```
std::size_t boost::beast::websocket::stream::read_some(MutableBufferSequence const & buffers)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623863)

<a id="sym-1624034"></a>

## boost::beast::websocket::stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2466 · prototype

```
std::size_t boost::beast::websocket::stream::read_some(MutableBufferSequence const & buffers,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623864)

<a id="sym-1624035"></a>

## boost::beast::websocket::stream::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2562 · prototype

```
ReadHandler boost::beast::websocket::stream::async_read_some(MutableBufferSequence const & buffers,ReadHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1624036"></a>

## boost::beast::websocket::stream::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2601 · prototype

```
std::size_t boost::beast::websocket::stream::write(ConstBufferSequence const & buffers)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623952)

<a id="sym-1624037"></a>

## boost::beast::websocket::stream::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2630 · prototype

```
std::size_t boost::beast::websocket::stream::write(ConstBufferSequence const & buffers,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623953)

<a id="sym-1624038"></a>

## boost::beast::websocket::stream::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2704 · prototype

```
WriteHandler boost::beast::websocket::stream::async_write(ConstBufferSequence const & buffers,WriteHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1624039"></a>

## boost::beast::websocket::stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2739 · prototype

```
std::size_t boost::beast::websocket::stream::write_some(bool fin,ConstBufferSequence const & buffers)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623949)

<a id="sym-1624040"></a>

## boost::beast::websocket::stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2775 · prototype

```
std::size_t boost::beast::websocket::stream::write_some(bool fin,ConstBufferSequence const & buffers,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623950)

<a id="sym-1624041"></a>

## boost::beast::websocket::stream::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2855 · prototype

```
WriteHandler boost::beast::websocket::stream::async_write_some(bool fin,ConstBufferSequence const & buffers,WriteHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1624042"></a>

## boost::beast::websocket::stream::default_decorate_req

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2885 · function

```
void boost::beast::websocket::stream::default_decorate_req(request_type &)
```

AST · строки 2885–2885

```
2885 Пустое тело функции.
```

<a id="sym-1624043"></a>

## boost::beast::websocket::stream::default_decorate_res

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2886 · function

```
void boost::beast::websocket::stream::default_decorate_res(response_type &)
```

AST · строки 2886–2886

```
2886 Пустое тело функции.
```

<a id="sym-1624044"></a>

## boost::beast::websocket::stream::do_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2894 · prototype

```
void boost::beast::websocket::stream::do_accept(Buffers const & buffers,Decorator const & decorator,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623794)

<a id="sym-1624045"></a>

## boost::beast::websocket::stream::do_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2903 · prototype

```
void boost::beast::websocket::stream::do_accept(http::request<Body,http::basic_fields<Allocator>> const & req,Decorator const & decorator,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623793)

<a id="sym-1624046"></a>

## boost::beast::websocket::stream::do_handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2911 · prototype

```
void boost::beast::websocket::stream::do_handshake(response_type * res_p,string_view host,string_view target,RequestDecorator const & decorator,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623829)

<a id="sym-1624047"></a>

## boost::beast::websocket::stream::do_fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2921 · prototype

```
void boost::beast::websocket::stream::do_fail(std::uint16_t code,error_code ev,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623904)

<a id="sym-1624048"></a>

## boost::beast::websocket::seed_prng

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream.hpp, строка 2952 · function

```
void boost::beast::websocket::seed_prng(std::seed_seq & ss)
```

Передаёт управление detail::prng_seed с аргументами &ss. Сам вызов записан как отдельная инструкция.

AST · строки 2952–2955

```
2954 Вызывает detail::prng_seed(&ss)
```

<a id="sym-1624049"></a>

## boost::beast::websocket::stream_base::never

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream_base.hpp, строка 38 · function

```
time_point boost::beast::websocket::stream_base::never()
```

AST · строки 38–41

```
40 Возвращает (time_point::max)()
```

<a id="sym-1624050"></a>

## boost::beast::websocket::stream_base::none

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream_base.hpp, строка 46 · function

```
duration boost::beast::websocket::stream_base::none()
```

AST · строки 46–49

```
48 Возвращает (duration::max)()
```

<a id="sym-1624051"></a>

## boost::beast::websocket::stream_base::decorator::decorator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream_base.hpp, строка 64 · prototype

```
boost::beast::websocket::stream_base::decorator::decorator(decorator &&)
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1624052"></a>

## boost::beast::websocket::stream_base::decorator::decorator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream_base.hpp, строка 79 · function

```
boost::beast::websocket::stream_base::decorator::decorator(Decorator && f)
```

AST · строки 79–82

```
80 Инициализирует — : d_(std::forward<Decorator>(f))
81 Пустое тело функции.
```

<a id="sym-1624053"></a>

## boost::beast::websocket::stream_base::timeout::suggested

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/stream_base.hpp, строка 145 · function

```
timeout boost::beast::websocket::stream_base::timeout::suggested(role_type role)
```

AST · строки 145–163

```
147 Объявляет — timeout opt{};
148 Выбор ветви — switch(role)
150   Ветка role_type::client
151     Записывает в opt.handshake_timeout значение std::chrono::seconds(30)
152     Записывает в opt.idle_timeout значение none()
153     Записывает в opt.keep_alive_pings значение false
154     Выходит из ближайшего цикла или switch — break;
156   Ветка role_type::server
157     Записывает в opt.handshake_timeout значение std::chrono::seconds(30)
158     Записывает в opt.idle_timeout значение std::chrono::seconds(300)
159     Записывает в opt.keep_alive_pings значение true
160     Выходит из ближайшего цикла или switch — break;
162 Возвращает opt
```

<a id="sym-1624054"></a>

## boost::beast::websocket::teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/teardown.hpp, строка 45 · function

```
void boost::beast::websocket::teardown(role_type role,Socket & socket,error_code & ec)
```

AST · строки 45–61

```
50 Вызывает boost::ignore_unused(role, socket, ec)
59 Операция — static_assert(sizeof(Socket)==-1, "Unknown Socket type in teardown.");
```

<a id="sym-1624055"></a>

## boost::beast::websocket::async_teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/teardown.hpp, строка 102 · function

```
void boost::beast::websocket::async_teardown(role_type role,Socket & socket,TeardownHandler && handler)
```

AST · строки 102–118

```
107 Вызывает boost::ignore_unused(role, socket, handler)
116 Операция — static_assert(sizeof(Socket)==-1, "Unknown Socket type in async_teardown.");
```

<a id="sym-1624056"></a>

## boost::beast::websocket::teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/teardown.hpp, строка 148 · prototype

```
void boost::beast::websocket::teardown(role_type role,net::basic_stream_socket<Protocol,Executor> & socket,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623942)

<a id="sym-1624057"></a>

## boost::beast::websocket::async_teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/websocket/teardown.hpp, строка 204 · prototype

```
void boost::beast::websocket::async_teardown(role_type role,net::basic_stream_socket<Protocol,Executor> & socket,TeardownHandler && handler)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623943)

<a id="sym-1624058"></a>

## boost::beast::zlib::deflate_stream::deflate_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/deflate_stream.hpp, строка 80 · function

```
boost::beast::zlib::deflate_stream::deflate_stream()
```

Передаёт управление reset с аргументами 6, 15, def_mem_level, Strategy::normal. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает reset(6, 15, def_mem_level, Strategy::normal)
```

<a id="sym-1624059"></a>

## boost::beast::zlib::deflate_stream::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/deflate_stream.hpp, строка 108 · function

```
void boost::beast::zlib::deflate_stream::reset(int level,int windowBits,int memLevel,Strategy strategy)
```

Передаёт управление doReset с аргументами level, windowBits, memLevel, strategy. Сам вызов записан как отдельная инструкция.

AST · строки 108–115

```
114 Вызывает doReset(level, windowBits, memLevel, strategy)
```

<a id="sym-1624060"></a>

## boost::beast::zlib::deflate_stream::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/deflate_stream.hpp, строка 127 · function

```
void boost::beast::zlib::deflate_stream::reset()
```

Передаёт управление doReset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает doReset()
```

<a id="sym-1624061"></a>

## boost::beast::zlib::deflate_stream::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/deflate_stream.hpp, строка 142 · function

```
void boost::beast::zlib::deflate_stream::clear()
```

Передаёт управление doClear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает doClear()
```

<a id="sym-1624062"></a>

## boost::beast::zlib::deflate_stream::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/deflate_stream.hpp, строка 158 · function

```
std::size_t boost::beast::zlib::deflate_stream::upper_bound(std::size_t sourceLen) const
```

Возвращает результат doUpperBound с аргументами sourceLen. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает doUpperBound(sourceLen)
```

<a id="sym-1624063"></a>

## boost::beast::zlib::deflate_stream::tune

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/deflate_stream.hpp, строка 174 · function

```
void boost::beast::zlib::deflate_stream::tune(int good_length,int max_lazy,int nice_length,int max_chain)
```

Передаёт управление doTune с аргументами good_length, max_lazy, nice_length, max_chain. Сам вызов записан как отдельная инструкция.

AST · строки 174–181

```
180 Вызывает doTune(good_length, max_lazy, nice_length, max_chain)
```

<a id="sym-1624064"></a>

## boost::beast::zlib::deflate_stream::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/deflate_stream.hpp, строка 294 · function

```
void boost::beast::zlib::deflate_stream::write(z_params & zs,Flush flush,error_code & ec)
```

Передаёт управление doWrite с аргументами zs, flush, ec. Сам вызов записан как отдельная инструкция.

AST · строки 294–300

```
299 Вызывает doWrite(zs, flush, ec)
```

<a id="sym-1624065"></a>

## boost::beast::zlib::deflate_stream::params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/deflate_stream.hpp, строка 322 · function

```
void boost::beast::zlib::deflate_stream::params(z_params & zs,int level,Strategy strategy,error_code & ec)
```

Передаёт управление doParams с аргументами zs, level, strategy, ec. Сам вызов записан как отдельная инструкция.

AST · строки 322–329

```
328 Вызывает doParams(zs, level, strategy, ec)
```

<a id="sym-1624066"></a>

## boost::beast::zlib::deflate_stream::pending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/deflate_stream.hpp, строка 345 · function

```
void boost::beast::zlib::deflate_stream::pending(unsigned * value,int * bits)
```

Передаёт управление doPending с аргументами value, bits. Сам вызов записан как отдельная инструкция.

AST · строки 345–348

```
347 Вызывает doPending(value, bits)
```

<a id="sym-1624067"></a>

## boost::beast::zlib::deflate_stream::prime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/deflate_stream.hpp, строка 365 · function

```
void boost::beast::zlib::deflate_stream::prime(int bits,int value,error_code & ec)
```

Возвращает результат doPrime с аргументами bits, value, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает doPrime(bits, value, ec)
```

<a id="sym-1624068"></a>

## boost::beast::zlib::deflate_upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/deflate_stream.hpp, строка 384 · prototype

```
std::size_t boost::beast::zlib::deflate_upper_bound(std::size_t bytes)
```

[Разбор связанной реализации](symbols-1625.md#sym-1624069)

<a id="sym-1624069"></a>

## boost::beast::zlib::deflate_upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/deflate_stream.hpp, строка 404 · function

```
std::size_t boost::beast::zlib::deflate_upper_bound(std::size_t bytes)
```

AST · строки 404–410

```
406 Возвращает bytes + ((bytes + 7) >> 3) + ((bytes + 63) >> 6) + 5 + 6
```

<a id="sym-1624070"></a>

## boost::beast::zlib::detail::bitstream::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 59 · function

```
unsigned boost::beast::zlib::detail::bitstream::size() const
```

AST · строки 59–62

```
61 Возвращает n_
```

<a id="sym-1624071"></a>

## boost::beast::zlib::detail::bitstream::drop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 66 · function

```
void boost::beast::zlib::detail::bitstream::drop(std::size_t n)
```

AST · строки 66–71

```
68 Вызывает BOOST_ASSERT(n <= n_)
69 Обновляет n_ операцией -= с static_cast<unsigned>(n)
70 Обновляет v_ операцией >>= с n
```

<a id="sym-1624072"></a>

## boost::beast::zlib::detail::bitstream::flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 75 · function

```
void boost::beast::zlib::detail::bitstream::flush()
```

AST · строки 75–79

```
77 Записывает в n_ значение 0
78 Записывает в v_ значение 0
```

<a id="sym-1624073"></a>

## boost::beast::zlib::detail::bitstream::flush_byte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 83 · function

```
void boost::beast::zlib::detail::bitstream::flush_byte()
```

Передаёт управление drop с аргументами n_ % 8. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает drop(n_ % 8)
```

<a id="sym-1624074"></a>

## boost::beast::zlib::detail::bitstream::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 91 · prototype

```
bool boost::beast::zlib::detail::bitstream::fill(std::size_t n,FwdIt & first,FwdIt const & last)
```

[Разбор связанной реализации](symbols-1625.md#sym-1624081)

<a id="sym-1624075"></a>

## boost::beast::zlib::detail::bitstream::fill_8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 96 · prototype

```
void boost::beast::zlib::detail::bitstream::fill_8(FwdIt & it)
```

[Разбор связанной реализации](symbols-1625.md#sym-1624082)

<a id="sym-1624076"></a>

## boost::beast::zlib::detail::bitstream::fill_16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 101 · prototype

```
void boost::beast::zlib::detail::bitstream::fill_16(FwdIt & it)
```

[Разбор связанной реализации](symbols-1625.md#sym-1624083)

<a id="sym-1624077"></a>

## boost::beast::zlib::detail::bitstream::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 106 · prototype

```
void boost::beast::zlib::detail::bitstream::peek(Unsigned & value,std::size_t n)
```

[Разбор связанной реализации](symbols-1625.md#sym-1624084)

<a id="sym-1624078"></a>

## boost::beast::zlib::detail::bitstream::peek_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 110 · function

```
value_type boost::beast::zlib::detail::bitstream::peek_fast() const
```

AST · строки 110–113

```
112 Возвращает v_
```

<a id="sym-1624079"></a>

## boost::beast::zlib::detail::bitstream::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 118 · prototype

```
void boost::beast::zlib::detail::bitstream::read(Unsigned & value,std::size_t n)
```

[Разбор связанной реализации](symbols-1625.md#sym-1624085)

<a id="sym-1624080"></a>

## boost::beast::zlib::detail::bitstream::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 123 · prototype

```
void boost::beast::zlib::detail::bitstream::rewind(BidirIt & it)
```

[Разбор связанной реализации](symbols-1625.md#sym-1624086)

<a id="sym-1624081"></a>

## boost::beast::zlib::detail::bitstream::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 129 · function

```
bool boost::beast::zlib::detail::bitstream::fill(std::size_t n,FwdIt & first,FwdIt const & last)
```

AST · строки 129–139

```
131 Цикл с условием — while(n_ < n)
133   Если (first == last)
134     Возвращает false
135   Обновляет v_ операцией += с static_cast<value_type>(*first++) << n_
136   Обновляет n_ операцией += с 8
138 Возвращает true
```

<a id="sym-1624082"></a>

## boost::beast::zlib::detail::bitstream::fill_8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 144 · function

```
void boost::beast::zlib::detail::bitstream::fill_8(FwdIt & it)
```

AST · строки 144–148

```
146 Обновляет v_ операцией += с static_cast<value_type>(*it++) << n_
147 Обновляет n_ операцией += с 8
```

<a id="sym-1624083"></a>

## boost::beast::zlib::detail::bitstream::fill_16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 153 · function

```
void boost::beast::zlib::detail::bitstream::fill_16(FwdIt & it)
```

AST · строки 153–159

```
155 Обновляет v_ операцией += с static_cast<value_type>(*it++) << n_
156 Обновляет n_ операцией += с 8
157 Обновляет v_ операцией += с static_cast<value_type>(*it++) << n_
158 Обновляет n_ операцией += с 8
```

<a id="sym-1624084"></a>

## boost::beast::zlib::detail::bitstream::peek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 164 · function

```
void boost::beast::zlib::detail::bitstream::peek(Unsigned & value,std::size_t n)
```

AST · строки 164–170

```
166 Вызывает BOOST_ASSERT(n <= sizeof(value)*8)
167 Вызывает BOOST_ASSERT(n <= n_)
168 Записывает в value значение static_cast<Unsigned>( v_ & ((1ULL << n) - 1))
```

<a id="sym-1624085"></a>

## boost::beast::zlib::detail::bitstream::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 175 · function

```
void boost::beast::zlib::detail::bitstream::read(Unsigned & value,std::size_t n)
```

AST · строки 175–183

```
177 Вызывает BOOST_ASSERT(n < sizeof(v_)*8)
178 Вызывает BOOST_ASSERT(n <= n_)
179 Записывает в value значение static_cast<Unsigned>( v_ & ((1ULL << n) - 1))
181 Обновляет v_ операцией >>= с n
182 Обновляет n_ операцией -= с static_cast<unsigned>(n)
```

<a id="sym-1624086"></a>

## boost::beast::zlib::detail::bitstream::rewind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/bitstream.hpp, строка 188 · function

```
void boost::beast::zlib::detail::bitstream::rewind(BidirIt & it)
```

AST · строки 188–194

```
190 Объявляет — auto len = n_ >> 3;
191 Записывает в it значение std::prev(it, len)
192 Обновляет n_ операцией &= с 7
193 Обновляет v_ операцией &= с (1U << n_) - 1
```

<a id="sym-1624087"></a>

## boost::beast::zlib::detail::deflate_stream::ct_data::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 146 · function

```
bool boost::beast::zlib::detail::deflate_stream::ct_data::operator ==(ct_data const & rhs) const
```

AST · строки 146–149

```
148 Возвращает fc == rhs.fc && dl == rhs.dl
```

<a id="sym-1624088"></a>

## boost::beast::zlib::detail::deflate_stream::deflate_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 422 · function

```
boost::beast::zlib::detail::deflate_stream::deflate_stream()
```

AST · строки 422–425

```
423 Инициализирует — : lut_(get_lut())
424 Пустое тело функции.
```

<a id="sym-1624089"></a>

## boost::beast::zlib::detail::deflate_stream::max_dist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 431 · function

```
std::size_t boost::beast::zlib::detail::deflate_stream::max_dist() const
```

AST · строки 431–434

```
433 Возвращает w_size_ - kMinLookahead
```

<a id="sym-1624090"></a>

## boost::beast::zlib::detail::deflate_stream::put_byte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 437 · function

```
void boost::beast::zlib::detail::deflate_stream::put_byte(std::uint8_t c)
```

AST · строки 437–440

```
439 Записывает в pending_buf_[pending_++] значение c
```

<a id="sym-1624091"></a>

## boost::beast::zlib::detail::deflate_stream::put_short

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 443 · function

```
void boost::beast::zlib::detail::deflate_stream::put_short(std::uint16_t w)
```

AST · строки 443–447

```
445 Вызывает put_byte(w & 0xff)
446 Вызывает put_byte(w >> 8)
```

<a id="sym-1624092"></a>

## boost::beast::zlib::detail::deflate_stream::send_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 453 · function

```
void boost::beast::zlib::detail::deflate_stream::send_bits(int value,int length)
```

AST · строки 453–467

```
455 Если (bi_valid_ > (int)Buf_size - length)
457   Обновляет bi_buf_ операцией |= с (std::uint16_t)value << bi_valid_
458   Вызывает put_short(bi_buf_)
459   Записывает в bi_buf_ значение (std::uint16_t)value >> (Buf_size - bi_valid_)
460   Обновляет bi_valid_ операцией += с length - Buf_size
462 Иначе
464   Обновляет bi_buf_ операцией |= с (std::uint16_t)(value) << bi_valid_
465   Обновляет bi_valid_ операцией += с length
```

<a id="sym-1624093"></a>

## boost::beast::zlib::detail::deflate_stream::send_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 471 · function

```
void boost::beast::zlib::detail::deflate_stream::send_code(int value,ct_data const * tree)
```

Передаёт управление send_bits с аргументами tree[value].fc, tree[value].dl. Сам вызов записан как отдельная инструкция.

AST · строки 471–474

```
473 Вызывает send_bits(tree[value].fc, tree[value].dl)
```

<a id="sym-1624094"></a>

## boost::beast::zlib::detail::deflate_stream::d_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 481 · function

```
std::uint8_t boost::beast::zlib::detail::deflate_stream::d_code(unsigned dist)
```

AST · строки 481–486

```
483 Если (dist < 256)
484   Возвращает lut_.dist_code[dist]
485 Возвращает lut_.dist_code[256+(dist>>7)]
```

<a id="sym-1624095"></a>

## boost::beast::zlib::detail::deflate_stream::update_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 495 · function

```
void boost::beast::zlib::detail::deflate_stream::update_hash(uInt & h,std::uint8_t c)
```

AST · строки 495–498

```
497 Записывает в h значение ((h << hash_shift_) ^ c) & hash_mask_
```

<a id="sym-1624096"></a>

## boost::beast::zlib::detail::deflate_stream::clear_hash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 504 · function

```
void boost::beast::zlib::detail::deflate_stream::clear_hash()
```

AST · строки 504–509

```
506 Записывает в head_[hash_size_-1] значение 0
507 Вызывает std::memset((Byte *)head_, 0, (unsigned)(hash_size_-1)*sizeof(*head_))
```

<a id="sym-1624097"></a>

## boost::beast::zlib::detail::deflate_stream::smaller

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 516 · function

```
bool boost::beast::zlib::detail::deflate_stream::smaller(ct_data const * tree,int n,int m)
```

AST · строки 516–521

```
518 Возвращает tree[n].fc < tree[m].fc || (tree[n].fc == tree[m].fc && depth_[n] <= depth_[m])
```

<a id="sym-1624098"></a>

## boost::beast::zlib::detail::deflate_stream::insert_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 534 · function

```
void boost::beast::zlib::detail::deflate_stream::insert_string(IPos & hash_head)
```

AST · строки 534–539

```
536 Вызывает update_hash(ins_h_, window_[strstart_ + (minMatch-1)])
537 Записывает в hash_head значение prev_[strstart_ & w_mask_] = head_[ins_h_]
538 Записывает в head_[ins_h_] значение (std::uint16_t)strstart_
```

<a id="sym-1624099"></a>

## boost::beast::zlib::detail::deflate_stream::config::config

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 556 · function

```
boost::beast::zlib::detail::deflate_stream::config::config(std::uint16_t good_length_,std::uint16_t max_lazy_,std::uint16_t nice_length_,std::uint16_t max_chain_,compress_func func_)
```

AST · строки 556–568

```
562 Инициализирует — : good_length(good_length_) , max_lazy(max_lazy_) , nice_length(nice_length_) , max_chain(max_chain_) , func(func_)
567 Пустое тело функции.
```

<a id="sym-1624100"></a>

## boost::beast::zlib::detail::deflate_stream::get_config

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 573 · function

```
config boost::beast::zlib::detail::deflate_stream::get_config(std::size_t level)
```

AST · строки 573–590

```
575 Выбор ветви — switch(level)
578   Ветка 0
578     Возвращает { 0, 0, 0, 0, &self::deflate_stored}
579   Ветка 1
579     Возвращает { 4, 4, 8, 4, &self::deflate_fast}
580   Ветка 2
580     Возвращает { 4, 5, 16, 8, &self::deflate_fast}
581   Ветка 3
581     Возвращает { 4, 6, 32, 32, &self::deflate_fast}
582   Ветка 4
582     Возвращает { 4, 4, 16, 16, &self::deflate_slow}
583   Ветка 5
583     Возвращает { 8, 16, 32, 32, &self::deflate_slow}
584   Ветка 6
584     Возвращает { 8, 16, 128, 128, &self::deflate_slow}
585   Ветка 7
585     Возвращает { 8, 32, 128, 256, &self::deflate_slow}
586   Ветка 8
586     Возвращает { 32, 128, 258, 1024, &self::deflate_slow}
587   Ветка default
588   Ветка 9
588     Возвращает { 32, 258, 258, 4096, &self::deflate_slow}
```

<a id="sym-1624101"></a>

## boost::beast::zlib::detail::deflate_stream::maybe_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 593 · function

```
void boost::beast::zlib::detail::deflate_stream::maybe_init()
```

AST · строки 593–597

```
595 Если (! inited_)
596   Вызывает init()
```

<a id="sym-1624102"></a>

## boost::beast::zlib::detail::deflate_stream::bi_reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 602 · prototype

```
Unsigned boost::beast::zlib::detail::deflate_stream::bi_reverse(Unsigned code,unsigned len)
```

[Разбор связанной реализации](symbols-1625.md#sym-1624153)

<a id="sym-1624103"></a>

## boost::beast::zlib::detail::deflate_stream::gen_codes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 607 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::gen_codes(ct_data * tree,int max_code,std::uint16_t * bl_count)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 972](symbols-1625.md#sym-1624173)

<a id="sym-1624104"></a>

## boost::beast::zlib::detail::deflate_stream::get_lut

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 612 · prototype

```
BOOST_BEAST_DECL lut_type const & boost::beast::zlib::detail::deflate_stream::get_lut()
```

Реализация для этой записи пока не установлена.

<a id="sym-1624105"></a>

## boost::beast::zlib::detail::deflate_stream::doReset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 614 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::doReset(int level,int windowBits,int memLevel,Strategy strategy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624106"></a>

## boost::beast::zlib::detail::deflate_stream::doReset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 615 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::doReset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1624107"></a>

## boost::beast::zlib::detail::deflate_stream::doClear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 616 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::doClear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1624108"></a>

## boost::beast::zlib::detail::deflate_stream::doUpperBound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 617 · prototype

```
BOOST_BEAST_DECL std::size_t boost::beast::zlib::detail::deflate_stream::doUpperBound(std::size_t sourceLen) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1624109"></a>

## boost::beast::zlib::detail::deflate_stream::doTune

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 618 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::doTune(int good_length,int max_lazy,int nice_length,int max_chain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624110"></a>

## boost::beast::zlib::detail::deflate_stream::doParams

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 619 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::doParams(z_params & zs,int level,Strategy strategy,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624111"></a>

## boost::beast::zlib::detail::deflate_stream::doWrite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 620 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::doWrite(z_params & zs,boost::optional<Flush> flush,error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 338](symbols-1625.md#sym-1624162)

<a id="sym-1624112"></a>

## boost::beast::zlib::detail::deflate_stream::doDictionary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 621 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::doDictionary(Byte const * dict,uInt dictLength,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624113"></a>

## boost::beast::zlib::detail::deflate_stream::doPrime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 622 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::doPrime(int bits,int value,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624114"></a>

## boost::beast::zlib::detail::deflate_stream::doPending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 623 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::doPending(unsigned * value,int * bits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624115"></a>

## boost::beast::zlib::detail::deflate_stream::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 625 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::init()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 596](symbols-1625.md#sym-1624101)

<a id="sym-1624116"></a>

## boost::beast::zlib::detail::deflate_stream::lm_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 626 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::lm_init()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 688](symbols-1625.md#sym-1624167)

<a id="sym-1624117"></a>

## boost::beast::zlib::detail::deflate_stream::init_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 627 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::init_block()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1359](symbols-1625.md#sym-1624183) · [строка 1514](symbols-1625.md#sym-1624189)

<a id="sym-1624118"></a>

## boost::beast::zlib::detail::deflate_stream::pqdownheap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 628 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::pqdownheap(ct_data const * tree,int k)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 782](symbols-1625.md#sym-1624171) · [строка 938](symbols-1625.md#sym-1624173)

<a id="sym-1624119"></a>

## boost::beast::zlib::detail::deflate_stream::pqremove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 629 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::pqremove(ct_data const * tree,int & top)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 946](symbols-1625.md#sym-1624173)

<a id="sym-1624120"></a>

## boost::beast::zlib::detail::deflate_stream::gen_bitlen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 630 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::gen_bitlen(tree_desc * desc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 969](symbols-1625.md#sym-1624173)

<a id="sym-1624121"></a>

## boost::beast::zlib::detail::deflate_stream::build_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 631 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::build_tree(tree_desc * desc)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1138](symbols-1625.md#sym-1624176) · [строка 1445](symbols-1625.md#sym-1624189)

<a id="sym-1624122"></a>

## boost::beast::zlib::detail::deflate_stream::scan_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 632 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::scan_tree(ct_data * tree,int max_code)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1134](symbols-1625.md#sym-1624176)

<a id="sym-1624123"></a>

## boost::beast::zlib::detail::deflate_stream::send_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 633 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::send_tree(ct_data * tree,int max_code)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1178](symbols-1625.md#sym-1624177)

<a id="sym-1624124"></a>

## boost::beast::zlib::detail::deflate_stream::build_bl_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 634 · prototype

```
BOOST_BEAST_DECL int boost::beast::zlib::detail::deflate_stream::build_bl_tree()
```

Реализация для этой записи пока не установлена.

<a id="sym-1624125"></a>

## boost::beast::zlib::detail::deflate_stream::send_all_trees

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 635 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::send_all_trees(int lcodes,int dcodes,int blcodes)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1506](symbols-1625.md#sym-1624189)

<a id="sym-1624126"></a>

## boost::beast::zlib::detail::deflate_stream::compress_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 636 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::compress_block(ct_data const * ltree,ct_data const * dtree)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1501](symbols-1625.md#sym-1624189)

<a id="sym-1624127"></a>

## boost::beast::zlib::detail::deflate_stream::detect_data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 637 · prototype

```
BOOST_BEAST_DECL int boost::beast::zlib::detail::deflate_stream::detect_data_type()
```

Реализация для этой записи пока не установлена.

<a id="sym-1624128"></a>

## boost::beast::zlib::detail::deflate_stream::bi_windup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 638 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::bi_windup()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1326](symbols-1625.md#sym-1624182) · [строка 1517](symbols-1625.md#sym-1624189)

<a id="sym-1624129"></a>

## boost::beast::zlib::detail::deflate_stream::bi_flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 639 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::bi_flush()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1371](symbols-1625.md#sym-1624184) · [строка 1380](symbols-1625.md#sym-1624185)

<a id="sym-1624130"></a>

## boost::beast::zlib::detail::deflate_stream::copy_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 640 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::copy_block(char * buf,unsigned len,int header)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1393](symbols-1625.md#sym-1624186)

<a id="sym-1624131"></a>

## boost::beast::zlib::detail::deflate_stream::tr_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 642 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::tr_init()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 687](symbols-1625.md#sym-1624167)

<a id="sym-1624132"></a>

## boost::beast::zlib::detail::deflate_stream::tr_align

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 643 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::tr_align()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 465](symbols-1625.md#sym-1624163)

<a id="sym-1624133"></a>

## boost::beast::zlib::detail::deflate_stream::tr_flush_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 644 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::tr_flush_bits()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 575](symbols-1625.md#sym-1624165) · [строка 1680](symbols-1625.md#sym-1624191)

<a id="sym-1624134"></a>

## boost::beast::zlib::detail::deflate_stream::tr_stored_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 645 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::tr_stored_block(char * bu,std::uint32_t stored_len,int last)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 470](symbols-1625.md#sym-1624163) · [строка 1488](symbols-1625.md#sym-1624189)

<a id="sym-1624135"></a>

## boost::beast::zlib::detail::deflate_stream::tr_tally_dist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 646 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::tr_tally_dist(std::uint16_t dist,std::uint8_t len,bool & flush)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1977](symbols-1625.md#sym-1624196) · [строка 2111](symbols-1625.md#sym-1624197) · [строка 2235](symbols-1625.md#sym-1624198)

<a id="sym-1624136"></a>

## boost::beast::zlib::detail::deflate_stream::tr_tally_lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 647 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::tr_tally_lit(std::uint8_t c,bool & flush)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2013](symbols-1625.md#sym-1624196) · [строка 2145](symbols-1625.md#sym-1624197) · [строка 2244](symbols-1625.md#sym-1624198) · [строка 2299](symbols-1625.md#sym-1624199)

<a id="sym-1624137"></a>

## boost::beast::zlib::detail::deflate_stream::tr_flush_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 649 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::tr_flush_block(z_params & zs,char * buf,std::uint32_t stored_len,int last)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1703](symbols-1625.md#sym-1624192)

<a id="sym-1624138"></a>

## boost::beast::zlib::detail::deflate_stream::fill_window

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 650 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::fill_window(z_params & zs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 531](symbols-1625.md#sym-1624164) · [строка 1879](symbols-1625.md#sym-1624195) · [строка 1949](symbols-1625.md#sym-1624196) · [строка 2063](symbols-1625.md#sym-1624197)

<a id="sym-1624139"></a>

## boost::beast::zlib::detail::deflate_stream::flush_pending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 651 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::flush_pending(z_params & zs)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 388](symbols-1625.md#sym-1624163) · [строка 1710](symbols-1625.md#sym-1624192)

<a id="sym-1624140"></a>

## boost::beast::zlib::detail::deflate_stream::flush_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 652 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::deflate_stream::flush_block(z_params & zs,bool last)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1896](symbols-1625.md#sym-1624195) · [строка 2019](symbols-1625.md#sym-1624196) · [строка 2133](symbols-1625.md#sym-1624197) · [строка 2250](symbols-1625.md#sym-1624198)

<a id="sym-1624141"></a>

## boost::beast::zlib::detail::deflate_stream::read_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 653 · prototype

```
BOOST_BEAST_DECL int boost::beast::zlib::detail::deflate_stream::read_buf(z_params & zs,Byte * buf,unsigned size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624142"></a>

## boost::beast::zlib::detail::deflate_stream::longest_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 654 · prototype

```
BOOST_BEAST_DECL uInt boost::beast::zlib::detail::deflate_stream::longest_match(IPos cur_match)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624143"></a>

## boost::beast::zlib::detail::deflate_stream::f_stored

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 656 · prototype

```
BOOST_BEAST_DECL block_state boost::beast::zlib::detail::deflate_stream::f_stored(z_params & zs,Flush flush)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 665](symbols-1625.md#sym-1624148)

<a id="sym-1624144"></a>

## boost::beast::zlib::detail::deflate_stream::f_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 657 · prototype

```
BOOST_BEAST_DECL block_state boost::beast::zlib::detail::deflate_stream::f_fast(z_params & zs,Flush flush)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 671](symbols-1625.md#sym-1624149)

<a id="sym-1624145"></a>

## boost::beast::zlib::detail::deflate_stream::f_slow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 658 · prototype

```
BOOST_BEAST_DECL block_state boost::beast::zlib::detail::deflate_stream::f_slow(z_params & zs,Flush flush)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 677](symbols-1625.md#sym-1624150)

<a id="sym-1624146"></a>

## boost::beast::zlib::detail::deflate_stream::f_rle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 659 · prototype

```
BOOST_BEAST_DECL block_state boost::beast::zlib::detail::deflate_stream::f_rle(z_params & zs,Flush flush)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 683](symbols-1625.md#sym-1624151)

<a id="sym-1624147"></a>

## boost::beast::zlib::detail::deflate_stream::f_huff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 660 · prototype

```
BOOST_BEAST_DECL block_state boost::beast::zlib::detail::deflate_stream::f_huff(z_params & zs,Flush flush)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 689](symbols-1625.md#sym-1624152)

<a id="sym-1624148"></a>

## boost::beast::zlib::detail::deflate_stream::deflate_stored

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 663 · function

```
block_state boost::beast::zlib::detail::deflate_stream::deflate_stored(z_params & zs,Flush flush)
```

Возвращает результат f_stored с аргументами zs, flush. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 663–666

```
665 Возвращает f_stored(zs, flush)
```

<a id="sym-1624149"></a>

## boost::beast::zlib::detail::deflate_stream::deflate_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 669 · function

```
block_state boost::beast::zlib::detail::deflate_stream::deflate_fast(z_params & zs,Flush flush)
```

Возвращает результат f_fast с аргументами zs, flush. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–672

```
671 Возвращает f_fast(zs, flush)
```

<a id="sym-1624150"></a>

## boost::beast::zlib::detail::deflate_stream::deflate_slow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 675 · function

```
block_state boost::beast::zlib::detail::deflate_stream::deflate_slow(z_params & zs,Flush flush)
```

Возвращает результат f_slow с аргументами zs, flush. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 675–678

```
677 Возвращает f_slow(zs, flush)
```

<a id="sym-1624151"></a>

## boost::beast::zlib::detail::deflate_stream::deflate_rle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 681 · function

```
block_state boost::beast::zlib::detail::deflate_stream::deflate_rle(z_params & zs,Flush flush)
```

Возвращает результат f_rle с аргументами zs, flush. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 681–684

```
683 Возвращает f_rle(zs, flush)
```

<a id="sym-1624152"></a>

## boost::beast::zlib::detail::deflate_stream::deflate_huff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 687 · function

```
block_state boost::beast::zlib::detail::deflate_stream::deflate_huff(z_params & zs,Flush flush)
```

Возвращает результат f_huff с аргументами zs, flush. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–690

```
689 Возвращает f_huff(zs, flush)
```

<a id="sym-1624153"></a>

## boost::beast::zlib::detail::deflate_stream::bi_reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.hpp, строка 699 · function

```
Unsigned boost::beast::zlib::detail::deflate_stream::bi_reverse(Unsigned code,unsigned len)
```

AST · строки 699–712

```
701 Вызывает BOOST_STATIC_ASSERT(std::is_unsigned<Unsigned>::value)
702 Вызывает BOOST_ASSERT(len <= 8 * sizeof(unsigned))
703 Объявляет — Unsigned res = 0;
704 Тело цикла — do
706   Обновляет res операцией |= с code & 1
707   Обновляет code операцией >>= с 1
708   Обновляет res операцией <<= с 1
704 Условие продолжения — (--len > 0)
711 Возвращает res >> 1
```

<a id="sym-1624154"></a>

## boost::beast::zlib::detail::deflate_stream::gen_codes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 117 · function

```
void boost::beast::zlib::detail::deflate_stream::gen_codes(ct_data * tree,int max_code,std::uint16_t * bl_count)
```

AST · строки 117–141

```
119 Объявляет — std::uint16_t next_code[maxBits+1];
120 Объявляет — std::uint16_t code = 0;
121 Объявляет — int bits;
122 Объявляет — int n;
126 Цикл — for(bits = 1; bits <= maxBits; bits++)
128   Записывает в code значение (code + bl_count[bits-1]) << 1
129   Записывает в next_code[bits] значение code
133 Вызывает BOOST_ASSERT(code + bl_count[maxBits]-1 == (1<<maxBits)-1)
134 Цикл — for(n = 0; n <= max_code; n++)
136   Объявляет — int len = tree[n].dl;
137   Если (len == 0)
138     Переходит к следующей итерации — continue;
139   Записывает в tree[n].fc значение bi_reverse(next_code[len]++, len)
```

<a id="sym-1624155"></a>

## boost::beast::zlib::detail::deflate_stream::get_lut

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 144 · function

```
lut_type const & boost::beast::zlib::detail::deflate_stream::get_lut()
```

AST · строки 144–225

```
147 Операция — struct init { lut_type tables; init() { // number of codes at each bit length for an optimal tree //std::uint16_t bl_count[maxBits+1]; // Initialize the mapping length (0..255) -> length code (0..28) std::uint8_t length = 0; for(std::uint8_t code = 0; code < lengthCodes-1; ++code) { tables.base_length[code] = length; auto const run = 1U << tables.extra_lbits[code]; for(unsigned n = 0; n < run; ++n) tables.length_code[length++] = code; } BOOST_ASSERT(length == 0); // Note that the length 255 (match length 258) can be represented // in two different ways: code 284 + 5 bits or code 285, so we // overwrite length_code[255] to use the best encoding: tables.length_code[255] = lengthCodes-1; // Initialize the mapping dist (0..32K) -> dist code (0..29) { std::uint8_t code; std::uint16_t dist = 0; for(code = 0; code < 16; code++) { tables.base_dist[code] = dist; auto const run = 1U << tables.extra_dbits[code]; for(unsigned n = 0; n < run; ++n) tables.dist_code[dist++] = code; } BOOST_ASSERT(dist == 256); // from now on, all distances are divided by 128 dist >>= 7; for(; code < dCodes; ++code) { tables.base_dist[code] = dist << 7; auto const run = 1U << (tables.extra_dbits[code]-7); for(std::size_t n = 0; n < run; ++n) tables.dist_code[256 + dist++] = code; } BOOST_ASSERT(dist == 256); } // Construct the codes of the static literal tree std::uint16_t bl_count[maxBits+1]; std::memset(bl_count, 0, sizeof(bl_count)); unsigned n = 0; while (n <= 143) tables.ltree[n++].dl = 8; bl_count[8] += 144; while (n <= 255) tables.ltree[n++].dl = 9; bl_count[9] += 112; while (n <= 279) tables.ltree[n++].dl = 7; bl_count[7] += 24; while (n <= 287) tables.ltree[n++].dl = 8; bl_count[8] += 8; // Codes 286 and 287 do not exist, but we must include them in the tree // construction to get a canonical Huffman tree (longest code all ones) gen_codes(tables.ltree, lCodes+1, bl_count); for(n = 0; n < dCodes; ++n) { tables.dtree[n].dl = 5; tables.dtree[n].fc = static_cast<std::uint16_t>(bi_reverse(n, 5)); } } }
223 Объявляет — static init const data;
224 Возвращает data.tables
```

<a id="sym-1624156"></a>

## boost::beast::zlib::detail::deflate_stream::get_lut::init::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 151 · function

```
boost::beast::zlib::detail::deflate_stream::get_lut::init::init()
```

AST · строки 151–221

```
157 Объявляет — std::uint8_t length = 0;
158 Цикл — for(std::uint8_t code = 0; code < lengthCodes-1; ++code)
160   Записывает в tables.base_length[code] значение length
161   Объявляет — auto const run = 1U << tables.extra_lbits[code];
162   Цикл — for(unsigned n = 0; n < run; ++n)
163     Записывает в tables.length_code[length++] значение code
165 Вызывает BOOST_ASSERT(length == 0)
169 Записывает в tables.length_code[255] значение lengthCodes-1
173 Объявляет — std::uint8_t code;
174 Объявляет — std::uint16_t dist = 0;
175 Цикл — for(code = 0; code < 16; code++)
177   Записывает в tables.base_dist[code] значение dist
178   Объявляет — auto const run = 1U << tables.extra_dbits[code];
179   Цикл — for(unsigned n = 0; n < run; ++n)
180     Записывает в tables.dist_code[dist++] значение code
182 Вызывает BOOST_ASSERT(dist == 256)
184 Обновляет dist операцией >>= с 7
185 Цикл — for(; code < dCodes; ++code)
187   Записывает в tables.base_dist[code] значение dist << 7
188   Объявляет — auto const run = 1U << (tables.extra_dbits[code]-7);
189   Цикл — for(std::size_t n = 0; n < run; ++n)
190     Записывает в tables.dist_code[256 + dist++] значение code
192 Вызывает BOOST_ASSERT(dist == 256)
196 Объявляет — std::uint16_t bl_count[maxBits+1];
197 Вызывает std::memset(bl_count, 0, sizeof(bl_count))
198 Объявляет — unsigned n = 0;
199 Цикл с условием — while (n <= 143)
200   Записывает в tables.ltree[n++].dl значение 8
201 Обновляет bl_count[8] операцией += с 144
202 Цикл с условием — while (n <= 255)
203   Записывает в tables.ltree[n++].dl значение 9
204 Обновляет bl_count[9] операцией += с 112
205 Цикл с условием — while (n <= 279)
206   Записывает в tables.ltree[n++].dl значение 7
207 Обновляет bl_count[7] операцией += с 24
208 Цикл с условием — while (n <= 287)
209   Записывает в tables.ltree[n++].dl значение 8
210 Обновляет bl_count[8] операцией += с 8
213 Вызывает gen_codes(tables.ltree, lCodes+1, bl_count)
215 Цикл — for(n = 0; n < dCodes; ++n)
217   Записывает в tables.dtree[n].dl значение 5
218   Записывает в tables.dtree[n].fc значение static_cast<std::uint16_t>(bi_reverse(n, 5))
```

<a id="sym-1624157"></a>

## boost::beast::zlib::detail::deflate_stream::doReset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 229 · function

```
void boost::beast::zlib::detail::deflate_stream::doReset(int level,int windowBits,int memLevel,Strategy strategy)
```

AST · строки 229–265

```
235 Если (level == default_size)
236   Записывает в level значение 6
240 Если (windowBits == 8)
241   Записывает в windowBits значение 9
243 Если (level < 0 || level > 9)
244   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument{ "invalid level"})
247 Если (windowBits < 8 || windowBits > 15)
248   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument{ "invalid windowBits"})
251 Если (memLevel < 1 || memLevel > max_mem_level)
252   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument{ "invalid memLevel"})
255 Записывает в w_bits_ значение windowBits
257 Записывает в hash_bits_ значение memLevel + 7
260 Записывает в lit_bufsize_ значение 1 << (memLevel + 6)
262 Записывает в level_ значение level
263 Записывает в strategy_ значение strategy
264 Записывает в inited_ значение false
```

<a id="sym-1624158"></a>

## boost::beast::zlib::detail::deflate_stream::doReset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 269 · function

```
void boost::beast::zlib::detail::deflate_stream::doReset()
```

Выполняет присваивание inited_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 269–272

```
271 Записывает в inited_ значение false
```

<a id="sym-1624159"></a>

## boost::beast::zlib::detail::deflate_stream::doClear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 276 · function

```
void boost::beast::zlib::detail::deflate_stream::doClear()
```

AST · строки 276–280

```
278 Записывает в inited_ значение false
279 Вызывает buf_.reset()
```

<a id="sym-1624160"></a>

## boost::beast::zlib::detail::deflate_stream::doUpperBound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 284 · function

```
std::size_t boost::beast::zlib::detail::deflate_stream::doUpperBound(std::size_t sourceLen) const
```

AST · строки 284–303

```
286 Объявляет — std::size_t complen;
287 Объявляет — std::size_t wraplen;
290 Записывает в complen значение sourceLen + ((sourceLen + 7) >> 3) + ((sourceLen + 63) >> 6) + 5
294 Записывает в wraplen значение 0
297 Если (w_bits_ != 15 || hash_bits_ != 8 + 7)
298   Возвращает complen + wraplen
301 Возвращает sourceLen + (sourceLen >> 12) + (sourceLen >> 14) + (sourceLen >> 25) + 13 - 6 + wraplen
```

<a id="sym-1624161"></a>

## boost::beast::zlib::detail::deflate_stream::doTune

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 307 · function

```
void boost::beast::zlib::detail::deflate_stream::doTune(int good_length,int max_lazy,int nice_length,int max_chain)
```

AST · строки 307–317

```
313 Записывает в good_match_ значение good_length
314 Записывает в nice_match_ значение nice_length
315 Записывает в max_lazy_match_ значение max_lazy
316 Записывает в max_chain_length_ значение max_chain
```

<a id="sym-1624162"></a>

## boost::beast::zlib::detail::deflate_stream::doParams

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 321 · function

```
void boost::beast::zlib::detail::deflate_stream::doParams(z_params & zs,int level,Strategy strategy,error_code & ec)
```

AST · строки 321–351

```
323 Объявляет — compress_func func;
325 Если (level == default_size)
326   Записывает в level значение 6
327 Если (level < 0 || level > 9)
329   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::stream_error)
330   Завершает вызов без значения
332 Записывает в func значение get_config(level_).func
334 Если ((strategy != strategy_ || func != get_config(level).func) && zs.total_in != 0)
338   Вызывает doWrite(zs, Flush::block, ec)
339   Если (ec == error::need_buffers && pending_ == 0)
340     Записывает в ec значение {}
342 Если (level_ != level)
344   Записывает в level_ значение level
345   Записывает в max_lazy_match_ значение get_config(level).max_lazy
346   Записывает в good_match_ значение get_config(level).good_length
347   Записывает в nice_match_ значение get_config(level).nice_length
348   Записывает в max_chain_length_ значение get_config(level).max_chain
350 Записывает в strategy_ значение strategy
```

<a id="sym-1624163"></a>

## boost::beast::zlib::detail::deflate_stream::doWrite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 359 · function

```
void boost::beast::zlib::detail::deflate_stream::doWrite(z_params & zs,boost::optional<Flush> flush,error_code & ec)
```

AST с фрагментами · строки 359–499

```
361 Вызывает maybe_init()
363 Если (zs.next_in == nullptr && zs.avail_in != 0)
364   Вызывает BOOST_THROW_EXCEPTION(std::invalid_argument{"invalid input"})
366 Если (zs.next_out == nullptr || (status_ == finish_state && flush != Flush::finish))
369   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::stream_error)
370   Завершает вызов без значения
372 Если (zs.avail_out == 0)
374   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_buffers)
375   Завершает вызов без значения
379 Объявляет — auto old_flush = boost::make_optional<Flush>( last_flush_.is_initialized(), last_flush_ ? *last_flush_ : Flush::none);
383 Записывает в last_flush_ значение flush
386 Если (pending_ != 0)
388   Вызывает flush_pending(zs)
389   Если (zs.avail_out == 0)
397     Записывает в last_flush_ значение boost::none
398     Завершает вызов без значения
401 Иначе
401   Если (zs.avail_in == 0 && ( old_flush && flush <= *old_flush // Caution: depends on enum order ) && flush != Flush::finish)
409     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_buffers)
410     Завершает вызов без значения
414 Если (status_ == finish_state && zs.avail_in != 0)
416   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_buffers)
417   Завершает вызов без значения
422 Если (zs.avail_in != 0 || lookahead_ != 0 || (flush != Flush::none && status_ != finish_state))
425   Объявляет — block_state bstate;
427   Выбор ветви — switch(strategy_)
429     Ветка Strategy::huffman
430       Записывает в bstate значение deflate_huff(zs, flush.get())
431       Выходит из ближайшего цикла или switch — break;
432     Ветка Strategy::rle
433       Записывает в bstate значение deflate_rle(zs, flush.get())
434       Выходит из ближайшего цикла или switch — break;
435     Ветка default
437       Операция — bstate = (this->*(get_config(level_).func))(zs, flush.get()
438       Выходит из ближайшего цикла или switch — break;
442   Если (bstate == finish_started || bstate == finish_done)
444     Записывает в status_ значение finish_state
446   Если (bstate == need_more || bstate == finish_started)
448     Если (zs.avail_out == 0)
450       Записывает в last_flush_ значение boost::none
452     Завершает вызов без значения
461   Если (bstate == block_done)
463     Если (flush == Flush::partial)
465       Вызывает tr_align()
467     Иначе
467       Если (flush != Flush::block)
470         Вызывает tr_stored_block(nullptr, 0L, 0)
474         Если (flush == Flush::full)
476           Вызывает clear_hash()
477           Если (lookahead_ == 0)
479             Записывает в strstart_ значение 0
480             Записывает в block_start_ значение 0L
481             Записывает в insert_ значение 0
485     Вызывает flush_pending(zs)
486     Если (zs.avail_out == 0)
488       Записывает в last_flush_ значение boost::none
489       Завершает вызов без значения
494 Если (flush == Flush::finish)
496   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::end_of_stream)
497   Завершает вызов без значения
```

<a id="sym-1624164"></a>

## boost::beast::zlib::detail::deflate_stream::doDictionary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 504 · function

```
void boost::beast::zlib::detail::deflate_stream::doDictionary(Byte const * dict,uInt dictLength,error_code & ec)
```

AST · строки 504–554

```
506 Если (lookahead_)
508   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::stream_error)
509   Завершает вызов без значения
512 Вызывает maybe_init()
515 Если (dictLength >= w_size_)
517   Вызывает clear_hash()
518   Записывает в strstart_ значение 0
519   Записывает в block_start_ значение 0L
520   Записывает в insert_ значение 0
521   Обновляет dict операцией += с dictLength - w_size_
522   Записывает в dictLength значение w_size_
526 Объявляет — z_params zs;
527 Записывает в zs.avail_in значение dictLength
528 Записывает в zs.next_in значение (const Byte *)dict
529 Записывает в zs.avail_out значение 0
530 Записывает в zs.next_out значение 0
531 Вызывает fill_window(zs)
532 Цикл с условием — while(lookahead_ >= minMatch)
534   Объявляет — uInt str = strstart_;
535   Объявляет — uInt n = lookahead_ - (minMatch-1);
536   Тело цикла — do
538     Вызывает update_hash(ins_h_, window_[str + minMatch-1])
539     Записывает в prev_[str & w_mask_] значение head_[ins_h_]
540     Записывает в head_[ins_h_] значение (std::uint16_t)str
541     Операция — str++
536   Условие продолжения — (--n)
544   Записывает в strstart_ значение str
545   Записывает в lookahead_ значение minMatch-1
546   Вызывает fill_window(zs)
548 Обновляет strstart_ операцией += с lookahead_
549 Записывает в block_start_ значение (long)strstart_
550 Записывает в insert_ значение lookahead_
551 Записывает в lookahead_ значение 0
552 Записывает в match_length_ значение prev_length_ = minMatch-1
553 Записывает в match_available_ значение 0
```

<a id="sym-1624165"></a>

## boost::beast::zlib::detail::deflate_stream::doPrime

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 558 · function

```
void boost::beast::zlib::detail::deflate_stream::doPrime(int bits,int value,error_code & ec)
```

AST · строки 558–580

```
560 Вызывает maybe_init()
562 Если ((Byte *)(sym_buf_) < pending_out_ + ((Buf_size + 7) >> 3))
564   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_buffers)
565   Завершает вызов без значения
568 Тело цикла — do
570   Объявляет — int put = Buf_size - bi_valid_;
571   Если (put > bits)
572     Записывает в put значение bits
573   Обновляет bi_buf_ операцией |= с (std::uint16_t)((value & ((1 << put) - 1)) << bi_valid_)
574   Обновляет bi_valid_ операцией += с put
575   Вызывает tr_flush_bits()
576   Обновляет value операцией >>= с put
577   Обновляет bits операцией -= с put
568 Условие продолжения — (bits)
```

<a id="sym-1624166"></a>

## boost::beast::zlib::detail::deflate_stream::doPending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 584 · function

```
void boost::beast::zlib::detail::deflate_stream::doPending(unsigned * value,int * bits)
```

AST · строки 584–590

```
586 Если (value != 0)
587   Записывает в *value значение pending_
588 Если (bits != 0)
589   Записывает в *bits значение bi_valid_
```

<a id="sym-1624167"></a>

## boost::beast::zlib::detail::deflate_stream::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 597 · function

```
void boost::beast::zlib::detail::deflate_stream::init()
```

AST · строки 597–691

```
606 Записывает в w_size_ значение 1 << w_bits_
607 Записывает в w_mask_ значение w_size_ - 1
609 Записывает в hash_size_ значение 1 << hash_bits_
610 Записывает в hash_mask_ значение hash_size_ - 1
611 Записывает в hash_shift_ значение ((hash_bits_+minMatch-1)/minMatch)
613 Объявляет — auto const nwindow = w_size_ * 2*sizeof(Byte);
614 Объявляет — auto const nprev = w_size_ * sizeof(std::uint16_t);
615 Объявляет — auto const nhead = hash_size_ * sizeof(std::uint16_t);
616 Объявляет — auto const noverlay = lit_bufsize_ * (sizeof(std::uint16_t)+2);
617 Объявляет — auto const needed = nwindow + nprev + nhead + noverlay;
619 Если (! buf_ || buf_size_ != needed)
621   Записывает в buf_ значение boost::make_unique_noinit< std::uint8_t[]>(needed)
623   Записывает в buf_size_ значение needed
626 Записывает в window_ значение reinterpret_cast<Byte*>(buf_.get())
627 Записывает в prev_ значение reinterpret_cast<std::uint16_t*>(buf_.get() + nwindow)
628 Вызывает std::memset(prev_, 0, nprev)
629 Записывает в head_ значение reinterpret_cast<std::uint16_t*>(buf_.get() + nwindow + nprev)
632 Записывает в high_water_ значение 0
673 Записывает в pending_buf_ значение buf_.get() + nwindow + nprev + nhead
675 Записывает в pending_buf_size_ значение static_cast<std::uint32_t>(lit_bufsize_) * 4
678 Записывает в sym_buf_ значение pending_buf_ + lit_bufsize_
679 Записывает в sym_end_ значение (lit_bufsize_ - 1) * 3
681 Записывает в pending_ значение 0
682 Записывает в pending_out_ значение pending_buf_
684 Записывает в status_ значение busy_state
685 Записывает в last_flush_ значение Flush::none
687 Вызывает tr_init()
688 Вызывает lm_init()
690 Записывает в inited_ значение true
```

<a id="sym-1624168"></a>

## boost::beast::zlib::detail::deflate_stream::lm_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 697 · function

```
void boost::beast::zlib::detail::deflate_stream::lm_init()
```

AST · строки 697–718

```
699 Записывает в window_size_ значение (std::uint32_t)2L*w_size_
701 Вызывает clear_hash()
706 Записывает в max_lazy_match_ значение get_config(level_).max_lazy
707 Записывает в good_match_ значение get_config(level_).good_length
708 Записывает в nice_match_ значение get_config(level_).nice_length
709 Записывает в max_chain_length_ значение get_config(level_).max_chain
711 Записывает в strstart_ значение 0
712 Записывает в block_start_ значение 0L
713 Записывает в lookahead_ значение 0
714 Записывает в insert_ значение 0
715 Записывает в match_length_ значение prev_length_ = minMatch-1
716 Записывает в match_available_ значение 0
717 Записывает в ins_h_ значение 0
```

<a id="sym-1624169"></a>

## boost::beast::zlib::detail::deflate_stream::init_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 724 · function

```
void boost::beast::zlib::detail::deflate_stream::init_block()
```

AST · строки 724–737

```
726 Цикл — for(int n = 0; n < lCodes; n++)
727   Записывает в dyn_ltree_[n].fc значение 0
728 Цикл — for(int n = 0; n < dCodes; n++)
729   Записывает в dyn_dtree_[n].fc значение 0
730 Цикл — for(int n = 0; n < blCodes; n++)
731   Записывает в bl_tree_[n].fc значение 0
732 Записывает в dyn_ltree_[end_block].fc значение 1
733 Записывает в opt_len_ значение 0L
734 Записывает в static_len_ значение 0L
735 Записывает в sym_next_ значение 0
736 Записывает в matches_ значение 0
```

<a id="sym-1624170"></a>

## boost::beast::zlib::detail::deflate_stream::pqdownheap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 746 · function

```
void boost::beast::zlib::detail::deflate_stream::pqdownheap(ct_data const * tree,int k)
```

AST · строки 746–771

```
750 Объявляет — int v = heap_[k];
751 Объявляет — int j = k << 1;
752 Цикл с условием — while(j <= heap_len_)
755   Если (j < heap_len_ && smaller(tree, heap_[j+1], heap_[j]))
757     Операция — j++
759   Если (smaller(tree, v, heap_[j]))
760     Выходит из ближайшего цикла или switch — break;
763   Записывает в heap_[k] значение heap_[j]
764   Записывает в k значение j
768   Обновляет j операцией <<= с 1
770 Записывает в heap_[k] значение v
```

<a id="sym-1624171"></a>

## boost::beast::zlib::detail::deflate_stream::pqremove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 778 · function

```
void boost::beast::zlib::detail::deflate_stream::pqremove(ct_data const * tree,int & top)
```

AST · строки 778–783

```
780 Записывает в top значение heap_[kSmallest]
781 Записывает в heap_[kSmallest] значение heap_[heap_len_--]
782 Вызывает pqdownheap(tree, kSmallest)
```

<a id="sym-1624172"></a>

## boost::beast::zlib::detail::deflate_stream::gen_bitlen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 796 · function

```
void boost::beast::zlib::detail::deflate_stream::gen_bitlen(tree_desc * desc)
```

AST · строки 796–877

```
798 Объявляет — ct_data *tree = desc->dyn_tree;
799 Объявляет — int max_code = desc->max_code;
800 Объявляет — ct_data const* stree = desc->stat_desc->static_tree;
801 Объявляет — std::uint8_t const *extra = desc->stat_desc->extra_bits;
802 Объявляет — int base = desc->stat_desc->extra_base;
803 Объявляет — int max_length = desc->stat_desc->max_length;
804 Объявляет — int h;
805 Объявляет — int n, m;
806 Объявляет — int bits;
807 Объявляет — int xbits;
808 Объявляет — std::uint16_t f;
809 Объявляет — int overflow = 0;
811 Вызывает std::fill(&bl_count_[0], &bl_count_[maxBits+1], std::uint16_t{0})
816 Записывает в tree[heap_[heap_max_]].dl значение 0
818 Цикл — for(h = heap_max_+1; h < heap_size; h++)
819   Записывает в n значение heap_[h]
820   Записывает в bits значение tree[tree[n].dl].dl + 1
821   Если (bits > max_length)
821     Операция — bits = max_length, overflow++
823   Записывает в tree[n].dl значение (std::uint16_t)bits
825   Если (n > max_code)
826     Переходит к следующей итерации — continue;
828   Операция — bl_count_[bits]++
829   Записывает в xbits значение 0
830   Если (n >= base)
831     Записывает в xbits значение extra[n-base]
832   Записывает в f значение tree[n].fc
833   Обновляет opt_len_ операцией += с (std::uint32_t)f * (bits + xbits)
834   Если (stree)
835     Обновляет static_len_ операцией += с (std::uint32_t)f * (stree[n].dl + xbits)
837 Если (overflow == 0)
838   Завершает вызов без значения
841 Тело цикла — do
843   Записывает в bits значение max_length-1
844   Цикл с условием — while(bl_count_[bits] == 0)
845     Операция — bits--
846   Операция — bl_count_[bits]--
847   Обновляет bl_count_[bits+1] операцией += с 2
848   Операция — bl_count_[max_length]--
852   Обновляет overflow операцией -= с 2
841 Условие продолжения — (overflow > 0)
861 Цикл — for(bits = max_length; bits != 0; bits--)
863   Записывает в n значение bl_count_[bits]
864   Цикл с условием — while(n != 0)
866     Записывает в m значение heap_[--h]
867     Если (m > max_code)
868       Переходит к следующей итерации — continue;
869     Если ((unsigned) tree[m].dl != (unsigned) bits)
871       Обновляет opt_len_ операцией += с ((long)bits - (long)tree[m].dl) *(long)tree[m].fc
872       Записывает в tree[m].dl значение (std::uint16_t)bits
874     Операция — n--
```

<a id="sym-1624173"></a>

## boost::beast::zlib::detail::deflate_stream::build_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 888 · function

```
void boost::beast::zlib::detail::deflate_stream::build_tree(tree_desc * desc)
```

AST · строки 888–973

```
890 Объявляет — ct_data *tree = desc->dyn_tree;
891 Объявляет — ct_data const* stree = desc->stat_desc->static_tree;
892 Объявляет — int elems = desc->stat_desc->elems;
893 Объявляет — int n, m;
894 Объявляет — int max_code = -1;
895 Объявляет — int node;
901 Записывает в heap_len_ значение 0
902 Записывает в heap_max_ значение heap_size
904 Цикл — for(n = 0; n < elems; n++)
906   Если (tree[n].fc != 0)
908     Записывает в heap_[++(heap_len_)] значение max_code = n
909     Записывает в depth_[n] значение 0
911   Иначе
913     Записывает в tree[n].dl значение 0
922 Цикл с условием — while(heap_len_ < 2)
924   Записывает в node значение heap_[++(heap_len_)] = (max_code < 2 ? ++max_code : 0)
925   Записывает в tree[node].fc значение 1
926   Записывает в depth_[node] значение 0
927   Операция — opt_len_--
928   Если (stree)
929     Обновляет static_len_ операцией -= с stree[node].dl
932 Записывает в desc->max_code значение max_code
937 Цикл — for(n = heap_len_/2; n >= 1; n--)
938   Вызывает pqdownheap(tree, n)
943 Записывает в node значение elems
944 Тело цикла — do
946   Вызывает pqremove(tree, n)
947   Записывает в m значение heap_[kSmallest]
949   Записывает в heap_[--(heap_max_)] значение n
950   Записывает в heap_[--(heap_max_)] значение m
953   Записывает в tree[node].fc значение tree[n].fc + tree[m].fc
954   Записывает в depth_[node] значение (std::uint8_t)((depth_[n] >= depth_[m] ? depth_[n] : depth_[m]) + 1)
956   Записывает в tree[n].dl значение tree[m].dl = (std::uint16_t)node
958   Записывает в heap_[kSmallest] значение node++
959   Вызывает pqdownheap(tree, kSmallest)
944 Условие продолжения — (heap_len_ >= 2)
964 Записывает в heap_[--(heap_max_)] значение heap_[kSmallest]
969 Вызывает gen_bitlen((tree_desc *)desc)
972 Вызывает gen_codes(tree, max_code, bl_count_)
```

<a id="sym-1624174"></a>

## boost::beast::zlib::detail::deflate_stream::scan_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 980 · function

```
void boost::beast::zlib::detail::deflate_stream::scan_tree(ct_data * tree,int max_code)
```

AST · строки 980–1041

```
984 Объявляет — int n;
985 Объявляет — int prevlen = -1;
986 Объявляет — int curlen;
987 Объявляет — int nextlen = tree[0].dl;
988 Объявляет — std::uint16_t count = 0;
989 Объявляет — int max_count = 7;
990 Объявляет — int min_count = 4;
992 Если (nextlen == 0)
994   Записывает в max_count значение 138
995   Записывает в min_count значение 3
997 Записывает в tree[max_code+1].dl значение (std::uint16_t)0xffff
999 Цикл — for(n = 0; n <= max_code; n++)
1001   Записывает в curlen значение nextlen
1001   Записывает в nextlen значение tree[n+1].dl
1002   Если (++count < max_count && curlen == nextlen)
1004     Переходит к следующей итерации — continue;
1006   Иначе
1006     Если (count < min_count)
1008       Обновляет bl_tree_[curlen].fc операцией += с count
1010     Иначе
1010       Если (curlen != 0)
1012         Если (curlen != prevlen)
1012           Операция — bl_tree_[curlen].fc++
1013         Операция — bl_tree_[rep_3_6].fc++
1015       Иначе
1015         Если (count <= 10)
1017           Операция — bl_tree_[repz_3_10].fc++
1019         Иначе
1021           Операция — bl_tree_[repz_11_138].fc++
1023   Записывает в count значение 0
1024   Записывает в prevlen значение curlen
1025   Если (nextlen == 0)
1027     Записывает в max_count значение 138
1028     Записывает в min_count значение 3
1030   Иначе
1030     Если (curlen == nextlen)
1032       Записывает в max_count значение 6
1033       Записывает в min_count значение 3
1035     Иначе
1037       Записывает в max_count значение 7
1038       Записывает в min_count значение 4
```

<a id="sym-1624175"></a>

## boost::beast::zlib::detail::deflate_stream::send_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1048 · function

```
void boost::beast::zlib::detail::deflate_stream::send_tree(ct_data * tree,int max_code)
```

AST · строки 1048–1122

```
1052 Объявляет — int n;
1053 Объявляет — int prevlen = -1;
1054 Объявляет — int curlen;
1055 Объявляет — int nextlen = tree[0].dl;
1056 Объявляет — int count = 0;
1057 Объявляет — int max_count = 7;
1058 Объявляет — int min_count = 4;
1061 Если (nextlen == 0)
1063   Записывает в max_count значение 138
1064   Записывает в min_count значение 3
1067 Цикл — for(n = 0; n <= max_code; n++)
1069   Записывает в curlen значение nextlen
1070   Записывает в nextlen значение tree[n+1].dl
1071   Если (++count < max_count && curlen == nextlen)
1073     Переходит к следующей итерации — continue;
1075   Иначе
1075     Если (count < min_count)
1077       Тело цикла — do
1079         Вызывает send_code(curlen, bl_tree_)
1077       Условие продолжения — (--count != 0)
1083     Иначе
1083       Если (curlen != 0)
1085         Если (curlen != prevlen)
1087           Вызывает send_code(curlen, bl_tree_)
1088           Операция — count--
1090         Вызывает BOOST_ASSERT(count >= 3 && count <= 6)
1091         Вызывает send_code(rep_3_6, bl_tree_)
1092         Вызывает send_bits(count-3, 2)
1094       Иначе
1094         Если (count <= 10)
1096           Вызывает send_code(repz_3_10, bl_tree_)
1097           Вызывает send_bits(count-3, 3)
1099         Иначе
1101           Вызывает send_code(repz_11_138, bl_tree_)
1102           Вызывает send_bits(count-11, 7)
1104   Записывает в count значение 0
1105   Записывает в prevlen значение curlen
1106   Если (nextlen == 0)
1108     Записывает в max_count значение 138
1109     Записывает в min_count значение 3
1111   Иначе
1111     Если (curlen == nextlen)
1113       Записывает в max_count значение 6
1114       Записывает в min_count значение 3
1116     Иначе
1118       Записывает в max_count значение 7
1119       Записывает в min_count значение 4
```

<a id="sym-1624176"></a>

## boost::beast::zlib::detail::deflate_stream::build_bl_tree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1129 · function

```
int boost::beast::zlib::detail::deflate_stream::build_bl_tree()
```

AST · строки 1129–1155

```
1131 Объявляет — int max_blindex;
1134 Вызывает scan_tree((ct_data *)dyn_ltree_, l_desc_.max_code)
1135 Вызывает scan_tree((ct_data *)dyn_dtree_, d_desc_.max_code)
1138 Вызывает build_tree((tree_desc *)(&(bl_desc_)))
1147 Цикл — for(max_blindex = blCodes-1; max_blindex >= 3; max_blindex--)
1149   Если (bl_tree_[lut_.bl_order[max_blindex]].dl != 0)
1150     Выходит из ближайшего цикла или switch — break;
1153 Обновляет opt_len_ операцией += с 3*(max_blindex+1) + 5+5+4
1154 Возвращает max_blindex
```

<a id="sym-1624177"></a>

## boost::beast::zlib::detail::deflate_stream::send_all_trees

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1164 · function

```
void boost::beast::zlib::detail::deflate_stream::send_all_trees(int lcodes,int dcodes,int blcodes)
```

AST · строки 1164–1180

```
1169 Объявляет — int rank;
1171 Вызывает BOOST_ASSERT(lcodes >= 257 && dcodes >= 1 && blcodes >= 4)
1172 Вызывает BOOST_ASSERT(lcodes <= lCodes && dcodes <= dCodes && blcodes <= blCodes)
1173 Вызывает send_bits(lcodes-257, 5)
1174 Вызывает send_bits(dcodes-1, 5)
1175 Вызывает send_bits(blcodes-4, 4)
1176 Цикл — for(rank = 0; rank < blcodes; rank++)
1177   Вызывает send_bits(bl_tree_[lut_.bl_order[rank]].dl, 3)
1178 Вызывает send_tree((ct_data *)dyn_ltree_, lcodes-1)
1179 Вызывает send_tree((ct_data *)dyn_dtree_, dcodes-1)
```

<a id="sym-1624178"></a>

## boost::beast::zlib::detail::deflate_stream::compress_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1186 · function

```
void boost::beast::zlib::detail::deflate_stream::compress_block(ct_data const * ltree,ct_data const * dtree)
```

AST · строки 1186–1238

```
1190 Объявляет — unsigned dist;
1191 Объявляет — int lc;
1192 Объявляет — unsigned sx = 0;
1193 Объявляет — unsigned code;
1194 Объявляет — int extra;
1196 Если (sym_next_ != 0)
1198   Тело цикла — do
1200     Записывает в dist значение sym_buf_[sx++] & 0xff
1201     Обновляет dist операцией += с (unsigned)(sym_buf_[sx++] & 0xff) << 8
1202     Записывает в lc значение sym_buf_[sx++]
1203     Если (dist == 0)
1205       Вызывает send_code(lc, ltree)
1207     Иначе
1210       Записывает в code значение lut_.length_code[lc]
1211       Вызывает send_code(code+literals+1, ltree)
1212       Записывает в extra значение lut_.extra_lbits[code]
1213       Если (extra != 0)
1215         Обновляет lc операцией -= с lut_.base_length[code]
1216         Вызывает send_bits(lc, extra)
1218       Операция — dist--
1219       Записывает в code значение d_code(dist)
1220       Вызывает BOOST_ASSERT(code < dCodes)
1222       Вызывает send_code(code, dtree)
1223       Записывает в extra значение lut_.extra_dbits[code]
1224       Если (extra != 0)
1226         Обновляет dist операцией -= с lut_.base_dist[code]
1227         Вызывает send_bits(dist, extra)
1232     Вызывает BOOST_ASSERT((uInt)(pending_) < lit_bufsize_ + sx)
1198   Условие продолжения — (sx < sym_next_)
1237 Вызывает send_code(end_block, ltree)
```

<a id="sym-1624179"></a>

## boost::beast::zlib::detail::deflate_stream::detect_data_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1254 · function

```
int boost::beast::zlib::detail::deflate_stream::detect_data_type()
```

AST · строки 1254–1280

```
1260 Объявляет — unsigned long block_mask = 0xf3ffc07fUL;
1261 Объявляет — int n;
1264 Цикл — for(n = 0; n <= 31; n++, block_mask >>= 1)
1265   Если ((block_mask & 1) && (dyn_ltree_[n].fc != 0))
1266     Возвращает binary
1269 Если (dyn_ltree_[9].fc != 0 || dyn_ltree_[10].fc != 0 || dyn_ltree_[13].fc != 0)
1271   Возвращает text
1272 Цикл — for(n = 32; n < literals; n++)
1273   Если (dyn_ltree_[n].fc != 0)
1274     Возвращает text
1279 Возвращает binary
```

<a id="sym-1624180"></a>

## boost::beast::zlib::detail::deflate_stream::bi_windup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1286 · function

```
void boost::beast::zlib::detail::deflate_stream::bi_windup()
```

AST · строки 1286–1294

```
1288 Если (bi_valid_ > 8)
1289   Вызывает put_short(bi_buf_)
1290 Иначе
1290   Если (bi_valid_ > 0)
1291     Вызывает put_byte((Byte)bi_buf_)
1292 Записывает в bi_buf_ значение 0
1293 Записывает в bi_valid_ значение 0
```

<a id="sym-1624181"></a>

## boost::beast::zlib::detail::deflate_stream::bi_flush

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1300 · function

```
void boost::beast::zlib::detail::deflate_stream::bi_flush()
```

AST · строки 1300–1314

```
1302 Если (bi_valid_ == 16)
1304   Вызывает put_short(bi_buf_)
1305   Записывает в bi_buf_ значение 0
1306   Записывает в bi_valid_ значение 0
1308 Иначе
1308   Если (bi_valid_ >= 8)
1310     Вызывает put_byte((Byte)bi_buf_)
1311     Обновляет bi_buf_ операцией >>= с 8
1312     Обновляет bi_valid_ операцией -= с 8
```

<a id="sym-1624182"></a>

## boost::beast::zlib::detail::deflate_stream::copy_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1321 · function

```
void boost::beast::zlib::detail::deflate_stream::copy_block(char * buf,unsigned len,int header)
```

AST · строки 1321–1336

```
1326 Вызывает bi_windup()
1328 Если (header)
1330   Вызывает put_short((std::uint16_t)len)
1331   Вызывает put_short((std::uint16_t)~len)
1333 Если (buf)
1334   Вызывает std::memcpy(&pending_buf_[pending_], buf, len)
1335 Обновляет pending_ операцией += с len
```

<a id="sym-1624183"></a>

## boost::beast::zlib::detail::deflate_stream::tr_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1344 · function

```
void boost::beast::zlib::detail::deflate_stream::tr_init()
```

AST · строки 1344–1360

```
1346 Записывает в l_desc_.dyn_tree значение dyn_ltree_
1347 Записывает в l_desc_.stat_desc значение &lut_.l_desc
1349 Записывает в d_desc_.dyn_tree значение dyn_dtree_
1350 Записывает в d_desc_.stat_desc значение &lut_.d_desc
1352 Записывает в bl_desc_.dyn_tree значение bl_tree_
1353 Записывает в bl_desc_.stat_desc значение &lut_.bl_desc
1355 Записывает в bi_buf_ значение 0
1356 Записывает в bi_valid_ значение 0
1359 Вызывает init_block()
```

<a id="sym-1624184"></a>

## boost::beast::zlib::detail::deflate_stream::tr_align

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1367 · function

```
void boost::beast::zlib::detail::deflate_stream::tr_align()
```

AST · строки 1367–1372

```
1369 Вызывает send_bits(static_trees<<1, 3)
1370 Вызывает send_code(end_block, lut_.ltree)
1371 Вызывает bi_flush()
```

<a id="sym-1624185"></a>

## boost::beast::zlib::detail::deflate_stream::tr_flush_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1378 · function

```
void boost::beast::zlib::detail::deflate_stream::tr_flush_bits()
```

Передаёт управление bi_flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1378–1381

```
1380 Вызывает bi_flush()
```

<a id="sym-1624186"></a>

## boost::beast::zlib::detail::deflate_stream::tr_stored_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1387 · function

```
void boost::beast::zlib::detail::deflate_stream::tr_stored_block(char * buf,std::uint32_t stored_len,int last)
```

AST · строки 1387–1394

```
1392 Вызывает send_bits((stored_block<<1)+last, 3)
1393 Вызывает copy_block(buf, (unsigned)stored_len, 1)
```

<a id="sym-1624187"></a>

## boost::beast::zlib::detail::deflate_stream::tr_tally_dist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1398 · function

```
void boost::beast::zlib::detail::deflate_stream::tr_tally_dist(std::uint16_t dist,std::uint8_t len,bool & flush)
```

AST · строки 1398–1407

```
1400 Записывает в sym_buf_[sym_next_++] значение dist & 0xFF
1401 Записывает в sym_buf_[sym_next_++] значение dist >> 8
1402 Записывает в sym_buf_[sym_next_++] значение len
1403 Операция — dist--
1404 Операция — dyn_ltree_[lut_.length_code[len]+literals+1].fc++
1405 Операция — dyn_dtree_[d_code(dist)].fc++
1406 Записывает в flush значение (sym_next_ == sym_end_)
```

<a id="sym-1624188"></a>

## boost::beast::zlib::detail::deflate_stream::tr_tally_lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1411 · function

```
void boost::beast::zlib::detail::deflate_stream::tr_tally_lit(std::uint8_t c,bool & flush)
```

AST · строки 1411–1418

```
1413 Записывает в sym_buf_[sym_next_++] значение 0
1414 Записывает в sym_buf_[sym_next_++] значение 0
1415 Записывает в sym_buf_[sym_next_++] значение c
1416 Операция — dyn_ltree_[c].fc++
1417 Записывает в flush значение (sym_next_ == sym_end_)
```

<a id="sym-1624189"></a>

## boost::beast::zlib::detail::deflate_stream::tr_flush_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1427 · function

```
void boost::beast::zlib::detail::deflate_stream::tr_flush_block(z_params & zs,char * buf,std::uint32_t stored_len,int last)
```

AST файла с фрагментами · строки 1427–2326

```
1433 Объявляет — std::uint32_t opt_lenb;
1434 Объявляет — std::uint32_t static_lenb;
1435 Объявляет — int max_blindex = 0;
1438 Если (level_ > 0)
1441   Если (zs.data_type == unknown)
1442     Записывает в zs.data_type значение detect_data_type()
1445   Вызывает build_tree((tree_desc *)(&(l_desc_)))
1447   Вызывает build_tree((tree_desc *)(&(d_desc_)))
1455   Записывает в max_blindex значение build_bl_tree()
1458   Записывает в opt_lenb значение (opt_len_+3+7)>>3
1459   Записывает в static_lenb значение (static_len_+3+7)>>3
1461   Если (static_lenb <= opt_lenb)
1462     Записывает в opt_lenb значение static_lenb
1464 Иначе
1470   Ветка препроцессора — #if 0
1471     Вызывает BOOST_ASSERT(buf)
1473   Записывает в opt_lenb значение static_lenb = stored_len + 5
1476 Ветка препроцессора — #ifdef FORCE_STORED
1477   Если (buf != (char*)0)
1478     Операция — #else
1479     Если (stored_len+4 <= opt_lenb && buf != (char*)0)
1481       Операция — #endif
1488       Вызывает tr_stored_block(buf, stored_len, last)
1490       Ветка препроцессора — #ifdef FORCE_STATIC
1492     Иначе
1492       Если (static_lenb >= 0)
1495         Операция — #else
1497       Иначе
1497         Если (strategy_ == Strategy::fixed || static_lenb == opt_lenb)
1499           Операция — #endif
1500           Вызывает send_bits((static_trees<<1)+last, 3)
1501           Вызывает compress_block(lut_.ltree, lut_.dtree)
1503         Иначе
1505           Вызывает send_bits((dyn_trees<<1)+last, 3)
1506           Вызывает send_all_trees(l_desc_.max_code+1, d_desc_.max_code+1, max_blindex+1)
1508           Вызывает compress_block((const ct_data *)dyn_ltree_, (const ct_data *)dyn_dtree_)
1514     Вызывает init_block()
1516     Если (last)
1517       Вызывает bi_windup()
1520   Вложенное определение — void
1676   Вложенное определение — void
1699   Вложенное определение — void
1719   Вложенное определение — int
1747   Вложенное определение — uInt
1856   Вложенное определение — auto
1932   Вложенное определение — auto
2045   Вложенное определение — auto
2190   Вложенное определение — auto
2276   Вложенное определение — auto
```

<a id="sym-1624190"></a>

## boost::beast::zlib::detail::deflate_stream::fill_window

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1522 · function

```
void boost::beast::zlib::detail::deflate_stream::fill_window(z_params & zs)
```

AST · строки 1522–1669

```
1524 Объявляет — unsigned n, m;
1525 Объявляет — unsigned more;
1526 Объявляет — std::uint16_t *p;
1527 Объявляет — uInt wsize = w_size_;
1529 Тело цикла — do
1531   Записывает в more значение (unsigned)(window_size_ - (std::uint32_t)lookahead_ -(std::uint32_t)strstart_)
1535   Ветка препроцессора — #if 0
1537     Если (sizeof(int) <= 2)
1539       Если (more == 0 && strstart_ == 0 && lookahead_ == 0)
1541         Записывает в more значение wsize
1543       Иначе
1543         Если (more == (unsigned)(-1))
1548           Операция — more--
1556   Если (strstart_ >= wsize+max_dist())
1558     Вызывает std::memcpy(window_, window_+wsize, (unsigned)wsize)
1559     Обновляет match_start_ операцией -= с wsize
1560     Обновляет strstart_ операцией -= с wsize
1561     Обновляет block_start_ операцией -= с (long) wsize
1562     Если (insert_ > strstart_)
1563       Записывает в insert_ значение strstart_
1571     Записывает в n значение hash_size_
1572     Записывает в p значение &head_[n]
1573     Тело цикла — do
1575       Записывает в m значение *--p
1576       Записывает в *p значение (std::uint16_t)(m >= wsize ? m-wsize : 0)
1573     Условие продолжения — (--n)
1580     Записывает в n значение wsize
1581     Записывает в p значение &prev_[n]
1582     Тело цикла — do
1584       Записывает в m значение *--p
1585       Записывает в *p значение (std::uint16_t)(m >= wsize ? m-wsize : 0)
1582     Условие продолжения — (--n)
1591     Обновляет more операцией += с wsize
1593   Если (zs.avail_in == 0)
1594     Выходит из ближайшего цикла или switch — break;
1607   Записывает в n значение read_buf(zs, window_ + strstart_ + lookahead_, more)
1608   Обновляет lookahead_ операцией += с n
1611   Если (lookahead_ + insert_ >= minMatch)
1613     Объявляет — uInt str = strstart_ - insert_;
1614     Записывает в ins_h_ значение window_[str]
1615     Вызывает update_hash(ins_h_, window_[str + 1])
1616     Цикл с условием — while(insert_)
1618       Вызывает update_hash(ins_h_, window_[str + minMatch-1])
1619       Записывает в prev_[str & w_mask_] значение head_[ins_h_]
1620       Записывает в head_[ins_h_] значение (std::uint16_t)str
1621       Операция — str++
1622       Операция — insert_--
1623       Если (lookahead_ + insert_ < minMatch)
1624         Выходит из ближайшего цикла или switch — break;
1529 Условие продолжения — (lookahead_ < kMinLookahead && zs.avail_in != 0)
1640 Если (high_water_ < window_size_)
1642   Объявляет — std::uint32_t curr = strstart_ + (std::uint32_t)(lookahead_);
1643   Объявляет — std::uint32_t winit;
1645   Если (high_water_ < curr)
1650     Записывает в winit значение window_size_ - curr
1651     Если (winit > kWinInit)
1652       Записывает в winit значение kWinInit
1653     Вызывает std::memset(window_ + curr, 0, (unsigned)winit)
1654     Записывает в high_water_ значение curr + winit
1656   Иначе
1656     Если (high_water_ < (std::uint32_t)curr + kWinInit)
1662       Записывает в winit значение (std::uint32_t)curr + kWinInit - high_water_
1663       Если (winit > window_size_ - high_water_)
1664         Записывает в winit значение window_size_ - high_water_
1665       Вызывает std::memset(window_ + high_water_, 0, (unsigned)winit)
1666       Обновляет high_water_ операцией += с winit
```

<a id="sym-1624191"></a>

## boost::beast::zlib::detail::deflate_stream::flush_pending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1678 · function

```
void boost::beast::zlib::detail::deflate_stream::flush_pending(z_params & zs)
```

AST · строки 1678–1694

```
1680 Вызывает tr_flush_bits()
1681 Объявляет — auto len = clamp(pending_, zs.avail_out);
1682 Если (len == 0)
1683   Завершает вызов без значения
1685 Вызывает std::memcpy(zs.next_out, pending_out_, len)
1686 Записывает в zs.next_out значение static_cast<std::uint8_t*>(zs.next_out) + len
1688 Обновляет pending_out_ операцией += с len
1689 Обновляет zs.total_out операцией += с len
1690 Обновляет zs.avail_out операцией -= с len
1691 Обновляет pending_ операцией -= с len
1692 Если (pending_ == 0)
1693   Записывает в pending_out_ значение pending_buf_
```

<a id="sym-1624192"></a>

## boost::beast::zlib::detail::deflate_stream::flush_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1701 · function

```
void boost::beast::zlib::detail::deflate_stream::flush_block(z_params & zs,bool last)
```

AST · строки 1701–1711

```
1703 Вызывает tr_flush_block(zs, (block_start_ >= 0L ? (char *)&window_[(unsigned)block_start_] : (char *)0), (std::uint32_t)((long)strstart_ - block_start_), last)
1709 Записывает в block_start_ значение strstart_
1710 Вызывает flush_pending(zs)
```

<a id="sym-1624193"></a>

## boost::beast::zlib::detail::deflate_stream::read_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1721 · function

```
int boost::beast::zlib::detail::deflate_stream::read_buf(z_params & zs,Byte * buf,unsigned size)
```

AST · строки 1721–1734

```
1723 Объявляет — auto len = clamp(zs.avail_in, size);
1724 Если (len == 0)
1725   Возвращает 0
1727 Обновляет zs.avail_in операцией -= с len
1729 Вызывает std::memcpy(buf, zs.next_in, len)
1730 Записывает в zs.next_in значение static_cast< std::uint8_t const*>(zs.next_in) + len
1732 Обновляет zs.total_in операцией += с len
1733 Возвращает (int)len
```

<a id="sym-1624194"></a>

## boost::beast::zlib::detail::deflate_stream::longest_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1749 · function

```
uInt boost::beast::zlib::detail::deflate_stream::longest_match(IPos cur_match)
```

AST · строки 1749–1844

```
1751 Объявляет — unsigned chain_length = max_chain_length_;
1752 Объявляет — Byte *scan = window_ + strstart_;
1753 Объявляет — Byte *match;
1754 Объявляет — int len;
1755 Объявляет — int best_len = prev_length_;
1756 Объявляет — int nice_match = nice_match_;
1757 Объявляет — IPos limit = strstart_ > (IPos)max_dist() ? strstart_ - (IPos)max_dist() : 0;
1762 Объявляет — std::uint16_t *prev = prev_;
1763 Объявляет — uInt wmask = w_mask_;
1765 Объявляет — Byte *strend = window_ + strstart_ + maxMatch;
1766 Объявляет — Byte scan_end1 = scan[best_len-1];
1767 Объявляет — Byte scan_end = scan[best_len];
1772 Вызывает BOOST_ASSERT(hash_bits_ >= 8 && maxMatch == 258)
1775 Если (prev_length_ >= good_match_)
1776   Обновляет chain_length операцией >>= с 2
1781 Если ((uInt)nice_match > lookahead_)
1782   Записывает в nice_match значение lookahead_
1784 Вызывает BOOST_ASSERT((std::uint32_t)strstart_ <= window_size_-kMinLookahead)
1786 Тело цикла — do
1787   Вызывает BOOST_ASSERT(cur_match < strstart_)
1788   Записывает в match значение window_ + cur_match
1798   Если ( match[best_len] != scan_end || match[best_len-1] != scan_end1 || *match != *scan || *++match != scan[1])
1802     Переходит к следующей итерации — continue;
1810   Операция — scan += 2, match++
1811   Вызывает BOOST_ASSERT(*scan == *match)
1816   Тело цикла — do
1816   Условие продолжения — ( *++scan == *++match && *++scan == *++match && *++scan == *++match && *++scan == *++match && *++scan == *++match && *++scan == *++match && *++scan == *++match && *++scan == *++match && scan < strend)
1825   Вызывает BOOST_ASSERT(scan <= window_+(unsigned)(window_size_-1))
1827   Записывает в len значение maxMatch - (int)(strend - scan)
1828   Записывает в scan значение strend - maxMatch
1830   Если (len > best_len)
1831     Записывает в match_start_ значение cur_match
1832     Записывает в best_len значение len
1833     Если (len >= nice_match)
1833       Выходит из ближайшего цикла или switch — break;
1834     Записывает в scan_end1 значение scan[best_len-1]
1835     Записывает в scan_end значение scan[best_len]
1786 Условие продолжения — ((cur_match = prev[cur_match & wmask]) > limit && --chain_length != 0)
1841 Если ((uInt)best_len <= lookahead_)
1842   Возвращает (uInt)best_len
1843 Возвращает lookahead_
```

<a id="sym-1624195"></a>

## boost::beast::zlib::detail::deflate_stream::f_stored

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1858 · function

```
block_state boost::beast::zlib::detail::deflate_stream::f_stored(z_params & zs,Flush flush)
```

AST · строки 1858–1924

```
1864 Объявляет — std::uint32_t max_block_size = 0xffff;
1865 Объявляет — std::uint32_t max_start;
1867 Если (max_block_size > pending_buf_size_ - 5)
1868   Записывает в max_block_size значение pending_buf_size_ - 5
1872 Цикл — for(;;)
1874   Если (lookahead_ <= 1)
1876     Вызывает BOOST_ASSERT(strstart_ < w_size_+max_dist() || block_start_ >= (long)w_size_)
1879     Вызывает fill_window(zs)
1880     Если (lookahead_ == 0 && flush == Flush::none)
1881       Возвращает need_more
1883     Если (lookahead_ == 0)
1883       Выходит из ближайшего цикла или switch — break;
1885   Вызывает BOOST_ASSERT(block_start_ >= 0L)
1887   Обновляет strstart_ операцией += с lookahead_
1888   Записывает в lookahead_ значение 0
1891   Записывает в max_start значение block_start_ + max_block_size
1892   Если (strstart_ == 0 || (std::uint32_t)strstart_ >= max_start)
1894     Записывает в lookahead_ значение (uInt)(strstart_ - max_start)
1895     Записывает в strstart_ значение (uInt)max_start
1896     Вызывает flush_block(zs, false)
1897     Если (zs.avail_out == 0)
1898       Возвращает need_more
1903   Если (strstart_ - (uInt)block_start_ >= max_dist())
1904     Вызывает flush_block(zs, false)
1905     Если (zs.avail_out == 0)
1906       Возвращает need_more
1909 Записывает в insert_ значение 0
1910 Если (flush == Flush::finish)
1912   Вызывает flush_block(zs, true)
1913   Если (zs.avail_out == 0)
1914     Возвращает finish_started
1915   Возвращает finish_done
1917 Если ((long)strstart_ > block_start_)
1919   Вызывает flush_block(zs, false)
1920   Если (zs.avail_out == 0)
1921     Возвращает need_more
1923 Возвращает block_done
```

<a id="sym-1624196"></a>

## boost::beast::zlib::detail::deflate_stream::f_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 1934 · function

```
block_state boost::beast::zlib::detail::deflate_stream::f_fast(z_params & zs,Flush flush)
```

AST · строки 1934–2039

```
1937 Объявляет — IPos hash_head;
1938 Объявляет — bool bflush;
1940 Цикл — for(;;)
1947   Если (lookahead_ < kMinLookahead)
1949     Вызывает fill_window(zs)
1950     Если (lookahead_ < kMinLookahead && flush == Flush::none)
1951       Возвращает need_more
1952     Если (lookahead_ == 0)
1953       Выходит из ближайшего цикла или switch — break;
1959   Записывает в hash_head значение 0
1960   Если (lookahead_ >= minMatch)
1961     Вызывает insert_string(hash_head)
1967   Если (hash_head != 0 && strstart_ - hash_head <= max_dist())
1972     Записывает в match_length_ значение longest_match (hash_head)
1975   Если (match_length_ >= minMatch)
1977     Вызывает tr_tally_dist(static_cast<std::uint16_t>(strstart_ - match_start_), static_cast<std::uint8_t>(match_length_ - minMatch), bflush)
1980     Обновляет lookahead_ операцией -= с match_length_
1985     Если (match_length_ <= max_lazy_match_ && lookahead_ >= minMatch)
1987       Операция — match_length_--
1988       Тело цикла — do
1990         Операция — strstart_++
1991         Вызывает insert_string(hash_head)
1988       Условие продолжения — (--match_length_ != 0)
1997       Операция — strstart_++
1999     Иначе
2001       Обновляет strstart_ операцией += с match_length_
2002       Записывает в match_length_ значение 0
2003       Записывает в ins_h_ значение window_[strstart_]
2004       Вызывает update_hash(ins_h_, window_[strstart_+1])
2010   Иначе
2013     Вызывает tr_tally_lit(window_[strstart_], bflush)
2014     Операция — lookahead_--
2015     Операция — strstart_++
2017   Если (bflush)
2019     Вызывает flush_block(zs, false)
2020     Если (zs.avail_out == 0)
2021       Возвращает need_more
2024 Записывает в insert_ значение strstart_ < minMatch-1 ? strstart_ : minMatch-1
2025 Если (flush == Flush::finish)
2027   Вызывает flush_block(zs, true)
2028   Если (zs.avail_out == 0)
2029     Возвращает finish_started
2030   Возвращает finish_done
2032 Если (sym_next_)
2034   Вызывает flush_block(zs, false)
2035   Если (zs.avail_out == 0)
2036     Возвращает need_more
2038 Возвращает block_done
```

<a id="sym-1624197"></a>

## boost::beast::zlib::detail::deflate_stream::f_slow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 2047 · function

```
block_state boost::beast::zlib::detail::deflate_stream::f_slow(z_params & zs,Flush flush)
```

AST · строки 2047–2184

```
2050 Объявляет — IPos hash_head;
2051 Объявляет — bool bflush;
2054 Цикл — for(;;)
2061   Если (lookahead_ < kMinLookahead)
2063     Вызывает fill_window(zs)
2064     Если (lookahead_ < kMinLookahead && flush == Flush::none)
2065       Возвращает need_more
2066     Если (lookahead_ == 0)
2067       Выходит из ближайшего цикла или switch — break;
2073   Записывает в hash_head значение 0
2074   Если (lookahead_ >= minMatch)
2075     Вызывает insert_string(hash_head)
2079   Операция — prev_length_ = match_length_, prev_match_ = match_start_
2080   Записывает в match_length_ значение minMatch-1
2082   Если (hash_head != 0 && prev_length_ < max_lazy_match_ && strstart_ - hash_head <= max_dist())
2089     Записывает в match_length_ значение longest_match(hash_head)
2092     Если (match_length_ <= 5 && (strategy_ == Strategy::filtered || (match_length_ == minMatch && strstart_ - match_start_ > kTooFar) ))
2100       Записывает в match_length_ значение minMatch-1
2106   Если (prev_length_ >= minMatch && match_length_ <= prev_length_)
2109     Объявляет — uInt max_insert = strstart_ + lookahead_ - minMatch;
2111     Вызывает tr_tally_dist( static_cast<std::uint16_t>(strstart_ -1 - prev_match_), static_cast<std::uint8_t>(prev_length_ - minMatch), bflush)
2120     Обновляет lookahead_ операцией -= с prev_length_-1
2121     Обновляет prev_length_ операцией -= с 2
2122     Тело цикла — do
2123       Если (++strstart_ <= max_insert)
2124         Вызывает insert_string(hash_head)
2122     Условие продолжения — (--prev_length_ != 0)
2127     Записывает в match_available_ значение 0
2128     Записывает в match_length_ значение minMatch-1
2129     Операция — strstart_++
2131     Если (bflush)
2133       Вызывает flush_block(zs, false)
2134       Если (zs.avail_out == 0)
2135         Возвращает need_more
2139   Иначе
2139     Если (match_available_)
2145       Вызывает tr_tally_lit(window_[strstart_-1], bflush)
2146       Если (bflush)
2147         Вызывает flush_block(zs, false)
2148       Операция — strstart_++
2149       Операция — lookahead_--
2150       Если (zs.avail_out == 0)
2151         Возвращает need_more
2153     Иначе
2158       Записывает в match_available_ значение 1
2159       Операция — strstart_++
2160       Операция — lookahead_--
2163 Вызывает BOOST_ASSERT(flush != Flush::none)
2164 Если (match_available_)
2166   Вызывает tr_tally_lit(window_[strstart_-1], bflush)
2167   Записывает в match_available_ значение 0
2169 Записывает в insert_ значение strstart_ < minMatch-1 ? strstart_ : minMatch-1
2170 Если (flush == Flush::finish)
2172   Вызывает flush_block(zs, true)
2173   Если (zs.avail_out == 0)
2174     Возвращает finish_started
2175   Возвращает finish_done
2177 Если (sym_next_)
2179   Вызывает flush_block(zs, false)
2180   Если (zs.avail_out == 0)
2181     Возвращает need_more
2183 Возвращает block_done
```

<a id="sym-1624198"></a>

## boost::beast::zlib::detail::deflate_stream::f_rle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 2192 · function

```
block_state boost::beast::zlib::detail::deflate_stream::f_rle(z_params & zs,Flush flush)
```

AST · строки 2192–2270

```
2195 Объявляет — bool bflush;
2196 Объявляет — uInt prev;
2197 Объявляет — Byte *scan, *strend;
2199 Цикл — for(;;)
2205   Если (lookahead_ <= maxMatch)
2206     Вызывает fill_window(zs)
2207     Если (lookahead_ <= maxMatch && flush == Flush::none)
2208       Возвращает need_more
2210     Если (lookahead_ == 0)
2210       Выходит из ближайшего цикла или switch — break;
2214   Записывает в match_length_ значение 0
2215   Если (lookahead_ >= minMatch && strstart_ > 0)
2216     Записывает в scan значение window_ + strstart_ - 1
2217     Записывает в prev значение *scan
2218     Если (prev == *++scan && prev == *++scan && prev == *++scan)
2219       Записывает в strend значение window_ + strstart_ + maxMatch
2220       Тело цикла — do
2220       Условие продолжения — (prev == *++scan && prev == *++scan && prev == *++scan && prev == *++scan && prev == *++scan && prev == *++scan && prev == *++scan && prev == *++scan && scan < strend)
2226       Записывает в match_length_ значение maxMatch - (int)(strend - scan)
2227       Если (match_length_ > lookahead_)
2228         Записывает в match_length_ значение lookahead_
2230     Вызывает BOOST_ASSERT(scan <= window_+(uInt)(window_size_-1))
2234   Если (match_length_ >= minMatch)
2235     Вызывает tr_tally_dist(std::uint16_t{1}, static_cast<std::uint8_t>(match_length_ - minMatch), bflush)
2239     Обновляет lookahead_ операцией -= с match_length_
2240     Обновляет strstart_ операцией += с match_length_
2241     Записывает в match_length_ значение 0
2242   Иначе
2244     Вызывает tr_tally_lit(window_[strstart_], bflush)
2245     Операция — lookahead_--
2246     Операция — strstart_++
2248   Если (bflush)
2250     Вызывает flush_block(zs, false)
2251     Если (zs.avail_out == 0)
2252       Возвращает need_more
2255 Записывает в insert_ значение 0
2256 Если (flush == Flush::finish)
2258   Вызывает flush_block(zs, true)
2259   Если (zs.avail_out == 0)
2260     Возвращает finish_started
2261   Возвращает finish_done
2263 Если (sym_next_)
2265   Вызывает flush_block(zs, false)
2266   Если (zs.avail_out == 0)
2267     Возвращает need_more
2269 Возвращает block_done
```

<a id="sym-1624199"></a>

## boost::beast::zlib::detail::deflate_stream::f_huff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/deflate_stream.ipp, строка 2278 · function

```
block_state boost::beast::zlib::detail::deflate_stream::f_huff(z_params & zs,Flush flush)
```

AST · строки 2278–2324

```
2281 Объявляет — bool bflush;
2283 Цикл — for(;;)
2286   Если (lookahead_ == 0)
2288     Вызывает fill_window(zs)
2289     Если (lookahead_ == 0)
2291       Если (flush == Flush::none)
2292         Возвращает need_more
2293       Выходит из ближайшего цикла или switch — break;
2298   Записывает в match_length_ значение 0
2299   Вызывает tr_tally_lit(window_[strstart_], bflush)
2300   Операция — lookahead_--
2301   Операция — strstart_++
2302   Если (bflush)
2304     Вызывает flush_block(zs, false)
2305     Если (zs.avail_out == 0)
2306       Возвращает need_more
2309 Записывает в insert_ значение 0
2310 Если (flush == Flush::finish)
2312   Вызывает flush_block(zs, true)
2313   Если (zs.avail_out == 0)
2314     Возвращает finish_started
2315   Возвращает finish_done
2317 Если (sym_next_)
2319   Вызывает flush_block(zs, false)
2320   Если (zs.avail_out == 0)
2321     Возвращает need_more
2323 Возвращает block_done
```

<a id="sym-1624200"></a>

## boost::beast::zlib::detail::inflate_stream::inflate_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.hpp, строка 63 · function

```
boost::beast::zlib::detail::inflate_stream::inflate_stream()
```

Передаёт управление w_.reset с аргументами 15. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает w_.reset(15)
```

<a id="sym-1624201"></a>

## boost::beast::zlib::detail::inflate_stream::doClear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.hpp, строка 70 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::inflate_stream::doClear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1624202"></a>

## boost::beast::zlib::detail::inflate_stream::doReset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.hpp, строка 74 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::inflate_stream::doReset(int windowBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624203"></a>

## boost::beast::zlib::detail::inflate_stream::doWrite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.hpp, строка 78 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::inflate_stream::doWrite(z_params & zs,Flush flush,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624204"></a>

## boost::beast::zlib::detail::inflate_stream::doReset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.hpp, строка 81 · function

```
void boost::beast::zlib::detail::inflate_stream::doReset()
```

AST · строки 81–84

```
83 Вызывает doReset(w_.bits())
```

<a id="sym-1624205"></a>

## boost::beast::zlib::detail::inflate_stream::inflate_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.hpp, строка 185 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::inflate_stream::inflate_table(build type,std::uint16_t * lens,std::size_t codes,code ** table,unsigned * bits,std::uint16_t * work,error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 255](symbols-1625.md#sym-1624211)

<a id="sym-1624206"></a>

## boost::beast::zlib::detail::inflate_stream::get_fixed_tables

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.hpp, строка 197 · prototype

```
BOOST_BEAST_DECL codes const & boost::beast::zlib::detail::inflate_stream::get_fixed_tables()
```

Реализация для этой записи пока не установлена.

<a id="sym-1624207"></a>

## boost::beast::zlib::detail::inflate_stream::fixedTables

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.hpp, строка 201 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::inflate_stream::fixedTables()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 165](symbols-1625.md#sym-1624211)

<a id="sym-1624208"></a>

## boost::beast::zlib::detail::inflate_stream::inflate_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.hpp, строка 205 · prototype

```
BOOST_BEAST_DECL void boost::beast::zlib::detail::inflate_stream::inflate_fast(ranges & r,error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 364](symbols-1625.md#sym-1624211)

<a id="sym-1624209"></a>

## boost::beast::zlib::detail::inflate_stream::doClear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.ipp, строка 51 · function

```
void boost::beast::zlib::detail::inflate_stream::doClear()
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-1624210"></a>

## boost::beast::zlib::detail::inflate_stream::doReset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.ipp, строка 57 · function

```
void boost::beast::zlib::detail::inflate_stream::doReset(int windowBits)
```

AST · строки 57–72

```
59 Если (windowBits < 8 || windowBits > 15)
60   Вызывает BOOST_THROW_EXCEPTION(std::domain_error{ "windowBits out of range"})
62 Вызывает w_.reset(windowBits)
64 Вызывает bi_.flush()
65 Записывает в mode_ значение HEAD
66 Записывает в last_ значение 0
67 Записывает в dmax_ значение 32768U
68 Записывает в lencode_ значение codes_
69 Записывает в distcode_ значение codes_
70 Записывает в next_ значение codes_
71 Записывает в back_ значение -1
```

<a id="sym-1624211"></a>

## boost::beast::zlib::detail::inflate_stream::doWrite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.ipp, строка 76 · function

```
void boost::beast::zlib::detail::inflate_stream::doWrite(z_params & zs,Flush flush,error_code & ec)
```

AST · строки 76–535

```
78 Объявляет — ranges r;
79 Записывает в r.in.first значение static_cast< std::uint8_t const*>(zs.next_in)
81 Записывает в r.in.last значение r.in.first + zs.avail_in
82 Записывает в r.in.next значение r.in.first
83 Записывает в r.out.first значение static_cast< std::uint8_t*>(zs.next_out)
85 Записывает в r.out.last значение r.out.first + zs.avail_out
86 Записывает в r.out.next значение r.out.first
88 Объявляет — auto const done = [&] { /* Return from inflate(), updating the total counts and the check value. If there was no progress during the inflate() call, return a buffer error. Call updatewindow() to create and/or update the window state. Note: a memory error from inflate() is non-recoverable. */ // VFALCO TODO Don't allocate update the window unless necessary if(/*wsize_ ||*/ (r.out.used() && mode_ < BAD && (mode_ < CHECK || flush != Flush::finish))) w_.write(r.out.first, r.out.used()); zs.next_in = r.in.next; zs.avail_in = r.in.avail(); zs.next_out = r.out.next; zs.avail_out = r.out.avail(); zs.total_in += r.in.used(); zs.total_out += r.out.used(); zs.data_type = bi_.size() + (last_ ? 64 : 0) + (mode_ == TYPE ? 128 : 0) + (mode_ == LEN_ || mode_ == COPY_ ? 256 : 0); if(((! r.in.used() && ! r.out.used()) || flush == Flush::finish) && ! ec) { BOOST_BEAST_ASSIGN_EC(ec, error::need_buffers); } };
120 Объявляет — auto const err = [&](error e) { BOOST_BEAST_ASSIGN_EC(ec, e); mode_ = BAD; };
127 Если (mode_ == TYPE)
128   Записывает в mode_ значение TYPEDO
130 Цикл — for(;;)
132   Выбор ветви — switch(mode_)
134     Ветка HEAD
135       Записывает в mode_ значение TYPEDO
136       Выходит из ближайшего цикла или switch — break;
138     Ветка TYPE
139       Если (flush == Flush::block || flush == Flush::trees)
140         Возвращает done()
141       Операция — BOOST_FALLTHROUGH
143     Ветка TYPEDO
145       Если (last_)
147         Вызывает bi_.flush_byte()
148         Записывает в mode_ значение CHECK
149         Выходит из ближайшего цикла или switch — break;
151       Если (! bi_.fill(3, r.in.next, r.in.last))
152         Возвращает done()
153       Объявляет — std::uint8_t v;
154       Вызывает bi_.read(v, 1)
155       Записывает в last_ значение v != 0
156       Вызывает bi_.read(v, 2)
157       Выбор ветви — switch(v)
159         Ветка 0
161           Записывает в mode_ значение STORED
162           Выходит из ближайшего цикла или switch — break;
163         Ветка 1
165           Вызывает fixedTables()
166           Записывает в mode_ значение LEN_
167           Если (flush == Flush::trees)
168             Возвращает done()
169           Выходит из ближайшего цикла или switch — break;
170         Ветка 2
172           Записывает в mode_ значение TABLE
173           Выходит из ближайшего цикла или switch — break;
175         Ветка default
176           Возвращает err(error::invalid_block_type)
178       Выходит из ближайшего цикла или switch — break;
181     Ветка STORED
183       Вызывает bi_.flush_byte()
184       Объявляет — std::uint32_t v;
185       Если (! bi_.fill(32, r.in.next, r.in.last))
186         Возвращает done()
187       Вызывает bi_.peek(v, 32)
188       Записывает в length_ значение v & 0xffff
189       Если (length_ != ((v >> 16) ^ 0xffff))
190         Возвращает err(error::invalid_stored_length)
193       Вызывает bi_.flush()
194       Записывает в mode_ значение COPY_
195       Если (flush == Flush::trees)
196         Возвращает done()
197       Операция — BOOST_FALLTHROUGH
200     Ветка COPY_
201       Записывает в mode_ значение COPY
202       Операция — BOOST_FALLTHROUGH
204     Ветка COPY
206       Объявляет — auto copy = length_;
207       Если (copy == 0)
209         Записывает в mode_ значение TYPE
210         Выходит из ближайшего цикла или switch — break;
212       Записывает в copy значение clamp(copy, r.in.avail())
213       Записывает в copy значение clamp(copy, r.out.avail())
214       Если (copy == 0)
215         Возвращает done()
216       Вызывает std::memcpy(r.out.next, r.in.next, copy)
217       Обновляет r.in.next операцией += с copy
218       Обновляет r.out.next операцией += с copy
219       Обновляет length_ операцией -= с copy
220       Выходит из ближайшего цикла или switch — break;
223     Ветка TABLE
224       Если (! bi_.fill(5 + 5 + 4, r.in.next, r.in.last))
225         Возвращает done()
226       Вызывает bi_.read(nlen_, 5)
227       Обновляет nlen_ операцией += с 257
228       Вызывает bi_.read(ndist_, 5)
229       Обновляет ndist_ операцией += с 1
230       Вызывает bi_.read(ncode_, 4)
231       Обновляет ncode_ операцией += с 4
232       Если (nlen_ > 286 || ndist_ > 30)
233         Возвращает err(error::too_many_symbols)
234       Записывает в have_ значение 0
235       Записывает в mode_ значение LENLENS
236       Операция — BOOST_FALLTHROUGH
238     Ветка LENLENS
240       Объявляет — static std::array<std::uint8_t, 19> constexpr order = {{ 16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15}};
242       Цикл с условием — while(have_ < ncode_)
244         Если (! bi_.fill(3, r.in.next, r.in.last))
245           Возвращает done()
246         Вызывает bi_.read(lens_[order[have_]], 3)
247         Операция — ++have_
249       Цикл с условием — while(have_ < order.size())
250         Записывает в lens_[order[have_++]] значение 0
252       Записывает в next_ значение &codes_[0]
253       Записывает в lencode_ значение next_
254       Записывает в lenbits_ значение 7
255       Вызывает inflate_table(build::codes, &lens_[0], order.size(), &next_, &lenbits_, work_, ec)
257       Если (ec)
259         Записывает в mode_ значение BAD
260         Выходит из ближайшего цикла или switch — break;
262       Записывает в have_ значение 0
263       Записывает в mode_ значение CODELENS
264       Операция — BOOST_FALLTHROUGH
267     Ветка CODELENS
269       Цикл с условием — while(have_ < nlen_ + ndist_)
271         Объявляет — std::uint16_t v;
272         Если (! bi_.fill(lenbits_, r.in.next, r.in.last))
273           Возвращает done()
274         Вызывает bi_.peek(v, lenbits_)
275         Объявляет — auto cp = &lencode_[v];
276         Если (cp->val < 16)
278           Вызывает bi_.drop(cp->bits)
279           Записывает в lens_[have_++] значение cp->val
281         Иначе
283           Объявляет — std::uint16_t len;
284           Объявляет — std::uint16_t copy;
285           Если (cp->val == 16)
287             Если (! bi_.fill(cp->bits + 2, r.in.next, r.in.last))
288               Возвращает done()
289             Вызывает bi_.drop(cp->bits)
290             Если (have_ == 0)
291               Возвращает err(error::invalid_bit_length_repeat)
292             Вызывает bi_.read(copy, 2)
293             Записывает в len значение lens_[have_ - 1]
294             Обновляет copy операцией += с 3
297           Иначе
297             Если (cp->val == 17)
299               Если (! bi_.fill(cp->bits + 3, r.in.next, r.in.last))
300                 Возвращает done()
301               Вызывает bi_.drop(cp->bits)
302               Вызывает bi_.read(copy, 3)
303               Записывает в len значение 0
304               Обновляет copy операцией += с 3
306             Иначе
308               Если (! bi_.fill(cp->bits + 7, r.in.next, r.in.last))
309                 Возвращает done()
310               Вызывает bi_.drop(cp->bits)
311               Вызывает bi_.read(copy, 7)
312               Записывает в len значение 0
313               Обновляет copy операцией += с 11
315           Если (have_ + copy > nlen_ + ndist_)
316             Возвращает err(error::invalid_bit_length_repeat)
317           Вызывает std::fill(&lens_[have_], &lens_[have_ + copy], len)
318           Обновляет have_ операцией += с copy
319           Записывает в copy значение 0
323       Если (mode_ == BAD)
324         Выходит из ближайшего цикла или switch — break;
326       Если (lens_[256] == 0)
327         Возвращает err(error::missing_eob)
331       Записывает в next_ значение &codes_[0]
332       Записывает в lencode_ значение next_
333       Записывает в lenbits_ значение 9
334       Вызывает inflate_table(build::lens, &lens_[0], nlen_, &next_, &lenbits_, work_, ec)
336       Если (ec)
338         Записывает в mode_ значение BAD
339         Завершает вызов без значения
341       Записывает в distcode_ значение next_
342       Записывает в distbits_ значение 6
343       Вызывает inflate_table(build::dists, lens_ + nlen_, ndist_, &next_, &distbits_, work_, ec)
345       Если (ec)
347         Записывает в mode_ значение BAD
348         Завершает вызов без значения
350       Записывает в mode_ значение LEN_
351       Если (flush == Flush::trees)
352         Возвращает done()
353       Операция — BOOST_FALLTHROUGH
356     Ветка LEN_
357       Записывает в mode_ значение LEN
358       Операция — BOOST_FALLTHROUGH
360     Ветка LEN
362       Если (r.in.avail() >= 6 && r.out.avail() >= 258)
364         Вызывает inflate_fast(r, ec)
365         Если (ec)
367           Записывает в mode_ значение BAD
368           Завершает вызов без значения
370         Если (mode_ == TYPE)
371           Записывает в back_ значение -1
372         Выходит из ближайшего цикла или switch — break;
374       Если (! bi_.fill(lenbits_, r.in.next, r.in.last))
375         Возвращает done()
376       Объявляет — std::uint16_t v;
377       Записывает в back_ значение 0
378       Вызывает bi_.peek(v, lenbits_)
379       Объявляет — auto cp = &lencode_[v];
380       Если (cp->op && (cp->op & 0xf0) == 0)
382         Объявляет — auto prev = cp;
383         Если (! bi_.fill(prev->bits + prev->op, r.in.next, r.in.last))
384           Возвращает done()
385         Вызывает bi_.peek(v, prev->bits + prev->op)
386         Записывает в cp значение &lencode_[prev->val + (v >> prev->bits)]
387         Вызывает bi_.drop(prev->bits + cp->bits)
388         Обновляет back_ операцией += с prev->bits + cp->bits
390       Иначе
392         Вызывает bi_.drop(cp->bits)
393         Обновляет back_ операцией += с cp->bits
395       Записывает в length_ значение cp->val
396       Если (cp->op == 0)
398         Записывает в mode_ значение LIT
399         Выходит из ближайшего цикла или switch — break;
401       Если (cp->op & 32)
403         Записывает в back_ значение -1
404         Записывает в mode_ значение TYPE
405         Выходит из ближайшего цикла или switch — break;
407       Если (cp->op & 64)
408         Возвращает err(error::invalid_literal_length)
409       Записывает в extra_ значение cp->op & 15
410       Записывает в mode_ значение LENEXT
411       Операция — BOOST_FALLTHROUGH
414     Ветка LENEXT
415       Если (extra_)
417         Если (! bi_.fill(extra_, r.in.next, r.in.last))
418           Возвращает done()
419         Объявляет — std::uint16_t v;
420         Вызывает bi_.read(v, extra_)
421         Обновляет length_ операцией += с v
422         Обновляет back_ операцией += с extra_
424       Записывает в was_ значение length_
425       Записывает в mode_ значение DIST
426       Операция — BOOST_FALLTHROUGH
428     Ветка DIST
430       Если (! bi_.fill(distbits_, r.in.next, r.in.last))
431         Возвращает done()
432       Объявляет — std::uint16_t v;
433       Вызывает bi_.peek(v, distbits_)
434       Объявляет — auto cp = &distcode_[v];
435       Если ((cp->op & 0xf0) == 0)
437         Объявляет — auto prev = cp;
438         Если (! bi_.fill(prev->bits + prev->op, r.in.next, r.in.last))
439           Возвращает done()
440         Вызывает bi_.peek(v, prev->bits + prev->op)
441         Записывает в cp значение &distcode_[prev->val + (v >> prev->bits)]
442         Вызывает bi_.drop(prev->bits + cp->bits)
443         Обновляет back_ операцией += с prev->bits + cp->bits
445       Иначе
447         Вызывает bi_.drop(cp->bits)
448         Обновляет back_ операцией += с cp->bits
450       Если (cp->op & 64)
451         Возвращает err(error::invalid_distance_code)
452       Записывает в offset_ значение cp->val
453       Записывает в extra_ значение cp->op & 15
454       Записывает в mode_ значение DISTEXT
455       Операция — BOOST_FALLTHROUGH
458     Ветка DISTEXT
459       Если (extra_)
461         Объявляет — std::uint16_t v;
462         Если (! bi_.fill(extra_, r.in.next, r.in.last))
463           Возвращает done()
464         Вызывает bi_.read(v, extra_)
465         Обновляет offset_ операцией += с v
466         Обновляет back_ операцией += с extra_
468     Ветка препроцессора — #ifdef INFLATE_STRICT
469       Если (offset_ > dmax_)
470         Возвращает err(error::invalid_distance)
472     Записывает в mode_ значение MATCH
473     Операция — BOOST_FALLTHROUGH
475     Ветка MATCH
477       Если (! r.out.avail())
478         Возвращает done()
479       Если (offset_ > r.out.used())
482         Объявляет — auto offset = static_cast<std::uint16_t>( offset_ - r.out.used());
484         Если (offset > w_.size())
485           Возвращает err(error::invalid_distance)
486         Объявляет — auto const n = clamp(clamp( length_, offset), r.out.avail());
488         Вызывает w_.read(r.out.next, offset, n)
489         Обновляет r.out.next операцией += с n
490         Обновляет length_ операцией -= с n
492       Иначе
495         Объявляет — auto in = r.out.next - offset_;
496         Объявляет — auto n = clamp(length_, r.out.avail());
497         Обновляет length_ операцией -= с n
498         Цикл с условием — while(n--)
499           Записывает в *r.out.next++ значение *in++
501       Если (length_ == 0)
502         Записывает в mode_ значение LEN
503       Выходит из ближайшего цикла или switch — break;
506     Ветка LIT
508       Если (! r.out.avail())
509         Возвращает done()
510       Объявляет — auto const v = static_cast<std::uint8_t>(length_);
511       Записывает в *r.out.next++ значение v
512       Записывает в mode_ значение LEN
513       Выходит из ближайшего цикла или switch — break;
516     Ветка CHECK
517       Записывает в mode_ значение DONE
518       Операция — BOOST_FALLTHROUGH
520     Ветка DONE
522       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::end_of_stream)
523       Возвращает done()
526     Ветка BAD
527       Возвращает done()
529     Ветка SYNC
530     Ветка default
531       Вызывает BOOST_THROW_EXCEPTION(std::logic_error{ "stream error"})
```

<a id="sym-1624212"></a>

## boost::beast::zlib::detail::inflate_stream::doWrite::__anona15fd50f0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.ipp, строка 90 · function

```
boost::beast::zlib::detail::inflate_stream::doWrite::__anona15fd50f0102
```

Лямбда AST · строки 90–119

```
89 Захват лямбды — [&]
100 Если (/*wsize_ ||*/ (r.out.used() && mode_ < BAD && (mode_ < CHECK || flush != Flush::finish)))
102   Вызывает w_.write(r.out.first, r.out.used())
104 Записывает в zs.next_in значение r.in.next
105 Записывает в zs.avail_in значение r.in.avail()
106 Записывает в zs.next_out значение r.out.next
107 Записывает в zs.avail_out значение r.out.avail()
108 Обновляет zs.total_in операцией += с r.in.used()
109 Обновляет zs.total_out операцией += с r.out.used()
110 Записывает в zs.data_type значение bi_.size() + (last_ ? 64 : 0) + (mode_ == TYPE ? 128 : 0) + (mode_ == LEN_ || mode_ == COPY_ ? 256 : 0)
114 Если (((! r.in.used() && ! r.out.used()) || flush == Flush::finish) && ! ec)
117   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_buffers)
```

<a id="sym-1624213"></a>

## boost::beast::zlib::detail::inflate_stream::doWrite::__anona15fd50f0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.ipp, строка 122 · function

```
boost::beast::zlib::detail::inflate_stream::doWrite::__anona15fd50f0202(error e)
```

Лямбда AST · строки 122–125

```
121 Захват лямбды — [&]
123 Вызывает BOOST_BEAST_ASSIGN_EC(ec, e)
124 Записывает в mode_ значение BAD
```

<a id="sym-1624214"></a>

## boost::beast::zlib::detail::inflate_stream::inflate_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.ipp, строка 553 · function

```
void boost::beast::zlib::detail::inflate_stream::inflate_table(build type,std::uint16_t * lens,std::size_t codes,code ** table,unsigned * bits,std::uint16_t * work,error_code & ec)
```

AST · строки 553–863

```
562 Объявляет — unsigned len;
563 Объявляет — unsigned sym;
564 Объявляет — unsigned min, max;
565 Объявляет — unsigned root;
566 Объявляет — unsigned curr;
567 Объявляет — unsigned drop;
568 Объявляет — int left;
569 Объявляет — unsigned used;
570 Объявляет — unsigned huff;
571 Объявляет — unsigned incr;
572 Объявляет — unsigned fill;
573 Объявляет — unsigned low;
574 Объявляет — unsigned mask;
575 Объявляет — code here;
576 Объявляет — code *next;
577 Объявляет — std::uint16_t const* base;
578 Объявляет — std::uint16_t const* extra;
579 Объявляет — unsigned match;
580 Объявляет — std::uint16_t count[15+1];
581 Объявляет — std::uint16_t offs[15+1];
584 Объявляет — static std::uint16_t constexpr lbase[31] = { 3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258, 0, 0};
589 Объявляет — static std::uint16_t constexpr lext[31] = { 16, 16, 16, 16, 16, 16, 16, 16, 17, 17, 17, 17, 18, 18, 18, 18, 19, 19, 19, 19, 20, 20, 20, 20, 21, 21, 21, 21, 16, 77, 202};
594 Объявляет — static std::uint16_t constexpr dbase[32] = { 1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577, 0, 0};
600 Объявляет — static std::uint16_t constexpr dext[32] = { 16, 16, 16, 16, 17, 17, 18, 18, 19, 19, 20, 20, 21, 21, 22, 22, 23, 23, 24, 24, 25, 25, 26, 26, 27, 27, 28, 28, 29, 29, 64, 64};
637 Цикл — for (len = 0; len <= 15; len++)
638   Записывает в count[len] значение 0
639 Цикл — for (sym = 0; sym < codes; sym++)
640   Операция — count[lens[sym]]++
643 Записывает в root значение *bits
644 Цикл — for (max = 15; max >= 1; max--)
645   Если (count[max] != 0)
646     Выходит из ближайшего цикла или switch — break;
647 Если (root > max)
648   Записывает в root значение max
649 Если (max == 0)
651   Записывает в here.op значение (std::uint8_t)64
652   Записывает в here.bits значение (std::uint8_t)1
653   Записывает в here.val значение (std::uint16_t)0
654   Записывает в *(*table)++ значение here
655   Записывает в *(*table)++ значение here
656   Записывает в *bits значение 1
657   Завершает вызов без значения
659 Цикл — for (min = 1; min < max; min++)
660   Если (count[min] != 0)
661     Выходит из ближайшего цикла или switch — break;
662 Если (root < min)
663   Записывает в root значение min
666 Записывает в left значение 1
667 Цикл — for (len = 1; len <= 15; len++)
669   Обновляет left операцией <<= с 1
670   Обновляет left операцией -= с count[len]
671   Если (left < 0)
673     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::over_subscribed_length)
674     Завершает вызов без значения
677 Если (left > 0 && (type == build::codes || max != 1))
679   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::incomplete_length_set)
680   Завершает вызов без значения
684 Записывает в offs[1] значение 0
685 Цикл — for (len = 1; len < 15; len++)
686   Записывает в offs[len + 1] значение offs[len] + count[len]
689 Цикл — for (sym = 0; sym < codes; sym++)
690   Если (lens[sym] != 0)
691     Записывает в work[offs[lens[sym]]++] значение (std::uint16_t)sym
725 Выбор ветви — switch (type)
727   Ветка build::codes
728     Записывает в base значение extra = work
729     Записывает в match значение 20
730     Выходит из ближайшего цикла или switch — break;
731   Ветка build::lens
732     Записывает в base значение lbase
733     Записывает в extra значение lext
734     Записывает в match значение 257
735     Выходит из ближайшего цикла или switch — break;
736   Ветка default
737     Записывает в base значение dbase
738     Записывает в extra значение dext
739     Записывает в match значение 0
743 Записывает в huff значение 0
744 Записывает в sym значение 0
745 Записывает в len значение min
746 Записывает в next значение *table
747 Записывает в curr значение root
748 Записывает в drop значение 0
749 Записывает в low значение (unsigned)(-1)
750 Записывает в used значение 1U << root
751 Записывает в mask значение used - 1
753 Объявляет — auto const not_enough = [] { BOOST_THROW_EXCEPTION(std::logic_error{ "insufficient output size when inflating tables"}); };
760 Если ((type == build::lens && used > kEnoughLens) || (type == build::dists && used > kEnoughDists))
762   Возвращает not_enough()
765 Цикл — for (;;)
768   Записывает в here.bits значение (std::uint8_t)(len - drop)
769   Если (work[sym] + 1U < match)
771     Записывает в here.op значение (std::uint8_t)0
772     Записывает в here.val значение work[sym]
774   Иначе
774     Если (work[sym] >= match)
776       Записывает в here.op значение (std::uint8_t)(extra[work[sym] - match])
777       Записывает в here.val значение base[work[sym] - match]
779     Иначе
781       Записывает в here.op значение (std::uint8_t)(32 + 64)
782       Записывает в here.val значение 0
786   Записывает в incr значение 1U << (len - drop)
787   Записывает в fill значение 1U << curr
788   Записывает в min значение fill
789   Тело цикла — do
791     Обновляет fill операцией -= с incr
792     Записывает в next[(huff >> drop) + fill] значение here
789   Условие продолжения — (fill != 0)
796   Записывает в incr значение 1U << (len - 1)
797   Цикл с условием — while (huff & incr)
798     Обновляет incr операцией >>= с 1
799   Если (incr != 0)
801     Обновляет huff операцией &= с incr - 1
802     Обновляет huff операцией += с incr
804   Иначе
805     Записывает в huff значение 0
808   Операция — sym++
809   Если (--(count[len]) == 0)
811     Если (len == max)
811       Выходит из ближайшего цикла или switch — break;
812     Записывает в len значение lens[work[sym]]
816   Если (len > root && (huff & mask) != low)
819     Если (drop == 0)
820       Записывает в drop значение root
823     Обновляет next операцией += с min
826     Записывает в curr значение len - drop
827     Записывает в left значение (int)(1 << curr)
828     Цикл с условием — while (curr + drop < max)
830       Обновляет left операцией -= с count[curr + drop]
831       Если (left <= 0)
831         Выходит из ближайшего цикла или switch — break;
832       Операция — curr++
833       Обновляет left операцией <<= с 1
837     Обновляет used операцией += с 1U << curr
838     Если ((type == build::lens && used > kEnoughLens) || (type == build::dists && used > kEnoughDists))
840       Возвращает not_enough()
843     Записывает в low значение huff & mask
844     Записывает в (*table)[low].op значение (std::uint8_t)curr
845     Записывает в (*table)[low].bits значение (std::uint8_t)root
846     Записывает в (*table)[low].val значение (std::uint16_t)(next - *table)
853 Если (huff != 0)
855   Записывает в here.op значение 64
856   Записывает в here.bits значение (std::uint8_t)(len - drop)
857   Записывает в here.val значение 0
858   Записывает в next[huff] значение here
861 Обновляет *table операцией += с used
862 Записывает в *bits значение root
```

<a id="sym-1624215"></a>

## boost::beast::zlib::detail::inflate_stream::inflate_table::__anona15fd50f0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.ipp, строка 754 · function

```
boost::beast::zlib::detail::inflate_stream::inflate_table::__anona15fd50f0302
```

Лямбда AST · строки 754–757

```
753 Захват лямбды — []
755 Вызывает BOOST_THROW_EXCEPTION(std::logic_error{ "insufficient output size when inflating tables"})
```

<a id="sym-1624216"></a>

## boost::beast::zlib::detail::inflate_stream::get_fixed_tables

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.ipp, строка 867 · function

```
codes const & boost::beast::zlib::detail::inflate_stream::get_fixed_tables()
```

AST · строки 867–919

```
870 Операция — struct fixed_codes : codes { code len_[512]; code dist_[32]; fixed_codes() { lencode = len_; lenbits = 9; distcode = dist_; distbits = 5; std::uint16_t lens[320]; std::uint16_t work[288]; std::fill(&lens[ 0], &lens[144], std::uint16_t{8}); std::fill(&lens[144], &lens[256], std::uint16_t{9}); std::fill(&lens[256], &lens[280], std::uint16_t{7}); std::fill(&lens[280], &lens[288], std::uint16_t{8}); { error_code ec; auto next = &len_[0]; inflate_table(build::lens, lens, 288, &next, &lenbits, work, ec); if(ec) BOOST_THROW_EXCEPTION(std::logic_error{ec.message()}); } // VFALCO These fixups are from ZLib len_[ 99].op = 64; len_[227].op = 64; len_[355].op = 64; len_[483].op = 64; { error_code ec; auto next = &dist_[0]; std::fill(&lens[0], &lens[32], std::uint16_t{5}); inflate_table(build::dists, lens, 32, &next, &distbits, work, ec); if(ec) BOOST_THROW_EXCEPTION(std::logic_error{ec.message()}); } } }
917 Объявляет — static fixed_codes const fc;
918 Возвращает fc
```

<a id="sym-1624217"></a>

## boost::beast::zlib::detail::inflate_stream::get_fixed_tables::fixed_codes::fixed_codes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.ipp, строка 875 · function

```
boost::beast::zlib::detail::inflate_stream::get_fixed_tables::fixed_codes::fixed_codes()
```

AST · строки 875–914

```
877 Записывает в lencode значение len_
878 Записывает в lenbits значение 9
879 Записывает в distcode значение dist_
880 Записывает в distbits значение 5
882 Объявляет — std::uint16_t lens[320];
883 Объявляет — std::uint16_t work[288];
885 Вызывает std::fill(&lens[ 0], &lens[144], std::uint16_t{8})
886 Вызывает std::fill(&lens[144], &lens[256], std::uint16_t{9})
887 Вызывает std::fill(&lens[256], &lens[280], std::uint16_t{7})
888 Вызывает std::fill(&lens[280], &lens[288], std::uint16_t{8})
891 Объявляет — error_code ec;
892 Объявляет — auto next = &len_[0];
893 Вызывает inflate_table(build::lens, lens, 288, &next, &lenbits, work, ec)
895 Если (ec)
896   Вызывает BOOST_THROW_EXCEPTION(std::logic_error{ec.message()})
900 Записывает в len_[ 99].op значение 64
901 Записывает в len_[227].op значение 64
902 Записывает в len_[355].op значение 64
903 Записывает в len_[483].op значение 64
906 Объявляет — error_code ec;
907 Объявляет — auto next = &dist_[0];
908 Вызывает std::fill(&lens[0], &lens[32], std::uint16_t{5})
909 Вызывает inflate_table(build::dists, lens, 32, &next, &distbits, work, ec)
911 Если (ec)
912   Вызывает BOOST_THROW_EXCEPTION(std::logic_error{ec.message()})
```

<a id="sym-1624218"></a>

## boost::beast::zlib::detail::inflate_stream::fixedTables

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.ipp, строка 923 · function

```
void boost::beast::zlib::detail::inflate_stream::fixedTables()
```

AST · строки 923–930

```
925 Объявляет — auto const fc = get_fixed_tables();
926 Записывает в lencode_ значение fc.lencode
927 Записывает в lenbits_ значение fc.lenbits
928 Записывает в distcode_ значение fc.distcode
929 Записывает в distbits_ значение fc.distbits
```

<a id="sym-1624219"></a>

## boost::beast::zlib::detail::inflate_stream::inflate_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/inflate_stream.ipp, строка 981 · function

```
void boost::beast::zlib::detail::inflate_stream::inflate_fast(ranges & r,error_code & ec)
```

AST · строки 981–1113

```
983 Объявляет — unsigned char const* last;
984 Объявляет — unsigned char *end;
985 Объявляет — std::size_t op;
986 Объявляет — unsigned len;
987 Объявляет — unsigned dist;
988 Объявляет — unsigned const lmask = (1U << lenbits_) - 1;
990 Объявляет — unsigned const dmask = (1U << distbits_) - 1;
993 Записывает в last значение r.in.next + (r.in.avail() - 5)
994 Записывает в end значение r.out.next + (r.out.avail() - 257)
998 Тело цикла — do
1000   Если (bi_.size() < 15)
1001     Вызывает bi_.fill_16(r.in.next)
1002   Объявляет — auto cp = &lencode_[bi_.peek_fast() & lmask];
1003   Операция — dolen: bi_.drop(cp->bits);
1005   Записывает в op значение (unsigned)(cp->op)
1006   Если (op == 0)
1009     Записывает в *r.out.next++ значение (unsigned char)(cp->val)
1011   Иначе
1011     Если (op & 16)
1014       Записывает в len значение (unsigned)(cp->val)
1015       Обновляет op операцией &= с 15
1016       Если (op)
1018         Если (bi_.size() < op)
1019           Вызывает bi_.fill_8(r.in.next)
1020         Обновляет len операцией += с (unsigned)bi_.peek_fast() & ((1U << op) - 1)
1021         Вызывает bi_.drop(op)
1023       Если (bi_.size() < 15)
1024         Вызывает bi_.fill_16(r.in.next)
1025       Записывает в cp значение &distcode_[bi_.peek_fast() & dmask]
1026       Операция — dodist: bi_.drop(cp->bits);
1028       Записывает в op значение (unsigned)(cp->op)
1029       Если (op & 16)
1032         Записывает в dist значение (unsigned)(cp->val)
1033         Обновляет op операцией &= с 15
1034         Если (bi_.size() < op)
1036           Вызывает bi_.fill_8(r.in.next)
1037           Если (bi_.size() < op)
1038             Вызывает bi_.fill_8(r.in.next)
1040         Обновляет dist операцией += с (unsigned)bi_.peek_fast() & ((1U << op) - 1)
1041         Ветка препроцессора — #ifdef INFLATE_STRICT
1042           Если (dist > dmax_)
1044             Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::invalid_distance)
1045             Записывает в mode_ значение BAD
1046             Выходит из ближайшего цикла или switch — break;
1049         Вызывает bi_.drop(op)
1051         Записывает в op значение r.out.used()
1052         Если (dist > op)
1055           Записывает в op значение dist - op
1056           Если (op > w_.size())
1058             Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::invalid_distance)
1059             Записывает в mode_ значение BAD
1060             Выходит из ближайшего цикла или switch — break;
1062           Объявляет — auto const n = clamp(len, op);
1063           Вызывает w_.read(r.out.next, op, n)
1064           Обновляет r.out.next операцией += с n
1065           Обновляет len операцией -= с n
1067         Если (len > 0)
1070           Объявляет — auto in = r.out.next - dist;
1071           Объявляет — auto n = clamp(len, r.out.avail());
1072           Обновляет len операцией -= с n
1073           Цикл с условием — while(n--)
1074             Записывает в *r.out.next++ значение *in++
1077       Иначе
1077         Если ((op & 64) == 0)
1080           Записывает в cp значение &distcode_[cp->val + (bi_.peek_fast() & ((1U << op) - 1))]
1081           Переходит к метке — goto dodist;
1083         Иначе
1085           Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::invalid_distance_code)
1086           Записывает в mode_ значение BAD
1087           Выходит из ближайшего цикла или switch — break;
1090     Иначе
1090       Если ((op & 64) == 0)
1093         Записывает в cp значение &lencode_[cp->val + (bi_.peek_fast() & ((1U << op) - 1))]
1094         Переходит к метке — goto dolen;
1096       Иначе
1096         Если (op & 32)
1099           Записывает в mode_ значение TYPE
1100           Выходит из ближайшего цикла или switch — break;
1102         Иначе
1104           Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::invalid_literal_length)
1105           Записывает в mode_ значение BAD
1106           Выходит из ближайшего цикла или switch — break;
998 Условие продолжения — (r.in.next < last && r.out.next < end)
1112 Вызывает bi_.rewind(r.in.next)
```

<a id="sym-1624220"></a>

## boost::beast::zlib::detail::ranges::range::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/ranges.hpp, строка 64 · function

```
std::size_t boost::beast::zlib::detail::ranges::range::size() const
```

AST · строки 64–67

```
66 Возвращает last - first
```

<a id="sym-1624221"></a>

## boost::beast::zlib::detail::ranges::range::used

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/ranges.hpp, строка 71 · function

```
std::size_t boost::beast::zlib::detail::ranges::range::used() const
```

AST · строки 71–74

```
73 Возвращает next - first
```

<a id="sym-1624222"></a>

## boost::beast::zlib::detail::ranges::range::avail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/ranges.hpp, строка 78 · function

```
std::size_t boost::beast::zlib::detail::ranges::range::avail() const
```

AST · строки 78–81

```
80 Возвращает last - next
```

<a id="sym-1624223"></a>

## boost::beast::zlib::detail::clamp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/ranges.hpp, строка 90 · function

```
U boost::beast::zlib::detail::clamp(U u,V v)
```

AST · строки 90–95

```
92 Если (u > v)
93   Записывает в u значение static_cast<U>(v)
94 Возвращает u
```

<a id="sym-1624224"></a>

## boost::beast::zlib::detail::window::bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/window.hpp, строка 61 · function

```
int boost::beast::zlib::detail::window::bits() const
```

AST · строки 61–64

```
63 Возвращает bits_
```

<a id="sym-1624225"></a>

## boost::beast::zlib::detail::window::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/window.hpp, строка 67 · function

```
unsigned boost::beast::zlib::detail::window::capacity() const
```

AST · строки 67–70

```
69 Возвращает capacity_
```

<a id="sym-1624226"></a>

## boost::beast::zlib::detail::window::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/window.hpp, строка 73 · function

```
unsigned boost::beast::zlib::detail::window::size() const
```

AST · строки 73–76

```
75 Возвращает size_
```

<a id="sym-1624227"></a>

## boost::beast::zlib::detail::window::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/window.hpp, строка 79 · function

```
void boost::beast::zlib::detail::window::reset(int bits)
```

AST · строки 79–89

```
81 Если (bits_ != bits)
83   Вызывает p_.reset()
84   Записывает в bits_ значение static_cast<std::uint8_t>(bits)
85   Записывает в capacity_ значение 1U << bits_
87 Записывает в i_ значение 0
88 Записывает в size_ значение 0
```

<a id="sym-1624228"></a>

## boost::beast::zlib::detail::window::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/window.hpp, строка 92 · function

```
void boost::beast::zlib::detail::window::read(std::uint8_t * out,std::size_t pos,std::size_t n)
```

AST · строки 92–110

```
94 Если (i_ >= size_)
97   Вызывает std::memcpy(out, &p_[i_ - pos], n)
98   Завершает вызов без значения
100 Объявляет — auto i = ((i_ - pos) + capacity_) % capacity_;
101 Объявляет — auto m = capacity_ - i;
102 Если (n <= m)
104   Вызывает std::memcpy(out, &p_[i], n)
105   Завершает вызов без значения
107 Вызывает std::memcpy(out, &p_[i], m)
108 Обновляет out операцией += с m
109 Вызывает std::memcpy(out, &p_[0], n - m)
```

<a id="sym-1624229"></a>

## boost::beast::zlib::detail::window::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/detail/window.hpp, строка 113 · function

```
void boost::beast::zlib::detail::window::write(std::uint8_t const * in,std::size_t n)
```

AST · строки 113–143

```
115 Если (! p_)
116   Записывает в p_ значение boost::make_unique< std::uint8_t[]>(capacity_)
118 Если (n >= capacity_)
120   Записывает в i_ значение 0
121   Записывает в size_ значение capacity_
122   Вызывает std::memcpy(&p_[0], in + (n - size_), size_)
123   Завершает вызов без значения
125 Если (i_ + n <= capacity_)
127   Вызывает std::memcpy(&p_[i_], in, n)
128   Если (size_ >= capacity_ - n)
129     Записывает в size_ значение capacity_
130   Иначе
131     Записывает в size_ значение static_cast<std::uint16_t>(size_ + n)
133   Записывает в i_ значение static_cast<std::uint16_t>( (i_ + n) % capacity_)
135   Завершает вызов без значения
137 Объявляет — auto m = capacity_ - i_;
138 Вызывает std::memcpy(&p_[i_], in, m)
139 Обновляет in операцией += с m
140 Записывает в i_ значение static_cast<std::uint16_t>(n - m)
141 Вызывает std::memcpy(&p_[0], in, i_)
142 Записывает в size_ значение capacity_
```

<a id="sym-1624230"></a>

## boost::beast::zlib::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/impl/error.hpp, строка 57 · prototype

```
BOOST_BEAST_DECL error_code boost::beast::zlib::make_error_code(error ev)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624231"></a>

## boost::beast::zlib::detail::error_codes::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/impl/error.ipp, строка 53 · function

```
const char * boost::beast::zlib::detail::error_codes::name() const
```

AST · строки 53–56

```
55 Возвращает "boost.beast.zlib"
```

<a id="sym-1624232"></a>

## boost::beast::zlib::detail::error_codes::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/impl/error.ipp, строка 60 · function

```
BOOST_BEAST_DECL char const * boost::beast::zlib::detail::error_codes::message(int ev,char *,std::size_t) const
```

AST · строки 60–86

```
62 Выбор ветви — switch(static_cast<error>(ev))
64   Ветка error::need_buffers
64     Возвращает "need buffers"
65   Ветка error::end_of_stream
65     Возвращает "unexpected end of deflate stream"
66   Ветка error::need_dict
66     Возвращает "need dict"
67   Ветка error::stream_error
67     Возвращает "stream error"
69   Ветка error::invalid_block_type
69     Возвращает "invalid block type"
70   Ветка error::invalid_stored_length
70     Возвращает "invalid stored block length"
71   Ветка error::too_many_symbols
71     Возвращает "too many symbols"
72   Ветка error::invalid_code_lengths
72     Возвращает "invalid code lengths"
73   Ветка error::invalid_bit_length_repeat
73     Возвращает "invalid bit length repeat"
74   Ветка error::missing_eob
74     Возвращает "missing end of block code"
75   Ветка error::invalid_literal_length
75     Возвращает "invalid literal/length code"
76   Ветка error::invalid_distance_code
76     Возвращает "invalid distance code"
77   Ветка error::invalid_distance
77     Возвращает "invalid distance"
79   Ветка error::over_subscribed_length
79     Возвращает "over-subscribed length"
80   Ветка error::incomplete_length_set
80     Возвращает "incomplete length set"
82   Ветка error::general
83   Ветка default
84     Возвращает "beast.zlib error"
```

<a id="sym-1624233"></a>

## boost::beast::zlib::detail::error_codes::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/impl/error.ipp, строка 89 · function

```
std::string boost::beast::zlib::detail::error_codes::message(int ev) const
```

Возвращает результат message с аргументами ev, nullptr, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает message(ev, nullptr, 0)
```

<a id="sym-1624234"></a>

## boost::beast::zlib::detail::error_codes::default_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/impl/error.ipp, строка 95 · function

```
error_condition boost::beast::zlib::detail::error_codes::default_error_condition(int ev) const
```

AST · строки 95–98

```
97 Возвращает error_condition{ev, *this}
```

<a id="sym-1624235"></a>

## boost::beast::zlib::detail::error_codes::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/impl/error.ipp, строка 101 · function

```
bool boost::beast::zlib::detail::error_codes::equivalent(int ev,error_condition const & condition) const
```

AST · строки 101–107

```
105 Возвращает condition.value() == ev && &condition.category() == this
```

<a id="sym-1624236"></a>

## boost::beast::zlib::detail::error_codes::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/impl/error.ipp, строка 110 · function

```
bool boost::beast::zlib::detail::error_codes::equivalent(error_code const & error,int ev) const
```

AST · строки 110–114

```
112 Возвращает error.value() == ev && &error.category() == this
```

<a id="sym-1624237"></a>

## boost::beast::zlib::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/impl/error.ipp, строка 120 · function

```
error_code boost::beast::zlib::make_error_code(error ev)
```

AST · строки 120–125

```
122 Объявляет — static detail::error_codes const cat{};
123 Возвращает error_code{static_cast< std::underlying_type<error>::type>(ev), cat}
```

<a id="sym-1624238"></a>

## boost::beast::zlib::inflate_stream::inflate_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/inflate_stream.hpp, строка 71 · prototype

```
boost::beast::zlib::inflate_stream::inflate_stream()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1624239"></a>

## boost::beast::zlib::inflate_stream::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/inflate_stream.hpp, строка 80 · function

```
void boost::beast::zlib::inflate_stream::reset()
```

Передаёт управление doReset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает doReset()
```

<a id="sym-1624240"></a>

## boost::beast::zlib::inflate_stream::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/inflate_stream.hpp, строка 92 · function

```
void boost::beast::zlib::inflate_stream::reset(int windowBits)
```

Передаёт управление doReset с аргументами windowBits. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает doReset(windowBits)
```

<a id="sym-1624241"></a>

## boost::beast::zlib::inflate_stream::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/inflate_stream.hpp, строка 102 · function

```
void boost::beast::zlib::inflate_stream::clear()
```

Передаёт управление doClear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает doClear()
```

<a id="sym-1624242"></a>

## boost::beast::zlib::inflate_stream::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/zlib/inflate_stream.hpp, строка 209 · function

```
void boost::beast::zlib::inflate_stream::write(z_params & zs,Flush flush,error_code & ec)
```

Передаёт управление doWrite с аргументами zs, flush, ec. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает doWrite(zs, flush, ec)
```

<a id="sym-1624243"></a>

## boost::bimaps::bimap::bimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/bimap.hpp, строка 223 · function

```
boost::bimaps::bimap::bimap(const allocator_type & al=allocator_type ())
```

AST · строки 223–244

```
223 Инициализирует — : base_::relation_set( ::boost::multi_index::get< logic_relation_set_tag >(core) ), core(al), left ( ::boost::multi_index::get< logic_left_tag >(core) ), right ( ::boost::multi_index::get< logic_right_tag >(core) )
244 Пустое тело функции.
```

<a id="sym-1624244"></a>

## boost::bimaps::bimap::bimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/bimap.hpp, строка 247 · function

```
boost::bimaps::bimap::bimap(InputIterator first,InputIterator last,const allocator_type & al=allocator_type ())
```

AST · строки 247–266

```
248 Инициализирует — : base_::relation_set( ::boost::multi_index::get< BOOST_DEDUCED_TYPENAME base_::logic_relation_set_tag>(core) ), core(first,last,ctor_args_list(),al), left ( ::boost::multi_index::get< BOOST_DEDUCED_TYPENAME base_::logic_left_tag>(core) ), right ( ::boost::multi_index::get< BOOST_DEDUCED_TYPENAME base_::logic_right_tag>(core) )
266 Пустое тело функции.
```

<a id="sym-1624245"></a>

## boost::bimaps::bimap::bimap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/bimap.hpp, строка 268 · function

```
boost::bimaps::bimap::bimap(const bimap & x)
```

AST · строки 268–286

```
268 Инициализирует — : base_::relation_set( ::boost::multi_index::get< BOOST_DEDUCED_TYPENAME base_::logic_relation_set_tag>(core) ), core(x.core), left ( ::boost::multi_index::get< BOOST_DEDUCED_TYPENAME base_::logic_left_tag>(core) ), right ( ::boost::multi_index::get< BOOST_DEDUCED_TYPENAME base_::logic_right_tag>(core) )
286 Пустое тело функции.
```

<a id="sym-1624246"></a>

## boost::bimaps::bimap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/bimap.hpp, строка 288 · function

```
bimap & boost::bimaps::bimap::operator =(const bimap & x)
```

Границы Ctags · строки 288–292

```
290 Записывает в core значение x.core
291 Возвращает *this
```

<a id="sym-1624247"></a>

## boost::bimaps::bimap::project_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/bimap.hpp, строка 297 · function

```
left_iterator boost::bimaps::bimap::project_left(IteratorType iter)
```

AST с фрагментами · строки 297–301

```
299 Возвращает core.template project< BOOST_DEDUCED_TYPENAME base_::logic_left_tag>(iter.base())
```

<a id="sym-1624248"></a>

## boost::bimaps::bimap::project_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/bimap.hpp, строка 304 · function

```
left_const_iterator boost::bimaps::bimap::project_left(IteratorType iter) const
```

AST с фрагментами · строки 304–308

```
306 Возвращает core.template project< BOOST_DEDUCED_TYPENAME base_::logic_left_tag>(iter.base())
```

<a id="sym-1624249"></a>

## boost::bimaps::bimap::project_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/bimap.hpp, строка 311 · function

```
right_iterator boost::bimaps::bimap::project_right(IteratorType iter)
```

AST с фрагментами · строки 311–315

```
313 Возвращает core.template project< BOOST_DEDUCED_TYPENAME base_::logic_right_tag>(iter.base())
```

<a id="sym-1624250"></a>

## boost::bimaps::bimap::project_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/bimap.hpp, строка 318 · function

```
right_const_iterator boost::bimaps::bimap::project_right(IteratorType iter) const
```

AST с фрагментами · строки 318–322

```
320 Возвращает core.template project< BOOST_DEDUCED_TYPENAME base_::logic_right_tag>(iter.base())
```

<a id="sym-1624251"></a>

## boost::bimaps::bimap::project_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/bimap.hpp, строка 326 · function

```
BOOST_DEDUCED_TYPENAME base_::relation_set::iterator boost::bimaps::bimap::project_up(IteratorType iter)
```

AST с фрагментами · строки 326–330

```
328 Возвращает core.template project< BOOST_DEDUCED_TYPENAME base_::logic_relation_set_tag>(iter.base())
```

<a id="sym-1624252"></a>

## boost::bimaps::bimap::project_up

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/bimap.hpp, строка 334 · function

```
BOOST_DEDUCED_TYPENAME base_::relation_set::const_iterator boost::bimaps::bimap::project_up(IteratorType iter) const
```

AST с фрагментами · строки 334–338

```
336 Возвращает core.template project< BOOST_DEDUCED_TYPENAME base_::logic_relation_set_tag>(iter.base())
```

<a id="sym-1624253"></a>

## boost::bimaps::bimap::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/bimap.hpp, строка 345 · function

```
BOOST_DEDUCED_TYPENAME::boost::bimaps::support::iterator_type_by<Tag,bimap>::type boost::bimaps::bimap::project(IteratorType iter)
```

AST · строки 345–348

```
347 Возвращает core.template project<Tag>(iter.base())
```

<a id="sym-1624254"></a>

## boost::bimaps::bimap::project

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/bimap.hpp, строка 353 · function

```
BOOST_DEDUCED_TYPENAME::boost::bimaps::support::const_iterator_type_by<Tag,bimap>::type boost::bimaps::bimap::project(IteratorType iter) const
```

AST · строки 353–356

```
355 Возвращает core.template project<Tag>(iter.base())
```

<a id="sym-1624255"></a>

## boost::bimaps::bimap::map_by::map_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/bimap.hpp, строка 365 · function

```
boost::bimaps::bimap::map_by::map_by()
```

Границы Ctags · строки 365–365

```
365 Пустое тело функции.
```

<a id="sym-1624256"></a>

## boost::bimaps::bimap::by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/bimap.hpp, строка 370 · function

```
BOOST_DEDUCED_TYPENAME::boost::bimaps::support::map_type_by<Tag,bimap>::type & boost::bimaps::bimap::by()
```

Границы Ctags · строки 370–373

```
372 Возвращает ::boost::bimaps::support::map_by<Tag>(*this)
```

<a id="sym-1624257"></a>

## boost::bimaps::bimap::by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/bimap.hpp, строка 377 · function

```
const BOOST_DEDUCED_TYPENAME::boost::bimaps::support::map_type_by<Tag,bimap>::type & boost::bimaps::bimap::by() const
```

Границы Ctags · строки 377–380

```
379 Возвращает ::boost::bimaps::support::map_by<Tag>(*this)
```

<a id="sym-1624258"></a>

## boost::bimaps::bimap::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/bimap.hpp, строка 392 · function

```
void boost::bimaps::bimap::serialize(Archive & ar,const unsigned int)
```

AST · строки 392–395

```
394 Операция — ar & serialization::make_nvp("mi_core",core)
```

<a id="sym-1624259"></a>

## boost::bimaps::container_adaptor::associative_container_adaptor::associative_container_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/associative_container_adaptor.hpp, строка 144 · function

```
boost::bimaps::container_adaptor::associative_container_adaptor::associative_container_adaptor(Base & c)
```

AST · строки 144–145

```
145 Инициализирует — : base_(c)
145 Пустое тело функции.
```

<a id="sym-1624260"></a>

## boost::bimaps::container_adaptor::associative_container_adaptor::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/associative_container_adaptor.hpp, строка 157 · function

```
BOOST_DEDUCED_TYPENAME base_::size_type boost::bimaps::container_adaptor::associative_container_adaptor::erase(const CompatibleKey & k)
```

Границы Ctags · строки 157–163

```
159 Возвращает this->base().erase ( this->template functor<key_to_base>()(k) )
```

<a id="sym-1624261"></a>

## boost::bimaps::container_adaptor::associative_container_adaptor::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/associative_container_adaptor.hpp, строка 167 · function

```
BOOST_DEDUCED_TYPENAME base_::iterator boost::bimaps::container_adaptor::associative_container_adaptor::erase(BOOST_DEDUCED_TYPENAME base_::iterator pos)
```

Возвращает результат base_::container_adaptor_::erase с аргументами pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 167–171

```
170 Возвращает base_::container_adaptor_::erase(pos)
```

<a id="sym-1624262"></a>

## boost::bimaps::container_adaptor::associative_container_adaptor::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/associative_container_adaptor.hpp, строка 173 · function

```
BOOST_DEDUCED_TYPENAME base_::iterator boost::bimaps::container_adaptor::associative_container_adaptor::erase(BOOST_DEDUCED_TYPENAME base_::iterator first,BOOST_DEDUCED_TYPENAME base_::iterator last)
```

Возвращает результат base_::container_adaptor_::erase с аргументами first,last. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 173–178

```
177 Возвращает base_::container_adaptor_::erase(first,last)
```

<a id="sym-1624263"></a>

## boost::bimaps::container_adaptor::associative_container_adaptor::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/associative_container_adaptor.hpp, строка 181 · function

```
BOOST_DEDUCED_TYPENAME base_::size_type boost::bimaps::container_adaptor::associative_container_adaptor::count(const CompatibleKey & k) const
```

Границы Ctags · строки 181–186

```
183 Возвращает this->base().count( this->template functor<key_to_base>()(k) )
```

<a id="sym-1624264"></a>

## boost::bimaps::container_adaptor::associative_container_adaptor::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/associative_container_adaptor.hpp, строка 189 · function

```
BOOST_DEDUCED_TYPENAME base_::iterator boost::bimaps::container_adaptor::associative_container_adaptor::find(const CompatibleKey & k)
```

Границы Ctags · строки 189–197

```
191 Возвращает this->template functor<typename base_::iterator_from_base>() ( this->base().find( this->template functor<key_to_base>()(k) ) )
```

<a id="sym-1624265"></a>

## boost::bimaps::container_adaptor::associative_container_adaptor::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/associative_container_adaptor.hpp, строка 201 · function

```
BOOST_DEDUCED_TYPENAME base_::const_iterator boost::bimaps::container_adaptor::associative_container_adaptor::find(const CompatibleKey & k) const
```

AST с фрагментами · строки 201–210

```
203 Возвращает this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_from_base>() ( this->base().find( this->template functor<key_to_base>()(k) ) )
```

<a id="sym-1624266"></a>

## boost::bimaps::container_adaptor::associative_container_adaptor::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/associative_container_adaptor.hpp, строка 218 · function

```
std::pair<BOOST_DEDUCED_TYPENAME base_::iterator,BOOST_DEDUCED_TYPENAME base_::iterator> boost::bimaps::container_adaptor::associative_container_adaptor::equal_range(const CompatibleKey & k)
```

AST с фрагментами · строки 218–242

```
220 Объявляет — std::pair< BOOST_DEDUCED_TYPENAME Base::iterator, BOOST_DEDUCED_TYPENAME Base::iterator > r( this->base().equal_range( this->template functor<key_to_base>()(k) ) );
230 Возвращает std::pair < BOOST_DEDUCED_TYPENAME base_::iterator, BOOST_DEDUCED_TYPENAME base_::iterator >( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_from_base >() ( r.first ), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_from_base >() ( r.second ) )
```

<a id="sym-1624267"></a>

## boost::bimaps::container_adaptor::associative_container_adaptor::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/associative_container_adaptor.hpp, строка 250 · function

```
std::pair<BOOST_DEDUCED_TYPENAME base_::const_iterator,BOOST_DEDUCED_TYPENAME base_::const_iterator> boost::bimaps::container_adaptor::associative_container_adaptor::equal_range(const CompatibleKey & k) const
```

AST с фрагментами · строки 250–274

```
252 Объявляет — std::pair< BOOST_DEDUCED_TYPENAME Base::const_iterator, BOOST_DEDUCED_TYPENAME Base::const_iterator > r( this->base().equal_range( this->template functor<key_to_base>()(k) ) );
262 Возвращает std::pair < BOOST_DEDUCED_TYPENAME base_::const_iterator, BOOST_DEDUCED_TYPENAME base_::const_iterator >( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_from_base >() ( r.first ), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_from_base >() ( r.second ) )
```

<a id="sym-1624268"></a>

## boost::bimaps::container_adaptor::container_adaptor::container_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 144 · function

```
boost::bimaps::container_adaptor::container_adaptor::container_adaptor(Base & c)
```

AST · строки 144–144

```
144 Инициализирует — : dwfb(c)
144 Пустое тело функции.
```

<a id="sym-1624269"></a>

## boost::bimaps::container_adaptor::container_adaptor::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 152 · function

```
const Base & boost::bimaps::container_adaptor::container_adaptor::base() const
```

Границы Ctags · строки 152–152

```
152 Возвращает dwfb.data
```

<a id="sym-1624270"></a>

## boost::bimaps::container_adaptor::container_adaptor::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 153 · function

```
Base & boost::bimaps::container_adaptor::container_adaptor::base()
```

Границы Ctags · строки 153–153

```
153 Возвращает dwfb.data
```

<a id="sym-1624271"></a>

## boost::bimaps::container_adaptor::container_adaptor::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 159 · function

```
size_type boost::bimaps::container_adaptor::container_adaptor::size() const
```

AST · строки 159–159

```
159 Возвращает base().size()
```

<a id="sym-1624272"></a>

## boost::bimaps::container_adaptor::container_adaptor::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 160 · function

```
size_type boost::bimaps::container_adaptor::container_adaptor::max_size() const
```

AST · строки 160–160

```
160 Возвращает base().max_size()
```

<a id="sym-1624273"></a>

## boost::bimaps::container_adaptor::container_adaptor::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 161 · function

```
bool boost::bimaps::container_adaptor::container_adaptor::empty() const
```

AST · строки 161–161

```
161 Возвращает base().empty()
```

<a id="sym-1624274"></a>

## boost::bimaps::container_adaptor::container_adaptor::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 163 · function

```
iterator boost::bimaps::container_adaptor::container_adaptor::begin()
```

AST · строки 163–166

```
165 Возвращает this->template functor<iterator_from_base>()( base().begin() )
```

<a id="sym-1624275"></a>

## boost::bimaps::container_adaptor::container_adaptor::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 168 · function

```
iterator boost::bimaps::container_adaptor::container_adaptor::end()
```

AST · строки 168–171

```
170 Возвращает this->template functor<iterator_from_base>()( base().end() )
```

<a id="sym-1624276"></a>

## boost::bimaps::container_adaptor::container_adaptor::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 173 · function

```
const_iterator boost::bimaps::container_adaptor::container_adaptor::begin() const
```

AST · строки 173–176

```
175 Возвращает this->template functor<iterator_from_base>()( base().begin() )
```

<a id="sym-1624277"></a>

## boost::bimaps::container_adaptor::container_adaptor::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 178 · function

```
const_iterator boost::bimaps::container_adaptor::container_adaptor::end() const
```

AST · строки 178–181

```
180 Возвращает this->template functor<iterator_from_base>()( base().end() )
```

<a id="sym-1624278"></a>

## boost::bimaps::container_adaptor::container_adaptor::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 184 · function

```
iterator boost::bimaps::container_adaptor::container_adaptor::erase(iterator pos)
```

AST · строки 184–189

```
186 Возвращает this->template functor<iterator_from_base>()( base().erase(this->template functor<iterator_to_base>()(pos)) )
```

<a id="sym-1624279"></a>

## boost::bimaps::container_adaptor::container_adaptor::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 191 · function

```
iterator boost::bimaps::container_adaptor::container_adaptor::erase(iterator first,iterator last)
```

AST · строки 191–199

```
193 Возвращает this->template functor<iterator_from_base>()( base().erase( this->template functor<iterator_to_base>()(first), this->template functor<iterator_to_base>()(last) ) )
```

<a id="sym-1624280"></a>

## boost::bimaps::container_adaptor::container_adaptor::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 201 · function

```
void boost::bimaps::container_adaptor::container_adaptor::clear()
```

AST · строки 201–204

```
203 Вызывает base().clear()
```

<a id="sym-1624281"></a>

## boost::bimaps::container_adaptor::container_adaptor::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 207 · function

```
void boost::bimaps::container_adaptor::container_adaptor::insert(InputIterator iterBegin,InputIterator iterEnd)
```

AST · строки 207–215

```
209 Цикл — for( ; iterBegin != iterEnd ; ++iterBegin )
211   Вызывает base().insert( this->template functor<value_to_base>()( *iterBegin ) )
```

<a id="sym-1624282"></a>

## boost::bimaps::container_adaptor::container_adaptor::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 217 · function

```
std::pair<iterator,bool> boost::bimaps::container_adaptor::container_adaptor::insert(BOOST_DEDUCED_TYPENAME::boost::call_traits<value_type>::param_type x)
```

AST с фрагментами · строки 217–227

```
220 Объявляет — std::pair< BOOST_DEDUCED_TYPENAME Base::iterator, bool > r( base().insert( this->template functor<value_to_base>()(x) ) );
224 Возвращает std::pair<iterator, bool>( this->template functor<iterator_from_base>()(r.first),r.second )
```

<a id="sym-1624283"></a>

## boost::bimaps::container_adaptor::container_adaptor::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 229 · function

```
iterator boost::bimaps::container_adaptor::container_adaptor::insert(iterator pos,BOOST_DEDUCED_TYPENAME::boost::call_traits<value_type>::param_type x)
```

AST · строки 229–237

```
232 Возвращает this->template functor<iterator_from_base>()( base().insert( this->template functor<iterator_to_base>()(pos), this->template functor<value_to_base>()(x)) )
```

<a id="sym-1624284"></a>

## boost::bimaps::container_adaptor::container_adaptor::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 239 · function

```
void boost::bimaps::container_adaptor::container_adaptor::swap(container_adaptor & c)
```

AST · строки 239–242

```
241 Вызывает base().swap( c.base() )
```

<a id="sym-1624285"></a>

## boost::bimaps::container_adaptor::container_adaptor::functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 249 · function

```
Functor & boost::bimaps::container_adaptor::container_adaptor::functor()
```

Границы Ctags · строки 249–252

```
251 Возвращает dwfb.template functor<Functor>()
```

<a id="sym-1624286"></a>

## boost::bimaps::container_adaptor::container_adaptor::functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/container_adaptor.hpp, строка 255 · function

```
Functor const & boost::bimaps::container_adaptor::container_adaptor::functor() const
```

Границы Ctags · строки 255–258

```
257 Возвращает dwfb.template functor<Functor>()
```

<a id="sym-1624287"></a>

## boost::bimaps::container_adaptor::detail::comparison_adaptor::comparison_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/comparison_adaptor.hpp, строка 41 · function

```
boost::bimaps::container_adaptor::detail::comparison_adaptor::comparison_adaptor(const Compare & comp,const Converter & conv)
```

AST · строки 41–42

```
42 Инициализирует — : compare(comp), converter(conv)
42 Пустое тело функции.
```

<a id="sym-1624288"></a>

## boost::bimaps::container_adaptor::detail::comparison_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/comparison_adaptor.hpp, строка 44 · function

```
bool boost::bimaps::container_adaptor::detail::comparison_adaptor::operator ()(BOOST_DEDUCED_TYPENAME call_traits<NewType>::param_type x,BOOST_DEDUCED_TYPENAME call_traits<NewType>::param_type y) const
```

AST · строки 44–48

```
47 Возвращает compare( converter(x), converter(y) )
```

<a id="sym-1624289"></a>

## boost::bimaps::container_adaptor::detail::compatible_comparison_adaptor::compatible_comparison_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/comparison_adaptor.hpp, строка 62 · function

```
boost::bimaps::container_adaptor::detail::compatible_comparison_adaptor::compatible_comparison_adaptor(const Compare & comp,const Converter & conv)
```

AST · строки 62–63

```
63 Инициализирует — : compare(comp), converter(conv)
63 Пустое тело функции.
```

<a id="sym-1624290"></a>

## boost::bimaps::container_adaptor::detail::compatible_comparison_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/comparison_adaptor.hpp, строка 66 · function

```
bool boost::bimaps::container_adaptor::detail::compatible_comparison_adaptor::operator ()(const CompatibleTypeLeft & x,const CompatibleTypeRight & y) const
```

AST · строки 66–70

```
69 Возвращает compare( converter(x), converter(y) )
```

<a id="sym-1624291"></a>

## boost::bimaps::container_adaptor::detail::unary_check_adaptor::unary_check_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/comparison_adaptor.hpp, строка 90 · function

```
boost::bimaps::container_adaptor::detail::unary_check_adaptor::unary_check_adaptor(const Compare & comp,const Converter & conv)
```

AST · строки 90–91

```
90 Инициализирует — : compare(comp), converter(conv)
91 Пустое тело функции.
```

<a id="sym-1624292"></a>

## boost::bimaps::container_adaptor::detail::unary_check_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/comparison_adaptor.hpp, строка 93 · function

```
bool boost::bimaps::container_adaptor::detail::unary_check_adaptor::operator ()(BOOST_DEDUCED_TYPENAME call_traits<NewType>::param_type x) const
```

AST · строки 93–96

```
95 Возвращает compare( converter(x) )
```

<a id="sym-1624293"></a>

## boost::bimaps::container_adaptor::detail::data_with_functor_bag::data_with_functor_bag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/functor_bag.hpp, строка 71 · function

```
boost::bimaps::container_adaptor::detail::data_with_functor_bag::data_with_functor_bag()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1624294"></a>

## boost::bimaps::container_adaptor::detail::data_with_functor_bag::data_with_functor_bag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/functor_bag.hpp, строка 73 · function

```
boost::bimaps::container_adaptor::detail::data_with_functor_bag::data_with_functor_bag(BOOST_DEDUCED_TYPENAME add_reference<Data>::type d)
```

AST · строки 73–74

```
74 Инициализирует — : data(d)
74 Пустое тело функции.
```

<a id="sym-1624295"></a>

## boost::bimaps::container_adaptor::detail::data_with_functor_bag::functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/functor_bag.hpp, строка 77 · function

```
Functor & boost::bimaps::container_adaptor::detail::data_with_functor_bag::functor()
```

Границы Ctags · строки 77–80

```
79 Возвращает *(static_cast<Functor*>(this))
```

<a id="sym-1624296"></a>

## boost::bimaps::container_adaptor::detail::data_with_functor_bag::functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/functor_bag.hpp, строка 83 · function

```
const Functor & boost::bimaps::container_adaptor::detail::data_with_functor_bag::functor() const
```

Границы Ctags · строки 83–86

```
85 Возвращает *(static_cast<Functor const *>(this))
```

<a id="sym-1624297"></a>

## boost::bimaps::container_adaptor::detail::iterator_to_base_identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/identity_converters.hpp, строка 43 · function

```
BaseIterator boost::bimaps::container_adaptor::detail::iterator_to_base_identity::operator ()(Iterator iter) const
```

Возвращает результат BaseIterator с аргументами iter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает BaseIterator(iter)
```

<a id="sym-1624298"></a>

## boost::bimaps::container_adaptor::detail::iterator_to_base_identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/identity_converters.hpp, строка 48 · function

```
BaseConstIterator boost::bimaps::container_adaptor::detail::iterator_to_base_identity::operator ()(ConstIterator iter) const
```

Возвращает результат BaseConstIterator с аргументами iter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает BaseConstIterator(iter)
```

<a id="sym-1624299"></a>

## boost::bimaps::container_adaptor::detail::iterator_to_base_identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/identity_converters.hpp, строка 59 · function

```
BaseIterator boost::bimaps::container_adaptor::detail::iterator_to_base_identity::operator ()(Iterator iter) const
```

Возвращает результат BaseIterator с аргументами iter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает BaseIterator(iter)
```

<a id="sym-1624300"></a>

## boost::bimaps::container_adaptor::detail::iterator_from_base_identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/identity_converters.hpp, строка 80 · function

```
Iterator boost::bimaps::container_adaptor::detail::iterator_from_base_identity::operator ()(BaseIterator iter) const
```

Возвращает результат Iterator с аргументами iter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает Iterator(iter)
```

<a id="sym-1624301"></a>

## boost::bimaps::container_adaptor::detail::iterator_from_base_identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/identity_converters.hpp, строка 84 · function

```
ConstIterator boost::bimaps::container_adaptor::detail::iterator_from_base_identity::operator ()(BaseConstIterator iter) const
```

Возвращает результат ConstIterator с аргументами iter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает ConstIterator(iter)
```

<a id="sym-1624302"></a>

## boost::bimaps::container_adaptor::detail::iterator_from_base_identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/identity_converters.hpp, строка 95 · function

```
Iterator boost::bimaps::container_adaptor::detail::iterator_from_base_identity::operator ()(BaseIterator iter) const
```

Возвращает результат Iterator с аргументами iter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает Iterator(iter)
```

<a id="sym-1624303"></a>

## boost::bimaps::container_adaptor::detail::value_to_base_identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/identity_converters.hpp, строка 108 · function

```
BaseValue boost::bimaps::container_adaptor::detail::value_to_base_identity::operator ()(const Value & val) const
```

Возвращает результат BaseValue с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает BaseValue(val)
```

<a id="sym-1624304"></a>

## boost::bimaps::container_adaptor::detail::value_to_base_identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/identity_converters.hpp, строка 119 · function

```
const Value & boost::bimaps::container_adaptor::detail::value_to_base_identity::operator ()(const Value & val) const
```

Границы Ctags · строки 119–122

```
121 Возвращает val
```

<a id="sym-1624305"></a>

## boost::bimaps::container_adaptor::detail::value_from_base_identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/identity_converters.hpp, строка 132 · function

```
Value boost::bimaps::container_adaptor::detail::value_from_base_identity::operator ()(const BaseValue & val) const
```

Возвращает результат Value с аргументами val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает Value(val)
```

<a id="sym-1624306"></a>

## boost::bimaps::container_adaptor::detail::value_from_base_identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/identity_converters.hpp, строка 143 · function

```
Value & boost::bimaps::container_adaptor::detail::value_from_base_identity::operator ()(Value & val) const
```

Границы Ctags · строки 143–146

```
145 Возвращает val
```

<a id="sym-1624307"></a>

## boost::bimaps::container_adaptor::detail::value_from_base_identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/identity_converters.hpp, строка 148 · function

```
const Value & boost::bimaps::container_adaptor::detail::value_from_base_identity::operator ()(const Value & val) const
```

Границы Ctags · строки 148–151

```
150 Возвращает val
```

<a id="sym-1624308"></a>

## boost::bimaps::container_adaptor::detail::key_to_base_identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/identity_converters.hpp, строка 161 · function

```
BaseKey boost::bimaps::container_adaptor::detail::key_to_base_identity::operator ()(const Key & k) const
```

Возвращает результат BaseKey с аргументами k. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает BaseKey(k)
```

<a id="sym-1624309"></a>

## boost::bimaps::container_adaptor::detail::key_to_base_identity::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/identity_converters.hpp, строка 176 · function

```
const CompatibleKey & boost::bimaps::container_adaptor::detail::key_to_base_identity::operator ()(const CompatibleKey & k) const
```

Границы Ctags · строки 176–179

```
178 Возвращает k
```

<a id="sym-1624310"></a>

## boost::bimaps::container_adaptor::detail::key_from_pair_extractor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/detail/key_extractor.hpp, строка 34 · function

```
result_type boost::bimaps::container_adaptor::detail::key_from_pair_extractor::operator ()(const T & p)
```

AST · строки 34–34

```
34 Возвращает p.first
```

<a id="sym-1624311"></a>

## boost::bimaps::container_adaptor::list_adaptor::list_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_adaptor.hpp, строка 76 · function

```
boost::bimaps::container_adaptor::list_adaptor::list_adaptor(Base & c)
```

AST · строки 76–77

```
76 Инициализирует — : base_(c)
77 Пустое тело функции.
```

<a id="sym-1624312"></a>

## boost::bimaps::container_adaptor::list_adaptor::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_adaptor.hpp, строка 87 · function

```
void boost::bimaps::container_adaptor::list_adaptor::splice(Iterator position,list_adaptor & x)
```

AST с фрагментами · строки 87–94

```
89 Вызывает this->base().splice( this->template functor<BOOST_DEDUCED_TYPENAME base_::iterator_to_base>() (position), x.base() )
```

<a id="sym-1624313"></a>

## boost::bimaps::container_adaptor::list_adaptor::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_adaptor.hpp, строка 96 · function

```
void boost::bimaps::container_adaptor::list_adaptor::splice(Iterator position,list_adaptor & x,Iterator i)
```

AST с фрагментами · строки 96–104

```
98 Вызывает this->base().splice( this->template functor<BOOST_DEDUCED_TYPENAME base_::iterator_to_base>() (position), x.base(), this->template functor<BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(i) )
```

<a id="sym-1624314"></a>

## boost::bimaps::container_adaptor::list_adaptor::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_adaptor.hpp, строка 106 · function

```
void boost::bimaps::container_adaptor::list_adaptor::splice(Iterator position,list_adaptor & x,Iterator first,Iterator last)
```

AST с фрагментами · строки 106–116

```
109 Вызывает this->base().splice( this->template functor<BOOST_DEDUCED_TYPENAME base_::iterator_to_base>() (position), x.base(), this->template functor<BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(first), this->template functor<BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(last) )
```

<a id="sym-1624315"></a>

## boost::bimaps::container_adaptor::list_adaptor::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_adaptor.hpp, строка 118 · function

```
void boost::bimaps::container_adaptor::list_adaptor::remove(BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::value_type>::param_type value)
```

AST с фрагментами · строки 118–127

```
124 Вызывает this->base().remove( this->template functor<BOOST_DEDUCED_TYPENAME base_::value_to_base>()(value) )
```

<a id="sym-1624316"></a>

## boost::bimaps::container_adaptor::list_adaptor::remove_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_adaptor.hpp, строка 130 · function

```
void boost::bimaps::container_adaptor::list_adaptor::remove_if(Predicate pred)
```

AST с фрагментами · строки 130–141

```
132 Вызывает this->base().remove_if( ::boost::bimaps::container_adaptor::detail::unary_check_adaptor < Predicate, BOOST_DEDUCED_TYPENAME Base::value_type, BOOST_DEDUCED_TYPENAME base_::value_from_base >( pred, this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>() ) )
```

<a id="sym-1624317"></a>

## boost::bimaps::container_adaptor::list_adaptor::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_adaptor.hpp, строка 143 · function

```
void boost::bimaps::container_adaptor::list_adaptor::unique()
```

AST с фрагментами · строки 143–157

```
145 Вызывает this->base().unique( ::boost::bimaps::container_adaptor::detail::comparison_adaptor < std::equal_to<BOOST_DEDUCED_TYPENAME base_::value_type>, BOOST_DEDUCED_TYPENAME Base::value_type, BOOST_DEDUCED_TYPENAME base_::value_from_base >( std::equal_to<BOOST_DEDUCED_TYPENAME base_::value_type>(), this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>() ) )
```

<a id="sym-1624318"></a>

## boost::bimaps::container_adaptor::list_adaptor::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_adaptor.hpp, строка 160 · function

```
void boost::bimaps::container_adaptor::list_adaptor::unique(BinaryPredicate binary_pred)
```

AST с фрагментами · строки 160–172

```
162 Вызывает this->base().unique( ::boost::bimaps::container_adaptor::detail::comparison_adaptor < BinaryPredicate, BOOST_DEDUCED_TYPENAME Base::value_type, BOOST_DEDUCED_TYPENAME base_::value_from_base >( binary_pred, this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>() ) )
```

<a id="sym-1624319"></a>

## boost::bimaps::container_adaptor::list_adaptor::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_adaptor.hpp, строка 174 · function

```
void boost::bimaps::container_adaptor::list_adaptor::merge(list_adaptor & x)
```

AST с фрагментами · строки 174–188

```
176 Вызывает this->base().merge(x.base(), ::boost::bimaps::container_adaptor::detail::comparison_adaptor < std::less<BOOST_DEDUCED_TYPENAME base_::value_type>, BOOST_DEDUCED_TYPENAME Base::value_type, BOOST_DEDUCED_TYPENAME base_::value_from_base >( std::less<BOOST_DEDUCED_TYPENAME base_::value_type>(), this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>() ) )
```

<a id="sym-1624320"></a>

## boost::bimaps::container_adaptor::list_adaptor::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_adaptor.hpp, строка 191 · function

```
void boost::bimaps::container_adaptor::list_adaptor::merge(list_adaptor & x,Compare comp)
```

AST с фрагментами · строки 191–202

```
193 Вызывает this->base().merge(x.base(), ::boost::bimaps::container_adaptor::detail::comparison_adaptor < Compare, BOOST_DEDUCED_TYPENAME Base::value_type, BOOST_DEDUCED_TYPENAME base_::value_from_base >( comp, this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>() ) )
```

<a id="sym-1624321"></a>

## boost::bimaps::container_adaptor::list_adaptor::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_adaptor.hpp, строка 204 · function

```
void boost::bimaps::container_adaptor::list_adaptor::sort()
```

AST с фрагментами · строки 204–218

```
206 Вызывает this->base().sort( ::boost::bimaps::container_adaptor::detail::comparison_adaptor < std::less<BOOST_DEDUCED_TYPENAME base_::value_type>, BOOST_DEDUCED_TYPENAME Base::value_type, BOOST_DEDUCED_TYPENAME base_::value_from_base >( std::less<BOOST_DEDUCED_TYPENAME base_::value_type>(), this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>() ) )
```

<a id="sym-1624322"></a>

## boost::bimaps::container_adaptor::list_adaptor::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_adaptor.hpp, строка 221 · function

```
void boost::bimaps::container_adaptor::list_adaptor::sort(Compare comp)
```

AST с фрагментами · строки 221–232

```
223 Вызывает this->base().sort( ::boost::bimaps::container_adaptor::detail::comparison_adaptor < Compare, BOOST_DEDUCED_TYPENAME Base::value_type, BOOST_DEDUCED_TYPENAME base_::value_from_base >( comp, this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>() ) )
```

<a id="sym-1624323"></a>

## boost::bimaps::container_adaptor::list_adaptor::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_adaptor.hpp, строка 234 · function

```
void boost::bimaps::container_adaptor::list_adaptor::reverse()
```

AST · строки 234–237

```
236 Вызывает this->base().reverse()
```

<a id="sym-1624324"></a>

## boost::bimaps::container_adaptor::list_map_adaptor::list_map_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_map_adaptor.hpp, строка 156 · function

```
boost::bimaps::container_adaptor::list_map_adaptor::list_map_adaptor(Base & c)
```

AST · строки 156–157

```
156 Инициализирует — : base_(c)
157 Пустое тело функции.
```

<a id="sym-1624325"></a>

## boost::bimaps::container_adaptor::list_map_adaptor::remove_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_map_adaptor.hpp, строка 171 · function

```
void boost::bimaps::container_adaptor::list_map_adaptor::remove_if(Predicate pred)
```

AST с фрагментами · строки 171–182

```
173 Вызывает this->base().remove_if( ::boost::bimaps::container_adaptor::detail::unary_check_adaptor < Predicate, BOOST_DEDUCED_TYPENAME Base::value_type, key_from_base_value >( pred, this->template functor<key_from_base_value>() ) )
```

<a id="sym-1624326"></a>

## boost::bimaps::container_adaptor::list_map_adaptor::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_map_adaptor.hpp, строка 184 · function

```
void boost::bimaps::container_adaptor::list_map_adaptor::unique()
```

AST с фрагментами · строки 184–198

```
186 Вызывает this->base().unique( ::boost::bimaps::container_adaptor::detail::comparison_adaptor < std::equal_to<key_type>, BOOST_DEDUCED_TYPENAME Base::value_type, key_from_base_value >( std::equal_to<key_type>(), this->template functor<key_from_base_value>() ) )
```

<a id="sym-1624327"></a>

## boost::bimaps::container_adaptor::list_map_adaptor::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_map_adaptor.hpp, строка 201 · function

```
void boost::bimaps::container_adaptor::list_map_adaptor::unique(BinaryPredicate binary_pred)
```

AST с фрагментами · строки 201–212

```
203 Вызывает this->base().unique( ::boost::bimaps::container_adaptor::detail::comparison_adaptor < BinaryPredicate, BOOST_DEDUCED_TYPENAME Base::value_type, key_from_base_value >( binary_pred, this->template functor<key_from_base_value>() ) )
```

<a id="sym-1624328"></a>

## boost::bimaps::container_adaptor::list_map_adaptor::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_map_adaptor.hpp, строка 214 · function

```
void boost::bimaps::container_adaptor::list_map_adaptor::merge(list_map_adaptor & x)
```

AST с фрагментами · строки 214–228

```
216 Вызывает this->base().merge(x.base(), ::boost::bimaps::container_adaptor::detail::comparison_adaptor < std::less<key_type>, BOOST_DEDUCED_TYPENAME Base::value_type, key_from_base_value >( std::less<key_type>(), this->template functor<key_from_base_value>() ) )
```

<a id="sym-1624329"></a>

## boost::bimaps::container_adaptor::list_map_adaptor::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_map_adaptor.hpp, строка 231 · function

```
void boost::bimaps::container_adaptor::list_map_adaptor::merge(list_map_adaptor & x,Compare comp)
```

AST с фрагментами · строки 231–242

```
233 Вызывает this->base().merge(x.base(), ::boost::bimaps::container_adaptor::detail::comparison_adaptor < Compare, BOOST_DEDUCED_TYPENAME Base::value_type, key_from_base_value >( comp, this->template functor<key_from_base_value>() ) )
```

<a id="sym-1624330"></a>

## boost::bimaps::container_adaptor::list_map_adaptor::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_map_adaptor.hpp, строка 244 · function

```
void boost::bimaps::container_adaptor::list_map_adaptor::sort()
```

AST с фрагментами · строки 244–258

```
246 Вызывает this->base().sort( ::boost::bimaps::container_adaptor::detail::comparison_adaptor < std::less<key_type>, BOOST_DEDUCED_TYPENAME Base::value_type, key_from_base_value >( std::less<key_type>(), this->template functor<key_from_base_value>() ) )
```

<a id="sym-1624331"></a>

## boost::bimaps::container_adaptor::list_map_adaptor::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/list_map_adaptor.hpp, строка 261 · function

```
void boost::bimaps::container_adaptor::list_map_adaptor::sort(Compare comp)
```

AST с фрагментами · строки 261–272

```
263 Вызывает this->base().sort( ::boost::bimaps::container_adaptor::detail::comparison_adaptor < Compare, BOOST_DEDUCED_TYPENAME Base::value_type, key_from_base_value >( comp, this->template functor<key_from_base_value>() ) )
```

<a id="sym-1624332"></a>

## boost::bimaps::container_adaptor::map_adaptor::map_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/map_adaptor.hpp, строка 91 · function

```
boost::bimaps::container_adaptor::map_adaptor::map_adaptor(Base & c)
```

AST · строки 91–92

```
91 Инициализирует — : base_(c)
92 Пустое тело функции.
```

<a id="sym-1624333"></a>

## boost::bimaps::container_adaptor::map_adaptor::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/map_adaptor.hpp, строка 103 · function

```
data_type & boost::bimaps::container_adaptor::map_adaptor::operator [](const CompatibleKey & k)
```

Границы Ctags с фрагментами · строки 103–107

```
105 Возвращает this->base() [this->template functor<BOOST_DEDUCED_TYPENAME base_::key_to_base>()(k)]
```

<a id="sym-1624334"></a>

## boost::bimaps::container_adaptor::map_adaptor::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/map_adaptor.hpp, строка 110 · function

```
data_type & boost::bimaps::container_adaptor::map_adaptor::at(const CompatibleKey & k)
```

Границы Ctags с фрагментами · строки 110–114

```
112 Возвращает this->base(). at(this->template functor<BOOST_DEDUCED_TYPENAME base_::key_to_base>()(k))
```

<a id="sym-1624335"></a>

## boost::bimaps::container_adaptor::map_adaptor::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/map_adaptor.hpp, строка 117 · function

```
const data_type & boost::bimaps::container_adaptor::map_adaptor::at(const CompatibleKey & k) const
```

Границы Ctags с фрагментами · строки 117–121

```
119 Возвращает this->base(). at(this->template functor<BOOST_DEDUCED_TYPENAME base_::key_to_base>()(k))
```

<a id="sym-1624336"></a>

## boost::bimaps::container_adaptor::multimap_adaptor::multimap_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/multimap_adaptor.hpp, строка 90 · function

```
boost::bimaps::container_adaptor::multimap_adaptor::multimap_adaptor(Base & c)
```

AST · строки 90–91

```
90 Инициализирует — : base_(c)
91 Пустое тело функции.
```

<a id="sym-1624337"></a>

## boost::bimaps::container_adaptor::multiset_adaptor::multiset_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/multiset_adaptor.hpp, строка 84 · function

```
boost::bimaps::container_adaptor::multiset_adaptor::multiset_adaptor(Base & c)
```

AST · строки 84–85

```
84 Инициализирует — : base_(c)
85 Пустое тело функции.
```

<a id="sym-1624338"></a>

## boost::bimaps::container_adaptor::ordered_associative_container_adaptor::ordered_associative_container_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/ordered_associative_container_adaptor.hpp, строка 188 · function

```
boost::bimaps::container_adaptor::ordered_associative_container_adaptor::ordered_associative_container_adaptor(Base & c)
```

AST · строки 188–189

```
189 Инициализирует — : base_(c)
189 Пустое тело функции.
```

<a id="sym-1624339"></a>

## boost::bimaps::container_adaptor::ordered_associative_container_adaptor::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/ordered_associative_container_adaptor.hpp, строка 200 · function

```
reverse_iterator boost::bimaps::container_adaptor::ordered_associative_container_adaptor::rbegin()
```

AST · строки 200–206

```
202 Возвращает this->template functor< reverse_iterator_from_base >() ( this->base().rbegin() )
```

<a id="sym-1624340"></a>

## boost::bimaps::container_adaptor::ordered_associative_container_adaptor::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/ordered_associative_container_adaptor.hpp, строка 208 · function

```
reverse_iterator boost::bimaps::container_adaptor::ordered_associative_container_adaptor::rend()
```

AST · строки 208–213

```
210 Возвращает this->template functor< reverse_iterator_from_base >() ( this->base().rend() )
```

<a id="sym-1624341"></a>

## boost::bimaps::container_adaptor::ordered_associative_container_adaptor::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/ordered_associative_container_adaptor.hpp, строка 215 · function

```
const_reverse_iterator boost::bimaps::container_adaptor::ordered_associative_container_adaptor::rbegin() const
```

AST · строки 215–220

```
217 Возвращает this->template functor< reverse_iterator_from_base >() ( this->base().rbegin() )
```

<a id="sym-1624342"></a>

## boost::bimaps::container_adaptor::ordered_associative_container_adaptor::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/ordered_associative_container_adaptor.hpp, строка 222 · function

```
const_reverse_iterator boost::bimaps::container_adaptor::ordered_associative_container_adaptor::rend() const
```

AST · строки 222–227

```
224 Возвращает this->template functor< reverse_iterator_from_base >() ( this->base().rend() )
```

<a id="sym-1624343"></a>

## boost::bimaps::container_adaptor::ordered_associative_container_adaptor::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/ordered_associative_container_adaptor.hpp, строка 229 · function

```
key_compare boost::bimaps::container_adaptor::ordered_associative_container_adaptor::key_comp() const
```

AST с фрагментами · строки 229–237

```
231 Операция — typedef BOOST_DEDUCED_TYPENAME base_::key_to_base key_to_base_;
233 Возвращает key_compare( this->base().key_comp(), this->template functor<key_to_base_>() )
```

<a id="sym-1624344"></a>

## boost::bimaps::container_adaptor::ordered_associative_container_adaptor::value_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/ordered_associative_container_adaptor.hpp, строка 239 · function

```
value_compare boost::bimaps::container_adaptor::ordered_associative_container_adaptor::value_comp() const
```

AST с фрагментами · строки 239–247

```
241 Операция — typedef BOOST_DEDUCED_TYPENAME base_::value_to_base value_to_base_;
243 Возвращает value_compare( this->base().value_comp(), this->template functor<value_to_base_>() )
```

<a id="sym-1624345"></a>

## boost::bimaps::container_adaptor::ordered_associative_container_adaptor::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/ordered_associative_container_adaptor.hpp, строка 250 · function

```
BOOST_DEDUCED_TYPENAME base_::iterator boost::bimaps::container_adaptor::ordered_associative_container_adaptor::lower_bound(const CompatibleKey & k)
```

Границы Ctags с фрагментами · строки 250–258

```
252 Возвращает this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_from_base>()( this->base().lower_bound( this->template functor<BOOST_DEDUCED_TYPENAME base_::key_to_base>()(k) ) )
```

<a id="sym-1624346"></a>

## boost::bimaps::container_adaptor::ordered_associative_container_adaptor::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/ordered_associative_container_adaptor.hpp, строка 261 · function

```
BOOST_DEDUCED_TYPENAME base_::const_iterator boost::bimaps::container_adaptor::ordered_associative_container_adaptor::lower_bound(const CompatibleKey & k) const
```

Границы Ctags с фрагментами · строки 261–269

```
263 Возвращает this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_from_base>()( this->base().lower_bound( this->template functor<BOOST_DEDUCED_TYPENAME base_::key_to_base>()(k) ) )
```

<a id="sym-1624347"></a>

## boost::bimaps::container_adaptor::ordered_associative_container_adaptor::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/ordered_associative_container_adaptor.hpp, строка 272 · function

```
BOOST_DEDUCED_TYPENAME base_::iterator boost::bimaps::container_adaptor::ordered_associative_container_adaptor::upper_bound(const CompatibleKey & k)
```

Границы Ctags с фрагментами · строки 272–280

```
274 Возвращает this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_from_base>()( this->base().upper_bound( this->template functor<BOOST_DEDUCED_TYPENAME base_::key_to_base>()(k) ) )
```

<a id="sym-1624348"></a>

## boost::bimaps::container_adaptor::ordered_associative_container_adaptor::upper_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/ordered_associative_container_adaptor.hpp, строка 283 · function

```
BOOST_DEDUCED_TYPENAME base_::const_iterator boost::bimaps::container_adaptor::ordered_associative_container_adaptor::upper_bound(const CompatibleKey & k) const
```

Границы Ctags с фрагментами · строки 283–291

```
285 Возвращает this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_from_base>()( this->base().upper_bound( this->template functor<BOOST_DEDUCED_TYPENAME base_::key_to_base>()(k) ) )
```

<a id="sym-1624349"></a>

## boost::bimaps::container_adaptor::ordered_associative_container_adaptor::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/ordered_associative_container_adaptor.hpp, строка 295 · function

```
bool boost::bimaps::container_adaptor::ordered_associative_container_adaptor::operator ==(const ordered_associative_container_adaptor & c) const
```

AST · строки 295–298

```
297 Возвращает ( this->base() == c.base() )
```

<a id="sym-1624350"></a>

## boost::bimaps::container_adaptor::ordered_associative_container_adaptor::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/ordered_associative_container_adaptor.hpp, строка 300 · function

```
bool boost::bimaps::container_adaptor::ordered_associative_container_adaptor::operator <(const ordered_associative_container_adaptor & c) const
```

AST · строки 300–303

```
302 Возвращает ( this->base() < c.base() )
```

<a id="sym-1624351"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::sequence_container_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 172 · function

```
boost::bimaps::container_adaptor::sequence_container_adaptor::sequence_container_adaptor(Base & c)
```

AST · строки 172–173

```
173 Инициализирует — : base_(c)
173 Пустое тело функции.
```

<a id="sym-1624352"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 184 · function

```
reverse_iterator boost::bimaps::container_adaptor::sequence_container_adaptor::rbegin()
```

AST · строки 184–190

```
186 Возвращает this->template functor< reverse_iterator_from_base >() ( this->base().rbegin() )
```

<a id="sym-1624353"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 192 · function

```
reverse_iterator boost::bimaps::container_adaptor::sequence_container_adaptor::rend()
```

AST · строки 192–197

```
194 Возвращает this->template functor< reverse_iterator_from_base >() ( this->base().rend() )
```

<a id="sym-1624354"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 199 · function

```
const_reverse_iterator boost::bimaps::container_adaptor::sequence_container_adaptor::rbegin() const
```

AST · строки 199–204

```
201 Возвращает this->template functor< reverse_iterator_from_base >() ( this->base().rbegin() )
```

<a id="sym-1624355"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 206 · function

```
const_reverse_iterator boost::bimaps::container_adaptor::sequence_container_adaptor::rend() const
```

AST · строки 206–211

```
208 Возвращает this->template functor< reverse_iterator_from_base >() ( this->base().rend() )
```

<a id="sym-1624356"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 213 · function

```
void boost::bimaps::container_adaptor::sequence_container_adaptor::resize(BOOST_DEDUCED_TYPENAME base_::size_type n,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::value_type>::param_type x=BOOST_DEDUCED_TYPENAME base_::value_type ())
```

AST с фрагментами · строки 213–221

```
218 Вызывает this->base().resize(n, this->template functor<BOOST_DEDUCED_TYPENAME base_::value_to_base>()(x) )
```

<a id="sym-1624357"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 223 · function

```
BOOST_DEDUCED_TYPENAME base_::reference boost::bimaps::container_adaptor::sequence_container_adaptor::front()
```

Границы Ctags с фрагментами · строки 223–230

```
225 Возвращает this->template functor< BOOST_DEDUCED_TYPENAME base_::value_from_base>() ( this->base().front() )
```

<a id="sym-1624358"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 232 · function

```
BOOST_DEDUCED_TYPENAME base_::reference boost::bimaps::container_adaptor::sequence_container_adaptor::back()
```

Границы Ctags с фрагментами · строки 232–239

```
234 Возвращает this->template functor< BOOST_DEDUCED_TYPENAME base_::value_from_base>() ( this->base().back() )
```

<a id="sym-1624359"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 241 · function

```
BOOST_DEDUCED_TYPENAME base_::const_reference boost::bimaps::container_adaptor::sequence_container_adaptor::front() const
```

Границы Ctags с фрагментами · строки 241–248

```
243 Возвращает this->template functor< BOOST_DEDUCED_TYPENAME base_::value_from_base>() ( this->base().front() )
```

<a id="sym-1624360"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 250 · function

```
BOOST_DEDUCED_TYPENAME base_::const_reference boost::bimaps::container_adaptor::sequence_container_adaptor::back() const
```

Границы Ctags с фрагментами · строки 250–257

```
252 Возвращает this->template functor< BOOST_DEDUCED_TYPENAME base_::value_from_base>() ( this->base().back() )
```

<a id="sym-1624361"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 259 · function

```
void boost::bimaps::container_adaptor::sequence_container_adaptor::push_front(BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::value_type>::param_type x)
```

AST с фрагментами · строки 259–265

```
263 Вызывает this->base().push_front( this->template functor<BOOST_DEDUCED_TYPENAME base_::value_to_base>()(x))
```

<a id="sym-1624362"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::pop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 267 · function

```
void boost::bimaps::container_adaptor::sequence_container_adaptor::pop_front()
```

AST · строки 267–270

```
269 Вызывает this->base().pop_front()
```

<a id="sym-1624363"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 272 · function

```
void boost::bimaps::container_adaptor::sequence_container_adaptor::push_back(BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::value_type>::param_type x)
```

AST с фрагментами · строки 272–278

```
276 Вызывает this->base().push_back( this->template functor<BOOST_DEDUCED_TYPENAME base_::value_to_base>()(x))
```

<a id="sym-1624364"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 280 · function

```
void boost::bimaps::container_adaptor::sequence_container_adaptor::pop_back()
```

AST · строки 280–283

```
282 Вызывает this->base().pop_back()
```

<a id="sym-1624365"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 286 · function

```
std::pair<BOOST_DEDUCED_TYPENAME base_::iterator,bool> boost::bimaps::container_adaptor::sequence_container_adaptor::insert(BOOST_DEDUCED_TYPENAME base_::iterator position,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::value_type>::param_type x)
```

AST с фрагментами · строки 286–304

```
290 Объявляет — std::pair< BOOST_DEDUCED_TYPENAME Base::iterator, bool > r( this->base().insert( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(position), this->template functor< BOOST_DEDUCED_TYPENAME base_::value_to_base >()(x) ) );
299 Возвращает std::pair<BOOST_DEDUCED_TYPENAME base_::iterator, bool>( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_from_base>()(r.first), r.second )
```

<a id="sym-1624366"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 306 · function

```
void boost::bimaps::container_adaptor::sequence_container_adaptor::insert(BOOST_DEDUCED_TYPENAME base_::iterator position,BOOST_DEDUCED_TYPENAME base_::size_type m,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::value_type>::param_type x)
```

AST с фрагментами · строки 306–317

```
311 Вызывает this->base().insert( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(position), m, this->template functor<BOOST_DEDUCED_TYPENAME base_::value_to_base >()(x) )
```

<a id="sym-1624367"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 320 · function

```
void boost::bimaps::container_adaptor::sequence_container_adaptor::insert(BOOST_DEDUCED_TYPENAME base_::iterator position,InputIterator first,InputIterator last)
```

AST с фрагментами · строки 320–336

```
327 Цикл — for( ; first != last ; ++first )
329   Вызывает this->base().insert( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()( position ), this->template functor< BOOST_DEDUCED_TYPENAME base_::value_to_base >()( *first ) )
```

<a id="sym-1624368"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 340 · function

```
bool boost::bimaps::container_adaptor::sequence_container_adaptor::operator ==(const sequence_container_adaptor & c) const
```

AST · строки 340–343

```
342 Возвращает ( this->base() == c.base() )
```

<a id="sym-1624369"></a>

## boost::bimaps::container_adaptor::sequence_container_adaptor::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/sequence_container_adaptor.hpp, строка 345 · function

```
bool boost::bimaps::container_adaptor::sequence_container_adaptor::operator <(const sequence_container_adaptor & c) const
```

AST · строки 345–348

```
347 Возвращает ( this->base() < c.base() )
```

<a id="sym-1624370"></a>

## boost::bimaps::container_adaptor::set_adaptor::set_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/set_adaptor.hpp, строка 83 · function

```
boost::bimaps::container_adaptor::set_adaptor::set_adaptor(Base & c)
```

AST · строки 83–84

```
83 Инициализирует — : base_(c)
84 Пустое тело функции.
```

<a id="sym-1624371"></a>

## boost::bimaps::container_adaptor::support::iterator_facade_to_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/support/iterator_facade_converters.hpp, строка 41 · function

```
BOOST_DEDUCED_TYPENAME Iterator::base_type boost::bimaps::container_adaptor::support::iterator_facade_to_base::operator ()(Iterator iter) const
```

Возвращает результат iter.base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 41–44

```
43 Возвращает iter.base()
```

<a id="sym-1624372"></a>

## boost::bimaps::container_adaptor::support::iterator_facade_to_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/support/iterator_facade_converters.hpp, строка 46 · function

```
BOOST_DEDUCED_TYPENAME ConstIterator::base_type boost::bimaps::container_adaptor::support::iterator_facade_to_base::operator ()(ConstIterator iter) const
```

Возвращает результат iter.base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 46–49

```
48 Возвращает iter.base()
```

<a id="sym-1624373"></a>

## boost::bimaps::container_adaptor::support::iterator_facade_to_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/support/iterator_facade_converters.hpp, строка 60 · function

```
BOOST_DEDUCED_TYPENAME Iterator::base_type boost::bimaps::container_adaptor::support::iterator_facade_to_base::operator ()(Iterator iter) const
```

Возвращает результат iter.base без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 60–63

```
62 Возвращает iter.base()
```

<a id="sym-1624374"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::unordered_associative_container_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 172 · function

```
boost::bimaps::container_adaptor::unordered_associative_container_adaptor::unordered_associative_container_adaptor(Base & c)
```

AST · строки 172–173

```
173 Инициализирует — : base_(c)
173 Пустое тело функции.
```

<a id="sym-1624375"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 187 · function

```
BOOST_DEDUCED_TYPENAME base_::size_type boost::bimaps::container_adaptor::unordered_associative_container_adaptor::bucket_count() const
```

Границы Ctags · строки 187–190

```
189 Возвращает this->base().bucket_count()
```

<a id="sym-1624376"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::max_bucket_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 192 · function

```
BOOST_DEDUCED_TYPENAME base_::size_type boost::bimaps::container_adaptor::unordered_associative_container_adaptor::max_bucket_count() const
```

Границы Ctags · строки 192–195

```
194 Возвращает this->base().max_bucket_count()
```

<a id="sym-1624377"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::bucket_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 197 · function

```
BOOST_DEDUCED_TYPENAME base_::size_type boost::bimaps::container_adaptor::unordered_associative_container_adaptor::bucket_size(BOOST_DEDUCED_TYPENAME base_::size_type n) const
```

Границы Ctags · строки 197–201

```
200 Возвращает this->base().bucket_size(n)
```

<a id="sym-1624378"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::bucket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 204 · function

```
BOOST_DEDUCED_TYPENAME base_::size_type boost::bimaps::container_adaptor::unordered_associative_container_adaptor::bucket(const CompatibleKey & k) const
```

Границы Ctags с фрагментами · строки 204–211

```
207 Операция — typedef BOOST_DEDUCED_TYPENAME base_::key_to_base key_to_base;
208 Возвращает this->base().bucket( this->template functor<key_to_base>()(k) )
```

<a id="sym-1624379"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 213 · function

```
local_iterator boost::bimaps::container_adaptor::unordered_associative_container_adaptor::begin(BOOST_DEDUCED_TYPENAME base_::size_type n)
```

AST · строки 213–218

```
215 Возвращает this->template functor< local_iterator_from_base >() ( this->base().begin(n) )
```

<a id="sym-1624380"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 220 · function

```
const_local_iterator boost::bimaps::container_adaptor::unordered_associative_container_adaptor::begin(BOOST_DEDUCED_TYPENAME base_::size_type n) const
```

AST · строки 220–225

```
222 Возвращает this->template functor< local_iterator_from_base >() ( this->base().begin(n) )
```

<a id="sym-1624381"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 227 · function

```
local_iterator boost::bimaps::container_adaptor::unordered_associative_container_adaptor::end(BOOST_DEDUCED_TYPENAME base_::size_type n)
```

AST · строки 227–232

```
229 Возвращает this->template functor< local_iterator_from_base >() ( this->base().end(n) )
```

<a id="sym-1624382"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 234 · function

```
const_local_iterator boost::bimaps::container_adaptor::unordered_associative_container_adaptor::end(BOOST_DEDUCED_TYPENAME base_::size_type n) const
```

AST · строки 234–239

```
236 Возвращает this->template functor< local_iterator_from_base >() ( this->base().end(n) )
```

<a id="sym-1624383"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 243 · function

```
float boost::bimaps::container_adaptor::unordered_associative_container_adaptor::load_factor() const
```

AST · строки 243–246

```
245 Возвращает this->base().load_factor()
```

<a id="sym-1624384"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 248 · function

```
float boost::bimaps::container_adaptor::unordered_associative_container_adaptor::max_load_factor() const
```

AST · строки 248–251

```
250 Возвращает this->base().max_load_factor()
```

<a id="sym-1624385"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::max_load_factor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 253 · function

```
void boost::bimaps::container_adaptor::unordered_associative_container_adaptor::max_load_factor(float z)
```

AST · строки 253–256

```
255 Возвращает this->base().max_load_factor(z)
```

<a id="sym-1624386"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::rehash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 258 · function

```
void boost::bimaps::container_adaptor::unordered_associative_container_adaptor::rehash(BOOST_DEDUCED_TYPENAME base_::size_type n)
```

AST · строки 258–261

```
260 Возвращает this->base().rehash(n)
```

<a id="sym-1624387"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 265 · function

```
BOOST_DEDUCED_TYPENAME base_::iterator boost::bimaps::container_adaptor::unordered_associative_container_adaptor::begin()
```

Возвращает результат base_::container_adaptor_::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 265–268

```
267 Возвращает base_::container_adaptor_::begin()
```

<a id="sym-1624388"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 270 · function

```
BOOST_DEDUCED_TYPENAME base_::iterator boost::bimaps::container_adaptor::unordered_associative_container_adaptor::end()
```

Возвращает результат base_::container_adaptor_::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 270–273

```
272 Возвращает base_::container_adaptor_::end()
```

<a id="sym-1624389"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 275 · function

```
BOOST_DEDUCED_TYPENAME base_::const_iterator boost::bimaps::container_adaptor::unordered_associative_container_adaptor::begin() const
```

Возвращает результат base_::container_adaptor_::begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 275–278

```
277 Возвращает base_::container_adaptor_::begin()
```

<a id="sym-1624390"></a>

## boost::bimaps::container_adaptor::unordered_associative_container_adaptor::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_associative_container_adaptor.hpp, строка 280 · function

```
BOOST_DEDUCED_TYPENAME base_::const_iterator boost::bimaps::container_adaptor::unordered_associative_container_adaptor::end() const
```

Возвращает результат base_::container_adaptor_::end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 280–283

```
282 Возвращает base_::container_adaptor_::end()
```

<a id="sym-1624391"></a>

## boost::bimaps::container_adaptor::unordered_map_adaptor::unordered_map_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_map_adaptor.hpp, строка 91 · function

```
boost::bimaps::container_adaptor::unordered_map_adaptor::unordered_map_adaptor(Base & c)
```

AST · строки 91–92

```
91 Инициализирует — : base_(c)
92 Пустое тело функции.
```

<a id="sym-1624392"></a>

## boost::bimaps::container_adaptor::unordered_map_adaptor::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_map_adaptor.hpp, строка 103 · function

```
data_type & boost::bimaps::container_adaptor::unordered_map_adaptor::operator [](const CompatibleKey & k)
```

Границы Ctags с фрагментами · строки 103–107

```
105 Возвращает this->base() [this->template functor<BOOST_DEDUCED_TYPENAME base_::key_to_base>()(k)]
```

<a id="sym-1624393"></a>

## boost::bimaps::container_adaptor::unordered_map_adaptor::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_map_adaptor.hpp, строка 110 · function

```
data_type & boost::bimaps::container_adaptor::unordered_map_adaptor::at(const CompatibleKey & k)
```

Границы Ctags с фрагментами · строки 110–114

```
112 Возвращает this->base(). at(this->template functor<BOOST_DEDUCED_TYPENAME base_::key_to_base>()(k))
```

<a id="sym-1624394"></a>

## boost::bimaps::container_adaptor::unordered_map_adaptor::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_map_adaptor.hpp, строка 117 · function

```
const data_type & boost::bimaps::container_adaptor::unordered_map_adaptor::at(const CompatibleKey & k) const
```

Границы Ctags с фрагментами · строки 117–121

```
119 Возвращает this->base(). at(this->template functor<BOOST_DEDUCED_TYPENAME base_::key_to_base>()(k))
```

<a id="sym-1624395"></a>

## boost::bimaps::container_adaptor::unordered_multimap_adaptor::unordered_multimap_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_multimap_adaptor.hpp, строка 90 · function

```
boost::bimaps::container_adaptor::unordered_multimap_adaptor::unordered_multimap_adaptor(Base & c)
```

AST · строки 90–91

```
90 Инициализирует — : base_(c)
91 Пустое тело функции.
```

<a id="sym-1624396"></a>

## boost::bimaps::container_adaptor::unordered_multiset_adaptor::unordered_multiset_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_multiset_adaptor.hpp, строка 83 · function

```
boost::bimaps::container_adaptor::unordered_multiset_adaptor::unordered_multiset_adaptor(Base & c)
```

AST · строки 83–84

```
83 Инициализирует — : base_(c)
84 Пустое тело функции.
```

<a id="sym-1624397"></a>

## boost::bimaps::container_adaptor::unordered_set_adaptor::unordered_set_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/unordered_set_adaptor.hpp, строка 82 · function

```
boost::bimaps::container_adaptor::unordered_set_adaptor::unordered_set_adaptor(Base & c)
```

AST · строки 82–83

```
82 Инициализирует — : base_(c)
83 Пустое тело функции.
```

<a id="sym-1624398"></a>

## boost::bimaps::container_adaptor::vector_adaptor::vector_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/vector_adaptor.hpp, строка 76 · function

```
boost::bimaps::container_adaptor::vector_adaptor::vector_adaptor()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-1624399"></a>

## boost::bimaps::container_adaptor::vector_adaptor::vector_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/vector_adaptor.hpp, строка 78 · function

```
boost::bimaps::container_adaptor::vector_adaptor::vector_adaptor(Base & c)
```

AST · строки 78–79

```
78 Инициализирует — : base_(c)
79 Пустое тело функции.
```

<a id="sym-1624400"></a>

## boost::bimaps::container_adaptor::vector_adaptor::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/vector_adaptor.hpp, строка 89 · function

```
BOOST_DEDUCED_TYPENAME base_::size_type boost::bimaps::container_adaptor::vector_adaptor::capacity() const
```

Границы Ctags · строки 89–92

```
91 Возвращает this->base().capacity()
```

<a id="sym-1624401"></a>

## boost::bimaps::container_adaptor::vector_adaptor::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/vector_adaptor.hpp, строка 94 · function

```
void boost::bimaps::container_adaptor::vector_adaptor::reserve(BOOST_DEDUCED_TYPENAME base_::size_type m)
```

AST · строки 94–97

```
96 Вызывает this->base().resize(m)
```

<a id="sym-1624402"></a>

## boost::bimaps::container_adaptor::vector_adaptor::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/vector_adaptor.hpp, строка 99 · function

```
void boost::bimaps::container_adaptor::vector_adaptor::resize(BOOST_DEDUCED_TYPENAME base_::size_type n,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::value_type>::param_type x=BOOST_DEDUCED_TYPENAME base_::value_type ())
```

AST с фрагментами · строки 99–107

```
104 Вызывает this->base().resize(n, this->template functor<BOOST_DEDUCED_TYPENAME base_::value_to_base>()(x) )
```

<a id="sym-1624403"></a>

## boost::bimaps::container_adaptor::vector_adaptor::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/vector_adaptor.hpp, строка 110 · function

```
BOOST_DEDUCED_TYPENAME base_::const_reference boost::bimaps::container_adaptor::vector_adaptor::operator [](BOOST_DEDUCED_TYPENAME base_::size_type n) const
```

AST с фрагментами · строки 110–115

```
112 Возвращает this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>()( this->base().operator[](n) )
```

<a id="sym-1624404"></a>

## boost::bimaps::container_adaptor::vector_adaptor::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/vector_adaptor.hpp, строка 118 · function

```
BOOST_DEDUCED_TYPENAME base_::const_reference boost::bimaps::container_adaptor::vector_adaptor::at(BOOST_DEDUCED_TYPENAME base_::size_type n) const
```

AST с фрагментами · строки 118–123

```
120 Возвращает this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>()( this->base().at(n) )
```

<a id="sym-1624405"></a>

## boost::bimaps::container_adaptor::vector_adaptor::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/vector_adaptor.hpp, строка 126 · function

```
BOOST_DEDUCED_TYPENAME base_::reference boost::bimaps::container_adaptor::vector_adaptor::operator [](BOOST_DEDUCED_TYPENAME base_::size_type n)
```

AST с фрагментами · строки 126–131

```
128 Возвращает this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>()( this->base().operator[](n) )
```

<a id="sym-1624406"></a>

## boost::bimaps::container_adaptor::vector_adaptor::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/vector_adaptor.hpp, строка 134 · function

```
BOOST_DEDUCED_TYPENAME base_::reference boost::bimaps::container_adaptor::vector_adaptor::at(BOOST_DEDUCED_TYPENAME base_::size_type n)
```

AST с фрагментами · строки 134–139

```
136 Возвращает this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>()( this->base().at(n) )
```

<a id="sym-1624407"></a>

## boost::bimaps::container_adaptor::vector_map_adaptor::vector_map_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/vector_map_adaptor.hpp, строка 86 · function

```
boost::bimaps::container_adaptor::vector_map_adaptor::vector_map_adaptor()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1624408"></a>

## boost::bimaps::container_adaptor::vector_map_adaptor::vector_map_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/container_adaptor/vector_map_adaptor.hpp, строка 88 · function

```
boost::bimaps::container_adaptor::vector_map_adaptor::vector_map_adaptor(Base & c)
```

AST · строки 88–89

```
88 Инициализирует — : base_(c)
89 Пустое тело функции.
```

<a id="sym-1624409"></a>

## boost::bimaps::detail::map_view_base::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 122 · function

```
bool boost::bimaps::detail::map_view_base::replace(iterator_ position,const value_type_ & x)
```

AST · строки 122–128

```
124 Возвращает derived().base().replace( derived().template functor<iterator_to_base_>()(position), derived().template functor<value_to_base_>()(x) )
```

<a id="sym-1624410"></a>

## boost::bimaps::detail::map_view_base::replace_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 131 · function

```
bool boost::bimaps::detail::map_view_base::replace_key(iterator_ position,const CompatibleKey & k)
```

AST · строки 131–140

```
133 Возвращает derived().base().replace( derived().template functor<iterator_to_base_>()(position), derived().template functor<value_to_base_>()( ::boost::bimaps::relation::detail:: copy_with_first_replaced(*position,k) ) )
```

<a id="sym-1624411"></a>

## boost::bimaps::detail::map_view_base::replace_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 143 · function

```
bool boost::bimaps::detail::map_view_base::replace_data(iterator_ position,const CompatibleData & d)
```

AST · строки 143–152

```
145 Возвращает derived().base().replace( derived().template functor<iterator_to_base_>()(position), derived().template functor<value_to_base_>()( ::boost::bimaps::relation::detail:: copy_with_second_replaced(*position,d) ) )
```

<a id="sym-1624412"></a>

## boost::bimaps::detail::map_view_base::modify_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 188 · function

```
bool boost::bimaps::detail::map_view_base::modify_key(iterator_ position,Modifier mod)
```

AST · строки 188–193

```
190 Возвращает derived().base().modify_key( derived().template functor<iterator_to_base_>()(position), mod )
```

<a id="sym-1624413"></a>

## boost::bimaps::detail::map_view_base::modify_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 196 · function

```
bool boost::bimaps::detail::map_view_base::modify_data(iterator_ position,Modifier mod)
```

AST с фрагментами · строки 196–222

```
198 Операция — typedef BOOST_DEDUCED_TYPENAME ::boost::bimaps::relation::support:: data_extractor < BOOST_DEDUCED_TYPENAME ::boost::bimaps::relation::support:: opossite_tag<Tag,BimapType>::type, BOOST_DEDUCED_TYPENAME BimapType::relation >::type data_extractor_;
207 Возвращает derived().base().modify( derived().template functor<iterator_to_base_>()(position), // this may be replaced later by // ::boost::bind( mod, ::boost::bind(data_extractor_(),_1) ) ::boost::bimaps::detail::unary_modifier_adaptor < Modifier, BOOST_DEDUCED_TYPENAME BimapType::relation, data_extractor_ >(mod) )
```

<a id="sym-1624414"></a>

## boost::bimaps::detail::map_view_base::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 232 · function

```
Derived & boost::bimaps::detail::map_view_base::derived()
```

Границы Ctags · строки 232–235

```
234 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1624415"></a>

## boost::bimaps::detail::map_view_base::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 237 · function

```
Derived const & boost::bimaps::detail::map_view_base::derived() const
```

Границы Ctags · строки 237–240

```
239 Возвращает *static_cast<Derived const*>(this)
```

<a id="sym-1624416"></a>

## boost::bimaps::detail::mutable_data_unique_map_view_access::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 255 · function

```
data_type_ & boost::bimaps::detail::mutable_data_unique_map_view_access::at(const CompatibleKey & k)
```

Границы Ctags · строки 255–268

```
257 Операция — typedef ::boost::bimaps::detail:: map_view_iterator<Tag,BimapType> iterator;
260 Объявляет — iterator iter = derived().find(k);
261 Если ( iter == derived().end() )
263   Вызывает ::boost::throw_exception( std::out_of_range("bimap<>: invalid key") )
267 Возвращает iter->second
```

<a id="sym-1624417"></a>

## boost::bimaps::detail::mutable_data_unique_map_view_access::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 271 · function

```
const data_type_ & boost::bimaps::detail::mutable_data_unique_map_view_access::at(const CompatibleKey & k) const
```

Границы Ctags · строки 271–284

```
273 Операция — typedef ::boost::bimaps::detail:: const_map_view_iterator<Tag,BimapType> const_iterator;
276 Объявляет — const_iterator iter = derived().find(k);
277 Если ( iter == derived().end() )
279   Вызывает ::boost::throw_exception( std::out_of_range("bimap<>: invalid key") )
283 Возвращает iter->second
```

<a id="sym-1624418"></a>

## boost::bimaps::detail::mutable_data_unique_map_view_access::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 287 · function

```
data_type_ & boost::bimaps::detail::mutable_data_unique_map_view_access::operator [](const CompatibleKey & k)
```

Границы Ctags · строки 287–301

```
289 Операция — typedef ::boost::bimaps::detail:: map_view_iterator<Tag,BimapType> iterator;
292 Операция — typedef BOOST_DEDUCED_TYPENAME ::boost::bimaps::support:: value_type_by<Tag,BimapType>::type value_type;
295 Объявляет — iterator iter = derived().find(k);
296 Если ( iter == derived().end() )
298   Записывает в iter значение derived().insert( value_type(k,data_type_()) ).first
300 Возвращает iter->second
```

<a id="sym-1624419"></a>

## boost::bimaps::detail::mutable_data_unique_map_view_access::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 312 · function

```
Derived & boost::bimaps::detail::mutable_data_unique_map_view_access::derived()
```

Границы Ctags · строки 312–315

```
314 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1624420"></a>

## boost::bimaps::detail::mutable_data_unique_map_view_access::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 317 · function

```
Derived const & boost::bimaps::detail::mutable_data_unique_map_view_access::derived() const
```

Границы Ctags · строки 317–320

```
319 Возвращает *static_cast<Derived const*>(this)
```

<a id="sym-1624421"></a>

## boost::bimaps::detail::non_mutable_data_unique_map_view_access::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 333 · function

```
const data_type_ & boost::bimaps::detail::non_mutable_data_unique_map_view_access::at(const CompatibleKey & k) const
```

Границы Ctags · строки 333–346

```
335 Операция — typedef ::boost::bimaps::detail:: const_map_view_iterator<Tag,BimapType> const_iterator;
338 Объявляет — const_iterator iter = derived().find(k);
339 Если ( iter == derived().end() )
341   Вызывает ::boost::throw_exception( std::out_of_range("bimap<>: invalid key") )
345 Возвращает iter->second
```

<a id="sym-1624422"></a>

## boost::bimaps::detail::non_mutable_data_unique_map_view_access::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 349 · function

```
data_type_ & boost::bimaps::detail::non_mutable_data_unique_map_view_access::operator [](const CompatibleKey &)
```

Границы Ctags · строки 349–352

```
351 Вызывает BOOST_BIMAP_STATIC_ERROR( OPERATOR_BRACKET_IS_NOT_SUPPORTED, (Derived))
```

<a id="sym-1624423"></a>

## boost::bimaps::detail::non_mutable_data_unique_map_view_access::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 363 · function

```
Derived & boost::bimaps::detail::non_mutable_data_unique_map_view_access::derived()
```

Границы Ctags · строки 363–366

```
365 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1624424"></a>

## boost::bimaps::detail::non_mutable_data_unique_map_view_access::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 368 · function

```
Derived const & boost::bimaps::detail::non_mutable_data_unique_map_view_access::derived() const
```

Границы Ctags · строки 368–371

```
370 Возвращает *static_cast<Derived const*>(this)
```

<a id="sym-1624425"></a>

## boost::bimaps::make_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_base.hpp, строка 409 · function

```
const T & boost::bimaps::make_const(const T & t)
```

Границы Ctags · строки 409–409

```
409 Возвращает t
```

<a id="sym-1624426"></a>

## boost::bimaps::detail::map_view_iterator::map_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 127 · function

```
boost::bimaps::detail::map_view_iterator::map_view_iterator()
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1624427"></a>

## boost::bimaps::detail::map_view_iterator::map_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 128 · function

```
boost::bimaps::detail::map_view_iterator::map_view_iterator(BOOST_DEDUCED_TYPENAME base_::base_type const & iter)
```

AST · строки 128–129

```
129 Инициализирует — : base_(iter)
129 Пустое тело функции.
```

<a id="sym-1624428"></a>

## boost::bimaps::detail::map_view_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 131 · function

```
BOOST_DEDUCED_TYPENAME base_::reference boost::bimaps::detail::map_view_iterator::dereference() const
```

Границы Ctags с фрагментами · строки 131–138

```
133 Возвращает ::boost::bimaps::relation::support::pair_by<Tag>( *const_cast<BOOST_DEDUCED_TYPENAME base_::base_type::value_type*>( &(*this->base()) ) )
```

<a id="sym-1624429"></a>

## boost::bimaps::detail::const_map_view_iterator::const_map_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 162 · function

```
boost::bimaps::detail::const_map_view_iterator::const_map_view_iterator()
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-1624430"></a>

## boost::bimaps::detail::const_map_view_iterator::const_map_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 163 · function

```
boost::bimaps::detail::const_map_view_iterator::const_map_view_iterator(BOOST_DEDUCED_TYPENAME base_::base_type const & iter)
```

AST · строки 163–165

```
165 Инициализирует — : base_(iter)
165 Пустое тело функции.
```

<a id="sym-1624431"></a>

## boost::bimaps::detail::const_map_view_iterator::const_map_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 166 · function

```
boost::bimaps::detail::const_map_view_iterator::const_map_view_iterator(map_view_iterator<Tag,BimapCore> i)
```

AST · строки 166–167

```
167 Инициализирует — : base_(i.base())
167 Пустое тело функции.
```

<a id="sym-1624432"></a>

## boost::bimaps::detail::const_map_view_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 169 · function

```
BOOST_DEDUCED_TYPENAME base_::reference boost::bimaps::detail::const_map_view_iterator::dereference() const
```

Границы Ctags · строки 169–172

```
171 Возвращает ::boost::bimaps::relation::support::pair_by<Tag>(*this->base())
```

<a id="sym-1624433"></a>

## boost::bimaps::detail::reverse_map_view_iterator::reverse_map_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 199 · function

```
boost::bimaps::detail::reverse_map_view_iterator::reverse_map_view_iterator()
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-1624434"></a>

## boost::bimaps::detail::reverse_map_view_iterator::reverse_map_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 200 · function

```
boost::bimaps::detail::reverse_map_view_iterator::reverse_map_view_iterator(BOOST_DEDUCED_TYPENAME base_::base_type const & iter)
```

AST · строки 200–202

```
202 Инициализирует — : base_(iter)
202 Пустое тело функции.
```

<a id="sym-1624435"></a>

## boost::bimaps::detail::reverse_map_view_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 204 · function

```
BOOST_DEDUCED_TYPENAME base_::reference boost::bimaps::detail::reverse_map_view_iterator::dereference() const
```

Границы Ctags с фрагментами · строки 204–211

```
206 Возвращает ::boost::bimaps::relation::support::pair_by<Tag>( *const_cast<BOOST_DEDUCED_TYPENAME base_::base_type::value_type*>( &(*this->base()) ) )
```

<a id="sym-1624436"></a>

## boost::bimaps::detail::const_reverse_map_view_iterator::const_reverse_map_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 236 · function

```
boost::bimaps::detail::const_reverse_map_view_iterator::const_reverse_map_view_iterator()
```

AST · строки 236–236

```
236 Пустое тело функции.
```

<a id="sym-1624437"></a>

## boost::bimaps::detail::const_reverse_map_view_iterator::const_reverse_map_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 237 · function

```
boost::bimaps::detail::const_reverse_map_view_iterator::const_reverse_map_view_iterator(BOOST_DEDUCED_TYPENAME base_::base_type const & iter)
```

AST · строки 237–239

```
239 Инициализирует — : base_(iter)
239 Пустое тело функции.
```

<a id="sym-1624438"></a>

## boost::bimaps::detail::const_reverse_map_view_iterator::const_reverse_map_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 240 · function

```
boost::bimaps::detail::const_reverse_map_view_iterator::const_reverse_map_view_iterator(reverse_map_view_iterator<Tag,BimapCore> i)
```

AST · строки 240–241

```
241 Инициализирует — : base_(i.base())
241 Пустое тело функции.
```

<a id="sym-1624439"></a>

## boost::bimaps::detail::const_reverse_map_view_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 243 · function

```
BOOST_DEDUCED_TYPENAME base_::reference boost::bimaps::detail::const_reverse_map_view_iterator::dereference() const
```

Границы Ctags · строки 243–246

```
245 Возвращает ::boost::bimaps::relation::support::pair_by<Tag>(*this->base())
```

<a id="sym-1624440"></a>

## boost::bimaps::detail::local_map_view_iterator::local_map_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 273 · function

```
boost::bimaps::detail::local_map_view_iterator::local_map_view_iterator()
```

AST · строки 273–273

```
273 Пустое тело функции.
```

<a id="sym-1624441"></a>

## boost::bimaps::detail::local_map_view_iterator::local_map_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 274 · function

```
boost::bimaps::detail::local_map_view_iterator::local_map_view_iterator(BOOST_DEDUCED_TYPENAME base_::base_type const & iter)
```

AST · строки 274–276

```
276 Инициализирует — : base_(iter)
276 Пустое тело функции.
```

<a id="sym-1624442"></a>

## boost::bimaps::detail::local_map_view_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 278 · function

```
BOOST_DEDUCED_TYPENAME base_::reference boost::bimaps::detail::local_map_view_iterator::dereference() const
```

Границы Ctags с фрагментами · строки 278–285

```
280 Возвращает ::boost::bimaps::relation::support::pair_by<Tag>( *const_cast<BOOST_DEDUCED_TYPENAME base_::base_type::value_type*>( &(*this->base()) ) )
```

<a id="sym-1624443"></a>

## boost::bimaps::detail::const_local_map_view_iterator::const_local_map_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 309 · function

```
boost::bimaps::detail::const_local_map_view_iterator::const_local_map_view_iterator()
```

AST · строки 309–309

```
309 Пустое тело функции.
```

<a id="sym-1624444"></a>

## boost::bimaps::detail::const_local_map_view_iterator::const_local_map_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 310 · function

```
boost::bimaps::detail::const_local_map_view_iterator::const_local_map_view_iterator(BOOST_DEDUCED_TYPENAME base_::base_type const & iter)
```

AST · строки 310–312

```
312 Инициализирует — : base_(iter)
312 Пустое тело функции.
```

<a id="sym-1624445"></a>

## boost::bimaps::detail::const_local_map_view_iterator::const_local_map_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 313 · function

```
boost::bimaps::detail::const_local_map_view_iterator::const_local_map_view_iterator(local_map_view_iterator<Tag,BimapCore> i)
```

AST · строки 313–314

```
314 Инициализирует — : base_(i.base())
314 Пустое тело функции.
```

<a id="sym-1624446"></a>

## boost::bimaps::detail::const_local_map_view_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/map_view_iterator.hpp, строка 316 · function

```
BOOST_DEDUCED_TYPENAME base_::reference boost::bimaps::detail::const_local_map_view_iterator::dereference() const
```

Границы Ctags · строки 316–319

```
318 Возвращает ::boost::bimaps::relation::support::pair_by<Tag>(*this->base())
```

<a id="sym-1624447"></a>

## boost::bimaps::detail::relation_modifier_adaptor::relation_modifier_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/modifier_adaptor.hpp, строка 42 · function

```
boost::bimaps::detail::relation_modifier_adaptor::relation_modifier_adaptor(const Modifier & m)
```

AST · строки 42–42

```
42 Инициализирует — : Modifier(m)
42 Пустое тело функции.
```

<a id="sym-1624448"></a>

## boost::bimaps::detail::relation_modifier_adaptor::relation_modifier_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/modifier_adaptor.hpp, строка 43 · function

```
boost::bimaps::detail::relation_modifier_adaptor::relation_modifier_adaptor(const Modifier & m,const FirstExtractor & fe,const SecondExtractor & se)
```

AST · строки 43–46

```
45 Инициализирует — : Modifier(m), FirstExtractor(fe), SecondExtractor(se)
46 Пустое тело функции.
```

<a id="sym-1624449"></a>

## boost::bimaps::detail::relation_modifier_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/modifier_adaptor.hpp, строка 48 · function

```
void boost::bimaps::detail::relation_modifier_adaptor::operator ()(NewArgument & x) const
```

AST · строки 48–54

```
50 Вызывает Modifier::operator()( FirstExtractor ::operator()( x ), SecondExtractor::operator()( x ) )
```

<a id="sym-1624450"></a>

## boost::bimaps::detail::unary_modifier_adaptor::unary_modifier_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/modifier_adaptor.hpp, строка 74 · function

```
boost::bimaps::detail::unary_modifier_adaptor::unary_modifier_adaptor(const Modifier & m)
```

AST · строки 74–74

```
74 Инициализирует — : Modifier(m)
74 Пустое тело функции.
```

<a id="sym-1624451"></a>

## boost::bimaps::detail::unary_modifier_adaptor::unary_modifier_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/modifier_adaptor.hpp, строка 75 · function

```
boost::bimaps::detail::unary_modifier_adaptor::unary_modifier_adaptor(const Modifier & m,const Extractor & fe)
```

AST · строки 75–77

```
76 Инициализирует — : Modifier(m), Extractor(fe)
77 Пустое тело функции.
```

<a id="sym-1624452"></a>

## boost::bimaps::detail::unary_modifier_adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/modifier_adaptor.hpp, строка 79 · function

```
void boost::bimaps::detail::unary_modifier_adaptor::operator ()(NewArgument & x) const
```

AST · строки 79–82

```
81 Вызывает Modifier::operator()( Extractor::operator()( x ) )
```

<a id="sym-1624453"></a>

## boost::bimaps::detail::set_view_key_to_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_base.hpp, строка 38 · function

```
const Key boost::bimaps::detail::set_view_key_to_base::operator ()(const Value & v) const
```

Возвращает результат keyToBase с аргументами  v . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает keyToBase( v )
```

<a id="sym-1624454"></a>

## boost::bimaps::detail::set_view_key_to_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_base.hpp, строка 51 · function

```
const MutantRelationStorage & boost::bimaps::detail::set_view_key_to_base::operator ()(const non_mutable_storage & k) const
```

Границы Ctags · строки 51–54

```
53 Возвращает ::boost::bimaps::relation::detail::mutate<MutantRelationStorage>(k)
```

<a id="sym-1624455"></a>

## boost::bimaps::detail::set_view_key_to_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_base.hpp, строка 55 · function

```
const MutantRelationStorage & boost::bimaps::detail::set_view_key_to_base::operator ()(const MutantRelationStorage & k) const
```

Границы Ctags · строки 55–58

```
57 Возвращает k
```

<a id="sym-1624456"></a>

## boost::bimaps::detail::set_view_base::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_base.hpp, строка 188 · function

```
bool boost::bimaps::detail::set_view_base::replace(iterator_ position,const value_type_ & x)
```

AST · строки 188–194

```
191 Возвращает derived().base().replace( derived().template functor<iterator_to_base_>()(position),x )
```

<a id="sym-1624457"></a>

## boost::bimaps::detail::set_view_base::replace_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_base.hpp, строка 197 · function

```
bool boost::bimaps::detail::set_view_base::replace_left(iterator_ position,const CompatibleLeftType & l)
```

AST · строки 197–204

```
200 Возвращает derived().base().replace( derived().template functor<iterator_to_base_>()(position), ::boost::bimaps::relation::detail::copy_with_left_replaced(*position,l) )
```

<a id="sym-1624458"></a>

## boost::bimaps::detail::set_view_base::replace_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_base.hpp, строка 207 · function

```
bool boost::bimaps::detail::set_view_base::replace_right(iterator_ position,const CompatibleRightType & r)
```

AST · строки 207–214

```
210 Возвращает derived().base().replace( derived().template functor<iterator_to_base_>()(position), ::boost::bimaps::relation::detail::copy_with_right_replaced(*position,r) )
```

<a id="sym-1624459"></a>

## boost::bimaps::detail::set_view_base::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_base.hpp, строка 314 · function

```
Derived & boost::bimaps::detail::set_view_base::derived()
```

Границы Ctags · строки 314–317

```
316 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1624460"></a>

## boost::bimaps::detail::set_view_base::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_base.hpp, строка 319 · function

```
Derived const & boost::bimaps::detail::set_view_base::derived() const
```

Границы Ctags · строки 319–322

```
321 Возвращает *static_cast<Derived const*>(this)
```

<a id="sym-1624461"></a>

## boost::bimaps::detail::set_view_iterator::set_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_iterator.hpp, строка 68 · function

```
boost::bimaps::detail::set_view_iterator::set_view_iterator()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1624462"></a>

## boost::bimaps::detail::set_view_iterator::set_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_iterator.hpp, строка 70 · function

```
boost::bimaps::detail::set_view_iterator::set_view_iterator(CoreIterator const & iter)
```

AST · строки 70–71

```
71 Инициализирует — : base_(iter)
71 Пустое тело функции.
```

<a id="sym-1624463"></a>

## boost::bimaps::detail::set_view_iterator::set_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_iterator.hpp, строка 73 · function

```
boost::bimaps::detail::set_view_iterator::set_view_iterator(set_view_iterator const & iter)
```

AST · строки 73–74

```
74 Инициализирует — : base_(iter.base())
74 Пустое тело функции.
```

<a id="sym-1624464"></a>

## boost::bimaps::detail::set_view_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_iterator.hpp, строка 76 · function

```
base_::reference boost::bimaps::detail::set_view_iterator::dereference() const
```

AST с фрагментами · строки 76–82

```
78 Возвращает const_cast< BOOST_DEDUCED_TYPENAME base_::base_type::value_type*>( &(*this->base()) )->get_view()
```

<a id="sym-1624465"></a>

## boost::bimaps::detail::set_view_iterator::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_iterator.hpp, строка 93 · function

```
void boost::bimaps::detail::set_view_iterator::serialize(Archive & ar,const unsigned int v)
```

Передаёт управление boost::core::split_member с аргументами ar, *this, v. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает boost::core::split_member(ar, *this, v)
```

<a id="sym-1624466"></a>

## boost::bimaps::detail::set_view_iterator::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_iterator.hpp, строка 101 · function

```
void boost::bimaps::detail::set_view_iterator::save(Archive & ar,const unsigned int) const
```

AST · строки 101–104

```
103 Операция — ar << ::boost::serialization::make_nvp("mi_iterator",this->base())
```

<a id="sym-1624467"></a>

## boost::bimaps::detail::set_view_iterator::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_iterator.hpp, строка 107 · function

```
void boost::bimaps::detail::set_view_iterator::load(Archive & ar,const unsigned int)
```

AST · строки 107–112

```
109 Объявляет — CoreIterator iter;
110 Операция — ar >> ::boost::serialization::make_nvp("mi_iterator",iter)
111 Записывает в this->base_reference() значение iter
```

<a id="sym-1624468"></a>

## boost::bimaps::detail::const_set_view_iterator::const_set_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_iterator.hpp, строка 148 · function

```
boost::bimaps::detail::const_set_view_iterator::const_set_view_iterator()
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-1624469"></a>

## boost::bimaps::detail::const_set_view_iterator::const_set_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_iterator.hpp, строка 150 · function

```
boost::bimaps::detail::const_set_view_iterator::const_set_view_iterator(CoreIterator const & iter)
```

AST · строки 150–151

```
151 Инициализирует — : base_(iter)
151 Пустое тело функции.
```

<a id="sym-1624470"></a>

## boost::bimaps::detail::const_set_view_iterator::const_set_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_iterator.hpp, строка 153 · function

```
boost::bimaps::detail::const_set_view_iterator::const_set_view_iterator(const_set_view_iterator const & iter)
```

AST · строки 153–154

```
154 Инициализирует — : base_(iter.base())
154 Пустое тело функции.
```

<a id="sym-1624471"></a>

## boost::bimaps::detail::const_set_view_iterator::const_set_view_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_iterator.hpp, строка 156 · function

```
boost::bimaps::detail::const_set_view_iterator::const_set_view_iterator(set_view_iterator<CoreIterator> i)
```

AST · строки 156–157

```
157 Инициализирует — : base_(i.base())
157 Пустое тело функции.
```

<a id="sym-1624472"></a>

## boost::bimaps::detail::const_set_view_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_iterator.hpp, строка 159 · function

```
BOOST_DEDUCED_TYPENAME base_::reference boost::bimaps::detail::const_set_view_iterator::dereference() const
```

Границы Ctags · строки 159–162

```
161 Возвращает this->base()->get_view()
```

<a id="sym-1624473"></a>

## boost::bimaps::detail::const_set_view_iterator::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_iterator.hpp, строка 173 · function

```
void boost::bimaps::detail::const_set_view_iterator::serialize(Archive & ar,const unsigned int v)
```

Передаёт управление boost::core::split_member с аргументами ar, *this, v. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает boost::core::split_member(ar, *this, v)
```

<a id="sym-1624474"></a>

## boost::bimaps::detail::const_set_view_iterator::save

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_iterator.hpp, строка 181 · function

```
void boost::bimaps::detail::const_set_view_iterator::save(Archive & ar,const unsigned int) const
```

AST · строки 181–184

```
183 Операция — ar << ::boost::serialization::make_nvp("mi_iterator",this->base())
```

<a id="sym-1624475"></a>

## boost::bimaps::detail::const_set_view_iterator::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/detail/set_view_iterator.hpp, строка 187 · function

```
void boost::bimaps::detail::const_set_view_iterator::load(Archive & ar,const unsigned int)
```

AST · строки 187–192

```
189 Объявляет — CoreIterator iter;
190 Операция — ar >> ::boost::serialization::make_nvp("mi_iterator",iter)
191 Записывает в this->base_reference() значение iter
```

<a id="sym-1624476"></a>

## boost::bimaps::list_of::lazy_concept_checked::BOOST_CLASS_REQUIRE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/list_of.hpp, строка 116 · prototype

```
boost::bimaps::list_of::lazy_concept_checked::BOOST_CLASS_REQUIRE(value_type,boost,AssignableConcept)
```

[Одноимённые определения макроса](macros.md#macro-57)

<a id="sym-1624477"></a>

## boost::bimaps::multiset_of::lazy_concept_checked::BOOST_CLASS_REQUIRE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/multiset_of.hpp, строка 128 · prototype

```
boost::bimaps::multiset_of::lazy_concept_checked::BOOST_CLASS_REQUIRE(value_type,boost,AssignableConcept)
```

[Одноимённые определения макроса](macros.md#macro-57)

<a id="sym-1624478"></a>

## boost::bimaps::multiset_of::lazy_concept_checked::BOOST_CLASS_REQUIRE4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/multiset_of.hpp, строка 131 · prototype

```
boost::bimaps::multiset_of::lazy_concept_checked::BOOST_CLASS_REQUIRE4(key_compare,bool,value_type,value_type,boost,BinaryFunctionConcept)
```

[Одноимённые определения макроса](macros.md#macro-59)

<a id="sym-1624479"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/property_map/set_support.hpp, строка 46 · function

```
const BOOST_DEDUCED_TYPENAME::boost::bimaps::support::data_type_by<Tag,Bimap>::type & boost::get(const::boost::bimaps::views::map_view<Tag,Bimap> & m,const BOOST_DEDUCED_TYPENAME::boost::bimaps::support::key_type_by<Tag,Bimap>::type & key)
```

Возвращает результат m.at с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–51

```
50 Возвращает m.at(key)
```

<a id="sym-1624480"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/property_map/unordered_set_support.hpp, строка 46 · function

```
const BOOST_DEDUCED_TYPENAME::boost::bimaps::support::data_type_by<Tag,Bimap>::type & boost::get(const::boost::bimaps::views::unordered_map_view<Tag,Bimap> & m,const BOOST_DEDUCED_TYPENAME::boost::bimaps::support::key_type_by<Tag,Bimap>::type & key)
```

Возвращает результат m.at с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–51

```
50 Возвращает m.at(key)
```

<a id="sym-1624481"></a>

## boost::bimaps::relation::detail::mutate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/detail/mutant.hpp, строка 54 · function

```
BOOST_DEDUCED_TYPENAME enable_if<mpl::not_<is_const<Type>>,View &>::type boost::bimaps::relation::detail::mutate(Type & m)
```

AST с фрагментами · строки 54–60

```
56 Вызывает BOOST_MPL_ASSERT(( ::boost::mpl::contains<BOOST_DEDUCED_TYPENAME Type::mutant_views,View> ))
59 Возвращает *reinterpret_cast< View* >(boost::addressof(m))
```

<a id="sym-1624482"></a>

## boost::bimaps::relation::detail::mutate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/detail/mutant.hpp, строка 67 · function

```
BOOST_DEDUCED_TYPENAME enable_if<is_const<Type>,const View &>::type boost::bimaps::relation::detail::mutate(Type & m)
```

AST с фрагментами · строки 67–73

```
69 Вызывает BOOST_MPL_ASSERT(( ::boost::mpl::contains<BOOST_DEDUCED_TYPENAME Type::mutant_views,View> ))
72 Возвращает *reinterpret_cast< const View* >(boost::addressof(m))
```

<a id="sym-1624483"></a>

## boost::bimaps::relation::detail::pair_to_relation_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/detail/to_mutable_relation_functor.hpp, строка 36 · function

```
const Relation boost::bimaps::relation::detail::pair_to_relation_functor::operator ()(const BOOST_DEDUCED_TYPENAME::boost::bimaps::relation::support::pair_type_by<Tag,Relation>::type & p) const
```

Возвращает результат Relation с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–40

```
39 Возвращает Relation(p)
```

<a id="sym-1624484"></a>

## boost::bimaps::relation::detail::pair_to_relation_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/detail/to_mutable_relation_functor.hpp, строка 50 · function

```
Relation & boost::bimaps::relation::detail::pair_to_relation_functor::operator ()(BOOST_DEDUCED_TYPENAME::boost::bimaps::relation::support::pair_type_by<Tag,Relation>::type & p) const
```

AST · строки 50–54

```
53 Возвращает ::boost::bimaps::relation::detail::mutate<Relation>(p)
```

<a id="sym-1624485"></a>

## boost::bimaps::relation::detail::pair_to_relation_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/detail/to_mutable_relation_functor.hpp, строка 57 · function

```
const Relation & boost::bimaps::relation::detail::pair_to_relation_functor::operator ()(const BOOST_DEDUCED_TYPENAME::boost::bimaps::relation::support::pair_type_by<Tag,Relation>::type & p) const
```

AST · строки 57–61

```
60 Возвращает ::boost::bimaps::relation::detail::mutate<Relation>(p)
```

<a id="sym-1624486"></a>

## boost::bimaps::relation::detail::get_mutable_relation_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/detail/to_mutable_relation_functor.hpp, строка 71 · function

```
const Relation boost::bimaps::relation::detail::get_mutable_relation_functor::operator ()(const BOOST_DEDUCED_TYPENAME Relation::above_view & r) const
```

Возвращает результат Relation с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает Relation(r)
```

<a id="sym-1624487"></a>

## boost::bimaps::relation::detail::get_mutable_relation_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/detail/to_mutable_relation_functor.hpp, строка 83 · function

```
Relation & boost::bimaps::relation::detail::get_mutable_relation_functor::operator ()(BOOST_DEDUCED_TYPENAME Relation::above_view & r) const
```

AST · строки 83–86

```
85 Возвращает ::boost::bimaps::relation::detail::mutate<Relation>(r)
```

<a id="sym-1624488"></a>

## boost::bimaps::relation::detail::get_mutable_relation_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/detail/to_mutable_relation_functor.hpp, строка 89 · function

```
const Relation & boost::bimaps::relation::detail::get_mutable_relation_functor::operator ()(const BOOST_DEDUCED_TYPENAME Relation::above_view & r) const
```

AST · строки 89–92

```
91 Возвращает ::boost::bimaps::relation::detail::mutate<Relation>(r)
```

<a id="sym-1624489"></a>

## boost::bimaps::relation::detail::relation_storage::relation_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 79 · function

```
boost::bimaps::relation::detail::relation_storage::relation_storage()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-1624490"></a>

## boost::bimaps::relation::detail::relation_storage::relation_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 81 · function

```
boost::bimaps::relation::detail::relation_storage::relation_storage(BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::left_value_type>::param_type l,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::right_value_type>::param_type r)
```

AST · строки 81–88

```
88 Инициализирует — : left(l), right(r)
88 Пустое тело функции.
```

<a id="sym-1624491"></a>

## boost::bimaps::relation::detail::relation_storage::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 90 · function

```
BOOST_DEDUCED_TYPENAME base_::left_value_type & boost::bimaps::relation::detail::relation_storage::get_left()
```

Границы Ctags · строки 90–90

```
90 Возвращает left
```

<a id="sym-1624492"></a>

## boost::bimaps::relation::detail::relation_storage::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 91 · function

```
const BOOST_DEDUCED_TYPENAME base_::left_value_type & boost::bimaps::relation::detail::relation_storage::get_left() const
```

Границы Ctags · строки 91–91

```
91 Возвращает left
```

<a id="sym-1624493"></a>

## boost::bimaps::relation::detail::relation_storage::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 92 · function

```
BOOST_DEDUCED_TYPENAME base_::right_value_type & boost::bimaps::relation::detail::relation_storage::get_right()
```

Границы Ctags · строки 92–92

```
92 Возвращает right
```

<a id="sym-1624494"></a>

## boost::bimaps::relation::detail::relation_storage::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 93 · function

```
const BOOST_DEDUCED_TYPENAME base_::right_value_type & boost::bimaps::relation::detail::relation_storage::get_right() const
```

Границы Ctags · строки 93–93

```
93 Возвращает right
```

<a id="sym-1624495"></a>

## boost::bimaps::relation::detail::relation_info_hook::relation_info_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 116 · function

```
boost::bimaps::relation::detail::relation_info_hook::relation_info_hook()
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1624496"></a>

## boost::bimaps::relation::detail::relation_info_hook::relation_info_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 118 · function

```
boost::bimaps::relation::detail::relation_info_hook::relation_info_hook(BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::left_value_type>::param_type l,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::right_value_type>::param_type r,BOOST_DEDUCED_TYPENAME::boost::call_traits<info_type>::param_type i=info_type ())
```

AST · строки 118–128

```
128 Инициализирует — : base_(l,r), info(i)
128 Пустое тело функции.
```

<a id="sym-1624497"></a>

## boost::bimaps::relation::detail::relation_info_hook::relation_info_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 131 · function

```
boost::bimaps::relation::detail::relation_info_hook::relation_info_hook(const Relation & rel)
```

AST · строки 131–133

```
131 Инициализирует — : base_(rel.left,rel.right), info(rel.info)
133 Пустое тело функции.
```

<a id="sym-1624498"></a>

## boost::bimaps::relation::detail::relation_info_hook::change_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 136 · function

```
void boost::bimaps::relation::detail::relation_info_hook::change_to(const Relation & rel)
```

AST · строки 136–141

```
138 Записывает в base_::left значение rel.left
139 Записывает в base_::right значение rel.right
140 Записывает в info значение rel.info
```

<a id="sym-1624499"></a>

## boost::bimaps::relation::detail::relation_info_hook::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 145 · function

```
void boost::bimaps::relation::detail::relation_info_hook::serialize(Archive & ar,const unsigned int)
```

AST · строки 145–150

```
147 Операция — ar & ::boost::serialization::make_nvp("left" , base_::left )
148 Операция — ar & ::boost::serialization::make_nvp("right", base_::right)
149 Операция — ar & ::boost::serialization::make_nvp("info" , info )
```

<a id="sym-1624500"></a>

## boost::bimaps::relation::detail::relation_info_hook::relation_info_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 167 · function

```
boost::bimaps::relation::detail::relation_info_hook::relation_info_hook()
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-1624501"></a>

## boost::bimaps::relation::detail::relation_info_hook::relation_info_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 169 · function

```
boost::bimaps::relation::detail::relation_info_hook::relation_info_hook(BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::left_value_type>::param_type l,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::right_value_type>::param_type r)
```

AST · строки 169–176

```
176 Инициализирует — : base_(l,r)
176 Пустое тело функции.
```

<a id="sym-1624502"></a>

## boost::bimaps::relation::detail::relation_info_hook::relation_info_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 179 · function

```
boost::bimaps::relation::detail::relation_info_hook::relation_info_hook(const Relation & rel)
```

AST · строки 179–180

```
179 Инициализирует — : base_(rel.left,rel.right)
180 Пустое тело функции.
```

<a id="sym-1624503"></a>

## boost::bimaps::relation::detail::relation_info_hook::change_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 183 · function

```
void boost::bimaps::relation::detail::relation_info_hook::change_to(const Relation & rel)
```

AST · строки 183–187

```
185 Записывает в base_::left значение rel.left
186 Записывает в base_::right значение rel.right
```

<a id="sym-1624504"></a>

## boost::bimaps::relation::detail::relation_info_hook::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 191 · function

```
void boost::bimaps::relation::detail::relation_info_hook::serialize(Archive & ar,const unsigned int)
```

AST · строки 191–195

```
193 Операция — ar & ::boost::serialization::make_nvp("left" , base_::left )
194 Операция — ar & ::boost::serialization::make_nvp("right", base_::right)
```

<a id="sym-1624505"></a>

## boost::bimaps::relation::mutant_relation::mutant_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 263 · function

```
boost::bimaps::relation::mutant_relation::mutant_relation()
```

AST · строки 263–263

```
263 Пустое тело функции.
```

<a id="sym-1624506"></a>

## boost::bimaps::relation::mutant_relation::mutant_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 265 · function

```
boost::bimaps::relation::mutant_relation::mutant_relation(BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::left_value_type>::param_type l,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::right_value_type>::param_type r)
```

AST · строки 265–271

```
270 Инициализирует — : base_(l,r)
271 Пустое тело функции.
```

<a id="sym-1624507"></a>

## boost::bimaps::relation::mutant_relation::mutant_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 273 · function

```
boost::bimaps::relation::mutant_relation::mutant_relation(BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::left_value_type>::param_type l,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::right_value_type>::param_type r,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::info_type>::param_type i)
```

AST · строки 273–282

```
281 Инициализирует — : base_(l,r,i)
282 Пустое тело функции.
```

<a id="sym-1624508"></a>

## boost::bimaps::relation::mutant_relation::mutant_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 284 · function

```
boost::bimaps::relation::mutant_relation::mutant_relation(const mutant_relation<TA,TB,Info,false> & rel)
```

AST · строки 284–285

```
284 Инициализирует — : base_(rel)
285 Пустое тело функции.
```

<a id="sym-1624509"></a>

## boost::bimaps::relation::mutant_relation::mutant_relation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 287 · function

```
boost::bimaps::relation::mutant_relation::mutant_relation(const mutant_relation<TA,TB,Info,true> & rel)
```

AST · строки 287–288

```
287 Инициализирует — : base_(rel)
288 Пустое тело функции.
```

<a id="sym-1624510"></a>

## boost::bimaps::relation::mutant_relation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 292 · function

```
mutant_relation & boost::bimaps::relation::mutant_relation::operator =(const mutant_relation & rel)
```

Границы Ctags · строки 292–296

```
294 Вызывает base_::change_to(rel)
295 Возвращает *this
```

<a id="sym-1624511"></a>

## boost::bimaps::relation::mutant_relation::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 298 · function

```
mutant_relation & boost::bimaps::relation::mutant_relation::operator =(const mutant_relation<TA,TB,Info,!force_mutable> & rel)
```

Границы Ctags · строки 298–303

```
301 Вызывает base_::change_to(rel)
302 Возвращает *this
```

<a id="sym-1624512"></a>

## boost::bimaps::relation::mutant_relation::get_left_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 310 · function

```
left_pair & boost::bimaps::relation::mutant_relation::get_left_pair()
```

Границы Ctags · строки 310–313

```
312 Возвращает ::boost::bimaps::relation::detail::mutate<left_pair>(*this)
```

<a id="sym-1624513"></a>

## boost::bimaps::relation::mutant_relation::get_left_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 315 · function

```
const left_pair & boost::bimaps::relation::mutant_relation::get_left_pair() const
```

Границы Ctags · строки 315–318

```
317 Возвращает ::boost::bimaps::relation::detail::mutate<left_pair>(*this)
```

<a id="sym-1624514"></a>

## boost::bimaps::relation::mutant_relation::get_right_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 320 · function

```
right_pair & boost::bimaps::relation::mutant_relation::get_right_pair()
```

Границы Ctags · строки 320–323

```
322 Возвращает ::boost::bimaps::relation::detail::mutate<right_pair>(*this)
```

<a id="sym-1624515"></a>

## boost::bimaps::relation::mutant_relation::get_right_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 325 · function

```
const right_pair & boost::bimaps::relation::mutant_relation::get_right_pair() const
```

Границы Ctags · строки 325–328

```
327 Возвращает ::boost::bimaps::relation::detail::mutate<right_pair>(*this)
```

<a id="sym-1624516"></a>

## boost::bimaps::relation::mutant_relation::get_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 330 · function

```
above_view & boost::bimaps::relation::mutant_relation::get_view()
```

Границы Ctags · строки 330–333

```
332 Возвращает ::boost::bimaps::relation::detail::mutate<above_view>(*this)
```

<a id="sym-1624517"></a>

## boost::bimaps::relation::mutant_relation::get_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 335 · function

```
const above_view & boost::bimaps::relation::mutant_relation::get_view() const
```

Границы Ctags · строки 335–338

```
337 Возвращает ::boost::bimaps::relation::detail::mutate<above_view>(*this)
```

<a id="sym-1624518"></a>

## boost::bimaps::relation::mutant_relation::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 343 · function

```
const BOOST_DEDUCED_TYPENAME::boost::bimaps::relation::support::result_of::get<Tag,const mutant_relation>::type boost::bimaps::relation::mutant_relation::get() const
```

AST · строки 343–346

```
345 Возвращает ::boost::bimaps::relation::support::get<Tag>(*this)
```

<a id="sym-1624519"></a>

## boost::bimaps::relation::mutant_relation::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 351 · function

```
BOOST_DEDUCED_TYPENAME::boost::bimaps::relation::support::result_of::get<Tag,mutant_relation>::type boost::bimaps::relation::mutant_relation::get()
```

AST · строки 351–354

```
353 Возвращает ::boost::bimaps::relation::support::get<Tag>(*this)
```

<a id="sym-1624520"></a>

## boost::bimaps::relation::mutant_relation::serialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 362 · function

```
void boost::bimaps::relation::mutant_relation::serialize(Archive & ar,const unsigned int version)
```

Передаёт управление base_::serialize с аргументами ar,version. Сам вызов записан как отдельная инструкция.

AST · строки 362–365

```
364 Вызывает base_::serialize(ar,version)
```

<a id="sym-1624521"></a>

## boost::bimaps::relation::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 373 · function

```
std::size_t boost::bimaps::relation::hash_value(const detail::relation_storage<FirstType,SecondType,FM> & r)
```

AST · строки 373–380

```
375 Объявляет — std::size_t seed = 0;
376 Вызывает ::boost::hash_combine(seed, r. left )
377 Вызывает ::boost::hash_combine(seed, r.right )
379 Возвращает seed
```

<a id="sym-1624522"></a>

## boost::bimaps::relation::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 385 · function

```
bool boost::bimaps::relation::operator ==(const detail::relation_storage<FirstType,SecondType,FM1> & a,const detail::relation_storage<FirstType,SecondType,FM2> & b)
```

AST · строки 385–390

```
388 Возвращает ( ( a.left == b.left ) && ( a.right == b.right ) )
```

<a id="sym-1624523"></a>

## boost::bimaps::relation::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 393 · function

```
bool boost::bimaps::relation::operator !=(const detail::relation_storage<FirstType,SecondType,FM1> & a,const detail::relation_storage<FirstType,SecondType,FM2> & b)
```

AST · строки 393–397

```
396 Возвращает ! ( a == b )
```

<a id="sym-1624524"></a>

## boost::bimaps::relation::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 400 · function

```
bool boost::bimaps::relation::operator <(const detail::relation_storage<FirstType,SecondType,FM1> & a,const detail::relation_storage<FirstType,SecondType,FM2> & b)
```

AST · строки 400–405

```
403 Возвращает ( ( a.left < b.left ) || (( a.left == b.left ) && ( a.right < b.right )))
```

<a id="sym-1624525"></a>

## boost::bimaps::relation::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 408 · function

```
bool boost::bimaps::relation::operator <=(const detail::relation_storage<FirstType,SecondType,FM1> & a,const detail::relation_storage<FirstType,SecondType,FM2> & b)
```

AST · строки 408–413

```
411 Возвращает ( ( a.left < b.left ) || (( a.left == b.left ) && ( a.right <= b.right )))
```

<a id="sym-1624526"></a>

## boost::bimaps::relation::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 416 · function

```
bool boost::bimaps::relation::operator >(const detail::relation_storage<FirstType,SecondType,FM1> & a,const detail::relation_storage<FirstType,SecondType,FM2> & b)
```

AST · строки 416–421

```
419 Возвращает ( ( a.left > b.left ) || (( a.left == b.left ) && ( a.right > b.right )))
```

<a id="sym-1624527"></a>

## boost::bimaps::relation::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 424 · function

```
bool boost::bimaps::relation::operator >=(const detail::relation_storage<FirstType,SecondType,FM1> & a,const detail::relation_storage<FirstType,SecondType,FM2> & b)
```

AST · строки 424–429

```
427 Возвращает ( ( a.left > b.left ) || (( a.left == b.left ) && ( a.right >= b.right )))
```

<a id="sym-1624528"></a>

## boost::bimaps::relation::detail::copy_with_left_replaced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 435 · function

```
mutant_relation<TA,TB,Info,force_mutable> boost::bimaps::relation::detail::copy_with_left_replaced(mutant_relation<TA,TB,Info,force_mutable> const & rel,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME mutant_relation<TA,TB,Info,force_mutable>::left_value_type>::param_type l)
```

AST · строки 435–441

```
440 Возвращает mutant_relation<TA,TB,Info,force_mutable>(l,rel.right,rel.info)
```

<a id="sym-1624529"></a>

## boost::bimaps::relation::detail::copy_with_left_replaced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 445 · function

```
mutant_relation<TA,TB,::boost::mpl::na,force_mutable> boost::bimaps::relation::detail::copy_with_left_replaced(mutant_relation<TA,TB,::boost::mpl::na,force_mutable> const & rel,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME mutant_relation<TA,TB,::boost::mpl::na,force_mutable>::left_value_type>::param_type l)
```

AST · строки 445–451

```
450 Возвращает mutant_relation<TA,TB,::boost::mpl::na,force_mutable>(l,rel.right)
```

<a id="sym-1624530"></a>

## boost::bimaps::relation::detail::copy_with_right_replaced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 455 · function

```
mutant_relation<TA,TB,Info,force_mutable> boost::bimaps::relation::detail::copy_with_right_replaced(mutant_relation<TA,TB,Info,force_mutable> const & rel,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME mutant_relation<TA,TB,Info,force_mutable>::right_value_type>::param_type r)
```

AST · строки 455–461

```
460 Возвращает mutant_relation<TA,TB,Info,force_mutable>(rel.left,r,rel.info)
```

<a id="sym-1624531"></a>

## boost::bimaps::relation::detail::copy_with_right_replaced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/mutant_relation.hpp, строка 465 · function

```
mutant_relation<TA,TB,::boost::mpl::na,force_mutable> boost::bimaps::relation::detail::copy_with_right_replaced(mutant_relation<TA,TB,::boost::mpl::na,force_mutable> const & rel,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME mutant_relation<TA,TB,::boost::mpl::na,force_mutable>::right_value_type>::param_type r)
```

AST · строки 465–471

```
470 Возвращает mutant_relation<TA,TB,::boost::mpl::na,force_mutable>(rel.left,r)
```

<a id="sym-1624532"></a>

## boost::bimaps::relation::detail::normal_storage::normal_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 70 · function

```
boost::bimaps::relation::detail::normal_storage::normal_storage()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1624533"></a>

## boost::bimaps::relation::detail::normal_storage::normal_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 72 · function

```
boost::bimaps::relation::detail::normal_storage::normal_storage(BOOST_DEDUCED_TYPENAME::boost::call_traits<first_type>::param_type f,BOOST_DEDUCED_TYPENAME::boost::call_traits<second_type>::param_type s)
```

AST · строки 72–77

```
77 Инициализирует — : first(f), second(s)
77 Пустое тело функции.
```

<a id="sym-1624534"></a>

## boost::bimaps::relation::detail::normal_storage::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 79 · function

```
BOOST_DEDUCED_TYPENAME base_::left_value_type & boost::bimaps::relation::detail::normal_storage::get_left()
```

Границы Ctags · строки 79–79

```
79 Возвращает first
```

<a id="sym-1624535"></a>

## boost::bimaps::relation::detail::normal_storage::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 80 · function

```
const BOOST_DEDUCED_TYPENAME base_::left_value_type & boost::bimaps::relation::detail::normal_storage::get_left() const
```

Границы Ctags · строки 80–80

```
80 Возвращает first
```

<a id="sym-1624536"></a>

## boost::bimaps::relation::detail::normal_storage::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 81 · function

```
BOOST_DEDUCED_TYPENAME base_::right_value_type & boost::bimaps::relation::detail::normal_storage::get_right()
```

Границы Ctags · строки 81–81

```
81 Возвращает second
```

<a id="sym-1624537"></a>

## boost::bimaps::relation::detail::normal_storage::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 82 · function

```
const BOOST_DEDUCED_TYPENAME base_::right_value_type & boost::bimaps::relation::detail::normal_storage::get_right() const
```

Границы Ctags · строки 82–82

```
82 Возвращает second
```

<a id="sym-1624538"></a>

## boost::bimaps::relation::detail::mirror_storage::mirror_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 107 · function

```
boost::bimaps::relation::detail::mirror_storage::mirror_storage()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1624539"></a>

## boost::bimaps::relation::detail::mirror_storage::mirror_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 109 · function

```
boost::bimaps::relation::detail::mirror_storage::mirror_storage(BOOST_DEDUCED_TYPENAME::boost::call_traits<first_type>::param_type f,BOOST_DEDUCED_TYPENAME::boost::call_traits<second_type>::param_type s)
```

AST · строки 109–112

```
112 Инициализирует — : second(s), first(f)
112 Пустое тело функции.
```

<a id="sym-1624540"></a>

## boost::bimaps::relation::detail::mirror_storage::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 114 · function

```
BOOST_DEDUCED_TYPENAME base_::left_value_type & boost::bimaps::relation::detail::mirror_storage::get_left()
```

Границы Ctags · строки 114–114

```
114 Возвращает second
```

<a id="sym-1624541"></a>

## boost::bimaps::relation::detail::mirror_storage::get_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 115 · function

```
const BOOST_DEDUCED_TYPENAME base_::left_value_type & boost::bimaps::relation::detail::mirror_storage::get_left() const
```

Границы Ctags · строки 115–115

```
115 Возвращает second
```

<a id="sym-1624542"></a>

## boost::bimaps::relation::detail::mirror_storage::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 116 · function

```
BOOST_DEDUCED_TYPENAME base_::right_value_type & boost::bimaps::relation::detail::mirror_storage::get_right()
```

Границы Ctags · строки 116–116

```
116 Возвращает first
```

<a id="sym-1624543"></a>

## boost::bimaps::relation::detail::mirror_storage::get_right

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 117 · function

```
const BOOST_DEDUCED_TYPENAME base_::right_value_type & boost::bimaps::relation::detail::mirror_storage::get_right() const
```

Границы Ctags · строки 117–117

```
117 Возвращает first
```

<a id="sym-1624544"></a>

## boost::bimaps::relation::detail::pair_info_hook::pair_info_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 177 · function

```
boost::bimaps::relation::detail::pair_info_hook::pair_info_hook()
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-1624545"></a>

## boost::bimaps::relation::detail::pair_info_hook::pair_info_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 179 · function

```
boost::bimaps::relation::detail::pair_info_hook::pair_info_hook(BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::first_type>::param_type f,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::second_type>::param_type s,BOOST_DEDUCED_TYPENAME::boost::call_traits<info_type>::param_type i=info_type ())
```

AST · строки 179–188

```
188 Инициализирует — : base_(f,s), info(i)
188 Пустое тело функции.
```

<a id="sym-1624546"></a>

## boost::bimaps::relation::detail::pair_info_hook::pair_info_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 191 · function

```
boost::bimaps::relation::detail::pair_info_hook::pair_info_hook(const Pair & p)
```

AST · строки 191–193

```
191 Инициализирует — : base_(p.first,p.second), info(p.info)
193 Пустое тело функции.
```

<a id="sym-1624547"></a>

## boost::bimaps::relation::detail::pair_info_hook::change_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 196 · function

```
void boost::bimaps::relation::detail::pair_info_hook::change_to(const Pair & p)
```

AST · строки 196–201

```
198 Записывает в base_::first значение p.first
199 Записывает в base_::second значение p.second
200 Записывает в info значение p.info
```

<a id="sym-1624548"></a>

## boost::bimaps::relation::detail::pair_info_hook::clear_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 203 · function

```
void boost::bimaps::relation::detail::pair_info_hook::clear_info()
```

AST · строки 203–206

```
205 Записывает в info значение info_type()
```

<a id="sym-1624549"></a>

## boost::bimaps::relation::detail::pair_info_hook::pair_info_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 221 · function

```
boost::bimaps::relation::detail::pair_info_hook::pair_info_hook()
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-1624550"></a>

## boost::bimaps::relation::detail::pair_info_hook::pair_info_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 223 · function

```
boost::bimaps::relation::detail::pair_info_hook::pair_info_hook(BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::first_type>::param_type f,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::second_type>::param_type s)
```

AST · строки 223–230

```
230 Инициализирует — : base_(f,s)
230 Пустое тело функции.
```

<a id="sym-1624551"></a>

## boost::bimaps::relation::detail::pair_info_hook::pair_info_hook

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 233 · function

```
boost::bimaps::relation::detail::pair_info_hook::pair_info_hook(const Pair & p)
```

AST · строки 233–234

```
233 Инициализирует — : base_(p.first,p.second)
234 Пустое тело функции.
```

<a id="sym-1624552"></a>

## boost::bimaps::relation::detail::pair_info_hook::change_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 237 · function

```
void boost::bimaps::relation::detail::pair_info_hook::change_to(const Pair & p)
```

AST · строки 237–241

```
239 Записывает в base_::first значение p.first
240 Записывает в base_::second значение p.second
```

<a id="sym-1624553"></a>

## boost::bimaps::relation::detail::pair_info_hook::clear_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 243 · function

```
void boost::bimaps::relation::detail::pair_info_hook::clear_info()
```

Границы Ctags · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-1624554"></a>

## boost::bimaps::relation::structured_pair::structured_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 294 · function

```
boost::bimaps::relation::structured_pair::structured_pair()
```

AST · строки 294–294

```
294 Пустое тело функции.
```

<a id="sym-1624555"></a>

## boost::bimaps::relation::structured_pair::structured_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 296 · function

```
boost::bimaps::relation::structured_pair::structured_pair(BOOST_DEDUCED_TYPENAME boost::call_traits<BOOST_DEDUCED_TYPENAME base_::first_type>::param_type f,BOOST_DEDUCED_TYPENAME boost::call_traits<BOOST_DEDUCED_TYPENAME base_::second_type>::param_type s)
```

AST · строки 296–300

```
300 Инициализирует — : base_(f,s)
300 Пустое тело функции.
```

<a id="sym-1624556"></a>

## boost::bimaps::relation::structured_pair::structured_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 302 · function

```
boost::bimaps::relation::structured_pair::structured_pair(BOOST_DEDUCED_TYPENAME boost::call_traits<BOOST_DEDUCED_TYPENAME base_::first_type>::param_type f,BOOST_DEDUCED_TYPENAME boost::call_traits<BOOST_DEDUCED_TYPENAME base_::second_type>::param_type s,BOOST_DEDUCED_TYPENAME boost::call_traits<BOOST_DEDUCED_TYPENAME base_::info_type>::param_type i)
```

AST · строки 302–308

```
308 Инициализирует — : base_(f,s,i)
308 Пустое тело функции.
```

<a id="sym-1624557"></a>

## boost::bimaps::relation::structured_pair::structured_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 311 · function

```
boost::bimaps::relation::structured_pair::structured_pair(const structured_pair<FirstType,SecondType,Info,OtherLayout> & p)
```

AST · строки 311–313

```
313 Инициализирует — : base_(p)
313 Пустое тело функции.
```

<a id="sym-1624558"></a>

## boost::bimaps::relation::structured_pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 316 · function

```
structured_pair & boost::bimaps::relation::structured_pair::operator =(const structured_pair<FirstType,SecondType,OtherLayout> & p)
```

Границы Ctags · строки 316–321

```
319 Вызывает base_::change_to(p)
320 Возвращает *this
```

<a id="sym-1624559"></a>

## boost::bimaps::relation::structured_pair::structured_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 324 · function

```
boost::bimaps::relation::structured_pair::structured_pair(const std::pair<First,Second> & p)
```

AST · строки 324–326

```
324 Инициализирует — : base_(p.first,p.second)
326 Пустое тело функции.
```

<a id="sym-1624560"></a>

## boost::bimaps::relation::structured_pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 329 · function

```
structured_pair & boost::bimaps::relation::structured_pair::operator =(const std::pair<First,Second> & p)
```

Границы Ctags · строки 329–335

```
331 Записывает в base_::first значение p.first
332 Записывает в base_::second значение p.second
333 Вызывает base_::clear_info()
334 Возвращает *this
```

<a id="sym-1624561"></a>

## boost::bimaps::relation::structured_pair::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 340 · function

```
const BOOST_DEDUCED_TYPENAME::boost::bimaps::relation::support::result_of::get<Tag,const structured_pair>::type boost::bimaps::relation::structured_pair::get() const
```

AST · строки 340–343

```
342 Возвращает ::boost::bimaps::relation::support::get<Tag>(*this)
```

<a id="sym-1624562"></a>

## boost::bimaps::relation::structured_pair::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 348 · function

```
BOOST_DEDUCED_TYPENAME::boost::bimaps::relation::support::result_of::get<Tag,structured_pair>::type boost::bimaps::relation::structured_pair::get()
```

AST · строки 348–351

```
350 Возвращает ::boost::bimaps::relation::support::get<Tag>(*this)
```

<a id="sym-1624563"></a>

## boost::bimaps::relation::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 357 · function

```
bool boost::bimaps::relation::operator ==(const structured_pair<FirstType,SecondType,Info,Layout1> & a,const structured_pair<FirstType,SecondType,Info,Layout2> & b)
```

AST · строки 357–362

```
360 Возвращает ( ( a.first == b.first ) && ( a.second == b.second ) )
```

<a id="sym-1624564"></a>

## boost::bimaps::relation::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 365 · function

```
bool boost::bimaps::relation::operator !=(const structured_pair<FirstType,SecondType,Info,Layout1> & a,const structured_pair<FirstType,SecondType,Info,Layout2> & b)
```

AST · строки 365–369

```
368 Возвращает ! ( a == b )
```

<a id="sym-1624565"></a>

## boost::bimaps::relation::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 372 · function

```
bool boost::bimaps::relation::operator <(const structured_pair<FirstType,SecondType,Info,Layout1> & a,const structured_pair<FirstType,SecondType,Info,Layout2> & b)
```

AST · строки 372–377

```
375 Возвращает ( ( a.first < b.first ) || (( a.first == b.first ) && ( a.second < b.second )))
```

<a id="sym-1624566"></a>

## boost::bimaps::relation::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 380 · function

```
bool boost::bimaps::relation::operator <=(const structured_pair<FirstType,SecondType,Info,Layout1> & a,const structured_pair<FirstType,SecondType,Info,Layout2> & b)
```

AST · строки 380–385

```
383 Возвращает ( ( a.first < b.first ) || (( a.first == b.first ) && ( a.second <= b.second )))
```

<a id="sym-1624567"></a>

## boost::bimaps::relation::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 388 · function

```
bool boost::bimaps::relation::operator >(const structured_pair<FirstType,SecondType,Info,Layout1> & a,const structured_pair<FirstType,SecondType,Info,Layout2> & b)
```

AST · строки 388–393

```
391 Возвращает ( ( a.first > b.first ) || (( a.first == b.first ) && ( a.second > b.second )))
```

<a id="sym-1624568"></a>

## boost::bimaps::relation::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 396 · function

```
bool boost::bimaps::relation::operator >=(const structured_pair<FirstType,SecondType,Info,Layout1> & a,const structured_pair<FirstType,SecondType,Info,Layout2> & b)
```

AST · строки 396–401

```
399 Возвращает ( ( a.first > b.first ) || (( a.first == b.first ) && ( a.second >= b.second )))
```

<a id="sym-1624569"></a>

## boost::bimaps::relation::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 406 · function

```
bool boost::bimaps::relation::operator ==(const structured_pair<FirstType,SecondType,Info,Layout> & a,const std::pair<F,S> & b)
```

AST · строки 406–411

```
409 Возвращает ( ( a.first == b.first ) && ( a.second == b.second ) )
```

<a id="sym-1624570"></a>

## boost::bimaps::relation::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 414 · function

```
bool boost::bimaps::relation::operator !=(const structured_pair<FirstType,SecondType,Info,Layout> & a,const std::pair<F,S> & b)
```

AST · строки 414–418

```
417 Возвращает ! ( a == b )
```

<a id="sym-1624571"></a>

## boost::bimaps::relation::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 421 · function

```
bool boost::bimaps::relation::operator <(const structured_pair<FirstType,SecondType,Info,Layout> & a,const std::pair<F,S> & b)
```

AST · строки 421–426

```
424 Возвращает ( ( a.first < b.first ) || (( a.first == b.first ) && ( a.second < b.second )))
```

<a id="sym-1624572"></a>

## boost::bimaps::relation::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 429 · function

```
bool boost::bimaps::relation::operator <=(const structured_pair<FirstType,SecondType,Info,Layout> & a,const std::pair<F,S> & b)
```

AST · строки 429–434

```
432 Возвращает ( ( a.first < b.first ) || (( a.first == b.first ) && ( a.second <= b.second )))
```

<a id="sym-1624573"></a>

## boost::bimaps::relation::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 437 · function

```
bool boost::bimaps::relation::operator >(const structured_pair<FirstType,SecondType,Info,Layout> & a,const std::pair<F,S> & b)
```

AST · строки 437–442

```
440 Возвращает ( ( a.first > b.first ) || (( a.first == b.first ) && ( a.second > b.second )))
```

<a id="sym-1624574"></a>

## boost::bimaps::relation::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 445 · function

```
bool boost::bimaps::relation::operator >=(const structured_pair<FirstType,SecondType,Info,Layout> & a,const std::pair<F,S> & b)
```

AST · строки 445–450

```
448 Возвращает ( ( a.first > b.first ) || (( a.first == b.first ) && ( a.second >= b.second )))
```

<a id="sym-1624575"></a>

## boost::bimaps::relation::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 455 · function

```
bool boost::bimaps::relation::operator ==(const std::pair<F,S> & a,const structured_pair<FirstType,SecondType,Info,Layout> & b)
```

AST · строки 455–460

```
458 Возвращает ( ( a.first == b.first ) && ( a.second == b.second ) )
```

<a id="sym-1624576"></a>

## boost::bimaps::relation::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 463 · function

```
bool boost::bimaps::relation::operator !=(const std::pair<F,S> & a,const structured_pair<FirstType,SecondType,Info,Layout> & b)
```

AST · строки 463–467

```
466 Возвращает ! ( a == b )
```

<a id="sym-1624577"></a>

## boost::bimaps::relation::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 470 · function

```
bool boost::bimaps::relation::operator <(const std::pair<F,S> & a,const structured_pair<FirstType,SecondType,Info,Layout> & b)
```

AST · строки 470–475

```
473 Возвращает ( ( a.first < b.first ) || (( a.first == b.first ) && ( a.second < b.second )))
```

<a id="sym-1624578"></a>

## boost::bimaps::relation::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 478 · function

```
bool boost::bimaps::relation::operator <=(const std::pair<F,S> & a,const structured_pair<FirstType,SecondType,Info,Layout> & b)
```

AST · строки 478–483

```
481 Возвращает ( ( a.first < b.first ) || (( a.first == b.first ) && ( a.second <= b.second )))
```

<a id="sym-1624579"></a>

## boost::bimaps::relation::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 486 · function

```
bool boost::bimaps::relation::operator >(const std::pair<F,S> & a,const structured_pair<FirstType,SecondType,Info,Layout> & b)
```

AST · строки 486–491

```
489 Возвращает ( ( a.first > b.first ) || (( a.first == b.first ) && ( a.second > b.second )))
```

<a id="sym-1624580"></a>

## boost::bimaps::relation::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 494 · function

```
bool boost::bimaps::relation::operator >=(const std::pair<F,S> & a,const structured_pair<FirstType,SecondType,Info,Layout> & b)
```

AST · строки 494–499

```
497 Возвращает ( ( a.first > b.first ) || (( a.first == b.first ) && ( a.second >= b.second )))
```

<a id="sym-1624581"></a>

## boost::bimaps::relation::detail::copy_with_first_replaced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 506 · function

```
structured_pair<FirstType,SecondType,Info,Layout> boost::bimaps::relation::detail::copy_with_first_replaced(structured_pair<FirstType,SecondType,Info,Layout> const & p,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME structured_pair<FirstType,SecondType,Info,Layout>::first_type>::param_type f)
```

AST · строки 506–512

```
511 Возвращает structured_pair<FirstType,SecondType,Info,Layout>(f,p.second,p.info)
```

<a id="sym-1624582"></a>

## boost::bimaps::relation::detail::copy_with_first_replaced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 516 · function

```
structured_pair<FirstType,SecondType,::boost::mpl::na,Layout> boost::bimaps::relation::detail::copy_with_first_replaced(structured_pair<FirstType,SecondType,::boost::mpl::na,Layout> const & p,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME structured_pair<FirstType,SecondType,::boost::mpl::na,Layout>::first_type>::param_type f)
```

AST · строки 516–522

```
521 Возвращает structured_pair<FirstType,SecondType,::boost::mpl::na,Layout>(f,p.second)
```

<a id="sym-1624583"></a>

## boost::bimaps::relation::detail::copy_with_second_replaced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 526 · function

```
structured_pair<FirstType,SecondType,Info,Layout> boost::bimaps::relation::detail::copy_with_second_replaced(structured_pair<FirstType,SecondType,Info,Layout> const & p,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME structured_pair<FirstType,SecondType,Info,Layout>::second_type>::param_type s)
```

AST · строки 526–532

```
531 Возвращает structured_pair<FirstType,SecondType,Info,Layout>(p.first,s,p.info)
```

<a id="sym-1624584"></a>

## boost::bimaps::relation::detail::copy_with_second_replaced

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/structured_pair.hpp, строка 536 · function

```
structured_pair<FirstType,SecondType,::boost::mpl::na,Layout> boost::bimaps::relation::detail::copy_with_second_replaced(structured_pair<FirstType,SecondType,::boost::mpl::na,Layout> const & p,BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME structured_pair<FirstType,SecondType,::boost::mpl::na,Layout>::second_type>::param_type s)
```

AST · строки 536–542

```
541 Возвращает structured_pair<FirstType,SecondType,::boost::mpl::na,Layout>(p.first,s)
```

<a id="sym-1624585"></a>

## boost::bimaps::relation::support::data_extractor_implementation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/support/data_extractor.hpp, строка 47 · function

```
BOOST_DEDUCED_TYPENAME Relation::left_value_type const & boost::bimaps::relation::support::data_extractor_implementation::operator ()(Relation const & rel) const
```

AST · строки 47–50

```
49 Возвращает rel.left
```

<a id="sym-1624586"></a>

## boost::bimaps::relation::support::data_extractor_implementation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/support/data_extractor.hpp, строка 53 · function

```
BOOST_DEDUCED_TYPENAME Relation::left_value_type & boost::bimaps::relation::support::data_extractor_implementation::operator ()(Relation & rel) const
```

AST · строки 53–56

```
55 Возвращает rel.left
```

<a id="sym-1624587"></a>

## boost::bimaps::relation::support::data_extractor_implementation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/support/data_extractor.hpp, строка 66 · function

```
BOOST_DEDUCED_TYPENAME Relation::right_value_type const & boost::bimaps::relation::support::data_extractor_implementation::operator ()(Relation const & rel) const
```

AST · строки 66–69

```
68 Возвращает rel.right
```

<a id="sym-1624588"></a>

## boost::bimaps::relation::support::data_extractor_implementation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/support/data_extractor.hpp, строка 72 · function

```
BOOST_DEDUCED_TYPENAME Relation::right_value_type & boost::bimaps::relation::support::data_extractor_implementation::operator ()(Relation & rel) const
```

AST · строки 72–75

```
74 Возвращает rel.right
```

<a id="sym-1624589"></a>

## boost::bimaps::relation::support::both_keys_extractor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/support/data_extractor.hpp, строка 94 · function

```
const result_type & boost::bimaps::relation::support::both_keys_extractor::operator ()(const Relation & rel) const
```

Границы Ctags · строки 94–97

```
96 Возвращает rel
```

<a id="sym-1624590"></a>

## boost::bimaps::relation::support::both_keys_extractor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/support/data_extractor.hpp, строка 99 · function

```
result_type & boost::bimaps::relation::support::both_keys_extractor::operator ()(Relation & rel) const
```

Границы Ctags · строки 99–102

```
101 Возвращает rel
```

<a id="sym-1624591"></a>

## boost::bimaps::relation::support::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/support/get.hpp, строка 44 · prototype

```
BOOST_DEDUCED_TYPENAME result_of::get<Tag,SymmetricType>::type boost::bimaps::relation::support::get(SymmetricType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624592"></a>

## boost::bimaps::relation::support::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/support/get.hpp, строка 116 · function

```
BOOST_DEDUCED_TYPENAME result_of::get<::boost::bimaps::relation::member_at::info,SymmetricType>::type boost::bimaps::relation::support::detail::get(::boost::bimaps::relation::member_at::info,SymmetricType & rel)
```

AST · строки 116–119

```
118 Возвращает rel.info
```

<a id="sym-1624593"></a>

## boost::bimaps::relation::support::get_pair_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/support/get_pair_functor.hpp, строка 43 · function

```
BOOST_DEDUCED_TYPENAME result_of::pair_by<Tag,Relation>::type boost::bimaps::relation::support::get_pair_functor::operator ()(Relation & r) const
```

AST · строки 43–46

```
45 Возвращает pair_by<Tag>(r)
```

<a id="sym-1624594"></a>

## boost::bimaps::relation::support::get_pair_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/support/get_pair_functor.hpp, строка 49 · function

```
BOOST_DEDUCED_TYPENAME result_of::pair_by<Tag,const Relation>::type boost::bimaps::relation::support::get_pair_functor::operator ()(const Relation & r) const
```

AST · строки 49–52

```
51 Возвращает pair_by<Tag>(r)
```

<a id="sym-1624595"></a>

## boost::bimaps::relation::support::get_above_view_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/support/get_pair_functor.hpp, строка 66 · function

```
BOOST_DEDUCED_TYPENAME Relation::above_view & boost::bimaps::relation::support::get_above_view_functor::operator ()(Relation & r) const
```

Возвращает результат r.get_view без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает r.get_view()
```

<a id="sym-1624596"></a>

## boost::bimaps::relation::support::get_above_view_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/support/get_pair_functor.hpp, строка 72 · function

```
const BOOST_DEDUCED_TYPENAME Relation::above_view & boost::bimaps::relation::support::get_above_view_functor::operator ()(const Relation & r) const
```

Возвращает результат r.get_view без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает r.get_view()
```

<a id="sym-1624597"></a>

## boost::bimaps::relation::support::pair_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/relation/support/pair_by.hpp, строка 38 · prototype

```
BOOST_DEDUCED_TYPENAME result_of::pair_by<Tag,Relation>::type boost::bimaps::relation::support::pair_by(Relation & rel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624598"></a>

## boost::bimaps::set_of::lazy_concept_checked::BOOST_CLASS_REQUIRE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/set_of.hpp, строка 129 · prototype

```
boost::bimaps::set_of::lazy_concept_checked::BOOST_CLASS_REQUIRE(value_type,boost,AssignableConcept)
```

[Одноимённые определения макроса](macros.md#macro-57)

<a id="sym-1624599"></a>

## boost::bimaps::set_of::lazy_concept_checked::BOOST_CLASS_REQUIRE4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/set_of.hpp, строка 132 · prototype

```
boost::bimaps::set_of::lazy_concept_checked::BOOST_CLASS_REQUIRE4(key_compare,bool,value_type,value_type,boost,BinaryFunctionConcept)
```

[Одноимённые определения макроса](macros.md#macro-59)

<a id="sym-1624600"></a>

## boost::bimaps::support::map_by

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/support/map_by.hpp, строка 54 · prototype

```
BOOST_DEDUCED_TYPENAME result_of::map_by<Tag,Bimap>::type boost::bimaps::support::map_by(Bimap & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624601"></a>

## boost::bimaps::unconstrained_set_of::lazy_concept_checked::BOOST_CLASS_REQUIRE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/unconstrained_set_of.hpp, строка 75 · prototype

```
boost::bimaps::unconstrained_set_of::lazy_concept_checked::BOOST_CLASS_REQUIRE(value_type,boost,AssignableConcept)
```

[Одноимённые определения макроса](macros.md#macro-57)

<a id="sym-1624602"></a>

## boost::bimaps::unordered_multiset_of::lazy_concept_checked::BOOST_CLASS_REQUIRE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/unordered_multiset_of.hpp, строка 142 · prototype

```
boost::bimaps::unordered_multiset_of::lazy_concept_checked::BOOST_CLASS_REQUIRE(value_type,boost,AssignableConcept)
```

[Одноимённые определения макроса](macros.md#macro-57)

<a id="sym-1624603"></a>

## boost::bimaps::unordered_multiset_of::lazy_concept_checked::BOOST_CLASS_REQUIRE3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/unordered_multiset_of.hpp, строка 145 · prototype

```
boost::bimaps::unordered_multiset_of::lazy_concept_checked::BOOST_CLASS_REQUIRE3(hasher,std::size_t,value_type,boost,UnaryFunctionConcept)
```

[Одноимённые определения макроса](macros.md#macro-58)

<a id="sym-1624604"></a>

## boost::bimaps::unordered_multiset_of::lazy_concept_checked::BOOST_CLASS_REQUIRE4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/unordered_multiset_of.hpp, строка 148 · prototype

```
boost::bimaps::unordered_multiset_of::lazy_concept_checked::BOOST_CLASS_REQUIRE4(key_equal,bool,value_type,value_type,boost,BinaryFunctionConcept)
```

[Одноимённые определения макроса](macros.md#macro-59)

<a id="sym-1624605"></a>

## boost::bimaps::unordered_set_of::lazy_concept_checked::BOOST_CLASS_REQUIRE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/unordered_set_of.hpp, строка 139 · prototype

```
boost::bimaps::unordered_set_of::lazy_concept_checked::BOOST_CLASS_REQUIRE(value_type,boost,AssignableConcept)
```

[Одноимённые определения макроса](macros.md#macro-57)

<a id="sym-1624606"></a>

## boost::bimaps::unordered_set_of::lazy_concept_checked::BOOST_CLASS_REQUIRE3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/unordered_set_of.hpp, строка 142 · prototype

```
boost::bimaps::unordered_set_of::lazy_concept_checked::BOOST_CLASS_REQUIRE3(hasher,std::size_t,value_type,boost,UnaryFunctionConcept)
```

[Одноимённые определения макроса](macros.md#macro-58)

<a id="sym-1624607"></a>

## boost::bimaps::unordered_set_of::lazy_concept_checked::BOOST_CLASS_REQUIRE4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/unordered_set_of.hpp, строка 145 · prototype

```
boost::bimaps::unordered_set_of::lazy_concept_checked::BOOST_CLASS_REQUIRE4(key_equal,bool,value_type,value_type,boost,BinaryFunctionConcept)
```

[Одноимённые определения макроса](macros.md#macro-59)

<a id="sym-1624608"></a>

## boost::bimaps::vector_of::lazy_concept_checked::BOOST_CLASS_REQUIRE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/vector_of.hpp, строка 121 · prototype

```
boost::bimaps::vector_of::lazy_concept_checked::BOOST_CLASS_REQUIRE(value_type,boost,AssignableConcept)
```

[Одноимённые определения макроса](macros.md#macro-57)

<a id="sym-1624609"></a>

## boost::bimaps::views::list_map_view::list_map_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/list_map_view.hpp, строка 94 · function

```
boost::bimaps::views::list_map_view::list_map_view(BOOST_DEDUCED_TYPENAME base_::base_type & c)
```

AST · строки 94–95

```
94 Инициализирует — : base_(c)
95 Пустое тело функции.
```

<a id="sym-1624610"></a>

## boost::bimaps::views::list_map_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/list_map_view.hpp, строка 97 · function

```
list_map_view & boost::bimaps::views::list_map_view::operator =(const list_map_view & v)
```

Границы Ctags · строки 97–101

```
99 Записывает в this->base() значение v.base()
100 Возвращает *this
```

<a id="sym-1624611"></a>

## boost::bimaps::views::list_map_view::BOOST_BIMAP_VIEW_FRONT_BACK_IMPLEMENTATION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/list_map_view.hpp, строка 105 · function

```
base_ boost::bimaps::views::list_map_view::BOOST_BIMAP_VIEW_FRONT_BACK_IMPLEMENTATION(base_)
```

Границы Ctags с фрагментами · строки 105–118

```
112 Вызывает this->base().relocate( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(position), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(i) )
```

<a id="sym-1624612"></a>

## boost::bimaps::views::list_map_view::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/list_map_view.hpp, строка 120 · function

```
void boost::bimaps::views::list_map_view::relocate(BOOST_DEDUCED_TYPENAME base_::iterator position,BOOST_DEDUCED_TYPENAME base_::iterator first,BOOST_DEDUCED_TYPENAME base_::iterator last)
```

AST с фрагментами · строки 120–132

```
124 Вызывает this->base().relocate( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(position), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(first), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(last) )
```

<a id="sym-1624613"></a>

## boost::bimaps::views::list_set_view::list_set_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/list_set_view.hpp, строка 61 · function

```
boost::bimaps::views::list_set_view::list_set_view(BOOST_DEDUCED_TYPENAME base_::base_type & c)
```

AST · строки 61–62

```
61 Инициализирует — : base_(c)
62 Пустое тело функции.
```

<a id="sym-1624614"></a>

## boost::bimaps::views::list_set_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/list_set_view.hpp, строка 64 · function

```
list_set_view & boost::bimaps::views::list_set_view::operator =(const list_set_view & v)
```

Границы Ctags · строки 64–68

```
66 Записывает в this->base() значение v.base()
67 Возвращает *this
```

<a id="sym-1624615"></a>

## boost::bimaps::views::list_set_view::BOOST_BIMAP_VIEW_FRONT_BACK_IMPLEMENTATION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/list_set_view.hpp, строка 72 · function

```
base_ boost::bimaps::views::list_set_view::BOOST_BIMAP_VIEW_FRONT_BACK_IMPLEMENTATION(base_)
```

Границы Ctags с фрагментами · строки 72–85

```
79 Вызывает this->base().relocate( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(position), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(i) )
```

<a id="sym-1624616"></a>

## boost::bimaps::views::list_set_view::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/list_set_view.hpp, строка 87 · function

```
void boost::bimaps::views::list_set_view::relocate(BOOST_DEDUCED_TYPENAME base_::iterator position,BOOST_DEDUCED_TYPENAME base_::iterator first,BOOST_DEDUCED_TYPENAME base_::iterator last)
```

AST с фрагментами · строки 87–99

```
91 Вызывает this->base().relocate( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(position), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(first), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(last) )
```

<a id="sym-1624617"></a>

## boost::bimaps::views::map_view::map_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/map_view.hpp, строка 69 · function

```
boost::bimaps::views::map_view::map_view(BOOST_DEDUCED_TYPENAME base_::base_type & c)
```

AST · строки 69–69

```
69 Инициализирует — : base_(c)
69 Пустое тело функции.
```

<a id="sym-1624618"></a>

## boost::bimaps::views::map_view::BOOST_BIMAP_MAP_VIEW_RANGE_IMPLEMENTATION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/map_view.hpp, строка 74 · function

```
boost::bimaps::views::map_view::BOOST_BIMAP_MAP_VIEW_RANGE_IMPLEMENTATION(base_)
```

Границы Ctags · строки 74–80

```
78 Записывает в this->base() значение v.base()
79 Возвращает *this
```

<a id="sym-1624619"></a>

## boost::bimaps::views::map_view::info_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/map_view.hpp, строка 86 · function

```
const info_type & boost::bimaps::views::map_view::info_at(const CompatibleKey & k) const
```

Границы Ctags с фрагментами · строки 86–96

```
88 Объявляет — BOOST_DEDUCED_TYPENAME base_::const_iterator iter = this->find(k);
89 Если ( iter == this->end() )
91   Вызывает ::boost::throw_exception( std::out_of_range("bimap<>: invalid key") )
95 Возвращает iter->info
```

<a id="sym-1624620"></a>

## boost::bimaps::views::map_view::info_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/map_view.hpp, строка 99 · function

```
info_type & boost::bimaps::views::map_view::info_at(const CompatibleKey & k)
```

Границы Ctags с фрагментами · строки 99–109

```
101 Объявляет — BOOST_DEDUCED_TYPENAME base_::iterator iter = this->find(k);
102 Если ( iter == this->end() )
104   Вызывает ::boost::throw_exception( std::out_of_range("bimap<>: invalid key") )
108 Возвращает iter->info
```

<a id="sym-1624621"></a>

## boost::bimaps::views::multimap_view::multimap_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/multimap_view.hpp, строка 64 · function

```
boost::bimaps::views::multimap_view::multimap_view(BOOST_DEDUCED_TYPENAME base_::base_type & c)
```

AST · строки 64–65

```
65 Инициализирует — : base_(c)
65 Пустое тело функции.
```

<a id="sym-1624622"></a>

## boost::bimaps::views::multimap_view::BOOST_BIMAP_MAP_VIEW_RANGE_IMPLEMENTATION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/multimap_view.hpp, строка 67 · function

```
boost::bimaps::views::multimap_view::BOOST_BIMAP_MAP_VIEW_RANGE_IMPLEMENTATION(base_)
```

Границы Ctags · строки 67–73

```
71 Записывает в this->base() значение v.base()
72 Возвращает *this
```

<a id="sym-1624623"></a>

## boost::bimaps::views::multiset_view::multiset_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/multiset_view.hpp, строка 64 · function

```
boost::bimaps::views::multiset_view::multiset_view(BOOST_DEDUCED_TYPENAME base_::base_type & c)
```

AST · строки 64–64

```
64 Инициализирует — : base_(c)
64 Пустое тело функции.
```

<a id="sym-1624624"></a>

## boost::bimaps::views::multiset_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/multiset_view.hpp, строка 96 · function

```
multiset_view & boost::bimaps::views::multiset_view::operator =(const multiset_view & v)
```

Границы Ctags · строки 96–99

```
98 Записывает в this->base() значение v.base()
98 Возвращает *this
```

<a id="sym-1624625"></a>

## boost::bimaps::views::set_view::set_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/set_view.hpp, строка 60 · function

```
boost::bimaps::views::set_view::set_view(BOOST_DEDUCED_TYPENAME base_::base_type & c)
```

AST · строки 60–60

```
60 Инициализирует — : base_(c)
60 Пустое тело функции.
```

<a id="sym-1624626"></a>

## boost::bimaps::views::set_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/set_view.hpp, строка 92 · function

```
set_view & boost::bimaps::views::set_view::operator =(const set_view & v)
```

Границы Ctags · строки 92–96

```
94 Записывает в this->base() значение v.base()
95 Возвращает *this
```

<a id="sym-1624627"></a>

## boost::bimaps::views::unconstrained_map_view::unconstrained_map_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/unconstrained_map_view.hpp, строка 32 · function

```
boost::bimaps::views::unconstrained_map_view::unconstrained_map_view(const T &)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1624628"></a>

## boost::bimaps::views::unconstrained_set_view::unconstrained_set_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/unconstrained_set_view.hpp, строка 32 · function

```
boost::bimaps::views::unconstrained_set_view::unconstrained_set_view(const T &)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1624629"></a>

## boost::bimaps::views::unordered_map_view::unordered_map_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/unordered_map_view.hpp, строка 85 · function

```
boost::bimaps::views::unordered_map_view::unordered_map_view(BOOST_DEDUCED_TYPENAME base_::base_type & c)
```

AST · строки 85–86

```
86 Инициализирует — : base_(c)
86 Пустое тело функции.
```

<a id="sym-1624630"></a>

## boost::bimaps::views::unordered_map_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/unordered_map_view.hpp, строка 91 · function

```
unordered_map_view & boost::bimaps::views::unordered_map_view::operator =(const unordered_map_view & v)
```

Границы Ctags · строки 91–95

```
93 Записывает в this->base() значение v.base()
94 Возвращает *this
```

<a id="sym-1624631"></a>

## boost::bimaps::views::unordered_map_view::info_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/unordered_map_view.hpp, строка 101 · function

```
const info_type & boost::bimaps::views::unordered_map_view::info_at(const CompatibleKey & k) const
```

Границы Ctags с фрагментами · строки 101–111

```
103 Объявляет — BOOST_DEDUCED_TYPENAME base_::const_iterator iter = this->find(k);
104 Если ( iter == this->end() )
106   Вызывает ::boost::throw_exception( std::out_of_range("bimap<>: invalid key") )
110 Возвращает iter->info
```

<a id="sym-1624632"></a>

## boost::bimaps::views::unordered_map_view::info_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/unordered_map_view.hpp, строка 114 · function

```
info_type & boost::bimaps::views::unordered_map_view::info_at(const CompatibleKey & k)
```

Границы Ctags с фрагментами · строки 114–124

```
116 Объявляет — BOOST_DEDUCED_TYPENAME base_::iterator iter = this->find(k);
117 Если ( iter == this->end() )
119   Вызывает ::boost::throw_exception( std::out_of_range("bimap<>: invalid key") )
123 Возвращает iter->info
```

<a id="sym-1624633"></a>

## boost::bimaps::views::unordered_multimap_view::unordered_multimap_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/unordered_multimap_view.hpp, строка 77 · function

```
boost::bimaps::views::unordered_multimap_view::unordered_multimap_view(BOOST_DEDUCED_TYPENAME base_::base_type & c)
```

AST · строки 77–78

```
78 Инициализирует — : base_(c)
78 Пустое тело функции.
```

<a id="sym-1624634"></a>

## boost::bimaps::views::unordered_multimap_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/unordered_multimap_view.hpp, строка 82 · function

```
BOOST_BIMAP_NON_UNIQUE_VIEW_INSERT_FUNCTIONS unordered_multimap_view & boost::bimaps::views::unordered_multimap_view::operator =(const unordered_multimap_view & v)
```

Границы Ctags · строки 82–86

```
84 Записывает в this->base() значение v.base()
85 Возвращает *this
```

<a id="sym-1624635"></a>

## boost::bimaps::views::unordered_multiset_view::unordered_multiset_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/unordered_multiset_view.hpp, строка 64 · function

```
boost::bimaps::views::unordered_multiset_view::unordered_multiset_view(BOOST_DEDUCED_TYPENAME base_::base_type & c)
```

AST · строки 64–65

```
65 Инициализирует — : base_(c)
65 Пустое тело функции.
```

<a id="sym-1624636"></a>

## boost::bimaps::views::unordered_multiset_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/unordered_multiset_view.hpp, строка 69 · function

```
BOOST_BIMAP_NON_UNIQUE_VIEW_INSERT_FUNCTIONS unordered_multiset_view & boost::bimaps::views::unordered_multiset_view::operator =(const unordered_multiset_view & v)
```

Границы Ctags · строки 69–73

```
71 Записывает в this->base() значение v.base()
72 Возвращает *this
```

<a id="sym-1624637"></a>

## boost::bimaps::views::unordered_set_view::unordered_set_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/unordered_set_view.hpp, строка 62 · function

```
boost::bimaps::views::unordered_set_view::unordered_set_view(BOOST_DEDUCED_TYPENAME base_::base_type & c)
```

AST · строки 62–63

```
63 Инициализирует — : base_(c)
63 Пустое тело функции.
```

<a id="sym-1624638"></a>

## boost::bimaps::views::unordered_set_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/unordered_set_view.hpp, строка 65 · function

```
unordered_set_view & boost::bimaps::views::unordered_set_view::operator =(const unordered_set_view & v)
```

Границы Ctags · строки 65–69

```
67 Записывает в this->base() значение v.base()
68 Возвращает *this
```

<a id="sym-1624639"></a>

## boost::bimaps::views::vector_map_view::vector_map_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 70 · function

```
boost::bimaps::views::vector_map_view::vector_map_view(BOOST_DEDUCED_TYPENAME base_::base_type & c)
```

AST · строки 70–71

```
70 Инициализирует — : base_(c)
71 Пустое тело функции.
```

<a id="sym-1624640"></a>

## boost::bimaps::views::vector_map_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 73 · function

```
vector_map_view & boost::bimaps::views::vector_map_view::operator =(const vector_map_view & v)
```

Границы Ctags · строки 73–77

```
75 Записывает в this->base() значение v.base()
76 Возвращает *this
```

<a id="sym-1624641"></a>

## boost::bimaps::views::vector_map_view::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 80 · function

```
BOOST_DEDUCED_TYPENAME base_::const_reference boost::bimaps::views::vector_map_view::operator [](BOOST_DEDUCED_TYPENAME base_::size_type n) const
```

AST с фрагментами · строки 80–85

```
82 Возвращает this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>()( this->base().operator[](n) )
```

<a id="sym-1624642"></a>

## boost::bimaps::views::vector_map_view::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 88 · function

```
BOOST_DEDUCED_TYPENAME base_::const_reference boost::bimaps::views::vector_map_view::at(BOOST_DEDUCED_TYPENAME base_::size_type n) const
```

AST с фрагментами · строки 88–93

```
90 Возвращает this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>()( this->base().at(n) )
```

<a id="sym-1624643"></a>

## boost::bimaps::views::vector_map_view::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 96 · function

```
BOOST_DEDUCED_TYPENAME base_::reference boost::bimaps::views::vector_map_view::operator [](BOOST_DEDUCED_TYPENAME base_::size_type n)
```

AST с фрагментами · строки 96–102

```
98 Возвращает this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>()( const_cast<BOOST_DEDUCED_TYPENAME base_::base_type::value_type &>( this->base().operator[](n) ))
```

<a id="sym-1624644"></a>

## boost::bimaps::views::vector_map_view::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 105 · function

```
BOOST_DEDUCED_TYPENAME base_::reference boost::bimaps::views::vector_map_view::at(BOOST_DEDUCED_TYPENAME base_::size_type n)
```

AST с фрагментами · строки 105–111

```
107 Возвращает this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>()( const_cast<BOOST_DEDUCED_TYPENAME base_::base_type::value_type &>( this->base().at(n) ))
```

<a id="sym-1624645"></a>

## boost::bimaps::views::vector_map_view::BOOST_BIMAP_VIEW_FRONT_BACK_IMPLEMENTATION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 115 · function

```
base_ boost::bimaps::views::vector_map_view::BOOST_BIMAP_VIEW_FRONT_BACK_IMPLEMENTATION(base_)
```

Границы Ctags с фрагментами · строки 115–126

```
121 Вызывает this->base().splice( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(position), x.base() )
```

<a id="sym-1624646"></a>

## boost::bimaps::views::vector_map_view::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 128 · function

```
void boost::bimaps::views::vector_map_view::splice(BOOST_DEDUCED_TYPENAME base_::iterator position,vector_map_view & x,BOOST_DEDUCED_TYPENAME base_::iterator i)
```

AST с фрагментами · строки 128–139

```
132 Вызывает this->base().splice( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(position), x.base(), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(i) )
```

<a id="sym-1624647"></a>

## boost::bimaps::views::vector_map_view::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 141 · function

```
void boost::bimaps::views::vector_map_view::splice(BOOST_DEDUCED_TYPENAME base_::iterator position,vector_map_view & x,BOOST_DEDUCED_TYPENAME base_::iterator first,BOOST_DEDUCED_TYPENAME base_::iterator last)
```

AST с фрагментами · строки 141–155

```
146 Вызывает this->base().splice( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(position), x.base(), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(first), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(last) )
```

<a id="sym-1624648"></a>

## boost::bimaps::views::vector_map_view::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 157 · function

```
void boost::bimaps::views::vector_map_view::remove(BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::value_type>::param_type value)
```

AST с фрагментами · строки 157–164

```
160 Вызывает this->base().remove( this->template functor< BOOST_DEDUCED_TYPENAME base_::value_to_base>()(value) )
```

<a id="sym-1624649"></a>

## boost::bimaps::views::vector_map_view::remove_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 167 · function

```
void boost::bimaps::views::vector_map_view::remove_if(Predicate pred)
```

AST с фрагментами · строки 167–178

```
169 Вызывает this->base().remove_if( ::boost::bimaps::container_adaptor::detail::unary_check_adaptor < Predicate, BOOST_DEDUCED_TYPENAME base_::base_type::value_type, key_from_base_value >( pred, key_from_base_value() ) )
```

<a id="sym-1624650"></a>

## boost::bimaps::views::vector_map_view::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 180 · function

```
void boost::bimaps::views::vector_map_view::unique()
```

AST с фрагментами · строки 180–192

```
182 Вызывает this->base().unique( ::boost::bimaps::container_adaptor::detail::comparison_adaptor < std::equal_to<BOOST_DEDUCED_TYPENAME base_::key_type>, BOOST_DEDUCED_TYPENAME base_::base_type::value_type, key_from_base_value >(std::equal_to<BOOST_DEDUCED_TYPENAME base_::key_type>(), key_from_base_value() ) )
```

<a id="sym-1624651"></a>

## boost::bimaps::views::vector_map_view::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 195 · function

```
void boost::bimaps::views::vector_map_view::unique(BinaryPredicate binary_pred)
```

AST с фрагментами · строки 195–206

```
197 Вызывает this->base().unique( ::boost::bimaps::container_adaptor::detail::comparison_adaptor < BinaryPredicate, BOOST_DEDUCED_TYPENAME base_::base_type::value_type, key_from_base_value >( binary_pred, key_from_base_value() ) )
```

<a id="sym-1624652"></a>

## boost::bimaps::views::vector_map_view::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 208 · function

```
void boost::bimaps::views::vector_map_view::merge(vector_map_view & x)
```

AST с фрагментами · строки 208–220

```
210 Вызывает this->base().merge(x.base(), ::boost::bimaps::container_adaptor::detail::comparison_adaptor < std::less<BOOST_DEDUCED_TYPENAME base_::key_type>, BOOST_DEDUCED_TYPENAME base_::base_type::value_type, key_from_base_value >( std::less<BOOST_DEDUCED_TYPENAME base_::key_type>(), key_from_base_value() ) )
```

<a id="sym-1624653"></a>

## boost::bimaps::views::vector_map_view::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 223 · function

```
void boost::bimaps::views::vector_map_view::merge(vector_map_view & x,Compare comp)
```

AST с фрагментами · строки 223–234

```
225 Вызывает this->base().merge(x.base(), ::boost::bimaps::container_adaptor::detail::comparison_adaptor < Compare, BOOST_DEDUCED_TYPENAME base_::base_type::value_type, key_from_base_value >( comp, key_from_base_value() ) )
```

<a id="sym-1624654"></a>

## boost::bimaps::views::vector_map_view::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 236 · function

```
void boost::bimaps::views::vector_map_view::sort()
```

AST с фрагментами · строки 236–248

```
238 Вызывает this->base().sort( ::boost::bimaps::container_adaptor::detail::comparison_adaptor < std::less<BOOST_DEDUCED_TYPENAME base_::key_type>, BOOST_DEDUCED_TYPENAME base_::base_type::value_type, key_from_base_value >( std::less<BOOST_DEDUCED_TYPENAME base_::key_type>(), key_from_base_value() ) )
```

<a id="sym-1624655"></a>

## boost::bimaps::views::vector_map_view::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 251 · function

```
void boost::bimaps::views::vector_map_view::sort(Compare comp)
```

AST с фрагментами · строки 251–262

```
253 Вызывает this->base().sort( ::boost::bimaps::container_adaptor::detail::comparison_adaptor < Compare, BOOST_DEDUCED_TYPENAME base_::base_type::value_type, key_from_base_value >( comp, key_from_base_value() ) )
```

<a id="sym-1624656"></a>

## boost::bimaps::views::vector_map_view::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 264 · function

```
void boost::bimaps::views::vector_map_view::reverse()
```

AST · строки 264–267

```
266 Вызывает this->base().reverse()
```

<a id="sym-1624657"></a>

## boost::bimaps::views::vector_map_view::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 271 · function

```
void boost::bimaps::views::vector_map_view::relocate(BOOST_DEDUCED_TYPENAME base_::iterator position,BOOST_DEDUCED_TYPENAME base_::iterator i)
```

AST с фрагментами · строки 271–280

```
274 Вызывает this->base().relocate( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(position), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(i) )
```

<a id="sym-1624658"></a>

## boost::bimaps::views::vector_map_view::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_map_view.hpp, строка 282 · function

```
void boost::bimaps::views::vector_map_view::relocate(BOOST_DEDUCED_TYPENAME base_::iterator position,BOOST_DEDUCED_TYPENAME base_::iterator first,BOOST_DEDUCED_TYPENAME base_::iterator last)
```

AST с фрагментами · строки 282–294

```
286 Вызывает this->base().relocate( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(position), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(first), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(last) )
```

<a id="sym-1624659"></a>

## boost::bimaps::views::vector_set_view::vector_set_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 62 · function

```
boost::bimaps::views::vector_set_view::vector_set_view(BOOST_DEDUCED_TYPENAME base_::base_type & c)
```

AST · строки 62–63

```
62 Инициализирует — : base_(c)
63 Пустое тело функции.
```

<a id="sym-1624660"></a>

## boost::bimaps::views::vector_set_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 65 · function

```
vector_set_view & boost::bimaps::views::vector_set_view::operator =(const vector_set_view & v)
```

Границы Ctags · строки 65–69

```
67 Записывает в this->base() значение v.base()
68 Возвращает *this
```

<a id="sym-1624661"></a>

## boost::bimaps::views::vector_set_view::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 72 · function

```
BOOST_DEDUCED_TYPENAME base_::const_reference boost::bimaps::views::vector_set_view::operator [](BOOST_DEDUCED_TYPENAME base_::size_type n) const
```

AST с фрагментами · строки 72–77

```
74 Возвращает this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>()( this->base().operator[](n) )
```

<a id="sym-1624662"></a>

## boost::bimaps::views::vector_set_view::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 80 · function

```
BOOST_DEDUCED_TYPENAME base_::const_reference boost::bimaps::views::vector_set_view::at(BOOST_DEDUCED_TYPENAME base_::size_type n) const
```

AST с фрагментами · строки 80–85

```
82 Возвращает this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>()( this->base().at(n) )
```

<a id="sym-1624663"></a>

## boost::bimaps::views::vector_set_view::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 88 · function

```
BOOST_DEDUCED_TYPENAME base_::reference boost::bimaps::views::vector_set_view::operator [](BOOST_DEDUCED_TYPENAME base_::size_type n)
```

AST с фрагментами · строки 88–94

```
90 Возвращает this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>()( const_cast<BOOST_DEDUCED_TYPENAME base_::base_type::value_type &>( this->base().operator[](n) ))
```

<a id="sym-1624664"></a>

## boost::bimaps::views::vector_set_view::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 97 · function

```
BOOST_DEDUCED_TYPENAME base_::reference boost::bimaps::views::vector_set_view::at(BOOST_DEDUCED_TYPENAME base_::size_type n)
```

AST с фрагментами · строки 97–103

```
99 Возвращает this->template functor<BOOST_DEDUCED_TYPENAME base_::value_from_base>()( const_cast<BOOST_DEDUCED_TYPENAME base_::base_type::value_type &>( this->base().at(n) ))
```

<a id="sym-1624665"></a>

## boost::bimaps::views::vector_set_view::BOOST_BIMAP_VIEW_FRONT_BACK_IMPLEMENTATION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 107 · function

```
base_ boost::bimaps::views::vector_set_view::BOOST_BIMAP_VIEW_FRONT_BACK_IMPLEMENTATION(base_)
```

Границы Ctags с фрагментами · строки 107–119

```
114 Вызывает this->base().splice( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(position), x.base() )
```

<a id="sym-1624666"></a>

## boost::bimaps::views::vector_set_view::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 121 · function

```
void boost::bimaps::views::vector_set_view::splice(BOOST_DEDUCED_TYPENAME base_::iterator position,vector_set_view & x,BOOST_DEDUCED_TYPENAME base_::iterator i)
```

AST с фрагментами · строки 121–132

```
125 Вызывает this->base().splice( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(position), x.base(), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(i) )
```

<a id="sym-1624667"></a>

## boost::bimaps::views::vector_set_view::splice

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 134 · function

```
void boost::bimaps::views::vector_set_view::splice(BOOST_DEDUCED_TYPENAME base_::iterator position,vector_set_view & x,BOOST_DEDUCED_TYPENAME base_::iterator first,BOOST_DEDUCED_TYPENAME base_::iterator last)
```

AST с фрагментами · строки 134–148

```
139 Вызывает this->base().splice( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(position), x.base(), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(first), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(last) )
```

<a id="sym-1624668"></a>

## boost::bimaps::views::vector_set_view::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 150 · function

```
void boost::bimaps::views::vector_set_view::remove(BOOST_DEDUCED_TYPENAME::boost::call_traits<BOOST_DEDUCED_TYPENAME base_::value_type>::param_type value)
```

AST с фрагментами · строки 150–157

```
153 Вызывает this->base().remove( this->template functor< BOOST_DEDUCED_TYPENAME base_::value_to_base>()(value) )
```

<a id="sym-1624669"></a>

## boost::bimaps::views::vector_set_view::remove_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 160 · function

```
void boost::bimaps::views::vector_set_view::remove_if(Predicate pred)
```

AST с фрагментами · строки 160–172

```
162 Вызывает this->base().remove_if( ::boost::bimaps::container_adaptor::detail::unary_check_adaptor < Predicate, BOOST_DEDUCED_TYPENAME base_::base_type::value_type, BOOST_DEDUCED_TYPENAME base_::value_from_base >( pred, this->template functor< BOOST_DEDUCED_TYPENAME base_::value_from_base>() ) )
```

<a id="sym-1624670"></a>

## boost::bimaps::views::vector_set_view::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 174 · function

```
void boost::bimaps::views::vector_set_view::unique()
```

AST с фрагментами · строки 174–189

```
176 Вызывает this->base().unique( ::boost::bimaps::container_adaptor::detail::comparison_adaptor < std::equal_to<BOOST_DEDUCED_TYPENAME base_::value_type>, BOOST_DEDUCED_TYPENAME base_::base_type::value_type, BOOST_DEDUCED_TYPENAME base_::value_from_base >( std::equal_to<BOOST_DEDUCED_TYPENAME base_::value_type>(), this->template functor< BOOST_DEDUCED_TYPENAME base_::value_from_base>() ) )
```

<a id="sym-1624671"></a>

## boost::bimaps::views::vector_set_view::unique

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 192 · function

```
void boost::bimaps::views::vector_set_view::unique(BinaryPredicate binary_pred)
```

AST с фрагментами · строки 192–206

```
194 Вызывает this->base().unique( ::boost::bimaps::container_adaptor::detail::comparison_adaptor < BinaryPredicate, BOOST_DEDUCED_TYPENAME base_::base_type::value_type, BOOST_DEDUCED_TYPENAME base_::value_from_base >( binary_pred, this->template functor< BOOST_DEDUCED_TYPENAME base_::value_from_base>() ) )
```

<a id="sym-1624672"></a>

## boost::bimaps::views::vector_set_view::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 208 · function

```
void boost::bimaps::views::vector_set_view::merge(vector_set_view & x)
```

AST с фрагментами · строки 208–223

```
210 Вызывает this->base().merge(x.base(), ::boost::bimaps::container_adaptor::detail::comparison_adaptor < std::less<BOOST_DEDUCED_TYPENAME base_::value_type>, BOOST_DEDUCED_TYPENAME base_::base_type::value_type, BOOST_DEDUCED_TYPENAME base_::value_from_base >( std::less<BOOST_DEDUCED_TYPENAME base_::value_type>(), this->template functor< BOOST_DEDUCED_TYPENAME base_::value_from_base>() ) )
```

<a id="sym-1624673"></a>

## boost::bimaps::views::vector_set_view::merge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 226 · function

```
void boost::bimaps::views::vector_set_view::merge(vector_set_view & x,Compare comp)
```

AST с фрагментами · строки 226–238

```
228 Вызывает this->base().merge(x.base(), ::boost::bimaps::container_adaptor::detail::comparison_adaptor < Compare, BOOST_DEDUCED_TYPENAME base_::base_type::value_type, BOOST_DEDUCED_TYPENAME base_::value_from_base >( comp, this->template functor< BOOST_DEDUCED_TYPENAME base_::value_from_base>() ) )
```

<a id="sym-1624674"></a>

## boost::bimaps::views::vector_set_view::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 240 · function

```
void boost::bimaps::views::vector_set_view::sort()
```

AST с фрагментами · строки 240–255

```
242 Вызывает this->base().sort( ::boost::bimaps::container_adaptor::detail::comparison_adaptor < std::less<BOOST_DEDUCED_TYPENAME base_::value_type>, BOOST_DEDUCED_TYPENAME base_::base_type::value_type, BOOST_DEDUCED_TYPENAME base_::value_from_base >( std::less<BOOST_DEDUCED_TYPENAME base_::value_type>(), this->template functor< BOOST_DEDUCED_TYPENAME base_::value_from_base>() ) )
```

<a id="sym-1624675"></a>

## boost::bimaps::views::vector_set_view::sort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 258 · function

```
void boost::bimaps::views::vector_set_view::sort(Compare comp)
```

AST с фрагментами · строки 258–270

```
260 Вызывает this->base().sort( ::boost::bimaps::container_adaptor::detail::comparison_adaptor < Compare, BOOST_DEDUCED_TYPENAME base_::base_type::value_type, BOOST_DEDUCED_TYPENAME base_::value_from_base >( comp, this->template functor< BOOST_DEDUCED_TYPENAME base_::value_from_base>() ) )
```

<a id="sym-1624676"></a>

## boost::bimaps::views::vector_set_view::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 272 · function

```
void boost::bimaps::views::vector_set_view::reverse()
```

AST · строки 272–275

```
274 Вызывает this->base().reverse()
```

<a id="sym-1624677"></a>

## boost::bimaps::views::vector_set_view::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 279 · function

```
void boost::bimaps::views::vector_set_view::relocate(BOOST_DEDUCED_TYPENAME base_::iterator position,BOOST_DEDUCED_TYPENAME base_::iterator i)
```

AST с фрагментами · строки 279–288

```
282 Вызывает this->base().relocate( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(position), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(i) )
```

<a id="sym-1624678"></a>

## boost::bimaps::views::vector_set_view::relocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bimap/views/vector_set_view.hpp, строка 290 · function

```
void boost::bimaps::views::vector_set_view::relocate(BOOST_DEDUCED_TYPENAME base_::iterator position,BOOST_DEDUCED_TYPENAME base_::iterator first,BOOST_DEDUCED_TYPENAME base_::iterator last)
```

AST с фрагментами · строки 290–302

```
294 Вызывает this->base().relocate( this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(position), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(first), this->template functor< BOOST_DEDUCED_TYPENAME base_::iterator_to_base>()(last) )
```

<a id="sym-1624679"></a>

## boost::apply::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/apply.hpp, строка 21 · function

```
result_type boost::apply::operator ()(F && f,A &&...a) const
```

AST · строки 21–24

```
23 Возвращает static_cast<F&&>( f )( static_cast<A&&>( a )... )
```

<a id="sym-1624680"></a>

## boost::arg::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/arg.hpp, строка 39 · function

```
BOOST_CONSTEXPR boost::arg::arg()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1624681"></a>

## boost::arg::arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/arg.hpp, строка 43 · function

```
BOOST_CONSTEXPR boost::arg::arg(T const &,typename _arg_eq<I==is_placeholder<T>::value>::type * =0)
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1624682"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/arg.hpp, строка 48 · function

```
BOOST_CONSTEXPR bool boost::operator ==(arg<I> const &,arg<I> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–51

```
50 Возвращает true
```

<a id="sym-1624683"></a>

## boost::_bi::ref_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 54 · function

```
bool boost::_bi::ref_compare(T const & a,T const & b)
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 54–57

```
56 Возвращает a == b
```

<a id="sym-1624684"></a>

## boost::_bi::ref_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 59 · function

```
bool boost::_bi::ref_compare(arg<I> const &,arg<I> const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–62

```
61 Возвращает true
```

<a id="sym-1624685"></a>

## boost::_bi::ref_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 64 · function

```
bool boost::_bi::ref_compare(arg<I> (*)(),arg<I> (*)())
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–67

```
66 Возвращает true
```

<a id="sym-1624686"></a>

## boost::_bi::ref_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 69 · function

```
bool boost::_bi::ref_compare(reference_wrapper<T> const & a,reference_wrapper<T> const & b)
```

AST · строки 69–72

```
71 Возвращает a.get_pointer() == b.get_pointer()
```

<a id="sym-1624687"></a>

## boost::_bi::ref_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 78 · function

```
bool boost::_bi::ref_compare(bind_t<R,F,L> const & a,bind_t<R,F,L> const & b)
```

Возвращает результат a.compare с аргументами  b . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает a.compare( b )
```

<a id="sym-1624688"></a>

## boost::_bi::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 89 · function

```
boost::_bi::value::value(T const & t)
```

AST · строки 89–89

```
89 Инициализирует — : t_(t)
89 Пустое тело функции.
```

<a id="sym-1624689"></a>

## boost::_bi::value::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 91 · function

```
T & boost::_bi::value::get()
```

Границы Ctags · строки 91–91

```
91 Возвращает t_
```

<a id="sym-1624690"></a>

## boost::_bi::value::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 92 · function

```
T const & boost::_bi::value::get() const
```

Границы Ctags · строки 92–92

```
92 Возвращает t_
```

<a id="sym-1624691"></a>

## boost::_bi::value::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 94 · function

```
bool boost::_bi::value::operator ==(value const & rhs) const
```

Результат определяет оператор == для левого операнда t_ и правого операнда rhs.t_.

AST · строки 94–97

```
96 Возвращает t_ == rhs.t_
```

<a id="sym-1624692"></a>

## boost::_bi::ref_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 106 · function

```
bool boost::_bi::ref_compare(value<weak_ptr<T>> const & a,value<weak_ptr<T>> const & b)
```

AST · строки 106–109

```
108 Возвращает !(a.get() < b.get()) && !(b.get() < a.get())
```

<a id="sym-1624693"></a>

## boost::_bi::unwrapper::unwrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 119 · function

```
F & boost::_bi::unwrapper::unwrap(F & f,long)
```

Границы Ctags · строки 119–122

```
121 Возвращает f
```

<a id="sym-1624694"></a>

## boost::_bi::unwrapper::unwrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 124 · function

```
F2 & boost::_bi::unwrapper::unwrap(reference_wrapper<F2> rf,int)
```

Возвращает результат rf.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 124–127

```
126 Возвращает rf.get()
```

<a id="sym-1624695"></a>

## boost::_bi::unwrapper::unwrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 129 · function

```
_mfi::dm<R,T> boost::_bi::unwrapper::unwrap(R T::* pm,int)
```

AST · строки 129–132

```
131 Возвращает _mfi::dm<R, T>( pm )
```

<a id="sym-1624696"></a>

## boost::_bi::accept_lambda::accept_lambda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 141 · function

```
boost::_bi::accept_lambda::accept_lambda(V & v)
```

AST · строки 141–141

```
141 Инициализирует — : v_( v )
141 Пустое тело функции.
```

<a id="sym-1624697"></a>

## boost::_bi::accept_lambda::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 143 · function

```
void boost::_bi::accept_lambda::operator ()(A & a) const
```

Передаёт управление visit_each с аргументами  v_, a, 0 . Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает visit_each( v_, a, 0 )
```

<a id="sym-1624698"></a>

## boost::_bi::equal_lambda::equal_lambda

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 153 · function

```
boost::_bi::equal_lambda::equal_lambda()
```

AST · строки 153–153

```
153 Инициализирует — : result( true )
153 Пустое тело функции.
```

<a id="sym-1624699"></a>

## boost::_bi::equal_lambda::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 155 · function

```
void boost::_bi::equal_lambda::operator ()(A1 & a1,A2 & a2)
```

AST · строки 155–158

```
157 Записывает в result значение result && ref_compare( a1, a2 )
```

<a id="sym-1624700"></a>

## boost::_bi::list::list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 173 · function

```
boost::_bi::list::list(A...a)
```

AST · строки 173–173

```
173 Инициализирует — : data_( a... )
173 Пустое тело функции.
```

<a id="sym-1624701"></a>

## boost::_bi::list::call_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 180 · function

```
R boost::_bi::list::call_impl(type<R>,F & f,A2 & a2,_bi::index_sequence<I...>)
```

AST · строки 180–183

```
182 Возвращает unwrapper<F>::unwrap( f, 0 )( a2[ std::get<I>( data_ ) ]... )
```

<a id="sym-1624702"></a>

## boost::_bi::list::call_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 185 · function

```
R boost::_bi::list::call_impl(type<R>,F & f,A2 & a2,_bi::index_sequence<I...>) const
```

AST · строки 185–188

```
187 Возвращает unwrapper<F>::unwrap( f, 0 )( a2[ std::get<I>( data_ ) ]... )
```

<a id="sym-1624703"></a>

## boost::_bi::list::call_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 190 · function

```
void boost::_bi::list::call_impl(type<void>,F & f,A2 & a2,_bi::index_sequence<I...>)
```

AST · строки 190–193

```
192 Вызывает unwrapper<F>::unwrap( f, 0 )( a2[ std::get<I>( data_ ) ]... )
```

<a id="sym-1624704"></a>

## boost::_bi::list::call_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 195 · function

```
void boost::_bi::list::call_impl(type<void>,F & f,A2 & a2,_bi::index_sequence<I...>) const
```

AST · строки 195–198

```
197 Вызывает unwrapper<F>::unwrap( f, 0 )( a2[ std::get<I>( data_ ) ]... )
```

<a id="sym-1624705"></a>

## boost::_bi::list::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 206 · function

```
R boost::_bi::list::operator ()(type<R>,F & f,A2 & a2)
```

AST · строки 206–209

```
208 Возвращает call_impl( type<R>(), f, a2, _bi::index_sequence_for<A...>() )
```

<a id="sym-1624706"></a>

## boost::_bi::list::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 211 · function

```
R boost::_bi::list::operator ()(type<R>,F & f,A2 & a2) const
```

AST · строки 211–214

```
213 Возвращает call_impl( type<R>(), f, a2, _bi::index_sequence_for<A...>() )
```

<a id="sym-1624707"></a>

## boost::_bi::list::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 218 · function

```
bool boost::_bi::list::operator ()(type<bool>,logical_and &,A2 & a2)
```

AST · строки 218–222

```
220 Операция — static_assert( sizeof...(A) == 2, "operator&& must have two arguments" );
221 Возвращает a2[ std::get<0>( data_ ) ] && a2[ std::get<1>( data_ ) ]
```

<a id="sym-1624708"></a>

## boost::_bi::list::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 224 · function

```
bool boost::_bi::list::operator ()(type<bool>,logical_and const &,A2 & a2) const
```

AST · строки 224–228

```
226 Операция — static_assert( sizeof...(A) == 2, "operator&& must have two arguments" );
227 Возвращает a2[ std::get<0>( data_ ) ] && a2[ std::get<1>( data_ ) ]
```

<a id="sym-1624709"></a>

## boost::_bi::list::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 230 · function

```
bool boost::_bi::list::operator ()(type<bool>,logical_or &,A2 & a2)
```

AST · строки 230–234

```
232 Операция — static_assert( sizeof...(A) == 2, "operator|| must have two arguments" );
233 Возвращает a2[ std::get<0>( data_ ) ] || a2[ std::get<1>( data_ ) ]
```

<a id="sym-1624710"></a>

## boost::_bi::list::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 236 · function

```
bool boost::_bi::list::operator ()(type<bool>,logical_or const &,A2 & a2) const
```

AST · строки 236–240

```
238 Операция — static_assert( sizeof...(A) == 2, "operator|| must have two arguments" );
239 Возвращает a2[ std::get<0>( data_ ) ] || a2[ std::get<1>( data_ ) ]
```

<a id="sym-1624711"></a>

## boost::_bi::list::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 244 · function

```
void boost::_bi::list::accept(V & v) const
```

AST · строки 244–247

```
246 Вызывает _bi::tuple_for_each( accept_lambda<V>( v ), data_ )
```

<a id="sym-1624712"></a>

## boost::_bi::list::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 249 · function

```
bool boost::_bi::list::operator ==(list const & rhs) const
```

AST · строки 249–252

```
251 Возвращает _bi::tuple_for_each( equal_lambda(), data_, rhs.data_ ).result
```

<a id="sym-1624713"></a>

## boost::_bi::rrlist::rrlist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 270 · function

```
boost::_bi::rrlist::rrlist(A &...a)
```

AST · строки 270–270

```
270 Инициализирует — : data_( a... )
270 Пустое тело функции.
```

<a id="sym-1624714"></a>

## boost::_bi::rrlist::rrlist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 271 · function

```
boost::_bi::rrlist::rrlist(rrlist<B...> const & r)
```

AST · строки 271–271

```
271 Инициализирует — : data_( r.data_ )
271 Пустое тело функции.
```

<a id="sym-1624715"></a>

## boost::_bi::rrlist::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 273 · function

```
std::tuple_element<I-1,args_type>::type && boost::_bi::rrlist::operator [] (boost::arg<I>) const
```

Границы Ctags · строки 273–276

```
275 Возвращает std::forward<typename std::tuple_element<I-1, args_type>::type>( std::get<I-1>( data_ ) )
```

<a id="sym-1624716"></a>

## boost::_bi::rrlist::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 278 · function

```
std::tuple_element<I-1,args_type>::type && boost::_bi::rrlist::operator [] (boost::arg<I> (*)()) const
```

Границы Ctags · строки 278–281

```
280 Возвращает std::forward<typename std::tuple_element<I-1, args_type>::type>( std::get<I-1>( data_ ) )
```

<a id="sym-1624717"></a>

## boost::_bi::rrlist::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 283 · function

```
T & boost::_bi::rrlist::operator [] (_bi::value<T> & v) const
```

Возвращает результат v.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 283–283

```
283 Возвращает v.get()
```

<a id="sym-1624718"></a>

## boost::_bi::rrlist::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 285 · function

```
T const & boost::_bi::rrlist::operator [] (_bi::value<T> const & v) const
```

Возвращает результат v.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 285–285

```
285 Возвращает v.get()
```

<a id="sym-1624719"></a>

## boost::_bi::rrlist::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 287 · function

```
T & boost::_bi::rrlist::operator [] (reference_wrapper<T> const & v) const
```

Возвращает результат v.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 287–287

```
287 Возвращает v.get()
```

<a id="sym-1624720"></a>

## boost::_bi::rrlist::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 289 · function

```
result_traits<R,F>::type boost::_bi::rrlist::operator [] (bind_t<R,F,L> & b) const
```

AST · строки 289–293

```
291 Объявляет — rrlist<A&...> a2( *this );
292 Возвращает b.eval( a2 )
```

<a id="sym-1624721"></a>

## boost::_bi::rrlist::operator [] 

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 295 · function

```
result_traits<R,F>::type boost::_bi::rrlist::operator [] (bind_t<R,F,L> const & b) const
```

AST · строки 295–299

```
297 Объявляет — rrlist<A&...> a2( *this );
298 Возвращает b.eval( a2 )
```

<a id="sym-1624722"></a>

## boost::_bi::bind_t::bind_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 314 · function

```
boost::_bi::bind_t::bind_t(F f,L const & l)
```

AST · строки 314–314

```
314 Инициализирует — : f_( std::move(f) ), l_( l )
314 Пустое тело функции.
```

<a id="sym-1624723"></a>

## boost::_bi::bind_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 318 · function

```
result_type boost::_bi::bind_t::operator ()(A &&...a)
```

AST · строки 318–322

```
320 Объявляет — rrlist<A...> a2( a... );
321 Возвращает l_( type<result_type>(), f_, a2 )
```

<a id="sym-1624724"></a>

## boost::_bi::bind_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 324 · function

```
result_type boost::_bi::bind_t::operator ()(A &&...a) const
```

AST · строки 324–328

```
326 Объявляет — rrlist<A...> a2( a... );
327 Возвращает l_( type<result_type>(), f_, a2 )
```

<a id="sym-1624725"></a>

## boost::_bi::bind_t::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 332 · function

```
result_type boost::_bi::bind_t::eval(A & a)
```

AST · строки 332–335

```
334 Возвращает l_( type<result_type>(), f_, a )
```

<a id="sym-1624726"></a>

## boost::_bi::bind_t::eval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 337 · function

```
result_type boost::_bi::bind_t::eval(A & a) const
```

AST · строки 337–340

```
339 Возвращает l_( type<result_type>(), f_, a )
```

<a id="sym-1624727"></a>

## boost::_bi::bind_t::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 342 · function

```
void boost::_bi::bind_t::accept(V & v) const
```

AST · строки 342–347

```
344 Объявляет — using boost::visit_each;
345 Вызывает visit_each( v, f_, 0 )
346 Вызывает l_.accept( v )
```

<a id="sym-1624728"></a>

## boost::_bi::bind_t::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 349 · function

```
bool boost::_bi::bind_t::compare(this_type const & rhs) const
```

AST · строки 349–352

```
351 Возвращает ref_compare( f_, rhs.f_ ) && l_ == rhs.l_
```

<a id="sym-1624729"></a>

## boost::_bi::function_equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 357 · function

```
bool boost::_bi::function_equal(bind_t<R,F,L> const & a,bind_t<R,F,L> const & b)
```

Возвращает результат a.compare с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает a.compare(b)
```

<a id="sym-1624730"></a>

## boost::_bi::logical_not::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 415 · function

```
bool boost::_bi::logical_not::operator ()(V const & v) const
```

Возвращает результат применения оператора ! к v.

AST · строки 415–415

```
415 Возвращает !v
```

<a id="sym-1624731"></a>

## boost::_bi::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 420 · function

```
bind_t<bool,logical_not,list<bind_t<R,F,L>>> boost::_bi::operator !(bind_t<R,F,L> const & f)
```

AST · строки 420–424

```
422 Операция — typedef list< bind_t<R, F, L> > list_type;
423 Возвращает bind_t<bool, logical_not, list_type> ( logical_not(), list_type(f) )
```

<a id="sym-1624732"></a>

## boost::_bi::visit_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 460 · function

```
boost::_bi::visit_each(V & v,value<T> const & t,int)
```

AST · строки 460–464

```
462 Объявляет — using boost::visit_each;
463 Вызывает visit_each( v, t.get(), 0 )
```

<a id="sym-1624733"></a>

## boost::_bi::visit_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 466 · function

```
void boost::_bi::visit_each(V & v,bind_t<R,F,L> const & t,int)
```

Передаёт управление t.accept с аргументами  v . Сам вызов записан как отдельная инструкция.

AST · строки 466–469

```
468 Вызывает t.accept( v )
```

<a id="sym-1624734"></a>

## boost::BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 497 · function

```
_bi::bind_t<R,F,typename _bi::list_av<A...>::type> boost::BOOST_BIND(F f,A...a)
```

AST · строки 497–501

```
499 Операция — typedef typename _bi::list_av<A...>::type list_type;
500 Возвращает _bi::bind_t<R, F, list_type>( std::move(f), list_type( a... ) )
```

<a id="sym-1624735"></a>

## boost::BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 510 · function

```
_bi::bind_t<R,F,typename _bi::list_av<>::type> boost::BOOST_BIND(F f)
```

AST · строки 510–514

```
512 Операция — typedef typename _bi::list_av<>::type list_type;
513 Возвращает _bi::bind_t<R, F, list_type>( std::move(f), list_type() )
```

<a id="sym-1624736"></a>

## boost::BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 518 · function

```
_bi::bind_t<R,F,typename _bi::list_av<A1>::type> boost::BOOST_BIND(F f,A1 a1)
```

AST · строки 518–522

```
520 Операция — typedef typename _bi::list_av<A1>::type list_type;
521 Возвращает _bi::bind_t<R, F, list_type>( std::move(f), list_type( a1 ) )
```

<a id="sym-1624737"></a>

## boost::BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 526 · function

```
_bi::bind_t<R,F,typename _bi::list_av<A1,A2>::type> boost::BOOST_BIND(F f,A1 a1,A2 a2)
```

AST · строки 526–530

```
528 Операция — typedef typename _bi::list_av<A1, A2>::type list_type;
529 Возвращает _bi::bind_t<R, F, list_type>( std::move(f), list_type( a1, a2 ) )
```

<a id="sym-1624738"></a>

## boost::BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 534 · function

```
_bi::bind_t<R,F,typename _bi::list_av<A1,A2,A3>::type> boost::BOOST_BIND(F f,A1 a1,A2 a2,A3 a3)
```

AST · строки 534–538

```
536 Операция — typedef typename _bi::list_av<A1, A2, A3>::type list_type;
537 Возвращает _bi::bind_t<R, F, list_type>( std::move(f), list_type( a1, a2, a3 ) )
```

<a id="sym-1624739"></a>

## boost::BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 542 · function

```
_bi::bind_t<R,F,typename _bi::list_av<A1,A2,A3,A4>::type> boost::BOOST_BIND(F f,A1 a1,A2 a2,A3 a3,A4 a4)
```

AST · строки 542–546

```
544 Операция — typedef typename _bi::list_av<A1, A2, A3, A4>::type list_type;
545 Возвращает _bi::bind_t<R, F, list_type>( std::move(f), list_type( a1, a2, a3, a4 ) )
```

<a id="sym-1624740"></a>

## boost::BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 550 · function

```
_bi::bind_t<R,F,typename _bi::list_av<A1,A2,A3,A4,A5>::type> boost::BOOST_BIND(F f,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5)
```

AST · строки 550–554

```
552 Операция — typedef typename _bi::list_av<A1, A2, A3, A4, A5>::type list_type;
553 Возвращает _bi::bind_t<R, F, list_type>( std::move(f), list_type( a1, a2, a3, a4, a5 ) )
```

<a id="sym-1624741"></a>

## boost::BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 558 · function

```
_bi::bind_t<R,F,typename _bi::list_av<A1,A2,A3,A4,A5,A6>::type> boost::BOOST_BIND(F f,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6)
```

AST · строки 558–562

```
560 Операция — typedef typename _bi::list_av<A1, A2, A3, A4, A5, A6>::type list_type;
561 Возвращает _bi::bind_t<R, F, list_type>( std::move(f), list_type( a1, a2, a3, a4, a5, a6 ) )
```

<a id="sym-1624742"></a>

## boost::BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 566 · function

```
_bi::bind_t<R,F,typename _bi::list_av<A1,A2,A3,A4,A5,A6,A7>::type> boost::BOOST_BIND(F f,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7)
```

AST · строки 566–570

```
568 Операция — typedef typename _bi::list_av<A1, A2, A3, A4, A5, A6, A7>::type list_type;
569 Возвращает _bi::bind_t<R, F, list_type>( std::move(f), list_type( a1, a2, a3, a4, a5, a6, a7 ) )
```

<a id="sym-1624743"></a>

## boost::BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 574 · function

```
boost::BOOST_BIND(F f,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8)
```

AST · строки 574–578

```
576 Операция — typedef typename _bi::list_av<A1, A2, A3, A4, A5, A6, A7, A8>::type list_type;
577 Возвращает _bi::bind_t<R, F, list_type>( std::move(f), list_type( a1, a2, a3, a4, a5, a6, a7, a8 ) )
```

<a id="sym-1624744"></a>

## boost::BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 582 · function

```
boost::BOOST_BIND(F f,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8,A9 a9)
```

AST · строки 582–586

```
584 Операция — typedef typename _bi::list_av<A1, A2, A3, A4, A5, A6, A7, A8, A9>::type list_type;
585 Возвращает _bi::bind_t<R, F, list_type>( std::move(f), list_type( a1, a2, a3, a4, a5, a6, a7, a8, a9 ) )
```

<a id="sym-1624745"></a>

## boost::BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 594 · function

```
_bi::bind_t<R,F,typename _bi::list_av<A...>::type> boost::BOOST_BIND(boost::type<R>,F f,A...a)
```

AST · строки 594–598

```
596 Операция — typedef typename _bi::list_av<A...>::type list_type;
597 Возвращает _bi::bind_t<R, F, list_type>( std::move(f), list_type( a... ) )
```

<a id="sym-1624746"></a>

## boost::BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 604 · function

```
_bi::bind_t<_bi::unspecified,F,typename _bi::list_av<A...>::type> boost::BOOST_BIND(F f,A...a)
```

AST · строки 604–608

```
606 Операция — typedef typename _bi::list_av<A...>::type list_type;
607 Возвращает _bi::bind_t<_bi::unspecified, F, list_type>( std::move(f), list_type( a... ) )
```

<a id="sym-1624747"></a>

## boost::BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/bind.hpp, строка 792 · function

```
boost::BOOST_BIND(M T::* f,A1 a1)
```

AST · строки 792–798

```
794 Операция — typedef typename _bi::dm_result<M, A1>::type result_type;
795 Операция — typedef _mfi::dm<M, T> F;
796 Операция — typedef typename _bi::list_av<A1>::type list_type;
797 Возвращает _bi::bind_t< result_type, F, list_type >( F( f ), list_type( a1 ) )
```

<a id="sym-1624748"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_cc.hpp, строка 17 · function

```
_bi::bind_t<R,BOOST_BIND_ST R (BOOST_BIND_CC *)()BOOST_BIND_NOEXCEPT,typename _bi::list_av<>::type> BOOST_BIND(BOOST_BIND_ST R (BOOST_BIND_CC * f)()BOOST_BIND_NOEXCEPT)
```

AST с фрагментами · строки 17–22

```
19 Операция — typedef BOOST_BIND_ST R (BOOST_BIND_CC *F) ()
19 Операция — BOOST_BIND_NOEXCEPT
20 Операция — typedef typename _bi::list_av<>::type list_type;
21 Возвращает _bi::bind_t<R, F, list_type> (f, list_type())
```

<a id="sym-1624749"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_cc.hpp, строка 26 · function

```
_bi::bind_t<R,BOOST_BIND_ST R (BOOST_BIND_CC *)(B1)BOOST_BIND_NOEXCEPT,typename _bi::list_av<A1>::type> BOOST_BIND(BOOST_BIND_ST R (BOOST_BIND_CC * f)(B1)BOOST_BIND_NOEXCEPT,A1 a1)
```

AST с фрагментами · строки 26–31

```
28 Операция — typedef BOOST_BIND_ST R (BOOST_BIND_CC *F) (B1)
28 Операция — BOOST_BIND_NOEXCEPT
29 Операция — typedef typename _bi::list_av<A1>::type list_type;
30 Возвращает _bi::bind_t<R, F, list_type> (f, list_type(a1))
```

<a id="sym-1624750"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_cc.hpp, строка 35 · function

```
_bi::bind_t<R,BOOST_BIND_ST R (BOOST_BIND_CC *)(B1,B2)BOOST_BIND_NOEXCEPT,typename _bi::list_av<A1,A2>::type> BOOST_BIND(BOOST_BIND_ST R (BOOST_BIND_CC * f)(B1,B2)BOOST_BIND_NOEXCEPT,A1 a1,A2 a2)
```

AST с фрагментами · строки 35–40

```
37 Операция — typedef BOOST_BIND_ST R (BOOST_BIND_CC *F) (B1, B2)
37 Операция — BOOST_BIND_NOEXCEPT
38 Операция — typedef typename _bi::list_av<A1, A2>::type list_type;
39 Возвращает _bi::bind_t<R, F, list_type> (f, list_type(a1, a2))
```

<a id="sym-1624751"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_cc.hpp, строка 46 · function

```
_bi::bind_t<R,BOOST_BIND_ST R (BOOST_BIND_CC *)(B1,B2,B3)BOOST_BIND_NOEXCEPT,typename _bi::list_av<A1,A2,A3>::type> BOOST_BIND(BOOST_BIND_ST R (BOOST_BIND_CC * f)(B1,B2,B3)BOOST_BIND_NOEXCEPT,A1 a1,A2 a2,A3 a3)
```

AST с фрагментами · строки 46–51

```
48 Операция — typedef BOOST_BIND_ST R (BOOST_BIND_CC *F) (B1, B2, B3)
48 Операция — BOOST_BIND_NOEXCEPT
49 Операция — typedef typename _bi::list_av<A1, A2, A3>::type list_type;
50 Возвращает _bi::bind_t<R, F, list_type>(f, list_type(a1, a2, a3))
```

<a id="sym-1624752"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_cc.hpp, строка 57 · function

```
_bi::bind_t<R,BOOST_BIND_ST R (BOOST_BIND_CC *)(B1,B2,B3,B4)BOOST_BIND_NOEXCEPT,typename _bi::list_av<A1,A2,A3,A4>::type> BOOST_BIND(BOOST_BIND_ST R (BOOST_BIND_CC * f)(B1,B2,B3,B4)BOOST_BIND_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4)
```

AST с фрагментами · строки 57–62

```
59 Операция — typedef BOOST_BIND_ST R (BOOST_BIND_CC *F) (B1, B2, B3, B4)
59 Операция — BOOST_BIND_NOEXCEPT
60 Операция — typedef typename _bi::list_av<A1, A2, A3, A4>::type list_type;
61 Возвращает _bi::bind_t<R, F, list_type>(f, list_type(a1, a2, a3, a4))
```

<a id="sym-1624753"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_cc.hpp, строка 68 · function

```
_bi::bind_t<R,BOOST_BIND_ST R (BOOST_BIND_CC *)(B1,B2,B3,B4,B5)BOOST_BIND_NOEXCEPT,typename _bi::list_av<A1,A2,A3,A4,A5>::type> BOOST_BIND(BOOST_BIND_ST R (BOOST_BIND_CC * f)(B1,B2,B3,B4,B5)BOOST_BIND_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5)
```

AST с фрагментами · строки 68–73

```
70 Операция — typedef BOOST_BIND_ST R (BOOST_BIND_CC *F) (B1, B2, B3, B4, B5)
70 Операция — BOOST_BIND_NOEXCEPT
71 Операция — typedef typename _bi::list_av<A1, A2, A3, A4, A5>::type list_type;
72 Возвращает _bi::bind_t<R, F, list_type>(f, list_type(a1, a2, a3, a4, a5))
```

<a id="sym-1624754"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_cc.hpp, строка 79 · function

```
BOOST_BIND(BOOST_BIND_ST R (BOOST_BIND_CC * f)(B1,B2,B3,B4,B5,B6)BOOST_BIND_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6)
```

AST с фрагментами · строки 79–84

```
81 Операция — typedef BOOST_BIND_ST R (BOOST_BIND_CC *F) (B1, B2, B3, B4, B5, B6)
81 Операция — BOOST_BIND_NOEXCEPT
82 Операция — typedef typename _bi::list_av<A1, A2, A3, A4, A5, A6>::type list_type;
83 Возвращает _bi::bind_t<R, F, list_type>(f, list_type(a1, a2, a3, a4, a5, a6))
```

<a id="sym-1624755"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_cc.hpp, строка 90 · function

```
BOOST_BIND(BOOST_BIND_ST R (BOOST_BIND_CC * f)(B1,B2,B3,B4,B5,B6,B7)BOOST_BIND_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7)
```

AST с фрагментами · строки 90–95

```
92 Операция — typedef BOOST_BIND_ST R (BOOST_BIND_CC *F) (B1, B2, B3, B4, B5, B6, B7)
92 Операция — BOOST_BIND_NOEXCEPT
93 Операция — typedef typename _bi::list_av<A1, A2, A3, A4, A5, A6, A7>::type list_type;
94 Возвращает _bi::bind_t<R, F, list_type>(f, list_type(a1, a2, a3, a4, a5, a6, a7))
```

<a id="sym-1624756"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_cc.hpp, строка 101 · function

```
BOOST_BIND(BOOST_BIND_ST R (BOOST_BIND_CC * f)(B1,B2,B3,B4,B5,B6,B7,B8)BOOST_BIND_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8)
```

AST с фрагментами · строки 101–106

```
103 Операция — typedef BOOST_BIND_ST R (BOOST_BIND_CC *F) (B1, B2, B3, B4, B5, B6, B7, B8)
103 Операция — BOOST_BIND_NOEXCEPT
104 Операция — typedef typename _bi::list_av<A1, A2, A3, A4, A5, A6, A7, A8>::type list_type;
105 Возвращает _bi::bind_t<R, F, list_type>(f, list_type(a1, a2, a3, a4, a5, a6, a7, a8))
```

<a id="sym-1624757"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_cc.hpp, строка 112 · function

```
BOOST_BIND(BOOST_BIND_ST R (BOOST_BIND_CC * f)(B1,B2,B3,B4,B5,B6,B7,B8,B9)BOOST_BIND_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8,A9 a9)
```

AST с фрагментами · строки 112–117

```
114 Операция — typedef BOOST_BIND_ST R (BOOST_BIND_CC *F) (B1, B2, B3, B4, B5, B6, B7, B8, B9)
114 Операция — BOOST_BIND_NOEXCEPT
115 Операция — typedef typename _bi::list_av<A1, A2, A3, A4, A5, A6, A7, A8, A9>::type list_type;
116 Возвращает _bi::bind_t<R, F, list_type>(f, list_type(a1, a2, a3, a4, a5, a6, a7, a8, a9))
```

<a id="sym-1624758"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 21 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)()BOOST_BIND_MF_NOEXCEPT,A1 a1)
```

AST · строки 21–25

```
24 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1 )
```

<a id="sym-1624759"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 30 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)()const BOOST_BIND_MF_NOEXCEPT,A1 a1)
```

AST · строки 30–34

```
33 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1 )
```

<a id="sym-1624760"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 42 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1,a2)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)(B1)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2)
```

AST · строки 42–46

```
45 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1, a2 )
```

<a id="sym-1624761"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 52 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1,a2)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)(B1)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2)
```

AST · строки 52–56

```
55 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1, a2 )
```

<a id="sym-1624762"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 64 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1,a2,a3)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)(B1,B2)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3)
```

AST · строки 64–68

```
67 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1, a2, a3 )
```

<a id="sym-1624763"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 74 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1,a2,a3)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)(B1,B2)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3)
```

AST · строки 74–78

```
77 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1, a2, a3 )
```

<a id="sym-1624764"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 86 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1,a2,a3,a4)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4)
```

AST · строки 86–90

```
89 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1, a2, a3, a4 )
```

<a id="sym-1624765"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 96 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1,a2,a3,a4)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4)
```

AST · строки 96–100

```
99 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1, a2, a3, a4 )
```

<a id="sym-1624766"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 108 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1,a2,a3,a4,a5)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5)
```

AST · строки 108–112

```
111 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1, a2, a3, a4, a5 )
```

<a id="sym-1624767"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 118 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1,a2,a3,a4,a5)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5)
```

AST · строки 118–122

```
121 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1, a2, a3, a4, a5 )
```

<a id="sym-1624768"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 130 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1,a2,a3,a4,a5,a6)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6)
```

AST · строки 130–134

```
133 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1, a2, a3, a4, a5, a6 )
```

<a id="sym-1624769"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 140 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1,a2,a3,a4,a5,a6)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6)
```

AST · строки 140–144

```
143 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1, a2, a3, a4, a5, a6 )
```

<a id="sym-1624770"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 152 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7)
```

AST · строки 152–156

```
155 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7 )
```

<a id="sym-1624771"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 162 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7)
```

AST · строки 162–166

```
165 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7 )
```

<a id="sym-1624772"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 174 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7,a8)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6,B7)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8)
```

AST · строки 174–178

```
177 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7, a8 )
```

<a id="sym-1624773"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 184 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7,a8)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6,B7)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8)
```

AST · строки 184–188

```
187 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7, a8 )
```

<a id="sym-1624774"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 196 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7,a8,a9)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6,B7,B8)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8,A9 a9)
```

AST · строки 196–200

```
199 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7, a8, a9 )
```

<a id="sym-1624775"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf2_cc.hpp, строка 206 · function

```
decltype(boost::BOOST_BIND (boost::type<Rt2> (),boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7,a8,a9)) BOOST_BIND(boost::type<Rt2>,R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6,B7,B8)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8,A9 a9)
```

AST · строки 206–210

```
209 Возвращает boost::BOOST_BIND( boost::type<Rt2>(), boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7, a8, a9 )
```

<a id="sym-1624776"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 20 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)()BOOST_BIND_MF_NOEXCEPT,A1 a1)
```

AST · строки 20–24

```
23 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1 )
```

<a id="sym-1624777"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 29 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)()const BOOST_BIND_MF_NOEXCEPT,A1 a1)
```

AST · строки 29–33

```
32 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1 )
```

<a id="sym-1624778"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 39 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)()BOOST_BIND_MF_NOEXCEPT,A1 a1)
```

AST · строки 39–43

```
42 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1 )
```

<a id="sym-1624779"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 49 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)()const BOOST_BIND_MF_NOEXCEPT,A1 a1)
```

AST · строки 49–53

```
52 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1 )
```

<a id="sym-1624780"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 61 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1,a2)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2)
```

AST · строки 61–65

```
64 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1, a2 )
```

<a id="sym-1624781"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 71 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1,a2)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2)
```

AST · строки 71–75

```
74 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1, a2 )
```

<a id="sym-1624782"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 82 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1,a2)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2)
```

AST · строки 82–86

```
85 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1, a2 )
```

<a id="sym-1624783"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 93 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1,a2)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2)
```

AST · строки 93–97

```
96 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1, a2 )
```

<a id="sym-1624784"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 105 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1,a2,a3)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3)
```

AST · строки 105–109

```
108 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1, a2, a3 )
```

<a id="sym-1624785"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 115 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1,a2,a3)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3)
```

AST · строки 115–119

```
118 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1, a2, a3 )
```

<a id="sym-1624786"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 126 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1,a2,a3)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3)
```

AST · строки 126–130

```
129 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1, a2, a3 )
```

<a id="sym-1624787"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 137 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1,a2,a3)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3)
```

AST · строки 137–141

```
140 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1, a2, a3 )
```

<a id="sym-1624788"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 149 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1,a2,a3,a4)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4)
```

AST · строки 149–153

```
152 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1, a2, a3, a4 )
```

<a id="sym-1624789"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 159 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1,a2,a3,a4)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4)
```

AST · строки 159–163

```
162 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1, a2, a3, a4 )
```

<a id="sym-1624790"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 170 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1,a2,a3,a4)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4)
```

AST · строки 170–174

```
173 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1, a2, a3, a4 )
```

<a id="sym-1624791"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 181 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1,a2,a3,a4)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4)
```

AST · строки 181–185

```
184 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1, a2, a3, a4 )
```

<a id="sym-1624792"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 193 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1,a2,a3,a4,a5)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5)
```

AST · строки 193–197

```
196 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1, a2, a3, a4, a5 )
```

<a id="sym-1624793"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 203 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1,a2,a3,a4,a5)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5)
```

AST · строки 203–207

```
206 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1, a2, a3, a4, a5 )
```

<a id="sym-1624794"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 214 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1,a2,a3,a4,a5)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5)
```

AST · строки 214–218

```
217 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1, a2, a3, a4, a5 )
```

<a id="sym-1624795"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 225 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1,a2,a3,a4,a5)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5)
```

AST · строки 225–229

```
228 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1, a2, a3, a4, a5 )
```

<a id="sym-1624796"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 237 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1,a2,a3,a4,a5,a6)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6)
```

AST · строки 237–241

```
240 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1, a2, a3, a4, a5, a6 )
```

<a id="sym-1624797"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 247 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1,a2,a3,a4,a5,a6)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6)
```

AST · строки 247–251

```
250 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1, a2, a3, a4, a5, a6 )
```

<a id="sym-1624798"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 258 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1,a2,a3,a4,a5,a6)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6)
```

AST · строки 258–262

```
261 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1, a2, a3, a4, a5, a6 )
```

<a id="sym-1624799"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 269 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1,a2,a3,a4,a5,a6)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6)
```

AST · строки 269–273

```
272 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1, a2, a3, a4, a5, a6 )
```

<a id="sym-1624800"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 281 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7)
```

AST · строки 281–285

```
284 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7 )
```

<a id="sym-1624801"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 291 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7)
```

AST · строки 291–295

```
294 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7 )
```

<a id="sym-1624802"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 302 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7)
```

AST · строки 302–306

```
305 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7 )
```

<a id="sym-1624803"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 313 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7)
```

AST · строки 313–317

```
316 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7 )
```

<a id="sym-1624804"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 325 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7,a8)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6,B7)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8)
```

AST · строки 325–329

```
328 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7, a8 )
```

<a id="sym-1624805"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 335 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7,a8)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6,B7)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8)
```

AST · строки 335–339

```
338 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7, a8 )
```

<a id="sym-1624806"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 346 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7,a8)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6,B7)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8)
```

AST · строки 346–350

```
349 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7, a8 )
```

<a id="sym-1624807"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 357 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7,a8)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6,B7)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8)
```

AST · строки 357–361

```
360 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7, a8 )
```

<a id="sym-1624808"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 369 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7,a8,a9)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6,B7,B8)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8,A9 a9)
```

AST · строки 369–373

```
372 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7, a8, a9 )
```

<a id="sym-1624809"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 379 · function

```
decltype(boost::BOOST_BIND (boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7,a8,a9)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6,B7,B8)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8,A9 a9)
```

AST · строки 379–383

```
382 Возвращает boost::BOOST_BIND( boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7, a8, a9 )
```

<a id="sym-1624810"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 390 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7,a8,a9)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6,B7,B8)BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8,A9 a9)
```

AST · строки 390–394

```
393 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7, a8, a9 )
```

<a id="sym-1624811"></a>

## BOOST_BIND

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/bind_mf_cc.hpp, строка 401 · function

```
decltype(boost::BOOST_BIND<Rt2> (boost::mem_fn (f),a1,a2,a3,a4,a5,a6,a7,a8,a9)) BOOST_BIND(R (BOOST_BIND_MF_CC T::* f)(B1,B2,B3,B4,B5,B6,B7,B8)const BOOST_BIND_MF_NOEXCEPT,A1 a1,A2 a2,A3 a3,A4 a4,A5 a5,A6 a6,A7 a7,A8 a8,A9 a9)
```

AST · строки 401–405

```
404 Возвращает boost::BOOST_BIND<Rt2>( boost::mem_fn( f ), a1, a2, a3, a4, a5, a6, a7, a8, a9 )
```

<a id="sym-1624812"></a>

## boost::_bi::tuple_for_each_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/tuple_for_each.hpp, строка 29 · function

```
F boost::_bi::tuple_for_each_impl(F && f,Tp && tp,integer_sequence<std::size_t,J...>)
```

AST · строки 29–34

```
31 Операция — using A = int[ 1 + sizeof...(J) ];
32 Объявляет — using std::get;
33 Возвращает (void)A{ 0, ((void)f(get<J>(std::forward<Tp>(tp))), 0)... }, std::forward<F>(f)
```

<a id="sym-1624813"></a>

## boost::_bi::tuple_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/tuple_for_each.hpp, строка 36 · function

```
F boost::_bi::tuple_for_each(F && f,Tp && tp)
```

AST · строки 36–40

```
38 Операция — using seq = make_index_sequence<std::tuple_size<typename std::remove_reference<Tp>::type>::value>;
39 Возвращает _bi::tuple_for_each_impl( std::forward<F>(f), std::forward<Tp>(tp), seq() )
```

<a id="sym-1624814"></a>

## boost::_bi::tuple_for_each_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/tuple_for_each.hpp, строка 44 · function

```
F boost::_bi::tuple_for_each_impl(F && f,Tp1 && tp1,Tp2 && tp2,integer_sequence<std::size_t,J...>)
```

AST · строки 44–49

```
46 Операция — using A = int[ 1 + sizeof...(J) ];
47 Объявляет — using std::get;
48 Возвращает (void)A{ 0, ((void)f( get<J>(std::forward<Tp1>(tp1)), get<J>(std::forward<Tp2>(tp2)) ), 0)... }, std::forward<F>(f)
```

<a id="sym-1624815"></a>

## boost::_bi::tuple_for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/detail/tuple_for_each.hpp, строка 51 · function

```
F boost::_bi::tuple_for_each(F && f,Tp1 && tp1,Tp2 && tp2)
```

AST · строки 51–55

```
53 Операция — using seq = make_index_sequence<std::tuple_size<typename std::remove_reference<Tp1>::type>::value>;
54 Возвращает _bi::tuple_for_each_impl( std::forward<F>(f), std::forward<Tp1>(tp1), std::forward<Tp2>(tp2), seq() )
```

<a id="sym-1624816"></a>

## boost::_bi::af0::af0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 26 · function

```
boost::_bi::af0::af0(F f)
```

AST · строки 26–28

```
26 Инициализирует — : f_(f)
27 Пустое тело функции.
```

<a id="sym-1624817"></a>

## boost::_bi::af0::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 30 · function

```
result_type boost::_bi::af0::operator ()()
```

Возвращает результат f_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает f_()
```

<a id="sym-1624818"></a>

## boost::_bi::af0::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 35 · function

```
result_type boost::_bi::af0::operator ()() const
```

Возвращает результат f_ без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает f_()
```

<a id="sym-1624819"></a>

## boost::_bi::af1::af1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 53 · function

```
boost::_bi::af1::af1(F f)
```

AST · строки 53–55

```
53 Инициализирует — : f_(f)
54 Пустое тело функции.
```

<a id="sym-1624820"></a>

## boost::_bi::af1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 57 · function

```
result_type boost::_bi::af1::operator ()(A1 a1)
```

Возвращает результат f_ с аргументами a1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает f_(a1)
```

<a id="sym-1624821"></a>

## boost::_bi::af1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 62 · function

```
result_type boost::_bi::af1::operator ()(A1 a1) const
```

Возвращает результат f_ с аргументами a1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает f_(a1)
```

<a id="sym-1624822"></a>

## boost::_bi::af2::af2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 82 · function

```
boost::_bi::af2::af2(F f)
```

AST · строки 82–84

```
82 Инициализирует — : f_(f)
83 Пустое тело функции.
```

<a id="sym-1624823"></a>

## boost::_bi::af2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 86 · function

```
result_type boost::_bi::af2::operator ()(A1 a1,A2 a2)
```

Возвращает результат f_ с аргументами a1, a2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает f_(a1, a2)
```

<a id="sym-1624824"></a>

## boost::_bi::af2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 91 · function

```
result_type boost::_bi::af2::operator ()(A1 a1,A2 a2) const
```

Возвращает результат f_ с аргументами a1, a2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает f_(a1, a2)
```

<a id="sym-1624825"></a>

## boost::_bi::af3::af3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 110 · function

```
boost::_bi::af3::af3(F f)
```

AST · строки 110–112

```
110 Инициализирует — : f_(f)
111 Пустое тело функции.
```

<a id="sym-1624826"></a>

## boost::_bi::af3::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 114 · function

```
result_type boost::_bi::af3::operator ()(A1 a1,A2 a2,A3 a3)
```

Возвращает результат f_ с аргументами a1, a2, a3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает f_(a1, a2, a3)
```

<a id="sym-1624827"></a>

## boost::_bi::af3::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 119 · function

```
result_type boost::_bi::af3::operator ()(A1 a1,A2 a2,A3 a3) const
```

Возвращает результат f_ с аргументами a1, a2, a3. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает f_(a1, a2, a3)
```

<a id="sym-1624828"></a>

## boost::_bi::af4::af4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 139 · function

```
boost::_bi::af4::af4(F f)
```

AST · строки 139–141

```
139 Инициализирует — : f_(f)
140 Пустое тело функции.
```

<a id="sym-1624829"></a>

## boost::_bi::af4::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 143 · function

```
result_type boost::_bi::af4::operator ()(A1 a1,A2 a2,A3 a3,A4 a4)
```

Возвращает результат f_ с аргументами a1, a2, a3, a4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает f_(a1, a2, a3, a4)
```

<a id="sym-1624830"></a>

## boost::_bi::af4::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 148 · function

```
result_type boost::_bi::af4::operator ()(A1 a1,A2 a2,A3 a3,A4 a4) const
```

Возвращает результат f_ с аргументами a1, a2, a3, a4. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает f_(a1, a2, a3, a4)
```

<a id="sym-1624831"></a>

## boost::make_adaptable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 160 · function

```
_bi::af0<R,F> boost::make_adaptable(F f)
```

AST · строки 160–163

```
162 Возвращает _bi::af0<R, F>(f)
```

<a id="sym-1624832"></a>

## boost::make_adaptable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 165 · function

```
_bi::af1<R,A1,F> boost::make_adaptable(F f)
```

AST · строки 165–168

```
167 Возвращает _bi::af1<R, A1, F>(f)
```

<a id="sym-1624833"></a>

## boost::make_adaptable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 170 · function

```
_bi::af2<R,A1,A2,F> boost::make_adaptable(F f)
```

AST · строки 170–173

```
172 Возвращает _bi::af2<R, A1, A2, F>(f)
```

<a id="sym-1624834"></a>

## boost::make_adaptable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 175 · function

```
_bi::af3<R,A1,A2,A3,F> boost::make_adaptable(F f)
```

AST · строки 175–178

```
177 Возвращает _bi::af3<R, A1, A2, A3, F>(f)
```

<a id="sym-1624835"></a>

## boost::make_adaptable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/make_adaptable.hpp, строка 180 · function

```
_bi::af4<R,A1,A2,A3,A4,F> boost::make_adaptable(F f)
```

AST · строки 180–183

```
182 Возвращает _bi::af4<R, A1, A2, A3, A4, F>(f)
```

<a id="sym-1624836"></a>

## boost::_mfi::mf::mf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 50 · function

```
boost::_mfi::mf::mf(Pm pm)
```

AST · строки 50–50

```
50 Инициализирует — : pm_( pm )
50 Пустое тело функции.
```

<a id="sym-1624837"></a>

## boost::_mfi::mf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 59 · function

```
R boost::_mfi::mf::operator ()(U && u,A...a) const
```

AST · строки 59–62

```
61 Возвращает (std::forward<U>( u ).*pm_)( std::forward<A>( a )... )
```

<a id="sym-1624838"></a>

## boost::_mfi::mf::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 72 · function

```
R boost::_mfi::mf::operator ()(U && u,A...a) const
```

AST с фрагментами · строки 72–75

```
74 Возвращает (get_pointer( std::forward<U>( u ) )->*pm_)( std::forward<A>( a )... )
```

<a id="sym-1624839"></a>

## boost::_mfi::mf::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 77 · function

```
bool boost::_mfi::mf::operator ==(mf const & rhs) const
```

Результат определяет оператор == для левого операнда pm_ и правого операнда rhs.pm_.

AST · строки 77–80

```
79 Возвращает pm_ == rhs.pm_
```

<a id="sym-1624840"></a>

## boost::_mfi::mf::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 82 · function

```
bool boost::_mfi::mf::operator !=(mf const & rhs) const
```

Результат определяет оператор != для левого операнда pm_ и правого операнда rhs.pm_.

AST · строки 82–85

```
84 Возвращает pm_ != rhs.pm_
```

<a id="sym-1624841"></a>

## boost::mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 93 · function

```
_mfi::mf<decltype(pmf) ,R,T,A...> boost::mem_fn(R (T::* pmf)(A...))
```

AST · строки 93–96

```
95 Возвращает pmf
```

<a id="sym-1624842"></a>

## boost::mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 99 · function

```
_mfi::mf<decltype(pmf) ,R,T,A...> boost::mem_fn(R (T::* pmf)(A...)const)
```

AST · строки 99–102

```
101 Возвращает pmf
```

<a id="sym-1624843"></a>

## boost::mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 107 · function

```
_mfi::mf<decltype(pmf) ,R,T,A...> boost::mem_fn(R (T::* pmf)(A...)noexcept)
```

AST · строки 107–110

```
109 Возвращает pmf
```

<a id="sym-1624844"></a>

## boost::mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 113 · function

```
_mfi::mf<decltype(pmf) ,R,T,A...> boost::mem_fn(R (T::* pmf)(A...)const noexcept)
```

AST · строки 113–116

```
115 Возвращает pmf
```

<a id="sym-1624845"></a>

## boost::mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 123 · function

```
_mfi::mf<decltype(pmf) ,R,T,A...> boost::mem_fn(R (__cdecl T::* pmf)(A...))
```

AST · строки 123–126

```
125 Возвращает pmf
```

<a id="sym-1624846"></a>

## boost::mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 129 · function

```
_mfi::mf<decltype(pmf) ,R,T,A...> boost::mem_fn(R (__cdecl T::* pmf)(A...)const)
```

AST · строки 129–132

```
131 Возвращает pmf
```

<a id="sym-1624847"></a>

## boost::mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 139 · function

```
_mfi::mf<decltype(pmf) ,R,T,A...> boost::mem_fn(R (__stdcall T::* pmf)(A...))
```

AST · строки 139–142

```
141 Возвращает pmf
```

<a id="sym-1624848"></a>

## boost::mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 145 · function

```
_mfi::mf<decltype(pmf) ,R,T,A...> boost::mem_fn(R (__stdcall T::* pmf)(A...)const)
```

AST · строки 145–148

```
147 Возвращает pmf
```

<a id="sym-1624849"></a>

## boost::mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 155 · function

```
_mfi::mf<decltype(pmf) ,R,T,A...> boost::mem_fn(R (__fastcall T::* pmf)(A...))
```

AST · строки 155–158

```
157 Возвращает pmf
```

<a id="sym-1624850"></a>

## boost::mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 161 · function

```
_mfi::mf<decltype(pmf) ,R,T,A...> boost::mem_fn(R (__fastcall T::* pmf)(A...)const)
```

AST · строки 161–164

```
163 Возвращает pmf
```

<a id="sym-1624851"></a>

## boost::_mfi::dm::dm

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 187 · function

```
boost::_mfi::dm::dm(Pm pm)
```

AST · строки 187–187

```
187 Инициализирует — : pm_( pm )
187 Пустое тело функции.
```

<a id="sym-1624852"></a>

## boost::_mfi::dm::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 196 · function

```
decltype(std::forward<U> (u).* pm_) boost::_mfi::dm::operator ()(U && u) const
```

AST · строки 196–199

```
198 Возвращает std::forward<U>( u ).*pm_
```

<a id="sym-1624853"></a>

## boost::_mfi::dm::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 209 · function

```
decltype(get_pointer (std::forward<U> (u))->* pm_) boost::_mfi::dm::operator ()(U && u) const
```

AST с фрагментами · строки 209–212

```
211 Возвращает get_pointer( std::forward<U>( u ) )->*pm_
```

<a id="sym-1624854"></a>

## boost::_mfi::dm::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 217 · function

```
R & boost::_mfi::dm::operator ()(U * u) const
```

Границы Ctags с фрагментами · строки 217–220

```
219 Возвращает u->*pm_
```

<a id="sym-1624855"></a>

## boost::_mfi::dm::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 223 · function

```
R const & boost::_mfi::dm::operator ()(U const * u) const
```

Границы Ctags с фрагментами · строки 223–226

```
225 Возвращает u->*pm_
```

<a id="sym-1624856"></a>

## boost::_mfi::dm::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 230 · function

```
bool boost::_mfi::dm::operator ==(dm const & rhs) const
```

Результат определяет оператор == для левого операнда pm_ и правого операнда rhs.pm_.

AST · строки 230–233

```
232 Возвращает pm_ == rhs.pm_
```

<a id="sym-1624857"></a>

## boost::_mfi::dm::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 235 · function

```
bool boost::_mfi::dm::operator !=(dm const & rhs) const
```

Результат определяет оператор != для левого операнда pm_ и правого операнда rhs.pm_.

AST · строки 235–238

```
237 Возвращает pm_ != rhs.pm_
```

<a id="sym-1624858"></a>

## boost::mem_fn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/mem_fn.hpp, строка 246 · function

```
_mfi::dm<R,T> boost::mem_fn(R T::* pm)
```

AST · строки 246–249

```
248 Возвращает pm
```

<a id="sym-1624859"></a>

## boost::_bi::protected_bind_t::protected_bind_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/protect.hpp, строка 45 · function

```
boost::_bi::protected_bind_t::protected_bind_t(F f)
```

AST · строки 45–47

```
45 Инициализирует — : f_( f )
46 Пустое тело функции.
```

<a id="sym-1624860"></a>

## boost::_bi::protected_bind_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/protect.hpp, строка 49 · function

```
decltype(f_ (std::forward<A> (a)...)) boost::_bi::protected_bind_t::operator ()(A &&...a)
```

AST · строки 49–52

```
51 Возвращает f_( std::forward<A>(a)... )
```

<a id="sym-1624861"></a>

## boost::_bi::protected_bind_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/protect.hpp, строка 54 · function

```
decltype(f_ (std::forward<A> (a)...)) boost::_bi::protected_bind_t::operator ()(A &&...a) const
```

AST · строки 54–57

```
56 Возвращает f_( std::forward<A>(a)... )
```

<a id="sym-1624862"></a>

## boost::protect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/bind/protect.hpp, строка 62 · function

```
_bi::protected_bind_t<F> boost::protect(F f)
```

AST · строки 62–65

```
64 Возвращает _bi::protected_bind_t<F>(f)
```

<a id="sym-1624863"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/blank.hpp, строка 58 · function

```
bool boost::operator ==(const blank &,const blank &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–61

```
60 Возвращает true
```

<a id="sym-1624864"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/blank.hpp, строка 63 · function

```
bool boost::operator <=(const blank &,const blank &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 63–66

```
65 Возвращает true
```

<a id="sym-1624865"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/blank.hpp, строка 68 · function

```
bool boost::operator >=(const blank &,const blank &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–71

```
70 Возвращает true
```

<a id="sym-1624866"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/blank.hpp, строка 73 · function

```
bool boost::operator !=(const blank &,const blank &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–76

```
75 Возвращает false
```

<a id="sym-1624867"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/blank.hpp, строка 78 · function

```
bool boost::operator <(const blank &,const blank &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–81

```
80 Возвращает false
```

<a id="sym-1624868"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/blank.hpp, строка 83 · function

```
bool boost::operator >(const blank &,const blank &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–86

```
85 Возвращает false
```

<a id="sym-1624869"></a>

## boost::callable_traits::detail::has_normal_call_operator::check::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/forward_declarations.hpp, строка 15 · function

```
boost::callable_traits::detail::has_normal_call_operator::check::check(std::nullptr_t)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1624870"></a>

## boost::callable_traits::detail::has_normal_call_operator::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/forward_declarations.hpp, строка 18 · prototype

```
std::int8_t boost::callable_traits::detail::has_normal_call_operator::test(check<decltype(& U::operator ()) ,& U::operator ()>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624871"></a>

## boost::callable_traits::detail::has_normal_call_operator::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/forward_declarations.hpp, строка 22 · prototype

```
std::int16_t boost::callable_traits::detail::has_normal_call_operator::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624872"></a>

## boost::callable_traits::detail::callable_dummy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/forward_declarations.hpp, строка 29 · function

```
void boost::callable_traits::detail::callable_dummy::operator ()()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1624873"></a>

## boost::callable_traits::detail::can_dereference_t::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/is_invocable_impl.hpp, строка 28 · prototype

```
std::int8_t boost::callable_traits::detail::can_dereference_t::test(check<typename std::remove_reference<decltype(* std::declval<U> ()) >::type> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624874"></a>

## boost::callable_traits::detail::can_dereference_t::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/is_invocable_impl.hpp, строка 33 · prototype

```
std::int16_t boost::callable_traits::detail::can_dereference_t::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1624875"></a>

## boost::callable_traits::detail::test_invoke::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/is_invocable_impl.hpp, строка 83 · prototype

```
success<decltype(std::declval<U> ()(static_cast<Rgs &&> (rgs)...)) > boost::callable_traits::detail::test_invoke::operator ()(int,Rgs &&...rgs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1624876"></a>

## boost::callable_traits::detail::test_invoke::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/is_invocable_impl.hpp, строка 86 · prototype

```
substitution_failure boost::callable_traits::detail::test_invoke::operator ()(long,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1624877"></a>

## boost::callable_traits::detail::test_invoke::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/is_invocable_impl.hpp, строка 91 · prototype

```
substitution_failure boost::callable_traits::detail::test_invoke::operator ()(...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1624878"></a>

## boost::callable_traits::detail::test_invoke::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/is_invocable_impl.hpp, строка 101 · prototype

```
success<decltype((std::declval<Obj> ().* std::declval<Pmf> ())(static_cast<Rgs &&> (rgs)...)) > boost::callable_traits::detail::test_invoke::operator ()(int,U && u,Rgs &&...rgs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1624879"></a>

## boost::callable_traits::detail::test_invoke::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/is_invocable_impl.hpp, строка 104 · prototype

```
substitution_failure boost::callable_traits::detail::test_invoke::operator ()(long,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1624880"></a>

## boost::callable_traits::detail::test_invoke::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/is_invocable_impl.hpp, строка 114 · prototype

```
success<decltype(std::declval<Obj> ().* std::declval<Pmd> ()) > boost::callable_traits::detail::test_invoke::operator ()(int,U && u) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1624881"></a>

## boost::callable_traits::detail::test_invoke::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/is_invocable_impl.hpp, строка 117 · prototype

```
substitution_failure boost::callable_traits::detail::test_invoke::operator ()(long,...) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1624882"></a>

## boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/set_function_qualifiers.hpp, строка 88 · prototype

```
boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS(const)
```

[Одноимённые определения макроса](macros.md#macro-61)

<a id="sym-1624883"></a>

## boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/set_function_qualifiers.hpp, строка 89 · prototype

```
boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS(volatile)
```

[Одноимённые определения макроса](macros.md#macro-61)

<a id="sym-1624884"></a>

## boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/set_function_qualifiers.hpp, строка 90 · prototype

```
boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS(const volatile)
```

[Одноимённые определения макроса](macros.md#macro-61)

<a id="sym-1624885"></a>

## boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/set_function_qualifiers.hpp, строка 96 · prototype

```
boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS(const &)
```

[Одноимённые определения макроса](macros.md#macro-61)

<a id="sym-1624886"></a>

## boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/set_function_qualifiers.hpp, строка 97 · prototype

```
boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS(const &&)
```

[Одноимённые определения макроса](macros.md#macro-61)

<a id="sym-1624887"></a>

## boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/set_function_qualifiers.hpp, строка 98 · prototype

```
boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS(volatile &)
```

[Одноимённые определения макроса](macros.md#macro-61)

<a id="sym-1624888"></a>

## boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/set_function_qualifiers.hpp, строка 99 · prototype

```
boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS(volatile &&)
```

[Одноимённые определения макроса](macros.md#macro-61)

<a id="sym-1624889"></a>

## boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/set_function_qualifiers.hpp, строка 100 · prototype

```
boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS(const volatile &)
```

[Одноимённые определения макроса](macros.md#macro-61)

<a id="sym-1624890"></a>

## boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/set_function_qualifiers.hpp, строка 101 · prototype

```
boost::callable_traits::detail::BOOST_CLBL_TRTS_SET_FUNCTION_QUALIFIERS(const volatile &&)
```

[Одноимённые определения макроса](macros.md#macro-61)

<a id="sym-1624891"></a>

## boost::callable_traits::detail::invalid_type::invalid_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/utility.hpp, строка 23 · prototype

```
boost::callable_traits::detail::invalid_type::invalid_type()
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1624892"></a>

## boost::callable_traits::detail::reference_error::reference_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/callable_traits/detail/utility.hpp, строка 24 · prototype

```
boost::callable_traits::detail::reference_error::reference_error()
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1624893"></a>

## boost::charconv::detail::apply_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/apply_sign.hpp, строка 29 · function

```
Unsigned_Integer boost::charconv::detail::apply_sign(Integer val)
```

AST · строки 29–32

```
31 Возвращает -(static_cast<Unsigned_Integer>(val))
```

<a id="sym-1624894"></a>

## boost::charconv::detail::apply_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/apply_sign.hpp, строка 35 · function

```
Unsigned_Integer boost::charconv::detail::apply_sign(Unsigned_Integer val)
```

AST · строки 35–38

```
37 Возвращает val
```

<a id="sym-1624895"></a>

## boost::charconv::detail::get_real_precision

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/buffer_sizing.hpp, строка 22 · function

```
int boost::charconv::detail::get_real_precision(int precision=-1)
```

AST с фрагментами · строки 22–55

```
27 Объявляет — int real_precision;
28 Вызывает BOOST_IF_CONSTEXPR (!std::is_same<Real, long double>::value #ifdef BOOST_CHARCONV_HAS_QUADMATH && !std::is_same<Real, __float128>::value #endif )
34 Записывает в real_precision значение precision == -1 ? std::numeric_limits<Real>::max_digits10 : precision
36 Фрагмент с неоднозначным синтаксисом — else {
38 Ветка препроцессора — #ifdef BOOST_CHARCONV_HAS_QUADMATH
39   Вложенное определение — BOOST_CHARCONV_IF_CONSTEXPR (std::is_same<Real, __float128>::value)
43   Операция — else
46 Ветка препроцессора — #if BOOST_CHARCONV_LDBL_BITS == 128
47   Записывает в real_precision значение 33
48   Ветка препроцессора — #else
49     Записывает в real_precision значение 18
```

<a id="sym-1624896"></a>

## boost::charconv::detail::total_buffer_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/buffer_sizing.hpp, строка 58 · function

```
int boost::charconv::detail::total_buffer_length(int real_precision,Int exp,bool signed_value)
```

AST · строки 58–62

```
61 Возвращает static_cast<int>(signed_value) + 1 + real_precision + 2 + num_digits(exp)
```

<a id="sym-1624897"></a>

## boost::charconv::detail::compute_float32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/compute_float32.hpp, строка 15 · function

```
float boost::charconv::detail::compute_float32(std::int64_t power,std::uint64_t i,bool negative,bool & success)
```

AST · строки 15–51

```
17 Объявляет — const double d = compute_float64(power, i, negative, success);
18 Объявляет — float return_val;
20 Если (success)
27   Если (d > static_cast<double>((std::numeric_limits<float>::max)()) || d < static_cast<double>((std::numeric_limits<float>::lowest)()))
30     Записывает в return_val значение negative ? -HUGE_VALF : HUGE_VALF
31     Записывает в success значение false
33   Иначе
35     Записывает в return_val значение static_cast<float>(d)
38 Иначе
40   Если (power > 38)
42     Записывает в return_val значение negative ? -HUGE_VALF : HUGE_VALF
44   Иначе
46     Записывает в return_val значение negative ? -0.0F : 0.0F
50 Возвращает return_val
```

<a id="sym-1624898"></a>

## boost::charconv::detail::compute_float64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/compute_float64.hpp, строка 30 · function

```
double boost::charconv::detail::compute_float64(std::int64_t power,std::uint64_t i,bool negative,bool & success)
```

AST с фрагментами · строки 30–197

```
32 Объявляет — static constexpr auto smallest_power = -325;
33 Объявляет — static constexpr auto largest_power = 308;
39 Ветка препроцессора — #if (FLT_EVAL_METHOD != 1) && (FLT_EVAL_METHOD != 0)
40   Если (0 <= power && power <= 22 && i <= UINT64_C(9007199254740991))
42     Если (-22 <= power && power <= 22 && i <= UINT64_C(9007199254740991))
54       Объявляет — auto d = static_cast<double>(i);
56       Если (power < 0)
58         Записывает в d значение d / powers_of_ten[-power]
60       Иначе
62         Записывает в d значение d * powers_of_ten[power]
65       Если (negative)
67         Записывает в d значение -d
70       Записывает в success значение true
71       Возвращает d
92   Если (i == 0 || power < smallest_power)
94     Возвращает negative ? -0.0 : 0.0
96   Иначе
96     Если (power > largest_power)
98       Возвращает negative ? -HUGE_VAL : HUGE_VAL
101   Объявляет — const std::uint64_t factor_significand = significands_table::significand_64[power - smallest_power];
102   Объявляет — const std::int64_t exponent = (((152170 + 65536) * power) >> 16) + 1024 + 63;
103   Объявляет — int leading_zeros = boost::core::countl_zero(i);
104   Обновляет i операцией <<= с static_cast<std::uint64_t>(leading_zeros)
106   Объявляет — uint128 product = umul128(i, factor_significand);
107   Объявляет — std::uint64_t low = product.low;
108   Объявляет — std::uint64_t high = product.high;
124   Если (BOOST_UNLIKELY((high & 0x1FF) == 0x1FF) && (low + i < low))
126     Объявляет — const std::uint64_t factor_significand_low = significands_table::significand_128[power - smallest_power];
127     Записывает в product значение umul128(i, factor_significand_low)
129     Объявляет — const std::uint64_t product_middle2 = product.high;
130     Объявляет — const std::uint64_t product_middle1 = low;
131     Объявляет — std::uint64_t product_high = high;
132     Объявляет — const std::uint64_t product_middle = product_middle1 + product_middle2;
134     Если (product_middle < product_middle1)
136       Операция — product_high++
151     Записывает в low значение product_middle
152     Записывает в high значение product_high
157   Объявляет — const std::uint64_t upper_bit = high >> 63;
158   Объявляет — std::uint64_t significand = high >> (upper_bit + 9);
159   Обновляет leading_zeros операцией += с static_cast<int>(1 ^ upper_bit)
162   Если (BOOST_UNLIKELY((low == 0) && ((high & 0x1FF) == 0) && ((significand & 3) == 1)))
165     Записывает в success значение false
166     Возвращает 0
169   Обновляет significand операцией += с significand & 1
170   Обновляет significand операцией >>= с 1
173   Если (significand >= (UINT64_C(1) << 53))
175     Записывает в significand значение (UINT64_C(1) << 52)
176     Операция — leading_zeros--
179   Обновляет significand операцией &= с ~(UINT64_C(1) << 52)
180   Объявляет — const auto real_exponent = static_cast<std::uint64_t>(exponent - leading_zeros);
183   Если (BOOST_UNLIKELY((real_exponent < 1) || (real_exponent > 2046)))
185     Записывает в success значение false
186     Возвращает 0
189   Обновляет significand операцией |= с real_exponent << 52
190   Обновляет significand операцией |= с ((static_cast<std::uint64_t>(negative) << 63))
192   Объявляет — double d;
193   Вызывает std::memcpy(&d, &significand, sizeof(d))
195   Записывает в success значение true
196   Возвращает d
```

<a id="sym-1624899"></a>

## boost::charconv::detail::fast_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/compute_float80.hpp, строка 41 · function

```
ResultType boost::charconv::detail::fast_path(std::int64_t q,Unsigned_Integer w,bool negative,ArrayPtr table)
```

AST · строки 41–66

```
49 Объявляет — auto ld = static_cast<ResultType>(w);
51 Если (q < 0)
53   Обновляет ld операцией /= с table[-q]
55 Иначе
57   Обновляет ld операцией *= с table[q]
60 Если (negative)
62   Записывает в ld значение -ld
65 Возвращает ld
```

<a id="sym-1624900"></a>

## boost::charconv::detail::compute_float80

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/compute_float80.hpp, строка 69 · function

```
ResultType boost::charconv::detail::compute_float80(std::int64_t q,Unsigned_Integer w,bool negative,std::errc & success)
```

AST · строки 69–108

```
73 Объявляет — static constexpr auto smallest_power = -4951 - 39;
74 Объявляет — static constexpr auto largest_power = 4932;
81 Объявляет — static constexpr auto clinger_max_exp = BOOST_CHARCONV_LDBL_BITS == 80 ? 27 : 48;
82 Объявляет — static constexpr auto clinger_min_exp = BOOST_CHARCONV_LDBL_BITS == 80 ? -34 : -55;
84 Если (clinger_min_exp <= q && q <= clinger_max_exp && w <= static_cast<Unsigned_Integer>(1) << 113)
86   Записывает в success значение std::errc()
87   Возвращает fast_path<ResultType>(q, w, negative, powers_of_ten_ld)
90 Если (w == 0)
92   Записывает в success значение std::errc()
93   Возвращает negative ? -0.0L : 0.0L
95 Иначе
95   Если (q > largest_power)
97     Записывает в success значение std::errc::result_out_of_range
98     Возвращает negative ? -HUGE_VALL : HUGE_VALL
100   Иначе
100     Если (q < smallest_power)
102       Записывает в success значение std::errc::result_out_of_range
103       Возвращает negative ? -0.0L : 0.0L
106 Записывает в success значение std::errc::not_supported
107 Возвращает 0
```

<a id="sym-1624901"></a>

## boost::charconv::detail::dragonbox_float_traits::carrier_to_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 82 · function

```
T boost::charconv::detail::dragonbox_float_traits::carrier_to_float(carrier_uint u)
```

AST · строки 82–87

```
84 Объявляет — T x;
85 Вызывает std::memcpy(&x, &u, sizeof(carrier_uint))
86 Возвращает x
```

<a id="sym-1624902"></a>

## boost::charconv::detail::dragonbox_float_traits::float_to_carrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 90 · function

```
carrier_uint boost::charconv::detail::dragonbox_float_traits::float_to_carrier(T x)
```

AST · строки 90–95

```
92 Объявляет — carrier_uint u;
93 Вызывает std::memcpy(&u, &x, sizeof(carrier_uint))
94 Возвращает u
```

<a id="sym-1624903"></a>

## boost::charconv::detail::dragonbox_float_traits::extract_exponent_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 100 · function

```
unsigned boost::charconv::detail::dragonbox_float_traits::extract_exponent_bits(carrier_uint u)
```

AST · строки 100–103

```
102 Возвращает static_cast<unsigned>(u >> format::significand_bits) & ((static_cast<unsigned int>(1) << format::exponent_bits) - 1)
```

<a id="sym-1624904"></a>

## boost::charconv::detail::dragonbox_float_traits::extract_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 108 · function

```
carrier_uint boost::charconv::detail::dragonbox_float_traits::extract_significand_bits(carrier_uint u)
```

AST · строки 108–111

```
110 Возвращает carrier_uint(u & carrier_uint((carrier_uint(1) << format::significand_bits) - 1))
```

<a id="sym-1624905"></a>

## boost::charconv::detail::dragonbox_float_traits::remove_exponent_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 114 · function

```
carrier_uint boost::charconv::detail::dragonbox_float_traits::remove_exponent_bits(carrier_uint u,unsigned int exponent_bits)
```

AST · строки 114–117

```
116 Возвращает u ^ (carrier_uint(exponent_bits) << format::significand_bits)
```

<a id="sym-1624906"></a>

## boost::charconv::detail::dragonbox_float_traits::remove_sign_bit_and_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 120 · function

```
carrier_uint boost::charconv::detail::dragonbox_float_traits::remove_sign_bit_and_shift(carrier_uint u)
```

AST · строки 120–122

```
121 Возвращает carrier_uint(carrier_uint(u) << 1)
```

<a id="sym-1624907"></a>

## boost::charconv::detail::dragonbox_float_traits::binary_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 129 · function

```
int boost::charconv::detail::dragonbox_float_traits::binary_exponent(unsigned exponent_bits)
```

AST · строки 129–132

```
131 Возвращает static_cast<int>(exponent_bits == 0 ? format::min_exponent : int(exponent_bits) + format::exponent_bias)
```

<a id="sym-1624908"></a>

## boost::charconv::detail::dragonbox_float_traits::binary_significand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 136 · function

```
carrier_uint boost::charconv::detail::dragonbox_float_traits::binary_significand(carrier_uint significand_bits,unsigned exponent_bits)
```

AST · строки 136–139

```
138 Возвращает exponent_bits == 0 ? significand_bits : significand_bits | (carrier_uint(1) << format::significand_bits)
```

<a id="sym-1624909"></a>

## boost::charconv::detail::dragonbox_float_traits::is_nonzero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 143 · function

```
bool boost::charconv::detail::dragonbox_float_traits::is_nonzero(carrier_uint u)
```

AST · строки 143–146

```
145 Возвращает (u << 1) != 0
```

<a id="sym-1624910"></a>

## boost::charconv::detail::dragonbox_float_traits::is_positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 148 · function

```
bool boost::charconv::detail::dragonbox_float_traits::is_positive(carrier_uint u)
```

AST · строки 148–151

```
150 Возвращает u < (carrier_uint(1) << (format::significand_bits + format::exponent_bits))
```

<a id="sym-1624911"></a>

## boost::charconv::detail::dragonbox_float_traits::is_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 153 · function

```
bool boost::charconv::detail::dragonbox_float_traits::is_negative(carrier_uint u)
```

AST · строки 153–156

```
155 Возвращает !is_positive(u)
```

<a id="sym-1624912"></a>

## boost::charconv::detail::dragonbox_float_traits::is_finite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 158 · function

```
bool boost::charconv::detail::dragonbox_float_traits::is_finite(unsigned exponent_bits)
```

AST · строки 158–161

```
160 Возвращает exponent_bits != ((1u << format::exponent_bits) - 1)
```

<a id="sym-1624913"></a>

## boost::charconv::detail::dragonbox_float_traits::has_all_zero_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 163 · function

```
bool boost::charconv::detail::dragonbox_float_traits::has_all_zero_significand_bits(carrier_uint u)
```

AST · строки 163–166

```
165 Возвращает (u << 1) == 0
```

<a id="sym-1624914"></a>

## boost::charconv::detail::dragonbox_float_traits::has_even_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 168 · function

```
bool boost::charconv::detail::dragonbox_float_traits::has_even_significand_bits(carrier_uint u)
```

AST · строки 168–171

```
170 Возвращает u % 2 == 0
```

<a id="sym-1624915"></a>

## boost::charconv::detail::dragonbox_float_bits::dragonbox_float_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 194 · prototype

```
boost::charconv::detail::dragonbox_float_bits::dragonbox_float_bits()
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1624916"></a>

## boost::charconv::detail::dragonbox_float_bits::dragonbox_float_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 195 · function

```
boost::charconv::detail::dragonbox_float_bits::dragonbox_float_bits(carrier_uint bit_pattern)
```

AST · строки 195–195

```
195 Инициализирует — : u{bit_pattern}
195 Пустое тело функции.
```

<a id="sym-1624917"></a>

## boost::charconv::detail::dragonbox_float_bits::dragonbox_float_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 196 · function

```
boost::charconv::detail::dragonbox_float_bits::dragonbox_float_bits(T float_value)
```

AST · строки 196–197

```
197 Инициализирует — : u{traits_type::float_to_carrier(float_value)}
197 Пустое тело функции.
```

<a id="sym-1624918"></a>

## boost::charconv::detail::dragonbox_float_bits::to_float

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 199 · function

```
T boost::charconv::detail::dragonbox_float_bits::to_float() const
```

Возвращает результат traits_type::carrier_to_float с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает traits_type::carrier_to_float(u)
```

<a id="sym-1624919"></a>

## boost::charconv::detail::dragonbox_float_bits::extract_exponent_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 207 · function

```
unsigned int boost::charconv::detail::dragonbox_float_bits::extract_exponent_bits() const
```

Возвращает результат traits_type::extract_exponent_bits с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 207–210

```
209 Возвращает traits_type::extract_exponent_bits(u)
```

<a id="sym-1624920"></a>

## boost::charconv::detail::dragonbox_float_bits::extract_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 215 · function

```
carrier_uint boost::charconv::detail::dragonbox_float_bits::extract_significand_bits() const
```

Возвращает результат traits_type::extract_significand_bits с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает traits_type::extract_significand_bits(u)
```

<a id="sym-1624921"></a>

## boost::charconv::detail::dragonbox_float_bits::remove_exponent_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 221 · function

```
auto boost::charconv::detail::dragonbox_float_bits::remove_exponent_bits(unsigned int exponent_bits) const
```

AST · строки 221–224

```
223 Возвращает dragonbox_signed_significand_bits<type, traits_type>(traits_type::remove_exponent_bits(u, exponent_bits))
```

<a id="sym-1624922"></a>

## boost::charconv::detail::dragonbox_float_bits::binary_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 227 · function

```
int boost::charconv::detail::dragonbox_float_bits::binary_exponent(unsigned exponent_bits)
```

Возвращает результат traits_type::binary_exponent с аргументами exponent_bits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает traits_type::binary_exponent(exponent_bits)
```

<a id="sym-1624923"></a>

## boost::charconv::detail::dragonbox_float_bits::binary_exponent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 232 · function

```
int boost::charconv::detail::dragonbox_float_bits::binary_exponent() const
```

AST · строки 232–235

```
234 Возвращает binary_exponent(extract_exponent_bits())
```

<a id="sym-1624924"></a>

## boost::charconv::detail::dragonbox_float_bits::binary_significand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 239 · function

```
carrier_uint boost::charconv::detail::dragonbox_float_bits::binary_significand(carrier_uint significand_bits,unsigned exponent_bits)
```

Возвращает результат traits_type::binary_significand с аргументами significand_bits, exponent_bits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает traits_type::binary_significand(significand_bits, exponent_bits)
```

<a id="sym-1624925"></a>

## boost::charconv::detail::dragonbox_float_bits::binary_significand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 244 · function

```
carrier_uint boost::charconv::detail::dragonbox_float_bits::binary_significand() const
```

AST · строки 244–247

```
246 Возвращает binary_significand(extract_significand_bits(), extract_exponent_bits())
```

<a id="sym-1624926"></a>

## boost::charconv::detail::dragonbox_float_bits::is_nonzero

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 249 · function

```
bool boost::charconv::detail::dragonbox_float_bits::is_nonzero() const
```

Возвращает результат traits_type::is_nonzero с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает traits_type::is_nonzero(u)
```

<a id="sym-1624927"></a>

## boost::charconv::detail::dragonbox_float_bits::is_positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 254 · function

```
bool boost::charconv::detail::dragonbox_float_bits::is_positive() const
```

Возвращает результат traits_type::is_positive с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает traits_type::is_positive(u)
```

<a id="sym-1624928"></a>

## boost::charconv::detail::dragonbox_float_bits::is_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 259 · function

```
bool boost::charconv::detail::dragonbox_float_bits::is_negative() const
```

Возвращает результат traits_type::is_negative с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает traits_type::is_negative(u)
```

<a id="sym-1624929"></a>

## boost::charconv::detail::dragonbox_float_bits::is_finite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 264 · function

```
bool boost::charconv::detail::dragonbox_float_bits::is_finite(unsigned exponent_bits) const
```

Возвращает результат traits_type::is_finite с аргументами exponent_bits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает traits_type::is_finite(exponent_bits)
```

<a id="sym-1624930"></a>

## boost::charconv::detail::dragonbox_float_bits::is_finite

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 269 · function

```
bool boost::charconv::detail::dragonbox_float_bits::is_finite() const
```

AST · строки 269–272

```
271 Возвращает traits_type::is_finite(extract_exponent_bits())
```

<a id="sym-1624931"></a>

## boost::charconv::detail::dragonbox_float_bits::has_even_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 274 · function

```
bool boost::charconv::detail::dragonbox_float_bits::has_even_significand_bits() const
```

Возвращает результат traits_type::has_even_significand_bits с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает traits_type::has_even_significand_bits(u)
```

<a id="sym-1624932"></a>

## boost::charconv::detail::dragonbox_signed_significand_bits::dragonbox_signed_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 289 · prototype

```
boost::charconv::detail::dragonbox_signed_significand_bits::dragonbox_signed_significand_bits()
```

Явное объявление · строки 289–289

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1624933"></a>

## boost::charconv::detail::dragonbox_signed_significand_bits::dragonbox_signed_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 290 · function

```
boost::charconv::detail::dragonbox_signed_significand_bits::dragonbox_signed_significand_bits(carrier_uint bit_pattern)
```

AST · строки 290–291

```
291 Инициализирует — : u{bit_pattern}
291 Пустое тело функции.
```

<a id="sym-1624934"></a>

## boost::charconv::detail::dragonbox_signed_significand_bits::remove_sign_bit_and_shift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 294 · function

```
carrier_uint boost::charconv::detail::dragonbox_signed_significand_bits::remove_sign_bit_and_shift() const
```

Возвращает результат traits_type::remove_sign_bit_and_shift с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает traits_type::remove_sign_bit_and_shift(u)
```

<a id="sym-1624935"></a>

## boost::charconv::detail::dragonbox_signed_significand_bits::is_positive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 299 · function

```
bool boost::charconv::detail::dragonbox_signed_significand_bits::is_positive() const
```

Возвращает результат traits_type::is_positive с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает traits_type::is_positive(u)
```

<a id="sym-1624936"></a>

## boost::charconv::detail::dragonbox_signed_significand_bits::is_negative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 304 · function

```
bool boost::charconv::detail::dragonbox_signed_significand_bits::is_negative() const
```

Возвращает результат traits_type::is_negative с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает traits_type::is_negative(u)
```

<a id="sym-1624937"></a>

## boost::charconv::detail::dragonbox_signed_significand_bits::has_all_zero_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 309 · function

```
bool boost::charconv::detail::dragonbox_signed_significand_bits::has_all_zero_significand_bits() const
```

Возвращает результат traits_type::has_all_zero_significand_bits с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает traits_type::has_all_zero_significand_bits(u)
```

<a id="sym-1624938"></a>

## boost::charconv::detail::dragonbox_signed_significand_bits::has_even_significand_bits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 314 · function

```
bool boost::charconv::detail::dragonbox_signed_significand_bits::has_even_significand_bits() const
```

Возвращает результат traits_type::has_even_significand_bits с аргументами u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает traits_type::has_even_significand_bits(u)
```

<a id="sym-1624939"></a>

## boost::charconv::detail::div::check_divisibility_and_divide_by_pow10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 347 · function

```
BOOST_CXX14_CONSTEXPR bool boost::charconv::detail::div::check_divisibility_and_divide_by_pow10(std::uint32_t & n)
```

AST · строки 347–361

```
351 Вызывает BOOST_CHARCONV_ASSERT(n <= compute_power(UINT32_C(10), N + 1))
353 Операция — using info = divide_by_pow10_info<N>;
354 Обновляет n операцией *= с info::magic_number
356 Объявляет — constexpr auto mask = std::uint32_t(std::uint32_t(1) << info::shift_amount) - 1;
357 Объявляет — bool result = ((n & mask) < info::magic_number);
359 Обновляет n операцией >>= с info::shift_amount
360 Возвращает result
```

<a id="sym-1624940"></a>

## boost::charconv::detail::div::small_division_by_pow10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 366 · function

```
BOOST_CXX14_CONSTEXPR std::uint32_t boost::charconv::detail::div::small_division_by_pow10(std::uint32_t n)
```

Границы Ctags · строки 366–373

```
370 Вызывает BOOST_CHARCONV_ASSERT(n <= compute_power(UINT32_C(10), N + 1))
372 Возвращает (n * divide_by_pow10_info<N>::magic_number) >> divide_by_pow10_info<N>::shift_amount
```

<a id="sym-1624941"></a>

## boost::charconv::detail::div::divide_by_pow10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 378 · function

```
BOOST_CXX14_CONSTEXPR UInt boost::charconv::detail::div::divide_by_pow10(UInt n)
```

AST с фрагментами · строки 378–401

```
386 Вызывает BOOST_IF_CONSTEXPR (std::is_same<UInt, std::uint32_t>::value && N == 2)
388 Возвращает static_cast<UInt>(umul64(static_cast<std::uint32_t>(n), UINT32_C(1374389535)) >> 37)
392 Объявляет — else BOOST_IF_CONSTEXPR (std::is_same<UInt, std::uint64_t>::value && N == 3 && n_max <= UINT64_C(15534100272597517998))
394 Возвращает static_cast<UInt>(umul128_upper64(n, UINT64_C(2361183241434822607)) >> 7)
396 Операция — else { BOOST_CXX14_CONSTEXPR auto divisor = compute_power(static_cast<UInt>(10), N)
399 Возвращает n / divisor
```

<a id="sym-1624942"></a>

## boost::charconv::detail::div::divide_by_pow10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 409 · function

```
BOOST_CXX14_CONSTEXPR UInt boost::charconv::detail::div::divide_by_pow10(unsigned N,BOOST_ATTRIBUTE_UNUSED UInt n_max,UInt n)
```

AST с фрагментами · строки 409–426

```
411 Вызывает BOOST_IF_CONSTEXPR (std::is_same<UInt, std::uint32_t>::value && N == 2)
413 Возвращает static_cast<UInt>(umul64(static_cast<std::uint32_t>(n), static_cast<std::uint32_t>(1374389535)) >> UINT32_C(37))
417 Объявляет — else BOOST_IF_CONSTEXPR (std::is_same<UInt, std::uint64_t>::value && N == 3 && n_max <= UINT64_C(15534100272597517998))
419 Возвращает static_cast<UInt>(umul128_upper64(n, UINT64_C(2361183241434822607)) >> 7)
421 Операция — else { auto divisor = compute_power(static_cast<UInt>(10), N)
424 Возвращает n / divisor
```

<a id="sym-1624943"></a>

## boost::charconv::detail::policy_impl::sign::ignore::handle_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 893 · function

```
BOOST_CXX14_CONSTEXPR void boost::charconv::detail::policy_impl::sign::ignore::handle_sign(SignedSignificandBits,ReturnType &)
```

AST · строки 893–893

```
893 Пустое тело функции.
```

<a id="sym-1624944"></a>

## boost::charconv::detail::policy_impl::sign::return_sign::handle_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 902 · function

```
BOOST_CXX14_CONSTEXPR void boost::charconv::detail::policy_impl::sign::return_sign::handle_sign(SignedSignificandBits s,ReturnType & r)
```

AST · строки 902–905

```
904 Записывает в r.is_negative значение s.is_negative()
```

<a id="sym-1624945"></a>

## boost::charconv::detail::policy_impl::trailing_zero::ignore::on_trailing_zeros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 919 · function

```
BOOST_CXX14_CONSTEXPR void boost::charconv::detail::policy_impl::trailing_zero::ignore::on_trailing_zeros(ReturnType &)
```

AST · строки 919–919

```
919 Пустое тело функции.
```

<a id="sym-1624946"></a>

## boost::charconv::detail::policy_impl::trailing_zero::ignore::no_trailing_zeros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 922 · function

```
BOOST_CXX14_CONSTEXPR void boost::charconv::detail::policy_impl::trailing_zero::ignore::no_trailing_zeros(ReturnType &)
```

AST · строки 922–922

```
922 Пустое тело функции.
```

<a id="sym-1624947"></a>

## boost::charconv::detail::policy_impl::trailing_zero::remove::on_trailing_zeros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 931 · function

```
BOOST_FORCEINLINE void boost::charconv::detail::policy_impl::trailing_zero::remove::on_trailing_zeros(ReturnType & r)
```

AST · строки 931–934

```
933 Обновляет r.exponent операцией += с Impl::remove_trailing_zeros(r.significand)
```

<a id="sym-1624948"></a>

## boost::charconv::detail::policy_impl::trailing_zero::remove::no_trailing_zeros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 937 · function

```
BOOST_CXX14_CONSTEXPR void boost::charconv::detail::policy_impl::trailing_zero::remove::no_trailing_zeros(ReturnType &)
```

AST · строки 937–937

```
937 Пустое тело функции.
```

<a id="sym-1624949"></a>

## boost::charconv::detail::policy_impl::trailing_zero::report::on_trailing_zeros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 946 · function

```
BOOST_CXX14_CONSTEXPR void boost::charconv::detail::policy_impl::trailing_zero::report::on_trailing_zeros(ReturnType & r)
```

Выполняет присваивание r.may_have_trailing_zeros из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 946–949

```
948 Записывает в r.may_have_trailing_zeros значение true
```

<a id="sym-1624950"></a>

## boost::charconv::detail::policy_impl::trailing_zero::report::no_trailing_zeros

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 952 · function

```
BOOST_CXX14_CONSTEXPR void boost::charconv::detail::policy_impl::trailing_zero::report::no_trailing_zeros(ReturnType & r)
```

Выполняет присваивание r.may_have_trailing_zeros из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 952–955

```
954 Записывает в r.may_have_trailing_zeros значение false
```

<a id="sym-1624951"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::symmetric_boundary::include_left_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 975 · function

```
bool boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::symmetric_boundary::include_left_endpoint() const
```

AST · строки 975–975

```
975 Возвращает is_closed
```

<a id="sym-1624952"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::symmetric_boundary::include_right_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 976 · function

```
bool boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::symmetric_boundary::include_right_endpoint() const
```

AST · строки 976–976

```
976 Возвращает is_closed
```

<a id="sym-1624953"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::asymmetric_boundary::include_left_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 983 · function

```
bool boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::asymmetric_boundary::include_left_endpoint() const
```

AST · строки 983–983

```
983 Возвращает is_left_closed
```

<a id="sym-1624954"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::asymmetric_boundary::include_right_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 984 · function

```
bool boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::asymmetric_boundary::include_right_endpoint() const
```

Возвращает результат применения оператора ! к is_left_closed.

AST · строки 984–984

```
984 Возвращает !is_left_closed
```

<a id="sym-1624955"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::closed::include_left_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 990 · function

```
bool boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::closed::include_left_endpoint()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 990–990

```
990 Возвращает true
```

<a id="sym-1624956"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::closed::include_right_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 991 · function

```
bool boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::closed::include_right_endpoint()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 991–991

```
991 Возвращает true
```

<a id="sym-1624957"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::open::include_left_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 997 · function

```
bool boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::open::include_left_endpoint()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 997–997

```
997 Возвращает false
```

<a id="sym-1624958"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::open::include_right_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 998 · function

```
bool boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::open::include_right_endpoint()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 998–998

```
998 Возвращает false
```

<a id="sym-1624959"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::left_closed_right_open::include_left_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1004 · function

```
bool boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::left_closed_right_open::include_left_endpoint()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1004–1004

```
1004 Возвращает true
```

<a id="sym-1624960"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::left_closed_right_open::include_right_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1005 · function

```
bool boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::left_closed_right_open::include_right_endpoint()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1005–1005

```
1005 Возвращает false
```

<a id="sym-1624961"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::right_closed_left_open::include_left_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1011 · function

```
bool boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::right_closed_left_open::include_left_endpoint()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1011–1011

```
1011 Возвращает false
```

<a id="sym-1624962"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::right_closed_left_open::include_right_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1012 · function

```
bool boost::charconv::detail::policy_impl::decimal_to_binary_rounding::interval_type::right_closed_left_open::include_right_endpoint()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1012–1012

```
1012 Возвращает true
```

<a id="sym-1624963"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_to_even::delegate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1028 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_to_even::delegate(SignedSignificandBits,Func f)
```

Возвращает результат f с аргументами nearest_to_even{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1028–1031

```
1030 Возвращает f(nearest_to_even{})
```

<a id="sym-1624964"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_to_even::invoke_normal_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1035 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_to_even::invoke_normal_interval_case(SignedSignificandBits s,Func && f)
```

AST · строки 1035–1038

```
1037 Возвращает f(s.has_even_significand_bits())
```

<a id="sym-1624965"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_to_even::invoke_shorter_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1042 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_to_even::invoke_shorter_interval_case(SignedSignificandBits,Func && f)
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1042–1045

```
1044 Возвращает f()
```

<a id="sym-1624966"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_to_odd::delegate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1056 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_to_odd::delegate(SignedSignificandBits,Func && f)
```

Возвращает результат f с аргументами nearest_to_odd{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1056–1059

```
1058 Возвращает f(nearest_to_odd{})
```

<a id="sym-1624967"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_to_odd::invoke_normal_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1063 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_to_odd::invoke_normal_interval_case(SignedSignificandBits s,Func && f)
```

AST · строки 1063–1066

```
1065 Возвращает f(!s.has_even_significand_bits())
```

<a id="sym-1624968"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_to_odd::invoke_shorter_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1070 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_to_odd::invoke_shorter_interval_case(SignedSignificandBits,Func && f)
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1070–1073

```
1072 Возвращает f()
```

<a id="sym-1624969"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_plus_infinity::delegate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1084 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_plus_infinity::delegate(SignedSignificandBits,Func && f)
```

Возвращает результат f с аргументами nearest_toward_plus_infinity{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1084–1087

```
1086 Возвращает f(nearest_toward_plus_infinity{})
```

<a id="sym-1624970"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_plus_infinity::invoke_normal_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1091 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_plus_infinity::invoke_normal_interval_case(SignedSignificandBits s,Func && f)
```

AST · строки 1091–1094

```
1093 Возвращает f(!s.is_negative())
```

<a id="sym-1624971"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_plus_infinity::invoke_shorter_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1098 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_plus_infinity::invoke_shorter_interval_case(SignedSignificandBits s,Func && f)
```

AST · строки 1098–1101

```
1100 Возвращает f(!s.is_negative())
```

<a id="sym-1624972"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_minus_infinity::delegate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1112 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_minus_infinity::delegate(SignedSignificandBits,Func && f)
```

Возвращает результат f с аргументами nearest_toward_minus_infinity{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1112–1115

```
1114 Возвращает f(nearest_toward_minus_infinity{})
```

<a id="sym-1624973"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_minus_infinity::invoke_normal_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1119 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_minus_infinity::invoke_normal_interval_case(SignedSignificandBits s,Func && f)
```

AST · строки 1119–1122

```
1121 Возвращает f(s.is_negative())
```

<a id="sym-1624974"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_minus_infinity::invoke_shorter_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1126 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_minus_infinity::invoke_shorter_interval_case(SignedSignificandBits s,Func && f)
```

AST · строки 1126–1129

```
1128 Возвращает f(s.is_negative())
```

<a id="sym-1624975"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_zero::delegate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1140 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_zero::delegate(SignedSignificandBits,Func && f)
```

Возвращает результат f с аргументами nearest_toward_zero{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1140–1143

```
1142 Возвращает f(nearest_toward_zero{})
```

<a id="sym-1624976"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_zero::invoke_normal_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1147 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_zero::invoke_normal_interval_case(SignedSignificandBits,Func && f)
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1147–1150

```
1149 Возвращает f()
```

<a id="sym-1624977"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_zero::invoke_shorter_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1154 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_zero::invoke_shorter_interval_case(SignedSignificandBits,Func && f)
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1154–1157

```
1156 Возвращает f()
```

<a id="sym-1624978"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_away_from_zero::delegate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1168 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_away_from_zero::delegate(SignedSignificandBits,Func && f)
```

Возвращает результат f с аргументами nearest_away_from_zero{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1168–1171

```
1170 Возвращает f(nearest_away_from_zero{})
```

<a id="sym-1624979"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_away_from_zero::invoke_normal_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1175 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_away_from_zero::invoke_normal_interval_case(SignedSignificandBits,Func && f)
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1175–1178

```
1177 Возвращает f()
```

<a id="sym-1624980"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_away_from_zero::invoke_shorter_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1182 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_away_from_zero::invoke_shorter_interval_case(SignedSignificandBits,Func && f)
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1182–1185

```
1184 Возвращает f()
```

<a id="sym-1624981"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_always_closed::invoke_normal_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1196 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_always_closed::invoke_normal_interval_case(SignedSignificandBits,Func && f)
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1196–1199

```
1198 Возвращает f()
```

<a id="sym-1624982"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_always_closed::invoke_shorter_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1203 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_always_closed::invoke_shorter_interval_case(SignedSignificandBits,Func && f)
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1203–1206

```
1205 Возвращает f()
```

<a id="sym-1624983"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_always_open::invoke_normal_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1217 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_always_open::invoke_normal_interval_case(SignedSignificandBits,Func && f)
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1217–1220

```
1219 Возвращает f()
```

<a id="sym-1624984"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_always_open::invoke_shorter_interval_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1224 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_always_open::invoke_shorter_interval_case(SignedSignificandBits,Func && f)
```

Возвращает результат f без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1224–1227

```
1226 Возвращает f()
```

<a id="sym-1624985"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_to_even_static_boundary::delegate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1235 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_to_even_static_boundary::delegate(SignedSignificandBits s,Func && f)
```

AST · строки 1235–1245

```
1237 Если (s.has_even_significand_bits())
1239   Возвращает f(nearest_always_closed{})
1241 Иначе
1243   Возвращает f(nearest_always_open{})
```

<a id="sym-1624986"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_to_odd_static_boundary::delegate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1253 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_to_odd_static_boundary::delegate(SignedSignificandBits s,Func && f)
```

AST · строки 1253–1263

```
1255 Если (s.has_even_significand_bits())
1257   Возвращает f(nearest_always_open{})
1259 Иначе
1261   Возвращает f(nearest_always_closed{})
```

<a id="sym-1624987"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_plus_infinity_static_boundary::delegate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1270 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_plus_infinity_static_boundary::delegate(SignedSignificandBits s,Func && f)
```

AST · строки 1270–1280

```
1272 Если (s.is_negative())
1274   Возвращает f(nearest_toward_zero{})
1276 Иначе
1278   Возвращает f(nearest_away_from_zero{})
```

<a id="sym-1624988"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_minus_infinity_static_boundary::delegate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1288 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::nearest_toward_minus_infinity_static_boundary::delegate(SignedSignificandBits s,Func && f)
```

AST · строки 1288–1298

```
1290 Если (s.is_negative())
1292   Возвращает f(nearest_away_from_zero{})
1294 Иначе
1296   Возвращает f(nearest_toward_zero{})
```

<a id="sym-1624989"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::toward_plus_infinity::delegate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1315 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::toward_plus_infinity::delegate(SignedSignificandBits s,Func && f)
```

AST · строки 1315–1325

```
1317 Если (s.is_negative())
1319   Возвращает f(left_closed_directed{})
1321 Иначе
1323   Возвращает f(right_closed_directed{})
```

<a id="sym-1624990"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::toward_minus_infinity::delegate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1333 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::toward_minus_infinity::delegate(SignedSignificandBits s,Func && f)
```

AST · строки 1333–1343

```
1335 Если (s.is_negative())
1337   Возвращает f(right_closed_directed{})
1339 Иначе
1341   Возвращает f(left_closed_directed{})
```

<a id="sym-1624991"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::toward_zero::delegate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1351 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::toward_zero::delegate(SignedSignificandBits,Func && f)
```

Возвращает результат f с аргументами left_closed_directed{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1351–1354

```
1353 Возвращает f(left_closed_directed{})
```

<a id="sym-1624992"></a>

## boost::charconv::detail::policy_impl::decimal_to_binary_rounding::away_from_zero::delegate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1362 · function

```
BOOST_FORCEINLINE ReturnType boost::charconv::detail::policy_impl::decimal_to_binary_rounding::away_from_zero::delegate(SignedSignificandBits,Func && f)
```

Возвращает результат f с аргументами right_closed_directed{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1362–1365

```
1364 Возвращает f(right_closed_directed{})
```

<a id="sym-1624993"></a>

## boost::charconv::detail::policy_impl::binary_to_decimal_rounding::do_not_care::prefer_round_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1389 · function

```
bool boost::charconv::detail::policy_impl::binary_to_decimal_rounding::do_not_care::prefer_round_down(ReturnType const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1389–1392

```
1391 Возвращает false
```

<a id="sym-1624994"></a>

## boost::charconv::detail::policy_impl::binary_to_decimal_rounding::to_even::prefer_round_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1401 · function

```
bool boost::charconv::detail::policy_impl::binary_to_decimal_rounding::to_even::prefer_round_down(ReturnType const & r)
```

AST · строки 1401–1404

```
1403 Возвращает r.significand % 2 != 0
```

<a id="sym-1624995"></a>

## boost::charconv::detail::policy_impl::binary_to_decimal_rounding::to_odd::prefer_round_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1413 · function

```
bool boost::charconv::detail::policy_impl::binary_to_decimal_rounding::to_odd::prefer_round_down(ReturnType const & r)
```

AST · строки 1413–1416

```
1415 Возвращает r.significand % 2 == 0
```

<a id="sym-1624996"></a>

## boost::charconv::detail::policy_impl::binary_to_decimal_rounding::away_from_zero::prefer_round_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1425 · function

```
bool boost::charconv::detail::policy_impl::binary_to_decimal_rounding::away_from_zero::prefer_round_down(ReturnType const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1425–1428

```
1427 Возвращает false
```

<a id="sym-1624997"></a>

## boost::charconv::detail::policy_impl::binary_to_decimal_rounding::toward_zero::prefer_round_down

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1437 · function

```
bool boost::charconv::detail::policy_impl::binary_to_decimal_rounding::toward_zero::prefer_round_down(ReturnType const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1437–1440

```
1439 Возвращает true
```

<a id="sym-1624998"></a>

## boost::charconv::detail::policy_impl::cache::full::get_cache

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1455 · function

```
cache_format::cache_entry_type boost::charconv::detail::policy_impl::cache::full::get_cache(int k)
```

AST · строки 1455–1458

```
1457 Возвращает cache_format::cache[std::size_t(k - cache_format::min_k)]
```

<a id="sym-1624999"></a>

## boost::charconv::detail::impl::compute_nearest_normal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1598 · function

```
BOOST_CHARCONV_SAFEBUFFERS ReturnType boost::charconv::detail::impl::compute_nearest_normal(carrier_uint const two_fc,const int exponent,AdditionalArgs...additional_args)
```

AST с фрагментами · строки 1598–1772

```
1605 Объявляет — ReturnType ret_value = {};
1606 Объявляет — IntervalType interval_type{additional_args...};
1609 Объявляет — const int minus_k = log::floor_log10_pow2(exponent) - kappa;
1610 Объявляет — const auto cache = CachePolicy::template get_cache<format>(-minus_k);
1611 Объявляет — const int beta = exponent + log::floor_log2_pow10(-minus_k);
1615 Объявляет — const auto deltai = compute_delta(cache, beta);
1626 Объявляет — const auto z_res = compute_mul((two_fc | 1) << beta, cache);
1627 Объявляет — const auto zi = z_res.result;
1628 Объявляет — const auto is_z_integer = z_res.is_integer;
1634 Объявляет — BOOST_CXX14_CONSTEXPR auto big_divisor = compute_power(std::uint32_t(10), kappa + 1);
1635 Объявляет — BOOST_CXX14_CONSTEXPR auto small_divisor = compute_power(std::uint32_t(10), kappa);
1639 Ветка препроцессора — #ifdef BOOST_NO_CXX14_CONSTEXPR
1640   Записывает в ret_value.significand значение div::divide_by_pow10<carrier_uint>(kappa + 1, (carrier_uint(1) << (significand_bits + 1)) * big_divisor - 1, zi)
1641   Ветка препроцессора — #else
1642     Записывает в ret_value.significand значение div::divide_by_pow10<kappa + 1, carrier_uint, (carrier_uint(1) << (significand_bits + 1)) * big_divisor - 1>(zi)
1645 Объявляет — auto r = std::uint32_t(zi - big_divisor * ret_value.significand);
1647 Если (r < deltai)
1650   Если (r == 0 && (is_z_integer & !interval_type.include_right_endpoint()))
1652     Вызывает BOOST_IF_CONSTEXPR (BinaryToDecimalRoundingPolicy::tag == policy_impl::binary_to_decimal_rounding::tag_t::do_not_care)
1654     Обновляет ret_value.significand операцией *= с 10
1655     Записывает в ret_value.exponent значение minus_k + kappa
1656     Операция — --ret_value.significand
1657     Вызывает TrailingZeroPolicy::template no_trailing_zeros<impl>(ret_value)
1659     Возвращает ret_value
1661     Операция — else { --ret_value.significand
1664     Записывает в r значение big_divisor
1666     Переходит к метке — goto small_divisor_case_label;
```

<a id="sym-1625000"></a>

## boost::charconv::detail::impl::compute_nearest_shorter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/charconv/detail/dragonbox/dragonbox.hpp, строка 1776 · function

```
BOOST_CHARCONV_SAFEBUFFERS ReturnType boost::charconv::detail::impl::compute_nearest_shorter(const int exponent,AdditionalArgs...additional_args)
```

AST · строки 1776–1833

```
1778 Объявляет — ReturnType ret_value = {};
1779 Объявляет — IntervalType interval_type{additional_args...};
1782 Объявляет — const int minus_k = log::floor_log10_pow2_minus_log10_4_over_3(exponent);
1783 Объявляет — const int beta = exponent + log::floor_log2_pow10(-minus_k);
1786 Объявляет — const auto cache = CachePolicy::template get_cache<format>(-minus_k);
1788 Объявляет — auto xi = compute_left_endpoint_for_shorter_interval_case(cache, beta);
1789 Объявляет — auto zi = compute_right_endpoint_for_shorter_interval_case(cache, beta);
1793 Если (!interval_type.include_right_endpoint() && is_right_endpoint_integer_shorter_interval(exponent))
1795   Операция — --zi
1799 Если (!interval_type.include_left_endpoint() || !is_left_endpoint_integer_shorter_interval(exponent))
1801   Операция — ++xi
1805 Записывает в ret_value.significand значение zi / 10
1808 Если (ret_value.significand * 10 >= xi)
1810   Записывает в ret_value.exponent значение minus_k + 1
1811   Вызывает TrailingZeroPolicy::template on_trailing_zeros<impl>(ret_value)
1812   Возвращает ret_value
1816 Вызывает TrailingZeroPolicy::template no_trailing_zeros<impl>(ret_value)
1817 Записывает в ret_value.significand значение compute_round_up_for_shorter_interval_case(cache, beta)
1818 Записывает в ret_value.exponent значение minus_k
1821 Если (BinaryToDecimalRoundingPolicy::prefer_round_down(ret_value) && exponent >= shorter_interval_tie_lower_threshold && exponent <= shorter_interval_tie_upper_threshold)
1825   Операция — --ret_value.significand
1827 Иначе
1827   Если (ret_value.significand < xi)
1829     Операция — ++ret_value.significand
1832 Возвращает ret_value
```

