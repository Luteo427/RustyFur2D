# Записи 2073001–2074000

[По модулям](README.md) · [Предыдущий том](symbols-2073.md) · [Следующий том](symbols-2075.md)

<a id="sym-2073001"></a>

## asio::buffer_registration::get_context

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 207 · function

```
execution_context & asio::buffer_registration::get_context(const T & t,enable_if_t<!execution::is_executor<T>::value> * =0)
```

Возвращает результат t.context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 207–211

```
210 Возвращает t.context()
```

<a id="sym-2073002"></a>

## asio::buffer_registration::init_buffers

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 215 · function

```
void asio::buffer_registration::init_buffers(execution_context & ctx,Iterator begin,Iterator end)
```

AST · строки 215–248

```
217 Объявляет — std::size_t n = std::distance(begin, end);
218 Вызывает buffers_.resize(n)
220 Ветка препроцессора — #if defined(ASIO_HAS_IO_URING)
221   Записывает в service_ значение &use_service<detail::io_uring_service>(ctx)
222   Объявляет — std::vector<iovec, ASIO_REBIND_ALLOC(allocator_type, iovec)> iovecs(n, ASIO_REBIND_ALLOC(allocator_type, iovec)( buffers_.get_allocator()));
228 Объявляет — Iterator iter = begin;
229 Цикл — for (int index = 0; iter != end; ++index, ++iter)
231   Объявляет — mutable_buffer b(*iter);
232   Объявляет — std::size_t i = static_cast<std::size_t>(index);
233   Записывает в buffers_[i] значение this->make_buffer(b, &ctx, index)
235   Ветка препроцессора — #if defined(ASIO_HAS_IO_URING)
236     Записывает в iovecs[i].iov_base значение buffers_[i].data()
237     Записывает в iovecs[i].iov_len значение buffers_[i].size()
241 Ветка препроцессора — #if defined(ASIO_HAS_IO_URING)
242   Если (n > 0)
244     Вызывает service_->register_buffers(&iovecs[0], static_cast<unsigned>(iovecs.size()))
```

<a id="sym-2073003"></a>

## asio::register_buffers

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 263 · function

```
ASIO_NODISCARD buffer_registration<MutableBufferSequence> asio::register_buffers(const Executor & ex,const MutableBufferSequence & buffer_sequence,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 263–270

```
269 Возвращает buffer_registration<MutableBufferSequence>(ex, buffer_sequence)
```

<a id="sym-2073004"></a>

## asio::register_buffers

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 276 · function

```
ASIO_NODISCARD buffer_registration<MutableBufferSequence,Allocator> asio::register_buffers(const Executor & ex,const MutableBufferSequence & buffer_sequence,const Allocator & alloc,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 276–284

```
282 Возвращает buffer_registration<MutableBufferSequence, Allocator>( ex, buffer_sequence, alloc)
```

<a id="sym-2073005"></a>

## asio::register_buffers

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 290 · function

```
ASIO_NODISCARD buffer_registration<MutableBufferSequence> asio::register_buffers(ExecutionContext & ctx,const MutableBufferSequence & buffer_sequence,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 290–297

```
296 Возвращает buffer_registration<MutableBufferSequence>(ctx, buffer_sequence)
```

<a id="sym-2073006"></a>

## asio::register_buffers

Source/ThirdParty/asio/1.30.2/asio/buffer_registration.hpp, строка 304 · function

```
ASIO_NODISCARD buffer_registration<MutableBufferSequence,Allocator> asio::register_buffers(ExecutionContext & ctx,const MutableBufferSequence & buffer_sequence,const Allocator & alloc,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 304–312

```
310 Возвращает buffer_registration<MutableBufferSequence, Allocator>( ctx, buffer_sequence, alloc)
```

<a id="sym-2073007"></a>

## asio::buffered_read_stream::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 70 · prototype

```
asio::buffered_read_stream::ASIO_STATIC_CONSTANT(std::size_t,default_buffer_size=1024)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2073008"></a>

## asio::buffered_read_stream::buffered_read_stream

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 75 · function

```
asio::buffered_read_stream::buffered_read_stream(Arg && a)
```

AST · строки 75–79

```
76 Инициализирует — : next_layer_(static_cast<Arg&&>(a)), storage_(default_buffer_size)
78 Пустое тело функции.
```

<a id="sym-2073009"></a>

## asio::buffered_read_stream::buffered_read_stream

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 83 · function

```
asio::buffered_read_stream::buffered_read_stream(Arg && a,std::size_t buffer_size)
```

AST · строки 83–88

```
85 Инициализирует — : next_layer_(static_cast<Arg&&>(a)), storage_(buffer_size)
87 Пустое тело функции.
```

<a id="sym-2073010"></a>

## asio::buffered_read_stream::next_layer

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 91 · function

```
next_layer_type & asio::buffered_read_stream::next_layer()
```

Границы Ctags · строки 91–94

```
93 Возвращает next_layer_
```

<a id="sym-2073011"></a>

## asio::buffered_read_stream::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 97 · function

```
lowest_layer_type & asio::buffered_read_stream::lowest_layer()
```

Возвращает результат next_layer_.lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97–100

```
99 Возвращает next_layer_.lowest_layer()
```

<a id="sym-2073012"></a>

## asio::buffered_read_stream::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 103 · function

```
const lowest_layer_type & asio::buffered_read_stream::lowest_layer() const
```

Возвращает результат next_layer_.lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 103–106

```
105 Возвращает next_layer_.lowest_layer()
```

<a id="sym-2073013"></a>

## asio::buffered_read_stream::get_executor

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 109 · function

```
executor_type asio::buffered_read_stream::get_executor()
```

AST · строки 109–112

```
111 Возвращает next_layer_.lowest_layer().get_executor()
```

<a id="sym-2073014"></a>

## asio::buffered_read_stream::close

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 115 · function

```
void asio::buffered_read_stream::close()
```

Передаёт управление next_layer_.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает next_layer_.close()
```

<a id="sym-2073015"></a>

## asio::buffered_read_stream::close

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 121 · function

```
ASIO_SYNC_OP_VOID asio::buffered_read_stream::close(asio::error_code & ec)
```

AST · строки 121–125

```
123 Вызывает next_layer_.close(ec)
124 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2073016"></a>

## asio::buffered_read_stream::write_some

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 130 · function

```
std::size_t asio::buffered_read_stream::write_some(const ConstBufferSequence & buffers)
```

Возвращает результат next_layer_.write_some с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает next_layer_.write_some(buffers)
```

<a id="sym-2073017"></a>

## asio::buffered_read_stream::write_some

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 138 · function

```
std::size_t asio::buffered_read_stream::write_some(const ConstBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат next_layer_.write_some с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–142

```
141 Возвращает next_layer_.write_some(buffers, ec)
```

<a id="sym-2073018"></a>

## asio::buffered_read_stream::async_write_some

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 153 · function

```
decltype(declval<conditional_t<true,Stream &,WriteHandler>> ().async_write_some (buffers,static_cast<WriteHandler &&> (handler))) asio::buffered_read_stream::async_write_some(const ConstBufferSequence & buffers,WriteHandler && handler=default_completion_token_t<executor_type> ())
```

AST · строки 153–161

```
159 Возвращает next_layer_.async_write_some(buffers, static_cast<WriteHandler&&>(handler))
```

<a id="sym-2073019"></a>

## asio::buffered_read_stream::fill

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 165 · prototype

```
std::size_t asio::buffered_read_stream::fill()
```

[Разбор связанной реализации](symbols-2078.md#sym-2077452)

Комментарий исходника

```
Fill the buffer with some data. Returns the number of bytes placed in the
buffer as a result of the operation. Throws an exception on failure.
```

<a id="sym-2073020"></a>

## asio::buffered_read_stream::fill

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 169 · prototype

```
std::size_t asio::buffered_read_stream::fill(asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077453)

Комментарий исходника

```
Fill the buffer with some data. Returns the number of bytes placed in the
buffer as a result of the operation, or 0 if an error occurred.
```

<a id="sym-2073021"></a>

## asio::buffered_read_stream::async_fill

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 179 · prototype

```
decltype(async_initiate<ReadHandler,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_buffered_fill<Stream>> (),handler,declval<detail::buffered_stream_storage * > ())) asio::buffered_read_stream::async_fill(ReadHandler && handler=default_completion_token_t<executor_type> ())
```

[Разбор связанной реализации](symbols-2078.md#sym-2077464)

<a id="sym-2073022"></a>

## asio::buffered_read_stream::read_some

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 190 · prototype

```
std::size_t asio::buffered_read_stream::read_some(const MutableBufferSequence & buffers)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077465)

Комментарий исходника

```
Read some data from the stream. Returns the number of bytes read. Throws
an exception on failure.
```

<a id="sym-2073023"></a>

## asio::buffered_read_stream::read_some

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 195 · prototype

```
std::size_t asio::buffered_read_stream::read_some(const MutableBufferSequence & buffers,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077466)

Комментарий исходника

```
Read some data from the stream. Returns the number of bytes read or 0 if
an error occurred.
```

<a id="sym-2073024"></a>

## asio::buffered_read_stream::async_read_some

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 207 · prototype

```
decltype(async_initiate<ReadHandler,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_buffered_read_some<Stream>> (),handler,declval<detail::buffered_stream_storage * > (),buffers)) asio::buffered_read_stream::async_read_some(const MutableBufferSequence & buffers,ReadHandler && handler=default_completion_token_t<executor_type> ())
```

[Разбор связанной реализации](symbols-2078.md#sym-2077477)

<a id="sym-2073025"></a>

## asio::buffered_read_stream::peek

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 218 · prototype

```
std::size_t asio::buffered_read_stream::peek(const MutableBufferSequence & buffers)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077478)

Комментарий исходника

```
Peek at the incoming data on the stream. Returns the number of bytes read.
Throws an exception on failure.
```

<a id="sym-2073026"></a>

## asio::buffered_read_stream::peek

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 223 · prototype

```
std::size_t asio::buffered_read_stream::peek(const MutableBufferSequence & buffers,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077479)

Комментарий исходника

```
Peek at the incoming data on the stream. Returns the number of bytes read,
or 0 if an error occurred.
```

<a id="sym-2073027"></a>

## asio::buffered_read_stream::in_avail

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 227 · function

```
std::size_t asio::buffered_read_stream::in_avail()
```

Возвращает результат storage_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает storage_.size()
```

<a id="sym-2073028"></a>

## asio::buffered_read_stream::in_avail

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 233 · function

```
std::size_t asio::buffered_read_stream::in_avail(asio::error_code & ec)
```

AST · строки 233–237

```
235 Записывает в ec значение asio::error_code()
236 Возвращает storage_.size()
```

<a id="sym-2073029"></a>

## asio::buffered_read_stream::copy

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 243 · function

```
std::size_t asio::buffered_read_stream::copy(const MutableBufferSequence & buffers)
```

AST · строки 243–249

```
245 Объявляет — std::size_t bytes_copied = asio::buffer_copy( buffers, storage_.data(), storage_.size());
247 Вызывает storage_.consume(bytes_copied)
248 Возвращает bytes_copied
```

<a id="sym-2073030"></a>

## asio::buffered_read_stream::peek_copy

Source/ThirdParty/asio/1.30.2/asio/buffered_read_stream.hpp, строка 255 · function

```
std::size_t asio::buffered_read_stream::peek_copy(const MutableBufferSequence & buffers)
```

AST · строки 255–258

```
257 Возвращает asio::buffer_copy(buffers, storage_.data(), storage_.size())
```

<a id="sym-2073031"></a>

## asio::buffered_stream::buffered_stream

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 59 · function

```
asio::buffered_stream::buffered_stream(Arg && a)
```

AST · строки 59–63

```
60 Инициализирует — : inner_stream_impl_(static_cast<Arg&&>(a)), stream_impl_(inner_stream_impl_)
62 Пустое тело функции.
```

<a id="sym-2073032"></a>

## asio::buffered_stream::buffered_stream

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 67 · function

```
asio::buffered_stream::buffered_stream(Arg && a,std::size_t read_buffer_size,std::size_t write_buffer_size)
```

AST · строки 67–72

```
69 Инициализирует — : inner_stream_impl_(static_cast<Arg&&>(a), write_buffer_size), stream_impl_(inner_stream_impl_, read_buffer_size)
71 Пустое тело функции.
```

<a id="sym-2073033"></a>

## asio::buffered_stream::next_layer

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 75 · function

```
next_layer_type & asio::buffered_stream::next_layer()
```

Границы Ctags · строки 75–78

```
77 Возвращает stream_impl_.next_layer().next_layer()
```

<a id="sym-2073034"></a>

## asio::buffered_stream::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 81 · function

```
lowest_layer_type & asio::buffered_stream::lowest_layer()
```

Возвращает результат stream_impl_.lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81–84

```
83 Возвращает stream_impl_.lowest_layer()
```

<a id="sym-2073035"></a>

## asio::buffered_stream::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 87 · function

```
const lowest_layer_type & asio::buffered_stream::lowest_layer() const
```

Возвращает результат stream_impl_.lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87–90

```
89 Возвращает stream_impl_.lowest_layer()
```

<a id="sym-2073036"></a>

## asio::buffered_stream::get_executor

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 93 · function

```
executor_type asio::buffered_stream::get_executor()
```

AST · строки 93–96

```
95 Возвращает stream_impl_.lowest_layer().get_executor()
```

<a id="sym-2073037"></a>

## asio::buffered_stream::close

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 99 · function

```
void asio::buffered_stream::close()
```

Передаёт управление stream_impl_.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает stream_impl_.close()
```

<a id="sym-2073038"></a>

## asio::buffered_stream::close

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 105 · function

```
ASIO_SYNC_OP_VOID asio::buffered_stream::close(asio::error_code & ec)
```

AST · строки 105–109

```
107 Вызывает stream_impl_.close(ec)
108 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2073039"></a>

## asio::buffered_stream::flush

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 114 · function

```
std::size_t asio::buffered_stream::flush()
```

AST · строки 114–117

```
116 Возвращает stream_impl_.next_layer().flush()
```

<a id="sym-2073040"></a>

## asio::buffered_stream::flush

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 122 · function

```
std::size_t asio::buffered_stream::flush(asio::error_code & ec)
```

AST · строки 122–125

```
124 Возвращает stream_impl_.next_layer().flush(ec)
```

<a id="sym-2073041"></a>

## asio::buffered_stream::async_flush

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 135 · function

```
decltype(declval<buffered_write_stream<Stream> &> ().async_flush (static_cast<WriteHandler &&> (handler))) asio::buffered_stream::async_flush(WriteHandler && handler=default_completion_token_t<executor_type> ())
```

AST · строки 135–143

```
141 Возвращает stream_impl_.next_layer().async_flush( static_cast<WriteHandler&&>(handler))
```

<a id="sym-2073042"></a>

## asio::buffered_stream::write_some

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 148 · function

```
std::size_t asio::buffered_stream::write_some(const ConstBufferSequence & buffers)
```

Возвращает результат stream_impl_.write_some с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает stream_impl_.write_some(buffers)
```

<a id="sym-2073043"></a>

## asio::buffered_stream::write_some

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 156 · function

```
std::size_t asio::buffered_stream::write_some(const ConstBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат stream_impl_.write_some с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–160

```
159 Возвращает stream_impl_.write_some(buffers, ec)
```

<a id="sym-2073044"></a>

## asio::buffered_stream::async_write_some

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 171 · function

```
decltype(declval<Stream &> ().async_write_some (buffers,static_cast<WriteHandler &&> (handler))) asio::buffered_stream::async_write_some(const ConstBufferSequence & buffers,WriteHandler && handler=default_completion_token_t<executor_type> ())
```

AST · строки 171–179

```
177 Возвращает stream_impl_.async_write_some(buffers, static_cast<WriteHandler&&>(handler))
```

<a id="sym-2073045"></a>

## asio::buffered_stream::fill

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 183 · function

```
std::size_t asio::buffered_stream::fill()
```

Возвращает результат stream_impl_.fill без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает stream_impl_.fill()
```

<a id="sym-2073046"></a>

## asio::buffered_stream::fill

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 190 · function

```
std::size_t asio::buffered_stream::fill(asio::error_code & ec)
```

Возвращает результат stream_impl_.fill с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает stream_impl_.fill(ec)
```

<a id="sym-2073047"></a>

## asio::buffered_stream::async_fill

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 203 · function

```
decltype(declval<buffered_read_stream<buffered_write_stream<Stream>> &> ().async_fill (static_cast<ReadHandler &&> (handler))) asio::buffered_stream::async_fill(ReadHandler && handler=default_completion_token_t<executor_type> ())
```

AST · строки 203–211

```
210 Возвращает stream_impl_.async_fill(static_cast<ReadHandler&&>(handler))
```

<a id="sym-2073048"></a>

## asio::buffered_stream::read_some

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 216 · function

```
std::size_t asio::buffered_stream::read_some(const MutableBufferSequence & buffers)
```

Возвращает результат stream_impl_.read_some с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает stream_impl_.read_some(buffers)
```

<a id="sym-2073049"></a>

## asio::buffered_stream::read_some

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 224 · function

```
std::size_t asio::buffered_stream::read_some(const MutableBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат stream_impl_.read_some с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–228

```
227 Возвращает stream_impl_.read_some(buffers, ec)
```

<a id="sym-2073050"></a>

## asio::buffered_stream::async_read_some

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 239 · function

```
decltype(declval<Stream &> ().async_read_some (buffers,static_cast<ReadHandler &&> (handler))) asio::buffered_stream::async_read_some(const MutableBufferSequence & buffers,ReadHandler && handler=default_completion_token_t<executor_type> ())
```

AST · строки 239–247

```
245 Возвращает stream_impl_.async_read_some(buffers, static_cast<ReadHandler&&>(handler))
```

<a id="sym-2073051"></a>

## asio::buffered_stream::peek

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 252 · function

```
std::size_t asio::buffered_stream::peek(const MutableBufferSequence & buffers)
```

Возвращает результат stream_impl_.peek с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает stream_impl_.peek(buffers)
```

<a id="sym-2073052"></a>

## asio::buffered_stream::peek

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 260 · function

```
std::size_t asio::buffered_stream::peek(const MutableBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат stream_impl_.peek с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–264

```
263 Возвращает stream_impl_.peek(buffers, ec)
```

<a id="sym-2073053"></a>

## asio::buffered_stream::in_avail

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 267 · function

```
std::size_t asio::buffered_stream::in_avail()
```

Возвращает результат stream_impl_.in_avail без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает stream_impl_.in_avail()
```

<a id="sym-2073054"></a>

## asio::buffered_stream::in_avail

Source/ThirdParty/asio/1.30.2/asio/buffered_stream.hpp, строка 273 · function

```
std::size_t asio::buffered_stream::in_avail(asio::error_code & ec)
```

Возвращает результат stream_impl_.in_avail с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает stream_impl_.in_avail(ec)
```

<a id="sym-2073055"></a>

## asio::buffered_write_stream::ASIO_STATIC_CONSTANT

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 70 · prototype

```
asio::buffered_write_stream::ASIO_STATIC_CONSTANT(std::size_t,default_buffer_size=1024)
```

[Одноимённые определения макроса](macros.md#macro-32)

<a id="sym-2073056"></a>

## asio::buffered_write_stream::buffered_write_stream

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 75 · function

```
asio::buffered_write_stream::buffered_write_stream(Arg && a)
```

AST · строки 75–79

```
76 Инициализирует — : next_layer_(static_cast<Arg&&>(a)), storage_(default_buffer_size)
78 Пустое тело функции.
```

<a id="sym-2073057"></a>

## asio::buffered_write_stream::buffered_write_stream

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 83 · function

```
asio::buffered_write_stream::buffered_write_stream(Arg && a,std::size_t buffer_size)
```

AST · строки 83–88

```
85 Инициализирует — : next_layer_(static_cast<Arg&&>(a)), storage_(buffer_size)
87 Пустое тело функции.
```

<a id="sym-2073058"></a>

## asio::buffered_write_stream::next_layer

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 91 · function

```
next_layer_type & asio::buffered_write_stream::next_layer()
```

Границы Ctags · строки 91–94

```
93 Возвращает next_layer_
```

<a id="sym-2073059"></a>

## asio::buffered_write_stream::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 97 · function

```
lowest_layer_type & asio::buffered_write_stream::lowest_layer()
```

Возвращает результат next_layer_.lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 97–100

```
99 Возвращает next_layer_.lowest_layer()
```

<a id="sym-2073060"></a>

## asio::buffered_write_stream::lowest_layer

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 103 · function

```
const lowest_layer_type & asio::buffered_write_stream::lowest_layer() const
```

Возвращает результат next_layer_.lowest_layer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 103–106

```
105 Возвращает next_layer_.lowest_layer()
```

<a id="sym-2073061"></a>

## asio::buffered_write_stream::get_executor

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 109 · function

```
executor_type asio::buffered_write_stream::get_executor()
```

AST · строки 109–112

```
111 Возвращает next_layer_.lowest_layer().get_executor()
```

<a id="sym-2073062"></a>

## asio::buffered_write_stream::close

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 115 · function

```
void asio::buffered_write_stream::close()
```

Передаёт управление next_layer_.close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает next_layer_.close()
```

<a id="sym-2073063"></a>

## asio::buffered_write_stream::close

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 121 · function

```
ASIO_SYNC_OP_VOID asio::buffered_write_stream::close(asio::error_code & ec)
```

AST · строки 121–125

```
123 Вызывает next_layer_.close(ec)
124 Вызывает ASIO_SYNC_OP_VOID_RETURN(ec)
```

<a id="sym-2073064"></a>

## asio::buffered_write_stream::flush

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 130 · prototype

```
std::size_t asio::buffered_write_stream::flush()
```

[Разбор связанной реализации](symbols-2078.md#sym-2077480)

Комментарий исходника

```
Flush all data from the buffer to the next layer. Returns the number of
bytes written to the next layer on the last write operation. Throws an
exception on failure.
```

<a id="sym-2073065"></a>

## asio::buffered_write_stream::flush

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 135 · prototype

```
std::size_t asio::buffered_write_stream::flush(asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077481)

Комментарий исходника

```
Flush all data from the buffer to the next layer. Returns the number of
bytes written to the next layer on the last write operation, or 0 if an
error occurred.
```

<a id="sym-2073066"></a>

## asio::buffered_write_stream::async_flush

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 145 · prototype

```
decltype(async_initiate<WriteHandler,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_buffered_flush<Stream>> (),handler,declval<detail::buffered_stream_storage * > ())) asio::buffered_write_stream::async_flush(WriteHandler && handler=default_completion_token_t<executor_type> ())
```

[Разбор связанной реализации](symbols-2078.md#sym-2077492)

<a id="sym-2073067"></a>

## asio::buffered_write_stream::write_some

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 156 · prototype

```
std::size_t asio::buffered_write_stream::write_some(const ConstBufferSequence & buffers)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077493)

Комментарий исходника

```
Write the given data to the stream. Returns the number of bytes written.
Throws an exception on failure.
```

<a id="sym-2073068"></a>

## asio::buffered_write_stream::write_some

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 161 · prototype

```
std::size_t asio::buffered_write_stream::write_some(const ConstBufferSequence & buffers,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077494)

Комментарий исходника

```
Write the given data to the stream. Returns the number of bytes written,
or 0 if an error occurred and the error handler did not throw.
```

<a id="sym-2073069"></a>

## asio::buffered_write_stream::async_write_some

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 173 · prototype

```
decltype(async_initiate<WriteHandler,void (asio::error_code,std::size_t)> (declval<detail::initiate_async_buffered_write_some<Stream>> (),handler,declval<detail::buffered_stream_storage * > (),buffers)) asio::buffered_write_stream::async_write_some(const ConstBufferSequence & buffers,WriteHandler && handler=default_completion_token_t<executor_type> ())
```

[Разбор связанной реализации](symbols-2078.md#sym-2077505)

<a id="sym-2073070"></a>

## asio::buffered_write_stream::read_some

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 184 · function

```
std::size_t asio::buffered_write_stream::read_some(const MutableBufferSequence & buffers)
```

Возвращает результат next_layer_.read_some с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает next_layer_.read_some(buffers)
```

<a id="sym-2073071"></a>

## asio::buffered_write_stream::read_some

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 192 · function

```
std::size_t asio::buffered_write_stream::read_some(const MutableBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат next_layer_.read_some с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–196

```
195 Возвращает next_layer_.read_some(buffers, ec)
```

<a id="sym-2073072"></a>

## asio::buffered_write_stream::async_read_some

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 207 · function

```
decltype(declval<conditional_t<true,Stream &,ReadHandler>> ().async_read_some (buffers,static_cast<ReadHandler &&> (handler))) asio::buffered_write_stream::async_read_some(const MutableBufferSequence & buffers,ReadHandler && handler=default_completion_token_t<executor_type> ())
```

AST · строки 207–215

```
213 Возвращает next_layer_.async_read_some(buffers, static_cast<ReadHandler&&>(handler))
```

<a id="sym-2073073"></a>

## asio::buffered_write_stream::peek

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 220 · function

```
std::size_t asio::buffered_write_stream::peek(const MutableBufferSequence & buffers)
```

Возвращает результат next_layer_.peek с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает next_layer_.peek(buffers)
```

<a id="sym-2073074"></a>

## asio::buffered_write_stream::peek

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 228 · function

```
std::size_t asio::buffered_write_stream::peek(const MutableBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат next_layer_.peek с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–232

```
231 Возвращает next_layer_.peek(buffers, ec)
```

<a id="sym-2073075"></a>

## asio::buffered_write_stream::in_avail

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 235 · function

```
std::size_t asio::buffered_write_stream::in_avail()
```

Возвращает результат next_layer_.in_avail без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает next_layer_.in_avail()
```

<a id="sym-2073076"></a>

## asio::buffered_write_stream::in_avail

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 241 · function

```
std::size_t asio::buffered_write_stream::in_avail(asio::error_code & ec)
```

Возвращает результат next_layer_.in_avail с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает next_layer_.in_avail(ec)
```

<a id="sym-2073077"></a>

## asio::buffered_write_stream::copy

Source/ThirdParty/asio/1.30.2/asio/buffered_write_stream.hpp, строка 250 · prototype

```
std::size_t asio::buffered_write_stream::copy(const ConstBufferSequence & buffers)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077506)

Комментарий исходника

```
Copy data into the internal buffer from the specified source buffer.
Returns the number of bytes copied.
```

<a id="sym-2073078"></a>

## asio::buffers_iterator::buffers_iterator

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 156 · function

```
asio::buffers_iterator::buffers_iterator()
```

AST · строки 156–164

```
157 Инициализирует — : current_buffer_(), current_buffer_position_(0), begin_(), current_(), end_(), position_(0)
163 Пустое тело функции.
```

<a id="sym-2073079"></a>

## asio::buffers_iterator::begin

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 167 · function

```
buffers_iterator asio::buffers_iterator::begin(const BufferSequence & buffers)
```

Границы Ctags · строки 167–184

```
172 Объявляет — buffers_iterator new_iter;
173 Записывает в new_iter.begin_ значение asio::buffer_sequence_begin(buffers)
174 Записывает в new_iter.current_ значение asio::buffer_sequence_begin(buffers)
175 Записывает в new_iter.end_ значение asio::buffer_sequence_end(buffers)
176 Цикл с условием — while (new_iter.current_ != new_iter.end_)
178   Записывает в new_iter.current_buffer_ значение *new_iter.current_
179   Если (new_iter.current_buffer_.size() > 0)
180     Выходит из ближайшего цикла или switch — break;
181   Операция — ++new_iter.current_
183 Возвращает new_iter
```

<a id="sym-2073080"></a>

## asio::buffers_iterator::end

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 187 · function

```
buffers_iterator asio::buffers_iterator::end(const BufferSequence & buffers)
```

Границы Ctags · строки 187–203

```
192 Объявляет — buffers_iterator new_iter;
193 Записывает в new_iter.begin_ значение asio::buffer_sequence_begin(buffers)
194 Записывает в new_iter.current_ значение asio::buffer_sequence_begin(buffers)
195 Записывает в new_iter.end_ значение asio::buffer_sequence_end(buffers)
196 Цикл с условием — while (new_iter.current_ != new_iter.end_)
198   Объявляет — buffer_type buffer = *new_iter.current_;
199   Обновляет new_iter.position_ операцией += с buffer.size()
200   Операция — ++new_iter.current_
202 Возвращает new_iter
```

<a id="sym-2073081"></a>

## asio::buffers_iterator::operator *

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 206 · function

```
reference asio::buffers_iterator::operator *() const
```

Возвращает результат dereference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает dereference()
```

<a id="sym-2073082"></a>

## asio::buffers_iterator::operator ->

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 212 · function

```
pointer asio::buffers_iterator::operator ->() const
```

AST · строки 212–215

```
214 Возвращает &dereference()
```

<a id="sym-2073083"></a>

## asio::buffers_iterator::operator []

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 218 · function

```
reference asio::buffers_iterator::operator [](std::ptrdiff_t difference) const
```

AST · строки 218–223

```
220 Объявляет — buffers_iterator tmp(*this);
221 Вызывает tmp.advance(difference)
222 Возвращает *tmp
```

<a id="sym-2073084"></a>

## asio::buffers_iterator::operator ++

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 226 · function

```
buffers_iterator & asio::buffers_iterator::operator ++()
```

Границы Ctags · строки 226–230

```
228 Вызывает increment()
229 Возвращает *this
```

<a id="sym-2073085"></a>

## asio::buffers_iterator::operator ++

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 233 · function

```
buffers_iterator asio::buffers_iterator::operator ++(int)
```

AST · строки 233–238

```
235 Объявляет — buffers_iterator tmp(*this);
236 Операция — ++*this
237 Возвращает tmp
```

<a id="sym-2073086"></a>

## asio::buffers_iterator::operator --

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 241 · function

```
buffers_iterator & asio::buffers_iterator::operator --()
```

Границы Ctags · строки 241–245

```
243 Вызывает decrement()
244 Возвращает *this
```

<a id="sym-2073087"></a>

## asio::buffers_iterator::operator --

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 248 · function

```
buffers_iterator asio::buffers_iterator::operator --(int)
```

AST · строки 248–253

```
250 Объявляет — buffers_iterator tmp(*this);
251 Операция — --*this
252 Возвращает tmp
```

<a id="sym-2073088"></a>

## asio::buffers_iterator::operator +=

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 256 · function

```
buffers_iterator & asio::buffers_iterator::operator +=(std::ptrdiff_t difference)
```

Границы Ctags · строки 256–260

```
258 Вызывает advance(difference)
259 Возвращает *this
```

<a id="sym-2073089"></a>

## asio::buffers_iterator::operator -=

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 263 · function

```
buffers_iterator & asio::buffers_iterator::operator -=(std::ptrdiff_t difference)
```

Границы Ctags · строки 263–267

```
265 Вызывает advance(-difference)
266 Возвращает *this
```

<a id="sym-2073090"></a>

## asio::operator +

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 270 · function

```
buffers_iterator asio::operator +(const buffers_iterator & iter,std::ptrdiff_t difference)
```

AST · строки 270–276

```
273 Объявляет — buffers_iterator tmp(iter);
274 Вызывает tmp.advance(difference)
275 Возвращает tmp
```

<a id="sym-2073091"></a>

## asio::operator +

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 279 · function

```
buffers_iterator asio::operator +(std::ptrdiff_t difference,const buffers_iterator & iter)
```

AST · строки 279–285

```
282 Объявляет — buffers_iterator tmp(iter);
283 Вызывает tmp.advance(difference)
284 Возвращает tmp
```

<a id="sym-2073092"></a>

## asio::operator -

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 288 · function

```
buffers_iterator asio::operator -(const buffers_iterator & iter,std::ptrdiff_t difference)
```

AST · строки 288–294

```
291 Объявляет — buffers_iterator tmp(iter);
292 Вызывает tmp.advance(-difference)
293 Возвращает tmp
```

<a id="sym-2073093"></a>

## asio::operator -

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 297 · function

```
std::ptrdiff_t asio::operator -(const buffers_iterator & a,const buffers_iterator & b)
```

Возвращает результат b.distance_to с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 297–301

```
300 Возвращает b.distance_to(a)
```

<a id="sym-2073094"></a>

## asio::operator ==

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 304 · function

```
bool asio::operator ==(const buffers_iterator & a,const buffers_iterator & b)
```

Возвращает результат a.equal с аргументами b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает a.equal(b)
```

<a id="sym-2073095"></a>

## asio::operator !=

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 310 · function

```
bool asio::operator !=(const buffers_iterator & a,const buffers_iterator & b)
```

AST · строки 310–313

```
312 Возвращает !a.equal(b)
```

<a id="sym-2073096"></a>

## asio::operator <

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 316 · function

```
bool asio::operator <(const buffers_iterator & a,const buffers_iterator & b)
```

AST · строки 316–319

```
318 Возвращает a.distance_to(b) > 0
```

<a id="sym-2073097"></a>

## asio::operator <=

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 322 · function

```
bool asio::operator <=(const buffers_iterator & a,const buffers_iterator & b)
```

AST · строки 322–325

```
324 Возвращает !(b < a)
```

<a id="sym-2073098"></a>

## asio::operator >

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 328 · function

```
bool asio::operator >(const buffers_iterator & a,const buffers_iterator & b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 328–331

```
330 Возвращает b < a
```

<a id="sym-2073099"></a>

## asio::operator >=

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 334 · function

```
bool asio::operator >=(const buffers_iterator & a,const buffers_iterator & b)
```

AST · строки 334–337

```
336 Возвращает !(a < b)
```

<a id="sym-2073100"></a>

## asio::buffers_iterator::dereference

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 341 · function

```
reference asio::buffers_iterator::dereference() const
```

AST · строки 341–345

```
343 Возвращает static_cast<pointer>( current_buffer_.data())[current_buffer_position_]
```

<a id="sym-2073101"></a>

## asio::buffers_iterator::equal

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 348 · function

```
bool asio::buffers_iterator::equal(const buffers_iterator & other) const
```

Результат определяет оператор == для левого операнда position_ и правого операнда other.position_.

AST · строки 348–351

```
350 Возвращает position_ == other.position_
```

<a id="sym-2073102"></a>

## asio::buffers_iterator::increment

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 354 · function

```
void asio::buffers_iterator::increment()
```

AST · строки 354–374

```
356 Вызывает ASIO_ASSERT(current_ != end_ && "iterator out of bounds")
357 Операция — ++position_
360 Операция — ++current_buffer_position_
361 Если (current_buffer_position_ != current_buffer_.size())
362   Завершает вызов без значения
365 Операция — ++current_
366 Записывает в current_buffer_position_ значение 0
367 Цикл с условием — while (current_ != end_)
369   Записывает в current_buffer_ значение *current_
370   Если (current_buffer_.size() > 0)
371     Завершает вызов без значения
372   Операция — ++current_
```

<a id="sym-2073103"></a>

## asio::buffers_iterator::decrement

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 377 · function

```
void asio::buffers_iterator::decrement()
```

AST · строки 377–404

```
379 Вызывает ASIO_ASSERT(position_ > 0 && "iterator out of bounds")
380 Операция — --position_
383 Если (current_buffer_position_ != 0)
385   Операция — --current_buffer_position_
386   Завершает вызов без значения
390 Объявляет — buffer_sequence_iterator_type iter = current_;
391 Цикл с условием — while (iter != begin_)
393   Операция — --iter
394   Объявляет — buffer_type buffer = *iter;
395   Объявляет — std::size_t buffer_size = buffer.size();
396   Если (buffer_size > 0)
398     Записывает в current_ значение iter
399     Записывает в current_buffer_ значение buffer
400     Записывает в current_buffer_position_ значение buffer_size - 1
401     Завершает вызов без значения
```

<a id="sym-2073104"></a>

## asio::buffers_iterator::advance

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 407 · function

```
void asio::buffers_iterator::advance(std::ptrdiff_t n)
```

AST · строки 407–485

```
409 Если (n > 0)
411   Вызывает ASIO_ASSERT(current_ != end_ && "iterator out of bounds")
412   Цикл — for (;;)
414     Объявляет — std::ptrdiff_t current_buffer_balance = current_buffer_.size() - current_buffer_position_;
418     Если (current_buffer_balance > n)
420       Обновляет position_ операцией += с n
421       Обновляет current_buffer_position_ операцией += с n
422       Завершает вызов без значения
426     Обновляет n операцией -= с current_buffer_balance
427     Обновляет position_ операцией += с current_buffer_balance
431     Если (++current_ == end_)
433       Вызывает ASIO_ASSERT(n == 0 && "iterator out of bounds")
434       Записывает в current_buffer_ значение buffer_type()
435       Записывает в current_buffer_position_ значение 0
436       Завершает вызов без значения
438     Записывает в current_buffer_ значение *current_
439     Записывает в current_buffer_position_ значение 0
442 Иначе
442   Если (n < 0)
444     Объявляет — std::size_t abs_n = -n;
445     Вызывает ASIO_ASSERT(position_ >= abs_n && "iterator out of bounds")
446     Цикл — for (;;)
449       Если (current_buffer_position_ >= abs_n)
451         Обновляет position_ операцией -= с abs_n
452         Обновляет current_buffer_position_ операцией -= с abs_n
453         Завершает вызов без значения
457       Обновляет abs_n операцией -= с current_buffer_position_
458       Обновляет position_ операцией -= с current_buffer_position_
461       Если (current_ == begin_)
463         Вызывает ASIO_ASSERT(abs_n == 0 && "iterator out of bounds")
464         Записывает в current_buffer_position_ значение 0
465         Завершает вызов без значения
469       Объявляет — buffer_sequence_iterator_type iter = current_;
470       Цикл с условием — while (iter != begin_)
472         Операция — --iter
473         Объявляет — buffer_type buffer = *iter;
474         Объявляет — std::size_t buffer_size = buffer.size();
475         Если (buffer_size > 0)
477           Записывает в current_ значение iter
478           Записывает в current_buffer_ значение buffer
479           Записывает в current_buffer_position_ значение buffer_size
480           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2073105"></a>

## asio::buffers_iterator::distance_to

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 488 · function

```
std::ptrdiff_t asio::buffers_iterator::distance_to(const buffers_iterator & other) const
```

AST · строки 488–491

```
490 Возвращает other.position_ - position_
```

<a id="sym-2073106"></a>

## asio::buffers_begin

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 503 · function

```
buffers_iterator<BufferSequence> asio::buffers_begin(const BufferSequence & buffers)
```

AST · строки 503–507

```
506 Возвращает buffers_iterator<BufferSequence>::begin(buffers)
```

<a id="sym-2073107"></a>

## asio::buffers_end

Source/ThirdParty/asio/1.30.2/asio/buffers_iterator.hpp, строка 511 · function

```
buffers_iterator<BufferSequence> asio::buffers_end(const BufferSequence & buffers)
```

AST · строки 511–515

```
514 Возвращает buffers_iterator<BufferSequence>::end(buffers)
```

<a id="sym-2073108"></a>

## asio::detail::cancellation_handler_base::call

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 34 · prototype

```
void asio::detail::cancellation_handler_base::call(cancellation_type_t)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2073109"></a>

## asio::detail::cancellation_handler_base::destroy

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 35 · prototype

```
std::pair<void *,std::size_t> asio::detail::cancellation_handler_base::destroy()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2073110"></a>

## asio::detail::cancellation_handler_base::~cancellation_handler_base

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 38 · function

```
asio::detail::cancellation_handler_base::~cancellation_handler_base()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-2073111"></a>

## asio::detail::cancellation_handler::cancellation_handler

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 47 · function

```
asio::detail::cancellation_handler::cancellation_handler(std::size_t size,Args &&...args)
```

AST · строки 47–51

```
48 Инициализирует — : handler_(static_cast<Args&&>(args)...), size_(size)
50 Пустое тело функции.
```

<a id="sym-2073112"></a>

## asio::detail::cancellation_handler::call

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 53 · function

```
void asio::detail::cancellation_handler::call(cancellation_type_t type)
```

Передаёт управление handler_ с аргументами type. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает handler_(type)
```

<a id="sym-2073113"></a>

## asio::detail::cancellation_handler::destroy

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 58 · function

```
std::pair<void *,std::size_t> asio::detail::cancellation_handler::destroy()
```

AST с фрагментами · строки 58–63

```
60 Объявляет — std::pair<void*, std::size_t> mem(this, size_);
61 Вызывает this->cancellation_handler::~cancellation_handler()
62 Возвращает mem
```

<a id="sym-2073114"></a>

## asio::detail::cancellation_handler::handler

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 65 · function

```
Handler & asio::detail::cancellation_handler::handler()
```

Границы Ctags · строки 65–68

```
67 Возвращает handler_
```

<a id="sym-2073115"></a>

## asio::detail::cancellation_handler::~cancellation_handler

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 71 · function

```
asio::detail::cancellation_handler::~cancellation_handler()
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-2073116"></a>

## asio::cancellation_signal::cancellation_signal

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 87 · function

```
asio::cancellation_signal::cancellation_signal()
```

AST · строки 87–90

```
88 Инициализирует — : handler_(0)
89 Пустое тело функции.
```

<a id="sym-2073117"></a>

## asio::cancellation_signal::~cancellation_signal

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 92 · prototype

```
ASIO_DECL asio::cancellation_signal::~cancellation_signal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2073118"></a>

## asio::cancellation_signal::emit

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 95 · function

```
void asio::cancellation_signal::emit(cancellation_type_t type)
```

AST · строки 95–99

```
97 Если (handler_)
98   Вызывает handler_->call(type)
```

<a id="sym-2073119"></a>

## asio::cancellation_signal::slot

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 106 · prototype

```
cancellation_slot asio::cancellation_signal::slot()
```

[Разбор связанной реализации](symbols-2074.md#sym-2073133)

Комментарий исходника

```
The signal object must remain valid for as long the slot may be used.
Destruction of the signal invalidates the slot.
```

<a id="sym-2073120"></a>

## asio::cancellation_signal::cancellation_signal

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 109 · prototype

```
asio::cancellation_signal::cancellation_signal(const cancellation_signal &)
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2073121"></a>

## asio::cancellation_signal::operator =

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 110 · prototype

```
cancellation_signal & asio::cancellation_signal::operator =(const cancellation_signal &)
```

Явное объявление · строки 110–110

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2073122"></a>

## asio::cancellation_slot::cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 120 · function

```
asio::cancellation_slot::cancellation_slot()
```

AST · строки 120–123

```
121 Инициализирует — : handler_(0)
122 Пустое тело функции.
```

<a id="sym-2073123"></a>

## asio::cancellation_slot::emplace

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 143 · function

```
CancellationHandler & asio::cancellation_slot::emplace(Args &&...args)
```

Границы Ctags · строки 143–156

```
145 Операция — typedef detail::cancellation_handler<CancellationHandler> cancellation_handler_type;
147 Объявляет — auto_delete_helper del = { prepare_memory( sizeof(cancellation_handler_type), alignof(CancellationHandler)) };
150 Объявляет — cancellation_handler_type* handler_obj = new (del.mem.first) cancellation_handler_type( del.mem.second, static_cast<Args&&>(args)...);
153 Записывает в del.mem.first значение 0
154 Записывает в *handler_ значение handler_obj
155 Возвращает handler_obj->handler()
```

<a id="sym-2073124"></a>

## asio::cancellation_slot::assign

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 172 · function

```
decay_t<CancellationHandler> & asio::cancellation_slot::assign(CancellationHandler && handler)
```

Границы Ctags · строки 172–176

```
174 Возвращает this->emplace<decay_t<CancellationHandler>>( static_cast<CancellationHandler&&>(handler))
```

<a id="sym-2073125"></a>

## asio::cancellation_slot::clear

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 182 · prototype

```
ASIO_DECL void asio::cancellation_slot::clear()
```

Комментарий исходника

```
Destroys any existing handler in the slot.
```

<a id="sym-2073126"></a>

## asio::cancellation_slot::is_connected

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 185 · function

```
bool asio::cancellation_slot::is_connected() const
```

Результат определяет оператор != для левого операнда handler_ и правого операнда 0.

AST · строки 185–188

```
187 Возвращает handler_ != 0
```

<a id="sym-2073127"></a>

## asio::cancellation_slot::has_handler

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 191 · function

```
bool asio::cancellation_slot::has_handler() const
```

AST · строки 191–194

```
193 Возвращает handler_ != 0 && *handler_ != 0
```

<a id="sym-2073128"></a>

## asio::operator ==

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 197 · function

```
bool asio::operator ==(const cancellation_slot & lhs,const cancellation_slot & rhs)
```

Результат определяет оператор == для левого операнда lhs.handler_ и правого операнда rhs.handler_.

AST · строки 197–201

```
200 Возвращает lhs.handler_ == rhs.handler_
```

<a id="sym-2073129"></a>

## asio::operator !=

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 204 · function

```
bool asio::operator !=(const cancellation_slot & lhs,const cancellation_slot & rhs)
```

Результат определяет оператор != для левого операнда lhs.handler_ и правого операнда rhs.handler_.

AST · строки 204–208

```
207 Возвращает lhs.handler_ != rhs.handler_
```

<a id="sym-2073130"></a>

## asio::cancellation_slot::cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 213 · function

```
asio::cancellation_slot::cancellation_slot(int,detail::cancellation_handler_base ** handler)
```

AST · строки 213–217

```
215 Инициализирует — : handler_(handler)
216 Пустое тело функции.
```

<a id="sym-2073131"></a>

## asio::cancellation_slot::prepare_memory

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 219 · prototype

```
ASIO_DECL std::pair<void *,std::size_t> asio::cancellation_slot::prepare_memory(std::size_t size,std::size_t align)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073132"></a>

## asio::cancellation_slot::auto_delete_helper::~auto_delete_helper

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 226 · prototype

```
ASIO_DECL asio::cancellation_slot::auto_delete_helper::~auto_delete_helper()
```

Реализация для этой записи пока не установлена.

<a id="sym-2073133"></a>

## asio::cancellation_signal::slot

Source/ThirdParty/asio/1.30.2/asio/cancellation_signal.hpp, строка 232 · function

```
cancellation_slot asio::cancellation_signal::slot()
```

Возвращает результат cancellation_slot с аргументами 0, &handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает cancellation_slot(0, &handler_)
```

<a id="sym-2073134"></a>

## asio::cancellation_filter::operator ()

Source/ThirdParty/asio/1.30.2/asio/cancellation_state.hpp, строка 34 · function

```
cancellation_type_t asio::cancellation_filter::operator ()(cancellation_type_t type) const
```

AST · строки 34–38

```
37 Возвращает type & Mask
```

<a id="sym-2073135"></a>

## asio::cancellation_state::cancellation_state

Source/ThirdParty/asio/1.30.2/asio/cancellation_state.hpp, строка 83 · function

```
asio::cancellation_state::cancellation_state()
```

AST · строки 83–86

```
84 Инициализирует — : impl_(0)
85 Пустое тело функции.
```

<a id="sym-2073136"></a>

## asio::cancellation_state::cancellation_state

Source/ThirdParty/asio/1.30.2/asio/cancellation_state.hpp, строка 98 · function

```
asio::cancellation_state::cancellation_state(CancellationSlot slot)
```

AST · строки 98–101

```
99 Инициализирует — : impl_(slot.is_connected() ? &slot.template emplace<impl<>>() : 0)
100 Пустое тело функции.
```

<a id="sym-2073137"></a>

## asio::cancellation_state::cancellation_state

Source/ThirdParty/asio/1.30.2/asio/cancellation_state.hpp, строка 122 · function

```
asio::cancellation_state::cancellation_state(CancellationSlot slot,Filter filter)
```

AST · строки 122–127

```
123 Инициализирует — : impl_(slot.is_connected() ? &slot.template emplace<impl<Filter, Filter>>(filter, filter) : 0)
126 Пустое тело функции.
```

<a id="sym-2073138"></a>

## asio::cancellation_state::cancellation_state

Source/ThirdParty/asio/1.30.2/asio/cancellation_state.hpp, строка 154 · function

```
asio::cancellation_state::cancellation_state(CancellationSlot slot,InFilter in_filter,OutFilter out_filter)
```

AST · строки 154–162

```
156 Инициализирует — : impl_(slot.is_connected() ? &slot.template emplace<impl<InFilter, OutFilter>>( static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter)) : 0)
161 Пустое тело функции.
```

<a id="sym-2073139"></a>

## asio::cancellation_state::slot

Source/ThirdParty/asio/1.30.2/asio/cancellation_state.hpp, строка 168 · function

```
cancellation_slot asio::cancellation_state::slot() const
```

AST · строки 168–171

```
170 Возвращает impl_ ? impl_->signal_.slot() : cancellation_slot()
```

<a id="sym-2073140"></a>

## asio::cancellation_state::cancelled

Source/ThirdParty/asio/1.30.2/asio/cancellation_state.hpp, строка 174 · function

```
cancellation_type_t asio::cancellation_state::cancelled() const
```

AST · строки 174–177

```
176 Возвращает impl_ ? impl_->cancelled_ : cancellation_type_t()
```

<a id="sym-2073141"></a>

## asio::cancellation_state::clear

Source/ThirdParty/asio/1.30.2/asio/cancellation_state.hpp, строка 180 · function

```
void asio::cancellation_state::clear(cancellation_type_t mask=cancellation_type::all)
```

AST · строки 180–185

```
183 Если (impl_)
184   Обновляет impl_->cancelled_ операцией &= с ~mask
```

<a id="sym-2073142"></a>

## asio::cancellation_state::impl_base::impl_base

Source/ThirdParty/asio/1.30.2/asio/cancellation_state.hpp, строка 190 · function

```
asio::cancellation_state::impl_base::impl_base()
```

AST · строки 190–193

```
191 Инициализирует — : cancelled_()
192 Пустое тело функции.
```

<a id="sym-2073143"></a>

## asio::cancellation_state::impl::impl

Source/ThirdParty/asio/1.30.2/asio/cancellation_state.hpp, строка 204 · function

```
asio::cancellation_state::impl::impl()
```

AST · строки 204–208

```
205 Инициализирует — : in_filter_(), out_filter_()
207 Пустое тело функции.
```

<a id="sym-2073144"></a>

## asio::cancellation_state::impl::impl

Source/ThirdParty/asio/1.30.2/asio/cancellation_state.hpp, строка 210 · function

```
asio::cancellation_state::impl::impl(InFilter in_filter,OutFilter out_filter)
```

AST · строки 210–214

```
211 Инициализирует — : in_filter_(static_cast<InFilter&&>(in_filter)), out_filter_(static_cast<OutFilter&&>(out_filter))
213 Пустое тело функции.
```

<a id="sym-2073145"></a>

## asio::cancellation_state::impl::operator ()

Source/ThirdParty/asio/1.30.2/asio/cancellation_state.hpp, строка 216 · function

```
void asio::cancellation_state::impl::operator ()(cancellation_type_t in)
```

AST · строки 216–222

```
218 Записывает в this->cancelled_ значение in_filter_(in)
219 Объявляет — cancellation_type_t out = out_filter_(this->cancelled_);
220 Если (out != cancellation_type::none)
221   Вызывает this->signal_.emit(out)
```

<a id="sym-2073146"></a>

## asio::operator !

Source/ThirdParty/asio/1.30.2/asio/cancellation_type.hpp, строка 73 · function

```
bool asio::operator !(cancellation_type_t x)
```

AST · строки 73–76

```
75 Возвращает static_cast<unsigned int>(x) == 0
```

<a id="sym-2073147"></a>

## asio::operator &

Source/ThirdParty/asio/1.30.2/asio/cancellation_type.hpp, строка 82 · function

```
cancellation_type_t asio::operator &(cancellation_type_t x,cancellation_type_t y)
```

AST · строки 82–87

```
85 Возвращает static_cast<cancellation_type_t>( static_cast<unsigned int>(x) & static_cast<unsigned int>(y))
```

<a id="sym-2073148"></a>

## asio::operator |

Source/ThirdParty/asio/1.30.2/asio/cancellation_type.hpp, строка 93 · function

```
cancellation_type_t asio::operator |(cancellation_type_t x,cancellation_type_t y)
```

AST · строки 93–98

```
96 Возвращает static_cast<cancellation_type_t>( static_cast<unsigned int>(x) | static_cast<unsigned int>(y))
```

<a id="sym-2073149"></a>

## asio::operator ^

Source/ThirdParty/asio/1.30.2/asio/cancellation_type.hpp, строка 104 · function

```
cancellation_type_t asio::operator ^(cancellation_type_t x,cancellation_type_t y)
```

AST · строки 104–109

```
107 Возвращает static_cast<cancellation_type_t>( static_cast<unsigned int>(x) ^ static_cast<unsigned int>(y))
```

<a id="sym-2073150"></a>

## asio::operator ~

Source/ThirdParty/asio/1.30.2/asio/cancellation_type.hpp, строка 115 · function

```
cancellation_type_t asio::operator ~(cancellation_type_t x)
```

AST · строки 115–118

```
117 Возвращает static_cast<cancellation_type_t>(~static_cast<unsigned int>(x))
```

<a id="sym-2073151"></a>

## asio::operator &=

Source/ThirdParty/asio/1.30.2/asio/cancellation_type.hpp, строка 124 · function

```
cancellation_type_t & asio::operator &=(cancellation_type_t & x,cancellation_type_t y)
```

Границы Ctags · строки 124–129

```
127 Записывает в x значение x & y
128 Возвращает x
```

<a id="sym-2073152"></a>

## asio::operator |=

Source/ThirdParty/asio/1.30.2/asio/cancellation_type.hpp, строка 135 · function

```
cancellation_type_t & asio::operator |=(cancellation_type_t & x,cancellation_type_t y)
```

Границы Ctags · строки 135–140

```
138 Записывает в x значение x | y
139 Возвращает x
```

<a id="sym-2073153"></a>

## asio::operator ^=

Source/ThirdParty/asio/1.30.2/asio/cancellation_type.hpp, строка 146 · function

```
cancellation_type_t & asio::operator ^=(cancellation_type_t & x,cancellation_type_t y)
```

Границы Ctags · строки 146–151

```
149 Записывает в x значение x ^ y
150 Возвращает x
```

<a id="sym-2073154"></a>

## asio::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/co_spawn.hpp, строка 111 · prototype

```
asio::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr,T))
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2078.md#sym-2077535) · [вариант 2](symbols-2078.md#sym-2077537)

<a id="sym-2073155"></a>

## asio::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/co_spawn.hpp, строка 175 · prototype

```
asio::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr))
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2078.md#sym-2077536) · [вариант 2](symbols-2078.md#sym-2077538)

<a id="sym-2073156"></a>

## asio::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/co_spawn.hpp, строка 248 · prototype

```
asio::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr,T))
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2078.md#sym-2077535) · [вариант 2](symbols-2078.md#sym-2077537)

<a id="sym-2073157"></a>

## asio::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/co_spawn.hpp, строка 315 · prototype

```
asio::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr))
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2078.md#sym-2077536) · [вариант 2](symbols-2078.md#sym-2077538)

<a id="sym-2073158"></a>

## asio::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/co_spawn.hpp, строка 411 · prototype

```
asio::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,typename detail::awaitable_signature<result_of_t<F ()>>::type)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2078.md#sym-2077539) · [вариант 2](symbols-2078.md#sym-2077540)

<a id="sym-2073159"></a>

## asio::ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/asio/1.30.2/asio/co_spawn.hpp, строка 505 · prototype

```
asio::ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,typename detail::awaitable_signature<result_of_t<F ()>>::type)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-2078.md#sym-2077539) · [вариант 2](symbols-2078.md#sym-2077540)

<a id="sym-2073160"></a>

## asio::detail::adapt_completion_condition_result

Source/ThirdParty/asio/1.30.2/asio/completion_condition.hpp, строка 32 · function

```
std::size_t asio::detail::adapt_completion_condition_result(bool result)
```

Выбирает возвращаемое выражение по условию result. При истинном условии вычисляется 0, при ложном — default_max_transfer_size.

AST · строки 32–35

```
34 Возвращает result ? 0 : default_max_transfer_size
```

<a id="sym-2073161"></a>

## asio::detail::adapt_completion_condition_result

Source/ThirdParty/asio/1.30.2/asio/completion_condition.hpp, строка 40 · function

```
std::size_t asio::detail::adapt_completion_condition_result(std::size_t result)
```

AST · строки 40–43

```
42 Возвращает result
```

<a id="sym-2073162"></a>

## asio::detail::transfer_all_t::operator ()

Source/ThirdParty/asio/1.30.2/asio/completion_condition.hpp, строка 51 · function

```
std::size_t asio::detail::transfer_all_t::operator ()(const Error & err,std::size_t)
```

AST · строки 51–54

```
53 Возвращает !!err ? 0 : default_max_transfer_size
```

<a id="sym-2073163"></a>

## asio::detail::transfer_at_least_t::transfer_at_least_t

Source/ThirdParty/asio/1.30.2/asio/completion_condition.hpp, строка 62 · function

```
asio::detail::transfer_at_least_t::transfer_at_least_t(std::size_t minimum)
```

AST · строки 62–65

```
63 Инициализирует — : minimum_(minimum)
64 Пустое тело функции.
```

<a id="sym-2073164"></a>

## asio::detail::transfer_at_least_t::operator ()

Source/ThirdParty/asio/1.30.2/asio/completion_condition.hpp, строка 68 · function

```
std::size_t asio::detail::transfer_at_least_t::operator ()(const Error & err,std::size_t bytes_transferred)
```

AST · строки 68–72

```
70 Возвращает (!!err || bytes_transferred >= minimum_) ? 0 : default_max_transfer_size
```

<a id="sym-2073165"></a>

## asio::detail::transfer_exactly_t::transfer_exactly_t

Source/ThirdParty/asio/1.30.2/asio/completion_condition.hpp, строка 83 · function

```
asio::detail::transfer_exactly_t::transfer_exactly_t(std::size_t size)
```

AST · строки 83–86

```
84 Инициализирует — : size_(size)
85 Пустое тело функции.
```

<a id="sym-2073166"></a>

## asio::detail::transfer_exactly_t::operator ()

Source/ThirdParty/asio/1.30.2/asio/completion_condition.hpp, строка 89 · function

```
std::size_t asio::detail::transfer_exactly_t::operator ()(const Error & err,std::size_t bytes_transferred)
```

AST · строки 89–94

```
91 Возвращает (!!err || bytes_transferred >= size_) ? 0 : (size_ - bytes_transferred < default_max_transfer_size ? size_ - bytes_transferred : std::size_t(default_max_transfer_size))
```

<a id="sym-2073167"></a>

## asio::transfer_all

Source/ThirdParty/asio/1.30.2/asio/completion_condition.hpp, строка 136 · prototype

```
unspecified asio::transfer_all()
```

Реализация для этой записи пока не установлена.

<a id="sym-2073168"></a>

## asio::transfer_all

Source/ThirdParty/asio/1.30.2/asio/completion_condition.hpp, строка 138 · function

```
detail::transfer_all_t asio::transfer_all()
```

Возвращает результат detail::transfer_all_t без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает detail::transfer_all_t()
```

<a id="sym-2073169"></a>

## asio::transfer_at_least

Source/ThirdParty/asio/1.30.2/asio/completion_condition.hpp, строка 170 · prototype

```
unspecified asio::transfer_at_least(std::size_t minimum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073170"></a>

## asio::transfer_at_least

Source/ThirdParty/asio/1.30.2/asio/completion_condition.hpp, строка 172 · function

```
detail::transfer_at_least_t asio::transfer_at_least(std::size_t minimum)
```

Возвращает результат detail::transfer_at_least_t с аргументами minimum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает detail::transfer_at_least_t(minimum)
```

<a id="sym-2073171"></a>

## asio::transfer_exactly

Source/ThirdParty/asio/1.30.2/asio/completion_condition.hpp, строка 204 · prototype

```
unspecified asio::transfer_exactly(std::size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073172"></a>

## asio::transfer_exactly

Source/ThirdParty/asio/1.30.2/asio/completion_condition.hpp, строка 206 · function

```
detail::transfer_exactly_t asio::transfer_exactly(std::size_t size)
```

Возвращает результат detail::transfer_exactly_t с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает detail::transfer_exactly_t(size)
```

<a id="sym-2073173"></a>

## asio::detail::composed_op::composed_op

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 41 · function

```
asio::detail::composed_op::composed_op(I && impl,W && work,H && handler)
```

AST · строки 41–51

```
44 Инициализирует — : base_from_cancellation_state<Handler>( handler, enable_terminal_cancellation()), impl_(static_cast<I&&>(impl)), work_(static_cast<W&&>(work)), handler_(static_cast<H&&>(handler)), invocations_(0)
50 Пустое тело функции.
```

<a id="sym-2073174"></a>

## asio::detail::composed_op::composed_op

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 53 · function

```
asio::detail::composed_op::composed_op(composed_op && other)
```

AST · строки 53–61

```
54 Инициализирует — : base_from_cancellation_state<Handler>( static_cast<base_from_cancellation_state<Handler>&&>(other)), impl_(static_cast<Impl&&>(other.impl_)), work_(static_cast<Work&&>(other.work_)), handler_(static_cast<Handler&&>(other.handler_)), invocations_(other.invocations_)
60 Пустое тело функции.
```

<a id="sym-2073175"></a>

## asio::detail::composed_op::get_io_executor

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 66 · function

```
io_executor_type asio::detail::composed_op::get_io_executor() const
```

Возвращает результат work_.head_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает work_.head_.get_executor()
```

<a id="sym-2073176"></a>

## asio::detail::composed_op::get_executor

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 73 · function

```
executor_type asio::detail::composed_op::get_executor() const
```

AST · строки 73–76

```
75 Возвращает (get_associated_executor)(handler_, work_.head_.get_executor())
```

<a id="sym-2073177"></a>

## asio::detail::composed_op::get_allocator

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 80 · function

```
allocator_type asio::detail::composed_op::get_allocator() const
```

AST · строки 80–83

```
82 Возвращает (get_associated_allocator)(handler_, std::allocator<void>())
```

<a id="sym-2073178"></a>

## asio::detail::composed_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 86 · function

```
void asio::detail::composed_op::operator ()(T &&...t)
```

AST · строки 86–92

```
88 Если (invocations_ < ~0u)
89   Операция — ++invocations_
90 Вызывает this->get_cancellation_state().slot().clear()
91 Вызывает impl_(*this, static_cast<T&&>(t)...)
```

<a id="sym-2073179"></a>

## asio::detail::composed_op::complete

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 94 · function

```
void asio::detail::composed_op::complete(Args...args)
```

AST · строки 94–98

```
96 Вызывает this->work_.reset()
97 Вызывает static_cast<Handler&&>(this->handler_)(static_cast<Args&&>(args)...)
```

<a id="sym-2073180"></a>

## asio::detail::composed_op::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 100 · function

```
void asio::detail::composed_op::reset_cancellation_state()
```

AST · строки 100–103

```
102 Вызывает base_from_cancellation_state<Handler>::reset_cancellation_state(handler_)
```

<a id="sym-2073181"></a>

## asio::detail::composed_op::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 106 · function

```
void asio::detail::composed_op::reset_cancellation_state(Filter && filter)
```

AST · строки 106–110

```
108 Вызывает base_from_cancellation_state<Handler>::reset_cancellation_state(handler_, static_cast<Filter&&>(filter))
```

<a id="sym-2073182"></a>

## asio::detail::composed_op::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 113 · function

```
void asio::detail::composed_op::reset_cancellation_state(InFilter && in_filter,OutFilter && out_filter)
```

AST · строки 113–119

```
116 Вызывает base_from_cancellation_state<Handler>::reset_cancellation_state(handler_, static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter))
```

<a id="sym-2073183"></a>

## asio::detail::composed_op::cancelled

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 121 · function

```
cancellation_type_t asio::detail::composed_op::cancelled() const
```

AST · строки 121–124

```
123 Возвращает base_from_cancellation_state<Handler>::cancelled()
```

<a id="sym-2073184"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 134 · function

```
bool asio::detail::asio_handler_is_continuation(composed_op<Impl,Work,Handler,Signature> * this_handler)
```

AST · строки 134–140

```
137 Возвращает this_handler->invocations_ > 1 ? true : asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2073185"></a>

## asio::detail::initiate_composed_op::initiate_composed_op

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 149 · function

```
asio::detail::initiate_composed_op::initiate_composed_op(int,T && executors)
```

AST · строки 149–152

```
150 Инициализирует — : executors_(static_cast<T&&>(executors))
151 Пустое тело функции.
```

<a id="sym-2073186"></a>

## asio::detail::initiate_composed_op::get_executor

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 154 · function

```
executor_type asio::detail::initiate_composed_op::get_executor() const
```

AST · строки 154–157

```
156 Возвращает executors_.head_
```

<a id="sym-2073187"></a>

## asio::detail::initiate_composed_op::operator ()

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 160 · function

```
void asio::detail::initiate_composed_op::operator ()(Handler && handler,Impl && impl) const
```

AST · строки 160–168

```
163 Вызывает composed_op<decay_t<Impl>, composed_work<Executors>, decay_t<Handler>, Signature>( static_cast<Impl&&>(impl), composed_work<Executors>(executors_), static_cast<Handler&&>(handler))()
```

<a id="sym-2073188"></a>

## asio::detail::make_initiate_composed_op

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 175 · function

```
initiate_composed_op<Signature,Executors> asio::detail::make_initiate_composed_op(composed_io_executors<Executors> && executors)
```

AST · строки 175–180

```
178 Возвращает initiate_composed_op<Signature, Executors>(0, static_cast<composed_io_executors<Executors>&&>(executors))
```

<a id="sym-2073189"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 194 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const detail::composed_op<Impl,Work,Handler,Signature> & h)
```

AST · строки 194–198

```
197 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2073190"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 200 · function

```
auto asio::associator::get(const detail::composed_op<Impl,Work,Handler,Signature> & h,const DefaultCandidate & c)
```

AST · строки 200–205

```
204 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2073191"></a>

## asio::async_compose

Source/ThirdParty/asio/1.30.2/asio/compose.hpp, строка 294 · function

```
decltype(async_initiate<CompletionToken,Signature> (detail::make_initiate_composed_op<Signature> (detail::make_composed_io_executors (detail::get_composed_io_executor (static_cast<IoObjectsOrExecutors &&> (io_objects_or_executors))...)),token,static_cast<Implementation &&> (implementation))) asio::async_compose(Implementation && implementation,type_identity_t<CompletionToken> & token,IoObjectsOrExecutors &&...io_objects_or_executors)
```

AST · строки 294–313

```
306 Возвращает async_initiate<CompletionToken, Signature>( detail::make_initiate_composed_op<Signature>( detail::make_composed_io_executors( detail::get_composed_io_executor( static_cast<IoObjectsOrExecutors&&>( io_objects_or_executors))...)), token, static_cast<Implementation&&>(implementation))
```

<a id="sym-2073192"></a>

## asio::detail::has_iterator_helper

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 34 · prototype

```
char (&)[2] asio::detail::has_iterator_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073193"></a>

## asio::detail::has_iterator_helper

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 37 · prototype

```
char asio::detail::has_iterator_helper(T *,typename T::iterator * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073194"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 95 · prototype

```
Protocol::endpoint asio::connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,constraint_t<is_endpoint_sequence<EndpointSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077550)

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

@throws asio::system_error Thrown on failure. If the sequence is
empty, the associated @c error_code is asio::error::not_found.
Otherwise, contains the error from the last connection attempt.

@par Example
@code tcp::resolver r(my_context);
tcp::resolver::query q("host", "service");
tcp::socket s(my_context);
asio::connect(s, r.resolve(q)); @endcode
```

<a id="sym-2073195"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 130 · prototype

```
Protocol::endpoint asio::connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,asio::error_code & ec,constraint_t<is_endpoint_sequence<EndpointSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077551)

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
empty, set to asio::error::not_found. Otherwise, contains the error
from the last connection attempt.

@returns On success, the successfully connected endpoint. Otherwise, a
default-constructed endpoint.

@par Example
@code tcp::resolver r(my_context);
tcp::resolver::query q("host", "service");
tcp::socket s(my_context);
asio::error_code ec;
asio::connect(s, r.resolve(q), ec);
if (ec)
{
  // An error occurred.
} @endcode
```

<a id="sym-2073196"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 160 · prototype

```
Iterator asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,constraint_t<!is_endpoint_sequence<Iterator>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077552)

Комментарий исходника

```
This function attempts to connect a socket to one of a sequence of
endpoints. It does this by repeated calls to the socket's @c connect member
function, once for each endpoint in the sequence, until a connection is
successfully established.

@param s The socket to be connected. If the socket is already open, it will
be closed.

@param begin An iterator pointing to the start of a sequence of endpoints.

@returns On success, an iterator denoting the successfully connected
endpoint. Otherwise, the end iterator.

@throws asio::system_error Thrown on failure. If the sequence is
empty, the associated @c error_code is asio::error::not_found.
Otherwise, contains the error from the last connection attempt.

@note This overload assumes that a default constructed object of type @c
Iterator represents the end of the sequence. This is a valid assumption for
iterator types such as @c asio::ip::tcp::resolver::iterator.
```

<a id="sym-2073197"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 188 · prototype

```
Iterator asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,asio::error_code & ec,constraint_t<!is_endpoint_sequence<Iterator>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077553)

Комментарий исходника

```
This function attempts to connect a socket to one of a sequence of
endpoints. It does this by repeated calls to the socket's @c connect member
function, once for each endpoint in the sequence, until a connection is
successfully established.

@param s The socket to be connected. If the socket is already open, it will
be closed.

@param begin An iterator pointing to the start of a sequence of endpoints.

@param ec Set to indicate what error occurred, if any. If the sequence is
empty, set to asio::error::not_found. Otherwise, contains the error
from the last connection attempt.

@returns On success, an iterator denoting the successfully connected
endpoint. Otherwise, the end iterator.

@note This overload assumes that a default constructed object of type @c
Iterator represents the end of the sequence. This is a valid assumption for
iterator types such as @c asio::ip::tcp::resolver::iterator.
```

<a id="sym-2073198"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 221 · prototype

```
Iterator asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077554)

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

@throws asio::system_error Thrown on failure. If the sequence is
empty, the associated @c error_code is asio::error::not_found.
Otherwise, contains the error from the last connection attempt.

@par Example
@code tcp::resolver r(my_context);
tcp::resolver::query q("host", "service");
tcp::resolver::results_type e = r.resolve(q);
tcp::socket s(my_context);
asio::connect(s, e.begin(), e.end()); @endcode
```

<a id="sym-2073199"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 258 · prototype

```
Iterator asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077555)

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
empty, set to asio::error::not_found. Otherwise, contains the error
from the last connection attempt.

@returns On success, an iterator denoting the successfully connected
endpoint. Otherwise, the end iterator.

@par Example
@code tcp::resolver r(my_context);
tcp::resolver::query q("host", "service");
tcp::resolver::results_type e = r.resolve(q);
tcp::socket s(my_context);
asio::error_code ec;
asio::connect(s, e.begin(), e.end(), ec);
if (ec)
{
  // An error occurred.
} @endcode
```

<a id="sym-2073200"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 314 · prototype

```
Protocol::endpoint asio::connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,ConnectCondition connect_condition,constraint_t<is_endpoint_sequence<EndpointSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077556)

<a id="sym-2073201"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 380 · prototype

```
Protocol::endpoint asio::connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,ConnectCondition connect_condition,asio::error_code & ec,constraint_t<is_endpoint_sequence<EndpointSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077557)

<a id="sym-2073202"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 423 · prototype

```
Iterator asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,ConnectCondition connect_condition,constraint_t<!is_endpoint_sequence<Iterator>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077558)

<a id="sym-2073203"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 464 · prototype

```
Iterator asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,ConnectCondition connect_condition,asio::error_code & ec,constraint_t<!is_endpoint_sequence<Iterator>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077559)

<a id="sym-2073204"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 525 · prototype

```
Iterator asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,ConnectCondition connect_condition)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077560)

<a id="sym-2073205"></a>

## asio::connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 593 · prototype

```
Iterator asio::connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,ConnectCondition connect_condition,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077561)

<a id="sym-2073206"></a>

## asio::async_connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 688 · prototype

```
decltype(async_initiate<RangeConnectToken,void (asio::error_code,typename Protocol::endpoint)> (declval<detail::initiate_async_range_connect<Protocol,Executor>> (),token,endpoints,declval<detail::default_connect_condition> ())) asio::async_connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,RangeConnectToken && token=default_completion_token_t<Executor> (),constraint_t<is_endpoint_sequence<EndpointSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077587)

<a id="sym-2073207"></a>

## asio::async_connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 753 · prototype

```
decltype(async_initiate<IteratorConnectToken,void (asio::error_code,Iterator)> (declval<detail::initiate_async_iterator_connect<Protocol,Executor>> (),token,begin,Iterator (),declval<detail::default_connect_condition> ())) asio::async_connect(basic_socket<Protocol,Executor> & s,Iterator begin,IteratorConnectToken && token=default_completion_token_t<Executor> (),constraint_t<!is_endpoint_sequence<Iterator>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077588)

<a id="sym-2073208"></a>

## asio::async_connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 832 · prototype

```
decltype(async_initiate<IteratorConnectToken,void (asio::error_code,Iterator)> (declval<detail::initiate_async_iterator_connect<Protocol,Executor>> (),token,begin,end,declval<detail::default_connect_condition> ())) asio::async_connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,IteratorConnectToken && token=default_completion_token_t<Executor> ())
```

[Разбор связанной реализации](symbols-2078.md#sym-2077589)

<a id="sym-2073209"></a>

## asio::async_connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 957 · prototype

```
decltype(async_initiate<RangeConnectToken,void (asio::error_code,typename Protocol::endpoint)> (declval<detail::initiate_async_range_connect<Protocol,Executor>> (),token,endpoints,connect_condition)) asio::async_connect(basic_socket<Protocol,Executor> & s,const EndpointSequence & endpoints,ConnectCondition connect_condition,RangeConnectToken && token=default_completion_token_t<Executor> (),constraint_t<is_endpoint_sequence<EndpointSequence>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077590)

<a id="sym-2073210"></a>

## asio::async_connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 1034 · prototype

```
decltype(async_initiate<IteratorConnectToken,void (asio::error_code,Iterator)> (declval<detail::initiate_async_iterator_connect<Protocol,Executor>> (),token,begin,Iterator (),connect_condition)) asio::async_connect(basic_socket<Protocol,Executor> & s,Iterator begin,ConnectCondition connect_condition,IteratorConnectToken && token=default_completion_token_t<Executor> (),constraint_t<!is_endpoint_sequence<Iterator>::value>=0)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077591)

<a id="sym-2073211"></a>

## asio::async_connect

Source/ThirdParty/asio/1.30.2/asio/connect.hpp, строка 1163 · prototype

```
decltype(async_initiate<IteratorConnectToken,void (asio::error_code,Iterator)> (declval<detail::initiate_async_iterator_connect<Protocol,Executor>> (),token,begin,end,connect_condition)) asio::async_connect(basic_socket<Protocol,Executor> & s,Iterator begin,Iterator end,ConnectCondition connect_condition,IteratorConnectToken && token=default_completion_token_t<Executor> ())
```

[Разбор связанной реализации](symbols-2078.md#sym-2077592)

<a id="sym-2073212"></a>

## asio::detail::create_pipe

Source/ThirdParty/asio/1.30.2/asio/connect_pipe.hpp, строка 38 · prototype

```
ASIO_DECL void asio::detail::create_pipe(native_pipe_handle p[2],asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073213"></a>

## asio::detail::close_pipe

Source/ThirdParty/asio/1.30.2/asio/connect_pipe.hpp, строка 41 · prototype

```
ASIO_DECL void asio::detail::close_pipe(native_pipe_handle p)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073214"></a>

## asio::connect_pipe

Source/ThirdParty/asio/1.30.2/asio/connect_pipe.hpp, строка 54 · prototype

```
void asio::connect_pipe(basic_readable_pipe<Executor1> & read_end,basic_writable_pipe<Executor2> & write_end)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077593)

Комментарий исходника

```
@param read_end The read end of the pipe.

@param write_end The write end of the pipe.

@throws asio::system_error Thrown on failure.
```

<a id="sym-2073215"></a>

## asio::connect_pipe

Source/ThirdParty/asio/1.30.2/asio/connect_pipe.hpp, строка 68 · prototype

```
ASIO_SYNC_OP_VOID asio::connect_pipe(basic_readable_pipe<Executor1> & read_end,basic_writable_pipe<Executor2> & write_end,asio::error_code & ec)
```

[Разбор связанной реализации](symbols-2078.md#sym-2077594)

Комментарий исходника

```
@param read_end The read end of the pipe.

@param write_end The write end of the pipe.

@throws asio::system_error Thrown on failure.

@param ec Set to indicate what error occurred, if any.
```

<a id="sym-2073216"></a>

## asio::consign_t::consign_t

Source/ThirdParty/asio/1.30.2/asio/consign.hpp, строка 39 · function

```
asio::consign_t::consign_t(T && completion_token,V &&...values)
```

AST · строки 39–43

```
40 Инициализирует — : token_(static_cast<T&&>(completion_token)), values_(static_cast<V&&>(values)...)
42 Пустое тело функции.
```

<a id="sym-2073217"></a>

## asio::consign

Source/ThirdParty/asio/1.30.2/asio/consign.hpp, строка 62 · function

```
ASIO_NODISCARD consign_t<decay_t<CompletionToken>,decay_t<Values>...> asio::consign(CompletionToken && completion_token,Values &&...values)
```

AST · строки 62–67

```
64 Возвращает consign_t<decay_t<CompletionToken>, decay_t<Values>...>( static_cast<CompletionToken&&>(completion_token), static_cast<Values&&>(values)...)
```

<a id="sym-2073218"></a>

## asio::coroutine::coroutine

Source/ThirdParty/asio/1.30.2/asio/coroutine.hpp, строка 245 · function

```
asio::coroutine::coroutine()
```

AST · строки 245–245

```
245 Инициализирует — : value_(0)
245 Пустое тело функции.
```

<a id="sym-2073219"></a>

## asio::coroutine::is_child

Source/ThirdParty/asio/1.30.2/asio/coroutine.hpp, строка 248 · function

```
bool asio::coroutine::is_child() const
```

Результат определяет оператор < для левого операнда value_ и правого операнда 0.

AST · строки 248–248

```
248 Возвращает value_ < 0
```

<a id="sym-2073220"></a>

## asio::coroutine::is_parent

Source/ThirdParty/asio/1.30.2/asio/coroutine.hpp, строка 251 · function

```
bool asio::coroutine::is_parent() const
```

AST · строки 251–251

```
251 Возвращает !is_child()
```

<a id="sym-2073221"></a>

## asio::coroutine::is_complete

Source/ThirdParty/asio/1.30.2/asio/coroutine.hpp, строка 254 · function

```
bool asio::coroutine::is_complete() const
```

Результат определяет оператор == для левого операнда value_ и правого операнда -1.

AST · строки 254–254

```
254 Возвращает value_ == -1
```

<a id="sym-2073222"></a>

## asio::detail::coroutine_ref::coroutine_ref

Source/ThirdParty/asio/1.30.2/asio/coroutine.hpp, строка 267 · function

```
asio::detail::coroutine_ref::coroutine_ref(coroutine & c)
```

AST · строки 267–267

```
267 Инициализирует — : value_(c.value_), modified_(false)
267 Пустое тело функции.
```

<a id="sym-2073223"></a>

## asio::detail::coroutine_ref::coroutine_ref

Source/ThirdParty/asio/1.30.2/asio/coroutine.hpp, строка 268 · function

```
asio::detail::coroutine_ref::coroutine_ref(coroutine * c)
```

AST · строки 268–268

```
268 Инициализирует — : value_(c->value_), modified_(false)
268 Пустое тело функции.
```

<a id="sym-2073224"></a>

## asio::detail::coroutine_ref::coroutine_ref

Source/ThirdParty/asio/1.30.2/asio/coroutine.hpp, строка 269 · prototype

```
asio::detail::coroutine_ref::coroutine_ref(const coroutine_ref &)
```

Явное объявление · строки 269–269

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2073225"></a>

## asio::detail::coroutine_ref::~coroutine_ref

Source/ThirdParty/asio/1.30.2/asio/coroutine.hpp, строка 270 · function

```
asio::detail::coroutine_ref::~coroutine_ref()
```

AST · строки 270–270

```
270 Если (!modified_)
270   Записывает в value_ значение -1
```

<a id="sym-2073226"></a>

## asio::detail::coroutine_ref::operator int

Source/ThirdParty/asio/1.30.2/asio/coroutine.hpp, строка 271 · function

```
asio::detail::coroutine_ref::operator int() const
```

Границы Ctags · строки 271–271

```
271 Возвращает value_
```

<a id="sym-2073227"></a>

## asio::detail::coroutine_ref::operator =

Source/ThirdParty/asio/1.30.2/asio/coroutine.hpp, строка 272 · function

```
int & asio::detail::coroutine_ref::operator =(int v)
```

Границы Ctags · строки 272–272

```
272 Записывает в modified_ значение true
272 Возвращает value_ = v
```

<a id="sym-2073228"></a>

## asio::detail::coroutine_ref::operator =

Source/ThirdParty/asio/1.30.2/asio/coroutine.hpp, строка 274 · prototype

```
void asio::detail::coroutine_ref::operator =(const coroutine_ref &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073229"></a>

## asio::defer

Source/ThirdParty/asio/1.30.2/asio/defer.hpp, строка 82 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_defer> (),token)) asio::defer(NullaryToken && token)
```

AST · строки 82–89

```
87 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_defer(), token)
```

<a id="sym-2073230"></a>

## asio::defer

Source/ThirdParty/asio/1.30.2/asio/defer.hpp, строка 165 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_defer_with_executor<Executor>> (),token)) asio::defer(const Executor & ex,NullaryToken && token=default_completion_token_t<Executor> (),constraint_t<(execution::is_executor<Executor>::value && can_require<Executor,execution::blocking_t::never_t>::value)||is_executor<Executor>::value>=0)
```

AST · строки 165–179

```
177 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_defer_with_executor<Executor>(ex), token)
```

<a id="sym-2073231"></a>

## asio::defer

Source/ThirdParty/asio/1.30.2/asio/defer.hpp, строка 197 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_defer_with_executor<typename ExecutionContext::executor_type>> (),token)) asio::defer(ExecutionContext & ctx,NullaryToken && token=default_completion_token_t<typename ExecutionContext::executor_type> (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 197–212

```
208 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_defer_with_executor< typename ExecutionContext::executor_type>( ctx.get_executor()), token)
```

<a id="sym-2073232"></a>

## asio::detail::deferred_sequence_handler::deferred_sequence_handler

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 64 · function

```
asio::detail::deferred_sequence_handler::deferred_sequence_handler(H && handler,T && tail)
```

AST · строки 64–68

```
65 Инициализирует — : handler_(static_cast<H&&>(handler)), tail_(static_cast<T&&>(tail))
67 Пустое тело функции.
```

<a id="sym-2073233"></a>

## asio::detail::deferred_sequence_handler::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 71 · function

```
void asio::detail::deferred_sequence_handler::operator ()(Args &&...args)
```

AST · строки 71–76

```
73 Вызывает static_cast<Tail&&>(tail_)( static_cast<Args&&>(args)...)( static_cast<Handler&&>(handler_))
```

<a id="sym-2073234"></a>

## asio::detail::deferred_sequence_base::initiate::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 90 · function

```
void asio::detail::deferred_sequence_base::initiate::operator ()(Handler && handler,Head head,Tail && tail)
```

AST · строки 90–95

```
92 Вызывает static_cast<Head&&>(head)( deferred_sequence_handler<decay_t<Handler>, decay_t<Tail>>( static_cast<Handler&&>(handler), static_cast<Tail&&>(tail)))
```

<a id="sym-2073235"></a>

## asio::detail::deferred_sequence_base::deferred_sequence_base

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 103 · function

```
asio::detail::deferred_sequence_base::deferred_sequence_base(H && head,T && tail)
```

AST · строки 103–107

```
104 Инициализирует — : head_(static_cast<H&&>(head)), tail_(static_cast<T&&>(tail))
106 Пустое тело функции.
```

<a id="sym-2073236"></a>

## asio::detail::deferred_sequence_base::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 110 · function

```
auto asio::detail::deferred_sequence_base::operator ()(CompletionToken && token)
```

AST · строки 110–118

```
116 Возвращает async_initiate<CompletionToken, Signatures...>(initiate(), token, static_cast<Head&&>(head_), static_cast<Tail&&>(tail_))
```

<a id="sym-2073237"></a>

## asio::detail::deferred_sequence_base::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 121 · function

```
auto asio::detail::deferred_sequence_base::operator ()(CompletionToken && token) const
```

AST · строки 121–128

```
126 Возвращает async_initiate<CompletionToken, Signatures...>( initiate(), token, head_, tail_)
```

<a id="sym-2073238"></a>

## asio::deferred_noop::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 160 · function

```
void asio::deferred_noop::operator ()(Args &&...)
```

AST · строки 160–162

```
161 Пустое тело функции.
```

<a id="sym-2073239"></a>

## asio::deferred_noop::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 166 · function

```
void asio::deferred_noop::operator ()(Args &&...) const
```

AST · строки 166–168

```
167 Пустое тело функции.
```

<a id="sym-2073240"></a>

## asio::deferred_function::deferred_function

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 189 · function

```
asio::deferred_function::deferred_function(deferred_init_tag,F && function)
```

AST · строки 189–192

```
190 Инициализирует — : function_(static_cast<F&&>(function))
191 Пустое тело функции.
```

<a id="sym-2073241"></a>

## asio::deferred_function::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 199 · function

```
auto asio::deferred_function::operator ()(Args &&...args)
```

AST · строки 199–204

```
203 Возвращает static_cast<Function&&>(function_)(static_cast<Args&&>(args)...)
```

<a id="sym-2073242"></a>

## asio::deferred_function::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 207 · function

```
auto asio::deferred_function::operator ()(Args &&...args) const
```

AST · строки 207–211

```
210 Возвращает Function(function_)(static_cast<Args&&>(args)...)
```

<a id="sym-2073243"></a>

## asio::deferred_values::initiate::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 231 · function

```
void asio::deferred_values::initiate::operator ()(Handler handler,V &&...values)
```

AST · строки 231–234

```
233 Вызывает static_cast<Handler&&>(handler)(static_cast<V&&>(values)...)
```

<a id="sym-2073244"></a>

## asio::deferred_values::invoke_helper

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 238 · function

```
decltype(async_initiate<CompletionToken,void (Values...)> (initiate (),token,std::get<I> (static_cast<std::tuple<Values...> &&> (this->values_))...)) asio::deferred_values::invoke_helper(CompletionToken && token,detail::index_sequence<I...>)
```

AST · строки 238–245

```
243 Возвращает async_initiate<CompletionToken, void(Values...)>(initiate(), token, std::get<I>(static_cast<std::tuple<Values...>&&>(values_))...)
```

<a id="sym-2073245"></a>

## asio::deferred_values::const_invoke_helper

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 248 · function

```
decltype(async_initiate<CompletionToken,void (Values...)> (initiate (),token,std::get<I> (values_)...)) asio::deferred_values::const_invoke_helper(CompletionToken && token,detail::index_sequence<I...>)
```

AST · строки 248–256

```
254 Возвращает async_initiate<CompletionToken, void(Values...)>( initiate(), token, std::get<I>(values_)...)
```

<a id="sym-2073246"></a>

## asio::deferred_values::deferred_values

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 262 · function

```
asio::deferred_values::deferred_values(deferred_init_tag,V &&...values)
```

AST · строки 262–266

```
264 Инициализирует — : values_(static_cast<V&&>(values)...)
265 Пустое тело функции.
```

<a id="sym-2073247"></a>

## asio::deferred_values::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 270 · function

```
auto asio::deferred_values::operator ()(CompletionToken && token)
```

AST · строки 270–279

```
276 Возвращает this->invoke_helper( static_cast<CompletionToken&&>(token), detail::index_sequence_for<Values...>())
```

<a id="sym-2073248"></a>

## asio::deferred_values::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 282 · function

```
auto asio::deferred_values::operator ()(CompletionToken && token) const
```

AST · строки 282–291

```
288 Возвращает this->const_invoke_helper( static_cast<CompletionToken&&>(token), detail::index_sequence_for<Values...>())
```

<a id="sym-2073249"></a>

## asio::deferred_async_operation::invoke_helper

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 312 · function

```
decltype(async_initiate<CompletionToken,Signature> (static_cast<initiation_t &&> (initiation_),token,std::get<I> (static_cast<init_args_t &&> (init_args_))...)) asio::deferred_async_operation::invoke_helper(CompletionToken && token,detail::index_sequence<I...>)
```

AST · строки 312–321

```
318 Возвращает async_initiate<CompletionToken, Signature>( static_cast<initiation_t&&>(initiation_), token, std::get<I>(static_cast<init_args_t&&>(init_args_))...)
```

<a id="sym-2073250"></a>

## asio::deferred_async_operation::const_invoke_helper

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 324 · function

```
auto asio::deferred_async_operation::const_invoke_helper(CompletionToken && token,detail::index_sequence<I...>) const
```

AST · строки 324–332

```
330 Возвращает async_initiate<CompletionToken, Signature>( initiation_t(initiation_), token, std::get<I>(init_args_)...)
```

<a id="sym-2073251"></a>

## asio::deferred_async_operation::deferred_async_operation

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 338 · function

```
asio::deferred_async_operation::deferred_async_operation(deferred_init_tag,I && initiation,A &&...init_args)
```

AST · строки 338–343

```
340 Инициализирует — : initiation_(static_cast<I&&>(initiation)), init_args_(static_cast<A&&>(init_args)...)
342 Пустое тело функции.
```

<a id="sym-2073252"></a>

## asio::deferred_async_operation::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 347 · function

```
auto asio::deferred_async_operation::operator ()(CompletionToken && token)
```

AST · строки 347–356

```
353 Возвращает this->invoke_helper( static_cast<CompletionToken&&>(token), detail::index_sequence_for<InitArgs...>())
```

<a id="sym-2073253"></a>

## asio::deferred_async_operation::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 359 · function

```
auto asio::deferred_async_operation::operator ()(CompletionToken && token) const
```

AST · строки 359–368

```
365 Возвращает this->const_invoke_helper( static_cast<CompletionToken&&>(token), detail::index_sequence_for<InitArgs...>())
```

<a id="sym-2073254"></a>

## asio::deferred_async_operation::invoke_helper

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 384 · function

```
decltype(async_initiate<CompletionToken,Signatures...> (static_cast<initiation_t &&> (initiation_),token,std::get<I> (static_cast<init_args_t &&> (init_args_))...)) asio::deferred_async_operation::invoke_helper(CompletionToken && token,detail::index_sequence<I...>)
```

AST · строки 384–393

```
390 Возвращает async_initiate<CompletionToken, Signatures...>( static_cast<initiation_t&&>(initiation_), token, std::get<I>(static_cast<init_args_t&&>(init_args_))...)
```

<a id="sym-2073255"></a>

## asio::deferred_async_operation::const_invoke_helper

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 396 · function

```
auto asio::deferred_async_operation::const_invoke_helper(CompletionToken && token,detail::index_sequence<I...>) const
```

AST · строки 396–404

```
402 Возвращает async_initiate<CompletionToken, Signatures...>( initiation_t(initiation_), token, std::get<I>(init_args_)...)
```

<a id="sym-2073256"></a>

## asio::deferred_async_operation::deferred_async_operation

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 410 · function

```
asio::deferred_async_operation::deferred_async_operation(deferred_init_tag,I && initiation,A &&...init_args)
```

AST · строки 410–415

```
412 Инициализирует — : initiation_(static_cast<I&&>(initiation)), init_args_(static_cast<A&&>(init_args)...)
414 Пустое тело функции.
```

<a id="sym-2073257"></a>

## asio::deferred_async_operation::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 419 · function

```
auto asio::deferred_async_operation::operator ()(CompletionToken && token)
```

AST · строки 419–428

```
425 Возвращает this->invoke_helper( static_cast<CompletionToken&&>(token), detail::index_sequence_for<InitArgs...>())
```

<a id="sym-2073258"></a>

## asio::deferred_async_operation::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 431 · function

```
auto asio::deferred_async_operation::operator ()(CompletionToken && token) const
```

AST · строки 431–440

```
437 Возвращает this->const_invoke_helper( static_cast<CompletionToken&&>(token), detail::index_sequence_for<InitArgs...>())
```

<a id="sym-2073259"></a>

## asio::deferred_sequence::deferred_sequence

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 458 · function

```
asio::deferred_sequence::deferred_sequence(deferred_init_tag,H && head,T && tail)
```

AST · строки 458–462

```
459 Инициализирует — : detail::deferred_sequence_types<Head, Tail>::base( static_cast<H&&>(head), static_cast<T&&>(tail))
461 Пустое тело функции.
```

<a id="sym-2073260"></a>

## asio::deferred_sequence::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 466 · prototype

```
auto asio::deferred_sequence::operator ()(CompletionToken && token)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073261"></a>

## asio::deferred_sequence::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 469 · prototype

```
auto asio::deferred_sequence::operator ()(CompletionToken && token) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2073262"></a>

## asio::deferred_conditional::deferred_conditional

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 489 · function

```
asio::deferred_conditional::deferred_conditional(bool b,T && on_true,F && on_false)
```

AST · строки 489–494

```
490 Инициализирует — : on_true_(static_cast<T&&>(on_true)), on_false_(static_cast<F&&>(on_false)), bool_(b)
493 Пустое тело функции.
```

<a id="sym-2073263"></a>

## asio::deferred_conditional::deferred_conditional

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 503 · function

```
asio::deferred_conditional::deferred_conditional(bool b)
```

AST · строки 503–508

```
504 Инициализирует — : on_true_(), on_false_(), bool_(b)
507 Пустое тело функции.
```

<a id="sym-2073264"></a>

## asio::deferred_conditional::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 512 · function

```
auto asio::deferred_conditional::operator ()(Args &&...args)
```

AST · строки 512–523

```
515 Если (bool_)
517   Возвращает static_cast<OnTrue&&>(on_true_)(static_cast<Args&&>(args)...)
519 Иначе
521   Возвращает static_cast<OnFalse&&>(on_false_)(static_cast<Args&&>(args)...)
```

<a id="sym-2073265"></a>

## asio::deferred_conditional::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 526 · function

```
auto asio::deferred_conditional::operator ()(Args &&...args) const
```

AST · строки 526–537

```
529 Если (bool_)
531   Возвращает on_true_(static_cast<Args&&>(args)...)
533 Иначе
535   Возвращает on_false_(static_cast<Args&&>(args)...)
```

<a id="sym-2073266"></a>

## asio::deferred_conditional::then

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 541 · function

```
deferred_conditional<T,OnFalse> asio::deferred_conditional::then(T on_true,constraint_t<is_deferred<T>::value> * =0,constraint_t<is_same<conditional_t<true,OnTrue,T>,deferred_noop>::value> * =0)
```

AST · строки 541–555

```
552 Возвращает deferred_conditional<T, OnFalse>( bool_, static_cast<T&&>(on_true), static_cast<OnFalse&&>(on_false_))
```

<a id="sym-2073267"></a>

## asio::deferred_conditional::otherwise

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 559 · function

```
deferred_conditional<OnTrue,T> asio::deferred_conditional::otherwise(T on_false,constraint_t<is_deferred<T>::value> * =0,constraint_t<!is_same<conditional_t<true,OnTrue,T>,deferred_noop>::value> * =0,constraint_t<is_same<conditional_t<true,OnFalse,T>,deferred_noop>::value> * =0)
```

AST · строки 559–579

```
576 Возвращает deferred_conditional<OnTrue, T>( bool_, static_cast<OnTrue&&>(on_true_), static_cast<T&&>(on_false))
```

<a id="sym-2073268"></a>

## asio::deferred_t::deferred_t

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 609 · function

```
asio::deferred_t::deferred_t()
```

AST · строки 609–611

```
610 Пустое тело функции.
```

<a id="sym-2073269"></a>

## asio::deferred_t::executor_with_default::executor_with_default

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 623 · function

```
asio::deferred_t::executor_with_default::executor_with_default(const InnerExecutor1 & ex,constraint_t<conditional_t<!is_same<InnerExecutor1,executor_with_default>::value,is_convertible<InnerExecutor1,InnerExecutor>,false_type>::value>=0)
```

AST · строки 623–633

```
631 Инициализирует — : InnerExecutor(ex)
632 Пустое тело функции.
```

<a id="sym-2073270"></a>

## asio::deferred_t::as_default_on

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 648 · function

```
decay_t<T>::rebind_executor::other asio::deferred_t::as_default_on(T && object)
```

AST с фрагментами · строки 648–653

```
650 Возвращает typename decay_t<T>::template rebind_executor< executor_with_default<typename decay_t<T>::executor_type> >::other(static_cast<T&&>(object))
```

<a id="sym-2073271"></a>

## asio::deferred_t::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 660 · function

```
constraint_t<!is_deferred<decay_t<Function>>::value,deferred_function<decay_t<Function>>> asio::deferred_t::operator ()(Function && function) const
```

AST · строки 660–664

```
662 Возвращает deferred_function<decay_t<Function>>( deferred_init_tag{}, static_cast<Function&&>(function))
```

<a id="sym-2073272"></a>

## asio::deferred_t::operator ()

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 671 · function

```
constraint_t<is_deferred<decay_t<T>>::value,decay_t<T>> asio::deferred_t::operator ()(T && t) const
```

AST · строки 671–674

```
673 Возвращает static_cast<T&&>(t)
```

<a id="sym-2073273"></a>

## asio::deferred_t::values

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 678 · function

```
deferred_values<decay_t<Args>...> asio::deferred_t::values(Args &&...args)
```

AST · строки 678–682

```
680 Возвращает deferred_values<decay_t<Args>...>( deferred_init_tag{}, static_cast<Args&&>(args)...)
```

<a id="sym-2073274"></a>

## asio::deferred_t::when

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 685 · function

```
deferred_conditional<> asio::deferred_t::when(bool b)
```

AST · строки 685–688

```
687 Возвращает deferred_conditional<>(b)
```

<a id="sym-2073275"></a>

## asio::operator |

Source/ThirdParty/asio/1.30.2/asio/deferred.hpp, строка 693 · function

```
constraint_t<is_deferred<Head>::value,decltype(static_cast<Head &&> (head)(static_cast<Tail &&> (tail))) > asio::operator |(Head head,Tail && tail)
```

AST · строки 693–700

```
699 Возвращает static_cast<Head&&>(head)(static_cast<Tail&&>(tail))
```

<a id="sym-2073276"></a>

## asio::detached_t::detached_t

Source/ThirdParty/asio/1.30.2/asio/detached.hpp, строка 42 · function

```
asio::detached_t::detached_t()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-2073277"></a>

## asio::detached_t::executor_with_default::executor_with_default

Source/ThirdParty/asio/1.30.2/asio/detached.hpp, строка 55 · function

```
asio::detached_t::executor_with_default::executor_with_default(const InnerExecutor & ex)
```

AST · строки 55–58

```
56 Инициализирует — : InnerExecutor(ex)
57 Пустое тело функции.
```

<a id="sym-2073278"></a>

## asio::detached_t::executor_with_default::executor_with_default

Source/ThirdParty/asio/1.30.2/asio/detached.hpp, строка 63 · function

```
asio::detached_t::executor_with_default::executor_with_default(const OtherExecutor & ex,constraint_t<is_convertible<OtherExecutor,InnerExecutor>::value>=0)
```

AST · строки 63–69

```
67 Инициализирует — : InnerExecutor(ex)
68 Пустое тело функции.
```

<a id="sym-2073279"></a>

## asio::detached_t::as_default_on

Source/ThirdParty/asio/1.30.2/asio/detached.hpp, строка 84 · function

```
decay_t<T>::rebind_executor::other asio::detached_t::as_default_on(T && object)
```

AST с фрагментами · строки 84–89

```
86 Возвращает typename decay_t<T>::template rebind_executor< executor_with_default<typename decay_t<T>::executor_type> >::other(static_cast<T&&>(object))
```

<a id="sym-2073280"></a>

## asio::detail::increment

Source/ThirdParty/asio/1.30.2/asio/detail/atomic_count.hpp, строка 31 · function

```
void asio::detail::increment(atomic_count & a,long b)
```

AST · строки 31–31

```
31 Обновляет a операцией += с b
```

<a id="sym-2073281"></a>

## asio::detail::decrement

Source/ThirdParty/asio/1.30.2/asio/detail/atomic_count.hpp, строка 32 · function

```
void asio::detail::decrement(atomic_count & a,long b)
```

AST · строки 32–32

```
32 Обновляет a операцией -= с b
```

<a id="sym-2073282"></a>

## asio::detail::ref_count_up

Source/ThirdParty/asio/1.30.2/asio/detail/atomic_count.hpp, строка 33 · function

```
void asio::detail::ref_count_up(atomic_count & a)
```

AST · строки 33–33

```
33 Операция — ++a
```

<a id="sym-2073283"></a>

## asio::detail::ref_count_down

Source/ThirdParty/asio/1.30.2/asio/detail/atomic_count.hpp, строка 34 · function

```
bool asio::detail::ref_count_down(atomic_count & a)
```

AST · строки 34–34

```
34 Возвращает --a == 0
```

<a id="sym-2073284"></a>

## asio::detail::base_from_cancellation_state::get_cancellation_slot

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 34 · function

```
cancellation_slot_type asio::detail::base_from_cancellation_state::get_cancellation_slot() const
```

Возвращает результат cancellation_state_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает cancellation_state_.slot()
```

<a id="sym-2073285"></a>

## asio::detail::base_from_cancellation_state::get_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 39 · function

```
cancellation_state asio::detail::base_from_cancellation_state::get_cancellation_state() const
```

AST · строки 39–42

```
41 Возвращает cancellation_state_
```

<a id="sym-2073286"></a>

## asio::detail::base_from_cancellation_state::base_from_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 45 · function

```
asio::detail::base_from_cancellation_state::base_from_cancellation_state(const Handler & handler)
```

AST · строки 45–49

```
46 Инициализирует — : cancellation_state_( asio::get_associated_cancellation_slot(handler))
48 Пустое тело функции.
```

<a id="sym-2073287"></a>

## asio::detail::base_from_cancellation_state::base_from_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 52 · function

```
asio::detail::base_from_cancellation_state::base_from_cancellation_state(const Handler & handler,Filter filter)
```

AST · строки 52–56

```
53 Инициализирует — : cancellation_state_( asio::get_associated_cancellation_slot(handler), filter, filter)
55 Пустое тело функции.
```

<a id="sym-2073288"></a>

## asio::detail::base_from_cancellation_state::base_from_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 59 · function

```
asio::detail::base_from_cancellation_state::base_from_cancellation_state(const Handler & handler,InFilter && in_filter,OutFilter && out_filter)
```

AST · строки 59–67

```
62 Инициализирует — : cancellation_state_( asio::get_associated_cancellation_slot(handler), static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter))
66 Пустое тело функции.
```

<a id="sym-2073289"></a>

## asio::detail::base_from_cancellation_state::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 69 · function

```
void asio::detail::base_from_cancellation_state::reset_cancellation_state(const Handler & handler)
```

AST · строки 69–73

```
71 Записывает в cancellation_state_ значение cancellation_state( asio::get_associated_cancellation_slot(handler))
```

<a id="sym-2073290"></a>

## asio::detail::base_from_cancellation_state::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 76 · function

```
void asio::detail::base_from_cancellation_state::reset_cancellation_state(const Handler & handler,Filter filter)
```

AST · строки 76–80

```
78 Записывает в cancellation_state_ значение cancellation_state( asio::get_associated_cancellation_slot(handler), filter, filter)
```

<a id="sym-2073291"></a>

## asio::detail::base_from_cancellation_state::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 83 · function

```
void asio::detail::base_from_cancellation_state::reset_cancellation_state(const Handler & handler,InFilter && in_filter,OutFilter && out_filter)
```

AST · строки 83–91

```
87 Записывает в cancellation_state_ значение cancellation_state( asio::get_associated_cancellation_slot(handler), static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter))
```

<a id="sym-2073292"></a>

## asio::detail::base_from_cancellation_state::cancelled

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 93 · function

```
cancellation_type_t asio::detail::base_from_cancellation_state::cancelled() const
```

Возвращает результат cancellation_state_.cancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает cancellation_state_.cancelled()
```

<a id="sym-2073293"></a>

## asio::detail::base_from_cancellation_state::get_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 115 · function

```
cancellation_state asio::detail::base_from_cancellation_state::get_cancellation_state() const
```

Возвращает результат cancellation_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает cancellation_state()
```

<a id="sym-2073294"></a>

## asio::detail::base_from_cancellation_state::base_from_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 121 · function

```
asio::detail::base_from_cancellation_state::base_from_cancellation_state(const Handler &)
```

AST · строки 121–123

```
122 Пустое тело функции.
```

<a id="sym-2073295"></a>

## asio::detail::base_from_cancellation_state::base_from_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 126 · function

```
asio::detail::base_from_cancellation_state::base_from_cancellation_state(const Handler &,Filter)
```

AST · строки 126–128

```
127 Пустое тело функции.
```

<a id="sym-2073296"></a>

## asio::detail::base_from_cancellation_state::base_from_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 131 · function

```
asio::detail::base_from_cancellation_state::base_from_cancellation_state(const Handler &,InFilter &&,OutFilter &&)
```

AST · строки 131–135

```
134 Пустое тело функции.
```

<a id="sym-2073297"></a>

## asio::detail::base_from_cancellation_state::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 137 · function

```
void asio::detail::base_from_cancellation_state::reset_cancellation_state(const Handler &)
```

AST · строки 137–139

```
138 Пустое тело функции.
```

<a id="sym-2073298"></a>

## asio::detail::base_from_cancellation_state::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 142 · function

```
void asio::detail::base_from_cancellation_state::reset_cancellation_state(const Handler &,Filter)
```

AST · строки 142–144

```
143 Пустое тело функции.
```

<a id="sym-2073299"></a>

## asio::detail::base_from_cancellation_state::reset_cancellation_state

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 147 · function

```
void asio::detail::base_from_cancellation_state::reset_cancellation_state(const Handler &,InFilter &&,OutFilter &&)
```

AST · строки 147–151

```
150 Пустое тело функции.
```

<a id="sym-2073300"></a>

## asio::detail::base_from_cancellation_state::cancelled

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_cancellation_state.hpp, строка 153 · function

```
cancellation_type_t asio::detail::base_from_cancellation_state::cancelled() const
```

AST · строки 153–156

```
155 Возвращает cancellation_type::none
```

<a id="sym-2073301"></a>

## asio::detail::base_from_completion_cond::base_from_completion_cond

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_completion_cond.hpp, строка 30 · function

```
asio::detail::base_from_completion_cond::base_from_completion_cond(CompletionCondition & completion_condition)
```

AST · строки 30–34

```
31 Инициализирует — : completion_condition_( static_cast<CompletionCondition&&>(completion_condition))
33 Пустое тело функции.
```

<a id="sym-2073302"></a>

## asio::detail::base_from_completion_cond::check_for_completion

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_completion_cond.hpp, строка 36 · function

```
std::size_t asio::detail::base_from_completion_cond::check_for_completion(const asio::error_code & ec,std::size_t total_transferred)
```

AST · строки 36–42

```
40 Возвращает detail::adapt_completion_condition_result( completion_condition_(ec, total_transferred))
```

<a id="sym-2073303"></a>

## asio::detail::base_from_completion_cond::base_from_completion_cond

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_completion_cond.hpp, строка 52 · function

```
asio::detail::base_from_completion_cond::base_from_completion_cond(transfer_all_t)
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-2073304"></a>

## asio::detail::base_from_completion_cond::check_for_completion

Source/ThirdParty/asio/1.30.2/asio/detail/base_from_completion_cond.hpp, строка 56 · function

```
std::size_t asio::detail::base_from_completion_cond::check_for_completion(const asio::error_code & ec,std::size_t total_transferred)
```

AST · строки 56–61

```
60 Возвращает transfer_all_t()(ec, total_transferred)
```

<a id="sym-2073305"></a>

## asio::detail::binder0::binder0

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 33 · function

```
asio::detail::binder0::binder0(int,T && handler)
```

AST · строки 33–36

```
34 Инициализирует — : handler_(static_cast<T&&>(handler))
35 Пустое тело функции.
```

<a id="sym-2073306"></a>

## asio::detail::binder0::binder0

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 38 · function

```
asio::detail::binder0::binder0(Handler & handler)
```

AST · строки 38–41

```
39 Инициализирует — : handler_(static_cast<Handler&&>(handler))
40 Пустое тело функции.
```

<a id="sym-2073307"></a>

## asio::detail::binder0::binder0

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 43 · function

```
asio::detail::binder0::binder0(const binder0 & other)
```

AST · строки 43–46

```
44 Инициализирует — : handler_(other.handler_)
45 Пустое тело функции.
```

<a id="sym-2073308"></a>

## asio::detail::binder0::binder0

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 48 · function

```
asio::detail::binder0::binder0(binder0 && other)
```

AST · строки 48–51

```
49 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_))
50 Пустое тело функции.
```

<a id="sym-2073309"></a>

## asio::detail::binder0::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 53 · function

```
void asio::detail::binder0::operator ()()
```

AST · строки 53–56

```
55 Вызывает static_cast<Handler&&>(handler_)()
```

<a id="sym-2073310"></a>

## asio::detail::binder0::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 58 · function

```
void asio::detail::binder0::operator ()() const
```

Передаёт управление handler_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает handler_()
```

<a id="sym-2073311"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 68 · function

```
bool asio::detail::asio_handler_is_continuation(binder0<Handler> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–73

```
71 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2073312"></a>

## asio::detail::bind_handler

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 76 · function

```
binder0<decay_t<Handler>> asio::detail::bind_handler(Handler && handler)
```

AST · строки 76–81

```
79 Возвращает binder0<decay_t<Handler>>( 0, static_cast<Handler&&>(handler))
```

<a id="sym-2073313"></a>

## asio::detail::binder1::binder1

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 88 · function

```
asio::detail::binder1::binder1(int,T && handler,const Arg1 & arg1)
```

AST · строки 88–92

```
89 Инициализирует — : handler_(static_cast<T&&>(handler)), arg1_(arg1)
91 Пустое тело функции.
```

<a id="sym-2073314"></a>

## asio::detail::binder1::binder1

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 94 · function

```
asio::detail::binder1::binder1(Handler & handler,const Arg1 & arg1)
```

AST · строки 94–98

```
95 Инициализирует — : handler_(static_cast<Handler&&>(handler)), arg1_(arg1)
97 Пустое тело функции.
```

<a id="sym-2073315"></a>

## asio::detail::binder1::binder1

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 100 · function

```
asio::detail::binder1::binder1(const binder1 & other)
```

AST · строки 100–104

```
101 Инициализирует — : handler_(other.handler_), arg1_(other.arg1_)
103 Пустое тело функции.
```

<a id="sym-2073316"></a>

## asio::detail::binder1::binder1

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 106 · function

```
asio::detail::binder1::binder1(binder1 && other)
```

AST · строки 106–110

```
107 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_)), arg1_(static_cast<Arg1&&>(other.arg1_))
109 Пустое тело функции.
```

<a id="sym-2073317"></a>

## asio::detail::binder1::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 112 · function

```
void asio::detail::binder1::operator ()()
```

AST · строки 112–116

```
114 Вызывает static_cast<Handler&&>(handler_)( static_cast<const Arg1&>(arg1_))
```

<a id="sym-2073318"></a>

## asio::detail::binder1::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 118 · function

```
void asio::detail::binder1::operator ()() const
```

Передаёт управление handler_ с аргументами arg1_. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает handler_(arg1_)
```

<a id="sym-2073319"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 129 · function

```
bool asio::detail::asio_handler_is_continuation(binder1<Handler,Arg1> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–134

```
132 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2073320"></a>

## asio::detail::bind_handler

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 137 · function

```
binder1<decay_t<Handler>,Arg1> asio::detail::bind_handler(Handler && handler,const Arg1 & arg1)
```

AST · строки 137–142

```
140 Возвращает binder1<decay_t<Handler>, Arg1>(0, static_cast<Handler&&>(handler), arg1)
```

<a id="sym-2073321"></a>

## asio::detail::binder2::binder2

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 149 · function

```
asio::detail::binder2::binder2(int,T && handler,const Arg1 & arg1,const Arg2 & arg2)
```

AST · строки 149–155

```
151 Инициализирует — : handler_(static_cast<T&&>(handler)), arg1_(arg1), arg2_(arg2)
154 Пустое тело функции.
```

<a id="sym-2073322"></a>

## asio::detail::binder2::binder2

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 157 · function

```
asio::detail::binder2::binder2(Handler & handler,const Arg1 & arg1,const Arg2 & arg2)
```

AST · строки 157–162

```
158 Инициализирует — : handler_(static_cast<Handler&&>(handler)), arg1_(arg1), arg2_(arg2)
161 Пустое тело функции.
```

<a id="sym-2073323"></a>

## asio::detail::binder2::binder2

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 164 · function

```
asio::detail::binder2::binder2(const binder2 & other)
```

AST · строки 164–169

```
165 Инициализирует — : handler_(other.handler_), arg1_(other.arg1_), arg2_(other.arg2_)
168 Пустое тело функции.
```

<a id="sym-2073324"></a>

## asio::detail::binder2::binder2

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 171 · function

```
asio::detail::binder2::binder2(binder2 && other)
```

AST · строки 171–176

```
172 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_)), arg1_(static_cast<Arg1&&>(other.arg1_)), arg2_(static_cast<Arg2&&>(other.arg2_))
175 Пустое тело функции.
```

<a id="sym-2073325"></a>

## asio::detail::binder2::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 178 · function

```
void asio::detail::binder2::operator ()()
```

AST · строки 178–183

```
180 Вызывает static_cast<Handler&&>(handler_)( static_cast<const Arg1&>(arg1_), static_cast<const Arg2&>(arg2_))
```

<a id="sym-2073326"></a>

## asio::detail::binder2::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 185 · function

```
void asio::detail::binder2::operator ()() const
```

Передаёт управление handler_ с аргументами arg1_, arg2_. Сам вызов записан как отдельная инструкция.

AST · строки 185–188

```
187 Вызывает handler_(arg1_, arg2_)
```

<a id="sym-2073327"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 197 · function

```
bool asio::detail::asio_handler_is_continuation(binder2<Handler,Arg1,Arg2> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–202

```
200 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2073328"></a>

## asio::detail::bind_handler

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 205 · function

```
binder2<decay_t<Handler>,Arg1,Arg2> asio::detail::bind_handler(Handler && handler,const Arg1 & arg1,const Arg2 & arg2)
```

AST · строки 205–210

```
208 Возвращает binder2<decay_t<Handler>, Arg1, Arg2>(0, static_cast<Handler&&>(handler), arg1, arg2)
```

<a id="sym-2073329"></a>

## asio::detail::binder3::binder3

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 217 · function

```
asio::detail::binder3::binder3(int,T && handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3)
```

AST · строки 217–224

```
219 Инициализирует — : handler_(static_cast<T&&>(handler)), arg1_(arg1), arg2_(arg2), arg3_(arg3)
223 Пустое тело функции.
```

<a id="sym-2073330"></a>

## asio::detail::binder3::binder3

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 226 · function

```
asio::detail::binder3::binder3(Handler & handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3)
```

AST · строки 226–233

```
228 Инициализирует — : handler_(static_cast<Handler&&>(handler)), arg1_(arg1), arg2_(arg2), arg3_(arg3)
232 Пустое тело функции.
```

<a id="sym-2073331"></a>

## asio::detail::binder3::binder3

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 235 · function

```
asio::detail::binder3::binder3(const binder3 & other)
```

AST · строки 235–241

```
236 Инициализирует — : handler_(other.handler_), arg1_(other.arg1_), arg2_(other.arg2_), arg3_(other.arg3_)
240 Пустое тело функции.
```

<a id="sym-2073332"></a>

## asio::detail::binder3::binder3

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 243 · function

```
asio::detail::binder3::binder3(binder3 && other)
```

AST · строки 243–249

```
244 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_)), arg1_(static_cast<Arg1&&>(other.arg1_)), arg2_(static_cast<Arg2&&>(other.arg2_)), arg3_(static_cast<Arg3&&>(other.arg3_))
248 Пустое тело функции.
```

<a id="sym-2073333"></a>

## asio::detail::binder3::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 251 · function

```
void asio::detail::binder3::operator ()()
```

AST · строки 251–257

```
253 Вызывает static_cast<Handler&&>(handler_)( static_cast<const Arg1&>(arg1_), static_cast<const Arg2&>(arg2_), static_cast<const Arg3&>(arg3_))
```

<a id="sym-2073334"></a>

## asio::detail::binder3::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 259 · function

```
void asio::detail::binder3::operator ()() const
```

Передаёт управление handler_ с аргументами arg1_, arg2_, arg3_. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает handler_(arg1_, arg2_, arg3_)
```

<a id="sym-2073335"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 272 · function

```
bool asio::detail::asio_handler_is_continuation(binder3<Handler,Arg1,Arg2,Arg3> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–277

```
275 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2073336"></a>

## asio::detail::bind_handler

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 280 · function

```
binder3<decay_t<Handler>,Arg1,Arg2,Arg3> asio::detail::bind_handler(Handler && handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3)
```

AST · строки 280–286

```
284 Возвращает binder3<decay_t<Handler>, Arg1, Arg2, Arg3>(0, static_cast<Handler&&>(handler), arg1, arg2, arg3)
```

<a id="sym-2073337"></a>

## asio::detail::binder4::binder4

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 294 · function

```
asio::detail::binder4::binder4(int,T && handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4)
```

AST · строки 294–302

```
296 Инициализирует — : handler_(static_cast<T&&>(handler)), arg1_(arg1), arg2_(arg2), arg3_(arg3), arg4_(arg4)
301 Пустое тело функции.
```

<a id="sym-2073338"></a>

## asio::detail::binder4::binder4

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 304 · function

```
asio::detail::binder4::binder4(Handler & handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4)
```

AST · строки 304–312

```
306 Инициализирует — : handler_(static_cast<Handler&&>(handler)), arg1_(arg1), arg2_(arg2), arg3_(arg3), arg4_(arg4)
311 Пустое тело функции.
```

<a id="sym-2073339"></a>

## asio::detail::binder4::binder4

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 314 · function

```
asio::detail::binder4::binder4(const binder4 & other)
```

AST · строки 314–321

```
315 Инициализирует — : handler_(other.handler_), arg1_(other.arg1_), arg2_(other.arg2_), arg3_(other.arg3_), arg4_(other.arg4_)
320 Пустое тело функции.
```

<a id="sym-2073340"></a>

## asio::detail::binder4::binder4

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 323 · function

```
asio::detail::binder4::binder4(binder4 && other)
```

AST · строки 323–330

```
324 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_)), arg1_(static_cast<Arg1&&>(other.arg1_)), arg2_(static_cast<Arg2&&>(other.arg2_)), arg3_(static_cast<Arg3&&>(other.arg3_)), arg4_(static_cast<Arg4&&>(other.arg4_))
329 Пустое тело функции.
```

<a id="sym-2073341"></a>

## asio::detail::binder4::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 332 · function

```
void asio::detail::binder4::operator ()()
```

AST · строки 332–339

```
334 Вызывает static_cast<Handler&&>(handler_)( static_cast<const Arg1&>(arg1_), static_cast<const Arg2&>(arg2_), static_cast<const Arg3&>(arg3_), static_cast<const Arg4&>(arg4_))
```

<a id="sym-2073342"></a>

## asio::detail::binder4::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 341 · function

```
void asio::detail::binder4::operator ()() const
```

Передаёт управление handler_ с аргументами arg1_, arg2_, arg3_, arg4_. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает handler_(arg1_, arg2_, arg3_, arg4_)
```

<a id="sym-2073343"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 356 · function

```
bool asio::detail::asio_handler_is_continuation(binder4<Handler,Arg1,Arg2,Arg3,Arg4> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–361

```
359 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2073344"></a>

## asio::detail::bind_handler

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 366 · function

```
binder4<decay_t<Handler>,Arg1,Arg2,Arg3,Arg4> asio::detail::bind_handler(Handler && handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4)
```

AST · строки 366–371

```
369 Возвращает binder4<decay_t<Handler>, Arg1, Arg2, Arg3, Arg4>(0, static_cast<Handler&&>(handler), arg1, arg2, arg3, arg4)
```

<a id="sym-2073345"></a>

## asio::detail::binder5::binder5

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 379 · function

```
asio::detail::binder5::binder5(int,T && handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4,const Arg5 & arg5)
```

AST · строки 379–388

```
381 Инициализирует — : handler_(static_cast<T&&>(handler)), arg1_(arg1), arg2_(arg2), arg3_(arg3), arg4_(arg4), arg5_(arg5)
387 Пустое тело функции.
```

<a id="sym-2073346"></a>

## asio::detail::binder5::binder5

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 390 · function

```
asio::detail::binder5::binder5(Handler & handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4,const Arg5 & arg5)
```

AST · строки 390–399

```
392 Инициализирует — : handler_(static_cast<Handler&&>(handler)), arg1_(arg1), arg2_(arg2), arg3_(arg3), arg4_(arg4), arg5_(arg5)
398 Пустое тело функции.
```

<a id="sym-2073347"></a>

## asio::detail::binder5::binder5

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 401 · function

```
asio::detail::binder5::binder5(const binder5 & other)
```

AST · строки 401–409

```
402 Инициализирует — : handler_(other.handler_), arg1_(other.arg1_), arg2_(other.arg2_), arg3_(other.arg3_), arg4_(other.arg4_), arg5_(other.arg5_)
408 Пустое тело функции.
```

<a id="sym-2073348"></a>

## asio::detail::binder5::binder5

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 411 · function

```
asio::detail::binder5::binder5(binder5 && other)
```

AST · строки 411–419

```
412 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_)), arg1_(static_cast<Arg1&&>(other.arg1_)), arg2_(static_cast<Arg2&&>(other.arg2_)), arg3_(static_cast<Arg3&&>(other.arg3_)), arg4_(static_cast<Arg4&&>(other.arg4_)), arg5_(static_cast<Arg5&&>(other.arg5_))
418 Пустое тело функции.
```

<a id="sym-2073349"></a>

## asio::detail::binder5::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 421 · function

```
void asio::detail::binder5::operator ()()
```

AST · строки 421–429

```
423 Вызывает static_cast<Handler&&>(handler_)( static_cast<const Arg1&>(arg1_), static_cast<const Arg2&>(arg2_), static_cast<const Arg3&>(arg3_), static_cast<const Arg4&>(arg4_), static_cast<const Arg5&>(arg5_))
```

<a id="sym-2073350"></a>

## asio::detail::binder5::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 431 · function

```
void asio::detail::binder5::operator ()() const
```

Передаёт управление handler_ с аргументами arg1_, arg2_, arg3_, arg4_, arg5_. Сам вызов записан как отдельная инструкция.

AST · строки 431–434

```
433 Вызывает handler_(arg1_, arg2_, arg3_, arg4_, arg5_)
```

<a id="sym-2073351"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 447 · function

```
bool asio::detail::asio_handler_is_continuation(binder5<Handler,Arg1,Arg2,Arg3,Arg4,Arg5> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–452

```
450 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2073352"></a>

## asio::detail::bind_handler

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 457 · function

```
binder5<decay_t<Handler>,Arg1,Arg2,Arg3,Arg4,Arg5> asio::detail::bind_handler(Handler && handler,const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4,const Arg5 & arg5)
```

AST · строки 457–462

```
460 Возвращает binder5<decay_t<Handler>, Arg1, Arg2, Arg3, Arg4, Arg5>(0, static_cast<Handler&&>(handler), arg1, arg2, arg3, arg4, arg5)
```

<a id="sym-2073353"></a>

## asio::detail::move_binder1::move_binder1

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 468 · function

```
asio::detail::move_binder1::move_binder1(int,Handler && handler,Arg1 && arg1)
```

AST · строки 468–473

```
470 Инициализирует — : handler_(static_cast<Handler&&>(handler)), arg1_(static_cast<Arg1&&>(arg1))
472 Пустое тело функции.
```

<a id="sym-2073354"></a>

## asio::detail::move_binder1::move_binder1

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 475 · function

```
asio::detail::move_binder1::move_binder1(move_binder1 && other)
```

AST · строки 475–479

```
476 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_)), arg1_(static_cast<Arg1&&>(other.arg1_))
478 Пустое тело функции.
```

<a id="sym-2073355"></a>

## asio::detail::move_binder1::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 481 · function

```
void asio::detail::move_binder1::operator ()()
```

AST · строки 481–485

```
483 Вызывает static_cast<Handler&&>(handler_)( static_cast<Arg1&&>(arg1_))
```

<a id="sym-2073356"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 493 · function

```
bool asio::detail::asio_handler_is_continuation(move_binder1<Handler,Arg1> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 493–498

```
496 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2073357"></a>

## asio::detail::move_binder2::move_binder2

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 504 · function

```
asio::detail::move_binder2::move_binder2(int,Handler && handler,const Arg1 & arg1,Arg2 && arg2)
```

AST · строки 504–510

```
506 Инициализирует — : handler_(static_cast<Handler&&>(handler)), arg1_(arg1), arg2_(static_cast<Arg2&&>(arg2))
509 Пустое тело функции.
```

<a id="sym-2073358"></a>

## asio::detail::move_binder2::move_binder2

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 512 · function

```
asio::detail::move_binder2::move_binder2(move_binder2 && other)
```

AST · строки 512–517

```
513 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_)), arg1_(static_cast<Arg1&&>(other.arg1_)), arg2_(static_cast<Arg2&&>(other.arg2_))
516 Пустое тело функции.
```

<a id="sym-2073359"></a>

## asio::detail::move_binder2::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 519 · function

```
void asio::detail::move_binder2::operator ()()
```

AST · строки 519–524

```
521 Вызывает static_cast<Handler&&>(handler_)( static_cast<const Arg1&>(arg1_), static_cast<Arg2&&>(arg2_))
```

<a id="sym-2073360"></a>

## asio::detail::asio_handler_is_continuation

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 533 · function

```
bool asio::detail::asio_handler_is_continuation(move_binder2<Handler,Arg1,Arg2> * this_handler)
```

Возвращает результат asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–538

```
536 Возвращает asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-2073361"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 548 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const detail::binder0<Handler> & h)
```

AST · строки 548–552

```
551 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2073362"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 554 · function

```
auto asio::associator::get(const detail::binder0<Handler> & h,const DefaultCandidate & c)
```

AST · строки 554–559

```
558 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2073363"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 568 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const detail::binder1<Handler,Arg1> & h)
```

AST · строки 568–572

```
571 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2073364"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 574 · function

```
auto asio::associator::get(const detail::binder1<Handler,Arg1> & h,const DefaultCandidate & c)
```

AST · строки 574–579

```
578 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2073365"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 589 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const detail::binder2<Handler,Arg1,Arg2> & h)
```

AST · строки 589–593

```
592 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2073366"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 595 · function

```
auto asio::associator::get(const detail::binder2<Handler,Arg1,Arg2> & h,const DefaultCandidate & c)
```

AST · строки 595–600

```
599 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2073367"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 610 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const detail::binder3<Handler,Arg1,Arg2,Arg3> & h)
```

AST · строки 610–614

```
613 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2073368"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 616 · function

```
auto asio::associator::get(const detail::binder3<Handler,Arg1,Arg2,Arg3> & h,const DefaultCandidate & c)
```

AST · строки 616–621

```
620 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2073369"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 631 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const detail::binder4<Handler,Arg1,Arg2,Arg3,Arg4> & h)
```

AST · строки 631–635

```
634 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2073370"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 637 · function

```
auto asio::associator::get(const detail::binder4<Handler,Arg1,Arg2,Arg3,Arg4> & h,const DefaultCandidate & c)
```

AST · строки 637–642

```
641 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2073371"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 652 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const detail::binder5<Handler,Arg1,Arg2,Arg3,Arg4,Arg5> & h)
```

AST · строки 652–656

```
655 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2073372"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 658 · function

```
auto asio::associator::get(const detail::binder5<Handler,Arg1,Arg2,Arg3,Arg4,Arg5> & h,const DefaultCandidate & c)
```

AST · строки 658–664

```
663 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2073373"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 673 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const detail::move_binder1<Handler,Arg1> & h)
```

AST · строки 673–677

```
676 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2073374"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 679 · function

```
auto asio::associator::get(const detail::move_binder1<Handler,Arg1> & h,const DefaultCandidate & c)
```

AST · строки 679–684

```
683 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2073375"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 693 · function

```
Associator<Handler,DefaultCandidate>::type asio::associator::get(const detail::move_binder2<Handler,Arg1,Arg2> & h)
```

AST · строки 693–697

```
696 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-2073376"></a>

## asio::associator::get

Source/ThirdParty/asio/1.30.2/asio/detail/bind_handler.hpp, строка 699 · function

```
auto asio::associator::get(const detail::move_binder2<Handler,Arg1,Arg2> & h,const DefaultCandidate & c)
```

AST · строки 699–704

```
703 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-2073377"></a>

## asio::detail::blocking_executor_op_base::blocking_executor_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/blocking_executor_op.hpp, строка 33 · function

```
asio::detail::blocking_executor_op_base::blocking_executor_op_base(typename Operation::func_type complete_func)
```

AST · строки 33–37

```
34 Инициализирует — : Operation(complete_func), is_complete_(false)
36 Пустое тело функции.
```

<a id="sym-2073378"></a>

## asio::detail::blocking_executor_op_base::wait

Source/ThirdParty/asio/1.30.2/asio/detail/blocking_executor_op.hpp, строка 39 · function

```
void asio::detail::blocking_executor_op_base::wait()
```

AST · строки 39–44

```
41 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
42 Цикл с условием — while (!is_complete_)
43   Вызывает event_.wait(lock)
```

<a id="sym-2073379"></a>

## asio::detail::blocking_executor_op_base::do_complete_cleanup::~do_complete_cleanup

Source/ThirdParty/asio/1.30.2/asio/detail/blocking_executor_op.hpp, строка 49 · function

```
asio::detail::blocking_executor_op_base::do_complete_cleanup::~do_complete_cleanup()
```

AST · строки 49–54

```
51 Объявляет — asio::detail::mutex::scoped_lock lock(op_->mutex_);
52 Записывает в op_->is_complete_ значение true
53 Вызывает op_->event_.unlock_and_signal_one_for_destruction(lock)
```

<a id="sym-2073380"></a>

## asio::detail::blocking_executor_op::blocking_executor_op

Source/ThirdParty/asio/1.30.2/asio/detail/blocking_executor_op.hpp, строка 69 · function

```
asio::detail::blocking_executor_op::blocking_executor_op(Handler & h)
```

AST · строки 69–73

```
70 Инициализирует — : blocking_executor_op_base<Operation>(&blocking_executor_op::do_complete), handler_(h)
72 Пустое тело функции.
```

<a id="sym-2073381"></a>

## asio::detail::blocking_executor_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/blocking_executor_op.hpp, строка 75 · function

```
void asio::detail::blocking_executor_op::do_complete(void * owner,Operation * base,const asio::error_code &,std::size_t)
```

AST с фрагментами · строки 75–96

```
79 Вызывает ASIO_ASSUME(base != 0)
80 Объявляет — blocking_executor_op* o(static_cast<blocking_executor_op*>(base));
82 Объявляет — typename blocking_executor_op_base<Operation>::do_complete_cleanup on_exit = { o };
84 Операция — (void)on_exit
86 Вызывает ASIO_HANDLER_COMPLETION((*o))
89 Если (owner)
91   Объявляет — fenced_block b(fenced_block::half);
92   Вызывает ASIO_HANDLER_INVOCATION_BEGIN(())
93   Вызывает static_cast<Handler&&>(o->handler_)()
94   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2073382"></a>

## asio::detail::buffer_resize_guard::buffer_resize_guard

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_resize_guard.hpp, строка 32 · function

```
asio::detail::buffer_resize_guard::buffer_resize_guard(Buffer & buffer)
```

AST · строки 32–36

```
33 Инициализирует — : buffer_(buffer), old_size_(buffer.size())
35 Пустое тело функции.
```

<a id="sym-2073383"></a>

## asio::detail::buffer_resize_guard::~buffer_resize_guard

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_resize_guard.hpp, строка 39 · function

```
asio::detail::buffer_resize_guard::~buffer_resize_guard()
```

AST · строки 39–45

```
41 Если (old_size_ != (std::numeric_limits<size_t>::max)())
43   Вызывает buffer_.resize(old_size_)
```

<a id="sym-2073384"></a>

## asio::detail::buffer_resize_guard::commit

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_resize_guard.hpp, строка 48 · function

```
void asio::detail::buffer_resize_guard::commit()
```

AST · строки 48–51

```
50 Записывает в old_size_ значение (std::numeric_limits<size_t>::max)()
```

<a id="sym-2073385"></a>

## asio::detail::buffer_sequence_adapter_base::init_native_buffer

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 39 · prototype

```
ASIO_DECL void asio::detail::buffer_sequence_adapter_base::init_native_buffer(native_buffer_type & buf,const asio::mutable_buffer & buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073386"></a>

## asio::detail::buffer_sequence_adapter_base::init_native_buffer

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 43 · prototype

```
ASIO_DECL void asio::detail::buffer_sequence_adapter_base::init_native_buffer(native_buffer_type & buf,const asio::const_buffer & buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073387"></a>

## asio::detail::buffer_sequence_adapter::buffer_sequence_adapter

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 111 · function

```
asio::detail::buffer_sequence_adapter::buffer_sequence_adapter(const Buffers & buffer_sequence)
```

AST · строки 111–117

```
112 Инициализирует — : count_(0), total_buffer_size_(0)
114 Вызывает buffer_sequence_adapter::init( asio::buffer_sequence_begin(buffer_sequence), asio::buffer_sequence_end(buffer_sequence))
```

<a id="sym-2073388"></a>

## asio::detail::buffer_sequence_adapter::buffers

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 119 · function

```
native_buffer_type * asio::detail::buffer_sequence_adapter::buffers()
```

AST · строки 119–122

```
121 Возвращает buffers_
```

<a id="sym-2073389"></a>

## asio::detail::buffer_sequence_adapter::count

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 124 · function

```
std::size_t asio::detail::buffer_sequence_adapter::count() const
```

AST · строки 124–127

```
126 Возвращает count_
```

<a id="sym-2073390"></a>

## asio::detail::buffer_sequence_adapter::total_size

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 129 · function

```
std::size_t asio::detail::buffer_sequence_adapter::total_size() const
```

AST · строки 129–132

```
131 Возвращает total_buffer_size_
```

<a id="sym-2073391"></a>

## asio::detail::buffer_sequence_adapter::registered_id

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 134 · function

```
registered_buffer_id asio::detail::buffer_sequence_adapter::registered_id() const
```

Возвращает результат registered_buffer_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает registered_buffer_id()
```

<a id="sym-2073392"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 139 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty() const
```

Результат определяет оператор == для левого операнда total_buffer_size_ и правого операнда 0.

AST · строки 139–142

```
141 Возвращает total_buffer_size_ == 0
```

<a id="sym-2073393"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 144 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty(const Buffers & buffer_sequence)
```

AST · строки 144–149

```
146 Возвращает buffer_sequence_adapter::all_empty( asio::buffer_sequence_begin(buffer_sequence), asio::buffer_sequence_end(buffer_sequence))
```

<a id="sym-2073394"></a>

## asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 151 · function

```
void asio::detail::buffer_sequence_adapter::validate(const Buffers & buffer_sequence)
```

AST · строки 151–156

```
153 Вызывает buffer_sequence_adapter::validate( asio::buffer_sequence_begin(buffer_sequence), asio::buffer_sequence_end(buffer_sequence))
```

<a id="sym-2073395"></a>

## asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 158 · function

```
Buffer asio::detail::buffer_sequence_adapter::first(const Buffers & buffer_sequence)
```

AST · строки 158–163

```
160 Возвращает buffer_sequence_adapter::first( asio::buffer_sequence_begin(buffer_sequence), asio::buffer_sequence_end(buffer_sequence))
```

<a id="sym-2073396"></a>

## asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 167 · function

```
Buffer asio::detail::buffer_sequence_adapter::linearise(const Buffers & buffer_sequence,const asio::mutable_buffer & storage)
```

AST · строки 167–173

```
170 Возвращает buffer_sequence_adapter::linearise( asio::buffer_sequence_begin(buffer_sequence), asio::buffer_sequence_end(buffer_sequence), storage)
```

<a id="sym-2073397"></a>

## asio::detail::buffer_sequence_adapter::init

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 177 · function

```
void asio::detail::buffer_sequence_adapter::init(Iterator begin,Iterator end)
```

AST · строки 177–186

```
179 Объявляет — Iterator iter = begin;
180 Цикл — for (; iter != end && count_ < max_buffers; ++iter, ++count_)
182   Объявляет — Buffer buffer(*iter);
183   Вызывает init_native_buffer(buffers_[count_], buffer)
184   Обновляет total_buffer_size_ операцией += с buffer.size()
```

<a id="sym-2073398"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 189 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty(Iterator begin,Iterator end)
```

AST · строки 189–197

```
191 Объявляет — Iterator iter = begin;
192 Объявляет — std::size_t i = 0;
193 Цикл — for (; iter != end && i < max_buffers; ++iter, ++i)
194   Если (Buffer(*iter).size() > 0)
195     Возвращает false
196 Возвращает true
```

<a id="sym-2073399"></a>

## asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 200 · function

```
void asio::detail::buffer_sequence_adapter::validate(Iterator begin,Iterator end)
```

AST · строки 200–208

```
202 Объявляет — Iterator iter = begin;
203 Цикл — for (; iter != end; ++iter)
205   Объявляет — Buffer buffer(*iter);
206   Вызывает buffer.data()
```

<a id="sym-2073400"></a>

## asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 211 · function

```
Buffer asio::detail::buffer_sequence_adapter::first(Iterator begin,Iterator end)
```

AST · строки 211–221

```
213 Объявляет — Iterator iter = begin;
214 Цикл — for (; iter != end; ++iter)
216   Объявляет — Buffer buffer(*iter);
217   Если (buffer.size() != 0)
218     Возвращает buffer
220 Возвращает Buffer()
```

<a id="sym-2073401"></a>

## asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 224 · function

```
Buffer asio::detail::buffer_sequence_adapter::linearise(Iterator begin,Iterator end,const asio::mutable_buffer & storage)
```

AST · строки 224–245

```
227 Объявляет — asio::mutable_buffer unused_storage = storage;
228 Объявляет — Iterator iter = begin;
229 Цикл с условием — while (iter != end && unused_storage.size() != 0)
231   Объявляет — Buffer buffer(*iter);
232   Операция — ++iter
233   Если (buffer.size() == 0)
234     Переходит к следующей итерации — continue;
235   Если (unused_storage.size() == storage.size())
237     Если (iter == end)
238       Возвращает buffer
239     Если (buffer.size() >= unused_storage.size())
240       Возвращает buffer
242   Обновляет unused_storage операцией += с asio::buffer_copy(unused_storage, buffer)
244 Возвращает Buffer(storage.data(), storage.size() - unused_storage.size())
```

<a id="sym-2073402"></a>

## asio::detail::buffer_sequence_adapter::buffer_sequence_adapter

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 260 · function

```
asio::detail::buffer_sequence_adapter::buffer_sequence_adapter(const asio::mutable_buffer & buffer_sequence)
```

AST · строки 260–265

```
263 Вызывает init_native_buffer(buffer_, Buffer(buffer_sequence))
264 Записывает в total_buffer_size_ значение buffer_sequence.size()
```

<a id="sym-2073403"></a>

## asio::detail::buffer_sequence_adapter::buffers

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 267 · function

```
native_buffer_type * asio::detail::buffer_sequence_adapter::buffers()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 267–270

```
269 Возвращает &buffer_
```

<a id="sym-2073404"></a>

## asio::detail::buffer_sequence_adapter::count

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 272 · function

```
std::size_t asio::detail::buffer_sequence_adapter::count() const
```

AST · строки 272–275

```
274 Возвращает 1
```

<a id="sym-2073405"></a>

## asio::detail::buffer_sequence_adapter::total_size

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 277 · function

```
std::size_t asio::detail::buffer_sequence_adapter::total_size() const
```

AST · строки 277–280

```
279 Возвращает total_buffer_size_
```

<a id="sym-2073406"></a>

## asio::detail::buffer_sequence_adapter::registered_id

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 282 · function

```
registered_buffer_id asio::detail::buffer_sequence_adapter::registered_id() const
```

Возвращает результат registered_buffer_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает registered_buffer_id()
```

<a id="sym-2073407"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 287 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty() const
```

Результат определяет оператор == для левого операнда total_buffer_size_ и правого операнда 0.

AST · строки 287–290

```
289 Возвращает total_buffer_size_ == 0
```

<a id="sym-2073408"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 292 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty(const asio::mutable_buffer & buffer_sequence)
```

AST · строки 292–295

```
294 Возвращает buffer_sequence.size() == 0
```

<a id="sym-2073409"></a>

## asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 297 · function

```
void asio::detail::buffer_sequence_adapter::validate(const asio::mutable_buffer & buffer_sequence)
```

Передаёт управление buffer_sequence.data без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает buffer_sequence.data()
```

<a id="sym-2073410"></a>

## asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 302 · function

```
Buffer asio::detail::buffer_sequence_adapter::first(const asio::mutable_buffer & buffer_sequence)
```

Возвращает результат Buffer с аргументами buffer_sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает Buffer(buffer_sequence)
```

<a id="sym-2073411"></a>

## asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 309 · function

```
Buffer asio::detail::buffer_sequence_adapter::linearise(const asio::mutable_buffer & buffer_sequence,const Buffer &)
```

Возвращает результат Buffer с аргументами buffer_sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–313

```
312 Возвращает Buffer(buffer_sequence)
```

<a id="sym-2073412"></a>

## asio::detail::buffer_sequence_adapter::buffer_sequence_adapter

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 328 · function

```
asio::detail::buffer_sequence_adapter::buffer_sequence_adapter(const asio::const_buffer & buffer_sequence)
```

AST · строки 328–333

```
331 Вызывает init_native_buffer(buffer_, Buffer(buffer_sequence))
332 Записывает в total_buffer_size_ значение buffer_sequence.size()
```

<a id="sym-2073413"></a>

## asio::detail::buffer_sequence_adapter::buffers

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 335 · function

```
native_buffer_type * asio::detail::buffer_sequence_adapter::buffers()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 335–338

```
337 Возвращает &buffer_
```

<a id="sym-2073414"></a>

## asio::detail::buffer_sequence_adapter::count

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 340 · function

```
std::size_t asio::detail::buffer_sequence_adapter::count() const
```

AST · строки 340–343

```
342 Возвращает 1
```

<a id="sym-2073415"></a>

## asio::detail::buffer_sequence_adapter::total_size

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 345 · function

```
std::size_t asio::detail::buffer_sequence_adapter::total_size() const
```

AST · строки 345–348

```
347 Возвращает total_buffer_size_
```

<a id="sym-2073416"></a>

## asio::detail::buffer_sequence_adapter::registered_id

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 350 · function

```
registered_buffer_id asio::detail::buffer_sequence_adapter::registered_id() const
```

Возвращает результат registered_buffer_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–353

```
352 Возвращает registered_buffer_id()
```

<a id="sym-2073417"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 355 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty() const
```

Результат определяет оператор == для левого операнда total_buffer_size_ и правого операнда 0.

AST · строки 355–358

```
357 Возвращает total_buffer_size_ == 0
```

<a id="sym-2073418"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 360 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty(const asio::const_buffer & buffer_sequence)
```

AST · строки 360–363

```
362 Возвращает buffer_sequence.size() == 0
```

<a id="sym-2073419"></a>

## asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 365 · function

```
void asio::detail::buffer_sequence_adapter::validate(const asio::const_buffer & buffer_sequence)
```

Передаёт управление buffer_sequence.data без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 365–368

```
367 Вызывает buffer_sequence.data()
```

<a id="sym-2073420"></a>

## asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 370 · function

```
Buffer asio::detail::buffer_sequence_adapter::first(const asio::const_buffer & buffer_sequence)
```

Возвращает результат Buffer с аргументами buffer_sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает Buffer(buffer_sequence)
```

<a id="sym-2073421"></a>

## asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 377 · function

```
Buffer asio::detail::buffer_sequence_adapter::linearise(const asio::const_buffer & buffer_sequence,const Buffer &)
```

Возвращает результат Buffer с аргументами buffer_sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–381

```
380 Возвращает Buffer(buffer_sequence)
```

<a id="sym-2073422"></a>

## asio::detail::buffer_sequence_adapter::buffer_sequence_adapter

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 398 · function

```
asio::detail::buffer_sequence_adapter::buffer_sequence_adapter(const asio::mutable_buffers_1 & buffer_sequence)
```

AST · строки 398–403

```
401 Вызывает init_native_buffer(buffer_, Buffer(buffer_sequence))
402 Записывает в total_buffer_size_ значение buffer_sequence.size()
```

<a id="sym-2073423"></a>

## asio::detail::buffer_sequence_adapter::buffers

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 405 · function

```
native_buffer_type * asio::detail::buffer_sequence_adapter::buffers()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 405–408

```
407 Возвращает &buffer_
```

<a id="sym-2073424"></a>

## asio::detail::buffer_sequence_adapter::count

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 410 · function

```
std::size_t asio::detail::buffer_sequence_adapter::count() const
```

AST · строки 410–413

```
412 Возвращает 1
```

<a id="sym-2073425"></a>

## asio::detail::buffer_sequence_adapter::total_size

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 415 · function

```
std::size_t asio::detail::buffer_sequence_adapter::total_size() const
```

AST · строки 415–418

```
417 Возвращает total_buffer_size_
```

<a id="sym-2073426"></a>

## asio::detail::buffer_sequence_adapter::registered_id

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 420 · function

```
registered_buffer_id asio::detail::buffer_sequence_adapter::registered_id() const
```

Возвращает результат registered_buffer_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–423

```
422 Возвращает registered_buffer_id()
```

<a id="sym-2073427"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 425 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty() const
```

Результат определяет оператор == для левого операнда total_buffer_size_ и правого операнда 0.

AST · строки 425–428

```
427 Возвращает total_buffer_size_ == 0
```

<a id="sym-2073428"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 430 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty(const asio::mutable_buffers_1 & buffer_sequence)
```

AST · строки 430–433

```
432 Возвращает buffer_sequence.size() == 0
```

<a id="sym-2073429"></a>

## asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 435 · function

```
void asio::detail::buffer_sequence_adapter::validate(const asio::mutable_buffers_1 & buffer_sequence)
```

Передаёт управление buffer_sequence.data без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 435–438

```
437 Вызывает buffer_sequence.data()
```

<a id="sym-2073430"></a>

## asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 440 · function

```
Buffer asio::detail::buffer_sequence_adapter::first(const asio::mutable_buffers_1 & buffer_sequence)
```

Возвращает результат Buffer с аргументами buffer_sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–443

```
442 Возвращает Buffer(buffer_sequence)
```

<a id="sym-2073431"></a>

## asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 447 · function

```
Buffer asio::detail::buffer_sequence_adapter::linearise(const asio::mutable_buffers_1 & buffer_sequence,const Buffer &)
```

Возвращает результат Buffer с аргументами buffer_sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–451

```
450 Возвращает Buffer(buffer_sequence)
```

<a id="sym-2073432"></a>

## asio::detail::buffer_sequence_adapter::buffer_sequence_adapter

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 466 · function

```
asio::detail::buffer_sequence_adapter::buffer_sequence_adapter(const asio::const_buffers_1 & buffer_sequence)
```

AST · строки 466–471

```
469 Вызывает init_native_buffer(buffer_, Buffer(buffer_sequence))
470 Записывает в total_buffer_size_ значение buffer_sequence.size()
```

<a id="sym-2073433"></a>

## asio::detail::buffer_sequence_adapter::buffers

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 473 · function

```
native_buffer_type * asio::detail::buffer_sequence_adapter::buffers()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 473–476

```
475 Возвращает &buffer_
```

<a id="sym-2073434"></a>

## asio::detail::buffer_sequence_adapter::count

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 478 · function

```
std::size_t asio::detail::buffer_sequence_adapter::count() const
```

AST · строки 478–481

```
480 Возвращает 1
```

<a id="sym-2073435"></a>

## asio::detail::buffer_sequence_adapter::total_size

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 483 · function

```
std::size_t asio::detail::buffer_sequence_adapter::total_size() const
```

AST · строки 483–486

```
485 Возвращает total_buffer_size_
```

<a id="sym-2073436"></a>

## asio::detail::buffer_sequence_adapter::registered_id

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 488 · function

```
registered_buffer_id asio::detail::buffer_sequence_adapter::registered_id() const
```

Возвращает результат registered_buffer_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 488–491

```
490 Возвращает registered_buffer_id()
```

<a id="sym-2073437"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 493 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty() const
```

Результат определяет оператор == для левого операнда total_buffer_size_ и правого операнда 0.

AST · строки 493–496

```
495 Возвращает total_buffer_size_ == 0
```

<a id="sym-2073438"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 498 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty(const asio::const_buffers_1 & buffer_sequence)
```

AST · строки 498–501

```
500 Возвращает buffer_sequence.size() == 0
```

<a id="sym-2073439"></a>

## asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 503 · function

```
void asio::detail::buffer_sequence_adapter::validate(const asio::const_buffers_1 & buffer_sequence)
```

Передаёт управление buffer_sequence.data без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 503–506

```
505 Вызывает buffer_sequence.data()
```

<a id="sym-2073440"></a>

## asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 508 · function

```
Buffer asio::detail::buffer_sequence_adapter::first(const asio::const_buffers_1 & buffer_sequence)
```

Возвращает результат Buffer с аргументами buffer_sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает Buffer(buffer_sequence)
```

<a id="sym-2073441"></a>

## asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 515 · function

```
Buffer asio::detail::buffer_sequence_adapter::linearise(const asio::const_buffers_1 & buffer_sequence,const Buffer &)
```

Возвращает результат Buffer с аргументами buffer_sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–519

```
518 Возвращает Buffer(buffer_sequence)
```

<a id="sym-2073442"></a>

## asio::detail::buffer_sequence_adapter::buffer_sequence_adapter

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 536 · function

```
asio::detail::buffer_sequence_adapter::buffer_sequence_adapter(const asio::mutable_registered_buffer & buffer_sequence)
```

AST · строки 536–542

```
539 Вызывает init_native_buffer(buffer_, buffer_sequence.buffer())
540 Записывает в total_buffer_size_ значение buffer_sequence.size()
541 Записывает в registered_id_ значение buffer_sequence.id()
```

<a id="sym-2073443"></a>

## asio::detail::buffer_sequence_adapter::buffers

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 544 · function

```
native_buffer_type * asio::detail::buffer_sequence_adapter::buffers()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 544–547

```
546 Возвращает &buffer_
```

<a id="sym-2073444"></a>

## asio::detail::buffer_sequence_adapter::count

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 549 · function

```
std::size_t asio::detail::buffer_sequence_adapter::count() const
```

AST · строки 549–552

```
551 Возвращает 1
```

<a id="sym-2073445"></a>

## asio::detail::buffer_sequence_adapter::total_size

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 554 · function

```
std::size_t asio::detail::buffer_sequence_adapter::total_size() const
```

AST · строки 554–557

```
556 Возвращает total_buffer_size_
```

<a id="sym-2073446"></a>

## asio::detail::buffer_sequence_adapter::registered_id

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 559 · function

```
registered_buffer_id asio::detail::buffer_sequence_adapter::registered_id() const
```

AST · строки 559–562

```
561 Возвращает registered_id_
```

<a id="sym-2073447"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 564 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty() const
```

Результат определяет оператор == для левого операнда total_buffer_size_ и правого операнда 0.

AST · строки 564–567

```
566 Возвращает total_buffer_size_ == 0
```

<a id="sym-2073448"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 569 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty(const asio::mutable_registered_buffer & buffer_sequence)
```

AST · строки 569–573

```
572 Возвращает buffer_sequence.size() == 0
```

<a id="sym-2073449"></a>

## asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 575 · function

```
void asio::detail::buffer_sequence_adapter::validate(const asio::mutable_registered_buffer & buffer_sequence)
```

Передаёт управление buffer_sequence.data без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 575–579

```
578 Вызывает buffer_sequence.data()
```

<a id="sym-2073450"></a>

## asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 581 · function

```
Buffer asio::detail::buffer_sequence_adapter::first(const asio::mutable_registered_buffer & buffer_sequence)
```

AST · строки 581–585

```
584 Возвращает Buffer(buffer_sequence.buffer())
```

<a id="sym-2073451"></a>

## asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 589 · function

```
Buffer asio::detail::buffer_sequence_adapter::linearise(const asio::mutable_registered_buffer & buffer_sequence,const Buffer &)
```

AST · строки 589–594

```
593 Возвращает Buffer(buffer_sequence.buffer())
```

<a id="sym-2073452"></a>

## asio::detail::buffer_sequence_adapter::buffer_sequence_adapter

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 610 · function

```
asio::detail::buffer_sequence_adapter::buffer_sequence_adapter(const asio::const_registered_buffer & buffer_sequence)
```

AST · строки 610–616

```
613 Вызывает init_native_buffer(buffer_, buffer_sequence.buffer())
614 Записывает в total_buffer_size_ значение buffer_sequence.size()
615 Записывает в registered_id_ значение buffer_sequence.id()
```

<a id="sym-2073453"></a>

## asio::detail::buffer_sequence_adapter::buffers

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 618 · function

```
native_buffer_type * asio::detail::buffer_sequence_adapter::buffers()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 618–621

```
620 Возвращает &buffer_
```

<a id="sym-2073454"></a>

## asio::detail::buffer_sequence_adapter::count

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 623 · function

```
std::size_t asio::detail::buffer_sequence_adapter::count() const
```

AST · строки 623–626

```
625 Возвращает 1
```

<a id="sym-2073455"></a>

## asio::detail::buffer_sequence_adapter::total_size

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 628 · function

```
std::size_t asio::detail::buffer_sequence_adapter::total_size() const
```

AST · строки 628–631

```
630 Возвращает total_buffer_size_
```

<a id="sym-2073456"></a>

## asio::detail::buffer_sequence_adapter::registered_id

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 633 · function

```
registered_buffer_id asio::detail::buffer_sequence_adapter::registered_id() const
```

AST · строки 633–636

```
635 Возвращает registered_id_
```

<a id="sym-2073457"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 638 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty() const
```

Результат определяет оператор == для левого операнда total_buffer_size_ и правого операнда 0.

AST · строки 638–641

```
640 Возвращает total_buffer_size_ == 0
```

<a id="sym-2073458"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 643 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty(const asio::const_registered_buffer & buffer_sequence)
```

AST · строки 643–647

```
646 Возвращает buffer_sequence.size() == 0
```

<a id="sym-2073459"></a>

## asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 649 · function

```
void asio::detail::buffer_sequence_adapter::validate(const asio::const_registered_buffer & buffer_sequence)
```

Передаёт управление buffer_sequence.data без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 649–653

```
652 Вызывает buffer_sequence.data()
```

<a id="sym-2073460"></a>

## asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 655 · function

```
Buffer asio::detail::buffer_sequence_adapter::first(const asio::const_registered_buffer & buffer_sequence)
```

AST · строки 655–659

```
658 Возвращает Buffer(buffer_sequence.buffer())
```

<a id="sym-2073461"></a>

## asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 663 · function

```
Buffer asio::detail::buffer_sequence_adapter::linearise(const asio::const_registered_buffer & buffer_sequence,const Buffer &)
```

AST · строки 663–668

```
667 Возвращает Buffer(buffer_sequence.buffer())
```

<a id="sym-2073462"></a>

## asio::detail::buffer_sequence_adapter::buffer_sequence_adapter

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 684 · function

```
asio::detail::buffer_sequence_adapter::buffer_sequence_adapter(const boost::array<Elem,2> & buffer_sequence)
```

AST · строки 684–690

```
687 Вызывает init_native_buffer(buffers_[0], Buffer(buffer_sequence[0]))
688 Вызывает init_native_buffer(buffers_[1], Buffer(buffer_sequence[1]))
689 Записывает в total_buffer_size_ значение buffer_sequence[0].size() + buffer_sequence[1].size()
```

<a id="sym-2073463"></a>

## asio::detail::buffer_sequence_adapter::buffers

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 692 · function

```
native_buffer_type * asio::detail::buffer_sequence_adapter::buffers()
```

AST · строки 692–695

```
694 Возвращает buffers_
```

<a id="sym-2073464"></a>

## asio::detail::buffer_sequence_adapter::count

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 697 · function

```
std::size_t asio::detail::buffer_sequence_adapter::count() const
```

AST · строки 697–700

```
699 Возвращает 2
```

<a id="sym-2073465"></a>

## asio::detail::buffer_sequence_adapter::total_size

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 702 · function

```
std::size_t asio::detail::buffer_sequence_adapter::total_size() const
```

AST · строки 702–705

```
704 Возвращает total_buffer_size_
```

<a id="sym-2073466"></a>

## asio::detail::buffer_sequence_adapter::registered_id

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 707 · function

```
registered_buffer_id asio::detail::buffer_sequence_adapter::registered_id() const
```

Возвращает результат registered_buffer_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–710

```
709 Возвращает registered_buffer_id()
```

<a id="sym-2073467"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 712 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty() const
```

Результат определяет оператор == для левого операнда total_buffer_size_ и правого операнда 0.

AST · строки 712–715

```
714 Возвращает total_buffer_size_ == 0
```

<a id="sym-2073468"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 717 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty(const boost::array<Elem,2> & buffer_sequence)
```

AST · строки 717–720

```
719 Возвращает buffer_sequence[0].size() == 0 && buffer_sequence[1].size() == 0
```

<a id="sym-2073469"></a>

## asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 722 · function

```
void asio::detail::buffer_sequence_adapter::validate(const boost::array<Elem,2> & buffer_sequence)
```

AST · строки 722–726

```
724 Вызывает buffer_sequence[0].data()
725 Вызывает buffer_sequence[1].data()
```

<a id="sym-2073470"></a>

## asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 728 · function

```
Buffer asio::detail::buffer_sequence_adapter::first(const boost::array<Elem,2> & buffer_sequence)
```

AST · строки 728–732

```
730 Возвращает Buffer(buffer_sequence[0].size() != 0 ? buffer_sequence[0] : buffer_sequence[1])
```

<a id="sym-2073471"></a>

## asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 736 · function

```
Buffer asio::detail::buffer_sequence_adapter::linearise(const boost::array<Elem,2> & buffer_sequence,const asio::mutable_buffer & storage)
```

AST · строки 736–745

```
739 Если (buffer_sequence[0].size() == 0)
740   Возвращает Buffer(buffer_sequence[1])
741 Если (buffer_sequence[1].size() == 0)
742   Возвращает Buffer(buffer_sequence[0])
743 Возвращает Buffer(storage.data(), asio::buffer_copy(storage, buffer_sequence))
```

<a id="sym-2073472"></a>

## asio::detail::buffer_sequence_adapter::buffer_sequence_adapter

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 760 · function

```
asio::detail::buffer_sequence_adapter::buffer_sequence_adapter(const std::array<Elem,2> & buffer_sequence)
```

AST · строки 760–766

```
763 Вызывает init_native_buffer(buffers_[0], Buffer(buffer_sequence[0]))
764 Вызывает init_native_buffer(buffers_[1], Buffer(buffer_sequence[1]))
765 Записывает в total_buffer_size_ значение buffer_sequence[0].size() + buffer_sequence[1].size()
```

<a id="sym-2073473"></a>

## asio::detail::buffer_sequence_adapter::buffers

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 768 · function

```
native_buffer_type * asio::detail::buffer_sequence_adapter::buffers()
```

AST · строки 768–771

```
770 Возвращает buffers_
```

<a id="sym-2073474"></a>

## asio::detail::buffer_sequence_adapter::count

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 773 · function

```
std::size_t asio::detail::buffer_sequence_adapter::count() const
```

AST · строки 773–776

```
775 Возвращает 2
```

<a id="sym-2073475"></a>

## asio::detail::buffer_sequence_adapter::total_size

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 778 · function

```
std::size_t asio::detail::buffer_sequence_adapter::total_size() const
```

AST · строки 778–781

```
780 Возвращает total_buffer_size_
```

<a id="sym-2073476"></a>

## asio::detail::buffer_sequence_adapter::registered_id

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 783 · function

```
registered_buffer_id asio::detail::buffer_sequence_adapter::registered_id() const
```

Возвращает результат registered_buffer_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 783–786

```
785 Возвращает registered_buffer_id()
```

<a id="sym-2073477"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 788 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty() const
```

Результат определяет оператор == для левого операнда total_buffer_size_ и правого операнда 0.

AST · строки 788–791

```
790 Возвращает total_buffer_size_ == 0
```

<a id="sym-2073478"></a>

## asio::detail::buffer_sequence_adapter::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 793 · function

```
bool asio::detail::buffer_sequence_adapter::all_empty(const std::array<Elem,2> & buffer_sequence)
```

AST · строки 793–796

```
795 Возвращает buffer_sequence[0].size() == 0 && buffer_sequence[1].size() == 0
```

<a id="sym-2073479"></a>

## asio::detail::buffer_sequence_adapter::validate

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 798 · function

```
void asio::detail::buffer_sequence_adapter::validate(const std::array<Elem,2> & buffer_sequence)
```

AST · строки 798–802

```
800 Вызывает buffer_sequence[0].data()
801 Вызывает buffer_sequence[1].data()
```

<a id="sym-2073480"></a>

## asio::detail::buffer_sequence_adapter::first

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 804 · function

```
Buffer asio::detail::buffer_sequence_adapter::first(const std::array<Elem,2> & buffer_sequence)
```

AST · строки 804–808

```
806 Возвращает Buffer(buffer_sequence[0].size() != 0 ? buffer_sequence[0] : buffer_sequence[1])
```

<a id="sym-2073481"></a>

## asio::detail::buffer_sequence_adapter::linearise

Source/ThirdParty/asio/1.30.2/asio/detail/buffer_sequence_adapter.hpp, строка 812 · function

```
Buffer asio::detail::buffer_sequence_adapter::linearise(const std::array<Elem,2> & buffer_sequence,const asio::mutable_buffer & storage)
```

AST · строки 812–821

```
815 Если (buffer_sequence[0].size() == 0)
816   Возвращает Buffer(buffer_sequence[1])
817 Если (buffer_sequence[1].size() == 0)
818   Возвращает Buffer(buffer_sequence[0])
819 Возвращает Buffer(storage.data(), asio::buffer_copy(storage, buffer_sequence))
```

<a id="sym-2073482"></a>

## asio::detail::buffered_stream_storage::buffered_stream_storage

Source/ThirdParty/asio/1.30.2/asio/detail/buffered_stream_storage.hpp, строка 40 · function

```
asio::detail::buffered_stream_storage::buffered_stream_storage(std::size_t buffer_capacity)
```

AST · строки 40–45

```
41 Инициализирует — : begin_offset_(0), end_offset_(0), buffer_(buffer_capacity)
44 Пустое тело функции.
```

<a id="sym-2073483"></a>

## asio::detail::buffered_stream_storage::clear

Source/ThirdParty/asio/1.30.2/asio/detail/buffered_stream_storage.hpp, строка 48 · function

```
void asio::detail::buffered_stream_storage::clear()
```

AST · строки 48–52

```
50 Записывает в begin_offset_ значение 0
51 Записывает в end_offset_ значение 0
```

<a id="sym-2073484"></a>

## asio::detail::buffered_stream_storage::data

Source/ThirdParty/asio/1.30.2/asio/detail/buffered_stream_storage.hpp, строка 55 · function

```
mutable_buffer asio::detail::buffered_stream_storage::data()
```

AST · строки 55–58

```
57 Возвращает asio::buffer(buffer_) + begin_offset_
```

<a id="sym-2073485"></a>

## asio::detail::buffered_stream_storage::data

Source/ThirdParty/asio/1.30.2/asio/detail/buffered_stream_storage.hpp, строка 61 · function

```
const_buffer asio::detail::buffered_stream_storage::data() const
```

AST · строки 61–64

```
63 Возвращает asio::buffer(buffer_) + begin_offset_
```

<a id="sym-2073486"></a>

## asio::detail::buffered_stream_storage::empty

Source/ThirdParty/asio/1.30.2/asio/detail/buffered_stream_storage.hpp, строка 67 · function

```
bool asio::detail::buffered_stream_storage::empty() const
```

Результат определяет оператор == для левого операнда begin_offset_ и правого операнда end_offset_.

AST · строки 67–70

```
69 Возвращает begin_offset_ == end_offset_
```

<a id="sym-2073487"></a>

## asio::detail::buffered_stream_storage::size

Source/ThirdParty/asio/1.30.2/asio/detail/buffered_stream_storage.hpp, строка 73 · function

```
size_type asio::detail::buffered_stream_storage::size() const
```

AST · строки 73–76

```
75 Возвращает end_offset_ - begin_offset_
```

<a id="sym-2073488"></a>

## asio::detail::buffered_stream_storage::resize

Source/ThirdParty/asio/1.30.2/asio/detail/buffered_stream_storage.hpp, строка 79 · function

```
void asio::detail::buffered_stream_storage::resize(size_type length)
```

AST · строки 79–93

```
81 Вызывает ASIO_ASSERT(length <= capacity())
82 Если (begin_offset_ + length <= capacity())
84   Записывает в end_offset_ значение begin_offset_ + length
86 Иначе
88   Объявляет — using namespace std;
89   Вызывает memmove(&buffer_[0], &buffer_[0] + begin_offset_, size())
90   Записывает в end_offset_ значение length
91   Записывает в begin_offset_ значение 0
```

<a id="sym-2073489"></a>

## asio::detail::buffered_stream_storage::capacity

Source/ThirdParty/asio/1.30.2/asio/detail/buffered_stream_storage.hpp, строка 96 · function

```
size_type asio::detail::buffered_stream_storage::capacity() const
```

Возвращает результат buffer_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает buffer_.size()
```

<a id="sym-2073490"></a>

## asio::detail::buffered_stream_storage::consume

Source/ThirdParty/asio/1.30.2/asio/detail/buffered_stream_storage.hpp, строка 102 · function

```
void asio::detail::buffered_stream_storage::consume(size_type count)
```

AST · строки 102–108

```
104 Вызывает ASIO_ASSERT(begin_offset_ + count <= end_offset_)
105 Обновляет begin_offset_ операцией += с count
106 Если (empty())
107   Вызывает clear()
```

<a id="sym-2073491"></a>

## asio::detail::call_stack::context::context

Source/ThirdParty/asio/1.30.2/asio/detail/call_stack.hpp, строка 39 · function

```
asio::detail::call_stack::context::context(Key * k)
```

AST · строки 39–45

```
40 Инициализирует — : key_(k), next_(call_stack<Key, Value>::top_)
43 Записывает в value_ значение reinterpret_cast<unsigned char*>(this)
44 Записывает в call_stack<Key, Value>::top_ значение this
```

<a id="sym-2073492"></a>

## asio::detail::call_stack::context::context

Source/ThirdParty/asio/1.30.2/asio/detail/call_stack.hpp, строка 48 · function

```
asio::detail::call_stack::context::context(Key * k,Value & v)
```

AST · строки 48–54

```
49 Инициализирует — : key_(k), value_(&v), next_(call_stack<Key, Value>::top_)
53 Записывает в call_stack<Key, Value>::top_ значение this
```

<a id="sym-2073493"></a>

## asio::detail::call_stack::context::~context

Source/ThirdParty/asio/1.30.2/asio/detail/call_stack.hpp, строка 57 · function

```
asio::detail::call_stack::context::~context()
```

AST · строки 57–60

```
59 Записывает в call_stack<Key, Value>::top_ значение next_
```

<a id="sym-2073494"></a>

## asio::detail::call_stack::context::next_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/call_stack.hpp, строка 63 · function

```
Value * asio::detail::call_stack::context::next_by_key() const
```

AST · строки 63–73

```
65 Объявляет — context* elem = next_;
66 Цикл с условием — while (elem)
68   Если (elem->key_ == key_)
69     Возвращает elem->value_
70   Записывает в elem значение elem->next_
72 Возвращает 0
```

<a id="sym-2073495"></a>

## asio::detail::call_stack::contains

Source/ThirdParty/asio/1.30.2/asio/detail/call_stack.hpp, строка 92 · function

```
Value * asio::detail::call_stack::contains(Key * k)
```

AST · строки 92–102

```
94 Объявляет — context* elem = top_;
95 Цикл с условием — while (elem)
97   Если (elem->key_ == k)
98     Возвращает elem->value_
99   Записывает в elem значение elem->next_
101 Возвращает 0
```

<a id="sym-2073496"></a>

## asio::detail::call_stack::top

Source/ThirdParty/asio/1.30.2/asio/detail/call_stack.hpp, строка 105 · function

```
Value * asio::detail::call_stack::top()
```

AST · строки 105–109

```
107 Объявляет — context* elem = top_;
108 Возвращает elem ? elem->value_ : 0
```

<a id="sym-2073497"></a>

## asio::detail::chrono_time_traits::now

Source/ThirdParty/asio/1.30.2/asio/detail/chrono_time_traits.hpp, строка 49 · function

```
time_type asio::detail::chrono_time_traits::now()
```

Возвращает результат clock_type::now без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает clock_type::now()
```

<a id="sym-2073498"></a>

## asio::detail::chrono_time_traits::add

Source/ThirdParty/asio/1.30.2/asio/detail/chrono_time_traits.hpp, строка 55 · function

```
time_type asio::detail::chrono_time_traits::add(const time_type & t,const duration_type & d)
```

AST · строки 55–70

```
57 Объявляет — const time_type epoch;
58 Если (t >= epoch)
60   Если ((time_type::max)() - t < d)
61     Возвращает (time_type::max)()
63 Иначе
65   Если (-(t - (time_type::min)()) > d)
66     Возвращает (time_type::min)()
69 Возвращает t + d
```

<a id="sym-2073499"></a>

## asio::detail::chrono_time_traits::subtract

Source/ThirdParty/asio/1.30.2/asio/detail/chrono_time_traits.hpp, строка 73 · function

```
duration_type asio::detail::chrono_time_traits::subtract(const time_type & t1,const time_type & t2)
```

AST · строки 73–114

```
75 Объявляет — const time_type epoch;
76 Если (t1 >= epoch)
78   Если (t2 >= epoch)
80     Возвращает t1 - t2
82   Иначе
82     Если (t2 == (time_type::min)())
84       Возвращает (duration_type::max)()
86     Иначе
86       Если ((time_type::max)() - t1 < epoch - t2)
88         Возвращает (duration_type::max)()
90       Иначе
92         Возвращает t1 - t2
95 Иначе
97   Если (t2 < epoch)
99     Возвращает t1 - t2
101   Иначе
101     Если (t1 == (time_type::min)())
103       Возвращает (duration_type::min)()
105     Иначе
105       Если ((time_type::max)() - t2 < epoch - t1)
107         Возвращает (duration_type::min)()
109       Иначе
111         Возвращает -(t2 - t1)
```

<a id="sym-2073500"></a>

## asio::detail::chrono_time_traits::less_than

Source/ThirdParty/asio/1.30.2/asio/detail/chrono_time_traits.hpp, строка 117 · function

```
bool asio::detail::chrono_time_traits::less_than(const time_type & t1,const time_type & t2)
```

Результат определяет оператор < для левого операнда t1 и правого операнда t2.

AST · строки 117–120

```
119 Возвращает t1 < t2
```

<a id="sym-2073501"></a>

## asio::detail::chrono_time_traits::posix_time_duration::posix_time_duration

Source/ThirdParty/asio/1.30.2/asio/detail/chrono_time_traits.hpp, строка 127 · function

```
asio::detail::chrono_time_traits::posix_time_duration::posix_time_duration(const duration_type & d)
```

AST · строки 127–130

```
128 Инициализирует — : d_(d)
129 Пустое тело функции.
```

<a id="sym-2073502"></a>

## asio::detail::chrono_time_traits::posix_time_duration::ticks

Source/ThirdParty/asio/1.30.2/asio/detail/chrono_time_traits.hpp, строка 132 · function

```
int64_t asio::detail::chrono_time_traits::posix_time_duration::ticks() const
```

Возвращает результат d_.count без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает d_.count()
```

<a id="sym-2073503"></a>

## asio::detail::chrono_time_traits::posix_time_duration::total_seconds

Source/ThirdParty/asio/1.30.2/asio/detail/chrono_time_traits.hpp, строка 137 · function

```
int64_t asio::detail::chrono_time_traits::posix_time_duration::total_seconds() const
```

AST · строки 137–140

```
139 Возвращает duration_cast<1, 1>()
```

<a id="sym-2073504"></a>

## asio::detail::chrono_time_traits::posix_time_duration::total_milliseconds

Source/ThirdParty/asio/1.30.2/asio/detail/chrono_time_traits.hpp, строка 142 · function

```
int64_t asio::detail::chrono_time_traits::posix_time_duration::total_milliseconds() const
```

AST · строки 142–145

```
144 Возвращает duration_cast<1, 1000>()
```

<a id="sym-2073505"></a>

## asio::detail::chrono_time_traits::posix_time_duration::total_microseconds

Source/ThirdParty/asio/1.30.2/asio/detail/chrono_time_traits.hpp, строка 147 · function

```
int64_t asio::detail::chrono_time_traits::posix_time_duration::total_microseconds() const
```

AST · строки 147–150

```
149 Возвращает duration_cast<1, 1000000>()
```

<a id="sym-2073506"></a>

## asio::detail::chrono_time_traits::posix_time_duration::duration_cast

Source/ThirdParty/asio/1.30.2/asio/detail/chrono_time_traits.hpp, строка 154 · function

```
int64_t asio::detail::chrono_time_traits::posix_time_duration::duration_cast() const
```

AST · строки 154–173

```
156 Объявляет — const int64_t num1 = period_type::num / gcd<period_type::num, Num>::value;
157 Объявляет — const int64_t num2 = Num / gcd<period_type::num, Num>::value;
159 Объявляет — const int64_t den1 = period_type::den / gcd<period_type::den, Den>::value;
160 Объявляет — const int64_t den2 = Den / gcd<period_type::den, Den>::value;
162 Объявляет — const int64_t num = num1 * den2;
163 Объявляет — const int64_t den = num2 * den1;
165 Если (num == 1 && den == 1)
166   Возвращает ticks()
167 Иначе
167   Если (num != 1 && den == 1)
168     Возвращает ticks() * num
169   Иначе
169     Если (num == 1 && period_type::den != 1)
170       Возвращает ticks() / den
171     Иначе
172       Возвращает ticks() * num / den
```

<a id="sym-2073507"></a>

## asio::detail::chrono_time_traits::to_posix_duration

Source/ThirdParty/asio/1.30.2/asio/detail/chrono_time_traits.hpp, строка 179 · function

```
posix_time_duration asio::detail::chrono_time_traits::to_posix_duration(const duration_type & d)
```

AST · строки 179–182

```
181 Возвращает posix_time_duration(WaitTraits::to_wait_duration(d))
```

<a id="sym-2073508"></a>

## asio::detail::completion_handler::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/completion_handler.hpp, строка 34 · prototype

```
asio::detail::completion_handler::ASIO_DEFINE_HANDLER_PTR(completion_handler)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2073509"></a>

## asio::detail::completion_handler::completion_handler

Source/ThirdParty/asio/1.30.2/asio/detail/completion_handler.hpp, строка 36 · function

```
asio::detail::completion_handler::completion_handler(Handler & h,const IoExecutor & io_ex)
```

AST · строки 36–41

```
37 Инициализирует — : operation(&completion_handler::do_complete), handler_(static_cast<Handler&&>(h)), work_(handler_, io_ex)
40 Пустое тело функции.
```

<a id="sym-2073510"></a>

## asio::detail::completion_handler::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/completion_handler.hpp, строка 43 · function

```
void asio::detail::completion_handler::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST с фрагментами · строки 43–76

```
48 Объявляет — completion_handler* h(static_cast<completion_handler*>(base));
49 Объявляет — ptr p = { asio::detail::addressof(h->handler_), h, h };
51 Вызывает ASIO_HANDLER_COMPLETION((*h))
54 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( h->work_));
64 Объявляет — Handler handler(static_cast<Handler&&>(h->handler_));
65 Записывает в p.h значение asio::detail::addressof(handler)
66 Вызывает p.reset()
69 Если (owner)
71   Объявляет — fenced_block b(fenced_block::half);
72   Вызывает ASIO_HANDLER_INVOCATION_BEGIN(())
73   Вызывает w.complete(handler, handler)
74   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2073511"></a>

## asio::detail::composed_work_guard::composed_work_guard

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 39 · function

```
asio::detail::composed_work_guard::composed_work_guard(const Executor & ex)
```

AST · строки 39–42

```
40 Инициализирует — : executor_(asio::prefer(ex, execution::outstanding_work.tracked))
41 Пустое тело функции.
```

<a id="sym-2073512"></a>

## asio::detail::composed_work_guard::reset

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 44 · function

```
void asio::detail::composed_work_guard::reset()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-2073513"></a>

## asio::detail::composed_work_guard::get_executor

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 48 · function

```
executor_type asio::detail::composed_work_guard::get_executor() const
```

AST · строки 48–51

```
50 Возвращает executor_
```

<a id="sym-2073514"></a>

## asio::detail::composed_work_guard::composed_work_guard

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 63 · function

```
asio::detail::composed_work_guard::composed_work_guard(const system_executor &)
```

AST · строки 63–65

```
64 Пустое тело функции.
```

<a id="sym-2073515"></a>

## asio::detail::composed_work_guard::reset

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 67 · function

```
void asio::detail::composed_work_guard::reset()
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-2073516"></a>

## asio::detail::composed_work_guard::get_executor

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 71 · function

```
executor_type asio::detail::composed_work_guard::get_executor() const
```

Возвращает результат system_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает system_executor()
```

<a id="sym-2073517"></a>

## asio::detail::composed_work_guard::composed_work_guard

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 86 · function

```
asio::detail::composed_work_guard::composed_work_guard(const Executor & ex)
```

AST · строки 86–89

```
87 Инициализирует — : executor_work_guard<Executor>(ex)
88 Пустое тело функции.
```

<a id="sym-2073518"></a>

## asio::detail::composed_io_executors::composed_io_executors

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 100 · function

```
asio::detail::composed_io_executors::composed_io_executors()
```

AST · строки 100–103

```
101 Инициализирует — : head_(system_executor())
102 Пустое тело функции.
```

<a id="sym-2073519"></a>

## asio::detail::make_composed_io_executors

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 109 · function

```
composed_io_executors<void ()> asio::detail::make_composed_io_executors()
```

AST · строки 109–112

```
111 Возвращает composed_io_executors<void()>()
```

<a id="sym-2073520"></a>

## asio::detail::composed_io_executors::composed_io_executors

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 117 · function

```
asio::detail::composed_io_executors::composed_io_executors(const Head & ex)
```

AST · строки 117–120

```
118 Инициализирует — : head_(ex)
119 Пустое тело функции.
```

<a id="sym-2073521"></a>

## asio::detail::make_composed_io_executors

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 128 · function

```
composed_io_executors<void (Head)> asio::detail::make_composed_io_executors(const Head & head)
```

AST · строки 128–131

```
130 Возвращает composed_io_executors<void(Head)>(head)
```

<a id="sym-2073522"></a>

## asio::detail::composed_io_executors::composed_io_executors

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 136 · function

```
asio::detail::composed_io_executors::composed_io_executors(const Head & head,const Tail &...tail)
```

AST · строки 136–141

```
138 Инициализирует — : head_(head), tail_(tail...)
140 Пустое тело функции.
```

<a id="sym-2073523"></a>

## asio::detail::composed_io_executors::reset

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 143 · function

```
void asio::detail::composed_io_executors::reset()
```

AST · строки 143–147

```
145 Вызывает head_.reset()
146 Вызывает tail_.reset()
```

<a id="sym-2073524"></a>

## asio::detail::make_composed_io_executors

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 156 · function

```
composed_io_executors<void (Head,Tail...)> asio::detail::make_composed_io_executors(const Head & head,const Tail &...tail)
```

AST · строки 156–159

```
158 Возвращает composed_io_executors<void(Head, Tail...)>(head, tail...)
```

<a id="sym-2073525"></a>

## asio::detail::composed_work::composed_work

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 169 · function

```
asio::detail::composed_work::composed_work(const executors_type &)
```

AST · строки 169–172

```
170 Инициализирует — : head_(system_executor())
171 Пустое тело функции.
```

<a id="sym-2073526"></a>

## asio::detail::composed_work::reset

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 174 · function

```
void asio::detail::composed_work::reset()
```

Передаёт управление head_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает head_.reset()
```

<a id="sym-2073527"></a>

## asio::detail::composed_work::composed_work

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 188 · function

```
asio::detail::composed_work::composed_work(const executors_type & ex)
```

AST · строки 188–191

```
189 Инициализирует — : head_(ex.head_)
190 Пустое тело функции.
```

<a id="sym-2073528"></a>

## asio::detail::composed_work::reset

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 193 · function

```
void asio::detail::composed_work::reset()
```

Передаёт управление head_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 193–196

```
195 Вызывает head_.reset()
```

<a id="sym-2073529"></a>

## asio::detail::composed_work::composed_work

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 207 · function

```
asio::detail::composed_work::composed_work(const executors_type & ex)
```

AST · строки 207–211

```
208 Инициализирует — : head_(ex.head_), tail_(ex.tail_)
210 Пустое тело функции.
```

<a id="sym-2073530"></a>

## asio::detail::composed_work::reset

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 213 · function

```
void asio::detail::composed_work::reset()
```

AST · строки 213–217

```
215 Вызывает head_.reset()
216 Вызывает tail_.reset()
```

<a id="sym-2073531"></a>

## asio::detail::get_composed_io_executor

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 226 · function

```
IoObject::executor_type asio::detail::get_composed_io_executor(IoObject & io_object,enable_if_t<!is_executor<IoObject>::value> * =0,enable_if_t<!execution::is_executor<IoObject>::value> * =0)
```

Возвращает результат io_object.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–235

```
234 Возвращает io_object.get_executor()
```

<a id="sym-2073532"></a>

## asio::detail::get_composed_io_executor

Source/ThirdParty/asio/1.30.2/asio/detail/composed_work.hpp, строка 238 · function

```
const Executor & asio::detail::get_composed_io_executor(const Executor & ex,enable_if_t<is_executor<Executor>::value||execution::is_executor<Executor>::value> * =0)
```

Границы Ctags · строки 238–245

```
244 Возвращает ex
```

<a id="sym-2073533"></a>

## asio::detail::conditionally_enabled_event::conditionally_enabled_event

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_event.hpp, строка 36 · function

```
asio::detail::conditionally_enabled_event::conditionally_enabled_event()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-2073534"></a>

## asio::detail::conditionally_enabled_event::~conditionally_enabled_event

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_event.hpp, строка 41 · function

```
asio::detail::conditionally_enabled_event::~conditionally_enabled_event()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-2073535"></a>

## asio::detail::conditionally_enabled_event::signal

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_event.hpp, строка 46 · function

```
void asio::detail::conditionally_enabled_event::signal(conditionally_enabled_mutex::scoped_lock & lock)
```

AST · строки 46–50

```
48 Если (lock.mutex_.enabled_)
49   Вызывает event_.signal(lock)
```

<a id="sym-2073536"></a>

## asio::detail::conditionally_enabled_event::signal_all

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_event.hpp, строка 53 · function

```
void asio::detail::conditionally_enabled_event::signal_all(conditionally_enabled_mutex::scoped_lock & lock)
```

AST · строки 53–57

```
55 Если (lock.mutex_.enabled_)
56   Вызывает event_.signal_all(lock)
```

<a id="sym-2073537"></a>

## asio::detail::conditionally_enabled_event::unlock_and_signal_one

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_event.hpp, строка 60 · function

```
void asio::detail::conditionally_enabled_event::unlock_and_signal_one(conditionally_enabled_mutex::scoped_lock & lock)
```

AST · строки 60–65

```
63 Если (lock.mutex_.enabled_)
64   Вызывает event_.unlock_and_signal_one(lock)
```

<a id="sym-2073538"></a>

## asio::detail::conditionally_enabled_event::unlock_and_signal_one_for_destruction

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_event.hpp, строка 68 · function

```
void asio::detail::conditionally_enabled_event::unlock_and_signal_one_for_destruction(conditionally_enabled_mutex::scoped_lock & lock)
```

AST · строки 68–73

```
71 Если (lock.mutex_.enabled_)
72   Вызывает event_.unlock_and_signal_one(lock)
```

<a id="sym-2073539"></a>

## asio::detail::conditionally_enabled_event::maybe_unlock_and_signal_one

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_event.hpp, строка 76 · function

```
bool asio::detail::conditionally_enabled_event::maybe_unlock_and_signal_one(conditionally_enabled_mutex::scoped_lock & lock)
```

AST · строки 76–83

```
79 Если (lock.mutex_.enabled_)
80   Возвращает event_.maybe_unlock_and_signal_one(lock)
81 Иначе
82   Возвращает false
```

<a id="sym-2073540"></a>

## asio::detail::conditionally_enabled_event::clear

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_event.hpp, строка 86 · function

```
void asio::detail::conditionally_enabled_event::clear(conditionally_enabled_mutex::scoped_lock & lock)
```

AST · строки 86–90

```
88 Если (lock.mutex_.enabled_)
89   Вызывает event_.clear(lock)
```

<a id="sym-2073541"></a>

## asio::detail::conditionally_enabled_event::wait

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_event.hpp, строка 93 · function

```
void asio::detail::conditionally_enabled_event::wait(conditionally_enabled_mutex::scoped_lock & lock)
```

AST · строки 93–99

```
95 Если (lock.mutex_.enabled_)
96   Вызывает event_.wait(lock)
97 Иначе
98   Вызывает null_event().wait(lock)
```

<a id="sym-2073542"></a>

## asio::detail::conditionally_enabled_event::wait_for_usec

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_event.hpp, строка 102 · function

```
bool asio::detail::conditionally_enabled_event::wait_for_usec(conditionally_enabled_mutex::scoped_lock & lock,long usec)
```

AST · строки 102–109

```
105 Если (lock.mutex_.enabled_)
106   Возвращает event_.wait_for_usec(lock, usec)
107 Иначе
108   Возвращает null_event().wait_for_usec(lock, usec)
```

<a id="sym-2073543"></a>

## asio::detail::conditionally_enabled_mutex::scoped_lock::scoped_lock

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_mutex.hpp, строка 42 · function

```
asio::detail::conditionally_enabled_mutex::scoped_lock::scoped_lock(conditionally_enabled_mutex & m,adopt_lock_t)
```

AST · строки 42–46

```
43 Инициализирует — : mutex_(m), locked_(m.enabled_)
45 Пустое тело функции.
```

<a id="sym-2073544"></a>

## asio::detail::conditionally_enabled_mutex::scoped_lock::scoped_lock

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_mutex.hpp, строка 49 · function

```
asio::detail::conditionally_enabled_mutex::scoped_lock::scoped_lock(conditionally_enabled_mutex & m)
```

AST · строки 49–59

```
50 Инициализирует — : mutex_(m)
52 Если (m.enabled_)
54   Вызывает mutex_.mutex_.lock()
55   Записывает в locked_ значение true
57 Иначе
58   Записывает в locked_ значение false
```

<a id="sym-2073545"></a>

## asio::detail::conditionally_enabled_mutex::scoped_lock::~scoped_lock

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_mutex.hpp, строка 62 · function

```
asio::detail::conditionally_enabled_mutex::scoped_lock::~scoped_lock()
```

AST · строки 62–66

```
64 Если (locked_)
65   Вызывает mutex_.mutex_.unlock()
```

<a id="sym-2073546"></a>

## asio::detail::conditionally_enabled_mutex::scoped_lock::lock

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_mutex.hpp, строка 69 · function

```
void asio::detail::conditionally_enabled_mutex::scoped_lock::lock()
```

AST · строки 69–76

```
71 Если (mutex_.enabled_ && !locked_)
73   Вызывает mutex_.mutex_.lock()
74   Записывает в locked_ значение true
```

<a id="sym-2073547"></a>

## asio::detail::conditionally_enabled_mutex::scoped_lock::unlock

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_mutex.hpp, строка 79 · function

```
void asio::detail::conditionally_enabled_mutex::scoped_lock::unlock()
```

AST · строки 79–86

```
81 Если (locked_)
83   Вызывает mutex_.unlock()
84   Записывает в locked_ значение false
```

<a id="sym-2073548"></a>

## asio::detail::conditionally_enabled_mutex::scoped_lock::locked

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_mutex.hpp, строка 89 · function

```
bool asio::detail::conditionally_enabled_mutex::scoped_lock::locked() const
```

AST · строки 89–92

```
91 Возвращает locked_
```

<a id="sym-2073549"></a>

## asio::detail::conditionally_enabled_mutex::scoped_lock::mutex

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_mutex.hpp, строка 95 · function

```
asio::detail::mutex & asio::detail::conditionally_enabled_mutex::scoped_lock::mutex()
```

Границы Ctags · строки 95–98

```
97 Возвращает mutex_.mutex_
```

<a id="sym-2073550"></a>

## asio::detail::conditionally_enabled_mutex::conditionally_enabled_mutex

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_mutex.hpp, строка 107 · function

```
asio::detail::conditionally_enabled_mutex::conditionally_enabled_mutex(bool enabled)
```

AST · строки 107–110

```
108 Инициализирует — : enabled_(enabled)
109 Пустое тело функции.
```

<a id="sym-2073551"></a>

## asio::detail::conditionally_enabled_mutex::~conditionally_enabled_mutex

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_mutex.hpp, строка 113 · function

```
asio::detail::conditionally_enabled_mutex::~conditionally_enabled_mutex()
```

AST · строки 113–115

```
114 Пустое тело функции.
```

<a id="sym-2073552"></a>

## asio::detail::conditionally_enabled_mutex::enabled

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_mutex.hpp, строка 118 · function

```
bool asio::detail::conditionally_enabled_mutex::enabled() const
```

AST · строки 118–121

```
120 Возвращает enabled_
```

<a id="sym-2073553"></a>

## asio::detail::conditionally_enabled_mutex::lock

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_mutex.hpp, строка 124 · function

```
void asio::detail::conditionally_enabled_mutex::lock()
```

AST · строки 124–128

```
126 Если (enabled_)
127   Вызывает mutex_.lock()
```

<a id="sym-2073554"></a>

## asio::detail::conditionally_enabled_mutex::unlock

Source/ThirdParty/asio/1.30.2/asio/detail/conditionally_enabled_mutex.hpp, строка 131 · function

```
void asio::detail::conditionally_enabled_mutex::unlock()
```

AST · строки 131–135

```
133 Если (enabled_)
134   Вызывает mutex_.unlock()
```

<a id="sym-2073555"></a>

## asio::detail::prepared_buffers::prepared_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 58 · function

```
asio::detail::prepared_buffers::prepared_buffers()
```

AST · строки 58–58

```
58 Инициализирует — : count(0)
58 Пустое тело функции.
```

<a id="sym-2073556"></a>

## asio::detail::prepared_buffers::begin

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 59 · function

```
const_iterator asio::detail::prepared_buffers::begin() const
```

AST · строки 59–59

```
59 Возвращает elems
```

<a id="sym-2073557"></a>

## asio::detail::prepared_buffers::end

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 60 · function

```
const_iterator asio::detail::prepared_buffers::end() const
```

AST · строки 60–60

```
60 Возвращает elems + count
```

<a id="sym-2073558"></a>

## asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 75 · function

```
asio::detail::consuming_buffers::consuming_buffers(const Buffers & buffers)
```

AST · строки 75–83

```
76 Инициализирует — : buffers_(buffers), total_consumed_(0), next_elem_(0), next_elem_offset_(0)
81 Объявляет — using asio::buffer_size;
82 Записывает в total_size_ значение buffer_size(buffers)
```

<a id="sym-2073559"></a>

## asio::detail::consuming_buffers::empty

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 86 · function

```
bool asio::detail::consuming_buffers::empty() const
```

Результат определяет оператор >= для левого операнда total_consumed_ и правого операнда total_size_.

AST · строки 86–89

```
88 Возвращает total_consumed_ >= total_size_
```

<a id="sym-2073560"></a>

## asio::detail::consuming_buffers::prepare

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 92 · function

```
prepared_buffers_type asio::detail::consuming_buffers::prepare(std::size_t max_size)
```

AST · строки 92–113

```
94 Объявляет — prepared_buffers_type result;
96 Объявляет — Buffer_Iterator next = asio::buffer_sequence_begin(buffers_);
97 Объявляет — Buffer_Iterator end = asio::buffer_sequence_end(buffers_);
99 Вызывает std::advance(next, next_elem_)
100 Объявляет — std::size_t elem_offset = next_elem_offset_;
101 Цикл с условием — while (next != end && max_size > 0 && (result.count) < result.max_buffers)
103   Объявляет — Buffer next_buf = Buffer(*next) + elem_offset;
104   Записывает в result.elems[result.count] значение asio::buffer(next_buf, max_size)
105   Обновляет max_size операцией -= с result.elems[result.count].size()
106   Записывает в elem_offset значение 0
107   Если (result.elems[result.count].size() > 0)
108     Операция — ++result.count
109   Операция — ++next
112 Возвращает result
```

<a id="sym-2073561"></a>

## asio::detail::consuming_buffers::consume

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 116 · function

```
void asio::detail::consuming_buffers::consume(std::size_t size)
```

AST · строки 116–140

```
118 Обновляет total_consumed_ операцией += с size
120 Объявляет — Buffer_Iterator next = asio::buffer_sequence_begin(buffers_);
121 Объявляет — Buffer_Iterator end = asio::buffer_sequence_end(buffers_);
123 Вызывает std::advance(next, next_elem_)
124 Цикл с условием — while (next != end && size > 0)
126   Объявляет — Buffer next_buf = Buffer(*next) + next_elem_offset_;
127   Если (size < next_buf.size())
129     Обновляет next_elem_offset_ операцией += с size
130     Записывает в size значение 0
132   Иначе
134     Обновляет size операцией -= с next_buf.size()
135     Записывает в next_elem_offset_ значение 0
136     Операция — ++next_elem_
137     Операция — ++next
```

<a id="sym-2073562"></a>

## asio::detail::consuming_buffers::total_consumed

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 143 · function

```
std::size_t asio::detail::consuming_buffers::total_consumed() const
```

AST · строки 143–146

```
145 Возвращает total_consumed_
```

<a id="sym-2073563"></a>

## asio::detail::consuming_single_buffer::consuming_single_buffer

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 163 · function

```
asio::detail::consuming_single_buffer::consuming_single_buffer(const Buffer1 & buffer)
```

AST · строки 163–167

```
164 Инициализирует — : buffer_(buffer), total_consumed_(0)
166 Пустое тело функции.
```

<a id="sym-2073564"></a>

## asio::detail::consuming_single_buffer::empty

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 170 · function

```
bool asio::detail::consuming_single_buffer::empty() const
```

AST · строки 170–173

```
172 Возвращает total_consumed_ >= buffer_.size()
```

<a id="sym-2073565"></a>

## asio::detail::consuming_single_buffer::prepare

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 176 · function

```
Buffer asio::detail::consuming_single_buffer::prepare(std::size_t max_size)
```

Возвращает результат asio::buffer с аргументами buffer_ + total_consumed_, max_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает asio::buffer(buffer_ + total_consumed_, max_size)
```

<a id="sym-2073566"></a>

## asio::detail::consuming_single_buffer::consume

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 182 · function

```
void asio::detail::consuming_single_buffer::consume(std::size_t size)
```

AST · строки 182–185

```
184 Обновляет total_consumed_ операцией += с size
```

<a id="sym-2073567"></a>

## asio::detail::consuming_single_buffer::total_consumed

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 188 · function

```
std::size_t asio::detail::consuming_single_buffer::total_consumed() const
```

AST · строки 188–191

```
190 Возвращает total_consumed_
```

<a id="sym-2073568"></a>

## asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 203 · function

```
asio::detail::consuming_buffers::consuming_buffers(const mutable_buffer & buffer)
```

AST · строки 203–206

```
204 Инициализирует — : consuming_single_buffer<ASIO_MUTABLE_BUFFER>(buffer)
205 Пустое тело функции.
```

<a id="sym-2073569"></a>

## asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 214 · function

```
asio::detail::consuming_buffers::consuming_buffers(const mutable_buffer & buffer)
```

AST · строки 214–217

```
215 Инициализирует — : consuming_single_buffer<ASIO_CONST_BUFFER>(buffer)
216 Пустое тело функции.
```

<a id="sym-2073570"></a>

## asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 225 · function

```
asio::detail::consuming_buffers::consuming_buffers(const const_buffer & buffer)
```

AST · строки 225–228

```
226 Инициализирует — : consuming_single_buffer<ASIO_CONST_BUFFER>(buffer)
227 Пустое тело функции.
```

<a id="sym-2073571"></a>

## asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 239 · function

```
asio::detail::consuming_buffers::consuming_buffers(const mutable_buffers_1 & buffer)
```

AST · строки 239–242

```
240 Инициализирует — : consuming_single_buffer<ASIO_MUTABLE_BUFFER>(buffer)
241 Пустое тело функции.
```

<a id="sym-2073572"></a>

## asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 250 · function

```
asio::detail::consuming_buffers::consuming_buffers(const mutable_buffers_1 & buffer)
```

AST · строки 250–253

```
251 Инициализирует — : consuming_single_buffer<ASIO_CONST_BUFFER>(buffer)
252 Пустое тело функции.
```

<a id="sym-2073573"></a>

## asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 261 · function

```
asio::detail::consuming_buffers::consuming_buffers(const const_buffers_1 & buffer)
```

AST · строки 261–264

```
262 Инициализирует — : consuming_single_buffer<ASIO_CONST_BUFFER>(buffer)
263 Пустое тело функции.
```

<a id="sym-2073574"></a>

## asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 275 · function

```
asio::detail::consuming_buffers::consuming_buffers(const mutable_registered_buffer & buffer)
```

AST · строки 275–278

```
276 Инициализирует — : consuming_single_buffer<mutable_registered_buffer>(buffer)
277 Пустое тело функции.
```

<a id="sym-2073575"></a>

## asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 287 · function

```
asio::detail::consuming_buffers::consuming_buffers(const mutable_registered_buffer & buffer)
```

AST · строки 287–290

```
288 Инициализирует — : consuming_single_buffer<mutable_registered_buffer>(buffer)
289 Пустое тело функции.
```

<a id="sym-2073576"></a>

## asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 299 · function

```
asio::detail::consuming_buffers::consuming_buffers(const const_registered_buffer & buffer)
```

AST · строки 299–302

```
300 Инициализирует — : consuming_single_buffer<const_registered_buffer>(buffer)
301 Пустое тело функции.
```

<a id="sym-2073577"></a>

## asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 311 · function

```
asio::detail::consuming_buffers::consuming_buffers(const boost::array<Elem,2> & buffers)
```

AST · строки 311–315

```
312 Инициализирует — : buffers_(buffers), total_consumed_(0)
314 Пустое тело функции.
```

<a id="sym-2073578"></a>

## asio::detail::consuming_buffers::empty

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 318 · function

```
bool asio::detail::consuming_buffers::empty() const
```

AST · строки 318–322

```
320 Возвращает total_consumed_ >= Buffer(buffers_[0]).size() + Buffer(buffers_[1]).size()
```

<a id="sym-2073579"></a>

## asio::detail::consuming_buffers::prepare

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 325 · function

```
boost::array<Buffer,2> asio::detail::consuming_buffers::prepare(std::size_t max_size)
```

AST · строки 325–336

```
327 Объявляет — boost::array<Buffer, 2> result = {{ Buffer(buffers_[0]), Buffer(buffers_[1]) }};
329 Объявляет — std::size_t buffer0_size = result[0].size();
330 Записывает в result[0] значение asio::buffer(result[0] + total_consumed_, max_size)
331 Записывает в result[1] значение asio::buffer( result[1] + (total_consumed_ < buffer0_size ? 0 : total_consumed_ - buffer0_size), max_size - result[0].size())
335 Возвращает result
```

<a id="sym-2073580"></a>

## asio::detail::consuming_buffers::consume

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 339 · function

```
void asio::detail::consuming_buffers::consume(std::size_t size)
```

AST · строки 339–342

```
341 Обновляет total_consumed_ операцией += с size
```

<a id="sym-2073581"></a>

## asio::detail::consuming_buffers::total_consumed

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 345 · function

```
std::size_t asio::detail::consuming_buffers::total_consumed() const
```

AST · строки 345–348

```
347 Возвращает total_consumed_
```

<a id="sym-2073582"></a>

## asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 361 · function

```
asio::detail::consuming_buffers::consuming_buffers(const std::array<Elem,2> & buffers)
```

AST · строки 361–365

```
362 Инициализирует — : buffers_(buffers), total_consumed_(0)
364 Пустое тело функции.
```

<a id="sym-2073583"></a>

## asio::detail::consuming_buffers::empty

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 368 · function

```
bool asio::detail::consuming_buffers::empty() const
```

AST · строки 368–372

```
370 Возвращает total_consumed_ >= Buffer(buffers_[0]).size() + Buffer(buffers_[1]).size()
```

<a id="sym-2073584"></a>

## asio::detail::consuming_buffers::prepare

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 375 · function

```
std::array<Buffer,2> asio::detail::consuming_buffers::prepare(std::size_t max_size)
```

AST · строки 375–386

```
377 Объявляет — std::array<Buffer, 2> result = {{ Buffer(buffers_[0]), Buffer(buffers_[1]) }};
379 Объявляет — std::size_t buffer0_size = result[0].size();
380 Записывает в result[0] значение asio::buffer(result[0] + total_consumed_, max_size)
381 Записывает в result[1] значение asio::buffer( result[1] + (total_consumed_ < buffer0_size ? 0 : total_consumed_ - buffer0_size), max_size - result[0].size())
385 Возвращает result
```

<a id="sym-2073585"></a>

## asio::detail::consuming_buffers::consume

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 389 · function

```
void asio::detail::consuming_buffers::consume(std::size_t size)
```

AST · строки 389–392

```
391 Обновляет total_consumed_ операцией += с size
```

<a id="sym-2073586"></a>

## asio::detail::consuming_buffers::total_consumed

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 395 · function

```
std::size_t asio::detail::consuming_buffers::total_consumed() const
```

AST · строки 395–398

```
397 Возвращает total_consumed_
```

<a id="sym-2073587"></a>

## asio::detail::consuming_buffers::consuming_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 412 · function

```
asio::detail::consuming_buffers::consuming_buffers(const null_buffers &)
```

AST · строки 412–415

```
413 Пустое тело функции.
```

<a id="sym-2073588"></a>

## asio::detail::consuming_buffers::empty

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 417 · function

```
bool asio::detail::consuming_buffers::empty()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 417–420

```
419 Возвращает false
```

<a id="sym-2073589"></a>

## asio::detail::consuming_buffers::prepare

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 422 · function

```
null_buffers asio::detail::consuming_buffers::prepare(std::size_t)
```

Возвращает результат null_buffers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает null_buffers()
```

<a id="sym-2073590"></a>

## asio::detail::consuming_buffers::consume

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 427 · function

```
void asio::detail::consuming_buffers::consume(std::size_t)
```

AST · строки 427–430

```
428 Пустое тело функции.
```

<a id="sym-2073591"></a>

## asio::detail::consuming_buffers::total_consumed

Source/ThirdParty/asio/1.30.2/asio/detail/consuming_buffers.hpp, строка 432 · function

```
std::size_t asio::detail::consuming_buffers::total_consumed() const
```

AST · строки 432–435

```
434 Возвращает 0
```

<a id="sym-2073592"></a>

## asio::detail::deadline_timer_service::deadline_timer_service

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 68 · function

```
asio::detail::deadline_timer_service::deadline_timer_service(execution_context & context)
```

AST · строки 68–75

```
69 Инициализирует — : execution_context_service_base< deadline_timer_service<Time_Traits>>(context), scheduler_(asio::use_service<timer_scheduler>(context))
73 Вызывает scheduler_.init_task()
74 Вызывает scheduler_.add_timer_queue(timer_queue_)
```

<a id="sym-2073593"></a>

## asio::detail::deadline_timer_service::~deadline_timer_service

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 78 · function

```
asio::detail::deadline_timer_service::~deadline_timer_service()
```

Передаёт управление scheduler_.remove_timer_queue с аргументами timer_queue_. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает scheduler_.remove_timer_queue(timer_queue_)
```

<a id="sym-2073594"></a>

## asio::detail::deadline_timer_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 84 · function

```
void asio::detail::deadline_timer_service::shutdown()
```

AST · строки 84–86

```
85 Пустое тело функции.
```

<a id="sym-2073595"></a>

## asio::detail::deadline_timer_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 89 · function

```
void asio::detail::deadline_timer_service::construct(implementation_type & impl)
```

AST · строки 89–93

```
91 Записывает в impl.expiry значение time_type()
92 Записывает в impl.might_have_pending_waits значение false
```

<a id="sym-2073596"></a>

## asio::detail::deadline_timer_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 96 · function

```
void asio::detail::deadline_timer_service::destroy(implementation_type & impl)
```

AST · строки 96–100

```
98 Объявляет — asio::error_code ec;
99 Вызывает cancel(impl, ec)
```

<a id="sym-2073597"></a>

## asio::detail::deadline_timer_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 103 · function

```
void asio::detail::deadline_timer_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

AST · строки 103–113

```
106 Вызывает scheduler_.move_timer(timer_queue_, impl.timer_data, other_impl.timer_data)
108 Записывает в impl.expiry значение other_impl.expiry
109 Записывает в other_impl.expiry значение time_type()
111 Записывает в impl.might_have_pending_waits значение other_impl.might_have_pending_waits
112 Записывает в other_impl.might_have_pending_waits значение false
```

<a id="sym-2073598"></a>

## asio::detail::deadline_timer_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 116 · function

```
void asio::detail::deadline_timer_service::move_assign(implementation_type & impl,deadline_timer_service & other_service,implementation_type & other_impl)
```

AST · строки 116–132

```
120 Если (this != &other_service)
121   Если (impl.might_have_pending_waits)
122     Вызывает scheduler_.cancel_timer(timer_queue_, impl.timer_data)
124 Вызывает other_service.scheduler_.move_timer(other_service.timer_queue_, impl.timer_data, other_impl.timer_data)
127 Записывает в impl.expiry значение other_impl.expiry
128 Записывает в other_impl.expiry значение time_type()
130 Записывает в impl.might_have_pending_waits значение other_impl.might_have_pending_waits
131 Записывает в other_impl.might_have_pending_waits значение false
```

<a id="sym-2073599"></a>

## asio::detail::deadline_timer_service::converting_move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 135 · function

```
void asio::detail::deadline_timer_service::converting_move_construct(implementation_type & impl,deadline_timer_service &,implementation_type & other_impl)
```

Передаёт управление move_construct с аргументами impl, other_impl. Сам вызов записан как отдельная инструкция.

AST · строки 135–139

```
138 Вызывает move_construct(impl, other_impl)
```

<a id="sym-2073600"></a>

## asio::detail::deadline_timer_service::converting_move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 142 · function

```
void asio::detail::deadline_timer_service::converting_move_assign(implementation_type & impl,deadline_timer_service & other_service,implementation_type & other_impl)
```

Передаёт управление move_assign с аргументами impl, other_service, other_impl. Сам вызов записан как отдельная инструкция.

AST · строки 142–147

```
146 Вызывает move_assign(impl, other_service, other_impl)
```

<a id="sym-2073601"></a>

## asio::detail::deadline_timer_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 150 · function

```
std::size_t asio::detail::deadline_timer_service::cancel(implementation_type & impl,asio::error_code & ec)
```

AST · строки 150–165

```
152 Если (!impl.might_have_pending_waits)
154   Записывает в ec значение asio::error_code()
155   Возвращает 0
158 Вызывает ASIO_HANDLER_OPERATION((scheduler_.context(), "deadline_timer", &impl, 0, "cancel"))
161 Объявляет — std::size_t count = scheduler_.cancel_timer(timer_queue_, impl.timer_data);
162 Записывает в impl.might_have_pending_waits значение false
163 Записывает в ec значение asio::error_code()
164 Возвращает count
```

<a id="sym-2073602"></a>

## asio::detail::deadline_timer_service::cancel_one

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 168 · function

```
std::size_t asio::detail::deadline_timer_service::cancel_one(implementation_type & impl,asio::error_code & ec)
```

AST · строки 168–186

```
171 Если (!impl.might_have_pending_waits)
173   Записывает в ec значение asio::error_code()
174   Возвращает 0
177 Вызывает ASIO_HANDLER_OPERATION((scheduler_.context(), "deadline_timer", &impl, 0, "cancel_one"))
180 Объявляет — std::size_t count = scheduler_.cancel_timer( timer_queue_, impl.timer_data, 1);
182 Если (count == 0)
183   Записывает в impl.might_have_pending_waits значение false
184 Записывает в ec значение asio::error_code()
185 Возвращает count
```

<a id="sym-2073603"></a>

## asio::detail::deadline_timer_service::expiry

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 189 · function

```
time_type asio::detail::deadline_timer_service::expiry(const implementation_type & impl) const
```

AST · строки 189–192

```
191 Возвращает impl.expiry
```

<a id="sym-2073604"></a>

## asio::detail::deadline_timer_service::expires_at

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 195 · function

```
time_type asio::detail::deadline_timer_service::expires_at(const implementation_type & impl) const
```

AST · строки 195–198

```
197 Возвращает impl.expiry
```

<a id="sym-2073605"></a>

## asio::detail::deadline_timer_service::expires_from_now

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 201 · function

```
duration_type asio::detail::deadline_timer_service::expires_from_now(const implementation_type & impl) const
```

AST · строки 201–204

```
203 Возвращает Time_Traits::subtract(this->expiry(impl), Time_Traits::now())
```

<a id="sym-2073606"></a>

## asio::detail::deadline_timer_service::expires_at

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 207 · function

```
std::size_t asio::detail::deadline_timer_service::expires_at(implementation_type & impl,const time_type & expiry_time,asio::error_code & ec)
```

AST · строки 207–214

```
210 Объявляет — std::size_t count = cancel(impl, ec);
211 Записывает в impl.expiry значение expiry_time
212 Записывает в ec значение asio::error_code()
213 Возвращает count
```

<a id="sym-2073607"></a>

## asio::detail::deadline_timer_service::expires_after

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 217 · function

```
std::size_t asio::detail::deadline_timer_service::expires_after(implementation_type & impl,const duration_type & expiry_time,asio::error_code & ec)
```

AST · строки 217–222

```
220 Возвращает expires_at(impl, Time_Traits::add(Time_Traits::now(), expiry_time), ec)
```

<a id="sym-2073608"></a>

## asio::detail::deadline_timer_service::expires_from_now

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 225 · function

```
std::size_t asio::detail::deadline_timer_service::expires_from_now(implementation_type & impl,const duration_type & expiry_time,asio::error_code & ec)
```

AST · строки 225–230

```
228 Возвращает expires_at(impl, Time_Traits::add(Time_Traits::now(), expiry_time), ec)
```

<a id="sym-2073609"></a>

## asio::detail::deadline_timer_service::wait

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 233 · function

```
void asio::detail::deadline_timer_service::wait(implementation_type & impl,asio::error_code & ec)
```

AST · строки 233–243

```
235 Объявляет — time_type now = Time_Traits::now();
236 Записывает в ec значение asio::error_code()
237 Цикл с условием — while (Time_Traits::less_than(now, impl.expiry) && !ec)
239   Вызывает this->do_wait(Time_Traits::to_posix_duration( Time_Traits::subtract(impl.expiry, now)), ec)
241   Записывает в now значение Time_Traits::now()
```

<a id="sym-2073610"></a>

## asio::detail::deadline_timer_service::async_wait

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 247 · function

```
void asio::detail::deadline_timer_service::async_wait(implementation_type & impl,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 247–273

```
250 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
254 Операция — typedef wait_handler<Handler, IoExecutor> op;
255 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
257 Записывает в p.p значение new (p.v) op(handler, io_ex)
260 Если (slot.is_connected())
262   Записывает в p.p->cancellation_key_ значение &slot.template emplace<op_cancellation>(this, &impl.timer_data)
266 Записывает в impl.might_have_pending_waits значение true
268 Вызывает ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "deadline_timer", &impl, 0, "async_wait"))
271 Вызывает scheduler_.schedule_timer(timer_queue_, impl.expiry, impl.timer_data, p.p)
272 Записывает в p.v значение p.p = 0
```

<a id="sym-2073611"></a>

## asio::detail::deadline_timer_service::do_wait

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 280 · function

```
void asio::detail::deadline_timer_service::do_wait(const Duration & timeout,asio::error_code & ec)
```

AST · строки 280–293

```
282 Ветка препроцессора — #if defined(ASIO_WINDOWS_RUNTIME)
283   Вызывает std::this_thread::sleep_for( std::chrono::seconds(timeout.total_seconds()) + std::chrono::microseconds(timeout.total_microseconds()))
286   Записывает в ec значение asio::error_code()
287   Ветка препроцессора — #else // defined(ASIO_WINDOWS_RUNTIME)
288     Объявляет — ::timeval tv;
289     Записывает в tv.tv_sec значение timeout.total_seconds()
290     Записывает в tv.tv_usec значение timeout.total_microseconds() % 1000000
291     Вызывает socket_ops::select(0, 0, 0, 0, &tv, ec)
```

<a id="sym-2073612"></a>

## asio::detail::deadline_timer_service::op_cancellation::op_cancellation

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 299 · function

```
asio::detail::deadline_timer_service::op_cancellation::op_cancellation(deadline_timer_service * s,typename timer_queue<Time_Traits>::per_timer_data * p)
```

AST · строки 299–304

```
301 Инициализирует — : service_(s), timer_data_(p)
303 Пустое тело функции.
```

<a id="sym-2073613"></a>

## asio::detail::deadline_timer_service::op_cancellation::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/deadline_timer_service.hpp, строка 306 · function

```
void asio::detail::deadline_timer_service::op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 306–316

```
308 Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
313   Вызывает service_->scheduler_.cancel_timer_by_key( service_->timer_queue_, timer_data_, this)
```

<a id="sym-2073614"></a>

## asio::detail::descriptor_ops::get_last_error

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 54 · function

```
void asio::detail::descriptor_ops::get_last_error(asio::error_code & ec,bool is_error_condition)
```

AST · строки 54–66

```
57 Если (!is_error_condition)
59   Вызывает asio::error::clear(ec)
61 Иначе
63   Записывает в ec значение asio::error_code(errno, asio::error::get_system_category())
```

<a id="sym-2073615"></a>

## asio::detail::descriptor_ops::open

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 68 · prototype

```
ASIO_DECL int asio::detail::descriptor_ops::open(const char * path,int flags,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073616"></a>

## asio::detail::descriptor_ops::open

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 71 · prototype

```
ASIO_DECL int asio::detail::descriptor_ops::open(const char * path,int flags,unsigned mode,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073617"></a>

## asio::detail::descriptor_ops::close

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 74 · prototype

```
ASIO_DECL int asio::detail::descriptor_ops::close(int d,state_type & state,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073618"></a>

## asio::detail::descriptor_ops::set_user_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 77 · prototype

```
ASIO_DECL bool asio::detail::descriptor_ops::set_user_non_blocking(int d,state_type & state,bool value,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073619"></a>

## asio::detail::descriptor_ops::set_internal_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 80 · prototype

```
ASIO_DECL bool asio::detail::descriptor_ops::set_internal_non_blocking(int d,state_type & state,bool value,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073620"></a>

## asio::detail::descriptor_ops::sync_read

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 85 · prototype

```
ASIO_DECL std::size_t asio::detail::descriptor_ops::sync_read(int d,state_type state,buf * bufs,std::size_t count,bool all_empty,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073621"></a>

## asio::detail::descriptor_ops::sync_read1

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 88 · prototype

```
ASIO_DECL std::size_t asio::detail::descriptor_ops::sync_read1(int d,state_type state,void * data,std::size_t size,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073622"></a>

## asio::detail::descriptor_ops::non_blocking_read

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 91 · prototype

```
ASIO_DECL bool asio::detail::descriptor_ops::non_blocking_read(int d,buf * bufs,std::size_t count,asio::error_code & ec,std::size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073623"></a>

## asio::detail::descriptor_ops::non_blocking_read1

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 94 · prototype

```
ASIO_DECL bool asio::detail::descriptor_ops::non_blocking_read1(int d,void * data,std::size_t size,asio::error_code & ec,std::size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073624"></a>

## asio::detail::descriptor_ops::sync_write

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 97 · prototype

```
ASIO_DECL std::size_t asio::detail::descriptor_ops::sync_write(int d,state_type state,const buf * bufs,std::size_t count,bool all_empty,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073625"></a>

## asio::detail::descriptor_ops::sync_write1

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 101 · prototype

```
ASIO_DECL std::size_t asio::detail::descriptor_ops::sync_write1(int d,state_type state,const void * data,std::size_t size,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073626"></a>

## asio::detail::descriptor_ops::non_blocking_write

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 104 · prototype

```
ASIO_DECL bool asio::detail::descriptor_ops::non_blocking_write(int d,const buf * bufs,std::size_t count,asio::error_code & ec,std::size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073627"></a>

## asio::detail::descriptor_ops::non_blocking_write1

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 108 · prototype

```
ASIO_DECL bool asio::detail::descriptor_ops::non_blocking_write1(int d,const void * data,std::size_t size,asio::error_code & ec,std::size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073628"></a>

## asio::detail::descriptor_ops::sync_read_at

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 114 · prototype

```
ASIO_DECL std::size_t asio::detail::descriptor_ops::sync_read_at(int d,state_type state,uint64_t offset,buf * bufs,std::size_t count,bool all_empty,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073629"></a>

## asio::detail::descriptor_ops::sync_read_at1

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 118 · prototype

```
ASIO_DECL std::size_t asio::detail::descriptor_ops::sync_read_at1(int d,state_type state,uint64_t offset,void * data,std::size_t size,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073630"></a>

## asio::detail::descriptor_ops::non_blocking_read_at

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 122 · prototype

```
ASIO_DECL bool asio::detail::descriptor_ops::non_blocking_read_at(int d,uint64_t offset,buf * bufs,std::size_t count,asio::error_code & ec,std::size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073631"></a>

## asio::detail::descriptor_ops::non_blocking_read_at1

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 126 · prototype

```
ASIO_DECL bool asio::detail::descriptor_ops::non_blocking_read_at1(int d,uint64_t offset,void * data,std::size_t size,asio::error_code & ec,std::size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073632"></a>

## asio::detail::descriptor_ops::sync_write_at

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 130 · prototype

```
ASIO_DECL std::size_t asio::detail::descriptor_ops::sync_write_at(int d,state_type state,uint64_t offset,const buf * bufs,std::size_t count,bool all_empty,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073633"></a>

## asio::detail::descriptor_ops::sync_write_at1

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 134 · prototype

```
ASIO_DECL std::size_t asio::detail::descriptor_ops::sync_write_at1(int d,state_type state,uint64_t offset,const void * data,std::size_t size,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073634"></a>

## asio::detail::descriptor_ops::non_blocking_write_at

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 138 · prototype

```
ASIO_DECL bool asio::detail::descriptor_ops::non_blocking_write_at(int d,uint64_t offset,const buf * bufs,std::size_t count,asio::error_code & ec,std::size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073635"></a>

## asio::detail::descriptor_ops::non_blocking_write_at1

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 142 · prototype

```
ASIO_DECL bool asio::detail::descriptor_ops::non_blocking_write_at1(int d,uint64_t offset,const void * data,std::size_t size,asio::error_code & ec,std::size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073636"></a>

## asio::detail::descriptor_ops::ioctl

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 148 · prototype

```
ASIO_DECL int asio::detail::descriptor_ops::ioctl(int d,state_type & state,long cmd,ioctl_arg_type * arg,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073637"></a>

## asio::detail::descriptor_ops::fcntl

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 151 · prototype

```
ASIO_DECL int asio::detail::descriptor_ops::fcntl(int d,int cmd,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073638"></a>

## asio::detail::descriptor_ops::fcntl

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 153 · prototype

```
ASIO_DECL int asio::detail::descriptor_ops::fcntl(int d,int cmd,long arg,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073639"></a>

## asio::detail::descriptor_ops::poll_read

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 156 · prototype

```
ASIO_DECL int asio::detail::descriptor_ops::poll_read(int d,state_type state,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073640"></a>

## asio::detail::descriptor_ops::poll_write

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 159 · prototype

```
ASIO_DECL int asio::detail::descriptor_ops::poll_write(int d,state_type state,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073641"></a>

## asio::detail::descriptor_ops::poll_error

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_ops.hpp, строка 162 · prototype

```
ASIO_DECL int asio::detail::descriptor_ops::poll_error(int d,state_type state,asio::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073642"></a>

## asio::detail::descriptor_read_op_base::descriptor_read_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_read_op.hpp, строка 40 · function

```
asio::detail::descriptor_read_op_base::descriptor_read_op_base(const asio::error_code & success_ec,int descriptor,const MutableBufferSequence & buffers,func_type complete_func)
```

AST · строки 40–48

```
43 Инициализирует — : reactor_op(success_ec, &descriptor_read_op_base::do_perform, complete_func), descriptor_(descriptor), buffers_(buffers)
47 Пустое тело функции.
```

<a id="sym-2073643"></a>

## asio::detail::descriptor_read_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_read_op.hpp, строка 50 · function

```
status asio::detail::descriptor_read_op_base::do_perform(reactor_op * base)
```

AST · строки 50–78

```
52 Вызывает ASIO_ASSUME(base != 0)
53 Объявляет — descriptor_read_op_base* o(static_cast<descriptor_read_op_base*>(base));
55 Операция — typedef buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs_type;
58 Объявляет — status result;
59 Если (bufs_type::is_single_buffer)
61   Записывает в result значение descriptor_ops::non_blocking_read1(o->descriptor_, bufs_type::first(o->buffers_).data(), bufs_type::first(o->buffers_).size(), o->ec_, o->bytes_transferred_) ? done : not_done
66 Иначе
68   Объявляет — bufs_type bufs(o->buffers_);
69   Записывает в result значение descriptor_ops::non_blocking_read(o->descriptor_, bufs.buffers(), bufs.count(), o->ec_, o->bytes_transferred_) ? done : not_done
74 Вызывает ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_read", o->ec_, o->bytes_transferred_))
77 Возвращает result
```

<a id="sym-2073644"></a>

## asio::detail::descriptor_read_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_read_op.hpp, строка 93 · prototype

```
asio::detail::descriptor_read_op::ASIO_DEFINE_HANDLER_PTR(descriptor_read_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2073645"></a>

## asio::detail::descriptor_read_op::descriptor_read_op

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_read_op.hpp, строка 95 · function

```
asio::detail::descriptor_read_op::descriptor_read_op(const asio::error_code & success_ec,int descriptor,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 95–103

```
98 Инициализирует — : descriptor_read_op_base<MutableBufferSequence>(success_ec, descriptor, buffers, &descriptor_read_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
102 Пустое тело функции.
```

<a id="sym-2073646"></a>

## asio::detail::descriptor_read_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_read_op.hpp, строка 105 · function

```
void asio::detail::descriptor_read_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 105–142

```
110 Вызывает ASIO_ASSUME(base != 0)
111 Объявляет — descriptor_read_op* o(static_cast<descriptor_read_op*>(base));
112 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
114 Вызывает ASIO_HANDLER_COMPLETION((*o))
117 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
121 Вызывает ASIO_ERROR_LOCATION(o->ec_)
129 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
131 Записывает в p.h значение asio::detail::addressof(handler.handler_)
132 Вызывает p.reset()
135 Если (owner)
137   Объявляет — fenced_block b(fenced_block::half);
138   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
139   Вызывает w.complete(handler, handler.handler_)
140   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2073647"></a>

## asio::detail::descriptor_read_op::do_immediate

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_read_op.hpp, строка 144 · function

```
void asio::detail::descriptor_read_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 144–174

```
147 Вызывает ASIO_ASSUME(base != 0)
148 Объявляет — descriptor_read_op* o(static_cast<descriptor_read_op*>(base));
149 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
151 Вызывает ASIO_HANDLER_COMPLETION((*o))
154 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
158 Вызывает ASIO_ERROR_LOCATION(o->ec_)
166 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
168 Записывает в p.h значение asio::detail::addressof(handler.handler_)
169 Вызывает p.reset()
171 Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
172 Вызывает w.complete(handler, handler.handler_, io_ex)
173 Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2073648"></a>

## asio::detail::descriptor_write_op_base::descriptor_write_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_write_op.hpp, строка 39 · function

```
asio::detail::descriptor_write_op_base::descriptor_write_op_base(const asio::error_code & success_ec,int descriptor,const ConstBufferSequence & buffers,func_type complete_func)
```

AST · строки 39–47

```
42 Инициализирует — : reactor_op(success_ec, &descriptor_write_op_base::do_perform, complete_func), descriptor_(descriptor), buffers_(buffers)
46 Пустое тело функции.
```

<a id="sym-2073649"></a>

## asio::detail::descriptor_write_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_write_op.hpp, строка 49 · function

```
status asio::detail::descriptor_write_op_base::do_perform(reactor_op * base)
```

AST · строки 49–77

```
51 Вызывает ASIO_ASSUME(base != 0)
52 Объявляет — descriptor_write_op_base* o(static_cast<descriptor_write_op_base*>(base));
54 Операция — typedef buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence> bufs_type;
57 Объявляет — status result;
58 Если (bufs_type::is_single_buffer)
60   Записывает в result значение descriptor_ops::non_blocking_write1(o->descriptor_, bufs_type::first(o->buffers_).data(), bufs_type::first(o->buffers_).size(), o->ec_, o->bytes_transferred_) ? done : not_done
65 Иначе
67   Объявляет — bufs_type bufs(o->buffers_);
68   Записывает в result значение descriptor_ops::non_blocking_write(o->descriptor_, bufs.buffers(), bufs.count(), o->ec_, o->bytes_transferred_) ? done : not_done
73 Вызывает ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_write", o->ec_, o->bytes_transferred_))
76 Возвращает result
```

<a id="sym-2073650"></a>

## asio::detail::descriptor_write_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_write_op.hpp, строка 92 · prototype

```
asio::detail::descriptor_write_op::ASIO_DEFINE_HANDLER_PTR(descriptor_write_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2073651"></a>

## asio::detail::descriptor_write_op::descriptor_write_op

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_write_op.hpp, строка 94 · function

```
asio::detail::descriptor_write_op::descriptor_write_op(const asio::error_code & success_ec,int descriptor,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 94–102

```
97 Инициализирует — : descriptor_write_op_base<ConstBufferSequence>(success_ec, descriptor, buffers, &descriptor_write_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
101 Пустое тело функции.
```

<a id="sym-2073652"></a>

## asio::detail::descriptor_write_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_write_op.hpp, строка 104 · function

```
void asio::detail::descriptor_write_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 104–141

```
109 Вызывает ASIO_ASSUME(base != 0)
110 Объявляет — descriptor_write_op* o(static_cast<descriptor_write_op*>(base));
111 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
113 Вызывает ASIO_HANDLER_COMPLETION((*o))
116 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
120 Вызывает ASIO_ERROR_LOCATION(o->ec_)
128 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
130 Записывает в p.h значение asio::detail::addressof(handler.handler_)
131 Вызывает p.reset()
134 Если (owner)
136   Объявляет — fenced_block b(fenced_block::half);
137   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
138   Вызывает w.complete(handler, handler.handler_)
139   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2073653"></a>

## asio::detail::descriptor_write_op::do_immediate

Source/ThirdParty/asio/1.30.2/asio/detail/descriptor_write_op.hpp, строка 143 · function

```
void asio::detail::descriptor_write_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 143–173

```
146 Вызывает ASIO_ASSUME(base != 0)
147 Объявляет — descriptor_write_op* o(static_cast<descriptor_write_op*>(base));
148 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
150 Вызывает ASIO_HANDLER_COMPLETION((*o))
153 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
157 Вызывает ASIO_ERROR_LOCATION(o->ec_)
165 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
167 Записывает в p.h значение asio::detail::addressof(handler.handler_)
168 Вызывает p.reset()
170 Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
171 Вызывает w.complete(handler, handler.handler_, io_ex)
172 Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2073654"></a>

## asio::detail::dev_poll_reactor::dev_poll_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 58 · prototype

```
ASIO_DECL asio::detail::dev_poll_reactor::dev_poll_reactor(asio::execution_context & ctx)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2073655"></a>

## asio::detail::dev_poll_reactor::~dev_poll_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 61 · prototype

```
ASIO_DECL asio::detail::dev_poll_reactor::~dev_poll_reactor()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2073656"></a>

## asio::detail::dev_poll_reactor::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 64 · prototype

```
ASIO_DECL void asio::detail::dev_poll_reactor::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2073657"></a>

## asio::detail::dev_poll_reactor::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 67 · prototype

```
ASIO_DECL void asio::detail::dev_poll_reactor::notify_fork(asio::execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Recreate internal descriptors following a fork.
```

<a id="sym-2073658"></a>

## asio::detail::dev_poll_reactor::init_task

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 71 · prototype

```
ASIO_DECL void asio::detail::dev_poll_reactor::init_task()
```

Комментарий исходника

```
Initialise the task.
```

<a id="sym-2073659"></a>

## asio::detail::dev_poll_reactor::register_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 75 · prototype

```
ASIO_DECL int asio::detail::dev_poll_reactor::register_descriptor(socket_type,per_descriptor_data &)
```

Комментарий исходника

```
Register a socket with the reactor. Returns 0 on success, system error
code on failure.
```

<a id="sym-2073660"></a>

## asio::detail::dev_poll_reactor::register_internal_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 79 · prototype

```
ASIO_DECL int asio::detail::dev_poll_reactor::register_internal_descriptor(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op)
```

Комментарий исходника

```
Register a descriptor with an associated single operation. Returns 0 on
success, system error code on failure.
```

<a id="sym-2073661"></a>

## asio::detail::dev_poll_reactor::move_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 84 · prototype

```
ASIO_DECL void asio::detail::dev_poll_reactor::move_descriptor(socket_type descriptor,per_descriptor_data & target_descriptor_data,per_descriptor_data & source_descriptor_data)
```

Комментарий исходника

```
Move descriptor registration from one descriptor_data object to another.
```

<a id="sym-2073662"></a>

## asio::detail::dev_poll_reactor::post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 89 · prototype

```
void asio::detail::dev_poll_reactor::post_immediate_completion(operation * op,bool is_continuation) const
```

[Разбор связанной реализации](symbols-2074.md#sym-2073874)

Комментарий исходника

```
Post a reactor operation for immediate completion.
```

<a id="sym-2073663"></a>

## asio::detail::dev_poll_reactor::call_post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 92 · prototype

```
ASIO_DECL void asio::detail::dev_poll_reactor::call_post_immediate_completion(operation * op,bool is_continuation,const void * self)
```

Комментарий исходника

```
Post a reactor operation for immediate completion.
```

<a id="sym-2073664"></a>

## asio::detail::dev_poll_reactor::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 97 · prototype

```
ASIO_DECL void asio::detail::dev_poll_reactor::start_op(int op_type,socket_type descriptor,per_descriptor_data &,reactor_op * op,bool is_continuation,bool allow_speculative,void (* on_immediate)(operation *,bool,const void *),const void * immediate_arg)
```

Комментарий исходника

```
Start a new operation. The reactor operation will be performed when the
given descriptor is flagged as ready, or an error has occurred.
```

<a id="sym-2073665"></a>

## asio::detail::dev_poll_reactor::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 105 · function

```
void asio::detail::dev_poll_reactor::start_op(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op,bool is_continuation,bool allow_speculative)
```

Передаёт управление start_op с аргументами op_type, descriptor, descriptor_data, op, is_continuation, allow_speculative, &dev_poll_reactor::call_post_immediate_completion, this. Сам вызов записан как отдельная инструкция.

AST · строки 105–112

```
109 Вызывает start_op(op_type, descriptor, descriptor_data, op, is_continuation, allow_speculative, &dev_poll_reactor::call_post_immediate_completion, this)
```

<a id="sym-2073666"></a>

## asio::detail::dev_poll_reactor::cancel_ops

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 117 · prototype

```
ASIO_DECL void asio::detail::dev_poll_reactor::cancel_ops(socket_type descriptor,per_descriptor_data &)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor. The
handlers associated with the descriptor will be invoked with the
operation_aborted error.
```

<a id="sym-2073667"></a>

## asio::detail::dev_poll_reactor::cancel_ops_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 122 · prototype

```
ASIO_DECL void asio::detail::dev_poll_reactor::cancel_ops_by_key(socket_type descriptor,per_descriptor_data & descriptor_data,int op_type,void * cancellation_key)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor and key. The
handlers associated with the descriptor will be invoked with the
operation_aborted error.
```

<a id="sym-2073668"></a>

## asio::detail::dev_poll_reactor::deregister_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 129 · prototype

```
ASIO_DECL void asio::detail::dev_poll_reactor::deregister_descriptor(socket_type descriptor,per_descriptor_data &,bool closing)
```

Комментарий исходника

```
Cancel any operations that are running against the descriptor and remove
its registration from the reactor. The reactor resources associated with
the descriptor must be released by calling cleanup_descriptor_data.
```

<a id="sym-2073669"></a>

## asio::detail::dev_poll_reactor::deregister_internal_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 135 · prototype

```
ASIO_DECL void asio::detail::dev_poll_reactor::deregister_internal_descriptor(socket_type descriptor,per_descriptor_data &)
```

Комментарий исходника

```
Remove the descriptor's registration from the reactor. The reactor
resources associated with the descriptor must be released by calling
cleanup_descriptor_data.
```

<a id="sym-2073670"></a>

## asio::detail::dev_poll_reactor::cleanup_descriptor_data

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 140 · prototype

```
ASIO_DECL void asio::detail::dev_poll_reactor::cleanup_descriptor_data(per_descriptor_data &)
```

Комментарий исходника

```
Perform any post-deregistration cleanup tasks associated with the
descriptor data.
```

<a id="sym-2073671"></a>

## asio::detail::dev_poll_reactor::add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 144 · prototype

```
void asio::detail::dev_poll_reactor::add_timer_queue(timer_queue<Time_Traits> & queue)
```

[Разбор связанной реализации](symbols-2074.md#sym-2073875)

Комментарий исходника

```
Add a new timer queue to the reactor.
```

<a id="sym-2073672"></a>

## asio::detail::dev_poll_reactor::remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 148 · prototype

```
void asio::detail::dev_poll_reactor::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

[Разбор связанной реализации](symbols-2074.md#sym-2073876)

Комментарий исходника

```
Remove a timer queue from the reactor.
```

<a id="sym-2073673"></a>

## asio::detail::dev_poll_reactor::schedule_timer

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 153 · prototype

```
void asio::detail::dev_poll_reactor::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

[Разбор связанной реализации](symbols-2074.md#sym-2073877)

Комментарий исходника

```
Schedule a new operation in the given timer queue to expire at the
specified absolute time.
```

<a id="sym-2073674"></a>

## asio::detail::dev_poll_reactor::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 160 · prototype

```
std::size_t asio::detail::dev_poll_reactor::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-2074.md#sym-2073878)

Комментарий исходника

```
Cancel the timer operations associated with the given token. Returns the
number of operations that have been posted or dispatched.
```

<a id="sym-2073675"></a>

## asio::detail::dev_poll_reactor::cancel_timer_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 166 · prototype

```
void asio::detail::dev_poll_reactor::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

[Разбор связанной реализации](symbols-2074.md#sym-2073879)

Комментарий исходника

```
Cancel the timer operations associated with the given key.
```

<a id="sym-2073676"></a>

## asio::detail::dev_poll_reactor::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 172 · prototype

```
void asio::detail::dev_poll_reactor::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

[Разбор связанной реализации](symbols-2074.md#sym-2073880)

Комментарий исходника

```
Move the timer operations associated with the given timer.
```

<a id="sym-2073677"></a>

## asio::detail::dev_poll_reactor::run

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 177 · prototype

```
ASIO_DECL void asio::detail::dev_poll_reactor::run(long usec,op_queue<operation> & ops)
```

Комментарий исходника

```
Run /dev/poll once until interrupted or events are ready to be dispatched.
```

<a id="sym-2073678"></a>

## asio::detail::dev_poll_reactor::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 180 · prototype

```
ASIO_DECL void asio::detail::dev_poll_reactor::interrupt()
```

Комментарий исходника

```
Interrupt the select loop.
```

<a id="sym-2073679"></a>

## asio::detail::dev_poll_reactor::do_dev_poll_create

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 185 · prototype

```
ASIO_DECL int asio::detail::dev_poll_reactor::do_dev_poll_create()
```

Комментарий исходника

```
Create the /dev/poll file descriptor. Throws an exception if the descriptor
cannot be created.
```

<a id="sym-2073680"></a>

## asio::detail::dev_poll_reactor::do_add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 188 · prototype

```
ASIO_DECL void asio::detail::dev_poll_reactor::do_add_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to add a new timer queue.
```

<a id="sym-2073681"></a>

## asio::detail::dev_poll_reactor::do_remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 191 · prototype

```
ASIO_DECL void asio::detail::dev_poll_reactor::do_remove_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to remove a timer queue.
```

<a id="sym-2073682"></a>

## asio::detail::dev_poll_reactor::get_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 196 · prototype

```
ASIO_DECL int asio::detail::dev_poll_reactor::get_timeout(int msec)
```

Комментарий исходника

```
Get the timeout value for the /dev/poll DP_POLL operation. The timeout
value is returned as a number of milliseconds. A return value of -1
indicates that the poll should block indefinitely.
```

<a id="sym-2073683"></a>

## asio::detail::dev_poll_reactor::cancel_ops_unlocked

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 201 · prototype

```
ASIO_DECL void asio::detail::dev_poll_reactor::cancel_ops_unlocked(socket_type descriptor,const asio::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor. The do_cancel
function of the handler objects will be invoked. This function does not
acquire the dev_poll_reactor's mutex.
```

<a id="sym-2073684"></a>

## asio::detail::dev_poll_reactor::add_pending_event_change

Source/ThirdParty/asio/1.30.2/asio/detail/dev_poll_reactor.hpp, строка 205 · prototype

```
ASIO_DECL::pollfd & asio::detail::dev_poll_reactor::add_pending_event_change(int descriptor)
```

Комментарий исходника

```
Add a pending event entry for the given descriptor.
```

<a id="sym-2073685"></a>

## asio::detail::epoll_reactor::descriptor_state::descriptor_state

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 74 · prototype

```
ASIO_DECL asio::detail::epoll_reactor::descriptor_state::descriptor_state(bool locking)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073686"></a>

## asio::detail::epoll_reactor::descriptor_state::set_ready_events

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 75 · function

```
void asio::detail::epoll_reactor::descriptor_state::set_ready_events(uint32_t events)
```

Выполняет присваивание task_result_ из events. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–75

```
75 Записывает в task_result_ значение events
```

<a id="sym-2073687"></a>

## asio::detail::epoll_reactor::descriptor_state::add_ready_events

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 76 · function

```
void asio::detail::epoll_reactor::descriptor_state::add_ready_events(uint32_t events)
```

AST · строки 76–76

```
76 Обновляет task_result_ операцией |= с events
```

<a id="sym-2073688"></a>

## asio::detail::epoll_reactor::descriptor_state::perform_io

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 77 · prototype

```
ASIO_DECL operation * asio::detail::epoll_reactor::descriptor_state::perform_io(uint32_t events)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073689"></a>

## asio::detail::epoll_reactor::descriptor_state::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 78 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::descriptor_state::do_complete(void * owner,operation * base,const asio::error_code & ec,std::size_t bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073690"></a>

## asio::detail::epoll_reactor::epoll_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 87 · prototype

```
ASIO_DECL asio::detail::epoll_reactor::epoll_reactor(asio::execution_context & ctx)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2073691"></a>

## asio::detail::epoll_reactor::~epoll_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 90 · prototype

```
ASIO_DECL asio::detail::epoll_reactor::~epoll_reactor()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2073692"></a>

## asio::detail::epoll_reactor::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 93 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2073693"></a>

## asio::detail::epoll_reactor::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 96 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::notify_fork(asio::execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Recreate internal descriptors following a fork.
```

<a id="sym-2073694"></a>

## asio::detail::epoll_reactor::init_task

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 100 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::init_task()
```

Комментарий исходника

```
Initialise the task.
```

<a id="sym-2073695"></a>

## asio::detail::epoll_reactor::register_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 104 · prototype

```
ASIO_DECL int asio::detail::epoll_reactor::register_descriptor(socket_type descriptor,per_descriptor_data & descriptor_data)
```

Комментарий исходника

```
Register a socket with the reactor. Returns 0 on success, system error
code on failure.
```

<a id="sym-2073696"></a>

## asio::detail::epoll_reactor::register_internal_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 109 · prototype

```
ASIO_DECL int asio::detail::epoll_reactor::register_internal_descriptor(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op)
```

Комментарий исходника

```
Register a descriptor with an associated single operation. Returns 0 on
success, system error code on failure.
```

<a id="sym-2073697"></a>

## asio::detail::epoll_reactor::move_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 114 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::move_descriptor(socket_type descriptor,per_descriptor_data & target_descriptor_data,per_descriptor_data & source_descriptor_data)
```

Комментарий исходника

```
Move descriptor registration from one descriptor_data object to another.
```

<a id="sym-2073698"></a>

## asio::detail::epoll_reactor::post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 119 · prototype

```
void asio::detail::epoll_reactor::post_immediate_completion(operation * op,bool is_continuation) const
```

[Разбор связанной реализации](symbols-2074.md#sym-2073904)

Комментарий исходника

```
Post a reactor operation for immediate completion.
```

<a id="sym-2073699"></a>

## asio::detail::epoll_reactor::call_post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 122 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::call_post_immediate_completion(operation * op,bool is_continuation,const void * self)
```

Комментарий исходника

```
Post a reactor operation for immediate completion.
```

<a id="sym-2073700"></a>

## asio::detail::epoll_reactor::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 127 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::start_op(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op,bool is_continuation,bool allow_speculative,void (* on_immediate)(operation *,bool,const void *),const void * immediate_arg)
```

Комментарий исходника

```
Start a new operation. The reactor operation will be performed when the
given descriptor is flagged as ready, or an error has occurred.
```

<a id="sym-2073701"></a>

## asio::detail::epoll_reactor::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 135 · function

```
void asio::detail::epoll_reactor::start_op(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op,bool is_continuation,bool allow_speculative)
```

Передаёт управление start_op с аргументами op_type, descriptor, descriptor_data, op, is_continuation, allow_speculative, &epoll_reactor::call_post_immediate_completion, this. Сам вызов записан как отдельная инструкция.

AST · строки 135–142

```
139 Вызывает start_op(op_type, descriptor, descriptor_data, op, is_continuation, allow_speculative, &epoll_reactor::call_post_immediate_completion, this)
```

<a id="sym-2073702"></a>

## asio::detail::epoll_reactor::cancel_ops

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 147 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::cancel_ops(socket_type descriptor,per_descriptor_data & descriptor_data)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor. The
handlers associated with the descriptor will be invoked with the
operation_aborted error.
```

<a id="sym-2073703"></a>

## asio::detail::epoll_reactor::cancel_ops_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 153 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::cancel_ops_by_key(socket_type descriptor,per_descriptor_data & descriptor_data,int op_type,void * cancellation_key)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor and key. The
handlers associated with the descriptor will be invoked with the
operation_aborted error.
```

<a id="sym-2073704"></a>

## asio::detail::epoll_reactor::deregister_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 160 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::deregister_descriptor(socket_type descriptor,per_descriptor_data & descriptor_data,bool closing)
```

Комментарий исходника

```
Cancel any operations that are running against the descriptor and remove
its registration from the reactor. The reactor resources associated with
the descriptor must be released by calling cleanup_descriptor_data.
```

<a id="sym-2073705"></a>

## asio::detail::epoll_reactor::deregister_internal_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 166 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::deregister_internal_descriptor(socket_type descriptor,per_descriptor_data & descriptor_data)
```

Комментарий исходника

```
Remove the descriptor's registration from the reactor. The reactor
resources associated with the descriptor must be released by calling
cleanup_descriptor_data.
```

<a id="sym-2073706"></a>

## asio::detail::epoll_reactor::cleanup_descriptor_data

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 171 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::cleanup_descriptor_data(per_descriptor_data & descriptor_data)
```

Комментарий исходника

```
Perform any post-deregistration cleanup tasks associated with the
descriptor data.
```

<a id="sym-2073707"></a>

## asio::detail::epoll_reactor::add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 176 · prototype

```
void asio::detail::epoll_reactor::add_timer_queue(timer_queue<Time_Traits> & timer_queue)
```

[Разбор связанной реализации](symbols-2074.md#sym-2073905)

Комментарий исходника

```
Add a new timer queue to the reactor.
```

<a id="sym-2073708"></a>

## asio::detail::epoll_reactor::remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 180 · prototype

```
void asio::detail::epoll_reactor::remove_timer_queue(timer_queue<Time_Traits> & timer_queue)
```

[Разбор связанной реализации](symbols-2074.md#sym-2073906)

Комментарий исходника

```
Remove a timer queue from the reactor.
```

<a id="sym-2073709"></a>

## asio::detail::epoll_reactor::schedule_timer

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 185 · prototype

```
void asio::detail::epoll_reactor::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

[Разбор связанной реализации](symbols-2074.md#sym-2073907)

Комментарий исходника

```
Schedule a new operation in the given timer queue to expire at the
specified absolute time.
```

<a id="sym-2073710"></a>

## asio::detail::epoll_reactor::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 192 · prototype

```
std::size_t asio::detail::epoll_reactor::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-2074.md#sym-2073908)

Комментарий исходника

```
Cancel the timer operations associated with the given token. Returns the
number of operations that have been posted or dispatched.
```

<a id="sym-2073711"></a>

## asio::detail::epoll_reactor::cancel_timer_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 198 · prototype

```
void asio::detail::epoll_reactor::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

[Разбор связанной реализации](symbols-2074.md#sym-2073909)

Комментарий исходника

```
Cancel the timer operations associated with the given key.
```

<a id="sym-2073712"></a>

## asio::detail::epoll_reactor::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 204 · prototype

```
void asio::detail::epoll_reactor::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

[Разбор связанной реализации](symbols-2074.md#sym-2073910)

Комментарий исходника

```
Move the timer operations associated with the given timer.
```

<a id="sym-2073713"></a>

## asio::detail::epoll_reactor::run

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 209 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::run(long usec,op_queue<operation> & ops)
```

Комментарий исходника

```
Run epoll once until interrupted or events are ready to be dispatched.
```

<a id="sym-2073714"></a>

## asio::detail::epoll_reactor::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 212 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::interrupt()
```

Комментарий исходника

```
Interrupt the select loop.
```

<a id="sym-2073715"></a>

## asio::detail::epoll_reactor::do_epoll_create

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 220 · prototype

```
ASIO_DECL int asio::detail::epoll_reactor::do_epoll_create()
```

Комментарий исходника

```
Create the epoll file descriptor. Throws an exception if the descriptor
cannot be created.
```

<a id="sym-2073716"></a>

## asio::detail::epoll_reactor::do_timerfd_create

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 223 · prototype

```
ASIO_DECL int asio::detail::epoll_reactor::do_timerfd_create()
```

Комментарий исходника

```
Create the timerfd file descriptor. Does not throw.
```

<a id="sym-2073717"></a>

## asio::detail::epoll_reactor::allocate_descriptor_state

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 226 · prototype

```
ASIO_DECL descriptor_state * asio::detail::epoll_reactor::allocate_descriptor_state()
```

Комментарий исходника

```
Allocate a new descriptor state object.
```

<a id="sym-2073718"></a>

## asio::detail::epoll_reactor::free_descriptor_state

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 229 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::free_descriptor_state(descriptor_state * s)
```

Комментарий исходника

```
Free an existing descriptor state object.
```

<a id="sym-2073719"></a>

## asio::detail::epoll_reactor::do_add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 232 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::do_add_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to add a new timer queue.
```

<a id="sym-2073720"></a>

## asio::detail::epoll_reactor::do_remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 235 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::do_remove_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to remove a timer queue.
```

<a id="sym-2073721"></a>

## asio::detail::epoll_reactor::update_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 238 · prototype

```
ASIO_DECL void asio::detail::epoll_reactor::update_timeout()
```

Комментарий исходника

```
Called to recalculate and update the timeout.
```

<a id="sym-2073722"></a>

## asio::detail::epoll_reactor::get_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 243 · prototype

```
ASIO_DECL int asio::detail::epoll_reactor::get_timeout(int msec)
```

Комментарий исходника

```
Get the timeout value for the epoll_wait call. The timeout value is
returned as a number of milliseconds. A return value of -1 indicates
that epoll_wait should block indefinitely.
```

<a id="sym-2073723"></a>

## asio::detail::epoll_reactor::get_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/epoll_reactor.hpp, строка 248 · prototype

```
ASIO_DECL int asio::detail::epoll_reactor::get_timeout(itimerspec & ts)
```

Комментарий исходника

```
Get the timeout value for the timer descriptor. The return value is the
flag argument to be used when calling timerfd_settime.
```

<a id="sym-2073724"></a>

## asio::detail::eventfd_select_interrupter::eventfd_select_interrupter

Source/ThirdParty/asio/1.30.2/asio/detail/eventfd_select_interrupter.hpp, строка 32 · prototype

```
ASIO_DECL asio::detail::eventfd_select_interrupter::eventfd_select_interrupter()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2073725"></a>

## asio::detail::eventfd_select_interrupter::~eventfd_select_interrupter

Source/ThirdParty/asio/1.30.2/asio/detail/eventfd_select_interrupter.hpp, строка 35 · prototype

```
ASIO_DECL asio::detail::eventfd_select_interrupter::~eventfd_select_interrupter()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2073726"></a>

## asio::detail::eventfd_select_interrupter::recreate

Source/ThirdParty/asio/1.30.2/asio/detail/eventfd_select_interrupter.hpp, строка 38 · prototype

```
ASIO_DECL void asio::detail::eventfd_select_interrupter::recreate()
```

Комментарий исходника

```
Recreate the interrupter's descriptors. Used after a fork.
```

<a id="sym-2073727"></a>

## asio::detail::eventfd_select_interrupter::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/eventfd_select_interrupter.hpp, строка 41 · prototype

```
ASIO_DECL void asio::detail::eventfd_select_interrupter::interrupt()
```

Комментарий исходника

```
Interrupt the select call.
```

<a id="sym-2073728"></a>

## asio::detail::eventfd_select_interrupter::reset

Source/ThirdParty/asio/1.30.2/asio/detail/eventfd_select_interrupter.hpp, строка 44 · prototype

```
ASIO_DECL bool asio::detail::eventfd_select_interrupter::reset()
```

Комментарий исходника

```
Reset the select interrupter. Returns true if the reset was successful.
```

<a id="sym-2073729"></a>

## asio::detail::eventfd_select_interrupter::read_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/eventfd_select_interrupter.hpp, строка 47 · function

```
int asio::detail::eventfd_select_interrupter::read_descriptor() const
```

AST · строки 47–50

```
49 Возвращает read_descriptor_
```

<a id="sym-2073730"></a>

## asio::detail::eventfd_select_interrupter::open_descriptors

Source/ThirdParty/asio/1.30.2/asio/detail/eventfd_select_interrupter.hpp, строка 54 · prototype

```
ASIO_DECL void asio::detail::eventfd_select_interrupter::open_descriptors()
```

Комментарий исходника

```
Open the descriptors. Throws on error.
```

<a id="sym-2073731"></a>

## asio::detail::eventfd_select_interrupter::close_descriptors

Source/ThirdParty/asio/1.30.2/asio/detail/eventfd_select_interrupter.hpp, строка 57 · prototype

```
ASIO_DECL void asio::detail::eventfd_select_interrupter::close_descriptors()
```

Комментарий исходника

```
Close the descriptors.
```

<a id="sym-2073732"></a>

## asio::detail::executor_function::executor_function

Source/ThirdParty/asio/1.30.2/asio/detail/executor_function.hpp, строка 32 · function

```
asio::detail::executor_function::executor_function(F f,const Alloc & a)
```

AST · строки 32–40

```
35 Операция — typedef impl<F, Alloc> impl_type;
36 Объявляет — typename impl_type::ptr p = { detail::addressof(a), impl_type::ptr::allocate(a), 0 };
38 Записывает в impl_ значение new (p.v) impl_type(static_cast<F&&>(f), a)
39 Записывает в p.v значение 0
```

<a id="sym-2073733"></a>

## asio::detail::executor_function::executor_function

Source/ThirdParty/asio/1.30.2/asio/detail/executor_function.hpp, строка 42 · function

```
asio::detail::executor_function::executor_function(executor_function && other)
```

AST · строки 42–46

```
43 Инициализирует — : impl_(other.impl_)
45 Записывает в other.impl_ значение 0
```

<a id="sym-2073734"></a>

## asio::detail::executor_function::~executor_function

Source/ThirdParty/asio/1.30.2/asio/detail/executor_function.hpp, строка 48 · function

```
asio::detail::executor_function::~executor_function()
```

AST · строки 48–52

```
50 Если (impl_)
51   Вызывает impl_->complete_(impl_, false)
```

<a id="sym-2073735"></a>

## asio::detail::executor_function::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/executor_function.hpp, строка 54 · function

```
void asio::detail::executor_function::operator ()()
```

AST · строки 54–62

```
56 Если (impl_)
58   Объявляет — impl_base* i = impl_;
59   Записывает в impl_ значение 0
60   Вызывает i->complete_(i, true)
```

<a id="sym-2073736"></a>

## asio::detail::executor_function::impl::ASIO_DEFINE_TAGGED_HANDLER_ALLOCATOR_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/executor_function.hpp, строка 75 · prototype

```
asio::detail::executor_function::impl::ASIO_DEFINE_TAGGED_HANDLER_ALLOCATOR_PTR(thread_info_base::executor_function_tag,impl)
```

[Одноимённые определения макроса](macros.md#macro-30)

<a id="sym-2073737"></a>

## asio::detail::executor_function::impl::impl

Source/ThirdParty/asio/1.30.2/asio/detail/executor_function.hpp, строка 79 · function

```
asio::detail::executor_function::impl::impl(F && f,const Alloc & a)
```

AST · строки 79–84

```
80 Инициализирует — : function_(static_cast<F&&>(f)), allocator_(a)
83 Записывает в complete_ значение &executor_function::complete<Function, Alloc>
```

<a id="sym-2073738"></a>

## asio::detail::executor_function::complete

Source/ThirdParty/asio/1.30.2/asio/detail/executor_function.hpp, строка 92 · function

```
void asio::detail::executor_function::complete(impl_base * base,bool call)
```

AST · строки 92–114

```
95 Объявляет — impl<Function, Alloc>* i(static_cast<impl<Function, Alloc>*>(base));
96 Объявляет — Alloc allocator(i->allocator_);
97 Объявляет — typename impl<Function, Alloc>::ptr p = { detail::addressof(allocator), i, i };
106 Объявляет — Function function(static_cast<Function&&>(i->function_));
107 Вызывает p.reset()
110 Если (call)
112   Вызывает static_cast<Function&&>(function)()
```

<a id="sym-2073739"></a>

## asio::detail::executor_function_view::executor_function_view

Source/ThirdParty/asio/1.30.2/asio/detail/executor_function.hpp, строка 124 · function

```
asio::detail::executor_function_view::executor_function_view(F & f)
```

AST · строки 124–128

```
125 Инициализирует — : complete_(&executor_function_view::complete<F>), function_(&f)
127 Пустое тело функции.
```

<a id="sym-2073740"></a>

## asio::detail::executor_function_view::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/executor_function.hpp, строка 130 · function

```
void asio::detail::executor_function_view::operator ()()
```

Передаёт управление complete_ с аргументами function_. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает complete_(function_)
```

<a id="sym-2073741"></a>

## asio::detail::executor_function_view::complete

Source/ThirdParty/asio/1.30.2/asio/detail/executor_function.hpp, строка 138 · function

```
void asio::detail::executor_function_view::complete(void * f)
```

AST · строки 138–141

```
140 Вызывает (*static_cast<F*>(f))()
```

<a id="sym-2073742"></a>

## asio::detail::executor_op::ASIO_DEFINE_HANDLER_ALLOCATOR_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/executor_op.hpp, строка 33 · prototype

```
asio::detail::executor_op::ASIO_DEFINE_HANDLER_ALLOCATOR_PTR(executor_op)
```

[Одноимённые определения макроса](macros.md#macro-28)

<a id="sym-2073743"></a>

## asio::detail::executor_op::executor_op

Source/ThirdParty/asio/1.30.2/asio/detail/executor_op.hpp, строка 36 · function

```
asio::detail::executor_op::executor_op(H && h,const Alloc & allocator)
```

AST · строки 36–41

```
37 Инициализирует — : Operation(&executor_op::do_complete), handler_(static_cast<H&&>(h)), allocator_(allocator)
40 Пустое тело функции.
```

<a id="sym-2073744"></a>

## asio::detail::executor_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/executor_op.hpp, строка 43 · function

```
void asio::detail::executor_op::do_complete(void * owner,Operation * base,const asio::error_code &,std::size_t)
```

AST с фрагментами · строки 43–72

```
48 Вызывает ASIO_ASSUME(base != 0)
49 Объявляет — executor_op* o(static_cast<executor_op*>(base));
50 Объявляет — Alloc allocator(o->allocator_);
51 Объявляет — ptr p = { detail::addressof(allocator), o, o };
53 Вызывает ASIO_HANDLER_COMPLETION((*o))
61 Объявляет — Handler handler(static_cast<Handler&&>(o->handler_));
62 Вызывает p.reset()
65 Если (owner)
67   Объявляет — fenced_block b(fenced_block::half);
68   Вызывает ASIO_HANDLER_INVOCATION_BEGIN(())
69   Вызывает static_cast<Handler&&>(handler)()
70   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2073745"></a>

## asio::detail::global

Source/ThirdParty/asio/1.30.2/asio/detail/global.hpp, строка 34 · function

```
T & asio::detail::global()
```

Границы Ctags · строки 34–45

```
36 Ветка препроцессора — #if !defined(ASIO_HAS_THREADS)
37   Возвращает null_global<T>()
38   Ветка препроцессора — #elif defined(ASIO_WINDOWS)
39     Возвращает win_global<T>()
40     Ветка препроцессора — #elif defined(ASIO_HAS_PTHREADS)
41       Возвращает posix_global<T>()
42       Ветка препроцессора — #else
43         Возвращает std_global<T>()
```

<a id="sym-2073746"></a>

## asio::detail::default_allocate

Source/ThirdParty/asio/1.30.2/asio/detail/handler_alloc_helpers.hpp, строка 30 · function

```
void * asio::detail::default_allocate(std::size_t s,std::size_t align=ASIO_DEFAULT_ALIGN)
```

AST · строки 30–40

```
33 Ветка препроцессора — #if !defined(ASIO_DISABLE_SMALL_BLOCK_RECYCLING)
34   Возвращает asio::detail::thread_info_base::allocate( asio::detail::thread_context::top_of_thread_call_stack(), s, align)
37   Ветка препроцессора — #else // !defined(ASIO_DISABLE_SMALL_BLOCK_RECYCLING)
38     Возвращает asio::aligned_new(align, s)
```

<a id="sym-2073747"></a>

## asio::detail::default_deallocate

Source/ThirdParty/asio/1.30.2/asio/detail/handler_alloc_helpers.hpp, строка 42 · function

```
void asio::detail::default_deallocate(void * p,std::size_t s)
```

AST · строки 42–51

```
44 Ветка препроцессора — #if !defined(ASIO_DISABLE_SMALL_BLOCK_RECYCLING)
45   Вызывает asio::detail::thread_info_base::deallocate( asio::detail::thread_context::top_of_thread_call_stack(), p, s)
47   Ветка препроцессора — #else // !defined(ASIO_DISABLE_SMALL_BLOCK_RECYCLING)
48     Операция — (void)s
49     Вызывает asio::aligned_delete(p)
```

<a id="sym-2073748"></a>

## asio::detail::default_allocator::default_allocator

Source/ThirdParty/asio/1.30.2/asio/detail/handler_alloc_helpers.hpp, строка 65 · function

```
asio::detail::default_allocator::default_allocator()
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-2073749"></a>

## asio::detail::default_allocator::default_allocator

Source/ThirdParty/asio/1.30.2/asio/detail/handler_alloc_helpers.hpp, строка 70 · function

```
asio::detail::default_allocator::default_allocator(const default_allocator<U> &)
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-2073750"></a>

## asio::detail::default_allocator::allocate

Source/ThirdParty/asio/1.30.2/asio/detail/handler_alloc_helpers.hpp, строка 74 · function

```
T * asio::detail::default_allocator::allocate(std::size_t n)
```

AST · строки 74–77

```
76 Возвращает static_cast<T*>(default_allocate(sizeof(T) * n, alignof(T)))
```

<a id="sym-2073751"></a>

## asio::detail::default_allocator::deallocate

Source/ThirdParty/asio/1.30.2/asio/detail/handler_alloc_helpers.hpp, строка 79 · function

```
void asio::detail::default_allocator::deallocate(T * p,std::size_t n)
```

AST · строки 79–82

```
81 Вызывает default_deallocate(p, sizeof(T) * n)
```

<a id="sym-2073752"></a>

## asio::detail::default_allocator::default_allocator

Source/ThirdParty/asio/1.30.2/asio/detail/handler_alloc_helpers.hpp, строка 97 · function

```
asio::detail::default_allocator::default_allocator()
```

AST · строки 97–99

```
98 Пустое тело функции.
```

<a id="sym-2073753"></a>

## asio::detail::default_allocator::default_allocator

Source/ThirdParty/asio/1.30.2/asio/detail/handler_alloc_helpers.hpp, строка 102 · function

```
asio::detail::default_allocator::default_allocator(const default_allocator<U> &)
```

AST · строки 102–104

```
103 Пустое тело функции.
```

<a id="sym-2073754"></a>

## asio::detail::get_default_allocator::get

Source/ThirdParty/asio/1.30.2/asio/detail/handler_alloc_helpers.hpp, строка 112 · function

```
type asio::detail::get_default_allocator::get(const Allocator & a)
```

AST · строки 112–115

```
114 Возвращает a
```

<a id="sym-2073755"></a>

## asio::detail::get_default_allocator::get

Source/ThirdParty/asio/1.30.2/asio/detail/handler_alloc_helpers.hpp, строка 123 · function

```
type asio::detail::get_default_allocator::get(const std::allocator<T> &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает type()
```

<a id="sym-2073756"></a>

## asio_handler_cont_helpers::is_continuation

Source/ThirdParty/asio/1.30.2/asio/detail/handler_cont_helpers.hpp, строка 30 · function

```
bool asio_handler_cont_helpers::is_continuation(Context & context)
```

AST · строки 30–39

```
32 Ветка препроцессора — #if !defined(ASIO_HAS_HANDLER_HOOKS)
33   Возвращает false
34   Ветка препроцессора — #else
35     Объявляет — using asio::asio_handler_is_continuation;
36     Возвращает asio_handler_is_continuation( asio::detail::addressof(context))
```

<a id="sym-2073757"></a>

## asio::detail::zero_arg_copyable_handler_test

Source/ThirdParty/asio/1.30.2/asio/detail/handler_type_requirements.hpp, строка 64 · prototype

```
decltype(sizeof (Handler (static_cast<const Handler &> (h))),(static_cast<Handler &&> (h)()),char (0)) asio::detail::zero_arg_copyable_handler_test(Handler h,void *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073758"></a>

## asio::detail::zero_arg_copyable_handler_test

Source/ThirdParty/asio/1.30.2/asio/detail/handler_type_requirements.hpp, строка 71 · prototype

```
char (&)[2] asio::detail::zero_arg_copyable_handler_test(Handler,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073759"></a>

## asio::detail::one_arg_handler_test

Source/ThirdParty/asio/1.30.2/asio/detail/handler_type_requirements.hpp, строка 74 · prototype

```
decltype(sizeof (Handler (static_cast<Handler &&> (h))),(static_cast<Handler &&> (h)(* a1)),char (0)) asio::detail::one_arg_handler_test(Handler h,Arg1 * a1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073760"></a>

## asio::detail::one_arg_handler_test

Source/ThirdParty/asio/1.30.2/asio/detail/handler_type_requirements.hpp, строка 81 · prototype

```
char (&)[2] asio::detail::one_arg_handler_test(Handler h,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073761"></a>

## asio::detail::two_arg_handler_test

Source/ThirdParty/asio/1.30.2/asio/detail/handler_type_requirements.hpp, строка 84 · prototype

```
decltype(sizeof (Handler (static_cast<Handler &&> (h))),(static_cast<Handler &&> (h)(* a1,* a2)),char (0)) asio::detail::two_arg_handler_test(Handler h,Arg1 * a1,Arg2 * a2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073762"></a>

## asio::detail::two_arg_handler_test

Source/ThirdParty/asio/1.30.2/asio/detail/handler_type_requirements.hpp, строка 91 · prototype

```
char (&)[2] asio::detail::two_arg_handler_test(Handler,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073763"></a>

## asio::detail::two_arg_move_handler_test

Source/ThirdParty/asio/1.30.2/asio/detail/handler_type_requirements.hpp, строка 94 · prototype

```
decltype(sizeof (Handler (static_cast<Handler &&> (h))),(static_cast<Handler &&> (h)(* a1,static_cast<Arg2 &&> (* a2))),char (0)) asio::detail::two_arg_move_handler_test(Handler h,Arg1 * a1,Arg2 * a2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073764"></a>

## asio::detail::two_arg_move_handler_test

Source/ThirdParty/asio/1.30.2/asio/detail/handler_type_requirements.hpp, строка 102 · prototype

```
char (&)[2] asio::detail::two_arg_move_handler_test(Handler,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073765"></a>

## asio::detail::lvref

Source/ThirdParty/asio/1.30.2/asio/detail/handler_type_requirements.hpp, строка 113 · prototype

```
T & asio::detail::lvref()
```

Реализация для этой записи пока не установлена.

<a id="sym-2073766"></a>

## asio::detail::lvref

Source/ThirdParty/asio/1.30.2/asio/detail/handler_type_requirements.hpp, строка 114 · prototype

```
T & asio::detail::lvref(T)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073767"></a>

## asio::detail::clvref

Source/ThirdParty/asio/1.30.2/asio/detail/handler_type_requirements.hpp, строка 115 · prototype

```
const T & asio::detail::clvref()
```

Реализация для этой записи пока не установлена.

<a id="sym-2073768"></a>

## asio::detail::clvref

Source/ThirdParty/asio/1.30.2/asio/detail/handler_type_requirements.hpp, строка 116 · prototype

```
const T & asio::detail::clvref(T)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073769"></a>

## asio::detail::rvref

Source/ThirdParty/asio/1.30.2/asio/detail/handler_type_requirements.hpp, строка 117 · prototype

```
T asio::detail::rvref()
```

Реализация для этой записи пока не установлена.

<a id="sym-2073770"></a>

## asio::detail::rvref

Source/ThirdParty/asio/1.30.2/asio/detail/handler_type_requirements.hpp, строка 118 · prototype

```
T asio::detail::rvref(T)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073771"></a>

## asio::detail::rorlvref

Source/ThirdParty/asio/1.30.2/asio/detail/handler_type_requirements.hpp, строка 119 · prototype

```
T asio::detail::rorlvref()
```

Реализация для этой записи пока не установлена.

<a id="sym-2073772"></a>

## asio::detail::argbyv

Source/ThirdParty/asio/1.30.2/asio/detail/handler_type_requirements.hpp, строка 120 · prototype

```
char asio::detail::argbyv(T)
```

Реализация для этой записи пока не установлена.

<a id="sym-2073773"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 59 · function

```
asio::detail::handler_work_base::handler_work_base(int,int,const Executor & ex)
```

AST · строки 59–62

```
60 Инициализирует — : executor_(asio::prefer(ex, execution::outstanding_work.tracked))
61 Пустое тело функции.
```

<a id="sym-2073774"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 65 · function

```
asio::detail::handler_work_base::handler_work_base(bool,const Executor & ex,const OtherExecutor &)
```

AST · строки 65–69

```
67 Инициализирует — : executor_(asio::prefer(ex, execution::outstanding_work.tracked))
68 Пустое тело функции.
```

<a id="sym-2073775"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 71 · function

```
asio::detail::handler_work_base::handler_work_base(const handler_work_base & other)
```

AST · строки 71–74

```
72 Инициализирует — : executor_(other.executor_)
73 Пустое тело функции.
```

<a id="sym-2073776"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 76 · function

```
asio::detail::handler_work_base::handler_work_base(handler_work_base && other)
```

AST · строки 76–79

```
77 Инициализирует — : executor_(static_cast<executor_type&&>(other.executor_))
78 Пустое тело функции.
```

<a id="sym-2073777"></a>

## asio::detail::handler_work_base::owns_work

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 81 · function

```
bool asio::detail::handler_work_base::owns_work() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–84

```
83 Возвращает true
```

<a id="sym-2073778"></a>

## asio::detail::handler_work_base::dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 87 · function

```
void asio::detail::handler_work_base::dispatch(Function & function,Handler & handler)
```

AST · строки 87–92

```
89 Вызывает asio::prefer(executor_, execution::allocator((get_associated_allocator)(handler)) ).execute(static_cast<Function&&>(function))
```

<a id="sym-2073779"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 114 · function

```
asio::detail::handler_work_base::handler_work_base(int,int,const Executor & ex)
```

AST · строки 114–119

```
115 Инициализирует — : executor_(ex), owns_work_(true)
118 Вызывает executor_.on_work_started()
```

<a id="sym-2073780"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 121 · function

```
asio::detail::handler_work_base::handler_work_base(bool,const Executor & ex,const Executor & candidate)
```

AST · строки 121–128

```
123 Инициализирует — : executor_(ex), owns_work_(ex != candidate)
126 Если (owns_work_)
127   Вызывает executor_.on_work_started()
```

<a id="sym-2073781"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 131 · function

```
asio::detail::handler_work_base::handler_work_base(bool,const Executor & ex,const OtherExecutor &)
```

AST · строки 131–137

```
133 Инициализирует — : executor_(ex), owns_work_(true)
136 Вызывает executor_.on_work_started()
```

<a id="sym-2073782"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 139 · function

```
asio::detail::handler_work_base::handler_work_base(const handler_work_base & other)
```

AST · строки 139–145

```
140 Инициализирует — : executor_(other.executor_), owns_work_(other.owns_work_)
143 Если (owns_work_)
144   Вызывает executor_.on_work_started()
```

<a id="sym-2073783"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 147 · function

```
asio::detail::handler_work_base::handler_work_base(handler_work_base && other)
```

AST · строки 147–152

```
148 Инициализирует — : executor_(static_cast<Executor&&>(other.executor_)), owns_work_(other.owns_work_)
151 Записывает в other.owns_work_ значение false
```

<a id="sym-2073784"></a>

## asio::detail::handler_work_base::~handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 154 · function

```
asio::detail::handler_work_base::~handler_work_base()
```

AST · строки 154–158

```
156 Если (owns_work_)
157   Вызывает executor_.on_work_finished()
```

<a id="sym-2073785"></a>

## asio::detail::handler_work_base::owns_work

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 160 · function

```
bool asio::detail::handler_work_base::owns_work() const
```

AST · строки 160–163

```
162 Возвращает owns_work_
```

<a id="sym-2073786"></a>

## asio::detail::handler_work_base::dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 166 · function

```
void asio::detail::handler_work_base::dispatch(Function & function,Handler & handler)
```

AST · строки 166–170

```
168 Вызывает executor_.dispatch(static_cast<Function&&>(function), asio::get_associated_allocator(handler))
```

<a id="sym-2073787"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 188 · function

```
asio::detail::handler_work_base::handler_work_base(int,int,const Executor &)
```

AST · строки 188–190

```
189 Пустое тело функции.
```

<a id="sym-2073788"></a>

## asio::detail::handler_work_base::owns_work

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 192 · function

```
bool asio::detail::handler_work_base::owns_work() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 192–195

```
194 Возвращает false
```

<a id="sym-2073789"></a>

## asio::detail::handler_work_base::dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 198 · function

```
void asio::detail::handler_work_base::dispatch(Function & function,Handler &)
```

AST · строки 198–204

```
203 Вызывает static_cast<Function&&>(function)()
```

<a id="sym-2073790"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 211 · function

```
asio::detail::handler_work_base::handler_work_base(int,int,const Executor & ex)
```

Границы Ctags · строки 211–222

```
220 Если (executor_)
221   Вызывает executor_.on_work_started()
```

<a id="sym-2073791"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 224 · function

```
asio::detail::handler_work_base::handler_work_base(bool,const Executor & ex,const Executor & candidate)
```

AST · строки 224–230

```
226 Инициализирует — : executor_(ex != candidate ? ex : Executor())
228 Если (executor_)
229   Вызывает executor_.on_work_started()
```

<a id="sym-2073792"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 233 · function

```
asio::detail::handler_work_base::handler_work_base(const Executor & ex,const OtherExecutor &)
```

AST · строки 233–238

```
235 Инициализирует — : executor_(ex)
237 Вызывает executor_.on_work_started()
```

<a id="sym-2073793"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 240 · function

```
asio::detail::handler_work_base::handler_work_base(const handler_work_base & other)
```

AST · строки 240–245

```
241 Инициализирует — : executor_(other.executor_)
243 Если (executor_)
244   Вызывает executor_.on_work_started()
```

<a id="sym-2073794"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 247 · function

```
asio::detail::handler_work_base::handler_work_base(handler_work_base && other)
```

AST · строки 247–250

```
248 Инициализирует — : executor_(static_cast<Executor&&>(other.executor_))
249 Пустое тело функции.
```

<a id="sym-2073795"></a>

## asio::detail::handler_work_base::~handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 252 · function

```
asio::detail::handler_work_base::~handler_work_base()
```

AST · строки 252–256

```
254 Если (executor_)
255   Вызывает executor_.on_work_finished()
```

<a id="sym-2073796"></a>

## asio::detail::handler_work_base::owns_work

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 258 · function

```
bool asio::detail::handler_work_base::owns_work() const
```

AST · строки 258–261

```
260 Возвращает !!executor_
```

<a id="sym-2073797"></a>

## asio::detail::handler_work_base::dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 264 · function

```
void asio::detail::handler_work_base::dispatch(Function & function,Handler & handler)
```

AST · строки 264–268

```
266 Вызывает executor_.dispatch(static_cast<Function&&>(function), asio::get_associated_allocator(handler))
```

<a id="sym-2073798"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 282 · function

```
asio::detail::handler_work_base::handler_work_base(int,int,const executor_type & ex)
```

Границы Ctags · строки 282–292

```
291 Пустое тело функции.
```

<a id="sym-2073799"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 294 · function

```
asio::detail::handler_work_base::handler_work_base(bool base1_owns_work,const executor_type & ex,const executor_type & candidate)
```

AST · строки 294–301

```
296 Инициализирует — : executor_( !base1_owns_work && ex == candidate ? executor_type() : asio::prefer(ex, execution::outstanding_work.tracked))
300 Пустое тело функции.
```

<a id="sym-2073800"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 304 · function

```
asio::detail::handler_work_base::handler_work_base(bool,const executor_type & ex,const OtherExecutor &)
```

AST · строки 304–308

```
306 Инициализирует — : executor_(asio::prefer(ex, execution::outstanding_work.tracked))
307 Пустое тело функции.
```

<a id="sym-2073801"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 310 · function

```
asio::detail::handler_work_base::handler_work_base(const handler_work_base & other)
```

AST · строки 310–313

```
311 Инициализирует — : executor_(other.executor_)
312 Пустое тело функции.
```

<a id="sym-2073802"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 315 · function

```
asio::detail::handler_work_base::handler_work_base(handler_work_base && other)
```

AST · строки 315–318

```
316 Инициализирует — : executor_(static_cast<executor_type&&>(other.executor_))
317 Пустое тело функции.
```

<a id="sym-2073803"></a>

## asio::detail::handler_work_base::owns_work

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 320 · function

```
bool asio::detail::handler_work_base::owns_work() const
```

AST · строки 320–323

```
322 Возвращает !!executor_
```

<a id="sym-2073804"></a>

## asio::detail::handler_work_base::dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 326 · function

```
void asio::detail::handler_work_base::dispatch(Function & function,Handler &)
```

AST · строки 326–329

```
328 Вызывает executor_.execute(static_cast<Function&&>(function))
```

<a id="sym-2073805"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 351 · function

```
asio::detail::handler_work_base::handler_work_base(int,int,const executor_type & ex)
```

Границы Ctags · строки 351–362

```
361 Пустое тело функции.
```

<a id="sym-2073806"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 364 · function

```
asio::detail::handler_work_base::handler_work_base(bool base1_owns_work,const executor_type & ex,const executor_type & candidate)
```

AST · строки 364–371

```
366 Инициализирует — : executor_( !base1_owns_work && ex == candidate ? executor_type() : asio::prefer(ex, execution::outstanding_work.tracked))
370 Пустое тело функции.
```

<a id="sym-2073807"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 374 · function

```
asio::detail::handler_work_base::handler_work_base(bool,const executor_type & ex,const OtherExecutor &)
```

AST · строки 374–378

```
376 Инициализирует — : executor_(asio::prefer(ex, execution::outstanding_work.tracked))
377 Пустое тело функции.
```

<a id="sym-2073808"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 380 · function

```
asio::detail::handler_work_base::handler_work_base(const handler_work_base & other)
```

AST · строки 380–383

```
381 Инициализирует — : executor_(other.executor_)
382 Пустое тело функции.
```

<a id="sym-2073809"></a>

## asio::detail::handler_work_base::handler_work_base

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 385 · function

```
asio::detail::handler_work_base::handler_work_base(handler_work_base && other)
```

AST · строки 385–388

```
386 Инициализирует — : executor_(static_cast<executor_type&&>(other.executor_))
387 Пустое тело функции.
```

<a id="sym-2073810"></a>

## asio::detail::handler_work_base::owns_work

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 390 · function

```
bool asio::detail::handler_work_base::owns_work() const
```

AST · строки 390–393

```
392 Возвращает !!executor_
```

<a id="sym-2073811"></a>

## asio::detail::handler_work_base::dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 396 · function

```
void asio::detail::handler_work_base::dispatch(Function & function,Handler &)
```

AST · строки 396–399

```
398 Вызывает executor_.execute(static_cast<Function&&>(function))
```

<a id="sym-2073812"></a>

## asio::detail::handler_work::handler_work

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 417 · function

```
asio::detail::handler_work::handler_work(Handler & handler,const IoExecutor & io_ex)
```

AST · строки 417–422

```
418 Инициализирует — : base1_type(0, 0, io_ex), base2_type(base1_type::owns_work(), asio::get_associated_executor(handler, io_ex), io_ex)
421 Пустое тело функции.
```

<a id="sym-2073813"></a>

## asio::detail::handler_work::complete

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 425 · function

```
void asio::detail::handler_work::complete(Function & function,Handler & handler)
```

AST · строки 425–438

```
427 Если (!base1_type::owns_work() && !base2_type::owns_work())
432   Вызывает static_cast<Function&&>(function)()
434 Иначе
436   Вызывает base2_type::dispatch(function, handler)
```

<a id="sym-2073814"></a>

## asio::detail::handler_work::handler_work

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 456 · function

```
asio::detail::handler_work::handler_work(Handler &,const IoExecutor & io_ex)
```

AST · строки 456–459

```
457 Инициализирует — : base1_type(0, 0, io_ex)
458 Пустое тело функции.
```

<a id="sym-2073815"></a>

## asio::detail::handler_work::complete

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 462 · function

```
void asio::detail::handler_work::complete(Function & function,Handler & handler)
```

AST · строки 462–475

```
464 Если (!base1_type::owns_work())
469   Вызывает static_cast<Function&&>(function)()
471 Иначе
473   Вызывает base1_type::dispatch(function, handler)
```

<a id="sym-2073816"></a>

## asio::detail::immediate_handler_work::immediate_handler_work

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 484 · function

```
asio::detail::immediate_handler_work::immediate_handler_work(handler_work_type && w)
```

AST · строки 484–487

```
485 Инициализирует — : handler_work_(static_cast<handler_work_type&&>(w))
486 Пустое тело функции.
```

<a id="sym-2073817"></a>

## asio::detail::immediate_handler_work::complete

Source/ThirdParty/asio/1.30.2/asio/detail/handler_work.hpp, строка 490 · function

```
void asio::detail::immediate_handler_work::complete(Function & function,Handler & handler,const void * io_ex)
```

AST · строки 490–500

```
492 Операция — typedef associated_immediate_executor_t<Handler, IoExecutor> immediate_ex_type;
495 Объявляет — immediate_ex_type immediate_ex = (get_associated_immediate_executor)( handler, *static_cast<const IoExecutor*>(io_ex));
498 Вызывает (initiate_dispatch_with_executor<immediate_ex_type>(immediate_ex))( static_cast<Function&&>(function))
```

<a id="sym-2073818"></a>

## asio::detail::calculate_hash_value

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 33 · function

```
std::size_t asio::detail::calculate_hash_value(int i)
```

AST · строки 33–36

```
35 Возвращает static_cast<std::size_t>(i)
```

<a id="sym-2073819"></a>

## asio::detail::calculate_hash_value

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 38 · function

```
std::size_t asio::detail::calculate_hash_value(void * p)
```

AST · строки 38–42

```
40 Возвращает reinterpret_cast<std::size_t>(p) + (reinterpret_cast<std::size_t>(p) >> 3)
```

<a id="sym-2073820"></a>

## asio::detail::calculate_hash_value

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 45 · function

```
std::size_t asio::detail::calculate_hash_value(SOCKET s)
```

AST · строки 45–48

```
47 Возвращает static_cast<std::size_t>(s)
```

<a id="sym-2073821"></a>

## asio::detail::hash_map::hash_map

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 67 · function

```
asio::detail::hash_map::hash_map()
```

AST · строки 67–72

```
68 Инициализирует — : size_(0), buckets_(0), num_buckets_(0)
71 Пустое тело функции.
```

<a id="sym-2073822"></a>

## asio::detail::hash_map::~hash_map

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 75 · function

```
asio::detail::hash_map::~hash_map()
```

AST · строки 75–78

```
77 Операция — delete[] buckets_
```

<a id="sym-2073823"></a>

## asio::detail::hash_map::begin

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 81 · function

```
iterator asio::detail::hash_map::begin()
```

Возвращает результат values_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает values_.begin()
```

<a id="sym-2073824"></a>

## asio::detail::hash_map::begin

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 87 · function

```
const_iterator asio::detail::hash_map::begin() const
```

Возвращает результат values_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает values_.begin()
```

<a id="sym-2073825"></a>

## asio::detail::hash_map::end

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 93 · function

```
iterator asio::detail::hash_map::end()
```

Возвращает результат values_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает values_.end()
```

<a id="sym-2073826"></a>

## asio::detail::hash_map::end

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 99 · function

```
const_iterator asio::detail::hash_map::end() const
```

Возвращает результат values_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает values_.end()
```

<a id="sym-2073827"></a>

## asio::detail::hash_map::empty

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 105 · function

```
bool asio::detail::hash_map::empty() const
```

Возвращает результат values_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает values_.empty()
```

<a id="sym-2073828"></a>

## asio::detail::hash_map::find

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 111 · function

```
iterator asio::detail::hash_map::find(const K & k)
```

AST · строки 111–129

```
113 Если (num_buckets_)
115   Объявляет — size_t bucket = calculate_hash_value(k) % num_buckets_;
116   Объявляет — iterator it = buckets_[bucket].first;
117   Если (it == values_.end())
118     Возвращает values_.end()
119   Объявляет — iterator end_it = buckets_[bucket].last;
120   Операция — ++end_it
121   Цикл с условием — while (it != end_it)
123     Если (it->first == k)
124       Возвращает it
125     Операция — ++it
128 Возвращает values_.end()
```

<a id="sym-2073829"></a>

## asio::detail::hash_map::find

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 132 · function

```
const_iterator asio::detail::hash_map::find(const K & k) const
```

AST · строки 132–150

```
134 Если (num_buckets_)
136   Объявляет — size_t bucket = calculate_hash_value(k) % num_buckets_;
137   Объявляет — const_iterator it = buckets_[bucket].first;
138   Если (it == values_.end())
139     Возвращает it
140   Объявляет — const_iterator end_it = buckets_[bucket].last;
141   Операция — ++end_it
142   Цикл с условием — while (it != end_it)
144     Если (it->first == k)
145       Возвращает it
146     Операция — ++it
149 Возвращает values_.end()
```

<a id="sym-2073830"></a>

## asio::detail::hash_map::insert

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 153 · function

```
std::pair<iterator,bool> asio::detail::hash_map::insert(const value_type & v)
```

AST · строки 153–177

```
155 Если (size_ + 1 >= num_buckets_)
156   Вызывает rehash(hash_size(size_ + 1))
157 Объявляет — size_t bucket = calculate_hash_value(v.first) % num_buckets_;
158 Объявляет — iterator it = buckets_[bucket].first;
159 Если (it == values_.end())
161   Записывает в buckets_[bucket].first значение buckets_[bucket].last = values_insert(values_.end(), v)
163   Операция — ++size_
164   Возвращает std::pair<iterator, bool>(buckets_[bucket].last, true)
166 Объявляет — iterator end_it = buckets_[bucket].last;
167 Операция — ++end_it
168 Цикл с условием — while (it != end_it)
170   Если (it->first == v.first)
171     Возвращает std::pair<iterator, bool>(it, false)
172   Операция — ++it
174 Записывает в buckets_[bucket].last значение values_insert(end_it, v)
175 Операция — ++size_
176 Возвращает std::pair<iterator, bool>(buckets_[bucket].last, true)
```

<a id="sym-2073831"></a>

## asio::detail::hash_map::erase

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 180 · function

```
void asio::detail::hash_map::erase(iterator it)
```

AST · строки 180–197

```
182 Вызывает ASIO_ASSERT(it != values_.end())
183 Вызывает ASIO_ASSERT(num_buckets_ != 0)
185 Объявляет — size_t bucket = calculate_hash_value(it->first) % num_buckets_;
186 Объявляет — bool is_first = (it == buckets_[bucket].first);
187 Объявляет — bool is_last = (it == buckets_[bucket].last);
188 Если (is_first && is_last)
189   Записывает в buckets_[bucket].first значение buckets_[bucket].last = values_.end()
190 Иначе
190   Если (is_first)
191     Операция — ++buckets_[bucket].first
192   Иначе
192     Если (is_last)
193       Операция — --buckets_[bucket].last
195 Вызывает values_erase(it)
196 Операция — --size_
```

<a id="sym-2073832"></a>

## asio::detail::hash_map::erase

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 200 · function

```
void asio::detail::hash_map::erase(const K & k)
```

AST · строки 200–205

```
202 Объявляет — iterator it = find(k);
203 Если (it != values_.end())
204   Вызывает erase(it)
```

<a id="sym-2073833"></a>

## asio::detail::hash_map::clear

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 208 · function

```
void asio::detail::hash_map::clear()
```

AST · строки 208–218

```
211 Вызывает values_.clear()
212 Записывает в size_ значение 0
215 Объявляет — iterator end_it = values_.end();
216 Цикл — for (size_t i = 0; i < num_buckets_; ++i)
217   Записывает в buckets_[i].first значение buckets_[i].last = end_it
```

<a id="sym-2073834"></a>

## asio::detail::hash_map::hash_size

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 222 · function

```
std::size_t asio::detail::hash_map::hash_size(std::size_t num_elems)
```

AST с фрагментами · строки 222–239

```
224 Фрагмент с неоднозначным синтаксисом — static std::size_t sizes[] = {
226 Ветка препроцессора — #if defined(ASIO_HASH_MAP_BUCKETS)
227   Операция — ASIO_HASH_MAP_BUCKETS
228   Ветка препроцессора — #else // ASIO_HASH_MAP_BUCKETS
229     Операция — 3, 13, 23, 53, 97, 193, 389, 769, 1543, 3079, 6151, 12289, 24593, 49157, 98317, 196613, 393241, 786433, 1572869, 3145739, 6291469, 12582917, 25165843
234     Объявляет — const std::size_t nth_size = sizeof(sizes) / sizeof(std::size_t) - 1;
235     Цикл — for (std::size_t i = 0; i < nth_size; ++i)
236       Если (num_elems < sizes[i])
237         Возвращает sizes[i]
238     Возвращает sizes[nth_size]
```

<a id="sym-2073835"></a>

## asio::detail::hash_map::rehash

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 242 · function

```
void asio::detail::hash_map::rehash(std::size_t num_buckets)
```

AST · строки 242–277

```
244 Если (num_buckets == num_buckets_)
245   Завершает вызов без значения
246 Вызывает ASIO_ASSERT(num_buckets != 0)
248 Объявляет — iterator end_iter = values_.end();
251 Объявляет — bucket_type* tmp = new bucket_type[num_buckets];
252 Операция — delete[] buckets_
253 Записывает в buckets_ значение tmp
254 Записывает в num_buckets_ значение num_buckets
255 Цикл — for (std::size_t i = 0; i < num_buckets_; ++i)
256   Записывает в buckets_[i].first значение buckets_[i].last = end_iter
259 Объявляет — iterator iter = values_.begin();
260 Цикл с условием — while (iter != end_iter)
262   Объявляет — std::size_t bucket = calculate_hash_value(iter->first) % num_buckets_;
263   Если (buckets_[bucket].last == end_iter)
265     Записывает в buckets_[bucket].first значение buckets_[bucket].last = iter++
267   Иначе
267     Если (++buckets_[bucket].last == iter)
269       Операция — ++iter
271     Иначе
273       Вызывает values_.splice(buckets_[bucket].last, values_, iter++)
274       Операция — --buckets_[bucket].last
```

<a id="sym-2073836"></a>

## asio::detail::hash_map::values_insert

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 281 · function

```
iterator asio::detail::hash_map::values_insert(iterator it,const value_type & v)
```

AST · строки 281–293

```
283 Если (spares_.empty())
285   Возвращает values_.insert(it, v)
287 Иначе
289   Записывает в spares_.front() значение v
290   Вызывает values_.splice(it, spares_, spares_.begin())
291   Возвращает --it
```

<a id="sym-2073837"></a>

## asio::detail::hash_map::values_erase

Source/ThirdParty/asio/1.30.2/asio/detail/hash_map.hpp, строка 296 · function

```
void asio::detail::hash_map::values_erase(iterator it)
```

AST · строки 296–300

```
298 Записывает в *it значение value_type()
299 Вызывает spares_.splice(spares_.begin(), values_, it)
```

<a id="sym-2073838"></a>

## asio::detail::winrt_buffer_impl::winrt_buffer_impl

Source/ThirdParty/asio/1.30.2/asio/detail/impl/buffer_sequence_adapter.ipp, строка 40 · function

```
asio::detail::winrt_buffer_impl::winrt_buffer_impl(const asio::const_buffer & b)
```

AST · строки 40–45

```
42 Записывает в bytes_ значение const_cast<byte*>(static_cast<const byte*>(b.data()))
43 Записывает в length_ значение b.size()
44 Записывает в capacity_ значение b.size()
```

<a id="sym-2073839"></a>

## asio::detail::winrt_buffer_impl::winrt_buffer_impl

Source/ThirdParty/asio/1.30.2/asio/detail/impl/buffer_sequence_adapter.ipp, строка 47 · function

```
asio::detail::winrt_buffer_impl::winrt_buffer_impl(const asio::mutable_buffer & b)
```

AST · строки 47–52

```
49 Записывает в bytes_ значение static_cast<byte*>(b.data())
50 Записывает в length_ значение 0
51 Записывает в capacity_ значение b.size()
```

<a id="sym-2073840"></a>

## asio::detail::winrt_buffer_impl::~winrt_buffer_impl

Source/ThirdParty/asio/1.30.2/asio/detail/impl/buffer_sequence_adapter.ipp, строка 54 · function

```
asio::detail::winrt_buffer_impl::~winrt_buffer_impl()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-2073841"></a>

## asio::detail::winrt_buffer_impl::Buffer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/buffer_sequence_adapter.ipp, строка 58 · function

```
STDMETHODIMP asio::detail::winrt_buffer_impl::Buffer(byte ** value)
```

AST · строки 58–62

```
60 Записывает в *value значение bytes_
61 Возвращает S_OK
```

<a id="sym-2073842"></a>

## asio::detail::winrt_buffer_impl::get_Capacity

Source/ThirdParty/asio/1.30.2/asio/detail/impl/buffer_sequence_adapter.ipp, строка 64 · function

```
STDMETHODIMP asio::detail::winrt_buffer_impl::get_Capacity(UINT32 * value)
```

AST · строки 64–68

```
66 Записывает в *value значение capacity_
67 Возвращает S_OK
```

<a id="sym-2073843"></a>

## asio::detail::winrt_buffer_impl::get_Length

Source/ThirdParty/asio/1.30.2/asio/detail/impl/buffer_sequence_adapter.ipp, строка 70 · function

```
STDMETHODIMP asio::detail::winrt_buffer_impl::get_Length(UINT32 * value)
```

AST · строки 70–74

```
72 Записывает в *value значение length_
73 Возвращает S_OK
```

<a id="sym-2073844"></a>

## asio::detail::winrt_buffer_impl::put_Length

Source/ThirdParty/asio/1.30.2/asio/detail/impl/buffer_sequence_adapter.ipp, строка 76 · function

```
STDMETHODIMP asio::detail::winrt_buffer_impl::put_Length(UINT32 value)
```

AST · строки 76–82

```
78 Если (value > capacity_)
79   Возвращает E_INVALIDARG
80 Записывает в length_ значение value
81 Возвращает S_OK
```

<a id="sym-2073845"></a>

## asio::detail::buffer_sequence_adapter_base::init_native_buffer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/buffer_sequence_adapter.ipp, строка 90 · function

```
void asio::detail::buffer_sequence_adapter_base::init_native_buffer(buffer_sequence_adapter_base::native_buffer_type & buf,const asio::mutable_buffer & buffer)
```

AST с фрагментами · строки 90–98

```
94 Вызывает std::memset(&buf, 0, sizeof(native_buffer_type))
95 Объявляет — Microsoft::WRL::ComPtr<IInspectable> insp = Microsoft::WRL::Make<winrt_buffer_impl>(buffer);
97 Записывает в buf значение reinterpret_cast<Windows::Storage::Streams::IBuffer^>(insp.Get())
```

<a id="sym-2073846"></a>

## asio::detail::buffer_sequence_adapter_base::init_native_buffer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/buffer_sequence_adapter.ipp, строка 100 · function

```
void asio::detail::buffer_sequence_adapter_base::init_native_buffer(buffer_sequence_adapter_base::native_buffer_type & buf,const asio::const_buffer & buffer)
```

AST с фрагментами · строки 100–109

```
104 Вызывает std::memset(&buf, 0, sizeof(native_buffer_type))
105 Объявляет — Microsoft::WRL::ComPtr<IInspectable> insp = Microsoft::WRL::Make<winrt_buffer_impl>(buffer);
107 Операция — Platform::Object^ buf_obj = reinterpret_cast<Platform::Object^>(insp.Get())
108 Записывает в buf значение reinterpret_cast<Windows::Storage::Streams::IBuffer^>(insp.Get())
```

<a id="sym-2073847"></a>

## asio::detail::descriptor_ops::open

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 33 · function

```
int asio::detail::descriptor_ops::open(const char * path,int flags,asio::error_code & ec)
```

AST · строки 33–38

```
35 Объявляет — int result = ::open(path, flags);
36 Вызывает get_last_error(ec, result < 0)
37 Возвращает result
```

<a id="sym-2073848"></a>

## asio::detail::descriptor_ops::open

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 40 · function

```
int asio::detail::descriptor_ops::open(const char * path,int flags,unsigned mode,asio::error_code & ec)
```

AST · строки 40–46

```
43 Объявляет — int result = ::open(path, flags, mode);
44 Вызывает get_last_error(ec, result < 0)
45 Возвращает result
```

<a id="sym-2073849"></a>

## asio::detail::descriptor_ops::close

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 48 · function

```
int asio::detail::descriptor_ops::close(int d,state_type & state,asio::error_code & ec)
```

AST с фрагментами · строки 48–100

```
50 Объявляет — int result = 0;
51 Если (d != -1)
53   Записывает в result значение ::close(d)
54   Вызывает get_last_error(ec, result < 0)
56   Если (result != 0 && (ec == asio::error::would_block || ec == asio::error::try_again))
66     Ветка препроцессора — #if defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
67       Объявляет — int flags = ::fcntl(d, F_GETFL, 0);
68       Если (flags >= 0)
69         Вызывает ::fcntl(d, F_SETFL, flags & ~O_NONBLOCK)
70       Ветка препроцессора — #else // defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
71         Объявляет — ioctl_arg_type arg = 0;
72         Ветка препроцессора — # if defined(ENOTTY) || defined(ENOTCAPABLE)
73           Записывает в result значение ::ioctl(d, FIONBIO, &arg)
74           Вызывает get_last_error(ec, result < 0)
75           Фрагмент с неоднозначным синтаксисом — if (false
76           Ветка препроцессора — # if defined(ENOTTY)
77             Операция — || ec.value() == ENOTTY
79           Ветка препроцессора — # if defined(ENOTCAPABLE)
80             Операция — || ec.value() == ENOTCAPABLE # endif // defined(ENOTCAPABLE) ) { int flags = ::fcntl(d, F_GETFL, 0)
85             Если (flags >= 0)
86               Вызывает ::fcntl(d, F_SETFL, flags & ~O_NONBLOCK)
87             Фрагмент с неоднозначным синтаксисом — }
88             Ветка препроцессора — # else // defined(ENOTTY) || defined(ENOTCAPABLE)
89               Вызывает ::ioctl(d, FIONBIO, &arg)
92         Обновляет state операцией &= с ~non_blocking
94         Записывает в result значение ::close(d)
95         Вызывает get_last_error(ec, result < 0)
99 Возвращает result
```

<a id="sym-2073850"></a>

## asio::detail::descriptor_ops::set_user_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 102 · function

```
bool asio::detail::descriptor_ops::set_user_non_blocking(int d,state_type & state,bool value,asio::error_code & ec)
```

AST с фрагментами · строки 102–161

```
105 Если (d == -1)
107   Записывает в ec значение asio::error::bad_descriptor
108   Возвращает false
111 Ветка препроцессора — #if defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
112   Объявляет — int result = ::fcntl(d, F_GETFL, 0);
113   Вызывает get_last_error(ec, result < 0)
114   Если (result >= 0)
116     Объявляет — int flag = (value ? (result | O_NONBLOCK) : (result & ~O_NONBLOCK));
117     Записывает в result значение ::fcntl(d, F_SETFL, flag)
118     Вызывает get_last_error(ec, result < 0)
120   Ветка препроцессора — #else // defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
121     Объявляет — ioctl_arg_type arg = (value ? 1 : 0);
122     Объявляет — int result = ::ioctl(d, FIONBIO, &arg);
123     Вызывает get_last_error(ec, result < 0)
124     Ветка препроцессора — # if defined(ENOTTY) || defined(ENOTCAPABLE)
125       Фрагмент с неоднозначным синтаксисом — if (false
126       Ветка препроцессора — # if defined(ENOTTY)
127         Операция — || ec.value() == ENOTTY
129       Ветка препроцессора — # if defined(ENOTCAPABLE)
130         Операция — || ec.value() == ENOTCAPABLE # endif // defined(ENOTCAPABLE) ) { result = ::fcntl(d, F_GETFL, 0)
135         Вызывает get_last_error(ec, result < 0)
136         Если (result >= 0)
138           Объявляет — int flag = (value ? (result | O_NONBLOCK) : (result & ~O_NONBLOCK));
139           Записывает в result значение ::fcntl(d, F_SETFL, flag)
140           Вызывает get_last_error(ec, result < 0)
142         Фрагмент с неоднозначным синтаксисом — }
146     Если (result >= 0)
148       Если (value)
149         Обновляет state операцией |= с user_set_non_blocking
150       Иначе
155         Обновляет state операцией &= с ~(user_set_non_blocking | internal_non_blocking)
157       Возвращает true
160     Возвращает false
```

<a id="sym-2073851"></a>

## asio::detail::descriptor_ops::set_internal_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 163 · function

```
bool asio::detail::descriptor_ops::set_internal_non_blocking(int d,state_type & state,bool value,asio::error_code & ec)
```

AST с фрагментами · строки 163–226

```
166 Если (d == -1)
168   Записывает в ec значение asio::error::bad_descriptor
169   Возвращает false
172 Если (!value && (state & user_set_non_blocking))
177   Записывает в ec значение asio::error::invalid_argument
178   Возвращает false
181 Ветка препроцессора — #if defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
182   Объявляет — int result = ::fcntl(d, F_GETFL, 0);
183   Вызывает get_last_error(ec, result < 0)
184   Если (result >= 0)
186     Объявляет — int flag = (value ? (result | O_NONBLOCK) : (result & ~O_NONBLOCK));
187     Записывает в result значение ::fcntl(d, F_SETFL, flag)
188     Вызывает get_last_error(ec, result < 0)
190   Ветка препроцессора — #else // defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
191     Объявляет — ioctl_arg_type arg = (value ? 1 : 0);
192     Объявляет — int result = ::ioctl(d, FIONBIO, &arg);
193     Вызывает get_last_error(ec, result < 0)
194     Ветка препроцессора — # if defined(ENOTTY) || defined(ENOTCAPABLE)
195       Фрагмент с неоднозначным синтаксисом — if (false
196       Ветка препроцессора — # if defined(ENOTTY)
197         Операция — || ec.value() == ENOTTY
199       Ветка препроцессора — # if defined(ENOTCAPABLE)
200         Операция — || ec.value() == ENOTCAPABLE # endif // defined(ENOTCAPABLE) ) { result = ::fcntl(d, F_GETFL, 0)
205         Вызывает get_last_error(ec, result < 0)
206         Если (result >= 0)
208           Объявляет — int flag = (value ? (result | O_NONBLOCK) : (result & ~O_NONBLOCK));
209           Записывает в result значение ::fcntl(d, F_SETFL, flag)
210           Вызывает get_last_error(ec, result < 0)
212         Фрагмент с неоднозначным синтаксисом — }
216     Если (result >= 0)
218       Если (value)
219         Обновляет state операцией |= с internal_non_blocking
220       Иначе
221         Обновляет state операцией &= с ~internal_non_blocking
222       Возвращает true
225     Возвращает false
```

<a id="sym-2073852"></a>

## asio::detail::descriptor_ops::sync_read

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 228 · function

```
std::size_t asio::detail::descriptor_ops::sync_read(int d,state_type state,buf * bufs,std::size_t count,bool all_empty,asio::error_code & ec)
```

AST · строки 228–272

```
231 Если (d == -1)
233   Записывает в ec значение asio::error::bad_descriptor
234   Возвращает 0
238 Если (all_empty)
240   Вызывает asio::error::clear(ec)
241   Возвращает 0
245 Цикл — for (;;)
248   Объявляет — signed_size_type bytes = ::readv(d, bufs, static_cast<int>(count));
249   Вызывает get_last_error(ec, bytes < 0)
252   Если (bytes > 0)
253     Возвращает bytes
256   Если (bytes == 0)
258     Записывает в ec значение asio::error::eof
259     Возвращает 0
263   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
266     Возвращает 0
269   Если (descriptor_ops::poll_read(d, 0, ec) < 0)
270     Возвращает 0
```

<a id="sym-2073853"></a>

## asio::detail::descriptor_ops::sync_read1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 274 · function

```
std::size_t asio::detail::descriptor_ops::sync_read1(int d,state_type state,void * data,std::size_t size,asio::error_code & ec)
```

AST · строки 274–318

```
277 Если (d == -1)
279   Записывает в ec значение asio::error::bad_descriptor
280   Возвращает 0
284 Если (size == 0)
286   Вызывает asio::error::clear(ec)
287   Возвращает 0
291 Цикл — for (;;)
294   Объявляет — signed_size_type bytes = ::read(d, data, size);
295   Вызывает get_last_error(ec, bytes < 0)
298   Если (bytes > 0)
299     Возвращает bytes
302   Если (bytes == 0)
304     Записывает в ec значение asio::error::eof
305     Возвращает 0
309   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
312     Возвращает 0
315   Если (descriptor_ops::poll_read(d, 0, ec) < 0)
316     Возвращает 0
```

<a id="sym-2073854"></a>

## asio::detail::descriptor_ops::non_blocking_read

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 320 · function

```
bool asio::detail::descriptor_ops::non_blocking_read(int d,buf * bufs,std::size_t count,asio::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 320–356

```
323 Цикл — for (;;)
326   Объявляет — signed_size_type bytes = ::readv(d, bufs, static_cast<int>(count));
327   Вызывает get_last_error(ec, bytes < 0)
330   Если (bytes == 0)
332     Записывает в ec значение asio::error::eof
333     Возвращает true
337   Если (bytes > 0)
339     Записывает в bytes_transferred значение bytes
340     Возвращает true
344   Если (ec == asio::error::interrupted)
345     Переходит к следующей итерации — continue;
348   Если (ec == asio::error::would_block || ec == asio::error::try_again)
350     Возвращает false
353   Записывает в bytes_transferred значение 0
354   Возвращает true
```

<a id="sym-2073855"></a>

## asio::detail::descriptor_ops::non_blocking_read1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 358 · function

```
bool asio::detail::descriptor_ops::non_blocking_read1(int d,void * data,std::size_t size,asio::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 358–394

```
361 Цикл — for (;;)
364   Объявляет — signed_size_type bytes = ::read(d, data, size);
365   Вызывает get_last_error(ec, bytes < 0)
368   Если (bytes == 0)
370     Записывает в ec значение asio::error::eof
371     Возвращает true
375   Если (bytes > 0)
377     Записывает в bytes_transferred значение bytes
378     Возвращает true
382   Если (ec == asio::error::interrupted)
383     Переходит к следующей итерации — continue;
386   Если (ec == asio::error::would_block || ec == asio::error::try_again)
388     Возвращает false
391   Записывает в bytes_transferred значение 0
392   Возвращает true
```

<a id="sym-2073856"></a>

## asio::detail::descriptor_ops::sync_write

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 396 · function

```
std::size_t asio::detail::descriptor_ops::sync_write(int d,state_type state,const buf * bufs,std::size_t count,bool all_empty,asio::error_code & ec)
```

AST · строки 396–433

```
399 Если (d == -1)
401   Записывает в ec значение asio::error::bad_descriptor
402   Возвращает 0
406 Если (all_empty)
408   Вызывает asio::error::clear(ec)
409   Возвращает 0
413 Цикл — for (;;)
416   Объявляет — signed_size_type bytes = ::writev(d, bufs, static_cast<int>(count));
417   Вызывает get_last_error(ec, bytes < 0)
420   Если (bytes > 0)
421     Возвращает bytes
424   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
427     Возвращает 0
430   Если (descriptor_ops::poll_write(d, 0, ec) < 0)
431     Возвращает 0
```

<a id="sym-2073857"></a>

## asio::detail::descriptor_ops::sync_write1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 435 · function

```
std::size_t asio::detail::descriptor_ops::sync_write1(int d,state_type state,const void * data,std::size_t size,asio::error_code & ec)
```

AST · строки 435–472

```
438 Если (d == -1)
440   Записывает в ec значение asio::error::bad_descriptor
441   Возвращает 0
445 Если (size == 0)
447   Вызывает asio::error::clear(ec)
448   Возвращает 0
452 Цикл — for (;;)
455   Объявляет — signed_size_type bytes = ::write(d, data, size);
456   Вызывает get_last_error(ec, bytes < 0)
459   Если (bytes > 0)
460     Возвращает bytes
463   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
466     Возвращает 0
469   Если (descriptor_ops::poll_write(d, 0, ec) < 0)
470     Возвращает 0
```

<a id="sym-2073858"></a>

## asio::detail::descriptor_ops::non_blocking_write

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 474 · function

```
bool asio::detail::descriptor_ops::non_blocking_write(int d,const buf * bufs,std::size_t count,asio::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 474–503

```
477 Цикл — for (;;)
480   Объявляет — signed_size_type bytes = ::writev(d, bufs, static_cast<int>(count));
481   Вызывает get_last_error(ec, bytes < 0)
484   Если (bytes >= 0)
486     Записывает в bytes_transferred значение bytes
487     Возвращает true
491   Если (ec == asio::error::interrupted)
492     Переходит к следующей итерации — continue;
495   Если (ec == asio::error::would_block || ec == asio::error::try_again)
497     Возвращает false
500   Записывает в bytes_transferred значение 0
501   Возвращает true
```

<a id="sym-2073859"></a>

## asio::detail::descriptor_ops::non_blocking_write1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 505 · function

```
bool asio::detail::descriptor_ops::non_blocking_write1(int d,const void * data,std::size_t size,asio::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 505–534

```
508 Цикл — for (;;)
511   Объявляет — signed_size_type bytes = ::write(d, data, size);
512   Вызывает get_last_error(ec, bytes < 0)
515   Если (bytes >= 0)
517     Записывает в bytes_transferred значение bytes
518     Возвращает true
522   Если (ec == asio::error::interrupted)
523     Переходит к следующей итерации — continue;
526   Если (ec == asio::error::would_block || ec == asio::error::try_again)
528     Возвращает false
531   Записывает в bytes_transferred значение 0
532   Возвращает true
```

<a id="sym-2073860"></a>

## asio::detail::descriptor_ops::sync_read_at

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 538 · function

```
std::size_t asio::detail::descriptor_ops::sync_read_at(int d,state_type state,uint64_t offset,buf * bufs,std::size_t count,bool all_empty,asio::error_code & ec)
```

AST · строки 538–582

```
541 Если (d == -1)
543   Записывает в ec значение asio::error::bad_descriptor
544   Возвращает 0
548 Если (all_empty)
550   Вызывает asio::error::clear(ec)
551   Возвращает 0
555 Цикл — for (;;)
558   Объявляет — signed_size_type bytes = ::preadv(d, bufs, static_cast<int>(count), offset);
559   Вызывает get_last_error(ec, bytes < 0)
562   Если (bytes > 0)
563     Возвращает bytes
566   Если (bytes == 0)
568     Записывает в ec значение asio::error::eof
569     Возвращает 0
573   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
576     Возвращает 0
579   Если (descriptor_ops::poll_read(d, 0, ec) < 0)
580     Возвращает 0
```

<a id="sym-2073861"></a>

## asio::detail::descriptor_ops::sync_read_at1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 584 · function

```
std::size_t asio::detail::descriptor_ops::sync_read_at1(int d,state_type state,uint64_t offset,void * data,std::size_t size,asio::error_code & ec)
```

AST · строки 584–628

```
587 Если (d == -1)
589   Записывает в ec значение asio::error::bad_descriptor
590   Возвращает 0
594 Если (size == 0)
596   Вызывает asio::error::clear(ec)
597   Возвращает 0
601 Цикл — for (;;)
604   Объявляет — signed_size_type bytes = ::pread(d, data, size, offset);
605   Вызывает get_last_error(ec, bytes < 0)
608   Если (bytes > 0)
609     Возвращает bytes
612   Если (bytes == 0)
614     Записывает в ec значение asio::error::eof
615     Возвращает 0
619   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
622     Возвращает 0
625   Если (descriptor_ops::poll_read(d, 0, ec) < 0)
626     Возвращает 0
```

<a id="sym-2073862"></a>

## asio::detail::descriptor_ops::non_blocking_read_at

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 630 · function

```
bool asio::detail::descriptor_ops::non_blocking_read_at(int d,uint64_t offset,buf * bufs,std::size_t count,asio::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 630–666

```
633 Цикл — for (;;)
636   Объявляет — signed_size_type bytes = ::preadv(d, bufs, static_cast<int>(count), offset);
637   Вызывает get_last_error(ec, bytes < 0)
640   Если (bytes == 0)
642     Записывает в ec значение asio::error::eof
643     Возвращает true
647   Если (bytes > 0)
649     Записывает в bytes_transferred значение bytes
650     Возвращает true
654   Если (ec == asio::error::interrupted)
655     Переходит к следующей итерации — continue;
658   Если (ec == asio::error::would_block || ec == asio::error::try_again)
660     Возвращает false
663   Записывает в bytes_transferred значение 0
664   Возвращает true
```

<a id="sym-2073863"></a>

## asio::detail::descriptor_ops::non_blocking_read_at1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 668 · function

```
bool asio::detail::descriptor_ops::non_blocking_read_at1(int d,uint64_t offset,void * data,std::size_t size,asio::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 668–704

```
671 Цикл — for (;;)
674   Объявляет — signed_size_type bytes = ::pread(d, data, size, offset);
675   Вызывает get_last_error(ec, bytes < 0)
678   Если (bytes == 0)
680     Записывает в ec значение asio::error::eof
681     Возвращает true
685   Если (bytes > 0)
687     Записывает в bytes_transferred значение bytes
688     Возвращает true
692   Если (ec == asio::error::interrupted)
693     Переходит к следующей итерации — continue;
696   Если (ec == asio::error::would_block || ec == asio::error::try_again)
698     Возвращает false
701   Записывает в bytes_transferred значение 0
702   Возвращает true
```

<a id="sym-2073864"></a>

## asio::detail::descriptor_ops::sync_write_at

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 706 · function

```
std::size_t asio::detail::descriptor_ops::sync_write_at(int d,state_type state,uint64_t offset,const buf * bufs,std::size_t count,bool all_empty,asio::error_code & ec)
```

AST · строки 706–745

```
710 Если (d == -1)
712   Записывает в ec значение asio::error::bad_descriptor
713   Возвращает 0
717 Если (all_empty)
719   Вызывает asio::error::clear(ec)
720   Возвращает 0
724 Цикл — for (;;)
727   Объявляет — signed_size_type bytes = ::pwritev(d, bufs, static_cast<int>(count), offset);
729   Вызывает get_last_error(ec, bytes < 0)
732   Если (bytes > 0)
733     Возвращает bytes
736   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
739     Возвращает 0
742   Если (descriptor_ops::poll_write(d, 0, ec) < 0)
743     Возвращает 0
```

<a id="sym-2073865"></a>

## asio::detail::descriptor_ops::sync_write_at1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 747 · function

```
std::size_t asio::detail::descriptor_ops::sync_write_at1(int d,state_type state,uint64_t offset,const void * data,std::size_t size,asio::error_code & ec)
```

AST · строки 747–784

```
750 Если (d == -1)
752   Записывает в ec значение asio::error::bad_descriptor
753   Возвращает 0
757 Если (size == 0)
759   Вызывает asio::error::clear(ec)
760   Возвращает 0
764 Цикл — for (;;)
767   Объявляет — signed_size_type bytes = ::pwrite(d, data, size, offset);
768   Вызывает get_last_error(ec, bytes < 0)
771   Если (bytes > 0)
772     Возвращает bytes
775   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
778     Возвращает 0
781   Если (descriptor_ops::poll_write(d, 0, ec) < 0)
782     Возвращает 0
```

<a id="sym-2073866"></a>

## asio::detail::descriptor_ops::non_blocking_write_at

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 786 · function

```
bool asio::detail::descriptor_ops::non_blocking_write_at(int d,uint64_t offset,const buf * bufs,std::size_t count,asio::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 786–817

```
790 Цикл — for (;;)
793   Объявляет — signed_size_type bytes = ::pwritev(d, bufs, static_cast<int>(count), offset);
795   Вызывает get_last_error(ec, bytes < 0)
798   Если (bytes >= 0)
800     Записывает в bytes_transferred значение bytes
801     Возвращает true
805   Если (ec == asio::error::interrupted)
806     Переходит к следующей итерации — continue;
809   Если (ec == asio::error::would_block || ec == asio::error::try_again)
811     Возвращает false
814   Записывает в bytes_transferred значение 0
815   Возвращает true
```

<a id="sym-2073867"></a>

## asio::detail::descriptor_ops::non_blocking_write_at1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 819 · function

```
bool asio::detail::descriptor_ops::non_blocking_write_at1(int d,uint64_t offset,const void * data,std::size_t size,asio::error_code & ec,std::size_t & bytes_transferred)
```

AST · строки 819–849

```
823 Цикл — for (;;)
826   Объявляет — signed_size_type bytes = ::pwrite(d, data, size, offset);
827   Вызывает get_last_error(ec, bytes < 0)
830   Если (bytes >= 0)
832     Записывает в bytes_transferred значение bytes
833     Возвращает true
837   Если (ec == asio::error::interrupted)
838     Переходит к следующей итерации — continue;
841   Если (ec == asio::error::would_block || ec == asio::error::try_again)
843     Возвращает false
846   Записывает в bytes_transferred значение 0
847   Возвращает true
```

<a id="sym-2073868"></a>

## asio::detail::descriptor_ops::ioctl

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 853 · function

```
int asio::detail::descriptor_ops::ioctl(int d,state_type & state,long cmd,ioctl_arg_type * arg,asio::error_code & ec)
```

AST · строки 853–890

```
856 Если (d == -1)
858   Записывает в ec значение asio::error::bad_descriptor
859   Возвращает -1
862 Объявляет — int result = ::ioctl(d, cmd, arg);
863 Вызывает get_last_error(ec, result < 0)
865 Если (result >= 0)
873   Если (cmd == static_cast<long>(FIONBIO))
875     Если (*arg)
877       Обновляет state операцией |= с user_set_non_blocking
879     Иначе
884       Обновляет state операцией &= с ~(user_set_non_blocking | internal_non_blocking)
889 Возвращает result
```

<a id="sym-2073869"></a>

## asio::detail::descriptor_ops::fcntl

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 892 · function

```
int asio::detail::descriptor_ops::fcntl(int d,int cmd,asio::error_code & ec)
```

AST · строки 892–903

```
894 Если (d == -1)
896   Записывает в ec значение asio::error::bad_descriptor
897   Возвращает -1
900 Объявляет — int result = ::fcntl(d, cmd);
901 Вызывает get_last_error(ec, result < 0)
902 Возвращает result
```

<a id="sym-2073870"></a>

## asio::detail::descriptor_ops::fcntl

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 905 · function

```
int asio::detail::descriptor_ops::fcntl(int d,int cmd,long arg,asio::error_code & ec)
```

AST · строки 905–916

```
907 Если (d == -1)
909   Записывает в ec значение asio::error::bad_descriptor
910   Возвращает -1
913 Объявляет — int result = ::fcntl(d, cmd, arg);
914 Вызывает get_last_error(ec, result < 0)
915 Возвращает result
```

<a id="sym-2073871"></a>

## asio::detail::descriptor_ops::poll_read

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 918 · function

```
int asio::detail::descriptor_ops::poll_read(int d,state_type state,asio::error_code & ec)
```

AST · строки 918–937

```
920 Если (d == -1)
922   Записывает в ec значение asio::error::bad_descriptor
923   Возвращает -1
926 Объявляет — pollfd fds;
927 Записывает в fds.fd значение d
928 Записывает в fds.events значение POLLIN
929 Записывает в fds.revents значение 0
930 Объявляет — int timeout = (state & user_set_non_blocking) ? 0 : -1;
931 Объявляет — int result = ::poll(&fds, 1, timeout);
932 Вызывает get_last_error(ec, result < 0)
933 Если (result == 0)
934   Если (state & user_set_non_blocking)
935     Записывает в ec значение asio::error::would_block
936 Возвращает result
```

<a id="sym-2073872"></a>

## asio::detail::descriptor_ops::poll_write

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 939 · function

```
int asio::detail::descriptor_ops::poll_write(int d,state_type state,asio::error_code & ec)
```

AST · строки 939–958

```
941 Если (d == -1)
943   Записывает в ec значение asio::error::bad_descriptor
944   Возвращает -1
947 Объявляет — pollfd fds;
948 Записывает в fds.fd значение d
949 Записывает в fds.events значение POLLOUT
950 Записывает в fds.revents значение 0
951 Объявляет — int timeout = (state & user_set_non_blocking) ? 0 : -1;
952 Объявляет — int result = ::poll(&fds, 1, timeout);
953 Вызывает get_last_error(ec, result < 0)
954 Если (result == 0)
955   Если (state & user_set_non_blocking)
956     Записывает в ec значение asio::error::would_block
957 Возвращает result
```

<a id="sym-2073873"></a>

## asio::detail::descriptor_ops::poll_error

Source/ThirdParty/asio/1.30.2/asio/detail/impl/descriptor_ops.ipp, строка 960 · function

```
int asio::detail::descriptor_ops::poll_error(int d,state_type state,asio::error_code & ec)
```

AST · строки 960–979

```
962 Если (d == -1)
964   Записывает в ec значение asio::error::bad_descriptor
965   Возвращает -1
968 Объявляет — pollfd fds;
969 Записывает в fds.fd значение d
970 Записывает в fds.events значение POLLPRI | POLLERR | POLLHUP
971 Записывает в fds.revents значение 0
972 Объявляет — int timeout = (state & user_set_non_blocking) ? 0 : -1;
973 Объявляет — int result = ::poll(&fds, 1, timeout);
974 Вызывает get_last_error(ec, result < 0)
975 Если (result == 0)
976   Если (state & user_set_non_blocking)
977     Записывает в ec значение asio::error::would_block
978 Возвращает result
```

<a id="sym-2073874"></a>

## asio::detail::dev_poll_reactor::post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.hpp, строка 29 · function

```
void asio::detail::dev_poll_reactor::post_immediate_completion(operation * op,bool is_continuation) const
```

Передаёт управление scheduler_.post_immediate_completion с аргументами op, is_continuation. Сам вызов записан как отдельная инструкция.

AST · строки 29–33

```
32 Вызывает scheduler_.post_immediate_completion(op, is_continuation)
```

<a id="sym-2073875"></a>

## asio::detail::dev_poll_reactor::add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.hpp, строка 36 · function

```
void asio::detail::dev_poll_reactor::add_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_add_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает do_add_timer_queue(queue)
```

<a id="sym-2073876"></a>

## asio::detail::dev_poll_reactor::remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.hpp, строка 42 · function

```
void asio::detail::dev_poll_reactor::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_remove_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает do_remove_timer_queue(queue)
```

<a id="sym-2073877"></a>

## asio::detail::dev_poll_reactor::schedule_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.hpp, строка 48 · function

```
void asio::detail::dev_poll_reactor::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

AST · строки 48–64

```
52 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
54 Если (shutdown_)
56   Вызывает scheduler_.post_immediate_completion(op, false)
57   Завершает вызов без значения
60 Объявляет — bool earliest = queue.enqueue_timer(time, timer, op);
61 Вызывает scheduler_.work_started()
62 Если (earliest)
63   Вызывает interrupter_.interrupt()
```

<a id="sym-2073878"></a>

## asio::detail::dev_poll_reactor::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.hpp, строка 67 · function

```
std::size_t asio::detail::dev_poll_reactor::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled)
```

AST · строки 67–77

```
71 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
72 Объявляет — op_queue<operation> ops;
73 Объявляет — std::size_t n = queue.cancel_timer(timer, ops, max_cancelled);
74 Вызывает lock.unlock()
75 Вызывает scheduler_.post_deferred_completions(ops)
76 Возвращает n
```

<a id="sym-2073879"></a>

## asio::detail::dev_poll_reactor::cancel_timer_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.hpp, строка 80 · function

```
void asio::detail::dev_poll_reactor::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

AST · строки 80–89

```
84 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
85 Объявляет — op_queue<operation> ops;
86 Вызывает queue.cancel_timer_by_key(timer, ops, cancellation_key)
87 Вызывает lock.unlock()
88 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2073880"></a>

## asio::detail::dev_poll_reactor::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.hpp, строка 92 · function

```
void asio::detail::dev_poll_reactor::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

AST · строки 92–102

```
96 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
97 Объявляет — op_queue<operation> ops;
98 Вызывает queue.cancel_timer(target, ops)
99 Вызывает queue.move_timer(target, source)
100 Вызывает lock.unlock()
101 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2073881"></a>

## asio::detail::dev_poll_reactor::dev_poll_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 33 · function

```
asio::detail::dev_poll_reactor::dev_poll_reactor(asio::execution_context & ctx)
```

AST · строки 33–47

```
34 Инициализирует — : asio::detail::execution_context_service_base<dev_poll_reactor>(ctx), scheduler_(use_service<scheduler>(ctx)), mutex_(), dev_poll_fd_(do_dev_poll_create()), interrupter_(), shutdown_(false)
42 Объявляет — ::pollfd ev = { 0, 0, 0 };
43 Записывает в ev.fd значение interrupter_.read_descriptor()
44 Записывает в ev.events значение POLLIN | POLLERR
45 Записывает в ev.revents значение 0
46 Вызывает ::write(dev_poll_fd_, &ev, sizeof(ev))
```

<a id="sym-2073882"></a>

## asio::detail::dev_poll_reactor::~dev_poll_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 49 · function

```
asio::detail::dev_poll_reactor::~dev_poll_reactor()
```

AST · строки 49–53

```
51 Вызывает shutdown()
52 Вызывает ::close(dev_poll_fd_)
```

<a id="sym-2073883"></a>

## asio::detail::dev_poll_reactor::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 55 · function

```
void asio::detail::dev_poll_reactor::shutdown()
```

AST · строки 55–69

```
57 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
58 Записывает в shutdown_ значение true
59 Вызывает lock.unlock()
61 Объявляет — op_queue<operation> ops;
63 Цикл — for (int i = 0; i < max_ops; ++i)
64   Вызывает op_queue_[i].get_all_operations(ops)
66 Вызывает timer_queues_.get_all_timers(ops)
68 Вызывает scheduler_.abandon_operations(ops)
```

<a id="sym-2073884"></a>

## asio::detail::dev_poll_reactor::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 71 · function

```
void asio::detail::dev_poll_reactor::notify_fork(asio::execution_context::fork_event fork_ev)
```

AST · строки 71–113

```
74 Если (fork_ev == asio::execution_context::fork_child)
76   Объявляет — detail::mutex::scoped_lock lock(mutex_);
78   Если (dev_poll_fd_ != -1)
79     Вызывает ::close(dev_poll_fd_)
80   Записывает в dev_poll_fd_ значение -1
81   Записывает в dev_poll_fd_ значение do_dev_poll_create()
83   Вызывает interrupter_.recreate()
86   Объявляет — ::pollfd ev = { 0, 0, 0 };
87   Записывает в ev.fd значение interrupter_.read_descriptor()
88   Записывает в ev.events значение POLLIN | POLLERR
89   Записывает в ev.revents значение 0
90   Вызывает ::write(dev_poll_fd_, &ev, sizeof(ev))
94   Цикл — for (int i = 0; i < max_ops; ++i)
96     Объявляет — reactor_op_queue<socket_type>::iterator iter = op_queue_[i].begin();
97     Объявляет — reactor_op_queue<socket_type>::iterator end = op_queue_[i].end();
98     Цикл — for (; iter != end; ++iter)
100       Объявляет — ::pollfd& pending_ev = add_pending_event_change(iter->first);
101       Обновляет pending_ev.events операцией |= с POLLERR | POLLHUP
102       Выбор ветви — switch (i)
104         Ветка read_op
104           Обновляет pending_ev.events операцией |= с POLLIN
104           Выходит из ближайшего цикла или switch — break;
105         Ветка write_op
105           Обновляет pending_ev.events операцией |= с POLLOUT
105           Выходит из ближайшего цикла или switch — break;
106         Ветка except_op
106           Обновляет pending_ev.events операцией |= с POLLPRI
106           Выходит из ближайшего цикла или switch — break;
107         Ветка default
107           Выходит из ближайшего цикла или switch — break;
111   Вызывает interrupter_.interrupt()
```

<a id="sym-2073885"></a>

## asio::detail::dev_poll_reactor::init_task

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 115 · function

```
void asio::detail::dev_poll_reactor::init_task()
```

Передаёт управление scheduler_.init_task без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает scheduler_.init_task()
```

<a id="sym-2073886"></a>

## asio::detail::dev_poll_reactor::register_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 120 · function

```
int asio::detail::dev_poll_reactor::register_descriptor(socket_type,per_descriptor_data &)
```

AST · строки 120–123

```
122 Возвращает 0
```

<a id="sym-2073887"></a>

## asio::detail::dev_poll_reactor::register_internal_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 125 · function

```
int asio::detail::dev_poll_reactor::register_internal_descriptor(int op_type,socket_type descriptor,per_descriptor_data &,reactor_op * op)
```

AST · строки 125–143

```
128 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
130 Вызывает op_queue_[op_type].enqueue_operation(descriptor, op)
131 Объявляет — ::pollfd& ev = add_pending_event_change(descriptor);
132 Записывает в ev.events значение POLLERR | POLLHUP
133 Выбор ветви — switch (op_type)
135   Ветка read_op
135     Обновляет ev.events операцией |= с POLLIN
135     Выходит из ближайшего цикла или switch — break;
136   Ветка write_op
136     Обновляет ev.events операцией |= с POLLOUT
136     Выходит из ближайшего цикла или switch — break;
137   Ветка except_op
137     Обновляет ev.events операцией |= с POLLPRI
137     Выходит из ближайшего цикла или switch — break;
138   Ветка default
138     Выходит из ближайшего цикла или switch — break;
140 Вызывает interrupter_.interrupt()
142 Возвращает 0
```

<a id="sym-2073888"></a>

## asio::detail::dev_poll_reactor::move_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 145 · function

```
void asio::detail::dev_poll_reactor::move_descriptor(socket_type,dev_poll_reactor::per_descriptor_data &,dev_poll_reactor::per_descriptor_data &)
```

AST · строки 145–149

```
148 Пустое тело функции.
```

<a id="sym-2073889"></a>

## asio::detail::dev_poll_reactor::call_post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 151 · function

```
void asio::detail::dev_poll_reactor::call_post_immediate_completion(operation * op,bool is_continuation,const void * self)
```

AST · строки 151–156

```
154 Вызывает static_cast<const dev_poll_reactor*>(self)->post_immediate_completion( op, is_continuation)
```

<a id="sym-2073890"></a>

## asio::detail::dev_poll_reactor::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 158 · function

```
void asio::detail::dev_poll_reactor::start_op(int op_type,socket_type descriptor,dev_poll_reactor::per_descriptor_data &,reactor_op * op,bool is_continuation,bool allow_speculative,void (* on_immediate)(operation *,bool,const void *),const void * immediate_arg)
```

AST · строки 158–205

```
164 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
166 Если (shutdown_)
168   Вызывает on_immediate(op, is_continuation, immediate_arg)
169   Завершает вызов без значения
172 Если (allow_speculative)
174   Если (op_type != read_op || !op_queue_[except_op].has_operation(descriptor))
176     Если (!op_queue_[op_type].has_operation(descriptor))
178       Если (op->perform())
180         Вызывает lock.unlock()
181         Вызывает on_immediate(op, is_continuation, immediate_arg)
182         Завершает вызов без значения
188 Объявляет — bool first = op_queue_[op_type].enqueue_operation(descriptor, op);
189 Вызывает scheduler_.work_started()
190 Если (first)
192   Объявляет — ::pollfd& ev = add_pending_event_change(descriptor);
193   Записывает в ev.events значение POLLERR | POLLHUP
194   Если (op_type == read_op || op_queue_[read_op].has_operation(descriptor))
196     Обновляет ev.events операцией |= с POLLIN
197   Если (op_type == write_op || op_queue_[write_op].has_operation(descriptor))
199     Обновляет ev.events операцией |= с POLLOUT
200   Если (op_type == except_op || op_queue_[except_op].has_operation(descriptor))
202     Обновляет ev.events операцией |= с POLLPRI
203   Вызывает interrupter_.interrupt()
```

<a id="sym-2073891"></a>

## asio::detail::dev_poll_reactor::cancel_ops

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 207 · function

```
void asio::detail::dev_poll_reactor::cancel_ops(socket_type descriptor,dev_poll_reactor::per_descriptor_data &)
```

AST · строки 207–212

```
210 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
211 Вызывает cancel_ops_unlocked(descriptor, asio::error::operation_aborted)
```

<a id="sym-2073892"></a>

## asio::detail::dev_poll_reactor::cancel_ops_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 214 · function

```
void asio::detail::dev_poll_reactor::cancel_ops_by_key(socket_type descriptor,dev_poll_reactor::per_descriptor_data &,int op_type,void * cancellation_key)
```

AST · строки 214–225

```
218 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
219 Объявляет — op_queue<operation> ops;
220 Объявляет — bool need_interrupt = op_queue_[op_type].cancel_operations_by_key( descriptor, ops, cancellation_key, asio::error::operation_aborted);
222 Вызывает scheduler_.post_deferred_completions(ops)
223 Если (need_interrupt)
224   Вызывает interrupter_.interrupt()
```

<a id="sym-2073893"></a>

## asio::detail::dev_poll_reactor::deregister_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 227 · function

```
void asio::detail::dev_poll_reactor::deregister_descriptor(socket_type descriptor,dev_poll_reactor::per_descriptor_data &,bool)
```

AST · строки 227–239

```
230 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
233 Объявляет — ::pollfd& ev = add_pending_event_change(descriptor);
234 Записывает в ev.events значение POLLREMOVE
235 Вызывает interrupter_.interrupt()
238 Вызывает cancel_ops_unlocked(descriptor, asio::error::operation_aborted)
```

<a id="sym-2073894"></a>

## asio::detail::dev_poll_reactor::deregister_internal_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 241 · function

```
void asio::detail::dev_poll_reactor::deregister_internal_descriptor(socket_type descriptor,dev_poll_reactor::per_descriptor_data &)
```

AST · строки 241–259

```
244 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
248 Объявляет — ::pollfd ev = { 0, 0, 0 };
249 Записывает в ev.fd значение descriptor
250 Записывает в ev.events значение POLLREMOVE
251 Записывает в ev.revents значение 0
252 Вызывает ::write(dev_poll_fd_, &ev, sizeof(ev))
255 Объявляет — op_queue<operation> ops;
256 Объявляет — asio::error_code ec;
257 Цикл — for (int i = 0; i < max_ops; ++i)
258   Вызывает op_queue_[i].cancel_operations(descriptor, ops, ec)
```

<a id="sym-2073895"></a>

## asio::detail::dev_poll_reactor::cleanup_descriptor_data

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 261 · function

```
void asio::detail::dev_poll_reactor::cleanup_descriptor_data(dev_poll_reactor::per_descriptor_data &)
```

AST · строки 261–264

```
263 Пустое тело функции.
```

<a id="sym-2073896"></a>

## asio::detail::dev_poll_reactor::run

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 266 · function

```
void asio::detail::dev_poll_reactor::run(long usec,op_queue<operation> & ops)
```

AST · строки 266–389

```
268 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
272 Если (usec == 0 && op_queue_[read_op].empty() && op_queue_[write_op].empty() && op_queue_[except_op].empty() && timer_queues_.all_empty())
274   Завершает вызов без значения
277 Объявляет — std::size_t events_size = sizeof(::pollfd) * pending_event_changes_.size();
278 Если (events_size > 0)
280   Записывает в errno значение 0
281   Объявляет — int result = ::write(dev_poll_fd_, &pending_event_changes_[0], events_size);
283   Если (result != static_cast<int>(events_size))
285     Объявляет — asio::error_code ec = asio::error_code( errno, asio::error::get_system_category());
287     Цикл — for (std::size_t i = 0; i < pending_event_changes_.size(); ++i)
289       Объявляет — int descriptor = pending_event_changes_[i].fd;
290       Цикл — for (int j = 0; j < max_ops; ++j)
291         Вызывает op_queue_[j].cancel_operations(descriptor, ops, ec)
294   Вызывает pending_event_changes_.clear()
295   Вызывает pending_event_change_index_.clear()
299 Объявляет — int timeout;
300 Если (usec == 0)
301   Записывает в timeout значение 0
302 Иначе
304   Записывает в timeout значение (usec < 0) ? -1 : ((usec - 1) / 1000 + 1)
305   Записывает в timeout значение get_timeout(timeout)
307 Вызывает lock.unlock()
310 Объявляет — ::pollfd events[128] = { { 0, 0, 0 } };
311 Объявляет — ::dvpoll dp = { 0, 0, 0 };
312 Записывает в dp.dp_fds значение events
313 Записывает в dp.dp_nfds значение 128
314 Записывает в dp.dp_timeout значение timeout
315 Объявляет — int num_events = ::ioctl(dev_poll_fd_, DP_POLL, &dp);
317 Вызывает lock.lock()
320 Цикл — for (int i = 0; i < num_events; ++i)
322   Объявляет — int descriptor = events[i].fd;
323   Если (descriptor == interrupter_.read_descriptor())
325     Вызывает interrupter_.reset()
327   Иначе
329     Объявляет — bool more_reads = false;
330     Объявляет — bool more_writes = false;
331     Объявляет — bool more_except = false;
335     Если (events[i].events & (POLLPRI | POLLERR | POLLHUP))
336       Записывает в more_except значение op_queue_[except_op].perform_operations(descriptor, ops)
338     Иначе
339       Записывает в more_except значение op_queue_[except_op].has_operation(descriptor)
341     Если (events[i].events & (POLLIN | POLLERR | POLLHUP))
342       Записывает в more_reads значение op_queue_[read_op].perform_operations(descriptor, ops)
343     Иначе
344       Записывает в more_reads значение op_queue_[read_op].has_operation(descriptor)
346     Если (events[i].events & (POLLOUT | POLLERR | POLLHUP))
347       Записывает в more_writes значение op_queue_[write_op].perform_operations(descriptor, ops)
348     Иначе
349       Записывает в more_writes значение op_queue_[write_op].has_operation(descriptor)
351     Если ((events[i].events & (POLLERR | POLLHUP)) != 0 && !more_except && !more_reads && !more_writes)
359       Объявляет — ::pollfd ev = { 0, 0, 0 };
360       Записывает в ev.fd значение descriptor
361       Записывает в ev.events значение POLLREMOVE
362       Записывает в ev.revents значение 0
363       Вызывает ::write(dev_poll_fd_, &ev, sizeof(ev))
365     Иначе
367       Объявляет — ::pollfd ev = { 0, 0, 0 };
368       Записывает в ev.fd значение descriptor
369       Записывает в ev.events значение POLLERR | POLLHUP
370       Если (more_reads)
371         Обновляет ev.events операцией |= с POLLIN
372       Если (more_writes)
373         Обновляет ev.events операцией |= с POLLOUT
374       Если (more_except)
375         Обновляет ev.events операцией |= с POLLPRI
376       Записывает в ev.revents значение 0
377       Объявляет — int result = ::write(dev_poll_fd_, &ev, sizeof(ev));
378       Если (result != sizeof(ev))
380         Объявляет — asio::error_code ec(errno, asio::error::get_system_category());
382         Цикл — for (int j = 0; j < max_ops; ++j)
383           Вызывает op_queue_[j].cancel_operations(descriptor, ops, ec)
388 Вызывает timer_queues_.get_ready_timers(ops)
```

<a id="sym-2073897"></a>

## asio::detail::dev_poll_reactor::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 391 · function

```
void asio::detail::dev_poll_reactor::interrupt()
```

Передаёт управление interrupter_.interrupt без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 391–394

```
393 Вызывает interrupter_.interrupt()
```

<a id="sym-2073898"></a>

## asio::detail::dev_poll_reactor::do_dev_poll_create

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 396 · function

```
int asio::detail::dev_poll_reactor::do_dev_poll_create()
```

AST · строки 396–406

```
398 Объявляет — int fd = ::open("/dev/poll", O_RDWR);
399 Если (fd == -1)
401   Объявляет — asio::error_code ec(errno, asio::error::get_system_category());
403   Вызывает asio::detail::throw_error(ec, "/dev/poll")
405 Возвращает fd
```

<a id="sym-2073899"></a>

## asio::detail::dev_poll_reactor::do_add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 408 · function

```
void asio::detail::dev_poll_reactor::do_add_timer_queue(timer_queue_base & queue)
```

AST · строки 408–412

```
410 Объявляет — mutex::scoped_lock lock(mutex_);
411 Вызывает timer_queues_.insert(&queue)
```

<a id="sym-2073900"></a>

## asio::detail::dev_poll_reactor::do_remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 414 · function

```
void asio::detail::dev_poll_reactor::do_remove_timer_queue(timer_queue_base & queue)
```

AST · строки 414–418

```
416 Объявляет — mutex::scoped_lock lock(mutex_);
417 Вызывает timer_queues_.erase(&queue)
```

<a id="sym-2073901"></a>

## asio::detail::dev_poll_reactor::get_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 420 · function

```
int asio::detail::dev_poll_reactor::get_timeout(int msec)
```

AST · строки 420–427

```
424 Объявляет — const int max_msec = 5 * 60 * 1000;
425 Возвращает timer_queues_.wait_duration_msec( (msec < 0 || max_msec < msec) ? max_msec : msec)
```

<a id="sym-2073902"></a>

## asio::detail::dev_poll_reactor::cancel_ops_unlocked

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 429 · function

```
void asio::detail::dev_poll_reactor::cancel_ops_unlocked(socket_type descriptor,const asio::error_code & ec)
```

AST · строки 429–440

```
432 Объявляет — bool need_interrupt = false;
433 Объявляет — op_queue<operation> ops;
434 Цикл — for (int i = 0; i < max_ops; ++i)
435   Записывает в need_interrupt значение op_queue_[i].cancel_operations( descriptor, ops, ec) || need_interrupt
437 Вызывает scheduler_.post_deferred_completions(ops)
438 Если (need_interrupt)
439   Вызывает interrupter_.interrupt()
```

<a id="sym-2073903"></a>

## asio::detail::dev_poll_reactor::add_pending_event_change

Source/ThirdParty/asio/1.30.2/asio/detail/impl/dev_poll_reactor.ipp, строка 442 · function

```
::pollfd & asio::detail::dev_poll_reactor::add_pending_event_change(int descriptor)
```

Границы Ctags · строки 442–460

```
444 Объявляет — hash_map<int, std::size_t>::iterator iter = pending_event_change_index_.find(descriptor);
446 Если (iter == pending_event_change_index_.end())
448   Объявляет — std::size_t index = pending_event_changes_.size();
449   Вызывает pending_event_changes_.reserve(pending_event_changes_.size() + 1)
450   Вызывает pending_event_change_index_.insert(std::make_pair(descriptor, index))
451   Вызывает pending_event_changes_.push_back(::pollfd())
452   Записывает в pending_event_changes_[index].fd значение descriptor
453   Записывает в pending_event_changes_[index].revents значение 0
454   Возвращает pending_event_changes_[index]
456 Иначе
458   Возвращает pending_event_changes_[iter->second]
```

<a id="sym-2073904"></a>

## asio::detail::epoll_reactor::post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.hpp, строка 27 · function

```
void asio::detail::epoll_reactor::post_immediate_completion(operation * op,bool is_continuation) const
```

Передаёт управление scheduler_.post_immediate_completion с аргументами op, is_continuation. Сам вызов записан как отдельная инструкция.

AST · строки 27–31

```
30 Вызывает scheduler_.post_immediate_completion(op, is_continuation)
```

<a id="sym-2073905"></a>

## asio::detail::epoll_reactor::add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.hpp, строка 34 · function

```
void asio::detail::epoll_reactor::add_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_add_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает do_add_timer_queue(queue)
```

<a id="sym-2073906"></a>

## asio::detail::epoll_reactor::remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.hpp, строка 40 · function

```
void asio::detail::epoll_reactor::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_remove_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает do_remove_timer_queue(queue)
```

<a id="sym-2073907"></a>

## asio::detail::epoll_reactor::schedule_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.hpp, строка 46 · function

```
void asio::detail::epoll_reactor::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

AST · строки 46–62

```
50 Объявляет — mutex::scoped_lock lock(mutex_);
52 Если (shutdown_)
54   Вызывает scheduler_.post_immediate_completion(op, false)
55   Завершает вызов без значения
58 Объявляет — bool earliest = queue.enqueue_timer(time, timer, op);
59 Вызывает scheduler_.work_started()
60 Если (earliest)
61   Вызывает update_timeout()
```

<a id="sym-2073908"></a>

## asio::detail::epoll_reactor::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.hpp, строка 65 · function

```
std::size_t asio::detail::epoll_reactor::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled)
```

AST · строки 65–75

```
69 Объявляет — mutex::scoped_lock lock(mutex_);
70 Объявляет — op_queue<operation> ops;
71 Объявляет — std::size_t n = queue.cancel_timer(timer, ops, max_cancelled);
72 Вызывает lock.unlock()
73 Вызывает scheduler_.post_deferred_completions(ops)
74 Возвращает n
```

<a id="sym-2073909"></a>

## asio::detail::epoll_reactor::cancel_timer_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.hpp, строка 78 · function

```
void asio::detail::epoll_reactor::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

AST · строки 78–87

```
82 Объявляет — mutex::scoped_lock lock(mutex_);
83 Объявляет — op_queue<operation> ops;
84 Вызывает queue.cancel_timer_by_key(timer, ops, cancellation_key)
85 Вызывает lock.unlock()
86 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2073910"></a>

## asio::detail::epoll_reactor::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.hpp, строка 90 · function

```
void asio::detail::epoll_reactor::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

AST · строки 90–100

```
94 Объявляет — mutex::scoped_lock lock(mutex_);
95 Объявляет — op_queue<operation> ops;
96 Вызывает queue.cancel_timer(target, ops)
97 Вызывает queue.move_timer(target, source)
98 Вызывает lock.unlock()
99 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2073911"></a>

## asio::detail::epoll_reactor::epoll_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 38 · function

```
asio::detail::epoll_reactor::epoll_reactor(asio::execution_context & ctx)
```

AST · строки 38–63

```
39 Инициализирует — : execution_context_service_base<epoll_reactor>(ctx), scheduler_(use_service<scheduler>(ctx)), mutex_(ASIO_CONCURRENCY_HINT_IS_LOCKING( REACTOR_REGISTRATION, scheduler_.concurrency_hint())), interrupter_(), epoll_fd_(do_epoll_create()), timer_fd_(do_timerfd_create()), shutdown_(false), registered_descriptors_mutex_(mutex_.enabled())
50 Объявляет — epoll_event ev = { 0, { 0 } };
51 Записывает в ev.events значение EPOLLIN | EPOLLERR | EPOLLET
52 Записывает в ev.data.ptr значение &interrupter_
53 Вызывает epoll_ctl(epoll_fd_, EPOLL_CTL_ADD, interrupter_.read_descriptor(), &ev)
54 Вызывает interrupter_.interrupt()
57 Если (timer_fd_ != -1)
59   Записывает в ev.events значение EPOLLIN | EPOLLERR
60   Записывает в ev.data.ptr значение &timer_fd_
61   Вызывает epoll_ctl(epoll_fd_, EPOLL_CTL_ADD, timer_fd_, &ev)
```

<a id="sym-2073912"></a>

## asio::detail::epoll_reactor::~epoll_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 65 · function

```
asio::detail::epoll_reactor::~epoll_reactor()
```

AST · строки 65–71

```
67 Если (epoll_fd_ != -1)
68   Вызывает close(epoll_fd_)
69 Если (timer_fd_ != -1)
70   Вызывает close(timer_fd_)
```

<a id="sym-2073913"></a>

## asio::detail::epoll_reactor::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 73 · function

```
void asio::detail::epoll_reactor::shutdown()
```

AST · строки 73–92

```
75 Объявляет — mutex::scoped_lock lock(mutex_);
76 Записывает в shutdown_ значение true
77 Вызывает lock.unlock()
79 Объявляет — op_queue<operation> ops;
81 Цикл с условием — while (descriptor_state* state = registered_descriptors_.first())
83   Цикл — for (int i = 0; i < max_ops; ++i)
84     Вызывает ops.push(state->op_queue_[i])
85   Записывает в state->shutdown_ значение true
86   Вызывает registered_descriptors_.free(state)
89 Вызывает timer_queues_.get_all_timers(ops)
91 Вызывает scheduler_.abandon_operations(ops)
```

<a id="sym-2073914"></a>

## asio::detail::epoll_reactor::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 94 · function

```
void asio::detail::epoll_reactor::notify_fork(asio::execution_context::fork_event fork_ev)
```

AST · строки 94–144

```
97 Если (fork_ev == asio::execution_context::fork_child)
99   Если (epoll_fd_ != -1)
100     Вызывает ::close(epoll_fd_)
101   Записывает в epoll_fd_ значение -1
102   Записывает в epoll_fd_ значение do_epoll_create()
104   Если (timer_fd_ != -1)
105     Вызывает ::close(timer_fd_)
106   Записывает в timer_fd_ значение -1
107   Записывает в timer_fd_ значение do_timerfd_create()
109   Вызывает interrupter_.recreate()
112   Объявляет — epoll_event ev = { 0, { 0 } };
113   Записывает в ev.events значение EPOLLIN | EPOLLERR | EPOLLET
114   Записывает в ev.data.ptr значение &interrupter_
115   Вызывает epoll_ctl(epoll_fd_, EPOLL_CTL_ADD, interrupter_.read_descriptor(), &ev)
116   Вызывает interrupter_.interrupt()
119   Если (timer_fd_ != -1)
121     Записывает в ev.events значение EPOLLIN | EPOLLERR
122     Записывает в ev.data.ptr значение &timer_fd_
123     Вызывает epoll_ctl(epoll_fd_, EPOLL_CTL_ADD, timer_fd_, &ev)
126   Вызывает update_timeout()
129   Объявляет — mutex::scoped_lock descriptors_lock(registered_descriptors_mutex_);
130   Цикл — for (descriptor_state* state = registered_descriptors_.first(); state != 0; state = state->next_)
133     Записывает в ev.events значение state->registered_events_
134     Записывает в ev.data.ptr значение state
135     Объявляет — int result = epoll_ctl(epoll_fd_, EPOLL_CTL_ADD, state->descriptor_, &ev);
136     Если (result != 0)
138       Объявляет — asio::error_code ec(errno, asio::error::get_system_category());
140       Вызывает asio::detail::throw_error(ec, "epoll re-registration")
```

<a id="sym-2073915"></a>

## asio::detail::epoll_reactor::init_task

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 146 · function

```
void asio::detail::epoll_reactor::init_task()
```

Передаёт управление scheduler_.init_task без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 146–149

```
148 Вызывает scheduler_.init_task()
```

<a id="sym-2073916"></a>

## asio::detail::epoll_reactor::register_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 151 · function

```
int asio::detail::epoll_reactor::register_descriptor(socket_type descriptor,epoll_reactor::per_descriptor_data & descriptor_data)
```

AST · строки 151–190

```
154 Записывает в descriptor_data значение allocate_descriptor_state()
156 Вызывает ASIO_HANDLER_REACTOR_REGISTRATION(( context(), static_cast<uintmax_t>(descriptor), reinterpret_cast<uintmax_t>(descriptor_data)))
161 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
163 Записывает в descriptor_data->reactor_ значение this
164 Записывает в descriptor_data->descriptor_ значение descriptor
165 Записывает в descriptor_data->shutdown_ значение false
166 Цикл — for (int i = 0; i < max_ops; ++i)
167   Записывает в descriptor_data->try_speculative_[i] значение true
170 Объявляет — epoll_event ev = { 0, { 0 } };
171 Записывает в ev.events значение EPOLLIN | EPOLLERR | EPOLLHUP | EPOLLPRI | EPOLLET
172 Записывает в descriptor_data->registered_events_ значение ev.events
173 Записывает в ev.data.ptr значение descriptor_data
174 Объявляет — int result = epoll_ctl(epoll_fd_, EPOLL_CTL_ADD, descriptor, &ev);
175 Если (result != 0)
177   Если (errno == EPERM)
183     Записывает в descriptor_data->registered_events_ значение 0
184     Возвращает 0
186   Возвращает errno
189 Возвращает 0
```

<a id="sym-2073917"></a>

## asio::detail::epoll_reactor::register_internal_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 192 · function

```
int asio::detail::epoll_reactor::register_internal_descriptor(int op_type,socket_type descriptor,epoll_reactor::per_descriptor_data & descriptor_data,reactor_op * op)
```

AST · строки 192–222

```
196 Записывает в descriptor_data значение allocate_descriptor_state()
198 Вызывает ASIO_HANDLER_REACTOR_REGISTRATION(( context(), static_cast<uintmax_t>(descriptor), reinterpret_cast<uintmax_t>(descriptor_data)))
203 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
205 Записывает в descriptor_data->reactor_ значение this
206 Записывает в descriptor_data->descriptor_ значение descriptor
207 Записывает в descriptor_data->shutdown_ значение false
208 Вызывает descriptor_data->op_queue_[op_type].push(op)
209 Цикл — for (int i = 0; i < max_ops; ++i)
210   Записывает в descriptor_data->try_speculative_[i] значение true
213 Объявляет — epoll_event ev = { 0, { 0 } };
214 Записывает в ev.events значение EPOLLIN | EPOLLERR | EPOLLHUP | EPOLLPRI | EPOLLET
215 Записывает в descriptor_data->registered_events_ значение ev.events
216 Записывает в ev.data.ptr значение descriptor_data
217 Объявляет — int result = epoll_ctl(epoll_fd_, EPOLL_CTL_ADD, descriptor, &ev);
218 Если (result != 0)
219   Возвращает errno
221 Возвращает 0
```

<a id="sym-2073918"></a>

## asio::detail::epoll_reactor::move_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 224 · function

```
void asio::detail::epoll_reactor::move_descriptor(socket_type,epoll_reactor::per_descriptor_data & target_descriptor_data,epoll_reactor::per_descriptor_data & source_descriptor_data)
```

AST · строки 224–230

```
228 Записывает в target_descriptor_data значение source_descriptor_data
229 Записывает в source_descriptor_data значение 0
```

<a id="sym-2073919"></a>

## asio::detail::epoll_reactor::call_post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 232 · function

```
void asio::detail::epoll_reactor::call_post_immediate_completion(operation * op,bool is_continuation,const void * self)
```

AST · строки 232–237

```
235 Вызывает static_cast<const epoll_reactor*>(self)->post_immediate_completion( op, is_continuation)
```

<a id="sym-2073920"></a>

## asio::detail::epoll_reactor::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 239 · function

```
void asio::detail::epoll_reactor::start_op(int op_type,socket_type descriptor,epoll_reactor::per_descriptor_data & descriptor_data,reactor_op * op,bool is_continuation,bool allow_speculative,void (* on_immediate)(operation *,bool,const void *),const void * immediate_arg)
```

AST · строки 239–329

```
245 Если (!descriptor_data)
247   Записывает в op->ec_ значение asio::error::bad_descriptor
248   Вызывает on_immediate(op, is_continuation, immediate_arg)
249   Завершает вызов без значения
252 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
254 Если (descriptor_data->shutdown_)
256   Вызывает on_immediate(op, is_continuation, immediate_arg)
257   Завершает вызов без значения
260 Если (descriptor_data->op_queue_[op_type].empty())
262   Если (allow_speculative && (op_type != read_op || descriptor_data->op_queue_[except_op].empty()))
266     Если (descriptor_data->try_speculative_[op_type])
268       Если (reactor_op::status status = op->perform())
270         Если (status == reactor_op::done_and_exhausted)
271           Если (descriptor_data->registered_events_ != 0)
272             Записывает в descriptor_data->try_speculative_[op_type] значение false
273         Вызывает descriptor_lock.unlock()
274         Вызывает on_immediate(op, is_continuation, immediate_arg)
275         Завершает вызов без значения
279     Если (descriptor_data->registered_events_ == 0)
281       Записывает в op->ec_ значение asio::error::operation_not_supported
282       Вызывает on_immediate(op, is_continuation, immediate_arg)
283       Завершает вызов без значения
286     Если (op_type == write_op)
288       Если ((descriptor_data->registered_events_ & EPOLLOUT) == 0)
290         Объявляет — epoll_event ev = { 0, { 0 } };
291         Записывает в ev.events значение descriptor_data->registered_events_ | EPOLLOUT
292         Записывает в ev.data.ptr значение descriptor_data
293         Если (epoll_ctl(epoll_fd_, EPOLL_CTL_MOD, descriptor, &ev) == 0)
295           Обновляет descriptor_data->registered_events_ операцией |= с ev.events
297         Иначе
299           Записывает в op->ec_ значение asio::error_code(errno, asio::error::get_system_category())
301           Вызывает on_immediate(op, is_continuation, immediate_arg)
302           Завершает вызов без значения
307   Иначе
307     Если (descriptor_data->registered_events_ == 0)
309       Записывает в op->ec_ значение asio::error::operation_not_supported
310       Вызывает on_immediate(op, is_continuation, immediate_arg)
311       Завершает вызов без значения
313     Иначе
315       Если (op_type == write_op)
317         Обновляет descriptor_data->registered_events_ операцией |= с EPOLLOUT
320       Объявляет — epoll_event ev = { 0, { 0 } };
321       Записывает в ev.events значение descriptor_data->registered_events_
322       Записывает в ev.data.ptr значение descriptor_data
323       Вызывает epoll_ctl(epoll_fd_, EPOLL_CTL_MOD, descriptor, &ev)
327 Вызывает descriptor_data->op_queue_[op_type].push(op)
328 Вызывает scheduler_.work_started()
```

<a id="sym-2073921"></a>

## asio::detail::epoll_reactor::cancel_ops

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 331 · function

```
void asio::detail::epoll_reactor::cancel_ops(socket_type,epoll_reactor::per_descriptor_data & descriptor_data)
```

AST · строки 331–353

```
334 Если (!descriptor_data)
335   Завершает вызов без значения
337 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
339 Объявляет — op_queue<operation> ops;
340 Цикл — for (int i = 0; i < max_ops; ++i)
342   Цикл с условием — while (reactor_op* op = descriptor_data->op_queue_[i].front())
344     Записывает в op->ec_ значение asio::error::operation_aborted
345     Вызывает descriptor_data->op_queue_[i].pop()
346     Вызывает ops.push(op)
350 Вызывает descriptor_lock.unlock()
352 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2073922"></a>

## asio::detail::epoll_reactor::cancel_ops_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 355 · function

```
void asio::detail::epoll_reactor::cancel_ops_by_key(socket_type,epoll_reactor::per_descriptor_data & descriptor_data,int op_type,void * cancellation_key)
```

AST · строки 355–382

```
359 Если (!descriptor_data)
360   Завершает вызов без значения
362 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
364 Объявляет — op_queue<operation> ops;
365 Объявляет — op_queue<reactor_op> other_ops;
366 Цикл с условием — while (reactor_op* op = descriptor_data->op_queue_[op_type].front())
368   Вызывает descriptor_data->op_queue_[op_type].pop()
369   Если (op->cancellation_key_ == cancellation_key)
371     Записывает в op->ec_ значение asio::error::operation_aborted
372     Вызывает ops.push(op)
374   Иначе
375     Вызывает other_ops.push(op)
377 Вызывает descriptor_data->op_queue_[op_type].push(other_ops)
379 Вызывает descriptor_lock.unlock()
381 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2073923"></a>

## asio::detail::epoll_reactor::deregister_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 384 · function

```
void asio::detail::epoll_reactor::deregister_descriptor(socket_type descriptor,epoll_reactor::per_descriptor_data & descriptor_data,bool closing)
```

AST · строки 384–436

```
387 Если (!descriptor_data)
388   Завершает вызов без значения
390 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
392 Если (!descriptor_data->shutdown_)
394   Если (closing)
399   Иначе
399     Если (descriptor_data->registered_events_ != 0)
401       Объявляет — epoll_event ev = { 0, { 0 } };
402       Вызывает epoll_ctl(epoll_fd_, EPOLL_CTL_DEL, descriptor, &ev)
405   Объявляет — op_queue<operation> ops;
406   Цикл — for (int i = 0; i < max_ops; ++i)
408     Цикл с условием — while (reactor_op* op = descriptor_data->op_queue_[i].front())
410       Записывает в op->ec_ значение asio::error::operation_aborted
411       Вызывает descriptor_data->op_queue_[i].pop()
412       Вызывает ops.push(op)
416   Записывает в descriptor_data->descriptor_ значение -1
417   Записывает в descriptor_data->shutdown_ значение true
419   Вызывает descriptor_lock.unlock()
421   Вызывает ASIO_HANDLER_REACTOR_DEREGISTRATION(( context(), static_cast<uintmax_t>(descriptor), reinterpret_cast<uintmax_t>(descriptor_data)))
425   Вызывает scheduler_.post_deferred_completions(ops)
430 Иначе
434   Записывает в descriptor_data значение 0
```

<a id="sym-2073924"></a>

## asio::detail::epoll_reactor::deregister_internal_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 438 · function

```
void asio::detail::epoll_reactor::deregister_internal_descriptor(socket_type descriptor,epoll_reactor::per_descriptor_data & descriptor_data)
```

AST · строки 438–473

```
441 Если (!descriptor_data)
442   Завершает вызов без значения
444 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
446 Если (!descriptor_data->shutdown_)
448   Объявляет — epoll_event ev = { 0, { 0 } };
449   Вызывает epoll_ctl(epoll_fd_, EPOLL_CTL_DEL, descriptor, &ev)
451   Объявляет — op_queue<operation> ops;
452   Цикл — for (int i = 0; i < max_ops; ++i)
453     Вызывает ops.push(descriptor_data->op_queue_[i])
455   Записывает в descriptor_data->descriptor_ значение -1
456   Записывает в descriptor_data->shutdown_ значение true
458   Вызывает descriptor_lock.unlock()
460   Вызывает ASIO_HANDLER_REACTOR_DEREGISTRATION(( context(), static_cast<uintmax_t>(descriptor), reinterpret_cast<uintmax_t>(descriptor_data)))
467 Иначе
471   Записывает в descriptor_data значение 0
```

<a id="sym-2073925"></a>

## asio::detail::epoll_reactor::cleanup_descriptor_data

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 475 · function

```
void asio::detail::epoll_reactor::cleanup_descriptor_data(per_descriptor_data & descriptor_data)
```

AST · строки 475–483

```
478 Если (descriptor_data)
480   Вызывает free_descriptor_state(descriptor_data)
481   Записывает в descriptor_data значение 0
```

<a id="sym-2073926"></a>

## asio::detail::epoll_reactor::run

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 485 · function

```
void asio::detail::epoll_reactor::run(long usec,op_queue<operation> & ops)
```

AST с фрагментами · строки 485–604

```
494 Объявляет — int timeout;
495 Если (usec == 0)
496   Записывает в timeout значение 0
497 Иначе
499   Записывает в timeout значение (usec < 0) ? -1 : ((usec - 1) / 1000 + 1)
500   Если (timer_fd_ == -1)
502     Объявляет — mutex::scoped_lock lock(mutex_);
503     Записывает в timeout значение get_timeout(timeout)
508 Объявляет — epoll_event events[128];
509 Объявляет — int num_events = epoll_wait(epoll_fd_, events, 128, timeout);
511 Ветка препроцессора — #if defined(ASIO_ENABLE_HANDLER_TRACKING)
513   Цикл — for (int i = 0; i < num_events; ++i)
515     Объявляет — void* ptr = events[i].data.ptr;
516     Если (ptr == &interrupter_)
520     Ветка препроцессора — # if defined(ASIO_HAS_TIMERFD)
521       Объявляет — else if (ptr == &timer_fd_)
526     Операция — else { unsigned event_mask = 0
529     Если ((events[i].events & EPOLLIN) != 0)
530       Обновляет event_mask операцией |= с ASIO_HANDLER_REACTOR_READ_EVENT
531     Если ((events[i].events & EPOLLOUT))
532       Обновляет event_mask операцией |= с ASIO_HANDLER_REACTOR_WRITE_EVENT
533     Если ((events[i].events & (EPOLLERR | EPOLLHUP)) != 0)
534       Обновляет event_mask операцией |= с ASIO_HANDLER_REACTOR_ERROR_EVENT
535     Вызывает ASIO_HANDLER_REACTOR_EVENTS((context(), reinterpret_cast<uintmax_t>(ptr), event_mask))
538   Фрагмент с неоднозначным синтаксисом — }
541 Ветка препроцессора — #if defined(ASIO_HAS_TIMERFD)
542   Объявляет — bool check_timers = (timer_fd_ == -1);
543   Ветка препроцессора — #else // defined(ASIO_HAS_TIMERFD)
544     Объявляет — bool check_timers = true;
548 Цикл — for (int i = 0; i < num_events; ++i)
550   Объявляет — void* ptr = events[i].data.ptr;
551   Если (ptr == &interrupter_)
558     Ветка препроцессора — #if defined(ASIO_HAS_TIMERFD)
559       Если (timer_fd_ == -1)
560         Записывает в check_timers значение true
561       Ветка препроцессора — #else // defined(ASIO_HAS_TIMERFD)
562         Записывает в check_timers значение true
565   Ветка препроцессора — #if defined(ASIO_HAS_TIMERFD)
566     Объявляет — else if (ptr == &timer_fd_)
568     Записывает в check_timers значение true
571   Операция — else { // The descriptor operation doesn't count as work in and of itself, so we
      // don't call work_started() here. This still allows the scheduler to // stop if the only remaining operations are descriptor operations. descriptor_state* descriptor_data = static_cast<descriptor_state*>(ptr)
577   Если (!ops.is_enqueued(descriptor_data))
579     Вызывает descriptor_data->set_ready_events(events[i].events)
580     Вызывает ops.push(descriptor_data)
582   Иначе
584     Вызывает descriptor_data->add_ready_events(events[i].events)
```

<a id="sym-2073927"></a>

## asio::detail::epoll_reactor::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 606 · function

```
void asio::detail::epoll_reactor::interrupt()
```

AST · строки 606–612

```
608 Объявляет — epoll_event ev = { 0, { 0 } };
609 Записывает в ev.events значение EPOLLIN | EPOLLERR | EPOLLET
610 Записывает в ev.data.ptr значение &interrupter_
611 Вызывает epoll_ctl(epoll_fd_, EPOLL_CTL_MOD, interrupter_.read_descriptor(), &ev)
```

<a id="sym-2073928"></a>

## asio::detail::epoll_reactor::do_epoll_create

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 614 · function

```
int asio::detail::epoll_reactor::do_epoll_create()
```

AST · строки 614–638

```
616 Ветка препроцессора — #if defined(EPOLL_CLOEXEC)
617   Объявляет — int fd = epoll_create1(EPOLL_CLOEXEC);
618   Ветка препроцессора — #else // defined(EPOLL_CLOEXEC)
619     Объявляет — int fd = -1;
620     Записывает в errno значение EINVAL
623 Если (fd == -1 && (errno == EINVAL || errno == ENOSYS))
625   Записывает в fd значение epoll_create(epoll_size)
626   Если (fd != -1)
627     Вызывает ::fcntl(fd, F_SETFD, FD_CLOEXEC)
630 Если (fd == -1)
632   Объявляет — asio::error_code ec(errno, asio::error::get_system_category());
634   Вызывает asio::detail::throw_error(ec, "epoll")
637 Возвращает fd
```

<a id="sym-2073929"></a>

## asio::detail::epoll_reactor::do_timerfd_create

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 640 · function

```
int asio::detail::epoll_reactor::do_timerfd_create()
```

AST · строки 640–661

```
642 Ветка препроцессора — #if defined(ASIO_HAS_TIMERFD)
643   Ветка препроцессора — # if defined(TFD_CLOEXEC)
644     Объявляет — int fd = timerfd_create(CLOCK_MONOTONIC, TFD_CLOEXEC);
645     Ветка препроцессора — # else // defined(TFD_CLOEXEC)
646       Объявляет — int fd = -1;
647       Записывает в errno значение EINVAL
650   Если (fd == -1 && errno == EINVAL)
652     Записывает в fd значение timerfd_create(CLOCK_MONOTONIC, 0)
653     Если (fd != -1)
654       Вызывает ::fcntl(fd, F_SETFD, FD_CLOEXEC)
657   Возвращает fd
658   Ветка препроцессора — #else // defined(ASIO_HAS_TIMERFD)
659     Возвращает -1
```

<a id="sym-2073930"></a>

## asio::detail::epoll_reactor::allocate_descriptor_state

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 663 · function

```
epoll_reactor::descriptor_state * asio::detail::epoll_reactor::allocate_descriptor_state()
```

AST · строки 663–668

```
665 Объявляет — mutex::scoped_lock descriptors_lock(registered_descriptors_mutex_);
666 Возвращает registered_descriptors_.alloc(ASIO_CONCURRENCY_HINT_IS_LOCKING( REACTOR_IO, scheduler_.concurrency_hint()))
```

<a id="sym-2073931"></a>

## asio::detail::epoll_reactor::free_descriptor_state

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 670 · function

```
void asio::detail::epoll_reactor::free_descriptor_state(epoll_reactor::descriptor_state * s)
```

AST · строки 670–674

```
672 Объявляет — mutex::scoped_lock descriptors_lock(registered_descriptors_mutex_);
673 Вызывает registered_descriptors_.free(s)
```

<a id="sym-2073932"></a>

## asio::detail::epoll_reactor::do_add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 676 · function

```
void asio::detail::epoll_reactor::do_add_timer_queue(timer_queue_base & queue)
```

AST · строки 676–680

```
678 Объявляет — mutex::scoped_lock lock(mutex_);
679 Вызывает timer_queues_.insert(&queue)
```

<a id="sym-2073933"></a>

## asio::detail::epoll_reactor::do_remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 682 · function

```
void asio::detail::epoll_reactor::do_remove_timer_queue(timer_queue_base & queue)
```

AST · строки 682–686

```
684 Объявляет — mutex::scoped_lock lock(mutex_);
685 Вызывает timer_queues_.erase(&queue)
```

<a id="sym-2073934"></a>

## asio::detail::epoll_reactor::update_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 688 · function

```
void asio::detail::epoll_reactor::update_timeout()
```

AST · строки 688–701

```
690 Ветка препроцессора — #if defined(ASIO_HAS_TIMERFD)
691   Если (timer_fd_ != -1)
693     Объявляет — itimerspec new_timeout;
694     Объявляет — itimerspec old_timeout;
695     Объявляет — int flags = get_timeout(new_timeout);
696     Вызывает timerfd_settime(timer_fd_, flags, &new_timeout, &old_timeout)
697     Завершает вызов без значения
700 Вызывает interrupt()
```

<a id="sym-2073935"></a>

## asio::detail::epoll_reactor::get_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 703 · function

```
int asio::detail::epoll_reactor::get_timeout(int msec)
```

AST · строки 703–710

```
707 Объявляет — const int max_msec = 5 * 60 * 1000;
708 Возвращает timer_queues_.wait_duration_msec( (msec < 0 || max_msec < msec) ? max_msec : msec)
```

<a id="sym-2073936"></a>

## asio::detail::epoll_reactor::get_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 713 · function

```
int asio::detail::epoll_reactor::get_timeout(itimerspec & ts)
```

AST · строки 713–723

```
715 Записывает в ts.it_interval.tv_sec значение 0
716 Записывает в ts.it_interval.tv_nsec значение 0
718 Объявляет — long usec = timer_queues_.wait_duration_usec(5 * 60 * 1000 * 1000);
719 Записывает в ts.it_value.tv_sec значение usec / 1000000
720 Записывает в ts.it_value.tv_nsec значение usec ? (usec % 1000000) * 1000 : 1
722 Возвращает usec ? 0 : TFD_TIMER_ABSTIME
```

<a id="sym-2073937"></a>

## asio::detail::epoll_reactor::perform_io_cleanup_on_block_exit::perform_io_cleanup_on_block_exit

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 728 · function

```
asio::detail::epoll_reactor::perform_io_cleanup_on_block_exit::perform_io_cleanup_on_block_exit(epoll_reactor * r)
```

AST · строки 728–731

```
729 Инициализирует — : reactor_(r), first_op_(0)
730 Пустое тело функции.
```

<a id="sym-2073938"></a>

## asio::detail::epoll_reactor::perform_io_cleanup_on_block_exit::~perform_io_cleanup_on_block_exit

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 733 · function

```
asio::detail::epoll_reactor::perform_io_cleanup_on_block_exit::~perform_io_cleanup_on_block_exit()
```

AST · строки 733–752

```
735 Если (first_op_)
738   Если (!ops_.empty())
739     Вызывает reactor_->scheduler_.post_deferred_completions(ops_)
745 Иначе
750   Вызывает reactor_->scheduler_.compensating_work_started()
```

<a id="sym-2073939"></a>

## asio::detail::epoll_reactor::descriptor_state::descriptor_state

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 759 · function

```
asio::detail::epoll_reactor::descriptor_state::descriptor_state(bool locking)
```

Границы Ctags · строки 759–763

```
762 Пустое тело функции.
```

<a id="sym-2073940"></a>

## asio::detail::epoll_reactor::descriptor_state::perform_io

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 765 · function

```
operation * asio::detail::epoll_reactor::descriptor_state::perform_io(uint32_t events)
```

Границы Ctags · строки 765–802

```
767 Вызывает mutex_.lock()
768 Объявляет — perform_io_cleanup_on_block_exit io_cleanup(reactor_);
769 Объявляет — mutex::scoped_lock descriptor_lock(mutex_, mutex::scoped_lock::adopt_lock);
773 Объявляет — static const int flag[max_ops] = { EPOLLIN, EPOLLOUT, EPOLLPRI };
774 Цикл — for (int j = max_ops - 1; j >= 0; --j)
776   Если (events & (flag[j] | EPOLLERR | EPOLLHUP))
778     Записывает в try_speculative_[j] значение true
779     Цикл с условием — while (reactor_op* op = op_queue_[j].front())
781       Если (reactor_op::status status = op->perform())
783         Вызывает op_queue_[j].pop()
784         Вызывает io_cleanup.ops_.push(op)
785         Если (status == reactor_op::done_and_exhausted)
787           Записывает в try_speculative_[j] значение false
788           Выходит из ближайшего цикла или switch — break;
791       Иначе
792         Выходит из ближайшего цикла или switch — break;
799 Записывает в io_cleanup.first_op_ значение io_cleanup.ops_.front()
800 Вызывает io_cleanup.ops_.pop()
801 Возвращает io_cleanup.first_op_
```

<a id="sym-2073941"></a>

## asio::detail::epoll_reactor::descriptor_state::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/impl/epoll_reactor.ipp, строка 804 · function

```
void asio::detail::epoll_reactor::descriptor_state::do_complete(void * owner,operation * base,const asio::error_code & ec,std::size_t bytes_transferred)
```

Границы Ctags · строки 804–817

```
808 Если (owner)
810   Объявляет — descriptor_state* descriptor_data = static_cast<descriptor_state*>(base);
811   Объявляет — uint32_t events = static_cast<uint32_t>(bytes_transferred);
812   Если (operation* op = descriptor_data->perform_io(events))
814     Вызывает op->complete(owner, ec, 0)
```

<a id="sym-2073942"></a>

## asio::detail::eventfd_select_interrupter::eventfd_select_interrupter

Source/ThirdParty/asio/1.30.2/asio/detail/impl/eventfd_select_interrupter.ipp, строка 41 · function

```
asio::detail::eventfd_select_interrupter::eventfd_select_interrupter()
```

Передаёт управление open_descriptors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает open_descriptors()
```

<a id="sym-2073943"></a>

## asio::detail::eventfd_select_interrupter::open_descriptors

Source/ThirdParty/asio/1.30.2/asio/detail/impl/eventfd_select_interrupter.ipp, строка 46 · function

```
void asio::detail::eventfd_select_interrupter::open_descriptors()
```

AST · строки 46–93

```
48 Ветка препроцессора — #if __GLIBC__ == 2 && __GLIBC_MINOR__ < 8 && !defined(__UCLIBC__)
49   Записывает в write_descriptor_ значение read_descriptor_ = syscall(__NR_eventfd, 0)
50   Если (read_descriptor_ != -1)
52     Вызывает ::fcntl(read_descriptor_, F_SETFL, O_NONBLOCK)
53     Вызывает ::fcntl(read_descriptor_, F_SETFD, FD_CLOEXEC)
55   Ветка препроцессора — #else // __GLIBC__ == 2 && __GLIBC_MINOR__ < 8 && !defined(__UCLIBC__)
56     Ветка препроцессора — # if defined(EFD_CLOEXEC) && defined(EFD_NONBLOCK)
57       Записывает в write_descriptor_ значение read_descriptor_ = ::eventfd(0, EFD_CLOEXEC | EFD_NONBLOCK)
59       Ветка препроцессора — # else // defined(EFD_CLOEXEC) && defined(EFD_NONBLOCK)
60         Записывает в errno значение EINVAL
61         Записывает в write_descriptor_ значение read_descriptor_ = -1
63     Если (read_descriptor_ == -1 && errno == EINVAL)
65       Записывает в write_descriptor_ значение read_descriptor_ = ::eventfd(0, 0)
66       Если (read_descriptor_ != -1)
68         Вызывает ::fcntl(read_descriptor_, F_SETFL, O_NONBLOCK)
69         Вызывает ::fcntl(read_descriptor_, F_SETFD, FD_CLOEXEC)
74 Если (read_descriptor_ == -1)
76   Объявляет — int pipe_fds[2];
77   Если (pipe(pipe_fds) == 0)
79     Записывает в read_descriptor_ значение pipe_fds[0]
80     Вызывает ::fcntl(read_descriptor_, F_SETFL, O_NONBLOCK)
81     Вызывает ::fcntl(read_descriptor_, F_SETFD, FD_CLOEXEC)
82     Записывает в write_descriptor_ значение pipe_fds[1]
83     Вызывает ::fcntl(write_descriptor_, F_SETFL, O_NONBLOCK)
84     Вызывает ::fcntl(write_descriptor_, F_SETFD, FD_CLOEXEC)
86   Иначе
88     Объявляет — asio::error_code ec(errno, asio::error::get_system_category());
90     Вызывает asio::detail::throw_error(ec, "eventfd_select_interrupter")
```

<a id="sym-2073944"></a>

## asio::detail::eventfd_select_interrupter::~eventfd_select_interrupter

Source/ThirdParty/asio/1.30.2/asio/detail/impl/eventfd_select_interrupter.ipp, строка 95 · function

```
asio::detail::eventfd_select_interrupter::~eventfd_select_interrupter()
```

Передаёт управление close_descriptors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает close_descriptors()
```

<a id="sym-2073945"></a>

## asio::detail::eventfd_select_interrupter::close_descriptors

Source/ThirdParty/asio/1.30.2/asio/detail/impl/eventfd_select_interrupter.ipp, строка 100 · function

```
void asio::detail::eventfd_select_interrupter::close_descriptors()
```

AST · строки 100–106

```
102 Если (write_descriptor_ != -1 && write_descriptor_ != read_descriptor_)
103   Вызывает ::close(write_descriptor_)
104 Если (read_descriptor_ != -1)
105   Вызывает ::close(read_descriptor_)
```

<a id="sym-2073946"></a>

## asio::detail::eventfd_select_interrupter::recreate

Source/ThirdParty/asio/1.30.2/asio/detail/impl/eventfd_select_interrupter.ipp, строка 108 · function

```
void asio::detail::eventfd_select_interrupter::recreate()
```

AST · строки 108–116

```
110 Вызывает close_descriptors()
112 Записывает в write_descriptor_ значение -1
113 Записывает в read_descriptor_ значение -1
115 Вызывает open_descriptors()
```

<a id="sym-2073947"></a>

## asio::detail::eventfd_select_interrupter::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/impl/eventfd_select_interrupter.ipp, строка 118 · function

```
void asio::detail::eventfd_select_interrupter::interrupt()
```

AST · строки 118–123

```
120 Объявляет — uint64_t counter(1UL);
121 Объявляет — int result = ::write(write_descriptor_, &counter, sizeof(uint64_t));
122 Операция — (void)result
```

<a id="sym-2073948"></a>

## asio::detail::eventfd_select_interrupter::reset

Source/ThirdParty/asio/1.30.2/asio/detail/impl/eventfd_select_interrupter.ipp, строка 125 · function

```
bool asio::detail::eventfd_select_interrupter::reset()
```

AST · строки 125–162

```
127 Если (write_descriptor_ == read_descriptor_)
129   Цикл — for (;;)
132     Объявляет — uint64_t counter(0);
133     Записывает в errno значение 0
134     Объявляет — int bytes_read = ::read(read_descriptor_, &counter, sizeof(uint64_t));
135     Если (bytes_read < 0 && errno == EINTR)
136       Переходит к следующей итерации — continue;
137     Возвращает true
140 Иначе
142   Цикл — for (;;)
145     Объявляет — char data[1024];
146     Объявляет — int bytes_read = ::read(read_descriptor_, data, sizeof(data));
147     Если (bytes_read == sizeof(data))
148       Переходит к следующей итерации — continue;
149     Если (bytes_read > 0)
150       Возвращает true
151     Если (bytes_read == 0)
152       Возвращает false
153     Если (errno == EINTR)
154       Переходит к следующей итерации — continue;
155     Если (errno == EWOULDBLOCK)
156       Возвращает true
157     Если (errno == EAGAIN)
158       Возвращает true
159     Возвращает false
```

<a id="sym-2073949"></a>

## asio::detail::handler_tracking_timestamp::handler_tracking_timestamp

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 54 · function

```
asio::detail::handler_tracking_timestamp::handler_tracking_timestamp()
```

AST · строки 54–68

```
56 Ветка препроцессора — #if defined(ASIO_HAS_BOOST_DATE_TIME)
57   Объявляет — boost::posix_time::ptime epoch(boost::gregorian::date(1970, 1, 1));
58   Объявляет — boost::posix_time::time_duration now = boost::posix_time::microsec_clock::universal_time() - epoch;
60   Ветка препроцессора — #else // defined(ASIO_HAS_BOOST_DATE_TIME)
61     Операция — typedef chrono_time_traits<chrono::system_clock, asio::wait_traits<chrono::system_clock>> traits_helper;
63     Объявляет — traits_helper::posix_time_duration now( chrono::system_clock::now().time_since_epoch());
66 Записывает в seconds значение static_cast<uint64_t>(now.total_seconds())
67 Записывает в microseconds значение static_cast<uint64_t>(now.total_microseconds() % 1000000)
```

<a id="sym-2073950"></a>

## asio::detail::handler_tracking::get_state

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 79 · function

```
handler_tracking::tracking_state * asio::detail::handler_tracking::get_state()
```

AST · строки 79–83

```
81 Объявляет — static tracking_state state = { ASIO_STATIC_MUTEX_INIT, 1, 0, 0 };
82 Возвращает &state
```

<a id="sym-2073951"></a>

## asio::detail::handler_tracking::init

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 85 · function

```
void asio::detail::handler_tracking::init()
```

AST · строки 85–96

```
87 Объявляет — static tracking_state* state = get_state();
89 Вызывает state->mutex_.init()
91 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
92 Если (state->current_completion_ == 0)
93   Записывает в state->current_completion_ значение new tss_ptr<completion>
94 Если (state->current_location_ == 0)
95   Записывает в state->current_location_ значение new tss_ptr<location>
```

<a id="sym-2073952"></a>

## asio::detail::handler_tracking::location::location

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 98 · function

```
asio::detail::handler_tracking::location::location(const char * file,int line,const char * func)
```

Границы Ctags · строки 98–107

```
105 Если (file_)
106   Записывает в *get_state()->current_location_ значение this
```

<a id="sym-2073953"></a>

## asio::detail::handler_tracking::location::~location

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 109 · function

```
asio::detail::handler_tracking::location::~location()
```

Границы Ctags · строки 109–113

```
111 Если (file_)
112   Записывает в *get_state()->current_location_ значение next_
```

<a id="sym-2073954"></a>

## asio::detail::handler_tracking::creation

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 115 · function

```
void asio::detail::handler_tracking::creation(execution_context &,handler_tracking::tracked_handler & h,const char * object_type,void * object,uintmax_t,const char * op_name)
```

AST с фрагментами · строки 115–158

```
120 Объявляет — static tracking_state* state = get_state();
122 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
123 Записывает в h.id_ значение state->next_id_++
124 Вызывает lock.unlock()
126 Объявляет — handler_tracking_timestamp timestamp;
128 Объявляет — uint64_t current_id = 0;
129 Если (completion* current_completion = *state->current_completion_)
130   Записывает в current_id значение current_completion->id_
132 Цикл — for (location* current_location = *state->current_location_; current_location; current_location = current_location->next_)
135   Фрагмент с неоднозначным синтаксисом — write_line( #if defined(ASIO_WINDOWS) "@asio|%I64u.%06I64u|%I64u^%I64u|%s%s%.80s%s(%.80s:%d)\n", #else // defined(ASIO_WINDOWS) "@asio|%llu.%06llu|%llu^%llu|%s%s%.80s%s(%.80s:%d)\n", #endif // defined(ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, current_id, h.id_, current_location == *state->current_location_ ? "in " : "called from ", current_location->func_ ? "'" : "", current_location->func_ ? current_location->func_ : "", current_location->func_ ? "' " : "", current_location->file_, current_location->line_); } write_line( #if defined(ASIO_WINDOWS) "@asio|%I64u.%06I64u|%I64u*%I64u|%.20s@%p.%.50s\n", #else // defined(ASIO_WINDOWS) "@asio|%llu.%06llu|%llu*%llu|%.20s@%p.%.50s\n", #endif // defined(ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, current_id, h.id_, object_type, object, op_name);
```

<a id="sym-2073955"></a>

## asio::detail::handler_tracking::completion::completion

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 160 · function

```
asio::detail::handler_tracking::completion::completion(const handler_tracking::tracked_handler & h)
```

Границы Ctags · строки 160–167

```
166 Записывает в *get_state()->current_completion_ значение this
```

<a id="sym-2073956"></a>

## asio::detail::handler_tracking::completion::~completion

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 169 · function

```
asio::detail::handler_tracking::completion::~completion()
```

Границы Ctags с фрагментами · строки 169–186

```
171 Если (id_)
173   Объявляет — handler_tracking_timestamp timestamp;
175   Фрагмент с неоднозначным синтаксисом — write_line(
176   Ветка препроцессора — #if defined(ASIO_WINDOWS)
177     Операция — "@asio|%I64u.%06I64u|%c%I64u|\n", #else // defined(ASIO_WINDOWS) "@asio|%llu.%06llu|%c%llu|\n", #endif // defined(ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, invoked_ ? '!' : '~', id_
185 Записывает в *get_state()->current_completion_ значение next_
```

<a id="sym-2073957"></a>

## asio::detail::handler_tracking::completion::invocation_begin

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 188 · function

```
void asio::detail::handler_tracking::completion::invocation_begin()
```

Границы Ctags с фрагментами · строки 188–201

```
190 Объявляет — handler_tracking_timestamp timestamp;
192 Фрагмент с неоднозначным синтаксисом — write_line(
193 Ветка препроцессора — #if defined(ASIO_WINDOWS)
194   Операция — "@asio|%I64u.%06I64u|>%I64u|\n", #else // defined(ASIO_WINDOWS) "@asio|%llu.%06llu|>%llu|\n", #endif // defined(ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, id_
200   Записывает в invoked_ значение true
```

<a id="sym-2073958"></a>

## asio::detail::handler_tracking::completion::invocation_begin

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 203 · function

```
void asio::detail::handler_tracking::completion::invocation_begin(const asio::error_code & ec)
```

Границы Ctags с фрагментами · строки 203–218

```
206 Объявляет — handler_tracking_timestamp timestamp;
208 Фрагмент с неоднозначным синтаксисом — write_line(
209 Ветка препроцессора — #if defined(ASIO_WINDOWS)
210   Операция — "@asio|%I64u.%06I64u|>%I64u|ec=%.20s:%d\n", #else // defined(ASIO_WINDOWS) "@asio|%llu.%06llu|>%llu|ec=%.20s:%d\n", #endif // defined(ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, id_, ec.category().name(), ec.value()
217   Записывает в invoked_ значение true
```

<a id="sym-2073959"></a>

## asio::detail::handler_tracking::completion::invocation_begin

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 220 · function

```
void asio::detail::handler_tracking::completion::invocation_begin(const asio::error_code & ec,std::size_t bytes_transferred)
```

Границы Ctags с фрагментами · строки 220–236

```
223 Объявляет — handler_tracking_timestamp timestamp;
225 Фрагмент с неоднозначным синтаксисом — write_line(
226 Ветка препроцессора — #if defined(ASIO_WINDOWS)
227   Операция — "@asio|%I64u.%06I64u|>%I64u|ec=%.20s:%d,bytes_transferred=%I64u\n", #else // defined(ASIO_WINDOWS) "@asio|%llu.%06llu|>%llu|ec=%.20s:%d,bytes_transferred=%llu\n", #endif // defined(ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, id_, ec.category().name(), ec.value(), static_cast<uint64_t>(bytes_transferred)
235   Записывает в invoked_ значение true
```

<a id="sym-2073960"></a>

## asio::detail::handler_tracking::completion::invocation_begin

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 238 · function

```
void asio::detail::handler_tracking::completion::invocation_begin(const asio::error_code & ec,int signal_number)
```

Границы Ctags с фрагментами · строки 238–253

```
241 Объявляет — handler_tracking_timestamp timestamp;
243 Фрагмент с неоднозначным синтаксисом — write_line(
244 Ветка препроцессора — #if defined(ASIO_WINDOWS)
245   Операция — "@asio|%I64u.%06I64u|>%I64u|ec=%.20s:%d,signal_number=%d\n", #else // defined(ASIO_WINDOWS) "@asio|%llu.%06llu|>%llu|ec=%.20s:%d,signal_number=%d\n", #endif // defined(ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, id_, ec.category().name(), ec.value(), signal_number
252   Записывает в invoked_ значение true
```

<a id="sym-2073961"></a>

## asio::detail::handler_tracking::completion::invocation_begin

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 255 · function

```
void asio::detail::handler_tracking::completion::invocation_begin(const asio::error_code & ec,const char * arg)
```

Границы Ctags с фрагментами · строки 255–270

```
258 Объявляет — handler_tracking_timestamp timestamp;
260 Фрагмент с неоднозначным синтаксисом — write_line(
261 Ветка препроцессора — #if defined(ASIO_WINDOWS)
262   Операция — "@asio|%I64u.%06I64u|>%I64u|ec=%.20s:%d,%.50s\n", #else // defined(ASIO_WINDOWS) "@asio|%llu.%06llu|>%llu|ec=%.20s:%d,%.50s\n", #endif // defined(ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, id_, ec.category().name(), ec.value(), arg
269   Записывает в invoked_ значение true
```

<a id="sym-2073962"></a>

## asio::detail::handler_tracking::completion::invocation_end

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 272 · function

```
void asio::detail::handler_tracking::completion::invocation_end()
```

Границы Ctags с фрагментами · строки 272–288

```
274 Если (id_)
276   Объявляет — handler_tracking_timestamp timestamp;
278   Фрагмент с неоднозначным синтаксисом — write_line(
279   Ветка препроцессора — #if defined(ASIO_WINDOWS)
280     Операция — "@asio|%I64u.%06I64u|<%I64u|\n", #else // defined(ASIO_WINDOWS) "@asio|%llu.%06llu|<%llu|\n", #endif // defined(ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, id_
286     Записывает в id_ значение 0
```

<a id="sym-2073963"></a>

## asio::detail::handler_tracking::operation

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 290 · function

```
void asio::detail::handler_tracking::operation(execution_context &,const char * object_type,void * object,uintmax_t,const char * op_name)
```

AST с фрагментами · строки 290–310

```
294 Объявляет — static tracking_state* state = get_state();
296 Объявляет — handler_tracking_timestamp timestamp;
298 Объявляет — unsigned long long current_id = 0;
299 Если (completion* current_completion = *state->current_completion_)
300   Записывает в current_id значение current_completion->id_
302 Фрагмент с неоднозначным синтаксисом — write_line(
303 Ветка препроцессора — #if defined(ASIO_WINDOWS)
304   Операция — "@asio|%I64u.%06I64u|%I64u|%.20s@%p.%.50s\n", #else // defined(ASIO_WINDOWS) "@asio|%llu.%06llu|%llu|%.20s@%p.%.50s\n", #endif // defined(ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, current_id, object_type, object, op_name
```

<a id="sym-2073964"></a>

## asio::detail::handler_tracking::reactor_registration

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 312 · function

```
void asio::detail::handler_tracking::reactor_registration(execution_context &,uintmax_t,uintmax_t)
```

AST · строки 312–315

```
314 Пустое тело функции.
```

<a id="sym-2073965"></a>

## asio::detail::handler_tracking::reactor_deregistration

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 317 · function

```
void asio::detail::handler_tracking::reactor_deregistration(execution_context &,uintmax_t,uintmax_t)
```

AST · строки 317–320

```
319 Пустое тело функции.
```

<a id="sym-2073966"></a>

## asio::detail::handler_tracking::reactor_events

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 322 · function

```
void asio::detail::handler_tracking::reactor_events(execution_context &,uintmax_t,unsigned)
```

AST · строки 322–325

```
324 Пустое тело функции.
```

<a id="sym-2073967"></a>

## asio::detail::handler_tracking::reactor_operation

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 327 · function

```
void asio::detail::handler_tracking::reactor_operation(const tracked_handler & h,const char * op_name,const asio::error_code & ec)
```

AST с фрагментами · строки 327–341

```
331 Объявляет — handler_tracking_timestamp timestamp;
333 Фрагмент с неоднозначным синтаксисом — write_line(
334 Ветка препроцессора — #if defined(ASIO_WINDOWS)
335   Операция — "@asio|%I64u.%06I64u|.%I64u|%s,ec=%.20s:%d\n", #else // defined(ASIO_WINDOWS) "@asio|%llu.%06llu|.%llu|%s,ec=%.20s:%d\n", #endif // defined(ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, h.id_, op_name, ec.category().name(), ec.value()
```

<a id="sym-2073968"></a>

## asio::detail::handler_tracking::reactor_operation

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 343 · function

```
void asio::detail::handler_tracking::reactor_operation(const tracked_handler & h,const char * op_name,const asio::error_code & ec,std::size_t bytes_transferred)
```

AST с фрагментами · строки 343–358

```
347 Объявляет — handler_tracking_timestamp timestamp;
349 Фрагмент с неоднозначным синтаксисом — write_line(
350 Ветка препроцессора — #if defined(ASIO_WINDOWS)
351   Операция — "@asio|%I64u.%06I64u|.%I64u|%s,ec=%.20s:%d,bytes_transferred=%I64u\n", #else // defined(ASIO_WINDOWS) "@asio|%llu.%06llu|.%llu|%s,ec=%.20s:%d,bytes_transferred=%llu\n", #endif // defined(ASIO_WINDOWS) timestamp.seconds, timestamp.microseconds, h.id_, op_name, ec.category().name(), ec.value(), static_cast<uint64_t>(bytes_transferred)
```

<a id="sym-2073969"></a>

## asio::detail::handler_tracking::write_line

Source/ThirdParty/asio/1.30.2/asio/detail/impl/handler_tracking.ipp, строка 360 · function

```
void asio::detail::handler_tracking::write_line(const char * format,...)
```

AST · строки 360–389

```
362 Объявляет — using namespace std;
364 Объявляет — va_list args;
365 Вызывает va_start(args, format)
367 Объявляет — char line[256] = "";
368 Ветка препроцессора — #if defined(ASIO_HAS_SNPRINTF)
369   Объявляет — int length = vsnprintf(line, sizeof(line), format, args);
370   Ветка препроцессора — #elif defined(ASIO_HAS_SECURE_RTL)
371     Объявляет — int length = vsprintf_s(line, sizeof(line), format, args);
372     Ветка препроцессора — #else // defined(ASIO_HAS_SECURE_RTL)
373       Объявляет — int length = vsprintf(line, format, args);
376 Вызывает va_end(args)
378 Ветка препроцессора — #if defined(ASIO_WINDOWS_RUNTIME)
379   Объявляет — wchar_t wline[256] = L"";
380   Вызывает mbstowcs_s(0, wline, sizeof(wline) / sizeof(wchar_t), line, length)
381   Вызывает ::OutputDebugStringW(wline)
382   Ветка препроцессора — #elif defined(ASIO_WINDOWS)
383     Объявляет — HANDLE stderr_handle = ::GetStdHandle(STD_ERROR_HANDLE);
384     Объявляет — DWORD bytes_written = 0;
385     Вызывает ::WriteFile(stderr_handle, line, length, &bytes_written, 0)
386     Ветка препроцессора — #else // defined(ASIO_WINDOWS)
387       Вызывает ::write(STDERR_FILENO, line, length)
```

<a id="sym-2073970"></a>

## asio::detail::io_uring_descriptor_service::io_uring_descriptor_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_descriptor_service.ipp, строка 30 · function

```
asio::detail::io_uring_descriptor_service::io_uring_descriptor_service(execution_context & context)
```

AST · строки 30–36

```
32 Инициализирует — : execution_context_service_base<io_uring_descriptor_service>(context), io_uring_service_(asio::use_service<io_uring_service>(context))
35 Вызывает io_uring_service_.init_task()
```

<a id="sym-2073971"></a>

## asio::detail::io_uring_descriptor_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_descriptor_service.ipp, строка 38 · function

```
void asio::detail::io_uring_descriptor_service::shutdown()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-2073972"></a>

## asio::detail::io_uring_descriptor_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_descriptor_service.ipp, строка 42 · function

```
void asio::detail::io_uring_descriptor_service::construct(io_uring_descriptor_service::implementation_type & impl)
```

AST · строки 42–48

```
45 Записывает в impl.descriptor_ значение -1
46 Записывает в impl.state_ значение 0
47 Записывает в impl.io_object_data_ значение 0
```

<a id="sym-2073973"></a>

## asio::detail::io_uring_descriptor_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_descriptor_service.ipp, строка 50 · function

```
void asio::detail::io_uring_descriptor_service::move_construct(io_uring_descriptor_service::implementation_type & impl,io_uring_descriptor_service::implementation_type & other_impl)
```

AST · строки 50–63

```
55 Записывает в impl.descriptor_ значение other_impl.descriptor_
56 Записывает в other_impl.descriptor_ значение -1
58 Записывает в impl.state_ значение other_impl.state_
59 Записывает в other_impl.state_ значение 0
61 Записывает в impl.io_object_data_ значение other_impl.io_object_data_
62 Записывает в other_impl.io_object_data_ значение 0
```

<a id="sym-2073974"></a>

## asio::detail::io_uring_descriptor_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_descriptor_service.ipp, строка 65 · function

```
void asio::detail::io_uring_descriptor_service::move_assign(io_uring_descriptor_service::implementation_type & impl,io_uring_descriptor_service &,io_uring_descriptor_service::implementation_type & other_impl)
```

AST · строки 65–80

```
70 Вызывает destroy(impl)
72 Записывает в impl.descriptor_ значение other_impl.descriptor_
73 Записывает в other_impl.descriptor_ значение -1
75 Записывает в impl.state_ значение other_impl.state_
76 Записывает в other_impl.state_ значение 0
78 Записывает в impl.io_object_data_ значение other_impl.io_object_data_
79 Записывает в other_impl.io_object_data_ значение 0
```

<a id="sym-2073975"></a>

## asio::detail::io_uring_descriptor_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_descriptor_service.ipp, строка 82 · function

```
void asio::detail::io_uring_descriptor_service::destroy(io_uring_descriptor_service::implementation_type & impl)
```

AST · строки 82–95

```
85 Если (is_open(impl))
87   Вызывает ASIO_HANDLER_OPERATION((io_uring_service_.context(), "descriptor", &impl, impl.descriptor_, "close"))
90   Вызывает io_uring_service_.deregister_io_object(impl.io_object_data_)
91   Объявляет — asio::error_code ignored_ec;
92   Вызывает descriptor_ops::close(impl.descriptor_, impl.state_, ignored_ec)
93   Вызывает io_uring_service_.cleanup_io_object(impl.io_object_data_)
```

<a id="sym-2073976"></a>

## asio::detail::io_uring_descriptor_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_descriptor_service.ipp, строка 97 · function

```
asio::error_code asio::detail::io_uring_descriptor_service::assign(io_uring_descriptor_service::implementation_type & impl,const native_handle_type & native_descriptor,asio::error_code & ec)
```

AST · строки 97–114

```
101 Если (is_open(impl))
103   Записывает в ec значение asio::error::already_open
104   Вызывает ASIO_ERROR_LOCATION(ec)
105   Возвращает ec
108 Вызывает io_uring_service_.register_io_object(impl.io_object_data_)
110 Записывает в impl.descriptor_ значение native_descriptor
111 Записывает в impl.state_ значение descriptor_ops::possible_dup
112 Записывает в ec значение success_ec_
113 Возвращает ec
```

<a id="sym-2073977"></a>

## asio::detail::io_uring_descriptor_service::close

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_descriptor_service.ipp, строка 116 · function

```
asio::error_code asio::detail::io_uring_descriptor_service::close(io_uring_descriptor_service::implementation_type & impl,asio::error_code & ec)
```

AST · строки 116–143

```
120 Если (is_open(impl))
122   Вызывает ASIO_HANDLER_OPERATION((io_uring_service_.context(), "descriptor", &impl, impl.descriptor_, "close"))
125   Вызывает io_uring_service_.deregister_io_object(impl.io_object_data_)
126   Вызывает descriptor_ops::close(impl.descriptor_, impl.state_, ec)
127   Вызывает io_uring_service_.cleanup_io_object(impl.io_object_data_)
129 Иначе
131   Записывает в ec значение success_ec_
139 Вызывает construct(impl)
141 Вызывает ASIO_ERROR_LOCATION(ec)
142 Возвращает ec
```

<a id="sym-2073978"></a>

## asio::detail::io_uring_descriptor_service::release

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_descriptor_service.ipp, строка 146 · function

```
io_uring_descriptor_service::native_handle_type asio::detail::io_uring_descriptor_service::release(io_uring_descriptor_service::implementation_type & impl)
```

AST · строки 146–162

```
149 Объявляет — native_handle_type descriptor = impl.descriptor_;
151 Если (is_open(impl))
153   Вызывает ASIO_HANDLER_OPERATION((io_uring_service_.context(), "descriptor", &impl, impl.descriptor_, "release"))
156   Вызывает io_uring_service_.deregister_io_object(impl.io_object_data_)
157   Вызывает io_uring_service_.cleanup_io_object(impl.io_object_data_)
158   Вызывает construct(impl)
161 Возвращает descriptor
```

<a id="sym-2073979"></a>

## asio::detail::io_uring_descriptor_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_descriptor_service.ipp, строка 164 · function

```
asio::error_code asio::detail::io_uring_descriptor_service::cancel(io_uring_descriptor_service::implementation_type & impl,asio::error_code & ec)
```

AST · строки 164–181

```
168 Если (!is_open(impl))
170   Записывает в ec значение asio::error::bad_descriptor
171   Вызывает ASIO_ERROR_LOCATION(ec)
172   Возвращает ec
175 Вызывает ASIO_HANDLER_OPERATION((io_uring_service_.context(), "descriptor", &impl, impl.descriptor_, "cancel"))
178 Вызывает io_uring_service_.cancel_ops(impl.io_object_data_)
179 Записывает в ec значение success_ec_
180 Возвращает ec
```

<a id="sym-2073980"></a>

## asio::detail::io_uring_descriptor_service::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_descriptor_service.ipp, строка 183 · function

```
void asio::detail::io_uring_descriptor_service::start_op(io_uring_descriptor_service::implementation_type & impl,int op_type,io_uring_operation * op,bool is_continuation,bool noop)
```

AST · строки 183–196

```
187 Если (!noop)
189   Вызывает io_uring_service_.start_op(op_type, impl.io_object_data_, op, is_continuation)
192 Иначе
194   Вызывает io_uring_service_.post_immediate_completion(op, is_continuation)
```

<a id="sym-2073981"></a>

## asio::detail::io_uring_file_service::io_uring_file_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_file_service.ipp, строка 32 · function

```
asio::detail::io_uring_file_service::io_uring_file_service(execution_context & context)
```

AST · строки 32–37

```
34 Инициализирует — : execution_context_service_base<io_uring_file_service>(context), descriptor_service_(context)
36 Пустое тело функции.
```

<a id="sym-2073982"></a>

## asio::detail::io_uring_file_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_file_service.ipp, строка 39 · function

```
void asio::detail::io_uring_file_service::shutdown()
```

Передаёт управление descriptor_service_.shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает descriptor_service_.shutdown()
```

<a id="sym-2073983"></a>

## asio::detail::io_uring_file_service::open

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_file_service.ipp, строка 44 · function

```
asio::error_code asio::detail::io_uring_file_service::open(io_uring_file_service::implementation_type & impl,const char * path,file_base::flags open_flags,asio::error_code & ec)
```

AST · строки 44–76

```
49 Если (is_open(impl))
51   Записывает в ec значение asio::error::already_open
52   Вызывает ASIO_ERROR_LOCATION(ec)
53   Возвращает ec
56 Объявляет — descriptor_ops::state_type state = 0;
57 Объявляет — int fd = descriptor_ops::open(path, static_cast<int>(open_flags), 0777, ec);
58 Если (fd < 0)
60   Вызывает ASIO_ERROR_LOCATION(ec)
61   Возвращает ec
65 Если (descriptor_service_.assign(impl, fd, ec))
67   Объявляет — asio::error_code ignored_ec;
68   Вызывает descriptor_ops::close(fd, state, ignored_ec)
71 Операция — (void)::posix_fadvise(native_handle(impl), 0, 0, impl.is_stream_ ? POSIX_FADV_SEQUENTIAL : POSIX_FADV_RANDOM)
74 Вызывает ASIO_ERROR_LOCATION(ec)
75 Возвращает ec
```

<a id="sym-2073984"></a>

## asio::detail::io_uring_file_service::size

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_file_service.ipp, строка 78 · function

```
uint64_t asio::detail::io_uring_file_service::size(const io_uring_file_service::implementation_type & impl,asio::error_code & ec) const
```

AST · строки 78–87

```
82 Объявляет — struct stat s;
83 Объявляет — int result = ::fstat(native_handle(impl), &s);
84 Вызывает descriptor_ops::get_last_error(ec, result != 0)
85 Вызывает ASIO_ERROR_LOCATION(ec)
86 Возвращает !ec ? s.st_size : 0
```

<a id="sym-2073985"></a>

## asio::detail::io_uring_file_service::resize

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_file_service.ipp, строка 89 · function

```
asio::error_code asio::detail::io_uring_file_service::resize(io_uring_file_service::implementation_type & impl,uint64_t n,asio::error_code & ec)
```

AST · строки 89–97

```
93 Объявляет — int result = ::ftruncate(native_handle(impl), n);
94 Вызывает descriptor_ops::get_last_error(ec, result != 0)
95 Вызывает ASIO_ERROR_LOCATION(ec)
96 Возвращает ec
```

<a id="sym-2073986"></a>

## asio::detail::io_uring_file_service::sync_all

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_file_service.ipp, строка 99 · function

```
asio::error_code asio::detail::io_uring_file_service::sync_all(io_uring_file_service::implementation_type & impl,asio::error_code & ec)
```

AST · строки 99–106

```
103 Объявляет — int result = ::fsync(native_handle(impl));
104 Вызывает descriptor_ops::get_last_error(ec, result != 0)
105 Возвращает ec
```

<a id="sym-2073987"></a>

## asio::detail::io_uring_file_service::sync_data

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_file_service.ipp, строка 108 · function

```
asio::error_code asio::detail::io_uring_file_service::sync_data(io_uring_file_service::implementation_type & impl,asio::error_code & ec)
```

AST · строки 108–120

```
112 Ветка препроцессора — #if defined(_POSIX_SYNCHRONIZED_IO)
113   Объявляет — int result = ::fdatasync(native_handle(impl));
114   Ветка препроцессора — #else // defined(_POSIX_SYNCHRONIZED_IO)
115     Объявляет — int result = ::fsync(native_handle(impl));
117 Вызывает descriptor_ops::get_last_error(ec, result != 0)
118 Вызывает ASIO_ERROR_LOCATION(ec)
119 Возвращает ec
```

<a id="sym-2073988"></a>

## asio::detail::io_uring_file_service::seek

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_file_service.ipp, строка 122 · function

```
uint64_t asio::detail::io_uring_file_service::seek(io_uring_file_service::implementation_type & impl,int64_t offset,file_base::seek_basis whence,asio::error_code & ec)
```

AST · строки 122–130

```
126 Объявляет — int64_t result = ::lseek(native_handle(impl), offset, whence);
127 Вызывает descriptor_ops::get_last_error(ec, result < 0)
128 Вызывает ASIO_ERROR_LOCATION(ec)
129 Возвращает !ec ? static_cast<uint64_t>(result) : 0
```

<a id="sym-2073989"></a>

## asio::detail::io_uring_service::post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.hpp, строка 27 · function

```
void asio::detail::io_uring_service::post_immediate_completion(operation * op,bool is_continuation)
```

Передаёт управление scheduler_.post_immediate_completion с аргументами op, is_continuation. Сам вызов записан как отдельная инструкция.

AST · строки 27–31

```
30 Вызывает scheduler_.post_immediate_completion(op, is_continuation)
```

<a id="sym-2073990"></a>

## asio::detail::io_uring_service::add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.hpp, строка 34 · function

```
void asio::detail::io_uring_service::add_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_add_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает do_add_timer_queue(queue)
```

<a id="sym-2073991"></a>

## asio::detail::io_uring_service::remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.hpp, строка 40 · function

```
void asio::detail::io_uring_service::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_remove_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает do_remove_timer_queue(queue)
```

<a id="sym-2073992"></a>

## asio::detail::io_uring_service::schedule_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.hpp, строка 46 · function

```
void asio::detail::io_uring_service::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

AST · строки 46–65

```
50 Объявляет — mutex::scoped_lock lock(mutex_);
52 Если (shutdown_)
54   Вызывает scheduler_.post_immediate_completion(op, false)
55   Завершает вызов без значения
58 Объявляет — bool earliest = queue.enqueue_timer(time, timer, op);
59 Вызывает scheduler_.work_started()
60 Если (earliest)
62   Вызывает update_timeout()
63   Вызывает post_submit_sqes_op(lock)
```

<a id="sym-2073993"></a>

## asio::detail::io_uring_service::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.hpp, строка 68 · function

```
std::size_t asio::detail::io_uring_service::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled)
```

AST · строки 68–78

```
72 Объявляет — mutex::scoped_lock lock(mutex_);
73 Объявляет — op_queue<operation> ops;
74 Объявляет — std::size_t n = queue.cancel_timer(timer, ops, max_cancelled);
75 Вызывает lock.unlock()
76 Вызывает scheduler_.post_deferred_completions(ops)
77 Возвращает n
```

<a id="sym-2073994"></a>

## asio::detail::io_uring_service::cancel_timer_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.hpp, строка 81 · function

```
void asio::detail::io_uring_service::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

AST · строки 81–90

```
85 Объявляет — mutex::scoped_lock lock(mutex_);
86 Объявляет — op_queue<operation> ops;
87 Вызывает queue.cancel_timer_by_key(timer, ops, cancellation_key)
88 Вызывает lock.unlock()
89 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2073995"></a>

## asio::detail::io_uring_service::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.hpp, строка 93 · function

```
void asio::detail::io_uring_service::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

AST · строки 93–103

```
97 Объявляет — mutex::scoped_lock lock(mutex_);
98 Объявляет — op_queue<operation> ops;
99 Вызывает queue.cancel_timer(target, ops)
100 Вызывает queue.move_timer(target, source)
101 Вызывает lock.unlock()
102 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2073996"></a>

## asio::detail::io_uring_service::io_uring_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 35 · function

```
asio::detail::io_uring_service::io_uring_service(asio::execution_context & ctx)
```

AST · строки 35–54

```
36 Инициализирует — : execution_context_service_base<io_uring_service>(ctx), scheduler_(use_service<scheduler>(ctx)), mutex_(ASIO_CONCURRENCY_HINT_IS_LOCKING( REACTOR_REGISTRATION, scheduler_.concurrency_hint())), outstanding_work_(0), submit_sqes_op_(this), pending_sqes_(0), pending_submit_sqes_op_(false), shutdown_(false), timeout_(), registration_mutex_(mutex_.enabled()), reactor_(use_service<reactor>(ctx)), reactor_data_(), event_fd_(-1)
51 Вызывает reactor_.init_task()
52 Вызывает init_ring()
53 Вызывает register_with_reactor()
```

<a id="sym-2073997"></a>

## asio::detail::io_uring_service::~io_uring_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 56 · function

```
asio::detail::io_uring_service::~io_uring_service()
```

AST · строки 56–62

```
58 Если (ring_.ring_fd != -1)
59   Вызывает ::io_uring_queue_exit(&ring_)
60 Если (event_fd_ != -1)
61   Вызывает ::close(event_fd_)
```

<a id="sym-2073998"></a>

## asio::detail::io_uring_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 64 · function

```
void asio::detail::io_uring_service::shutdown()
```

AST · строки 64–104

```
66 Объявляет — mutex::scoped_lock lock(mutex_);
67 Записывает в shutdown_ значение true
68 Вызывает lock.unlock()
70 Объявляет — op_queue<operation> ops;
73 Цикл с условием — while (io_object* io_obj = registered_io_objects_.first())
75   Цикл — for (int i = 0; i < max_ops; ++i)
77     Если (!io_obj->queues_[i].op_queue_.empty())
79       Вызывает ops.push(io_obj->queues_[i].op_queue_)
80       Если (::io_uring_sqe* sqe = get_sqe())
81         Вызывает ::io_uring_prep_cancel(sqe, &io_obj->queues_[i], 0)
84   Записывает в io_obj->shutdown_ значение true
85   Вызывает registered_io_objects_.free(io_obj)
89 Если (::io_uring_sqe* sqe = get_sqe())
90   Вызывает ::io_uring_prep_cancel(sqe, &timeout_, IOSQE_IO_DRAIN)
91 Вызывает submit_sqes()
94 Цикл — for (; outstanding_work_ > 0; --outstanding_work_)
96   Объявляет — ::io_uring_cqe* cqe = 0;
97   Если (::io_uring_wait_cqe(&ring_, &cqe) != 0)
98     Выходит из ближайшего цикла или switch — break;
101 Вызывает timer_queues_.get_all_timers(ops)
103 Вызывает scheduler_.abandon_operations(ops)
```

<a id="sym-2073999"></a>

## asio::detail::io_uring_service::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 106 · function

```
void asio::detail::io_uring_service::notify_fork(asio::execution_context::fork_event fork_ev)
```

AST · строки 106–184

```
109 Выбор ветви — switch (fork_ev)
111   Ветка asio::execution_context::fork_prepare
115     Объявляет — mutex::scoped_lock registration_lock(registration_mutex_);
116     Цикл — for (io_object* io_obj = registered_io_objects_.first(); io_obj != 0; io_obj = io_obj->next_)
119       Объявляет — mutex::scoped_lock io_object_lock(io_obj->mutex_);
120       Цикл — for (int i = 0; i < max_ops; ++i)
122         Если (!io_obj->queues_[i].op_queue_.empty() && !io_obj->queues_[i].cancel_requested_)
125           Объявляет — mutex::scoped_lock lock(mutex_);
126           Если (::io_uring_sqe* sqe = get_sqe())
127             Вызывает ::io_uring_prep_cancel(sqe, &io_obj->queues_[i], 0)
134     Объявляет — mutex::scoped_lock lock(mutex_);
135     Если (::io_uring_sqe* sqe = get_sqe())
136       Вызывает ::io_uring_prep_cancel(sqe, &timeout_, IOSQE_IO_DRAIN)
137     Вызывает submit_sqes()
144     Объявляет — op_queue<operation> ops;
145     Цикл — for (; outstanding_work_ > 0; --outstanding_work_)
147       Объявляет — ::io_uring_cqe* cqe = 0;
148       Если (::io_uring_wait_cqe(&ring_, &cqe) != 0)
149         Выходит из ближайшего цикла или switch — break;
150       Если (void* ptr = ::io_uring_cqe_get_data(cqe))
152         Если (ptr != this && ptr != &timer_queues_ && ptr != &timeout_)
154           Объявляет — io_queue* io_q = static_cast<io_queue*>(ptr);
155           Вызывает io_q->set_result(cqe->res)
156           Вызывает ops.push(io_q)
160     Вызывает scheduler_.post_deferred_completions(ops)
163     Вызывает register_with_reactor()
165     Выходит из ближайшего цикла или switch — break;
167   Ветка asio::execution_context::fork_parent
169     Вызывает update_timeout()
170     Вызывает register_with_reactor()
171     Выходит из ближайшего цикла или switch — break;
173   Ветка asio::execution_context::fork_child
176     Вызывает ::io_uring_queue_exit(&ring_)
177     Вызывает init_ring()
178     Вызывает register_with_reactor()
180     Выходит из ближайшего цикла или switch — break;
181   Ветка default
182     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2074000"></a>

## asio::detail::io_uring_service::init_task

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 186 · function

```
void asio::detail::io_uring_service::init_task()
```

Передаёт управление scheduler_.init_task без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает scheduler_.init_task()
```

