# Записи 1730001–1731000

[По модулям](README.md) · [Предыдущий том](symbols-1730.md) · [Следующий том](symbols-1732.md)

<a id="sym-1730001"></a>

## boost::process::v1::detail::windows::async_in_buffer::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_in.hpp, строка 85 · function

```
void boost::process::v1::detail::windows::async_in_buffer::on_error(Executor &,const std::error_code &) const
```

AST · строки 85–88

```
87 Вызывает ::boost::winapi::CloseHandle(pipe->native_source())
```

<a id="sym-1730002"></a>

## boost::process::v1::detail::windows::async_in_buffer::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_in.hpp, строка 91 · function

```
void boost::process::v1::detail::windows::async_in_buffer::on_setup(WindowsExecutor & exec)
```

AST · строки 91–105

```
93 Если (!pipe)
94   Записывает в pipe значение std::make_shared<boost::process::v1::async_pipe>(get_io_context(exec.seq))
96 Объявляет — ::boost::winapi::HANDLE_ source_handle = std::move(*pipe).source().native_handle();
98 Вызывает boost::winapi::SetHandleInformation(source_handle, boost::winapi::HANDLE_FLAG_INHERIT_, boost::winapi::HANDLE_FLAG_INHERIT_)
102 Записывает в exec.startup_info.hStdInput значение source_handle
103 Обновляет exec.startup_info.dwFlags операцией |= с boost::winapi::STARTF_USESTDHANDLES_
104 Записывает в exec.inherit_handles значение true
```

<a id="sym-1730003"></a>

## boost::process::v1::detail::windows::apply_out_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_out.hpp, строка 32 · function

```
void boost::process::v1::detail::windows::apply_out_handles(Executor & e,void * handle,std::integral_constant<int,1>,std::integral_constant<int,-1>)
```

AST · строки 32–41

```
34 Вызывает boost::winapi::SetHandleInformation(handle, boost::winapi::HANDLE_FLAG_INHERIT_, boost::winapi::HANDLE_FLAG_INHERIT_)
38 Записывает в e.startup_info.hStdOutput значение handle
39 Обновляет e.startup_info.dwFlags операцией |= с ::boost::winapi::STARTF_USESTDHANDLES_
40 Записывает в e.inherit_handles значение true
```

<a id="sym-1730004"></a>

## boost::process::v1::detail::windows::apply_out_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_out.hpp, строка 44 · function

```
void boost::process::v1::detail::windows::apply_out_handles(Executor & e,void * handle,std::integral_constant<int,2>,std::integral_constant<int,-1>)
```

AST · строки 44–54

```
46 Вызывает boost::winapi::SetHandleInformation(handle, boost::winapi::HANDLE_FLAG_INHERIT_, boost::winapi::HANDLE_FLAG_INHERIT_)
51 Записывает в e.startup_info.hStdError значение handle
52 Обновляет e.startup_info.dwFlags операцией |= с ::boost::winapi::STARTF_USESTDHANDLES_
53 Записывает в e.inherit_handles значение true
```

<a id="sym-1730005"></a>

## boost::process::v1::detail::windows::apply_out_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_out.hpp, строка 57 · function

```
void boost::process::v1::detail::windows::apply_out_handles(Executor & e,void * handle,std::integral_constant<int,1>,std::integral_constant<int,2>)
```

AST · строки 57–67

```
59 Вызывает boost::winapi::SetHandleInformation(handle, boost::winapi::HANDLE_FLAG_INHERIT_, boost::winapi::HANDLE_FLAG_INHERIT_)
63 Записывает в e.startup_info.hStdOutput значение handle
64 Записывает в e.startup_info.hStdError значение handle
65 Обновляет e.startup_info.dwFlags операцией |= с ::boost::winapi::STARTF_USESTDHANDLES_
66 Записывает в e.inherit_handles значение true
```

<a id="sym-1730006"></a>

## boost::process::v1::detail::windows::async_out_buffer::async_out_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_out.hpp, строка 78 · function

```
boost::process::v1::detail::windows::async_out_buffer::async_out_buffer(Buffer & buf)
```

AST · строки 78–80

```
78 Инициализирует — : buf(buf)
79 Пустое тело функции.
```

<a id="sym-1730007"></a>

## boost::process::v1::detail::windows::async_out_buffer::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_out.hpp, строка 82 · function

```
void boost::process::v1::detail::windows::async_out_buffer::on_success(Executor &)
```

AST · строки 82–90

```
84 Объявляет — auto pipe_ = this->pipe;
85 Вызывает boost::asio::async_read(*pipe_, buf, [pipe_](const boost::system::error_code&, std::size_t){})
87 Вызывает std::move(*pipe_).sink().close()
88 Записывает в this->pipe значение nullptr
```

<a id="sym-1730008"></a>

## boost::process::v1::detail::windows::async_out_buffer::on_success::__anon71f768f50102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_out.hpp, строка 86 · function

```
boost::process::v1::detail::windows::async_out_buffer::on_success::__anon71f768f50102(const boost::system::error_code&, std::size_t)
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — [pipe_]
86 Пустое тело функции.
```

<a id="sym-1730009"></a>

## boost::process::v1::detail::windows::async_out_buffer::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_out.hpp, строка 93 · function

```
void boost::process::v1::detail::windows::async_out_buffer::on_error(Executor &,const std::error_code &) const
```

AST · строки 93–96

```
95 Вызывает std::move(*pipe).sink().close()
```

<a id="sym-1730010"></a>

## boost::process::v1::detail::windows::async_out_buffer::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_out.hpp, строка 99 · function

```
void boost::process::v1::detail::windows::async_out_buffer::on_setup(WindowsExecutor & exec)
```

AST · строки 99–105

```
101 Если (!pipe)
102   Записывает в pipe значение std::make_shared<boost::process::v1::async_pipe>(get_io_context(exec.seq))
103 Вызывает apply_out_handles(exec, std::move(*pipe).sink().native_handle(), std::integral_constant<int, p1>(), std::integral_constant<int, p2>())
```

<a id="sym-1730011"></a>

## boost::process::v1::detail::windows::async_out_future::get_used_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_out.hpp, строка 119 · function

```
::boost::winapi::HANDLE_ boost::process::v1::detail::windows::async_out_future::get_used_handles() const
```

AST · строки 119–122

```
121 Возвращает std::move(*pipe).sink().native_handle()
```

<a id="sym-1730012"></a>

## boost::process::v1::detail::windows::async_out_future::async_out_future

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_out.hpp, строка 125 · function

```
boost::process::v1::detail::windows::async_out_future::async_out_future(std::future<Type> & fut)
```

AST · строки 125–128

```
127 Записывает в fut значение promise->get_future()
```

<a id="sym-1730013"></a>

## boost::process::v1::detail::windows::async_out_future::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_out.hpp, строка 130 · function

```
void boost::process::v1::detail::windows::async_out_future::on_success(Executor &)
```

AST · строки 130–164

```
132 Объявляет — auto pipe_ = this->pipe;
133 Объявляет — auto buffer_ = this->buffer;
134 Объявляет — auto promise_ = this->promise;
135 Вызывает std::move(*pipe_).sink().close()
136 Вызывает boost::asio::async_read(*pipe_, *buffer_, [pipe_, buffer_, promise_](const boost::system::error_code& ec, std::size_t) { if (ec && (ec.value() != ::boost::winapi::ERROR_BROKEN_PIPE_)) { std::error_code e(ec.value(), std::system_category()); promise_->set_exception(std::make_exception_ptr(process_error(e))); } else { std::istream is (buffer_.get()); Type arg; if (buffer_->size() > 0) { arg.resize(buffer_->size()); is.read(&*arg.begin(), buffer_->size()); } promise_->set_value(std::move(arg)); } })
159 Записывает в this->pipe значение nullptr
160 Записывает в this->buffer значение nullptr
161 Записывает в this->promise значение nullptr
```

<a id="sym-1730014"></a>

## boost::process::v1::detail::windows::async_out_future::on_success::__anon71f768f50202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_out.hpp, строка 138 · function

```
boost::process::v1::detail::windows::async_out_future::on_success::__anon71f768f50202(const boost::system::error_code& ec, std::size_t)
```

Лямбда AST · строки 138–158

```
137 Захват лямбды — [pipe_, buffer_, promise_]
139 Если (ec && (ec.value() != ::boost::winapi::ERROR_BROKEN_PIPE_))
141   Объявляет — std::error_code e(ec.value(), std::system_category());
142   Вызывает promise_->set_exception(std::make_exception_ptr(process_error(e)))
144 Иначе
146   Объявляет — std::istream is (buffer_.get());
147   Объявляет — Type arg;
148   Если (buffer_->size() > 0)
150     Вызывает arg.resize(buffer_->size())
151     Вызывает is.read(&*arg.begin(), buffer_->size())
154   Вызывает promise_->set_value(std::move(arg))
```

<a id="sym-1730015"></a>

## boost::process::v1::detail::windows::async_out_future::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_out.hpp, строка 167 · function

```
void boost::process::v1::detail::windows::async_out_future::on_error(Executor &,const std::error_code &) const
```

AST · строки 167–170

```
169 Вызывает std::move(*pipe).sink().close()
```

<a id="sym-1730016"></a>

## boost::process::v1::detail::windows::async_out_future::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_out.hpp, строка 173 · function

```
void boost::process::v1::detail::windows::async_out_future::on_setup(WindowsExecutor & exec)
```

AST · строки 173–180

```
175 Если (!pipe)
176   Записывает в pipe значение std::make_shared<boost::process::v1::async_pipe>(get_io_context(exec.seq))
178 Вызывает apply_out_handles(exec, std::move(*pipe).sink().native_handle(), std::integral_constant<int, p1>(), std::integral_constant<int, p2>())
```

<a id="sym-1730017"></a>

## boost::process::v1::detail::windows::make_pipe_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 25 · function

```
std::string boost::process::v1::detail::windows::make_pipe_name()
```

AST · строки 25–37

```
27 Объявляет — std::string name = "\\\\.\\pipe\\boost_process_auto_pipe_";
29 Объявляет — auto pid = ::boost::winapi::GetCurrentProcessId();
31 Объявляет — static std::atomic_size_t cnt{0};
32 Обновляет name операцией += с std::to_string(pid)
33 Обновляет name операцией += с "_"
34 Обновляет name операцией += с std::to_string(cnt++)
36 Возвращает name
```

<a id="sym-1730018"></a>

## boost::process::v1::detail::windows::async_pipe::async_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 44 · prototype

```
boost::process::v1::detail::windows::async_pipe::async_pipe(boost::asio::io_context & ios_source,boost::asio::io_context & ios_sink,const std::string & name,bool private_)
```

[Разбор связанной реализации](symbols-1731.md#sym-1730056)

<a id="sym-1730019"></a>

## boost::process::v1::detail::windows::async_pipe::async_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 53 · function

```
boost::process::v1::detail::windows::async_pipe::async_pipe(boost::asio::io_context & ios)
```

AST · строки 53–53

```
53 Инициализирует — : async_pipe(ios, ios, make_pipe_name(), true)
53 Пустое тело функции.
```

<a id="sym-1730020"></a>

## boost::process::v1::detail::windows::async_pipe::async_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 54 · function

```
boost::process::v1::detail::windows::async_pipe::async_pipe(boost::asio::io_context & ios_source,boost::asio::io_context & ios_sink)
```

AST · строки 54–55

```
55 Инициализирует — : async_pipe(ios_source, ios_sink, make_pipe_name(), true)
55 Пустое тело функции.
```

<a id="sym-1730021"></a>

## boost::process::v1::detail::windows::async_pipe::async_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 57 · function

```
boost::process::v1::detail::windows::async_pipe::async_pipe(boost::asio::io_context & ios,const std::string & name)
```

AST · строки 57–58

```
58 Инициализирует — : async_pipe(ios, ios, name, false)
58 Пустое тело функции.
```

<a id="sym-1730022"></a>

## boost::process::v1::detail::windows::async_pipe::async_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 60 · function

```
boost::process::v1::detail::windows::async_pipe::async_pipe(boost::asio::io_context & ios_source,boost::asio::io_context & ios_sink,const std::string & name)
```

AST · строки 60–61

```
61 Инициализирует — : async_pipe(ios_source, ios_sink, name, false)
61 Пустое тело функции.
```

<a id="sym-1730023"></a>

## boost::process::v1::detail::windows::async_pipe::async_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 65 · prototype

```
boost::process::v1::detail::windows::async_pipe::async_pipe(const async_pipe & rhs)
```

[Разбор связанной реализации](symbols-1731.md#sym-1730055)

<a id="sym-1730024"></a>

## boost::process::v1::detail::windows::async_pipe::async_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 66 · function

```
boost::process::v1::detail::windows::async_pipe::async_pipe(async_pipe && rhs)
```

AST · строки 66–68

```
66 Инициализирует — : _source(std::move(rhs._source)), _sink(std::move(rhs._sink))
67 Пустое тело функции.
```

<a id="sym-1730025"></a>

## boost::process::v1::detail::windows::async_pipe::async_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 70 · function

```
boost::process::v1::detail::windows::async_pipe::async_pipe(::boost::asio::io_context & ios_source,::boost::asio::io_context & ios_sink,const basic_pipe<CharT,Traits> & p)
```

AST · строки 70–75

```
73 Инициализирует — : _source(ios_source, p.native_source()), _sink(ios_sink, p.native_sink())
74 Пустое тело функции.
```

<a id="sym-1730026"></a>

## boost::process::v1::detail::windows::async_pipe::async_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 78 · function

```
boost::process::v1::detail::windows::async_pipe::async_pipe(boost::asio::io_context & ios,const basic_pipe<CharT,Traits> & p)
```

AST · строки 78–81

```
79 Инициализирует — : async_pipe(ios, ios, p)
80 Пустое тело функции.
```

<a id="sym-1730027"></a>

## boost::process::v1::detail::windows::async_pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 84 · prototype

```
async_pipe & boost::process::v1::detail::windows::async_pipe::operator =(const basic_pipe<CharT,Traits> & p)
```

[Разбор связанной реализации](symbols-1731.md#sym-1730057)

<a id="sym-1730028"></a>

## boost::process::v1::detail::windows::async_pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 85 · prototype

```
async_pipe & boost::process::v1::detail::windows::async_pipe::operator =(const async_pipe & rhs)
```

[Разбор связанной реализации](symbols-1731.md#sym-1730058)

<a id="sym-1730029"></a>

## boost::process::v1::detail::windows::async_pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 87 · prototype

```
async_pipe & boost::process::v1::detail::windows::async_pipe::operator =(async_pipe && rhs)
```

[Разбор связанной реализации](symbols-1731.md#sym-1730059)

<a id="sym-1730030"></a>

## boost::process::v1::detail::windows::async_pipe::~async_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 89 · function

```
boost::process::v1::detail::windows::async_pipe::~async_pipe()
```

AST · строки 89–93

```
91 Объявляет — boost::system::error_code ec;
92 Вызывает close(ec)
```

<a id="sym-1730031"></a>

## boost::process::v1::detail::windows::async_pipe::operator basic_pipe<CharT,Traits>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 96 · prototype

```
boost::process::v1::detail::windows::async_pipe::operator basic_pipe<CharT,Traits>() const
```

[Разбор связанной реализации](symbols-1731.md#sym-1730060)

<a id="sym-1730032"></a>

## boost::process::v1::detail::windows::async_pipe::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 98 · function

```
void boost::process::v1::detail::windows::async_pipe::cancel()
```

AST · строки 98–104

```
100 Если (_sink.is_open())
101   Вызывает _sink.cancel()
102 Если (_source.is_open())
103   Вызывает _source.cancel()
```

<a id="sym-1730033"></a>

## boost::process::v1::detail::windows::async_pipe::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 106 · function

```
void boost::process::v1::detail::windows::async_pipe::close()
```

AST · строки 106–118

```
108 Если (_sink.is_open())
110   Вызывает _sink.close()
111   Записывает в _sink значение handle_type(_sink.get_executor())
113 Если (_source.is_open())
115   Вызывает _source.close()
116   Записывает в _source значение handle_type(_source.get_executor())
```

<a id="sym-1730034"></a>

## boost::process::v1::detail::windows::async_pipe::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 119 · function

```
void boost::process::v1::detail::windows::async_pipe::close(boost::system::error_code & ec)
```

AST · строки 119–131

```
121 Если (_sink.is_open())
123   Вызывает _sink.close(ec)
124   Записывает в _sink значение handle_type(_sink.get_executor())
126 Если (_source.is_open())
128   Вызывает _source.close(ec)
129   Записывает в _source значение handle_type(_source.get_executor())
```

<a id="sym-1730035"></a>

## boost::process::v1::detail::windows::async_pipe::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 133 · function

```
bool boost::process::v1::detail::windows::async_pipe::is_open() const
```

AST · строки 133–136

```
135 Возвращает _sink.is_open() || _source.is_open()
```

<a id="sym-1730036"></a>

## boost::process::v1::detail::windows::async_pipe::async_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 137 · function

```
void boost::process::v1::detail::windows::async_pipe::async_close()
```

AST · строки 137–143

```
139 Если (_sink.is_open())
140   Вызывает boost::asio::post(_sink.get_executor(), [this]{_sink.close();})
141 Если (_source.is_open())
142   Вызывает boost::asio::post(_source.get_executor(), [this]{_source.close();})
```

<a id="sym-1730037"></a>

## boost::process::v1::detail::windows::async_pipe::async_close::__anonfbda350b0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 140 · function

```
boost::process::v1::detail::windows::async_pipe::async_close::__anonfbda350b0102
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [this]
140 Вызывает _sink.close()
```

<a id="sym-1730038"></a>

## boost::process::v1::detail::windows::async_pipe::async_close::__anonfbda350b0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 142 · function

```
boost::process::v1::detail::windows::async_pipe::async_close::__anonfbda350b0202
```

Лямбда AST · строки 142–142

```
142 Захват лямбды — [this]
142 Вызывает _source.close()
```

<a id="sym-1730039"></a>

## boost::process::v1::detail::windows::async_pipe::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 146 · function

```
std::size_t boost::process::v1::detail::windows::async_pipe::read_some(const MutableBufferSequence & buffers)
```

Возвращает результат _source.read_some с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает _source.read_some(buffers)
```

<a id="sym-1730040"></a>

## boost::process::v1::detail::windows::async_pipe::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 151 · function

```
std::size_t boost::process::v1::detail::windows::async_pipe::write_some(const MutableBufferSequence & buffers)
```

Возвращает результат _sink.write_some с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает _sink.write_some(buffers)
```

<a id="sym-1730041"></a>

## boost::process::v1::detail::windows::async_pipe::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 158 · function

```
std::size_t boost::process::v1::detail::windows::async_pipe::read_some(const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат _source.read_some с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает _source.read_some(buffers, ec)
```

<a id="sym-1730042"></a>

## boost::process::v1::detail::windows::async_pipe::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 163 · function

```
std::size_t boost::process::v1::detail::windows::async_pipe::write_some(const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат _sink.write_some с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает _sink.write_some(buffers, ec)
```

<a id="sym-1730043"></a>

## boost::process::v1::detail::windows::async_pipe::native_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 168 · function

```
native_handle_type boost::process::v1::detail::windows::async_pipe::native_source() const
```

AST · строки 168–168

```
168 Возвращает const_cast<boost::asio::windows::stream_handle&>(_source).native_handle()
```

<a id="sym-1730044"></a>

## boost::process::v1::detail::windows::async_pipe::native_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 169 · function

```
native_handle_type boost::process::v1::detail::windows::async_pipe::native_sink() const
```

AST · строки 169–169

```
169 Возвращает const_cast<boost::asio::windows::stream_handle&>(_sink ).native_handle()
```

<a id="sym-1730045"></a>

## boost::process::v1::detail::windows::async_pipe::BOOST_ASIO_INITFN_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 173 · function

```
boost::process::v1::detail::windows::async_pipe::BOOST_ASIO_INITFN_RESULT_TYPE(ReadHandler,void (boost::system::error_code,std::size_t))
```

Границы Ctags · строки 173–180

```
179 Возвращает _source.async_read_some(buffers, std::forward<ReadHandler>(handler))
```

<a id="sym-1730046"></a>

## boost::process::v1::detail::windows::async_pipe::BOOST_ASIO_INITFN_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 184 · function

```
boost::process::v1::detail::windows::async_pipe::BOOST_ASIO_INITFN_RESULT_TYPE(WriteHandler,void (boost::system::error_code,std::size_t))
```

Границы Ctags · строки 184–191

```
190 Возвращает _sink.async_write_some(buffers, std::forward<WriteHandler>(handler))
```

<a id="sym-1730047"></a>

## boost::process::v1::detail::windows::async_pipe::sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 193 · function

```
const handle_type & boost::process::v1::detail::windows::async_pipe::sink() const
```

Границы Ctags · строки 193–193

```
193 Возвращает _sink
```

<a id="sym-1730048"></a>

## boost::process::v1::detail::windows::async_pipe::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 194 · function

```
const handle_type & boost::process::v1::detail::windows::async_pipe::source() const
```

Границы Ctags · строки 194–194

```
194 Возвращает _source
```

<a id="sym-1730049"></a>

## boost::process::v1::detail::windows::async_pipe::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 196 · function

```
handle_type && boost::process::v1::detail::windows::async_pipe::source()
```

Возвращает результат std::move с аргументами _source. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 196–196

```
196 Возвращает std::move(_source)
```

<a id="sym-1730050"></a>

## boost::process::v1::detail::windows::async_pipe::sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 197 · function

```
handle_type && boost::process::v1::detail::windows::async_pipe::sink()
```

Возвращает результат std::move с аргументами _sink. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 197–197

```
197 Возвращает std::move(_sink)
```

<a id="sym-1730051"></a>

## boost::process::v1::detail::windows::async_pipe::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 199 · function

```
handle_type boost::process::v1::detail::windows::async_pipe::source(::boost::asio::io_context & ios)
```

AST · строки 199–205

```
201 Объявляет — ::boost::asio::windows::stream_handle stolen(ios.get_executor(), _source.native_handle());
202 Объявляет — boost::system::error_code ec;
203 Вызывает _source.assign(::boost::winapi::INVALID_HANDLE_VALUE_, ec)
204 Возвращает stolen
```

<a id="sym-1730052"></a>

## boost::process::v1::detail::windows::async_pipe::sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 206 · function

```
handle_type boost::process::v1::detail::windows::async_pipe::sink(::boost::asio::io_context & ios)
```

AST · строки 206–212

```
208 Объявляет — ::boost::asio::windows::stream_handle stolen(ios.get_executor(), _sink.native_handle());
209 Объявляет — boost::system::error_code ec;
210 Вызывает _sink.assign(::boost::winapi::INVALID_HANDLE_VALUE_, ec)
211 Возвращает stolen
```

<a id="sym-1730053"></a>

## boost::process::v1::detail::windows::async_pipe::source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 214 · function

```
handle_type boost::process::v1::detail::windows::async_pipe::source(::boost::asio::io_context & ios) const
```

AST · строки 214–229

```
216 Объявляет — auto proc = ::boost::winapi::GetCurrentProcess();
218 Объявляет — ::boost::winapi::HANDLE_ source;
219 Объявляет — auto source_in = const_cast<handle_type&>(_source).native_handle();
220 Если (source_in == ::boost::winapi::INVALID_HANDLE_VALUE_)
221   Записывает в source значение ::boost::winapi::INVALID_HANDLE_VALUE_
222 Иначе
222   Если (!::boost::winapi::DuplicateHandle( proc, source_in, proc, &source, 0, static_cast<::boost::winapi::BOOL_>(true), ::boost::winapi::DUPLICATE_SAME_ACCESS_))
226     Вызывает throw_last_error("Duplicate Pipe Failed")
228 Возвращает ::boost::asio::windows::stream_handle(ios.get_executor(), source)
```

<a id="sym-1730054"></a>

## boost::process::v1::detail::windows::async_pipe::sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 230 · function

```
handle_type boost::process::v1::detail::windows::async_pipe::sink(::boost::asio::io_context & ios) const
```

AST · строки 230–245

```
232 Объявляет — auto proc = ::boost::winapi::GetCurrentProcess();
234 Объявляет — ::boost::winapi::HANDLE_ sink;
235 Объявляет — auto sink_in = const_cast<handle_type&>(_sink).native_handle();
236 Если (sink_in == ::boost::winapi::INVALID_HANDLE_VALUE_)
237   Записывает в sink значение ::boost::winapi::INVALID_HANDLE_VALUE_
238 Иначе
238   Если (!::boost::winapi::DuplicateHandle( proc, sink_in, proc, &sink, 0, static_cast<::boost::winapi::BOOL_>(true), ::boost::winapi::DUPLICATE_SAME_ACCESS_))
242     Вызывает throw_last_error("Duplicate Pipe Failed")
244 Возвращает ::boost::asio::windows::stream_handle(ios.get_executor(), sink)
```

<a id="sym-1730055"></a>

## boost::process::v1::detail::windows::async_pipe::async_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 248 · function

```
boost::process::v1::detail::windows::async_pipe::async_pipe(const async_pipe & p)
```

AST · строки 248–282

```
248 Инициализирует — : _source(const_cast<handle_type&>(p._source).get_executor()), _sink (const_cast<handle_type&>(p._sink).get_executor())
253 Объявляет — auto proc = ::boost::winapi::GetCurrentProcess();
255 Объявляет — ::boost::winapi::HANDLE_ source;
256 Объявляет — ::boost::winapi::HANDLE_ sink;
259 Объявляет — auto source_in = const_cast<handle_type&>(p._source).native_handle();
260 Объявляет — auto sink_in = const_cast<handle_type&>(p._sink).native_handle();
262 Если (source_in == ::boost::winapi::INVALID_HANDLE_VALUE_)
263   Записывает в source значение ::boost::winapi::INVALID_HANDLE_VALUE_
264 Иначе
264   Если (!::boost::winapi::DuplicateHandle( proc, source_in, proc, &source, 0, static_cast<::boost::winapi::BOOL_>(true), ::boost::winapi::DUPLICATE_SAME_ACCESS_))
268     Вызывает throw_last_error("Duplicate Pipe Failed")
270 Если (sink_in == ::boost::winapi::INVALID_HANDLE_VALUE_)
271   Записывает в sink значение ::boost::winapi::INVALID_HANDLE_VALUE_
272 Иначе
272   Если (!::boost::winapi::DuplicateHandle( proc, sink_in, proc, &sink, 0, static_cast<::boost::winapi::BOOL_>(true), ::boost::winapi::DUPLICATE_SAME_ACCESS_))
276     Вызывает throw_last_error("Duplicate Pipe Failed")
278 Если (source != ::boost::winapi::INVALID_HANDLE_VALUE_)
279   Вызывает _source.assign(source)
280 Если (sink != ::boost::winapi::INVALID_HANDLE_VALUE_)
281   Вызывает _sink. assign(sink)
```

<a id="sym-1730056"></a>

## boost::process::v1::detail::windows::async_pipe::async_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 285 · function

```
boost::process::v1::detail::windows::async_pipe::async_pipe(boost::asio::io_context & ios_source,boost::asio::io_context & ios_sink,const std::string & name,bool private_)
```

AST с фрагментами · строки 285–322

```
287 Инициализирует — : _source(ios_source), _sink(ios_sink)
289 Объявляет — static constexpr int FILE_FLAG_OVERLAPPED_ = 0x40000000;
291 Фрагмент с неоднозначным синтаксисом — ::boost::winapi::HANDLE_ source = ::boost::winapi::create_named_pipe( #if defined(BOOST_NO_ANSI_APIS) ::boost::process::v1::detail::convert(name).c_str(), #else name.c_str(), #endif ::boost::winapi::PIPE_ACCESS_INBOUND_ | FILE_FLAG_OVERLAPPED_, //write flag 0, private_ ? 1 : ::boost::winapi::PIPE_UNLIMITED_INSTANCES_, 8192, 8192, 0, nullptr); if (source == boost::winapi::INVALID_HANDLE_VALUE_) ::boost::process::v1::detail::throw_last_error("create_named_pipe(" + name + ") failed"); _source.assign(source); ::boost::winapi::HANDLE_ sink = boost::winapi::create_file( #if defined(BOOST_NO_ANSI_APIS) ::boost::process::v1::detail::convert(name).c_str(), #else name.c_str(), #endif ::boost::winapi::GENERIC_WRITE_, 0, nullptr, ::boost::winapi::OPEN_EXISTING_, FILE_FLAG_OVERLAPPED_, //to allow read nullptr); if (sink == ::boost::winapi::INVALID_HANDLE_VALUE_) ::boost::process::v1::detail::throw_last_error("create_file() failed"); _sink.assign(sink);
```

<a id="sym-1730057"></a>

## boost::process::v1::detail::windows::async_pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 325 · function

```
async_pipe & boost::process::v1::detail::windows::async_pipe::operator =(const basic_pipe<CharT,Traits> & p)
```

Границы Ctags · строки 325–360

```
327 Объявляет — auto proc = ::boost::winapi::GetCurrentProcess();
329 Объявляет — ::boost::winapi::HANDLE_ source;
330 Объявляет — ::boost::winapi::HANDLE_ sink;
333 Объявляет — auto source_in = p.native_source();
334 Объявляет — auto sink_in = p.native_sink();
336 Если (source_in == ::boost::winapi::INVALID_HANDLE_VALUE_)
337   Записывает в source значение ::boost::winapi::INVALID_HANDLE_VALUE_
338 Иначе
338   Если (!::boost::winapi::DuplicateHandle( proc, source_in.native_handle(), proc, &source, 0, static_cast<::boost::winapi::BOOL_>(true), ::boost::winapi::DUPLICATE_SAME_ACCESS_))
342     Вызывает throw_last_error("Duplicate Pipe Failed")
344 Если (sink_in == ::boost::winapi::INVALID_HANDLE_VALUE_)
345   Записывает в sink значение ::boost::winapi::INVALID_HANDLE_VALUE_
346 Иначе
346   Если (!::boost::winapi::DuplicateHandle( proc, sink_in.native_handle(), proc, &sink, 0, static_cast<::boost::winapi::BOOL_>(true), ::boost::winapi::DUPLICATE_SAME_ACCESS_))
350     Вызывает throw_last_error("Duplicate Pipe Failed")
353 Если (source != ::boost::winapi::INVALID_HANDLE_VALUE_)
354   Вызывает _source.assign(source)
356 Если (sink != ::boost::winapi::INVALID_HANDLE_VALUE_)
357   Вызывает _sink.assign(sink)
359 Возвращает *this
```

<a id="sym-1730058"></a>

## boost::process::v1::detail::windows::async_pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 362 · function

```
async_pipe & boost::process::v1::detail::windows::async_pipe::operator =(const async_pipe & p)
```

Границы Ctags · строки 362–403

```
364 Объявляет — auto proc = ::boost::winapi::GetCurrentProcess();
366 Объявляет — ::boost::winapi::HANDLE_ source;
367 Объявляет — ::boost::winapi::HANDLE_ sink;
370 Объявляет — auto &source_in = const_cast<::boost::asio::windows::stream_handle &>(p._source);
371 Объявляет — auto &sink_in = const_cast<::boost::asio::windows::stream_handle &>(p._sink);
373 Вызывает source_in.get_executor()
375 Если (source_in.native_handle() == ::boost::winapi::INVALID_HANDLE_VALUE_)
376   Записывает в source значение ::boost::winapi::INVALID_HANDLE_VALUE_
377 Иначе
377   Если (!::boost::winapi::DuplicateHandle( proc, source_in.native_handle(), proc, &source, 0, static_cast<::boost::winapi::BOOL_>(true), ::boost::winapi::DUPLICATE_SAME_ACCESS_))
381     Вызывает throw_last_error("Duplicate Pipe Failed")
383 Если (sink_in.native_handle() == ::boost::winapi::INVALID_HANDLE_VALUE_)
384   Записывает в sink значение ::boost::winapi::INVALID_HANDLE_VALUE_
385 Иначе
385   Если (!::boost::winapi::DuplicateHandle( proc, sink_in.native_handle(), proc, &sink, 0, static_cast<::boost::winapi::BOOL_>(true), ::boost::winapi::DUPLICATE_SAME_ACCESS_))
389     Вызывает throw_last_error("Duplicate Pipe Failed")
392 Если (source != ::boost::winapi::INVALID_HANDLE_VALUE_)
393   Записывает в _source значение ::boost::asio::windows::stream_handle(source_in.get_executor(), source)
394 Иначе
395   Записывает в _source значение ::boost::asio::windows::stream_handle(source_in.get_executor())
397 Если (sink != ::boost::winapi::INVALID_HANDLE_VALUE_)
398   Записывает в _sink значение ::boost::asio::windows::stream_handle(source_in.get_executor(), sink)
399 Иначе
400   Записывает в _sink значение ::boost::asio::windows::stream_handle(source_in.get_executor())
402 Возвращает *this
```

<a id="sym-1730059"></a>

## boost::process::v1::detail::windows::async_pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 405 · function

```
async_pipe & boost::process::v1::detail::windows::async_pipe::operator =(async_pipe && rhs)
```

Границы Ctags · строки 405–410

```
407 Записывает в _source значение std::move(rhs._source)
408 Записывает в _sink значение std::move(rhs._sink)
409 Возвращает *this
```

<a id="sym-1730060"></a>

## boost::process::v1::detail::windows::async_pipe::operator basic_pipe<CharT,Traits>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 413 · function

```
boost::process::v1::detail::windows::async_pipe::operator basic_pipe<CharT,Traits>() const
```

Границы Ctags · строки 413–441

```
415 Объявляет — auto proc = ::boost::winapi::GetCurrentProcess();
417 Объявляет — ::boost::winapi::HANDLE_ source;
418 Объявляет — ::boost::winapi::HANDLE_ sink;
421 Объявляет — auto source_in = const_cast<::boost::asio::windows::stream_handle &>(_source).native_handle();
422 Объявляет — auto sink_in = const_cast<::boost::asio::windows::stream_handle &>(_sink).native_handle();
424 Если (source_in == ::boost::winapi::INVALID_HANDLE_VALUE_)
425   Записывает в source значение ::boost::winapi::INVALID_HANDLE_VALUE_
426 Иначе
426   Если (!::boost::winapi::DuplicateHandle( proc, source_in, proc, &source, 0, static_cast<::boost::winapi::BOOL_>(true), ::boost::winapi::DUPLICATE_SAME_ACCESS_))
430     Вызывает throw_last_error("Duplicate Pipe Failed")
432 Если (sink_in == ::boost::winapi::INVALID_HANDLE_VALUE_)
433   Записывает в sink значение ::boost::winapi::INVALID_HANDLE_VALUE_
434 Иначе
434   Если (!::boost::winapi::DuplicateHandle( proc, sink_in, proc, &sink, 0, static_cast<::boost::winapi::BOOL_>(true), ::boost::winapi::DUPLICATE_SAME_ACCESS_))
438     Вызывает throw_last_error("Duplicate Pipe Failed")
440 Возвращает basic_pipe<CharT, Traits>{source, sink}
```

<a id="sym-1730061"></a>

## boost::process::v1::detail::windows::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 443 · function

```
bool boost::process::v1::detail::windows::operator ==(const async_pipe & lhs,const async_pipe & rhs)
```

AST · строки 443–447

```
445 Возвращает compare_handles(lhs.native_source(), rhs.native_source()) && compare_handles(lhs.native_sink(), rhs.native_sink())
```

<a id="sym-1730062"></a>

## boost::process::v1::detail::windows::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 449 · function

```
bool boost::process::v1::detail::windows::operator !=(const async_pipe & lhs,const async_pipe & rhs)
```

AST · строки 449–453

```
451 Возвращает !compare_handles(lhs.native_source(), rhs.native_source()) || !compare_handles(lhs.native_sink(), rhs.native_sink())
```

<a id="sym-1730063"></a>

## boost::process::v1::detail::windows::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 456 · function

```
bool boost::process::v1::detail::windows::operator ==(const async_pipe & lhs,const basic_pipe<Char,Traits> & rhs)
```

AST · строки 456–460

```
458 Возвращает compare_handles(lhs.native_source(), rhs.native_source()) && compare_handles(lhs.native_sink(), rhs.native_sink())
```

<a id="sym-1730064"></a>

## boost::process::v1::detail::windows::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 463 · function

```
bool boost::process::v1::detail::windows::operator !=(const async_pipe & lhs,const basic_pipe<Char,Traits> & rhs)
```

AST · строки 463–467

```
465 Возвращает !compare_handles(lhs.native_source(), rhs.native_source()) || !compare_handles(lhs.native_sink(), rhs.native_sink())
```

<a id="sym-1730065"></a>

## boost::process::v1::detail::windows::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 470 · function

```
bool boost::process::v1::detail::windows::operator ==(const basic_pipe<Char,Traits> & lhs,const async_pipe & rhs)
```

AST · строки 470–474

```
472 Возвращает compare_handles(lhs.native_source(), rhs.native_source()) && compare_handles(lhs.native_sink(), rhs.native_sink())
```

<a id="sym-1730066"></a>

## boost::process::v1::detail::windows::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/async_pipe.hpp, строка 477 · function

```
bool boost::process::v1::detail::windows::operator !=(const basic_pipe<Char,Traits> & lhs,const async_pipe & rhs)
```

AST · строки 477–481

```
479 Возвращает !compare_handles(lhs.native_source(), rhs.native_source()) || !compare_handles(lhs.native_sink(), rhs.native_sink())
```

<a id="sym-1730067"></a>

## boost::process::v1::detail::windows::build_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_cmd.hpp, строка 31 · function

```
std::string boost::process::v1::detail::windows::build_args(const std::string & exe,std::vector<std::string> && data)
```

AST · строки 31–77

```
33 Объявляет — std::string st = exe;
36 Если (!exe.empty())
38   Объявляет — auto it = st.find_first_of(" \"");
40   Если (it != st.npos)
43     Вызывает boost::replace_all(st, "\"", "\"\"")
46     Вызывает st.insert(st.begin(), '"')
47     Обновляет st операцией += с '"'
51 Перебор — for (auto & arg : data)
53   Если (!arg.empty())
55     Объявляет — auto it = arg.find_first_of(" \"");
56     Если (it != arg.npos)
59       Вызывает boost::replace_all(arg, "\"", "\"\"")
62       Вызывает arg.insert(arg.begin(), '"')
63       Обновляет arg операцией += с '"'
66   Иначе
68     Записывает в arg значение "\"\""
71   Если (!st.empty())
72     Обновляет st операцией += с ' '
74   Обновляет st операцией += с arg
76 Возвращает st
```

<a id="sym-1730068"></a>

## boost::process::v1::detail::windows::build_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_cmd.hpp, строка 79 · function

```
std::wstring boost::process::v1::detail::windows::build_args(const std::wstring & exe,std::vector<std::wstring> && data)
```

AST · строки 79–125

```
81 Объявляет — std::wstring st = exe;
84 Если (!exe.empty())
86   Объявляет — auto it = st.find_first_of(L" \"");
88   Если (it != st.npos)
91     Вызывает boost::replace_all(st, L"\"", L"\"\"")
94     Вызывает st.insert(st.begin(), L'"')
95     Обновляет st операцией += с L'"'
99 Перебор — for(auto & arg : data)
101   Если (!arg.empty())
103     Объявляет — auto it = arg.find_first_of(L" \"");
104     Если (it != arg.npos)
107       Вызывает boost::replace_all(arg, L"\"", L"\"\"")
110       Вызывает arg.insert(arg.begin(), L'"')
111       Обновляет arg операцией += с '"'
114   Иначе
116     Записывает в arg значение L"\"\""
119   Если (!st.empty())
120     Обновляет st операцией += с L' '
122   Обновляет st операцией += с arg
124 Возвращает st
```

<a id="sym-1730069"></a>

## boost::process::v1::detail::windows::exe_cmd_init::c_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_cmd.hpp, строка 133 · function

```
const char * boost::process::v1::detail::windows::exe_cmd_init::c_arg(char)
```

AST · строки 133–133

```
133 Возвращает "/c"
```

<a id="sym-1730070"></a>

## boost::process::v1::detail::windows::exe_cmd_init::c_arg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_cmd.hpp, строка 134 · function

```
const wchar_t * boost::process::v1::detail::windows::exe_cmd_init::c_arg(wchar_t)
```

AST · строки 134–134

```
134 Возвращает L"/c"
```

<a id="sym-1730071"></a>

## boost::process::v1::detail::windows::exe_cmd_init::exe_cmd_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_cmd.hpp, строка 136 · function

```
boost::process::v1::detail::windows::exe_cmd_init::exe_cmd_init(const string_type & exe,bool cmd_only=false)
```

AST · строки 136–137

```
137 Инициализирует — : exe(exe), args({}), cmd_only(cmd_only)
137 Пустое тело функции.
```

<a id="sym-1730072"></a>

## boost::process::v1::detail::windows::exe_cmd_init::exe_cmd_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_cmd.hpp, строка 138 · function

```
boost::process::v1::detail::windows::exe_cmd_init::exe_cmd_init(string_type && exe,bool cmd_only=false)
```

AST · строки 138–139

```
139 Инициализирует — : exe(std::move(exe)), args({}), cmd_only(cmd_only)
139 Пустое тело функции.
```

<a id="sym-1730073"></a>

## boost::process::v1::detail::windows::exe_cmd_init::exe_cmd_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_cmd.hpp, строка 141 · function

```
boost::process::v1::detail::windows::exe_cmd_init::exe_cmd_init(string_type && exe,std::vector<string_type> && args)
```

AST · строки 141–142

```
142 Инициализирует — : exe(std::move(exe)), args(build_args(this->exe, std::move(args))), cmd_only(false)
142 Пустое тело функции.
```

<a id="sym-1730074"></a>

## boost::process::v1::detail::windows::exe_cmd_init::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_cmd.hpp, строка 144 · function

```
void boost::process::v1::detail::windows::exe_cmd_init::on_setup(Executor & exec) const
```

AST · строки 144–154

```
147 Если (cmd_only && args.empty())
148   Записывает в exec.cmd_line значение exe.c_str()
149 Иначе
151   Записывает в exec.exe значение exe.c_str()
152   Записывает в exec.cmd_line значение args.c_str()
```

<a id="sym-1730075"></a>

## boost::process::v1::detail::windows::exe_cmd_init::exe_args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_cmd.hpp, строка 155 · function

```
exe_cmd_init<Char> boost::process::v1::detail::windows::exe_cmd_init::exe_args(string_type && exe,std::vector<string_type> && args)
```

AST · строки 155–158

```
157 Возвращает exe_cmd_init<Char>(std::move(exe), std::move(args))
```

<a id="sym-1730076"></a>

## boost::process::v1::detail::windows::exe_cmd_init::cmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_cmd.hpp, строка 159 · function

```
exe_cmd_init<Char> boost::process::v1::detail::windows::exe_cmd_init::cmd(string_type && cmd)
```

AST · строки 159–162

```
161 Возвращает exe_cmd_init<Char>(std::move(cmd), true)
```

<a id="sym-1730077"></a>

## boost::process::v1::detail::windows::exe_cmd_init::exe_args_shell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_cmd.hpp, строка 163 · function

```
exe_cmd_init<Char> boost::process::v1::detail::windows::exe_cmd_init::exe_args_shell(string_type && exe,std::vector<string_type> && args)
```

AST · строки 163–170

```
165 Объявляет — std::vector<string_type> args_ = {c_arg(Char()), std::move(exe)};
166 Вызывает args_.insert(args_.end(), std::make_move_iterator(args.begin()), std::make_move_iterator(args.end()))
167 Объявляет — string_type sh = get_shell(Char());
169 Возвращает exe_cmd_init<Char>(std::move(sh), std::move(args_))
```

<a id="sym-1730078"></a>

## boost::process::v1::detail::windows::exe_cmd_init::get_shell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_cmd.hpp, строка 173 · function

```
std::string boost::process::v1::detail::windows::exe_cmd_init::get_shell(char)
```

AST · строки 173–173

```
173 Возвращает shell(). string()
```

<a id="sym-1730079"></a>

## boost::process::v1::detail::windows::exe_cmd_init::get_shell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_cmd.hpp, строка 174 · function

```
std::wstring boost::process::v1::detail::windows::exe_cmd_init::get_shell(wchar_t)
```

AST · строки 174–174

```
174 Возвращает shell().wstring()
```

<a id="sym-1730080"></a>

## boost::process::v1::detail::windows::exe_cmd_init::get_shell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_cmd.hpp, строка 176 · function

```
std::string boost::process::v1::detail::windows::exe_cmd_init::get_shell(char)
```

AST · строки 176–176

```
176 Возвращает shell(). string(codecvt())
```

<a id="sym-1730081"></a>

## boost::process::v1::detail::windows::exe_cmd_init::get_shell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_cmd.hpp, строка 177 · function

```
std::wstring boost::process::v1::detail::windows::exe_cmd_init::get_shell(wchar_t)
```

AST · строки 177–177

```
177 Возвращает shell().wstring(codecvt())
```

<a id="sym-1730082"></a>

## boost::process::v1::detail::windows::exe_cmd_init::cmd_shell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_cmd.hpp, строка 180 · function

```
exe_cmd_init<Char> boost::process::v1::detail::windows::exe_cmd_init::cmd_shell(string_type && cmd)
```

AST · строки 180–188

```
182 Объявляет — std::vector<string_type> args = {c_arg(Char()), std::move(cmd)};
183 Объявляет — string_type sh = get_shell(Char());
185 Возвращает exe_cmd_init<Char>( std::move(sh), std::move(args))
```

<a id="sym-1730083"></a>

## boost::process::v1::detail::windows::basic_pipe::basic_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 37 · function

```
boost::process::v1::detail::windows::basic_pipe::basic_pipe(::boost::winapi::HANDLE_ source,::boost::winapi::HANDLE_ sink)
```

AST · строки 37–38

```
38 Инициализирует — : _source(source), _sink(sink)
38 Пустое тело функции.
```

<a id="sym-1730084"></a>

## boost::process::v1::detail::windows::basic_pipe::basic_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 39 · prototype

```
boost::process::v1::detail::windows::basic_pipe::basic_pipe(const std::string & name)
```

[Разбор связанной реализации](symbols-1731.md#sym-1730100)

<a id="sym-1730085"></a>

## boost::process::v1::detail::windows::basic_pipe::basic_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 40 · prototype

```
boost::process::v1::detail::windows::basic_pipe::basic_pipe(const basic_pipe & p)
```

[Разбор связанной реализации](symbols-1731.md#sym-1730099)

<a id="sym-1730086"></a>

## boost::process::v1::detail::windows::basic_pipe::basic_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 41 · function

```
boost::process::v1::detail::windows::basic_pipe::basic_pipe(basic_pipe && lhs)
```

AST · строки 41–45

```
41 Инициализирует — : _source(lhs._source), _sink(lhs._sink)
43 Записывает в lhs._source значение ::boost::winapi::INVALID_HANDLE_VALUE_
44 Записывает в lhs._sink значение ::boost::winapi::INVALID_HANDLE_VALUE_
```

<a id="sym-1730087"></a>

## boost::process::v1::detail::windows::basic_pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 46 · prototype

```
basic_pipe & boost::process::v1::detail::windows::basic_pipe::operator =(const basic_pipe & p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730088"></a>

## boost::process::v1::detail::windows::basic_pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 47 · prototype

```
basic_pipe & boost::process::v1::detail::windows::basic_pipe::operator =(basic_pipe && lhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730089"></a>

## boost::process::v1::detail::windows::basic_pipe::~basic_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 48 · function

```
boost::process::v1::detail::windows::basic_pipe::~basic_pipe()
```

AST · строки 48–54

```
50 Если (_sink != ::boost::winapi::INVALID_HANDLE_VALUE_)
51   Вызывает ::boost::winapi::CloseHandle(_sink)
52 Если (_source != ::boost::winapi::INVALID_HANDLE_VALUE_)
53   Вызывает ::boost::winapi::CloseHandle(_source)
```

<a id="sym-1730090"></a>

## boost::process::v1::detail::windows::basic_pipe::native_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 55 · function

```
native_handle_type boost::process::v1::detail::windows::basic_pipe::native_source() const
```

AST · строки 55–55

```
55 Возвращает _source
```

<a id="sym-1730091"></a>

## boost::process::v1::detail::windows::basic_pipe::native_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 56 · function

```
native_handle_type boost::process::v1::detail::windows::basic_pipe::native_sink() const
```

AST · строки 56–56

```
56 Возвращает _sink
```

<a id="sym-1730092"></a>

## boost::process::v1::detail::windows::basic_pipe::assign_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 58 · function

```
void boost::process::v1::detail::windows::basic_pipe::assign_source(native_handle_type h)
```

Выполняет присваивание _source из h. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в _source значение h
```

<a id="sym-1730093"></a>

## boost::process::v1::detail::windows::basic_pipe::assign_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 59 · function

```
void boost::process::v1::detail::windows::basic_pipe::assign_sink(native_handle_type h)
```

Выполняет присваивание _sink из h. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в _sink значение h
```

<a id="sym-1730094"></a>

## boost::process::v1::detail::windows::basic_pipe::basic_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 61 · function

```
boost::process::v1::detail::windows::basic_pipe::basic_pipe()
```

AST · строки 61–66

```
63 Если (!::boost::winapi::CreatePipe(&_source, &_sink, nullptr, 0))
64   Вызывает throw_last_error("CreatePipe() failed")
```

<a id="sym-1730095"></a>

## boost::process::v1::detail::windows::basic_pipe::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 68 · function

```
int_type boost::process::v1::detail::windows::basic_pipe::write(const char_type * data,int_type count)
```

AST · строки 68–83

```
70 Объявляет — ::boost::winapi::DWORD_ write_len;
71 Если (!::boost::winapi::WriteFile( _sink, data, count * sizeof(char_type), &write_len, nullptr ))
75   Объявляет — auto ec = ::boost::process::v1::detail::get_last_error();
76   Если ((ec.value() == ::boost::winapi::ERROR_BROKEN_PIPE_) || (ec.value() == ::boost::winapi::ERROR_NO_DATA_))
78     Возвращает 0
79   Иначе
80     Выбрасывает исключение — throw process_error(ec, "WriteFile failed");
82 Возвращает static_cast<int_type>(write_len)
```

<a id="sym-1730096"></a>

## boost::process::v1::detail::windows::basic_pipe::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 84 · function

```
int_type boost::process::v1::detail::windows::basic_pipe::read(char_type * data,int_type count)
```

AST · строки 84–99

```
86 Объявляет — ::boost::winapi::DWORD_ read_len;
87 Если (!::boost::winapi::ReadFile( _source, data, count * sizeof(char_type), &read_len, nullptr ))
91   Объявляет — auto ec = ::boost::process::v1::detail::get_last_error();
92   Если ((ec.value() == ::boost::winapi::ERROR_BROKEN_PIPE_) || (ec.value() == ::boost::winapi::ERROR_NO_DATA_))
94     Возвращает 0
95   Иначе
96     Выбрасывает исключение — throw process_error(ec, "ReadFile failed");
98 Возвращает static_cast<int_type>(read_len)
```

<a id="sym-1730097"></a>

## boost::process::v1::detail::windows::basic_pipe::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 101 · function

```
bool boost::process::v1::detail::windows::basic_pipe::is_open() const
```

AST · строки 101–105

```
103 Возвращает (_source != ::boost::winapi::INVALID_HANDLE_VALUE_) || (_sink != ::boost::winapi::INVALID_HANDLE_VALUE_)
```

<a id="sym-1730098"></a>

## boost::process::v1::detail::windows::basic_pipe::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 107 · function

```
void boost::process::v1::detail::windows::basic_pipe::close()
```

AST · строки 107–113

```
109 Вызывает ::boost::winapi::CloseHandle(_source)
110 Вызывает ::boost::winapi::CloseHandle(_sink)
111 Записывает в _source значение ::boost::winapi::INVALID_HANDLE_VALUE_
112 Записывает в _sink значение ::boost::winapi::INVALID_HANDLE_VALUE_
```

<a id="sym-1730099"></a>

## boost::process::v1::detail::windows::basic_pipe::basic_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 117 · function

```
boost::process::v1::detail::windows::basic_pipe::basic_pipe(const basic_pipe & p)
```

AST · строки 117–137

```
119 Объявляет — auto proc = ::boost::winapi::GetCurrentProcess();
121 Если (p._source == ::boost::winapi::INVALID_HANDLE_VALUE_)
122   Записывает в _source значение ::boost::winapi::INVALID_HANDLE_VALUE_
123 Иначе
123   Если (!::boost::winapi::DuplicateHandle( proc, p._source, proc, &_source, 0, static_cast<::boost::winapi::BOOL_>(true), ::boost::winapi::DUPLICATE_SAME_ACCESS_))
127     Вызывает throw_last_error("Duplicate Pipe Failed")
129 Если (p._sink == ::boost::winapi::INVALID_HANDLE_VALUE_)
130   Записывает в _sink значение ::boost::winapi::INVALID_HANDLE_VALUE_
131 Иначе
131   Если (!::boost::winapi::DuplicateHandle( proc, p._sink, proc, &_sink, 0, static_cast<::boost::winapi::BOOL_>(true), ::boost::winapi::DUPLICATE_SAME_ACCESS_))
135     Вызывает throw_last_error("Duplicate Pipe Failed")
```

<a id="sym-1730100"></a>

## boost::process::v1::detail::windows::basic_pipe::basic_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 140 · function

```
boost::process::v1::detail::windows::basic_pipe::basic_pipe(const std::string & name)
```

AST · строки 140–172

```
142 Объявляет — static constexpr int OPEN_EXISTING_ = 3;
143 Объявляет — static constexpr int FILE_FLAG_OVERLAPPED_ = 0x40000000;
146 Ветка препроцессора — #if BOOST_NO_ANSI_APIS
147   Объявляет — std::wstring name_ = boost::process::v1::detail::convert(name);
148   Ветка препроцессора — #else
149     Объявляет — auto &name_ = name;
151 Объявляет — ::boost::winapi::HANDLE_ source = ::boost::winapi::create_named_pipe( name_.c_str(), ::boost::winapi::PIPE_ACCESS_INBOUND_ | FILE_FLAG_OVERLAPPED_, //write flag 0, ::boost::winapi::PIPE_UNLIMITED_INSTANCES_, 8192, 8192, 0, nullptr);
157 Если (source == boost::winapi::INVALID_HANDLE_VALUE_)
158   Вызывает ::boost::process::v1::detail::throw_last_error("create_named_pipe() failed")
160 Объявляет — ::boost::winapi::HANDLE_ sink = boost::winapi::create_file( name_.c_str(), ::boost::winapi::GENERIC_WRITE_, 0, nullptr, OPEN_EXISTING_, FILE_FLAG_OVERLAPPED_, //to allow read nullptr);
167 Если (sink == ::boost::winapi::INVALID_HANDLE_VALUE_)
168   Вызывает ::boost::process::v1::detail::throw_last_error("create_file() failed")
170 Записывает в _source значение source
171 Записывает в _sink значение sink
```

<a id="sym-1730101"></a>

## boost::process::v1::detail::windows::basic_pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 175 · function

```
basic_pipe<Char,Traits> & boost::process::v1::detail::windows::basic_pipe::operator =(const basic_pipe & p)
```

Границы Ctags · строки 175–196

```
177 Объявляет — auto proc = ::boost::winapi::GetCurrentProcess();
179 Если (p._source == ::boost::winapi::INVALID_HANDLE_VALUE_)
180   Записывает в _source значение ::boost::winapi::INVALID_HANDLE_VALUE_
181 Иначе
181   Если (!::boost::winapi::DuplicateHandle( proc, p._source, proc, &_source, 0, static_cast<::boost::winapi::BOOL_>(true), ::boost::winapi::DUPLICATE_SAME_ACCESS_))
185     Вызывает throw_last_error("Duplicate Pipe Failed")
187 Если (p._sink == ::boost::winapi::INVALID_HANDLE_VALUE_)
188   Записывает в _sink значение ::boost::winapi::INVALID_HANDLE_VALUE_
189 Иначе
189   Если (!::boost::winapi::DuplicateHandle( proc, p._sink, proc, &_sink, 0, static_cast<::boost::winapi::BOOL_>(true), ::boost::winapi::DUPLICATE_SAME_ACCESS_))
193     Вызывает throw_last_error("Duplicate Pipe Failed")
195 Возвращает *this
```

<a id="sym-1730102"></a>

## boost::process::v1::detail::windows::basic_pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 199 · function

```
basic_pipe<Char,Traits> & boost::process::v1::detail::windows::basic_pipe::operator =(basic_pipe && lhs)
```

Границы Ctags · строки 199–212

```
201 Если (_source != ::boost::winapi::INVALID_HANDLE_VALUE_)
202   Вызывает ::boost::winapi::CloseHandle(_source)
204 Если (_sink != ::boost::winapi::INVALID_HANDLE_VALUE_)
205   Вызывает ::boost::winapi::CloseHandle(_sink)
207 Записывает в _source значение lhs._source
208 Записывает в _sink значение lhs._sink
209 Записывает в lhs._source значение ::boost::winapi::INVALID_HANDLE_VALUE_
210 Записывает в lhs._sink значение ::boost::winapi::INVALID_HANDLE_VALUE_
211 Возвращает *this
```

<a id="sym-1730103"></a>

## boost::process::v1::detail::windows::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 215 · function

```
bool boost::process::v1::detail::windows::operator ==(const basic_pipe<Char,Traits> & lhs,const basic_pipe<Char,Traits> & rhs)
```

AST · строки 215–219

```
217 Возвращает compare_handles(lhs.native_source(), rhs.native_source()) && compare_handles(lhs.native_sink(), rhs.native_sink())
```

<a id="sym-1730104"></a>

## boost::process::v1::detail::windows::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/basic_pipe.hpp, строка 222 · function

```
bool boost::process::v1::detail::windows::operator !=(const basic_pipe<Char,Traits> & lhs,const basic_pipe<Char,Traits> & rhs)
```

AST · строки 222–226

```
224 Возвращает !compare_handles(lhs.native_source(), rhs.native_source()) || !compare_handles(lhs.native_sink(), rhs.native_sink())
```

<a id="sym-1730105"></a>

## boost::process::v1::detail::windows::child_handle::child_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/child_handle.hpp, строка 27 · function

```
boost::process::v1::detail::windows::child_handle::child_handle(const::boost::winapi::PROCESS_INFORMATION_ & pi)
```

AST · строки 27–29

```
27 Инициализирует — : proc_info(pi)
29 Пустое тело функции.
```

<a id="sym-1730106"></a>

## boost::process::v1::detail::windows::child_handle::child_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/child_handle.hpp, строка 31 · function

```
boost::process::v1::detail::windows::child_handle::child_handle(pid_t pid)
```

AST · строки 31–43

```
31 Инициализирует — : proc_info{nullptr, nullptr, 0,0}
34 Объявляет — auto h = ::boost::winapi::OpenProcess( ::boost::winapi::PROCESS_ALL_ACCESS_, static_cast<::boost::winapi::BOOL_>(0), pid);
39 Если (h == nullptr)
40   Вызывает throw_last_error("OpenProcess() failed")
41 Записывает в proc_info.hProcess значение h
42 Записывает в proc_info.dwProcessId значение pid
```

<a id="sym-1730107"></a>

## boost::process::v1::detail::windows::child_handle::child_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/child_handle.hpp, строка 45 · prototype

```
boost::process::v1::detail::windows::child_handle::child_handle()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730108"></a>

## boost::process::v1::detail::windows::child_handle::~child_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/child_handle.hpp, строка 46 · function

```
boost::process::v1::detail::windows::child_handle::~child_handle()
```

AST · строки 46–50

```
48 Вызывает ::boost::winapi::CloseHandle(proc_info.hProcess)
49 Вызывает ::boost::winapi::CloseHandle(proc_info.hThread)
```

<a id="sym-1730109"></a>

## boost::process::v1::detail::windows::child_handle::child_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/child_handle.hpp, строка 51 · prototype

```
boost::process::v1::detail::windows::child_handle::child_handle(const child_handle & c)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1730110"></a>

## boost::process::v1::detail::windows::child_handle::child_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/child_handle.hpp, строка 52 · function

```
boost::process::v1::detail::windows::child_handle::child_handle(child_handle && c)
```

AST · строки 52–56

```
52 Инициализирует — : proc_info(c.proc_info)
54 Записывает в c.proc_info.hProcess значение ::boost::winapi::invalid_handle_value
55 Записывает в c.proc_info.hThread значение ::boost::winapi::invalid_handle_value
```

<a id="sym-1730111"></a>

## boost::process::v1::detail::windows::child_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/child_handle.hpp, строка 57 · prototype

```
child_handle & boost::process::v1::detail::windows::child_handle::operator =(const child_handle & c)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1730112"></a>

## boost::process::v1::detail::windows::child_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/child_handle.hpp, строка 58 · function

```
child_handle & boost::process::v1::detail::windows::child_handle::operator =(child_handle && c)
```

Границы Ctags · строки 58–66

```
60 Вызывает ::boost::winapi::CloseHandle(proc_info.hProcess)
61 Вызывает ::boost::winapi::CloseHandle(proc_info.hThread)
62 Записывает в proc_info значение c.proc_info
63 Записывает в c.proc_info.hProcess значение ::boost::winapi::invalid_handle_value
64 Записывает в c.proc_info.hThread значение ::boost::winapi::invalid_handle_value
65 Возвращает *this
```

<a id="sym-1730113"></a>

## boost::process::v1::detail::windows::child_handle::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/child_handle.hpp, строка 68 · function

```
pid_t boost::process::v1::detail::windows::child_handle::id() const
```

AST · строки 68–71

```
70 Возвращает static_cast<pid_t>(proc_info.dwProcessId)
```

<a id="sym-1730114"></a>

## boost::process::v1::detail::windows::child_handle::process_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/child_handle.hpp, строка 74 · function

```
process_handle_t boost::process::v1::detail::windows::child_handle::process_handle() const
```

AST · строки 74–74

```
74 Возвращает proc_info.hProcess
```

<a id="sym-1730115"></a>

## boost::process::v1::detail::windows::child_handle::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/child_handle.hpp, строка 76 · function

```
bool boost::process::v1::detail::windows::child_handle::valid() const
```

AST · строки 76–80

```
78 Возвращает (proc_info.hProcess != nullptr) && (proc_info.hProcess != ::boost::winapi::INVALID_HANDLE_VALUE_)
```

<a id="sym-1730116"></a>

## boost::process::v1::detail::windows::child_handle::in_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/child_handle.hpp, строка 81 · function

```
bool boost::process::v1::detail::windows::child_handle::in_group() const
```

AST · строки 81–87

```
83 Объявляет — ::boost::winapi::BOOL_ value;
84 Если (!::boost::winapi::IsProcessInJob(proc_info.hProcess, nullptr, &value))
85   Вызывает throw_last_error("IsProcessInJob Failed")
86 Возвращает value!=0
```

<a id="sym-1730117"></a>

## boost::process::v1::detail::windows::child_handle::in_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/child_handle.hpp, строка 88 · function

```
bool boost::process::v1::detail::windows::child_handle::in_group(std::error_code & ec) const
```

AST · строки 88–94

```
90 Объявляет — ::boost::winapi::BOOL_ value;
91 Если (!::boost::winapi::IsProcessInJob(proc_info.hProcess, nullptr, &value))
92   Записывает в ec значение get_last_error()
93 Возвращает value!=0
```

<a id="sym-1730118"></a>

## boost::process::v1::detail::windows::close_in::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/close_in.hpp, строка 23 · function

```
void boost::process::v1::detail::windows::close_in::on_setup(WindowsExecutor & e) const
```

AST · строки 23–27

```
25 Записывает в e.startup_info.hStdInput значение boost::winapi::INVALID_HANDLE_VALUE_
26 Обновляет e.startup_info.dwFlags операцией |= с boost::winapi::STARTF_USESTDHANDLES_
```

<a id="sym-1730119"></a>

## boost::process::v1::detail::windows::close_out::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/close_out.hpp, строка 24 · prototype

```
void boost::process::v1::detail::windows::close_out::on_setup(WindowsExecutor & e) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1731.md#sym-1730120) · [вариант 2](symbols-1731.md#sym-1730121) · [вариант 3](symbols-1731.md#sym-1730122)

<a id="sym-1730120"></a>

## boost::process::v1::detail::windows::close_out::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/close_out.hpp, строка 29 · function

```
void boost::process::v1::detail::windows::close_out::on_setup(WindowsExecutor & e) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_PROCESS_WINDOWS_INITIALIZERS_CLOSE_OUT_HPP
```

AST · строки 29–33

```
31 Записывает в e.startup_info.hStdOutput значение ::boost::winapi::INVALID_HANDLE_VALUE_
32 Обновляет e.startup_info.dwFlags операцией |= с ::boost::winapi::STARTF_USESTDHANDLES_
```

<a id="sym-1730121"></a>

## boost::process::v1::detail::windows::close_out::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/close_out.hpp, строка 37 · function

```
void boost::process::v1::detail::windows::close_out::on_setup(WindowsExecutor & e) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_PROCESS_WINDOWS_INITIALIZERS_CLOSE_OUT_HPP
```

AST · строки 37–41

```
39 Записывает в e.startup_info.hStdError значение ::boost::winapi::INVALID_HANDLE_VALUE_
40 Обновляет e.startup_info.dwFlags операцией |= с ::boost::winapi::STARTF_USESTDHANDLES_
```

<a id="sym-1730122"></a>

## boost::process::v1::detail::windows::close_out::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/close_out.hpp, строка 45 · function

```
void boost::process::v1::detail::windows::close_out::on_setup(WindowsExecutor & e) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_PROCESS_WINDOWS_INITIALIZERS_CLOSE_OUT_HPP
```

AST · строки 45–50

```
47 Записывает в e.startup_info.hStdOutput значение ::boost::winapi::INVALID_HANDLE_VALUE_
48 Записывает в e.startup_info.hStdError значение ::boost::winapi::INVALID_HANDLE_VALUE_
49 Обновляет e.startup_info.dwFlags операцией |= с ::boost::winapi::STARTF_USESTDHANDLES_
```

<a id="sym-1730123"></a>

## boost::process::v1::detail::windows::cmd_setter_::cmd_setter_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/cmd.hpp, строка 29 · function

```
boost::process::v1::detail::windows::cmd_setter_::cmd_setter_(string_type && cmd_line)
```

AST · строки 29–29

```
29 Инициализирует — : _cmd_line(std::move(cmd_line))
29 Пустое тело функции.
```

<a id="sym-1730124"></a>

## boost::process::v1::detail::windows::cmd_setter_::cmd_setter_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/cmd.hpp, строка 30 · function

```
boost::process::v1::detail::windows::cmd_setter_::cmd_setter_(const string_type & cmd_line)
```

AST · строки 30–30

```
30 Инициализирует — : _cmd_line(cmd_line)
30 Пустое тело функции.
```

<a id="sym-1730125"></a>

## boost::process::v1::detail::windows::cmd_setter_::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/cmd.hpp, строка 32 · function

```
void boost::process::v1::detail::windows::cmd_setter_::on_setup(Executor & exec)
```

AST · строки 32–35

```
34 Записывает в exec.cmd_line значение _cmd_line.c_str()
```

<a id="sym-1730126"></a>

## boost::process::v1::detail::windows::cmd_setter_::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/cmd.hpp, строка 36 · function

```
const string_type & boost::process::v1::detail::windows::cmd_setter_::str() const
```

Границы Ctags · строки 36–36

```
36 Возвращает _cmd_line
```

<a id="sym-1730127"></a>

## boost::process::v1::detail::windows::compare_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/compare_handles.hpp, строка 15 · function

```
bool boost::process::v1::detail::windows::compare_handles(boost::winapi::HANDLE_ lhs,boost::winapi::HANDLE_ rhs)
```

AST · строки 15–35

```
17 Если ( (lhs == ::boost::winapi::INVALID_HANDLE_VALUE_) || (rhs == ::boost::winapi::INVALID_HANDLE_VALUE_))
19   Возвращает false
21 Если (lhs == rhs)
22   Возвращает true
24 Объявляет — ::boost::winapi::BY_HANDLE_FILE_INFORMATION_ lhs_info{0,{0,0},{0,0},{0,0},0,0,0,0,0,0};
25 Объявляет — ::boost::winapi::BY_HANDLE_FILE_INFORMATION_ rhs_info{0,{0,0},{0,0},{0,0},0,0,0,0,0,0};
27 Если (!::boost::winapi::GetFileInformationByHandle(lhs, &lhs_info))
28   Вызывает ::boost::process::v1::detail::throw_last_error("GetFileInformationByHandle")
30 Если (!::boost::winapi::GetFileInformationByHandle(rhs, &rhs_info))
31   Вызывает ::boost::process::v1::detail::throw_last_error("GetFileInformationByHandle")
33 Возвращает (lhs_info.nFileIndexHigh == rhs_info.nFileIndexHigh) && (lhs_info.nFileIndexLow == rhs_info.nFileIndexLow)
```

<a id="sym-1730128"></a>

## boost::process::v1::detail::windows::env_init::env_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/env_init.hpp, строка 25 · function

```
boost::process::v1::detail::windows::env_init::env_init(boost::process::v1::basic_environment<Char> && env)
```

AST · строки 25–25

```
25 Инициализирует — : env(std::move(env))
25 Пустое тело функции.
```

<a id="sym-1730129"></a>

## boost::process::v1::detail::windows::env_init::env_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/env_init.hpp, строка 26 · function

```
boost::process::v1::detail::windows::env_init::env_init(const boost::process::v1::basic_environment<Char> & env)
```

AST · строки 26–26

```
26 Инициализирует — : env(env)
26 Пустое тело функции.
```

<a id="sym-1730130"></a>

## boost::process::v1::detail::windows::env_init::creation_flag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/env_init.hpp, строка 28 · function

```
::boost::winapi::DWORD_ boost::process::v1::detail::windows::env_init::creation_flag(char)
```

AST · строки 28–28

```
28 Возвращает 0u
```

<a id="sym-1730131"></a>

## boost::process::v1::detail::windows::env_init::creation_flag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/env_init.hpp, строка 29 · function

```
::boost::winapi::DWORD_ boost::process::v1::detail::windows::env_init::creation_flag(wchar_t)
```

AST · строки 29–32

```
31 Возвращает ::boost::winapi::CREATE_UNICODE_ENVIRONMENT_
```

<a id="sym-1730132"></a>

## boost::process::v1::detail::windows::env_init::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/env_init.hpp, строка 35 · function

```
void boost::process::v1::detail::windows::env_init::on_setup(WindowsExecutor & exec) const
```

AST · строки 35–46

```
37 Объявляет — auto e = env.native_handle();
38 Если (*e == null_char<char>())
40   Вызывает exec.set_error(std::error_code(::boost::winapi::ERROR_BAD_ENVIRONMENT_, std::system_category()), "Empty Environment")
44 Записывает в exec.env значение e
45 Обновляет exec.creation_flags операцией |= с creation_flag(Char())
```

<a id="sym-1730133"></a>

## boost::process::v1::detail::windows::native_environment_impl::_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 25 · function

```
void boost::process::v1::detail::windows::native_environment_impl::_deleter(Char * p)
```

Передаёт управление boost::winapi::free_environment_strings с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает boost::winapi::free_environment_strings(p)
```

<a id="sym-1730134"></a>

## boost::process::v1::detail::windows::native_environment_impl::_load_var

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 27 · prototype

```
std::vector<Char * > boost::process::v1::detail::windows::native_environment_impl::_load_var(Char * p)
```

[Разбор связанной реализации](symbols-1731.md#sym-1730151)

<a id="sym-1730135"></a>

## boost::process::v1::detail::windows::native_environment_impl::reload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 34 · function

```
void boost::process::v1::detail::windows::native_environment_impl::reload()
```

AST · строки 34–39

```
36 Вызывает _buf.reset(boost::winapi::get_environment_strings<Char>())
37 Записывает в _env_arr значение _load_var(_buf.get())
38 Записывает в _env_impl значение &*_env_arr.begin()
```

<a id="sym-1730136"></a>

## boost::process::v1::detail::windows::native_environment_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 41 · prototype

```
string_type boost::process::v1::detail::windows::native_environment_impl::get(const pointer_type id)
```

[Разбор связанной реализации](symbols-1731.md#sym-1730148)

<a id="sym-1730137"></a>

## boost::process::v1::detail::windows::native_environment_impl::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 42 · prototype

```
void boost::process::v1::detail::windows::native_environment_impl::set(const pointer_type id,const pointer_type value)
```

[Разбор связанной реализации](symbols-1731.md#sym-1730149)

<a id="sym-1730138"></a>

## boost::process::v1::detail::windows::native_environment_impl::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 43 · prototype

```
void boost::process::v1::detail::windows::native_environment_impl::reset(const pointer_type id)
```

[Разбор связанной реализации](symbols-1731.md#sym-1730150)

<a id="sym-1730139"></a>

## boost::process::v1::detail::windows::native_environment_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 45 · function

```
string_type boost::process::v1::detail::windows::native_environment_impl::get(const string_type & id)
```

AST · строки 45–45

```
45 Возвращает get(id.c_str())
```

<a id="sym-1730140"></a>

## boost::process::v1::detail::windows::native_environment_impl::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 46 · function

```
void boost::process::v1::detail::windows::native_environment_impl::set(const string_type & id,const string_type & value)
```

AST · строки 46–46

```
46 Вызывает set(id.c_str(), value.c_str())
```

<a id="sym-1730141"></a>

## boost::process::v1::detail::windows::native_environment_impl::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 47 · function

```
void boost::process::v1::detail::windows::native_environment_impl::reset(const string_type & id)
```

AST · строки 47–47

```
47 Вызывает reset(id.c_str())
```

<a id="sym-1730142"></a>

## boost::process::v1::detail::windows::native_environment_impl::native_environment_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 49 · prototype

```
boost::process::v1::detail::windows::native_environment_impl::native_environment_impl()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730143"></a>

## boost::process::v1::detail::windows::native_environment_impl::native_environment_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 50 · prototype

```
boost::process::v1::detail::windows::native_environment_impl::native_environment_impl(const native_environment_impl &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1730144"></a>

## boost::process::v1::detail::windows::native_environment_impl::native_environment_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 51 · prototype

```
boost::process::v1::detail::windows::native_environment_impl::native_environment_impl(native_environment_impl &&)
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730145"></a>

## boost::process::v1::detail::windows::native_environment_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 52 · prototype

```
native_environment_impl & boost::process::v1::detail::windows::native_environment_impl::operator =(const native_environment_impl &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1730146"></a>

## boost::process::v1::detail::windows::native_environment_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 53 · prototype

```
native_environment_impl & boost::process::v1::detail::windows::native_environment_impl::operator =(native_environment_impl &&)
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1730147"></a>

## boost::process::v1::detail::windows::native_environment_impl::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 56 · function

```
native_handle_type boost::process::v1::detail::windows::native_environment_impl::native_handle() const
```

Возвращает результат _buf.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает _buf.get()
```

<a id="sym-1730148"></a>

## boost::process::v1::detail::windows::native_environment_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 60 · function

```
string_type boost::process::v1::detail::windows::native_environment_impl::get(const pointer_type id)
```

AST · строки 60–99

```
62 Объявляет — Char buf[4096];
63 Объявляет — auto size = boost::winapi::get_environment_variable(id, buf, sizeof(buf));
64 Если (size == 0)
66   Объявляет — auto err = ::boost::winapi::GetLastError();
67   Если (err == ::boost::winapi::ERROR_ENVVAR_NOT_FOUND_)
68     Возвращает string_type()
69   Иначе
70     Выбрасывает исключение — throw process_error(std::error_code(err, std::system_category()), "GetEnvironmentVariable() failed");
74 Если (size == sizeof(buf))
79   Объявляет — constexpr static std::size_t max_size = 32768;
81   Объявляет — std::size_t buf_size = sizeof(buf);
82   Цикл с условием — while (buf_size <= max_size)
84     Объявляет — std::vector<Char> buf(buf_size);
85     Объявляет — auto size = boost::winapi::get_environment_variable(id, buf.data(), buf.size());
87     Если (size == buf_size)
88       Обновляет buf_size операцией *= с 2
89     Иначе
89       Если (size == 0)
90         Вызывает ::boost::process::v1::detail::throw_last_error("GetEnvironmentVariable() failed")
91       Иначе
92         Возвращает std::basic_string<Char>( buf.data(), buf.data()+ size)
98 Возвращает std::basic_string<Char>(buf, buf+size)
```

<a id="sym-1730149"></a>

## boost::process::v1::detail::windows::native_environment_impl::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 102 · function

```
void boost::process::v1::detail::windows::native_environment_impl::set(const pointer_type id,const pointer_type value)
```

Передаёт управление boost::winapi::set_environment_variable с аргументами id, value. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает boost::winapi::set_environment_variable(id, value)
```

<a id="sym-1730150"></a>

## boost::process::v1::detail::windows::native_environment_impl::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 108 · function

```
void boost::process::v1::detail::windows::native_environment_impl::reset(const pointer_type id)
```

Передаёт управление boost::winapi::set_environment_variable с аргументами id, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает boost::winapi::set_environment_variable(id, nullptr)
```

<a id="sym-1730151"></a>

## boost::process::v1::detail::windows::native_environment_impl::_load_var

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 114 · function

```
std::vector<Char * > boost::process::v1::detail::windows::native_environment_impl::_load_var(Char * p)
```

AST · строки 114–135

```
116 Объявляет — std::vector<Char*> ret;
117 Если (*p != null_char<Char>())
119   Вызывает ret.push_back(p)
120   Цикл с условием — while ((*p != null_char<Char>()) || (*(p+1) != null_char<Char>()))
122     Если (*p==null_char<Char>())
124       Операция — p++
125       Вызывает ret.push_back(p)
127     Иначе
128       Операция — p++
131 Операция — p++
132 Вызывает ret.push_back(nullptr)
134 Возвращает ret
```

<a id="sym-1730152"></a>

## boost::process::v1::detail::windows::basic_environment_impl::_load_var

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 142 · prototype

```
std::vector<Char * > boost::process::v1::detail::windows::basic_environment_impl::_load_var(Char * p)
```

[Разбор связанной реализации](symbols-1731.md#sym-1730174)

<a id="sym-1730153"></a>

## boost::process::v1::detail::windows::basic_environment_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 150 · function

```
std::size_t boost::process::v1::detail::windows::basic_environment_impl::size() const
```

Возвращает результат _data.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает _data.size()
```

<a id="sym-1730154"></a>

## boost::process::v1::detail::windows::basic_environment_impl::reload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 152 · function

```
void boost::process::v1::detail::windows::basic_environment_impl::reload()
```

AST · строки 152–156

```
154 Записывает в _env_arr значение _load_var(_data.data())
155 Записывает в _env_impl значение _env_arr.data()
```

<a id="sym-1730155"></a>

## boost::process::v1::detail::windows::basic_environment_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 158 · function

```
string_type boost::process::v1::detail::windows::basic_environment_impl::get(const pointer_type id)
```

AST · строки 158–158

```
158 Возвращает get(string_type(id))
```

<a id="sym-1730156"></a>

## boost::process::v1::detail::windows::basic_environment_impl::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 159 · function

```
void boost::process::v1::detail::windows::basic_environment_impl::set(const pointer_type id,const pointer_type value)
```

AST · строки 159–159

```
159 Вызывает set(string_type(id), value)
```

<a id="sym-1730157"></a>

## boost::process::v1::detail::windows::basic_environment_impl::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 160 · function

```
void boost::process::v1::detail::windows::basic_environment_impl::reset(const pointer_type id)
```

AST · строки 160–160

```
160 Вызывает reset(string_type(id))
```

<a id="sym-1730158"></a>

## boost::process::v1::detail::windows::basic_environment_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 162 · prototype

```
string_type boost::process::v1::detail::windows::basic_environment_impl::get(const string_type & id)
```

[Разбор связанной реализации](symbols-1731.md#sym-1730171)

<a id="sym-1730159"></a>

## boost::process::v1::detail::windows::basic_environment_impl::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 163 · prototype

```
void boost::process::v1::detail::windows::basic_environment_impl::set(const string_type & id,const string_type & value)
```

[Разбор связанной реализации](symbols-1731.md#sym-1730172)

<a id="sym-1730160"></a>

## boost::process::v1::detail::windows::basic_environment_impl::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 164 · prototype

```
void boost::process::v1::detail::windows::basic_environment_impl::reset(const string_type & id)
```

[Разбор связанной реализации](symbols-1731.md#sym-1730173)

<a id="sym-1730161"></a>

## boost::process::v1::detail::windows::basic_environment_impl::basic_environment_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 166 · prototype

```
boost::process::v1::detail::windows::basic_environment_impl::basic_environment_impl(const native_environment_impl<Char> & nei)
```

[Разбор связанной реализации](symbols-1731.md#sym-1730170)

<a id="sym-1730162"></a>

## boost::process::v1::detail::windows::basic_environment_impl::basic_environment_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 167 · prototype

```
boost::process::v1::detail::windows::basic_environment_impl::basic_environment_impl()
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730163"></a>

## boost::process::v1::detail::windows::basic_environment_impl::basic_environment_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 168 · function

```
boost::process::v1::detail::windows::basic_environment_impl::basic_environment_impl(const basic_environment_impl & rhs)
```

AST · строки 168–171

```
169 Инициализирует — : _data(rhs._data)
170 Пустое тело функции.
```

<a id="sym-1730164"></a>

## boost::process::v1::detail::windows::basic_environment_impl::basic_environment_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 172 · function

```
boost::process::v1::detail::windows::basic_environment_impl::basic_environment_impl(basic_environment_impl && rhs)
```

AST · строки 172–177

```
173 Инициализирует — : _data(std::move(rhs._data)), _env_arr(std::move(rhs._env_arr)), _env_impl(_env_arr.data())
176 Пустое тело функции.
```

<a id="sym-1730165"></a>

## boost::process::v1::detail::windows::basic_environment_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 178 · function

```
basic_environment_impl & boost::process::v1::detail::windows::basic_environment_impl::operator =(basic_environment_impl && rhs)
```

Границы Ctags · строки 178–186

```
180 Записывает в _data значение std::move(rhs._data)
182 Записывает в _env_arr значение std::move(rhs._env_arr)
183 Записывает в _env_impl значение _env_arr.data()
185 Возвращает *this
```

<a id="sym-1730166"></a>

## boost::process::v1::detail::windows::basic_environment_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 187 · function

```
basic_environment_impl & boost::process::v1::detail::windows::basic_environment_impl::operator =(const basic_environment_impl & rhs)
```

Границы Ctags · строки 187–192

```
189 Записывает в _data значение rhs._data
190 Вызывает reload()
191 Возвращает *this
```

<a id="sym-1730167"></a>

## boost::process::v1::detail::windows::basic_environment_impl::basic_environment_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 195 · function

```
boost::process::v1::detail::windows::basic_environment_impl::basic_environment_impl(const basic_environment_impl<CharR> & rhs,const::boost::process::v1::codecvt_type & cv=::boost::process::v1::codecvt ())
```

AST · строки 195–200

```
198 Инициализирует — : _data(::boost::process::v1::detail::convert(rhs._data, cv))
199 Пустое тело функции.
```

<a id="sym-1730168"></a>

## boost::process::v1::detail::windows::basic_environment_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 203 · function

```
basic_environment_impl & boost::process::v1::detail::windows::basic_environment_impl::operator =(const basic_environment_impl<CharR> & rhs)
```

Границы Ctags · строки 203–209

```
205 Записывает в _data значение ::boost::process::v1::detail::convert(rhs._data)
206 Записывает в _env_arr значение _load_var(&*_data.begin())
207 Записывает в _env_impl значение &*_env_arr.begin()
208 Возвращает *this
```

<a id="sym-1730169"></a>

## boost::process::v1::detail::windows::basic_environment_impl::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 213 · function

```
native_handle_type boost::process::v1::detail::windows::basic_environment_impl::native_handle() const
```

AST · строки 213–213

```
213 Возвращает &*_data.begin()
```

<a id="sym-1730170"></a>

## boost::process::v1::detail::windows::basic_environment_impl::basic_environment_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 218 · function

```
boost::process::v1::detail::windows::basic_environment_impl::basic_environment_impl(const native_environment_impl<Char> & nei)
```

AST · строки 218–229

```
220 Объявляет — auto beg = nei.native_handle();
221 Объявляет — auto p = beg;
222 Цикл с условием — while ((*p != null_char<Char>()) || (*(p+1) != null_char<Char>()))
223   Операция — p++
224 Операция — p++
225 Операция — p++
227 Вызывает this->_data.assign(beg, p)
228 Вызывает this->reload()
```

<a id="sym-1730171"></a>

## boost::process::v1::detail::windows::basic_environment_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 233 · function

```
string_type boost::process::v1::detail::windows::basic_environment_impl::get(const string_type & id)
```

AST · строки 233–253

```
235 Если (id.size() >= _data.size())
236   Возвращает string_type(_data.data())
238 Если (std::equal(id.begin(), id.end(), _data.begin()) && (_data[id.size()] == equal_sign<Char>()))
239   Возвращает string_type(_data.data())
241 Объявляет — std::vector<Char> seq = {'\0'};
242 Вызывает seq.insert(seq.end(), id.begin(), id.end())
243 Вызывает seq.push_back('=')
245 Объявляет — auto itr = std::search(_data.begin(), _data.end(), seq.begin(), seq.end());
247 Если (itr == _data.end())
248   Возвращает ""
250 Обновляет itr операцией += с seq.size()
252 Возвращает string_type(&*itr)
```

<a id="sym-1730172"></a>

## boost::process::v1::detail::windows::basic_environment_impl::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 256 · function

```
void boost::process::v1::detail::windows::basic_environment_impl::set(const string_type & id,const string_type & value)
```

AST · строки 256–270

```
258 Вызывает reset(id)
260 Объявляет — std::vector<Char> insertion;
262 Вызывает insertion.insert(insertion.end(), id.begin(), id.end())
263 Вызывает insertion.push_back('=')
264 Вызывает insertion.insert(insertion.end(), value.begin(), value.end())
265 Вызывает insertion.push_back('\0')
267 Вызывает _data.insert(_data.end() -1, insertion.begin(), insertion.end())
269 Вызывает reload()
```

<a id="sym-1730173"></a>

## boost::process::v1::detail::windows::basic_environment_impl::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 273 · function

```
void boost::process::v1::detail::windows::basic_environment_impl::reset(const string_type & id)
```

AST · строки 273–312

```
276 Если (id.size() >= _data.size())
277   Завершает вызов без значения
280 Если (std::equal(id.begin(), id.end(), _data.begin()) && (_data[id.size()] == equal_sign<Char>()))
282   Объявляет — auto beg = _data.begin();
283   Объявляет — auto end = beg;
285   Цикл с условием — while (*end != '\0')
286     Операция — end++
288   Операция — end++
290   Вызывает _data.erase(beg, end)
294 Объявляет — std::vector<Char> seq = {'\0'};
295 Вызывает seq.insert(seq.end(), id.begin(), id.end())
296 Вызывает seq.push_back('=')
298 Объявляет — auto itr = std::search(_data.begin(), _data.end(), seq.begin(), seq.end());
300 Если (itr == _data.end())
301   Завершает вызов без значения
303 Объявляет — auto end = itr;
305 Цикл с условием — while (*++end != '\0')
305   Операция — ;
308 Вызывает _data.erase(itr, end)
309 Вызывает reload()
```

<a id="sym-1730174"></a>

## boost::process::v1::detail::windows::basic_environment_impl::_load_var

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 315 · function

```
std::vector<Char * > boost::process::v1::detail::windows::basic_environment_impl::_load_var(Char * p)
```

AST · строки 315–335

```
317 Объявляет — std::vector<Char*> ret;
318 Если (*p != null_char<Char>())
320   Вызывает ret.push_back(p)
321   Цикл с условием — while ((*p != null_char<Char>()) || (*(p+1) != null_char<Char>()))
323     Если (*p==null_char<Char>())
325       Операция — p++
326       Вызывает ret.push_back(p)
328     Иначе
329       Операция — p++
332 Операция — p++
333 Вызывает ret.push_back(nullptr)
334 Возвращает ret
```

<a id="sym-1730175"></a>

## boost::process::v1::detail::windows::env_seperator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 338 · prototype

```
T boost::process::v1::detail::windows::env_seperator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1730176"></a>

## boost::process::v1::detail::windows::env_seperator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 339 · function

```
char boost::process::v1::detail::windows::env_seperator()
```

AST · строки 339–339

```
339 Возвращает ';'
```

<a id="sym-1730177"></a>

## boost::process::v1::detail::windows::env_seperator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 340 · function

```
wchar_t boost::process::v1::detail::windows::env_seperator()
```

AST · строки 340–340

```
340 Возвращает L';'
```

<a id="sym-1730178"></a>

## boost::process::v1::detail::windows::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 342 · function

```
int boost::process::v1::detail::windows::get_id()
```

Возвращает результат boost::winapi::GetCurrentProcessId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–342

```
342 Возвращает boost::winapi::GetCurrentProcessId()
```

<a id="sym-1730179"></a>

## boost::process::v1::detail::windows::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/environment.hpp, строка 343 · function

```
void * boost::process::v1::detail::windows::native_handle()
```

Возвращает результат boost::winapi::GetCurrentProcess без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–343

```
343 Возвращает boost::winapi::GetCurrentProcess()
```

<a id="sym-1730180"></a>

## boost::process::v1::detail::windows::startup_info_impl::set_startup_info_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 84 · function

```
void boost::process::v1::detail::windows::startup_info_impl::set_startup_info_ex()
```

AST · строки 84–88

```
86 Записывает в startup_info.cb значение sizeof(startup_info_ex_t)
87 Обновляет creation_flags операцией |= с ::boost::winapi::EXTENDED_STARTUPINFO_PRESENT_
```

<a id="sym-1730181"></a>

## boost::process::v1::detail::windows::executor::internal_error_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 115 · function

```
void boost::process::v1::detail::windows::executor::internal_error_handle(const std::error_code &,const char *,boost::mpl::false_,boost::mpl::true_)
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-1730182"></a>

## boost::process::v1::detail::windows::executor::internal_error_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 116 · function

```
void boost::process::v1::detail::windows::executor::internal_error_handle(const std::error_code &,const char *,boost::mpl::true_,boost::mpl::true_)
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1730183"></a>

## boost::process::v1::detail::windows::executor::internal_error_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 118 · function

```
void boost::process::v1::detail::windows::executor::internal_error_handle(const std::error_code & ec,const char *,boost::mpl::true_,boost::mpl::false_)
```

Выполняет присваивание this->_ec из ec. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–121

```
120 Записывает в this->_ec значение ec
```

<a id="sym-1730184"></a>

## boost::process::v1::detail::windows::executor::internal_error_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 122 · function

```
void boost::process::v1::detail::windows::executor::internal_error_handle(const std::error_code & ec,const char * msg,boost::mpl::false_,boost::mpl::false_)
```

AST · строки 122–125

```
124 Выбрасывает исключение — throw process_error(ec, msg);
```

<a id="sym-1730185"></a>

## boost::process::v1::detail::windows::executor::on_setup_t::on_setup_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 130 · function

```
boost::process::v1::detail::windows::executor::on_setup_t::on_setup_t(executor & exec)
```

AST · строки 130–130

```
130 Инициализирует — : exec(exec)
130 Пустое тело функции.
```

<a id="sym-1730186"></a>

## boost::process::v1::detail::windows::executor::on_setup_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 132 · function

```
void boost::process::v1::detail::windows::executor::on_setup_t::operator ()(T & t) const
```

AST · строки 132–136

```
134 Если (!exec.error())
135   Вызывает t.on_setup(exec)
```

<a id="sym-1730187"></a>

## boost::process::v1::detail::windows::executor::on_error_t::on_error_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 143 · function

```
boost::process::v1::detail::windows::executor::on_error_t::on_error_t(executor & exec,const std::error_code & error)
```

AST · строки 143–143

```
143 Инициализирует — : exec(exec), error(error)
143 Пустое тело функции.
```

<a id="sym-1730188"></a>

## boost::process::v1::detail::windows::executor::on_error_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 145 · function

```
void boost::process::v1::detail::windows::executor::on_error_t::operator ()(T & t) const
```

Передаёт управление t.on_error с аргументами exec, error. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает t.on_error(exec, error)
```

<a id="sym-1730189"></a>

## boost::process::v1::detail::windows::executor::on_success_t::on_success_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 154 · function

```
boost::process::v1::detail::windows::executor::on_success_t::on_success_t(executor & exec)
```

AST · строки 154–154

```
154 Инициализирует — : exec(exec)
154 Пустое тело функции.
```

<a id="sym-1730190"></a>

## boost::process::v1::detail::windows::executor::on_success_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 156 · function

```
void boost::process::v1::detail::windows::executor::on_success_t::operator ()(T & t) const
```

AST · строки 156–160

```
158 Если (!exec.error())
159   Вызывает t.on_success(exec)
```

<a id="sym-1730191"></a>

## boost::process::v1::detail::windows::executor::executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 172 · function

```
boost::process::v1::detail::windows::executor::executor(Sequence & seq)
```

AST · строки 172–174

```
172 Инициализирует — : seq(seq)
173 Пустое тело функции.
```

<a id="sym-1730192"></a>

## boost::process::v1::detail::windows::executor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 176 · function

```
child boost::process::v1::detail::windows::executor::operator ()()
```

AST · строки 176–222

```
178 Объявляет — on_setup_t on_setup_fn(*this);
179 Вызывает boost::fusion::for_each(seq, on_setup_fn)
181 Если (_ec)
183   Объявляет — on_error_t on_error_fn(*this, _ec);
184   Вызывает boost::fusion::for_each(seq, on_error_fn)
185   Возвращает child()
189 Объявляет — int err_code = ::boost::winapi::create_process( exe, // LPCSTR_ lpApplicationName, const_cast<Char*>(cmd_line), // LPSTR_ lpCommandLine, proc_attrs, // LPSECURITY_ATTRIBUTES_ lpProcessAttributes, thread_attrs, // LPSECURITY_ATTRIBUTES_ lpThreadAttributes, inherit_handles, // INT_ bInheritHandles, this->creation_flags, // DWORD_ dwCreationFlags, reinterpret_cast<void*>(const_cast<Char*>(env)), // LPVOID_ lpEnvironment, work_dir, // LPCSTR_ lpCurrentDirectory, &this->startup_info, // LPSTARTUPINFOA_ lpStartupInfo, &proc_info);
201 Объявляет — child c{child_handle(proc_info), exit_status};
203 Если (err_code != 0)
205   Вызывает _ec.clear()
206   Объявляет — on_success_t on_success_fn(*this);
207   Вызывает boost::fusion::for_each(seq, on_success_fn)
209 Иначе
210   Вызывает set_error(::boost::process::v1::detail::get_last_error(), " CreateProcess failed")
213 Если ( _ec)
215   Объявляет — on_error_t on_err(*this, _ec);
216   Вызывает boost::fusion::for_each(seq, on_err)
217   Возвращает child()
219 Иначе
220   Возвращает c
```

<a id="sym-1730193"></a>

## boost::process::v1::detail::windows::executor::set_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 224 · function

```
void boost::process::v1::detail::windows::executor::set_error(const std::error_code & ec,const char * msg="Unknown Error.")
```

AST · строки 224–227

```
226 Вызывает internal_error_handle(ec, msg, has_error_handler(), has_ignore_error())
```

<a id="sym-1730194"></a>

## boost::process::v1::detail::windows::executor::set_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 228 · function

```
void boost::process::v1::detail::windows::executor::set_error(const std::error_code & ec,const std::string msg="Unknown Error.")
```

AST · строки 228–231

```
230 Вызывает internal_error_handle(ec, msg.c_str(), has_error_handler(), has_ignore_error())
```

<a id="sym-1730195"></a>

## boost::process::v1::detail::windows::executor::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 233 · function

```
const std::error_code & boost::process::v1::detail::windows::executor::error() const
```

Границы Ctags · строки 233–233

```
233 Возвращает _ec
```

<a id="sym-1730196"></a>

## boost::process::v1::detail::windows::make_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/executor.hpp, строка 251 · function

```
executor<Char,Tup> boost::process::v1::detail::windows::make_executor(Tup & tup)
```

AST · строки 251–254

```
253 Возвращает executor<Char, Tup>(tup)
```

<a id="sym-1730197"></a>

## boost::process::v1::detail::windows::file_descriptor::desired_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_descriptor.hpp, строка 26 · function

```
::boost::winapi::DWORD_ boost::process::v1::detail::windows::file_descriptor::desired_access(mode_t mode)
```

AST · строки 26–40

```
28 Выбор ветви — switch(mode)
30   Ветка read
31     Возвращает ::boost::winapi::GENERIC_READ_
32   Ветка write
33     Возвращает ::boost::winapi::GENERIC_WRITE_
34   Ветка read_write
35     Возвращает ::boost::winapi::GENERIC_READ_ | ::boost::winapi::GENERIC_WRITE_
37   Ветка default
38     Возвращает 0u
```

<a id="sym-1730198"></a>

## boost::process::v1::detail::windows::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_descriptor.hpp, строка 42 · prototype

```
boost::process::v1::detail::windows::file_descriptor::file_descriptor()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730199"></a>

## boost::process::v1::detail::windows::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_descriptor.hpp, строка 43 · function

```
boost::process::v1::detail::windows::file_descriptor::file_descriptor(const boost::process::v1::filesystem::path & p,mode_t mode=read_write)
```

AST · строки 43–46

```
44 Инициализирует — : file_descriptor(p.native(), mode)
45 Пустое тело функции.
```

<a id="sym-1730200"></a>

## boost::process::v1::detail::windows::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_descriptor.hpp, строка 48 · function

```
boost::process::v1::detail::windows::file_descriptor::file_descriptor(const std::string & path,mode_t mode=read_write)
```

Границы Ctags · строки 48–54

```
54 Пустое тело функции.
```

<a id="sym-1730201"></a>

## boost::process::v1::detail::windows::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_descriptor.hpp, строка 55 · function

```
boost::process::v1::detail::windows::file_descriptor::file_descriptor(const std::wstring & path,mode_t mode=read_write)
```

AST · строки 55–56

```
56 Инициализирует — : file_descriptor(path.c_str(), mode)
56 Пустое тело функции.
```

<a id="sym-1730202"></a>

## boost::process::v1::detail::windows::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_descriptor.hpp, строка 58 · function

```
boost::process::v1::detail::windows::file_descriptor::file_descriptor(const char * path,mode_t mode=read_write)
```

Границы Ctags · строки 58–76

```
75 Пустое тело функции.
```

<a id="sym-1730203"></a>

## boost::process::v1::detail::windows::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_descriptor.hpp, строка 77 · function

```
boost::process::v1::detail::windows::file_descriptor::file_descriptor(const wchar_t * path,mode_t mode=read_write)
```

AST · строки 77–92

```
78 Инициализирует — : _handle( ::boost::winapi::create_file( path, desired_access(mode), ::boost::winapi::FILE_SHARE_READ_ | ::boost::winapi::FILE_SHARE_WRITE_, nullptr, ::boost::winapi::OPEN_ALWAYS_, ::boost::winapi::FILE_ATTRIBUTE_NORMAL_, nullptr ))
90 Пустое тело функции.
```

<a id="sym-1730204"></a>

## boost::process::v1::detail::windows::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_descriptor.hpp, строка 93 · prototype

```
boost::process::v1::detail::windows::file_descriptor::file_descriptor(const file_descriptor &)
```

Явное объявление · строки 93–93

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1730205"></a>

## boost::process::v1::detail::windows::file_descriptor::file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_descriptor.hpp, строка 94 · function

```
boost::process::v1::detail::windows::file_descriptor::file_descriptor(file_descriptor && other)
```

AST · строки 94–97

```
95 Инициализирует — : _handle( boost::exchange(other._handle, ::boost::winapi::INVALID_HANDLE_VALUE_) )
96 Пустое тело функции.
```

<a id="sym-1730206"></a>

## boost::process::v1::detail::windows::file_descriptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_descriptor.hpp, строка 99 · prototype

```
file_descriptor & boost::process::v1::detail::windows::file_descriptor::operator =(const file_descriptor &)
```

Явное объявление · строки 99–99

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1730207"></a>

## boost::process::v1::detail::windows::file_descriptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_descriptor.hpp, строка 100 · function

```
file_descriptor & boost::process::v1::detail::windows::file_descriptor::operator =(file_descriptor && other)
```

Границы Ctags · строки 100–106

```
102 Если (_handle != ::boost::winapi::INVALID_HANDLE_VALUE_)
103   Вызывает ::boost::winapi::CloseHandle(_handle)
104 Записывает в _handle значение boost::exchange(other._handle, ::boost::winapi::INVALID_HANDLE_VALUE_)
105 Возвращает *this
```

<a id="sym-1730208"></a>

## boost::process::v1::detail::windows::file_descriptor::~file_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_descriptor.hpp, строка 108 · function

```
boost::process::v1::detail::windows::file_descriptor::~file_descriptor()
```

AST · строки 108–112

```
110 Если (_handle != ::boost::winapi::INVALID_HANDLE_VALUE_)
111   Вызывает ::boost::winapi::CloseHandle(_handle)
```

<a id="sym-1730209"></a>

## boost::process::v1::detail::windows::file_descriptor::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_descriptor.hpp, строка 114 · function

```
::boost::winapi::HANDLE_ boost::process::v1::detail::windows::file_descriptor::handle() const
```

AST · строки 114–114

```
114 Возвращает _handle
```

<a id="sym-1730210"></a>

## boost::process::v1::detail::windows::file_in::get_used_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_in.hpp, строка 28 · function

```
::boost::winapi::HANDLE_ boost::process::v1::detail::windows::file_in::get_used_handles() const
```

AST · строки 28–28

```
28 Возвращает handle
```

<a id="sym-1730211"></a>

## boost::process::v1::detail::windows::file_in::file_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_in.hpp, строка 31 · function

```
boost::process::v1::detail::windows::file_in::file_in(T && t)
```

AST · строки 31–31

```
31 Инициализирует — : file(std::forward<T>(t), file_descriptor::read)
31 Пустое тело функции.
```

<a id="sym-1730212"></a>

## boost::process::v1::detail::windows::file_in::file_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_in.hpp, строка 32 · function

```
boost::process::v1::detail::windows::file_in::file_in(FILE * f)
```

AST · строки 32–32

```
32 Инициализирует — : handle(reinterpret_cast<::boost::winapi::HANDLE_>(_get_osfhandle(_fileno(f))))
32 Пустое тело функции.
```

<a id="sym-1730213"></a>

## boost::process::v1::detail::windows::file_in::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_in.hpp, строка 35 · function

```
void boost::process::v1::detail::windows::file_in::on_setup(WindowsExecutor & e) const
```

AST · строки 35–43

```
37 Вызывает boost::winapi::SetHandleInformation(handle, boost::winapi::HANDLE_FLAG_INHERIT_, boost::winapi::HANDLE_FLAG_INHERIT_)
40 Записывает в e.startup_info.hStdInput значение handle
41 Обновляет e.startup_info.dwFlags операцией |= с boost::winapi::STARTF_USESTDHANDLES_
42 Записывает в e.inherit_handles значение true
```

<a id="sym-1730214"></a>

## boost::process::v1::detail::windows::file_out::get_used_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_out.hpp, строка 29 · function

```
::boost::winapi::HANDLE_ boost::process::v1::detail::windows::file_out::get_used_handles() const
```

AST · строки 29–29

```
29 Возвращает handle
```

<a id="sym-1730215"></a>

## boost::process::v1::detail::windows::file_out::file_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_out.hpp, строка 33 · function

```
boost::process::v1::detail::windows::file_out::file_out(T && t)
```

AST · строки 33–33

```
33 Инициализирует — : file(std::forward<T>(t), file_descriptor::write)
33 Пустое тело функции.
```

<a id="sym-1730216"></a>

## boost::process::v1::detail::windows::file_out::file_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_out.hpp, строка 34 · function

```
boost::process::v1::detail::windows::file_out::file_out(FILE * f)
```

AST · строки 34–34

```
34 Инициализирует — : handle(reinterpret_cast<void*>(_get_osfhandle(_fileno(f))))
34 Пустое тело функции.
```

<a id="sym-1730217"></a>

## boost::process::v1::detail::windows::file_out::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_out.hpp, строка 37 · prototype

```
void boost::process::v1::detail::windows::file_out::on_setup(WindowsExecutor & e) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1731.md#sym-1730218) · [вариант 2](symbols-1731.md#sym-1730219) · [вариант 3](symbols-1731.md#sym-1730220)

<a id="sym-1730218"></a>

## boost::process::v1::detail::windows::file_out::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_out.hpp, строка 42 · function

```
void boost::process::v1::detail::windows::file_out::on_setup(WindowsExecutor & e) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_PROCESS_DETAIL_WINDOWS_FILE_OUT_HPP
```

AST · строки 42–51

```
44 Вызывает boost::winapi::SetHandleInformation(handle, boost::winapi::HANDLE_FLAG_INHERIT_, boost::winapi::HANDLE_FLAG_INHERIT_)
48 Записывает в e.startup_info.hStdOutput значение handle
49 Обновляет e.startup_info.dwFlags операцией |= с ::boost::winapi::STARTF_USESTDHANDLES_
50 Записывает в e.inherit_handles значение true
```

<a id="sym-1730219"></a>

## boost::process::v1::detail::windows::file_out::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_out.hpp, строка 55 · function

```
void boost::process::v1::detail::windows::file_out::on_setup(WindowsExecutor & e) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_PROCESS_DETAIL_WINDOWS_FILE_OUT_HPP
```

AST · строки 55–64

```
57 Вызывает boost::winapi::SetHandleInformation(handle, boost::winapi::HANDLE_FLAG_INHERIT_, boost::winapi::HANDLE_FLAG_INHERIT_)
61 Записывает в e.startup_info.hStdError значение handle
62 Обновляет e.startup_info.dwFlags операцией |= с ::boost::winapi::STARTF_USESTDHANDLES_
63 Записывает в e.inherit_handles значение true
```

<a id="sym-1730220"></a>

## boost::process::v1::detail::windows::file_out::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/file_out.hpp, строка 68 · function

```
void boost::process::v1::detail::windows::file_out::on_setup(WindowsExecutor & e) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_PROCESS_DETAIL_WINDOWS_FILE_OUT_HPP
```

AST · строки 68–78

```
70 Вызывает boost::winapi::SetHandleInformation(handle, boost::winapi::HANDLE_FLAG_INHERIT_, boost::winapi::HANDLE_FLAG_INHERIT_)
74 Записывает в e.startup_info.hStdOutput значение handle
75 Записывает в e.startup_info.hStdError значение handle
76 Обновляет e.startup_info.dwFlags операцией |= с ::boost::winapi::STARTF_USESTDHANDLES_
77 Записывает в e.inherit_handles значение true
```

<a id="sym-1730221"></a>

## boost::process::v1::detail::windows::break_away_enabled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 17 · function

```
bool boost::process::v1::detail::windows::break_away_enabled(::boost::winapi::HANDLE_ h)
```

AST · строки 17–30

```
19 Объявляет — workaround::JOBOBJECT_EXTENDED_LIMIT_INFORMATION_ info;
21 Если (!workaround::query_information_job_object( h, workaround::JobObjectExtendedLimitInformation_, static_cast<void*>(&info), sizeof(info), nullptr))
27   Вызывает throw_last_error("QueryInformationJobObject() failed")
29 Возвращает (info.BasicLimitInformation.LimitFlags & workaround::JOB_OBJECT_LIMIT_BREAKAWAY_OK_) != 0
```

<a id="sym-1730222"></a>

## boost::process::v1::detail::windows::enable_break_away

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 32 · function

```
void boost::process::v1::detail::windows::enable_break_away(::boost::winapi::HANDLE_ h)
```

AST · строки 32–55

```
34 Объявляет — workaround::JOBOBJECT_EXTENDED_LIMIT_INFORMATION_ info;
36 Если (!workaround::query_information_job_object( h, workaround::JobObjectExtendedLimitInformation_, static_cast<void*>(&info), sizeof(info), nullptr))
42   Вызывает throw_last_error("QueryInformationJobObject() failed")
44 Если ((info.BasicLimitInformation.LimitFlags & workaround::JOB_OBJECT_LIMIT_BREAKAWAY_OK_) != 0)
45   Завершает вызов без значения
47 Обновляет info.BasicLimitInformation.LimitFlags операцией |= с workaround::JOB_OBJECT_LIMIT_BREAKAWAY_OK_
49 Если (!workaround::set_information_job_object( h, workaround::JobObjectExtendedLimitInformation_, static_cast<void*>(&info), sizeof(info)))
54   Вызывает throw_last_error("SetInformationJobObject() failed")
```

<a id="sym-1730223"></a>

## boost::process::v1::detail::windows::enable_break_away

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 57 · function

```
void boost::process::v1::detail::windows::enable_break_away(::boost::winapi::HANDLE_ h,std::error_code & ec)
```

AST · строки 57–87

```
59 Объявляет — workaround::JOBOBJECT_EXTENDED_LIMIT_INFORMATION_ info;
62 Если (!workaround::query_information_job_object( h, workaround::JobObjectExtendedLimitInformation_, static_cast<void*>(&info), sizeof(info), nullptr))
69   Записывает в ec значение get_last_error()
70   Завершает вызов без значения
73 Если ((info.BasicLimitInformation.LimitFlags & workaround::JOB_OBJECT_LIMIT_BREAKAWAY_OK_) != 0)
74   Завершает вызов без значения
76 Обновляет info.BasicLimitInformation.LimitFlags операцией |= с workaround::JOB_OBJECT_LIMIT_BREAKAWAY_OK_
78 Если (!workaround::set_information_job_object( h, workaround::JobObjectExtendedLimitInformation_, static_cast<void*>(&info), sizeof(info)))
84   Записывает в ec значение get_last_error()
85   Завершает вызов без значения
```

<a id="sym-1730224"></a>

## boost::process::v1::detail::windows::associate_completion_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 89 · function

```
void boost::process::v1::detail::windows::associate_completion_port(::boost::winapi::HANDLE_ job,::boost::winapi::HANDLE_ io_port)
```

AST · строки 89–102

```
92 Объявляет — workaround::JOBOBJECT_ASSOCIATE_COMPLETION_PORT_ port;
93 Записывает в port.CompletionKey значение job
94 Записывает в port.CompletionPort значение io_port
96 Если (!workaround::set_information_job_object( job, workaround::JobObjectAssociateCompletionPortInformation_, static_cast<void*>(&port), sizeof(port)))
101   Вызывает throw_last_error("SetInformationJobObject() failed")
```

<a id="sym-1730225"></a>

## boost::process::v1::detail::windows::group_handle::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 110 · function

```
handle_t boost::process::v1::detail::windows::group_handle::handle() const
```

AST · строки 110–110

```
110 Возвращает _job_object
```

<a id="sym-1730226"></a>

## boost::process::v1::detail::windows::group_handle::group_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 112 · function

```
boost::process::v1::detail::windows::group_handle::group_handle(handle_t h)
```

AST · строки 112–118

```
112 Инициализирует — : _job_object(h), _io_port(::CreateIoCompletionPort(::boost::winapi::INVALID_HANDLE_VALUE_, nullptr, 0, 1))
116 Вызывает enable_break_away(_job_object)
117 Вызывает associate_completion_port(_job_object, _io_port)
```

<a id="sym-1730227"></a>

## boost::process::v1::detail::windows::group_handle::group_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 121 · function

```
boost::process::v1::detail::windows::group_handle::group_handle()
```

AST · строки 121–124

```
121 Инициализирует — : group_handle(::boost::winapi::CreateJobObjectW(nullptr, nullptr))
122 Пустое тело функции.
```

<a id="sym-1730228"></a>

## boost::process::v1::detail::windows::group_handle::~group_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 125 · function

```
boost::process::v1::detail::windows::group_handle::~group_handle()
```

AST · строки 125–129

```
127 Вызывает ::boost::winapi::CloseHandle(_job_object)
128 Вызывает ::boost::winapi::CloseHandle(_io_port)
```

<a id="sym-1730229"></a>

## boost::process::v1::detail::windows::group_handle::group_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 130 · prototype

```
boost::process::v1::detail::windows::group_handle::group_handle(const group_handle & c)
```

Явное объявление · строки 130–130

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1730230"></a>

## boost::process::v1::detail::windows::group_handle::group_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 131 · function

```
boost::process::v1::detail::windows::group_handle::group_handle(group_handle && c)
```

AST · строки 131–136

```
131 Инициализирует — : _job_object(c._job_object), _io_port(c._io_port)
134 Записывает в c._job_object значение ::boost::winapi::invalid_handle_value
135 Записывает в c._io_port значение ::boost::winapi::invalid_handle_value
```

<a id="sym-1730231"></a>

## boost::process::v1::detail::windows::group_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 137 · prototype

```
group_handle & boost::process::v1::detail::windows::group_handle::operator =(const group_handle & c)
```

Явное объявление · строки 137–137

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1730232"></a>

## boost::process::v1::detail::windows::group_handle::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 138 · function

```
group_handle & boost::process::v1::detail::windows::group_handle::operator =(group_handle && c)
```

Границы Ctags · строки 138–148

```
140 Вызывает ::boost::winapi::CloseHandle(_io_port)
141 Записывает в _io_port значение c._io_port
142 Записывает в c._io_port значение ::boost::winapi::invalid_handle_value
144 Вызывает ::boost::winapi::CloseHandle(_job_object)
145 Записывает в _job_object значение c._job_object
146 Записывает в c._job_object значение ::boost::winapi::invalid_handle_value
147 Возвращает *this
```

<a id="sym-1730233"></a>

## boost::process::v1::detail::windows::group_handle::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 150 · function

```
void boost::process::v1::detail::windows::group_handle::add(handle_t proc)
```

AST · строки 150–154

```
152 Если (!::boost::winapi::AssignProcessToJobObject(_job_object, proc))
153   Вызывает throw_last_error()
```

<a id="sym-1730234"></a>

## boost::process::v1::detail::windows::group_handle::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 155 · function

```
void boost::process::v1::detail::windows::group_handle::add(handle_t proc,std::error_code & ec)
```

AST · строки 155–159

```
157 Если (!::boost::winapi::AssignProcessToJobObject(_job_object, proc))
158   Записывает в ec значение get_last_error()
```

<a id="sym-1730235"></a>

## boost::process::v1::detail::windows::group_handle::has

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 161 · function

```
bool boost::process::v1::detail::windows::group_handle::has(handle_t proc)
```

AST · строки 161–168

```
163 Объявляет — ::boost::winapi::BOOL_ is;
164 Если (!::boost::winapi::IsProcessInJob(proc, _job_object, &is))
165   Вызывает throw_last_error()
167 Возвращает is!=0
```

<a id="sym-1730236"></a>

## boost::process::v1::detail::windows::group_handle::has

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 169 · function

```
bool boost::process::v1::detail::windows::group_handle::has(handle_t proc,std::error_code & ec)
```

AST · строки 169–175

```
171 Объявляет — ::boost::winapi::BOOL_ is;
172 Если (!::boost::winapi::IsProcessInJob(proc, _job_object, &is))
173   Записывает в ec значение get_last_error()
174 Возвращает is!=0
```

<a id="sym-1730237"></a>

## boost::process::v1::detail::windows::group_handle::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 177 · function

```
bool boost::process::v1::detail::windows::group_handle::valid() const
```

Результат определяет оператор != для левого операнда _job_object и правого операнда nullptr.

AST · строки 177–180

```
179 Возвращает _job_object != nullptr
```

<a id="sym-1730238"></a>

## boost::process::v1::detail::windows::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 184 · function

```
void boost::process::v1::detail::windows::terminate(const group_handle & p)
```

AST · строки 184–188

```
186 Если (!::boost::winapi::TerminateJobObject(p.handle(), EXIT_FAILURE))
187   Вызывает boost::process::v1::detail::throw_last_error("TerminateJobObject() failed")
```

<a id="sym-1730239"></a>

## boost::process::v1::detail::windows::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 190 · function

```
void boost::process::v1::detail::windows::terminate(const group_handle & p,std::error_code & ec)
```

AST · строки 190–196

```
192 Если (!::boost::winapi::TerminateJobObject(p.handle(), EXIT_FAILURE))
193   Записывает в ec значение boost::process::v1::detail::get_last_error()
194 Иначе
195   Вызывает ec.clear()
```

<a id="sym-1730240"></a>

## boost::process::v1::detail::windows::in_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_handle.hpp, строка 198 · function

```
bool boost::process::v1::detail::windows::in_group()
```

AST · строки 198–205

```
200 Объявляет — ::boost::winapi::BOOL_ res;
201 Если (!::boost::winapi::IsProcessInJob(boost::winapi::GetCurrentProcess(), nullptr, &res))
202   Вызывает throw_last_error("IsProcessInJob failed")
204 Возвращает res!=0
```

<a id="sym-1730241"></a>

## boost::process::v1::detail::windows::group_ref::get_used_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_ref.hpp, строка 25 · function

```
::boost::winapi::HANDLE_ boost::process::v1::detail::windows::group_ref::get_used_handles() const
```

AST · строки 25–25

```
25 Возвращает handle
```

<a id="sym-1730242"></a>

## boost::process::v1::detail::windows::group_ref::group_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_ref.hpp, строка 27 · function

```
boost::process::v1::detail::windows::group_ref::group_ref(group_handle & g)
```

AST · строки 27–29

```
27 Инициализирует — : handle(g.handle())
29 Пустое тело функции.
```

<a id="sym-1730243"></a>

## boost::process::v1::detail::windows::group_ref::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_ref.hpp, строка 32 · function

```
void boost::process::v1::detail::windows::group_ref::on_setup(Executor & exec) const
```

AST · строки 32–37

```
35 Если (in_group() && break_away_enabled(nullptr))
36   Обновляет exec.creation_flags операцией |= с boost::winapi::CREATE_BREAKAWAY_FROM_JOB_
```

<a id="sym-1730244"></a>

## boost::process::v1::detail::windows::group_ref::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/group_ref.hpp, строка 41 · function

```
void boost::process::v1::detail::windows::group_ref::on_success(Executor & exec) const
```

AST · строки 41–47

```
43 Если (!::boost::winapi::AssignProcessToJobObject(handle, exec.proc_info.hProcess))
44   Вызывает exec.set_error(::boost::process::v1::detail::get_last_error(), "AssignProcessToJobObject() failed.")
```

<a id="sym-1730245"></a>

## boost::process::v1::detail::windows::workaround::nt_system_query_information

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/handle_workaround.hpp, строка 128 · function

```
::boost::winapi::NTSTATUS_ boost::process::v1::detail::windows::workaround::nt_system_query_information(SYSTEM_INFORMATION_CLASS SystemInformationClass,void * SystemInformation,::boost::winapi::ULONG_ SystemInformationLength,::boost::winapi::PULONG_ ReturnLength)
```

AST · строки 128–135

```
134 Возвращает ::NtQuerySystemInformation(SystemInformationClass, SystemInformation, SystemInformationLength, ReturnLength)
```

<a id="sym-1730246"></a>

## boost::process::v1::detail::windows::workaround::nt_query_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/handle_workaround.hpp, строка 137 · function

```
::boost::winapi::NTSTATUS_ boost::process::v1::detail::windows::workaround::nt_query_object(::boost::winapi::HANDLE_ Handle,OBJECT_INFORMATION_CLASS_ ObjectInformationClass,::boost::winapi::PVOID_ ObjectInformation,::boost::winapi::ULONG_ ObjectInformationLength,::boost::winapi::PULONG_ ReturnLength)
```

AST · строки 137–146

```
145 Возвращает ::NtQueryObject(Handle, ObjectInformationClass, ObjectInformation, ObjectInformationLength, ReturnLength)
```

<a id="sym-1730247"></a>

## boost::process::v1::detail::windows::workaround::nt_system_query_information

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/handle_workaround.hpp, строка 234 · function

```
::boost::winapi::NTSTATUS_ boost::process::v1::detail::windows::workaround::nt_system_query_information(SYSTEM_INFORMATION_CLASS_ SystemInformationClass,void * SystemInformation,::boost::winapi::ULONG_ SystemInformationLength,::boost::winapi::PULONG_ ReturnLength)
```

AST · строки 234–244

```
240 Объявляет — static ::boost::winapi::HMODULE_ h = ::boost::winapi::get_module_handle(L"Ntdll.dll");
241 Объявляет — static nt_system_query_information_p f = reinterpret_cast<nt_system_query_information_p>(::boost::winapi::get_proc_address(h, "NtQuerySystemInformation"));
243 Возвращает (*f)(SystemInformationClass, SystemInformation, SystemInformationLength, ReturnLength)
```

<a id="sym-1730248"></a>

## boost::process::v1::detail::windows::workaround::nt_query_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/handle_workaround.hpp, строка 247 · function

```
::boost::winapi::BOOL_ boost::process::v1::detail::windows::workaround::nt_query_object(::boost::winapi::HANDLE_ Handle,OBJECT_INFORMATION_CLASS_ ObjectInformationClass,void * ObjectInformation,::boost::winapi::ULONG_ ObjectInformationLength,::boost::winapi::PULONG_ ReturnLength)
```

AST · строки 247–258

```
254 Объявляет — static ::boost::winapi::HMODULE_ h = ::boost::winapi::get_module_handle(L"Ntdll.dll");
255 Объявляет — static nt_query_object_p f = reinterpret_cast<nt_query_object_p>(::boost::winapi::get_proc_address(h, "NtQueryObject"));
257 Возвращает (*f)(Handle, ObjectInformationClass, ObjectInformation, ObjectInformationLength, ReturnLength)
```

<a id="sym-1730249"></a>

## boost::process::v1::detail::foreach_used_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/handles.hpp, строка 21 · prototype

```
void boost::process::v1::detail::foreach_used_handle(Executor & exec,Function && func)
```

[Разбор связанной реализации](symbols-1730.md#sym-1729992)

<a id="sym-1730250"></a>

## boost::process::v1::detail::windows::get_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/handles.hpp, строка 29 · function

```
std::vector<native_handle_type> boost::process::v1::detail::windows::get_handles(std::error_code & ec)
```

AST · строки 29–67

```
31 Объявляет — auto pid = ::boost::winapi::GetCurrentProcessId();
33 Объявляет — std::vector<char> buffer(2048);
34 Объявляет — constexpr static auto STATUS_INFO_LENGTH_MISMATCH_ = static_cast<::boost::winapi::NTSTATUS_>(0xC0000004l);
35 Объявляет — auto info_pointer = reinterpret_cast<workaround::SYSTEM_HANDLE_INFORMATION_*>(buffer.data());
37 Объявляет — ::boost::winapi::NTSTATUS_ nt_status = STATUS_INFO_LENGTH_MISMATCH_;
39 Цикл — for (; nt_status == STATUS_INFO_LENGTH_MISMATCH_; nt_status = workaround::nt_system_query_information( workaround::SystemHandleInformation_, info_pointer, static_cast<::boost::winapi::ULONG_>(buffer.size()), nullptr))
46   Вызывает buffer.resize(buffer.size() * 2)
47   Записывает в info_pointer значение reinterpret_cast<workaround::SYSTEM_HANDLE_INFORMATION_*>(buffer.data())
51 Если (nt_status < 0 || nt_status > 0x7FFFFFFF)
53   Записывает в ec значение ::boost::process::v1::detail::get_last_error()
54   Возвращает {}
56 Иначе
57   Вызывает ec.clear()
59 Объявляет — std::vector<native_handle_type> res;
60 Цикл — for (auto itr = info_pointer->Handle; itr != (info_pointer->Handle + info_pointer->Count); itr++)
62   Если (itr->OwnerPid == pid)
63     Вызывает res.push_back(reinterpret_cast<native_handle_type>(static_cast<std::uintptr_t>(itr->HandleValue)))
66 Возвращает res
```

<a id="sym-1730251"></a>

## boost::process::v1::detail::windows::get_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/handles.hpp, строка 69 · function

```
std::vector<native_handle_type> boost::process::v1::detail::windows::get_handles()
```

AST · строки 69–78

```
71 Объявляет — std::error_code ec;
73 Объявляет — auto res = get_handles(ec);
74 Если (ec)
75   Вызывает boost::process::v1::detail::throw_error(ec, "NtQuerySystemInformation failed")
77 Возвращает res
```

<a id="sym-1730252"></a>

## boost::process::v1::detail::windows::is_stream_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/handles.hpp, строка 81 · function

```
bool boost::process::v1::detail::windows::is_stream_handle(native_handle_type handle,std::error_code & ec)
```

AST · строки 81–115

```
83 Объявляет — ::boost::winapi::ULONG_ actual_size;
84 Объявляет — auto nt_status = workaround::nt_query_object( handle, workaround::ObjectTypeInformation, NULL, 0, &actual_size);
90 Объявляет — std::vector<char> vec;
91 Вызывает vec.resize(actual_size)
93 Объявляет — workaround::OBJECT_TYPE_INFORMATION_ * type_info_p = reinterpret_cast<workaround::OBJECT_TYPE_INFORMATION_*>(vec.data());
94 Записывает в nt_status значение workaround::nt_query_object( handle, workaround::ObjectTypeInformation, type_info_p, actual_size, &actual_size)
100 Если (nt_status < 0 || nt_status > 0x7FFFFFFF)
102   Записывает в ec значение ::boost::process::v1::detail::get_last_error()
103   Возвращает false
105 Иначе
106   Вызывает ec.clear()
108 Объявляет — auto &nm = type_info_p->TypeName.Buffer;
109 Возвращает type_info_p->TypeName.Length >= 5 && nm[0] == L'F' && nm[1] == L'i' && nm[2] == L'l' && nm[3] == L'e' && nm[4] == L'\0'
```

<a id="sym-1730253"></a>

## boost::process::v1::detail::windows::is_stream_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/handles.hpp, строка 118 · function

```
bool boost::process::v1::detail::windows::is_stream_handle(native_handle_type handle)
```

AST · строки 118–126

```
120 Объявляет — std::error_code ec;
121 Объявляет — auto res = is_stream_handle(handle, ec);
122 Если (ec)
123   Вызывает boost::process::v1::detail::throw_error(ec, "NtQueryObject failed")
125 Возвращает res
```

<a id="sym-1730254"></a>

## boost::process::v1::detail::windows::limit_handles_::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/handles.hpp, строка 134 · function

```
void boost::process::v1::detail::windows::limit_handles_::on_setup(Executor & exec) const
```

AST · строки 134–154

```
136 Объявляет — auto all_handles = get_handles();
137 Вызывает foreach_used_handle(exec, [&](::boost::winapi::HANDLE_ handle) { auto itr = std::find(all_handles.begin(), all_handles .end(), handle); ::boost::winapi::DWORD_ flags = 0u; if (itr != all_handles.end()) *itr = ::boost::winapi::INVALID_HANDLE_VALUE_; // the handle is used mark it as invalid, so it doesn't get reset })
146 Объявляет — auto part_itr = std::partition(all_handles.begin(), all_handles.end(), [](::boost::winapi::HANDLE_ handle) {return handle != ::boost::winapi::INVALID_HANDLE_VALUE_;});
149 Вызывает all_handles.erase(part_itr, all_handles.end())
150 Записывает в handles_with_inherit_flag значение std::move(all_handles)
152 Перебор — for (auto handle : handles_with_inherit_flag)
153   Вызывает ::boost::winapi::SetHandleInformation(handle, ::boost::winapi::HANDLE_FLAG_INHERIT_, 0)
```

<a id="sym-1730255"></a>

## boost::process::v1::detail::windows::limit_handles_::on_setup::__anona68bc49f0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/handles.hpp, строка 139 · function

```
boost::process::v1::detail::windows::limit_handles_::on_setup::__anona68bc49f0102(::boost::winapi::HANDLE_ handle)
```

Лямбда AST · строки 139–144

```
138 Захват лямбды — [&]
140 Объявляет — auto itr = std::find(all_handles.begin(), all_handles .end(), handle);
141 Объявляет — ::boost::winapi::DWORD_ flags = 0u;
142 Если (itr != all_handles.end())
143   Записывает в *itr значение ::boost::winapi::INVALID_HANDLE_VALUE_
```

<a id="sym-1730256"></a>

## boost::process::v1::detail::windows::limit_handles_::on_setup::__anona68bc49f0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/handles.hpp, строка 147 · function

```
boost::process::v1::detail::windows::limit_handles_::on_setup::__anona68bc49f0202(::boost::winapi::HANDLE_ handle)
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — []
147 Возвращает handle != ::boost::winapi::INVALID_HANDLE_VALUE_
```

<a id="sym-1730257"></a>

## boost::process::v1::detail::windows::limit_handles_::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/handles.hpp, строка 157 · function

```
void boost::process::v1::detail::windows::limit_handles_::on_error(Executor & exec,const std::error_code & ec) const
```

AST · строки 157–161

```
159 Перебор — for (auto handle : handles_with_inherit_flag)
160   Вызывает ::boost::winapi::SetHandleInformation(handle, ::boost::winapi::HANDLE_FLAG_INHERIT_, ::boost::winapi::HANDLE_FLAG_INHERIT_)
```

<a id="sym-1730258"></a>

## boost::process::v1::detail::windows::limit_handles_::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/handles.hpp, строка 164 · function

```
void boost::process::v1::detail::windows::limit_handles_::on_success(Executor & exec) const
```

AST · строки 164–168

```
166 Перебор — for (auto handle : handles_with_inherit_flag)
167   Вызывает ::boost::winapi::SetHandleInformation(handle, ::boost::winapi::HANDLE_FLAG_INHERIT_, ::boost::winapi::HANDLE_FLAG_INHERIT_)
```

<a id="sym-1730259"></a>

## boost::process::v1::detail::windows::on_exit_handler_transformer::on_exit_handler_transformer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/io_context_ref.hpp, строка 39 · function

```
boost::process::v1::detail::windows::on_exit_handler_transformer::on_exit_handler_transformer(Executor & exec)
```

AST · строки 39–39

```
39 Инициализирует — : exec(exec)
39 Пустое тело функции.
```

<a id="sym-1730260"></a>

## boost::process::v1::detail::windows::on_exit_handler_transformer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/io_context_ref.hpp, строка 50 · function

```
T::on_exit_handler_t boost::process::v1::detail::windows::on_exit_handler_transformer::operator ()(T & t) const
```

Возвращает результат t.on_exit_handler с аргументами exec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает t.on_exit_handler(exec)
```

<a id="sym-1730261"></a>

## boost::process::v1::detail::windows::async_handler_collector::async_handler_collector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/io_context_ref.hpp, строка 63 · function

```
boost::process::v1::detail::windows::async_handler_collector::async_handler_collector(Executor & exec,std::vector<std::function<void (int,const std::error_code & ec)>> & handlers)
```

AST · строки 63–65

```
65 Инициализирует — : exec(exec), handlers(handlers)
65 Пустое тело функции.
```

<a id="sym-1730262"></a>

## boost::process::v1::detail::windows::async_handler_collector::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/io_context_ref.hpp, строка 68 · function

```
void boost::process::v1::detail::windows::async_handler_collector::operator ()(T & t) const
```

AST · строки 68–71

```
70 Вызывает handlers.push_back(t.on_exit_handler(exec))
```

<a id="sym-1730263"></a>

## boost::process::v1::detail::windows::io_context_ref::io_context_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/io_context_ref.hpp, строка 78 · function

```
boost::process::v1::detail::windows::io_context_ref::io_context_ref(boost::asio::io_context & ios)
```

AST · строки 78–81

```
79 Инициализирует — : ios(ios)
80 Пустое тело функции.
```

<a id="sym-1730264"></a>

## boost::process::v1::detail::windows::io_context_ref::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/io_context_ref.hpp, строка 82 · function

```
boost::asio::io_context & boost::process::v1::detail::windows::io_context_ref::get()
```

Границы Ctags · строки 82–82

```
82 Возвращает ios
```

<a id="sym-1730265"></a>

## boost::process::v1::detail::windows::io_context_ref::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/io_context_ref.hpp, строка 85 · function

```
void boost::process::v1::detail::windows::io_context_ref::on_success(Executor & exec) const
```

AST · строки 85–130

```
87 Объявляет — auto asyncs = boost::fusion::filter_if< is_async_handler< typename std::remove_reference< boost::mpl::_ > ::type >>(exec.seq);
93 Если (boost::fusion::empty(asyncs))
95   Завершает вызов без значения
98 Объявляет — ::boost::winapi::PROCESS_INFORMATION_ & proc = exec.proc_info;
99 Объявляет — auto this_proc = ::boost::winapi::GetCurrentProcess();
101 Объявляет — auto proc_in = proc.hProcess;
101 Операция — ;
102 Объявляет — ::boost::winapi::HANDLE_ process_handle;
104 Если (!::boost::winapi::DuplicateHandle( this_proc, proc_in, this_proc, &process_handle, 0, static_cast<::boost::winapi::BOOL_>(true), ::boost::winapi::DUPLICATE_SAME_ACCESS_))
109   Вызывает exec.set_error(::boost::process::v1::detail::get_last_error(), "Duplicate Pipe Failed")
113 Объявляет — std::vector<std::function<void(int, const std::error_code & ec)>> funcs;
114 Вызывает funcs.reserve(boost::fusion::size(asyncs))
115 Вызывает boost::fusion::for_each(asyncs, async_handler_collector<Executor>(exec, funcs))
117 Объявляет — wait_handler wh(std::move(funcs), ios, process_handle, exec.exit_status);
119 Объявляет — ::boost::winapi::DWORD_ code;
120 Если (::boost::winapi::GetExitCodeProcess(process_handle, &code) && code != still_active)
123   Вызывает ::boost::asio::post(wh.handle->get_executor(), std::move(wh))
124   Завершает вызов без значения
128 Объявляет — auto handle_p = wh.handle.get();
129 Вызывает handle_p->async_wait(std::move(wh))
```

<a id="sym-1730266"></a>

## boost::process::v1::detail::windows::io_context_ref::wait_handler::wait_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/io_context_ref.hpp, строка 138 · prototype

```
boost::process::v1::detail::windows::io_context_ref::wait_handler::wait_handler(const wait_handler &)
```

Явное объявление · строки 138–138

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1730267"></a>

## boost::process::v1::detail::windows::io_context_ref::wait_handler::wait_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/io_context_ref.hpp, строка 139 · prototype

```
boost::process::v1::detail::windows::io_context_ref::wait_handler::wait_handler(wait_handler &&)
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730268"></a>

## boost::process::v1::detail::windows::io_context_ref::wait_handler::wait_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/io_context_ref.hpp, строка 140 · function

```
boost::process::v1::detail::windows::io_context_ref::wait_handler::wait_handler(std::vector<std::function<void (int,const std::error_code & ec)>> && funcs,boost::asio::io_context & ios,void * handle,const std::shared_ptr<std::atomic<int>> & exit_status)
```

AST · строки 140–149

```
143 Инициализирует — : funcs(std::move(funcs)), handle(new boost::asio::windows::object_handle( asio::prefer(ios.get_executor(), asio::execution::outstanding_work.tracked), handle)), exit_status(exit_status)
147 Пустое тело функции.
```

<a id="sym-1730269"></a>

## boost::process::v1::detail::windows::io_context_ref::wait_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/io_context_ref.hpp, строка 150 · function

```
void boost::process::v1::detail::windows::io_context_ref::wait_handler::operator ()(const boost::system::error_code & ec_in={})
```

AST · строки 150–162

```
152 Объявляет — std::error_code ec;
153 Если (ec_in)
154   Записывает в ec значение std::error_code(ec_in.value(), std::system_category())
156 Объявляет — ::boost::winapi::DWORD_ code;
157 Вызывает ::boost::winapi::GetExitCodeProcess(handle->native_handle(), &code)
158 Вызывает exit_status->store(code)
160 Перебор — for (auto & func : funcs)
161   Вызывает func(code, ec)
```

<a id="sym-1730270"></a>

## boost::process::v1::detail::windows::is_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/is_running.hpp, строка 22 · function

```
bool boost::process::v1::detail::windows::is_running(const child_handle & p,int & exit_code,std::error_code & ec)
```

AST · строки 22–38

```
24 Объявляет — ::boost::winapi::DWORD_ code;
26 Если (!::boost::winapi::GetExitCodeProcess(p.process_handle(), &code))
27   Записывает в ec значение ::boost::process::v1::detail::get_last_error()
28 Иначе
29   Вызывает ec.clear()
31 Если (code == still_active)
32   Возвращает true
33 Иначе
35   Записывает в exit_code значение code
36   Возвращает false
```

<a id="sym-1730271"></a>

## boost::process::v1::detail::windows::is_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/is_running.hpp, строка 40 · function

```
bool boost::process::v1::detail::windows::is_running(const child_handle & p,int & exit_code)
```

AST · строки 40–46

```
42 Объявляет — std::error_code ec;
43 Объявляет — bool b = is_running(p, exit_code, ec);
44 Вызывает boost::process::v1::detail::throw_error(ec, "GetExitCodeProcess() failed in is_running")
45 Возвращает b
```

<a id="sym-1730272"></a>

## boost::process::v1::detail::windows::is_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/is_running.hpp, строка 48 · function

```
bool boost::process::v1::detail::windows::is_running(int code)
```

Результат определяет оператор == для левого операнда code и правого операнда still_active.

AST · строки 48–51

```
50 Возвращает code == still_active
```

<a id="sym-1730273"></a>

## boost::process::v1::detail::windows::eval_exit_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/is_running.hpp, строка 53 · function

```
int boost::process::v1::detail::windows::eval_exit_status(int in)
```

AST · строки 53–53

```
53 Возвращает in
```

<a id="sym-1730274"></a>

## CreateIoCompletionPort

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/job_workaround.hpp, строка 20 · prototype

```
BOOST_SYMBOL_IMPORT::boost::winapi::HANDLE_ BOOST_WINAPI_WINAPI_CC CreateIoCompletionPort(::boost::winapi::HANDLE_ FileHandle,::boost::winapi::HANDLE_ ExistingCompletionPort,::boost::winapi::ULONG_PTR_ CompletionKey,::boost::winapi::DWORD_ NumberOfConcurrentThreads)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730275"></a>

## GetQueuedCompletionStatus

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/job_workaround.hpp, строка 27 · prototype

```
BOOST_SYMBOL_IMPORT::boost::winapi::BOOL_ BOOST_WINAPI_WINAPI_CC GetQueuedCompletionStatus(::boost::winapi::HANDLE_ CompletionPort,::boost::winapi::LPDWORD_ lpNumberOfBytes,::boost::winapi::ULONG_PTR_ * lpCompletionKey,_OVERLAPPED ** lpOverlapped,::boost::winapi::DWORD_ dwMilliseconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730276"></a>

## boost::process::v1::detail::windows::workaround::get_queued_completion_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/job_workaround.hpp, строка 63 · function

```
BOOST_FORCEINLINE::boost::winapi::BOOL_ boost::process::v1::detail::windows::workaround::get_queued_completion_status(::boost::winapi::HANDLE_ CompletionPort,::boost::winapi::LPDWORD_ lpNumberOfBytes,::boost::winapi::ULONG_PTR_ * lpCompletionKey,::boost::winapi::LPOVERLAPPED_ * lpOverlapped,::boost::winapi::DWORD_ dwMilliseconds)
```

AST · строки 63–76

```
70 Возвращает ::GetQueuedCompletionStatus( CompletionPort, lpNumberOfBytes, lpCompletionKey, reinterpret_cast<::_OVERLAPPED**>(lpOverlapped), dwMilliseconds)
```

<a id="sym-1730277"></a>

## boost::process::v1::detail::windows::workaround::query_information_job_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/job_workaround.hpp, строка 90 · function

```
::boost::winapi::BOOL_ boost::process::v1::detail::windows::workaround::query_information_job_object(::boost::winapi::HANDLE_ hJob,JOBOBJECTINFOCLASS_ JobObjectInfoClass,void * lpJobObjectInfo,::boost::winapi::DWORD_ cbJobObjectInfoLength,::boost::winapi::DWORD_ * lpReturnLength)
```

AST · строки 90–98

```
97 Возвращает ::QueryInformationJobObject(hJob, JobObjectInfoClass, lpJobObjectInfo, cbJobObjectInfoLength, lpReturnLength)
```

<a id="sym-1730278"></a>

## boost::process::v1::detail::windows::workaround::set_information_job_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/job_workaround.hpp, строка 100 · function

```
::boost::winapi::BOOL_ boost::process::v1::detail::windows::workaround::set_information_job_object(::boost::winapi::HANDLE_ hJob,JOBOBJECTINFOCLASS_ JobObjectInfoClass,void * lpJobObjectInfo,::boost::winapi::DWORD_ cbJobObjectInfoLength)
```

AST · строки 100–107

```
106 Возвращает ::SetInformationJobObject(hJob, JobObjectInfoClass, lpJobObjectInfo, cbJobObjectInfoLength)
```

<a id="sym-1730279"></a>

## boost::process::v1::detail::windows::workaround::query_information_job_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/job_workaround.hpp, строка 210 · function

```
::boost::winapi::BOOL_ boost::process::v1::detail::windows::workaround::query_information_job_object(::boost::winapi::HANDLE_ hJob,JOBOBJECTINFOCLASS_ JobObjectInfoClass,void * lpJobObjectInfo,::boost::winapi::DWORD_ cbJobObjectInfoLength,::boost::winapi::DWORD_ * lpReturnLength)
```

AST · строки 210–224

```
217 Объявляет — static ::boost::winapi::HMODULE_ h = ::boost::winapi::get_module_handle( L"Kernel32.dll");
219 Объявляет — static query_information_job_object_p f = reinterpret_cast<query_information_job_object_p>(::boost::winapi::get_proc_address( h, "QueryInformationJobObject"));
222 Возвращает (*f)(hJob, JobObjectInfoClass, lpJobObjectInfo, cbJobObjectInfoLength, lpReturnLength)
```

<a id="sym-1730280"></a>

## boost::process::v1::detail::windows::workaround::set_information_job_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/job_workaround.hpp, строка 241 · function

```
::boost::winapi::BOOL_ boost::process::v1::detail::windows::workaround::set_information_job_object(::boost::winapi::HANDLE_ hJob,JOBOBJECTINFOCLASS_ JobObjectInfoClass,void * lpJobObjectInfo,::boost::winapi::DWORD_ cbJobObjectInfoLength)
```

AST · строки 241–254

```
247 Объявляет — static ::boost::winapi::HMODULE_ h = ::boost::winapi::get_module_handle( L"Kernel32.dll");
249 Объявляет — static set_information_job_object_p f = reinterpret_cast<set_information_job_object_p>(::boost::winapi::get_proc_address( h, "SetInformationJobObject"));
252 Возвращает (*f)(hJob, JobObjectInfoClass, lpJobObjectInfo, cbJobObjectInfoLength)
```

<a id="sym-1730281"></a>

## boost::process::v1::detail::windows::windows_file_codecvt::windows_file_codecvt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/locale.hpp, строка 32 · function

```
boost::process::v1::detail::windows::windows_file_codecvt::windows_file_codecvt(std::size_t refs=0)
```

AST · строки 32–33

```
33 Инициализирует — : std::codecvt<wchar_t, char, std::mbstate_t>(refs)
33 Пустое тело функции.
```

<a id="sym-1730282"></a>

## boost::process::v1::detail::windows::windows_file_codecvt::do_always_noconv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/locale.hpp, строка 36 · function

```
bool boost::process::v1::detail::windows::windows_file_codecvt::do_always_noconv() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-1730283"></a>

## boost::process::v1::detail::windows::windows_file_codecvt::do_encoding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/locale.hpp, строка 40 · function

```
int boost::process::v1::detail::windows::windows_file_codecvt::do_encoding() const
```

AST · строки 40–40

```
40 Возвращает 0
```

<a id="sym-1730284"></a>

## boost::process::v1::detail::windows::windows_file_codecvt::do_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/locale.hpp, строка 42 · function

```
std::codecvt_base::result boost::process::v1::detail::windows::windows_file_codecvt::do_in(std::mbstate_t & state,const char * from,const char * from_end,const char * & from_next,wchar_t * to,wchar_t * to_end,wchar_t * & to_next) const
```

AST с фрагментами · строки 42–67

```
46 Вызывает boost::ignore_unused(state)
48 Фрагмент с неоднозначным синтаксисом — auto codepage =
49 Ветка препроцессора — #if !defined(BOOST_NO_ANSI_APIS)
50   Операция — ::boost::winapi::AreFileApisANSI() ? ::boost::winapi::CP_ACP_ : #endif ::boost::winapi::CP_OEMCP_
55   Объявляет — int count = 0;
56   Если ((count = ::boost::winapi::MultiByteToWideChar(codepage, ::boost::winapi::MB_PRECOMPOSED_, from, static_cast<int>(from_end - from), to, static_cast<int>(to_end - to))) == 0)
60     Возвращает error
63   Записывает в from_next значение from_end
64   Записывает в to_next значение to + count
65   Записывает в *to_next значение L'\0'
66   Возвращает ok
```

<a id="sym-1730285"></a>

## boost::process::v1::detail::windows::windows_file_codecvt::do_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/locale.hpp, строка 69 · function

```
std::codecvt_base::result boost::process::v1::detail::windows::windows_file_codecvt::do_out(std::mbstate_t & state,const wchar_t * from,const wchar_t * from_end,const wchar_t * & from_next,char * to,char * to_end,char * & to_next) const
```

AST с фрагментами · строки 69–94

```
73 Вызывает boost::ignore_unused(state)
74 Фрагмент с неоднозначным синтаксисом — auto codepage =
75 Ветка препроцессора — #if !defined(BOOST_NO_ANSI_APIS)
76   Операция — ::boost::winapi::AreFileApisANSI() ? ::boost::winapi::CP_ACP_ : #endif ::boost::winapi::CP_OEMCP_
80   Объявляет — int count = 0;
83   Если ((count = ::boost::winapi::WideCharToMultiByte(codepage, ::boost::winapi::WC_NO_BEST_FIT_CHARS_, from, static_cast<int>(from_end - from), to, static_cast<int>(to_end - to), 0, 0)) == 0)
87     Возвращает error
90   Записывает в from_next значение from_end
91   Записывает в to_next значение to + count
92   Записывает в *to_next значение '\0'
93   Возвращает ok
```

<a id="sym-1730286"></a>

## boost::process::v1::detail::windows::windows_file_codecvt::do_unshift

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/locale.hpp, строка 96 · function

```
std::codecvt_base::result boost::process::v1::detail::windows::windows_file_codecvt::do_unshift(std::mbstate_t &,char *,char *,char * &) const
```

AST · строки 96–97

```
97 Возвращает ok
```

<a id="sym-1730287"></a>

## boost::process::v1::detail::windows::windows_file_codecvt::do_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/locale.hpp, строка 99 · function

```
int boost::process::v1::detail::windows::windows_file_codecvt::do_length(std::mbstate_t &,const char *,const char *,std::size_t) const
```

AST · строки 99–100

```
100 Возвращает 0
```

<a id="sym-1730288"></a>

## boost::process::v1::detail::windows::windows_file_codecvt::do_max_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/locale.hpp, строка 102 · function

```
int boost::process::v1::detail::windows::windows_file_codecvt::do_max_length() const
```

AST · строки 102–102

```
102 Возвращает 0
```

<a id="sym-1730289"></a>

## boost::process::v1::detail::windows::null_in::get_used_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/null_in.hpp, строка 26 · function

```
::boost::winapi::HANDLE_ boost::process::v1::detail::windows::null_in::get_used_handles() const
```

Возвращает результат source.handle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает source.handle()
```

<a id="sym-1730290"></a>

## boost::process::v1::detail::windows::null_in::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/null_in.hpp, строка 31 · function

```
void boost::process::v1::detail::windows::null_in::on_setup(WindowsExecutor & e) const
```

AST · строки 31–40

```
33 Вызывает boost::winapi::SetHandleInformation(source.handle(), boost::winapi::HANDLE_FLAG_INHERIT_, boost::winapi::HANDLE_FLAG_INHERIT_)
37 Записывает в e.startup_info.hStdInput значение source.handle()
38 Обновляет e.startup_info.dwFlags операцией |= с boost::winapi::STARTF_USESTDHANDLES_
39 Записывает в e.inherit_handles значение true
```

<a id="sym-1730291"></a>

## boost::process::v1::detail::windows::null_out::get_used_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/null_out.hpp, строка 27 · function

```
::boost::winapi::HANDLE_ boost::process::v1::detail::windows::null_out::get_used_handles() const
```

Возвращает результат sink.handle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает sink.handle()
```

<a id="sym-1730292"></a>

## boost::process::v1::detail::windows::null_out::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/null_out.hpp, строка 30 · prototype

```
void boost::process::v1::detail::windows::null_out::on_setup(WindowsExecutor & e) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1731.md#sym-1730293) · [вариант 2](symbols-1731.md#sym-1730294) · [вариант 3](symbols-1731.md#sym-1730295)

<a id="sym-1730293"></a>

## boost::process::v1::detail::windows::null_out::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/null_out.hpp, строка 35 · function

```
void boost::process::v1::detail::windows::null_out::on_setup(WindowsExecutor & e) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_PROCESS_WINDOWS_INITIALIZERS_NULL_OUT_HPP
```

AST · строки 35–45

```
37 Вызывает boost::winapi::SetHandleInformation(sink.handle(), boost::winapi::HANDLE_FLAG_INHERIT_, boost::winapi::HANDLE_FLAG_INHERIT_)
41 Записывает в e.startup_info.hStdOutput значение sink.handle()
42 Обновляет e.startup_info.dwFlags операцией |= с ::boost::winapi::STARTF_USESTDHANDLES_
43 Записывает в e.inherit_handles значение true
```

<a id="sym-1730294"></a>

## boost::process::v1::detail::windows::null_out::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/null_out.hpp, строка 49 · function

```
void boost::process::v1::detail::windows::null_out::on_setup(WindowsExecutor & e) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_PROCESS_WINDOWS_INITIALIZERS_NULL_OUT_HPP
```

AST · строки 49–59

```
51 Вызывает boost::winapi::SetHandleInformation(sink.handle(), boost::winapi::HANDLE_FLAG_INHERIT_, boost::winapi::HANDLE_FLAG_INHERIT_)
55 Записывает в e.startup_info.hStdError значение sink.handle()
56 Обновляет e.startup_info.dwFlags операцией |= с ::boost::winapi::STARTF_USESTDHANDLES_
57 Записывает в e.inherit_handles значение true
```

<a id="sym-1730295"></a>

## boost::process::v1::detail::windows::null_out::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/null_out.hpp, строка 63 · function

```
void boost::process::v1::detail::windows::null_out::on_setup(WindowsExecutor & e) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_PROCESS_WINDOWS_INITIALIZERS_NULL_OUT_HPP
```

AST · строки 63–74

```
65 Вызывает boost::winapi::SetHandleInformation(sink.handle(), boost::winapi::HANDLE_FLAG_INHERIT_, boost::winapi::HANDLE_FLAG_INHERIT_)
69 Записывает в e.startup_info.hStdOutput значение sink.handle()
70 Записывает в e.startup_info.hStdError значение sink.handle()
71 Обновляет e.startup_info.dwFlags операцией |= с ::boost::winapi::STARTF_USESTDHANDLES_
72 Записывает в e.inherit_handles значение true
```

<a id="sym-1730296"></a>

## boost::process::v1::detail::get_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/on_exit.hpp, строка 20 · prototype

```
asio::io_context & boost::process::v1::detail::get_io_context(const Tuple & tup)
```

[Разбор связанной реализации](symbols-1730.md#sym-1729345)

<a id="sym-1730297"></a>

## boost::process::v1::detail::windows::on_exit_::on_exit_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/on_exit.hpp, строка 27 · function

```
boost::process::v1::detail::windows::on_exit_::on_exit_(const std::function<void (int,const std::error_code &)> & handler)
```

AST · строки 27–30

```
27 Инициализирует — : handler(handler)
28 Пустое тело функции.
```

<a id="sym-1730298"></a>

## boost::process::v1::detail::windows::on_exit_::on_exit_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/on_exit.hpp, строка 33 · function

```
std::function<void (int,const std::error_code &)> boost::process::v1::detail::windows::on_exit_::on_exit_handler(Executor & exec)
```

AST · строки 33–43

```
35 Объявляет — auto v = boost::asio::prefer(boost::process::v1::detail::get_io_context(exec.seq).get_executor(), boost::asio::execution::outstanding_work.tracked);
37 Объявляет — auto handler_ = this->handler;
38 Возвращает [v, handler_](int exit_code, const std::error_code & ec) { handler_(static_cast<int>(exit_code), ec); }
```

<a id="sym-1730299"></a>

## boost::process::v1::detail::windows::on_exit_::on_exit_handler::__anon3eb6e1f60102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/on_exit.hpp, строка 39 · function

```
boost::process::v1::detail::windows::on_exit_::on_exit_handler::__anon3eb6e1f60102(int exit_code, const std::error_code & ec)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [v, handler_]
40 Вызывает handler_(static_cast<int>(exit_code), ec)
```

<a id="sym-1730300"></a>

## boost::process::v1::detail::windows::pipe_in::get_used_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_in.hpp, строка 26 · function

```
::boost::winapi::HANDLE_ boost::process::v1::detail::windows::pipe_in::get_used_handles() const
```

AST · строки 26–26

```
26 Возвращает handle
```

<a id="sym-1730301"></a>

## boost::process::v1::detail::windows::pipe_in::pipe_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_in.hpp, строка 28 · function

```
boost::process::v1::detail::windows::pipe_in::pipe_in(::boost::winapi::HANDLE_ handle)
```

AST · строки 28–28

```
28 Инициализирует — : handle(handle)
28 Пустое тело функции.
```

<a id="sym-1730302"></a>

## boost::process::v1::detail::windows::pipe_in::pipe_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_in.hpp, строка 31 · function

```
boost::process::v1::detail::windows::pipe_in::pipe_in(T & p)
```

AST · строки 31–34

```
31 Инициализирует — : handle(p.native_source())
33 Вызывает p.assign_source(::boost::winapi::INVALID_HANDLE_VALUE_)
```

<a id="sym-1730303"></a>

## boost::process::v1::detail::windows::pipe_in::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_in.hpp, строка 37 · function

```
void boost::process::v1::detail::windows::pipe_in::on_setup(WindowsExecutor & e) const
```

AST · строки 37–46

```
39 Вызывает boost::winapi::SetHandleInformation(handle, boost::winapi::HANDLE_FLAG_INHERIT_, boost::winapi::HANDLE_FLAG_INHERIT_)
43 Записывает в e.startup_info.hStdInput значение handle
44 Обновляет e.startup_info.dwFlags операцией |= с boost::winapi::STARTF_USESTDHANDLES_
45 Записывает в e.inherit_handles значение true
```

<a id="sym-1730304"></a>

## boost::process::v1::detail::windows::pipe_in::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_in.hpp, строка 48 · function

```
void boost::process::v1::detail::windows::pipe_in::on_error(WindowsExecutor &,const std::error_code &) const
```

AST · строки 48–51

```
50 Вызывает ::boost::winapi::CloseHandle(handle)
```

<a id="sym-1730305"></a>

## boost::process::v1::detail::windows::pipe_in::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_in.hpp, строка 54 · function

```
void boost::process::v1::detail::windows::pipe_in::on_success(WindowsExecutor &) const
```

AST · строки 54–57

```
56 Вызывает ::boost::winapi::CloseHandle(handle)
```

<a id="sym-1730306"></a>

## boost::process::v1::detail::windows::async_pipe_in::async_pipe_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_in.hpp, строка 67 · function

```
boost::process::v1::detail::windows::async_pipe_in::async_pipe_in(AsyncPipe & p)
```

AST · строки 67–69

```
67 Инициализирует — : pipe_in(p.native_source()), pipe(p)
68 Пустое тело функции.
```

<a id="sym-1730307"></a>

## boost::process::v1::detail::windows::async_pipe_in::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_in.hpp, строка 72 · function

```
void boost::process::v1::detail::windows::async_pipe_in::close(Pipe & pipe,Executor &)
```

AST · строки 72–76

```
74 Объявляет — boost::system::error_code ec;
75 Вызывает std::move(pipe).source().close(ec)
```

<a id="sym-1730308"></a>

## boost::process::v1::detail::windows::async_pipe_in::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_in.hpp, строка 79 · function

```
void boost::process::v1::detail::windows::async_pipe_in::on_error(Executor & exec,const std::error_code &)
```

Передаёт управление close с аргументами pipe, exec. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает close(pipe, exec)
```

<a id="sym-1730309"></a>

## boost::process::v1::detail::windows::async_pipe_in::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_in.hpp, строка 85 · function

```
void boost::process::v1::detail::windows::async_pipe_in::on_success(Executor & exec)
```

Передаёт управление close с аргументами pipe, exec. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает close(pipe, exec)
```

<a id="sym-1730310"></a>

## boost::process::v1::detail::windows::pipe_out::get_used_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_out.hpp, строка 28 · function

```
::boost::winapi::HANDLE_ boost::process::v1::detail::windows::pipe_out::get_used_handles() const
```

AST · строки 28–28

```
28 Возвращает handle
```

<a id="sym-1730311"></a>

## boost::process::v1::detail::windows::pipe_out::pipe_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_out.hpp, строка 30 · function

```
boost::process::v1::detail::windows::pipe_out::pipe_out(::boost::winapi::HANDLE_ handle)
```

AST · строки 30–30

```
30 Инициализирует — : handle(handle)
30 Пустое тело функции.
```

<a id="sym-1730312"></a>

## boost::process::v1::detail::windows::pipe_out::pipe_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_out.hpp, строка 32 · function

```
boost::process::v1::detail::windows::pipe_out::pipe_out(T & p)
```

AST · строки 32–35

```
32 Инициализирует — : handle(p.native_sink())
34 Вызывает p.assign_sink(::boost::winapi::INVALID_HANDLE_VALUE_)
```

<a id="sym-1730313"></a>

## boost::process::v1::detail::windows::pipe_out::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_out.hpp, строка 38 · prototype

```
void boost::process::v1::detail::windows::pipe_out::on_setup(WindowsExecutor & e) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1731.md#sym-1730316) · [вариант 2](symbols-1731.md#sym-1730317) · [вариант 3](symbols-1731.md#sym-1730318)

<a id="sym-1730314"></a>

## boost::process::v1::detail::windows::pipe_out::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_out.hpp, строка 41 · function

```
void boost::process::v1::detail::windows::pipe_out::on_error(WindowsExecutor &,const std::error_code &) const
```

AST · строки 41–44

```
43 Вызывает ::boost::winapi::CloseHandle(handle)
```

<a id="sym-1730315"></a>

## boost::process::v1::detail::windows::pipe_out::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_out.hpp, строка 47 · function

```
void boost::process::v1::detail::windows::pipe_out::on_success(WindowsExecutor &) const
```

AST · строки 47–50

```
49 Вызывает ::boost::winapi::CloseHandle(handle)
```

<a id="sym-1730316"></a>

## boost::process::v1::detail::windows::pipe_out::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_out.hpp, строка 55 · function

```
void boost::process::v1::detail::windows::pipe_out::on_setup(WindowsExecutor & e) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_PROCESS_WINDOWS_PIPE_OUT_HPP
```

AST · строки 55–64

```
57 Вызывает boost::winapi::SetHandleInformation(handle, boost::winapi::HANDLE_FLAG_INHERIT_, boost::winapi::HANDLE_FLAG_INHERIT_)
61 Записывает в e.startup_info.hStdOutput значение handle
62 Обновляет e.startup_info.dwFlags операцией |= с ::boost::winapi::STARTF_USESTDHANDLES_
63 Записывает в e.inherit_handles значение true
```

<a id="sym-1730317"></a>

## boost::process::v1::detail::windows::pipe_out::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_out.hpp, строка 68 · function

```
void boost::process::v1::detail::windows::pipe_out::on_setup(WindowsExecutor & e) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_PROCESS_WINDOWS_PIPE_OUT_HPP
```

AST · строки 68–78

```
70 Вызывает boost::winapi::SetHandleInformation(handle, boost::winapi::HANDLE_FLAG_INHERIT_, boost::winapi::HANDLE_FLAG_INHERIT_)
75 Записывает в e.startup_info.hStdError значение handle
76 Обновляет e.startup_info.dwFlags операцией |= с ::boost::winapi::STARTF_USESTDHANDLES_
77 Записывает в e.inherit_handles значение true
```

<a id="sym-1730318"></a>

## boost::process::v1::detail::windows::pipe_out::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_out.hpp, строка 82 · function

```
void boost::process::v1::detail::windows::pipe_out::on_setup(WindowsExecutor & e) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_PROCESS_WINDOWS_PIPE_OUT_HPP
```

AST · строки 82–92

```
84 Вызывает boost::winapi::SetHandleInformation(handle, boost::winapi::HANDLE_FLAG_INHERIT_, boost::winapi::HANDLE_FLAG_INHERIT_)
88 Записывает в e.startup_info.hStdOutput значение handle
89 Записывает в e.startup_info.hStdError значение handle
90 Обновляет e.startup_info.dwFlags операцией |= с ::boost::winapi::STARTF_USESTDHANDLES_
91 Записывает в e.inherit_handles значение true
```

<a id="sym-1730319"></a>

## boost::process::v1::detail::windows::async_pipe_out::async_pipe_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_out.hpp, строка 99 · function

```
boost::process::v1::detail::windows::async_pipe_out::async_pipe_out(AsyncPipe & p)
```

AST · строки 99–101

```
99 Инициализирует — : pipe_out<p1, p2>(p.native_sink()), pipe(p)
100 Пустое тело функции.
```

<a id="sym-1730320"></a>

## boost::process::v1::detail::windows::async_pipe_out::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_out.hpp, строка 104 · function

```
void boost::process::v1::detail::windows::async_pipe_out::close(Pipe & pipe,Executor &)
```

AST · строки 104–108

```
106 Объявляет — boost::system::error_code ec;
107 Вызывает std::move(pipe).sink().close(ec)
```

<a id="sym-1730321"></a>

## boost::process::v1::detail::windows::async_pipe_out::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_out.hpp, строка 111 · function

```
void boost::process::v1::detail::windows::async_pipe_out::on_error(Executor & exec,const std::error_code &)
```

Передаёт управление close с аргументами pipe, exec. Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает close(pipe, exec)
```

<a id="sym-1730322"></a>

## boost::process::v1::detail::windows::async_pipe_out::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/pipe_out.hpp, строка 117 · function

```
void boost::process::v1::detail::windows::async_pipe_out::on_success(Executor & exec)
```

Передаёт управление close с аргументами pipe, exec. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает close(pipe, exec)
```

<a id="sym-1730323"></a>

## boost::process::v1::detail::windows::search_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/search_path.hpp, строка 26 · function

```
boost::process::v1::filesystem::path boost::process::v1::detail::windows::search_path(const boost::process::v1::filesystem::path & filename,const std::vector<boost::process::v1::filesystem::path> & path)
```

AST · строки 26–80

```
30 Объявляет — const ::boost::process::v1::wnative_environment ne{};
31 Операция — typedef typename ::boost::process::v1::wnative_environment::const_entry_type value_type;
32 Объявляет — const auto id = L"PATHEXT";
34 Объявляет — auto itr = std::find_if(ne.cbegin(), ne.cend(), [&](const value_type & e) {return id == ::boost::to_upper_copy(e.get_name(), ::boost::process::v1::detail::process_locale());});
38 Объявляет — std::vector<std::wstring> extensions_in;
39 Если (itr != ne.cend())
40   Записывает в extensions_in значение itr->to_vector()
42 Объявляет — std::vector<std::wstring> extensions((extensions_in.size() * 2) + 1);
44 Объявляет — auto it_ex = extensions.begin();
45 Операция — it_ex++
46 Записывает в it_ex значение std::transform(extensions_in.begin(), extensions_in.end(), it_ex, [](const std::wstring & ws){return boost::to_lower_copy(ws, ::boost::process::v1::detail::process_locale());})
49 Вызывает std::transform(extensions_in.begin(), extensions_in.end(), it_ex, [](const std::wstring & ws){return boost::to_upper_copy(ws, ::boost::process::v1::detail::process_locale());})
53 Вызывает std::copy(std::make_move_iterator(extensions_in.begin()), std::make_move_iterator(extensions_in.end()), extensions.begin() + 1)
56 Перебор — for (auto & ext : extensions)
57   Вызывает boost::to_lower(ext)
59 Перебор — for (const boost::process::v1::filesystem::path & pp_ : path)
61   Объявляет — auto p = pp_ / filename;
62   Перебор — for (boost::process::v1::filesystem::path ext : extensions)
64     Объявляет — boost::process::v1::filesystem::path pp_ext = p;
65     Обновляет pp_ext операцией += с ext
66     Ветка препроцессора — #if defined(BOOST_PROCESS_USE_STD_FS)
67       Объявляет — std::error_code ec;
68       Ветка препроцессора — #else
69         Объявляет — boost::system::error_code ec;
71     Объявляет — bool file = boost::process::v1::filesystem::is_regular_file(pp_ext, ec);
72     Если (!ec && file && ::boost::winapi::sh_get_file_info(pp_ext.native().c_str(), 0, 0, 0, ::boost::winapi::SHGFI_EXETYPE_))
75       Возвращает pp_ext
79 Возвращает ""
```

<a id="sym-1730324"></a>

## boost::process::v1::detail::windows::search_path::__anon89bdd3a20102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/search_path.hpp, строка 36 · function

```
boost::process::v1::detail::windows::search_path::__anon89bdd3a20102(const value_type & e)
```

Лямбда AST · строки 36–36

```
35 Захват лямбды — [&]
36 Возвращает id == ::boost::to_upper_copy(e.get_name(), ::boost::process::v1::detail::process_locale())
```

<a id="sym-1730325"></a>

## boost::process::v1::detail::windows::search_path::__anon89bdd3a20202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/search_path.hpp, строка 47 · function

```
boost::process::v1::detail::windows::search_path::__anon89bdd3a20202(const std::wstring & ws)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — []
47 Возвращает boost::to_lower_copy(ws, ::boost::process::v1::detail::process_locale())
```

<a id="sym-1730326"></a>

## boost::process::v1::detail::windows::search_path::__anon89bdd3a20302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/search_path.hpp, строка 50 · function

```
boost::process::v1::detail::windows::search_path::__anon89bdd3a20302(const std::wstring & ws)
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — []
50 Возвращает boost::to_upper_copy(ws, ::boost::process::v1::detail::process_locale())
```

<a id="sym-1730327"></a>

## boost::process::v1::detail::windows::shell_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/shell_path.hpp, строка 21 · function

```
boost::process::v1::filesystem::path boost::process::v1::detail::windows::shell_path()
```

AST · строки 21–30

```
23 Объявляет — ::boost::winapi::WCHAR_ sysdir[260];
24 Объявляет — unsigned int size = ::boost::winapi::get_system_directory(sysdir, sizeof(sysdir));
25 Если (!size)
26   Вызывает throw_last_error("GetSystemDirectory() failed")
28 Объявляет — boost::process::v1::filesystem::path p = sysdir;
29 Возвращает p / "cmd.exe"
```

<a id="sym-1730328"></a>

## boost::process::v1::detail::windows::shell_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/shell_path.hpp, строка 32 · function

```
boost::process::v1::filesystem::path boost::process::v1::detail::windows::shell_path(std::error_code & ec)
```

AST · строки 32–49

```
35 Объявляет — ::boost::winapi::WCHAR_ sysdir[260];
36 Объявляет — unsigned int size = ::boost::winapi::get_system_directory(sysdir, sizeof(sysdir));
37 Объявляет — boost::process::v1::filesystem::path p;
38 Если (!size)
39   Записывает в ec значение std::error_code( ::boost::winapi::GetLastError(), std::system_category())
42 Иначе
44   Вызывает ec.clear()
45   Записывает в p значение sysdir
46   Обновляет p операцией /= с "cmd.exe"
48 Возвращает p
```

<a id="sym-1730329"></a>

## boost::process::v1::detail::windows::show_window::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/show_window.hpp, строка 26 · function

```
void boost::process::v1::detail::windows::show_window::on_setup(WindowsExecutor & e) const
```

AST · строки 26–30

```
28 Обновляет e.startup_info.dwFlags операцией |= с ::boost::winapi::STARTF_USESHOWWINDOW_
29 Обновляет e.startup_info.wShowWindow операцией |= с Flags
```

<a id="sym-1730330"></a>

## boost::process::v1::detail::windows::create_no_window_::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/show_window.hpp, строка 36 · function

```
void boost::process::v1::detail::windows::create_no_window_::on_setup(Executor & exec) const
```

AST · строки 36–39

```
38 Обновляет exec.creation_flags операцией |= с ::boost::winapi::CREATE_NO_WINDOW_
```

<a id="sym-1730331"></a>

## boost::process::v1::detail::windows::start_dir_init::start_dir_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/start_dir.hpp, строка 21 · function

```
boost::process::v1::detail::windows::start_dir_init::start_dir_init(const std::basic_string<Char> & s)
```

AST · строки 21–21

```
21 Инициализирует — : s_(s)
21 Пустое тело функции.
```

<a id="sym-1730332"></a>

## boost::process::v1::detail::windows::start_dir_init::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/start_dir.hpp, строка 24 · function

```
void boost::process::v1::detail::windows::start_dir_init::on_setup(Executor & exec) const
```

AST · строки 24–27

```
26 Записывает в exec.work_dir значение s_.c_str()
```

<a id="sym-1730333"></a>

## boost::process::v1::detail::windows::start_dir_init::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/start_dir.hpp, строка 29 · function

```
const std::basic_string<Char> & boost::process::v1::detail::windows::start_dir_init::str() const
```

Границы Ctags · строки 29–29

```
29 Возвращает s_
```

<a id="sym-1730334"></a>

## boost::process::v1::detail::windows::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/terminate.hpp, строка 23 · function

```
void boost::process::v1::detail::windows::terminate(child_handle & p,std::error_code & ec)
```

AST · строки 23–33

```
25 Если (!::boost::winapi::TerminateProcess(p.process_handle(), EXIT_FAILURE))
26   Записывает в ec значение boost::process::v1::detail::get_last_error()
27 Иначе
29   Вызывает ec.clear()
30   Вызывает ::boost::winapi::CloseHandle(p.proc_info.hProcess)
31   Записывает в p.proc_info.hProcess значение ::boost::winapi::INVALID_HANDLE_VALUE_
```

<a id="sym-1730335"></a>

## boost::process::v1::detail::windows::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/terminate.hpp, строка 35 · function

```
void boost::process::v1::detail::windows::terminate(child_handle & p)
```

AST · строки 35–40

```
37 Объявляет — std::error_code ec;
38 Вызывает terminate(p, ec)
39 Вызывает boost::process::v1::detail::throw_error(ec, "TerminateProcess() failed in terminate")
```

<a id="sym-1730336"></a>

## boost::process::v1::detail::windows::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/wait_for_exit.hpp, строка 23 · function

```
void boost::process::v1::detail::windows::wait(child_handle & p,int & exit_code,std::error_code & ec)
```

AST · строки 23–42

```
25 Объявляет — ::boost::winapi::DWORD_ _exit_code = 1;
27 Если (::boost::winapi::WaitForSingleObject(p.process_handle(), ::boost::winapi::infinite) == ::boost::winapi::wait_failed)
29   Записывает в ec значение std::error_code( ::boost::winapi::GetLastError(), std::system_category())
32 Иначе
32   Если (!::boost::winapi::GetExitCodeProcess(p.process_handle(), &_exit_code))
33     Записывает в ec значение std::error_code( ::boost::winapi::GetLastError(), std::system_category())
36   Иначе
37     Вызывает ec.clear()
39 Вызывает ::boost::winapi::CloseHandle(p.proc_info.hProcess)
40 Записывает в p.proc_info.hProcess значение ::boost::winapi::INVALID_HANDLE_VALUE_
41 Записывает в exit_code значение static_cast<int>(_exit_code)
```

<a id="sym-1730337"></a>

## boost::process::v1::detail::windows::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/wait_for_exit.hpp, строка 44 · function

```
void boost::process::v1::detail::windows::wait(child_handle & p,int & exit_code)
```

AST · строки 44–49

```
46 Объявляет — std::error_code ec;
47 Вызывает wait(p, exit_code, ec)
48 Вызывает boost::process::v1::detail::throw_error(ec, "wait error")
```

<a id="sym-1730338"></a>

## boost::process::v1::detail::windows::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/wait_for_exit.hpp, строка 52 · function

```
bool boost::process::v1::detail::windows::wait_until(child_handle & p,int & exit_code,const std::chrono::time_point<Clock,Duration> & timeout_time,std::error_code & ec)
```

AST · строки 52–85

```
58 Объявляет — std::chrono::milliseconds ms = std::chrono::duration_cast<std::chrono::milliseconds>( timeout_time - Clock::now());
62 Объявляет — ::boost::winapi::DWORD_ wait_code;
63 Записывает в wait_code значение ::boost::winapi::WaitForSingleObject(p.process_handle(), static_cast<::boost::winapi::DWORD_>(ms.count()))
66 Если (wait_code == ::boost::winapi::wait_failed)
67   Записывает в ec значение std::error_code( ::boost::winapi::GetLastError(), std::system_category())
70 Иначе
70   Если (wait_code == ::boost::winapi::wait_timeout)
71     Возвращает false
73 Объявляет — ::boost::winapi::DWORD_ _exit_code;
74 Если (!::boost::winapi::GetExitCodeProcess(p.process_handle(), &_exit_code))
75   Записывает в ec значение std::error_code( ::boost::winapi::GetLastError(), std::system_category())
78 Иначе
79   Вызывает ec.clear()
81 Записывает в exit_code значение static_cast<int>(_exit_code)
82 Вызывает ::boost::winapi::CloseHandle(p.proc_info.hProcess)
83 Записывает в p.proc_info.hProcess значение ::boost::winapi::INVALID_HANDLE_VALUE_
84 Возвращает true
```

<a id="sym-1730339"></a>

## boost::process::v1::detail::windows::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/wait_for_exit.hpp, строка 88 · function

```
bool boost::process::v1::detail::windows::wait_until(child_handle & p,int & exit_code,const std::chrono::time_point<Clock,Duration> & timeout_time)
```

AST · строки 88–97

```
93 Объявляет — std::error_code ec;
94 Объявляет — bool b = wait_until(p, exit_code, timeout_time, ec);
95 Вызывает boost::process::v1::detail::throw_error(ec, "wait_until error")
96 Возвращает b
```

<a id="sym-1730340"></a>

## boost::process::v1::detail::windows::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/wait_for_exit.hpp, строка 100 · function

```
bool boost::process::v1::detail::windows::wait_for(child_handle & p,int & exit_code,const std::chrono::duration<Rep,Period> & rel_time,std::error_code & ec)
```

AST · строки 100–107

```
106 Возвращает wait_until(p, exit_code, std::chrono::steady_clock::now() + rel_time, ec)
```

<a id="sym-1730341"></a>

## boost::process::v1::detail::windows::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/wait_for_exit.hpp, строка 110 · function

```
bool boost::process::v1::detail::windows::wait_for(child_handle & p,int & exit_code,const std::chrono::duration<Rep,Period> & rel_time)
```

AST · строки 110–119

```
115 Объявляет — std::error_code ec;
116 Объявляет — bool b = wait_for(p, exit_code, rel_time, ec);
117 Вызывает boost::process::v1::detail::throw_error(ec, "wait_for error")
118 Возвращает b
```

<a id="sym-1730342"></a>

## boost::process::v1::detail::windows::wait_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/wait_group.hpp, строка 20 · function

```
bool boost::process::v1::detail::windows::wait_impl(const group_handle & p,std::error_code & ec,std::chrono::system_clock::rep wait_time)
```

AST · строки 20–69

```
22 Объявляет — ::boost::winapi::DWORD_ completion_code;
23 Объявляет — ::boost::winapi::ULONG_PTR_ completion_key;
24 Объявляет — ::boost::winapi::LPOVERLAPPED_ overlapped;
26 Объявляет — auto start_time = std::chrono::system_clock::now();
28 Цикл с условием — while (workaround::get_queued_completion_status( p._io_port, &completion_code, &completion_key, &overlapped, static_cast<::boost::winapi::DWORD_>(wait_time)))
32   Если (reinterpret_cast<::boost::winapi::HANDLE_>(completion_key) == p._job_object && completion_code == workaround::JOB_OBJECT_MSG_ACTIVE_PROCESS_ZERO_)
37     Объявляет — workaround::JOBOBJECT_BASIC_ACCOUNTING_INFORMATION_ info;
38     Если (!workaround::query_information_job_object( p._job_object, workaround::JobObjectBasicAccountingInformation_, static_cast<void *>(&info), sizeof(info), nullptr))
44       Записывает в ec значение get_last_error()
45       Возвращает false
47     Иначе
47       Если (info.ActiveProcesses == 0)
48         Возвращает false
51   Если (wait_time != static_cast<int>(::boost::winapi::infinite))
53     Объявляет — auto now = std::chrono::system_clock::now();
54     Объявляет — auto diff = std::chrono::duration_cast<std::chrono::milliseconds>(now - start_time);
55     Обновляет wait_time операцией -= с static_cast<std::chrono::system_clock::rep>(diff.count())
56     Записывает в start_time значение now
57     Если (wait_time <= 0)
58       Возвращает true
63 Объявляет — auto ec_ = get_last_error();
64 Если (ec_.value() == ::boost::winapi::wait_timeout)
65   Возвращает true
67 Записывает в ec значение ec_
68 Возвращает false
```

<a id="sym-1730343"></a>

## boost::process::v1::detail::windows::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/wait_group.hpp, строка 71 · function

```
void boost::process::v1::detail::windows::wait(const group_handle & p,std::error_code & ec)
```

Передаёт управление wait_impl с аргументами p, ec, ::boost::winapi::infinite. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает wait_impl(p, ec, ::boost::winapi::infinite)
```

<a id="sym-1730344"></a>

## boost::process::v1::detail::windows::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/wait_group.hpp, строка 76 · function

```
void boost::process::v1::detail::windows::wait(const group_handle & p)
```

AST · строки 76–81

```
78 Объявляет — std::error_code ec;
79 Вызывает wait(p, ec)
80 Вызывает boost::process::v1::detail::throw_error(ec, "wait error")
```

<a id="sym-1730345"></a>

## boost::process::v1::detail::windows::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/wait_group.hpp, строка 84 · function

```
bool boost::process::v1::detail::windows::wait_until(const group_handle & p,const std::chrono::time_point<Clock,Duration> & timeout_time,std::error_code & ec)
```

AST · строки 84–95

```
89 Объявляет — std::chrono::milliseconds ms = std::chrono::duration_cast<std::chrono::milliseconds>( timeout_time - Clock::now());
93 Объявляет — auto timeout = wait_impl(p, ec, ms.count());
94 Возвращает !ec && !timeout
```

<a id="sym-1730346"></a>

## boost::process::v1::detail::windows::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/wait_group.hpp, строка 98 · function

```
bool boost::process::v1::detail::windows::wait_until(const group_handle & p,const std::chrono::time_point<Clock,Duration> & timeout_time)
```

AST · строки 98–106

```
102 Объявляет — std::error_code ec;
103 Объявляет — bool b = wait_until(p, timeout_time, ec);
104 Вызывает boost::process::v1::detail::throw_error(ec, "wait_until error")
105 Возвращает b
```

<a id="sym-1730347"></a>

## boost::process::v1::detail::windows::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/wait_group.hpp, строка 109 · function

```
bool boost::process::v1::detail::windows::wait_for(const group_handle & p,const std::chrono::duration<Rep,Period> & rel_time,std::error_code & ec)
```

AST · строки 109–117

```
114 Объявляет — auto ms = std::chrono::duration_cast<std::chrono::milliseconds>(rel_time);
115 Объявляет — auto timeout = wait_impl(p, ec, ms.count());
116 Возвращает !ec && !timeout
```

<a id="sym-1730348"></a>

## boost::process::v1::detail::windows::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/detail/windows/wait_group.hpp, строка 120 · function

```
bool boost::process::v1::detail::windows::wait_for(const group_handle & p,const std::chrono::duration<Rep,Period> & rel_time)
```

AST · строки 120–128

```
124 Объявляет — std::error_code ec;
125 Объявляет — bool b = wait_for(p, rel_time, ec);
126 Вызывает boost::process::v1::detail::throw_error(ec, "wait_for error")
127 Возвращает b
```

<a id="sym-1730349"></a>

## boost::process::v1::detail::make_env_string_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 48 · function

```
std::size_t boost::process::v1::detail::make_env_string_size(const std::basic_string<Char> & ch)
```

AST · строки 48–51

```
50 Возвращает ch.size() + 1
```

<a id="sym-1730350"></a>

## boost::process::v1::detail::make_env_string_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 54 · function

```
std::size_t boost::process::v1::detail::make_env_string_size(const Char * ch)
```

AST · строки 54–62

```
56 Объявляет — std::size_t sz = 0;
57 Цикл с условием — while (ch[sz] != null_char<Char>())
58   Операция — sz++
60 Операция — sz++
61 Возвращает sz
```

<a id="sym-1730351"></a>

## boost::process::v1::detail::make_env_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 65 · function

```
std::basic_string<Char> boost::process::v1::detail::make_env_string(const Container & value)
```

AST · строки 65–79

```
67 Объявляет — std::size_t sz = 0;
68 Перебор — for (auto & v : value)
69   Обновляет sz операцией += с make_env_string_size(v)
71 Объявляет — std::basic_string<Char> s;
72 Вызывает s.reserve(sz)
74 Перебор — for (auto & val : value)
75   Обновляет (s += val) операцией += с api::env_seperator<Char>()
77 Вызывает s.resize(s.size() -1)
78 Возвращает s
```

<a id="sym-1730352"></a>

## boost::process::v1::detail::char_converter::conv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 117 · function

```
env_set<char> boost::process::v1::detail::char_converter::conv(const env_set<wchar_t> & in)
```

AST · строки 117–121

```
119 Возвращает {::boost::process::v1::detail::convert(in.key), ::boost::process::v1::detail::convert(in.value)}
```

<a id="sym-1730353"></a>

## boost::process::v1::detail::char_converter::conv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 127 · function

```
env_set<wchar_t> boost::process::v1::detail::char_converter::conv(const env_set<char> & in)
```

AST · строки 127–131

```
129 Возвращает {::boost::process::v1::detail::convert(in.key), ::boost::process::v1::detail::convert(in.value)}
```

<a id="sym-1730354"></a>

## boost::process::v1::detail::char_converter::conv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 137 · function

```
env_append<char> boost::process::v1::detail::char_converter::conv(const env_append<wchar_t> & in)
```

AST · строки 137–141

```
139 Возвращает {::boost::process::v1::detail::convert(in.key), ::boost::process::v1::detail::convert(in.value)}
```

<a id="sym-1730355"></a>

## boost::process::v1::detail::char_converter::conv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 147 · function

```
env_append<wchar_t> boost::process::v1::detail::char_converter::conv(const env_append<char> & in)
```

AST · строки 147–151

```
149 Возвращает {::boost::process::v1::detail::convert(in.key), ::boost::process::v1::detail::convert(in.value)}
```

<a id="sym-1730356"></a>

## boost::process::v1::detail::char_converter::conv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 157 · function

```
env_reset<char> boost::process::v1::detail::char_converter::conv(const env_reset<wchar_t> & in)
```

AST · строки 157–160

```
159 Возвращает {::boost::process::v1::detail::convert(in.key)}
```

<a id="sym-1730357"></a>

## boost::process::v1::detail::char_converter::conv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 166 · function

```
env_reset<wchar_t> boost::process::v1::detail::char_converter::conv(const env_reset<char> & in)
```

AST · строки 166–169

```
168 Возвращает {::boost::process::v1::detail::convert(in.key)}
```

<a id="sym-1730358"></a>

## boost::process::v1::detail::char_converter::conv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 182 · function

```
env_init<char> boost::process::v1::detail::char_converter::conv(const env_init<wchar_t> & in)
```

AST · строки 182–185

```
184 Возвращает {basic_environment<char>(in.env)}
```

<a id="sym-1730359"></a>

## boost::process::v1::detail::char_converter::conv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 191 · function

```
env_init<wchar_t> boost::process::v1::detail::char_converter::conv(const env_init<char> & in)
```

AST · строки 191–194

```
193 Возвращает {basic_environment<wchar_t>(in.env)}
```

<a id="sym-1730360"></a>

## boost::process::v1::detail::char_converter::conv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 200 · function

```
basic_environment<char> boost::process::v1::detail::char_converter::conv(const basic_environment<wchar_t> & in)
```

AST · строки 200–203

```
202 Возвращает { basic_environment<char>(in) }
```

<a id="sym-1730361"></a>

## boost::process::v1::detail::char_converter::conv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 209 · function

```
basic_environment<wchar_t> boost::process::v1::detail::char_converter::conv(const basic_environment<char> & in)
```

AST · строки 209–212

```
211 Возвращает { basic_environment<wchar_t>(in) }
```

<a id="sym-1730362"></a>

## boost::process::v1::detail::env_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 222 · function

```
env_set<Char> boost::process::v1::detail::env_proxy::operator =(const string_type & value)
```

AST · строки 222–225

```
224 Возвращает {std::move(key), value}
```

<a id="sym-1730363"></a>

## boost::process::v1::detail::env_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 226 · function

```
env_set<Char> boost::process::v1::detail::env_proxy::operator =(const std::vector<string_type> & value)
```

AST · строки 226–229

```
228 Возвращает {std::move(key), make_env_string<Char>(value)}
```

<a id="sym-1730364"></a>

## boost::process::v1::detail::env_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 230 · function

```
env_set<Char> boost::process::v1::detail::env_proxy::operator =(const std::initializer_list<const Char * > & value)
```

AST · строки 230–233

```
232 Возвращает {std::move(key), make_env_string<Char>(value)}
```

<a id="sym-1730365"></a>

## boost::process::v1::detail::env_proxy::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 235 · function

```
env_append<Char> boost::process::v1::detail::env_proxy::operator +=(const string_type & value)
```

AST · строки 235–238

```
237 Возвращает {std::move(key), value}
```

<a id="sym-1730366"></a>

## boost::process::v1::detail::env_proxy::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 239 · function

```
env_append<Char> boost::process::v1::detail::env_proxy::operator +=(const std::vector<string_type> & value)
```

AST · строки 239–242

```
241 Возвращает {std::move(key), make_env_string<Char>(value)}
```

<a id="sym-1730367"></a>

## boost::process::v1::detail::env_proxy::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 243 · function

```
env_append<Char> boost::process::v1::detail::env_proxy::operator +=(const std::initializer_list<const Char * > & value)
```

AST · строки 243–246

```
245 Возвращает {std::move(key), make_env_string<Char>(value)}
```

<a id="sym-1730368"></a>

## boost::process::v1::detail::env_proxy::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 247 · function

```
env_reset<Char> boost::process::v1::detail::env_proxy::operator =(boost::none_t)
```

AST · строки 247–250

```
249 Возвращает {std::move(key)}
```

<a id="sym-1730369"></a>

## boost::process::v1::detail::env_::env_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 255 · function

```
boost::process::v1::detail::env_::env_()
```

AST · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-1730370"></a>

## boost::process::v1::detail::env_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 258 · function

```
env_set<Char> boost::process::v1::detail::env_::operator ()(const std::basic_string<Char> & key,const std::basic_string<Char> & value) const
```

AST · строки 258–262

```
261 Возвращает {key, value}
```

<a id="sym-1730371"></a>

## boost::process::v1::detail::env_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 264 · function

```
env_set<Char> boost::process::v1::detail::env_::operator ()(const std::basic_string<Char> & key,const std::vector<std::basic_string<Char>> & value) const
```

AST · строки 264–268

```
267 Возвращает {key, make_env_string<Char>(value)}
```

<a id="sym-1730372"></a>

## boost::process::v1::detail::env_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 270 · function

```
env_set<Char> boost::process::v1::detail::env_::operator ()(const std::basic_string<Char> & key,const std::initializer_list<Char * > & value) const
```

AST · строки 270–274

```
273 Возвращает {key, make_env_string<Char>(value)}
```

<a id="sym-1730373"></a>

## boost::process::v1::detail::env_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 276 · function

```
env_reset<Char> boost::process::v1::detail::env_::operator ()(const std::basic_string<Char> & key,boost::none_t)
```

AST · строки 276–279

```
278 Возвращает {key}
```

<a id="sym-1730374"></a>

## boost::process::v1::detail::env_::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 281 · function

```
env_proxy<Char> boost::process::v1::detail::env_::operator [](const std::basic_string<Char> & key) const
```

AST · строки 281–284

```
283 Возвращает {key}
```

<a id="sym-1730375"></a>

## boost::process::v1::detail::env_::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 286 · function

```
env_proxy<Char> boost::process::v1::detail::env_::operator [](const Char * key) const
```

AST · строки 286–289

```
288 Возвращает {key}
```

<a id="sym-1730376"></a>

## boost::process::v1::detail::env_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 291 · function

```
env_init<Char> boost::process::v1::detail::env_::operator ()(const basic_environment<Char> & env) const
```

AST · строки 291–294

```
293 Возвращает {env}
```

<a id="sym-1730377"></a>

## boost::process::v1::detail::env_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 296 · function

```
env_init<Char> boost::process::v1::detail::env_::operator =(const basic_environment<Char> & env) const
```

AST · строки 296–299

```
298 Возвращает {env}
```

<a id="sym-1730378"></a>

## boost::process::v1::detail::env_builder::env_builder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 306 · function

```
boost::process::v1::detail::env_builder::env_builder()
```

AST · строки 306–306

```
306 Инициализирует — : env{basic_native_environment<Char>()}
306 Пустое тело функции.
```

<a id="sym-1730379"></a>

## boost::process::v1::detail::env_builder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 308 · function

```
void boost::process::v1::detail::env_builder::operator ()(const basic_environment<Char> & e)
```

Выполняет присваивание env из e. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 308–311

```
310 Записывает в env значение e
```

<a id="sym-1730380"></a>

## boost::process::v1::detail::env_builder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 313 · function

```
void boost::process::v1::detail::env_builder::operator ()(env_init<Char> & ei)
```

AST · строки 313–316

```
315 Записывает в env значение std::move(ei.env)
```

<a id="sym-1730381"></a>

## boost::process::v1::detail::env_builder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 317 · function

```
void boost::process::v1::detail::env_builder::operator ()(env_set<Char> & es)
```

AST · строки 317–320

```
319 Записывает в env[es.key] значение es.value
```

<a id="sym-1730382"></a>

## boost::process::v1::detail::env_builder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 321 · function

```
void boost::process::v1::detail::env_builder::operator ()(env_reset<Char> & es)
```

Передаёт управление env.erase с аргументами es.key. Сам вызов записан как отдельная инструкция.

AST · строки 321–324

```
323 Вызывает env.erase(es.key)
```

<a id="sym-1730383"></a>

## boost::process::v1::detail::env_builder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 326 · function

```
void boost::process::v1::detail::env_builder::operator ()(env_append<T> & es)
```

AST · строки 326–329

```
328 Обновляет env[es.key] операцией += с es.value
```

<a id="sym-1730384"></a>

## boost::process::v1::detail::env_builder::get_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/env.hpp, строка 332 · function

```
api::env_init<Char> boost::process::v1::detail::env_builder::get_initializer()
```

AST · строки 332–335

```
334 Возвращает api::env_init<Char>(std::move(env))
```

<a id="sym-1730385"></a>

## boost::process::v1::detail::const_entry::to_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 35 · function

```
std::vector<string_type> boost::process::v1::detail::const_entry::to_vector() const
```

AST · строки 35–48

```
37 Если (_data == nullptr)
38   Возвращает std::vector<string_type>()
39 Объявляет — std::vector<string_type> data;
40 Объявляет — auto str = string_type(_data);
41 Объявляет — struct splitter { bool operator()(wchar_t w) const {return w == api::env_seperator<wchar_t>();} bool operator()(char c) const {return c == api::env_seperator<char> ();} } s;
46 Вызывает boost::split(data, _data, s)
47 Возвращает data
```

<a id="sym-1730386"></a>

## boost::process::v1::detail::const_entry::to_vector::splitter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 43 · function

```
bool boost::process::v1::detail::const_entry::to_vector::splitter::operator ()(wchar_t w) const
```

AST · строки 43–43

```
43 Возвращает w == api::env_seperator<wchar_t>()
```

<a id="sym-1730387"></a>

## boost::process::v1::detail::const_entry::to_vector::splitter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 44 · function

```
bool boost::process::v1::detail::const_entry::to_vector::splitter::operator ()(char c) const
```

AST · строки 44–44

```
44 Возвращает c == api::env_seperator<char> ()
```

<a id="sym-1730388"></a>

## boost::process::v1::detail::const_entry::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 49 · function

```
string_type boost::process::v1::detail::const_entry::to_string() const
```

AST · строки 49–55

```
51 Если (_data != nullptr)
52   Возвращает string_type(_data)
53 Иначе
54   Возвращает string_type()
```

<a id="sym-1730389"></a>

## boost::process::v1::detail::const_entry::get_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 56 · function

```
string_type boost::process::v1::detail::const_entry::get_name() const
```

AST · строки 56–56

```
56 Возвращает string_type(_name.begin(), _name.end())
```

<a id="sym-1730390"></a>

## boost::process::v1::detail::const_entry::const_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 57 · function

```
boost::process::v1::detail::const_entry::const_entry(string_type && name,pointer data,environment_t & env_)
```

AST · строки 57–58

```
57 Инициализирует — : _name(std::move(name)), _data(data), _env(&env_)
58 Пустое тело функции.
```

<a id="sym-1730391"></a>

## boost::process::v1::detail::const_entry::const_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 60 · function

```
boost::process::v1::detail::const_entry::const_entry(string_type && name,environment_t & env)
```

AST · строки 60–61

```
60 Инициализирует — : _name(std::move(name)), _data(nullptr), _env(&env)
61 Пустое тело функции.
```

<a id="sym-1730392"></a>

## boost::process::v1::detail::const_entry::const_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 62 · prototype

```
boost::process::v1::detail::const_entry::const_entry(const const_entry &)
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730393"></a>

## boost::process::v1::detail::const_entry::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 63 · prototype

```
const_entry & boost::process::v1::detail::const_entry::operator =(const const_entry &)
```

Явное объявление · строки 63–63

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1730394"></a>

## boost::process::v1::detail::const_entry::reload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 65 · function

```
void boost::process::v1::detail::const_entry::reload()
```

AST · строки 65–74

```
67 Объявляет — auto p = _env->find(_name);
68 Если (p == _env->end())
69   Записывает в _data значение nullptr
70 Иначе
71   Записывает в _data значение p->_data
72 Вызывает this->_env->reload()
```

<a id="sym-1730395"></a>

## boost::process::v1::detail::const_entry::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 75 · function

```
bool boost::process::v1::detail::const_entry::empty() const
```

Результат определяет оператор == для левого операнда _data и правого операнда nullptr.

AST · строки 75–78

```
77 Возвращает _data == nullptr
```

<a id="sym-1730396"></a>

## boost::process::v1::detail::entry::entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 94 · function

```
boost::process::v1::detail::entry::entry(string_type && name,pointer data,environment_t & env)
```

AST · строки 94–95

```
94 Инициализирует — : father(std::move(name), data, env)
95 Пустое тело функции.
```

<a id="sym-1730397"></a>

## boost::process::v1::detail::entry::entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 97 · function

```
boost::process::v1::detail::entry::entry(string_type && name,environment_t & env_)
```

AST · строки 97–98

```
97 Инициализирует — : father(std::move(name), env_)
98 Пустое тело функции.
```

<a id="sym-1730398"></a>

## boost::process::v1::detail::entry::entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 100 · prototype

```
boost::process::v1::detail::entry::entry(const entry &)
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730399"></a>

## boost::process::v1::detail::entry::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 101 · prototype

```
entry & boost::process::v1::detail::entry::operator =(const entry &)
```

Явное объявление · строки 101–101

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1730400"></a>

## boost::process::v1::detail::entry::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 103 · function

```
void boost::process::v1::detail::entry::assign(const string_type & value)
```

AST · строки 103–107

```
105 Вызывает this->_env->set(this->_name, value)
106 Вызывает this->reload()
```

<a id="sym-1730401"></a>

## boost::process::v1::detail::entry::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 108 · function

```
void boost::process::v1::detail::entry::assign(const std::vector<string_type> & value)
```

AST · строки 108–120

```
110 Объявляет — string_type data;
111 Перебор — for (auto &v : value)
113   Если (&v != &value.front())
114     Обновляет data операцией += с api::env_seperator<value_type>()
115   Обновляет data операцией += с v
117 Вызывает this->_env->set(this->_name, data)
118 Вызывает this->reload()
```

<a id="sym-1730402"></a>

## boost::process::v1::detail::entry::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 121 · function

```
void boost::process::v1::detail::entry::assign(const std::initializer_list<string_type> & value)
```

AST · строки 121–133

```
123 Объявляет — string_type data;
124 Перебор — for (auto &v : value)
126   Если (&v != &*value.begin())
127     Обновляет data операцией += с api::env_seperator<value_type>()
128   Обновляет data операцией += с v
130 Вызывает this->_env->set(this->_name, data)
131 Вызывает this->reload()
```

<a id="sym-1730403"></a>

## boost::process::v1::detail::entry::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 134 · function

```
void boost::process::v1::detail::entry::append(const string_type & value)
```

AST · строки 134–147

```
136 Если (this->_data == nullptr)
137   Вызывает this->_env->set(this->_name, value)
138 Иначе
140   Объявляет — string_type st = this->_data;
141   Вызывает this->_env->set(this->_name, st + api::env_seperator<value_type>() + value)
145 Вызывает this->reload()
```

<a id="sym-1730404"></a>

## boost::process::v1::detail::entry::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 148 · function

```
void boost::process::v1::detail::entry::clear()
```

AST · строки 148–153

```
150 Вызывает this->_env->reset(this->_name)
151 Вызывает this->_env->reload()
152 Записывает в this->_data значение nullptr
```

<a id="sym-1730405"></a>

## boost::process::v1::detail::entry::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 154 · function

```
entry & boost::process::v1::detail::entry::operator =(const string_type & value)
```

Границы Ctags · строки 154–158

```
156 Вызывает assign(value)
157 Возвращает *this
```

<a id="sym-1730406"></a>

## boost::process::v1::detail::entry::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 159 · function

```
entry & boost::process::v1::detail::entry::operator =(const std::vector<string_type> & value)
```

Границы Ctags · строки 159–163

```
161 Вызывает assign(value)
162 Возвращает *this
```

<a id="sym-1730407"></a>

## boost::process::v1::detail::entry::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 164 · function

```
entry & boost::process::v1::detail::entry::operator =(const std::initializer_list<string_type> & value)
```

Границы Ctags · строки 164–168

```
166 Вызывает assign(value)
167 Возвращает *this
```

<a id="sym-1730408"></a>

## boost::process::v1::detail::entry::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 169 · function

```
entry & boost::process::v1::detail::entry::operator +=(const string_type & value)
```

Границы Ctags · строки 169–173

```
171 Вызывает append(value)
172 Возвращает *this
```

<a id="sym-1730409"></a>

## boost::process::v1::detail::make_entry::make_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 183 · prototype

```
boost::process::v1::detail::make_entry::make_entry(const make_entry &)
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730410"></a>

## boost::process::v1::detail::make_entry::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 184 · prototype

```
make_entry & boost::process::v1::detail::make_entry::operator =(const make_entry &)
```

Явное объявление · строки 184–184

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1730411"></a>

## boost::process::v1::detail::make_entry::make_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 187 · function

```
boost::process::v1::detail::make_entry::make_entry(Environment & env)
```

AST · строки 187–187

```
187 Инициализирует — : env(&env)
187 Пустое тело функции.
```

<a id="sym-1730412"></a>

## boost::process::v1::detail::make_entry::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 188 · function

```
entry<Char,Environment> boost::process::v1::detail::make_entry::operator ()(const Char * data) const
```

AST · строки 188–197

```
190 Объявляет — auto p = data;
191 Цикл с условием — while ((*p != equal_sign<Char>()) && (*p != null_char<Char>()))
192   Операция — p++
193 Объявляет — auto name = std::basic_string<Char>(data, p);
194 Операция — p++
196 Возвращает entry<Char, Environment>(std::move(name), p, *env)
```

<a id="sym-1730413"></a>

## boost::process::v1::detail::make_const_entry::make_const_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 204 · prototype

```
boost::process::v1::detail::make_const_entry::make_const_entry(const make_const_entry &)
```

Явное объявление · строки 204–204

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730414"></a>

## boost::process::v1::detail::make_const_entry::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 205 · prototype

```
make_const_entry & boost::process::v1::detail::make_const_entry::operator =(const make_const_entry &)
```

Явное объявление · строки 205–205

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1730415"></a>

## boost::process::v1::detail::make_const_entry::make_const_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 208 · function

```
boost::process::v1::detail::make_const_entry::make_const_entry(Environment & env)
```

AST · строки 208–208

```
208 Инициализирует — : env(&env)
208 Пустое тело функции.
```

<a id="sym-1730416"></a>

## boost::process::v1::detail::make_const_entry::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 209 · function

```
const_entry<Char,Environment> boost::process::v1::detail::make_const_entry::operator ()(const Char * data) const
```

AST · строки 209–218

```
211 Объявляет — auto p = data;
212 Цикл с условием — while ((*p != equal_sign<Char>()) && (*p != null_char<Char>()))
213   Операция — p++
214 Объявляет — auto name = std::basic_string<Char>(data, p);
215 Операция — p++
217 Возвращает const_entry<Char, Environment>(std::move(name), p, *env)
```

<a id="sym-1730417"></a>

## boost::process::v1::basic_environment_impl::_get_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 228 · function

```
Char ** boost::process::v1::basic_environment_impl::_get_end() const
```

AST · строки 228–235

```
230 Объявляет — auto p = this->_env_impl;
231 Цикл с условием — while (*p != nullptr)
232   Операция — p++
234 Возвращает p
```

<a id="sym-1730418"></a>

## boost::process::v1::basic_environment_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 252 · function

```
iterator boost::process::v1::basic_environment_impl::begin()
```

AST · строки 252–252

```
252 Возвращает iterator(this->_env_impl, entry_maker(*this))
```

<a id="sym-1730419"></a>

## boost::process::v1::basic_environment_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 253 · function

```
const_iterator boost::process::v1::basic_environment_impl::begin() const
```

AST · строки 253–253

```
253 Возвращает const_iterator(this->_env_impl, const_entry_maker(*this))
```

<a id="sym-1730420"></a>

## boost::process::v1::basic_environment_impl::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 254 · function

```
const_iterator boost::process::v1::basic_environment_impl::cbegin() const
```

AST · строки 254–254

```
254 Возвращает const_iterator(this->_env_impl, const_entry_maker(*this))
```

<a id="sym-1730421"></a>

## boost::process::v1::basic_environment_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 256 · function

```
iterator boost::process::v1::basic_environment_impl::end()
```

AST · строки 256–256

```
256 Возвращает iterator(_get_end(), entry_maker(*this))
```

<a id="sym-1730422"></a>

## boost::process::v1::basic_environment_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 257 · function

```
const_iterator boost::process::v1::basic_environment_impl::end() const
```

AST · строки 257–257

```
257 Возвращает const_iterator(_get_end(), const_entry_maker(*this))
```

<a id="sym-1730423"></a>

## boost::process::v1::basic_environment_impl::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 258 · function

```
const_iterator boost::process::v1::basic_environment_impl::cend() const
```

AST · строки 258–258

```
258 Возвращает const_iterator(_get_end(), const_entry_maker(*this))
```

<a id="sym-1730424"></a>

## boost::process::v1::basic_environment_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 260 · function

```
iterator boost::process::v1::basic_environment_impl::find(const string_type & key)
```

AST · строки 260–273

```
262 Объявляет — auto p = this->_env_impl;
263 Объявляет — auto st1 = key + ::boost::process::v1::detail::equal_sign<Char>();
264 Цикл с условием — while (*p != nullptr)
266   Объявляет — const std::ptrdiff_t len = std::char_traits<Char>::length(*p);
267   Если ((std::distance(st1.begin(), st1.end()) < len) && std::equal(st1.begin(), st1.end(), *p))
269     Выходит из ближайшего цикла или switch — break;
270   Операция — p++
272 Возвращает iterator(p, entry_maker(*this))
```

<a id="sym-1730425"></a>

## boost::process::v1::basic_environment_impl::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 274 · function

```
const_iterator boost::process::v1::basic_environment_impl::find(const string_type & key) const
```

AST · строки 274–287

```
276 Объявляет — auto p = this->_env_impl;
277 Объявляет — auto st1 = key + ::boost::process::v1::detail::equal_sign<Char>();
278 Цикл с условием — while (*p != nullptr)
280   Объявляет — const std::size_t len = std::char_traits<Char>::length(*p);
281   Если ((std::distance(st1.begin(), st1.end()) < len) && std::equal(st1.begin(), st1.end(), *p))
283     Выходит из ближайшего цикла или switch — break;
284   Операция — p++
286 Возвращает const_iterator(p, const_entry_maker(*this))
```

<a id="sym-1730426"></a>

## boost::process::v1::basic_environment_impl::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 289 · function

```
std::size_t boost::process::v1::basic_environment_impl::count(const string_type & st) const
```

AST · строки 289–303

```
291 Объявляет — auto p = this->_env_impl;
292 Объявляет — auto st1 = st + ::boost::process::v1::detail::equal_sign<Char>();
293 Цикл с условием — while (*p != nullptr)
295   Объявляет — const std::size_t len = std::char_traits<Char>::length(*p);
296   Если ((std::distance(st1.begin(), st1.end()) < static_cast<typename string_type::iterator::difference_type>(len)) && std::equal(st1.begin(), st1.end(), *p))
299     Возвращает 1u
300   Операция — p++
302 Возвращает 0u
```

<a id="sym-1730427"></a>

## boost::process::v1::basic_environment_impl::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 304 · function

```
void boost::process::v1::basic_environment_impl::erase(const string_type & id)
```

AST · строки 304–308

```
306 Вызывает implementation_type::reset(id)
307 Вызывает this->reload()
```

<a id="sym-1730428"></a>

## boost::process::v1::basic_environment_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 309 · function

```
std::pair<iterator,bool> boost::process::v1::basic_environment_impl::emplace(const string_type & id,const string_type & value)
```

AST · строки 309–320

```
311 Объявляет — auto f = find(id);
312 Если (f == end())
314   Вызывает implementation_type::set(id, value)
315   Вызывает this->reload()
316   Возвращает std::pair<iterator, bool>(find(id), true)
318 Иначе
319   Возвращает std::pair<iterator, bool>(f, false)
```

<a id="sym-1730429"></a>

## boost::process::v1::basic_environment_impl::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 326 · function

```
bool boost::process::v1::basic_environment_impl::empty()
```

AST · строки 326–329

```
328 Возвращает *this->_env_impl == nullptr
```

<a id="sym-1730430"></a>

## boost::process::v1::basic_environment_impl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 330 · function

```
std::size_t boost::process::v1::basic_environment_impl::size() const
```

AST · строки 330–333

```
332 Возвращает (_get_end() - this->_env_impl)
```

<a id="sym-1730431"></a>

## boost::process::v1::basic_environment_impl::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 334 · function

```
void boost::process::v1::basic_environment_impl::clear()
```

AST · строки 334–344

```
336 Объявляет — std::vector<string_type> names;
337 Вызывает names.resize(size())
338 Вызывает std::transform(cbegin(), cend(), names.begin(), [](const const_entry_type & cet){return cet.get_name();})
340 Перебор — for (auto & nm : names)
341   Вызывает implementation_type::reset(nm)
343 Вызывает this->reload()
```

<a id="sym-1730432"></a>

## boost::process::v1::basic_environment_impl::clear::__anonc582af190102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 338 · function

```
boost::process::v1::basic_environment_impl::clear::__anonc582af190102(const const_entry_type & cet)
```

Лямбда AST · строки 338–338

```
338 Захват лямбды — []
338 Возвращает cet.get_name()
```

<a id="sym-1730433"></a>

## boost::process::v1::basic_environment_impl::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 346 · function

```
entry_type boost::process::v1::basic_environment_impl::at(const string_type & key)
```

AST · строки 346–352

```
348 Объявляет — auto f = find(key);
349 Если (f== end())
350   Выбрасывает исключение — throw std::out_of_range(key + " not found");
351 Возвращает *f
```

<a id="sym-1730434"></a>

## boost::process::v1::basic_environment_impl::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 353 · function

```
const_entry_type boost::process::v1::basic_environment_impl::at(const string_type & key) const
```

AST · строки 353–359

```
355 Объявляет — auto f = find(key);
356 Если (f== end())
357   Выбрасывает исключение — throw std::out_of_range(key + " not found");
358 Возвращает *f
```

<a id="sym-1730435"></a>

## boost::process::v1::basic_environment_impl::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 360 · function

```
entry_type boost::process::v1::basic_environment_impl::operator [](const string_type & key)
```

AST · строки 360–367

```
362 Объявляет — auto p = find(key);
363 Если (p != end())
364   Возвращает *p
366 Возвращает entry_type(string_type(key), *this)
```

<a id="sym-1730436"></a>

## boost::process::v1::basic_environment::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 385 · prototype

```
iterator boost::process::v1::basic_environment::begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1730437"></a>

## boost::process::v1::basic_environment::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 386 · prototype

```
const_iterator boost::process::v1::basic_environment::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1730438"></a>

## boost::process::v1::basic_environment::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 387 · prototype

```
const_iterator boost::process::v1::basic_environment::cbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1730439"></a>

## boost::process::v1::basic_environment::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 389 · prototype

```
iterator boost::process::v1::basic_environment::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-1730440"></a>

## boost::process::v1::basic_environment::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 390 · prototype

```
const_iterator boost::process::v1::basic_environment::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1730441"></a>

## boost::process::v1::basic_environment::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 391 · prototype

```
const_iterator boost::process::v1::basic_environment::cend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1730442"></a>

## boost::process::v1::basic_environment::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 393 · prototype

```
iterator boost::process::v1::basic_environment::find(const string_type & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730443"></a>

## boost::process::v1::basic_environment::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 394 · prototype

```
const_iterator boost::process::v1::basic_environment::find(const string_type & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1730444"></a>

## boost::process::v1::basic_environment::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 396 · prototype

```
std::size_t boost::process::v1::basic_environment::count(const string_type & st) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1730445"></a>

## boost::process::v1::basic_environment::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 397 · prototype

```
void boost::process::v1::basic_environment::erase(const string_type & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730446"></a>

## boost::process::v1::basic_environment::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 399 · prototype

```
std::pair<iterator,bool> boost::process::v1::basic_environment::emplace(const string_type & id,const string_type & value)
```

Комментарий исходника

```
Emplace an environment variable.
```

<a id="sym-1730447"></a>

## boost::process::v1::basic_environment::basic_environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 402 · prototype

```
boost::process::v1::basic_environment::basic_environment()
```

Комментарий исходника

```
Default constructor
```

<a id="sym-1730448"></a>

## boost::process::v1::basic_environment::basic_environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 404 · prototype

```
boost::process::v1::basic_environment::basic_environment(const basic_environment &)
```

Комментарий исходника

```
Copy constructor.
```

<a id="sym-1730449"></a>

## boost::process::v1::basic_environment::basic_environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 406 · prototype

```
boost::process::v1::basic_environment::basic_environment(basic_environment &&)
```

Комментарий исходника

```
Move constructor.
```

<a id="sym-1730450"></a>

## boost::process::v1::basic_environment::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 409 · prototype

```
basic_environment & boost::process::v1::basic_environment::operator =(const basic_environment &)
```

Комментарий исходника

```
Copy assignment.
```

<a id="sym-1730451"></a>

## boost::process::v1::basic_environment::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 411 · prototype

```
basic_environment & boost::process::v1::basic_environment::operator =(basic_environment &&)
```

Комментарий исходника

```
Move assignment.
```

<a id="sym-1730452"></a>

## boost::process::v1::basic_environment::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 416 · prototype

```
bool boost::process::v1::basic_environment::empty()
```

Комментарий исходника

```
Check if environment has entries.
```

<a id="sym-1730453"></a>

## boost::process::v1::basic_environment::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 418 · prototype

```
std::size_t boost::process::v1::basic_environment::size() const
```

Комментарий исходника

```
Get the number of variables.
```

<a id="sym-1730454"></a>

## boost::process::v1::basic_environment::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 420 · prototype

```
void boost::process::v1::basic_environment::clear()
```

Комментарий исходника

```
Clear the environment. @attention Use with care, passed environment cannot be empty.
```

<a id="sym-1730455"></a>

## boost::process::v1::basic_environment::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 422 · prototype

```
entry_type boost::process::v1::basic_environment::at(const string_type & key)
```

Комментарий исходника

```
Get the entry with the key. Throws if it does not exist.
```

<a id="sym-1730456"></a>

## boost::process::v1::basic_environment::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 424 · prototype

```
const_entry_type boost::process::v1::basic_environment::at(const string_type & key) const
```

Комментарий исходника

```
Get the entry with the key. Throws if it does not exist.
```

<a id="sym-1730457"></a>

## boost::process::v1::basic_environment::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 426 · prototype

```
entry_type boost::process::v1::basic_environment::operator [](const string_type & key)
```

Комментарий исходника

```
Get the entry with the given key. It creates the entry if it doesn't exist.
```

<a id="sym-1730458"></a>

## boost::process::v1::basic_environment::const_entry_type::to_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 441 · function

```
std::vector<string_type> boost::process::v1::basic_environment::const_entry_type::to_vector() const
```

Границы Ctags · строки 441–445

```
445 Возвращает string_type(_name.begin(), _name.end())
```

<a id="sym-1730459"></a>

## boost::process::v1::basic_environment::const_entry_type::const_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 447 · prototype

```
boost::process::v1::basic_environment::const_entry_type::const_entry(const const_entry &)
```

Явное объявление · строки 447–447

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730460"></a>

## boost::process::v1::basic_environment::const_entry_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 449 · prototype

```
const_entry & boost::process::v1::basic_environment::const_entry_type::operator =(const const_entry &)
```

Явное объявление · строки 449–449

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1730461"></a>

## boost::process::v1::basic_environment::const_entry_type::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 451 · prototype

```
bool boost::process::v1::basic_environment::const_entry_type::empty() const
```

Комментарий исходника

```
Check if the entry is empty.
```

<a id="sym-1730462"></a>

## boost::process::v1::basic_environment::entry_type::to_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 468 · function

```
std::vector<string_type> boost::process::v1::basic_environment::entry_type::to_vector() const
```

Границы Ctags · строки 468–472

```
472 Возвращает string_type(_name.begin(), _name.end())
```

<a id="sym-1730463"></a>

## boost::process::v1::basic_environment::entry_type::entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 474 · prototype

```
boost::process::v1::basic_environment::entry_type::entry(const entry &)
```

Явное объявление · строки 474–474

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730464"></a>

## boost::process::v1::basic_environment::entry_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 476 · prototype

```
entry & boost::process::v1::basic_environment::entry_type::operator =(const entry &)
```

Явное объявление · строки 476–476

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1730465"></a>

## boost::process::v1::basic_environment::entry_type::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 478 · prototype

```
bool boost::process::v1::basic_environment::entry_type::empty() const
```

Комментарий исходника

```
Check if the entry is empty.
```

<a id="sym-1730466"></a>

## boost::process::v1::basic_environment::entry_type::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 481 · prototype

```
void boost::process::v1::basic_environment::entry_type::assign(const string_type & value)
```

Комментарий исходника

```
Assign a string to the value
```

<a id="sym-1730467"></a>

## boost::process::v1::basic_environment::entry_type::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 483 · prototype

```
void boost::process::v1::basic_environment::entry_type::assign(const std::vector<string_type> & value)
```

Комментарий исходника

```
Assign a set of strings to the entry; they will be separated by ';' or ':'.
```

<a id="sym-1730468"></a>

## boost::process::v1::basic_environment::entry_type::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 485 · prototype

```
void boost::process::v1::basic_environment::entry_type::append(const string_type & value)
```

Комментарий исходника

```
Append a string to the end of the entry, it will separated by ';' or ':'.
```

<a id="sym-1730469"></a>

## boost::process::v1::basic_environment::entry_type::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 487 · prototype

```
void boost::process::v1::basic_environment::entry_type::clear()
```

Комментарий исходника

```
Reset the value
```

<a id="sym-1730470"></a>

## boost::process::v1::basic_environment::entry_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 489 · prototype

```
entry & boost::process::v1::basic_environment::entry_type::operator =(const string_type & value)
```

Комментарий исходника

```
Assign a string to the entry.
```

<a id="sym-1730471"></a>

## boost::process::v1::basic_environment::entry_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 491 · prototype

```
entry & boost::process::v1::basic_environment::entry_type::operator =(const std::vector<string_type> & value)
```

Комментарий исходника

```
Assign a set of strings to the entry; they will be separated by ';' or ':'.
```

<a id="sym-1730472"></a>

## boost::process::v1::basic_environment::entry_type::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 493 · prototype

```
entry & boost::process::v1::basic_environment::entry_type::operator +=(const string_type & value)
```

Комментарий исходника

```
Append a string to the end of the entry, it will separated by ';' or ':'.
```

<a id="sym-1730473"></a>

## boost::process::v1::basic_native_environment::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 512 · prototype

```
iterator boost::process::v1::basic_native_environment::begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1730474"></a>

## boost::process::v1::basic_native_environment::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 513 · prototype

```
const_iterator boost::process::v1::basic_native_environment::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1730475"></a>

## boost::process::v1::basic_native_environment::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 514 · prototype

```
const_iterator boost::process::v1::basic_native_environment::cbegin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1730476"></a>

## boost::process::v1::basic_native_environment::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 516 · prototype

```
iterator boost::process::v1::basic_native_environment::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-1730477"></a>

## boost::process::v1::basic_native_environment::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 517 · prototype

```
const_iterator boost::process::v1::basic_native_environment::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1730478"></a>

## boost::process::v1::basic_native_environment::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 518 · prototype

```
const_iterator boost::process::v1::basic_native_environment::cend() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1730479"></a>

## boost::process::v1::basic_native_environment::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 520 · prototype

```
iterator boost::process::v1::basic_native_environment::find(const string_type & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730480"></a>

## boost::process::v1::basic_native_environment::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 521 · prototype

```
const_iterator boost::process::v1::basic_native_environment::find(const string_type & key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1730481"></a>

## boost::process::v1::basic_native_environment::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 523 · prototype

```
std::size_t boost::process::v1::basic_native_environment::count(const string_type & st) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1730482"></a>

## boost::process::v1::basic_native_environment::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 524 · prototype

```
void boost::process::v1::basic_native_environment::erase(const string_type & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730483"></a>

## boost::process::v1::basic_native_environment::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 526 · prototype

```
std::pair<iterator,bool> boost::process::v1::basic_native_environment::emplace(const string_type & id,const string_type & value)
```

Комментарий исходника

```
Emplace an environment variable.
```

<a id="sym-1730484"></a>

## boost::process::v1::basic_native_environment::basic_native_environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 529 · prototype

```
boost::process::v1::basic_native_environment::basic_native_environment()
```

Комментарий исходника

```
Default constructor
```

<a id="sym-1730485"></a>

## boost::process::v1::basic_native_environment::basic_native_environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 531 · prototype

```
boost::process::v1::basic_native_environment::basic_native_environment(basic_native_environment &&)
```

Комментарий исходника

```
Move constructor.
```

<a id="sym-1730486"></a>

## boost::process::v1::basic_native_environment::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 533 · prototype

```
basic_native_environment & boost::process::v1::basic_native_environment::operator =(basic_native_environment &&)
```

Комментарий исходника

```
Move assignment.
```

<a id="sym-1730487"></a>

## boost::process::v1::basic_native_environment::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 538 · prototype

```
bool boost::process::v1::basic_native_environment::empty()
```

Комментарий исходника

```
Check if environment has entries.
```

<a id="sym-1730488"></a>

## boost::process::v1::basic_native_environment::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 540 · prototype

```
std::size_t boost::process::v1::basic_native_environment::size() const
```

Комментарий исходника

```
Get the number of variables.
```

<a id="sym-1730489"></a>

## boost::process::v1::basic_native_environment::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 542 · prototype

```
entry_type boost::process::v1::basic_native_environment::at(const string_type & key)
```

Комментарий исходника

```
Get the entry with the key. Throws if it does not exist.
```

<a id="sym-1730490"></a>

## boost::process::v1::basic_native_environment::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 544 · prototype

```
const_entry_type boost::process::v1::basic_native_environment::at(const string_type & key) const
```

Комментарий исходника

```
Get the entry with the key. Throws if it does not exist.
```

<a id="sym-1730491"></a>

## boost::process::v1::basic_native_environment::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 546 · prototype

```
entry_type boost::process::v1::basic_native_environment::operator [](const string_type & key)
```

Комментарий исходника

```
Get the entry with the given key. It creates the entry if it doesn't exist.
```

<a id="sym-1730492"></a>

## boost::process::v1::basic_native_environment::const_entry_type::to_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 561 · function

```
std::vector<string_type> boost::process::v1::basic_native_environment::const_entry_type::to_vector() const
```

Границы Ctags · строки 561–565

```
565 Возвращает string_type(_name.begin(), _name.end())
```

<a id="sym-1730493"></a>

## boost::process::v1::basic_native_environment::const_entry_type::const_entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 567 · prototype

```
boost::process::v1::basic_native_environment::const_entry_type::const_entry(const const_entry &)
```

Явное объявление · строки 567–567

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730494"></a>

## boost::process::v1::basic_native_environment::const_entry_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 569 · prototype

```
const_entry & boost::process::v1::basic_native_environment::const_entry_type::operator =(const const_entry &)
```

Явное объявление · строки 569–569

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1730495"></a>

## boost::process::v1::basic_native_environment::const_entry_type::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 571 · prototype

```
bool boost::process::v1::basic_native_environment::const_entry_type::empty() const
```

Комментарий исходника

```
Check if the entry is empty.
```

<a id="sym-1730496"></a>

## boost::process::v1::basic_native_environment::entry_type::to_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 588 · function

```
std::vector<string_type> boost::process::v1::basic_native_environment::entry_type::to_vector() const
```

Границы Ctags · строки 588–592

```
592 Возвращает string_type(_name.begin(), _name.end())
```

<a id="sym-1730497"></a>

## boost::process::v1::basic_native_environment::entry_type::entry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 594 · prototype

```
boost::process::v1::basic_native_environment::entry_type::entry(const entry &)
```

Явное объявление · строки 594–594

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730498"></a>

## boost::process::v1::basic_native_environment::entry_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 596 · prototype

```
entry & boost::process::v1::basic_native_environment::entry_type::operator =(const entry &)
```

Явное объявление · строки 596–596

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1730499"></a>

## boost::process::v1::basic_native_environment::entry_type::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 598 · prototype

```
bool boost::process::v1::basic_native_environment::entry_type::empty() const
```

Комментарий исходника

```
Check if the entry is empty.
```

<a id="sym-1730500"></a>

## boost::process::v1::basic_native_environment::entry_type::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 601 · prototype

```
void boost::process::v1::basic_native_environment::entry_type::assign(const string_type & value)
```

Комментарий исходника

```
Assign a string to the value
```

<a id="sym-1730501"></a>

## boost::process::v1::basic_native_environment::entry_type::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 603 · prototype

```
void boost::process::v1::basic_native_environment::entry_type::assign(const std::vector<string_type> & value)
```

Комментарий исходника

```
Assign a set of strings to the entry; they will be separated by ';' or ':'.
```

<a id="sym-1730502"></a>

## boost::process::v1::basic_native_environment::entry_type::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 605 · prototype

```
void boost::process::v1::basic_native_environment::entry_type::append(const string_type & value)
```

Комментарий исходника

```
Append a string to the end of the entry, it will separated by ';'  or ':'.
```

<a id="sym-1730503"></a>

## boost::process::v1::basic_native_environment::entry_type::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 607 · prototype

```
void boost::process::v1::basic_native_environment::entry_type::clear()
```

Комментарий исходника

```
Reset the value
```

<a id="sym-1730504"></a>

## boost::process::v1::basic_native_environment::entry_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 609 · prototype

```
entry & boost::process::v1::basic_native_environment::entry_type::operator =(const string_type & value)
```

Комментарий исходника

```
Assign a string to the entry.
```

<a id="sym-1730505"></a>

## boost::process::v1::basic_native_environment::entry_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 611 · prototype

```
entry & boost::process::v1::basic_native_environment::entry_type::operator =(const std::vector<string_type> & value)
```

Комментарий исходника

```
Assign a set of strings to the entry; they will be separated by ';' or ':'.
```

<a id="sym-1730506"></a>

## boost::process::v1::basic_native_environment::entry_type::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 613 · prototype

```
entry & boost::process::v1::basic_native_environment::entry_type::operator +=(const string_type & value)
```

Комментарий исходника

```
Append a string to the end of the entry, it will separated by ';' or ':'.
```

<a id="sym-1730507"></a>

## boost::this_process::get_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 672 · function

```
int boost::this_process::get_id()
```

AST · строки 672–672

```
672 Возвращает ::boost::process::v1::detail::api::get_id()
```

<a id="sym-1730508"></a>

## boost::this_process::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 674 · function

```
native_handle_type boost::this_process::native_handle()
```

AST · строки 674–674

```
674 Возвращает ::boost::process::v1::detail::api::native_handle()
```

<a id="sym-1730509"></a>

## boost::this_process::environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 677 · function

```
native_environment boost::this_process::environment()
```

AST · строки 677–677

```
677 Возвращает ::boost::process::v1:: native_environment()
```

<a id="sym-1730510"></a>

## boost::this_process::wenvironment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 680 · function

```
wnative_environment boost::this_process::wenvironment()
```

AST · строки 680–680

```
680 Возвращает ::boost::process::v1::wnative_environment()
```

<a id="sym-1730511"></a>

## boost::this_process::path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 682 · function

```
std::vector<boost::process::v1::filesystem::path> boost::this_process::path()
```

AST · строки 682–709

```
684 Ветка препроцессора — #if defined(BOOST_WINDOWS_API)
685   Объявляет — const ::boost::process::v1::wnative_environment ne{};
686   Операция — typedef typename ::boost::process::v1::wnative_environment::const_entry_type value_type;
687   Объявляет — static constexpr auto id = L"PATH";
688   Ветка препроцессора — #else
689     Объявляет — const ::boost::process::v1::native_environment ne{};
690     Операция — typedef typename ::boost::process::v1::native_environment::const_entry_type value_type;
691     Объявляет — static constexpr auto id = "PATH";
694 Объявляет — auto itr = std::find_if(ne.cbegin(), ne.cend(), [&](const value_type & e) {return id == ::boost::to_upper_copy(e.get_name(), ::boost::process::v1::detail::process_locale());});
698 Если (itr == ne.cend())
699   Возвращает {}
701 Объявляет — auto vec = itr->to_vector();
703 Объявляет — std::vector<boost::process::v1::filesystem::path> val;
704 Вызывает val.resize(vec.size())
706 Вызывает std::copy(vec.begin(), vec.end(), val.begin())
708 Возвращает val
```

<a id="sym-1730512"></a>

## boost::this_process::path::__anonc582af190202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/environment.hpp, строка 696 · function

```
boost::this_process::path::__anonc582af190202(const value_type & e)
```

Лямбда AST · строки 696–696

```
695 Захват лямбды — [&]
696 Возвращает id == ::boost::to_upper_copy(e.get_name(), ::boost::process::v1::detail::process_locale())
```

<a id="sym-1730513"></a>

## boost::process::v1::detail::throw_on_error_::throw_on_error_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/error.hpp, строка 62 · prototype

```
boost::process::v1::detail::throw_on_error_::throw_on_error_()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730514"></a>

## boost::process::v1::detail::throw_on_error_::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/error.hpp, строка 65 · function

```
void boost::process::v1::detail::throw_on_error_::on_error(Executor &,const std::error_code & ec) const
```

AST · строки 65–68

```
67 Выбрасывает исключение — throw process_error(ec, "process creation failed");
```

<a id="sym-1730515"></a>

## boost::process::v1::detail::throw_on_error_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/error.hpp, строка 70 · function

```
const throw_on_error_ & boost::process::v1::detail::throw_on_error_::operator ()() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 70–70

```
70 Возвращает *this
```

<a id="sym-1730516"></a>

## boost::process::v1::detail::ignore_error_::ignore_error_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/error.hpp, строка 75 · prototype

```
boost::process::v1::detail::ignore_error_::ignore_error_()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730517"></a>

## boost::process::v1::detail::set_on_error::set_on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/error.hpp, строка 80 · prototype

```
boost::process::v1::detail::set_on_error::set_on_error(const set_on_error &)
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730518"></a>

## boost::process::v1::detail::set_on_error::set_on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/error.hpp, строка 81 · function

```
boost::process::v1::detail::set_on_error::set_on_error(std::error_code & ec)
```

AST · строки 81–81

```
81 Инициализирует — : ec_(ec)
81 Пустое тело функции.
```

<a id="sym-1730519"></a>

## boost::process::v1::detail::set_on_error::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/error.hpp, строка 84 · function

```
void boost::process::v1::detail::set_on_error::on_error(Executor &,const std::error_code & ec) const
```

Выполняет присваивание ec_ из ec. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в ec_ значение ec
```

<a id="sym-1730520"></a>

## boost::process::v1::detail::error_::error_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/error.hpp, строка 95 · prototype

```
boost::process::v1::detail::error_::error_()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730521"></a>

## boost::process::v1::detail::error_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/error.hpp, строка 96 · function

```
set_on_error boost::process::v1::detail::error_::operator ()(std::error_code & ec) const
```

Возвращает результат set_on_error с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает set_on_error(ec)
```

<a id="sym-1730522"></a>

## boost::process::v1::detail::error_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/error.hpp, строка 97 · function

```
set_on_error boost::process::v1::detail::error_::operator =(std::error_code & ec) const
```

Возвращает результат set_on_error с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает set_on_error(ec)
```

<a id="sym-1730523"></a>

## boost::process::v1::detail::error_builder::get_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/error.hpp, строка 157 · function

```
set_on_error boost::process::v1::detail::error_builder::get_initializer()
```

Возвращает результат set_on_error с аргументами *err. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает set_on_error(*err)
```

<a id="sym-1730524"></a>

## boost::process::v1::detail::error_builder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/error.hpp, строка 158 · function

```
void boost::process::v1::detail::error_builder::operator ()(std::error_code & ec)
```

AST · строки 158–158

```
158 Записывает в err значение &ec
```

<a id="sym-1730525"></a>

## boost::process::v1::detail::exe_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/exe.hpp, строка 39 · function

```
exe_setter_<typename boost::process::v1::filesystem::path::value_type> boost::process::v1::detail::exe_::operator ()(const boost::process::v1::filesystem::path & pth) const
```

AST · строки 39–42

```
41 Возвращает exe_setter_<typename boost::process::v1::filesystem::path::value_type>(pth.native())
```

<a id="sym-1730526"></a>

## boost::process::v1::detail::exe_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/exe.hpp, строка 45 · function

```
exe_setter_<typename boost::process::v1::filesystem::path::value_type> boost::process::v1::detail::exe_::operator =(const boost::process::v1::filesystem::path & pth) const
```

AST · строки 45–48

```
47 Возвращает exe_setter_<typename boost::process::v1::filesystem::path::value_type>(pth.native())
```

<a id="sym-1730527"></a>

## boost::process::v1::detail::exe_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/exe.hpp, строка 52 · function

```
exe_setter_<Char> boost::process::v1::detail::exe_::operator ()(const Char * s) const
```

AST · строки 52–55

```
54 Возвращает exe_setter_<Char>(s)
```

<a id="sym-1730528"></a>

## boost::process::v1::detail::exe_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/exe.hpp, строка 57 · function

```
exe_setter_<Char> boost::process::v1::detail::exe_::operator =(const Char * s) const
```

AST · строки 57–60

```
59 Возвращает exe_setter_<Char>(s)
```

<a id="sym-1730529"></a>

## boost::process::v1::detail::exe_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/exe.hpp, строка 63 · function

```
exe_setter_<Char> boost::process::v1::detail::exe_::operator ()(const std::basic_string<Char> & s) const
```

AST · строки 63–66

```
65 Возвращает exe_setter_<Char>(s)
```

<a id="sym-1730530"></a>

## boost::process::v1::detail::exe_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/exe.hpp, строка 68 · function

```
exe_setter_<Char> boost::process::v1::detail::exe_::operator =(const std::basic_string<Char> & s) const
```

AST · строки 68–71

```
70 Возвращает exe_setter_<Char>(s)
```

<a id="sym-1730531"></a>

## boost::process::v1::detail::get_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 43 · prototype

```
asio::io_context & boost::process::v1::detail::get_io_context(const Tuple & tup)
```

[Разбор связанной реализации](symbols-1730.md#sym-1729345)

<a id="sym-1730532"></a>

## boost::process::v1::extend::get_last_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 95 · prototype

```
std::error_code boost::process::v1::extend::get_last_error()
```

Комментарий исходника

```
Helper function to get the last error code system-independent
```

<a id="sym-1730533"></a>

## boost::process::v1::extend::throw_last_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 100 · prototype

```
void boost::process::v1::extend::throw_last_error(const std::string & msg)
```

Комментарий исходника

```
Helper function to get and throw the last system error.
\throws boost::process::v1::process_error
\param msg A message to add to the error code.
```

<a id="sym-1730534"></a>

## boost::process::v1::extend::throw_last_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 102 · prototype

```
void boost::process::v1::extend::throw_last_error()
```

Комментарий исходника

```
\overload void throw_last_error(const std::string & msg)
```

<a id="sym-1730535"></a>

## boost::process::v1::extend::get_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 111 · prototype

```
asio::io_context & boost::process::v1::extend::get_io_context(const Sequence & seq)
```

Комментарий исходника

```
This function gets the io_context from the initializer sequence.

\attention Yields a compile-time error if no `io_context` is provided.
\param seq The Sequence of the initializer.
```

<a id="sym-1730536"></a>

## boost::process::v1::extend::handler::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 125 · function

```
void boost::process::v1::extend::handler::on_setup(Executor &) const
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1730537"></a>

## boost::process::v1::extend::handler::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 131 · function

```
void boost::process::v1::extend::handler::on_error(Executor &,const std::error_code &) const
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1730538"></a>

## boost::process::v1::extend::handler::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 137 · function

```
void boost::process::v1::extend::handler::on_success(Executor &) const
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-1730539"></a>

## boost::process::v1::extend::handler::on_fork_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 143 · function

```
void boost::process::v1::extend::handler::on_fork_error(Executor &,const std::error_code &) const
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1730540"></a>

## boost::process::v1::extend::handler::on_exec_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 151 · function

```
void boost::process::v1::extend::handler::on_exec_setup(Executor &) const
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-1730541"></a>

## boost::process::v1::extend::handler::on_exec_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 158 · function

```
void boost::process::v1::extend::handler::on_exec_error(Executor &,const std::error_code &) const
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1730542"></a>

## boost::process::v1::extend::posix_executor::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 259 · prototype

```
const std::error_code & boost::process::v1::extend::posix_executor::error() const
```

Комментарий исходника

```
This function returns a const reference to the error state of the executor.
```

<a id="sym-1730543"></a>

## boost::process::v1::extend::posix_executor::set_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 263 · prototype

```
void boost::process::v1::extend::posix_executor::set_error(const std::error_code & ec,const std::string & msg)
```

Комментарий исходника

```
This function can be used to report an error to the executor. This will be handled according to the configuration of the executor, i.e. it
might throw an exception. \note This is the required way to handle errors in initializers.
```

<a id="sym-1730544"></a>

## boost::process::v1::extend::posix_executor::set_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 265 · prototype

```
void boost::process::v1::extend::posix_executor::set_error(const std::error_code & ec,const char * msg)
```

Комментарий исходника

```
\overload void set_error(const std::error_code &ec, const std::string &msg);
```

<a id="sym-1730545"></a>

## boost::process::v1::extend::windows_executor::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 320 · prototype

```
const std::error_code & boost::process::v1::extend::windows_executor::error() const
```

Комментарий исходника

```
This function returns a const reference to the error state of the executor.
```

<a id="sym-1730546"></a>

## boost::process::v1::extend::windows_executor::set_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 324 · prototype

```
void boost::process::v1::extend::windows_executor::set_error(const std::error_code & ec,const std::string & msg)
```

Комментарий исходника

```
This function can be used to report an error to the executor. This will be handled according to the configuration of the executor, i.e. it
might throw an exception. \note This is the required way to handle errors in initializers.
```

<a id="sym-1730547"></a>

## boost::process::v1::extend::windows_executor::set_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 326 · prototype

```
void boost::process::v1::extend::windows_executor::set_error(const std::error_code & ec,const char * msg)
```

Комментарий исходника

```
\overload void set_error(const std::error_code &ec, const std::string &msg);
```

<a id="sym-1730548"></a>

## boost::process::v1::extend::windows_executor::set_startup_info_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/extend.hpp, строка 335 · prototype

```
void boost::process::v1::extend::windows_executor::set_startup_info_ex()
```

Комментарий исходника

```
This function switches the information, so that the extended structure is used. \note It's only defined with winapi-version equal or higher than 6.
```

<a id="sym-1730549"></a>

## boost::process::v1::group::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 69 · function

```
boost::process::v1::group::group(group_handle && ch)
```

AST · строки 69–69

```
69 Инициализирует — : _group_handle(std::move(ch))
69 Пустое тело функции.
```

<a id="sym-1730550"></a>

## boost::process::v1::group::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 71 · function

```
boost::process::v1::group::group(native_handle_t & handle)
```

AST · строки 71–71

```
71 Инициализирует — : _group_handle(handle)
71 Пустое тело функции.
```

<a id="sym-1730551"></a>

## boost::process::v1::group::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 72 · prototype

```
boost::process::v1::group::group(const group &)
```

Явное объявление · строки 72–72

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1730552"></a>

## boost::process::v1::group::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 74 · function

```
boost::process::v1::group::group(group && lhs)
```

AST · строки 74–79

```
75 Инициализирует — : _group_handle(std::move(lhs._group_handle)), _attached (lhs._attached)
78 Записывает в lhs._attached значение false
```

<a id="sym-1730553"></a>

## boost::process::v1::group::group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 81 · prototype

```
boost::process::v1::group::group()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730554"></a>

## boost::process::v1::group::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 82 · prototype

```
group & boost::process::v1::group::operator =(const group &)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1730555"></a>

## boost::process::v1::group::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 84 · function

```
group & boost::process::v1::group::operator =(group && lhs)
```

Границы Ctags · строки 84–90

```
86 Записывает в _group_handle значение std::move(lhs._group_handle)
87 Записывает в _attached значение lhs._attached
89 Возвращает *this
```

<a id="sym-1730556"></a>

## boost::process::v1::group::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 93 · function

```
void boost::process::v1::group::detach()
```

Выполняет присваивание _attached из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–93

```
93 Записывает в _attached значение false
```

<a id="sym-1730557"></a>

## boost::process::v1::group::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 96 · function

```
void boost::process::v1::group::join()
```

Передаёт управление wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 96–96

```
96 Вызывает wait()
```

<a id="sym-1730558"></a>

## boost::process::v1::group::joinable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 98 · function

```
bool boost::process::v1::group::joinable()
```

AST · строки 98–98

```
98 Возвращает _attached
```

<a id="sym-1730559"></a>

## boost::process::v1::group::~group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 105 · function

```
boost::process::v1::group::~group()
```

AST · строки 105–110

```
107 Объявляет — std::error_code ec;
108 Если ( _attached && valid())
109   Вызывает terminate(ec)
```

<a id="sym-1730560"></a>

## boost::process::v1::group::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 113 · function

```
native_handle_t boost::process::v1::group::native_handle() const
```

Возвращает результат _group_handle.handle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает _group_handle.handle()
```

<a id="sym-1730561"></a>

## boost::process::v1::group::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 116 · function

```
void boost::process::v1::group::wait()
```

Передаёт управление boost::process::v1::detail::api::wait с аргументами _group_handle. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает boost::process::v1::detail::api::wait(_group_handle)
```

<a id="sym-1730562"></a>

## boost::process::v1::group::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 121 · function

```
void boost::process::v1::group::wait(std::error_code & ec)
```

Передаёт управление boost::process::v1::detail::api::wait с аргументами _group_handle, ec. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает boost::process::v1::detail::api::wait(_group_handle, ec)
```

<a id="sym-1730563"></a>

## boost::process::v1::group::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 130 · function

```
BOOST_DEPRECATED ("wait_for is unreliable")bool boost::process::v1::group::wait_for(const std::chrono::duration<Rep,Period> & rel_time)
```

Возвращает результат boost::process::v1::detail::api::wait_for с аргументами _group_handle, rel_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает boost::process::v1::detail::api::wait_for(_group_handle, rel_time)
```

<a id="sym-1730564"></a>

## boost::process::v1::group::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 138 · function

```
BOOST_DEPRECATED ("wait_for is unreliable")bool boost::process::v1::group::wait_for(const std::chrono::duration<Rep,Period> & rel_time,std::error_code & ec)
```

Возвращает результат boost::process::v1::detail::api::wait_for с аргументами _group_handle, rel_time, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает boost::process::v1::detail::api::wait_for(_group_handle, rel_time, ec)
```

<a id="sym-1730565"></a>

## boost::process::v1::group::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 147 · function

```
BOOST_DEPRECATED ("wait_until is unreliable")bool boost::process::v1::group::wait_until(const std::chrono::time_point<Clock,Duration> & timeout_time)
```

Возвращает результат boost::process::v1::detail::api::wait_until с аргументами _group_handle, timeout_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает boost::process::v1::detail::api::wait_until(_group_handle, timeout_time)
```

<a id="sym-1730566"></a>

## boost::process::v1::group::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 154 · function

```
BOOST_DEPRECATED ("wait_until is unreliable")bool boost::process::v1::group::wait_until(const std::chrono::time_point<Clock,Duration> & timeout_time,std::error_code & ec)
```

Возвращает результат boost::process::v1::detail::api::wait_until с аргументами _group_handle, timeout_time, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает boost::process::v1::detail::api::wait_until(_group_handle, timeout_time, ec)
```

<a id="sym-1730567"></a>

## boost::process::v1::group::valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 160 · function

```
bool boost::process::v1::group::valid() const
```

Возвращает результат _group_handle.valid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает _group_handle.valid()
```

<a id="sym-1730568"></a>

## boost::process::v1::group::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 165 · function

```
boost::process::v1::group::operator bool() const
```

Возвращает результат valid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 165–165

```
165 Возвращает valid()
```

<a id="sym-1730569"></a>

## boost::process::v1::group::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 168 · function

```
void boost::process::v1::group::terminate()
```

AST · строки 168–171

```
170 Вызывает ::boost::process::v1::detail::api::terminate(_group_handle)
```

<a id="sym-1730570"></a>

## boost::process::v1::group::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 173 · function

```
void boost::process::v1::group::terminate(std::error_code & ec)
```

AST · строки 173–176

```
175 Вызывает ::boost::process::v1::detail::api::terminate(_group_handle, ec)
```

<a id="sym-1730571"></a>

## boost::process::v1::group::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 179 · function

```
void boost::process::v1::group::add(const child & c)
```

AST · строки 179–182

```
181 Вызывает _group_handle.add(c.native_handle())
```

<a id="sym-1730572"></a>

## boost::process::v1::group::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 184 · function

```
void boost::process::v1::group::add(const child & c,std::error_code & ec)
```

AST · строки 184–187

```
186 Вызывает _group_handle.add(c.native_handle(), ec)
```

<a id="sym-1730573"></a>

## boost::process::v1::group::has

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 190 · function

```
bool boost::process::v1::group::has(const child & c)
```

AST · строки 190–193

```
192 Возвращает _group_handle.has(c.native_handle())
```

<a id="sym-1730574"></a>

## boost::process::v1::group::has

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 195 · function

```
bool boost::process::v1::group::has(const child & c,std::error_code & ec)
```

AST · строки 195–199

```
197 Возвращает _group_handle.has(c.native_handle(), ec)
```

<a id="sym-1730575"></a>

## boost::process::v1::detail::group_builder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 212 · function

```
void boost::process::v1::detail::group_builder::operator ()(group & grp)
```

AST · строки 212–212

```
212 Записывает в this->group_p значение &grp
```

<a id="sym-1730576"></a>

## boost::process::v1::detail::group_builder::get_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/group.hpp, строка 215 · function

```
api::group_ref boost::process::v1::detail::group_builder::get_initializer()
```

AST · строки 215–215

```
215 Возвращает api::group_ref (group_p->_group_handle)
```

<a id="sym-1730577"></a>

## boost::this_process::get_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/handles.hpp, строка 45 · function

```
std::vector<native_handle_type> boost::this_process::get_handles()
```

AST · строки 45–48

```
47 Возвращает ::boost::process::v1::detail::api::get_handles()
```

<a id="sym-1730578"></a>

## boost::this_process::get_handles

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/handles.hpp, строка 52 · function

```
std::vector<native_handle_type> boost::this_process::get_handles(std::error_code & ec)
```

AST · строки 52–55

```
54 Возвращает ::boost::process::v1::detail::api::get_handles(ec)
```

<a id="sym-1730579"></a>

## boost::this_process::is_stream_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/handles.hpp, строка 62 · function

```
bool boost::this_process::is_stream_handle(native_handle_type handle)
```

AST · строки 62–65

```
64 Возвращает ::boost::process::v1::detail::api::is_stream_handle(handle)
```

<a id="sym-1730580"></a>

## boost::this_process::is_stream_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/handles.hpp, строка 69 · function

```
bool boost::this_process::is_stream_handle(native_handle_type handle,std::error_code & ec)
```

AST · строки 69–72

```
71 Возвращает ::boost::process::v1::detail::api::is_stream_handle(handle, ec)
```

<a id="sym-1730581"></a>

## boost::process::v1::detail::null_t::null_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 139 · prototype

```
boost::process::v1::detail::null_t::null_t()
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730582"></a>

## boost::process::v1::detail::std_in_::std_in_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 145 · prototype

```
boost::process::v1::detail::std_in_::std_in_()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730583"></a>

## boost::process::v1::detail::std_in_::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 147 · function

```
api::close_in boost::process::v1::detail::std_in_::close() const
```

Возвращает результат api::close_in без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–147

```
147 Возвращает api::close_in()
```

<a id="sym-1730584"></a>

## boost::process::v1::detail::std_in_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 148 · function

```
api::close_in boost::process::v1::detail::std_in_::operator =(const close_t &) const
```

Возвращает результат api::close_in без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–148

```
148 Возвращает api::close_in()
```

<a id="sym-1730585"></a>

## boost::process::v1::detail::std_in_::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 149 · function

```
api::close_in boost::process::v1::detail::std_in_::operator <(const close_t &) const
```

Возвращает результат api::close_in без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает api::close_in()
```

<a id="sym-1730586"></a>

## boost::process::v1::detail::std_in_::null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 151 · function

```
api::null_in boost::process::v1::detail::std_in_::null() const
```

Возвращает результат api::null_in без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает api::null_in()
```

<a id="sym-1730587"></a>

## boost::process::v1::detail::std_in_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 152 · function

```
api::null_in boost::process::v1::detail::std_in_::operator =(const null_t &) const
```

Возвращает результат api::null_in без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает api::null_in()
```

<a id="sym-1730588"></a>

## boost::process::v1::detail::std_in_::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 153 · function

```
api::null_in boost::process::v1::detail::std_in_::operator <(const null_t &) const
```

Возвращает результат api::null_in без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает api::null_in()
```

<a id="sym-1730589"></a>

## boost::process::v1::detail::std_in_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 155 · function

```
api::file_in boost::process::v1::detail::std_in_::operator =(const boost::process::v1::filesystem::path & p) const
```

AST · строки 155–155

```
155 Возвращает p
```

<a id="sym-1730590"></a>

## boost::process::v1::detail::std_in_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 156 · function

```
api::file_in boost::process::v1::detail::std_in_::operator =(const std::string & p) const
```

AST · строки 156–156

```
156 Возвращает p
```

<a id="sym-1730591"></a>

## boost::process::v1::detail::std_in_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 157 · function

```
api::file_in boost::process::v1::detail::std_in_::operator =(const std::wstring & p) const
```

AST · строки 157–157

```
157 Возвращает p
```

<a id="sym-1730592"></a>

## boost::process::v1::detail::std_in_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 158 · function

```
api::file_in boost::process::v1::detail::std_in_::operator =(const char * p) const
```

AST · строки 158–158

```
158 Возвращает p
```

<a id="sym-1730593"></a>

## boost::process::v1::detail::std_in_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 159 · function

```
api::file_in boost::process::v1::detail::std_in_::operator =(const wchar_t * p) const
```

AST · строки 159–159

```
159 Возвращает p
```

<a id="sym-1730594"></a>

## boost::process::v1::detail::std_in_::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 161 · function

```
api::file_in boost::process::v1::detail::std_in_::operator <(const boost::process::v1::filesystem::path & p) const
```

AST · строки 161–161

```
161 Возвращает p
```

<a id="sym-1730595"></a>

## boost::process::v1::detail::std_in_::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 162 · function

```
api::file_in boost::process::v1::detail::std_in_::operator <(const std::string & p) const
```

AST · строки 162–162

```
162 Возвращает p
```

<a id="sym-1730596"></a>

## boost::process::v1::detail::std_in_::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 163 · function

```
api::file_in boost::process::v1::detail::std_in_::operator <(const std::wstring & p) const
```

AST · строки 163–163

```
163 Возвращает p
```

<a id="sym-1730597"></a>

## boost::process::v1::detail::std_in_::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 164 · function

```
api::file_in boost::process::v1::detail::std_in_::operator <(const char * p) const
```

AST · строки 164–164

```
164 Возвращает p
```

<a id="sym-1730598"></a>

## boost::process::v1::detail::std_in_::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 165 · function

```
api::file_in boost::process::v1::detail::std_in_::operator <(const wchar_t * p) const
```

AST · строки 165–165

```
165 Возвращает p
```

<a id="sym-1730599"></a>

## boost::process::v1::detail::std_in_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 167 · function

```
api::file_in boost::process::v1::detail::std_in_::operator =(FILE * f) const
```

AST · строки 167–167

```
167 Возвращает f
```

<a id="sym-1730600"></a>

## boost::process::v1::detail::std_in_::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 168 · function

```
api::file_in boost::process::v1::detail::std_in_::operator <(FILE * f) const
```

AST · строки 168–168

```
168 Возвращает f
```

<a id="sym-1730601"></a>

## boost::process::v1::detail::std_in_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 170 · function

```
api::pipe_in boost::process::v1::detail::std_in_::operator =(basic_pipe<Char,Traits> & p) const
```

AST · строки 170–170

```
170 Возвращает p
```

<a id="sym-1730602"></a>

## boost::process::v1::detail::std_in_::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 171 · function

```
api::pipe_in boost::process::v1::detail::std_in_::operator <(basic_pipe<Char,Traits> & p) const
```

AST · строки 171–171

```
171 Возвращает p
```

<a id="sym-1730603"></a>

## boost::process::v1::detail::std_in_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 172 · function

```
api::pipe_in boost::process::v1::detail::std_in_::operator =(basic_opstream<Char,Traits> & p) const
```

Возвращает результат p.pipe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает p.pipe()
```

<a id="sym-1730604"></a>

## boost::process::v1::detail::std_in_::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 173 · function

```
api::pipe_in boost::process::v1::detail::std_in_::operator <(basic_opstream<Char,Traits> & p) const
```

Возвращает результат p.pipe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–173

```
173 Возвращает p.pipe()
```

<a id="sym-1730605"></a>

## boost::process::v1::detail::std_in_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 174 · function

```
api::pipe_in boost::process::v1::detail::std_in_::operator =(basic_pstream<Char,Traits> & p) const
```

Возвращает результат p.pipe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает p.pipe()
```

<a id="sym-1730606"></a>

## boost::process::v1::detail::std_in_::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 175 · function

```
api::pipe_in boost::process::v1::detail::std_in_::operator <(basic_pstream<Char,Traits> & p) const
```

Возвращает результат p.pipe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает p.pipe()
```

<a id="sym-1730607"></a>

## boost::process::v1::detail::std_in_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 177 · function

```
api::async_pipe_in boost::process::v1::detail::std_in_::operator =(async_pipe & p) const
```

AST · строки 177–177

```
177 Возвращает p
```

<a id="sym-1730608"></a>

## boost::process::v1::detail::std_in_::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 178 · function

```
api::async_pipe_in boost::process::v1::detail::std_in_::operator <(async_pipe & p) const
```

AST · строки 178–178

```
178 Возвращает p
```

<a id="sym-1730609"></a>

## boost::process::v1::detail::std_in_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 183 · function

```
api::async_in_buffer<const T> boost::process::v1::detail::std_in_::operator =(const T & buf) const
```

AST · строки 183–183

```
183 Возвращает buf
```

<a id="sym-1730610"></a>

## boost::process::v1::detail::std_in_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 185 · function

```
api::async_in_buffer<T> boost::process::v1::detail::std_in_::operator =(T & buf) const
```

AST · строки 185–185

```
185 Возвращает buf
```

<a id="sym-1730611"></a>

## boost::process::v1::detail::std_in_::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 190 · function

```
api::async_in_buffer<const T> boost::process::v1::detail::std_in_::operator <(const T & buf) const
```

AST · строки 190–190

```
190 Возвращает buf
```

<a id="sym-1730612"></a>

## boost::process::v1::detail::std_in_::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 192 · function

```
api::async_in_buffer<T> boost::process::v1::detail::std_in_::operator <(T & buf) const
```

AST · строки 192–192

```
192 Возвращает buf
```

<a id="sym-1730613"></a>

## boost::process::v1::detail::std_out_::std_out_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 202 · prototype

```
boost::process::v1::detail::std_out_::std_out_()
```

Явное объявление · строки 202–202

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730614"></a>

## boost::process::v1::detail::std_out_::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 204 · function

```
api::close_out<p1,p2> boost::process::v1::detail::std_out_::close() const
```

AST · строки 204–204

```
204 Возвращает api::close_out<p1,p2>()
```

<a id="sym-1730615"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 205 · function

```
api::close_out<p1,p2> boost::process::v1::detail::std_out_::operator =(const close_t &) const
```

AST · строки 205–205

```
205 Возвращает api::close_out<p1,p2>()
```

<a id="sym-1730616"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 206 · function

```
api::close_out<p1,p2> boost::process::v1::detail::std_out_::operator >(const close_t &) const
```

AST · строки 206–206

```
206 Возвращает api::close_out<p1,p2>()
```

<a id="sym-1730617"></a>

## boost::process::v1::detail::std_out_::null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 208 · function

```
api::null_out<p1,p2> boost::process::v1::detail::std_out_::null() const
```

AST · строки 208–208

```
208 Возвращает api::null_out<p1,p2>()
```

<a id="sym-1730618"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 209 · function

```
api::null_out<p1,p2> boost::process::v1::detail::std_out_::operator =(const null_t &) const
```

AST · строки 209–209

```
209 Возвращает api::null_out<p1,p2>()
```

<a id="sym-1730619"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 210 · function

```
api::null_out<p1,p2> boost::process::v1::detail::std_out_::operator >(const null_t &) const
```

AST · строки 210–210

```
210 Возвращает api::null_out<p1,p2>()
```

<a id="sym-1730620"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 212 · function

```
api::file_out<p1,p2> boost::process::v1::detail::std_out_::operator =(const boost::process::v1::filesystem::path & p) const
```

AST · строки 212–212

```
212 Возвращает api::file_out<p1,p2>(p)
```

<a id="sym-1730621"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 213 · function

```
api::file_out<p1,p2> boost::process::v1::detail::std_out_::operator =(const std::string & p) const
```

AST · строки 213–213

```
213 Возвращает api::file_out<p1,p2>(p)
```

<a id="sym-1730622"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 214 · function

```
api::file_out<p1,p2> boost::process::v1::detail::std_out_::operator =(const std::wstring & p) const
```

AST · строки 214–214

```
214 Возвращает api::file_out<p1,p2>(p)
```

<a id="sym-1730623"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 215 · function

```
api::file_out<p1,p2> boost::process::v1::detail::std_out_::operator =(const char * p) const
```

AST · строки 215–215

```
215 Возвращает api::file_out<p1,p2>(p)
```

<a id="sym-1730624"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 216 · function

```
api::file_out<p1,p2> boost::process::v1::detail::std_out_::operator =(const wchar_t * p) const
```

AST · строки 216–216

```
216 Возвращает api::file_out<p1,p2>(p)
```

<a id="sym-1730625"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 218 · function

```
api::file_out<p1,p2> boost::process::v1::detail::std_out_::operator >(const boost::process::v1::filesystem::path & p) const
```

AST · строки 218–218

```
218 Возвращает api::file_out<p1,p2>(p)
```

<a id="sym-1730626"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 219 · function

```
api::file_out<p1,p2> boost::process::v1::detail::std_out_::operator >(const std::string & p) const
```

AST · строки 219–219

```
219 Возвращает api::file_out<p1,p2>(p)
```

<a id="sym-1730627"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 220 · function

```
api::file_out<p1,p2> boost::process::v1::detail::std_out_::operator >(const std::wstring & p) const
```

AST · строки 220–220

```
220 Возвращает api::file_out<p1,p2>(p)
```

<a id="sym-1730628"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 221 · function

```
api::file_out<p1,p2> boost::process::v1::detail::std_out_::operator >(const char * p) const
```

AST · строки 221–221

```
221 Возвращает api::file_out<p1,p2>(p)
```

<a id="sym-1730629"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 222 · function

```
api::file_out<p1,p2> boost::process::v1::detail::std_out_::operator >(const wchar_t * p) const
```

AST · строки 222–222

```
222 Возвращает api::file_out<p1,p2>(p)
```

<a id="sym-1730630"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 224 · function

```
api::file_out<p1,p2> boost::process::v1::detail::std_out_::operator =(FILE * f) const
```

AST · строки 224–224

```
224 Возвращает f
```

<a id="sym-1730631"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 225 · function

```
api::file_out<p1,p2> boost::process::v1::detail::std_out_::operator >(FILE * f) const
```

AST · строки 225–225

```
225 Возвращает f
```

<a id="sym-1730632"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 227 · function

```
api::pipe_out<p1,p2> boost::process::v1::detail::std_out_::operator =(basic_pipe<Char,Traits> & p) const
```

AST · строки 227–227

```
227 Возвращает p
```

<a id="sym-1730633"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 228 · function

```
api::pipe_out<p1,p2> boost::process::v1::detail::std_out_::operator >(basic_pipe<Char,Traits> & p) const
```

AST · строки 228–228

```
228 Возвращает p
```

<a id="sym-1730634"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 229 · function

```
api::pipe_out<p1,p2> boost::process::v1::detail::std_out_::operator =(basic_ipstream<Char,Traits> & p) const
```

Возвращает результат p.pipe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает p.pipe()
```

<a id="sym-1730635"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 230 · function

```
api::pipe_out<p1,p2> boost::process::v1::detail::std_out_::operator >(basic_ipstream<Char,Traits> & p) const
```

Возвращает результат p.pipe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает p.pipe()
```

<a id="sym-1730636"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 231 · function

```
api::pipe_out<p1,p2> boost::process::v1::detail::std_out_::operator =(basic_pstream<Char,Traits> & p) const
```

Возвращает результат p.pipe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает p.pipe()
```

<a id="sym-1730637"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 232 · function

```
api::pipe_out<p1,p2> boost::process::v1::detail::std_out_::operator >(basic_pstream<Char,Traits> & p) const
```

Возвращает результат p.pipe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает p.pipe()
```

<a id="sym-1730638"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 234 · function

```
api::async_pipe_out<p1,p2> boost::process::v1::detail::std_out_::operator =(async_pipe & p) const
```

AST · строки 234–234

```
234 Возвращает p
```

<a id="sym-1730639"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 235 · function

```
api::async_pipe_out<p1,p2> boost::process::v1::detail::std_out_::operator >(async_pipe & p) const
```

AST · строки 235–235

```
235 Возвращает p
```

<a id="sym-1730640"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 237 · function

```
api::async_out_buffer<p1,p2,const asio::mutable_buffer> boost::process::v1::detail::std_out_::operator =(const asio::mutable_buffer & buf) const
```

AST · строки 237–237

```
237 Возвращает buf
```

<a id="sym-1730641"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 238 · function

```
api::async_out_buffer<p1,p2,const asio::mutable_buffers_1> boost::process::v1::detail::std_out_::operator =(const asio::mutable_buffers_1 & buf) const
```

AST · строки 238–238

```
238 Возвращает buf
```

<a id="sym-1730642"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 239 · function

```
api::async_out_buffer<p1,p2,asio::streambuf> boost::process::v1::detail::std_out_::operator =(asio::streambuf & os) const
```

AST · строки 239–239

```
239 Возвращает os
```

<a id="sym-1730643"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 241 · function

```
api::async_out_buffer<p1,p2,const asio::mutable_buffer> boost::process::v1::detail::std_out_::operator >(const asio::mutable_buffer & buf) const
```

AST · строки 241–241

```
241 Возвращает buf
```

<a id="sym-1730644"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 242 · function

```
api::async_out_buffer<p1,p2,const asio::mutable_buffers_1> boost::process::v1::detail::std_out_::operator >(const asio::mutable_buffers_1 & buf) const
```

AST · строки 242–242

```
242 Возвращает buf
```

<a id="sym-1730645"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 243 · function

```
api::async_out_buffer<p1,p2,asio::streambuf> boost::process::v1::detail::std_out_::operator >(asio::streambuf & os) const
```

AST · строки 243–243

```
243 Возвращает os
```

<a id="sym-1730646"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 245 · function

```
api::async_out_future<p1,p2,std::string> boost::process::v1::detail::std_out_::operator =(std::future<std::string> & fut) const
```

AST · строки 245–245

```
245 Возвращает fut
```

<a id="sym-1730647"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 246 · function

```
api::async_out_future<p1,p2,std::string> boost::process::v1::detail::std_out_::operator >(std::future<std::string> & fut) const
```

AST · строки 246–246

```
246 Возвращает fut
```

<a id="sym-1730648"></a>

## boost::process::v1::detail::std_out_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 247 · function

```
api::async_out_future<p1,p2,std::vector<char>> boost::process::v1::detail::std_out_::operator =(std::future<std::vector<char>> & fut) const
```

AST · строки 247–247

```
247 Возвращает fut
```

<a id="sym-1730649"></a>

## boost::process::v1::detail::std_out_::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 248 · function

```
api::async_out_future<p1,p2,std::vector<char>> boost::process::v1::detail::std_out_::operator >(std::future<std::vector<char>> & fut) const
```

AST · строки 248–248

```
248 Возвращает fut
```

<a id="sym-1730650"></a>

## boost::process::v1::detail::std_out_::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 254 · function

```
std_out_<1,2> boost::process::v1::detail::std_out_::operator &(const std_out_<pin> &) const
```

AST · строки 254–257

```
256 Возвращает std_out_<1, 2> ()
```

<a id="sym-1730651"></a>

## boost::process::v1::detail::close_t::close_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 263 · prototype

```
boost::process::v1::detail::close_t::close_t()
```

Явное объявление · строки 263–263

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730652"></a>

## boost::process::v1::detail::close_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/io.hpp, строка 265 · function

```
api::close_out<T,U> boost::process::v1::detail::close_t::operator ()(std_out_<T,U>)
```

AST · строки 265–265

```
265 Возвращает api::close_out<T,U>()
```

<a id="sym-1730653"></a>

## boost::process::v1::detail::codecvt_category_t::codecvt_category_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/locale.hpp, строка 33 · prototype

```
boost::process::v1::detail::codecvt_category_t::codecvt_category_t()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730654"></a>

## boost::process::v1::detail::codecvt_category_t::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/locale.hpp, строка 34 · function

```
const char * boost::process::v1::detail::codecvt_category_t::name() const
```

AST · строки 34–34

```
34 Возвращает "codecvt"
```

<a id="sym-1730655"></a>

## boost::process::v1::detail::codecvt_category_t::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/locale.hpp, строка 35 · function

```
std::string boost::process::v1::detail::codecvt_category_t::message(int ev) const
```

AST · строки 35–56

```
37 Объявляет — std::string str;
38 Выбор ветви — switch (ev)
40   Ветка std::codecvt_base::ok
41     Записывает в str значение "ok"
42     Выходит из ближайшего цикла или switch — break;
43   Ветка std::codecvt_base::partial
44     Записывает в str значение "partial"
45     Выходит из ближайшего цикла или switch — break;
46   Ветка std::codecvt_base::error
47     Записывает в str значение "error"
48     Выходит из ближайшего цикла или switch — break;
49   Ветка std::codecvt_base::noconv
50     Записывает в str значение "noconv"
51     Выходит из ближайшего цикла или switch — break;
52   Ветка default
53     Записывает в str значение "unknown error"
55 Возвращает str
```

<a id="sym-1730656"></a>

## boost::process::v1::codecvt_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/locale.hpp, строка 62 · function

```
const std::error_category & boost::process::v1::codecvt_category()
```

Границы Ctags · строки 62–66

```
64 Объявляет — static const ::boost::process::v1::detail::codecvt_category_t cat;
65 Возвращает cat
```

<a id="sym-1730657"></a>

## boost::process::v1::detail::default_locale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/locale.hpp, строка 71 · function

```
std::locale boost::process::v1::detail::default_locale()
```

AST · строки 71–84

```
73 Ветка препроцессора — # if defined(BOOST_WINDOWS_API)
74   Объявляет — std::locale global_loc = std::locale();
75   Возвращает std::locale(global_loc, new boost::process::v1::detail::windows::windows_file_codecvt)
76   Ветка препроцессора — # elif defined(macintosh) || defined(__APPLE__) || defined(__APPLE_CC__) \
78     Объявляет — std::locale global_loc = std::locale();
79     Возвращает std::locale(global_loc, new std::codecvt_utf8<wchar_t>)
80     Ветка препроцессора — # else // Other POSIX
82       Возвращает std::locale()
```

<a id="sym-1730658"></a>

## boost::process::v1::detail::process_locale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/locale.hpp, строка 86 · function

```
std::locale & boost::process::v1::detail::process_locale()
```

Границы Ctags · строки 86–90

```
88 Объявляет — static std::locale loc(default_locale());
89 Возвращает loc
```

<a id="sym-1730659"></a>

## boost::process::v1::codecvt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/locale.hpp, строка 98 · function

```
const codecvt_type & boost::process::v1::codecvt()
```

Границы Ctags · строки 98–102

```
100 Возвращает std::use_facet<std::codecvt<wchar_t, char, std::mbstate_t>>( detail::process_locale())
```

<a id="sym-1730660"></a>

## boost::process::v1::imbue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/locale.hpp, строка 105 · function

```
std::locale boost::process::v1::imbue(const std::locale & loc)
```

AST · строки 105–110

```
107 Объявляет — std::locale temp(detail::process_locale());
108 Записывает в detail::process_locale() значение loc
109 Возвращает temp
```

<a id="sym-1730661"></a>

## boost::process::v1::detail::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/locale.hpp, строка 116 · function

```
std::size_t boost::process::v1::detail::convert(const char * from,const char * from_end,wchar_t * to,wchar_t * to_end,const::boost::process::v1::codecvt_type & cvt=::boost::process::v1::codecvt ())
```

AST · строки 116–136

```
122 Объявляет — std::mbstate_t state = std::mbstate_t();
123 Объявляет — const char* from_next;
124 Объявляет — wchar_t* to_next;
126 Объявляет — auto res = cvt.in(state, from, from_end, from_next, to, to_end, to_next);
129 Если (res != std::codecvt_base::ok)
130   Выбрасывает исключение — throw process_error(res, ::boost::process::v1::codecvt_category(), "boost::process codecvt to wchar_t");
134 Возвращает to_next - to
```

<a id="sym-1730662"></a>

## boost::process::v1::detail::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/locale.hpp, строка 138 · function

```
std::size_t boost::process::v1::detail::convert(const wchar_t * from,const wchar_t * from_end,char * to,char * to_end,const::boost::process::v1::codecvt_type & cvt=::boost::process::v1::codecvt ())
```

AST · строки 138–156

```
144 Объявляет — std::mbstate_t state = std::mbstate_t();
145 Объявляет — const wchar_t* from_next;
146 Объявляет — char* to_next;
148 Объявляет — std::codecvt_base::result res;
150 Если ((res=cvt.out(state, from, from_end, from_next, to, to_end, to_next)) != std::codecvt_base::ok)
152   Выбрасывает исключение — throw process_error(res, ::boost::process::v1::codecvt_category(), "boost::process codecvt to char");
155 Возвращает to_next - to
```

<a id="sym-1730663"></a>

## boost::process::v1::detail::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/locale.hpp, строка 158 · function

```
std::wstring boost::process::v1::detail::convert(const std::string & st,const::boost::process::v1::codecvt_type & cvt=::boost::process::v1::codecvt ())
```

AST · строки 158–168

```
162 Объявляет — std::wstring out(st.size() + 10, ' ');
163 Объявляет — auto sz = convert(st.c_str(), st.c_str() + st.size(), &out.front(), &out.back(), cvt);
166 Вызывает out.resize(sz)
167 Возвращает out
```

<a id="sym-1730664"></a>

## boost::process::v1::detail::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/locale.hpp, строка 170 · function

```
std::string boost::process::v1::detail::convert(const std::wstring & st,const::boost::process::v1::codecvt_type & cvt=::boost::process::v1::codecvt ())
```

AST · строки 170–180

```
174 Объявляет — std::string out(st.size() * 2, ' ');
175 Объявляет — auto sz = convert(st.c_str(), st.c_str() + st.size(), &out.front(), &out.back(), cvt);
178 Вызывает out.resize(sz)
179 Возвращает out
```

<a id="sym-1730665"></a>

## boost::process::v1::detail::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/locale.hpp, строка 182 · function

```
std::vector<wchar_t> boost::process::v1::detail::convert(const std::vector<char> & st,const::boost::process::v1::codecvt_type & cvt=::boost::process::v1::codecvt ())
```

AST · строки 182–192

```
186 Объявляет — std::vector<wchar_t> out(st.size() + 10);
187 Объявляет — auto sz = convert(st.data(), st.data() + st.size(), &out.front(), &out.back(), cvt);
190 Вызывает out.resize(sz)
191 Возвращает out
```

<a id="sym-1730666"></a>

## boost::process::v1::detail::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/locale.hpp, строка 194 · function

```
std::vector<char> boost::process::v1::detail::convert(const std::vector<wchar_t> & st,const::boost::process::v1::codecvt_type & cvt=::boost::process::v1::codecvt ())
```

AST · строки 194–204

```
198 Объявляет — std::vector<char> out(st.size() * 2);
199 Объявляет — auto sz = convert(st.data(), st.data() + st.size(), &out.front(), &out.back(), cvt);
202 Вызывает out.resize(sz)
203 Возвращает out
```

<a id="sym-1730667"></a>

## boost::process::v1::detail::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/locale.hpp, строка 207 · function

```
std::wstring boost::process::v1::detail::convert(const char * begin,const char * end,const::boost::process::v1::codecvt_type & cvt=::boost::process::v1::codecvt ())
```

AST · строки 207–218

```
211 Объявляет — auto size = end-begin;
212 Объявляет — std::wstring out(size + 10, ' ');
213 Объявляет — using namespace std;
214 Объявляет — auto sz = convert(begin, end, &out.front(), &out.back(), cvt);
216 Вызывает out.resize(sz)
217 Возвращает out
```

<a id="sym-1730668"></a>

## boost::process::v1::detail::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/locale.hpp, строка 220 · function

```
std::string boost::process::v1::detail::convert(const wchar_t * begin,const wchar_t * end,const::boost::process::v1::codecvt_type & cvt=::boost::process::v1::codecvt ())
```

AST · строки 220–232

```
224 Объявляет — auto size = end-begin;
226 Объявляет — std::string out(size * 2, ' ');
227 Объявляет — auto sz = convert(begin, end , &out.front(), &out.back(), cvt);
230 Вызывает out.resize(sz)
231 Возвращает out
```

<a id="sym-1730669"></a>

## boost::process::v1::basic_pipe::basic_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 47 · prototype

```
boost::process::v1::basic_pipe::basic_pipe()
```

Комментарий исходника

```
Default construct the pipe. Will be opened.
```

<a id="sym-1730670"></a>

## boost::process::v1::basic_pipe::basic_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 50 · prototype

```
boost::process::v1::basic_pipe::basic_pipe(const std::string & name)
```

Комментарий исходника

```
Construct a named pipe.
```

<a id="sym-1730671"></a>

## boost::process::v1::basic_pipe::basic_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 54 · prototype

```
boost::process::v1::basic_pipe::basic_pipe(const basic_pipe & p)
```

Комментарий исходника

```
Copy construct the pipe.
 \note Duplicated the handles.
```

<a id="sym-1730672"></a>

## boost::process::v1::basic_pipe::basic_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 56 · prototype

```
boost::process::v1::basic_pipe::basic_pipe(basic_pipe && lhs)
```

Комментарий исходника

```
Move construct the pipe.
```

<a id="sym-1730673"></a>

## boost::process::v1::basic_pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 60 · prototype

```
basic_pipe & boost::process::v1::basic_pipe::operator =(const basic_pipe & p)
```

Комментарий исходника

```
Copy assign the pipe.
 \note Duplicated the handles.
```

<a id="sym-1730674"></a>

## boost::process::v1::basic_pipe::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 62 · prototype

```
basic_pipe & boost::process::v1::basic_pipe::operator =(basic_pipe && lhs)
```

Комментарий исходника

```
Move assign the pipe.
```

<a id="sym-1730675"></a>

## boost::process::v1::basic_pipe::~basic_pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 64 · prototype

```
boost::process::v1::basic_pipe::~basic_pipe()
```

Комментарий исходника

```
Destructor closes the handles.
```

<a id="sym-1730676"></a>

## boost::process::v1::basic_pipe::native_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 66 · prototype

```
native_handle boost::process::v1::basic_pipe::native_source() const
```

Комментарий исходника

```
Get the native handle of the source.
```

<a id="sym-1730677"></a>

## boost::process::v1::basic_pipe::native_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 68 · prototype

```
native_handle boost::process::v1::basic_pipe::native_sink() const
```

Комментарий исходника

```
Get the native handle of the sink.
```

<a id="sym-1730678"></a>

## boost::process::v1::basic_pipe::assign_source

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 71 · prototype

```
void boost::process::v1::basic_pipe::assign_source(native_handle h)
```

Комментарий исходника

```
Assign a new value to the source
```

<a id="sym-1730679"></a>

## boost::process::v1::basic_pipe::assign_sink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 73 · prototype

```
void boost::process::v1::basic_pipe::assign_sink(native_handle h)
```

Комментарий исходника

```
Assign a new value to the sink
```

<a id="sym-1730680"></a>

## boost::process::v1::basic_pipe::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 77 · prototype

```
int_type boost::process::v1::basic_pipe::write(const char_type * data,int_type count)
```

Комментарий исходника

```
Write data to the pipe.
```

<a id="sym-1730681"></a>

## boost::process::v1::basic_pipe::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 79 · prototype

```
int_type boost::process::v1::basic_pipe::read(char_type * data,int_type count)
```

Комментарий исходника

```
Read data from the pipe.
```

<a id="sym-1730682"></a>

## boost::process::v1::basic_pipe::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 81 · prototype

```
bool boost::process::v1::basic_pipe::is_open()
```

Комментарий исходника

```
Check if the pipe is open.
```

<a id="sym-1730683"></a>

## boost::process::v1::basic_pipe::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 83 · prototype

```
void boost::process::v1::basic_pipe::close()
```

Комментарий исходника

```
Close the pipe
```

<a id="sym-1730684"></a>

## boost::process::v1::basic_pipebuf::basic_pipebuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 113 · function

```
boost::process::v1::basic_pipebuf::basic_pipebuf()
```

AST · строки 113–117

```
113 Инициализирует — : _write(default_buffer_size), _read(default_buffer_size)
115 Вызывает this->setg(_read.data(), _read.data()+ 128, _read.data() + 128)
116 Вызывает this->setp(_write.data(), _write.data() + _write.size())
```

<a id="sym-1730685"></a>

## boost::process::v1::basic_pipebuf::basic_pipebuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 119 · prototype

```
boost::process::v1::basic_pipebuf::basic_pipebuf(const basic_pipebuf &)
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730686"></a>

## boost::process::v1::basic_pipebuf::basic_pipebuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 121 · prototype

```
boost::process::v1::basic_pipebuf::basic_pipebuf(basic_pipebuf &&)
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730687"></a>

## boost::process::v1::basic_pipebuf::~basic_pipebuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 124 · function

```
boost::process::v1::basic_pipebuf::~basic_pipebuf()
```

AST · строки 124–134

```
126 Защищённый блок — try
128   Если (basic_pipebuf::is_open())
129     Вызывает basic_pipebuf::overflow(Traits::eof())
131   Обработчик исключения — catch (process_error & )
```

<a id="sym-1730688"></a>

## boost::process::v1::basic_pipebuf::basic_pipebuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 137 · function

```
boost::process::v1::basic_pipebuf::basic_pipebuf(pipe_type && p)
```

AST · строки 137–143

```
137 Инициализирует — : _pipe(std::move(p)), _write(default_buffer_size), _read(default_buffer_size)
141 Вызывает this->setg(_read.data(), _read.data()+ 128, _read.data() + 128)
142 Вызывает this->setp(_write.data(), _write.data() + _write.size())
```

<a id="sym-1730689"></a>

## boost::process::v1::basic_pipebuf::basic_pipebuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 145 · function

```
boost::process::v1::basic_pipebuf::basic_pipebuf(const pipe_type & p)
```

AST · строки 145–151

```
145 Инициализирует — : _pipe(p), _write(default_buffer_size), _read(default_buffer_size)
149 Вызывает this->setg(_read.data(), _read.data()+ 128, _read.data() + 128)
150 Вызывает this->setp(_write.data(), _write.data() + _write.size())
```

<a id="sym-1730690"></a>

## boost::process::v1::basic_pipebuf::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 153 · prototype

```
basic_pipebuf & boost::process::v1::basic_pipebuf::operator =(const basic_pipebuf &)
```

Явное объявление · строки 153–153

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1730691"></a>

## boost::process::v1::basic_pipebuf::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 155 · prototype

```
basic_pipebuf & boost::process::v1::basic_pipebuf::operator =(basic_pipebuf &&)
```

Явное объявление · строки 155–155

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1730692"></a>

## boost::process::v1::basic_pipebuf::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 157 · function

```
basic_pipebuf & boost::process::v1::basic_pipebuf::operator =(pipe_type && p)
```

Границы Ctags · строки 157–161

```
159 Записывает в _pipe значение std::move(p)
160 Возвращает *this
```

<a id="sym-1730693"></a>

## boost::process::v1::basic_pipebuf::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 163 · function

```
basic_pipebuf & boost::process::v1::basic_pipebuf::operator =(const pipe_type & p)
```

Границы Ctags · строки 163–167

```
165 Записывает в _pipe значение p
166 Возвращает *this
```

<a id="sym-1730694"></a>

## boost::process::v1::basic_pipebuf::overflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 169 · function

```
int_type boost::process::v1::basic_pipebuf::overflow(int_type ch=traits_type::eof ())
```

AST · строки 169–195

```
171 Если (_pipe.is_open() && (ch != traits_type::eof()))
173   Если (this->pptr() == this->epptr())
175     Объявляет — bool wr = this->_write_impl();
176     Если (wr)
178       Записывает в *this->pptr() значение ch
179       Вызывает this->pbump(1)
180       Возвращает ch
183   Иначе
185     Записывает в *this->pptr() значение ch
186     Вызывает this->pbump(1)
187     Если (this->_write_impl())
188       Возвращает ch
191 Иначе
191   Если (ch == traits_type::eof())
192     Вызывает this->sync()
194 Возвращает traits_type::eof()
```

<a id="sym-1730695"></a>

## boost::process::v1::basic_pipebuf::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 197 · function

```
int boost::process::v1::basic_pipebuf::sync()
```

AST · строки 197–197

```
197 Возвращает this->_write_impl() ? 0 : -1
```

<a id="sym-1730696"></a>

## boost::process::v1::basic_pipebuf::underflow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 200 · function

```
int_type boost::process::v1::basic_pipebuf::underflow()
```

AST · строки 200–220

```
202 Если (!_pipe.is_open())
203   Возвращает traits_type::eof()
205 Если (this->egptr() == &_read.back())
206   Вызывает this->setg(_read.data(), _read.data()+ 10, _read.data() + 10)
209 Объявляет — auto len = &_read.back() - this->egptr() ;
210 Объявляет — auto res = _pipe.read( this->egptr(), static_cast<typename pipe_type::int_type>(len));
213 Если (res == 0)
214   Возвращает traits_type::eof()
216 Вызывает this->setg(this->eback(), this->gptr(), this->egptr() + res)
217 Объявляет — auto val = *this->gptr();
219 Возвращает traits_type::to_int_type(val)
```

<a id="sym-1730697"></a>

## boost::process::v1::basic_pipebuf::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 224 · function

```
void boost::process::v1::basic_pipebuf::pipe(pipe_type && p)
```

AST · строки 224–224

```
224 Записывает в _pipe значение std::move(p)
```

<a id="sym-1730698"></a>

## boost::process::v1::basic_pipebuf::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 226 · function

```
void boost::process::v1::basic_pipebuf::pipe(const pipe_type & p)
```

Выполняет присваивание _pipe из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 226–226

```
226 Записывает в _pipe значение p
```

<a id="sym-1730699"></a>

## boost::process::v1::basic_pipebuf::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 228 · function

```
pipe_type & boost::process::v1::basic_pipebuf::pipe()
```

Границы Ctags · строки 228–228

```
228 Возвращает _pipe
```

<a id="sym-1730700"></a>

## boost::process::v1::basic_pipebuf::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 230 · function

```
const pipe_type & boost::process::v1::basic_pipebuf::pipe() const
```

Границы Ctags · строки 230–230

```
230 Возвращает _pipe
```

<a id="sym-1730701"></a>

## boost::process::v1::basic_pipebuf::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 232 · function

```
pipe_type && boost::process::v1::basic_pipebuf::pipe()
```

Возвращает результат std::move с аргументами _pipe. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 232–232

```
232 Возвращает std::move(_pipe)
```

<a id="sym-1730702"></a>

## boost::process::v1::basic_pipebuf::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 235 · function

```
bool boost::process::v1::basic_pipebuf::is_open() const
```

Возвращает результат _pipe.is_open без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает _pipe.is_open()
```

<a id="sym-1730703"></a>

## boost::process::v1::basic_pipebuf::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 238 · function

```
basic_pipebuf<CharT,Traits> * boost::process::v1::basic_pipebuf::open()
```

AST · строки 238–244

```
240 Если (is_open())
241   Возвращает nullptr
242 Записывает в _pipe значение pipe()
243 Возвращает this
```

<a id="sym-1730704"></a>

## boost::process::v1::basic_pipebuf::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 247 · function

```
basic_pipebuf<CharT,Traits> * boost::process::v1::basic_pipebuf::open(const std::string & name)
```

AST · строки 247–253

```
249 Если (is_open())
250   Возвращает nullptr
251 Записывает в _pipe значение pipe(name)
252 Возвращает this
```

<a id="sym-1730705"></a>

## boost::process::v1::basic_pipebuf::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 256 · function

```
basic_pipebuf<CharT,Traits> * boost::process::v1::basic_pipebuf::close()
```

AST · строки 256–271

```
258 Если (!is_open())
259   Возвращает nullptr
260 Защищённый блок — try
261   Вызывает overflow(Traits::eof())
262   Вызывает _pipe.close()
263   Возвращает this
265   Обработчик исключения — catch(...)
267     Вызывает _pipe.close()
268     Выбрасывает исключение — throw ;
270 Возвращает this
```

<a id="sym-1730706"></a>

## boost::process::v1::basic_pipebuf::_write_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 277 · function

```
bool boost::process::v1::basic_pipebuf::_write_impl()
```

AST · строки 277–300

```
279 Если (!_pipe.is_open())
280   Возвращает false
282 Объявляет — auto base = this->pbase();
284 Если (base == this->pptr())
285   Возвращает true
287 Объявляет — std::ptrdiff_t wrt = _pipe.write(base, static_cast<typename pipe_type::int_type>(this->pptr() - base));
290 Объявляет — std::ptrdiff_t diff = this->pptr() - base;
292 Если (wrt < diff)
293   Вызывает std::move(base + wrt, base + diff, base)
294 Иначе
294   Если (wrt == 0)
295     Возвращает false
297 Вызывает this->pbump(static_cast<int>(-wrt))
299 Возвращает true
```

<a id="sym-1730707"></a>

## boost::process::v1::basic_ipstream::rdbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 327 · function

```
basic_pipebuf<CharT,Traits> * boost::process::v1::basic_ipstream::rdbuf() const
```

Применяет унарный оператор & к _buf и возвращает результат.

AST · строки 327–327

```
327 Возвращает &_buf
```

<a id="sym-1730708"></a>

## boost::process::v1::basic_ipstream::basic_ipstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 330 · function

```
boost::process::v1::basic_ipstream::basic_ipstream()
```

AST · строки 330–333

```
330 Инициализирует — : std::basic_istream<CharT, Traits>(nullptr)
332 Вызывает std::basic_istream<CharT, Traits>::rdbuf(&_buf)
```

<a id="sym-1730709"></a>

## boost::process::v1::basic_ipstream::basic_ipstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 335 · prototype

```
boost::process::v1::basic_ipstream::basic_ipstream(const basic_ipstream &)
```

Явное объявление · строки 335–335

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1730710"></a>

## boost::process::v1::basic_ipstream::basic_ipstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 337 · function

```
boost::process::v1::basic_ipstream::basic_ipstream(basic_ipstream && lhs)
```

AST · строки 337–340

```
337 Инициализирует — : std::basic_istream<CharT, Traits>(nullptr), _buf(std::move(lhs._buf))
339 Вызывает std::basic_istream<CharT, Traits>::rdbuf(&_buf)
```

<a id="sym-1730711"></a>

## boost::process::v1::basic_ipstream::basic_ipstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 343 · function

```
boost::process::v1::basic_ipstream::basic_ipstream(pipe_type && p)
```

AST · строки 343–346

```
343 Инициализирует — : std::basic_istream<CharT, Traits>(nullptr), _buf(std::move(p))
345 Вызывает std::basic_istream<CharT, Traits>::rdbuf(&_buf)
```

<a id="sym-1730712"></a>

## boost::process::v1::basic_ipstream::basic_ipstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 349 · function

```
boost::process::v1::basic_ipstream::basic_ipstream(const pipe_type & p)
```

AST · строки 349–352

```
349 Инициализирует — : std::basic_istream<CharT, Traits>(nullptr), _buf(p)
351 Вызывает std::basic_istream<CharT, Traits>::rdbuf(&_buf)
```

<a id="sym-1730713"></a>

## boost::process::v1::basic_ipstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 355 · prototype

```
basic_ipstream & boost::process::v1::basic_ipstream::operator =(const basic_ipstream &)
```

Явное объявление · строки 355–355

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1730714"></a>

## boost::process::v1::basic_ipstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 357 · function

```
basic_ipstream & boost::process::v1::basic_ipstream::operator =(basic_ipstream && lhs)
```

Границы Ctags · строки 357–363

```
359 Вызывает std::basic_istream<CharT, Traits>::operator=(std::move(lhs))
360 Записывает в _buf значение std::move(lhs._buf)
361 Вызывает std::basic_istream<CharT, Traits>::rdbuf(&_buf)
362 Возвращает *this
```

<a id="sym-1730715"></a>

## boost::process::v1::basic_ipstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 365 · function

```
basic_ipstream & boost::process::v1::basic_ipstream::operator =(pipe_type && p)
```

Границы Ctags · строки 365–369

```
367 Записывает в _buf значение std::move(p)
368 Возвращает *this
```

<a id="sym-1730716"></a>

## boost::process::v1::basic_ipstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 371 · function

```
basic_ipstream & boost::process::v1::basic_ipstream::operator =(const pipe_type & p)
```

Границы Ctags · строки 371–375

```
373 Записывает в _buf значение p
374 Возвращает *this
```

<a id="sym-1730717"></a>

## boost::process::v1::basic_ipstream::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 377 · function

```
void boost::process::v1::basic_ipstream::pipe(pipe_type && p)
```

AST · строки 377–377

```
377 Вызывает _buf.pipe(std::move(p))
```

<a id="sym-1730718"></a>

## boost::process::v1::basic_ipstream::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 379 · function

```
void boost::process::v1::basic_ipstream::pipe(const pipe_type & p)
```

Передаёт управление _buf.pipe с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 379–379

```
379 Вызывает _buf.pipe(p)
```

<a id="sym-1730719"></a>

## boost::process::v1::basic_ipstream::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 381 · function

```
pipe_type & boost::process::v1::basic_ipstream::pipe()
```

Возвращает результат _buf.pipe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 381–381

```
381 Возвращает _buf.pipe()
```

<a id="sym-1730720"></a>

## boost::process::v1::basic_ipstream::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 383 · function

```
const pipe_type & boost::process::v1::basic_ipstream::pipe() const
```

Возвращает результат _buf.pipe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 383–383

```
383 Возвращает _buf.pipe()
```

<a id="sym-1730721"></a>

## boost::process::v1::basic_ipstream::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 385 · function

```
pipe_type && boost::process::v1::basic_ipstream::pipe()
```

Границы Ctags · строки 385–385

```
385 Возвращает std::move(_buf).pipe()
```

<a id="sym-1730722"></a>

## boost::process::v1::basic_ipstream::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 387 · function

```
bool boost::process::v1::basic_ipstream::is_open() const
```

Возвращает результат _buf.is_open без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 387–387

```
387 Возвращает _buf.is_open()
```

<a id="sym-1730723"></a>

## boost::process::v1::basic_ipstream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 390 · function

```
void boost::process::v1::basic_ipstream::open()
```

AST · строки 390–396

```
392 Если (_buf.open() == nullptr)
393   Вызывает this->setstate(std::ios_base::failbit)
394 Иначе
395   Вызывает this->clear()
```

<a id="sym-1730724"></a>

## boost::process::v1::basic_ipstream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 399 · function

```
void boost::process::v1::basic_ipstream::open(const std::string & name)
```

AST · строки 399–405

```
401 Если (_buf.open() == nullptr)
402   Вызывает this->setstate(std::ios_base::failbit)
403 Иначе
404   Вызывает this->clear()
```

<a id="sym-1730725"></a>

## boost::process::v1::basic_ipstream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 408 · function

```
void boost::process::v1::basic_ipstream::close()
```

AST · строки 408–412

```
410 Если (_buf.close() == nullptr)
411   Вызывает this->setstate(std::ios_base::failbit)
```

<a id="sym-1730726"></a>

## boost::process::v1::basic_opstream::rdbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 439 · function

```
basic_pipebuf<CharT,Traits> * boost::process::v1::basic_opstream::rdbuf() const
```

Применяет унарный оператор & к _buf и возвращает результат.

AST · строки 439–439

```
439 Возвращает &_buf
```

<a id="sym-1730727"></a>

## boost::process::v1::basic_opstream::basic_opstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 442 · function

```
boost::process::v1::basic_opstream::basic_opstream()
```

AST · строки 442–445

```
442 Инициализирует — : std::basic_ostream<CharT, Traits>(nullptr)
444 Вызывает std::basic_ostream<CharT, Traits>::rdbuf(&_buf)
```

<a id="sym-1730728"></a>

## boost::process::v1::basic_opstream::basic_opstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 447 · prototype

```
boost::process::v1::basic_opstream::basic_opstream(const basic_opstream &)
```

Явное объявление · строки 447–447

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1730729"></a>

## boost::process::v1::basic_opstream::basic_opstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 449 · function

```
boost::process::v1::basic_opstream::basic_opstream(basic_opstream && lhs)
```

AST · строки 449–452

```
449 Инициализирует — : std::basic_ostream<CharT, Traits>(nullptr), _buf(std::move(lhs._buf))
451 Вызывает std::basic_ostream<CharT, Traits>::rdbuf(&_buf)
```

<a id="sym-1730730"></a>

## boost::process::v1::basic_opstream::basic_opstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 454 · function

```
boost::process::v1::basic_opstream::basic_opstream(pipe_type && p)
```

AST · строки 454–457

```
454 Инициализирует — : std::basic_ostream<CharT, Traits>(nullptr), _buf(std::move(p))
456 Вызывает std::basic_ostream<CharT, Traits>::rdbuf(&_buf)
```

<a id="sym-1730731"></a>

## boost::process::v1::basic_opstream::basic_opstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 459 · function

```
boost::process::v1::basic_opstream::basic_opstream(const pipe_type & p)
```

AST · строки 459–462

```
459 Инициализирует — : std::basic_ostream<CharT, Traits>(nullptr), _buf(p)
461 Вызывает std::basic_ostream<CharT, Traits>::rdbuf(&_buf)
```

<a id="sym-1730732"></a>

## boost::process::v1::basic_opstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 464 · prototype

```
basic_opstream & boost::process::v1::basic_opstream::operator =(const basic_opstream &)
```

Явное объявление · строки 464–464

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1730733"></a>

## boost::process::v1::basic_opstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 466 · function

```
basic_opstream & boost::process::v1::basic_opstream::operator =(basic_opstream && lhs)
```

Границы Ctags · строки 466–472

```
468 Вызывает std::basic_ostream<CharT, Traits>::operator=(std::move(lhs))
469 Записывает в _buf значение std::move(lhs._buf)
470 Вызывает std::basic_ostream<CharT, Traits>::rdbuf(&_buf)
471 Возвращает *this
```

<a id="sym-1730734"></a>

## boost::process::v1::basic_opstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 475 · function

```
basic_opstream & boost::process::v1::basic_opstream::operator =(pipe_type && p)
```

Границы Ctags · строки 475–479

```
477 Записывает в _buf значение std::move(p)
478 Возвращает *this
```

<a id="sym-1730735"></a>

## boost::process::v1::basic_opstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 481 · function

```
basic_opstream & boost::process::v1::basic_opstream::operator =(const pipe_type & p)
```

Границы Ctags · строки 481–485

```
483 Записывает в _buf значение p
484 Возвращает *this
```

<a id="sym-1730736"></a>

## boost::process::v1::basic_opstream::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 487 · function

```
void boost::process::v1::basic_opstream::pipe(pipe_type && p)
```

AST · строки 487–487

```
487 Вызывает _buf.pipe(std::move(p))
```

<a id="sym-1730737"></a>

## boost::process::v1::basic_opstream::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 489 · function

```
void boost::process::v1::basic_opstream::pipe(const pipe_type & p)
```

Передаёт управление _buf.pipe с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 489–489

```
489 Вызывает _buf.pipe(p)
```

<a id="sym-1730738"></a>

## boost::process::v1::basic_opstream::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 491 · function

```
pipe_type & boost::process::v1::basic_opstream::pipe()
```

Возвращает результат _buf.pipe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 491–491

```
491 Возвращает _buf.pipe()
```

<a id="sym-1730739"></a>

## boost::process::v1::basic_opstream::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 493 · function

```
const pipe_type & boost::process::v1::basic_opstream::pipe() const
```

Возвращает результат _buf.pipe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 493–493

```
493 Возвращает _buf.pipe()
```

<a id="sym-1730740"></a>

## boost::process::v1::basic_opstream::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 495 · function

```
pipe_type && boost::process::v1::basic_opstream::pipe()
```

Границы Ctags · строки 495–495

```
495 Возвращает std::move(_buf).pipe()
```

<a id="sym-1730741"></a>

## boost::process::v1::basic_opstream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 498 · function

```
void boost::process::v1::basic_opstream::open()
```

AST · строки 498–504

```
500 Если (_buf.open() == nullptr)
501   Вызывает this->setstate(std::ios_base::failbit)
502 Иначе
503   Вызывает this->clear()
```

<a id="sym-1730742"></a>

## boost::process::v1::basic_opstream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 507 · function

```
void boost::process::v1::basic_opstream::open(const std::string & name)
```

AST · строки 507–513

```
509 Если (_buf.open() == nullptr)
510   Вызывает this->setstate(std::ios_base::failbit)
511 Иначе
512   Вызывает this->clear()
```

<a id="sym-1730743"></a>

## boost::process::v1::basic_opstream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 516 · function

```
void boost::process::v1::basic_opstream::close()
```

AST · строки 516–520

```
518 Если (_buf.close() == nullptr)
519   Вызывает this->setstate(std::ios_base::failbit)
```

<a id="sym-1730744"></a>

## boost::process::v1::basic_pstream::rdbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 548 · function

```
basic_pipebuf<CharT,Traits> * boost::process::v1::basic_pstream::rdbuf() const
```

Применяет унарный оператор & к _buf и возвращает результат.

AST · строки 548–548

```
548 Возвращает &_buf
```

<a id="sym-1730745"></a>

## boost::process::v1::basic_pstream::basic_pstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 551 · function

```
boost::process::v1::basic_pstream::basic_pstream()
```

AST · строки 551–554

```
551 Инициализирует — : std::basic_iostream<CharT, Traits>(nullptr)
553 Вызывает std::basic_iostream<CharT, Traits>::rdbuf(&_buf)
```

<a id="sym-1730746"></a>

## boost::process::v1::basic_pstream::basic_pstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 556 · prototype

```
boost::process::v1::basic_pstream::basic_pstream(const basic_pstream &)
```

Явное объявление · строки 556–556

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1730747"></a>

## boost::process::v1::basic_pstream::basic_pstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 558 · function

```
boost::process::v1::basic_pstream::basic_pstream(basic_pstream && lhs)
```

AST · строки 558–561

```
558 Инициализирует — : std::basic_iostream<CharT, Traits>(nullptr), _buf(std::move(lhs._buf))
560 Вызывает std::basic_iostream<CharT, Traits>::rdbuf(&_buf)
```

<a id="sym-1730748"></a>

## boost::process::v1::basic_pstream::basic_pstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 563 · function

```
boost::process::v1::basic_pstream::basic_pstream(pipe_type && p)
```

AST · строки 563–566

```
563 Инициализирует — : std::basic_iostream<CharT, Traits>(nullptr), _buf(std::move(p))
565 Вызывает std::basic_iostream<CharT, Traits>::rdbuf(&_buf)
```

<a id="sym-1730749"></a>

## boost::process::v1::basic_pstream::basic_pstream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 568 · function

```
boost::process::v1::basic_pstream::basic_pstream(const pipe_type & p)
```

AST · строки 568–571

```
568 Инициализирует — : std::basic_iostream<CharT, Traits>(nullptr), _buf(p)
570 Вызывает std::basic_iostream<CharT, Traits>::rdbuf(&_buf)
```

<a id="sym-1730750"></a>

## boost::process::v1::basic_pstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 573 · prototype

```
basic_pstream & boost::process::v1::basic_pstream::operator =(const basic_pstream &)
```

Явное объявление · строки 573–573

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1730751"></a>

## boost::process::v1::basic_pstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 575 · function

```
basic_pstream & boost::process::v1::basic_pstream::operator =(basic_pstream && lhs)
```

Границы Ctags · строки 575–581

```
577 Вызывает std::basic_istream<CharT, Traits>::operator=(std::move(lhs))
578 Записывает в _buf значение std::move(lhs._buf)
579 Вызывает std::basic_iostream<CharT, Traits>::rdbuf(&_buf)
580 Возвращает *this
```

<a id="sym-1730752"></a>

## boost::process::v1::basic_pstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 583 · function

```
basic_pstream & boost::process::v1::basic_pstream::operator =(pipe_type && p)
```

Границы Ctags · строки 583–587

```
585 Записывает в _buf значение std::move(p)
586 Возвращает *this
```

<a id="sym-1730753"></a>

## boost::process::v1::basic_pstream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 589 · function

```
basic_pstream & boost::process::v1::basic_pstream::operator =(const pipe_type & p)
```

Границы Ctags · строки 589–593

```
591 Записывает в _buf значение p
592 Возвращает *this
```

<a id="sym-1730754"></a>

## boost::process::v1::basic_pstream::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 595 · function

```
void boost::process::v1::basic_pstream::pipe(pipe_type && p)
```

AST · строки 595–595

```
595 Вызывает _buf.pipe(std::move(p))
```

<a id="sym-1730755"></a>

## boost::process::v1::basic_pstream::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 597 · function

```
void boost::process::v1::basic_pstream::pipe(const pipe_type & p)
```

Передаёт управление _buf.pipe с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 597–597

```
597 Вызывает _buf.pipe(p)
```

<a id="sym-1730756"></a>

## boost::process::v1::basic_pstream::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 599 · function

```
pipe_type & boost::process::v1::basic_pstream::pipe()
```

Возвращает результат _buf.pipe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 599–599

```
599 Возвращает _buf.pipe()
```

<a id="sym-1730757"></a>

## boost::process::v1::basic_pstream::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 601 · function

```
const pipe_type & boost::process::v1::basic_pstream::pipe() const
```

Возвращает результат _buf.pipe без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 601–601

```
601 Возвращает _buf.pipe()
```

<a id="sym-1730758"></a>

## boost::process::v1::basic_pstream::pipe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 603 · function

```
pipe_type && boost::process::v1::basic_pstream::pipe()
```

Границы Ctags · строки 603–603

```
603 Возвращает std::move(_buf).pipe()
```

<a id="sym-1730759"></a>

## boost::process::v1::basic_pstream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 606 · function

```
void boost::process::v1::basic_pstream::open()
```

AST · строки 606–612

```
608 Если (_buf.open() == nullptr)
609   Вызывает this->setstate(std::ios_base::failbit)
610 Иначе
611   Вызывает this->clear()
```

<a id="sym-1730760"></a>

## boost::process::v1::basic_pstream::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 615 · function

```
void boost::process::v1::basic_pstream::open(const std::string & name)
```

AST · строки 615–621

```
617 Если (_buf.open() == nullptr)
618   Вызывает this->setstate(std::ios_base::failbit)
619 Иначе
620   Вызывает this->clear()
```

<a id="sym-1730761"></a>

## boost::process::v1::basic_pstream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/pipe.hpp, строка 624 · function

```
void boost::process::v1::basic_pstream::close()
```

AST · строки 624–628

```
626 Если (_buf.close() == nullptr)
627   Вызывает this->setstate(std::ios_base::failbit)
```

<a id="sym-1730762"></a>

## boost::process::v1::search_path

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/search_path.hpp, строка 47 · function

```
boost::process::v1::filesystem::path boost::process::v1::search_path(const boost::process::v1::filesystem::path & filename,const std::vector<boost::process::v1::filesystem::path> path=::boost::this_process::path ())
```

AST · строки 47–51

```
50 Возвращает ::boost::process::v1::detail::api::search_path(filename, path)
```

<a id="sym-1730763"></a>

## boost::process::v1::detail::shell_::shell_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/shell.hpp, строка 45 · function

```
boost::process::v1::detail::shell_::shell_()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-1730764"></a>

## boost::process::v1::detail::shell_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/shell.hpp, строка 47 · function

```
boost::process::v1::filesystem::path boost::process::v1::detail::shell_::operator ()() const
```

Возвращает результат boost::process::v1::detail::api::shell_path без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает boost::process::v1::detail::api::shell_path()
```

<a id="sym-1730765"></a>

## boost::process::v1::detail::shell_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/shell.hpp, строка 51 · function

```
boost::process::v1::filesystem::path boost::process::v1::detail::shell_::operator ()(std::error_code & ec) const
```

Возвращает результат boost::process::v1::detail::api::shell_path с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает boost::process::v1::detail::api::shell_path(ec)
```

<a id="sym-1730766"></a>

## boost::process::v1::spawn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/spawn.hpp, строка 49 · function

```
void boost::process::v1::spawn(Args &&...args)
```

AST с фрагментами · строки 49–65

```
51 Операция — typedef typename ::boost::process::v1::detail::has_async_handler<Args...>::type has_async;
55 Операция — static_assert( !has_async::value, "Spawn cannot wait for exit, so async properties cannot be used");
59 Фрагмент с неоднозначным синтаксисом — auto c = ::boost::process::v1::detail::execute_impl(
60 Ветка препроцессора — #if defined(BOOST_POSIX_API)
61   Операция — ::boost::process::v1::posix::sig.ign(), #endif std::forward<Args>(args)...
64   Вызывает c.detach()
```

<a id="sym-1730767"></a>

## boost::process::v1::detail::start_dir_::start_dir_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/start_dir.hpp, строка 48 · function

```
boost::process::v1::detail::start_dir_::start_dir_()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1730768"></a>

## boost::process::v1::detail::start_dir_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/start_dir.hpp, строка 51 · function

```
api::start_dir_init<Char> boost::process::v1::detail::start_dir_::operator ()(const std::basic_string<Char> & st) const
```

AST · строки 51–51

```
51 Возвращает {st}
```

<a id="sym-1730769"></a>

## boost::process::v1::detail::start_dir_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/start_dir.hpp, строка 53 · function

```
api::start_dir_init<Char> boost::process::v1::detail::start_dir_::operator ()(std::basic_string<Char> && s) const
```

AST · строки 53–53

```
53 Возвращает {std::move(s)}
```

<a id="sym-1730770"></a>

## boost::process::v1::detail::start_dir_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/start_dir.hpp, строка 55 · function

```
api::start_dir_init<Char> boost::process::v1::detail::start_dir_::operator ()(const Char * s) const
```

AST · строки 55–55

```
55 Возвращает {s}
```

<a id="sym-1730771"></a>

## boost::process::v1::detail::start_dir_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/start_dir.hpp, строка 57 · function

```
api::start_dir_init<typename boost::process::v1::filesystem::path::value_type> boost::process::v1::detail::start_dir_::operator ()(const boost::process::v1::filesystem::path & st) const
```

AST · строки 57–57

```
57 Возвращает {st.native()}
```

<a id="sym-1730772"></a>

## boost::process::v1::detail::start_dir_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/start_dir.hpp, строка 60 · function

```
api::start_dir_init<Char> boost::process::v1::detail::start_dir_::operator =(const std::basic_string<Char> & st) const
```

AST · строки 60–60

```
60 Возвращает {st}
```

<a id="sym-1730773"></a>

## boost::process::v1::detail::start_dir_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/start_dir.hpp, строка 62 · function

```
api::start_dir_init<Char> boost::process::v1::detail::start_dir_::operator =(std::basic_string<Char> && s) const
```

AST · строки 62–62

```
62 Возвращает {std::move(s)}
```

<a id="sym-1730774"></a>

## boost::process::v1::detail::start_dir_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/start_dir.hpp, строка 64 · function

```
api::start_dir_init<Char> boost::process::v1::detail::start_dir_::operator =(const Char * s) const
```

AST · строки 64–64

```
64 Возвращает {s}
```

<a id="sym-1730775"></a>

## boost::process::v1::detail::start_dir_::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/start_dir.hpp, строка 66 · function

```
api::start_dir_init<typename boost::process::v1::filesystem::path::value_type> boost::process::v1::detail::start_dir_::operator =(const boost::process::v1::filesystem::path & st) const
```

AST · строки 66–66

```
66 Возвращает {st.native()}
```

<a id="sym-1730776"></a>

## boost::process::v1::detail::char_converter::conv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/start_dir.hpp, строка 75 · function

```
api::start_dir_init<char> boost::process::v1::detail::char_converter::conv(const api::start_dir_init<wchar_t> & in)
```

AST · строки 75–78

```
77 Возвращает api::start_dir_init<char>{::boost::process::v1::detail::convert(in.str())}
```

<a id="sym-1730777"></a>

## boost::process::v1::detail::char_converter::conv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/start_dir.hpp, строка 84 · function

```
api::start_dir_init<wchar_t> boost::process::v1::detail::char_converter::conv(const api::start_dir_init<char> & in)
```

AST · строки 84–87

```
86 Возвращает api::start_dir_init<wchar_t>{::boost::process::v1::detail::convert(in.str())}
```

<a id="sym-1730778"></a>

## boost::process::v1::detail::system_impl_success_check::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/system.hpp, строка 46 · function

```
void boost::process::v1::detail::system_impl_success_check::on_success(Exec &)
```

Выполняет присваивание succeeded из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–46

```
46 Записывает в succeeded значение true
```

<a id="sym-1730779"></a>

## boost::process::v1::detail::system_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/system.hpp, строка 50 · function

```
int boost::process::v1::detail::system_impl(std::true_type,std::true_type,Args &&...args)
```

AST · строки 50–75

```
55 Объявляет — IoService & ios = ::boost::process::v1::detail::get_io_context_var(args...);
57 Объявляет — system_impl_success_check check;
59 Объявляет — std::atomic_bool exited{false};
61 Объявляет — child c(std::forward<Args>(args)..., check, ::boost::process::v1::on_exit( [&](int, const std::error_code&) { boost::asio::post(ios.get_executor(), [&]{exited.store(true);}); }));
68 Если (!c.valid() || !check.succeeded)
69   Возвращает -1
71 Цикл с условием — while (!exited.load())
72   Вызывает ios.poll()
74 Возвращает c.exit_code()
```

<a id="sym-1730780"></a>

## boost::process::v1::detail::system_impl::__anon2ba45bc90102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/system.hpp, строка 65 · function

```
boost::process::v1::detail::system_impl::__anon2ba45bc90102(int, const std::error_code&)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [&]
66 Вызывает boost::asio::post(ios.get_executor(), [&]{exited.store(true);})
```

<a id="sym-1730781"></a>

## boost::process::v1::detail::system_impl::__anon2ba45bc90102::__anon2ba45bc90202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/system.hpp, строка 66 · function

```
boost::process::v1::detail::system_impl::__anon2ba45bc90102::__anon2ba45bc90202
```

Лямбда AST · строки 66–66

```
66 Захват лямбды — [&]
66 Вызывает exited.store(true)
```

<a id="sym-1730782"></a>

## boost::process::v1::detail::system_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/system.hpp, строка 78 · function

```
int boost::process::v1::detail::system_impl(std::true_type,std::false_type,Args &&...args)
```

AST · строки 78–92

```
83 Объявляет — IoService ios;
84 Объявляет — child c(ios, std::forward<Args>(args)...);
85 Если (!c.valid())
86   Возвращает -1
88 Вызывает ios.run()
89 Если (c.running())
90   Вызывает c.wait()
91 Возвращает c.exit_code()
```

<a id="sym-1730783"></a>

## boost::process::v1::detail::system_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/system.hpp, строка 96 · function

```
int boost::process::v1::detail::system_impl(std::false_type,std::true_type,Args &&...args)
```

AST · строки 96–106

```
101 Объявляет — child c(std::forward<Args>(args)...);
102 Если (!c.valid())
103   Возвращает -1
104 Вызывает c.wait()
105 Возвращает c.exit_code()
```

<a id="sym-1730784"></a>

## boost::process::v1::detail::system_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/system.hpp, строка 109 · function

```
int boost::process::v1::detail::system_impl(std::false_type,std::false_type,Args &&...args)
```

AST с фрагментами · строки 109–123

```
114 Объявляет — child c(std::forward<Args>(args)... #if defined(BOOST_POSIX_API) ,::boost::process::v1::posix::sig.dfl() #endif );
119 Если (!c.valid())
120   Возвращает -1
121 Вызывает c.wait()
122 Возвращает c.exit_code()
```

<a id="sym-1730785"></a>

## boost::process::v1::system

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v1/system.hpp, строка 143 · function

```
int boost::process::v1::system(Args &&...args)
```

AST · строки 143–152

```
145 Операция — typedef typename ::boost::process::v1::detail::needs_io_context<Args...>::type need_ios;
147 Операция — typedef typename ::boost::process::v1::detail::has_io_context<Args...>::type has_ios;
149 Возвращает ::boost::process::v1::detail::system_impl<boost::asio::io_context>( need_ios(), has_ios(), std::forward<Args>(args)...)
```

<a id="sym-1730786"></a>

## detail::make_index_sequence_impl::make_index_sequence_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/bind_launcher.hpp, строка 31 · function

```
detail::make_index_sequence_impl::make_index_sequence_impl()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-1730787"></a>

## detail::make_index_sequence_impl::make_index_sequence_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/bind_launcher.hpp, строка 38 · function

```
detail::make_index_sequence_impl::make_index_sequence_impl()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1730788"></a>

## bound_launcher::bound_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/bind_launcher.hpp, строка 66 · function

```
bound_launcher::bound_launcher(Launcher_ && l,Init_ &&...init)
```

AST · строки 66–69

```
66 Инициализирует — : launcher_(std::forward<Launcher_>(l)), init_(std::forward<Init_>(init)...)
68 Пустое тело функции.
```

<a id="sym-1730789"></a>

## bound_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/bind_launcher.hpp, строка 72 · function

```
basic_process<typename ExecutionContext::executor_type> bound_launcher::operator ()(ExecutionContext & context,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 72–84

```
79 Возвращает invoke(detail::make_index_sequence_t<sizeof...(Init)>{}, context, executable, std::forward<Args>(args), std::forward<Inits>(inits)...)
```

<a id="sym-1730790"></a>

## bound_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/bind_launcher.hpp, строка 88 · function

```
basic_process<typename ExecutionContext::executor_type> bound_launcher::operator ()(ExecutionContext & context,error_code & ec,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 88–101

```
96 Возвращает invoke(detail::make_index_sequence_t<sizeof...(Init)>{}, context, ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...)
```

<a id="sym-1730791"></a>

## bound_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/bind_launcher.hpp, строка 104 · function

```
basic_process<Executor> bound_launcher::operator ()(Executor exec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 104–117

```
112 Возвращает invoke(detail::make_index_sequence_t<sizeof...(Init)>{}, std::move(exec), executable, std::forward<Args>(args), std::forward<Inits>(inits)...)
```

<a id="sym-1730792"></a>

## bound_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/bind_launcher.hpp, строка 120 · function

```
basic_process<Executor> bound_launcher::operator ()(Executor exec,error_code & ec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 120–134

```
129 Возвращает invoke(detail::make_index_sequence_t<sizeof...(Init)>{}, std::move(exec), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...)
```

<a id="sym-1730793"></a>

## bound_launcher::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/bind_launcher.hpp, строка 138 · function

```
basic_process<typename ExecutionContext::executor_type> bound_launcher::invoke(detail::index_sequence<Idx...>,ExecutionContext & context,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 138–151

```
146 Возвращает launcher_(context, executable, std::forward<Args>(args), std::get<Idx>(init_)..., std::forward<Inits>(inits)...)
```

<a id="sym-1730794"></a>

## bound_launcher::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/bind_launcher.hpp, строка 155 · function

```
basic_process<typename ExecutionContext::executor_type> bound_launcher::invoke(detail::index_sequence<Idx...>,ExecutionContext & context,error_code & ec,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 155–169

```
164 Возвращает launcher_(context, ec, executable, std::forward<Args>(args), std::get<Idx>(init_)..., std::forward<Inits>(inits)...)
```

<a id="sym-1730795"></a>

## bound_launcher::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/bind_launcher.hpp, строка 172 · function

```
basic_process<Executor> bound_launcher::invoke(detail::index_sequence<Idx...>,Executor exec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 172–186

```
181 Возвращает launcher_(std::move(exec), executable, std::forward<Args>(args), std::get<Idx>(init_)..., std::forward<Inits>(inits)...)
```

<a id="sym-1730796"></a>

## bound_launcher::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/bind_launcher.hpp, строка 189 · function

```
basic_process<Executor> bound_launcher::invoke(detail::index_sequence<Idx...>,Executor exec,error_code & ec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 189–204

```
199 Возвращает launcher_(std::move(exec), ec, executable, std::forward<Args>(args), std::get<Idx>(init_)..., std::forward<Inits>(inits)...)
```

<a id="sym-1730797"></a>

## bind_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/bind_launcher.hpp, строка 212 · function

```
bound_launcher<typename std::decay<Launcher>::type,typename std::decay<Init>::type...> bind_launcher(Launcher && launcher,Init &&...init)
```

AST · строки 212–220

```
216 Возвращает bound_launcher<typename std::decay<Launcher>::type, typename std::decay<Init>::type...>( std::forward<Launcher>(launcher), std::forward<Init>(init)...)
```

<a id="sym-1730798"></a>

## bind_default_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/bind_launcher.hpp, строка 227 · function

```
bound_launcher<default_process_launcher,typename std::decay<Init>::type...> bind_default_launcher(Init &&...init)
```

AST · строки 227–235

```
231 Возвращает bound_launcher<default_process_launcher, typename std::decay<Init>::type...>( default_process_launcher(), std::forward<Init>(init)...)
```

<a id="sym-1730799"></a>

## detail::null_char_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 21 · function

```
BOOST_CONSTEXPR const char * detail::null_char_(char)
```

AST · строки 21–21

```
21 Возвращает ""
```

<a id="sym-1730800"></a>

## detail::null_char_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 22 · function

```
BOOST_CONSTEXPR const wchar_t * detail::null_char_(wchar_t)
```

AST · строки 22–22

```
22 Возвращает L""
```

<a id="sym-1730801"></a>

## detail::null_char_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 23 · function

```
BOOST_CONSTEXPR const char16_t * detail::null_char_(char16_t)
```

AST · строки 23–23

```
23 Возвращает u""
```

<a id="sym-1730802"></a>

## detail::null_char_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 24 · function

```
BOOST_CONSTEXPR const char32_t * detail::null_char_(char32_t)
```

AST · строки 24–24

```
24 Возвращает U""
```

<a id="sym-1730803"></a>

## detail::null_char_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 27 · function

```
BOOST_CONSTEXPR const char8_t * detail::null_char_(char8_t)
```

AST · строки 27–27

```
27 Возвращает u8""
```

<a id="sym-1730804"></a>

## basic_cstring_ref::basic_cstring_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 57 · function

```
BOOST_CONSTEXPR basic_cstring_ref::basic_cstring_ref()
```

Границы Ctags · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1730805"></a>

## basic_cstring_ref::basic_cstring_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 58 · prototype

```
BOOST_CONSTEXPR basic_cstring_ref::basic_cstring_ref(std::nullptr_t)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1730806"></a>

## basic_cstring_ref::basic_cstring_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 60 · function

```
BOOST_CONSTEXPR basic_cstring_ref::basic_cstring_ref(const value_type * s)
```

Границы Ctags · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1730807"></a>

## basic_cstring_ref::basic_cstring_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 68 · function

```
BOOST_CONSTEXPR basic_cstring_ref::basic_cstring_ref(Source && src)
```

Границы Ctags · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1730808"></a>

## basic_cstring_ref::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 70 · function

```
BOOST_CONSTEXPR typename basic_string_view<value_type,Traits>::const_pointer basic_cstring_ref::c_str() const
```

Возвращает результат this->data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 70–73

```
72 Возвращает this->data()
```

<a id="sym-1730809"></a>

## basic_cstring_ref::operator string_view_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 76 · function

```
basic_cstring_ref::operator string_view_type() const
```

Границы Ctags · строки 76–76

```
76 Возвращает view_
```

<a id="sym-1730810"></a>

## basic_cstring_ref::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 91 · function

```
BOOST_CONSTEXPR const_iterator basic_cstring_ref::begin() const
```

AST · строки 91–91

```
91 Возвращает view_
```

<a id="sym-1730811"></a>

## basic_cstring_ref::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 92 · function

```
BOOST_CONSTEXPR const_iterator basic_cstring_ref::end() const
```

AST · строки 92–92

```
92 Возвращает view_ + length()
```

<a id="sym-1730812"></a>

## basic_cstring_ref::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 93 · function

```
BOOST_CONSTEXPR const_iterator basic_cstring_ref::cbegin() const
```

AST · строки 93–93

```
93 Возвращает view_
```

<a id="sym-1730813"></a>

## basic_cstring_ref::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 94 · function

```
BOOST_CONSTEXPR const_iterator basic_cstring_ref::cend() const
```

AST · строки 94–94

```
94 Возвращает view_ + length()
```

<a id="sym-1730814"></a>

## basic_cstring_ref::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 95 · function

```
BOOST_CONSTEXPR const_reverse_iterator basic_cstring_ref::rbegin() const
```

AST · строки 95–95

```
95 Возвращает reverse_iterator(view_ + length())
```

<a id="sym-1730815"></a>

## basic_cstring_ref::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 96 · function

```
BOOST_CONSTEXPR const_reverse_iterator basic_cstring_ref::rend() const
```

Возвращает результат reverse_iterator с аргументами view_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает reverse_iterator(view_)
```

<a id="sym-1730816"></a>

## basic_cstring_ref::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 97 · function

```
BOOST_CONSTEXPR const_reverse_iterator basic_cstring_ref::crbegin() const
```

AST · строки 97–97

```
97 Возвращает reverse_iterator(view_ + length())
```

<a id="sym-1730817"></a>

## basic_cstring_ref::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 98 · function

```
BOOST_CONSTEXPR const_reverse_iterator basic_cstring_ref::crend() const
```

Возвращает результат reverse_iterator с аргументами view_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает reverse_iterator(view_)
```

<a id="sym-1730818"></a>

## basic_cstring_ref::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 100 · function

```
BOOST_CONSTEXPR size_type basic_cstring_ref::size() const
```

Возвращает результат length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 100–100

```
100 Возвращает length()
```

<a id="sym-1730819"></a>

## basic_cstring_ref::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 101 · function

```
BOOST_CONSTEXPR size_type basic_cstring_ref::length() const
```

Возвращает результат traits_type::length с аргументами view_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101–101

```
101 Возвращает traits_type::length(view_)
```

<a id="sym-1730820"></a>

## basic_cstring_ref::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 102 · function

```
BOOST_CONSTEXPR size_type basic_cstring_ref::max_size() const
```

Границы Ctags · строки 102–102

```
102 Возвращает (std::numeric_limits<std::size_t>::max)() / sizeof(CharT)
```

<a id="sym-1730821"></a>

## basic_cstring_ref::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 103 · function

```
BOOST_ATTRIBUTE_NODISCARD BOOST_CONSTEXPR bool basic_cstring_ref::empty() const
```

Границы Ctags · строки 103–103

```
103 Возвращает *view_ == *detail::null_char_(CharT{})
```

<a id="sym-1730822"></a>

## basic_cstring_ref::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 105 · function

```
BOOST_CONSTEXPR const_reference basic_cstring_ref::operator [](size_type pos) const
```

Возвращает результат индексирования view_ значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа view_.

AST · строки 105–105

```
105 Возвращает view_[pos]
```

<a id="sym-1730823"></a>

## basic_cstring_ref::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 106 · function

```
BOOST_CXX14_CONSTEXPR const_reference basic_cstring_ref::at(size_type pos) const
```

AST · строки 106–111

```
108 Если (pos >= size())
109   Вызывает throw_exception(std::out_of_range("cstring-view out of range"))
110 Возвращает view_[pos]
```

<a id="sym-1730824"></a>

## basic_cstring_ref::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 112 · function

```
BOOST_CONSTEXPR const_reference basic_cstring_ref::front() const
```

AST · строки 112–112

```
112 Возвращает *view_
```

<a id="sym-1730825"></a>

## basic_cstring_ref::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 113 · function

```
BOOST_CONSTEXPR const_reference basic_cstring_ref::back() const
```

AST · строки 113–113

```
113 Возвращает view_[length() - 1]
```

<a id="sym-1730826"></a>

## basic_cstring_ref::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 114 · function

```
BOOST_CONSTEXPR const_pointer basic_cstring_ref::data() const
```

AST · строки 114–114

```
114 Возвращает view_
```

<a id="sym-1730827"></a>

## basic_cstring_ref::remove_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 115 · function

```
BOOST_CXX14_CONSTEXPR void basic_cstring_ref::remove_prefix(size_type n)
```

AST · строки 115–115

```
115 Записывает в view_ значение view_ + n
```

<a id="sym-1730828"></a>

## basic_cstring_ref::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 116 · function

```
void basic_cstring_ref::swap(basic_cstring_ref & s)
```

Передаёт управление std::swap с аргументами view_, s.view_. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает std::swap(view_, s.view_)
```

<a id="sym-1730829"></a>

## basic_cstring_ref::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 118 · function

```
size_type basic_cstring_ref::copy(value_type * s,size_type n,size_type pos=0) const
```

AST · строки 118–121

```
120 Возвращает traits_type::copy(s, view_ + pos, n) - view_
```

<a id="sym-1730830"></a>

## basic_cstring_ref::substr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 122 · function

```
BOOST_CONSTEXPR basic_cstring_ref basic_cstring_ref::substr(size_type pos=0) const
```

Возвращает результат basic_cstring_ref с аргументами view_ + pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает basic_cstring_ref(view_ + pos)
```

<a id="sym-1730831"></a>

## basic_cstring_ref::substr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 127 · function

```
BOOST_CONSTEXPR string_view_type basic_cstring_ref::substr(size_type pos,size_type length) const
```

AST · строки 127–130

```
129 Возвращает string_view_type(view_).substr(pos, length)
```

<a id="sym-1730832"></a>

## basic_cstring_ref::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 132 · function

```
BOOST_CXX14_CONSTEXPR int basic_cstring_ref::compare(basic_cstring_ref x) const
```

Границы Ctags · строки 132–141

```
134 Объявляет — auto idx = 0u;
135 Цикл — for (; view_[idx] != null_char_()[0] && x[idx] != null_char_()[0]; idx++)
136   Если (!traits_type::eq(view_[idx], x[idx]))
137     Возвращает traits_type::lt(view_[idx], x[idx]) ? -1 : 1
139 Возвращает traits_type::to_int_type(view_[idx]) - traits_type::to_int_type(x[idx])
```

<a id="sym-1730833"></a>

## basic_cstring_ref::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 143 · function

```
BOOST_CXX14_CONSTEXPR bool basic_cstring_ref::starts_with(string_view_type x) const
```

Границы Ctags · строки 143–154

```
145 Если (x.empty())
146   Возвращает true
148 Объявляет — auto idx = 0u;
149 Цикл — for (; view_[idx] != null_char_()[0] && idx < x.size(); idx++)
150   Если (!traits_type::eq(view_[idx], x[idx]))
151     Возвращает false
153 Возвращает idx == x.size() || view_[idx] != null_char_()[0]
```

<a id="sym-1730834"></a>

## basic_cstring_ref::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 155 · function

```
BOOST_CONSTEXPR bool basic_cstring_ref::starts_with(value_type x) const
```

Возвращает результат traits_type::eq с аргументами view_[0], x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 155–158

```
157 Возвращает traits_type::eq(view_[0], x)
```

<a id="sym-1730835"></a>

## basic_cstring_ref::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 160 · function

```
BOOST_CXX14_CONSTEXPR size_type basic_cstring_ref::find(CharT ch,size_type pos=0) const
```

Границы Ctags · строки 160–166

```
162 Цикл — for (auto p = view_ + pos; *p != *null_char_(); p++)
163   Если (traits_type::eq(*p, ch))
164     Возвращает p - view_
165 Возвращает npos
```

<a id="sym-1730836"></a>

## operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 169 · function

```
BOOST_CXX14_CONSTEXPR bool operator ==(basic_cstring_ref x,basic_cstring_ref y)
```

Границы Ctags · строки 169–176

```
171 Объявляет — std::size_t idx = 0u;
172 Цикл — for (idx = 0u; x[idx] != null_char_()[0] && y[idx] != null_char_()[0]; idx++)
173   Если (!traits_type::eq(x[idx], y[idx]))
174     Возвращает false
175 Возвращает x[idx] == y[idx]
```

<a id="sym-1730837"></a>

## operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 177 · function

```
BOOST_CXX14_CONSTEXPR bool operator !=(basic_cstring_ref x,basic_cstring_ref y)
```

Границы Ctags · строки 177–185

```
179 Объявляет — std::size_t idx = 0u;
180 Цикл — for (idx = 0u; x[idx] != null_char_()[0] && y[idx] != null_char_()[0]; idx++)
182   Если (!traits_type::eq(x[idx], y[idx]))
183     Возвращает true
184 Возвращает x[idx] != y[idx]
```

<a id="sym-1730838"></a>

## operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 186 · function

```
BOOST_CXX14_CONSTEXPR bool operator <(basic_cstring_ref x,basic_cstring_ref y)
```

Границы Ctags · строки 186–186

```
186 Возвращает x.compare(y) < 0
```

<a id="sym-1730839"></a>

## operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 187 · function

```
BOOST_CXX14_CONSTEXPR bool operator >(basic_cstring_ref x,basic_cstring_ref y)
```

Границы Ctags · строки 187–187

```
187 Возвращает x.compare(y) > 0
```

<a id="sym-1730840"></a>

## operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 188 · function

```
BOOST_CXX14_CONSTEXPR bool operator <=(basic_cstring_ref x,basic_cstring_ref y)
```

Границы Ctags · строки 188–188

```
188 Возвращает x.compare(y) <= 0
```

<a id="sym-1730841"></a>

## operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 189 · function

```
BOOST_CXX14_CONSTEXPR bool operator >=(basic_cstring_ref x,basic_cstring_ref y)
```

Границы Ctags · строки 189–189

```
189 Возвращает x.compare(y) >= 0
```

<a id="sym-1730842"></a>

## basic_cstring_ref::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 192 · function

```
void basic_cstring_ref::clear()
```

Границы Ctags · строки 192–192

```
192 Записывает в view_ значение null_char_()
```

<a id="sym-1730843"></a>

## basic_cstring_ref::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 194 · function

```
std::basic_string<value_type,traits_type> basic_cstring_ref::to_string() const
```

AST · строки 194–196

```
195 Возвращает std::basic_string<CharT, Traits>(begin(), end())
```

<a id="sym-1730844"></a>

## basic_cstring_ref::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 199 · function

```
std::basic_string<value_type,traits_type,Allocator> basic_cstring_ref::to_string(const Allocator & a) const
```

AST · строки 199–201

```
200 Возвращает std::basic_string<value_type, traits_type, Allocator>(begin(), end(), a)
```

<a id="sym-1730845"></a>

## basic_cstring_ref::null_char_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 204 · function

```
BOOST_CONSTEXPR const_pointer basic_cstring_ref::null_char_()
```

Возвращает результат detail::null_char_ с аргументами CharT{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает detail::null_char_(CharT{})
```

<a id="sym-1730846"></a>

## operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 210 · function

```
std::basic_ostream<charT,traits> & operator <<(std::basic_ostream<charT,traits> & os,const basic_cstring_ref<charT,traits> & str)
```

AST · строки 210–214

```
213 Возвращает os << static_cast<basic_string_view<charT, traits>>(str)
```

<a id="sym-1730847"></a>

## hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/cstring_ref.hpp, строка 217 · function

```
std::size_t hash_value(basic_string_view<charT,traits> s)
```

AST · строки 217–219

```
218 Возвращает boost::hash_range(s.begin(), s.end())
```

<a id="sym-1730848"></a>

## environment::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_posix.hpp, строка 48 · prototype

```
BOOST_PROCESS_V2_DECL basic_cstring_ref<char_type,value_char_traits<char>> environment::detail::get(basic_cstring_ref<char_type,key_char_traits<char_type>> key,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730849"></a>

## environment::detail::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_posix.hpp, строка 51 · prototype

```
BOOST_PROCESS_V2_DECL void environment::detail::set(basic_cstring_ref<char_type,key_char_traits<char_type>> key,basic_cstring_ref<char_type,value_char_traits<char_type>> value,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730850"></a>

## environment::detail::unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_posix.hpp, строка 56 · prototype

```
BOOST_PROCESS_V2_DECL void environment::detail::unset(basic_cstring_ref<char_type,key_char_traits<char_type>> key,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730851"></a>

## environment::detail::load_native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_posix.hpp, строка 67 · prototype

```
BOOST_PROCESS_V2_DECL native_handle_type environment::detail::load_native_handle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1730852"></a>

## environment::detail::native_handle_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_posix.hpp, строка 70 · function

```
void environment::detail::native_handle_deleter::operator ()(native_handle_type) const
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1730853"></a>

## environment::detail::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_posix.hpp, строка 73 · prototype

```
BOOST_PROCESS_V2_DECL native_iterator environment::detail::next(native_handle_type nh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730854"></a>

## environment::detail::find_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_posix.hpp, строка 74 · prototype

```
BOOST_PROCESS_V2_DECL native_iterator environment::detail::find_end(native_handle_type nh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730855"></a>

## environment::detail::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_posix.hpp, строка 75 · function

```
const char_type * environment::detail::dereference(native_iterator iterator)
```

AST · строки 75–75

```
75 Возвращает *iterator
```

<a id="sym-1730856"></a>

## environment::detail::has_x_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_posix.hpp, строка 77 · prototype

```
BOOST_PROCESS_V2_DECL bool environment::detail::has_x_access(const char * pth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730857"></a>

## environment::detail::is_executable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_posix.hpp, строка 79 · function

```
bool environment::detail::is_executable(const filesystem::path & pth,error_code & ec)
```

AST · строки 79–82

```
81 Возвращает filesystem::is_regular_file(pth, ec) && has_x_access(pth.c_str())
```

<a id="sym-1730858"></a>

## environment::key_char_traits::to_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 35 · function

```
BOOST_CONSTEXPR char environment::key_char_traits::to_lower(char c)
```

AST · строки 35–35

```
35 Возвращает std::tolower(to_int_type(c))
```

<a id="sym-1730859"></a>

## environment::key_char_traits::to_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 36 · function

```
BOOST_CONSTEXPR wchar_t environment::key_char_traits::to_lower(wchar_t c)
```

AST · строки 36–36

```
36 Возвращает std::towlower(to_int_type(c))
```

<a id="sym-1730860"></a>

## environment::key_char_traits::to_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 38 · function

```
BOOST_CONSTEXPR int_type environment::key_char_traits::to_lower(int_type i,char)
```

Возвращает результат std::tolower с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает std::tolower(i)
```

<a id="sym-1730861"></a>

## environment::key_char_traits::to_lower

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 39 · function

```
BOOST_CONSTEXPR int_type environment::key_char_traits::to_lower(int_type i,wchar_t)
```

Возвращает результат std::towlower с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает std::towlower(i)
```

<a id="sym-1730862"></a>

## environment::key_char_traits::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 43 · function

```
BOOST_CONSTEXPR void environment::key_char_traits::assign(char_type & c1,const char_type & c2)
```

Выполняет присваивание c1 из c2. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в c1 значение c2
```

<a id="sym-1730863"></a>

## environment::key_char_traits::eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 49 · function

```
BOOST_CONSTEXPR bool environment::key_char_traits::eq(char_type c1,char_type c2)
```

AST · строки 49–52

```
51 Возвращает to_lower(c1) == to_lower(c2)
```

<a id="sym-1730864"></a>

## environment::key_char_traits::lt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 55 · function

```
BOOST_CONSTEXPR bool environment::key_char_traits::lt(char_type c1,char_type c2)
```

AST · строки 55–58

```
57 Возвращает to_lower(c1) < to_lower(c2)
```

<a id="sym-1730865"></a>

## environment::key_char_traits::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 61 · function

```
BOOST_CXX14_CONSTEXPR int environment::key_char_traits::compare(const char_type * s1,const char_type * s2,size_t n)
```

AST · строки 61–70

```
63 Объявляет — auto itrs = std::mismatch(s1, s1 + n, s2, &eq);
64 Если (itrs.first == (s1 + n))
65   Возвращает 0
66 Объявляет — auto c1 = to_lower(*itrs.first);
67 Объявляет — auto c2 = to_lower(*itrs.second);
69 Возвращает (c1 < c2 ) ? -1 : 1
```

<a id="sym-1730866"></a>

## environment::key_char_traits::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 72 · function

```
size_t environment::key_char_traits::length(const char * s)
```

Возвращает результат std::strlen с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает std::strlen(s)
```

<a id="sym-1730867"></a>

## environment::key_char_traits::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 73 · function

```
size_t environment::key_char_traits::length(const wchar_t * s)
```

Возвращает результат std::wcslen с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает std::wcslen(s)
```

<a id="sym-1730868"></a>

## environment::key_char_traits::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 76 · function

```
BOOST_CXX14_CONSTEXPR const char_type * environment::key_char_traits::find(const char_type * s,size_t n,const char_type & a)
```

AST · строки 76–80

```
78 Объявляет — const char_type u = to_lower(a);
79 Возвращает std::find_if(s, s + n, [u](char_type c){return to_lower(c) == u;})
```

<a id="sym-1730869"></a>

## environment::key_char_traits::find::__anonabcd76890102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 79 · function

```
environment::key_char_traits::find::__anonabcd76890102(char_type c)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [u]
79 Возвращает to_lower(c) == u
```

<a id="sym-1730870"></a>

## environment::key_char_traits::move

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 83 · function

```
BOOST_CXX14_CONSTEXPR char_type * environment::key_char_traits::move(char_type * s1,const char_type * s2,size_t n)
```

AST · строки 83–89

```
85 Если (s1 < s2)
86   Возвращает std::move(s2, s2 + n, s1)
87 Иначе
88   Возвращает std::move_backward(s2, s2 + n, s1 + n)
```

<a id="sym-1730871"></a>

## environment::key_char_traits::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 92 · function

```
BOOST_CONSTEXPR char_type * environment::key_char_traits::copy(char_type * s1,const char_type * s2,size_t n)
```

Возвращает результат std::copy с аргументами s2, s2 + n, s1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает std::copy(s2, s2 + n, s1)
```

<a id="sym-1730872"></a>

## environment::key_char_traits::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 98 · function

```
BOOST_CXX14_CONSTEXPR char_type * environment::key_char_traits::assign(char_type * s,size_t n,char_type a)
```

AST · строки 98–102

```
100 Вызывает std::fill(s, s + n, a)
101 Возвращает s +n
```

<a id="sym-1730873"></a>

## environment::key_char_traits::not_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 105 · function

```
BOOST_CONSTEXPR int_type environment::key_char_traits::not_eof(int_type c)
```

AST · строки 105–108

```
107 Возвращает eq_int_type(c, eof()) ? ~eof() : c
```

<a id="sym-1730874"></a>

## environment::key_char_traits::to_char_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 111 · function

```
BOOST_CONSTEXPR char_type environment::key_char_traits::to_char_type(int_type c)
```

Возвращает результат char_type с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает char_type(c)
```

<a id="sym-1730875"></a>

## environment::key_char_traits::to_int_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 117 · function

```
BOOST_CONSTEXPR int_type environment::key_char_traits::to_int_type(char c)
```

AST · строки 117–120

```
119 Возвращает int_type((unsigned char)c)
```

<a id="sym-1730876"></a>

## environment::key_char_traits::to_int_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 123 · function

```
BOOST_CONSTEXPR int_type environment::key_char_traits::to_int_type(wchar_t c)
```

AST · строки 123–126

```
125 Возвращает int_type((wchar_t)c)
```

<a id="sym-1730877"></a>

## environment::key_char_traits::eq_int_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 129 · function

```
BOOST_CONSTEXPR bool environment::key_char_traits::eq_int_type(int_type c1,int_type c2)
```

AST · строки 129–132

```
131 Возвращает to_lower(c1, char_type()) == to_lower(c2, char_type())
```

<a id="sym-1730878"></a>

## environment::key_char_traits::eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 134 · function

```
BOOST_CONSTEXPR int_type environment::key_char_traits::eof()
```

Возвращает результат int_type с аргументами EOF. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 134–137

```
136 Возвращает int_type(EOF)
```

<a id="sym-1730879"></a>

## environment::detail::hash_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 145 · function

```
std::size_t environment::detail::hash_step(std::size_t prev,Char c,key_char_traits<Char>)
```

AST · строки 145–148

```
147 Возвращает prev ^ (key_char_traits<Char>::to_lower(c) << 1)
```

<a id="sym-1730880"></a>

## environment::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 166 · prototype

```
BOOST_PROCESS_V2_DECL std::basic_string<wchar_t,value_char_traits<wchar_t>> environment::detail::get(basic_cstring_ref<wchar_t,key_char_traits<wchar_t>> key,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730881"></a>

## environment::detail::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 171 · prototype

```
BOOST_PROCESS_V2_DECL void environment::detail::set(basic_cstring_ref<wchar_t,key_char_traits<wchar_t>> key,basic_cstring_ref<wchar_t,value_char_traits<wchar_t>> value,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730882"></a>

## environment::detail::unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 176 · prototype

```
BOOST_PROCESS_V2_DECL void environment::detail::unset(basic_cstring_ref<wchar_t,key_char_traits<wchar_t>> key,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730883"></a>

## environment::detail::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 181 · prototype

```
BOOST_PROCESS_V2_DECL std::basic_string<char,value_char_traits<char>> environment::detail::get(basic_cstring_ref<char,key_char_traits<char>> key,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730884"></a>

## environment::detail::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 186 · prototype

```
BOOST_PROCESS_V2_DECL void environment::detail::set(basic_cstring_ref<char,key_char_traits<char>> key,basic_cstring_ref<char,value_char_traits<char>> value,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730885"></a>

## environment::detail::unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 191 · prototype

```
BOOST_PROCESS_V2_DECL void environment::detail::unset(basic_cstring_ref<char,key_char_traits<char>> key,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730886"></a>

## environment::detail::load_native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 194 · prototype

```
BOOST_PROCESS_V2_DECL native_handle_type environment::detail::load_native_handle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1730887"></a>

## environment::detail::native_handle_deleter::native_handle_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 197 · prototype

```
environment::detail::native_handle_deleter::native_handle_deleter()
```

Явное объявление · строки 197–197

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730888"></a>

## environment::detail::native_handle_deleter::native_handle_deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 198 · prototype

```
environment::detail::native_handle_deleter::native_handle_deleter(const native_handle_deleter &)
```

Явное объявление · строки 198–198

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730889"></a>

## environment::detail::native_handle_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 199 · prototype

```
BOOST_PROCESS_V2_DECL void environment::detail::native_handle_deleter::operator ()(native_handle_type nh) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1730890"></a>

## environment::detail::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 203 · function

```
const char_type * environment::detail::dereference(native_iterator iterator)
```

AST · строки 203–203

```
203 Возвращает iterator
```

<a id="sym-1730891"></a>

## environment::detail::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 204 · prototype

```
BOOST_PROCESS_V2_DECL native_iterator environment::detail::next(native_iterator nh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730892"></a>

## environment::detail::find_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 205 · prototype

```
BOOST_PROCESS_V2_DECL native_iterator environment::detail::find_end(native_handle_type nh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730893"></a>

## environment::detail::is_exec_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 208 · prototype

```
BOOST_PROCESS_V2_DECL bool environment::detail::is_exec_type(const wchar_t * pth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730894"></a>

## environment::detail::is_executable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/environment_win.hpp, строка 210 · function

```
bool environment::detail::is_executable(const filesystem::path & pth,error_code & ec)
```

AST · строки 210–213

```
212 Возвращает filesystem::is_regular_file(pth, ec) && is_exec_type(pth.c_str())
```

<a id="sym-1730895"></a>

## detail::get_last_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/last_error.hpp, строка 15 · prototype

```
BOOST_PROCESS_V2_DECL error_code detail::get_last_error()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 41](symbols-1732.md#sym-1731639)

<a id="sym-1730896"></a>

## detail::basic_process_handle_fd::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 44 · function

```
executor_type detail::basic_process_handle_fd::get_executor()
```

Возвращает результат descriptor_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–45

```
45 Возвращает descriptor_.get_executor()
```

<a id="sym-1730897"></a>

## detail::basic_process_handle_fd::basic_process_handle_fd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 56 · function

```
detail::basic_process_handle_fd::basic_process_handle_fd(ExecutionContext & context,typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value>::type * =nullptr)
```

AST · строки 56–62

```
60 Инициализирует — : pid_(-1), descriptor_(context)
61 Пустое тело функции.
```

<a id="sym-1730898"></a>

## detail::basic_process_handle_fd::basic_process_handle_fd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 64 · function

```
detail::basic_process_handle_fd::basic_process_handle_fd(executor_type executor)
```

AST · строки 64–67

```
65 Инициализирует — : pid_(-1), descriptor_(executor)
66 Пустое тело функции.
```

<a id="sym-1730899"></a>

## detail::basic_process_handle_fd::basic_process_handle_fd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 69 · function

```
detail::basic_process_handle_fd::basic_process_handle_fd(executor_type executor,pid_type pid)
```

AST · строки 69–72

```
70 Инициализирует — : pid_(pid), descriptor_(executor, syscall(SYS_pidfd_open, pid, 0))
71 Пустое тело функции.
```

<a id="sym-1730900"></a>

## detail::basic_process_handle_fd::basic_process_handle_fd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 74 · function

```
detail::basic_process_handle_fd::basic_process_handle_fd(executor_type executor,pid_type pid,native_handle_type process_handle)
```

AST · строки 74–77

```
75 Инициализирует — : pid_(pid), descriptor_(executor, process_handle)
76 Пустое тело функции.
```

<a id="sym-1730901"></a>

## detail::basic_process_handle_fd::basic_process_handle_fd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 79 · function

```
detail::basic_process_handle_fd::basic_process_handle_fd(basic_process_handle_fd && handle)
```

AST · строки 79–83

```
80 Инициализирует — : pid_(handle.pid_), descriptor_(std::move(handle.descriptor_))
82 Записывает в handle.pid_ значение -1
```

<a id="sym-1730902"></a>

## detail::basic_process_handle_fd::basic_process_handle_fd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 86 · function

```
detail::basic_process_handle_fd::basic_process_handle_fd(basic_process_handle_fd<Executor1> && handle)
```

AST · строки 86–90

```
87 Инициализирует — : pid_(handle.pid_), descriptor_(std::move(handle.descriptor_))
89 Записывает в handle.pid_ значение -1
```

<a id="sym-1730903"></a>

## detail::basic_process_handle_fd::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 93 · function

```
basic_process_handle_fd & detail::basic_process_handle_fd::operator =(basic_process_handle_fd && handle)
```

Границы Ctags · строки 93–99

```
95 Записывает в pid_ значение handle.pid_
96 Записывает в descriptor_ значение std::move(handle.descriptor_)
97 Записывает в handle.pid_ значение -1
98 Возвращает *this
```

<a id="sym-1730904"></a>

## detail::basic_process_handle_fd::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 101 · function

```
pid_type detail::basic_process_handle_fd::id() const
```

AST · строки 101–102

```
102 Возвращает pid_
```

<a id="sym-1730905"></a>

## detail::basic_process_handle_fd::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 104 · function

```
native_handle_type detail::basic_process_handle_fd::native_handle()
```

AST · строки 104–104

```
104 Возвращает pid_
```

<a id="sym-1730906"></a>

## detail::basic_process_handle_fd::terminate_if_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 106 · function

```
void detail::basic_process_handle_fd::terminate_if_running(error_code &)
```

AST · строки 106–115

```
108 Если (pid_ <= 0)
109   Завершает вызов без значения
110 Если (::waitpid(pid_, nullptr, WNOHANG) == 0)
112   Вызывает ::kill(pid_, SIGKILL)
113   Вызывает ::waitpid(pid_, nullptr, 0)
```

<a id="sym-1730907"></a>

## detail::basic_process_handle_fd::terminate_if_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 117 · function

```
void detail::basic_process_handle_fd::terminate_if_running()
```

AST · строки 117–126

```
119 Если (pid_ <= 0)
120   Завершает вызов без значения
121 Если (::waitpid(pid_, nullptr, WNOHANG) == 0)
123   Вызывает ::kill(pid_, SIGKILL)
124   Вызывает ::waitpid(pid_, nullptr, 0)
```

<a id="sym-1730908"></a>

## detail::basic_process_handle_fd::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 128 · function

```
void detail::basic_process_handle_fd::wait(native_exit_code_type & exit_status,error_code & ec)
```

AST · строки 128–140

```
130 Если (pid_ <= 0)
131   Завершает вызов без значения
132 Цикл с условием — while (::waitpid(pid_, &exit_status, 0) < 0)
134   Если (errno != EINTR)
136     Записывает в ec значение get_last_error()
137     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1730909"></a>

## detail::basic_process_handle_fd::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 142 · function

```
void detail::basic_process_handle_fd::wait(native_exit_code_type & exit_status)
```

AST · строки 142–150

```
144 Если (pid_ <= 0)
145   Завершает вызов без значения
146 Объявляет — error_code ec;
147 Вызывает wait(exit_status, ec)
148 Если (ec)
149   Вызывает detail::throw_error(ec, "wait(pid)")
```

<a id="sym-1730910"></a>

## detail::basic_process_handle_fd::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 152 · function

```
void detail::basic_process_handle_fd::interrupt(error_code & ec)
```

AST · строки 152–158

```
154 Если (pid_ <= 0)
155   Завершает вызов без значения
156 Если (::kill(pid_, SIGINT) == -1)
157   Записывает в ec значение get_last_error()
```

<a id="sym-1730911"></a>

## detail::basic_process_handle_fd::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 160 · function

```
void detail::basic_process_handle_fd::interrupt()
```

AST · строки 160–168

```
162 Если (pid_ <= 0)
163   Завершает вызов без значения
164 Объявляет — error_code ec;
165 Вызывает interrupt(ec)
166 Если (ec)
167   Вызывает detail::throw_error(ec, "interrupt")
```

<a id="sym-1730912"></a>

## detail::basic_process_handle_fd::request_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 170 · function

```
void detail::basic_process_handle_fd::request_exit(error_code & ec)
```

AST · строки 170–176

```
172 Если (pid_ <= 0)
173   Завершает вызов без значения
174 Если (::kill(pid_, SIGTERM) == -1)
175   Записывает в ec значение get_last_error()
```

<a id="sym-1730913"></a>

## detail::basic_process_handle_fd::request_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 178 · function

```
void detail::basic_process_handle_fd::request_exit()
```

AST · строки 178–186

```
180 Если (pid_ <= 0)
181   Завершает вызов без значения
182 Объявляет — error_code ec;
183 Вызывает request_exit(ec)
184 Если (ec)
185   Вызывает detail::throw_error(ec, "request_exit")
```

<a id="sym-1730914"></a>

## detail::basic_process_handle_fd::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 188 · function

```
void detail::basic_process_handle_fd::suspend()
```

AST · строки 188–196

```
190 Если (pid_ <= 0)
191   Завершает вызов без значения
192 Объявляет — error_code ec;
193 Вызывает suspend(ec)
194 Если (ec)
195   Вызывает detail::throw_error(ec, "suspend")
```

<a id="sym-1730915"></a>

## detail::basic_process_handle_fd::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 198 · function

```
void detail::basic_process_handle_fd::suspend(error_code & ec)
```

AST · строки 198–204

```
200 Если (pid_ <= 0)
201   Завершает вызов без значения
202 Если (::kill(pid_, SIGSTOP) == -1)
203   Записывает в ec значение get_last_error()
```

<a id="sym-1730916"></a>

## detail::basic_process_handle_fd::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 206 · function

```
void detail::basic_process_handle_fd::resume()
```

AST · строки 206–214

```
208 Если (pid_ <= 0)
209   Завершает вызов без значения
210 Объявляет — error_code ec;
211 Вызывает resume(ec)
212 Если (ec)
213   Вызывает detail::throw_error(ec, "resume")
```

<a id="sym-1730917"></a>

## detail::basic_process_handle_fd::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 216 · function

```
void detail::basic_process_handle_fd::resume(error_code & ec)
```

AST · строки 216–222

```
218 Если (pid_ <= 0)
219   Завершает вызов без значения
220 Если (::kill(pid_, SIGCONT) == -1)
221   Записывает в ec значение get_last_error()
```

<a id="sym-1730918"></a>

## detail::basic_process_handle_fd::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 223 · function

```
void detail::basic_process_handle_fd::terminate(native_exit_code_type & exit_status,error_code & ec)
```

AST · строки 223–231

```
225 Если (pid_ <= 0)
226   Завершает вызов без значения
227 Если (::kill(pid_, SIGKILL) == -1)
228   Записывает в ec значение get_last_error()
229 Иначе
230   Вызывает wait(exit_status, ec)
```

<a id="sym-1730919"></a>

## detail::basic_process_handle_fd::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 233 · function

```
void detail::basic_process_handle_fd::terminate(native_exit_code_type & exit_status)
```

AST · строки 233–241

```
235 Если (pid_ <= 0)
236   Завершает вызов без значения
237 Объявляет — error_code ec;
238 Вызывает terminate(exit_status, ec)
239 Если (ec)
240   Вызывает detail::throw_error(ec, "terminate")
```

<a id="sym-1730920"></a>

## detail::basic_process_handle_fd::running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 243 · function

```
bool detail::basic_process_handle_fd::running(native_exit_code_type & exit_code,error_code & ec)
```

AST · строки 243–259

```
245 Если (pid_ <= 0)
246   Возвращает false
247 Объявляет — int code = 0;
248 Объявляет — int res = ::waitpid(pid_, &code, WNOHANG);
249 Если (res == -1)
250   Записывает в ec значение get_last_error()
251 Иначе
251   Если (res == 0)
252     Возвращает true
253   Иначе
255     Вызывает ec.clear()
256     Записывает в exit_code значение code
258 Возвращает false
```

<a id="sym-1730921"></a>

## detail::basic_process_handle_fd::running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 261 · function

```
bool detail::basic_process_handle_fd::running(native_exit_code_type & exit_code)
```

AST · строки 261–271

```
263 Если (pid_ <= 0)
264   Возвращает false
266 Объявляет — error_code ec;
267 Объявляет — bool res = running(exit_code, ec);
268 Если (ec)
269   Вызывает detail::throw_error(ec, "is_running")
270 Возвращает res
```

<a id="sym-1730922"></a>

## detail::basic_process_handle_fd::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 273 · function

```
bool detail::basic_process_handle_fd::is_open() const
```

Результат определяет оператор != для левого операнда pid_ и правого операнда -1.

AST · строки 273–276

```
275 Возвращает pid_ != -1
```

<a id="sym-1730923"></a>

## detail::basic_process_handle_fd::async_wait_op_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 291 · function

```
void detail::basic_process_handle_fd::async_wait_op_::operator ()(Self && self)
```

AST · строки 291–326

```
293 Вызывает self.reset_cancellation_state(asio::enable_total_cancellation())
294 Объявляет — error_code ec;
295 Объявляет — native_exit_code_type exit_code{};
296 Объявляет — int wait_res = -1;
297 Если (pid_ <= 0)
298   Записывает в ec значение net::error::bad_descriptor
299 Иначе
301   Записывает в wait_res значение ::waitpid(pid_, &exit_code, WNOHANG)
302   Если (wait_res == -1)
303     Записывает в ec значение get_last_error()
307 Если (!ec && (wait_res == 0))
309   Вызывает descriptor.async_wait(net::posix::descriptor_base::wait_read, std::move(self))
310   Завершает вызов без значения
313 Операция — struct completer { error_code ec; native_exit_code_type code; typename std::decay<Self>::type self; void operator()() { self.complete(ec, code); } }
324 Вызывает net::post(descriptor.get_executor(), completer{ec, exit_code, std::move(self)})
```

<a id="sym-1730924"></a>

## detail::basic_process_handle_fd::async_wait_op_::operator ()::completer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 319 · function

```
void detail::basic_process_handle_fd::async_wait_op_::operator ()::completer::operator ()()
```

Передаёт управление self.complete с аргументами ec, code. Сам вызов записан как отдельная инструкция.

AST · строки 319–322

```
321 Вызывает self.complete(ec, code)
```

<a id="sym-1730925"></a>

## detail::basic_process_handle_fd::async_wait_op_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 329 · function

```
void detail::basic_process_handle_fd::async_wait_op_::operator ()(Self && self,error_code ec,int=0)
```

AST · строки 329–336

```
331 Объявляет — native_exit_code_type exit_code{};
332 Если (!ec)
333   Если (::waitpid(pid_, &exit_code, 0) == -1)
334     Записывает в ec значение get_last_error()
335 Вызывает std::move(self).complete(ec, exit_code)
```

<a id="sym-1730926"></a>

## detail::basic_process_handle_fd::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd.hpp, строка 342 · function

```
decltype(net::async_compose<WaitHandler,void (error_code,native_exit_code_type)> (async_wait_op_{descriptor_, pid_},handler,descriptor_)) detail::basic_process_handle_fd::async_wait(WaitHandler && handler=net::default_completion_token_t<executor_type> ())
```

AST · строки 342–348

```
346 Возвращает net::async_compose<WaitHandler, void(error_code, native_exit_code_type)>( async_wait_op_{descriptor_, pid_}, handler, descriptor_)
```

<a id="sym-1730927"></a>

## detail::basic_process_handle_fd_or_signal::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 47 · function

```
executor_type detail::basic_process_handle_fd_or_signal::get_executor()
```

Возвращает результат signal_set_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–48

```
48 Возвращает signal_set_.get_executor()
```

<a id="sym-1730928"></a>

## detail::basic_process_handle_fd_or_signal::basic_process_handle_fd_or_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 59 · function

```
detail::basic_process_handle_fd_or_signal::basic_process_handle_fd_or_signal(ExecutionContext & context,typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value>::type * =nullptr)
```

AST · строки 59–66

```
64 Инициализирует — : pid_(-1), descriptor_(context)
65 Пустое тело функции.
```

<a id="sym-1730929"></a>

## detail::basic_process_handle_fd_or_signal::basic_process_handle_fd_or_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 69 · function

```
detail::basic_process_handle_fd_or_signal::basic_process_handle_fd_or_signal(ExecutionContext & context,pid_type pid,typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value>::type * =nullptr)
```

AST · строки 69–77

```
75 Инициализирует — : pid_(pid), descriptor_(context)
76 Пустое тело функции.
```

<a id="sym-1730930"></a>

## detail::basic_process_handle_fd_or_signal::basic_process_handle_fd_or_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 80 · function

```
detail::basic_process_handle_fd_or_signal::basic_process_handle_fd_or_signal(ExecutionContext & context,pid_type pid,native_handle_type process_handle,typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value>::type * =nullptr)
```

AST · строки 80–88

```
86 Инициализирует — : pid_(pid), descriptor_(context, process_handle)
87 Пустое тело функции.
```

<a id="sym-1730931"></a>

## detail::basic_process_handle_fd_or_signal::basic_process_handle_fd_or_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 91 · function

```
detail::basic_process_handle_fd_or_signal::basic_process_handle_fd_or_signal(Executor executor)
```

AST · строки 91–94

```
92 Инициализирует — : pid_(-1), descriptor_(executor)
93 Пустое тело функции.
```

<a id="sym-1730932"></a>

## detail::basic_process_handle_fd_or_signal::basic_process_handle_fd_or_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 96 · function

```
detail::basic_process_handle_fd_or_signal::basic_process_handle_fd_or_signal(Executor executor,pid_type pid)
```

AST · строки 96–99

```
97 Инициализирует — : pid_(pid), descriptor_(executor)
98 Пустое тело функции.
```

<a id="sym-1730933"></a>

## detail::basic_process_handle_fd_or_signal::basic_process_handle_fd_or_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 101 · function

```
detail::basic_process_handle_fd_or_signal::basic_process_handle_fd_or_signal(Executor executor,pid_type pid,native_handle_type process_handle)
```

AST · строки 101–104

```
102 Инициализирует — : pid_(pid), descriptor_(executor, process_handle)
103 Пустое тело функции.
```

<a id="sym-1730934"></a>

## detail::basic_process_handle_fd_or_signal::basic_process_handle_fd_or_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 107 · function

```
detail::basic_process_handle_fd_or_signal::basic_process_handle_fd_or_signal(basic_process_handle_fd_or_signal && handle)
```

AST · строки 107–111

```
108 Инициализирует — : pid_(handle.pid_), descriptor_(std::move(handle.descriptor_))
110 Записывает в handle.pid_ значение -1
```

<a id="sym-1730935"></a>

## detail::basic_process_handle_fd_or_signal::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 113 · function

```
basic_process_handle_fd_or_signal & detail::basic_process_handle_fd_or_signal::operator =(basic_process_handle_fd_or_signal && handle)
```

Границы Ctags · строки 113–119

```
115 Записывает в pid_ значение handle.pid_
116 Записывает в descriptor_ значение std::move(handle.descriptor_)
117 Записывает в handle.pid_ значение -1
118 Возвращает *this
```

<a id="sym-1730936"></a>

## detail::basic_process_handle_fd_or_signal::basic_process_handle_fd_or_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 123 · function

```
detail::basic_process_handle_fd_or_signal::basic_process_handle_fd_or_signal(basic_process_handle_fd_or_signal<Executor1> && handle)
```

AST · строки 123–127

```
124 Инициализирует — : pid_(handle.pid_), descriptor_(std::move(handle.descriptor_))
126 Записывает в handle.pid_ значение -1
```

<a id="sym-1730937"></a>

## detail::basic_process_handle_fd_or_signal::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 129 · function

```
pid_type detail::basic_process_handle_fd_or_signal::id() const
```

AST · строки 129–130

```
130 Возвращает pid_
```

<a id="sym-1730938"></a>

## detail::basic_process_handle_fd_or_signal::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 131 · function

```
native_handle_type detail::basic_process_handle_fd_or_signal::native_handle()
```

AST · строки 131–131

```
131 Возвращает pid_
```

<a id="sym-1730939"></a>

## detail::basic_process_handle_fd_or_signal::terminate_if_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 133 · function

```
void detail::basic_process_handle_fd_or_signal::terminate_if_running(error_code &)
```

AST · строки 133–142

```
135 Если (pid_ <= 0)
136   Завершает вызов без значения
137 Если (::waitpid(pid_, nullptr, WNOHANG) == 0)
139   Вызывает ::kill(pid_, SIGKILL)
140   Вызывает ::waitpid(pid_, nullptr, 0)
```

<a id="sym-1730940"></a>

## detail::basic_process_handle_fd_or_signal::terminate_if_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 144 · function

```
void detail::basic_process_handle_fd_or_signal::terminate_if_running()
```

AST · строки 144–153

```
146 Если (pid_ <= 0)
147   Завершает вызов без значения
148 Если (::waitpid(pid_, nullptr, WNOHANG) == 0)
150   Вызывает ::kill(pid_, SIGKILL)
151   Вызывает ::waitpid(pid_, nullptr, 0)
```

<a id="sym-1730941"></a>

## detail::basic_process_handle_fd_or_signal::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 155 · function

```
void detail::basic_process_handle_fd_or_signal::wait(native_exit_code_type & exit_status,error_code & ec)
```

AST · строки 155–168

```
157 Если (pid_ <= 0)
158   Завершает вызов без значения
159 Цикл с условием — while (::waitpid(pid_, &exit_status, 0) < 0)
161   Если (errno != EINTR)
163     Записывает в ec значение get_last_error()
164     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1730942"></a>

## detail::basic_process_handle_fd_or_signal::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 170 · function

```
void detail::basic_process_handle_fd_or_signal::wait(native_exit_code_type & exit_status)
```

AST · строки 170–178

```
172 Если (pid_ <= 0)
173   Завершает вызов без значения
174 Объявляет — error_code ec;
175 Вызывает wait(exit_status, ec)
176 Если (ec)
177   Вызывает detail::throw_error(ec, "wait(pid)")
```

<a id="sym-1730943"></a>

## detail::basic_process_handle_fd_or_signal::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 180 · function

```
void detail::basic_process_handle_fd_or_signal::interrupt(error_code & ec)
```

AST · строки 180–186

```
182 Если (pid_ <= 0)
183   Завершает вызов без значения
184 Если (::kill(pid_, SIGINT) == -1)
185   Записывает в ec значение get_last_error()
```

<a id="sym-1730944"></a>

## detail::basic_process_handle_fd_or_signal::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 188 · function

```
void detail::basic_process_handle_fd_or_signal::interrupt()
```

AST · строки 188–196

```
190 Если (pid_ <= 0)
191   Завершает вызов без значения
192 Объявляет — error_code ec;
193 Вызывает interrupt(ec)
194 Если (ec)
195   Вызывает detail::throw_error(ec, "interrupt")
```

<a id="sym-1730945"></a>

## detail::basic_process_handle_fd_or_signal::request_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 198 · function

```
void detail::basic_process_handle_fd_or_signal::request_exit(error_code & ec)
```

AST · строки 198–204

```
200 Если (pid_ <= 0)
201   Завершает вызов без значения
202 Если (::kill(pid_, SIGTERM) == -1)
203   Записывает в ec значение get_last_error()
```

<a id="sym-1730946"></a>

## detail::basic_process_handle_fd_or_signal::request_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 206 · function

```
void detail::basic_process_handle_fd_or_signal::request_exit()
```

AST · строки 206–214

```
208 Если (pid_ <= 0)
209   Завершает вызов без значения
210 Объявляет — error_code ec;
211 Вызывает request_exit(ec)
212 Если (ec)
213   Вызывает detail::throw_error(ec, "request_exit")
```

<a id="sym-1730947"></a>

## detail::basic_process_handle_fd_or_signal::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 216 · function

```
void detail::basic_process_handle_fd_or_signal::suspend()
```

AST · строки 216–224

```
218 Если (pid_ <= 0)
219   Завершает вызов без значения
220 Объявляет — error_code ec;
221 Вызывает suspend(ec)
222 Если (ec)
223   Вызывает detail::throw_error(ec, "suspend")
```

<a id="sym-1730948"></a>

## detail::basic_process_handle_fd_or_signal::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 226 · function

```
void detail::basic_process_handle_fd_or_signal::suspend(error_code & ec)
```

AST · строки 226–232

```
228 Если (pid_ <= 0)
229   Завершает вызов без значения
230 Если (::kill(pid_, SIGSTOP) == -1)
231   Записывает в ec значение get_last_error()
```

<a id="sym-1730949"></a>

## detail::basic_process_handle_fd_or_signal::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 234 · function

```
void detail::basic_process_handle_fd_or_signal::resume()
```

AST · строки 234–242

```
236 Если (pid_ <= 0)
237   Завершает вызов без значения
238 Объявляет — error_code ec;
239 Вызывает resume(ec)
240 Если (ec)
241   Вызывает detail::throw_error(ec, "resume")
```

<a id="sym-1730950"></a>

## detail::basic_process_handle_fd_or_signal::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 244 · function

```
void detail::basic_process_handle_fd_or_signal::resume(error_code & ec)
```

AST · строки 244–250

```
246 Если (pid_ <= 0)
247   Завершает вызов без значения
248 Если (::kill(pid_, SIGCONT) == -1)
249   Записывает в ec значение get_last_error()
```

<a id="sym-1730951"></a>

## detail::basic_process_handle_fd_or_signal::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 252 · function

```
void detail::basic_process_handle_fd_or_signal::terminate(native_exit_code_type & exit_status,error_code & ec)
```

AST · строки 252–260

```
254 Если (pid_ <= 0)
255   Завершает вызов без значения
256 Если (::kill(pid_, SIGKILL) == -1)
257   Записывает в ec значение get_last_error()
258 Иначе
259   Вызывает wait(exit_status, ec)
```

<a id="sym-1730952"></a>

## detail::basic_process_handle_fd_or_signal::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 262 · function

```
void detail::basic_process_handle_fd_or_signal::terminate(native_exit_code_type & exit_status)
```

AST · строки 262–270

```
264 Если (pid_ <= 0)
265   Завершает вызов без значения
266 Объявляет — error_code ec;
267 Вызывает terminate(exit_status, ec)
268 Если (ec)
269   Вызывает detail::throw_error(ec, "terminate")
```

<a id="sym-1730953"></a>

## detail::basic_process_handle_fd_or_signal::running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 272 · function

```
bool detail::basic_process_handle_fd_or_signal::running(native_exit_code_type & exit_code,error_code & ec)
```

AST · строки 272–289

```
274 Если (pid_ <= 0)
275   Возвращает false
276 Объявляет — int code = 0;
277 Объявляет — int res = ::waitpid(pid_, &code, WNOHANG);
278 Если (res == -1)
279   Записывает в ec значение get_last_error()
280 Иначе
281   Вызывает ec.clear()
283 Если (process_is_running(res))
284   Возвращает true
285 Иначе
286   Записывает в exit_code значение code
288 Возвращает false
```

<a id="sym-1730954"></a>

## detail::basic_process_handle_fd_or_signal::running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 291 · function

```
bool detail::basic_process_handle_fd_or_signal::running(native_exit_code_type & exit_code)
```

AST · строки 291–301

```
293 Если (pid_ <= 0)
294   Возвращает false
296 Объявляет — error_code ec;
297 Объявляет — bool res = running(exit_code, ec);
298 Если (ec)
299   Вызывает detail::throw_error(ec, "is_running")
300 Возвращает res
```

<a id="sym-1730955"></a>

## detail::basic_process_handle_fd_or_signal::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 303 · function

```
bool detail::basic_process_handle_fd_or_signal::is_open() const
```

Результат определяет оператор != для левого операнда pid_ и правого операнда -1.

AST · строки 303–306

```
305 Возвращает pid_ != -1
```

<a id="sym-1730956"></a>

## detail::basic_process_handle_fd_or_signal::async_wait_op_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 324 · function

```
void detail::basic_process_handle_fd_or_signal::async_wait_op_::operator ()(Self && self)
```

AST · строки 324–328

```
326 Вызывает self.reset_cancellation_state(asio::enable_total_cancellation())
327 Вызывает (*this)(std::move(self), error_code{})
```

<a id="sym-1730957"></a>

## detail::basic_process_handle_fd_or_signal::async_wait_op_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 331 · function

```
void detail::basic_process_handle_fd_or_signal::async_wait_op_::operator ()(Self && self,error_code ec,int=0)
```

AST · строки 331–375

```
333 Объявляет — native_exit_code_type exit_code{};
334 Объявляет — int wait_res = -1;
335 Если (pid_ <= 0)
336   Записывает в ec значение net::error::bad_descriptor
337 Иначе
339   Записывает в wait_res значение ::waitpid(pid_, &exit_code, WNOHANG)
340   Если (wait_res == -1)
341     Записывает в ec значение get_last_error()
344 Если (!ec && (wait_res == 0))
346   Записывает в needs_post значение false
347   Если (descriptor.is_open())
348     Вызывает descriptor.async_wait( net::posix::descriptor_base::wait_read, std::move(self))
351   Иначе
352     Вызывает handle.async_wait(std::move(self))
353   Завершает вызов без значения
356 Операция — struct completer { error_code ec; native_exit_code_type code; typename std::decay<Self>::type self; void operator()() { self.complete(ec, code); } }
368 Объявляет — const auto exec = self.get_executor();
369 Объявляет — completer cpl{ec, exit_code, std::move(self)};
370 Если (needs_post)
371   Вызывает net::post(exec, std::move(cpl))
372 Иначе
373   Вызывает net::dispatch(exec, std::move(cpl))
```

<a id="sym-1730958"></a>

## detail::basic_process_handle_fd_or_signal::async_wait_op_::operator ()::completer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 362 · function

```
void detail::basic_process_handle_fd_or_signal::async_wait_op_::operator ()::completer::operator ()()
```

Передаёт управление self.complete с аргументами ec, code. Сам вызов записан как отдельная инструкция.

AST · строки 362–365

```
364 Вызывает self.complete(ec, code)
```

<a id="sym-1730959"></a>

## detail::basic_process_handle_fd_or_signal::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_fd_or_signal.hpp, строка 380 · function

```
decltype(net::async_compose<WaitHandler,void (error_code,native_exit_code_type)> (async_wait_op_{descriptor_, signal_set_, pid_},handler,descriptor_)) detail::basic_process_handle_fd_or_signal::async_wait(WaitHandler && handler=net::default_completion_token_t<executor_type> ())
```

AST · строки 380–386

```
384 Возвращает net::async_compose<WaitHandler, void(error_code, native_exit_code_type)>( async_wait_op_{descriptor_, signal_set_, pid_}, handler, descriptor_)
```

<a id="sym-1730960"></a>

## detail::basic_process_handle_signal::native_handle_type::native_handle_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 42 · prototype

```
detail::basic_process_handle_signal::native_handle_type::native_handle_type()
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1730961"></a>

## detail::basic_process_handle_signal::native_handle_type::native_handle_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 43 · prototype

```
detail::basic_process_handle_signal::native_handle_type::native_handle_type(const native_handle_type &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1730962"></a>

## detail::basic_process_handle_signal::native_handle_type::~native_handle_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 44 · prototype

```
detail::basic_process_handle_signal::native_handle_type::~native_handle_type()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1730963"></a>

## detail::basic_process_handle_signal::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 49 · function

```
executor_type detail::basic_process_handle_signal::get_executor()
```

Возвращает результат signal_set_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–50

```
50 Возвращает signal_set_.get_executor()
```

<a id="sym-1730964"></a>

## detail::basic_process_handle_signal::basic_process_handle_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 61 · function

```
detail::basic_process_handle_signal::basic_process_handle_signal(ExecutionContext & context,typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value>::type * =nullptr)
```

AST · строки 61–68

```
66 Инициализирует — : pid_(-1), signal_set_(context, SIGCHLD)
67 Пустое тело функции.
```

<a id="sym-1730965"></a>

## detail::basic_process_handle_signal::basic_process_handle_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 70 · function

```
detail::basic_process_handle_signal::basic_process_handle_signal(Executor executor)
```

AST · строки 70–73

```
71 Инициализирует — : pid_(-1), signal_set_(executor, SIGCHLD)
72 Пустое тело функции.
```

<a id="sym-1730966"></a>

## detail::basic_process_handle_signal::basic_process_handle_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 75 · function

```
detail::basic_process_handle_signal::basic_process_handle_signal(Executor executor,pid_type pid)
```

AST · строки 75–78

```
76 Инициализирует — : pid_(pid), signal_set_(executor, SIGCHLD)
77 Пустое тело функции.
```

<a id="sym-1730967"></a>

## detail::basic_process_handle_signal::basic_process_handle_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 80 · function

```
detail::basic_process_handle_signal::basic_process_handle_signal(basic_process_handle_signal && handle)
```

AST · строки 80–84

```
81 Инициализирует — : pid_(handle.pid_), signal_set_(handle.signal_set_.get_executor(), SIGCHLD)
83 Записывает в handle.pid_ значение -1
```

<a id="sym-1730968"></a>

## detail::basic_process_handle_signal::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 86 · function

```
basic_process_handle_signal & detail::basic_process_handle_signal::operator =(basic_process_handle_signal && handle)
```

Границы Ctags · строки 86–94

```
88 Записывает в pid_ значение handle.id()
89 Вызывает signal_set_.~basic_signal_set()
90 Операция — using ss = net::basic_signal_set<Executor>;
91 Операция — new (&signal_set_) ss(handle.get_executor(), SIGCHLD)
92 Записывает в handle.pid_ значение -1
93 Возвращает *this
```

<a id="sym-1730969"></a>

## detail::basic_process_handle_signal::basic_process_handle_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 98 · function

```
detail::basic_process_handle_signal::basic_process_handle_signal(basic_process_handle_signal<Executor1> && handle)
```

AST · строки 98–102

```
99 Инициализирует — : pid_(handle.pid_), signal_set_(Executor1(handle.signal_set_.get_executor()), SIGCHLD)
101 Записывает в handle.pid_ значение -1
```

<a id="sym-1730970"></a>

## detail::basic_process_handle_signal::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 104 · function

```
pid_type detail::basic_process_handle_signal::id() const
```

AST · строки 104–104

```
104 Возвращает pid_
```

<a id="sym-1730971"></a>

## detail::basic_process_handle_signal::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 105 · function

```
native_handle_type detail::basic_process_handle_signal::native_handle()
```

AST · строки 105–105

```
105 Возвращает {}
```

<a id="sym-1730972"></a>

## detail::basic_process_handle_signal::terminate_if_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 107 · function

```
void detail::basic_process_handle_signal::terminate_if_running(error_code &)
```

Передаёт управление terminate_if_running без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает terminate_if_running()
```

<a id="sym-1730973"></a>

## detail::basic_process_handle_signal::terminate_if_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 112 · function

```
void detail::basic_process_handle_signal::terminate_if_running()
```

AST · строки 112–121

```
114 Если (pid_ <= 0)
115   Завершает вызов без значения
116 Если (::waitpid(pid_, nullptr, WNOHANG) == 0)
118   Вызывает ::kill(pid_, SIGKILL)
119   Вызывает ::waitpid(pid_, nullptr, 0)
```

<a id="sym-1730974"></a>

## detail::basic_process_handle_signal::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 123 · function

```
void detail::basic_process_handle_signal::wait(native_exit_code_type & exit_status,error_code & ec)
```

AST · строки 123–135

```
125 Если (pid_ <= 0)
126   Завершает вызов без значения
127 Цикл с условием — while (::waitpid(pid_, &exit_status, 0) < 0)
129   Если (errno != EINTR)
131     Записывает в ec значение get_last_error()
132     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1730975"></a>

## detail::basic_process_handle_signal::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 137 · function

```
void detail::basic_process_handle_signal::wait(native_exit_code_type & exit_status)
```

AST · строки 137–145

```
139 Если (pid_ <= 0)
140   Завершает вызов без значения
141 Объявляет — error_code ec;
142 Вызывает wait(exit_status, ec)
143 Если (ec)
144   Вызывает detail::throw_error(ec, "wait(pid)")
```

<a id="sym-1730976"></a>

## detail::basic_process_handle_signal::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 147 · function

```
void detail::basic_process_handle_signal::interrupt(error_code & ec)
```

AST · строки 147–153

```
149 Если (pid_ <= 0)
150   Завершает вызов без значения
151 Если (::kill(pid_, SIGINT) == -1)
152   Записывает в ec значение get_last_error()
```

<a id="sym-1730977"></a>

## detail::basic_process_handle_signal::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 155 · function

```
void detail::basic_process_handle_signal::interrupt()
```

AST · строки 155–163

```
157 Если (pid_ <= 0)
158   Завершает вызов без значения
159 Объявляет — error_code ec;
160 Вызывает interrupt(ec)
161 Если (ec)
162   Вызывает detail::throw_error(ec, "interrupt")
```

<a id="sym-1730978"></a>

## detail::basic_process_handle_signal::request_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 165 · function

```
void detail::basic_process_handle_signal::request_exit(error_code & ec)
```

AST · строки 165–171

```
167 Если (pid_ <= 0)
168   Завершает вызов без значения
169 Если (::kill(pid_, SIGTERM) == -1)
170   Записывает в ec значение get_last_error()
```

<a id="sym-1730979"></a>

## detail::basic_process_handle_signal::request_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 173 · function

```
void detail::basic_process_handle_signal::request_exit()
```

AST · строки 173–181

```
175 Если (pid_ <= 0)
176   Завершает вызов без значения
177 Объявляет — error_code ec;
178 Вызывает request_exit(ec)
179 Если (ec)
180   Вызывает detail::throw_error(ec, "request_exit")
```

<a id="sym-1730980"></a>

## detail::basic_process_handle_signal::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 183 · function

```
void detail::basic_process_handle_signal::suspend()
```

AST · строки 183–191

```
185 Если (pid_ <= 0)
186   Завершает вызов без значения
187 Объявляет — error_code ec;
188 Вызывает suspend(ec)
189 Если (ec)
190   Вызывает detail::throw_error(ec, "suspend")
```

<a id="sym-1730981"></a>

## detail::basic_process_handle_signal::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 193 · function

```
void detail::basic_process_handle_signal::suspend(error_code & ec)
```

AST · строки 193–199

```
195 Если (pid_ <= 0)
196   Завершает вызов без значения
197 Если (::kill(pid_, SIGSTOP) == -1)
198   Записывает в ec значение get_last_error()
```

<a id="sym-1730982"></a>

## detail::basic_process_handle_signal::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 201 · function

```
void detail::basic_process_handle_signal::resume()
```

AST · строки 201–209

```
203 Если (pid_ <= 0)
204   Завершает вызов без значения
205 Объявляет — error_code ec;
206 Вызывает resume(ec)
207 Если (ec)
208   Вызывает detail::throw_error(ec, "resume")
```

<a id="sym-1730983"></a>

## detail::basic_process_handle_signal::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 211 · function

```
void detail::basic_process_handle_signal::resume(error_code & ec)
```

AST · строки 211–217

```
213 Если (pid_ <= 0)
214   Завершает вызов без значения
215 Если (::kill(pid_, SIGCONT) == -1)
216   Записывает в ec значение get_last_error()
```

<a id="sym-1730984"></a>

## detail::basic_process_handle_signal::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 219 · function

```
void detail::basic_process_handle_signal::terminate(native_exit_code_type & exit_status,error_code & ec)
```

AST · строки 219–227

```
221 Если (pid_ <= 0)
222   Завершает вызов без значения
223 Если (::kill(pid_, SIGKILL) == -1)
224   Записывает в ec значение get_last_error()
225 Иначе
226   Вызывает wait(exit_status, ec)
```

<a id="sym-1730985"></a>

## detail::basic_process_handle_signal::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 229 · function

```
void detail::basic_process_handle_signal::terminate(native_exit_code_type & exit_status)
```

AST · строки 229–237

```
231 Если (pid_ <= 0)
232   Завершает вызов без значения
233 Объявляет — error_code ec;
234 Вызывает terminate(exit_status, ec)
235 Если (ec)
236   Вызывает detail::throw_error(ec, "terminate")
```

<a id="sym-1730986"></a>

## detail::basic_process_handle_signal::running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 239 · function

```
bool detail::basic_process_handle_signal::running(native_exit_code_type & exit_code,error_code & ec)
```

AST · строки 239–253

```
241 Если (pid_ <= 0)
242   Возвращает false
243 Объявляет — int code = 0;
244 Объявляет — int res = ::waitpid(pid_, &code, WNOHANG);
245 Если (res == -1)
246   Записывает в ec значение get_last_error()
248 Если (res == 0)
249   Возвращает true
250 Иначе
251   Записывает в exit_code значение code
252 Возвращает false
```

<a id="sym-1730987"></a>

## detail::basic_process_handle_signal::running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 255 · function

```
bool detail::basic_process_handle_signal::running(native_exit_code_type & exit_code)
```

AST · строки 255–265

```
257 Если (pid_ <= 0)
258   Возвращает false
260 Объявляет — error_code ec;
261 Объявляет — bool res = running(exit_code, ec);
262 Если (ec)
263   Вызывает detail::throw_error(ec, "is_running")
264 Возвращает res
```

<a id="sym-1730988"></a>

## detail::basic_process_handle_signal::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 267 · function

```
bool detail::basic_process_handle_signal::is_open() const
```

Результат определяет оператор != для левого операнда pid_ и правого операнда -1.

AST · строки 267–270

```
269 Возвращает pid_ != -1
```

<a id="sym-1730989"></a>

## detail::basic_process_handle_signal::async_wait_op_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 284 · function

```
void detail::basic_process_handle_signal::async_wait_op_::operator ()(Self && self)
```

AST · строки 284–290

```
286 Вызывает self.reset_cancellation_state(asio::enable_total_cancellation())
287 Вызывает handle.async_wait(std::move(self))
288 Вызывает handle.cancel()
```

<a id="sym-1730990"></a>

## detail::basic_process_handle_signal::async_wait_op_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 293 · function

```
void detail::basic_process_handle_signal::async_wait_op_::operator ()(Self && self,error_code ec,int sig)
```

AST · строки 293–332

```
295 Если (ec == net::error::operation_aborted && self.get_cancellation_state().cancelled() == net::cancellation_type::none)
298   Вызывает ec.clear()
300 Объявляет — native_exit_code_type exit_code = -1;
301 Объявляет — int wait_res = -1;
303 Если (pid_ <= 0)
304   Записывает в ec значение net::error::bad_descriptor
305 Иначе
305   Если (!ec)
307     Записывает в wait_res значение ::waitpid(pid_, &exit_code, WNOHANG)
308     Если (wait_res == -1)
309       Записывает в ec значение get_last_error()
312 Если (!ec && (wait_res == 0))
314   Вызывает handle.async_wait(std::move(self))
315   Завершает вызов без значения
318 Операция — struct completer { error_code ec; native_exit_code_type code; typename std::decay<Self>::type self; void operator()() { self.complete(ec, code); } }
330 Объявляет — const auto exec = self.get_executor();
331 Вызывает net::dispatch(exec, completer{ec, exit_code, std::move(self)})
```

<a id="sym-1730991"></a>

## detail::basic_process_handle_signal::async_wait_op_::operator ()::completer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 324 · function

```
void detail::basic_process_handle_signal::async_wait_op_::operator ()::completer::operator ()()
```

Передаёт управление self.complete с аргументами ec, code. Сам вызов записан как отдельная инструкция.

AST · строки 324–327

```
326 Вызывает self.complete(ec, code)
```

<a id="sym-1730992"></a>

## detail::basic_process_handle_signal::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_signal.hpp, строка 337 · function

```
decltype(net::async_compose<WaitHandler,void (error_code,native_exit_code_type)> (async_wait_op_{signal_set_, pid_},handler,signal_set_)) detail::basic_process_handle_signal::async_wait(WaitHandler && handler=net::default_completion_token_t<executor_type> ())
```

AST · строки 337–343

```
341 Возвращает net::async_compose<WaitHandler, void(error_code, native_exit_code_type)>( async_wait_op_{signal_set_, pid_}, handler, signal_set_)
```

<a id="sym-1730993"></a>

## detail::get_exit_code_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 29 · prototype

```
BOOST_PROCESS_V2_DECL void detail::get_exit_code_(void * handle,native_exit_code_type & exit_code,error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 148](symbols-1732.md#sym-1731018) · [строка 304](symbols-1732.md#sym-1731035)

<a id="sym-1730994"></a>

## detail::open_process_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 30 · prototype

```
BOOST_PROCESS_V2_DECL void * detail::open_process_(pid_type pid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730995"></a>

## detail::terminate_if_running_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 31 · prototype

```
BOOST_PROCESS_V2_DECL void detail::terminate_if_running_(void * handle)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 133](symbols-1732.md#sym-1731016) · [строка 138](symbols-1732.md#sym-1731017)

<a id="sym-1730996"></a>

## detail::check_handle_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 32 · prototype

```
BOOST_PROCESS_V2_DECL bool detail::check_handle_(void * handle,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730997"></a>

## detail::check_pid_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 33 · prototype

```
BOOST_PROCESS_V2_DECL bool detail::check_pid_(pid_type pid_,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1730998"></a>

## detail::interrupt_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 34 · prototype

```
BOOST_PROCESS_V2_DECL void detail::interrupt_(pid_type pid_,error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 165](symbols-1732.md#sym-1731020)

<a id="sym-1730999"></a>

## detail::suspend_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 35 · prototype

```
BOOST_PROCESS_V2_DECL void detail::suspend_(void * handle,error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 193](symbols-1732.md#sym-1731024)

<a id="sym-1731000"></a>

## detail::resume_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 36 · prototype

```
BOOST_PROCESS_V2_DECL void detail::resume_(void * handle,error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 206](symbols-1732.md#sym-1731026)

