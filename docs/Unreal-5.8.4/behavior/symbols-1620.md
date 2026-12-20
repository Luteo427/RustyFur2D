# Записи 1619001–1620000

[По модулям](README.md) · [Предыдущий том](symbols-1619.md) · [Следующий том](symbols-1621.md)

<a id="sym-1619001"></a>

## boost::asio::ssl::detail::engine::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 95 · prototype

```
BOOST_ASIO_DECL want boost::asio::ssl::detail::engine::shutdown(boost::system::error_code & ec)
```

Комментарий исходника

```
Perform a graceful shutdown of the SSL session.
```

<a id="sym-1619002"></a>

## boost::asio::ssl::detail::engine::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 98 · prototype

```
BOOST_ASIO_DECL want boost::asio::ssl::detail::engine::write(const boost::asio::const_buffer & data,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

Комментарий исходника

```
Write bytes to the SSL session.
```

<a id="sym-1619003"></a>

## boost::asio::ssl::detail::engine::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 102 · prototype

```
BOOST_ASIO_DECL want boost::asio::ssl::detail::engine::read(const boost::asio::mutable_buffer & data,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

Комментарий исходника

```
Read bytes from the SSL session.
```

<a id="sym-1619004"></a>

## boost::asio::ssl::detail::engine::get_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 106 · prototype

```
BOOST_ASIO_DECL boost::asio::mutable_buffer boost::asio::ssl::detail::engine::get_output(const boost::asio::mutable_buffer & data)
```

Комментарий исходника

```
Get output data to be written to the transport.
```

<a id="sym-1619005"></a>

## boost::asio::ssl::detail::engine::put_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 110 · prototype

```
BOOST_ASIO_DECL boost::asio::const_buffer boost::asio::ssl::detail::engine::put_input(const boost::asio::const_buffer & data)
```

Комментарий исходника

```
Put input data that was read from the transport.
```

<a id="sym-1619006"></a>

## boost::asio::ssl::detail::engine::map_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 116 · prototype

```
BOOST_ASIO_DECL const boost::system::error_code & boost::asio::ssl::detail::engine::map_error_code(boost::system::error_code & ec) const
```

Комментарий исходника

```
Map an error::eof code returned by the underlying transport according to
the type and state of the SSL session. Returns a const reference to the
error code object, suitable for passing to a completion handler.
```

<a id="sym-1619007"></a>

## boost::asio::ssl::detail::engine::engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 121 · prototype

```
boost::asio::ssl::detail::engine::engine(const engine &)
```

Комментарий исходника

```
Disallow copying and assignment.
```

<a id="sym-1619008"></a>

## boost::asio::ssl::detail::engine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 122 · prototype

```
engine & boost::asio::ssl::detail::engine::operator =(const engine &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619009"></a>

## boost::asio::ssl::detail::engine::verify_callback_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 125 · prototype

```
BOOST_ASIO_DECL int boost::asio::ssl::detail::engine::verify_callback_function(int preverified,X509_STORE_CTX * ctx)
```

Комментарий исходника

```
Callback used when the SSL implementation wants to verify a certificate.
```

<a id="sym-1619010"></a>

## boost::asio::ssl::detail::engine::accept_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 131 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::static_mutex & boost::asio::ssl::detail::engine::accept_mutex()
```

Комментарий исходника

```
The SSL_accept function may not be thread safe. This mutex is used to
protect all calls to the SSL_accept function.
```

<a id="sym-1619011"></a>

## boost::asio::ssl::detail::engine::perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 137 · prototype

```
BOOST_ASIO_DECL want boost::asio::ssl::detail::engine::perform(int (engine::* op)(void *,std::size_t),void * data,std::size_t length,boost::system::error_code & ec,std::size_t * bytes_transferred)
```

Комментарий исходника

```
Perform one operation. Returns >= 0 on success or error, want_read if the
operation needs more input, or want_write if it needs to write some output
before the operation can complete.
```

<a id="sym-1619012"></a>

## boost::asio::ssl::detail::engine::do_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 142 · prototype

```
BOOST_ASIO_DECL int boost::asio::ssl::detail::engine::do_accept(void *,std::size_t)
```

Комментарий исходника

```
Adapt the SSL_accept function to the signature needed for perform().
```

<a id="sym-1619013"></a>

## boost::asio::ssl::detail::engine::do_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 145 · prototype

```
BOOST_ASIO_DECL int boost::asio::ssl::detail::engine::do_connect(void *,std::size_t)
```

Комментарий исходника

```
Adapt the SSL_connect function to the signature needed for perform().
```

<a id="sym-1619014"></a>

## boost::asio::ssl::detail::engine::do_shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 148 · prototype

```
BOOST_ASIO_DECL int boost::asio::ssl::detail::engine::do_shutdown(void *,std::size_t)
```

Комментарий исходника

```
Adapt the SSL_shutdown function to the signature needed for perform().
```

<a id="sym-1619015"></a>

## boost::asio::ssl::detail::engine::do_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 151 · prototype

```
BOOST_ASIO_DECL int boost::asio::ssl::detail::engine::do_read(void * data,std::size_t length)
```

Комментарий исходника

```
Adapt the SSL_read function to the signature needed for perform().
```

<a id="sym-1619016"></a>

## boost::asio::ssl::detail::engine::do_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/engine.hpp, строка 154 · prototype

```
BOOST_ASIO_DECL int boost::asio::ssl::detail::engine::do_write(void * data,std::size_t length)
```

Комментарий исходника

```
Adapt the SSL_write function to the signature needed for perform().
```

<a id="sym-1619017"></a>

## boost::asio::ssl::detail::handshake_op::tracking_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/handshake_op.hpp, строка 32 · function

```
const char * boost::asio::ssl::detail::handshake_op::tracking_name()
```

AST · строки 32–35

```
34 Возвращает "ssl::stream<>::async_handshake"
```

<a id="sym-1619018"></a>

## boost::asio::ssl::detail::handshake_op::handshake_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/handshake_op.hpp, строка 37 · function

```
boost::asio::ssl::detail::handshake_op::handshake_op(stream_base::handshake_type type)
```

AST · строки 37–40

```
38 Инициализирует — : type_(type)
39 Пустое тело функции.
```

<a id="sym-1619019"></a>

## boost::asio::ssl::detail::handshake_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/handshake_op.hpp, строка 42 · function

```
engine::want boost::asio::ssl::detail::handshake_op::operator ()(engine & eng,boost::system::error_code & ec,std::size_t & bytes_transferred) const
```

AST · строки 42–48

```
46 Записывает в bytes_transferred значение 0
47 Возвращает eng.handshake(type_, ec)
```

<a id="sym-1619020"></a>

## boost::asio::ssl::detail::handshake_op::call_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/handshake_op.hpp, строка 51 · function

```
void boost::asio::ssl::detail::handshake_op::call_handler(Handler & handler,const boost::system::error_code & ec,const std::size_t &) const
```

AST · строки 51–56

```
55 Вызывает static_cast<Handler&&>(handler)(ec)
```

<a id="sym-1619021"></a>

## boost::asio::ssl::detail::engine::engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 33 · function

```
boost::asio::ssl::detail::engine::engine(SSL_CTX * context)
```

AST · строки 33–57

```
34 Инициализирует — : ssl_(::SSL_new(context))
36 Если (!ssl_)
38   Объявляет — boost::system::error_code ec( static_cast<int>(::ERR_get_error()), boost::asio::error::get_ssl_category());
41   Вызывает boost::asio::detail::throw_error(ec, "engine")
44 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10000000L)
45   Вызывает accept_mutex().init()
48 Вызывает ::SSL_set_mode(ssl_, SSL_MODE_ENABLE_PARTIAL_WRITE)
49 Вызывает ::SSL_set_mode(ssl_, SSL_MODE_ACCEPT_MOVING_WRITE_BUFFER)
50 Ветка препроцессора — #if defined(SSL_MODE_RELEASE_BUFFERS)
51   Вызывает ::SSL_set_mode(ssl_, SSL_MODE_RELEASE_BUFFERS)
54 Объявляет — ::BIO* int_bio = 0;
55 Вызывает ::BIO_new_bio_pair(&int_bio, 0, &ext_bio_, 0)
56 Вызывает ::SSL_set_bio(ssl_, int_bio, int_bio)
```

<a id="sym-1619022"></a>

## boost::asio::ssl::detail::engine::engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 59 · function

```
boost::asio::ssl::detail::engine::engine(SSL * ssl_impl)
```

AST · строки 59–75

```
60 Инициализирует — : ssl_(ssl_impl)
62 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10000000L)
63   Вызывает accept_mutex().init()
66 Вызывает ::SSL_set_mode(ssl_, SSL_MODE_ENABLE_PARTIAL_WRITE)
67 Вызывает ::SSL_set_mode(ssl_, SSL_MODE_ACCEPT_MOVING_WRITE_BUFFER)
68 Ветка препроцессора — #if defined(SSL_MODE_RELEASE_BUFFERS)
69   Вызывает ::SSL_set_mode(ssl_, SSL_MODE_RELEASE_BUFFERS)
72 Объявляет — ::BIO* int_bio = 0;
73 Вызывает ::BIO_new_bio_pair(&int_bio, 0, &ext_bio_, 0)
74 Вызывает ::SSL_set_bio(ssl_, int_bio, int_bio)
```

<a id="sym-1619023"></a>

## boost::asio::ssl::detail::engine::engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 77 · function

```
boost::asio::ssl::detail::engine::engine(engine && other)
```

AST · строки 77–83

```
78 Инициализирует — : ssl_(other.ssl_), ext_bio_(other.ext_bio_)
81 Записывает в other.ssl_ значение 0
82 Записывает в other.ext_bio_ значение 0
```

<a id="sym-1619024"></a>

## boost::asio::ssl::detail::engine::~engine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 85 · function

```
boost::asio::ssl::detail::engine::~engine()
```

AST · строки 85–98

```
87 Если (ssl_ && SSL_get_app_data(ssl_))
89   Операция — delete static_cast<verify_callback_base*>(SSL_get_app_data(ssl_))
90   Вызывает SSL_set_app_data(ssl_, 0)
93 Если (ext_bio_)
94   Вызывает ::BIO_free(ext_bio_)
96 Если (ssl_)
97   Вызывает ::SSL_free(ssl_)
```

<a id="sym-1619025"></a>

## boost::asio::ssl::detail::engine::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 100 · function

```
engine & boost::asio::ssl::detail::engine::operator =(engine && other)
```

Границы Ctags · строки 100–116

```
102 Если (this != &other)
104   Если (ext_bio_)
105     Вызывает ::BIO_free(ext_bio_)
107   Если (ssl_)
108     Вызывает ::SSL_free(ssl_)
110   Записывает в ssl_ значение other.ssl_
111   Записывает в ext_bio_ значение other.ext_bio_
112   Записывает в other.ssl_ значение 0
113   Записывает в other.ext_bio_ значение 0
115 Возвращает *this
```

<a id="sym-1619026"></a>

## boost::asio::ssl::detail::engine::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 118 · function

```
SSL * boost::asio::ssl::detail::engine::native_handle()
```

AST · строки 118–121

```
120 Возвращает ssl_
```

<a id="sym-1619027"></a>

## boost::asio::ssl::detail::engine::set_verify_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 123 · function

```
boost::system::error_code boost::asio::ssl::detail::engine::set_verify_mode(verify_mode v,boost::system::error_code & ec)
```

AST · строки 123–130

```
126 Вызывает ::SSL_set_verify(ssl_, v, ::SSL_get_verify_callback(ssl_))
128 Записывает в ec значение boost::system::error_code()
129 Возвращает ec
```

<a id="sym-1619028"></a>

## boost::asio::ssl::detail::engine::set_verify_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 132 · function

```
boost::system::error_code boost::asio::ssl::detail::engine::set_verify_depth(int depth,boost::system::error_code & ec)
```

AST · строки 132–139

```
135 Вызывает ::SSL_set_verify_depth(ssl_, depth)
137 Записывает в ec значение boost::system::error_code()
138 Возвращает ec
```

<a id="sym-1619029"></a>

## boost::asio::ssl::detail::engine::set_verify_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 141 · function

```
boost::system::error_code boost::asio::ssl::detail::engine::set_verify_callback(verify_callback_base * callback,boost::system::error_code & ec)
```

AST · строки 141–154

```
144 Если (SSL_get_app_data(ssl_))
145   Операция — delete static_cast<verify_callback_base*>(SSL_get_app_data(ssl_))
147 Вызывает SSL_set_app_data(ssl_, callback)
149 Вызывает ::SSL_set_verify(ssl_, ::SSL_get_verify_mode(ssl_), &engine::verify_callback_function)
152 Записывает в ec значение boost::system::error_code()
153 Возвращает ec
```

<a id="sym-1619030"></a>

## boost::asio::ssl::detail::engine::verify_callback_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 156 · function

```
int boost::asio::ssl::detail::engine::verify_callback_function(int preverified,X509_STORE_CTX * ctx)
```

AST · строки 156–177

```
158 Если (ctx)
160   Если (SSL* ssl = static_cast<SSL*>( ::X509_STORE_CTX_get_ex_data( ctx, ::SSL_get_ex_data_X509_STORE_CTX_idx())))
164     Если (SSL_get_app_data(ssl))
166       Объявляет — verify_callback_base* callback = static_cast<verify_callback_base*>( SSL_get_app_data(ssl));
170       Объявляет — verify_context verify_ctx(ctx);
171       Возвращает callback->call(preverified != 0, verify_ctx) ? 1 : 0
176 Возвращает 0
```

<a id="sym-1619031"></a>

## boost::asio::ssl::detail::engine::handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 179 · function

```
engine::want boost::asio::ssl::detail::engine::handshake(stream_base::handshake_type type,boost::system::error_code & ec)
```

AST · строки 179–184

```
182 Возвращает perform((type == boost::asio::ssl::stream_base::client) ? &engine::do_connect : &engine::do_accept, 0, 0, ec, 0)
```

<a id="sym-1619032"></a>

## boost::asio::ssl::detail::engine::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 186 · function

```
engine::want boost::asio::ssl::detail::engine::shutdown(boost::system::error_code & ec)
```

Возвращает результат perform с аргументами &engine::do_shutdown, 0, 0, ec, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–189

```
188 Возвращает perform(&engine::do_shutdown, 0, 0, ec, 0)
```

<a id="sym-1619033"></a>

## boost::asio::ssl::detail::engine::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 191 · function

```
engine::want boost::asio::ssl::detail::engine::write(const boost::asio::const_buffer & data,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 191–203

```
194 Если (data.size() == 0)
196   Записывает в ec значение boost::system::error_code()
197   Возвращает engine::want_nothing
200 Возвращает perform(&engine::do_write, const_cast<void*>(data.data()), data.size(), ec, &bytes_transferred)
```

<a id="sym-1619034"></a>

## boost::asio::ssl::detail::engine::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 205 · function

```
engine::want boost::asio::ssl::detail::engine::read(const boost::asio::mutable_buffer & data,boost::system::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 205–216

```
208 Если (data.size() == 0)
210   Записывает в ec значение boost::system::error_code()
211   Возвращает engine::want_nothing
214 Возвращает perform(&engine::do_read, data.data(), data.size(), ec, &bytes_transferred)
```

<a id="sym-1619035"></a>

## boost::asio::ssl::detail::engine::get_output

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 218 · function

```
boost::asio::mutable_buffer boost::asio::ssl::detail::engine::get_output(const boost::asio::mutable_buffer & data)
```

AST · строки 218–226

```
221 Объявляет — int length = ::BIO_read(ext_bio_, data.data(), static_cast<int>(data.size()));
224 Возвращает boost::asio::buffer(data, length > 0 ? static_cast<std::size_t>(length) : 0)
```

<a id="sym-1619036"></a>

## boost::asio::ssl::detail::engine::put_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 228 · function

```
boost::asio::const_buffer boost::asio::ssl::detail::engine::put_input(const boost::asio::const_buffer & data)
```

AST · строки 228–236

```
231 Объявляет — int length = ::BIO_write(ext_bio_, data.data(), static_cast<int>(data.size()));
234 Возвращает boost::asio::buffer(data + (length > 0 ? static_cast<std::size_t>(length) : 0))
```

<a id="sym-1619037"></a>

## boost::asio::ssl::detail::engine::map_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 238 · function

```
const boost::system::error_code & boost::asio::ssl::detail::engine::map_error_code(boost::system::error_code & ec) const
```

Границы Ctags · строки 238–266

```
242 Если (ec != boost::asio::error::eof)
243   Возвращает ec
246 Если (BIO_wpending(ext_bio_))
248   Записывает в ec значение boost::asio::ssl::error::stream_truncated
249   Возвращает ec
254 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10100000L)
255   Если (SSL_version(ssl_) == SSL2_VERSION)
256     Возвращает ec
260 Если ((::SSL_get_shutdown(ssl_) & SSL_RECEIVED_SHUTDOWN) == 0)
262   Записывает в ec значение boost::asio::ssl::error::stream_truncated
265 Возвращает ec
```

<a id="sym-1619038"></a>

## boost::asio::ssl::detail::engine::accept_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 269 · function

```
boost::asio::detail::static_mutex & boost::asio::ssl::detail::engine::accept_mutex()
```

Границы Ctags · строки 269–273

```
271 Объявляет — static boost::asio::detail::static_mutex mutex = BOOST_ASIO_STATIC_MUTEX_INIT;
272 Возвращает mutex
```

<a id="sym-1619039"></a>

## boost::asio::ssl::detail::engine::perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 276 · function

```
engine::want boost::asio::ssl::detail::engine::perform(int (engine::* op)(void *,std::size_t),void * data,std::size_t length,boost::system::error_code & ec,std::size_t * bytes_transferred)
```

AST с фрагментами · строки 276–343

```
280 Объявляет — std::size_t pending_output_before = ::BIO_ctrl_pending(ext_bio_);
281 Вызывает ::ERR_clear_error()
282 Объявляет — int result = (this->*op)(data, length);
283 Объявляет — int ssl_error = ::SSL_get_error(ssl_, result);
284 Объявляет — int sys_error = static_cast<int>(::ERR_get_error());
285 Объявляет — std::size_t pending_output_after = ::BIO_ctrl_pending(ext_bio_);
287 Если (ssl_error == SSL_ERROR_SSL)
289   Записывает в ec значение boost::system::error_code(sys_error, boost::asio::error::get_ssl_category())
291   Возвращает pending_output_after > pending_output_before ? want_output : want_nothing
295 Если (ssl_error == SSL_ERROR_SYSCALL)
297   Если (sys_error == 0)
299     Записывает в ec значение boost::asio::ssl::error::unspecified_system_error
301   Иначе
303     Записывает в ec значение boost::system::error_code(sys_error, boost::asio::error::get_ssl_category())
306   Возвращает pending_output_after > pending_output_before ? want_output : want_nothing
310 Если (result > 0 && bytes_transferred)
311   Записывает в *bytes_transferred значение static_cast<std::size_t>(result)
313 Если (ssl_error == SSL_ERROR_WANT_WRITE)
315   Записывает в ec значение boost::system::error_code()
316   Возвращает want_output_and_retry
318 Иначе
318   Если (pending_output_after > pending_output_before)
320     Записывает в ec значение boost::system::error_code()
321     Возвращает result > 0 ? want_output : want_output_and_retry
323   Иначе
323     Если (ssl_error == SSL_ERROR_WANT_READ)
325       Записывает в ec значение boost::system::error_code()
326       Возвращает want_input_and_retry
328     Иначе
328       Если (ssl_error == SSL_ERROR_ZERO_RETURN)
330         Записывает в ec значение boost::asio::error::eof
331         Возвращает want_nothing
333       Иначе
333         Если (ssl_error == SSL_ERROR_NONE)
335           Записывает в ec значение boost::system::error_code()
336           Возвращает want_nothing
338         Иначе
340           Записывает в ec значение boost::asio::ssl::error::unexpected_result
341           Возвращает want_nothing
```

<a id="sym-1619040"></a>

## boost::asio::ssl::detail::engine::do_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 345 · function

```
int boost::asio::ssl::detail::engine::do_accept(void *,std::size_t)
```

AST · строки 345–351

```
347 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10000000L)
348   Объявляет — boost::asio::detail::static_mutex::scoped_lock lock(accept_mutex());
350 Возвращает ::SSL_accept(ssl_)
```

<a id="sym-1619041"></a>

## boost::asio::ssl::detail::engine::do_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 353 · function

```
int boost::asio::ssl::detail::engine::do_connect(void *,std::size_t)
```

AST · строки 353–356

```
355 Возвращает ::SSL_connect(ssl_)
```

<a id="sym-1619042"></a>

## boost::asio::ssl::detail::engine::do_shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 358 · function

```
int boost::asio::ssl::detail::engine::do_shutdown(void *,std::size_t)
```

AST · строки 358–364

```
360 Объявляет — int result = ::SSL_shutdown(ssl_);
361 Если (result == 0)
362   Записывает в result значение ::SSL_shutdown(ssl_)
363 Возвращает result
```

<a id="sym-1619043"></a>

## boost::asio::ssl::detail::engine::do_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 366 · function

```
int boost::asio::ssl::detail::engine::do_read(void * data,std::size_t length)
```

AST · строки 366–370

```
368 Возвращает ::SSL_read(ssl_, data, length < INT_MAX ? static_cast<int>(length) : INT_MAX)
```

<a id="sym-1619044"></a>

## boost::asio::ssl::detail::engine::do_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/engine.ipp, строка 372 · function

```
int boost::asio::ssl::detail::engine::do_write(void * data,std::size_t length)
```

AST · строки 372–376

```
374 Возвращает ::SSL_write(ssl_, data, length < INT_MAX ? static_cast<int>(length) : INT_MAX)
```

<a id="sym-1619045"></a>

## boost::asio::ssl::detail::openssl_init_base::do_init::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/openssl_init.ipp, строка 37 · function

```
boost::asio::ssl::detail::openssl_init_base::do_init::do_init()
```

AST · строки 37–58

```
39 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10100000L)
40   Вызывает ::SSL_library_init()
41   Вызывает ::SSL_load_error_strings()
42   Вызывает ::OpenSSL_add_all_algorithms()
44   Вызывает mutexes_.resize(::CRYPTO_num_locks())
45   Цикл — for (size_t i = 0; i < mutexes_.size(); ++i)
46     Вызывает mutexes_[i].reset(new boost::asio::detail::mutex)
47   Вызывает ::CRYPTO_set_locking_callback(&do_init::openssl_locking_func)
49 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10000000L)
50   Вызывает ::CRYPTO_set_id_callback(&do_init::openssl_id_func)
53 Ветка препроцессора — #if !defined(SSL_OP_NO_COMPRESSION) \
55   Записывает в null_compression_methods_ значение sk_SSL_COMP_new_null()
```

<a id="sym-1619046"></a>

## boost::asio::ssl::detail::openssl_init_base::do_init::~do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/openssl_init.ipp, строка 60 · function

```
boost::asio::ssl::detail::openssl_init_base::do_init::~do_init()
```

AST · строки 60–101

```
62 Ветка препроцессора — #if !defined(SSL_OP_NO_COMPRESSION) \
64   Вызывает sk_SSL_COMP_free(null_compression_methods_)
68 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10000000L)
69   Вызывает ::CRYPTO_set_id_callback(0)
71 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10100000L)
72   Вызывает ::CRYPTO_set_locking_callback(0)
73   Вызывает ::ERR_free_strings()
74   Вызывает ::EVP_cleanup()
75   Вызывает ::CRYPTO_cleanup_all_ex_data()
77 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x10000000L)
78   Вызывает ::ERR_remove_state(0)
79   Ветка препроцессора — #elif (OPENSSL_VERSION_NUMBER < 0x10100000L)
80     Вызывает ::ERR_remove_thread_state(NULL)
82 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x10002000L) \
85   Вызывает ::SSL_COMP_free_compression_methods()
89 Ветка препроцессора — #if !defined(OPENSSL_IS_BORINGSSL) \
92   Вызывает ::CONF_modules_unload(1)
96 Ветка препроцессора — #if !defined(OPENSSL_NO_ENGINE) \
98   Вызывает ::ENGINE_cleanup()
```

<a id="sym-1619047"></a>

## boost::asio::ssl::detail::openssl_init_base::do_init::STACK_OF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/openssl_init.ipp, строка 105 · function

```
boost::asio::ssl::detail::openssl_init_base::do_init::STACK_OF(SSL_COMP)
```

Границы Ctags · строки 105–108

```
107 Возвращает null_compression_methods_
```

<a id="sym-1619048"></a>

## boost::asio::ssl::detail::openssl_init_base::do_init::openssl_id_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/openssl_init.ipp, строка 114 · function

```
unsigned long boost::asio::ssl::detail::openssl_init_base::do_init::openssl_id_func()
```

AST · строки 114–123

```
116 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
117   Возвращает ::GetCurrentThreadId()
118   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
119     Объявляет — void* id = &errno;
120     Вызывает BOOST_ASIO_ASSERT(sizeof(unsigned long) >= sizeof(void*))
121     Возвращает reinterpret_cast<unsigned long>(id)
```

<a id="sym-1619049"></a>

## boost::asio::ssl::detail::openssl_init_base::do_init::openssl_locking_func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/openssl_init.ipp, строка 127 · function

```
void boost::asio::ssl::detail::openssl_init_base::do_init::openssl_locking_func(int mode,int n,const char *,int)
```

AST · строки 127–134

```
130 Если (mode & CRYPTO_LOCK)
131   Вызывает instance()->mutexes_[n]->lock()
132 Иначе
133   Вызывает instance()->mutexes_[n]->unlock()
```

<a id="sym-1619050"></a>

## boost::asio::ssl::detail::openssl_init_base::do_init::STACK_OF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/openssl_init.ipp, строка 143 · prototype

```
boost::asio::ssl::detail::openssl_init_base::do_init::STACK_OF(SSL_COMP)
```

[Разбор связанной реализации](symbols-1620.md#sym-1619047)

<a id="sym-1619051"></a>

## boost::asio::ssl::detail::openssl_init_base::instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/openssl_init.ipp, строка 149 · function

```
boost::asio::detail::shared_ptr<openssl_init_base::do_init> boost::asio::ssl::detail::openssl_init_base::instance()
```

AST · строки 149–153

```
151 Объявляет — static boost::asio::detail::shared_ptr<do_init> init(new do_init);
152 Возвращает init
```

<a id="sym-1619052"></a>

## boost::asio::ssl::detail::STACK_OF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/impl/openssl_init.ipp, строка 157 · function

```
boost::asio::ssl::detail::STACK_OF(SSL_COMP)
```

Границы Ctags · строки 157–160

```
159 Возвращает instance()->get_null_compression_methods()
```

<a id="sym-1619053"></a>

## boost::asio::ssl::detail::io

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/io.hpp, строка 34 · function

```
std::size_t boost::asio::ssl::detail::io(Stream & next_layer,stream_core & core,const Operation & op,boost::system::error_code & ec)
```

AST · строки 34–95

```
37 Объявляет — boost::system::error_code io_ec;
38 Объявляет — std::size_t bytes_transferred = 0;
39 Тело цикла — do
39   Выбор ветви — switch (op(core.engine_, ec, bytes_transferred))
41     Ветка engine::want_input_and_retry
45       Если (core.input_.size() == 0)
47         Записывает в core.input_ значение boost::asio::buffer(core.input_buffer_, next_layer.read_some(core.input_buffer_, io_ec))
49         Если (!ec)
50           Записывает в ec значение io_ec
54       Записывает в core.input_ значение core.engine_.put_input(core.input_)
57       Переходит к следующей итерации — continue;
59     Ветка engine::want_output_and_retry
63       Вызывает boost::asio::write(next_layer, core.engine_.get_output(core.output_buffer_), io_ec)
65       Если (!ec)
66         Записывает в ec значение io_ec
69       Переходит к следующей итерации — continue;
71     Ветка engine::want_output
75       Вызывает boost::asio::write(next_layer, core.engine_.get_output(core.output_buffer_), io_ec)
77       Если (!ec)
78         Записывает в ec значение io_ec
81       Вызывает core.engine_.map_error_code(ec)
82       Возвращает bytes_transferred
84     Ветка default
87       Вызывает core.engine_.map_error_code(ec)
88       Возвращает bytes_transferred
39 Условие продолжения — (!ec)
93 Вызывает core.engine_.map_error_code(ec)
94 Возвращает 0
```

<a id="sym-1619054"></a>

## boost::asio::ssl::detail::io_op::io_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/io.hpp, строка 102 · function

```
boost::asio::ssl::detail::io_op::io_op(Stream & next_layer,stream_core & core,const Operation & op,Handler & handler)
```

AST · строки 102–113

```
104 Инициализирует — : boost::asio::detail::base_from_cancellation_state<Handler>(handler), next_layer_(next_layer), core_(core), op_(op), start_(0), want_(engine::want_nothing), bytes_transferred_(0), handler_(static_cast<Handler&&>(handler))
112 Пустое тело функции.
```

<a id="sym-1619055"></a>

## boost::asio::ssl::detail::io_op::io_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/io.hpp, строка 115 · function

```
boost::asio::ssl::detail::io_op::io_op(const io_op & other)
```

AST · строки 115–126

```
116 Инициализирует — : boost::asio::detail::base_from_cancellation_state<Handler>(other), next_layer_(other.next_layer_), core_(other.core_), op_(other.op_), start_(other.start_), want_(other.want_), ec_(other.ec_), bytes_transferred_(other.bytes_transferred_), handler_(other.handler_)
125 Пустое тело функции.
```

<a id="sym-1619056"></a>

## boost::asio::ssl::detail::io_op::io_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/io.hpp, строка 128 · function

```
boost::asio::ssl::detail::io_op::io_op(io_op && other)
```

AST · строки 128–141

```
129 Инициализирует — : boost::asio::detail::base_from_cancellation_state<Handler>( static_cast< boost::asio::detail::base_from_cancellation_state<Handler>&&>(other)), next_layer_(other.next_layer_), core_(other.core_), op_(static_cast<Operation&&>(other.op_)), start_(other.start_), want_(other.want_), ec_(other.ec_), bytes_transferred_(other.bytes_transferred_), handler_(static_cast<Handler&&>(other.handler_))
140 Пустое тело функции.
```

<a id="sym-1619057"></a>

## boost::asio::ssl::detail::io_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/io.hpp, строка 143 · function

```
void boost::asio::ssl::detail::io_op::operator ()(boost::system::error_code ec,std::size_t bytes_transferred=~std::size_t (0),int start=0)
```

AST · строки 143–318

```
146 Выбор ветви — switch (start_ = start)
148   Ветка 1
149     Тело цикла — do
151       Выбор ветви — switch (want_ = op_(core_.engine_, ec_, bytes_transferred_))
153         Ветка engine::want_input_and_retry
157           Если (core_.input_.size() != 0)
159             Записывает в core_.input_ значение core_.engine_.put_input(core_.input_)
160             Переходит к следующей итерации — continue;
167           Если (core_.expiry(core_.pending_read_) == core_.neg_infin())
170             Вызывает core_.pending_read_.expires_at(core_.pos_infin())
172             Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, Operation::tracking_name()))
176             Вызывает next_layer_.async_read_some( boost::asio::buffer(core_.input_buffer_), static_cast<io_op&&>(*this))
180           Иначе
182             Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, Operation::tracking_name()))
186             Вызывает core_.pending_read_.async_wait(static_cast<io_op&&>(*this))
191           Завершает вызов без значения
193         Ветка engine::want_output_and_retry
194         Ветка engine::want_output
200           Если (core_.expiry(core_.pending_write_) == core_.neg_infin())
203             Вызывает core_.pending_write_.expires_at(core_.pos_infin())
205             Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, Operation::tracking_name()))
209             Вызывает boost::asio::async_write(next_layer_, core_.engine_.get_output(core_.output_buffer_), static_cast<io_op&&>(*this))
213           Иначе
215             Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, Operation::tracking_name()))
219             Вызывает core_.pending_write_.async_wait(static_cast<io_op&&>(*this))
224           Завершает вызов без значения
226         Ветка default
233           Если (start)
235             Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, Operation::tracking_name()))
238             Вызывает next_layer_.async_read_some( boost::asio::buffer(core_.input_buffer_, 0), static_cast<io_op&&>(*this))
244             Завершает вызов без значения
246           Иначе
249             Выходит из ближайшего цикла или switch — break;
253       Ветка default
254         Если (bytes_transferred == ~std::size_t(0))
255           Записывает в bytes_transferred значение 0
256         Иначе
256           Если (!ec_)
257             Записывает в ec_ значение ec
259         Выбор ветви — switch (want_)
261           Ветка engine::want_input_and_retry
264             Записывает в core_.input_ значение boost::asio::buffer( core_.input_buffer_, bytes_transferred)
266             Записывает в core_.input_ значение core_.engine_.put_input(core_.input_)
269             Вызывает core_.pending_read_.expires_at(core_.neg_infin())
272             Если (this->cancelled() != cancellation_type::none)
274               Записывает в ec_ значение boost::asio::error::operation_aborted
275               Выходит из ближайшего цикла или switch — break;
279             Переходит к следующей итерации — continue;
281           Ветка engine::want_output_and_retry
284             Вызывает core_.pending_write_.expires_at(core_.neg_infin())
287             Если (this->cancelled() != cancellation_type::none)
289               Записывает в ec_ значение boost::asio::error::operation_aborted
290               Выходит из ближайшего цикла или switch — break;
294             Переходит к следующей итерации — continue;
296           Ветка engine::want_output
299             Вызывает core_.pending_write_.expires_at(core_.neg_infin())
303           Ветка default
306             Вызывает op_.call_handler(handler_, core_.engine_.map_error_code(ec_), ec_ ? 0 : bytes_transferred_)
311             Завершает вызов без значения
149     Условие продолжения — (!ec_)
316     Вызывает op_.call_handler(handler_, core_.engine_.map_error_code(ec_), 0)
```

<a id="sym-1619058"></a>

## boost::asio::ssl::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/io.hpp, строка 332 · function

```
bool boost::asio::ssl::detail::asio_handler_is_continuation(io_op<Stream,Operation,Handler> * this_handler)
```

AST · строки 332–337

```
335 Возвращает this_handler->start_ == 0 ? true : boost_asio_handler_cont_helpers::is_continuation(this_handler->handler_)
```

<a id="sym-1619059"></a>

## boost::asio::ssl::detail::async_io

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/io.hpp, строка 340 · function

```
void boost::asio::ssl::detail::async_io(Stream & next_layer,stream_core & core,const Operation & op,Handler & handler)
```

AST · строки 340–346

```
343 Вызывает io_op<Stream, Operation, Handler>( next_layer, core, op, handler)( boost::system::error_code(), 0, 1)
```

<a id="sym-1619060"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/io.hpp, строка 359 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const ssl::detail::io_op<Stream,Operation,Handler> & h)
```

AST · строки 359–363

```
362 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1619061"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/io.hpp, строка 365 · function

```
auto boost::asio::associator::get(const ssl::detail::io_op<Stream,Operation,Handler> & h,const DefaultCandidate & c)
```

AST · строки 365–370

```
369 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1619062"></a>

## boost::asio::ssl::detail::openssl_init_base::instance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/openssl_init.hpp, строка 43 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::shared_ptr<do_init> boost::asio::ssl::detail::openssl_init_base::instance()
```

Комментарий исходника

```
Helper function to manage a do_init singleton. The static instance of the
openssl_init object ensures that this function is always called before
main, and therefore before any other threads can get started. The do_init
instance must be static in this function to ensure that it gets
initialised before any other global objects try to use it.
```

<a id="sym-1619063"></a>

## boost::asio::ssl::detail::openssl_init_base::STACK_OF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/openssl_init.hpp, строка 49 · prototype

```
BOOST_ASIO_DECL boost::asio::ssl::detail::openssl_init_base::STACK_OF(SSL_COMP)
```

[Одноимённые определения макроса](macros.md#macro-1830)

Комментарий исходника

```
Get an empty stack of compression methods, to be used when disabling
compression.
```

<a id="sym-1619064"></a>

## boost::asio::ssl::detail::openssl_init::openssl_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/openssl_init.hpp, строка 59 · function

```
boost::asio::ssl::detail::openssl_init::openssl_init()
```

AST · строки 59–67

```
60 Инициализирует — : ref_(instance())
62 Объявляет — using namespace std;
65 Объявляет — openssl_init* tmp = &instance_;
66 Вызывает memmove(&tmp, &tmp, sizeof(openssl_init*))
```

<a id="sym-1619065"></a>

## boost::asio::ssl::detail::openssl_init::~openssl_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/openssl_init.hpp, строка 70 · function

```
boost::asio::ssl::detail::openssl_init::~openssl_init()
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-1619066"></a>

## boost::asio::ssl::detail::password_callback_base::~password_callback_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/password_callback.hpp, строка 34 · function

```
boost::asio::ssl::detail::password_callback_base::~password_callback_base()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1619067"></a>

## boost::asio::ssl::detail::password_callback_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/password_callback.hpp, строка 38 · prototype

```
std::string boost::asio::ssl::detail::password_callback_base::call(std::size_t size,context_base::password_purpose purpose)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1619068"></a>

## boost::asio::ssl::detail::password_callback::password_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/password_callback.hpp, строка 46 · function

```
boost::asio::ssl::detail::password_callback::password_callback(PasswordCallback callback)
```

AST · строки 46–49

```
47 Инициализирует — : callback_(callback)
48 Пустое тело функции.
```

<a id="sym-1619069"></a>

## boost::asio::ssl::detail::password_callback::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/password_callback.hpp, строка 51 · function

```
std::string boost::asio::ssl::detail::password_callback::call(std::size_t size,context_base::password_purpose purpose)
```

Возвращает результат callback_ с аргументами size, purpose. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–55

```
54 Возвращает callback_(size, purpose)
```

<a id="sym-1619070"></a>

## boost::asio::ssl::detail::read_op::tracking_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/read_op.hpp, строка 34 · function

```
const char * boost::asio::ssl::detail::read_op::tracking_name()
```

AST · строки 34–37

```
36 Возвращает "ssl::stream<>::async_read_some"
```

<a id="sym-1619071"></a>

## boost::asio::ssl::detail::read_op::read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/read_op.hpp, строка 39 · function

```
boost::asio::ssl::detail::read_op::read_op(const MutableBufferSequence & buffers)
```

AST · строки 39–42

```
40 Инициализирует — : buffers_(buffers)
41 Пустое тело функции.
```

<a id="sym-1619072"></a>

## boost::asio::ssl::detail::read_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/read_op.hpp, строка 44 · function

```
engine::want boost::asio::ssl::detail::read_op::operator ()(engine & eng,boost::system::error_code & ec,std::size_t & bytes_transferred) const
```

AST · строки 44–53

```
48 Объявляет — boost::asio::mutable_buffer buffer = boost::asio::detail::buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::first(buffers_);
52 Возвращает eng.read(buffer, ec, bytes_transferred)
```

<a id="sym-1619073"></a>

## boost::asio::ssl::detail::read_op::call_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/read_op.hpp, строка 56 · function

```
void boost::asio::ssl::detail::read_op::call_handler(Handler & handler,const boost::system::error_code & ec,const std::size_t & bytes_transferred) const
```

AST · строки 56–61

```
60 Вызывает static_cast<Handler&&>(handler)(ec, bytes_transferred)
```

<a id="sym-1619074"></a>

## boost::asio::ssl::detail::shutdown_op::tracking_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/shutdown_op.hpp, строка 32 · function

```
const char * boost::asio::ssl::detail::shutdown_op::tracking_name()
```

AST · строки 32–35

```
34 Возвращает "ssl::stream<>::async_shutdown"
```

<a id="sym-1619075"></a>

## boost::asio::ssl::detail::shutdown_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/shutdown_op.hpp, строка 37 · function

```
engine::want boost::asio::ssl::detail::shutdown_op::operator ()(engine & eng,boost::system::error_code & ec,std::size_t & bytes_transferred) const
```

AST · строки 37–43

```
41 Записывает в bytes_transferred значение 0
42 Возвращает eng.shutdown(ec)
```

<a id="sym-1619076"></a>

## boost::asio::ssl::detail::shutdown_op::call_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/shutdown_op.hpp, строка 46 · function

```
void boost::asio::ssl::detail::shutdown_op::call_handler(Handler & handler,const boost::system::error_code & ec,const std::size_t &) const
```

AST · строки 46–61

```
50 Если (ec == boost::asio::error::eof)
55   Вызывает static_cast<Handler&&>(handler)(boost::system::error_code())
57 Иначе
59   Вызывает static_cast<Handler&&>(handler)(ec)
```

<a id="sym-1619077"></a>

## boost::asio::ssl::detail::stream_core::stream_core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/stream_core.hpp, строка 38 · function

```
boost::asio::ssl::detail::stream_core::stream_core(SSL_CTX * context,const Executor & ex)
```

AST · строки 38–49

```
39 Инициализирует — : engine_(context), pending_read_(ex), pending_write_(ex), output_buffer_space_(max_tls_record_size), output_buffer_(boost::asio::buffer(output_buffer_space_)), input_buffer_space_(max_tls_record_size), input_buffer_(boost::asio::buffer(input_buffer_space_))
47 Вызывает pending_read_.expires_at(neg_infin())
48 Вызывает pending_write_.expires_at(neg_infin())
```

<a id="sym-1619078"></a>

## boost::asio::ssl::detail::stream_core::stream_core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/stream_core.hpp, строка 52 · function

```
boost::asio::ssl::detail::stream_core::stream_core(SSL * ssl_impl,const Executor & ex)
```

AST · строки 52–63

```
53 Инициализирует — : engine_(ssl_impl), pending_read_(ex), pending_write_(ex), output_buffer_space_(max_tls_record_size), output_buffer_(boost::asio::buffer(output_buffer_space_)), input_buffer_space_(max_tls_record_size), input_buffer_(boost::asio::buffer(input_buffer_space_))
61 Вызывает pending_read_.expires_at(neg_infin())
62 Вызывает pending_write_.expires_at(neg_infin())
```

<a id="sym-1619079"></a>

## boost::asio::ssl::detail::stream_core::stream_core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/stream_core.hpp, строка 65 · function

```
boost::asio::ssl::detail::stream_core::stream_core(stream_core && other)
```

AST · строки 65–86

```
66 Инициализирует — : engine_(static_cast<engine&&>(other.engine_)), pending_read_( static_cast<boost::asio::steady_timer&&>( other.pending_read_)), pending_write_( static_cast<boost::asio::steady_timer&&>( other.pending_write_)), output_buffer_space_( static_cast<std::vector<unsigned char>&&>( other.output_buffer_space_)), output_buffer_(other.output_buffer_), input_buffer_space_( static_cast<std::vector<unsigned char>&&>( other.input_buffer_space_)), input_buffer_(other.input_buffer_), input_(other.input_)
83 Записывает в other.output_buffer_ значение boost::asio::mutable_buffer(0, 0)
84 Записывает в other.input_buffer_ значение boost::asio::mutable_buffer(0, 0)
85 Записывает в other.input_ значение boost::asio::const_buffer(0, 0)
```

<a id="sym-1619080"></a>

## boost::asio::ssl::detail::stream_core::~stream_core

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/stream_core.hpp, строка 88 · function

```
boost::asio::ssl::detail::stream_core::~stream_core()
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-1619081"></a>

## boost::asio::ssl::detail::stream_core::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/stream_core.hpp, строка 92 · function

```
stream_core & boost::asio::ssl::detail::stream_core::operator =(stream_core && other)
```

Границы Ctags · строки 92–117

```
94 Если (this != &other)
96   Записывает в engine_ значение static_cast<engine&&>(other.engine_)
97   Записывает в pending_read_ значение static_cast<boost::asio::steady_timer&&>( other.pending_read_)
100   Записывает в pending_write_ значение static_cast<boost::asio::steady_timer&&>( other.pending_write_)
103   Записывает в output_buffer_space_ значение static_cast<std::vector<unsigned char>&&>( other.output_buffer_space_)
106   Записывает в output_buffer_ значение other.output_buffer_
107   Записывает в input_buffer_space_ значение static_cast<std::vector<unsigned char>&&>( other.input_buffer_space_)
110   Записывает в input_buffer_ значение other.input_buffer_
111   Записывает в input_ значение other.input_
112   Записывает в other.output_buffer_ значение boost::asio::mutable_buffer(0, 0)
113   Записывает в other.input_buffer_ значение boost::asio::mutable_buffer(0, 0)
114   Записывает в other.input_ значение boost::asio::const_buffer(0, 0)
116 Возвращает *this
```

<a id="sym-1619082"></a>

## boost::asio::ssl::detail::stream_core::neg_infin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/stream_core.hpp, строка 129 · function

```
boost::asio::steady_timer::time_point boost::asio::ssl::detail::stream_core::neg_infin()
```

AST · строки 129–132

```
131 Возвращает (boost::asio::steady_timer::time_point::min)()
```

<a id="sym-1619083"></a>

## boost::asio::ssl::detail::stream_core::pos_infin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/stream_core.hpp, строка 135 · function

```
boost::asio::steady_timer::time_point boost::asio::ssl::detail::stream_core::pos_infin()
```

AST · строки 135–138

```
137 Возвращает (boost::asio::steady_timer::time_point::max)()
```

<a id="sym-1619084"></a>

## boost::asio::ssl::detail::stream_core::expiry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/stream_core.hpp, строка 141 · function

```
boost::asio::steady_timer::time_point boost::asio::ssl::detail::stream_core::expiry(const boost::asio::steady_timer & timer)
```

Возвращает результат timer.expiry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–145

```
144 Возвращает timer.expiry()
```

<a id="sym-1619085"></a>

## boost::asio::ssl::detail::verify_callback_base::~verify_callback_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/verify_callback.hpp, строка 32 · function

```
boost::asio::ssl::detail::verify_callback_base::~verify_callback_base()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1619086"></a>

## boost::asio::ssl::detail::verify_callback_base::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/verify_callback.hpp, строка 36 · prototype

```
bool boost::asio::ssl::detail::verify_callback_base::call(bool preverified,verify_context & ctx)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1619087"></a>

## boost::asio::ssl::detail::verify_callback::verify_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/verify_callback.hpp, строка 43 · function

```
boost::asio::ssl::detail::verify_callback::verify_callback(VerifyCallback callback)
```

AST · строки 43–46

```
44 Инициализирует — : callback_(callback)
45 Пустое тело функции.
```

<a id="sym-1619088"></a>

## boost::asio::ssl::detail::verify_callback::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/verify_callback.hpp, строка 48 · function

```
bool boost::asio::ssl::detail::verify_callback::call(bool preverified,verify_context & ctx)
```

Возвращает результат callback_ с аргументами preverified, ctx. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает callback_(preverified, ctx)
```

<a id="sym-1619089"></a>

## boost::asio::ssl::detail::write_op::tracking_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/write_op.hpp, строка 34 · function

```
const char * boost::asio::ssl::detail::write_op::tracking_name()
```

AST · строки 34–37

```
36 Возвращает "ssl::stream<>::async_write_some"
```

<a id="sym-1619090"></a>

## boost::asio::ssl::detail::write_op::write_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/write_op.hpp, строка 39 · function

```
boost::asio::ssl::detail::write_op::write_op(const ConstBufferSequence & buffers)
```

AST · строки 39–42

```
40 Инициализирует — : buffers_(buffers)
41 Пустое тело функции.
```

<a id="sym-1619091"></a>

## boost::asio::ssl::detail::write_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/write_op.hpp, строка 44 · function

```
engine::want boost::asio::ssl::detail::write_op::operator ()(engine & eng,boost::system::error_code & ec,std::size_t & bytes_transferred) const
```

AST · строки 44–57

```
48 Объявляет — unsigned char storage[ boost::asio::detail::buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence>::linearisation_storage_size];
52 Объявляет — boost::asio::const_buffer buffer = boost::asio::detail::buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence>::linearise(buffers_, boost::asio::buffer(storage));
56 Возвращает eng.write(buffer, ec, bytes_transferred)
```

<a id="sym-1619092"></a>

## boost::asio::ssl::detail::write_op::call_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/detail/write_op.hpp, строка 60 · function

```
void boost::asio::ssl::detail::write_op::call_handler(Handler & handler,const boost::system::error_code & ec,const std::size_t & bytes_transferred) const
```

AST · строки 60–65

```
64 Вызывает static_cast<Handler&&>(handler)(ec, bytes_transferred)
```

<a id="sym-1619093"></a>

## boost::asio::error::get_ssl_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/error.hpp, строка 34 · prototype

```
BOOST_ASIO_DECL const boost::system::error_category & boost::asio::error::get_ssl_category()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 82](symbols-1620.md#sym-1619160)

<a id="sym-1619094"></a>

## boost::asio::ssl::error::get_stream_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/error.hpp, строка 71 · prototype

```
BOOST_ASIO_DECL const boost::system::error_category & boost::asio::ssl::error::get_stream_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1619095"></a>

## boost::asio::error::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/error.hpp, строка 102 · function

```
boost::system::error_code boost::asio::error::make_error_code(ssl_errors e)
```

AST · строки 102–106

```
104 Возвращает boost::system::error_code( static_cast<int>(e), get_ssl_category())
```

<a id="sym-1619096"></a>

## boost::asio::ssl::error::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/error.hpp, строка 112 · function

```
boost::system::error_code boost::asio::ssl::error::make_error_code(stream_errors e)
```

AST · строки 112–116

```
114 Возвращает boost::system::error_code( static_cast<int>(e), get_stream_category())
```

<a id="sym-1619097"></a>

## boost::asio::ssl::host_name_verification::host_name_verification

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/host_name_verification.hpp, строка 68 · function

```
boost::asio::ssl::host_name_verification::host_name_verification(const std::string & host)
```

AST · строки 68–71

```
69 Инициализирует — : host_(host)
70 Пустое тело функции.
```

<a id="sym-1619098"></a>

## boost::asio::ssl::host_name_verification::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/host_name_verification.hpp, строка 74 · prototype

```
BOOST_ASIO_DECL bool boost::asio::ssl::host_name_verification::operator ()(bool preverified,verify_context & ctx) const
```

Комментарий исходника

```
Perform certificate verification.
```

<a id="sym-1619099"></a>

## boost::asio::ssl::context::set_verify_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.hpp, строка 30 · function

```
void boost::asio::ssl::context::set_verify_callback(VerifyCallback callback)
```

AST · строки 30–35

```
32 Объявляет — boost::system::error_code ec;
33 Вызывает this->set_verify_callback(callback, ec)
34 Вызывает boost::asio::detail::throw_error(ec, "set_verify_callback")
```

<a id="sym-1619100"></a>

## boost::asio::ssl::context::set_verify_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.hpp, строка 38 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::set_verify_callback(VerifyCallback callback,boost::system::error_code & ec)
```

AST · строки 38–44

```
41 Вызывает do_set_verify_callback( new detail::verify_callback<VerifyCallback>(callback), ec)
43 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619101"></a>

## boost::asio::ssl::context::set_password_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.hpp, строка 47 · function

```
void boost::asio::ssl::context::set_password_callback(PasswordCallback callback)
```

AST · строки 47–52

```
49 Объявляет — boost::system::error_code ec;
50 Вызывает this->set_password_callback(callback, ec)
51 Вызывает boost::asio::detail::throw_error(ec, "set_password_callback")
```

<a id="sym-1619102"></a>

## boost::asio::ssl::context::set_password_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.hpp, строка 55 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::set_password_callback(PasswordCallback callback,boost::system::error_code & ec)
```

AST · строки 55–61

```
58 Вызывает do_set_password_callback( new detail::password_callback<PasswordCallback>(callback), ec)
60 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619103"></a>

## boost::asio::ssl::context::bio_cleanup::~bio_cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 36 · function

```
boost::asio::ssl::context::bio_cleanup::~bio_cleanup()
```

AST · строки 36–36

```
36 Если (p)
36   Вызывает ::BIO_free(p)
```

<a id="sym-1619104"></a>

## boost::asio::ssl::context::x509_cleanup::~x509_cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 42 · function

```
boost::asio::ssl::context::x509_cleanup::~x509_cleanup()
```

AST · строки 42–42

```
42 Если (p)
42   Вызывает ::X509_free(p)
```

<a id="sym-1619105"></a>

## boost::asio::ssl::context::evp_pkey_cleanup::~evp_pkey_cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 48 · function

```
boost::asio::ssl::context::evp_pkey_cleanup::~evp_pkey_cleanup()
```

AST · строки 48–48

```
48 Если (p)
48   Вызывает ::EVP_PKEY_free(p)
```

<a id="sym-1619106"></a>

## boost::asio::ssl::context::rsa_cleanup::~rsa_cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 55 · function

```
boost::asio::ssl::context::rsa_cleanup::~rsa_cleanup()
```

AST · строки 55–55

```
55 Если (p)
55   Вызывает ::RSA_free(p)
```

<a id="sym-1619107"></a>

## boost::asio::ssl::context::dh_cleanup::~dh_cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 61 · function

```
boost::asio::ssl::context::dh_cleanup::~dh_cleanup()
```

AST · строки 61–61

```
61 Если (p)
61   Вызывает ::DH_free(p)
```

<a id="sym-1619108"></a>

## boost::asio::ssl::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 65 · function

```
boost::asio::ssl::context::context(context::method m)
```

AST · строки 65–371

```
66 Инициализирует — : handle_(0)
68 Вызывает ::ERR_clear_error()
70 Выбор ветви — switch (m)
73   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x10100000L) || defined(OPENSSL_NO_SSL2)
74     Ветка context::sslv2
75     Ветка context::sslv2_client
76     Ветка context::sslv2_server
77       Вызывает boost::asio::detail::throw_error( boost::asio::error::invalid_argument, "context")
79       Выходит из ближайшего цикла или switch — break;
80     Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10100000L) || defined(OPENSSL_NO_SSL2)
81       Ветка context::sslv2
82         Записывает в handle_ значение ::SSL_CTX_new(::SSLv2_method())
83         Выходит из ближайшего цикла или switch — break;
84       Ветка context::sslv2_client
85         Записывает в handle_ значение ::SSL_CTX_new(::SSLv2_client_method())
86         Выходит из ближайшего цикла или switch — break;
87       Ветка context::sslv2_server
88         Записывает в handle_ значение ::SSL_CTX_new(::SSLv2_server_method())
89         Выходит из ближайшего цикла или switch — break;
93   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x10100000L) && !defined(LIBRESSL_VERSION_NUMBER)
94     Ветка context::sslv3
95       Записывает в handle_ значение ::SSL_CTX_new(::TLS_method())
96       Если (handle_)
98         Вызывает SSL_CTX_set_min_proto_version(handle_, SSL3_VERSION)
99         Вызывает SSL_CTX_set_max_proto_version(handle_, SSL3_VERSION)
101       Выходит из ближайшего цикла или switch — break;
102     Ветка context::sslv3_client
103       Записывает в handle_ значение ::SSL_CTX_new(::TLS_client_method())
104       Если (handle_)
106         Вызывает SSL_CTX_set_min_proto_version(handle_, SSL3_VERSION)
107         Вызывает SSL_CTX_set_max_proto_version(handle_, SSL3_VERSION)
109       Выходит из ближайшего цикла или switch — break;
110     Ветка context::sslv3_server
111       Записывает в handle_ значение ::SSL_CTX_new(::TLS_server_method())
112       Если (handle_)
114         Вызывает SSL_CTX_set_min_proto_version(handle_, SSL3_VERSION)
115         Вызывает SSL_CTX_set_max_proto_version(handle_, SSL3_VERSION)
117       Выходит из ближайшего цикла или switch — break;
118     Ветка препроцессора — #elif defined(OPENSSL_NO_SSL3)
119       Ветка context::sslv3
120       Ветка context::sslv3_client
121       Ветка context::sslv3_server
122         Вызывает boost::asio::detail::throw_error( boost::asio::error::invalid_argument, "context")
124         Выходит из ближайшего цикла или switch — break;
125       Ветка препроцессора — #else // defined(OPENSSL_NO_SSL3)
126         Ветка context::sslv3
127           Записывает в handle_ значение ::SSL_CTX_new(::SSLv3_method())
128           Выходит из ближайшего цикла или switch — break;
129         Ветка context::sslv3_client
130           Записывает в handle_ значение ::SSL_CTX_new(::SSLv3_client_method())
131           Выходит из ближайшего цикла или switch — break;
132         Ветка context::sslv3_server
133           Записывает в handle_ значение ::SSL_CTX_new(::SSLv3_server_method())
134           Выходит из ближайшего цикла или switch — break;
138   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x10100000L) && !defined(LIBRESSL_VERSION_NUMBER)
139     Ветка context::tlsv1
140       Записывает в handle_ значение ::SSL_CTX_new(::TLS_method())
141       Если (handle_)
143         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_VERSION)
144         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_VERSION)
146       Выходит из ближайшего цикла или switch — break;
147     Ветка context::tlsv1_client
148       Записывает в handle_ значение ::SSL_CTX_new(::TLS_client_method())
149       Если (handle_)
151         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_VERSION)
152         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_VERSION)
154       Выходит из ближайшего цикла или switch — break;
155     Ветка context::tlsv1_server
156       Записывает в handle_ значение ::SSL_CTX_new(::TLS_server_method())
157       Если (handle_)
159         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_VERSION)
160         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_VERSION)
162       Выходит из ближайшего цикла или switch — break;
163     Ветка препроцессора — #elif defined(SSL_TXT_TLSV1)
164       Ветка context::tlsv1
165         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_method())
166         Выходит из ближайшего цикла или switch — break;
167       Ветка context::tlsv1_client
168         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_client_method())
169         Выходит из ближайшего цикла или switch — break;
170       Ветка context::tlsv1_server
171         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_server_method())
172         Выходит из ближайшего цикла или switch — break;
173       Ветка препроцессора — #else // defined(SSL_TXT_TLSV1)
174         Ветка context::tlsv1
175         Ветка context::tlsv1_client
176         Ветка context::tlsv1_server
177           Вызывает boost::asio::detail::throw_error( boost::asio::error::invalid_argument, "context")
179           Выходит из ближайшего цикла или switch — break;
183   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x10100000L) && !defined(LIBRESSL_VERSION_NUMBER)
184     Ветка context::tlsv11
185       Записывает в handle_ значение ::SSL_CTX_new(::TLS_method())
186       Если (handle_)
188         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_1_VERSION)
189         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_1_VERSION)
191       Выходит из ближайшего цикла или switch — break;
192     Ветка context::tlsv11_client
193       Записывает в handle_ значение ::SSL_CTX_new(::TLS_client_method())
194       Если (handle_)
196         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_1_VERSION)
197         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_1_VERSION)
199       Выходит из ближайшего цикла или switch — break;
200     Ветка context::tlsv11_server
201       Записывает в handle_ значение ::SSL_CTX_new(::TLS_server_method())
202       Если (handle_)
204         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_1_VERSION)
205         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_1_VERSION)
207       Выходит из ближайшего цикла или switch — break;
208     Ветка препроцессора — #elif defined(SSL_TXT_TLSV1_1)
209       Ветка context::tlsv11
210         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_1_method())
211         Выходит из ближайшего цикла или switch — break;
212       Ветка context::tlsv11_client
213         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_1_client_method())
214         Выходит из ближайшего цикла или switch — break;
215       Ветка context::tlsv11_server
216         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_1_server_method())
217         Выходит из ближайшего цикла или switch — break;
218       Ветка препроцессора — #else // defined(SSL_TXT_TLSV1_1)
219         Ветка context::tlsv11
220         Ветка context::tlsv11_client
221         Ветка context::tlsv11_server
222           Вызывает boost::asio::detail::throw_error( boost::asio::error::invalid_argument, "context")
224           Выходит из ближайшего цикла или switch — break;
228   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x10100000L) && !defined(LIBRESSL_VERSION_NUMBER)
229     Ветка context::tlsv12
230       Записывает в handle_ значение ::SSL_CTX_new(::TLS_method())
231       Если (handle_)
233         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_2_VERSION)
234         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_2_VERSION)
236       Выходит из ближайшего цикла или switch — break;
237     Ветка context::tlsv12_client
238       Записывает в handle_ значение ::SSL_CTX_new(::TLS_client_method())
239       Если (handle_)
241         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_2_VERSION)
242         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_2_VERSION)
244       Выходит из ближайшего цикла или switch — break;
245     Ветка context::tlsv12_server
246       Записывает в handle_ значение ::SSL_CTX_new(::TLS_server_method())
247       Если (handle_)
249         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_2_VERSION)
250         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_2_VERSION)
252       Выходит из ближайшего цикла или switch — break;
253     Ветка препроцессора — #elif defined(SSL_TXT_TLSV1_2)
254       Ветка context::tlsv12
255         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_2_method())
256         Выходит из ближайшего цикла или switch — break;
257       Ветка context::tlsv12_client
258         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_2_client_method())
259         Выходит из ближайшего цикла или switch — break;
260       Ветка context::tlsv12_server
261         Записывает в handle_ значение ::SSL_CTX_new(::TLSv1_2_server_method())
262         Выходит из ближайшего цикла или switch — break;
263       Ветка препроцессора — #else // defined(SSL_TXT_TLSV1_2)
264         Ветка context::tlsv12
265         Ветка context::tlsv12_client
266         Ветка context::tlsv12_server
267           Вызывает boost::asio::detail::throw_error( boost::asio::error::invalid_argument, "context")
269           Выходит из ближайшего цикла или switch — break;
273   Ветка препроцессора — #if ((OPENSSL_VERSION_NUMBER >= 0x10101000L) \
276     Ветка context::tlsv13
277       Записывает в handle_ значение ::SSL_CTX_new(::TLS_method())
278       Если (handle_)
280         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_3_VERSION)
281         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_3_VERSION)
283       Выходит из ближайшего цикла или switch — break;
284     Ветка context::tlsv13_client
285       Записывает в handle_ значение ::SSL_CTX_new(::TLS_client_method())
286       Если (handle_)
288         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_3_VERSION)
289         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_3_VERSION)
291       Выходит из ближайшего цикла или switch — break;
292     Ветка context::tlsv13_server
293       Записывает в handle_ значение ::SSL_CTX_new(::TLS_server_method())
294       Если (handle_)
296         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_3_VERSION)
297         Вызывает SSL_CTX_set_max_proto_version(handle_, TLS1_3_VERSION)
299       Выходит из ближайшего цикла или switch — break;
300     Ветка препроцессора — #else // ((OPENSSL_VERSION_NUMBER >= 0x10101000L)
303       Ветка context::tlsv13
304       Ветка context::tlsv13_client
305       Ветка context::tlsv13_server
306         Вызывает boost::asio::detail::throw_error( boost::asio::error::invalid_argument, "context")
308         Выходит из ближайшего цикла или switch — break;
314   Ветка context::sslv23
315     Записывает в handle_ значение ::SSL_CTX_new(::SSLv23_method())
316     Выходит из ближайшего цикла или switch — break;
317   Ветка context::sslv23_client
318     Записывает в handle_ значение ::SSL_CTX_new(::SSLv23_client_method())
319     Выходит из ближайшего цикла или switch — break;
320   Ветка context::sslv23_server
321     Записывает в handle_ значение ::SSL_CTX_new(::SSLv23_server_method())
322     Выходит из ближайшего цикла или switch — break;
325   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x10100000L) && !defined(LIBRESSL_VERSION_NUMBER)
326     Ветка context::tls
327       Записывает в handle_ значение ::SSL_CTX_new(::TLS_method())
328       Если (handle_)
329         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_VERSION)
330       Выходит из ближайшего цикла или switch — break;
331     Ветка context::tls_client
332       Записывает в handle_ значение ::SSL_CTX_new(::TLS_client_method())
333       Если (handle_)
334         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_VERSION)
335       Выходит из ближайшего цикла или switch — break;
336     Ветка context::tls_server
337       Записывает в handle_ значение ::SSL_CTX_new(::TLS_server_method())
338       Если (handle_)
339         Вызывает SSL_CTX_set_min_proto_version(handle_, TLS1_VERSION)
340       Выходит из ближайшего цикла или switch — break;
341     Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10100000L)
342       Ветка context::tls
343         Записывает в handle_ значение ::SSL_CTX_new(::SSLv23_method())
344         Если (handle_)
345           Вызывает SSL_CTX_set_options(handle_, SSL_OP_NO_SSLv2 | SSL_OP_NO_SSLv3)
346         Выходит из ближайшего цикла или switch — break;
347       Ветка context::tls_client
348         Записывает в handle_ значение ::SSL_CTX_new(::SSLv23_client_method())
349         Если (handle_)
350           Вызывает SSL_CTX_set_options(handle_, SSL_OP_NO_SSLv2 | SSL_OP_NO_SSLv3)
351         Выходит из ближайшего цикла или switch — break;
352       Ветка context::tls_server
353         Записывает в handle_ значение ::SSL_CTX_new(::SSLv23_server_method())
354         Если (handle_)
355           Вызывает SSL_CTX_set_options(handle_, SSL_OP_NO_SSLv2 | SSL_OP_NO_SSLv3)
356         Выходит из ближайшего цикла или switch — break;
359   Ветка default
360     Записывает в handle_ значение ::SSL_CTX_new(0)
361     Выходит из ближайшего цикла или switch — break;
364 Если (handle_ == 0)
366   Объявляет — boost::system::error_code ec = translate_error(::ERR_get_error());
367   Вызывает boost::asio::detail::throw_error(ec, "context")
370 Вызывает set_options(no_compression)
```

<a id="sym-1619109"></a>

## boost::asio::ssl::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 373 · function

```
boost::asio::ssl::context::context(context::native_handle_type native_handle)
```

AST · строки 373–381

```
374 Инициализирует — : handle_(native_handle)
376 Если (!handle_)
378   Вызывает boost::asio::detail::throw_error( boost::asio::error::invalid_argument, "context")
```

<a id="sym-1619110"></a>

## boost::asio::ssl::context::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 383 · function

```
boost::asio::ssl::context::context(context && other)
```

AST · строки 383–387

```
385 Записывает в handle_ значение other.handle_
386 Записывает в other.handle_ значение 0
```

<a id="sym-1619111"></a>

## boost::asio::ssl::context::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 389 · function

```
context & boost::asio::ssl::context::operator =(context && other)
```

Границы Ctags · строки 389–395

```
391 Объявляет — context tmp(static_cast<context&&>(*this));
392 Записывает в handle_ значение other.handle_
393 Записывает в other.handle_ значение 0
394 Возвращает *this
```

<a id="sym-1619112"></a>

## boost::asio::ssl::context::~context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 397 · function

```
boost::asio::ssl::context::~context()
```

AST · строки 397–436

```
399 Если (handle_)
401   Ветка препроцессора — #if ((OPENSSL_VERSION_NUMBER >= 0x10100000L) \
405     Объявляет — void* cb_userdata = ::SSL_CTX_get_default_passwd_cb_userdata(handle_);
406     Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10100000L)
407       Объявляет — void* cb_userdata = handle_->default_passwd_callback_userdata;
409   Если (cb_userdata)
411     Объявляет — detail::password_callback_base* callback = static_cast<detail::password_callback_base*>( cb_userdata);
414     Операция — delete callback
415     Ветка препроцессора — #if ((OPENSSL_VERSION_NUMBER >= 0x10100000L) \
419       Вызывает ::SSL_CTX_set_default_passwd_cb_userdata(handle_, 0)
420       Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10100000L)
421         Записывает в handle_->default_passwd_callback_userdata значение 0
425   Если (SSL_CTX_get_app_data(handle_))
427     Объявляет — detail::verify_callback_base* callback = static_cast<detail::verify_callback_base*>( SSL_CTX_get_app_data(handle_));
430     Операция — delete callback
431     Вызывает SSL_CTX_set_app_data(handle_, 0)
434   Вызывает ::SSL_CTX_free(handle_)
```

<a id="sym-1619113"></a>

## boost::asio::ssl::context::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 438 · function

```
context::native_handle_type boost::asio::ssl::context::native_handle()
```

AST · строки 438–441

```
440 Возвращает handle_
```

<a id="sym-1619114"></a>

## boost::asio::ssl::context::clear_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 443 · function

```
void boost::asio::ssl::context::clear_options(context::options o)
```

AST · строки 443–448

```
445 Объявляет — boost::system::error_code ec;
446 Вызывает clear_options(o, ec)
447 Вызывает boost::asio::detail::throw_error(ec, "clear_options")
```

<a id="sym-1619115"></a>

## boost::asio::ssl::context::clear_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 450 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::clear_options(context::options o,boost::system::error_code & ec)
```

AST · строки 450–475

```
453 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x009080DFL) \
455   Ветка препроцессора — # if !defined(SSL_OP_NO_COMPRESSION)
456     Если ((o & context::no_compression) != 0)
458       Ветка препроцессора — # if (OPENSSL_VERSION_NUMBER >= 0x00908000L)
459         Записывает в handle_->comp_methods значение SSL_COMP_get_compression_methods()
461       Обновляет o операцией ^= с context::no_compression
465   Вызывает ::SSL_CTX_clear_options(handle_, o)
467   Записывает в ec значение boost::system::error_code()
468   Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x009080DFL)
470     Операция — (void)o
471     Записывает в ec значение boost::asio::error::operation_not_supported
474 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619116"></a>

## boost::asio::ssl::context::set_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 477 · function

```
void boost::asio::ssl::context::set_options(context::options o)
```

AST · строки 477–482

```
479 Объявляет — boost::system::error_code ec;
480 Вызывает set_options(o, ec)
481 Вызывает boost::asio::detail::throw_error(ec, "set_options")
```

<a id="sym-1619117"></a>

## boost::asio::ssl::context::set_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 484 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::set_options(context::options o,boost::system::error_code & ec)
```

AST · строки 484–502

```
487 Ветка препроцессора — #if !defined(SSL_OP_NO_COMPRESSION)
488   Если ((o & context::no_compression) != 0)
490     Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x00908000L)
491       Записывает в handle_->comp_methods значение boost::asio::ssl::detail::openssl_init<>::get_null_compression_methods()
494     Обновляет o операцией ^= с context::no_compression
498 Вызывает ::SSL_CTX_set_options(handle_, o)
500 Записывает в ec значение boost::system::error_code()
501 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619118"></a>

## boost::asio::ssl::context::set_verify_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 504 · function

```
void boost::asio::ssl::context::set_verify_mode(verify_mode v)
```

AST · строки 504–509

```
506 Объявляет — boost::system::error_code ec;
507 Вызывает set_verify_mode(v, ec)
508 Вызывает boost::asio::detail::throw_error(ec, "set_verify_mode")
```

<a id="sym-1619119"></a>

## boost::asio::ssl::context::set_verify_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 511 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::set_verify_mode(verify_mode v,boost::system::error_code & ec)
```

AST · строки 511–518

```
514 Вызывает ::SSL_CTX_set_verify(handle_, v, ::SSL_CTX_get_verify_callback(handle_))
516 Записывает в ec значение boost::system::error_code()
517 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619120"></a>

## boost::asio::ssl::context::set_verify_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 520 · function

```
void boost::asio::ssl::context::set_verify_depth(int depth)
```

AST · строки 520–525

```
522 Объявляет — boost::system::error_code ec;
523 Вызывает set_verify_depth(depth, ec)
524 Вызывает boost::asio::detail::throw_error(ec, "set_verify_depth")
```

<a id="sym-1619121"></a>

## boost::asio::ssl::context::set_verify_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 527 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::set_verify_depth(int depth,boost::system::error_code & ec)
```

AST · строки 527–534

```
530 Вызывает ::SSL_CTX_set_verify_depth(handle_, depth)
532 Записывает в ec значение boost::system::error_code()
533 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619122"></a>

## boost::asio::ssl::context::load_verify_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 536 · function

```
void boost::asio::ssl::context::load_verify_file(const std::string & filename)
```

AST · строки 536–541

```
538 Объявляет — boost::system::error_code ec;
539 Вызывает load_verify_file(filename, ec)
540 Вызывает boost::asio::detail::throw_error(ec, "load_verify_file")
```

<a id="sym-1619123"></a>

## boost::asio::ssl::context::load_verify_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 543 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::load_verify_file(const std::string & filename,boost::system::error_code & ec)
```

AST · строки 543–556

```
546 Вызывает ::ERR_clear_error()
548 Если (::SSL_CTX_load_verify_locations(handle_, filename.c_str(), 0) != 1)
550   Записывает в ec значение translate_error(::ERR_get_error())
551   Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
554 Записывает в ec значение boost::system::error_code()
555 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619124"></a>

## boost::asio::ssl::context::add_certificate_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 558 · function

```
void boost::asio::ssl::context::add_certificate_authority(const const_buffer & ca)
```

AST · строки 558–563

```
560 Объявляет — boost::system::error_code ec;
561 Вызывает add_certificate_authority(ca, ec)
562 Вызывает boost::asio::detail::throw_error(ec, "add_certificate_authority")
```

<a id="sym-1619125"></a>

## boost::asio::ssl::context::add_certificate_authority

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 565 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::add_certificate_authority(const const_buffer & ca,boost::system::error_code & ec)
```

AST · строки 565–600

```
568 Вызывает ::ERR_clear_error()
570 Объявляет — bio_cleanup bio = { make_buffer_bio(ca) };
571 Если (bio.p)
573   Если (X509_STORE* store = ::SSL_CTX_get_cert_store(handle_))
575     Цикл — for (bool added = false;; added = true)
577       Объявляет — x509_cleanup cert = { ::PEM_read_bio_X509(bio.p, 0, 0, 0) };
578       Если (!cert.p)
580         Объявляет — unsigned long err = ::ERR_get_error();
581         Если (added && ERR_GET_LIB(err) == ERR_LIB_PEM && ERR_GET_REASON(err) == PEM_R_NO_START_LINE)
583           Выходит из ближайшего цикла или switch — break;
585         Записывает в ec значение translate_error(err)
586         Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
589       Если (::X509_STORE_add_cert(store, cert.p) != 1)
591         Записывает в ec значение translate_error(::ERR_get_error())
592         Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
598 Записывает в ec значение boost::system::error_code()
599 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619126"></a>

## boost::asio::ssl::context::set_default_verify_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 602 · function

```
void boost::asio::ssl::context::set_default_verify_paths()
```

AST · строки 602–607

```
604 Объявляет — boost::system::error_code ec;
605 Вызывает set_default_verify_paths(ec)
606 Вызывает boost::asio::detail::throw_error(ec, "set_default_verify_paths")
```

<a id="sym-1619127"></a>

## boost::asio::ssl::context::set_default_verify_paths

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 609 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::set_default_verify_paths(boost::system::error_code & ec)
```

AST · строки 609–622

```
612 Вызывает ::ERR_clear_error()
614 Если (::SSL_CTX_set_default_verify_paths(handle_) != 1)
616   Записывает в ec значение translate_error(::ERR_get_error())
617   Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
620 Записывает в ec значение boost::system::error_code()
621 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619128"></a>

## boost::asio::ssl::context::add_verify_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 624 · function

```
void boost::asio::ssl::context::add_verify_path(const std::string & path)
```

AST · строки 624–629

```
626 Объявляет — boost::system::error_code ec;
627 Вызывает add_verify_path(path, ec)
628 Вызывает boost::asio::detail::throw_error(ec, "add_verify_path")
```

<a id="sym-1619129"></a>

## boost::asio::ssl::context::add_verify_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 631 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::add_verify_path(const std::string & path,boost::system::error_code & ec)
```

AST · строки 631–644

```
634 Вызывает ::ERR_clear_error()
636 Если (::SSL_CTX_load_verify_locations(handle_, 0, path.c_str()) != 1)
638   Записывает в ec значение translate_error(::ERR_get_error())
639   Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
642 Записывает в ec значение boost::system::error_code()
643 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619130"></a>

## boost::asio::ssl::context::use_certificate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 646 · function

```
void boost::asio::ssl::context::use_certificate(const const_buffer & certificate,file_format format)
```

AST · строки 646–652

```
649 Объявляет — boost::system::error_code ec;
650 Вызывает use_certificate(certificate, format, ec)
651 Вызывает boost::asio::detail::throw_error(ec, "use_certificate")
```

<a id="sym-1619131"></a>

## boost::asio::ssl::context::use_certificate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 654 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_certificate(const const_buffer & certificate,file_format format,boost::system::error_code & ec)
```

AST · строки 654–694

```
658 Вызывает ::ERR_clear_error()
660 Если (format == context_base::asn1)
662   Если (::SSL_CTX_use_certificate_ASN1(handle_, static_cast<int>(certificate.size()), static_cast<const unsigned char*>(certificate.data())) == 1)
666     Записывает в ec значение boost::system::error_code()
667     Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
670 Иначе
670   Если (format == context_base::pem)
672     Объявляет — bio_cleanup bio = { make_buffer_bio(certificate) };
673     Если (bio.p)
675       Объявляет — x509_cleanup cert = { ::PEM_read_bio_X509(bio.p, 0, 0, 0) };
676       Если (cert.p)
678         Если (::SSL_CTX_use_certificate(handle_, cert.p) == 1)
680           Записывает в ec значение boost::system::error_code()
681           Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
686   Иначе
688     Записывает в ec значение boost::asio::error::invalid_argument
689     Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
692 Записывает в ec значение translate_error(::ERR_get_error())
693 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619132"></a>

## boost::asio::ssl::context::use_certificate_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 696 · function

```
void boost::asio::ssl::context::use_certificate_file(const std::string & filename,file_format format)
```

AST · строки 696–702

```
699 Объявляет — boost::system::error_code ec;
700 Вызывает use_certificate_file(filename, format, ec)
701 Вызывает boost::asio::detail::throw_error(ec, "use_certificate_file")
```

<a id="sym-1619133"></a>

## boost::asio::ssl::context::use_certificate_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 704 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_certificate_file(const std::string & filename,file_format format,boost::system::error_code & ec)
```

AST · строки 704–734

```
708 Объявляет — int file_type;
709 Выбор ветви — switch (format)
711   Ветка context_base::asn1
712     Записывает в file_type значение SSL_FILETYPE_ASN1
713     Выходит из ближайшего цикла или switch — break;
714   Ветка context_base::pem
715     Записывает в file_type значение SSL_FILETYPE_PEM
716     Выходит из ближайшего цикла или switch — break;
717   Ветка default
719     Записывает в ec значение boost::asio::error::invalid_argument
720     Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
724 Вызывает ::ERR_clear_error()
726 Если (::SSL_CTX_use_certificate_file(handle_, filename.c_str(), file_type) != 1)
728   Записывает в ec значение translate_error(::ERR_get_error())
729   Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
732 Записывает в ec значение boost::system::error_code()
733 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619134"></a>

## boost::asio::ssl::context::use_certificate_chain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 736 · function

```
void boost::asio::ssl::context::use_certificate_chain(const const_buffer & chain)
```

AST · строки 736–741

```
738 Объявляет — boost::system::error_code ec;
739 Вызывает use_certificate_chain(chain, ec)
740 Вызывает boost::asio::detail::throw_error(ec, "use_certificate_chain")
```

<a id="sym-1619135"></a>

## boost::asio::ssl::context::use_certificate_chain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 743 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_certificate_chain(const const_buffer & chain,boost::system::error_code & ec)
```

AST · строки 743–814

```
746 Вызывает ::ERR_clear_error()
748 Объявляет — bio_cleanup bio = { make_buffer_bio(chain) };
749 Если (bio.p)
751   Ветка препроцессора — #if ((OPENSSL_VERSION_NUMBER >= 0x10100000L) \
755     Объявляет — pem_password_cb* callback = ::SSL_CTX_get_default_passwd_cb(handle_);
756     Объявляет — void* cb_userdata = ::SSL_CTX_get_default_passwd_cb_userdata(handle_);
757     Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10100000L)
758       Объявляет — pem_password_cb* callback = handle_->default_passwd_callback;
759       Объявляет — void* cb_userdata = handle_->default_passwd_callback_userdata;
761   Объявляет — x509_cleanup cert = { ::PEM_read_bio_X509_AUX(bio.p, 0, callback, cb_userdata) };
765   Если (!cert.p)
767     Записывает в ec значение translate_error(ERR_R_PEM_LIB)
768     Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
771   Объявляет — int result = ::SSL_CTX_use_certificate(handle_, cert.p);
772   Если (result == 0 || ::ERR_peek_error() != 0)
774     Записывает в ec значение translate_error(::ERR_get_error())
775     Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
778   Ветка препроцессора — #if ((OPENSSL_VERSION_NUMBER >= 0x10002000L) \
782     Вызывает ::SSL_CTX_clear_chain_certs(handle_)
783     Ветка препроцессора — #else
784       Если (handle_->extra_certs)
786         Вызывает ::sk_X509_pop_free(handle_->extra_certs, X509_free)
787         Записывает в handle_->extra_certs значение 0
791   Цикл с условием — while (X509* cacert = ::PEM_read_bio_X509(bio.p, 0, callback, cb_userdata))
795     Если (!::SSL_CTX_add_extra_chain_cert(handle_, cacert))
797       Записывает в ec значение translate_error(::ERR_get_error())
798       Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
802   Записывает в result значение ::ERR_peek_last_error()
803   Если ((ERR_GET_LIB(result) == ERR_LIB_PEM) && (ERR_GET_REASON(result) == PEM_R_NO_START_LINE))
806     Вызывает ::ERR_clear_error()
807     Записывает в ec значение boost::system::error_code()
808     Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
812 Записывает в ec значение translate_error(::ERR_get_error())
813 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619136"></a>

## boost::asio::ssl::context::use_certificate_chain_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 816 · function

```
void boost::asio::ssl::context::use_certificate_chain_file(const std::string & filename)
```

AST · строки 816–821

```
818 Объявляет — boost::system::error_code ec;
819 Вызывает use_certificate_chain_file(filename, ec)
820 Вызывает boost::asio::detail::throw_error(ec, "use_certificate_chain_file")
```

<a id="sym-1619137"></a>

## boost::asio::ssl::context::use_certificate_chain_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 823 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_certificate_chain_file(const std::string & filename,boost::system::error_code & ec)
```

AST · строки 823–836

```
826 Вызывает ::ERR_clear_error()
828 Если (::SSL_CTX_use_certificate_chain_file(handle_, filename.c_str()) != 1)
830   Записывает в ec значение translate_error(::ERR_get_error())
831   Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
834 Записывает в ec значение boost::system::error_code()
835 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619138"></a>

## boost::asio::ssl::context::use_private_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 838 · function

```
void boost::asio::ssl::context::use_private_key(const const_buffer & private_key,context::file_format format)
```

AST · строки 838–844

```
841 Объявляет — boost::system::error_code ec;
842 Вызывает use_private_key(private_key, format, ec)
843 Вызывает boost::asio::detail::throw_error(ec, "use_private_key")
```

<a id="sym-1619139"></a>

## boost::asio::ssl::context::use_private_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 846 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_private_key(const const_buffer & private_key,context::file_format format,boost::system::error_code & ec)
```

AST · строки 846–896

```
850 Вызывает ::ERR_clear_error()
852 Ветка препроцессора — #if ((OPENSSL_VERSION_NUMBER >= 0x10100000L) \
856   Объявляет — pem_password_cb* callback = ::SSL_CTX_get_default_passwd_cb(handle_);
857   Объявляет — void* cb_userdata = ::SSL_CTX_get_default_passwd_cb_userdata(handle_);
858   Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10100000L)
859     Объявляет — pem_password_cb* callback = handle_->default_passwd_callback;
860     Объявляет — void* cb_userdata = handle_->default_passwd_callback_userdata;
863 Объявляет — bio_cleanup bio = { make_buffer_bio(private_key) };
864 Если (bio.p)
866   Объявляет — evp_pkey_cleanup evp_private_key = { 0 };
867   Выбор ветви — switch (format)
869     Ветка context_base::asn1
870       Записывает в evp_private_key.p значение ::d2i_PrivateKey_bio(bio.p, 0)
871       Выходит из ближайшего цикла или switch — break;
872     Ветка context_base::pem
873       Записывает в evp_private_key.p значение ::PEM_read_bio_PrivateKey( bio.p, 0, callback, cb_userdata)
876       Выходит из ближайшего цикла или switch — break;
877     Ветка default
879       Записывает в ec значение boost::asio::error::invalid_argument
880       Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
884   Если (evp_private_key.p)
886     Если (::SSL_CTX_use_PrivateKey(handle_, evp_private_key.p) == 1)
888       Записывает в ec значение boost::system::error_code()
889       Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
894 Записывает в ec значение translate_error(::ERR_get_error())
895 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619140"></a>

## boost::asio::ssl::context::use_private_key_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 898 · function

```
void boost::asio::ssl::context::use_private_key_file(const std::string & filename,context::file_format format)
```

AST · строки 898–904

```
901 Объявляет — boost::system::error_code ec;
902 Вызывает use_private_key_file(filename, format, ec)
903 Вызывает boost::asio::detail::throw_error(ec, "use_private_key_file")
```

<a id="sym-1619141"></a>

## boost::asio::ssl::context::use_rsa_private_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 906 · function

```
void boost::asio::ssl::context::use_rsa_private_key(const const_buffer & private_key,context::file_format format)
```

AST · строки 906–912

```
909 Объявляет — boost::system::error_code ec;
910 Вызывает use_rsa_private_key(private_key, format, ec)
911 Вызывает boost::asio::detail::throw_error(ec, "use_rsa_private_key")
```

<a id="sym-1619142"></a>

## boost::asio::ssl::context::use_rsa_private_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 914 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_rsa_private_key(const const_buffer & private_key,context::file_format format,boost::system::error_code & ec)
```

AST · строки 914–1000

```
918 Вызывает ::ERR_clear_error()
920 Ветка препроцессора — #if ((OPENSSL_VERSION_NUMBER >= 0x10100000L) \
924   Объявляет — pem_password_cb* callback = ::SSL_CTX_get_default_passwd_cb(handle_);
925   Объявляет — void* cb_userdata = ::SSL_CTX_get_default_passwd_cb_userdata(handle_);
926   Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10100000L)
927     Объявляет — pem_password_cb* callback = handle_->default_passwd_callback;
928     Объявляет — void* cb_userdata = handle_->default_passwd_callback_userdata;
931 Объявляет — bio_cleanup bio = { make_buffer_bio(private_key) };
932 Если (bio.p)
934   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x30000000L)
935     Объявляет — evp_pkey_cleanup evp_private_key = { 0 };
936     Выбор ветви — switch (format)
938       Ветка context_base::asn1
939         Записывает в evp_private_key.p значение ::d2i_PrivateKey_bio(bio.p, 0)
940         Выходит из ближайшего цикла или switch — break;
941       Ветка context_base::pem
942         Записывает в evp_private_key.p значение ::PEM_read_bio_PrivateKey( bio.p, 0, callback, cb_userdata)
945         Выходит из ближайшего цикла или switch — break;
946       Ветка default
948         Записывает в ec значение boost::asio::error::invalid_argument
949         Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
953     Если (evp_private_key.p)
955       Если (::EVP_PKEY_is_a(evp_private_key.p, "RSA") == 0)
957         Записывает в ec значение translate_error( ERR_PACK(ERR_LIB_EVP, 0, EVP_R_EXPECTING_AN_RSA_KEY))
959         Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
962       Если (::SSL_CTX_use_PrivateKey(handle_, evp_private_key.p) == 1)
964         Записывает в ec значение boost::system::error_code()
965         Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
968     Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x30000000L)
969       Объявляет — rsa_cleanup rsa_private_key = { 0 };
970       Выбор ветви — switch (format)
972         Ветка context_base::asn1
973           Записывает в rsa_private_key.p значение ::d2i_RSAPrivateKey_bio(bio.p, 0)
974           Выходит из ближайшего цикла или switch — break;
975         Ветка context_base::pem
976           Записывает в rsa_private_key.p значение ::PEM_read_bio_RSAPrivateKey( bio.p, 0, callback, cb_userdata)
979           Выходит из ближайшего цикла или switch — break;
980         Ветка default
982           Записывает в ec значение boost::asio::error::invalid_argument
983           Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
987       Если (rsa_private_key.p)
989         Если (::SSL_CTX_use_RSAPrivateKey(handle_, rsa_private_key.p) == 1)
991           Записывает в ec значение boost::system::error_code()
992           Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
998 Записывает в ec значение translate_error(::ERR_get_error())
999 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619143"></a>

## boost::asio::ssl::context::use_private_key_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 1002 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_private_key_file(const std::string & filename,context::file_format format,boost::system::error_code & ec)
```

AST · строки 1002–1032

```
1006 Объявляет — int file_type;
1007 Выбор ветви — switch (format)
1009   Ветка context_base::asn1
1010     Записывает в file_type значение SSL_FILETYPE_ASN1
1011     Выходит из ближайшего цикла или switch — break;
1012   Ветка context_base::pem
1013     Записывает в file_type значение SSL_FILETYPE_PEM
1014     Выходит из ближайшего цикла или switch — break;
1015   Ветка default
1017     Записывает в ec значение boost::asio::error::invalid_argument
1018     Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
1022 Вызывает ::ERR_clear_error()
1024 Если (::SSL_CTX_use_PrivateKey_file(handle_, filename.c_str(), file_type) != 1)
1026   Записывает в ec значение translate_error(::ERR_get_error())
1027   Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
1030 Записывает в ec значение boost::system::error_code()
1031 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619144"></a>

## boost::asio::ssl::context::use_rsa_private_key_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 1034 · function

```
void boost::asio::ssl::context::use_rsa_private_key_file(const std::string & filename,context::file_format format)
```

AST · строки 1034–1040

```
1037 Объявляет — boost::system::error_code ec;
1038 Вызывает use_rsa_private_key_file(filename, format, ec)
1039 Вызывает boost::asio::detail::throw_error(ec, "use_rsa_private_key_file")
```

<a id="sym-1619145"></a>

## boost::asio::ssl::context::use_rsa_private_key_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 1042 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_rsa_private_key_file(const std::string & filename,context::file_format format,boost::system::error_code & ec)
```

AST · строки 1042–1121

```
1046 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x30000000L)
1047   Вызывает ::ERR_clear_error()
1049   Объявляет — pem_password_cb* callback = ::SSL_CTX_get_default_passwd_cb(handle_);
1050   Объявляет — void* cb_userdata = ::SSL_CTX_get_default_passwd_cb_userdata(handle_);
1052   Объявляет — bio_cleanup bio = { ::BIO_new_file(filename.c_str(), "r") };
1053   Если (bio.p)
1055     Объявляет — evp_pkey_cleanup evp_private_key = { 0 };
1056     Выбор ветви — switch (format)
1058       Ветка context_base::asn1
1059         Записывает в evp_private_key.p значение ::d2i_PrivateKey_bio(bio.p, 0)
1060         Выходит из ближайшего цикла или switch — break;
1061       Ветка context_base::pem
1062         Записывает в evp_private_key.p значение ::PEM_read_bio_PrivateKey( bio.p, 0, callback, cb_userdata)
1065         Выходит из ближайшего цикла или switch — break;
1066       Ветка default
1068         Записывает в ec значение boost::asio::error::invalid_argument
1069         Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
1073     Если (evp_private_key.p)
1075       Если (::EVP_PKEY_is_a(evp_private_key.p, "RSA") == 0)
1077         Записывает в ec значение translate_error( ERR_PACK(ERR_LIB_EVP, 0, EVP_R_EXPECTING_AN_RSA_KEY))
1079         Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
1082       Если (::SSL_CTX_use_PrivateKey(handle_, evp_private_key.p) == 1)
1084         Записывает в ec значение boost::system::error_code()
1085         Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
1090   Записывает в ec значение translate_error(::ERR_get_error())
1091   Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
1092   Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x30000000L)
1093     Объявляет — int file_type;
1094     Выбор ветви — switch (format)
1096       Ветка context_base::asn1
1097         Записывает в file_type значение SSL_FILETYPE_ASN1
1098         Выходит из ближайшего цикла или switch — break;
1099       Ветка context_base::pem
1100         Записывает в file_type значение SSL_FILETYPE_PEM
1101         Выходит из ближайшего цикла или switch — break;
1102       Ветка default
1104         Записывает в ec значение boost::asio::error::invalid_argument
1105         Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
1109     Вызывает ::ERR_clear_error()
1111     Если (::SSL_CTX_use_RSAPrivateKey_file( handle_, filename.c_str(), file_type) != 1)
1114       Записывает в ec значение translate_error(::ERR_get_error())
1115       Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
1118     Записывает в ec значение boost::system::error_code()
1119     Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619146"></a>

## boost::asio::ssl::context::use_tmp_dh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 1123 · function

```
void boost::asio::ssl::context::use_tmp_dh(const const_buffer & dh)
```

AST · строки 1123–1128

```
1125 Объявляет — boost::system::error_code ec;
1126 Вызывает use_tmp_dh(dh, ec)
1127 Вызывает boost::asio::detail::throw_error(ec, "use_tmp_dh")
```

<a id="sym-1619147"></a>

## boost::asio::ssl::context::use_tmp_dh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 1130 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_tmp_dh(const const_buffer & dh,boost::system::error_code & ec)
```

AST · строки 1130–1143

```
1133 Вызывает ::ERR_clear_error()
1135 Объявляет — bio_cleanup bio = { make_buffer_bio(dh) };
1136 Если (bio.p)
1138   Возвращает do_use_tmp_dh(bio.p, ec)
1141 Записывает в ec значение translate_error(::ERR_get_error())
1142 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619148"></a>

## boost::asio::ssl::context::use_tmp_dh_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 1145 · function

```
void boost::asio::ssl::context::use_tmp_dh_file(const std::string & filename)
```

AST · строки 1145–1150

```
1147 Объявляет — boost::system::error_code ec;
1148 Вызывает use_tmp_dh_file(filename, ec)
1149 Вызывает boost::asio::detail::throw_error(ec, "use_tmp_dh_file")
```

<a id="sym-1619149"></a>

## boost::asio::ssl::context::use_tmp_dh_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 1152 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::use_tmp_dh_file(const std::string & filename,boost::system::error_code & ec)
```

AST · строки 1152–1165

```
1155 Вызывает ::ERR_clear_error()
1157 Объявляет — bio_cleanup bio = { ::BIO_new_file(filename.c_str(), "r") };
1158 Если (bio.p)
1160   Возвращает do_use_tmp_dh(bio.p, ec)
1163 Записывает в ec значение translate_error(::ERR_get_error())
1164 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619150"></a>

## boost::asio::ssl::context::do_use_tmp_dh

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 1167 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::do_use_tmp_dh(BIO * bio,boost::system::error_code & ec)
```

AST · строки 1167–1198

```
1170 Вызывает ::ERR_clear_error()
1172 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x30000000L)
1173   Объявляет — EVP_PKEY* p = ::PEM_read_bio_Parameters(bio, 0);
1174   Если (p)
1176     Если (::SSL_CTX_set0_tmp_dh_pkey(handle_, p) == 1)
1178       Записывает в ec значение boost::system::error_code()
1179       Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
1181     Иначе
1182       Вызывает ::EVP_PKEY_free(p)
1184   Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x30000000L)
1185     Объявляет — dh_cleanup dh = { ::PEM_read_bio_DHparams(bio, 0, 0, 0) };
1186     Если (dh.p)
1188       Если (::SSL_CTX_set_tmp_dh(handle_, dh.p) == 1)
1190         Записывает в ec значение boost::system::error_code()
1191         Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
1196 Записывает в ec значение translate_error(::ERR_get_error())
1197 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619151"></a>

## boost::asio::ssl::context::do_set_verify_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 1200 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::do_set_verify_callback(detail::verify_callback_base * callback,boost::system::error_code & ec)
```

AST · строки 1200–1217

```
1203 Если (SSL_CTX_get_app_data(handle_))
1205   Операция — delete static_cast<detail::verify_callback_base*>( SSL_CTX_get_app_data(handle_))
1209 Вызывает SSL_CTX_set_app_data(handle_, callback)
1211 Вызывает ::SSL_CTX_set_verify(handle_, ::SSL_CTX_get_verify_mode(handle_), &context::verify_callback_function)
1215 Записывает в ec значение boost::system::error_code()
1216 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619152"></a>

## boost::asio::ssl::context::verify_callback_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 1219 · function

```
int boost::asio::ssl::context::verify_callback_function(int preverified,X509_STORE_CTX * ctx)
```

AST · строки 1219–1243

```
1221 Если (ctx)
1223   Если (SSL* ssl = static_cast<SSL*>( ::X509_STORE_CTX_get_ex_data( ctx, ::SSL_get_ex_data_X509_STORE_CTX_idx())))
1227     Если (SSL_CTX* handle = ::SSL_get_SSL_CTX(ssl))
1229       Если (SSL_CTX_get_app_data(handle))
1231         Объявляет — detail::verify_callback_base* callback = static_cast<detail::verify_callback_base*>( SSL_CTX_get_app_data(handle));
1235         Объявляет — verify_context verify_ctx(ctx);
1236         Возвращает callback->call(preverified != 0, verify_ctx) ? 1 : 0
1242 Возвращает 0
```

<a id="sym-1619153"></a>

## boost::asio::ssl::context::do_set_password_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 1245 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::context::do_set_password_callback(detail::password_callback_base * callback,boost::system::error_code & ec)
```

AST · строки 1245–1267

```
1248 Ветка препроцессора — #if ((OPENSSL_VERSION_NUMBER >= 0x10100000L) \
1252   Объявляет — void* old_callback = ::SSL_CTX_get_default_passwd_cb_userdata(handle_);
1253   Вызывает ::SSL_CTX_set_default_passwd_cb_userdata(handle_, callback)
1254   Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER >= 0x10100000L)
1255     Объявляет — void* old_callback = handle_->default_passwd_callback_userdata;
1256     Записывает в handle_->default_passwd_callback_userdata значение callback
1259 Если (old_callback)
1260   Операция — delete static_cast<detail::password_callback_base*>( old_callback)
1263 Вызывает SSL_CTX_set_default_passwd_cb(handle_, &context::password_callback_function)
1265 Записывает в ec значение boost::system::error_code()
1266 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619154"></a>

## boost::asio::ssl::context::password_callback_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 1269 · function

```
int boost::asio::ssl::context::password_callback_function(char * buf,int size,int purpose,void * data)
```

AST · строки 1269–1294

```
1272 Объявляет — using namespace std;
1274 Если (data)
1276   Объявляет — detail::password_callback_base* callback = static_cast<detail::password_callback_base*>(data);
1279   Объявляет — std::string passwd = callback->call(static_cast<std::size_t>(size), purpose ? context_base::for_writing : context_base::for_reading);
1282   Ветка препроцессора — #if defined(BOOST_ASIO_HAS_SECURE_RTL)
1283     Вызывает strcpy_s(buf, size, passwd.c_str())
1284     Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_SECURE_RTL)
1285       Записывает в *buf значение '\0'
1286       Если (size > 0)
1287         Вызывает strncat(buf, passwd.c_str(), size - 1)
1290   Возвращает static_cast<int>(strlen(buf))
1293 Возвращает 0
```

<a id="sym-1619155"></a>

## boost::asio::ssl::context::make_buffer_bio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 1296 · function

```
BIO * boost::asio::ssl::context::make_buffer_bio(const const_buffer & b)
```

AST · строки 1296–1301

```
1298 Возвращает ::BIO_new_mem_buf( const_cast<void*>(b.data()), static_cast<int>(b.size()))
```

<a id="sym-1619156"></a>

## boost::asio::ssl::context::translate_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/context.ipp, строка 1303 · function

```
boost::system::error_code boost::asio::ssl::context::translate_error(long error)
```

AST · строки 1303–1316

```
1305 Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER >= 0x30000000L)
1306   Если (ERR_SYSTEM_ERROR(error))
1308     Возвращает boost::system::error_code( static_cast<int>(ERR_GET_REASON(error)), boost::asio::error::get_system_category())
1314 Возвращает boost::system::error_code(static_cast<int>(error), boost::asio::error::get_ssl_category())
```

<a id="sym-1619157"></a>

## boost::asio::error::detail::ssl_category::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/error.ipp, строка 32 · function

```
const char * boost::asio::error::detail::ssl_category::name() const
```

AST · строки 32–35

```
34 Возвращает "asio.ssl"
```

<a id="sym-1619158"></a>

## boost::asio::error::detail::ssl_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/error.ipp, строка 37 · function

```
std::string boost::asio::error::detail::ssl_category::message(int value) const
```

AST · строки 37–63

```
39 Объявляет — const char* reason = ::ERR_reason_error_string(value);
40 Если (reason)
42   Объявляет — const char* lib = ::ERR_lib_error_string(value);
43   Ветка препроцессора — #if (OPENSSL_VERSION_NUMBER < 0x30000000L)
44     Объявляет — const char* func = ::ERR_func_error_string(value);
45     Ветка препроцессора — #else // (OPENSSL_VERSION_NUMBER < 0x30000000L)
46       Объявляет — const char* func = 0;
48   Объявляет — std::string result(reason);
49   Если (lib || func)
51     Обновляет result операцией += с " ("
52     Если (lib)
53       Обновляет result операцией += с lib
54     Если (lib && func)
55       Обновляет result операцией += с ", "
56     Если (func)
57       Обновляет result операцией += с func
58     Обновляет result операцией += с ")"
60   Возвращает result
62 Возвращает "asio.ssl error"
```

<a id="sym-1619159"></a>

## boost::asio::error::get_ssl_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/error.ipp, строка 68 · function

```
const boost::system::error_category & boost::asio::error::get_ssl_category()
```

Границы Ctags · строки 68–72

```
70 Объявляет — static detail::ssl_category instance;
71 Возвращает instance
```

<a id="sym-1619160"></a>

## boost::asio::ssl::error::get_stream_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/error.ipp, строка 80 · function

```
const boost::system::error_category & boost::asio::ssl::error::get_stream_category()
```

Возвращает результат boost::asio::error::get_ssl_category без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–83

```
82 Возвращает boost::asio::error::get_ssl_category()
```

<a id="sym-1619161"></a>

## boost::asio::ssl::host_name_verification::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/impl/host_name_verification.ipp, строка 32 · function

```
bool boost::asio::ssl::host_name_verification::operator ()(bool preverified,verify_context & ctx) const
```

AST · строки 32–67

```
35 Объявляет — using namespace std;
38 Если (!preverified)
39   Возвращает false
42 Объявляет — int depth = X509_STORE_CTX_get_error_depth(ctx.native_handle());
43 Если (depth > 0)
44   Возвращает true
48 Объявляет — boost::system::error_code ec;
49 Объявляет — ip::address address = ip::make_address(host_, ec);
50 Объявляет — const bool is_address = !ec;
51 Операция — (void)address
53 Объявляет — X509* cert = X509_STORE_CTX_get_current_cert(ctx.native_handle());
55 Если (is_address)
57   Возвращает X509_check_ip_asc(cert, host_.c_str(), 0) == 1
59 Иначе
61   Объявляет — char* peername = 0;
62   Объявляет — const int result = X509_check_host(cert, host_.c_str(), host_.size(), 0, &peername);
64   Вызывает OPENSSL_free(peername)
65   Возвращает result == 1
```

<a id="sym-1619162"></a>

## boost::asio::ssl::stream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 106 · function

```
boost::asio::ssl::stream::stream(Arg && arg,context & ctx)
```

AST · строки 106–110

```
107 Инициализирует — : next_layer_(static_cast<Arg&&>(arg)), core_(ctx.native_handle(), next_layer_.lowest_layer().get_executor())
109 Пустое тело функции.
```

<a id="sym-1619163"></a>

## boost::asio::ssl::stream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 123 · function

```
boost::asio::ssl::stream::stream(Arg && arg,native_handle_type handle)
```

AST · строки 123–127

```
124 Инициализирует — : next_layer_(static_cast<Arg&&>(arg)), core_(handle, next_layer_.lowest_layer().get_executor())
126 Пустое тело функции.
```

<a id="sym-1619164"></a>

## boost::asio::ssl::stream::stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 136 · function

```
boost::asio::ssl::stream::stream(stream && other)
```

AST · строки 136–140

```
137 Инициализирует — : next_layer_(static_cast<Stream&&>(other.next_layer_)), core_(static_cast<detail::stream_core&&>(other.core_))
139 Пустое тело функции.
```

<a id="sym-1619165"></a>

## boost::asio::ssl::stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 149 · function

```
stream & boost::asio::ssl::stream::operator =(stream && other)
```

Границы Ctags · строки 149–157

```
151 Если (this != &other)
153   Записывает в next_layer_ значение static_cast<Stream&&>(other.next_layer_)
154   Записывает в core_ значение static_cast<detail::stream_core&&>(other.core_)
156 Возвращает *this
```

<a id="sym-1619166"></a>

## boost::asio::ssl::stream::~stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 164 · function

```
boost::asio::ssl::stream::~stream()
```

AST · строки 164–166

```
165 Пустое тело функции.
```

<a id="sym-1619167"></a>

## boost::asio::ssl::stream::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 175 · function

```
executor_type boost::asio::ssl::stream::get_executor()
```

AST · строки 175–178

```
177 Возвращает next_layer_.lowest_layer().get_executor()
```

<a id="sym-1619168"></a>

## boost::asio::ssl::stream::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 204 · function

```
native_handle_type boost::asio::ssl::stream::native_handle()
```

Возвращает результат core_.engine_.native_handle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает core_.engine_.native_handle()
```

<a id="sym-1619169"></a>

## boost::asio::ssl::stream::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 217 · function

```
const next_layer_type & boost::asio::ssl::stream::next_layer() const
```

Границы Ctags · строки 217–220

```
219 Возвращает next_layer_
```

<a id="sym-1619170"></a>

## boost::asio::ssl::stream::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 230 · function

```
next_layer_type & boost::asio::ssl::stream::next_layer()
```

Границы Ctags · строки 230–233

```
232 Возвращает next_layer_
```

<a id="sym-1619171"></a>

## boost::asio::ssl::stream::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 243 · function

```
lowest_layer_type & boost::asio::ssl::stream::lowest_layer()
```

Возвращает результат next_layer_.lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 243–246

```
245 Возвращает next_layer_.lowest_layer()
```

<a id="sym-1619172"></a>

## boost::asio::ssl::stream::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 256 · function

```
const lowest_layer_type & boost::asio::ssl::stream::lowest_layer() const
```

Возвращает результат next_layer_.lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 256–259

```
258 Возвращает next_layer_.lowest_layer()
```

<a id="sym-1619173"></a>

## boost::asio::ssl::stream::set_verify_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 273 · function

```
void boost::asio::ssl::stream::set_verify_mode(verify_mode v)
```

AST · строки 273–278

```
275 Объявляет — boost::system::error_code ec;
276 Вызывает set_verify_mode(v, ec)
277 Вызывает boost::asio::detail::throw_error(ec, "set_verify_mode")
```

<a id="sym-1619174"></a>

## boost::asio::ssl::stream::set_verify_mode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 292 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::stream::set_verify_mode(verify_mode v,boost::system::error_code & ec)
```

AST · строки 292–297

```
295 Вызывает core_.engine_.set_verify_mode(v, ec)
296 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619175"></a>

## boost::asio::ssl::stream::set_verify_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 311 · function

```
void boost::asio::ssl::stream::set_verify_depth(int depth)
```

AST · строки 311–316

```
313 Объявляет — boost::system::error_code ec;
314 Вызывает set_verify_depth(depth, ec)
315 Вызывает boost::asio::detail::throw_error(ec, "set_verify_depth")
```

<a id="sym-1619176"></a>

## boost::asio::ssl::stream::set_verify_depth

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 330 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::stream::set_verify_depth(int depth,boost::system::error_code & ec)
```

AST · строки 330–335

```
333 Вызывает core_.engine_.set_verify_depth(depth, ec)
334 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619177"></a>

## boost::asio::ssl::stream::set_verify_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 356 · function

```
void boost::asio::ssl::stream::set_verify_callback(VerifyCallback callback)
```

AST · строки 356–361

```
358 Объявляет — boost::system::error_code ec;
359 Вызывает this->set_verify_callback(callback, ec)
360 Вызывает boost::asio::detail::throw_error(ec, "set_verify_callback")
```

<a id="sym-1619178"></a>

## boost::asio::ssl::stream::set_verify_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 382 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::stream::set_verify_callback(VerifyCallback callback,boost::system::error_code & ec)
```

AST · строки 382–388

```
385 Вызывает core_.engine_.set_verify_callback( new detail::verify_callback<VerifyCallback>(callback), ec)
387 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619179"></a>

## boost::asio::ssl::stream::handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 400 · function

```
void boost::asio::ssl::stream::handshake(handshake_type type)
```

AST · строки 400–405

```
402 Объявляет — boost::system::error_code ec;
403 Вызывает handshake(type, ec)
404 Вызывает boost::asio::detail::throw_error(ec, "handshake")
```

<a id="sym-1619180"></a>

## boost::asio::ssl::stream::handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 417 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::stream::handshake(handshake_type type,boost::system::error_code & ec)
```

AST · строки 417–422

```
420 Вызывает detail::io(next_layer_, core_, detail::handshake_op(type), ec)
421 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619181"></a>

## boost::asio::ssl::stream::handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 437 · function

```
void boost::asio::ssl::stream::handshake(handshake_type type,const ConstBufferSequence & buffers)
```

AST · строки 437–442

```
439 Объявляет — boost::system::error_code ec;
440 Вызывает handshake(type, buffers, ec)
441 Вызывает boost::asio::detail::throw_error(ec, "handshake")
```

<a id="sym-1619182"></a>

## boost::asio::ssl::stream::handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 457 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::stream::handshake(handshake_type type,const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 457–463

```
460 Вызывает detail::io(next_layer_, core_, detail::buffered_handshake_op<ConstBufferSequence>(type, buffers), ec)
462 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619183"></a>

## boost::asio::ssl::stream::async_handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 504 · function

```
decltype(async_initiate<HandshakeToken,void (boost::system::error_code)> (declval<initiate_async_handshake> (),token,type)) boost::asio::ssl::stream::async_handshake(handshake_type type,HandshakeToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 504–514

```
511 Возвращает async_initiate<HandshakeToken, void (boost::system::error_code)>( initiate_async_handshake(this), token, type)
```

<a id="sym-1619184"></a>

## boost::asio::ssl::stream::async_handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 562 · function

```
decltype(async_initiate<BufferedHandshakeToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_buffered_handshake> (),token,type,buffers)) boost::asio::ssl::stream::async_handshake(handshake_type type,const ConstBufferSequence & buffers,BufferedHandshakeToken && token=default_completion_token_t<executor_type> (),constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>=0)
```

AST · строки 562–576

```
573 Возвращает async_initiate<BufferedHandshakeToken, void (boost::system::error_code, std::size_t)>( initiate_async_buffered_handshake(this), token, type, buffers)
```

<a id="sym-1619185"></a>

## boost::asio::ssl::stream::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 585 · function

```
void boost::asio::ssl::stream::shutdown()
```

AST · строки 585–590

```
587 Объявляет — boost::system::error_code ec;
588 Вызывает shutdown(ec)
589 Вызывает boost::asio::detail::throw_error(ec, "shutdown")
```

<a id="sym-1619186"></a>

## boost::asio::ssl::stream::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 599 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::ssl::stream::shutdown(boost::system::error_code & ec)
```

AST · строки 599–603

```
601 Вызывает detail::io(next_layer_, core_, detail::shutdown_op(), ec)
602 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619187"></a>

## boost::asio::ssl::stream::async_shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 642 · function

```
decltype(async_initiate<ShutdownToken,void (boost::system::error_code)> (declval<initiate_async_shutdown> (),token)) boost::asio::ssl::stream::async_shutdown(ShutdownToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 642–652

```
649 Возвращает async_initiate<ShutdownToken, void (boost::system::error_code)>( initiate_async_shutdown(this), token)
```

<a id="sym-1619188"></a>

## boost::asio::ssl::stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 671 · function

```
std::size_t boost::asio::ssl::stream::write_some(const ConstBufferSequence & buffers)
```

AST · строки 671–677

```
673 Объявляет — boost::system::error_code ec;
674 Объявляет — std::size_t n = write_some(buffers, ec);
675 Вызывает boost::asio::detail::throw_error(ec, "write_some")
676 Возвращает n
```

<a id="sym-1619189"></a>

## boost::asio::ssl::stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 696 · function

```
std::size_t boost::asio::ssl::stream::write_some(const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 696–701

```
699 Возвращает detail::io(next_layer_, core_, detail::write_op<ConstBufferSequence>(buffers), ec)
```

<a id="sym-1619190"></a>

## boost::asio::ssl::stream::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 750 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_write_some> (),token,buffers)) boost::asio::ssl::stream::async_write_some(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 750–760

```
757 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( initiate_async_write_some(this), token, buffers)
```

<a id="sym-1619191"></a>

## boost::asio::ssl::stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 779 · function

```
std::size_t boost::asio::ssl::stream::read_some(const MutableBufferSequence & buffers)
```

AST · строки 779–785

```
781 Объявляет — boost::system::error_code ec;
782 Объявляет — std::size_t n = read_some(buffers, ec);
783 Вызывает boost::asio::detail::throw_error(ec, "read_some")
784 Возвращает n
```

<a id="sym-1619192"></a>

## boost::asio::ssl::stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 804 · function

```
std::size_t boost::asio::ssl::stream::read_some(const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 804–809

```
807 Возвращает detail::io(next_layer_, core_, detail::read_op<MutableBufferSequence>(buffers), ec)
```

<a id="sym-1619193"></a>

## boost::asio::ssl::stream::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 858 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_read_some> (),token,buffers)) boost::asio::ssl::stream::async_read_some(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 858–868

```
865 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( initiate_async_read_some(this), token, buffers)
```

<a id="sym-1619194"></a>

## boost::asio::ssl::stream::initiate_async_handshake::initiate_async_handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 876 · function

```
boost::asio::ssl::stream::initiate_async_handshake::initiate_async_handshake(stream * self)
```

AST · строки 876–879

```
877 Инициализирует — : self_(self)
878 Пустое тело функции.
```

<a id="sym-1619195"></a>

## boost::asio::ssl::stream::initiate_async_handshake::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 881 · function

```
executor_type boost::asio::ssl::stream::initiate_async_handshake::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–884

```
883 Возвращает self_->get_executor()
```

<a id="sym-1619196"></a>

## boost::asio::ssl::stream::initiate_async_handshake::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 887 · function

```
void boost::asio::ssl::stream::initiate_async_handshake::operator ()(HandshakeHandler && handler,handshake_type type) const
```

AST с фрагментами · строки 887–897

```
892 Вызывает BOOST_ASIO_HANDSHAKE_HANDLER_CHECK(HandshakeHandler, handler)
892 Операция — type_check
894 Объявляет — boost::asio::detail::non_const_lvalue<HandshakeHandler> handler2(handler);
895 Вызывает detail::async_io(self_->next_layer_, self_->core_, detail::handshake_op(type), handler2.value)
```

<a id="sym-1619197"></a>

## boost::asio::ssl::stream::initiate_async_buffered_handshake::initiate_async_buffered_handshake

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 908 · function

```
boost::asio::ssl::stream::initiate_async_buffered_handshake::initiate_async_buffered_handshake(stream * self)
```

AST · строки 908–911

```
909 Инициализирует — : self_(self)
910 Пустое тело функции.
```

<a id="sym-1619198"></a>

## boost::asio::ssl::stream::initiate_async_buffered_handshake::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 913 · function

```
executor_type boost::asio::ssl::stream::initiate_async_buffered_handshake::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 913–916

```
915 Возвращает self_->get_executor()
```

<a id="sym-1619199"></a>

## boost::asio::ssl::stream::initiate_async_buffered_handshake::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 919 · function

```
void boost::asio::ssl::stream::initiate_async_buffered_handshake::operator ()(BufferedHandshakeHandler && handler,handshake_type type,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 919–933

```
925 Вызывает BOOST_ASIO_BUFFERED_HANDSHAKE_HANDLER_CHECK( BufferedHandshakeHandler, handler)
926 Операция — type_check
928 Объявляет — boost::asio::detail::non_const_lvalue< BufferedHandshakeHandler> handler2(handler);
930 Вызывает detail::async_io(self_->next_layer_, self_->core_, detail::buffered_handshake_op<ConstBufferSequence>(type, buffers), handler2.value)
```

<a id="sym-1619200"></a>

## boost::asio::ssl::stream::initiate_async_shutdown::initiate_async_shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 944 · function

```
boost::asio::ssl::stream::initiate_async_shutdown::initiate_async_shutdown(stream * self)
```

AST · строки 944–947

```
945 Инициализирует — : self_(self)
946 Пустое тело функции.
```

<a id="sym-1619201"></a>

## boost::asio::ssl::stream::initiate_async_shutdown::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 949 · function

```
executor_type boost::asio::ssl::stream::initiate_async_shutdown::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 949–952

```
951 Возвращает self_->get_executor()
```

<a id="sym-1619202"></a>

## boost::asio::ssl::stream::initiate_async_shutdown::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 955 · function

```
void boost::asio::ssl::stream::initiate_async_shutdown::operator ()(ShutdownHandler && handler) const
```

AST с фрагментами · строки 955–964

```
959 Вызывает BOOST_ASIO_HANDSHAKE_HANDLER_CHECK(ShutdownHandler, handler)
959 Операция — type_check
961 Объявляет — boost::asio::detail::non_const_lvalue<ShutdownHandler> handler2(handler);
962 Вызывает detail::async_io(self_->next_layer_, self_->core_, detail::shutdown_op(), handler2.value)
```

<a id="sym-1619203"></a>

## boost::asio::ssl::stream::initiate_async_write_some::initiate_async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 975 · function

```
boost::asio::ssl::stream::initiate_async_write_some::initiate_async_write_some(stream * self)
```

AST · строки 975–978

```
976 Инициализирует — : self_(self)
977 Пустое тело функции.
```

<a id="sym-1619204"></a>

## boost::asio::ssl::stream::initiate_async_write_some::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 980 · function

```
executor_type boost::asio::ssl::stream::initiate_async_write_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 980–983

```
982 Возвращает self_->get_executor()
```

<a id="sym-1619205"></a>

## boost::asio::ssl::stream::initiate_async_write_some::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 986 · function

```
void boost::asio::ssl::stream::initiate_async_write_some::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 986–996

```
991 Вызывает BOOST_ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
991 Операция — type_check
993 Объявляет — boost::asio::detail::non_const_lvalue<WriteHandler> handler2(handler);
994 Вызывает detail::async_io(self_->next_layer_, self_->core_, detail::write_op<ConstBufferSequence>(buffers), handler2.value)
```

<a id="sym-1619206"></a>

## boost::asio::ssl::stream::initiate_async_read_some::initiate_async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 1007 · function

```
boost::asio::ssl::stream::initiate_async_read_some::initiate_async_read_some(stream * self)
```

AST · строки 1007–1010

```
1008 Инициализирует — : self_(self)
1009 Пустое тело функции.
```

<a id="sym-1619207"></a>

## boost::asio::ssl::stream::initiate_async_read_some::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 1012 · function

```
executor_type boost::asio::ssl::stream::initiate_async_read_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1012–1015

```
1014 Возвращает self_->get_executor()
```

<a id="sym-1619208"></a>

## boost::asio::ssl::stream::initiate_async_read_some::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream.hpp, строка 1018 · function

```
void boost::asio::ssl::stream::initiate_async_read_some::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers) const
```

AST с фрагментами · строки 1018–1028

```
1023 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
1023 Операция — type_check
1025 Объявляет — boost::asio::detail::non_const_lvalue<ReadHandler> handler2(handler);
1026 Вызывает detail::async_io(self_->next_layer_, self_->core_, detail::read_op<MutableBufferSequence>(buffers), handler2.value)
```

<a id="sym-1619209"></a>

## boost::asio::ssl::stream_base::~stream_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/stream_base.hpp, строка 43 · function

```
boost::asio::ssl::stream_base::~stream_base()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1619210"></a>

## boost::asio::ssl::verify_context::verify_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/verify_context.hpp, строка 42 · function

```
boost::asio::ssl::verify_context::verify_context(native_handle_type handle)
```

AST · строки 42–45

```
43 Инициализирует — : handle_(handle)
44 Пустое тело функции.
```

<a id="sym-1619211"></a>

## boost::asio::ssl::verify_context::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/ssl/verify_context.hpp, строка 53 · function

```
native_handle_type boost::asio::ssl::verify_context::native_handle()
```

AST · строки 53–56

```
55 Возвращает handle_
```

<a id="sym-1619212"></a>

## boost::asio::strand::strand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 43 · function

```
boost::asio::strand::strand()
```

AST · строки 43–47

```
44 Инициализирует — : executor_(), impl_(strand::create_implementation(executor_))
46 Пустое тело функции.
```

<a id="sym-1619213"></a>

## boost::asio::strand::strand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 51 · function

```
boost::asio::strand::strand(const Executor1 & e,constraint_t<conditional_t<!is_same<Executor1,strand>::value,is_convertible<Executor1,Executor>,false_type>::value>=0)
```

AST · строки 51–62

```
59 Инициализирует — : executor_(e), impl_(strand::create_implementation(executor_))
61 Пустое тело функции.
```

<a id="sym-1619214"></a>

## boost::asio::strand::strand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 65 · function

```
boost::asio::strand::strand(const strand & other)
```

AST · строки 65–69

```
66 Инициализирует — : executor_(other.executor_), impl_(other.impl_)
68 Пустое тело функции.
```

<a id="sym-1619215"></a>

## boost::asio::strand::strand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 77 · function

```
boost::asio::strand::strand(const strand<OtherExecutor> & other)
```

AST · строки 77–82

```
79 Инициализирует — : executor_(other.executor_), impl_(other.impl_)
81 Пустое тело функции.
```

<a id="sym-1619216"></a>

## boost::asio::strand::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 85 · function

```
strand & boost::asio::strand::operator =(const strand & other)
```

Границы Ctags · строки 85–90

```
87 Записывает в executor_ значение other.executor_
88 Записывает в impl_ значение other.impl_
89 Возвращает *this
```

<a id="sym-1619217"></a>

## boost::asio::strand::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 98 · function

```
strand & boost::asio::strand::operator =(const strand<OtherExecutor> & other)
```

Границы Ctags · строки 98–104

```
101 Записывает в executor_ значение other.executor_
102 Записывает в impl_ значение other.impl_
103 Возвращает *this
```

<a id="sym-1619218"></a>

## boost::asio::strand::strand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 107 · function

```
boost::asio::strand::strand(strand && other)
```

AST · строки 107–111

```
108 Инициализирует — : executor_(static_cast<Executor&&>(other.executor_)), impl_(static_cast<implementation_type&&>(other.impl_))
110 Пустое тело функции.
```

<a id="sym-1619219"></a>

## boost::asio::strand::strand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 119 · function

```
boost::asio::strand::strand(strand<OtherExecutor> && other)
```

AST · строки 119–123

```
120 Инициализирует — : executor_(static_cast<OtherExecutor&&>(other.executor_)), impl_(static_cast<implementation_type&&>(other.impl_))
122 Пустое тело функции.
```

<a id="sym-1619220"></a>

## boost::asio::strand::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 126 · function

```
strand & boost::asio::strand::operator =(strand && other)
```

Границы Ctags · строки 126–131

```
128 Записывает в executor_ значение static_cast<Executor&&>(other.executor_)
129 Записывает в impl_ значение static_cast<implementation_type&&>(other.impl_)
130 Возвращает *this
```

<a id="sym-1619221"></a>

## boost::asio::strand::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 139 · function

```
strand & boost::asio::strand::operator =(strand<OtherExecutor> && other)
```

Границы Ctags · строки 139–144

```
141 Записывает в executor_ значение static_cast<OtherExecutor&&>(other.executor_)
142 Записывает в impl_ значение static_cast<implementation_type&&>(other.impl_)
143 Возвращает *this
```

<a id="sym-1619222"></a>

## boost::asio::strand::~strand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 147 · function

```
boost::asio::strand::~strand()
```

AST · строки 147–149

```
148 Пустое тело функции.
```

<a id="sym-1619223"></a>

## boost::asio::strand::get_inner_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 152 · function

```
inner_executor_type boost::asio::strand::get_inner_executor() const
```

AST · строки 152–155

```
154 Возвращает executor_
```

<a id="sym-1619224"></a>

## boost::asio::strand::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 176 · function

```
boost::asio::strand::query(const Property & p) const
```

AST · строки 176–181

```
179 Возвращает this->query_helper( is_convertible<Property, execution::blocking_t>(), p)
```

<a id="sym-1619225"></a>

## boost::asio::strand::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 198 · function

```
boost::asio::strand::require(const Property & p) const
```

AST · строки 198–203

```
201 Возвращает strand<decay_t<require_result_t<const Executor&, Property>>>( boost::asio::require(executor_, p), impl_)
```

<a id="sym-1619226"></a>

## boost::asio::strand::prefer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 220 · function

```
boost::asio::strand::prefer(const Property & p) const
```

AST · строки 220–225

```
223 Возвращает strand<decay_t<prefer_result_t<const Executor&, Property>>>( boost::asio::prefer(executor_, p), impl_)
```

<a id="sym-1619227"></a>

## boost::asio::strand::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 229 · function

```
execution_context & boost::asio::strand::context() const
```

Возвращает результат executor_.context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 229–232

```
231 Возвращает executor_.context()
```

<a id="sym-1619228"></a>

## boost::asio::strand::on_work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 238 · function

```
void boost::asio::strand::on_work_started() const
```

Передаёт управление executor_.on_work_started без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает executor_.on_work_started()
```

<a id="sym-1619229"></a>

## boost::asio::strand::on_work_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 247 · function

```
void boost::asio::strand::on_work_finished() const
```

Передаёт управление executor_.on_work_finished без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает executor_.on_work_finished()
```

<a id="sym-1619230"></a>

## boost::asio::strand::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 267 · function

```
constraint_t<traits::execute_member<const Executor &,Function>::is_valid,void> boost::asio::strand::execute(Function && f) const
```

AST · строки 267–271

```
269 Вызывает detail::strand_executor_service::execute(impl_, executor_, static_cast<Function&&>(f))
```

<a id="sym-1619231"></a>

## boost::asio::strand::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 290 · function

```
void boost::asio::strand::dispatch(Function && f,const Allocator & a) const
```

AST · строки 290–294

```
292 Вызывает detail::strand_executor_service::dispatch(impl_, executor_, static_cast<Function&&>(f), a)
```

<a id="sym-1619232"></a>

## boost::asio::strand::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 310 · function

```
void boost::asio::strand::post(Function && f,const Allocator & a) const
```

AST · строки 310–314

```
312 Вызывает detail::strand_executor_service::post(impl_, executor_, static_cast<Function&&>(f), a)
```

<a id="sym-1619233"></a>

## boost::asio::strand::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 330 · function

```
void boost::asio::strand::defer(Function && f,const Allocator & a) const
```

AST · строки 330–334

```
332 Вызывает detail::strand_executor_service::defer(impl_, executor_, static_cast<Function&&>(f), a)
```

<a id="sym-1619234"></a>

## boost::asio::strand::running_in_this_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 343 · function

```
bool boost::asio::strand::running_in_this_thread() const
```

Возвращает результат detail::strand_executor_service::running_in_this_thread с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает detail::strand_executor_service::running_in_this_thread(impl_)
```

<a id="sym-1619235"></a>

## boost::asio::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 353 · function

```
bool boost::asio::operator ==(const strand & a,const strand & b)
```

Результат определяет оператор == для левого операнда a.impl_ и правого операнда b.impl_.

AST · строки 353–356

```
355 Возвращает a.impl_ == b.impl_
```

<a id="sym-1619236"></a>

## boost::asio::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 363 · function

```
bool boost::asio::operator !=(const strand & a,const strand & b)
```

Результат определяет оператор != для левого операнда a.impl_ и правого операнда b.impl_.

AST · строки 363–366

```
365 Возвращает a.impl_ != b.impl_
```

<a id="sym-1619237"></a>

## boost::asio::strand::create_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 375 · function

```
implementation_type boost::asio::strand::create_implementation(const InnerExecutor & ex,constraint_t<can_query<InnerExecutor,execution::context_t>::value>=0)
```

AST · строки 375–382

```
380 Возвращает use_service<detail::strand_executor_service>( boost::asio::query(ex, execution::context)).create_implementation()
```

<a id="sym-1619238"></a>

## boost::asio::strand::create_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 385 · function

```
implementation_type boost::asio::strand::create_implementation(const InnerExecutor & ex,constraint_t<!can_query<InnerExecutor,execution::context_t>::value>=0)
```

AST · строки 385–392

```
390 Возвращает use_service<detail::strand_executor_service>( ex.context()).create_implementation()
```

<a id="sym-1619239"></a>

## boost::asio::strand::strand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 394 · function

```
boost::asio::strand::strand(const Executor & ex,const implementation_type & impl)
```

AST · строки 394–398

```
395 Инициализирует — : executor_(ex), impl_(impl)
397 Пустое тело функции.
```

<a id="sym-1619240"></a>

## boost::asio::strand::query_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 401 · function

```
query_result_t<const Executor &,Property> boost::asio::strand::query_helper(false_type,const Property & property) const
```

Возвращает результат boost::asio::query с аргументами executor_, property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–405

```
404 Возвращает boost::asio::query(executor_, property)
```

<a id="sym-1619241"></a>

## boost::asio::strand::query_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 408 · function

```
execution::blocking_t boost::asio::strand::query_helper(true_type,const Property & property) const
```

AST · строки 408–413

```
410 Объявляет — execution::blocking_t result = boost::asio::query(executor_, property);
411 Возвращает result == execution::blocking.always ? execution::blocking.possibly : result
```

<a id="sym-1619242"></a>

## boost::asio::make_strand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 433 · function

```
strand<Executor> boost::asio::make_strand(const Executor & ex,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 433–439

```
438 Возвращает strand<Executor>(ex)
```

<a id="sym-1619243"></a>

## boost::asio::make_strand

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/strand.hpp, строка 450 · function

```
strand<typename ExecutionContext::executor_type> boost::asio::make_strand(ExecutionContext & ctx,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 450–456

```
455 Возвращает strand<typename ExecutionContext::executor_type>(ctx.get_executor())
```

<a id="sym-1619244"></a>

## boost::asio::system_context::~system_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_context.hpp, строка 44 · prototype

```
BOOST_ASIO_DECL boost::asio::system_context::~system_context()
```

Комментарий исходника

```
Destructor shuts down all threads in the system thread pool.
```

<a id="sym-1619245"></a>

## boost::asio::system_context::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_context.hpp, строка 47 · prototype

```
executor_type boost::asio::system_context::get_executor()
```

[Разбор связанной реализации](symbols-1618.md#sym-1617792)

Комментарий исходника

```
Obtain an executor for the context.
```

<a id="sym-1619246"></a>

## boost::asio::system_context::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_context.hpp, строка 50 · prototype

```
BOOST_ASIO_DECL void boost::asio::system_context::stop()
```

Комментарий исходника

```
Signal all threads in the system thread pool to stop.
```

<a id="sym-1619247"></a>

## boost::asio::system_context::stopped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_context.hpp, строка 53 · prototype

```
BOOST_ASIO_DECL bool boost::asio::system_context::stopped() const
```

Комментарий исходника

```
Determine whether the system thread pool has been stopped.
```

<a id="sym-1619248"></a>

## boost::asio::system_context::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_context.hpp, строка 56 · prototype

```
BOOST_ASIO_DECL void boost::asio::system_context::join()
```

Комментарий исходника

```
Join all threads in the system thread pool.
```

<a id="sym-1619249"></a>

## boost::asio::system_context::system_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_context.hpp, строка 62 · prototype

```
BOOST_ASIO_DECL boost::asio::system_context::system_context()
```

Комментарий исходника

```
Constructor creates all threads in the system thread pool.
```

<a id="sym-1619250"></a>

## boost::asio::system_context::add_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_context.hpp, строка 70 · prototype

```
BOOST_ASIO_DECL detail::scheduler & boost::asio::system_context::add_scheduler(detail::scheduler * s)
```

Комментарий исходника

```
Helper function to create the underlying scheduler.
```

<a id="sym-1619251"></a>

## boost::asio::basic_system_executor::basic_system_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 43 · function

```
boost::asio::basic_system_executor::basic_system_executor()
```

AST · строки 43–46

```
44 Инициализирует — : allocator_(Allocator())
45 Пустое тело функции.
```

<a id="sym-1619252"></a>

## boost::asio::basic_system_executor::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 66 · function

```
basic_system_executor<execution::blocking_t::possibly_t,Relationship,Allocator> boost::asio::basic_system_executor::require(execution::blocking_t::possibly_t) const
```

AST · строки 66–70

```
68 Возвращает basic_system_executor<execution::blocking_t::possibly_t, Relationship, Allocator>(allocator_)
```

<a id="sym-1619253"></a>

## boost::asio::basic_system_executor::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 84 · function

```
basic_system_executor<execution::blocking_t::always_t,Relationship,Allocator> boost::asio::basic_system_executor::require(execution::blocking_t::always_t) const
```

AST · строки 84–88

```
86 Возвращает basic_system_executor<execution::blocking_t::always_t, Relationship, Allocator>(allocator_)
```

<a id="sym-1619254"></a>

## boost::asio::basic_system_executor::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 102 · function

```
basic_system_executor<execution::blocking_t::never_t,Relationship,Allocator> boost::asio::basic_system_executor::require(execution::blocking_t::never_t) const
```

AST · строки 102–106

```
104 Возвращает basic_system_executor<execution::blocking_t::never_t, Relationship, Allocator>(allocator_)
```

<a id="sym-1619255"></a>

## boost::asio::basic_system_executor::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 120 · function

```
basic_system_executor<Blocking,execution::relationship_t::continuation_t,Allocator> boost::asio::basic_system_executor::require(execution::relationship_t::continuation_t) const
```

AST · строки 120–124

```
122 Возвращает basic_system_executor<Blocking, execution::relationship_t::continuation_t, Allocator>(allocator_)
```

<a id="sym-1619256"></a>

## boost::asio::basic_system_executor::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 138 · function

```
basic_system_executor<Blocking,execution::relationship_t::fork_t,Allocator> boost::asio::basic_system_executor::require(execution::relationship_t::fork_t) const
```

AST · строки 138–142

```
140 Возвращает basic_system_executor<Blocking, execution::relationship_t::fork_t, Allocator>(allocator_)
```

<a id="sym-1619257"></a>

## boost::asio::basic_system_executor::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 156 · function

```
basic_system_executor<Blocking,Relationship,OtherAllocator> boost::asio::basic_system_executor::require(execution::allocator_t<OtherAllocator> a) const
```

AST · строки 156–160

```
158 Возвращает basic_system_executor<Blocking, Relationship, OtherAllocator>(a.value())
```

<a id="sym-1619258"></a>

## boost::asio::basic_system_executor::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 173 · function

```
basic_system_executor<Blocking,Relationship,std::allocator<void>> boost::asio::basic_system_executor::require(execution::allocator_t<void>) const
```

AST · строки 173–177

```
175 Возвращает basic_system_executor<Blocking, Relationship, std::allocator<void>>()
```

<a id="sym-1619259"></a>

## boost::asio::basic_system_executor::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 199 · function

```
execution::mapping_t boost::asio::basic_system_executor::query(execution::mapping_t)
```

AST · строки 199–203

```
202 Возвращает execution::mapping.thread
```

<a id="sym-1619260"></a>

## boost::asio::basic_system_executor::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 215 · prototype

```
system_context & boost::asio::basic_system_executor::query(execution::context_t)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617800)

Комментарий исходника

```
Do not call this function directly. It is intended for use with the
boost::asio::query customisation point.

For example:
@code boost::asio::system_executor ex;
boost::asio::system_context& pool = boost::asio::query(
    ex, boost::asio::execution::context); @endcode
```

<a id="sym-1619261"></a>

## boost::asio::basic_system_executor::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 228 · function

```
execution::blocking_t boost::asio::basic_system_executor::query(execution::blocking_t)
```

Возвращает результат Blocking без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–232

```
231 Возвращает Blocking()
```

<a id="sym-1619262"></a>

## boost::asio::basic_system_executor::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 245 · function

```
execution::relationship_t boost::asio::basic_system_executor::query(execution::relationship_t)
```

Возвращает результат Relationship без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–249

```
248 Возвращает Relationship()
```

<a id="sym-1619263"></a>

## boost::asio::basic_system_executor::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 262 · function

```
Allocator boost::asio::basic_system_executor::query(execution::allocator_t<OtherAllocator>) const
```

AST · строки 262–266

```
265 Возвращает allocator_
```

<a id="sym-1619264"></a>

## boost::asio::basic_system_executor::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 278 · function

```
Allocator boost::asio::basic_system_executor::query(execution::allocator_t<void>) const
```

AST · строки 278–282

```
281 Возвращает allocator_
```

<a id="sym-1619265"></a>

## boost::asio::basic_system_executor::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 295 · prototype

```
std::size_t boost::asio::basic_system_executor::query(execution::occupancy_t) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617801)

Комментарий исходника

```
Do not call this function directly. It is intended for use with the
boost::asio::query customisation point.

For example:
@code boost::asio::system_executor ex;
std::size_t occupancy = boost::asio::query(
    ex, boost::asio::execution::occupancy); @endcode
```

<a id="sym-1619266"></a>

## boost::asio::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 302 · function

```
bool boost::asio::operator ==(const basic_system_executor &,const basic_system_executor &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 302–306

```
305 Возвращает true
```

<a id="sym-1619267"></a>

## boost::asio::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 312 · function

```
bool boost::asio::operator !=(const basic_system_executor &,const basic_system_executor &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 312–316

```
315 Возвращает false
```

<a id="sym-1619268"></a>

## boost::asio::basic_system_executor::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 320 · function

```
void boost::asio::basic_system_executor::execute(Function && f) const
```

AST · строки 320–323

```
322 Вызывает this->do_execute(static_cast<Function&&>(f), Blocking())
```

<a id="sym-1619269"></a>

## boost::asio::basic_system_executor::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 328 · prototype

```
system_context & boost::asio::basic_system_executor::context() const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617805)

Комментарий исходника

```
Obtain the underlying execution context.
```

<a id="sym-1619270"></a>

## boost::asio::basic_system_executor::on_work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 334 · function

```
void boost::asio::basic_system_executor::on_work_started() const
```

AST · строки 334–336

```
335 Пустое тело функции.
```

<a id="sym-1619271"></a>

## boost::asio::basic_system_executor::on_work_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 342 · function

```
void boost::asio::basic_system_executor::on_work_finished() const
```

AST · строки 342–344

```
343 Пустое тело функции.
```

<a id="sym-1619272"></a>

## boost::asio::basic_system_executor::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 359 · prototype

```
void boost::asio::basic_system_executor::dispatch(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617806)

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

<a id="sym-1619273"></a>

## boost::asio::basic_system_executor::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 375 · prototype

```
void boost::asio::basic_system_executor::post(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617807)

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

<a id="sym-1619274"></a>

## boost::asio::basic_system_executor::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 391 · prototype

```
void boost::asio::basic_system_executor::defer(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617808)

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

<a id="sym-1619275"></a>

## boost::asio::basic_system_executor::basic_system_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 398 · function

```
boost::asio::basic_system_executor::basic_system_executor(const Allocator & a)
```

AST · строки 398–401

```
399 Инициализирует — : allocator_(a)
400 Пустое тело функции.
```

<a id="sym-1619276"></a>

## boost::asio::basic_system_executor::do_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 405 · prototype

```
void boost::asio::basic_system_executor::do_execute(Function && f,execution::blocking_t::possibly_t) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617802)

Комментарий исходника

```
Execution helper implementation for the possibly blocking property.
```

<a id="sym-1619277"></a>

## boost::asio::basic_system_executor::do_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 410 · prototype

```
void boost::asio::basic_system_executor::do_execute(Function && f,execution::blocking_t::always_t) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617803)

Комментарий исходника

```
Execution helper implementation for the always blocking property.
```

<a id="sym-1619278"></a>

## boost::asio::basic_system_executor::do_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 415 · prototype

```
void boost::asio::basic_system_executor::do_execute(Function && f,execution::blocking_t::never_t) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617804)

Комментарий исходника

```
Execution helper implementation for the never blocking property.
```

<a id="sym-1619279"></a>

## boost::asio::traits::query_static_constexpr_member::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/system_executor.hpp, строка 581 · function

```
result_type boost::asio::traits::query_static_constexpr_member::value()
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 581–584

```
583 Возвращает result_type()
```

<a id="sym-1619280"></a>

## boost::asio::this_coro::executor_t::executor_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 30 · function

```
boost::asio::this_coro::executor_t::executor_t()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1619281"></a>

## boost::asio::this_coro::cancellation_state_t::cancellation_state_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 41 · function

```
boost::asio::this_coro::cancellation_state_t::cancellation_state_t()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1619282"></a>

## boost::asio::this_coro::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 85 · prototype

```
BOOST_ASIO_NODISCARD unspecified boost::asio::this_coro::reset_cancellation_state()
```

Реализация для этой записи пока не установлена.

<a id="sym-1619283"></a>

## boost::asio::this_coro::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 110 · prototype

```
BOOST_ASIO_NODISCARD unspecified boost::asio::this_coro::reset_cancellation_state(Filter && filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619284"></a>

## boost::asio::this_coro::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 137 · prototype

```
BOOST_ASIO_NODISCARD unspecified boost::asio::this_coro::reset_cancellation_state(InFilter && in_filter,OutFilter && out_filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619285"></a>

## boost::asio::this_coro::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 154 · prototype

```
BOOST_ASIO_NODISCARD unspecified boost::asio::this_coro::throw_if_cancelled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1619286"></a>

## boost::asio::this_coro::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 168 · prototype

```
BOOST_ASIO_NODISCARD unspecified boost::asio::this_coro::throw_if_cancelled(bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619287"></a>

## boost::asio::this_coro::reset_cancellation_state_0_t::reset_cancellation_state_0_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 174 · function

```
boost::asio::this_coro::reset_cancellation_state_0_t::reset_cancellation_state_0_t()
```

AST · строки 174–176

```
175 Пустое тело функции.
```

<a id="sym-1619288"></a>

## boost::asio::this_coro::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 180 · function

```
BOOST_ASIO_NODISCARD reset_cancellation_state_0_t boost::asio::this_coro::reset_cancellation_state()
```

Возвращает результат reset_cancellation_state_0_t без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает reset_cancellation_state_0_t()
```

<a id="sym-1619289"></a>

## boost::asio::this_coro::reset_cancellation_state_1_t::reset_cancellation_state_1_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 189 · function

```
boost::asio::this_coro::reset_cancellation_state_1_t::reset_cancellation_state_1_t(F && filt)
```

AST · строки 189–193

```
191 Инициализирует — : filter(static_cast<F&&>(filt))
192 Пустое тело функции.
```

<a id="sym-1619290"></a>

## boost::asio::this_coro::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 201 · function

```
BOOST_ASIO_NODISCARD reset_cancellation_state_1_t<decay_t<Filter>> boost::asio::this_coro::reset_cancellation_state(Filter && filter)
```

AST · строки 201–205

```
203 Возвращает reset_cancellation_state_1_t<decay_t<Filter>>( static_cast<Filter&&>(filter))
```

<a id="sym-1619291"></a>

## boost::asio::this_coro::reset_cancellation_state_2_t::reset_cancellation_state_2_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 211 · function

```
boost::asio::this_coro::reset_cancellation_state_2_t::reset_cancellation_state_2_t(F1 && in_filt,F2 && out_filt)
```

AST · строки 211–216

```
213 Инициализирует — : in_filter(static_cast<F1&&>(in_filt)), out_filter(static_cast<F2&&>(out_filt))
215 Пустое тело функции.
```

<a id="sym-1619292"></a>

## boost::asio::this_coro::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 225 · function

```
BOOST_ASIO_NODISCARD reset_cancellation_state_2_t<decay_t<InFilter>,decay_t<OutFilter>> boost::asio::this_coro::reset_cancellation_state(InFilter && in_filter,OutFilter && out_filter)
```

AST · строки 225–230

```
227 Возвращает reset_cancellation_state_2_t<decay_t<InFilter>, decay_t<OutFilter>>( static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter))
```

<a id="sym-1619293"></a>

## boost::asio::this_coro::throw_if_cancelled_0_t::throw_if_cancelled_0_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 234 · function

```
boost::asio::this_coro::throw_if_cancelled_0_t::throw_if_cancelled_0_t()
```

AST · строки 234–236

```
235 Пустое тело функции.
```

<a id="sym-1619294"></a>

## boost::asio::this_coro::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 240 · function

```
BOOST_ASIO_NODISCARD throw_if_cancelled_0_t boost::asio::this_coro::throw_if_cancelled()
```

Возвращает результат throw_if_cancelled_0_t без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает throw_if_cancelled_0_t()
```

<a id="sym-1619295"></a>

## boost::asio::this_coro::throw_if_cancelled_1_t::throw_if_cancelled_1_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 247 · function

```
boost::asio::this_coro::throw_if_cancelled_1_t::throw_if_cancelled_1_t(bool val)
```

AST · строки 247–250

```
248 Инициализирует — : value(val)
249 Пустое тело функции.
```

<a id="sym-1619296"></a>

## boost::asio::this_coro::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/this_coro.hpp, строка 256 · function

```
BOOST_ASIO_NODISCARD throw_if_cancelled_1_t boost::asio::this_coro::throw_if_cancelled(bool value)
```

Возвращает результат throw_if_cancelled_1_t с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает throw_if_cancelled_1_t(value)
```

<a id="sym-1619297"></a>

## boost::asio::thread_pool::thread_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 101 · prototype

```
BOOST_ASIO_DECL boost::asio::thread_pool::thread_pool()
```

Комментарий исходника

```
Constructs a pool with an automatically determined number of threads.
```

<a id="sym-1619298"></a>

## boost::asio::thread_pool::thread_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 105 · prototype

```
BOOST_ASIO_DECL boost::asio::thread_pool::thread_pool(std::size_t num_threads)
```

Комментарий исходника

```
Constructs a pool with a specified number of threads.
```

<a id="sym-1619299"></a>

## boost::asio::thread_pool::thread_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 117 · prototype

```
BOOST_ASIO_DECL boost::asio::thread_pool::thread_pool(std::size_t num_threads,const execution_context::service_maker & initial_services)
```

Комментарий исходника

```
Construct with a service maker, to create an initial set of services that
will be installed into the execution context at construction time.

@param num_threads The number of threads required.

@param initial_services Used to create the initial services. The @c make
function will be called once at the end of execution_context construction.
```

<a id="sym-1619300"></a>

## boost::asio::thread_pool::~thread_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 124 · prototype

```
BOOST_ASIO_DECL boost::asio::thread_pool::~thread_pool()
```

Комментарий исходника

```
Automatically stops and joins the pool, if not explicitly done beforehand.
```

<a id="sym-1619301"></a>

## boost::asio::thread_pool::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 127 · prototype

```
executor_type boost::asio::thread_pool::get_executor()
```

[Разбор связанной реализации](symbols-1618.md#sym-1617809)

Комментарий исходника

```
Obtains the executor associated with the pool.
```

<a id="sym-1619302"></a>

## boost::asio::thread_pool::executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 130 · prototype

```
executor_type boost::asio::thread_pool::executor()
```

[Разбор связанной реализации](symbols-1618.md#sym-1617810)

Комментарий исходника

```
Obtains the executor associated with the pool.
```

<a id="sym-1619303"></a>

## boost::asio::thread_pool::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 137 · prototype

```
BOOST_ASIO_DECL void boost::asio::thread_pool::stop()
```

Комментарий исходника

```
This function stops the threads as soon as possible. As a result of calling
@c stop(), pending function objects may be never be invoked.
```

<a id="sym-1619304"></a>

## boost::asio::thread_pool::attach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 145 · prototype

```
BOOST_ASIO_DECL void boost::asio::thread_pool::attach()
```

Комментарий исходника

```
This function attaches the current thread to the pool so that it may be
used for executing submitted function objects. Blocks the calling thread
until the pool is stopped or joined and has no outstanding work.
```

<a id="sym-1619305"></a>

## boost::asio::thread_pool::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 153 · prototype

```
BOOST_ASIO_DECL void boost::asio::thread_pool::join()
```

Комментарий исходника

```
This function blocks until the threads in the pool have completed. If @c
stop() is not called prior to @c join(), the @c join() call will wait
until the pool has no more outstanding work.
```

<a id="sym-1619306"></a>

## boost::asio::thread_pool::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 163 · prototype

```
BOOST_ASIO_DECL void boost::asio::thread_pool::wait()
```

Комментарий исходника

```
This function blocks until the threads in the pool have completed. If @c
stop() is not called prior to @c wait(), the @c wait() call will wait
until the pool has no more outstanding work.

@note @c wait() is synonymous with @c join().
```

<a id="sym-1619307"></a>

## boost::asio::thread_pool::thread_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 166 · prototype

```
boost::asio::thread_pool::thread_pool(const thread_pool &)
```

Явное объявление · строки 166–166

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1619308"></a>

## boost::asio::thread_pool::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 167 · prototype

```
thread_pool & boost::asio::thread_pool::operator =(const thread_pool &)
```

Явное объявление · строки 167–167

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1619309"></a>

## boost::asio::thread_pool::add_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 172 · prototype

```
BOOST_ASIO_DECL detail::scheduler & boost::asio::thread_pool::add_scheduler(detail::scheduler * s)
```

Комментарий исходника

```
Helper function to create the underlying scheduler.
```

<a id="sym-1619310"></a>

## boost::asio::thread_pool::basic_executor_type::basic_executor_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 193 · function

```
boost::asio::thread_pool::basic_executor_type::basic_executor_type(const basic_executor_type & other)
```

AST · строки 193–201

```
194 Инициализирует — : pool_(other.pool_), allocator_(other.allocator_), bits_(other.bits_)
198 Если (Bits & outstanding_work_tracked)
199   Если (pool_)
200     Вызывает pool_->scheduler_.work_started()
```

<a id="sym-1619311"></a>

## boost::asio::thread_pool::basic_executor_type::basic_executor_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 204 · function

```
boost::asio::thread_pool::basic_executor_type::basic_executor_type(basic_executor_type && other)
```

AST · строки 204–211

```
205 Инициализирует — : pool_(other.pool_), allocator_(static_cast<Allocator&&>(other.allocator_)), bits_(other.bits_)
209 Если (Bits & outstanding_work_tracked)
210   Записывает в other.pool_ значение 0
```

<a id="sym-1619312"></a>

## boost::asio::thread_pool::basic_executor_type::~basic_executor_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 214 · function

```
boost::asio::thread_pool::basic_executor_type::~basic_executor_type()
```

AST · строки 214–219

```
216 Если (Bits & outstanding_work_tracked)
217   Если (pool_)
218     Вызывает pool_->scheduler_.work_finished()
```

<a id="sym-1619313"></a>

## boost::asio::thread_pool::basic_executor_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 222 · prototype

```
basic_executor_type & boost::asio::thread_pool::basic_executor_type::operator =(const basic_executor_type & other)
```

Комментарий исходника

```
Assignment operator.
```

<a id="sym-1619314"></a>

## boost::asio::thread_pool::basic_executor_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 225 · prototype

```
basic_executor_type & boost::asio::thread_pool::basic_executor_type::operator =(basic_executor_type && other)
```

Комментарий исходника

```
Move assignment operator.
```

<a id="sym-1619315"></a>

## boost::asio::thread_pool::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 245 · function

```
basic_executor_type<Allocator,BOOST_ASIO_UNSPECIFIED (Bits & ~blocking_mask)> boost::asio::thread_pool::basic_executor_type::require(execution::blocking_t::possibly_t) const
```

AST · строки 245–249

```
247 Возвращает basic_executor_type<Allocator, Bits & ~blocking_mask>( pool_, allocator_, bits_ & ~blocking_mask)
```

<a id="sym-1619316"></a>

## boost::asio::thread_pool::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 263 · function

```
basic_executor_type<Allocator,BOOST_ASIO_UNSPECIFIED ((Bits & ~blocking_mask)|blocking_always)> boost::asio::thread_pool::basic_executor_type::require(execution::blocking_t::always_t) const
```

AST · строки 263–268

```
265 Возвращает basic_executor_type<Allocator, BOOST_ASIO_UNSPECIFIED((Bits & ~blocking_mask) | blocking_always)>( pool_, allocator_, bits_ & ~blocking_mask)
```

<a id="sym-1619317"></a>

## boost::asio::thread_pool::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 282 · function

```
basic_executor_type<Allocator,BOOST_ASIO_UNSPECIFIED (Bits & ~blocking_mask)> boost::asio::thread_pool::basic_executor_type::require(execution::blocking_t::never_t) const
```

AST · строки 282–286

```
284 Возвращает basic_executor_type<Allocator, Bits & ~blocking_mask>( pool_, allocator_, (bits_ & ~blocking_mask) | blocking_never)
```

<a id="sym-1619318"></a>

## boost::asio::thread_pool::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 298 · function

```
basic_executor_type boost::asio::thread_pool::basic_executor_type::require(execution::relationship_t::fork_t) const
```

Возвращает результат basic_executor_type с аргументами pool_, allocator_, bits_ & ~relationship_continuation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–302

```
300 Возвращает basic_executor_type(pool_, allocator_, bits_ & ~relationship_continuation)
```

<a id="sym-1619319"></a>

## boost::asio::thread_pool::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 314 · function

```
basic_executor_type boost::asio::thread_pool::basic_executor_type::require(execution::relationship_t::continuation_t) const
```

Возвращает результат basic_executor_type с аргументами pool_, allocator_, bits_ | relationship_continuation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–319

```
317 Возвращает basic_executor_type(pool_, allocator_, bits_ | relationship_continuation)
```

<a id="sym-1619320"></a>

## boost::asio::thread_pool::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 333 · function

```
basic_executor_type<Allocator,BOOST_ASIO_UNSPECIFIED (Bits|outstanding_work_tracked)> boost::asio::thread_pool::basic_executor_type::require(execution::outstanding_work_t::tracked_t) const
```

AST · строки 333–337

```
335 Возвращает basic_executor_type<Allocator, Bits | outstanding_work_tracked>( pool_, allocator_, bits_)
```

<a id="sym-1619321"></a>

## boost::asio::thread_pool::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 351 · function

```
basic_executor_type<Allocator,BOOST_ASIO_UNSPECIFIED (Bits & ~outstanding_work_tracked)> boost::asio::thread_pool::basic_executor_type::require(execution::outstanding_work_t::untracked_t) const
```

AST · строки 351–355

```
353 Возвращает basic_executor_type<Allocator, Bits & ~outstanding_work_tracked>( pool_, allocator_, bits_)
```

<a id="sym-1619322"></a>

## boost::asio::thread_pool::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 369 · function

```
basic_executor_type<OtherAllocator,Bits> boost::asio::thread_pool::basic_executor_type::require(execution::allocator_t<OtherAllocator> a) const
```

AST · строки 369–373

```
371 Возвращает basic_executor_type<OtherAllocator, Bits>( pool_, a.value(), bits_)
```

<a id="sym-1619323"></a>

## boost::asio::thread_pool::basic_executor_type::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 386 · function

```
basic_executor_type<std::allocator<void>,Bits> boost::asio::thread_pool::basic_executor_type::require(execution::allocator_t<void>) const
```

AST · строки 386–390

```
388 Возвращает basic_executor_type<std::allocator<void>, Bits>( pool_, std::allocator<void>(), bits_)
```

<a id="sym-1619324"></a>

## boost::asio::thread_pool::basic_executor_type::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 410 · function

```
execution::mapping_t boost::asio::thread_pool::basic_executor_type::query(execution::mapping_t)
```

AST · строки 410–413

```
412 Возвращает execution::mapping.thread
```

<a id="sym-1619325"></a>

## boost::asio::thread_pool::basic_executor_type::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 425 · function

```
thread_pool & boost::asio::thread_pool::basic_executor_type::query(execution::context_t) const
```

Границы Ctags · строки 425–428

```
427 Возвращает *pool_
```

<a id="sym-1619326"></a>

## boost::asio::thread_pool::basic_executor_type::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 441 · function

```
execution::blocking_t boost::asio::thread_pool::basic_executor_type::query(execution::blocking_t) const
```

AST · строки 441–448

```
443 Возвращает (bits_ & blocking_never) ? execution::blocking_t(execution::blocking.never) : ((Bits & blocking_always) ? execution::blocking_t(execution::blocking.always) : execution::blocking_t(execution::blocking.possibly))
```

<a id="sym-1619327"></a>

## boost::asio::thread_pool::basic_executor_type::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 461 · function

```
execution::relationship_t boost::asio::thread_pool::basic_executor_type::query(execution::relationship_t) const
```

AST · строки 461–467

```
464 Возвращает (bits_ & relationship_continuation) ? execution::relationship_t(execution::relationship.continuation) : execution::relationship_t(execution::relationship.fork)
```

<a id="sym-1619328"></a>

## boost::asio::thread_pool::basic_executor_type::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 480 · function

```
execution::outstanding_work_t boost::asio::thread_pool::basic_executor_type::query(execution::outstanding_work_t)
```

AST · строки 480–486

```
483 Возвращает (Bits & outstanding_work_tracked) ? execution::outstanding_work_t(execution::outstanding_work.tracked) : execution::outstanding_work_t(execution::outstanding_work.untracked)
```

<a id="sym-1619329"></a>

## boost::asio::thread_pool::basic_executor_type::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 499 · function

```
Allocator boost::asio::thread_pool::basic_executor_type::query(execution::allocator_t<OtherAllocator>) const
```

AST · строки 499–503

```
502 Возвращает allocator_
```

<a id="sym-1619330"></a>

## boost::asio::thread_pool::basic_executor_type::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 515 · function

```
Allocator boost::asio::thread_pool::basic_executor_type::query(execution::allocator_t<void>) const
```

AST · строки 515–518

```
517 Возвращает allocator_
```

<a id="sym-1619331"></a>

## boost::asio::thread_pool::basic_executor_type::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 530 · function

```
std::size_t boost::asio::thread_pool::basic_executor_type::query(execution::occupancy_t) const
```

AST · строки 530–533

```
532 Возвращает static_cast<std::size_t>(pool_->num_threads_)
```

<a id="sym-1619332"></a>

## boost::asio::thread_pool::basic_executor_type::running_in_this_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 541 · prototype

```
bool boost::asio::thread_pool::basic_executor_type::running_in_this_thread() const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617813)

Комментарий исходника

```
@return @c true if the current thread is running the thread pool. Otherwise
returns @c false.
```

<a id="sym-1619333"></a>

## boost::asio::thread_pool::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 547 · function

```
bool boost::asio::thread_pool::operator ==(const basic_executor_type & a,const basic_executor_type & b)
```

AST · строки 547–553

```
550 Возвращает a.pool_ == b.pool_ && a.allocator_ == b.allocator_ && a.bits_ == b.bits_
```

<a id="sym-1619334"></a>

## boost::asio::thread_pool::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 559 · function

```
bool boost::asio::thread_pool::operator !=(const basic_executor_type & a,const basic_executor_type & b)
```

AST · строки 559–565

```
562 Возвращает a.pool_ != b.pool_ || a.allocator_ != b.allocator_ || a.bits_ != b.bits_
```

<a id="sym-1619335"></a>

## boost::asio::thread_pool::basic_executor_type::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 569 · function

```
void boost::asio::thread_pool::basic_executor_type::execute(Function && f) const
```

AST · строки 569–573

```
571 Вызывает this->do_execute(static_cast<Function&&>(f), integral_constant<bool, (Bits & blocking_always) != 0>())
```

<a id="sym-1619336"></a>

## boost::asio::thread_pool::basic_executor_type::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 578 · prototype

```
thread_pool & boost::asio::thread_pool::basic_executor_type::context() const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617816)

Комментарий исходника

```
Obtain the underlying execution context.
```

<a id="sym-1619337"></a>

## boost::asio::thread_pool::basic_executor_type::on_work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 586 · prototype

```
void boost::asio::thread_pool::basic_executor_type::on_work_started() const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617817)

Комментарий исходника

```
This function is used to inform the thread pool that some work has begun.
This ensures that the thread pool's join() function will not return while
the work is underway.
```

<a id="sym-1619338"></a>

## boost::asio::thread_pool::basic_executor_type::on_work_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 594 · prototype

```
void boost::asio::thread_pool::basic_executor_type::on_work_finished() const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617818)

Комментарий исходника

```
This function is used to inform the thread pool that some work has
finished. Once the count of unfinished work reaches zero, the thread
pool's join() function is permitted to exit.
```

<a id="sym-1619339"></a>

## boost::asio::thread_pool::basic_executor_type::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 611 · prototype

```
void boost::asio::thread_pool::basic_executor_type::dispatch(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617819)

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

<a id="sym-1619340"></a>

## boost::asio::thread_pool::basic_executor_type::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 627 · prototype

```
void boost::asio::thread_pool::basic_executor_type::post(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617820)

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

<a id="sym-1619341"></a>

## boost::asio::thread_pool::basic_executor_type::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 647 · prototype

```
void boost::asio::thread_pool::basic_executor_type::defer(Function && f,const OtherAllocator & a) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617821)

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

<a id="sym-1619342"></a>

## boost::asio::thread_pool::basic_executor_type::basic_executor_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 655 · function

```
boost::asio::thread_pool::basic_executor_type::basic_executor_type(thread_pool & p)
```

AST · строки 655–662

```
656 Инициализирует — : pool_(&p), allocator_(), bits_(0)
660 Если (Bits & outstanding_work_tracked)
661   Вызывает pool_->scheduler_.work_started()
```

<a id="sym-1619343"></a>

## boost::asio::thread_pool::basic_executor_type::basic_executor_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 665 · function

```
boost::asio::thread_pool::basic_executor_type::basic_executor_type(thread_pool * p,const Allocator & a,unsigned int bits)
```

AST · строки 665–674

```
667 Инициализирует — : pool_(p), allocator_(a), bits_(bits)
671 Если (Bits & outstanding_work_tracked)
672   Если (pool_)
673     Вызывает pool_->scheduler_.work_started()
```

<a id="sym-1619344"></a>

## boost::asio::thread_pool::basic_executor_type::do_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 678 · prototype

```
void boost::asio::thread_pool::basic_executor_type::do_execute(Function && f,false_type) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617814)

Комментарий исходника

```
Execution helper implementation for possibly and never blocking.
```

<a id="sym-1619345"></a>

## boost::asio::thread_pool::basic_executor_type::do_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 682 · prototype

```
void boost::asio::thread_pool::basic_executor_type::do_execute(Function && f,true_type) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617815)

Комментарий исходника

```
Execution helper implementation for always blocking.
```

<a id="sym-1619346"></a>

## boost::asio::traits::query_static_constexpr_member::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 857 · function

```
result_type boost::asio::traits::query_static_constexpr_member::value()
```

AST · строки 857–862

```
859 Возвращает (Bits & outstanding_work_tracked) ? execution::outstanding_work_t(execution::outstanding_work.tracked) : execution::outstanding_work_t(execution::outstanding_work.untracked)
```

<a id="sym-1619347"></a>

## boost::asio::traits::query_static_constexpr_member::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/thread_pool.hpp, строка 881 · function

```
result_type boost::asio::traits::query_static_constexpr_member::value()
```

Возвращает результат result_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 881–884

```
883 Возвращает result_type()
```

<a id="sym-1619348"></a>

## boost::asio::time_traits::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/time_traits.hpp, строка 47 · function

```
time_type boost::asio::time_traits::now()
```

AST · строки 47–54

```
49 Ветка препроцессора — #if defined(BOOST_DATE_TIME_HAS_HIGH_PRECISION_CLOCK)
50   Возвращает boost::posix_time::microsec_clock::universal_time()
51   Ветка препроцессора — #else // defined(BOOST_DATE_TIME_HAS_HIGH_PRECISION_CLOCK)
52     Возвращает boost::posix_time::second_clock::universal_time()
```

<a id="sym-1619349"></a>

## boost::asio::time_traits::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/time_traits.hpp, строка 57 · function

```
time_type boost::asio::time_traits::add(const time_type & t,const duration_type & d)
```

AST · строки 57–60

```
59 Возвращает t + d
```

<a id="sym-1619350"></a>

## boost::asio::time_traits::subtract

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/time_traits.hpp, строка 63 · function

```
duration_type boost::asio::time_traits::subtract(const time_type & t1,const time_type & t2)
```

AST · строки 63–66

```
65 Возвращает t1 - t2
```

<a id="sym-1619351"></a>

## boost::asio::time_traits::less_than

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/time_traits.hpp, строка 69 · function

```
bool boost::asio::time_traits::less_than(const time_type & t1,const time_type & t2)
```

Результат определяет оператор < для левого операнда t1 и правого операнда t2.

AST · строки 69–72

```
71 Возвращает t1 < t2
```

<a id="sym-1619352"></a>

## boost::asio::time_traits::to_posix_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/time_traits.hpp, строка 75 · function

```
boost::posix_time::time_duration boost::asio::time_traits::to_posix_duration(const duration_type & d)
```

AST · строки 75–79

```
78 Возвращает d
```

<a id="sym-1619353"></a>

## boost::asio::detail::query_static_constexpr_member_trait::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/traits/query_static_constexpr_member.hpp, строка 74 · function

```
result_type boost::asio::detail::query_static_constexpr_member_trait::value()
```

Возвращает результат T::query с аргументами Property{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает T::query(Property{})
```

<a id="sym-1619354"></a>

## boost::asio::detail::static_query_trait::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/traits/static_query.hpp, строка 77 · function

```
result_type boost::asio::detail::static_query_trait::value()
```

AST · строки 77–80

```
79 Возвращает decay_t<Property>::template static_query_v<T>
```

<a id="sym-1619355"></a>

## boost::asio::detail::static_require_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/traits/static_require.hpp, строка 70 · prototype

```
false_type boost::asio::detail::static_require_test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619356"></a>

## boost::asio::detail::static_require_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/traits/static_require.hpp, строка 73 · prototype

```
true_type boost::asio::detail::static_require_test(T *,Property *,enable_if_t<Property::value ()==traits::static_query<T,Property>::value ()> * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619357"></a>

## boost::asio::detail::static_require_concept_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/traits/static_require_concept.hpp, строка 70 · prototype

```
false_type boost::asio::detail::static_require_concept_test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619358"></a>

## boost::asio::detail::static_require_concept_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/traits/static_require_concept.hpp, строка 73 · prototype

```
true_type boost::asio::detail::static_require_concept_test(T *,Property *,enable_if_t<Property::value ()==traits::static_query<T,Property>::value ()> * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619359"></a>

## boost::asio::use_awaitable_t::use_awaitable_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/use_awaitable.hpp, строка 57 · function

```
boost::asio::use_awaitable_t::use_awaitable_t(detail::source_location location=detail::source_location::current ())
```

Границы Ctags · строки 57–76

```
75 Пустое тело функции.
```

<a id="sym-1619360"></a>

## boost::asio::use_awaitable_t::use_awaitable_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/use_awaitable.hpp, строка 79 · function

```
boost::asio::use_awaitable_t::use_awaitable_t(const char * file_name,int line,const char * function_name)
```

Границы Ctags · строки 79–92

```
87 Ветка препроцессора — #if !defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
88   Операция — (void)file_name
89   Операция — (void)line
90   Операция — (void)function_name
```

<a id="sym-1619361"></a>

## boost::asio::use_awaitable_t::executor_with_default::executor_with_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/use_awaitable.hpp, строка 104 · function

```
boost::asio::use_awaitable_t::executor_with_default::executor_with_default(const InnerExecutor1 & ex,constraint_t<conditional_t<!is_same<InnerExecutor1,executor_with_default>::value,is_convertible<InnerExecutor1,InnerExecutor>,false_type>::value>=0)
```

AST · строки 104–114

```
112 Инициализирует — : InnerExecutor(ex)
113 Пустое тело функции.
```

<a id="sym-1619362"></a>

## boost::asio::use_awaitable_t::as_default_on

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/use_awaitable.hpp, строка 129 · function

```
decay_t<T>::rebind_executor::other boost::asio::use_awaitable_t::as_default_on(T && object)
```

AST с фрагментами · строки 129–134

```
131 Возвращает typename decay_t<T>::template rebind_executor< executor_with_default<typename decay_t<T>::executor_type> >::other(static_cast<T&&>(object))
```

<a id="sym-1619363"></a>

## boost::asio::use_future_t::use_future_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/use_future.hpp, строка 67 · function

```
boost::asio::use_future_t::use_future_t()
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-1619364"></a>

## boost::asio::use_future_t::use_future_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/use_future.hpp, строка 72 · function

```
boost::asio::use_future_t::use_future_t(const Allocator & allocator)
```

AST · строки 72–75

```
73 Инициализирует — : allocator_(allocator)
74 Пустое тело функции.
```

<a id="sym-1619365"></a>

## boost::asio::use_future_t::rebind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/use_future.hpp, строка 79 · function

```
use_future_t<OtherAllocator> boost::asio::use_future_t::rebind(const OtherAllocator & allocator) const
```

AST · строки 79–82

```
81 Возвращает use_future_t<OtherAllocator>(allocator)
```

<a id="sym-1619366"></a>

## boost::asio::use_future_t::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/use_future.hpp, строка 85 · function

```
allocator_type boost::asio::use_future_t::get_allocator() const
```

AST · строки 85–88

```
87 Возвращает allocator_
```

<a id="sym-1619367"></a>

## boost::asio::use_future_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/use_future.hpp, строка 113 · prototype

```
unspecified boost::asio::use_future_t::operator ()(Function && f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1619368"></a>

## boost::asio::use_future_t::std_allocator_void::std_allocator_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/use_future.hpp, строка 120 · function

```
boost::asio::use_future_t::std_allocator_void::std_allocator_void()
```

AST · строки 120–122

```
121 Пустое тело функции.
```

<a id="sym-1619369"></a>

## boost::asio::use_future_t::std_allocator_void::operator std::allocator<void>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/use_future.hpp, строка 124 · function

```
boost::asio::use_future_t::std_allocator_void::operator std::allocator<void>() const
```

Границы Ctags · строки 124–127

```
126 Возвращает std::allocator<void>()
```

<a id="sym-1619370"></a>

## boost::asio::executor_arg_t::executor_arg_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/uses_executor.hpp, строка 38 · function

```
boost::asio::executor_arg_t::executor_arg_t()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1619371"></a>

## boost::asio::wait_traits::to_wait_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/wait_traits.hpp, строка 31 · function

```
Clock::duration boost::asio::wait_traits::to_wait_duration(const typename Clock::duration & d)
```

AST · строки 31–35

```
34 Возвращает d
```

<a id="sym-1619372"></a>

## boost::asio::wait_traits::to_wait_duration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/wait_traits.hpp, строка 41 · function

```
Clock::duration boost::asio::wait_traits::to_wait_duration(const typename Clock::time_point & t)
```

AST · строки 41–50

```
44 Объявляет — typename Clock::time_point now = Clock::now();
45 Если (now + (Clock::duration::max)() < t)
46   Возвращает (Clock::duration::max)()
47 Если (now + (Clock::duration::min)() > t)
48   Возвращает (Clock::duration::min)()
49 Возвращает t - now
```

<a id="sym-1619373"></a>

## boost::asio::windows::basic_object_handle::basic_object_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 85 · function

```
boost::asio::windows::basic_object_handle::basic_object_handle(const executor_type & ex)
```

AST · строки 85–88

```
86 Инициализирует — : impl_(0, ex)
87 Пустое тело функции.
```

<a id="sym-1619374"></a>

## boost::asio::windows::basic_object_handle::basic_object_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 99 · function

```
boost::asio::windows::basic_object_handle::basic_object_handle(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 99–106

```
104 Инициализирует — : impl_(0, 0, context)
105 Пустое тело функции.
```

<a id="sym-1619375"></a>

## boost::asio::windows::basic_object_handle::basic_object_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 121 · function

```
boost::asio::windows::basic_object_handle::basic_object_handle(const executor_type & ex,const native_handle_type & native_handle)
```

AST · строки 121–128

```
123 Инициализирует — : impl_(0, ex)
125 Объявляет — boost::system::error_code ec;
126 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_handle, ec)
127 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1619376"></a>

## boost::asio::windows::basic_object_handle::basic_object_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 144 · function

```
boost::asio::windows::basic_object_handle::basic_object_handle(ExecutionContext & context,const native_handle_type & native_handle,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 144–154

```
149 Инициализирует — : impl_(0, 0, context)
151 Объявляет — boost::system::error_code ec;
152 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_handle, ec)
153 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1619377"></a>

## boost::asio::windows::basic_object_handle::basic_object_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 167 · function

```
boost::asio::windows::basic_object_handle::basic_object_handle(basic_object_handle && other)
```

AST · строки 167–170

```
168 Инициализирует — : impl_(std::move(other.impl_))
169 Пустое тело функции.
```

<a id="sym-1619378"></a>

## boost::asio::windows::basic_object_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 183 · function

```
basic_object_handle & boost::asio::windows::basic_object_handle::operator =(basic_object_handle && other)
```

Границы Ctags · строки 183–187

```
185 Записывает в impl_ значение std::move(other.impl_)
186 Возвращает *this
```

<a id="sym-1619379"></a>

## boost::asio::windows::basic_object_handle::basic_object_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 205 · function

```
boost::asio::windows::basic_object_handle::basic_object_handle(basic_object_handle<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 205–212

```
210 Инициализирует — : impl_(std::move(other.impl_))
211 Пустое тело функции.
```

<a id="sym-1619380"></a>

## boost::asio::windows::basic_object_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 229 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_object_handle &> boost::asio::windows::basic_object_handle::operator =(basic_object_handle<Executor1> && other)
```

AST · строки 229–233

```
231 Записывает в impl_ значение std::move(other.impl_)
232 Возвращает *this
```

<a id="sym-1619381"></a>

## boost::asio::windows::basic_object_handle::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 236 · function

```
const executor_type & boost::asio::windows::basic_object_handle::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 236–239

```
238 Возвращает impl_.get_executor()
```

<a id="sym-1619382"></a>

## boost::asio::windows::basic_object_handle::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 250 · function

```
lowest_layer_type & boost::asio::windows::basic_object_handle::lowest_layer()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 250–253

```
252 Возвращает *this
```

<a id="sym-1619383"></a>

## boost::asio::windows::basic_object_handle::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 264 · function

```
const lowest_layer_type & boost::asio::windows::basic_object_handle::lowest_layer() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 264–267

```
266 Возвращает *this
```

<a id="sym-1619384"></a>

## boost::asio::windows::basic_object_handle::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 277 · function

```
void boost::asio::windows::basic_object_handle::assign(const native_handle_type & handle)
```

AST · строки 277–282

```
279 Объявляет — boost::system::error_code ec;
280 Вызывает impl_.get_service().assign(impl_.get_implementation(), handle, ec)
281 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1619385"></a>

## boost::asio::windows::basic_object_handle::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 292 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::windows::basic_object_handle::assign(const native_handle_type & handle,boost::system::error_code & ec)
```

AST · строки 292–297

```
295 Вызывает impl_.get_service().assign(impl_.get_implementation(), handle, ec)
296 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619386"></a>

## boost::asio::windows::basic_object_handle::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 300 · function

```
bool boost::asio::windows::basic_object_handle::is_open() const
```

AST · строки 300–303

```
302 Возвращает impl_.get_service().is_open(impl_.get_implementation())
```

<a id="sym-1619387"></a>

## boost::asio::windows::basic_object_handle::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 313 · function

```
void boost::asio::windows::basic_object_handle::close()
```

AST · строки 313–318

```
315 Объявляет — boost::system::error_code ec;
316 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
317 Вызывает boost::asio::detail::throw_error(ec, "close")
```

<a id="sym-1619388"></a>

## boost::asio::windows::basic_object_handle::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 328 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::windows::basic_object_handle::close(boost::system::error_code & ec)
```

AST · строки 328–332

```
330 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
331 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619389"></a>

## boost::asio::windows::basic_object_handle::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 340 · function

```
native_handle_type boost::asio::windows::basic_object_handle::native_handle()
```

AST · строки 340–343

```
342 Возвращает impl_.get_service().native_handle(impl_.get_implementation())
```

<a id="sym-1619390"></a>

## boost::asio::windows::basic_object_handle::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 353 · function

```
void boost::asio::windows::basic_object_handle::cancel()
```

AST · строки 353–358

```
355 Объявляет — boost::system::error_code ec;
356 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
357 Вызывает boost::asio::detail::throw_error(ec, "cancel")
```

<a id="sym-1619391"></a>

## boost::asio::windows::basic_object_handle::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 368 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::windows::basic_object_handle::cancel(boost::system::error_code & ec)
```

AST · строки 368–372

```
370 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
371 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619392"></a>

## boost::asio::windows::basic_object_handle::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 382 · function

```
void boost::asio::windows::basic_object_handle::wait()
```

AST · строки 382–387

```
384 Объявляет — boost::system::error_code ec;
385 Вызывает impl_.get_service().wait(impl_.get_implementation(), ec)
386 Вызывает boost::asio::detail::throw_error(ec, "wait")
```

<a id="sym-1619393"></a>

## boost::asio::windows::basic_object_handle::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 397 · function

```
void boost::asio::windows::basic_object_handle::wait(boost::system::error_code & ec)
```

AST · строки 397–400

```
399 Вызывает impl_.get_service().wait(impl_.get_implementation(), ec)
```

<a id="sym-1619394"></a>

## boost::asio::windows::basic_object_handle::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 427 · function

```
decltype(async_initiate<WaitToken,void (boost::system::error_code)> (declval<initiate_async_wait> (),token)) boost::asio::windows::basic_object_handle::async_wait(WaitToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 427–435

```
433 Возвращает async_initiate<WaitToken, void (boost::system::error_code)>( initiate_async_wait(this), token)
```

<a id="sym-1619395"></a>

## boost::asio::windows::basic_object_handle::basic_object_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 439 · prototype

```
boost::asio::windows::basic_object_handle::basic_object_handle(const basic_object_handle &)
```

Явное объявление · строки 439–439

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1619396"></a>

## boost::asio::windows::basic_object_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 440 · prototype

```
basic_object_handle & boost::asio::windows::basic_object_handle::operator =(const basic_object_handle &)
```

Явное объявление · строки 440–440

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1619397"></a>

## boost::asio::windows::basic_object_handle::initiate_async_wait::initiate_async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 447 · function

```
boost::asio::windows::basic_object_handle::initiate_async_wait::initiate_async_wait(basic_object_handle * self)
```

AST · строки 447–450

```
448 Инициализирует — : self_(self)
449 Пустое тело функции.
```

<a id="sym-1619398"></a>

## boost::asio::windows::basic_object_handle::initiate_async_wait::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 452 · function

```
const executor_type & boost::asio::windows::basic_object_handle::initiate_async_wait::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 452–455

```
454 Возвращает self_->get_executor()
```

<a id="sym-1619399"></a>

## boost::asio::windows::basic_object_handle::initiate_async_wait::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_object_handle.hpp, строка 458 · function

```
void boost::asio::windows::basic_object_handle::initiate_async_wait::operator ()(WaitHandler && handler) const
```

AST с фрагментами · строки 458–468

```
462 Вызывает BOOST_ASIO_WAIT_HANDLER_CHECK(WaitHandler, handler)
462 Операция — type_check
464 Объявляет — detail::non_const_lvalue<WaitHandler> handler2(handler);
465 Вызывает self_->impl_.get_service().async_wait( self_->impl_.get_implementation(), handler2.value, self_->impl_.get_executor())
```

<a id="sym-1619400"></a>

## boost::asio::windows::basic_overlapped_handle::basic_overlapped_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 85 · function

```
boost::asio::windows::basic_overlapped_handle::basic_overlapped_handle(const executor_type & ex)
```

AST · строки 85–88

```
86 Инициализирует — : impl_(0, ex)
87 Пустое тело функции.
```

<a id="sym-1619401"></a>

## boost::asio::windows::basic_overlapped_handle::basic_overlapped_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 99 · function

```
boost::asio::windows::basic_overlapped_handle::basic_overlapped_handle(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 99–106

```
104 Инициализирует — : impl_(0, 0, context)
105 Пустое тело функции.
```

<a id="sym-1619402"></a>

## boost::asio::windows::basic_overlapped_handle::basic_overlapped_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 121 · function

```
boost::asio::windows::basic_overlapped_handle::basic_overlapped_handle(const executor_type & ex,const native_handle_type & native_handle)
```

AST · строки 121–128

```
123 Инициализирует — : impl_(0, ex)
125 Объявляет — boost::system::error_code ec;
126 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_handle, ec)
127 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1619403"></a>

## boost::asio::windows::basic_overlapped_handle::basic_overlapped_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 144 · function

```
boost::asio::windows::basic_overlapped_handle::basic_overlapped_handle(ExecutionContext & context,const native_handle_type & native_handle,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 144–154

```
149 Инициализирует — : impl_(0, 0, context)
151 Объявляет — boost::system::error_code ec;
152 Вызывает impl_.get_service().assign(impl_.get_implementation(), native_handle, ec)
153 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1619404"></a>

## boost::asio::windows::basic_overlapped_handle::basic_overlapped_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 167 · function

```
boost::asio::windows::basic_overlapped_handle::basic_overlapped_handle(basic_overlapped_handle && other)
```

AST · строки 167–170

```
168 Инициализирует — : impl_(std::move(other.impl_))
169 Пустое тело функции.
```

<a id="sym-1619405"></a>

## boost::asio::windows::basic_overlapped_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 183 · function

```
basic_overlapped_handle & boost::asio::windows::basic_overlapped_handle::operator =(basic_overlapped_handle && other)
```

Границы Ctags · строки 183–187

```
185 Записывает в impl_ значение std::move(other.impl_)
186 Возвращает *this
```

<a id="sym-1619406"></a>

## boost::asio::windows::basic_overlapped_handle::basic_overlapped_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 206 · function

```
boost::asio::windows::basic_overlapped_handle::basic_overlapped_handle(basic_overlapped_handle<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 206–213

```
211 Инициализирует — : impl_(std::move(other.impl_))
212 Пустое тело функции.
```

<a id="sym-1619407"></a>

## boost::asio::windows::basic_overlapped_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 230 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_overlapped_handle &> boost::asio::windows::basic_overlapped_handle::operator =(basic_overlapped_handle<Executor1> && other)
```

AST · строки 230–234

```
232 Записывает в impl_ значение std::move(other.impl_)
233 Возвращает *this
```

<a id="sym-1619408"></a>

## boost::asio::windows::basic_overlapped_handle::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 237 · function

```
const executor_type & boost::asio::windows::basic_overlapped_handle::get_executor()
```

Возвращает результат impl_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 237–240

```
239 Возвращает impl_.get_executor()
```

<a id="sym-1619409"></a>

## boost::asio::windows::basic_overlapped_handle::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 251 · function

```
lowest_layer_type & boost::asio::windows::basic_overlapped_handle::lowest_layer()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 251–254

```
253 Возвращает *this
```

<a id="sym-1619410"></a>

## boost::asio::windows::basic_overlapped_handle::lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 265 · function

```
const lowest_layer_type & boost::asio::windows::basic_overlapped_handle::lowest_layer() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 265–268

```
267 Возвращает *this
```

<a id="sym-1619411"></a>

## boost::asio::windows::basic_overlapped_handle::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 278 · function

```
void boost::asio::windows::basic_overlapped_handle::assign(const native_handle_type & handle)
```

AST · строки 278–283

```
280 Объявляет — boost::system::error_code ec;
281 Вызывает impl_.get_service().assign(impl_.get_implementation(), handle, ec)
282 Вызывает boost::asio::detail::throw_error(ec, "assign")
```

<a id="sym-1619412"></a>

## boost::asio::windows::basic_overlapped_handle::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 293 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::windows::basic_overlapped_handle::assign(const native_handle_type & handle,boost::system::error_code & ec)
```

AST · строки 293–298

```
296 Вызывает impl_.get_service().assign(impl_.get_implementation(), handle, ec)
297 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619413"></a>

## boost::asio::windows::basic_overlapped_handle::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 301 · function

```
bool boost::asio::windows::basic_overlapped_handle::is_open() const
```

AST · строки 301–304

```
303 Возвращает impl_.get_service().is_open(impl_.get_implementation())
```

<a id="sym-1619414"></a>

## boost::asio::windows::basic_overlapped_handle::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 314 · function

```
void boost::asio::windows::basic_overlapped_handle::close()
```

AST · строки 314–319

```
316 Объявляет — boost::system::error_code ec;
317 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
318 Вызывает boost::asio::detail::throw_error(ec, "close")
```

<a id="sym-1619415"></a>

## boost::asio::windows::basic_overlapped_handle::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 329 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::windows::basic_overlapped_handle::close(boost::system::error_code & ec)
```

AST · строки 329–333

```
331 Вызывает impl_.get_service().close(impl_.get_implementation(), ec)
332 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619416"></a>

## boost::asio::windows::basic_overlapped_handle::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 354 · function

```
native_handle_type boost::asio::windows::basic_overlapped_handle::release()
```

AST · строки 354–361

```
356 Объявляет — boost::system::error_code ec;
357 Объявляет — native_handle_type s = impl_.get_service().release( impl_.get_implementation(), ec);
359 Вызывает boost::asio::detail::throw_error(ec, "release")
360 Возвращает s
```

<a id="sym-1619417"></a>

## boost::asio::windows::basic_overlapped_handle::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 382 · function

```
native_handle_type boost::asio::windows::basic_overlapped_handle::release(boost::system::error_code & ec)
```

AST · строки 382–385

```
384 Возвращает impl_.get_service().release(impl_.get_implementation(), ec)
```

<a id="sym-1619418"></a>

## boost::asio::windows::basic_overlapped_handle::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 393 · function

```
native_handle_type boost::asio::windows::basic_overlapped_handle::native_handle()
```

AST · строки 393–396

```
395 Возвращает impl_.get_service().native_handle(impl_.get_implementation())
```

<a id="sym-1619419"></a>

## boost::asio::windows::basic_overlapped_handle::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 406 · function

```
void boost::asio::windows::basic_overlapped_handle::cancel()
```

AST · строки 406–411

```
408 Объявляет — boost::system::error_code ec;
409 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
410 Вызывает boost::asio::detail::throw_error(ec, "cancel")
```

<a id="sym-1619420"></a>

## boost::asio::windows::basic_overlapped_handle::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 421 · function

```
BOOST_ASIO_SYNC_OP_VOID boost::asio::windows::basic_overlapped_handle::cancel(boost::system::error_code & ec)
```

AST · строки 421–425

```
423 Вызывает impl_.get_service().cancel(impl_.get_implementation(), ec)
424 Вызывает BOOST_ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-1619421"></a>

## boost::asio::windows::basic_overlapped_handle::~basic_overlapped_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 433 · function

```
boost::asio::windows::basic_overlapped_handle::~basic_overlapped_handle()
```

AST · строки 433–435

```
434 Пустое тело функции.
```

<a id="sym-1619422"></a>

## boost::asio::windows::basic_overlapped_handle::basic_overlapped_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 442 · prototype

```
boost::asio::windows::basic_overlapped_handle::basic_overlapped_handle(const basic_overlapped_handle &)
```

Явное объявление · строки 442–442

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1619423"></a>

## boost::asio::windows::basic_overlapped_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_overlapped_handle.hpp, строка 443 · prototype

```
basic_overlapped_handle & boost::asio::windows::basic_overlapped_handle::operator =(const basic_overlapped_handle &)
```

Явное объявление · строки 443–443

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1619424"></a>

## boost::asio::windows::basic_random_access_handle::basic_random_access_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 75 · function

```
boost::asio::windows::basic_random_access_handle::basic_random_access_handle(const executor_type & ex)
```

AST · строки 75–78

```
76 Инициализирует — : basic_overlapped_handle<Executor>(ex)
77 Пустое тело функции.
```

<a id="sym-1619425"></a>

## boost::asio::windows::basic_random_access_handle::basic_random_access_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 91 · function

```
boost::asio::windows::basic_random_access_handle::basic_random_access_handle(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 91–98

```
96 Инициализирует — : basic_overlapped_handle<Executor>(context)
97 Пустое тело функции.
```

<a id="sym-1619426"></a>

## boost::asio::windows::basic_random_access_handle::basic_random_access_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 113 · function

```
boost::asio::windows::basic_random_access_handle::basic_random_access_handle(const executor_type & ex,const native_handle_type & handle)
```

AST · строки 113–117

```
115 Инициализирует — : basic_overlapped_handle<Executor>(ex, handle)
116 Пустое тело функции.
```

<a id="sym-1619427"></a>

## boost::asio::windows::basic_random_access_handle::basic_random_access_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 133 · function

```
boost::asio::windows::basic_random_access_handle::basic_random_access_handle(ExecutionContext & context,const native_handle_type & handle,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 133–140

```
138 Инициализирует — : basic_overlapped_handle<Executor>(context, handle)
139 Пустое тело функции.
```

<a id="sym-1619428"></a>

## boost::asio::windows::basic_random_access_handle::basic_random_access_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 153 · function

```
boost::asio::windows::basic_random_access_handle::basic_random_access_handle(basic_random_access_handle && other)
```

AST · строки 153–156

```
154 Инициализирует — : basic_overlapped_handle<Executor>(std::move(other))
155 Пустое тело функции.
```

<a id="sym-1619429"></a>

## boost::asio::windows::basic_random_access_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 170 · function

```
basic_random_access_handle & boost::asio::windows::basic_random_access_handle::operator =(basic_random_access_handle && other)
```

Границы Ctags · строки 170–174

```
172 Вызывает basic_overlapped_handle<Executor>::operator=(std::move(other))
173 Возвращает *this
```

<a id="sym-1619430"></a>

## boost::asio::windows::basic_random_access_handle::basic_random_access_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 189 · function

```
boost::asio::windows::basic_random_access_handle::basic_random_access_handle(basic_random_access_handle<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 189–196

```
194 Инициализирует — : basic_overlapped_handle<Executor>(std::move(other))
195 Пустое тело функции.
```

<a id="sym-1619431"></a>

## boost::asio::windows::basic_random_access_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 215 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_random_access_handle &> boost::asio::windows::basic_random_access_handle::operator =(basic_random_access_handle<Executor1> && other)
```

AST · строки 215–219

```
217 Вызывает basic_overlapped_handle<Executor>::operator=(std::move(other))
218 Возвращает *this
```

<a id="sym-1619432"></a>

## boost::asio::windows::basic_random_access_handle::write_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 251 · function

```
std::size_t boost::asio::windows::basic_random_access_handle::write_some_at(uint64_t offset,const ConstBufferSequence & buffers)
```

AST · строки 251–259

```
254 Объявляет — boost::system::error_code ec;
255 Объявляет — std::size_t s = this->impl_.get_service().write_some_at( this->impl_.get_implementation(), offset, buffers, ec);
257 Вызывает boost::asio::detail::throw_error(ec, "write_some_at")
258 Возвращает s
```

<a id="sym-1619433"></a>

## boost::asio::windows::basic_random_access_handle::write_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 280 · function

```
std::size_t boost::asio::windows::basic_random_access_handle::write_some_at(uint64_t offset,const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 280–285

```
283 Возвращает this->impl_.get_service().write_some_at( this->impl_.get_implementation(), offset, buffers, ec)
```

<a id="sym-1619434"></a>

## boost::asio::windows::basic_random_access_handle::async_write_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 343 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_write_some_at> (),token,offset,buffers)) boost::asio::windows::basic_random_access_handle::async_write_some_at(uint64_t offset,const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 343–353

```
350 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( initiate_async_write_some_at(this), token, offset, buffers)
```

<a id="sym-1619435"></a>

## boost::asio::windows::basic_random_access_handle::read_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 386 · function

```
std::size_t boost::asio::windows::basic_random_access_handle::read_some_at(uint64_t offset,const MutableBufferSequence & buffers)
```

AST · строки 386–394

```
389 Объявляет — boost::system::error_code ec;
390 Объявляет — std::size_t s = this->impl_.get_service().read_some_at( this->impl_.get_implementation(), offset, buffers, ec);
392 Вызывает boost::asio::detail::throw_error(ec, "read_some_at")
393 Возвращает s
```

<a id="sym-1619436"></a>

## boost::asio::windows::basic_random_access_handle::read_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 416 · function

```
std::size_t boost::asio::windows::basic_random_access_handle::read_some_at(uint64_t offset,const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 416–421

```
419 Возвращает this->impl_.get_service().read_some_at( this->impl_.get_implementation(), offset, buffers, ec)
```

<a id="sym-1619437"></a>

## boost::asio::windows::basic_random_access_handle::async_read_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 480 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_read_some_at> (),token,offset,buffers)) boost::asio::windows::basic_random_access_handle::async_read_some_at(uint64_t offset,const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 480–490

```
487 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( initiate_async_read_some_at(this), token, offset, buffers)
```

<a id="sym-1619438"></a>

## boost::asio::windows::basic_random_access_handle::initiate_async_write_some_at::initiate_async_write_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 498 · function

```
boost::asio::windows::basic_random_access_handle::initiate_async_write_some_at::initiate_async_write_some_at(basic_random_access_handle * self)
```

AST · строки 498–501

```
499 Инициализирует — : self_(self)
500 Пустое тело функции.
```

<a id="sym-1619439"></a>

## boost::asio::windows::basic_random_access_handle::initiate_async_write_some_at::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 503 · function

```
const executor_type & boost::asio::windows::basic_random_access_handle::initiate_async_write_some_at::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 503–506

```
505 Возвращает self_->get_executor()
```

<a id="sym-1619440"></a>

## boost::asio::windows::basic_random_access_handle::initiate_async_write_some_at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 509 · function

```
void boost::asio::windows::basic_random_access_handle::initiate_async_write_some_at::operator ()(WriteHandler && handler,uint64_t offset,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 509–520

```
514 Вызывает BOOST_ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
514 Операция — type_check
516 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
517 Вызывает self_->impl_.get_service().async_write_some_at( self_->impl_.get_implementation(), offset, buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1619441"></a>

## boost::asio::windows::basic_random_access_handle::initiate_async_read_some_at::initiate_async_read_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 531 · function

```
boost::asio::windows::basic_random_access_handle::initiate_async_read_some_at::initiate_async_read_some_at(basic_random_access_handle * self)
```

AST · строки 531–534

```
532 Инициализирует — : self_(self)
533 Пустое тело функции.
```

<a id="sym-1619442"></a>

## boost::asio::windows::basic_random_access_handle::initiate_async_read_some_at::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 536 · function

```
const executor_type & boost::asio::windows::basic_random_access_handle::initiate_async_read_some_at::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 536–539

```
538 Возвращает self_->get_executor()
```

<a id="sym-1619443"></a>

## boost::asio::windows::basic_random_access_handle::initiate_async_read_some_at::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_random_access_handle.hpp, строка 542 · function

```
void boost::asio::windows::basic_random_access_handle::initiate_async_read_some_at::operator ()(ReadHandler && handler,uint64_t offset,const MutableBufferSequence & buffers) const
```

AST с фрагментами · строки 542–553

```
547 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
547 Операция — type_check
549 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
550 Вызывает self_->impl_.get_service().async_read_some_at( self_->impl_.get_implementation(), offset, buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1619444"></a>

## boost::asio::windows::basic_stream_handle::basic_stream_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 78 · function

```
boost::asio::windows::basic_stream_handle::basic_stream_handle(const executor_type & ex)
```

AST · строки 78–81

```
79 Инициализирует — : basic_overlapped_handle<Executor>(ex)
80 Пустое тело функции.
```

<a id="sym-1619445"></a>

## boost::asio::windows::basic_stream_handle::basic_stream_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 94 · function

```
boost::asio::windows::basic_stream_handle::basic_stream_handle(ExecutionContext & context,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 94–101

```
99 Инициализирует — : basic_overlapped_handle<Executor>(context)
100 Пустое тело функции.
```

<a id="sym-1619446"></a>

## boost::asio::windows::basic_stream_handle::basic_stream_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 116 · function

```
boost::asio::windows::basic_stream_handle::basic_stream_handle(const executor_type & ex,const native_handle_type & handle)
```

AST · строки 116–119

```
117 Инициализирует — : basic_overlapped_handle<Executor>(ex, handle)
118 Пустое тело функции.
```

<a id="sym-1619447"></a>

## boost::asio::windows::basic_stream_handle::basic_stream_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 135 · function

```
boost::asio::windows::basic_stream_handle::basic_stream_handle(ExecutionContext & context,const native_handle_type & handle,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 135–142

```
140 Инициализирует — : basic_overlapped_handle<Executor>(context, handle)
141 Пустое тело функции.
```

<a id="sym-1619448"></a>

## boost::asio::windows::basic_stream_handle::basic_stream_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 155 · function

```
boost::asio::windows::basic_stream_handle::basic_stream_handle(basic_stream_handle && other)
```

AST · строки 155–158

```
156 Инициализирует — : basic_overlapped_handle<Executor>(std::move(other))
157 Пустое тело функции.
```

<a id="sym-1619449"></a>

## boost::asio::windows::basic_stream_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 171 · function

```
basic_stream_handle & boost::asio::windows::basic_stream_handle::operator =(basic_stream_handle && other)
```

Границы Ctags · строки 171–175

```
173 Вызывает basic_overlapped_handle<Executor>::operator=(std::move(other))
174 Возвращает *this
```

<a id="sym-1619450"></a>

## boost::asio::windows::basic_stream_handle::basic_stream_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 189 · function

```
boost::asio::windows::basic_stream_handle::basic_stream_handle(basic_stream_handle<Executor1> && other,constraint_t<is_convertible<Executor1,Executor>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 189–196

```
194 Инициализирует — : basic_overlapped_handle<Executor>(std::move(other))
195 Пустое тело функции.
```

<a id="sym-1619451"></a>

## boost::asio::windows::basic_stream_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 213 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_stream_handle &> boost::asio::windows::basic_stream_handle::operator =(basic_stream_handle<Executor1> && other)
```

AST · строки 213–217

```
215 Вызывает basic_overlapped_handle<Executor>::operator=(std::move(other))
216 Возвращает *this
```

<a id="sym-1619452"></a>

## boost::asio::windows::basic_stream_handle::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 247 · function

```
std::size_t boost::asio::windows::basic_stream_handle::write_some(const ConstBufferSequence & buffers)
```

AST · строки 247–254

```
249 Объявляет — boost::system::error_code ec;
250 Объявляет — std::size_t s = this->impl_.get_service().write_some( this->impl_.get_implementation(), buffers, ec);
252 Вызывает boost::asio::detail::throw_error(ec, "write_some")
253 Возвращает s
```

<a id="sym-1619453"></a>

## boost::asio::windows::basic_stream_handle::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 273 · function

```
std::size_t boost::asio::windows::basic_stream_handle::write_some(const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 273–278

```
276 Возвращает this->impl_.get_service().write_some( this->impl_.get_implementation(), buffers, ec)
```

<a id="sym-1619454"></a>

## boost::asio::windows::basic_stream_handle::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 334 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_write_some> (),token,buffers)) boost::asio::windows::basic_stream_handle::async_write_some(const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 334–344

```
341 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( initiate_async_write_some(this), token, buffers)
```

<a id="sym-1619455"></a>

## boost::asio::windows::basic_stream_handle::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 375 · function

```
std::size_t boost::asio::windows::basic_stream_handle::read_some(const MutableBufferSequence & buffers)
```

AST · строки 375–382

```
377 Объявляет — boost::system::error_code ec;
378 Объявляет — std::size_t s = this->impl_.get_service().read_some( this->impl_.get_implementation(), buffers, ec);
380 Вызывает boost::asio::detail::throw_error(ec, "read_some")
381 Возвращает s
```

<a id="sym-1619456"></a>

## boost::asio::windows::basic_stream_handle::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 402 · function

```
std::size_t boost::asio::windows::basic_stream_handle::read_some(const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 402–407

```
405 Возвращает this->impl_.get_service().read_some( this->impl_.get_implementation(), buffers, ec)
```

<a id="sym-1619457"></a>

## boost::asio::windows::basic_stream_handle::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 464 · function

```
decltype(async_initiate<ReadToken,void (boost::system::error_code,std::size_t)> (declval<initiate_async_read_some> (),token,buffers)) boost::asio::windows::basic_stream_handle::async_read_some(const MutableBufferSequence & buffers,ReadToken && token=default_completion_token_t<executor_type> ())
```

AST · строки 464–474

```
471 Возвращает async_initiate<ReadToken, void (boost::system::error_code, std::size_t)>( initiate_async_read_some(this), token, buffers)
```

<a id="sym-1619458"></a>

## boost::asio::windows::basic_stream_handle::initiate_async_write_some::initiate_async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 482 · function

```
boost::asio::windows::basic_stream_handle::initiate_async_write_some::initiate_async_write_some(basic_stream_handle * self)
```

AST · строки 482–485

```
483 Инициализирует — : self_(self)
484 Пустое тело функции.
```

<a id="sym-1619459"></a>

## boost::asio::windows::basic_stream_handle::initiate_async_write_some::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 487 · function

```
const executor_type & boost::asio::windows::basic_stream_handle::initiate_async_write_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 487–490

```
489 Возвращает self_->get_executor()
```

<a id="sym-1619460"></a>

## boost::asio::windows::basic_stream_handle::initiate_async_write_some::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 493 · function

```
void boost::asio::windows::basic_stream_handle::initiate_async_write_some::operator ()(WriteHandler && handler,const ConstBufferSequence & buffers) const
```

AST с фрагментами · строки 493–504

```
498 Вызывает BOOST_ASIO_WRITE_HANDLER_CHECK(WriteHandler, handler)
498 Операция — type_check
500 Объявляет — detail::non_const_lvalue<WriteHandler> handler2(handler);
501 Вызывает self_->impl_.get_service().async_write_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1619461"></a>

## boost::asio::windows::basic_stream_handle::initiate_async_read_some::initiate_async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 515 · function

```
boost::asio::windows::basic_stream_handle::initiate_async_read_some::initiate_async_read_some(basic_stream_handle * self)
```

AST · строки 515–518

```
516 Инициализирует — : self_(self)
517 Пустое тело функции.
```

<a id="sym-1619462"></a>

## boost::asio::windows::basic_stream_handle::initiate_async_read_some::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 520 · function

```
const executor_type & boost::asio::windows::basic_stream_handle::initiate_async_read_some::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 520–523

```
522 Возвращает self_->get_executor()
```

<a id="sym-1619463"></a>

## boost::asio::windows::basic_stream_handle::initiate_async_read_some::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/basic_stream_handle.hpp, строка 526 · function

```
void boost::asio::windows::basic_stream_handle::initiate_async_read_some::operator ()(ReadHandler && handler,const MutableBufferSequence & buffers) const
```

AST с фрагментами · строки 526–537

```
531 Вызывает BOOST_ASIO_READ_HANDLER_CHECK(ReadHandler, handler)
531 Операция — type_check
533 Объявляет — detail::non_const_lvalue<ReadHandler> handler2(handler);
534 Вызывает self_->impl_.get_service().async_read_some( self_->impl_.get_implementation(), buffers, handler2.value, self_->impl_.get_executor())
```

<a id="sym-1619464"></a>

## boost::asio::windows::overlapped_ptr::overlapped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/overlapped_ptr.hpp, строка 47 · function

```
boost::asio::windows::overlapped_ptr::overlapped_ptr()
```

AST · строки 47–50

```
48 Инициализирует — : impl_()
49 Пустое тело функции.
```

<a id="sym-1619465"></a>

## boost::asio::windows::overlapped_ptr::overlapped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/overlapped_ptr.hpp, строка 54 · function

```
boost::asio::windows::overlapped_ptr::overlapped_ptr(ExecutionContext & context,Handler && handler,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 54–61

```
59 Инициализирует — : impl_(context.get_executor(), static_cast<Handler&&>(handler))
60 Пустое тело функции.
```

<a id="sym-1619466"></a>

## boost::asio::windows::overlapped_ptr::overlapped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/overlapped_ptr.hpp, строка 65 · function

```
boost::asio::windows::overlapped_ptr::overlapped_ptr(const Executor & ex,Handler && handler,constraint_t<execution::is_executor<Executor>::value||is_executor<Executor>::value>=0)
```

AST · строки 65–73

```
71 Инициализирует — : impl_(ex, static_cast<Handler&&>(handler))
72 Пустое тело функции.
```

<a id="sym-1619467"></a>

## boost::asio::windows::overlapped_ptr::~overlapped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/overlapped_ptr.hpp, строка 76 · function

```
boost::asio::windows::overlapped_ptr::~overlapped_ptr()
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-1619468"></a>

## boost::asio::windows::overlapped_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/overlapped_ptr.hpp, строка 81 · function

```
void boost::asio::windows::overlapped_ptr::reset()
```

Передаёт управление impl_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает impl_.reset()
```

<a id="sym-1619469"></a>

## boost::asio::windows::overlapped_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/overlapped_ptr.hpp, строка 89 · function

```
void boost::asio::windows::overlapped_ptr::reset(ExecutionContext & context,Handler && handler,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 89–95

```
94 Вызывает impl_.reset(context.get_executor(), static_cast<Handler&&>(handler))
```

<a id="sym-1619470"></a>

## boost::asio::windows::overlapped_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/overlapped_ptr.hpp, строка 100 · function

```
void boost::asio::windows::overlapped_ptr::reset(const Executor & ex,Handler && handler,constraint_t<execution::is_executor<Executor>::value||is_executor<Executor>::value>=0)
```

AST · строки 100–107

```
106 Вызывает impl_.reset(ex, static_cast<Handler&&>(handler))
```

<a id="sym-1619471"></a>

## boost::asio::windows::overlapped_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/overlapped_ptr.hpp, строка 110 · function

```
OVERLAPPED * boost::asio::windows::overlapped_ptr::get()
```

Возвращает результат impl_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает impl_.get()
```

<a id="sym-1619472"></a>

## boost::asio::windows::overlapped_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/overlapped_ptr.hpp, строка 116 · function

```
const OVERLAPPED * boost::asio::windows::overlapped_ptr::get() const
```

Возвращает результат impl_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает impl_.get()
```

<a id="sym-1619473"></a>

## boost::asio::windows::overlapped_ptr::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/overlapped_ptr.hpp, строка 122 · function

```
OVERLAPPED * boost::asio::windows::overlapped_ptr::release()
```

Возвращает результат impl_.release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает impl_.release()
```

<a id="sym-1619474"></a>

## boost::asio::windows::overlapped_ptr::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/windows/overlapped_ptr.hpp, строка 128 · function

```
void boost::asio::windows::overlapped_ptr::complete(const boost::system::error_code & ec,std::size_t bytes_transferred)
```

Передаёт управление impl_.complete с аргументами ec, bytes_transferred. Сам вызов записан как отдельная инструкция.

AST · строки 128–132

```
131 Вызывает impl_.complete(ec, bytes_transferred)
```

<a id="sym-1619475"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 88 · prototype

```
std::size_t boost::asio::write(SyncWriteStream & s,const ConstBufferSequence & buffers,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617892)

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

@throws boost::system::system_error Thrown on failure.

@par Example
To write a single data buffer use the @ref buffer function as follows:
@code boost::asio::write(s, boost::asio::buffer(data, size)); @endcode
See the @ref buffer documentation for information on writing multiple
buffers in one go, and how to use it with arrays, boost::array or
std::vector.

@note This overload is equivalent to calling:
@code boost::asio::write(
    s, buffers,
    boost::asio::transfer_all()); @endcode
```

<a id="sym-1619476"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 130 · prototype

```
std::size_t boost::asio::write(SyncWriteStream & s,const ConstBufferSequence & buffers,boost::system::error_code & ec,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617893)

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
@code boost::asio::write(s, boost::asio::buffer(data, size), ec); @endcode
See the @ref buffer documentation for information on writing multiple
buffers in one go, and how to use it with arrays, boost::array or
std::vector.

@note This overload is equivalent to calling:
@code boost::asio::write(
    s, buffers,
    boost::asio::transfer_all(), ec); @endcode
```

<a id="sym-1619477"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 184 · prototype

```
std::size_t boost::asio::write(SyncWriteStream & s,const ConstBufferSequence & buffers,CompletionCondition completion_condition,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617894)

<a id="sym-1619478"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 234 · prototype

```
std::size_t boost::asio::write(SyncWriteStream & s,const ConstBufferSequence & buffers,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617891)

<a id="sym-1619479"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 273 · prototype

```
std::size_t boost::asio::write(SyncWriteStream & s,DynamicBuffer_v1 && buffers,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617896)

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

@throws boost::system::system_error Thrown on failure.

@note This overload is equivalent to calling:
@code boost::asio::write(
    s, buffers,
    boost::asio::transfer_all()); @endcode
```

<a id="sym-1619480"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 310 · prototype

```
std::size_t boost::asio::write(SyncWriteStream & s,DynamicBuffer_v1 && buffers,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617897)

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
@code boost::asio::write(
    s, buffers,
    boost::asio::transfer_all(), ec); @endcode
```

<a id="sym-1619481"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 358 · prototype

```
std::size_t boost::asio::write(SyncWriteStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617898)

<a id="sym-1619482"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 410 · prototype

```
std::size_t boost::asio::write(SyncWriteStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617895)

<a id="sym-1619483"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 453 · prototype

```
std::size_t boost::asio::write(SyncWriteStream & s,basic_streambuf<Allocator> & b)
```

Употребления имени в той же области · [строка 63](symbols-1620.md#sym-1619053)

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

@throws boost::system::system_error Thrown on failure.

@note This overload is equivalent to calling:
@code boost::asio::write(
    s, b,
    boost::asio::transfer_all()); @endcode
```

<a id="sym-1619484"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 482 · prototype

```
std::size_t boost::asio::write(SyncWriteStream & s,basic_streambuf<Allocator> & b,boost::system::error_code & ec)
```

Употребления имени в той же области · [строка 63](symbols-1620.md#sym-1619053)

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
@code boost::asio::write(
    s, b,
    boost::asio::transfer_all(), ec); @endcode
```

<a id="sym-1619485"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 522 · prototype

```
std::size_t boost::asio::write(SyncWriteStream & s,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 63](symbols-1620.md#sym-1619053)

<a id="sym-1619486"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 566 · prototype

```
std::size_t boost::asio::write(SyncWriteStream & s,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 63](symbols-1620.md#sym-1619053)

<a id="sym-1619487"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 604 · prototype

```
std::size_t boost::asio::write(SyncWriteStream & s,DynamicBuffer_v2 buffers,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617904)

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

@throws boost::system::system_error Thrown on failure.

@note This overload is equivalent to calling:
@code boost::asio::write(
    s, buffers,
    boost::asio::transfer_all()); @endcode
```

<a id="sym-1619488"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 637 · prototype

```
std::size_t boost::asio::write(SyncWriteStream & s,DynamicBuffer_v2 buffers,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617905)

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
@code boost::asio::write(
    s, buffers,
    boost::asio::transfer_all(), ec); @endcode
```

<a id="sym-1619489"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 681 · prototype

```
std::size_t boost::asio::write(SyncWriteStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617906)

<a id="sym-1619490"></a>

## boost::asio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 729 · prototype

```
std::size_t boost::asio::write(SyncWriteStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617903)

<a id="sym-1619491"></a>

## boost::asio::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 819 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_write<AsyncWriteStream>> (),token,buffers,transfer_all ())) boost::asio::async_write(AsyncWriteStream & s,const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<typename AsyncWriteStream::executor_type> (),constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>=0,constraint_t<!is_completion_condition<decay_t<WriteToken>>::value>=0)
```

AST · строки 819–838

```
834 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_write<AsyncWriteStream>(s), token, buffers, transfer_all())
```

<a id="sym-1619492"></a>

## boost::asio::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 928 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_write<AsyncWriteStream>> (),token,buffers,static_cast<CompletionCondition &&> (completion_condition))) boost::asio::async_write(AsyncWriteStream & s,const ConstBufferSequence & buffers,CompletionCondition completion_condition,WriteToken && token=default_completion_token_t<typename AsyncWriteStream::executor_type> (),constraint_t<is_const_buffer_sequence<ConstBufferSequence>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

AST · строки 928–950

```
945 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_write<AsyncWriteStream>(s), token, buffers, static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-1619493"></a>

## boost::asio::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 1017 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),transfer_all ())) boost::asio::async_write(AsyncWriteStream & s,DynamicBuffer_v1 && buffers,WriteToken && token=default_completion_token_t<typename AsyncWriteStream::executor_type> (),constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_completion_condition<decay_t<WriteToken>>::value>=0)
```

AST · строки 1017–1041

```
1036 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>(s), token, static_cast<DynamicBuffer_v1&&>(buffers), transfer_all())
```

<a id="sym-1619494"></a>

## boost::asio::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 1121 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>> (),token,static_cast<DynamicBuffer_v1 &&> (buffers),static_cast<CompletionCondition &&> (completion_condition))) boost::asio::async_write(AsyncWriteStream & s,DynamicBuffer_v1 && buffers,CompletionCondition completion_condition,WriteToken && token=default_completion_token_t<typename AsyncWriteStream::executor_type> (),constraint_t<is_dynamic_buffer_v1<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<!is_dynamic_buffer_v2<decay_t<DynamicBuffer_v1>>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

AST · строки 1121–1146

```
1141 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>(s), token, static_cast<DynamicBuffer_v1&&>(buffers), static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-1619495"></a>

## boost::asio::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 1212 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>> (),token,basic_streambuf_ref<Allocator> (b),transfer_all ())) boost::asio::async_write(AsyncWriteStream & s,basic_streambuf<Allocator> & b,WriteToken && token=default_completion_token_t<typename AsyncWriteStream::executor_type> (),constraint_t<!is_completion_condition<decay_t<WriteToken>>::value>=0)
```

AST · строки 1212–1228

```
1224 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>(s), token, basic_streambuf_ref<Allocator>(b), transfer_all())
```

<a id="sym-1619496"></a>

## boost::asio::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 1306 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>> (),token,basic_streambuf_ref<Allocator> (b),static_cast<CompletionCondition &&> (completion_condition))) boost::asio::async_write(AsyncWriteStream & s,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,WriteToken && token=default_completion_token_t<typename AsyncWriteStream::executor_type> (),constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

AST · строки 1306–1325

```
1320 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_write_dynbuf_v1<AsyncWriteStream>(s), token, basic_streambuf_ref<Allocator>(b), static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-1619497"></a>

## boost::asio::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 1394 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v2<AsyncWriteStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),transfer_all ())) boost::asio::async_write(AsyncWriteStream & s,DynamicBuffer_v2 buffers,WriteToken && token=default_completion_token_t<typename AsyncWriteStream::executor_type> (),constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0,constraint_t<!is_completion_condition<decay_t<WriteToken>>::value>=0)
```

AST · строки 1394–1415

```
1410 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_write_dynbuf_v2<AsyncWriteStream>(s), token, static_cast<DynamicBuffer_v2&&>(buffers), transfer_all())
```

<a id="sym-1619498"></a>

## boost::asio::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write.hpp, строка 1495 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_write_dynbuf_v2<AsyncWriteStream>> (),token,static_cast<DynamicBuffer_v2 &&> (buffers),static_cast<CompletionCondition &&> (completion_condition))) boost::asio::async_write(AsyncWriteStream & s,DynamicBuffer_v2 buffers,CompletionCondition completion_condition,WriteToken && token=default_completion_token_t<typename AsyncWriteStream::executor_type> (),constraint_t<is_dynamic_buffer_v2<DynamicBuffer_v2>::value>=0,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

AST · строки 1495–1517

```
1512 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_write_dynbuf_v2<AsyncWriteStream>(s), token, static_cast<DynamicBuffer_v2&&>(buffers), static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-1619499"></a>

## boost::asio::write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write_at.hpp, строка 90 · prototype

```
std::size_t boost::asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617940)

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

@throws boost::system::system_error Thrown on failure.

@par Example
To write a single data buffer use the @ref buffer function as follows:
@code boost::asio::write_at(d, 42, boost::asio::buffer(data, size)); @endcode
See the @ref buffer documentation for information on writing multiple
buffers in one go, and how to use it with arrays, boost::array or
std::vector.

@note This overload is equivalent to calling:
@code boost::asio::write_at(
    d, offset, buffers,
    boost::asio::transfer_all()); @endcode
```

<a id="sym-1619500"></a>

## boost::asio::write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write_at.hpp, строка 134 · prototype

```
std::size_t boost::asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617941)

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
@code boost::asio::write_at(d, 42,
    boost::asio::buffer(data, size), ec); @endcode
See the @ref buffer documentation for information on writing multiple
buffers in one go, and how to use it with arrays, boost::array or
std::vector.

@note This overload is equivalent to calling:
@code boost::asio::write_at(
    d, offset, buffers,
    boost::asio::transfer_all(), ec); @endcode
```

<a id="sym-1619501"></a>

## boost::asio::write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write_at.hpp, строка 189 · prototype

```
std::size_t boost::asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,CompletionCondition completion_condition,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617942)

<a id="sym-1619502"></a>

## boost::asio::write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write_at.hpp, строка 240 · prototype

```
std::size_t boost::asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617939)

<a id="sym-1619503"></a>

## boost::asio::write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write_at.hpp, строка 280 · prototype

```
std::size_t boost::asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,basic_streambuf<Allocator> & b)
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

@throws boost::system::system_error Thrown on failure.

@note This overload is equivalent to calling:
@code boost::asio::write_at(
    d, 42, b,
    boost::asio::transfer_all()); @endcode
```

<a id="sym-1619504"></a>

## boost::asio::write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write_at.hpp, строка 313 · prototype

```
std::size_t boost::asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,boost::system::error_code & ec)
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
@code boost::asio::write_at(
    d, 42, b,
    boost::asio::transfer_all(), ec); @endcode
```

<a id="sym-1619505"></a>

## boost::asio::write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write_at.hpp, строка 357 · prototype

```
std::size_t boost::asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619506"></a>

## boost::asio::write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write_at.hpp, строка 404 · prototype

```
std::size_t boost::asio::write_at(SyncRandomAccessWriteDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,boost::system::error_code & ec,constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619507"></a>

## boost::asio::async_write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write_at.hpp, строка 501 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_write_at<AsyncRandomAccessWriteDevice>> (),token,offset,buffers,transfer_all ())) boost::asio::async_write_at(AsyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,WriteToken && token=default_completion_token_t<typename AsyncRandomAccessWriteDevice::executor_type> (),constraint_t<!is_completion_condition<WriteToken>::value>=0)
```

AST · строки 501–519

```
515 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_write_at<AsyncRandomAccessWriteDevice>(d), token, offset, buffers, transfer_all())
```

<a id="sym-1619508"></a>

## boost::asio::async_write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write_at.hpp, строка 614 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_write_at<AsyncRandomAccessWriteDevice>> (),token,offset,buffers,static_cast<CompletionCondition &&> (completion_condition))) boost::asio::async_write_at(AsyncRandomAccessWriteDevice & d,uint64_t offset,const ConstBufferSequence & buffers,CompletionCondition completion_condition,WriteToken && token=default_completion_token_t<typename AsyncRandomAccessWriteDevice::executor_type> (),constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

AST · строки 614–635

```
630 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_write_at<AsyncRandomAccessWriteDevice>(d), token, offset, buffers, static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-1619509"></a>

## boost::asio::async_write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write_at.hpp, строка 706 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_write_at_streambuf<AsyncRandomAccessWriteDevice>> (),token,offset,& b,transfer_all ())) boost::asio::async_write_at(AsyncRandomAccessWriteDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,WriteToken && token=default_completion_token_t<typename AsyncRandomAccessWriteDevice::executor_type> (),constraint_t<!is_completion_condition<WriteToken>::value>=0)
```

AST · строки 706–725

```
720 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_write_at_streambuf< AsyncRandomAccessWriteDevice>(d), token, offset, &b, transfer_all())
```

<a id="sym-1619510"></a>

## boost::asio::async_write_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/write_at.hpp, строка 808 · function

```
decltype(async_initiate<WriteToken,void (boost::system::error_code,std::size_t)> (declval<detail::initiate_async_write_at_streambuf<AsyncRandomAccessWriteDevice>> (),token,offset,& b,static_cast<CompletionCondition &&> (completion_condition))) boost::asio::async_write_at(AsyncRandomAccessWriteDevice & d,uint64_t offset,basic_streambuf<Allocator> & b,CompletionCondition completion_condition,WriteToken && token=default_completion_token_t<typename AsyncRandomAccessWriteDevice::executor_type> (),constraint_t<is_completion_condition<CompletionCondition>::value>=0)
```

AST · строки 808–829

```
823 Возвращает async_initiate<WriteToken, void (boost::system::error_code, std::size_t)>( detail::initiate_async_write_at_streambuf< AsyncRandomAccessWriteDevice>(d), token, offset, &b, static_cast<CompletionCondition&&>(completion_condition))
```

<a id="sym-1619511"></a>

## boost::assertion_failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assert.hpp, строка 52 · prototype

```
BOOST_NORETURN void boost::assertion_failed(char const * expr,char const * function,char const * file,long line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619512"></a>

## boost::assertion_failed_msg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assert.hpp, строка 56 · prototype

```
BOOST_NORETURN void boost::assertion_failed_msg(char const * expr,char const * msg,char const * function,char const * file,long line)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619513"></a>

## boost::source_location::source_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assert/source_location.hpp, строка 38 · function

```
BOOST_CONSTEXPR boost::source_location::source_location()
```

Границы Ctags · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1619514"></a>

## boost::source_location::source_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assert/source_location.hpp, строка 42 · function

```
BOOST_CONSTEXPR boost::source_location::source_location(char const * file,boost::uint_least32_t ln,char const * function,boost::uint_least32_t col=0)
```

Границы Ctags · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1619515"></a>

## boost::source_location::source_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assert/source_location.hpp, строка 48 · function

```
BOOST_CONSTEXPR boost::source_location::source_location(std::source_location const & loc)
```

Границы Ctags · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1619516"></a>

## boost::source_location::file_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assert/source_location.hpp, строка 54 · function

```
BOOST_CONSTEXPR char const * boost::source_location::file_name() const
```

AST · строки 54–57

```
56 Возвращает file_
```

<a id="sym-1619517"></a>

## boost::source_location::function_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assert/source_location.hpp, строка 59 · function

```
BOOST_CONSTEXPR char const * boost::source_location::function_name() const
```

AST · строки 59–62

```
61 Возвращает function_
```

<a id="sym-1619518"></a>

## boost::source_location::line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assert/source_location.hpp, строка 64 · function

```
BOOST_CONSTEXPR boost::uint_least32_t boost::source_location::line() const
```

Границы Ctags · строки 64–67

```
66 Возвращает line_
```

<a id="sym-1619519"></a>

## boost::source_location::column

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assert/source_location.hpp, строка 69 · function

```
BOOST_CONSTEXPR boost::uint_least32_t boost::source_location::column() const
```

Границы Ctags · строки 69–72

```
71 Возвращает column_
```

<a id="sym-1619520"></a>

## boost::source_location::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assert/source_location.hpp, строка 85 · function

```
std::string boost::source_location::to_string() const
```

AST · строки 85–119

```
87 Объявляет — unsigned long ln = line();
89 Если ( ln == 0 )
91   Возвращает "(unknown source location)"
94 Объявляет — std::string r = file_name();
96 Объявляет — char buffer[ 16 ];
98 Вызывает BOOST_ASSERT_SNPRINTF( buffer, ":%lu", ln )
99 Обновляет r операцией += с buffer
101 Объявляет — unsigned long co = column();
103 Если ( co )
105   Вызывает BOOST_ASSERT_SNPRINTF( buffer, ":%lu", co )
106   Обновляет r операцией += с buffer
109 Объявляет — char const* fn = function_name();
111 Если ( *fn != 0 )
113   Обновляет r операцией += с " in function '"
114   Обновляет r операцией += с fn
115   Обновляет r операцией += с '\''
118 Возвращает r
```

<a id="sym-1619521"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assert/source_location.hpp, строка 127 · function

```
bool boost::operator ==(source_location const & s1,source_location const & s2)
```

Границы Ctags · строки 127–130

```
129 Возвращает std::strcmp( s1.file_, s2.file_ ) == 0 && std::strcmp( s1.function_, s2.function_ ) == 0 && s1.line_ == s2.line_ && s1.column_ == s2.column_
```

<a id="sym-1619522"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assert/source_location.hpp, строка 132 · function

```
bool boost::operator !=(source_location const & s1,source_location const & s2)
```

Границы Ctags · строки 132–135

```
134 Возвращает !( s1 == s2 )
```

<a id="sym-1619523"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assert/source_location.hpp, строка 140 · function

```
std::basic_ostream<E,T> & boost::operator <<(std::basic_ostream<E,T> & os,source_location const & loc)
```

Границы Ctags · строки 140–144

```
142 Операция — os << loc.to_string()
143 Возвращает os
```

<a id="sym-1619524"></a>

## boost::assign::assignment_exception::assignment_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/assignment_exception.hpp, строка 29 · function

```
boost::assign::assignment_exception::assignment_exception(const char * _what)
```

AST · строки 29–31

```
30 Инициализирует — : what_( _what )
31 Пустое тело функции.
```

<a id="sym-1619525"></a>

## boost::assign::assignment_exception::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/assignment_exception.hpp, строка 33 · function

```
const char * boost::assign::assignment_exception::what() const
```

Границы Ctags · строки 33–36

```
35 Возвращает what_
```

<a id="sym-1619526"></a>

## boost::assign_detail::repeater::repeater

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 48 · function

```
boost::assign_detail::repeater::repeater(std::size_t sz_,T r)
```

AST · строки 48–49

```
48 Инициализирует — : sz( sz_ ), val( r )
49 Пустое тело функции.
```

<a id="sym-1619527"></a>

## boost::assign_detail::fun_repeater::fun_repeater

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 58 · function

```
boost::assign_detail::fun_repeater::fun_repeater(std::size_t sz_,Fun r)
```

AST · строки 58–59

```
58 Инициализирует — : sz( sz_ ), val( r )
59 Пустое тело функции.
```

<a id="sym-1619528"></a>

## boost::assign_detail::call_push_back::call_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 78 · function

```
boost::assign_detail::call_push_back::call_push_back(C & c)
```

AST · строки 78–79

```
78 Инициализирует — : c_( c )
79 Пустое тело функции.
```

<a id="sym-1619529"></a>

## boost::assign_detail::call_push_back::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 83 · function

```
void boost::assign_detail::call_push_back::operator ()(T r)
```

Передаёт управление c_.push_back с аргументами  r . Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает c_.push_back( r )
```

<a id="sym-1619530"></a>

## boost::assign_detail::call_push_back::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 89 · function

```
void boost::assign_detail::call_push_back::operator ()(T && r)
```

AST · строки 89–92

```
91 Вызывает c_.push_back(boost::forward<T>(r))
```

<a id="sym-1619531"></a>

## boost::assign_detail::call_push_front::call_push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 101 · function

```
boost::assign_detail::call_push_front::call_push_front(C & c)
```

AST · строки 101–102

```
101 Инициализирует — : c_( c )
102 Пустое тело функции.
```

<a id="sym-1619532"></a>

## boost::assign_detail::call_push_front::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 106 · function

```
void boost::assign_detail::call_push_front::operator ()(T r)
```

Передаёт управление c_.push_front с аргументами  r . Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает c_.push_front( r )
```

<a id="sym-1619533"></a>

## boost::assign_detail::call_push_front::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 112 · function

```
void boost::assign_detail::call_push_front::operator ()(T && r)
```

AST · строки 112–115

```
114 Вызывает c_.push_front(boost::forward<T>(r))
```

<a id="sym-1619534"></a>

## boost::assign_detail::call_push::call_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 124 · function

```
boost::assign_detail::call_push::call_push(C & c)
```

AST · строки 124–125

```
124 Инициализирует — : c_( c )
125 Пустое тело функции.
```

<a id="sym-1619535"></a>

## boost::assign_detail::call_push::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 129 · function

```
void boost::assign_detail::call_push::operator ()(T r)
```

Передаёт управление c_.push с аргументами  r . Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает c_.push( r )
```

<a id="sym-1619536"></a>

## boost::assign_detail::call_push::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 135 · function

```
void boost::assign_detail::call_push::operator ()(T && r)
```

AST · строки 135–138

```
137 Вызывает c_.push(boost::forward<T>(r))
```

<a id="sym-1619537"></a>

## boost::assign_detail::call_insert::call_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 147 · function

```
boost::assign_detail::call_insert::call_insert(C & c)
```

AST · строки 147–148

```
147 Инициализирует — : c_( c )
148 Пустое тело функции.
```

<a id="sym-1619538"></a>

## boost::assign_detail::call_insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 152 · function

```
void boost::assign_detail::call_insert::operator ()(T r)
```

Передаёт управление c_.insert с аргументами  r . Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает c_.insert( r )
```

<a id="sym-1619539"></a>

## boost::assign_detail::call_insert::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 158 · function

```
void boost::assign_detail::call_insert::operator ()(T && r)
```

AST · строки 158–161

```
160 Вызывает c_.insert(boost::forward<T>(r))
```

<a id="sym-1619540"></a>

## boost::assign_detail::call_add_edge::call_add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 170 · function

```
boost::assign_detail::call_add_edge::call_add_edge(C & c)
```

AST · строки 170–171

```
170 Инициализирует — : c_(c)
171 Пустое тело функции.
```

<a id="sym-1619541"></a>

## boost::assign_detail::call_add_edge::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 174 · function

```
void boost::assign_detail::call_add_edge::operator ()(T l,T r)
```

Передаёт управление add_edge с аргументами  l, r, c_ . Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает add_edge( l, r, c_ )
```

<a id="sym-1619542"></a>

## boost::assign_detail::call_add_edge::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 180 · function

```
void boost::assign_detail::call_add_edge::operator ()(T l,T r,const EP & ep)
```

Передаёт управление add_edge с аргументами  l, r, ep, c_ . Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает add_edge( l, r, ep, c_ )
```

<a id="sym-1619543"></a>

## boost::assign::repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 196 · function

```
assign_detail::repeater<T> boost::assign::repeat(std::size_t sz,T r)
```

AST · строки 196–199

```
198 Возвращает assign_detail::repeater<T>( sz, r )
```

<a id="sym-1619544"></a>

## boost::assign::repeat_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 203 · function

```
assign_detail::fun_repeater<Function> boost::assign::repeat_fun(std::size_t sz,Function r)
```

AST · строки 203–206

```
205 Возвращает assign_detail::fun_repeater<Function>( sz, r )
```

<a id="sym-1619545"></a>

## boost::assign::list_inserter::list_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 223 · function

```
boost::assign::list_inserter::list_inserter(Function fun)
```

AST · строки 223–224

```
223 Инициализирует — : insert_( fun )
224 Пустое тело функции.
```

<a id="sym-1619546"></a>

## boost::assign::list_inserter::list_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 227 · function

```
boost::assign::list_inserter::list_inserter(const list_inserter<Function2,Arg> & r)
```

AST · строки 227–229

```
228 Инициализирует — : insert_( r.fun_private() )
229 Пустое тело функции.
```

<a id="sym-1619547"></a>

## boost::assign::list_inserter::list_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 231 · function

```
boost::assign::list_inserter::list_inserter(const list_inserter & r)
```

AST · строки 231–232

```
231 Инициализирует — : insert_( r.insert_ )
232 Пустое тело функции.
```

<a id="sym-1619548"></a>

## boost::assign::list_inserter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 234 · function

```
list_inserter & boost::assign::list_inserter::operator ()()
```

Границы Ctags · строки 234–238

```
236 Вызывает insert_( Argument() )
237 Возвращает *this
```

<a id="sym-1619549"></a>

## boost::assign::list_inserter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 242 · function

```
list_inserter & boost::assign::list_inserter::operator =(const T & r)
```

Границы Ctags · строки 242–246

```
244 Вызывает insert_( r )
245 Возвращает *this
```

<a id="sym-1619550"></a>

## boost::assign::list_inserter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 249 · function

```
list_inserter & boost::assign::list_inserter::operator =(assign_detail::repeater<T> r)
```

Границы Ctags · строки 249–252

```
251 Возвращает operator,( r )
```

<a id="sym-1619551"></a>

## boost::assign::list_inserter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 255 · function

```
list_inserter & boost::assign::list_inserter::operator =(const assign_detail::fun_repeater<Nullary_function> & r)
```

Границы Ctags · строки 255–258

```
257 Возвращает operator,( r )
```

<a id="sym-1619552"></a>

## boost::assign::list_inserter::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 261 · function

```
list_inserter & boost::assign::list_inserter::operator ,(const T & r)
```

Границы Ctags · строки 261–265

```
263 Вызывает insert_( r )
264 Возвращает *this
```

<a id="sym-1619553"></a>

## boost::assign::list_inserter::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 269 · function

```
list_inserter & boost::assign::list_inserter::operator ,(const assign_detail::repeater<T> & r)
```

Возвращает результат repeat с аргументами  r.sz, r.val . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 269–272

```
271 Возвращает repeat( r.sz, r.val )
```

<a id="sym-1619554"></a>

## boost::assign::list_inserter::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 275 · function

```
list_inserter & boost::assign::list_inserter::operator ,(assign_detail::repeater<T> r)
```

Возвращает результат repeat с аргументами  r.sz, r.val . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 275–278

```
277 Возвращает repeat( r.sz, r.val )
```

<a id="sym-1619555"></a>

## boost::assign::list_inserter::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 282 · function

```
list_inserter & boost::assign::list_inserter::operator ,(const assign_detail::fun_repeater<Nullary_function> & r)
```

Возвращает результат repeat_fun с аргументами  r.sz, r.val . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 282–285

```
284 Возвращает repeat_fun( r.sz, r.val )
```

<a id="sym-1619556"></a>

## boost::assign::list_inserter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 289 · function

```
list_inserter & boost::assign::list_inserter::operator =(T && r)
```

Границы Ctags · строки 289–292

```
291 Возвращает operator,(boost::forward<T>(r))
```

<a id="sym-1619557"></a>

## boost::assign::list_inserter::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 295 · function

```
list_inserter & boost::assign::list_inserter::operator ,(T && r)
```

Границы Ctags · строки 295–304

```
297 Операция — typedef BOOST_DEDUCED_TYPENAME ::boost::conditional< assign_detail::is_repeater< T >::value, repeater_arg_type, arg_type >::type tag;
302 Вызывает insert(boost::forward<T>(r), tag())
303 Возвращает *this
```

<a id="sym-1619558"></a>

## boost::assign::list_inserter::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 308 · function

```
list_inserter & boost::assign::list_inserter::operator ,(T && r)
```

Границы Ctags · строки 308–317

```
310 Операция — typedef BOOST_DEDUCED_TYPENAME ::boost::conditional< assign_detail::is_repeater< T >::value, repeater_arg_type, arg_type >::type tag;
315 Вызывает insert(tag(), boost::forward<T>(r))
316 Возвращает *this
```

<a id="sym-1619559"></a>

## boost::assign::list_inserter::repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 322 · function

```
list_inserter & boost::assign::list_inserter::repeat(std::size_t sz,T r)
```

Границы Ctags · строки 322–328

```
324 Объявляет — std::size_t i = 0;
325 Цикл с условием — while( i++ != sz )
326   Вызывает insert_( r )
327 Возвращает *this
```

<a id="sym-1619560"></a>

## boost::assign::list_inserter::repeat_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 331 · function

```
list_inserter & boost::assign::list_inserter::repeat_fun(std::size_t sz,Nullary_function fun)
```

Границы Ctags · строки 331–337

```
333 Объявляет — std::size_t i = 0;
334 Цикл с условием — while( i++ != sz )
335   Вызывает insert_( fun() )
336 Возвращает *this
```

<a id="sym-1619561"></a>

## boost::assign::list_inserter::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 340 · function

```
list_inserter & boost::assign::list_inserter::range(SinglePassIterator first,SinglePassIterator last)
```

Границы Ctags · строки 340–346

```
343 Цикл — for( ; first != last; ++first )
344   Вызывает insert_( *first )
345 Возвращает *this
```

<a id="sym-1619562"></a>

## boost::assign::list_inserter::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 349 · function

```
list_inserter & boost::assign::list_inserter::range(const SinglePassRange & r)
```

Границы Ctags · строки 349–352

```
351 Возвращает range( boost::begin(r), boost::end(r) )
```

<a id="sym-1619563"></a>

## boost::assign::list_inserter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 356 · function

```
list_inserter & boost::assign::list_inserter::operator ()(const T & t)
```

Границы Ctags · строки 356–360

```
358 Вызывает insert_( t )
359 Возвращает *this
```

<a id="sym-1619564"></a>

## boost::assign::list_inserter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 407 · function

```
list_inserter & boost::assign::list_inserter::operator ()(Ts &&...ts)
```

Границы Ctags · строки 407–411

```
409 Вызывает insert(arg_type(), boost::forward<Ts>(ts)...)
410 Возвращает *this
```

<a id="sym-1619565"></a>

## boost::assign::list_inserter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 414 · function

```
void boost::assign::list_inserter::insert(single_arg_type,T && t)
```

AST · строки 414–418

```
417 Вызывает insert_(boost::forward<T>(t))
```

<a id="sym-1619566"></a>

## boost::assign::list_inserter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 421 · function

```
void boost::assign::list_inserter::insert(single_arg_type,T1 && t1,T2 && t2,Ts &&...ts)
```

AST · строки 421–424

```
423 Вызывает insert_(Argument(boost::forward<T1>(t1), boost::forward<T2>(t2), boost::forward<Ts>(ts)...))
```

<a id="sym-1619567"></a>

## boost::assign::list_inserter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 427 · function

```
void boost::assign::list_inserter::insert(n_arg_type,Ts &&...ts)
```

AST · строки 427–430

```
429 Вызывает insert_(boost::forward<Ts>(ts)...)
```

<a id="sym-1619568"></a>

## boost::assign::list_inserter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 439 · function

```
void boost::assign::list_inserter::insert(T && r,arg_type)
```

AST · строки 439–442

```
441 Вызывает insert_( boost::forward<T>(r) )
```

<a id="sym-1619569"></a>

## boost::assign::list_inserter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 445 · function

```
void boost::assign::list_inserter::insert(assign_detail::repeater<T> r,repeater_arg_type)
```

Передаёт управление repeat с аргументами r.sz, r.val. Сам вызов записан как отдельная инструкция.

AST · строки 445–448

```
447 Вызывает repeat(r.sz, r.val)
```

<a id="sym-1619570"></a>

## boost::assign::list_inserter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 451 · function

```
void boost::assign::list_inserter::insert(const assign_detail::fun_repeater<Nullary_function> & r,repeater_arg_type)
```

Передаёт управление repeat_fun с аргументами r.sz, r.val. Сам вызов записан как отдельная инструкция.

AST · строки 451–454

```
453 Вызывает repeat_fun(r.sz, r.val)
```

<a id="sym-1619571"></a>

## boost::assign::list_inserter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 457 · function

```
void boost::assign::list_inserter::insert(repeater_arg_type,assign_detail::repeater<T> r)
```

Передаёт управление repeat с аргументами r.sz, r.val. Сам вызов записан как отдельная инструкция.

AST · строки 457–460

```
459 Вызывает repeat(r.sz, r.val)
```

<a id="sym-1619572"></a>

## boost::assign::list_inserter::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 463 · function

```
void boost::assign::list_inserter::insert(repeater_arg_type,const assign_detail::fun_repeater<Nullary_function> & r)
```

Передаёт управление repeat_fun с аргументами r.sz, r.val. Сам вызов записан как отдельная инструкция.

AST · строки 463–466

```
465 Вызывает repeat_fun(r.sz, r.val)
```

<a id="sym-1619573"></a>

## boost::assign::list_inserter::fun_private

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 471 · function

```
Function boost::assign::list_inserter::fun_private() const
```

AST · строки 471–474

```
473 Возвращает insert_
```

<a id="sym-1619574"></a>

## boost::assign::list_inserter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 478 · prototype

```
list_inserter & boost::assign::list_inserter::operator =(const list_inserter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619575"></a>

## boost::assign::make_list_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 484 · function

```
list_inserter<Function> boost::assign::make_list_inserter(Function fun)
```

AST · строки 484–487

```
486 Возвращает list_inserter< Function >( fun )
```

<a id="sym-1619576"></a>

## boost::assign::make_list_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 491 · function

```
list_inserter<Function,Argument> boost::assign::make_list_inserter(Function fun,Argument *)
```

AST · строки 491–494

```
493 Возвращает list_inserter<Function,Argument>( fun )
```

<a id="sym-1619577"></a>

## boost::assign::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 499 · function

```
list_inserter<assign_detail::call_push_back<C>,BOOST_DEDUCED_TYPENAME C::value_type> boost::assign::push_back(C & c)
```

AST с фрагментами · строки 499–504

```
501 Объявляет — static BOOST_DEDUCED_TYPENAME C::value_type* p = 0;
502 Возвращает make_list_inserter( assign_detail::call_push_back<C>( c ), p )
```

<a id="sym-1619578"></a>

## boost::assign::push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 509 · function

```
list_inserter<assign_detail::call_push_front<C>,BOOST_DEDUCED_TYPENAME C::value_type> boost::assign::push_front(C & c)
```

AST с фрагментами · строки 509–514

```
511 Объявляет — static BOOST_DEDUCED_TYPENAME C::value_type* p = 0;
512 Возвращает make_list_inserter( assign_detail::call_push_front<C>( c ), p )
```

<a id="sym-1619579"></a>

## boost::assign::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 519 · function

```
list_inserter<assign_detail::call_insert<C>,BOOST_DEDUCED_TYPENAME C::value_type> boost::assign::insert(C & c)
```

AST с фрагментами · строки 519–524

```
521 Объявляет — static BOOST_DEDUCED_TYPENAME C::value_type* p = 0;
522 Возвращает make_list_inserter( assign_detail::call_insert<C>( c ), p )
```

<a id="sym-1619580"></a>

## boost::assign::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 529 · function

```
list_inserter<assign_detail::call_push<C>,BOOST_DEDUCED_TYPENAME C::value_type> boost::assign::push(C & c)
```

AST с фрагментами · строки 529–534

```
531 Объявляет — static BOOST_DEDUCED_TYPENAME C::value_type* p = 0;
532 Возвращает make_list_inserter( assign_detail::call_push<C>( c ), p )
```

<a id="sym-1619581"></a>

## boost::assign::add_edge

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_inserter.hpp, строка 538 · function

```
list_inserter<assign_detail::call_add_edge<C>> boost::assign::add_edge(C & c)
```

AST · строки 538–541

```
540 Возвращает make_list_inserter( assign_detail::call_add_edge<C>( c ) )
```

<a id="sym-1619582"></a>

## boost::assign_detail::assign_is_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 93 · prototype

```
type_traits::yes_type boost::assign_detail::assign_is_array(const array<T,sz> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619583"></a>

## boost::assign_detail::assign_is_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 96 · prototype

```
type_traits::yes_type boost::assign_detail::assign_is_array(const std::array<T,sz> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619584"></a>

## boost::assign_detail::assign_is_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 98 · prototype

```
type_traits::no_type boost::assign_detail::assign_is_array(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619585"></a>

## boost::assign_detail::assign_is_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 100 · prototype

```
type_traits::yes_type boost::assign_detail::assign_is_pair(const std::pair<T,U> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619586"></a>

## boost::assign_detail::assign_is_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 101 · prototype

```
type_traits::no_type boost::assign_detail::assign_is_pair(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619587"></a>

## boost::assign_detail::converter::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 149 · function

```
iterator boost::assign_detail::converter::begin() const
```

AST · строки 149–152

```
151 Возвращает static_cast<const DerivedTAssign*>(this)->begin()
```

<a id="sym-1619588"></a>

## boost::assign_detail::converter::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 154 · function

```
iterator boost::assign_detail::converter::end() const
```

AST · строки 154–157

```
156 Возвращает static_cast<const DerivedTAssign*>(this)->end()
```

<a id="sym-1619589"></a>

## boost::assign_detail::converter::convert_to_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 162 · function

```
Container boost::assign_detail::converter::convert_to_container() const
```

AST с фрагментами · строки 162–173

```
164 Объявляет — static Container* c = 0;
165 Фрагмент с неоднозначным синтаксисом — BOOST_STATIC_CONSTANT( bool, is_array_flag = sizeof( assign_detail::assign_is_array( c ) ) == sizeof( type_traits::yes_type ) )
166 Операция — ;
168 Операция — typedef BOOST_DEDUCED_TYPENAME ::boost::conditional< is_array_flag, array_type_tag, default_type_tag >::type tag_type;
172 Возвращает convert<Container>( c, tag_type() )
```

<a id="sym-1619590"></a>

## boost::assign_detail::converter::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 178 · function

```
Container boost::assign_detail::converter::convert(const Container *,default_type_tag) const
```

AST с фрагментами · строки 178–195

```
181 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_DINKUMWARE_STDLIB, == 1)
183   Объявляет — Container result;
184   Объявляет — iterator it = begin(), e = end();
186   Цикл с условием — while( it != e )
188     Вызывает result.insert( result.end(), *it )
189     Операция — ++it
191   Возвращает result
192   Ветка препроцессора — #else
193     Возвращает Container( begin(), end() )
```

<a id="sym-1619591"></a>

## boost::assign_detail::converter::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 198 · function

```
Array boost::assign_detail::converter::convert(const Array *,array_type_tag) const
```

AST с фрагментами · строки 198–218

```
200 Операция — typedef BOOST_DEDUCED_TYPENAME Array::value_type value_type;
202 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_INTEL, <= 910 ) || BOOST_WORKAROUND(__SUNPRO_CC, <= 0x5100 )
203   Объявляет — BOOST_DEDUCED_TYPENAME remove_const<Array>::type ar;
204   Ветка препроцессора — #else
205     Объявляет — Array ar;
207 Объявляет — const std::size_t sz = ar.size();
208 Если ( sz < static_cast<const DerivedTAssign*>(this)->size() )
209   Вызывает BOOST_THROW_EXCEPTION( assign::assignment_exception( "array initialized with too many elements" ) )
210 Объявляет — std::size_t n = 0;
211 Объявляет — iterator i = begin(), e = end();
213 Цикл — for( ; i != e; ++i, ++n )
214   Записывает в ar[n] значение *i
215 Цикл — for( ; n < sz; ++n )
216   Записывает в ar[n] значение value_type()
217 Возвращает ar
```

<a id="sym-1619592"></a>

## boost::assign_detail::converter::convert_to_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 221 · function

```
Adapter boost::assign_detail::converter::convert_to_adapter(const Adapter * =0) const
```

AST · строки 221–229

```
223 Объявляет — Adapter a;
224 Объявляет — iterator i = begin(), e = end();
226 Цикл — for( ; i != e; ++i )
227   Вызывает a.push( *i )
228 Возвращает a
```

<a id="sym-1619593"></a>

## boost::assign_detail::converter::adapter_converter::adapter_converter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 238 · function

```
boost::assign_detail::converter::adapter_converter::adapter_converter(const converter & this_)
```

AST · строки 238–239

```
238 Инициализирует — : gl( this_ )
239 Пустое тело функции.
```

<a id="sym-1619594"></a>

## boost::assign_detail::converter::adapter_converter::adapter_converter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 241 · function

```
boost::assign_detail::converter::adapter_converter::adapter_converter(const adapter_converter & r)
```

AST · строки 241–243

```
242 Инициализирует — : gl( r.gl )
243 Пустое тело функции.
```

<a id="sym-1619595"></a>

## boost::assign_detail::converter::adapter_converter::operator Adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 246 · function

```
boost::assign_detail::converter::adapter_converter::operator Adapter() const
```

Границы Ctags · строки 246–249

```
248 Возвращает gl.convert_to_adapter<Adapter>()
```

<a id="sym-1619596"></a>

## boost::assign_detail::converter::to_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 254 · function

```
Container boost::assign_detail::converter::to_container(Container & c) const
```

AST · строки 254–257

```
256 Возвращает convert( &c, default_type_tag() )
```

<a id="sym-1619597"></a>

## boost::assign_detail::converter::to_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 259 · function

```
adapter_converter boost::assign_detail::converter::to_adapter() const
```

Возвращает результат adapter_converter с аргументами  *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает adapter_converter( *this )
```

<a id="sym-1619598"></a>

## boost::assign_detail::converter::to_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 265 · function

```
Adapter boost::assign_detail::converter::to_adapter(Adapter & a) const
```

Возвращает результат this->convert_to_adapter с аргументами  &a . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает this->convert_to_adapter( &a )
```

<a id="sym-1619599"></a>

## boost::assign_detail::converter::to_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 271 · function

```
Array boost::assign_detail::converter::to_array(Array & a) const
```

AST · строки 271–274

```
273 Возвращает convert( &a, array_type_tag() )
```

<a id="sym-1619600"></a>

## boost::assign_detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 278 · function

```
bool boost::assign_detail::operator ==(const converter<T,I> & l,const Range & r)
```

AST · строки 278–281

```
280 Возвращает ::boost::iterator_range_detail::equal( l, r )
```

<a id="sym-1619601"></a>

## boost::assign_detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 284 · function

```
bool boost::assign_detail::operator ==(const Range & l,const converter<T,I> & r)
```

Результат определяет оператор == для левого операнда r и правого операнда l.

AST · строки 284–287

```
286 Возвращает r == l
```

<a id="sym-1619602"></a>

## boost::assign_detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 290 · function

```
bool boost::assign_detail::operator !=(const converter<T,I> & l,const Range & r)
```

AST · строки 290–293

```
292 Возвращает !( l == r )
```

<a id="sym-1619603"></a>

## boost::assign_detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 296 · function

```
bool boost::assign_detail::operator !=(const Range & l,const converter<T,I> & r)
```

AST · строки 296–299

```
298 Возвращает !( l == r )
```

<a id="sym-1619604"></a>

## boost::assign_detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 302 · function

```
bool boost::assign_detail::operator <(const converter<T,I> & l,const Range & r)
```

AST · строки 302–305

```
304 Возвращает ::boost::iterator_range_detail::less_than( l, r )
```

<a id="sym-1619605"></a>

## boost::assign_detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 308 · function

```
bool boost::assign_detail::operator <(const Range & l,const converter<T,I> & r)
```

AST · строки 308–311

```
310 Возвращает ::boost::iterator_range_detail::less_than( l, r )
```

<a id="sym-1619606"></a>

## boost::assign_detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 314 · function

```
bool boost::assign_detail::operator >(const converter<T,I> & l,const Range & r)
```

Результат определяет оператор < для левого операнда r и правого операнда l.

AST · строки 314–317

```
316 Возвращает r < l
```

<a id="sym-1619607"></a>

## boost::assign_detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 320 · function

```
bool boost::assign_detail::operator >(const Range & l,const converter<T,I> & r)
```

Результат определяет оператор < для левого операнда r и правого операнда l.

AST · строки 320–323

```
322 Возвращает r < l
```

<a id="sym-1619608"></a>

## boost::assign_detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 326 · function

```
bool boost::assign_detail::operator <=(const converter<T,I> & l,const Range & r)
```

AST · строки 326–329

```
328 Возвращает !( l > r )
```

<a id="sym-1619609"></a>

## boost::assign_detail::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 332 · function

```
bool boost::assign_detail::operator <=(const Range & l,const converter<T,I> & r)
```

AST · строки 332–335

```
334 Возвращает !( l > r )
```

<a id="sym-1619610"></a>

## boost::assign_detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 338 · function

```
bool boost::assign_detail::operator >=(const converter<T,I> & l,const Range & r)
```

AST · строки 338–341

```
340 Возвращает !( l < r )
```

<a id="sym-1619611"></a>

## boost::assign_detail::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 344 · function

```
bool boost::assign_detail::operator >=(const Range & l,const converter<T,I> & r)
```

AST · строки 344–347

```
346 Возвращает !( l < r )
```

<a id="sym-1619612"></a>

## boost::assign_detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 351 · function

```
std::basic_ostream<Elem,Traits> & boost::assign_detail::operator <<(std::basic_ostream<Elem,Traits> & Os,const converter<T,I> & r)
```

AST · строки 351–355

```
354 Возвращает Os << ::boost::make_iterator_range( r.begin(), r.end() )
```

<a id="sym-1619613"></a>

## boost::assign_detail::generic_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 379 · function

```
iterator boost::assign_detail::generic_list::begin() const
```

Возвращает результат values_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–379

```
379 Возвращает values_.begin()
```

<a id="sym-1619614"></a>

## boost::assign_detail::generic_list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 380 · function

```
iterator boost::assign_detail::generic_list::end() const
```

Возвращает результат values_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–380

```
380 Возвращает values_.end()
```

<a id="sym-1619615"></a>

## boost::assign_detail::generic_list::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 381 · function

```
bool boost::assign_detail::generic_list::empty() const
```

Возвращает результат values_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–381

```
381 Возвращает values_.empty()
```

<a id="sym-1619616"></a>

## boost::assign_detail::generic_list::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 382 · function

```
size_type boost::assign_detail::generic_list::size() const
```

Возвращает результат values_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–382

```
382 Возвращает values_.size()
```

<a id="sym-1619617"></a>

## boost::assign_detail::generic_list::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 386 · function

```
void boost::assign_detail::generic_list::push_back(value_type r)
```

Передаёт управление values_.push_back с аргументами  r . Сам вызов записан как отдельная инструкция.

AST · строки 386–386

```
386 Вызывает values_.push_back( r )
```

<a id="sym-1619618"></a>

## boost::assign_detail::generic_list::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 392 · function

```
generic_list & boost::assign_detail::generic_list::operator ,(const Ty & u)
```

Границы Ctags · строки 392–396

```
394 Вызывает this->push_back( u )
395 Возвращает *this
```

<a id="sym-1619619"></a>

## boost::assign_detail::generic_list::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 400 · function

```
generic_list & boost::assign_detail::generic_list::operator ,(Ty && u)
```

Границы Ctags · строки 400–404

```
402 Вызывает this->push_back( boost::move(u) )
403 Возвращает *this
```

<a id="sym-1619620"></a>

## boost::assign_detail::generic_list::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 406 · function

```
generic_list & boost::assign_detail::generic_list::operator ()(const Ty & u)
```

Границы Ctags · строки 406–410

```
408 Вызывает this->push_back( u )
409 Возвращает *this
```

<a id="sym-1619621"></a>

## boost::assign_detail::generic_list::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 414 · function

```
generic_list & boost::assign_detail::generic_list::operator ()(Ty && u)
```

Границы Ctags · строки 414–418

```
416 Вызывает this->push_back( boost::move(u) )
417 Возвращает *this
```

<a id="sym-1619622"></a>

## boost::assign_detail::generic_list::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 421 · function

```
generic_list & boost::assign_detail::generic_list::operator ()()
```

Границы Ctags · строки 421–425

```
423 Вызывает this->push_back( Ty() )
424 Возвращает *this
```

<a id="sym-1619623"></a>

## boost::assign_detail::generic_list::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 453 · function

```
generic_list & boost::assign_detail::generic_list::operator ()(U0 && u0,U1 && u1,Us &&...us)
```

Границы Ctags · строки 453–457

```
455 Вызывает this->push_back(Ty(boost::forward<U0>(u0), boost::forward<U1>(u1), boost::forward<Us>(us)...))
456 Возвращает *this
```

<a id="sym-1619624"></a>

## boost::assign_detail::generic_list::repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 461 · function

```
generic_list & boost::assign_detail::generic_list::repeat(std::size_t sz,U u)
```

Границы Ctags · строки 461–467

```
463 Объявляет — std::size_t i = 0;
464 Цикл с условием — while( i++ != sz )
465   Вызывает this->push_back( u )
466 Возвращает *this
```

<a id="sym-1619625"></a>

## boost::assign_detail::generic_list::repeat_fun

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 470 · function

```
generic_list & boost::assign_detail::generic_list::repeat_fun(std::size_t sz,Nullary_function fun)
```

Границы Ctags · строки 470–476

```
472 Объявляет — std::size_t i = 0;
473 Цикл с условием — while( i++ != sz )
474   Вызывает this->push_back( fun() )
475 Возвращает *this
```

<a id="sym-1619626"></a>

## boost::assign_detail::generic_list::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 479 · function

```
generic_list & boost::assign_detail::generic_list::range(SinglePassIterator first,SinglePassIterator last)
```

Границы Ctags · строки 479–485

```
482 Цикл — for( ; first != last; ++first )
483   Вызывает this->push_back( *first )
484 Возвращает *this
```

<a id="sym-1619627"></a>

## boost::assign_detail::generic_list::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 488 · function

```
generic_list & boost::assign_detail::generic_list::range(const SinglePassRange & r)
```

Границы Ctags · строки 488–491

```
490 Возвращает range( boost::begin(r), boost::end(r) )
```

<a id="sym-1619628"></a>

## boost::assign_detail::generic_list::operator Container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 499 · function

```
boost::assign_detail::generic_list::operator Container() const
```

Границы Ctags с фрагментами · строки 499–502

```
501 Возвращает this-> BOOST_NESTED_TEMPLATE
501 Вызывает convert_to_container<Container>()
```

<a id="sym-1619629"></a>

## boost::assign_detail::generic_list::operator Container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 508 · function

```
boost::assign_detail::generic_list::operator Container() const
```

Границы Ctags с фрагментами · строки 508–511

```
510 Возвращает this-> BOOST_NESTED_TEMPLATE
510 Вызывает convert_to_container<Container>()
```

<a id="sym-1619630"></a>

## boost::assign_detail::generic_list::operator Container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 519 · function

```
boost::assign_detail::generic_list::operator Container() const
```

Границы Ctags с фрагментами · строки 519–522

```
521 Возвращает this-> BOOST_NESTED_TEMPLATE
521 Вызывает convert_to_container<Container>()
```

<a id="sym-1619631"></a>

## boost::assign_detail::generic_list::operator Container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 525 · function

```
boost::assign_detail::generic_list::operator Container() const
```

Границы Ctags с фрагментами · строки 525–528

```
527 Возвращает this-> BOOST_NESTED_TEMPLATE
527 Вызывает convert_to_container<Container>()
```

<a id="sym-1619632"></a>

## boost::assign_detail::assign_reference::assign_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 539 · function

```
boost::assign_detail::assign_reference::assign_reference()
```

AST · строки 539–540

```
539 Инициализирует — : ref_(0)
540 Пустое тело функции.
```

<a id="sym-1619633"></a>

## boost::assign_detail::assign_reference::assign_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 542 · function

```
boost::assign_detail::assign_reference::assign_reference(T & r)
```

AST · строки 542–543

```
542 Инициализирует — : ref_(&r)
543 Пустое тело функции.
```

<a id="sym-1619634"></a>

## boost::assign_detail::assign_reference::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 545 · function

```
void boost::assign_detail::assign_reference::operator =(T & r)
```

AST · строки 545–548

```
547 Записывает в ref_ значение &r
```

<a id="sym-1619635"></a>

## boost::assign_detail::assign_reference::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 550 · function

```
boost::assign_detail::assign_reference::operator T&() const
```

Границы Ctags · строки 550–553

```
552 Возвращает *ref_
```

<a id="sym-1619636"></a>

## boost::assign_detail::assign_reference::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 555 · function

```
void boost::assign_detail::assign_reference::swap(assign_reference & r)
```

Передаёт управление std::swap с аргументами  *ref_, *r.ref_ . Сам вызов записан как отдельная инструкция.

AST · строки 555–558

```
557 Вызывает std::swap( *ref_, *r.ref_ )
```

<a id="sym-1619637"></a>

## boost::assign_detail::assign_reference::get_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 560 · function

```
T & boost::assign_detail::assign_reference::get_ref() const
```

Границы Ctags · строки 560–563

```
562 Возвращает *ref_
```

<a id="sym-1619638"></a>

## boost::assign_detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 571 · function

```
bool boost::assign_detail::operator <(const assign_reference<T> & l,const assign_reference<T> & r)
```

AST · строки 571–575

```
574 Возвращает l.get_ref() < r.get_ref()
```

<a id="sym-1619639"></a>

## boost::assign_detail::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 578 · function

```
bool boost::assign_detail::operator >(const assign_reference<T> & l,const assign_reference<T> & r)
```

AST · строки 578–582

```
581 Возвращает l.get_ref() > r.get_ref()
```

<a id="sym-1619640"></a>

## boost::assign_detail::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 585 · function

```
void boost::assign_detail::swap(assign_reference<T> & l,assign_reference<T> & r)
```

Передаёт управление l.swap с аргументами  r . Сам вызов записан как отдельная инструкция.

AST · строки 585–589

```
588 Вызывает l.swap( r )
```

<a id="sym-1619641"></a>

## boost::assign_detail::static_generic_list::static_generic_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 608 · function

```
boost::assign_detail::static_generic_list::static_generic_list(T & r)
```

AST · строки 608–612

```
608 Инициализирует — : current_(1)
611 Записывает в refs_[0] значение r
```

<a id="sym-1619642"></a>

## boost::assign_detail::static_generic_list::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 614 · function

```
static_generic_list & boost::assign_detail::static_generic_list::operator ()(T & r)
```

Границы Ctags · строки 614–618

```
616 Вызывает insert( r )
617 Возвращает *this
```

<a id="sym-1619643"></a>

## boost::assign_detail::static_generic_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 620 · function

```
iterator boost::assign_detail::static_generic_list::begin() const
```

AST · строки 620–623

```
622 Возвращает &refs_[0]
```

<a id="sym-1619644"></a>

## boost::assign_detail::static_generic_list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 625 · function

```
iterator boost::assign_detail::static_generic_list::end() const
```

AST · строки 625–628

```
627 Возвращает &refs_[current_]
```

<a id="sym-1619645"></a>

## boost::assign_detail::static_generic_list::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 630 · function

```
size_type boost::assign_detail::static_generic_list::size() const
```

AST · строки 630–633

```
632 Возвращает static_cast<size_type>( current_ )
```

<a id="sym-1619646"></a>

## boost::assign_detail::static_generic_list::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 635 · function

```
bool boost::assign_detail::static_generic_list::empty() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 635–638

```
637 Возвращает false
```

<a id="sym-1619647"></a>

## boost::assign_detail::static_generic_list::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 641 · function

```
static_generic_list & boost::assign_detail::static_generic_list::range(ForwardIterator first,ForwardIterator last)
```

Границы Ctags · строки 641–647

```
644 Цикл — for( ; first != last; ++first )
645   Вызывает this->insert( *first )
646 Возвращает *this
```

<a id="sym-1619648"></a>

## boost::assign_detail::static_generic_list::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 650 · function

```
static_generic_list & boost::assign_detail::static_generic_list::range(ForwardRange & r)
```

Границы Ctags · строки 650–653

```
652 Возвращает range( boost::begin(r), boost::end(r) )
```

<a id="sym-1619649"></a>

## boost::assign_detail::static_generic_list::range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 656 · function

```
static_generic_list & boost::assign_detail::static_generic_list::range(const ForwardRange & r)
```

Границы Ctags · строки 656–659

```
658 Возвращает range( boost::begin(r), boost::end(r) )
```

<a id="sym-1619650"></a>

## boost::assign_detail::static_generic_list::operator Container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 665 · function

```
boost::assign_detail::static_generic_list::operator Container() const
```

Границы Ctags с фрагментами · строки 665–668

```
667 Возвращает this-> BOOST_NESTED_TEMPLATE
667 Вызывает convert_to_container<Container>()
```

<a id="sym-1619651"></a>

## boost::assign_detail::static_generic_list::operator Container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 674 · function

```
boost::assign_detail::static_generic_list::operator Container() const
```

Границы Ctags с фрагментами · строки 674–677

```
676 Возвращает this-> BOOST_NESTED_TEMPLATE
676 Вызывает convert_to_container<Container>()
```

<a id="sym-1619652"></a>

## boost::assign_detail::static_generic_list::operator Container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 685 · function

```
boost::assign_detail::static_generic_list::operator Container() const
```

Границы Ctags с фрагментами · строки 685–688

```
687 Возвращает this-> BOOST_NESTED_TEMPLATE
687 Вызывает convert_to_container<Container>()
```

<a id="sym-1619653"></a>

## boost::assign_detail::static_generic_list::operator Container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 691 · function

```
boost::assign_detail::static_generic_list::operator Container() const
```

Границы Ctags с фрагментами · строки 691–694

```
693 Возвращает this-> BOOST_NESTED_TEMPLATE
693 Вызывает convert_to_container<Container>()
```

<a id="sym-1619654"></a>

## boost::assign_detail::static_generic_list::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 698 · function

```
void boost::assign_detail::static_generic_list::insert(T & r)
```

AST · строки 698–702

```
700 Записывает в refs_[current_] значение r
701 Операция — ++current_
```

<a id="sym-1619655"></a>

## boost::assign_detail::static_generic_list::static_generic_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 704 · prototype

```
boost::assign_detail::static_generic_list::static_generic_list()
```

Реализация для этой записи пока не установлена.

<a id="sym-1619656"></a>

## boost::assign::list_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 716 · function

```
assign_detail::generic_list<BOOST_DEDUCED_TYPENAME assign_detail::assign_decay<T>::type> boost::assign::list_of()
```

AST с фрагментами · строки 716–721

```
718 Объявляет — assign_detail::generic_list<BOOST_DEDUCED_TYPENAME assign_detail::assign_decay<T>::type> gl;
719 Вызывает gl()
720 Возвращает gl
```

<a id="sym-1619657"></a>

## boost::assign::list_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 727 · function

```
assign_detail::generic_list<T> boost::assign::list_of(const T & t)
```

AST · строки 727–730

```
729 Возвращает assign_detail::generic_list<T>()( t )
```

<a id="sym-1619658"></a>

## boost::assign::list_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 736 · function

```
assign_detail::generic_list<BOOST_DEDUCED_TYPENAME assign_detail::assign_decay<T>::type> boost::assign::list_of(T && t)
```

AST с фрагментами · строки 736–741

```
738 Объявляет — assign_detail::generic_list<BOOST_DEDUCED_TYPENAME assign_detail::assign_decay<T>::type> gl;
739 Вызывает gl(boost::forward<T>(t))
740 Возвращает gl
```

<a id="sym-1619659"></a>

## boost::assign::ref_list_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 747 · function

```
assign_detail::static_generic_list<BOOST_DEDUCED_TYPENAME assign_detail::assign_decay<T>::type,N> boost::assign::ref_list_of(T & t)
```

AST с фрагментами · строки 747–750

```
749 Возвращает assign_detail::static_generic_list<BOOST_DEDUCED_TYPENAME assign_detail::assign_decay<T>::type,N>( t )
```

<a id="sym-1619660"></a>

## boost::assign::cref_list_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 754 · function

```
assign_detail::static_generic_list<const BOOST_DEDUCED_TYPENAME assign_detail::assign_decay<T>::type,N> boost::assign::cref_list_of(const T & t)
```

AST с фрагментами · строки 754–757

```
756 Возвращает assign_detail::static_generic_list<const BOOST_DEDUCED_TYPENAME assign_detail::assign_decay<T>::type,N>( t )
```

<a id="sym-1619661"></a>

## boost::assign::list_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 788 · function

```
assign_detail::generic_list<BOOST_DEDUCED_TYPENAME assign_detail::assign_decay<T>::type> boost::assign::list_of(U && u,Us &&...us)
```

AST с фрагментами · строки 788–793

```
790 Объявляет — assign_detail::generic_list<BOOST_DEDUCED_TYPENAME assign_detail::assign_decay<T>::type> gl;
791 Вызывает gl(boost::forward<U>(u), boost::forward<Us>(us)...)
792 Возвращает gl
```

<a id="sym-1619662"></a>

## boost::assign::tuple_list_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 798 · function

```
assign_detail::generic_list<tuple<U,Us...>> boost::assign::tuple_list_of(U u,Us...us)
```

AST · строки 798–803

```
800 Объявляет — assign_detail::generic_list< tuple<U, Us...> > gl;
801 Вызывает gl(tuple<U, Us...>(u, us...))
802 Возвращает gl
```

<a id="sym-1619663"></a>

## boost::assign::map_list_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 812 · function

```
assign_detail::generic_list<std::pair<BOOST_DEDUCED_TYPENAME assign_detail::assign_decay<Key>::type,BOOST_DEDUCED_TYPENAME assign_detail::assign_decay<T>::type>> boost::assign::map_list_of(const Key & k,const T & t)
```

Границы Ctags с фрагментами · строки 812–817

```
814 Операция — typedef BOOST_DEDUCED_TYPENAME assign_detail::assign_decay<Key>::type k_type;
815 Операция — typedef BOOST_DEDUCED_TYPENAME assign_detail::assign_decay<T>::type t_type;
816 Возвращает assign_detail::generic_list< std::pair<k_type,t_type> >()( k, t )
```

<a id="sym-1619664"></a>

## boost::assign::pair_list_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/list_of.hpp, строка 825 · function

```
assign_detail::generic_list<std::pair<BOOST_DEDUCED_TYPENAME assign_detail::assign_decay<F>::type,BOOST_DEDUCED_TYPENAME assign_detail::assign_decay<S>::type>> boost::assign::pair_list_of(const F & f,const S & s)
```

Возвращает результат map_list_of с аргументами  f, s . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 825–828

```
827 Возвращает map_list_of( f, s )
```

<a id="sym-1619665"></a>

## boost::assign::ptr_list_inserter::ptr_list_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_inserter.hpp, строка 45 · function

```
boost::assign::ptr_list_inserter::ptr_list_inserter(Function fun)
```

AST · строки 45–46

```
45 Инициализирует — : insert_( fun )
46 Пустое тело функции.
```

<a id="sym-1619666"></a>

## boost::assign::ptr_list_inserter::ptr_list_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_inserter.hpp, строка 49 · function

```
boost::assign::ptr_list_inserter::ptr_list_inserter(const ptr_list_inserter<Function2,Obj2> & r)
```

AST · строки 49–51

```
50 Инициализирует — : insert_( r.fun_private() )
51 Пустое тело функции.
```

<a id="sym-1619667"></a>

## boost::assign::ptr_list_inserter::ptr_list_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_inserter.hpp, строка 53 · function

```
boost::assign::ptr_list_inserter::ptr_list_inserter(const ptr_list_inserter & r)
```

AST · строки 53–54

```
53 Инициализирует — : insert_( r.insert_ )
54 Пустое тело функции.
```

<a id="sym-1619668"></a>

## boost::assign::ptr_list_inserter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_inserter.hpp, строка 58 · function

```
ptr_list_inserter & boost::assign::ptr_list_inserter::operator ()()
```

Границы Ctags · строки 58–62

```
60 Вызывает insert_( new obj_type() )
61 Возвращает *this
```

<a id="sym-1619669"></a>

## boost::assign::ptr_list_inserter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_inserter.hpp, строка 65 · function

```
ptr_list_inserter & boost::assign::ptr_list_inserter::operator ()(const T & t)
```

Границы Ctags · строки 65–69

```
67 Вызывает insert_( new obj_type(t) )
68 Возвращает *this
```

<a id="sym-1619670"></a>

## boost::assign::ptr_list_inserter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_inserter.hpp, строка 94 · function

```
ptr_list_inserter & boost::assign::ptr_list_inserter::operator ()(Ts &&...ts)
```

Границы Ctags · строки 94–98

```
96 Вызывает insert_(new obj_type(boost::forward<Ts>(ts)...))
97 Возвращает *this
```

<a id="sym-1619671"></a>

## boost::assign::ptr_list_inserter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_inserter.hpp, строка 104 · prototype

```
ptr_list_inserter & boost::assign::ptr_list_inserter::operator =(const ptr_list_inserter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619672"></a>

## boost::assign::make_ptr_list_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_inserter.hpp, строка 110 · function

```
ptr_list_inserter<Function,Obj> boost::assign::make_ptr_list_inserter(Function fun)
```

AST · строки 110–113

```
112 Возвращает ptr_list_inserter< Function, Obj >( fun )
```

<a id="sym-1619673"></a>

## boost::assign::ptr_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_inserter.hpp, строка 118 · function

```
ptr_list_inserter<assign_detail::call_push_back<C>,BOOST_DEDUCED_TYPENAME C::reference> boost::assign::ptr_push_back(C & c)
```

AST с фрагментами · строки 118–122

```
120 Возвращает make_ptr_list_inserter<BOOST_DEDUCED_TYPENAME C::reference> ( assign_detail::call_push_back<C>( c ) )
```

<a id="sym-1619674"></a>

## boost::assign::ptr_push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_inserter.hpp, строка 128 · function

```
ptr_list_inserter<assign_detail::call_push_back<C>,T> boost::assign::ptr_push_back(C & c)
```

AST · строки 128–132

```
130 Возвращает make_ptr_list_inserter<T>( assign_detail::call_push_back<C>( c ) )
```

<a id="sym-1619675"></a>

## boost::assign::ptr_push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_inserter.hpp, строка 139 · function

```
ptr_list_inserter<assign_detail::call_push_front<C>,BOOST_DEDUCED_TYPENAME C::reference> boost::assign::ptr_push_front(C & c)
```

AST с фрагментами · строки 139–143

```
141 Возвращает make_ptr_list_inserter<BOOST_DEDUCED_TYPENAME C::reference> ( assign_detail::call_push_front<C>( c ) )
```

<a id="sym-1619676"></a>

## boost::assign::ptr_push_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_inserter.hpp, строка 149 · function

```
ptr_list_inserter<assign_detail::call_push_front<C>,T> boost::assign::ptr_push_front(C & c)
```

AST · строки 149–153

```
151 Возвращает make_ptr_list_inserter<T>( assign_detail::call_push_front<C>( c ) )
```

<a id="sym-1619677"></a>

## boost::assign::ptr_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_inserter.hpp, строка 160 · function

```
ptr_list_inserter<assign_detail::call_insert<C>,BOOST_DEDUCED_TYPENAME C::reference> boost::assign::ptr_insert(C & c)
```

AST с фрагментами · строки 160–164

```
162 Возвращает make_ptr_list_inserter<BOOST_DEDUCED_TYPENAME C::reference> ( assign_detail::call_insert<C>( c ) )
```

<a id="sym-1619678"></a>

## boost::assign::ptr_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_inserter.hpp, строка 170 · function

```
ptr_list_inserter<assign_detail::call_insert<C>,T> boost::assign::ptr_insert(C & c)
```

AST · строки 170–173

```
172 Возвращает make_ptr_list_inserter<T>( assign_detail::call_insert<C>( c ) )
```

<a id="sym-1619679"></a>

## boost::assign_detail::generic_ptr_list::generic_ptr_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_of.hpp, строка 68 · function

```
boost::assign_detail::generic_ptr_list::generic_ptr_list()
```

AST · строки 68–69

```
68 Инициализирует — : values_( 32u )
69 Пустое тело функции.
```

<a id="sym-1619680"></a>

## boost::assign_detail::generic_ptr_list::generic_ptr_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_of.hpp, строка 71 · function

```
boost::assign_detail::generic_ptr_list::generic_ptr_list(release_type r)
```

AST · строки 71–72

```
71 Инициализирует — : values_(r)
72 Пустое тело функции.
```

<a id="sym-1619681"></a>

## boost::assign_detail::generic_ptr_list::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_of.hpp, строка 74 · function

```
release_type boost::assign_detail::generic_ptr_list::release()
```

Возвращает результат values_.release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает values_.release()
```

<a id="sym-1619682"></a>

## boost::assign_detail::generic_ptr_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_of.hpp, строка 80 · function

```
iterator boost::assign_detail::generic_ptr_list::begin() const
```

Возвращает результат values_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает values_.begin()
```

<a id="sym-1619683"></a>

## boost::assign_detail::generic_ptr_list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_of.hpp, строка 81 · function

```
iterator boost::assign_detail::generic_ptr_list::end() const
```

Возвращает результат values_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает values_.end()
```

<a id="sym-1619684"></a>

## boost::assign_detail::generic_ptr_list::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_of.hpp, строка 82 · function

```
bool boost::assign_detail::generic_ptr_list::empty() const
```

Возвращает результат values_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает values_.empty()
```

<a id="sym-1619685"></a>

## boost::assign_detail::generic_ptr_list::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_of.hpp, строка 83 · function

```
size_type boost::assign_detail::generic_ptr_list::size() const
```

Возвращает результат values_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает values_.size()
```

<a id="sym-1619686"></a>

## boost::assign_detail::generic_ptr_list::operator impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_of.hpp, строка 87 · function

```
boost::assign_detail::generic_ptr_list::operator impl_type() const
```

Границы Ctags · строки 87–90

```
89 Возвращает values_
```

<a id="sym-1619687"></a>

## boost::assign_detail::generic_ptr_list::operator Seq<U,CA,A>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_of.hpp, строка 94 · function

```
boost::assign_detail::generic_ptr_list::operator Seq<U,CA,A>() const
```

Границы Ctags · строки 94–100

```
96 Объявляет — Seq<U,CA,A> result;
97 Вызывает result.transfer( result.end(), values_ )
98 Вызывает BOOST_ASSERT( empty() )
99 Возвращает result
```

<a id="sym-1619688"></a>

## boost::assign_detail::generic_ptr_list::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_of.hpp, строка 108 · function

```
std::unique_ptr<PtrContainer> boost::assign_detail::generic_ptr_list::convert(const PtrContainer * c) const
```

AST · строки 108–119

```
110 Ветка препроцессора — #if defined(BOOST_NO_AUTO_PTR)
111   Объявляет — std::unique_ptr<PtrContainer> res( new PtrContainer() );
112   Ветка препроцессора — #else
113     Объявляет — std::auto_ptr<PtrContainer> res( new PtrContainer() );
115 Цикл с условием — while( !empty() )
116   Вызывает res->insert( res->end(), values_.pop_back().release() )
118 Возвращает res
```

<a id="sym-1619689"></a>

## boost::assign_detail::generic_ptr_list::to_container

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_of.hpp, строка 127 · function

```
std::unique_ptr<PtrContainer> boost::assign_detail::generic_ptr_list::to_container(const PtrContainer & c) const
```

Возвращает результат convert с аргументами  &c . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает convert( &c )
```

<a id="sym-1619690"></a>

## boost::assign_detail::generic_ptr_list::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_of.hpp, строка 133 · function

```
void boost::assign_detail::generic_ptr_list::push_back(T * r)
```

Передаёт управление values_.push_back с аргументами  r . Сам вызов записан как отдельная инструкция.

AST · строки 133–133

```
133 Вызывает values_.push_back( r )
```

<a id="sym-1619691"></a>

## boost::assign_detail::generic_ptr_list::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_of.hpp, строка 138 · function

```
generic_ptr_list & boost::assign_detail::generic_ptr_list::operator ()()
```

Границы Ctags · строки 138–142

```
140 Вызывает this->push_back( new T() )
141 Возвращает *this
```

<a id="sym-1619692"></a>

## boost::assign_detail::generic_ptr_list::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_of.hpp, строка 145 · function

```
generic_ptr_list & boost::assign_detail::generic_ptr_list::operator ()(const U & u)
```

Границы Ctags · строки 145–149

```
147 Вызывает this->push_back( new T(u) )
148 Возвращает *this
```

<a id="sym-1619693"></a>

## boost::assign::ptr_list_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_of.hpp, строка 193 · function

```
assign_detail::generic_ptr_list<T> boost::assign::ptr_list_of()
```

AST · строки 193–198

```
195 Объявляет — assign_detail::generic_ptr_list<T> gpl;
196 Вызывает gpl()
197 Возвращает gpl
```

<a id="sym-1619694"></a>

## boost::assign::ptr_list_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_list_of.hpp, строка 202 · function

```
assign_detail::generic_ptr_list<T> boost::assign::ptr_list_of(const U & t)
```

AST · строки 202–207

```
204 Объявляет — assign_detail::generic_ptr_list<T> gpl;
205 Вызывает gpl( t )
206 Возвращает gpl
```

<a id="sym-1619695"></a>

## boost::assign::ptr_map_inserter::ptr_map_inserter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_map_inserter.hpp, строка 48 · function

```
boost::assign::ptr_map_inserter::ptr_map_inserter(PtrMap & m)
```

AST · строки 48–49

```
48 Инициализирует — : m_( m )
49 Пустое тело функции.
```

<a id="sym-1619696"></a>

## boost::assign::ptr_map_inserter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_map_inserter.hpp, строка 54 · function

```
ptr_map_inserter & boost::assign::ptr_map_inserter::operator ()(const Key & t)
```

Границы Ctags · строки 54–59

```
56 Объявляет — key_type k(t);
57 Вызывает m_.insert( k, new obj_type )
58 Возвращает *this
```

<a id="sym-1619697"></a>

## boost::assign::ptr_map_inserter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_map_inserter.hpp, строка 84 · function

```
ptr_map_inserter & boost::assign::ptr_map_inserter::operator ()(Key && k,Ts &&...ts)
```

Границы Ctags · строки 84–89

```
86 Объявляет — key_type key(boost::forward<Key>(k));
87 Вызывает m_.insert(key, new obj_type(boost::forward<Ts>(ts)...))
88 Возвращает *this
```

<a id="sym-1619698"></a>

## boost::assign::ptr_map_inserter::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_map_inserter.hpp, строка 94 · prototype

```
ptr_map_inserter & boost::assign::ptr_map_inserter::operator =(const ptr_map_inserter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619699"></a>

## boost::assign::ptr_map_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_map_inserter.hpp, строка 100 · function

```
ptr_map_inserter<PtrMap,typename PtrMap::mapped_reference> boost::assign::ptr_map_insert(PtrMap & m)
```

AST · строки 100–103

```
102 Возвращает ptr_map_inserter< PtrMap, typename PtrMap::mapped_reference >( m )
```

<a id="sym-1619700"></a>

## boost::assign::ptr_map_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/ptr_map_inserter.hpp, строка 109 · function

```
ptr_map_inserter<PtrMap,T> boost::assign::ptr_map_insert(PtrMap & m)
```

AST · строки 109–112

```
111 Возвращает ptr_map_inserter< PtrMap, T >( m )
```

<a id="sym-1619701"></a>

## boost::assign::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/std/deque.hpp, строка 32 · function

```
list_inserter<assign_detail::call_push_back<std::deque<V,A>>,V> boost::assign::operator +=(std::deque<V,A> & c,V2 v)
```

AST · строки 32–35

```
34 Возвращает push_back( c )( v )
```

<a id="sym-1619702"></a>

## boost::assign::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/std/list.hpp, строка 32 · function

```
list_inserter<assign_detail::call_push_back<std::list<V,A>>,V> boost::assign::operator +=(std::list<V,A> & c,V2 v)
```

AST · строки 32–35

```
34 Возвращает push_back( c )( v )
```

<a id="sym-1619703"></a>

## boost::assign::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/std/map.hpp, строка 30 · function

```
list_inserter<assign_detail::call_insert<std::map<K,V,C,A>>,P> boost::assign::operator +=(std::map<K,V,C,A> & m,const P & p)
```

AST · строки 30–33

```
32 Возвращает insert( m )( p )
```

<a id="sym-1619704"></a>

## boost::assign::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/std/map.hpp, строка 37 · function

```
list_inserter<assign_detail::call_insert<std::multimap<K,V,C,A>>,P> boost::assign::operator +=(std::multimap<K,V,C,A> & m,const P & p)
```

AST · строки 37–40

```
39 Возвращает insert( m )( p )
```

<a id="sym-1619705"></a>

## boost::assign::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/std/queue.hpp, строка 32 · function

```
list_inserter<assign_detail::call_push<std::queue<V,C>>,V> boost::assign::operator +=(std::queue<V,C> & c,V2 v)
```

AST · строки 32–35

```
34 Возвращает push( c )( v )
```

<a id="sym-1619706"></a>

## boost::assign::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/std/queue.hpp, строка 39 · function

```
list_inserter<assign_detail::call_push<std::priority_queue<V,C>>,V> boost::assign::operator +=(std::priority_queue<V,C> & c,V2 v)
```

AST · строки 39–42

```
41 Возвращает push( c )( v )
```

<a id="sym-1619707"></a>

## boost::assign::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/std/set.hpp, строка 33 · function

```
list_inserter<assign_detail::call_insert<std::set<K,C,A>>,K> boost::assign::operator +=(std::set<K,C,A> & c,K2 k)
```

AST · строки 33–36

```
35 Возвращает insert( c )( k )
```

<a id="sym-1619708"></a>

## boost::assign::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/std/set.hpp, строка 40 · function

```
list_inserter<assign_detail::call_insert<std::multiset<K,C,A>>,K> boost::assign::operator +=(std::multiset<K,C,A> & c,K2 k)
```

AST · строки 40–43

```
42 Возвращает insert( c )( k )
```

<a id="sym-1619709"></a>

## boost::assign::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/std/slist.hpp, строка 36 · function

```
list_inserter<assign_detail::call_push_back<BOOST_STD_EXTENSION_NAMESPACE::slist<V,A>>,V> boost::assign::operator +=(BOOST_STD_EXTENSION_NAMESPACE::slist<V,A> & c,V2 v)
```

AST · строки 36–39

```
38 Возвращает push_back( c )( v )
```

<a id="sym-1619710"></a>

## boost::assign::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/std/stack.hpp, строка 31 · function

```
list_inserter<assign_detail::call_push<std::stack<V,C>>,V> boost::assign::operator +=(std::stack<V,C> & c,V2 v)
```

AST · строки 31–34

```
33 Возвращает push( c )( v )
```

<a id="sym-1619711"></a>

## boost::assign::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/assign/std/vector.hpp, строка 31 · function

```
list_inserter<assign_detail::call_push_back<std::vector<V,A>>,V> boost::assign::operator +=(std::vector<V,A> & c,V2 v)
```

AST · строки 31–34

```
33 Возвращает push_back( c )( v )
```

<a id="sym-1619712"></a>

## boost::atomics::atomic::atomic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/atomic.hpp, строка 55 · function

```
BOOST_FORCEINLINE BOOST_ATOMIC_DETAIL_CONSTEXPR_UNION_INIT boost::atomics::atomic::atomic()
```

Границы Ctags · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-1619713"></a>

## boost::atomics::atomic::atomic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/atomic.hpp, строка 59 · function

```
BOOST_FORCEINLINE BOOST_ATOMIC_DETAIL_CONSTEXPR_UNION_INIT boost::atomics::atomic::atomic(value_arg_type v)
```

Границы Ctags · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-1619714"></a>

## boost::atomics::atomic::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/atomic.hpp, строка 63 · function

```
BOOST_FORCEINLINE value_type boost::atomics::atomic::operator =(value_arg_type v)
```

Границы Ctags · строки 63–67

```
65 Вызывает this->store(v)
66 Возвращает v
```

<a id="sym-1619715"></a>

## boost::atomics::atomic::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/atomic.hpp, строка 69 · function

```
BOOST_FORCEINLINE value_type boost::atomics::atomic::operator =(value_arg_type v)
```

Границы Ctags · строки 69–73

```
71 Вызывает this->store(v)
72 Возвращает v
```

<a id="sym-1619716"></a>

## boost::atomics::atomic::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/atomic.hpp, строка 75 · function

```
BOOST_FORCEINLINE boost::atomics::atomic::operator value_type() const
```

Возвращает результат this->load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 75–78

```
77 Возвращает this->load()
```

<a id="sym-1619717"></a>

## boost::atomics::atomic_ref::atomic_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/atomic_ref.hpp, строка 55 · function

```
boost::atomics::atomic_ref::atomic_ref(atomic_ref const & that)
```

Границы Ctags · строки 55–60

```
59 Вызывает BOOST_ASSERT((((atomics::detail::uintptr_t)this->m_value) & (base_type::required_alignment - 1u)) == 0u)
```

<a id="sym-1619718"></a>

## boost::atomics::atomic_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/atomic_ref.hpp, строка 62 · function

```
BOOST_FORCEINLINE value_type boost::atomics::atomic_ref::operator =(value_arg_type v) const
```

Границы Ctags · строки 62–66

```
64 Вызывает this->store(v)
65 Возвращает v
```

<a id="sym-1619719"></a>

## boost::atomics::atomic_ref::operator value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/atomic_ref.hpp, строка 68 · function

```
BOOST_FORCEINLINE boost::atomics::atomic_ref::operator value_type() const
```

Возвращает результат this->load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 68–71

```
70 Возвращает this->load()
```

<a id="sym-1619720"></a>

## boost::atomics::atomic_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/atomic_ref.hpp, строка 78 · prototype

```
boost::atomics::atomic_ref(T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1619721"></a>

## boost::atomics::make_atomic_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/atomic_ref.hpp, строка 83 · function

```
BOOST_FORCEINLINE atomic_ref<T> boost::atomics::make_atomic_ref(T & value)
```

AST · строки 83–86

```
85 Возвращает atomic_ref< T >(value)
```

<a id="sym-1619722"></a>

## boost::atomics::detail::addressof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/addressof.hpp, строка 45 · function

```
BOOST_FORCEINLINE BOOST_CONSTEXPR T * boost::atomics::detail::addressof(T & value)
```

AST · строки 45–57

```
47 Ветка препроцессора — #if defined(BOOST_ATOMIC_DETAIL_HAS_BUILTIN_ADDRESSOF)
48   Возвращает __builtin_addressof(value)
49   Ветка препроцессора — #else
54     Операция — struct opaque_type
55     Возвращает reinterpret_cast< T* >(&const_cast< opaque_type& >(reinterpret_cast< const volatile opaque_type& >(value)))
```

<a id="sym-1619723"></a>

## boost::atomics::detail::atomic_flag_impl::BOOST_ATOMIC_DETAIL_ALIGNED_VAR_TPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_flag_impl.hpp, строка 58 · prototype

```
boost::atomics::detail::atomic_flag_impl::BOOST_ATOMIC_DETAIL_ALIGNED_VAR_TPL(core_operations::storage_alignment,storage_type,m_storage)
```

[Одноимённые определения макроса](macros.md#macro-54)

<a id="sym-1619724"></a>

## boost::atomics::detail::atomic_flag_impl::atomic_flag_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_flag_impl.hpp, строка 60 · function

```
BOOST_FORCEINLINE BOOST_ATOMIC_DETAIL_CONSTEXPR_UNION_INIT boost::atomics::detail::atomic_flag_impl::atomic_flag_impl()
```

Границы Ctags · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1619725"></a>

## boost::atomics::detail::atomic_flag_impl::is_lock_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_flag_impl.hpp, строка 64 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::atomic_flag_impl::is_lock_free() const
```

Границы Ctags · строки 64–67

```
66 Возвращает is_always_lock_free
```

<a id="sym-1619726"></a>

## boost::atomics::detail::atomic_flag_impl::has_native_wait_notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_flag_impl.hpp, строка 69 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::atomic_flag_impl::has_native_wait_notify() const
```

Возвращает результат wait_operations::has_native_wait_notify с аргументами m_storage. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 69–72

```
71 Возвращает wait_operations::has_native_wait_notify(m_storage)
```

<a id="sym-1619727"></a>

## boost::atomics::detail::atomic_flag_impl::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_flag_impl.hpp, строка 74 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::atomic_flag_impl::test(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 74–79

```
76 Вызывает BOOST_ASSERT(order != memory_order_release)
77 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
78 Возвращает !!core_operations::load(m_storage, order)
```

<a id="sym-1619728"></a>

## boost::atomics::detail::atomic_flag_impl::test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_flag_impl.hpp, строка 81 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::atomic_flag_impl::test_and_set(memory_order order=memory_order_seq_cst)
```

Возвращает результат core_operations::test_and_set с аргументами m_storage, order. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81–84

```
83 Возвращает core_operations::test_and_set(m_storage, order)
```

<a id="sym-1619729"></a>

## boost::atomics::detail::atomic_flag_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_flag_impl.hpp, строка 86 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::atomic_flag_impl::clear(memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 86–92

```
88 Вызывает BOOST_ASSERT(order != memory_order_consume)
89 Вызывает BOOST_ASSERT(order != memory_order_acquire)
90 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
91 Вызывает core_operations::clear(m_storage, order)
```

<a id="sym-1619730"></a>

## boost::atomics::detail::atomic_flag_impl::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_flag_impl.hpp, строка 94 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::atomic_flag_impl::wait(bool old_val,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 94–100

```
96 Вызывает BOOST_ASSERT(order != memory_order_release)
97 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
99 Возвращает !!wait_operations::wait(m_storage, static_cast< storage_type >(old_val), order)
```

<a id="sym-1619731"></a>

## boost::atomics::detail::atomic_flag_impl::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_flag_impl.hpp, строка 102 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::atomic_flag_impl::notify_one()
```

Передаёт управление wait_operations::notify_one с аргументами m_storage. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 102–105

```
104 Вызывает wait_operations::notify_one(m_storage)
```

<a id="sym-1619732"></a>

## boost::atomics::detail::atomic_flag_impl::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_flag_impl.hpp, строка 107 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::atomic_flag_impl::notify_all()
```

Передаёт управление wait_operations::notify_all с аргументами m_storage. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 107–110

```
109 Вызывает wait_operations::notify_all(m_storage)
```

<a id="sym-1619733"></a>

## boost::atomics::detail::base_atomic_common::BOOST_ATOMIC_DETAIL_ALIGNED_VAR_TPL

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 84 · prototype

```
boost::atomics::detail::base_atomic_common::BOOST_ATOMIC_DETAIL_ALIGNED_VAR_TPL(storage_alignment,storage_type,m_storage)
```

[Одноимённые определения макроса](macros.md#macro-54)

<a id="sym-1619734"></a>

## boost::atomics::detail::base_atomic_common::base_atomic_common

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 87 · function

```
BOOST_FORCEINLINE BOOST_ATOMIC_DETAIL_CONSTEXPR_UNION_INIT boost::atomics::detail::base_atomic_common::base_atomic_common()
```

Границы Ctags · строки 87–89

```
88 Пустое тело функции.
```

<a id="sym-1619735"></a>

## boost::atomics::detail::base_atomic_common::base_atomic_common

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 91 · function

```
BOOST_FORCEINLINE BOOST_ATOMIC_DETAIL_CONSTEXPR_UNION_INIT boost::atomics::detail::base_atomic_common::base_atomic_common(storage_type v)
```

Границы Ctags · строки 91–93

```
92 Пустое тело функции.
```

<a id="sym-1619736"></a>

## boost::atomics::detail::base_atomic_common::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 95 · function

```
BOOST_FORCEINLINE value_type & boost::atomics::detail::base_atomic_common::value()
```

Границы Ctags · строки 95–95

```
95 Возвращает *reinterpret_cast< value_type* >(&m_storage)
```

<a id="sym-1619737"></a>

## boost::atomics::detail::base_atomic_common::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 96 · function

```
BOOST_FORCEINLINE value_type volatile & boost::atomics::detail::base_atomic_common::value()
```

Границы Ctags · строки 96–96

```
96 Возвращает *reinterpret_cast< volatile value_type* >(&m_storage)
```

<a id="sym-1619738"></a>

## boost::atomics::detail::base_atomic_common::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 97 · function

```
BOOST_FORCEINLINE value_type const & boost::atomics::detail::base_atomic_common::value() const
```

Границы Ctags · строки 97–97

```
97 Возвращает *reinterpret_cast< const value_type* >(&m_storage)
```

<a id="sym-1619739"></a>

## boost::atomics::detail::base_atomic_common::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 98 · function

```
BOOST_FORCEINLINE value_type const volatile & boost::atomics::detail::base_atomic_common::value() const
```

Границы Ctags · строки 98–98

```
98 Возвращает *reinterpret_cast< const volatile value_type* >(&m_storage)
```

<a id="sym-1619740"></a>

## boost::atomics::detail::base_atomic_common::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 101 · function

```
BOOST_FORCEINLINE storage_type & boost::atomics::detail::base_atomic_common::storage()
```

Границы Ctags · строки 101–101

```
101 Возвращает m_storage
```

<a id="sym-1619741"></a>

## boost::atomics::detail::base_atomic_common::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 102 · function

```
BOOST_FORCEINLINE storage_type volatile & boost::atomics::detail::base_atomic_common::storage()
```

Границы Ctags · строки 102–102

```
102 Возвращает m_storage
```

<a id="sym-1619742"></a>

## boost::atomics::detail::base_atomic_common::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 103 · function

```
BOOST_FORCEINLINE storage_type const & boost::atomics::detail::base_atomic_common::storage() const
```

Границы Ctags · строки 103–103

```
103 Возвращает m_storage
```

<a id="sym-1619743"></a>

## boost::atomics::detail::base_atomic_common::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 104 · function

```
BOOST_FORCEINLINE storage_type const volatile & boost::atomics::detail::base_atomic_common::storage() const
```

Границы Ctags · строки 104–104

```
104 Возвращает m_storage
```

<a id="sym-1619744"></a>

## boost::atomics::detail::base_atomic_common::is_lock_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 107 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_common::is_lock_free() const
```

Границы Ctags · строки 107–112

```
111 Возвращает is_always_lock_free
```

<a id="sym-1619745"></a>

## boost::atomics::detail::base_atomic_common::has_native_wait_notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 114 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_common::has_native_wait_notify() const
```

Границы Ctags · строки 114–117

```
116 Возвращает wait_operations::has_native_wait_notify(this->storage())
```

<a id="sym-1619746"></a>

## boost::atomics::detail::base_atomic_common::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 119 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_common::notify_one()
```

Границы Ctags · строки 119–122

```
121 Вызывает wait_operations::notify_one(this->storage())
```

<a id="sym-1619747"></a>

## boost::atomics::detail::base_atomic_common::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 124 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_common::notify_all()
```

Границы Ctags · строки 124–127

```
126 Вызывает wait_operations::notify_all(this->storage())
```

<a id="sym-1619748"></a>

## boost::atomics::detail::base_atomic_generic::BOOST_DEFAULTED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 153 · function

```
boost::atomics::detail::base_atomic_generic::BOOST_DEFAULTED_FUNCTION(base_atomic_generic ()BOOST_ATOMIC_DETAIL_DEF_NOEXCEPT_DECL,BOOST_ATOMIC_DETAIL_DEF_NOEXCEPT_IMPL{})
```

Границы Ctags · строки 153–157

```
156 Пустое тело функции.
```

<a id="sym-1619749"></a>

## boost::atomics::detail::base_atomic_generic::base_atomic_generic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 175 · function

```
BOOST_FORCEINLINE BOOST_ATOMIC_DETAIL_CONSTEXPR_ATOMIC_CTOR boost::atomics::detail::base_atomic_generic::base_atomic_generic(value_arg_type v=value_type ())
```

Границы Ctags · строки 175–178

```
177 Пустое тело функции.
```

<a id="sym-1619750"></a>

## boost::atomics::detail::base_atomic::base_atomic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 210 · function

```
BOOST_FORCEINLINE BOOST_ATOMIC_DETAIL_CONSTEXPR_ATOMIC_CTOR boost::atomics::detail::base_atomic::base_atomic()
```

Границы Ctags · строки 210–212

```
211 Пустое тело функции.
```

<a id="sym-1619751"></a>

## boost::atomics::detail::base_atomic::base_atomic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 214 · function

```
BOOST_FORCEINLINE BOOST_ATOMIC_DETAIL_CONSTEXPR_ATOMIC_CTOR boost::atomics::detail::base_atomic::base_atomic(value_arg_type v)
```

Границы Ctags · строки 214–216

```
215 Пустое тело функции.
```

<a id="sym-1619752"></a>

## boost::atomics::detail::base_atomic::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 218 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::store(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 218–225

```
220 Вызывает BOOST_ASSERT(order != memory_order_consume)
221 Вызывает BOOST_ASSERT(order != memory_order_acquire)
222 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
224 Вызывает core_operations::store(this->storage(), atomics::detail::bitwise_cast< storage_type >(v), order)
```

<a id="sym-1619753"></a>

## boost::atomics::detail::base_atomic::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 227 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::load(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 227–233

```
229 Вызывает BOOST_ASSERT(order != memory_order_release)
230 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
232 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::load(this->storage(), order))
```

<a id="sym-1619754"></a>

## boost::atomics::detail::base_atomic::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 235 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::exchange(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 235–238

```
237 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::exchange(this->storage(), atomics::detail::bitwise_cast< storage_type >(v), order))
```

<a id="sym-1619755"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 240 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 240–247

```
242 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
243 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
244 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
246 Возвращает compare_exchange_strong_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619756"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 249 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 249–252

```
251 Возвращает compare_exchange_strong(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619757"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 254 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 254–261

```
256 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
257 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
258 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
260 Возвращает compare_exchange_weak_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619758"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 263 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 263–266

```
265 Возвращает compare_exchange_weak(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619759"></a>

## boost::atomics::detail::base_atomic::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 268 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::wait(value_arg_type old_val,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 268–274

```
270 Вызывает BOOST_ASSERT(order != memory_order_release)
271 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
273 Возвращает atomics::detail::bitwise_cast< value_type >(wait_operations::wait(this->storage(), atomics::detail::bitwise_cast< storage_type >(old_val), order))
```

<a id="sym-1619760"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 280 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type)
```

Границы Ctags · строки 280–283

```
282 Возвращает core_operations::compare_exchange_strong(this->storage(), reinterpret_cast< storage_type& >(expected), atomics::detail::bitwise_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619761"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 285 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type)
```

Границы Ctags · строки 285–291

```
287 Объявляет — storage_type old_value = atomics::detail::bitwise_cast< storage_type >(expected);
288 Объявляет — const bool res = core_operations::compare_exchange_strong(this->storage(), old_value, atomics::detail::bitwise_cast< storage_type >(desired), success_order, failure_order);
289 Записывает в expected значение atomics::detail::bitwise_cast< value_type >(old_value)
290 Возвращает res
```

<a id="sym-1619762"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 293 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type)
```

Границы Ctags · строки 293–296

```
295 Возвращает core_operations::compare_exchange_weak(this->storage(), reinterpret_cast< storage_type& >(expected), atomics::detail::bitwise_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619763"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 298 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type)
```

Границы Ctags · строки 298–304

```
300 Объявляет — storage_type old_value = atomics::detail::bitwise_cast< storage_type >(expected);
301 Объявляет — const bool res = core_operations::compare_exchange_weak(this->storage(), old_value, atomics::detail::bitwise_cast< storage_type >(desired), success_order, failure_order);
302 Записывает в expected значение atomics::detail::bitwise_cast< value_type >(old_value)
303 Возвращает res
```

<a id="sym-1619764"></a>

## boost::atomics::detail::base_atomic::BOOST_DEFAULTED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 333 · function

```
boost::atomics::detail::base_atomic::BOOST_DEFAULTED_FUNCTION(base_atomic ()BOOST_ATOMIC_DETAIL_DEF_NOEXCEPT_DECL,BOOST_ATOMIC_DETAIL_DEF_NOEXCEPT_IMPL{})
```

Границы Ctags · строки 333–336

```
335 Пустое тело функции.
```

<a id="sym-1619765"></a>

## boost::atomics::detail::base_atomic::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 338 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::store(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 338–345

```
340 Вызывает BOOST_ASSERT(order != memory_order_consume)
341 Вызывает BOOST_ASSERT(order != memory_order_acquire)
342 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
344 Вызывает core_operations::store(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619766"></a>

## boost::atomics::detail::base_atomic::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 347 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::load(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 347–353

```
349 Вызывает BOOST_ASSERT(order != memory_order_release)
350 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
352 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::load(this->storage(), order))
```

<a id="sym-1619767"></a>

## boost::atomics::detail::base_atomic::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 355 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::exchange(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 355–358

```
357 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::exchange(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619768"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 360 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 360–367

```
362 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
363 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
364 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
366 Возвращает compare_exchange_strong_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619769"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 369 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 369–372

```
371 Возвращает compare_exchange_strong(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619770"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 374 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 374–381

```
376 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
377 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
378 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
380 Возвращает compare_exchange_weak_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619771"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 383 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 383–386

```
385 Возвращает compare_exchange_weak(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619772"></a>

## boost::atomics::detail::base_atomic::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 388 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::wait(value_arg_type old_val,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 388–394

```
390 Вызывает BOOST_ASSERT(order != memory_order_release)
391 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
393 Возвращает atomics::detail::bitwise_cast< value_type >(wait_operations::wait(this->storage(), static_cast< storage_type >(old_val), order))
```

<a id="sym-1619773"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 400 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type)
```

Границы Ctags · строки 400–403

```
402 Возвращает core_operations::compare_exchange_strong(this->storage(), reinterpret_cast< storage_type& >(expected), static_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619774"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 405 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type)
```

Границы Ctags · строки 405–411

```
407 Объявляет — storage_type old_value = static_cast< storage_type >(expected);
408 Объявляет — const bool res = core_operations::compare_exchange_strong(this->storage(), old_value, static_cast< storage_type >(desired), success_order, failure_order);
409 Записывает в expected значение atomics::detail::bitwise_cast< value_type >(old_value)
410 Возвращает res
```

<a id="sym-1619775"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 413 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type)
```

Границы Ctags · строки 413–416

```
415 Возвращает core_operations::compare_exchange_weak(this->storage(), reinterpret_cast< storage_type& >(expected), static_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619776"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 418 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type)
```

Границы Ctags · строки 418–424

```
420 Объявляет — storage_type old_value = static_cast< storage_type >(expected);
421 Объявляет — const bool res = core_operations::compare_exchange_weak(this->storage(), old_value, static_cast< storage_type >(desired), success_order, failure_order);
422 Записывает в expected значение atomics::detail::bitwise_cast< value_type >(old_value)
423 Возвращает res
```

<a id="sym-1619777"></a>

## boost::atomics::detail::base_atomic::BOOST_DEFAULTED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 455 · function

```
boost::atomics::detail::base_atomic::BOOST_DEFAULTED_FUNCTION(base_atomic ()BOOST_ATOMIC_DETAIL_DEF_NOEXCEPT_DECL,BOOST_ATOMIC_DETAIL_DEF_NOEXCEPT_IMPL{})
```

Границы Ctags · строки 455–456

```
456 Пустое тело функции.
```

<a id="sym-1619778"></a>

## boost::atomics::detail::base_atomic::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 459 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::store(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 459–466

```
461 Вызывает BOOST_ASSERT(order != memory_order_consume)
462 Вызывает BOOST_ASSERT(order != memory_order_acquire)
463 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
465 Вызывает core_operations::store(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619779"></a>

## boost::atomics::detail::base_atomic::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 468 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::load(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 468–474

```
470 Вызывает BOOST_ASSERT(order != memory_order_release)
471 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
473 Возвращает atomics::detail::integral_truncate< value_type >(core_operations::load(this->storage(), order))
```

<a id="sym-1619780"></a>

## boost::atomics::detail::base_atomic::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 476 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::fetch_add(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 476–479

```
478 Возвращает atomics::detail::integral_truncate< value_type >(core_operations::fetch_add(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619781"></a>

## boost::atomics::detail::base_atomic::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 481 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::fetch_sub(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 481–484

```
483 Возвращает atomics::detail::integral_truncate< value_type >(core_operations::fetch_sub(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619782"></a>

## boost::atomics::detail::base_atomic::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 486 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::exchange(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 486–489

```
488 Возвращает atomics::detail::integral_truncate< value_type >(core_operations::exchange(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619783"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 491 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 491–498

```
493 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
494 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
495 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
497 Возвращает compare_exchange_strong_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619784"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 500 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 500–503

```
502 Возвращает compare_exchange_strong(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619785"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 505 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 505–512

```
507 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
508 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
509 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
511 Возвращает compare_exchange_weak_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619786"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 514 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 514–517

```
516 Возвращает compare_exchange_weak(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619787"></a>

## boost::atomics::detail::base_atomic::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 519 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::fetch_and(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 519–522

```
521 Возвращает atomics::detail::integral_truncate< value_type >(core_operations::fetch_and(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619788"></a>

## boost::atomics::detail::base_atomic::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 524 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::fetch_or(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 524–527

```
526 Возвращает atomics::detail::integral_truncate< value_type >(core_operations::fetch_or(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619789"></a>

## boost::atomics::detail::base_atomic::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 529 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::fetch_xor(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 529–532

```
531 Возвращает atomics::detail::integral_truncate< value_type >(core_operations::fetch_xor(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619790"></a>

## boost::atomics::detail::base_atomic::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 535 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::fetch_negate(memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 535–538

```
537 Возвращает atomics::detail::integral_truncate< value_type >(extra_operations::fetch_negate(this->storage(), order))
```

<a id="sym-1619791"></a>

## boost::atomics::detail::base_atomic::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 540 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::fetch_complement(memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 540–543

```
542 Возвращает atomics::detail::integral_truncate< value_type >(extra_operations::fetch_complement(this->storage(), order))
```

<a id="sym-1619792"></a>

## boost::atomics::detail::base_atomic::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 545 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::add(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 545–548

```
547 Возвращает atomics::detail::integral_truncate< value_type >(extra_operations::add(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619793"></a>

## boost::atomics::detail::base_atomic::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 550 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::sub(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 550–553

```
552 Возвращает atomics::detail::integral_truncate< value_type >(extra_operations::sub(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619794"></a>

## boost::atomics::detail::base_atomic::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 555 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::negate(memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 555–558

```
557 Возвращает atomics::detail::integral_truncate< value_type >(extra_operations::negate(this->storage(), order))
```

<a id="sym-1619795"></a>

## boost::atomics::detail::base_atomic::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 560 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::bitwise_and(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 560–563

```
562 Возвращает atomics::detail::integral_truncate< value_type >(extra_operations::bitwise_and(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619796"></a>

## boost::atomics::detail::base_atomic::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 565 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::bitwise_or(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 565–568

```
567 Возвращает atomics::detail::integral_truncate< value_type >(extra_operations::bitwise_or(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619797"></a>

## boost::atomics::detail::base_atomic::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 570 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::bitwise_xor(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 570–573

```
572 Возвращает atomics::detail::integral_truncate< value_type >(extra_operations::bitwise_xor(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619798"></a>

## boost::atomics::detail::base_atomic::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 575 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::bitwise_complement(memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 575–578

```
577 Возвращает atomics::detail::integral_truncate< value_type >(extra_operations::bitwise_complement(this->storage(), order))
```

<a id="sym-1619799"></a>

## boost::atomics::detail::base_atomic::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 580 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::opaque_add(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 580–583

```
582 Вызывает extra_operations::opaque_add(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619800"></a>

## boost::atomics::detail::base_atomic::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 585 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::opaque_sub(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 585–588

```
587 Вызывает extra_operations::opaque_sub(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619801"></a>

## boost::atomics::detail::base_atomic::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 590 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::opaque_negate(memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 590–593

```
592 Вызывает extra_operations::opaque_negate(this->storage(), order)
```

<a id="sym-1619802"></a>

## boost::atomics::detail::base_atomic::opaque_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 595 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::opaque_and(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 595–598

```
597 Вызывает extra_operations::opaque_and(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619803"></a>

## boost::atomics::detail::base_atomic::opaque_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 600 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::opaque_or(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 600–603

```
602 Вызывает extra_operations::opaque_or(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619804"></a>

## boost::atomics::detail::base_atomic::opaque_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 605 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::opaque_xor(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 605–608

```
607 Вызывает extra_operations::opaque_xor(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619805"></a>

## boost::atomics::detail::base_atomic::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 610 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::opaque_complement(memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 610–613

```
612 Вызывает extra_operations::opaque_complement(this->storage(), order)
```

<a id="sym-1619806"></a>

## boost::atomics::detail::base_atomic::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 615 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::add_and_test(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 615–618

```
617 Возвращает extra_operations::add_and_test(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619807"></a>

## boost::atomics::detail::base_atomic::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 620 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::sub_and_test(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 620–623

```
622 Возвращает extra_operations::sub_and_test(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619808"></a>

## boost::atomics::detail::base_atomic::negate_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 625 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::negate_and_test(memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 625–628

```
627 Возвращает extra_operations::negate_and_test(this->storage(), order)
```

<a id="sym-1619809"></a>

## boost::atomics::detail::base_atomic::and_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 630 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::and_and_test(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 630–633

```
632 Возвращает extra_operations::and_and_test(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619810"></a>

## boost::atomics::detail::base_atomic::or_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 635 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::or_and_test(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 635–638

```
637 Возвращает extra_operations::or_and_test(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619811"></a>

## boost::atomics::detail::base_atomic::xor_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 640 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::xor_and_test(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 640–643

```
642 Возвращает extra_operations::xor_and_test(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619812"></a>

## boost::atomics::detail::base_atomic::complement_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 645 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::complement_and_test(memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 645–648

```
647 Возвращает extra_operations::complement_and_test(this->storage(), order)
```

<a id="sym-1619813"></a>

## boost::atomics::detail::base_atomic::bit_test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 650 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::bit_test_and_set(unsigned int bit_number,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 650–654

```
652 Вызывает BOOST_ASSERT(bit_number < sizeof(value_type) * 8u)
653 Возвращает extra_operations::bit_test_and_set(this->storage(), bit_number, order)
```

<a id="sym-1619814"></a>

## boost::atomics::detail::base_atomic::bit_test_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 656 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::bit_test_and_reset(unsigned int bit_number,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 656–660

```
658 Вызывает BOOST_ASSERT(bit_number < sizeof(value_type) * 8u)
659 Возвращает extra_operations::bit_test_and_reset(this->storage(), bit_number, order)
```

<a id="sym-1619815"></a>

## boost::atomics::detail::base_atomic::bit_test_and_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 662 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::bit_test_and_complement(unsigned int bit_number,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 662–666

```
664 Вызывает BOOST_ASSERT(bit_number < sizeof(value_type) * 8u)
665 Возвращает extra_operations::bit_test_and_complement(this->storage(), bit_number, order)
```

<a id="sym-1619816"></a>

## boost::atomics::detail::base_atomic::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 669 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator ++(int)
```

Возвращает результат fetch_add с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 669–672

```
671 Возвращает fetch_add(1)
```

<a id="sym-1619817"></a>

## boost::atomics::detail::base_atomic::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 674 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator ++()
```

Возвращает результат add с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 674–677

```
676 Возвращает add(1)
```

<a id="sym-1619818"></a>

## boost::atomics::detail::base_atomic::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 679 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator --(int)
```

Возвращает результат fetch_sub с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 679–682

```
681 Возвращает fetch_sub(1)
```

<a id="sym-1619819"></a>

## boost::atomics::detail::base_atomic::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 684 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator --()
```

Возвращает результат sub с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 684–687

```
686 Возвращает sub(1)
```

<a id="sym-1619820"></a>

## boost::atomics::detail::base_atomic::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 689 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator +=(difference_type v)
```

Возвращает результат add с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 689–692

```
691 Возвращает add(v)
```

<a id="sym-1619821"></a>

## boost::atomics::detail::base_atomic::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 694 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator -=(difference_type v)
```

Возвращает результат sub с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 694–697

```
696 Возвращает sub(v)
```

<a id="sym-1619822"></a>

## boost::atomics::detail::base_atomic::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 699 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator &=(value_type v)
```

Возвращает результат bitwise_and с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 699–702

```
701 Возвращает bitwise_and(v)
```

<a id="sym-1619823"></a>

## boost::atomics::detail::base_atomic::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 704 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator |=(value_type v)
```

Возвращает результат bitwise_or с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 704–707

```
706 Возвращает bitwise_or(v)
```

<a id="sym-1619824"></a>

## boost::atomics::detail::base_atomic::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 709 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator ^=(value_type v)
```

Возвращает результат bitwise_xor с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 709–712

```
711 Возвращает bitwise_xor(v)
```

<a id="sym-1619825"></a>

## boost::atomics::detail::base_atomic::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 714 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::wait(value_type old_val,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 714–720

```
716 Вызывает BOOST_ASSERT(order != memory_order_release)
717 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
719 Возвращает atomics::detail::integral_truncate< value_type >(wait_operations::wait(this->storage(), static_cast< storage_type >(old_val), order))
```

<a id="sym-1619826"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 726 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type)
```

Границы Ctags · строки 726–729

```
728 Возвращает core_operations::compare_exchange_strong(this->storage(), reinterpret_cast< storage_type& >(expected), static_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619827"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 731 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type)
```

Границы Ctags · строки 731–737

```
733 Объявляет — storage_type old_value = static_cast< storage_type >(expected);
734 Объявляет — const bool res = core_operations::compare_exchange_strong(this->storage(), old_value, static_cast< storage_type >(desired), success_order, failure_order);
735 Записывает в expected значение atomics::detail::integral_truncate< value_type >(old_value)
736 Возвращает res
```

<a id="sym-1619828"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 739 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type)
```

Границы Ctags · строки 739–742

```
741 Возвращает core_operations::compare_exchange_weak(this->storage(), reinterpret_cast< storage_type& >(expected), static_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619829"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 744 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type)
```

Границы Ctags · строки 744–750

```
746 Объявляет — storage_type old_value = static_cast< storage_type >(expected);
747 Объявляет — const bool res = core_operations::compare_exchange_weak(this->storage(), old_value, static_cast< storage_type >(desired), success_order, failure_order);
748 Записывает в expected значение atomics::detail::integral_truncate< value_type >(old_value)
749 Возвращает res
```

<a id="sym-1619830"></a>

## boost::atomics::detail::base_atomic::BOOST_DEFAULTED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 778 · function

```
boost::atomics::detail::base_atomic::BOOST_DEFAULTED_FUNCTION(base_atomic ()BOOST_ATOMIC_DETAIL_DEF_NOEXCEPT_DECL,BOOST_ATOMIC_DETAIL_DEF_NOEXCEPT_IMPL{})
```

Границы Ctags · строки 778–779

```
779 Пустое тело функции.
```

<a id="sym-1619831"></a>

## boost::atomics::detail::base_atomic::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 782 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::store(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 782–789

```
784 Вызывает BOOST_ASSERT(order != memory_order_consume)
785 Вызывает BOOST_ASSERT(order != memory_order_acquire)
786 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
788 Вызывает core_operations::store(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619832"></a>

## boost::atomics::detail::base_atomic::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 791 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::load(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 791–797

```
793 Вызывает BOOST_ASSERT(order != memory_order_release)
794 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
796 Возвращает !!core_operations::load(this->storage(), order)
```

<a id="sym-1619833"></a>

## boost::atomics::detail::base_atomic::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 799 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::exchange(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 799–802

```
801 Возвращает !!core_operations::exchange(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619834"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 804 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 804–811

```
806 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
807 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
808 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
810 Возвращает compare_exchange_strong_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619835"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 813 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 813–816

```
815 Возвращает compare_exchange_strong(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619836"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 818 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 818–825

```
820 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
821 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
822 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
824 Возвращает compare_exchange_weak_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619837"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 827 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 827–830

```
829 Возвращает compare_exchange_weak(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619838"></a>

## boost::atomics::detail::base_atomic::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 832 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::wait(value_type old_val,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 832–838

```
834 Вызывает BOOST_ASSERT(order != memory_order_release)
835 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
837 Возвращает !!wait_operations::wait(this->storage(), static_cast< storage_type >(old_val), order)
```

<a id="sym-1619839"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 844 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type)
```

Границы Ctags · строки 844–847

```
846 Возвращает core_operations::compare_exchange_strong(this->storage(), reinterpret_cast< storage_type& >(expected), static_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619840"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 849 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type)
```

Границы Ctags · строки 849–855

```
851 Объявляет — storage_type old_value = static_cast< storage_type >(expected);
852 Объявляет — const bool res = core_operations::compare_exchange_strong(this->storage(), old_value, static_cast< storage_type >(desired), success_order, failure_order);
853 Записывает в expected значение !!old_value
854 Возвращает res
```

<a id="sym-1619841"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 857 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type)
```

Границы Ctags · строки 857–860

```
859 Возвращает core_operations::compare_exchange_weak(this->storage(), reinterpret_cast< storage_type& >(expected), static_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619842"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 862 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type)
```

Границы Ctags · строки 862–868

```
864 Объявляет — storage_type old_value = static_cast< storage_type >(expected);
865 Объявляет — const bool res = core_operations::compare_exchange_weak(this->storage(), old_value, static_cast< storage_type >(desired), success_order, failure_order);
866 Записывает в expected значение !!old_value
867 Возвращает res
```

<a id="sym-1619843"></a>

## boost::atomics::detail::base_atomic::BOOST_DEFAULTED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 905 · function

```
boost::atomics::detail::base_atomic::BOOST_DEFAULTED_FUNCTION(base_atomic ()BOOST_ATOMIC_DETAIL_DEF_NOEXCEPT_DECL,BOOST_ATOMIC_DETAIL_DEF_NOEXCEPT_IMPL{})
```

Границы Ctags · строки 905–909

```
908 Пустое тело функции.
```

<a id="sym-1619844"></a>

## boost::atomics::detail::base_atomic::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 911 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::store(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 911–918

```
913 Вызывает BOOST_ASSERT(order != memory_order_consume)
914 Вызывает BOOST_ASSERT(order != memory_order_acquire)
915 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
917 Вызывает core_operations::store(this->storage(), atomics::detail::bitwise_fp_cast< storage_type >(v), order)
```

<a id="sym-1619845"></a>

## boost::atomics::detail::base_atomic::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 920 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::load(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 920–926

```
922 Вызывает BOOST_ASSERT(order != memory_order_release)
923 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
925 Возвращает atomics::detail::bitwise_fp_cast< value_type >(core_operations::load(this->storage(), order))
```

<a id="sym-1619846"></a>

## boost::atomics::detail::base_atomic::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 928 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::fetch_add(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 928–931

```
930 Возвращает fp_operations::fetch_add(this->storage(), v, order)
```

<a id="sym-1619847"></a>

## boost::atomics::detail::base_atomic::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 933 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::fetch_sub(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 933–936

```
935 Возвращает fp_operations::fetch_sub(this->storage(), v, order)
```

<a id="sym-1619848"></a>

## boost::atomics::detail::base_atomic::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 938 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::exchange(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 938–941

```
940 Возвращает atomics::detail::bitwise_fp_cast< value_type >(core_operations::exchange(this->storage(), atomics::detail::bitwise_fp_cast< storage_type >(v), order))
```

<a id="sym-1619849"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 943 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 943–950

```
945 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
946 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
947 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
949 Возвращает compare_exchange_strong_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619850"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 952 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 952–955

```
954 Возвращает compare_exchange_strong(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619851"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 957 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 957–964

```
959 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
960 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
961 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
963 Возвращает compare_exchange_weak_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619852"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 966 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 966–969

```
968 Возвращает compare_exchange_weak(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619853"></a>

## boost::atomics::detail::base_atomic::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 972 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::fetch_negate(memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 972–975

```
974 Возвращает extra_fp_operations::fetch_negate(this->storage(), order)
```

<a id="sym-1619854"></a>

## boost::atomics::detail::base_atomic::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 977 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::add(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 977–980

```
979 Возвращает extra_fp_operations::add(this->storage(), v, order)
```

<a id="sym-1619855"></a>

## boost::atomics::detail::base_atomic::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 982 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::sub(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 982–985

```
984 Возвращает extra_fp_operations::sub(this->storage(), v, order)
```

<a id="sym-1619856"></a>

## boost::atomics::detail::base_atomic::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 987 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::negate(memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 987–990

```
989 Возвращает extra_fp_operations::negate(this->storage(), order)
```

<a id="sym-1619857"></a>

## boost::atomics::detail::base_atomic::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 992 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::opaque_add(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 992–995

```
994 Вызывает extra_fp_operations::opaque_add(this->storage(), v, order)
```

<a id="sym-1619858"></a>

## boost::atomics::detail::base_atomic::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 997 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::opaque_sub(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 997–1000

```
999 Вызывает extra_fp_operations::opaque_sub(this->storage(), v, order)
```

<a id="sym-1619859"></a>

## boost::atomics::detail::base_atomic::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1002 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::opaque_negate(memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 1002–1005

```
1004 Вызывает extra_fp_operations::opaque_negate(this->storage(), order)
```

<a id="sym-1619860"></a>

## boost::atomics::detail::base_atomic::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1008 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator +=(difference_type v)
```

Возвращает результат add с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1008–1011

```
1010 Возвращает add(v)
```

<a id="sym-1619861"></a>

## boost::atomics::detail::base_atomic::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1013 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator -=(difference_type v)
```

Возвращает результат sub с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1013–1016

```
1015 Возвращает sub(v)
```

<a id="sym-1619862"></a>

## boost::atomics::detail::base_atomic::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1018 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::wait(value_arg_type old_val,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1018–1024

```
1020 Вызывает BOOST_ASSERT(order != memory_order_release)
1021 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
1023 Возвращает atomics::detail::bitwise_fp_cast< value_type >(wait_operations::wait(this->storage(), atomics::detail::bitwise_fp_cast< storage_type >(old_val), order))
```

<a id="sym-1619863"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1030 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type)
```

Границы Ctags · строки 1030–1033

```
1032 Возвращает core_operations::compare_exchange_strong(this->storage(), reinterpret_cast< storage_type& >(expected), atomics::detail::bitwise_fp_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619864"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1035 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type)
```

Границы Ctags · строки 1035–1041

```
1037 Объявляет — storage_type old_value = atomics::detail::bitwise_fp_cast< storage_type >(expected);
1038 Объявляет — const bool res = core_operations::compare_exchange_strong(this->storage(), old_value, atomics::detail::bitwise_fp_cast< storage_type >(desired), success_order, failure_order);
1039 Записывает в expected значение atomics::detail::bitwise_fp_cast< value_type >(old_value)
1040 Возвращает res
```

<a id="sym-1619865"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1043 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type)
```

Границы Ctags · строки 1043–1046

```
1045 Возвращает core_operations::compare_exchange_weak(this->storage(), reinterpret_cast< storage_type& >(expected), atomics::detail::bitwise_fp_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619866"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1048 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type)
```

Границы Ctags · строки 1048–1054

```
1050 Объявляет — storage_type old_value = atomics::detail::bitwise_fp_cast< storage_type >(expected);
1051 Объявляет — const bool res = core_operations::compare_exchange_weak(this->storage(), old_value, atomics::detail::bitwise_fp_cast< storage_type >(desired), success_order, failure_order);
1052 Записывает в expected значение atomics::detail::bitwise_fp_cast< value_type >(old_value)
1053 Возвращает res
```

<a id="sym-1619867"></a>

## boost::atomics::detail::base_atomic::BOOST_DEFAULTED_FUNCTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1091 · function

```
boost::atomics::detail::base_atomic::BOOST_DEFAULTED_FUNCTION(base_atomic ()BOOST_ATOMIC_DETAIL_DEF_NOEXCEPT_DECL,BOOST_ATOMIC_DETAIL_DEF_NOEXCEPT_IMPL{})
```

Границы Ctags · строки 1091–1095

```
1094 Пустое тело функции.
```

<a id="sym-1619868"></a>

## boost::atomics::detail::base_atomic::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1098 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::store(value_arg_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 1098–1105

```
1100 Вызывает BOOST_ASSERT(order != memory_order_consume)
1101 Вызывает BOOST_ASSERT(order != memory_order_acquire)
1102 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
1104 Вызывает core_operations::store(this->storage(), atomics::detail::bitwise_cast< uintptr_storage_type >(v), order)
```

<a id="sym-1619869"></a>

## boost::atomics::detail::base_atomic::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1107 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::load(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1107–1113

```
1109 Вызывает BOOST_ASSERT(order != memory_order_release)
1110 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
1112 Возвращает atomics::detail::bitwise_cast< value_type >(static_cast< uintptr_storage_type >(core_operations::load(this->storage(), order)))
```

<a id="sym-1619870"></a>

## boost::atomics::detail::base_atomic::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1115 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::fetch_add(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 1115–1118

```
1117 Возвращает atomics::detail::bitwise_cast< value_type >(static_cast< uintptr_storage_type >(core_operations::fetch_add(this->storage(), static_cast< uintptr_storage_type >(v * sizeof(T)), order)))
```

<a id="sym-1619871"></a>

## boost::atomics::detail::base_atomic::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1120 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::fetch_sub(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 1120–1123

```
1122 Возвращает atomics::detail::bitwise_cast< value_type >(static_cast< uintptr_storage_type >(core_operations::fetch_sub(this->storage(), static_cast< uintptr_storage_type >(v * sizeof(T)), order)))
```

<a id="sym-1619872"></a>

## boost::atomics::detail::base_atomic::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1125 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::exchange(value_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 1125–1128

```
1127 Возвращает atomics::detail::bitwise_cast< value_type >(static_cast< uintptr_storage_type >(core_operations::exchange(this->storage(), atomics::detail::bitwise_cast< uintptr_storage_type >(v), order)))
```

<a id="sym-1619873"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1130 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 1130–1137

```
1132 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
1133 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
1134 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
1136 Возвращает compare_exchange_strong_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619874"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1139 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 1139–1142

```
1141 Возвращает compare_exchange_strong(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619875"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1144 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order)
```

Границы Ctags · строки 1144–1151

```
1146 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
1147 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
1148 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
1150 Возвращает compare_exchange_weak_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619876"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1153 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 1153–1156

```
1155 Возвращает compare_exchange_weak(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619877"></a>

## boost::atomics::detail::base_atomic::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1159 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::add(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 1159–1162

```
1161 Возвращает atomics::detail::bitwise_cast< value_type >(static_cast< uintptr_storage_type >(extra_operations::add(this->storage(), static_cast< uintptr_storage_type >(v * sizeof(T)), order)))
```

<a id="sym-1619878"></a>

## boost::atomics::detail::base_atomic::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1164 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::sub(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 1164–1167

```
1166 Возвращает atomics::detail::bitwise_cast< value_type >(static_cast< uintptr_storage_type >(extra_operations::sub(this->storage(), static_cast< uintptr_storage_type >(v * sizeof(T)), order)))
```

<a id="sym-1619879"></a>

## boost::atomics::detail::base_atomic::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1169 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::opaque_add(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 1169–1172

```
1171 Вызывает extra_operations::opaque_add(this->storage(), static_cast< uintptr_storage_type >(v * sizeof(T)), order)
```

<a id="sym-1619880"></a>

## boost::atomics::detail::base_atomic::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1174 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic::opaque_sub(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 1174–1177

```
1176 Вызывает extra_operations::opaque_sub(this->storage(), static_cast< uintptr_storage_type >(v * sizeof(T)), order)
```

<a id="sym-1619881"></a>

## boost::atomics::detail::base_atomic::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1179 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::add_and_test(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 1179–1182

```
1181 Возвращает extra_operations::add_and_test(this->storage(), static_cast< uintptr_storage_type >(v * sizeof(T)), order)
```

<a id="sym-1619882"></a>

## boost::atomics::detail::base_atomic::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1184 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::sub_and_test(difference_type v,memory_order order=memory_order_seq_cst)
```

Границы Ctags · строки 1184–1187

```
1186 Возвращает extra_operations::sub_and_test(this->storage(), static_cast< uintptr_storage_type >(v * sizeof(T)), order)
```

<a id="sym-1619883"></a>

## boost::atomics::detail::base_atomic::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1190 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator ++(int)
```

Возвращает результат fetch_add с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1190–1193

```
1192 Возвращает fetch_add(1)
```

<a id="sym-1619884"></a>

## boost::atomics::detail::base_atomic::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1195 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator ++()
```

Возвращает результат add с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1195–1198

```
1197 Возвращает add(1)
```

<a id="sym-1619885"></a>

## boost::atomics::detail::base_atomic::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1200 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator --(int)
```

Возвращает результат fetch_sub с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1200–1203

```
1202 Возвращает fetch_sub(1)
```

<a id="sym-1619886"></a>

## boost::atomics::detail::base_atomic::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1205 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator --()
```

Возвращает результат sub с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1205–1208

```
1207 Возвращает sub(1)
```

<a id="sym-1619887"></a>

## boost::atomics::detail::base_atomic::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1210 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator +=(difference_type v)
```

Возвращает результат add с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1210–1213

```
1212 Возвращает add(v)
```

<a id="sym-1619888"></a>

## boost::atomics::detail::base_atomic::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1215 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::operator -=(difference_type v)
```

Возвращает результат sub с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1215–1218

```
1217 Возвращает sub(v)
```

<a id="sym-1619889"></a>

## boost::atomics::detail::base_atomic::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1220 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic::wait(value_arg_type old_val,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 1220–1226

```
1222 Вызывает BOOST_ASSERT(order != memory_order_release)
1223 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
1225 Возвращает atomics::detail::bitwise_cast< value_type >(static_cast< uintptr_storage_type >(wait_operations::wait(this->storage(), atomics::detail::bitwise_cast< uintptr_storage_type >(old_val), order)))
```

<a id="sym-1619890"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1232 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type)
```

Границы Ctags · строки 1232–1235

```
1234 Возвращает core_operations::compare_exchange_strong(this->storage(), reinterpret_cast< storage_type& >(expected), atomics::detail::bitwise_cast< uintptr_storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619891"></a>

## boost::atomics::detail::base_atomic::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1237 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type)
```

Границы Ctags · строки 1237–1243

```
1239 Объявляет — storage_type old_value = atomics::detail::bitwise_cast< uintptr_storage_type >(expected);
1240 Объявляет — const bool res = core_operations::compare_exchange_strong(this->storage(), old_value, atomics::detail::bitwise_cast< uintptr_storage_type >(desired), success_order, failure_order);
1241 Записывает в expected значение atomics::detail::bitwise_cast< value_type >(static_cast< uintptr_storage_type >(old_value))
1242 Возвращает res
```

<a id="sym-1619892"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1245 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type)
```

Границы Ctags · строки 1245–1248

```
1247 Возвращает core_operations::compare_exchange_weak(this->storage(), reinterpret_cast< storage_type& >(expected), atomics::detail::bitwise_cast< uintptr_storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619893"></a>

## boost::atomics::detail::base_atomic::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_impl.hpp, строка 1250 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type)
```

Границы Ctags · строки 1250–1256

```
1252 Объявляет — storage_type old_value = atomics::detail::bitwise_cast< uintptr_storage_type >(expected);
1253 Объявляет — const bool res = core_operations::compare_exchange_weak(this->storage(), old_value, atomics::detail::bitwise_cast< uintptr_storage_type >(desired), success_order, failure_order);
1254 Записывает в expected значение atomics::detail::bitwise_cast< value_type >(static_cast< uintptr_storage_type >(old_value))
1255 Возвращает res
```

<a id="sym-1619894"></a>

## boost::atomics::detail::base_atomic_ref_common::base_atomic_ref_common

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 91 · function

```
BOOST_FORCEINLINE boost::atomics::detail::base_atomic_ref_common::base_atomic_ref_common(value_type & v)
```

Границы Ctags · строки 91–94

```
93 Вызывает BOOST_ATOMIC_DETAIL_CLEAR_PADDING(const_cast< unqualified_value_type* >(m_value))
```

<a id="sym-1619895"></a>

## boost::atomics::detail::base_atomic_ref_common::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 96 · function

```
BOOST_FORCEINLINE value_type & boost::atomics::detail::base_atomic_ref_common::value() const
```

Границы Ctags · строки 96–96

```
96 Возвращает *m_value
```

<a id="sym-1619896"></a>

## boost::atomics::detail::base_atomic_ref_common::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 99 · function

```
BOOST_FORCEINLINE storage_type & boost::atomics::detail::base_atomic_ref_common::storage() const
```

Границы Ctags · строки 99–102

```
101 Возвращает *reinterpret_cast< storage_type* >(const_cast< unqualified_value_type* >(m_value))
```

<a id="sym-1619897"></a>

## boost::atomics::detail::base_atomic_ref_common::is_lock_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 105 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref_common::is_lock_free() const
```

Границы Ctags · строки 105–111

```
110 Возвращает is_always_lock_free
```

<a id="sym-1619898"></a>

## boost::atomics::detail::base_atomic_ref_common::has_native_wait_notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 113 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref_common::has_native_wait_notify() const
```

Границы Ctags · строки 113–116

```
115 Возвращает wait_operations::has_native_wait_notify(this->storage())
```

<a id="sym-1619899"></a>

## boost::atomics::detail::base_atomic_ref_common::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 118 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref_common::notify_one() const
```

Границы Ctags · строки 118–121

```
120 Вызывает wait_operations::notify_one(this->storage())
```

<a id="sym-1619900"></a>

## boost::atomics::detail::base_atomic_ref_common::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 123 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref_common::notify_all() const
```

Границы Ctags · строки 123–126

```
125 Вызывает wait_operations::notify_all(this->storage())
```

<a id="sym-1619901"></a>

## boost::atomics::detail::base_atomic_ref::base_atomic_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 167 · function

```
boost::atomics::detail::base_atomic_ref::base_atomic_ref(base_atomic_ref const & that)
```

Границы Ctags · строки 167–170

```
169 Пустое тело функции.
```

<a id="sym-1619902"></a>

## boost::atomics::detail::base_atomic_ref::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 172 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::store(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 172–179

```
174 Вызывает BOOST_ASSERT(order != memory_order_consume)
175 Вызывает BOOST_ASSERT(order != memory_order_acquire)
176 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
178 Вызывает core_operations::store(this->storage(), atomics::detail::bitwise_cast< storage_type >(v), order)
```

<a id="sym-1619903"></a>

## boost::atomics::detail::base_atomic_ref::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 181 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::load(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 181–187

```
183 Вызывает BOOST_ASSERT(order != memory_order_release)
184 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
186 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::load(this->storage(), order))
```

<a id="sym-1619904"></a>

## boost::atomics::detail::base_atomic_ref::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 189 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::exchange(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 189–192

```
191 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::exchange(this->storage(), atomics::detail::bitwise_cast< storage_type >(v), order))
```

<a id="sym-1619905"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 194 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order) const
```

Границы Ctags · строки 194–201

```
196 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
197 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
198 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
200 Возвращает compare_exchange_strong_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619906"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 203 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 203–206

```
205 Возвращает compare_exchange_strong(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619907"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 208 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order) const
```

Границы Ctags · строки 208–215

```
210 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
211 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
212 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
214 Возвращает compare_exchange_weak_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619908"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 217 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 217–220

```
219 Возвращает compare_exchange_weak(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619909"></a>

## boost::atomics::detail::base_atomic_ref::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 222 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::wait(value_arg_type old_val,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 222–228

```
224 Вызывает BOOST_ASSERT(order != memory_order_release)
225 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
227 Возвращает atomics::detail::bitwise_cast< value_type >(wait_operations::wait(this->storage(), atomics::detail::bitwise_cast< storage_type >(old_val), order))
```

<a id="sym-1619910"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 233 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type) const
```

Границы Ctags · строки 233–236

```
235 Возвращает core_operations::compare_exchange_strong(this->storage(), reinterpret_cast< storage_type& >(expected), atomics::detail::bitwise_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619911"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 238 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type) const
```

Границы Ctags · строки 238–244

```
240 Объявляет — storage_type old_value = atomics::detail::bitwise_cast< storage_type >(expected);
241 Объявляет — const bool res = core_operations::compare_exchange_strong(this->storage(), old_value, atomics::detail::bitwise_cast< storage_type >(desired), success_order, failure_order);
242 Записывает в expected значение atomics::detail::bitwise_cast< value_type >(old_value)
243 Возвращает res
```

<a id="sym-1619912"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 246 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type) const
```

Границы Ctags · строки 246–249

```
248 Возвращает core_operations::compare_exchange_weak(this->storage(), reinterpret_cast< storage_type& >(expected), atomics::detail::bitwise_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619913"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 251 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type) const
```

Границы Ctags · строки 251–257

```
253 Объявляет — storage_type old_value = atomics::detail::bitwise_cast< storage_type >(expected);
254 Объявляет — const bool res = core_operations::compare_exchange_weak(this->storage(), old_value, atomics::detail::bitwise_cast< storage_type >(desired), success_order, failure_order);
255 Записывает в expected значение atomics::detail::bitwise_cast< value_type >(old_value)
256 Возвращает res
```

<a id="sym-1619914"></a>

## boost::atomics::detail::base_atomic_ref::base_atomic_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 286 · function

```
boost::atomics::detail::base_atomic_ref::base_atomic_ref(base_atomic_ref const & that)
```

Границы Ctags · строки 286–289

```
288 Пустое тело функции.
```

<a id="sym-1619915"></a>

## boost::atomics::detail::base_atomic_ref::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 291 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::store(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 291–298

```
293 Вызывает BOOST_ASSERT(order != memory_order_consume)
294 Вызывает BOOST_ASSERT(order != memory_order_acquire)
295 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
297 Вызывает core_operations::store(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619916"></a>

## boost::atomics::detail::base_atomic_ref::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 300 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::load(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 300–306

```
302 Вызывает BOOST_ASSERT(order != memory_order_release)
303 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
305 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::load(this->storage(), order))
```

<a id="sym-1619917"></a>

## boost::atomics::detail::base_atomic_ref::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 308 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::exchange(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 308–311

```
310 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::exchange(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619918"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 313 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order) const
```

Границы Ctags · строки 313–320

```
315 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
316 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
317 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
319 Возвращает compare_exchange_strong_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619919"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 322 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 322–325

```
324 Возвращает compare_exchange_strong(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619920"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 327 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order) const
```

Границы Ctags · строки 327–334

```
329 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
330 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
331 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
333 Возвращает compare_exchange_weak_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619921"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 336 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 336–339

```
338 Возвращает compare_exchange_weak(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619922"></a>

## boost::atomics::detail::base_atomic_ref::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 341 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::wait(value_arg_type old_val,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 341–347

```
343 Вызывает BOOST_ASSERT(order != memory_order_release)
344 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
346 Возвращает atomics::detail::bitwise_cast< value_type >(wait_operations::wait(this->storage(), static_cast< storage_type >(old_val), order))
```

<a id="sym-1619923"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 352 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type) const
```

Границы Ctags · строки 352–355

```
354 Возвращает core_operations::compare_exchange_strong(this->storage(), reinterpret_cast< storage_type& >(expected), static_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619924"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 357 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type) const
```

Границы Ctags · строки 357–363

```
359 Объявляет — storage_type old_value = static_cast< storage_type >(expected);
360 Объявляет — const bool res = core_operations::compare_exchange_strong(this->storage(), old_value, static_cast< storage_type >(desired), success_order, failure_order);
361 Записывает в expected значение atomics::detail::bitwise_cast< value_type >(old_value)
362 Возвращает res
```

<a id="sym-1619925"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 365 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type) const
```

Границы Ctags · строки 365–368

```
367 Возвращает core_operations::compare_exchange_weak(this->storage(), reinterpret_cast< storage_type& >(expected), static_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619926"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 370 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type) const
```

Границы Ctags · строки 370–376

```
372 Объявляет — storage_type old_value = static_cast< storage_type >(expected);
373 Объявляет — const bool res = core_operations::compare_exchange_weak(this->storage(), old_value, static_cast< storage_type >(desired), success_order, failure_order);
374 Записывает в expected значение atomics::detail::bitwise_cast< value_type >(old_value)
375 Возвращает res
```

<a id="sym-1619927"></a>

## boost::atomics::detail::base_atomic_ref::base_atomic_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 407 · function

```
boost::atomics::detail::base_atomic_ref::base_atomic_ref(base_atomic_ref const & that)
```

Границы Ctags · строки 407–410

```
409 Пустое тело функции.
```

<a id="sym-1619928"></a>

## boost::atomics::detail::base_atomic_ref::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 413 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::store(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 413–420

```
415 Вызывает BOOST_ASSERT(order != memory_order_consume)
416 Вызывает BOOST_ASSERT(order != memory_order_acquire)
417 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
419 Вызывает core_operations::store(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619929"></a>

## boost::atomics::detail::base_atomic_ref::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 422 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::load(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 422–428

```
424 Вызывает BOOST_ASSERT(order != memory_order_release)
425 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
427 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::load(this->storage(), order))
```

<a id="sym-1619930"></a>

## boost::atomics::detail::base_atomic_ref::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 430 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::fetch_add(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 430–433

```
432 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::fetch_add(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619931"></a>

## boost::atomics::detail::base_atomic_ref::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 435 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::fetch_sub(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 435–438

```
437 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::fetch_sub(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619932"></a>

## boost::atomics::detail::base_atomic_ref::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 440 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::exchange(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 440–443

```
442 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::exchange(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619933"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 445 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order) const
```

Границы Ctags · строки 445–452

```
447 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
448 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
449 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
451 Возвращает compare_exchange_strong_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619934"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 454 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 454–457

```
456 Возвращает compare_exchange_strong(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619935"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 459 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order) const
```

Границы Ctags · строки 459–466

```
461 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
462 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
463 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
465 Возвращает compare_exchange_weak_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619936"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 468 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 468–471

```
470 Возвращает compare_exchange_weak(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619937"></a>

## boost::atomics::detail::base_atomic_ref::fetch_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 473 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::fetch_and(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 473–476

```
475 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::fetch_and(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619938"></a>

## boost::atomics::detail::base_atomic_ref::fetch_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 478 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::fetch_or(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 478–481

```
480 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::fetch_or(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619939"></a>

## boost::atomics::detail::base_atomic_ref::fetch_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 483 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::fetch_xor(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 483–486

```
485 Возвращает atomics::detail::bitwise_cast< value_type >(core_operations::fetch_xor(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619940"></a>

## boost::atomics::detail::base_atomic_ref::fetch_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 489 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::fetch_negate(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 489–492

```
491 Возвращает atomics::detail::bitwise_cast< value_type >(extra_operations::fetch_negate(this->storage(), order))
```

<a id="sym-1619941"></a>

## boost::atomics::detail::base_atomic_ref::fetch_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 494 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::fetch_complement(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 494–497

```
496 Возвращает atomics::detail::bitwise_cast< value_type >(extra_operations::fetch_complement(this->storage(), order))
```

<a id="sym-1619942"></a>

## boost::atomics::detail::base_atomic_ref::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 499 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::add(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 499–502

```
501 Возвращает atomics::detail::bitwise_cast< value_type >(extra_operations::add(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619943"></a>

## boost::atomics::detail::base_atomic_ref::sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 504 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::sub(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 504–507

```
506 Возвращает atomics::detail::bitwise_cast< value_type >(extra_operations::sub(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619944"></a>

## boost::atomics::detail::base_atomic_ref::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 509 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::negate(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 509–512

```
511 Возвращает atomics::detail::bitwise_cast< value_type >(extra_operations::negate(this->storage(), order))
```

<a id="sym-1619945"></a>

## boost::atomics::detail::base_atomic_ref::bitwise_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 514 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::bitwise_and(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 514–517

```
516 Возвращает atomics::detail::bitwise_cast< value_type >(extra_operations::bitwise_and(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619946"></a>

## boost::atomics::detail::base_atomic_ref::bitwise_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 519 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::bitwise_or(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 519–522

```
521 Возвращает atomics::detail::bitwise_cast< value_type >(extra_operations::bitwise_or(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619947"></a>

## boost::atomics::detail::base_atomic_ref::bitwise_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 524 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::bitwise_xor(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 524–527

```
526 Возвращает atomics::detail::bitwise_cast< value_type >(extra_operations::bitwise_xor(this->storage(), static_cast< storage_type >(v), order))
```

<a id="sym-1619948"></a>

## boost::atomics::detail::base_atomic_ref::bitwise_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 529 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::bitwise_complement(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 529–532

```
531 Возвращает atomics::detail::bitwise_cast< value_type >(extra_operations::bitwise_complement(this->storage(), order))
```

<a id="sym-1619949"></a>

## boost::atomics::detail::base_atomic_ref::opaque_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 534 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::opaque_add(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 534–537

```
536 Вызывает extra_operations::opaque_add(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619950"></a>

## boost::atomics::detail::base_atomic_ref::opaque_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 539 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::opaque_sub(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 539–542

```
541 Вызывает extra_operations::opaque_sub(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619951"></a>

## boost::atomics::detail::base_atomic_ref::opaque_negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 544 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::opaque_negate(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 544–547

```
546 Вызывает extra_operations::opaque_negate(this->storage(), order)
```

<a id="sym-1619952"></a>

## boost::atomics::detail::base_atomic_ref::opaque_and

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 549 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::opaque_and(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 549–552

```
551 Вызывает extra_operations::opaque_and(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619953"></a>

## boost::atomics::detail::base_atomic_ref::opaque_or

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 554 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::opaque_or(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 554–557

```
556 Вызывает extra_operations::opaque_or(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619954"></a>

## boost::atomics::detail::base_atomic_ref::opaque_xor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 559 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::opaque_xor(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 559–562

```
561 Вызывает extra_operations::opaque_xor(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619955"></a>

## boost::atomics::detail::base_atomic_ref::opaque_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 564 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::opaque_complement(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 564–567

```
566 Вызывает extra_operations::opaque_complement(this->storage(), order)
```

<a id="sym-1619956"></a>

## boost::atomics::detail::base_atomic_ref::add_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 569 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::add_and_test(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 569–572

```
571 Возвращает extra_operations::add_and_test(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619957"></a>

## boost::atomics::detail::base_atomic_ref::sub_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 574 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::sub_and_test(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 574–577

```
576 Возвращает extra_operations::sub_and_test(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619958"></a>

## boost::atomics::detail::base_atomic_ref::negate_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 579 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::negate_and_test(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 579–582

```
581 Возвращает extra_operations::negate_and_test(this->storage(), order)
```

<a id="sym-1619959"></a>

## boost::atomics::detail::base_atomic_ref::and_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 584 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::and_and_test(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 584–587

```
586 Возвращает extra_operations::and_and_test(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619960"></a>

## boost::atomics::detail::base_atomic_ref::or_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 589 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::or_and_test(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 589–592

```
591 Возвращает extra_operations::or_and_test(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619961"></a>

## boost::atomics::detail::base_atomic_ref::xor_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 594 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::xor_and_test(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 594–597

```
596 Возвращает extra_operations::xor_and_test(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619962"></a>

## boost::atomics::detail::base_atomic_ref::complement_and_test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 599 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::complement_and_test(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 599–602

```
601 Возвращает extra_operations::complement_and_test(this->storage(), order)
```

<a id="sym-1619963"></a>

## boost::atomics::detail::base_atomic_ref::bit_test_and_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 604 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::bit_test_and_set(unsigned int bit_number,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 604–608

```
606 Вызывает BOOST_ASSERT(bit_number < sizeof(value_type) * 8u)
607 Возвращает extra_operations::bit_test_and_set(this->storage(), bit_number, order)
```

<a id="sym-1619964"></a>

## boost::atomics::detail::base_atomic_ref::bit_test_and_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 610 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::bit_test_and_reset(unsigned int bit_number,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 610–614

```
612 Вызывает BOOST_ASSERT(bit_number < sizeof(value_type) * 8u)
613 Возвращает extra_operations::bit_test_and_reset(this->storage(), bit_number, order)
```

<a id="sym-1619965"></a>

## boost::atomics::detail::base_atomic_ref::bit_test_and_complement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 616 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::bit_test_and_complement(unsigned int bit_number,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 616–620

```
618 Вызывает BOOST_ASSERT(bit_number < sizeof(value_type) * 8u)
619 Возвращает extra_operations::bit_test_and_complement(this->storage(), bit_number, order)
```

<a id="sym-1619966"></a>

## boost::atomics::detail::base_atomic_ref::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 623 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator ++(int) const
```

Возвращает результат fetch_add с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 623–626

```
625 Возвращает fetch_add(1)
```

<a id="sym-1619967"></a>

## boost::atomics::detail::base_atomic_ref::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 628 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator ++() const
```

Возвращает результат add с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 628–631

```
630 Возвращает add(1)
```

<a id="sym-1619968"></a>

## boost::atomics::detail::base_atomic_ref::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 633 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator --(int) const
```

Возвращает результат fetch_sub с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 633–636

```
635 Возвращает fetch_sub(1)
```

<a id="sym-1619969"></a>

## boost::atomics::detail::base_atomic_ref::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 638 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator --() const
```

Возвращает результат sub с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 638–641

```
640 Возвращает sub(1)
```

<a id="sym-1619970"></a>

## boost::atomics::detail::base_atomic_ref::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 643 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator +=(difference_type v) const
```

Возвращает результат add с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 643–646

```
645 Возвращает add(v)
```

<a id="sym-1619971"></a>

## boost::atomics::detail::base_atomic_ref::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 648 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator -=(difference_type v) const
```

Возвращает результат sub с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 648–651

```
650 Возвращает sub(v)
```

<a id="sym-1619972"></a>

## boost::atomics::detail::base_atomic_ref::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 653 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator &=(value_type v) const
```

Возвращает результат bitwise_and с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 653–656

```
655 Возвращает bitwise_and(v)
```

<a id="sym-1619973"></a>

## boost::atomics::detail::base_atomic_ref::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 658 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator |=(value_type v) const
```

Возвращает результат bitwise_or с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 658–661

```
660 Возвращает bitwise_or(v)
```

<a id="sym-1619974"></a>

## boost::atomics::detail::base_atomic_ref::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 663 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::operator ^=(value_type v) const
```

Возвращает результат bitwise_xor с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 663–666

```
665 Возвращает bitwise_xor(v)
```

<a id="sym-1619975"></a>

## boost::atomics::detail::base_atomic_ref::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 668 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::wait(value_arg_type old_val,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 668–674

```
670 Вызывает BOOST_ASSERT(order != memory_order_release)
671 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
673 Возвращает atomics::detail::bitwise_cast< value_type >(wait_operations::wait(this->storage(), static_cast< storage_type >(old_val), order))
```

<a id="sym-1619976"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 679 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type) const
```

Границы Ctags · строки 679–682

```
681 Возвращает core_operations::compare_exchange_strong(this->storage(), reinterpret_cast< storage_type& >(expected), static_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619977"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 684 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type) const
```

Границы Ctags · строки 684–690

```
686 Объявляет — storage_type old_value = static_cast< storage_type >(expected);
687 Объявляет — const bool res = core_operations::compare_exchange_strong(this->storage(), old_value, static_cast< storage_type >(desired), success_order, failure_order);
688 Записывает в expected значение atomics::detail::bitwise_cast< value_type >(old_value)
689 Возвращает res
```

<a id="sym-1619978"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 692 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type) const
```

Границы Ctags · строки 692–695

```
694 Возвращает core_operations::compare_exchange_weak(this->storage(), reinterpret_cast< storage_type& >(expected), static_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619979"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 697 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type) const
```

Границы Ctags · строки 697–703

```
699 Объявляет — storage_type old_value = static_cast< storage_type >(expected);
700 Объявляет — const bool res = core_operations::compare_exchange_weak(this->storage(), old_value, static_cast< storage_type >(desired), success_order, failure_order);
701 Записывает в expected значение atomics::detail::bitwise_cast< value_type >(old_value)
702 Возвращает res
```

<a id="sym-1619980"></a>

## boost::atomics::detail::base_atomic_ref::base_atomic_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 731 · function

```
boost::atomics::detail::base_atomic_ref::base_atomic_ref(base_atomic_ref const & that)
```

Границы Ctags · строки 731–734

```
733 Пустое тело функции.
```

<a id="sym-1619981"></a>

## boost::atomics::detail::base_atomic_ref::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 737 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::store(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 737–744

```
739 Вызывает BOOST_ASSERT(order != memory_order_consume)
740 Вызывает BOOST_ASSERT(order != memory_order_acquire)
741 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
743 Вызывает core_operations::store(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619982"></a>

## boost::atomics::detail::base_atomic_ref::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 746 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::load(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 746–752

```
748 Вызывает BOOST_ASSERT(order != memory_order_release)
749 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
751 Возвращает !!core_operations::load(this->storage(), order)
```

<a id="sym-1619983"></a>

## boost::atomics::detail::base_atomic_ref::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 754 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::exchange(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 754–757

```
756 Возвращает !!core_operations::exchange(this->storage(), static_cast< storage_type >(v), order)
```

<a id="sym-1619984"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 759 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order) const
```

Границы Ctags · строки 759–766

```
761 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
762 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
763 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
765 Возвращает compare_exchange_strong_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619985"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 768 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 768–771

```
770 Возвращает compare_exchange_strong(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619986"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 773 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order) const
```

Границы Ctags · строки 773–780

```
775 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
776 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
777 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
779 Возвращает compare_exchange_weak_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1619987"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 782 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 782–785

```
784 Возвращает compare_exchange_weak(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

<a id="sym-1619988"></a>

## boost::atomics::detail::base_atomic_ref::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 787 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::wait(value_arg_type old_val,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 787–793

```
789 Вызывает BOOST_ASSERT(order != memory_order_release)
790 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
792 Возвращает !!wait_operations::wait(this->storage(), static_cast< storage_type >(old_val), order)
```

<a id="sym-1619989"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 798 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type) const
```

Границы Ctags · строки 798–801

```
800 Возвращает core_operations::compare_exchange_strong(this->storage(), reinterpret_cast< storage_type& >(expected), static_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619990"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 803 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type) const
```

Границы Ctags · строки 803–809

```
805 Объявляет — storage_type old_value = static_cast< storage_type >(expected);
806 Объявляет — const bool res = core_operations::compare_exchange_strong(this->storage(), old_value, static_cast< storage_type >(desired), success_order, failure_order);
807 Записывает в expected значение !!old_value
808 Возвращает res
```

<a id="sym-1619991"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 811 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::false_type) const
```

Границы Ctags · строки 811–814

```
813 Возвращает core_operations::compare_exchange_weak(this->storage(), reinterpret_cast< storage_type& >(expected), static_cast< storage_type >(desired), success_order, failure_order)
```

<a id="sym-1619992"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 816 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_weak_impl(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order,atomics::detail::true_type) const
```

Границы Ctags · строки 816–822

```
818 Объявляет — storage_type old_value = static_cast< storage_type >(expected);
819 Объявляет — const bool res = core_operations::compare_exchange_weak(this->storage(), old_value, static_cast< storage_type >(desired), success_order, failure_order);
820 Записывает в expected значение !!old_value
821 Возвращает res
```

<a id="sym-1619993"></a>

## boost::atomics::detail::base_atomic_ref::base_atomic_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 860 · function

```
boost::atomics::detail::base_atomic_ref::base_atomic_ref(base_atomic_ref const & that)
```

Границы Ctags · строки 860–868

```
865 Ветка препроцессора — #if defined(BOOST_ATOMIC_NO_CLEAR_PADDING)
866   Вызывает this->clear_padding_bits(has_padding_bits())
```

<a id="sym-1619994"></a>

## boost::atomics::detail::base_atomic_ref::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 870 · function

```
BOOST_FORCEINLINE void boost::atomics::detail::base_atomic_ref::store(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 870–877

```
872 Вызывает BOOST_ASSERT(order != memory_order_consume)
873 Вызывает BOOST_ASSERT(order != memory_order_acquire)
874 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
876 Вызывает core_operations::store(this->storage(), atomics::detail::bitwise_fp_cast< storage_type >(v), order)
```

<a id="sym-1619995"></a>

## boost::atomics::detail::base_atomic_ref::load

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 879 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::load(memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 879–885

```
881 Вызывает BOOST_ASSERT(order != memory_order_release)
882 Вызывает BOOST_ASSERT(order != memory_order_acq_rel)
884 Возвращает atomics::detail::bitwise_fp_cast< value_type >(core_operations::load(this->storage(), order))
```

<a id="sym-1619996"></a>

## boost::atomics::detail::base_atomic_ref::fetch_add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 887 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::fetch_add(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 887–890

```
889 Возвращает fp_operations::fetch_add(this->storage(), v, order)
```

<a id="sym-1619997"></a>

## boost::atomics::detail::base_atomic_ref::fetch_sub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 892 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::fetch_sub(difference_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 892–895

```
894 Возвращает fp_operations::fetch_sub(this->storage(), v, order)
```

<a id="sym-1619998"></a>

## boost::atomics::detail::base_atomic_ref::exchange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 897 · function

```
BOOST_FORCEINLINE value_type boost::atomics::detail::base_atomic_ref::exchange(value_arg_type v,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 897–900

```
899 Возвращает atomics::detail::bitwise_fp_cast< value_type >(core_operations::exchange(this->storage(), atomics::detail::bitwise_fp_cast< storage_type >(v), order))
```

<a id="sym-1619999"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 902 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order success_order,memory_order failure_order) const
```

Границы Ctags · строки 902–909

```
904 Вызывает BOOST_ASSERT(failure_order != memory_order_release)
905 Вызывает BOOST_ASSERT(failure_order != memory_order_acq_rel)
906 Вызывает BOOST_ASSERT(cas_failure_order_must_not_be_stronger_than_success_order(success_order, failure_order))
908 Возвращает compare_exchange_strong_impl(expected, desired, success_order, failure_order, cxchg_use_bitwise_cast())
```

<a id="sym-1620000"></a>

## boost::atomics::detail::base_atomic_ref::compare_exchange_strong

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/atomic/detail/atomic_ref_impl.hpp, строка 911 · function

```
BOOST_FORCEINLINE bool boost::atomics::detail::base_atomic_ref::compare_exchange_strong(value_type & expected,value_arg_type desired,memory_order order=memory_order_seq_cst) const
```

Границы Ctags · строки 911–914

```
913 Возвращает compare_exchange_strong(expected, desired, order, atomics::detail::deduce_failure_order(order))
```

