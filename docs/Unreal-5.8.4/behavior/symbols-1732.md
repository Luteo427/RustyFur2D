# Записи 1731001–1732000

[По модулям](README.md) · [Предыдущий том](symbols-1731.md) · [Следующий том](symbols-1733.md)

<a id="sym-1731001"></a>

## detail::terminate_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 37 · prototype

```
BOOST_PROCESS_V2_DECL void detail::terminate_(void * handle,error_code & ec,native_exit_code_type & exit_code)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 222](symbols-1732.md#sym-1731028)

<a id="sym-1731002"></a>

## detail::request_exit_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 38 · prototype

```
BOOST_PROCESS_V2_DECL void detail::request_exit_(pid_type pid_,error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 180](symbols-1732.md#sym-1731022)

<a id="sym-1731003"></a>

## detail::check_running_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 39 · prototype

```
BOOST_PROCESS_V2_DECL void detail::check_running_(void * handle,error_code & ec,native_exit_code_type & exit_status)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 243](symbols-1732.md#sym-1731030)

<a id="sym-1731004"></a>

## detail::basic_process_handle_win::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 49 · function

```
executor_type detail::basic_process_handle_win::get_executor()
```

Возвращает результат handle_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–50

```
50 Возвращает handle_.get_executor()
```

<a id="sym-1731005"></a>

## detail::basic_process_handle_win::basic_process_handle_win

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 61 · function

```
detail::basic_process_handle_win::basic_process_handle_win(ExecutionContext & context,typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value>::type=0)
```

AST · строки 61–68

```
66 Инициализирует — : pid_(0), handle_(context)
67 Пустое тело функции.
```

<a id="sym-1731006"></a>

## detail::basic_process_handle_win::basic_process_handle_win

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 70 · function

```
detail::basic_process_handle_win::basic_process_handle_win(Executor executor)
```

AST · строки 70–73

```
71 Инициализирует — : pid_(0), handle_(executor)
72 Пустое тело функции.
```

<a id="sym-1731007"></a>

## detail::basic_process_handle_win::basic_process_handle_win

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 75 · function

```
detail::basic_process_handle_win::basic_process_handle_win(Executor executor,pid_type pid)
```

AST · строки 75–78

```
76 Инициализирует — : pid_(pid), handle_(executor, detail::open_process_(pid))
77 Пустое тело функции.
```

<a id="sym-1731008"></a>

## detail::basic_process_handle_win::basic_process_handle_win

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 80 · function

```
detail::basic_process_handle_win::basic_process_handle_win(Executor executor,pid_type pid,native_handle_type process_handle)
```

AST · строки 80–83

```
81 Инициализирует — : pid_(pid), handle_(executor, process_handle)
82 Пустое тело функции.
```

<a id="sym-1731009"></a>

## detail::basic_process_handle_win::basic_process_handle_win

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 87 · function

```
detail::basic_process_handle_win::basic_process_handle_win(basic_process_handle_win<Executor1> && other)
```

AST · строки 87–91

```
88 Инициализирует — : pid_(other.pid_), handle_(std::move(other.handle_))
90 Записывает в other.pid_ значение static_cast<DWORD>(-1)
```

<a id="sym-1731010"></a>

## detail::basic_process_handle_win::basic_process_handle_win

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 93 · function

```
detail::basic_process_handle_win::basic_process_handle_win(basic_process_handle_win && other)
```

AST · строки 93–97

```
94 Инициализирует — : pid_(other.pid_), handle_(std::move(other.handle_))
96 Записывает в other.pid_ значение static_cast<DWORD>(-1)
```

<a id="sym-1731011"></a>

## detail::basic_process_handle_win::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 99 · function

```
basic_process_handle_win & detail::basic_process_handle_win::operator =(basic_process_handle_win && other)
```

Границы Ctags · строки 99–105

```
101 Записывает в pid_ значение other.pid_
102 Записывает в handle_ значение std::move(other.handle_)
103 Записывает в other.pid_ значение static_cast<DWORD>(-1)
104 Возвращает *this
```

<a id="sym-1731012"></a>

## detail::basic_process_handle_win::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 108 · function

```
basic_process_handle_win & detail::basic_process_handle_win::operator =(basic_process_handle_win<Executor1> && other)
```

Границы Ctags · строки 108–114

```
110 Записывает в pid_ значение other.pid_
111 Записывает в handle_ значение std::move(other.handle_)
112 Записывает в other.pid_ значение static_cast<DWORD>(-1)
113 Возвращает *this
```

<a id="sym-1731013"></a>

## detail::basic_process_handle_win::~basic_process_handle_win

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 116 · function

```
detail::basic_process_handle_win::~basic_process_handle_win()
```

AST · строки 116–123

```
118 Если (handle_.is_open())
120   Объявляет — error_code ec;
121   Вызывает handle_.close(ec)
```

<a id="sym-1731014"></a>

## detail::basic_process_handle_win::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 125 · function

```
native_handle_type detail::basic_process_handle_win::native_handle()
```

Возвращает результат handle_.native_handle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–126

```
126 Возвращает handle_.native_handle()
```

<a id="sym-1731015"></a>

## detail::basic_process_handle_win::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 128 · function

```
pid_type detail::basic_process_handle_win::id() const
```

AST · строки 128–129

```
129 Возвращает pid_
```

<a id="sym-1731016"></a>

## detail::basic_process_handle_win::terminate_if_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 131 · function

```
void detail::basic_process_handle_win::terminate_if_running(error_code &)
```

AST · строки 131–134

```
133 Вызывает detail::terminate_if_running_(handle_.native_handle())
```

<a id="sym-1731017"></a>

## detail::basic_process_handle_win::terminate_if_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 136 · function

```
void detail::basic_process_handle_win::terminate_if_running()
```

AST · строки 136–139

```
138 Вызывает detail::terminate_if_running_(handle_.native_handle())
```

<a id="sym-1731018"></a>

## detail::basic_process_handle_win::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 141 · function

```
void detail::basic_process_handle_win::wait(native_exit_code_type & exit_status,error_code & ec)
```

AST · строки 141–149

```
143 Если (!detail::check_handle_(handle_.native_handle(), ec))
144   Завершает вызов без значения
146 Вызывает handle_.wait(ec)
147 Если (!ec)
148   Вызывает detail::get_exit_code_(handle_.native_handle(), exit_status, ec)
```

<a id="sym-1731019"></a>

## detail::basic_process_handle_win::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 152 · function

```
void detail::basic_process_handle_win::wait(native_exit_code_type & exit_status)
```

AST · строки 152–158

```
154 Объявляет — error_code ec;
155 Вызывает wait(exit_status, ec)
156 Если (ec)
157   Вызывает detail::throw_error(ec, "wait(pid)")
```

<a id="sym-1731020"></a>

## detail::basic_process_handle_win::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 160 · function

```
void detail::basic_process_handle_win::interrupt(error_code & ec)
```

AST · строки 160–166

```
162 Если (!detail::check_pid_(pid_, ec))
163   Завершает вызов без значения
165 Вызывает detail::interrupt_(pid_, ec)
```

<a id="sym-1731021"></a>

## detail::basic_process_handle_win::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 168 · function

```
void detail::basic_process_handle_win::interrupt()
```

AST · строки 168–174

```
170 Объявляет — error_code ec;
171 Вызывает interrupt(ec)
172 Если (ec)
173   Вызывает detail::throw_error(ec, "interrupt")
```

<a id="sym-1731022"></a>

## detail::basic_process_handle_win::request_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 176 · function

```
void detail::basic_process_handle_win::request_exit(error_code & ec)
```

AST · строки 176–181

```
178 Если (!detail::check_pid_(pid_, ec))
179   Завершает вызов без значения
180 Вызывает detail::request_exit_(pid_, ec)
```

<a id="sym-1731023"></a>

## detail::basic_process_handle_win::request_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 183 · function

```
void detail::basic_process_handle_win::request_exit()
```

AST · строки 183–189

```
185 Объявляет — error_code ec;
186 Вызывает request_exit(ec)
187 Если (ec)
188   Вызывает detail::throw_error(ec, "request_exit")
```

<a id="sym-1731024"></a>

## detail::basic_process_handle_win::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 191 · function

```
void detail::basic_process_handle_win::suspend(error_code & ec)
```

AST · строки 191–194

```
193 Вызывает detail::suspend_(handle_.native_handle(), ec)
```

<a id="sym-1731025"></a>

## detail::basic_process_handle_win::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 196 · function

```
void detail::basic_process_handle_win::suspend()
```

AST · строки 196–202

```
198 Объявляет — error_code ec;
199 Вызывает suspend(ec)
200 Если (ec)
201   Вызывает detail::throw_error(ec, "suspend")
```

<a id="sym-1731026"></a>

## detail::basic_process_handle_win::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 204 · function

```
void detail::basic_process_handle_win::resume(error_code & ec)
```

AST · строки 204–207

```
206 Вызывает detail::resume_(handle_.native_handle(), ec)
```

<a id="sym-1731027"></a>

## detail::basic_process_handle_win::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 209 · function

```
void detail::basic_process_handle_win::resume()
```

AST · строки 209–215

```
211 Объявляет — error_code ec;
212 Вызывает resume(ec)
213 Если (ec)
214   Вызывает detail::throw_error(ec, "resume")
```

<a id="sym-1731028"></a>

## detail::basic_process_handle_win::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 217 · function

```
void detail::basic_process_handle_win::terminate(native_exit_code_type & exit_status,error_code & ec)
```

AST · строки 217–226

```
219 Если (!detail::check_handle_(handle_.native_handle(), ec))
220   Завершает вызов без значения
222 Вызывает detail::terminate_(handle_.native_handle(), ec, exit_status)
223 Если (!ec)
224   Вызывает wait(exit_status, ec)
```

<a id="sym-1731029"></a>

## detail::basic_process_handle_win::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 228 · function

```
void detail::basic_process_handle_win::terminate(native_exit_code_type & exit_status)
```

AST · строки 228–234

```
230 Объявляет — error_code ec;
231 Вызывает terminate(exit_status, ec)
232 Если (ec)
233   Вызывает detail::throw_error(ec, "terminate")
```

<a id="sym-1731030"></a>

## detail::basic_process_handle_win::running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 236 · function

```
bool detail::basic_process_handle_win::running(native_exit_code_type & exit_code,error_code & ec)
```

AST · строки 236–253

```
238 Если (!detail::check_handle_(handle_.native_handle(), ec))
239   Возвращает false
241 Объявляет — native_exit_code_type code;
243 Вызывает detail::check_running_(handle_.native_handle(), ec, code)
244 Если (ec)
245   Возвращает false
247 Если (process_is_running(code))
248   Возвращает true
249 Иначе
250   Записывает в exit_code значение code
252 Возвращает false
```

<a id="sym-1731031"></a>

## detail::basic_process_handle_win::running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 255 · function

```
bool detail::basic_process_handle_win::running(native_exit_code_type & exit_code)
```

AST · строки 255–262

```
257 Объявляет — error_code ec;
258 Объявляет — bool res = running(exit_code, ec);
259 Если (ec)
260   Вызывает detail::throw_error(ec, "is_running")
261 Возвращает res
```

<a id="sym-1731032"></a>

## detail::basic_process_handle_win::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 264 · function

```
bool detail::basic_process_handle_win::is_open() const
```

Возвращает результат handle_.is_open без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает handle_.is_open()
```

<a id="sym-1731033"></a>

## detail::basic_process_handle_win::async_wait_op_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 280 · function

```
void detail::basic_process_handle_win::async_wait_op_::operator ()(Self && self)
```

AST · строки 280–294

```
283 Вызывает self.reset_cancellation_state(asio::enable_total_cancellation())
284 Объявляет — auto sl = self.get_cancellation_state().slot();
285 Объявляет — auto & h = handle;
286 Если (sl.is_connected())
287   Вызывает sl.assign( [&h](asio::cancellation_type ct) { error_code ec; h.cancel(ec); })
293 Вызывает handle.async_wait(std::move(self))
```

<a id="sym-1731034"></a>

## detail::basic_process_handle_win::async_wait_op_::operator ()::__anoncc9dd0db0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 289 · function

```
detail::basic_process_handle_win::async_wait_op_::operator ()::__anoncc9dd0db0102(asio::cancellation_type ct)
```

Лямбда AST · строки 289–292

```
288 Захват лямбды — [&h]
290 Объявляет — error_code ec;
291 Вызывает h.cancel(ec)
```

<a id="sym-1731035"></a>

## detail::basic_process_handle_win::async_wait_op_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 297 · function

```
void detail::basic_process_handle_win::async_wait_op_::operator ()(Self && self,error_code ec)
```

AST · строки 297–306

```
299 Объявляет — native_exit_code_type exit_code{};
300 Если (ec == asio::error::operation_aborted && !self.get_cancellation_state().cancelled())
301   Возвращает handle.async_wait(std::move(self))
303 Если (!ec)
304   Вызывает detail::get_exit_code_(handle.native_handle(), exit_code, ec)
305 Вызывает std::move(self).complete(ec, exit_code)
```

<a id="sym-1731036"></a>

## detail::basic_process_handle_win::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/process_handle_windows.hpp, строка 311 · function

```
decltype(net::async_compose<WaitHandler,void (error_code,native_exit_code_type)> (async_wait_op_{handle_},handler,handle_)) detail::basic_process_handle_win::async_wait(WaitHandler && handler=net::default_completion_token_t<executor_type> ())
```

AST · строки 311–318

```
315 Возвращает net::async_compose<WaitHandler, void(error_code, native_exit_code_type)>( async_wait_op_{handle_}, handler, handle_ )
```

<a id="sym-1731037"></a>

## detail::do_throw_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/throw_error.hpp, строка 14 · prototype

```
BOOST_PROCESS_V2_DECL void detail::do_throw_error(const error_code & err)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 20](symbols-1732.md#sym-1731039) · [строка 26](symbols-1732.md#sym-1731040)

<a id="sym-1731038"></a>

## detail::do_throw_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/throw_error.hpp, строка 15 · prototype

```
BOOST_PROCESS_V2_DECL void detail::do_throw_error(const error_code & err,const char * location)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 20](symbols-1732.md#sym-1731039) · [строка 26](symbols-1732.md#sym-1731040)

<a id="sym-1731039"></a>

## detail::throw_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/throw_error.hpp, строка 17 · function

```
void detail::throw_error(const error_code & err)
```

AST · строки 17–21

```
19 Если (err)
20   Вызывает do_throw_error(err)
```

<a id="sym-1731040"></a>

## detail::throw_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/throw_error.hpp, строка 23 · function

```
void detail::throw_error(const error_code & err,const char * location)
```

AST · строки 23–27

```
25 Если (err)
26   Вызывает do_throw_error(err, location)
```

<a id="sym-1731041"></a>

## detail::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/throw_exception.hpp, строка 24 · function

```
void detail::throw_exception(const Exception & e)
```

AST · строки 24–27

```
26 Выбрасывает исключение — throw e;
```

<a id="sym-1731042"></a>

## detail::size_as_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/utf8.hpp, строка 16 · prototype

```
BOOST_PROCESS_V2_DECL std::size_t detail::size_as_utf8(const wchar_t * in,std::size_t size,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731043"></a>

## detail::size_as_wide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/utf8.hpp, строка 17 · prototype

```
BOOST_PROCESS_V2_DECL std::size_t detail::size_as_wide(const char * in,std::size_t size,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731044"></a>

## detail::convert_to_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/utf8.hpp, строка 19 · prototype

```
BOOST_PROCESS_V2_DECL std::size_t detail::convert_to_utf8(const wchar_t * in,std::size_t size,char * out,std::size_t max_size,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731045"></a>

## detail::convert_to_wide

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/utf8.hpp, строка 21 · prototype

```
BOOST_PROCESS_V2_DECL std::size_t detail::convert_to_wide(const char * in,std::size_t size,wchar_t * out,std::size_t max_size,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731046"></a>

## detail::conv_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/utf8.hpp, строка 27 · function

```
std::basic_string<CharOut,Traits,Allocator> detail::conv_string(const CharIn * data,std::size_t size,const Allocator allocator=Allocator{})
```

AST · строки 27–32

```
31 Возвращает std::basic_string<CharOut, Traits, Allocator>(data, size, allocator)
```

<a id="sym-1731047"></a>

## detail::conv_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/utf8.hpp, строка 38 · function

```
std::basic_string<CharOut,Traits,Allocator> detail::conv_string(const wchar_t * data,std::size_t size,const Allocator allocator=Allocator{})
```

AST · строки 38–56

```
42 Объявляет — error_code ec;
43 Объявляет — const auto req_size = size_as_utf8(data, size, ec);
44 Если (ec)
45   Вызывает detail::throw_error(ec, "size_as_utf8")
47 Объявляет — std::basic_string<CharOut, Traits, Allocator> res(allocator);
48 Вызывает res.resize(req_size)
50 Объявляет — auto res_size = convert_to_utf8(data, size, &res.front(), req_size, ec);
51 Если (ec)
52   Вызывает detail::throw_error(ec, "convert_to_utf8")
54 Вызывает res.resize(res_size)
55 Возвращает res
```

<a id="sym-1731048"></a>

## detail::conv_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/detail/utf8.hpp, строка 61 · function

```
std::basic_string<CharOut,Traits,Allocator> detail::conv_string(const char * data,std::size_t size,const Allocator allocator=Allocator{})
```

AST · строки 61–79

```
65 Объявляет — error_code ec;
66 Объявляет — const auto req_size = size_as_wide(data, size, ec);
67 Если (ec)
68   Вызывает detail::throw_error(ec, "size_as_wide")
70 Объявляет — std::basic_string<CharOut, Traits, Allocator> res(allocator);
71 Вызывает res.resize(req_size)
73 Объявляет — auto res_size = convert_to_wide(data, size, &res.front(), req_size, ec);
74 Если (ec)
75   Вызывает detail::throw_error(ec, "convert_to_wide")
77 Вызывает res.resize(res_size)
78 Возвращает res
```

<a id="sym-1731049"></a>

## environment::value_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 79 · function

```
value_iterator & environment::value_iterator::operator ++()
```

Границы Ctags · строки 79–87

```
81 Объявляет — const auto delim = view_.find(delimiter);
82 Если (delim != string_view_type::npos)
83   Записывает в view_ значение view_.substr(delim + 1)
84 Иначе
85   Записывает в view_ значение view_.substr(view_.size())
86 Возвращает *this
```

<a id="sym-1731050"></a>

## environment::value_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 89 · function

```
value_iterator environment::value_iterator::operator ++(int)
```

AST · строки 89–94

```
91 Объявляет — auto last = *this;
92 Операция — ++(*this)
93 Возвращает last
```

<a id="sym-1731051"></a>

## environment::value_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 95 · function

```
string_view_type environment::value_iterator::operator *() const
```

AST · строки 95–102

```
97 Объявляет — const auto delim = view_.find(delimiter);
98 Если (delim == string_view_type::npos)
99   Возвращает view_
100 Иначе
101   Возвращает view_.substr(0, delim)
```

<a id="sym-1731052"></a>

## environment::value_iterator::value_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 104 · prototype

```
environment::value_iterator::value_iterator()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731053"></a>

## environment::value_iterator::value_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 105 · prototype

```
environment::value_iterator::value_iterator(const value_iterator &)
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731054"></a>

## environment::value_iterator::value_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 106 · function

```
environment::value_iterator::value_iterator(string_view_type view,std::size_t offset=0u)
```

AST · строки 106–108

```
106 Инициализирует — : view_(view.substr(offset))
107 Пустое тело функции.
```

<a id="sym-1731055"></a>

## environment::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 110 · function

```
bool environment::operator ==(const value_iterator & l,const value_iterator & r)
```

Результат определяет оператор == для левого операнда l.view_ и правого операнда r.view_.

AST · строки 110–110

```
110 Возвращает l.view_ == r.view_
```

<a id="sym-1731056"></a>

## environment::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 111 · function

```
bool environment::operator !=(const value_iterator & l,const value_iterator & r)
```

Результат определяет оператор != для левого операнда l.view_ и правого операнда r.view_.

AST · строки 111–111

```
111 Возвращает l.view_ != r.view_
```

<a id="sym-1731057"></a>

## environment::key_view::key_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 125 · prototype

```
environment::key_view::key_view()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731058"></a>

## environment::key_view::key_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 126 · prototype

```
environment::key_view::key_view(const key_view & p)
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731059"></a>

## environment::key_view::key_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 127 · prototype

```
environment::key_view::key_view(key_view && p)
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731060"></a>

## environment::key_view::key_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 130 · function

```
environment::key_view::key_view(const Source & source)
```

AST · строки 130–130

```
130 Инициализирует — : value_(source)
130 Пустое тело функции.
```

<a id="sym-1731061"></a>

## environment::key_view::key_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 131 · function

```
environment::key_view::key_view(const char_type * p)
```

AST · строки 131–131

```
131 Инициализирует — : value_(p)
131 Пустое тело функции.
```

<a id="sym-1731062"></a>

## environment::key_view::key_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 132 · function

```
environment::key_view::key_view(char_type * p)
```

AST · строки 132–132

```
132 Инициализирует — : value_(p)
132 Пустое тело функции.
```

<a id="sym-1731063"></a>

## environment::key_view::~key_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 134 · prototype

```
environment::key_view::~key_view()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731064"></a>

## environment::key_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 136 · prototype

```
key_view & environment::key_view::operator =(const key_view & p)
```

Явное объявление · строки 136–136

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1731065"></a>

## environment::key_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 137 · prototype

```
key_view & environment::key_view::operator =(key_view && p)
```

Явное объявление · строки 137–137

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1731066"></a>

## environment::key_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 138 · function

```
key_view & environment::key_view::operator =(string_view_type source)
```

Границы Ctags · строки 138–142

```
140 Записывает в value_ значение source
141 Возвращает *this
```

<a id="sym-1731067"></a>

## environment::key_view::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 144 · function

```
void environment::key_view::swap(key_view & other)
```

Передаёт управление std::swap с аргументами value_, other.value_. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает std::swap(value_, other.value_)
```

<a id="sym-1731068"></a>

## environment::key_view::native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 149 · function

```
string_view_type environment::key_view::native() const
```

AST · строки 149–149

```
149 Возвращает value_
```

<a id="sym-1731069"></a>

## environment::key_view::operator string_view_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 151 · function

```
environment::key_view::operator string_view_type() const
```

Возвращает результат native без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 151–151

```
151 Возвращает native()
```

<a id="sym-1731070"></a>

## environment::key_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 153 · function

```
int environment::key_view::compare(const key_view & p) const
```

Возвращает результат value_.compare с аргументами p.value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает value_.compare(p.value_)
```

<a id="sym-1731071"></a>

## environment::key_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 154 · function

```
int environment::key_view::compare(string_view_type str) const
```

Возвращает результат value_.compare с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает value_.compare(str)
```

<a id="sym-1731072"></a>

## environment::key_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 155 · function

```
int environment::key_view::compare(const value_type * s) const
```

Возвращает результат value_.compare с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает value_.compare(s)
```

<a id="sym-1731073"></a>

## environment::key_view::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 160 · function

```
std::basic_string<CharT,Traits,Alloc> environment::key_view::basic_string(const Alloc & alloc=Alloc ()) const
```

AST · строки 160–164

```
162 Возвращает BOOST_PROCESS_V2_NAMESPACE::detail::conv_string<CharT, Traits>( value_.data(), value_.size(), alloc)
```

<a id="sym-1731074"></a>

## environment::key_view::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 166 · function

```
std::string environment::key_view::string() const
```

AST · строки 166–166

```
166 Возвращает basic_string<char>()
```

<a id="sym-1731075"></a>

## environment::key_view::wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 167 · function

```
std::wstring environment::key_view::wstring() const
```

AST · строки 167–167

```
167 Возвращает basic_string<wchar_t>()
```

<a id="sym-1731076"></a>

## environment::key_view::native_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 169 · function

```
string_type environment::key_view::native_string() const
```

AST · строки 169–172

```
171 Возвращает basic_string<char_type, key_char_traits<char_type>>()
```

<a id="sym-1731077"></a>

## environment::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 174 · function

```
bool environment::operator ==(key_view l,key_view r)
```

Результат определяет оператор == для левого операнда l.value_ и правого операнда r.value_.

AST · строки 174–174

```
174 Возвращает l.value_ == r.value_
```

<a id="sym-1731078"></a>

## environment::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 175 · function

```
bool environment::operator !=(key_view l,key_view r)
```

Результат определяет оператор != для левого операнда l.value_ и правого операнда r.value_.

AST · строки 175–175

```
175 Возвращает l.value_ != r.value_
```

<a id="sym-1731079"></a>

## environment::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 176 · function

```
bool environment::operator <=(key_view l,key_view r)
```

Результат определяет оператор <= для левого операнда l.value_ и правого операнда r.value_.

AST · строки 176–176

```
176 Возвращает l.value_ <= r.value_
```

<a id="sym-1731080"></a>

## environment::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 177 · function

```
bool environment::operator >=(key_view l,key_view r)
```

Результат определяет оператор >= для левого операнда l.value_ и правого операнда r.value_.

AST · строки 177–177

```
177 Возвращает l.value_ >= r.value_
```

<a id="sym-1731081"></a>

## environment::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 178 · function

```
bool environment::operator <(key_view l,key_view r)
```

Результат определяет оператор < для левого операнда l.value_ и правого операнда r.value_.

AST · строки 178–178

```
178 Возвращает l.value_ < r.value_
```

<a id="sym-1731082"></a>

## environment::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 179 · function

```
bool environment::operator >(key_view l,key_view r)
```

Результат определяет оператор > для левого операнда l.value_ и правого операнда r.value_.

AST · строки 179–179

```
179 Возвращает l.value_ > r.value_
```

<a id="sym-1731083"></a>

## environment::key_view::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 181 · function

```
bool environment::key_view::empty() const
```

Возвращает результат value_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает value_.empty()
```

<a id="sym-1731084"></a>

## environment::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 185 · function

```
std::basic_ostream<CharT,Traits> & environment::operator <<(std::basic_ostream<CharT,Traits> & os,const key_view & p)
```

AST · строки 185–189

```
187 Операция — os << BOOST_PROCESS_V2_NAMESPACE::quoted(p.basic_string<CharT,Traits>())
188 Возвращает os
```

<a id="sym-1731085"></a>

## environment::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 193 · function

```
std::basic_istream<CharT,Traits> & environment::operator >>(std::basic_istream<CharT,Traits> & is,key_view & p)
```

AST · строки 193–199

```
195 Объявляет — std::basic_string<CharT, Traits> t;
196 Операция — is >> BOOST_PROCESS_V2_NAMESPACE::quoted(t)
197 Записывает в p значение t
198 Возвращает is
```

<a id="sym-1731086"></a>

## environment::key_view::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 200 · function

```
const value_type * environment::key_view::data() const
```

Возвращает результат value_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–200

```
200 Возвращает value_.data()
```

<a id="sym-1731087"></a>

## environment::key_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 201 · function

```
std::size_t environment::key_view::size() const
```

Возвращает результат value_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает value_.size()
```

<a id="sym-1731088"></a>

## environment::value_view::value_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 214 · prototype

```
environment::value_view::value_view()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731089"></a>

## environment::value_view::value_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 215 · prototype

```
environment::value_view::value_view(const value_view & p)
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731090"></a>

## environment::value_view::value_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 216 · prototype

```
environment::value_view::value_view(value_view && p)
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731091"></a>

## environment::value_view::value_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 218 · function

```
environment::value_view::value_view(const Source & source)
```

AST · строки 218–218

```
218 Инициализирует — : value_(source)
218 Пустое тело функции.
```

<a id="sym-1731092"></a>

## environment::value_view::value_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 219 · function

```
environment::value_view::value_view(const char_type * p)
```

AST · строки 219–219

```
219 Инициализирует — : value_(p)
219 Пустое тело функции.
```

<a id="sym-1731093"></a>

## environment::value_view::value_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 220 · function

```
environment::value_view::value_view(char_type * p)
```

AST · строки 220–220

```
220 Инициализирует — : value_(p)
220 Пустое тело функции.
```

<a id="sym-1731094"></a>

## environment::value_view::~value_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 222 · prototype

```
environment::value_view::~value_view()
```

Явное объявление · строки 222–222

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731095"></a>

## environment::value_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 224 · prototype

```
value_view & environment::value_view::operator =(const value_view & p)
```

Явное объявление · строки 224–224

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1731096"></a>

## environment::value_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 225 · prototype

```
value_view & environment::value_view::operator =(value_view && p)
```

Явное объявление · строки 225–225

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1731097"></a>

## environment::value_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 226 · function

```
value_view & environment::value_view::operator =(string_view_type source)
```

Границы Ctags · строки 226–230

```
228 Записывает в value_ значение source
229 Возвращает *this
```

<a id="sym-1731098"></a>

## environment::value_view::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 232 · function

```
void environment::value_view::swap(value_view & other)
```

Передаёт управление std::swap с аргументами value_, other.value_. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает std::swap(value_, other.value_)
```

<a id="sym-1731099"></a>

## environment::value_view::native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 237 · function

```
string_view_type environment::value_view::native() const
```

AST · строки 237–237

```
237 Возвращает value_
```

<a id="sym-1731100"></a>

## environment::value_view::operator string_view_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 239 · function

```
environment::value_view::operator string_view_type() const
```

Возвращает результат native без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 239–239

```
239 Возвращает native()
```

<a id="sym-1731101"></a>

## environment::value_view::operator typename string_view_type::string_view_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 240 · function

```
environment::value_view::operator typename string_view_type::string_view_type() const
```

Границы Ctags · строки 240–240

```
240 Возвращает value_
```

<a id="sym-1731102"></a>

## environment::value_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 242 · function

```
int environment::value_view::compare(const value_view & p) const
```

Возвращает результат value_.compare с аргументами p.value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает value_.compare(p.value_)
```

<a id="sym-1731103"></a>

## environment::value_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 243 · function

```
int environment::value_view::compare(string_view_type str) const
```

Возвращает результат value_.compare с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает value_.compare(str)
```

<a id="sym-1731104"></a>

## environment::value_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 244 · function

```
int environment::value_view::compare(const value_type * s) const
```

Возвращает результат value_.compare с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает value_.compare(s)
```

<a id="sym-1731105"></a>

## environment::value_view::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 249 · function

```
std::basic_string<CharT,Traits,Alloc> environment::value_view::basic_string(const Alloc & alloc=Alloc ()) const
```

AST · строки 249–253

```
251 Возвращает BOOST_PROCESS_V2_NAMESPACE::detail::conv_string<CharT, Traits>( value_.data(), value_.size(), alloc)
```

<a id="sym-1731106"></a>

## environment::value_view::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 255 · function

```
std::string environment::value_view::string() const
```

AST · строки 255–255

```
255 Возвращает basic_string<char>()
```

<a id="sym-1731107"></a>

## environment::value_view::wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 256 · function

```
std::wstring environment::value_view::wstring() const
```

AST · строки 256–256

```
256 Возвращает basic_string<wchar_t>()
```

<a id="sym-1731108"></a>

## environment::value_view::native_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 258 · function

```
string_type environment::value_view::native_string() const
```

AST · строки 258–261

```
260 Возвращает basic_string<char_type, value_char_traits<char_type>>()
```

<a id="sym-1731109"></a>

## environment::value_view::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 263 · function

```
bool environment::value_view::empty() const
```

Возвращает результат value_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает value_.empty()
```

<a id="sym-1731110"></a>

## environment::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 265 · function

```
bool environment::operator ==(value_view l,value_view r)
```

Результат определяет оператор == для левого операнда l.value_ и правого операнда r.value_.

AST · строки 265–265

```
265 Возвращает l.value_ == r.value_
```

<a id="sym-1731111"></a>

## environment::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 266 · function

```
bool environment::operator !=(value_view l,value_view r)
```

Результат определяет оператор != для левого операнда l.value_ и правого операнда r.value_.

AST · строки 266–266

```
266 Возвращает l.value_ != r.value_
```

<a id="sym-1731112"></a>

## environment::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 267 · function

```
bool environment::operator <=(value_view l,value_view r)
```

Результат определяет оператор <= для левого операнда l.value_ и правого операнда r.value_.

AST · строки 267–267

```
267 Возвращает l.value_ <= r.value_
```

<a id="sym-1731113"></a>

## environment::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 268 · function

```
bool environment::operator >=(value_view l,value_view r)
```

Результат определяет оператор >= для левого операнда l.value_ и правого операнда r.value_.

AST · строки 268–268

```
268 Возвращает l.value_ >= r.value_
```

<a id="sym-1731114"></a>

## environment::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 269 · function

```
bool environment::operator <(value_view l,value_view r)
```

Результат определяет оператор < для левого операнда l.value_ и правого операнда r.value_.

AST · строки 269–269

```
269 Возвращает l.value_ < r.value_
```

<a id="sym-1731115"></a>

## environment::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 270 · function

```
bool environment::operator >(value_view l,value_view r)
```

Результат определяет оператор > для левого операнда l.value_ и правого операнда r.value_.

AST · строки 270–270

```
270 Возвращает l.value_ > r.value_
```

<a id="sym-1731116"></a>

## environment::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 275 · function

```
std::basic_ostream<CharT,Traits> & environment::operator <<(std::basic_ostream<CharT,Traits> & os,const value_view & p)
```

AST · строки 275–279

```
277 Операция — os << BOOST_PROCESS_V2_NAMESPACE::quoted(p.basic_string<CharT,Traits>())
278 Возвращает os
```

<a id="sym-1731117"></a>

## environment::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 283 · function

```
std::basic_istream<CharT,Traits> & environment::operator >>(std::basic_istream<CharT,Traits> & is,value_view & p)
```

AST · строки 283–289

```
285 Объявляет — std::basic_string<CharT, Traits> t;
286 Операция — is >> BOOST_PROCESS_V2_NAMESPACE::quoted(t)
287 Записывает в p значение t
288 Возвращает is
```

<a id="sym-1731118"></a>

## environment::value_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 290 · function

```
value_iterator environment::value_view::begin() const
```

AST · строки 290–290

```
290 Возвращает value_iterator(value_.data())
```

<a id="sym-1731119"></a>

## environment::value_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 291 · function

```
value_iterator environment::value_view::end() const
```

AST · строки 291–291

```
291 Возвращает value_iterator(value_.data() , value_.size())
```

<a id="sym-1731120"></a>

## environment::value_view::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 293 · function

```
const char_type * environment::value_view::c_str()
```

Возвращает результат value_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–293

```
293 Возвращает value_.c_str()
```

<a id="sym-1731121"></a>

## environment::value_view::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 294 · function

```
const value_type * environment::value_view::data() const
```

Возвращает результат value_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–294

```
294 Возвращает value_.data()
```

<a id="sym-1731122"></a>

## environment::value_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 295 · function

```
std::size_t environment::value_view::size() const
```

Возвращает результат value_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–295

```
295 Возвращает value_.size()
```

<a id="sym-1731123"></a>

## environment::key_value_pair_view::key_value_pair_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 309 · prototype

```
environment::key_value_pair_view::key_value_pair_view()
```

Явное объявление · строки 309–309

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731124"></a>

## environment::key_value_pair_view::key_value_pair_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 310 · prototype

```
environment::key_value_pair_view::key_value_pair_view(const key_value_pair_view & p)
```

Явное объявление · строки 310–310

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731125"></a>

## environment::key_value_pair_view::key_value_pair_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 311 · prototype

```
environment::key_value_pair_view::key_value_pair_view(key_value_pair_view && p)
```

Явное объявление · строки 311–311

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731126"></a>

## environment::key_value_pair_view::key_value_pair_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 314 · function

```
environment::key_value_pair_view::key_value_pair_view(const Source & source)
```

AST · строки 314–314

```
314 Инициализирует — : value_(source)
314 Пустое тело функции.
```

<a id="sym-1731127"></a>

## environment::key_value_pair_view::key_value_pair_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 316 · function

```
environment::key_value_pair_view::key_value_pair_view(const char_type * p)
```

AST · строки 316–316

```
316 Инициализирует — : value_(p)
316 Пустое тело функции.
```

<a id="sym-1731128"></a>

## environment::key_value_pair_view::key_value_pair_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 317 · function

```
environment::key_value_pair_view::key_value_pair_view(char_type * p)
```

AST · строки 317–317

```
317 Инициализирует — : value_(p)
317 Пустое тело функции.
```

<a id="sym-1731129"></a>

## environment::key_value_pair_view::~key_value_pair_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 320 · prototype

```
environment::key_value_pair_view::~key_value_pair_view()
```

Явное объявление · строки 320–320

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731130"></a>

## environment::key_value_pair_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 322 · prototype

```
key_value_pair_view & environment::key_value_pair_view::operator =(const key_value_pair_view & p)
```

Явное объявление · строки 322–322

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1731131"></a>

## environment::key_value_pair_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 323 · prototype

```
key_value_pair_view & environment::key_value_pair_view::operator =(key_value_pair_view && p)
```

Явное объявление · строки 323–323

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1731132"></a>

## environment::key_value_pair_view::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 325 · function

```
void environment::key_value_pair_view::swap(key_value_pair_view & other)
```

Передаёт управление std::swap с аргументами value_, other.value_. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает std::swap(value_, other.value_)
```

<a id="sym-1731133"></a>

## environment::key_value_pair_view::native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 330 · function

```
string_view_type environment::key_value_pair_view::native() const
```

AST · строки 330–330

```
330 Возвращает value_
```

<a id="sym-1731134"></a>

## environment::key_value_pair_view::operator string_view_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 332 · function

```
environment::key_value_pair_view::operator string_view_type() const
```

Возвращает результат native без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 332–332

```
332 Возвращает native()
```

<a id="sym-1731135"></a>

## environment::key_value_pair_view::operator typename string_view_type::string_view_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 333 · function

```
environment::key_value_pair_view::operator typename string_view_type::string_view_type() const
```

Границы Ctags · строки 333–333

```
333 Возвращает value_
```

<a id="sym-1731136"></a>

## environment::key_value_pair_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 335 · function

```
int environment::key_value_pair_view::compare(key_value_pair_view p) const
```

AST · строки 335–341

```
337 Объявляет — const auto c = key().compare(p.key());
338 Если (c != 0)
339   Возвращает c
340 Возвращает value().compare(p.value())
```

<a id="sym-1731137"></a>

## environment::key_value_pair_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 342 · function

```
int environment::key_value_pair_view::compare(const string_type & str) const
```

AST · строки 342–345

```
344 Возвращает compare(key_value_pair_view(str))
```

<a id="sym-1731138"></a>

## environment::key_value_pair_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 346 · function

```
int environment::key_value_pair_view::compare(string_view_type str) const
```

AST · строки 346–350

```
348 Объявляет — string_type st(str.data(), str.size());
349 Возвращает compare(st)
```

<a id="sym-1731139"></a>

## environment::key_value_pair_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 351 · function

```
int environment::key_value_pair_view::compare(const value_type * s) const
```

AST · строки 351–354

```
353 Возвращает compare(key_value_pair_view(s))
```

<a id="sym-1731140"></a>

## environment::key_value_pair_view::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 358 · function

```
std::basic_string<CharT,Traits,Alloc> environment::key_value_pair_view::basic_string(const Alloc & alloc=Alloc ()) const
```

AST · строки 358–361

```
360 Возвращает BOOST_PROCESS_V2_NAMESPACE::detail::conv_string<CharT, Traits>(value_.begin(), value_.size(), alloc)
```

<a id="sym-1731141"></a>

## environment::key_value_pair_view::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 363 · function

```
std::string environment::key_value_pair_view::string() const
```

AST · строки 363–363

```
363 Возвращает basic_string<char>()
```

<a id="sym-1731142"></a>

## environment::key_value_pair_view::wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 364 · function

```
std::wstring environment::key_value_pair_view::wstring() const
```

AST · строки 364–364

```
364 Возвращает basic_string<wchar_t>()
```

<a id="sym-1731143"></a>

## environment::key_value_pair_view::native_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 366 · function

```
string_type environment::key_value_pair_view::native_string() const
```

AST · строки 366–369

```
368 Возвращает basic_string<char_type>()
```

<a id="sym-1731144"></a>

## environment::key_value_pair_view::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 371 · function

```
bool environment::key_value_pair_view::empty() const
```

Возвращает результат value_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–371

```
371 Возвращает value_.empty()
```

<a id="sym-1731145"></a>

## environment::key_value_pair_view::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 373 · function

```
key_view environment::key_value_pair_view::key() const
```

AST · строки 373–384

```
375 Объявляет — auto eq = value_.find(equality_sign);
376 Если (eq == 0)
378   Объявляет — auto eq2 = value_.find(equality_sign, 1);
379   Если (eq2 != string_type::npos)
380     Записывает в eq значение eq2
382 Объявляет — const auto res = native().substr(0, eq == string_view_type::npos ? value_.size() : eq);
383 Возвращает key_view::string_view_type(res.data(), res.size())
```

<a id="sym-1731146"></a>

## environment::key_value_pair_view::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 385 · function

```
value_view environment::key_value_pair_view::value() const
```

AST · строки 385–395

```
387 Объявляет — auto eq = value_.find(equality_sign);
388 Если (eq == 0)
390   Объявляет — auto eq2 = value_.find(equality_sign, 1);
391   Если (eq2 != string_type::npos)
392     Записывает в eq значение eq2
394 Возвращает environment::value_view(native().substr(eq + 1))
```

<a id="sym-1731147"></a>

## environment::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 397 · function

```
bool environment::operator ==(key_value_pair_view l,key_value_pair_view r)
```

AST · строки 397–397

```
397 Возвращает l.compare(r) == 0
```

<a id="sym-1731148"></a>

## environment::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 398 · function

```
bool environment::operator !=(key_value_pair_view l,key_value_pair_view r)
```

AST · строки 398–398

```
398 Возвращает l.compare(r) != 0
```

<a id="sym-1731149"></a>

## environment::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 399 · function

```
bool environment::operator <=(key_value_pair_view l,key_value_pair_view r)
```

AST · строки 399–399

```
399 Возвращает l.compare(r) <= 0
```

<a id="sym-1731150"></a>

## environment::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 400 · function

```
bool environment::operator >=(key_value_pair_view l,key_value_pair_view r)
```

AST · строки 400–400

```
400 Возвращает l.compare(r) >= 0
```

<a id="sym-1731151"></a>

## environment::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 401 · function

```
bool environment::operator <(key_value_pair_view l,key_value_pair_view r)
```

AST · строки 401–401

```
401 Возвращает l.compare(r) < 0
```

<a id="sym-1731152"></a>

## environment::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 402 · function

```
bool environment::operator >(key_value_pair_view l,key_value_pair_view r)
```

AST · строки 402–402

```
402 Возвращает l.compare(r) > 0
```

<a id="sym-1731153"></a>

## environment::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 407 · function

```
std::basic_ostream<CharT,Traits> & environment::operator <<(std::basic_ostream<CharT,Traits> & os,const key_value_pair_view & p)
```

AST · строки 407–411

```
409 Операция — os << BOOST_PROCESS_V2_NAMESPACE::quoted(p.basic_string<CharT,Traits>())
410 Возвращает os
```

<a id="sym-1731154"></a>

## environment::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 415 · function

```
std::basic_istream<CharT,Traits> & environment::operator >>(std::basic_istream<CharT,Traits> & is,key_value_pair_view & p)
```

AST · строки 415–421

```
417 Объявляет — std::basic_string<CharT, Traits> t;
418 Операция — is >> BOOST_PROCESS_V2_NAMESPACE::quoted(t)
419 Записывает в p значение t
420 Возвращает is
```

<a id="sym-1731155"></a>

## environment::key_value_pair_view::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 424 · prototype

```
conditional<Idx==0u,BOOST_PROCESS_V2_NAMESPACE::environment::key_view,BOOST_PROCESS_V2_NAMESPACE::environment::value_view>::type environment::key_value_pair_view::get() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1731156"></a>

## environment::key_value_pair_view::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 426 · function

```
const value_type * environment::key_value_pair_view::c_str() const
```

Возвращает результат value_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 426–429

```
428 Возвращает value_.data()
```

<a id="sym-1731157"></a>

## environment::key_value_pair_view::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 430 · function

```
const value_type * environment::key_value_pair_view::data() const
```

Возвращает результат value_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–430

```
430 Возвращает value_.data()
```

<a id="sym-1731158"></a>

## environment::key_value_pair_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 431 · function

```
std::size_t environment::key_value_pair_view::size() const
```

Возвращает результат value_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–431

```
431 Возвращает value_.size()
```

<a id="sym-1731159"></a>

## environment::key_value_pair_view::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 439 · function

```
key_view environment::key_value_pair_view::get() const
```

Возвращает результат key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 439–442

```
441 Возвращает key()
```

<a id="sym-1731160"></a>

## environment::key_value_pair_view::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 445 · function

```
value_view environment::key_value_pair_view::get() const
```

Возвращает результат value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 445–448

```
447 Возвращает value()
```

<a id="sym-1731161"></a>

## environment::detail::hash_step

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 454 · function

```
std::size_t environment::detail::hash_step(std::size_t prev,Char c,std::char_traits<Char>)
```

AST · строки 454–457

```
456 Возвращает prev ^ (c << 1)
```

<a id="sym-1731162"></a>

## environment::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 461 · function

```
std::size_t environment::hash_value(const key_view & value)
```

AST · строки 461–467

```
463 Объявляет — std::size_t hash = 0u;
464 Цикл — for (auto c = value.data(); *c != *v2::detail::null_char_(*c); c++)
465   Записывает в hash значение detail::hash_step(hash, *c, key_view::traits_type{})
466 Возвращает hash
```

<a id="sym-1731163"></a>

## environment::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 470 · function

```
std::size_t environment::hash_value(const BOOST_PROCESS_V2_NAMESPACE::environment::value_view & value)
```

AST · строки 470–476

```
472 Объявляет — std::size_t hash = 0u;
473 Цикл — for (auto c = value.data(); *c != *v2::detail::null_char_(*c); c++)
474   Записывает в hash значение detail::hash_step(hash, *c, value_view::traits_type{})
475 Возвращает hash
```

<a id="sym-1731164"></a>

## environment::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 479 · function

```
std::size_t environment::hash_value(const BOOST_PROCESS_V2_NAMESPACE::environment::key_value_pair_view & value)
```

AST · строки 479–485

```
481 Объявляет — std::size_t hash = 0u;
482 Цикл — for (auto c = value.data(); *c != *v2::detail::null_char_(*c); c++)
483   Записывает в hash значение detail::hash_step(hash, *c, key_value_pair_view::traits_type{})
484 Возвращает hash
```

<a id="sym-1731165"></a>

## environment::key::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 495 · function

```
environment::key::key()
```

AST · строки 495–495

```
495 Пустое тело функции.
```

<a id="sym-1731166"></a>

## environment::key::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 496 · prototype

```
environment::key::key(const key & p)
```

Явное объявление · строки 496–496

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731167"></a>

## environment::key::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 497 · prototype

```
environment::key::key(key && p)
```

Явное объявление · строки 497–497

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731168"></a>

## environment::key::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 498 · function

```
environment::key::key(const string_type & source)
```

AST · строки 498–498

```
498 Инициализирует — : value_(source)
498 Пустое тело функции.
```

<a id="sym-1731169"></a>

## environment::key::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 499 · function

```
environment::key::key(string_type && source)
```

AST · строки 499–499

```
499 Инициализирует — : value_(std::move(source))
499 Пустое тело функции.
```

<a id="sym-1731170"></a>

## environment::key::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 500 · function

```
environment::key::key(const value_type * raw)
```

AST · строки 500–500

```
500 Инициализирует — : value_(raw)
500 Пустое тело функции.
```

<a id="sym-1731171"></a>

## environment::key::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 501 · function

```
environment::key::key(value_type * raw)
```

AST · строки 501–501

```
501 Инициализирует — : value_(raw)
501 Пустое тело функции.
```

<a id="sym-1731172"></a>

## environment::key::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 503 · function

```
environment::key::key(key_view kv)
```

AST · строки 503–503

```
503 Инициализирует — : value_(kv.native_string())
503 Пустое тело функции.
```

<a id="sym-1731173"></a>

## environment::key::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 516 · function

```
environment::key::key(const typename conditional<is_same<value_type,char>::value,wchar_t,char>::type * raw)
```

AST · строки 516–520

```
517 Инициализирует — : value_(BOOST_PROCESS_V2_NAMESPACE::detail::conv_string<char_type, traits_type>( raw, std::char_traits<std::decay<std::remove_pointer<decltype(raw)>::type>::type>::length(raw)))
519 Пустое тело функции.
```

<a id="sym-1731174"></a>

## environment::key::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 523 · function

```
environment::key::key(InputIt first,InputIt last)
```

AST · строки 523–526

```
524 Инициализирует — : key(std::basic_string<typename std::iterator_traits<typename std::decay<InputIt>::type>::value_type>(first, last))
525 Пустое тело функции.
```

<a id="sym-1731175"></a>

## environment::key::~key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 528 · prototype

```
environment::key::~key()
```

Явное объявление · строки 528–528

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731176"></a>

## environment::key::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 530 · prototype

```
key & environment::key::operator =(const key & p)
```

Явное объявление · строки 530–530

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1731177"></a>

## environment::key::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 531 · function

```
key & environment::key::operator =(key && p)
```

Границы Ctags · строки 531–535

```
533 Записывает в value_ значение std::move(p.value_)
534 Возвращает *this
```

<a id="sym-1731178"></a>

## environment::key::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 536 · function

```
key & environment::key::operator =(string_type && source)
```

Границы Ctags · строки 536–540

```
538 Записывает в value_ значение std::move(source)
539 Возвращает *this
```

<a id="sym-1731179"></a>

## environment::key::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 542 · function

```
key & environment::key::operator =(const Source & source)
```

Границы Ctags · строки 542–546

```
544 Записывает в value_ значение BOOST_PROCESS_V2_NAMESPACE::detail::conv_string<char_type, traits_type>(source.data(), source.size())
545 Возвращает *this
```

<a id="sym-1731180"></a>

## environment::key::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 548 · function

```
key & environment::key::assign(string_type && source)
```

Границы Ctags · строки 548–552

```
550 Записывает в value_ значение std::move(source)
551 Возвращает *this
```

<a id="sym-1731181"></a>

## environment::key::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 554 · function

```
key & environment::key::assign(const Source & source)
```

Границы Ctags · строки 554–558

```
556 Записывает в value_ значение BOOST_PROCESS_V2_NAMESPACE::detail::conv_string<char_type, traits_type>(source.data(), source.size())
557 Возвращает *this
```

<a id="sym-1731182"></a>

## environment::key::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 561 · function

```
key & environment::key::assign(InputIt first,InputIt last)
```

Границы Ctags · строки 561–565

```
564 Возвращает assign(std::basic_string<typename std::iterator_traits<typename std::decay<InputIt>::type>::value_type>(first, last))
```

<a id="sym-1731183"></a>

## environment::key::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 567 · function

```
void environment::key::clear()
```

Передаёт управление value_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 567–567

```
567 Вызывает value_.clear()
```

<a id="sym-1731184"></a>

## environment::key::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 569 · function

```
void environment::key::swap(key & other)
```

Передаёт управление std::swap с аргументами value_, other.value_. Сам вызов записан как отдельная инструкция.

AST · строки 569–572

```
571 Вызывает std::swap(value_, other.value_)
```

<a id="sym-1731185"></a>

## environment::key::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 574 · function

```
const value_type * environment::key::c_str() const
```

Возвращает результат value_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–574

```
574 Возвращает value_.c_str()
```

<a id="sym-1731186"></a>

## environment::key::native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 575 · function

```
const string_type & environment::key::native() const
```

Границы Ctags · строки 575–575

```
575 Возвращает value_
```

<a id="sym-1731187"></a>

## environment::key::native_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 576 · function

```
string_view_type environment::key::native_view() const
```

AST · строки 576–576

```
576 Возвращает value_
```

<a id="sym-1731188"></a>

## environment::key::operator string_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 578 · function

```
environment::key::operator string_type() const
```

Возвращает результат native без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 578–578

```
578 Возвращает native()
```

<a id="sym-1731189"></a>

## environment::key::operator string_view_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 579 · function

```
environment::key::operator string_view_type() const
```

Возвращает результат native_view без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 579–579

```
579 Возвращает native_view()
```

<a id="sym-1731190"></a>

## environment::key::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 581 · function

```
int environment::key::compare(const key & p) const
```

Возвращает результат value_.compare с аргументами p.value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 581–581

```
581 Возвращает value_.compare(p.value_)
```

<a id="sym-1731191"></a>

## environment::key::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 582 · function

```
int environment::key::compare(const string_type & str) const
```

Возвращает результат value_.compare с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–582

```
582 Возвращает value_.compare(str)
```

<a id="sym-1731192"></a>

## environment::key::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 583 · function

```
int environment::key::compare(string_view_type str) const
```

AST · строки 583–583

```
583 Возвращает -str.compare(value_)
```

<a id="sym-1731193"></a>

## environment::key::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 584 · function

```
int environment::key::compare(const value_type * s) const
```

Возвращает результат value_.compare с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 584–584

```
584 Возвращает value_.compare(s)
```

<a id="sym-1731194"></a>

## environment::key::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 589 · function

```
std::basic_string<CharT,Traits,Alloc> environment::key::basic_string(const Alloc & alloc=Alloc ()) const
```

AST · строки 589–593

```
591 Возвращает BOOST_PROCESS_V2_NAMESPACE::detail::conv_string<CharT, Traits>( value_.data(), value_.size(), alloc)
```

<a id="sym-1731195"></a>

## environment::key::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 596 · function

```
std::string environment::key::string() const
```

AST · строки 596–596

```
596 Возвращает basic_string<char>()
```

<a id="sym-1731196"></a>

## environment::key::wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 597 · function

```
std::wstring environment::key::wstring() const
```

AST · строки 597–597

```
597 Возвращает basic_string<wchar_t>()
```

<a id="sym-1731197"></a>

## environment::key::native_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 599 · function

```
const string_type & environment::key::native_string() const
```

Границы Ctags · строки 599–602

```
601 Возвращает value_
```

<a id="sym-1731198"></a>

## environment::key::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 604 · function

```
bool environment::key::empty() const
```

Возвращает результат value_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–604

```
604 Возвращает value_.empty()
```

<a id="sym-1731199"></a>

## environment::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 606 · function

```
bool environment::operator ==(const key & l,const key & r)
```

Результат определяет оператор == для левого операнда l.value_ и правого операнда r.value_.

AST · строки 606–606

```
606 Возвращает l.value_ == r.value_
```

<a id="sym-1731200"></a>

## environment::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 607 · function

```
bool environment::operator !=(const key & l,const key & r)
```

Результат определяет оператор != для левого операнда l.value_ и правого операнда r.value_.

AST · строки 607–607

```
607 Возвращает l.value_ != r.value_
```

<a id="sym-1731201"></a>

## environment::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 608 · function

```
bool environment::operator <=(const key & l,const key & r)
```

Результат определяет оператор <= для левого операнда l.value_ и правого операнда r.value_.

AST · строки 608–608

```
608 Возвращает l.value_ <= r.value_
```

<a id="sym-1731202"></a>

## environment::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 609 · function

```
bool environment::operator >=(const key & l,const key & r)
```

Результат определяет оператор >= для левого операнда l.value_ и правого операнда r.value_.

AST · строки 609–609

```
609 Возвращает l.value_ >= r.value_
```

<a id="sym-1731203"></a>

## environment::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 610 · function

```
bool environment::operator <(const key & l,const key & r)
```

Результат определяет оператор < для левого операнда l.value_ и правого операнда r.value_.

AST · строки 610–610

```
610 Возвращает l.value_ < r.value_
```

<a id="sym-1731204"></a>

## environment::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 611 · function

```
bool environment::operator >(const key & l,const key & r)
```

Результат определяет оператор > для левого операнда l.value_ и правого операнда r.value_.

AST · строки 611–611

```
611 Возвращает l.value_ > r.value_
```

<a id="sym-1731205"></a>

## environment::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 615 · function

```
std::basic_ostream<CharT,Traits> & environment::operator <<(std::basic_ostream<CharT,Traits> & os,const key & p)
```

AST · строки 615–619

```
617 Операция — os << BOOST_PROCESS_V2_NAMESPACE::quoted(p.basic_string<CharT,Traits>())
618 Возвращает os
```

<a id="sym-1731206"></a>

## environment::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 623 · function

```
std::basic_istream<CharT,Traits> & environment::operator >>(std::basic_istream<CharT,Traits> & is,key & p)
```

AST · строки 623–629

```
625 Объявляет — std::basic_string<CharT, Traits> t;
626 Операция — is >> BOOST_PROCESS_V2_NAMESPACE::quoted(t)
627 Записывает в p значение t
628 Возвращает is
```

<a id="sym-1731207"></a>

## environment::key::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 630 · function

```
const value_type * environment::key::data() const
```

Возвращает результат value_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–630

```
630 Возвращает value_.data()
```

<a id="sym-1731208"></a>

## environment::key::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 631 · function

```
std::size_t environment::key::size() const
```

Возвращает результат value_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–631

```
631 Возвращает value_.size()
```

<a id="sym-1731209"></a>

## environment::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 647 · function

```
std::enable_if<((std::is_same<T,key>::value||std::is_same<T,key_view>::value)&& std::is_convertible<const U &,key_view>::value)||((std::is_same<U,key>::value||std::is_same<U,key_view>::value)&& std::is_convertible<const T &,key_view>::value),bool>::type environment::operator ==(const T & l,const U & r)
```

AST · строки 647–647

```
647 Возвращает key_view(l) == key_view(r)
```

<a id="sym-1731210"></a>

## environment::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 657 · function

```
std::enable_if<((std::is_same<T,key>::value||std::is_same<T,key_view>::value)&& std::is_convertible<const U &,key_view>::value)||((std::is_same<U,key>::value||std::is_same<U,key_view>::value)&& std::is_convertible<const T &,key_view>::value),bool>::type environment::operator !=(const T & l,const U & r)
```

AST · строки 657–657

```
657 Возвращает key_view(l) != key_view(r)
```

<a id="sym-1731211"></a>

## environment::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 667 · function

```
std::enable_if<((std::is_same<T,key>::value||std::is_same<T,key_view>::value)&& std::is_convertible<const U &,key_view>::value)||((std::is_same<U,key>::value||std::is_same<U,key_view>::value)&& std::is_convertible<const T &,key_view>::value),bool>::type environment::operator <=(const T & l,const U & r)
```

AST · строки 667–667

```
667 Возвращает key_view(l) <= key_view(r)
```

<a id="sym-1731212"></a>

## environment::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 677 · function

```
std::enable_if<((std::is_same<T,key>::value||std::is_same<T,key_view>::value)&& std::is_convertible<const U &,key_view>::value)||((std::is_same<U,key>::value||std::is_same<U,key_view>::value)&& std::is_convertible<const T &,key_view>::value),bool>::type environment::operator <(const T & l,const U & r)
```

AST · строки 677–677

```
677 Возвращает key_view(l) < key_view(r)
```

<a id="sym-1731213"></a>

## environment::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 687 · function

```
std::enable_if<((std::is_same<T,key>::value||std::is_same<T,key_view>::value)&& std::is_convertible<const U &,key_view>::value)||((std::is_same<U,key>::value||std::is_same<U,key_view>::value)&& std::is_convertible<const T &,key_view>::value),bool>::type environment::operator >=(const T & l,const U & r)
```

AST · строки 687–687

```
687 Возвращает key_view(l) >= key_view(r)
```

<a id="sym-1731214"></a>

## environment::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 697 · function

```
std::enable_if<((std::is_same<T,key>::value||std::is_same<T,key_view>::value)&& std::is_convertible<const U &,key_view>::value)||((std::is_same<U,key>::value||std::is_same<U,key_view>::value)&& std::is_convertible<const T &,key_view>::value),bool>::type environment::operator >(const T & l,const U & r)
```

AST · строки 697–697

```
697 Возвращает key_view(l) > key_view(r)
```

<a id="sym-1731215"></a>

## environment::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 702 · prototype

```
bool environment::operator ==(const value_view &,const value_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731216"></a>

## environment::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 703 · prototype

```
bool environment::operator !=(const value_view &,const value_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731217"></a>

## environment::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 704 · prototype

```
bool environment::operator <=(const value_view &,const value_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731218"></a>

## environment::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 705 · prototype

```
bool environment::operator <(const value_view &,const value_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731219"></a>

## environment::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 706 · prototype

```
bool environment::operator >(const value_view &,const value_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731220"></a>

## environment::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 707 · prototype

```
bool environment::operator >=(const value_view &,const value_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731221"></a>

## environment::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 719 · function

```
environment::value::value()
```

AST · строки 719–719

```
719 Пустое тело функции.
```

<a id="sym-1731222"></a>

## environment::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 720 · prototype

```
environment::value::value(const value & p)
```

Явное объявление · строки 720–720

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731223"></a>

## environment::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 722 · function

```
environment::value::value(const string_type & source)
```

AST · строки 722–722

```
722 Инициализирует — : value_(source)
722 Пустое тело функции.
```

<a id="sym-1731224"></a>

## environment::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 723 · function

```
environment::value::value(string_type && source)
```

AST · строки 723–723

```
723 Инициализирует — : value_(std::move(source))
723 Пустое тело функции.
```

<a id="sym-1731225"></a>

## environment::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 724 · function

```
environment::value::value(const value_type * raw)
```

AST · строки 724–724

```
724 Инициализирует — : value_(raw)
724 Пустое тело функции.
```

<a id="sym-1731226"></a>

## environment::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 725 · function

```
environment::value::value(value_type * raw)
```

AST · строки 725–725

```
725 Инициализирует — : value_(raw)
725 Пустое тело функции.
```

<a id="sym-1731227"></a>

## environment::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 727 · function

```
environment::value::value(value_view kv)
```

AST · строки 727–727

```
727 Инициализирует — : value_(kv.c_str())
727 Пустое тело функции.
```

<a id="sym-1731228"></a>

## environment::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 738 · function

```
environment::value::value(const typename conditional<is_same<value_type,char>::value,wchar_t,char>::type * raw)
```

AST · строки 738–742

```
739 Инициализирует — : value_(BOOST_PROCESS_V2_NAMESPACE::detail::conv_string<char_type, traits_type>( raw, std::char_traits<std::decay<std::remove_pointer<decltype(raw)>::type>::type>::length(raw)))
741 Пустое тело функции.
```

<a id="sym-1731229"></a>

## environment::value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 745 · function

```
environment::value::value(InputIt first,InputIt last)
```

AST · строки 745–748

```
746 Инициализирует — : value(std::basic_string<typename std::iterator_traits<typename std::decay<InputIt>::type>::value_type>(first, last))
747 Пустое тело функции.
```

<a id="sym-1731230"></a>

## environment::value::~value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 750 · prototype

```
environment::value::~value()
```

Явное объявление · строки 750–750

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731231"></a>

## environment::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 752 · prototype

```
value & environment::value::operator =(const value & p)
```

Явное объявление · строки 752–752

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1731232"></a>

## environment::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 753 · function

```
value & environment::value::operator =(value && p)
```

Границы Ctags · строки 753–757

```
755 Записывает в value_ значение std::move(p.value_)
756 Возвращает *this
```

<a id="sym-1731233"></a>

## environment::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 758 · function

```
value & environment::value::operator =(string_type && source)
```

Границы Ctags · строки 758–762

```
760 Записывает в value_ значение std::move(source)
761 Возвращает *this
```

<a id="sym-1731234"></a>

## environment::value::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 764 · function

```
value & environment::value::operator =(const Source & source)
```

Границы Ctags · строки 764–769

```
766 Записывает в value_ значение BOOST_PROCESS_V2_NAMESPACE::detail::conv_string<char_type, traits_type>( source.data(), source.size())
768 Возвращает *this
```

<a id="sym-1731235"></a>

## environment::value::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 771 · function

```
value & environment::value::assign(string_type && source)
```

Границы Ctags · строки 771–775

```
773 Записывает в value_ значение std::move(source)
774 Возвращает *this
```

<a id="sym-1731236"></a>

## environment::value::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 777 · function

```
value & environment::value::assign(const Source & source)
```

Границы Ctags · строки 777–782

```
779 Записывает в value_ значение BOOST_PROCESS_V2_NAMESPACE::detail::conv_string<char_type, traits_type>( source.data(), source.size())
781 Возвращает *this
```

<a id="sym-1731237"></a>

## environment::value::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 785 · function

```
value & environment::value::assign(InputIt first,InputIt last)
```

Границы Ctags · строки 785–788

```
787 Возвращает assign(std::basic_string<typename std::iterator_traits<typename std::decay<InputIt>::type>::value_type>(first, last))
```

<a id="sym-1731238"></a>

## environment::value::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 790 · function

```
void environment::value::push_back(const value & sv)
```

AST · строки 790–793

```
792 Обновляет (value_ += delimiter) операцией += с sv
```

<a id="sym-1731239"></a>

## environment::value::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 795 · function

```
void environment::value::clear()
```

Передаёт управление value_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 795–795

```
795 Вызывает value_.clear()
```

<a id="sym-1731240"></a>

## environment::value::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 797 · function

```
void environment::value::swap(value & other)
```

Передаёт управление std::swap с аргументами value_, other.value_. Сам вызов записан как отдельная инструкция.

AST · строки 797–800

```
799 Вызывает std::swap(value_, other.value_)
```

<a id="sym-1731241"></a>

## environment::value::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 802 · function

```
const value_type * environment::value::c_str() const
```

Возвращает результат value_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 802–802

```
802 Возвращает value_.c_str()
```

<a id="sym-1731242"></a>

## environment::value::native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 803 · function

```
const string_type & environment::value::native() const
```

Границы Ctags · строки 803–803

```
803 Возвращает value_
```

<a id="sym-1731243"></a>

## environment::value::native_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 804 · function

```
string_view_type environment::value::native_view() const
```

AST · строки 804–804

```
804 Возвращает value_
```

<a id="sym-1731244"></a>

## environment::value::operator string_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 806 · function

```
environment::value::operator string_type() const
```

Возвращает результат native без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 806–806

```
806 Возвращает native()
```

<a id="sym-1731245"></a>

## environment::value::operator string_view_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 807 · function

```
environment::value::operator string_view_type() const
```

Возвращает результат native_view без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 807–807

```
807 Возвращает native_view()
```

<a id="sym-1731246"></a>

## environment::value::operator typename string_view_type::string_view_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 808 · function

```
environment::value::operator typename string_view_type::string_view_type() const
```

Границы Ctags · строки 808–808

```
808 Возвращает value_
```

<a id="sym-1731247"></a>

## environment::value::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 810 · function

```
int environment::value::compare(const value & p) const
```

Возвращает результат value_.compare с аргументами p.value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 810–810

```
810 Возвращает value_.compare(p.value_)
```

<a id="sym-1731248"></a>

## environment::value::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 811 · function

```
int environment::value::compare(const string_type & str) const
```

Возвращает результат value_.compare с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 811–811

```
811 Возвращает value_.compare(str)
```

<a id="sym-1731249"></a>

## environment::value::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 812 · function

```
int environment::value::compare(string_view_type str) const
```

AST · строки 812–812

```
812 Возвращает -str.compare(value_)
```

<a id="sym-1731250"></a>

## environment::value::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 813 · function

```
int environment::value::compare(const value_type * s) const
```

Возвращает результат value_.compare с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 813–813

```
813 Возвращает value_.compare(s)
```

<a id="sym-1731251"></a>

## environment::value::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 818 · function

```
std::basic_string<CharT,Traits,Alloc> environment::value::basic_string(const Alloc & alloc=Alloc ()) const
```

AST · строки 818–822

```
820 Возвращает BOOST_PROCESS_V2_NAMESPACE::detail::conv_string<CharT, Traits>( value_.data(), value_.size(),alloc)
```

<a id="sym-1731252"></a>

## environment::value::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 824 · function

```
std::string environment::value::string() const
```

AST · строки 824–824

```
824 Возвращает basic_string<char>()
```

<a id="sym-1731253"></a>

## environment::value::wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 825 · function

```
std::wstring environment::value::wstring() const
```

AST · строки 825–825

```
825 Возвращает basic_string<wchar_t>()
```

<a id="sym-1731254"></a>

## environment::value::native_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 828 · function

```
const string_type & environment::value::native_string() const
```

Границы Ctags · строки 828–831

```
830 Возвращает value_
```

<a id="sym-1731255"></a>

## environment::value::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 833 · function

```
bool environment::value::empty() const
```

Возвращает результат value_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 833–833

```
833 Возвращает value_.empty()
```

<a id="sym-1731256"></a>

## environment::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 835 · function

```
bool environment::operator ==(const value & l,const value & r)
```

Результат определяет оператор == для левого операнда l.value_ и правого операнда r.value_.

AST · строки 835–835

```
835 Возвращает l.value_ == r.value_
```

<a id="sym-1731257"></a>

## environment::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 836 · function

```
bool environment::operator !=(const value & l,const value & r)
```

Результат определяет оператор != для левого операнда l.value_ и правого операнда r.value_.

AST · строки 836–836

```
836 Возвращает l.value_ != r.value_
```

<a id="sym-1731258"></a>

## environment::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 837 · function

```
bool environment::operator <=(const value & l,const value & r)
```

Результат определяет оператор <= для левого операнда l.value_ и правого операнда r.value_.

AST · строки 837–837

```
837 Возвращает l.value_ <= r.value_
```

<a id="sym-1731259"></a>

## environment::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 838 · function

```
bool environment::operator >=(const value & l,const value & r)
```

Результат определяет оператор >= для левого операнда l.value_ и правого операнда r.value_.

AST · строки 838–838

```
838 Возвращает l.value_ >= r.value_
```

<a id="sym-1731260"></a>

## environment::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 839 · function

```
bool environment::operator <(const value & l,const value & r)
```

Результат определяет оператор < для левого операнда l.value_ и правого операнда r.value_.

AST · строки 839–839

```
839 Возвращает l.value_ < r.value_
```

<a id="sym-1731261"></a>

## environment::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 840 · function

```
bool environment::operator >(const value & l,const value & r)
```

Результат определяет оператор > для левого операнда l.value_ и правого операнда r.value_.

AST · строки 840–840

```
840 Возвращает l.value_ > r.value_
```

<a id="sym-1731262"></a>

## environment::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 844 · function

```
std::basic_ostream<CharT,Traits> & environment::operator <<(std::basic_ostream<CharT,Traits> & os,const value & p)
```

AST · строки 844–848

```
846 Операция — os << BOOST_PROCESS_V2_NAMESPACE::quoted(p.basic_string<CharT,Traits>())
847 Возвращает os
```

<a id="sym-1731263"></a>

## environment::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 852 · function

```
std::basic_istream<CharT,Traits> & environment::operator >>(std::basic_istream<CharT,Traits> & is,value & p)
```

AST · строки 852–858

```
854 Объявляет — std::basic_string<CharT, Traits> t;
855 Операция — is >> BOOST_PROCESS_V2_NAMESPACE::quoted(t)
856 Записывает в p значение t
857 Возвращает is
```

<a id="sym-1731264"></a>

## environment::value::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 860 · function

```
value_iterator environment::value::begin() const
```

AST · строки 860–860

```
860 Возвращает value_iterator(value_.data())
```

<a id="sym-1731265"></a>

## environment::value::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 861 · function

```
value_iterator environment::value::end() const
```

AST · строки 861–861

```
861 Возвращает value_iterator(value_.data(), value_.size())
```

<a id="sym-1731266"></a>

## environment::value::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 862 · function

```
const value_type * environment::value::data() const
```

Возвращает результат value_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 862–862

```
862 Возвращает value_.data()
```

<a id="sym-1731267"></a>

## environment::value::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 863 · function

```
std::size_t environment::value::size() const
```

Возвращает результат value_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 863–863

```
863 Возвращает value_.size()
```

<a id="sym-1731268"></a>

## environment::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 880 · function

```
std::enable_if<((std::is_same<T,value>::value||std::is_same<T,value_view>::value)&& std::is_convertible<const U &,value_view>::value)||((std::is_same<U,value>::value||std::is_same<U,value_view>::value)&& std::is_convertible<const T &,value_view>::value),bool>::type environment::operator ==(const T & l,const U & r)
```

AST · строки 880–880

```
880 Возвращает value_view(l) == value_view(r)
```

<a id="sym-1731269"></a>

## environment::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 890 · function

```
std::enable_if<((std::is_same<T,value>::value||std::is_same<T,value_view>::value)&& std::is_convertible<const U &,value_view>::value)||((std::is_same<U,value>::value||std::is_same<U,value_view>::value)&& std::is_convertible<const T &,value_view>::value),bool>::type environment::operator !=(const T & l,const U & r)
```

AST · строки 890–890

```
890 Возвращает value_view(l) != value_view(r)
```

<a id="sym-1731270"></a>

## environment::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 900 · function

```
std::enable_if<((std::is_same<T,value>::value||std::is_same<T,value_view>::value)&& std::is_convertible<const U &,value_view>::value)||((std::is_same<U,value>::value||std::is_same<U,value_view>::value)&& std::is_convertible<const T &,value_view>::value),bool>::type environment::operator <=(const T & l,const U & r)
```

AST · строки 900–900

```
900 Возвращает value_view(l) <= value_view(r)
```

<a id="sym-1731271"></a>

## environment::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 910 · function

```
std::enable_if<((std::is_same<T,value>::value||std::is_same<T,value_view>::value)&& std::is_convertible<const U &,value_view>::value)||((std::is_same<U,value>::value||std::is_same<U,value_view>::value)&& std::is_convertible<const T &,value_view>::value),bool>::type environment::operator <(const T & l,const U & r)
```

AST · строки 910–910

```
910 Возвращает value_view(l) < value_view(r)
```

<a id="sym-1731272"></a>

## environment::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 920 · function

```
std::enable_if<((std::is_same<T,value>::value||std::is_same<T,value_view>::value)&& std::is_convertible<const U &,value_view>::value)||((std::is_same<U,value>::value||std::is_same<U,value_view>::value)&& std::is_convertible<const T &,value_view>::value),bool>::type environment::operator >=(const T & l,const U & r)
```

AST · строки 920–920

```
920 Возвращает value_view(l) >= value_view(r)
```

<a id="sym-1731273"></a>

## environment::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 930 · function

```
std::enable_if<((std::is_same<T,value>::value||std::is_same<T,value_view>::value)&& std::is_convertible<const U &,value_view>::value)||((std::is_same<U,value>::value||std::is_same<U,value_view>::value)&& std::is_convertible<const T &,value_view>::value),bool>::type environment::operator >(const T & l,const U & r)
```

AST · строки 930–930

```
930 Возвращает value_view(l) > value_view(r)
```

<a id="sym-1731274"></a>

## environment::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 934 · prototype

```
bool environment::operator ==(const value_view &,const value_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731275"></a>

## environment::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 935 · prototype

```
bool environment::operator !=(const value_view &,const value_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731276"></a>

## environment::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 936 · prototype

```
bool environment::operator <=(const value_view &,const value_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731277"></a>

## environment::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 937 · prototype

```
bool environment::operator <(const value_view &,const value_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731278"></a>

## environment::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 938 · prototype

```
bool environment::operator >(const value_view &,const value_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731279"></a>

## environment::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 939 · prototype

```
bool environment::operator >=(const value_view &,const value_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731280"></a>

## environment::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 950 · function

```
environment::key_value_pair::key_value_pair()
```

AST · строки 950–950

```
950 Пустое тело функции.
```

<a id="sym-1731281"></a>

## environment::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 951 · prototype

```
environment::key_value_pair::key_value_pair(const key_value_pair & p)
```

Явное объявление · строки 951–951

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731282"></a>

## environment::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 952 · prototype

```
environment::key_value_pair::key_value_pair(key_value_pair && p)
```

Явное объявление · строки 952–952

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731283"></a>

## environment::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 953 · function

```
environment::key_value_pair::key_value_pair(key_view key,value_view value)
```

AST · строки 953–954

```
953 Инициализирует — : value_(key.basic_string<char_type, traits_type>() + equality_sign + value.basic_string<char_type, traits_type>())
954 Пустое тело функции.
```

<a id="sym-1731284"></a>

## environment::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 956 · function

```
environment::key_value_pair::key_value_pair(key_view key,std::initializer_list<basic_string_view<char_type>> values)
```

AST · строки 956–970

```
958 Объявляет — const auto sz = std::accumulate(values.begin(), values.end(), key.size(), [](std::size_t sz, const basic_string_view<char_type> & str) { return sz + str.size() + 1;});
961 Вызывает value_.reserve(sz)
962 Вызывает value_.append(key.data(), key.size())
963 Обновляет value_ операцией += с equality_sign
964 Перебор — for (auto & value : values)
966   Если (value_.back() != equality_sign)
967     Обновляет value_ операцией += с delimiter
968   Вызывает value_.append(value.data(), value.size())
```

<a id="sym-1731285"></a>

## environment::key_value_pair::key_value_pair::__anon585c911a0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 959 · function

```
environment::key_value_pair::key_value_pair::__anon585c911a0102(std::size_t sz, const basic_string_view<char_type> & str)
```

Лямбда AST · строки 959–959

```
959 Захват лямбды — []
959 Возвращает sz + str.size() + 1
```

<a id="sym-1731286"></a>

## environment::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 972 · function

```
environment::key_value_pair::key_value_pair(const string_type & source)
```

AST · строки 972–972

```
972 Инициализирует — : value_(source)
972 Пустое тело функции.
```

<a id="sym-1731287"></a>

## environment::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 973 · function

```
environment::key_value_pair::key_value_pair(string_type && source)
```

AST · строки 973–973

```
973 Инициализирует — : value_(std::move(source))
973 Пустое тело функции.
```

<a id="sym-1731288"></a>

## environment::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 974 · function

```
environment::key_value_pair::key_value_pair(const value_type * raw)
```

AST · строки 974–974

```
974 Инициализирует — : value_(raw)
974 Пустое тело функции.
```

<a id="sym-1731289"></a>

## environment::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 975 · function

```
environment::key_value_pair::key_value_pair(value_type * raw)
```

AST · строки 975–975

```
975 Инициализирует — : value_(raw)
975 Пустое тело функции.
```

<a id="sym-1731290"></a>

## environment::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 977 · function

```
environment::key_value_pair::key_value_pair(key_value_pair_view kv)
```

AST · строки 977–977

```
977 Инициализирует — : value_(kv.c_str())
977 Пустое тело функции.
```

<a id="sym-1731291"></a>

## environment::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 990 · function

```
environment::key_value_pair::key_value_pair(const std::pair<Key,Value> & kv)
```

AST · строки 990–996

```
994 Инициализирует — : value_(((struct key)(kv.first)).basic_string<char_type, traits_type>() + equality_sign + ((struct value)(kv.second)).basic_string<char_type, traits_type>())
996 Пустое тело функции.
```

<a id="sym-1731292"></a>

## environment::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 998 · function

```
environment::key_value_pair::key_value_pair(const typename conditional<is_same<value_type,char>::value,wchar_t,char>::type * raw)
```

AST · строки 998–1003

```
999 Инициализирует — : value_(BOOST_PROCESS_V2_NAMESPACE::detail::conv_string<char_type, traits_type>( raw, std::char_traits<std::decay<std::remove_pointer<decltype(raw)>::type>::type>::length(raw)))
1002 Пустое тело функции.
```

<a id="sym-1731293"></a>

## environment::key_value_pair::key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1006 · function

```
environment::key_value_pair::key_value_pair(InputIt first,InputIt last)
```

AST · строки 1006–1009

```
1007 Инициализирует — : key_value_pair(std::basic_string<typename std::iterator_traits<typename std::decay<InputIt>::type>::value_type>(first, last))
1008 Пустое тело функции.
```

<a id="sym-1731294"></a>

## environment::key_value_pair::~key_value_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1011 · prototype

```
environment::key_value_pair::~key_value_pair()
```

Явное объявление · строки 1011–1011

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731295"></a>

## environment::key_value_pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1013 · prototype

```
key_value_pair & environment::key_value_pair::operator =(const key_value_pair & p)
```

Явное объявление · строки 1013–1013

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1731296"></a>

## environment::key_value_pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1014 · function

```
key_value_pair & environment::key_value_pair::operator =(key_value_pair && p)
```

Границы Ctags · строки 1014–1018

```
1016 Записывает в value_ значение std::move(p.value_)
1017 Возвращает *this
```

<a id="sym-1731297"></a>

## environment::key_value_pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1019 · function

```
key_value_pair & environment::key_value_pair::operator =(string_type && source)
```

Границы Ctags · строки 1019–1023

```
1021 Записывает в value_ значение std::move(source)
1022 Возвращает *this
```

<a id="sym-1731298"></a>

## environment::key_value_pair::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1025 · function

```
key_value_pair & environment::key_value_pair::operator =(const Source & source)
```

Границы Ctags · строки 1025–1030

```
1027 Записывает в value_ значение BOOST_PROCESS_V2_NAMESPACE::detail::conv_string<char_type, traits_type>( source.data(), source.size())
1029 Возвращает *this
```

<a id="sym-1731299"></a>

## environment::key_value_pair::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1032 · function

```
key_value_pair & environment::key_value_pair::assign(string_type && source)
```

Границы Ctags · строки 1032–1036

```
1034 Записывает в value_ значение std::move(source)
1035 Возвращает *this
```

<a id="sym-1731300"></a>

## environment::key_value_pair::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1038 · function

```
key_value_pair & environment::key_value_pair::assign(const Source & source)
```

Границы Ctags · строки 1038–1043

```
1040 Записывает в value_ значение BOOST_PROCESS_V2_NAMESPACE::detail::conv_string<char_type, traits_type>( source.data(), source.size())
1042 Возвращает *this
```

<a id="sym-1731301"></a>

## environment::key_value_pair::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1047 · function

```
key_value_pair & environment::key_value_pair::assign(InputIt first,InputIt last)
```

Границы Ctags · строки 1047–1050

```
1049 Возвращает assign(std::basic_string<typename std::iterator_traits<typename std::decay<InputIt>::type>::value_type>(first, last))
```

<a id="sym-1731302"></a>

## environment::key_value_pair::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1052 · function

```
void environment::key_value_pair::clear()
```

Передаёт управление value_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1052–1052

```
1052 Вызывает value_.clear()
```

<a id="sym-1731303"></a>

## environment::key_value_pair::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1054 · function

```
void environment::key_value_pair::swap(key_value_pair & other)
```

Передаёт управление std::swap с аргументами value_, other.value_. Сам вызов записан как отдельная инструкция.

AST · строки 1054–1057

```
1056 Вызывает std::swap(value_, other.value_)
```

<a id="sym-1731304"></a>

## environment::key_value_pair::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1059 · function

```
const value_type * environment::key_value_pair::c_str() const
```

Возвращает результат value_.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1059–1059

```
1059 Возвращает value_.c_str()
```

<a id="sym-1731305"></a>

## environment::key_value_pair::native

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1060 · function

```
const string_type & environment::key_value_pair::native() const
```

Границы Ctags · строки 1060–1060

```
1060 Возвращает value_
```

<a id="sym-1731306"></a>

## environment::key_value_pair::native_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1061 · function

```
string_view_type environment::key_value_pair::native_view() const
```

AST · строки 1061–1061

```
1061 Возвращает value_
```

<a id="sym-1731307"></a>

## environment::key_value_pair::operator string_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1063 · function

```
environment::key_value_pair::operator string_type() const
```

Возвращает результат native без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1063–1063

```
1063 Возвращает native()
```

<a id="sym-1731308"></a>

## environment::key_value_pair::operator string_view_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1064 · function

```
environment::key_value_pair::operator string_view_type() const
```

Возвращает результат native_view без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1064–1064

```
1064 Возвращает native_view()
```

<a id="sym-1731309"></a>

## environment::key_value_pair::operator typename string_view_type::string_view_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1065 · function

```
environment::key_value_pair::operator typename string_view_type::string_view_type() const
```

Возвращает результат native_view без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1065–1065

```
1065 Возвращает native_view()
```

<a id="sym-1731310"></a>

## environment::key_value_pair::operator key_value_pair_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1066 · function

```
environment::key_value_pair::operator key_value_pair_view() const
```

Возвращает результат native_view без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1066–1066

```
1066 Возвращает native_view()
```

<a id="sym-1731311"></a>

## environment::key_value_pair::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1068 · function

```
int environment::key_value_pair::compare(const key_value_pair & p) const
```

AST · строки 1068–1071

```
1070 Возвращает key_value_pair_view(*this).compare(key_value_pair_view(p))
```

<a id="sym-1731312"></a>

## environment::key_value_pair::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1073 · function

```
int environment::key_value_pair::compare(const string_type & str) const
```

AST · строки 1073–1076

```
1075 Возвращает key_value_pair_view(*this).compare(str)
```

<a id="sym-1731313"></a>

## environment::key_value_pair::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1077 · function

```
int environment::key_value_pair::compare(string_view_type str) const
```

AST · строки 1077–1080

```
1079 Возвращает key_value_pair_view(*this).compare(str)
```

<a id="sym-1731314"></a>

## environment::key_value_pair::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1081 · function

```
int environment::key_value_pair::compare(const value_type * s) const
```

AST · строки 1081–1084

```
1083 Возвращает key_value_pair_view(*this).compare(s)
```

<a id="sym-1731315"></a>

## environment::key_value_pair::basic_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1088 · function

```
std::basic_string<CharT,Traits,Alloc> environment::key_value_pair::basic_string(const Alloc & alloc=Alloc ()) const
```

AST · строки 1088–1091

```
1090 Возвращает BOOST_PROCESS_V2_NAMESPACE::detail::conv_string<CharT, Traits>(value_.data(), value_.size(), alloc)
```

<a id="sym-1731316"></a>

## environment::key_value_pair::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1093 · function

```
std::string environment::key_value_pair::string() const
```

AST · строки 1093–1093

```
1093 Возвращает basic_string<char>()
```

<a id="sym-1731317"></a>

## environment::key_value_pair::wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1094 · function

```
std::wstring environment::key_value_pair::wstring() const
```

AST · строки 1094–1094

```
1094 Возвращает basic_string<wchar_t>()
```

<a id="sym-1731318"></a>

## environment::key_value_pair::native_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1096 · function

```
const string_type & environment::key_value_pair::native_string() const
```

Границы Ctags · строки 1096–1099

```
1098 Возвращает value_
```

<a id="sym-1731319"></a>

## environment::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1101 · function

```
bool environment::operator ==(const key_value_pair & l,const key_value_pair & r)
```

AST · строки 1101–1101

```
1101 Возвращает l.compare(r) == 0
```

<a id="sym-1731320"></a>

## environment::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1102 · function

```
bool environment::operator !=(const key_value_pair & l,const key_value_pair & r)
```

AST · строки 1102–1102

```
1102 Возвращает l.compare(r) != 0
```

<a id="sym-1731321"></a>

## environment::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1103 · function

```
bool environment::operator <=(const key_value_pair & l,const key_value_pair & r)
```

AST · строки 1103–1103

```
1103 Возвращает l.compare(r) <= 0
```

<a id="sym-1731322"></a>

## environment::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1104 · function

```
bool environment::operator >=(const key_value_pair & l,const key_value_pair & r)
```

AST · строки 1104–1104

```
1104 Возвращает l.compare(r) >= 0
```

<a id="sym-1731323"></a>

## environment::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1105 · function

```
bool environment::operator <(const key_value_pair & l,const key_value_pair & r)
```

AST · строки 1105–1105

```
1105 Возвращает l.compare(r) < 0
```

<a id="sym-1731324"></a>

## environment::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1106 · function

```
bool environment::operator >(const key_value_pair & l,const key_value_pair & r)
```

AST · строки 1106–1106

```
1106 Возвращает l.compare(r) > 0
```

<a id="sym-1731325"></a>

## environment::key_value_pair::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1108 · function

```
bool environment::key_value_pair::empty() const
```

Возвращает результат value_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1108–1108

```
1108 Возвращает value_.empty()
```

<a id="sym-1731326"></a>

## environment::key_value_pair::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1110 · function

```
struct:key_view environment::key_value_pair::key() const
```

AST · строки 1110–1122

```
1112 Объявляет — auto eq = value_.find(equality_sign);
1113 Если (eq == 0)
1115   Объявляет — auto eq2 = value_.find(equality_sign, 1);
1116   Если (eq2 != string_type::npos)
1117     Записывает в eq значение eq2
1119 Объявляет — const auto k = native_view().substr(0, eq);
1121 Возвращает BOOST_PROCESS_V2_NAMESPACE::environment::key_view::string_view_type (k.data(), k.size())
```

<a id="sym-1731327"></a>

## environment::key_value_pair::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1123 · function

```
struct:value_view environment::key_value_pair::value() const
```

AST · строки 1123–1133

```
1125 Объявляет — auto eq = value_.find(equality_sign);
1126 Если (eq == 0)
1128   Объявляет — auto eq2 = value_.find(equality_sign, 1);
1129   Если (eq2 != string_type::npos)
1130     Записывает в eq значение eq2
1132 Возвращает value_view::string_view_type(native_view().substr(eq + 1))
```

<a id="sym-1731328"></a>

## environment::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1137 · function

```
std::basic_ostream<CharT,Traits> & environment::operator <<(std::basic_ostream<CharT,Traits> & os,const key_value_pair & p)
```

AST · строки 1137–1141

```
1139 Операция — os << BOOST_PROCESS_V2_NAMESPACE::quoted(p.basic_string<CharT,Traits>())
1140 Возвращает os
```

<a id="sym-1731329"></a>

## environment::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1145 · function

```
std::basic_istream<CharT,Traits> & environment::operator >>(std::basic_istream<CharT,Traits> & is,key_value_pair & p)
```

AST · строки 1145–1149

```
1147 Операция — is >> BOOST_PROCESS_V2_NAMESPACE::quoted(p.value_)
1148 Возвращает is
```

<a id="sym-1731330"></a>

## environment::key_value_pair::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1151 · function

```
const value_type * environment::key_value_pair::data() const
```

Возвращает результат value_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1151–1151

```
1151 Возвращает value_.data()
```

<a id="sym-1731331"></a>

## environment::key_value_pair::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1152 · function

```
std::size_t environment::key_value_pair::size() const
```

Возвращает результат value_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1152–1152

```
1152 Возвращает value_.size()
```

<a id="sym-1731332"></a>

## environment::key_value_pair::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1155 · prototype

```
conditional<Idx==0u,BOOST_PROCESS_V2_NAMESPACE::environment::key_view,BOOST_PROCESS_V2_NAMESPACE::environment::value_view>::type environment::key_value_pair::get() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1731333"></a>

## environment::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1173 · function

```
std::enable_if<((std::is_same<T,key_value_pair>::value||std::is_same<T,key_value_pair_view>::value)&& std::is_convertible<const U &,key_value_pair_view>::value)||((std::is_same<U,key_value_pair>::value||std::is_same<U,key_value_pair_view>::value)&& std::is_convertible<const T &,key_value_pair_view>::value),bool>::type environment::operator ==(const T & l,const U & r)
```

AST · строки 1173–1173

```
1173 Возвращает key_value_pair_view(l) == key_value_pair_view(r)
```

<a id="sym-1731334"></a>

## environment::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1183 · function

```
std::enable_if<((std::is_same<T,key_value_pair>::value||std::is_same<T,key_value_pair_view>::value)&& std::is_convertible<const U &,key_value_pair_view>::value)||((std::is_same<U,key_value_pair>::value||std::is_same<U,key_value_pair_view>::value)&& std::is_convertible<const T &,key_value_pair_view>::value),bool>::type environment::operator !=(const T & l,const U & r)
```

AST · строки 1183–1183

```
1183 Возвращает key_value_pair_view(l) != key_value_pair_view(r)
```

<a id="sym-1731335"></a>

## environment::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1193 · function

```
std::enable_if<((std::is_same<T,key_value_pair>::value||std::is_same<T,key_value_pair_view>::value)&& std::is_convertible<const U &,key_value_pair_view>::value)||((std::is_same<U,key_value_pair>::value||std::is_same<U,key_value_pair_view>::value)&& std::is_convertible<const T &,key_value_pair_view>::value),bool>::type environment::operator <=(const T & l,const U & r)
```

AST · строки 1193–1193

```
1193 Возвращает key_value_pair_view(l) <= key_value_pair_view(r)
```

<a id="sym-1731336"></a>

## environment::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1203 · function

```
std::enable_if<((std::is_same<T,key_value_pair>::value||std::is_same<T,key_value_pair_view>::value)&& std::is_convertible<const U &,key_value_pair_view>::value)||((std::is_same<U,key_value_pair>::value||std::is_same<U,key_value_pair_view>::value)&& std::is_convertible<const T &,key_value_pair_view>::value),bool>::type environment::operator <(const T & l,const U & r)
```

AST · строки 1203–1203

```
1203 Возвращает key_value_pair_view(l) < key_value_pair_view(r)
```

<a id="sym-1731337"></a>

## environment::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1213 · function

```
std::enable_if<((std::is_same<T,key_value_pair>::value||std::is_same<T,key_value_pair_view>::value)&& std::is_convertible<const U &,key_value_pair_view>::value)||((std::is_same<U,key_value_pair>::value||std::is_same<U,key_value_pair_view>::value)&& std::is_convertible<const T &,key_value_pair_view>::value),bool>::type environment::operator >=(const T & l,const U & r)
```

AST · строки 1213–1213

```
1213 Возвращает key_value_pair_view(l) >= key_value_pair_view(r)
```

<a id="sym-1731338"></a>

## environment::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1223 · function

```
std::enable_if<((std::is_same<T,key_value_pair>::value||std::is_same<T,key_value_pair_view>::value)&& std::is_convertible<const U &,key_value_pair_view>::value)||((std::is_same<U,key_value_pair>::value||std::is_same<U,key_value_pair_view>::value)&& std::is_convertible<const T &,key_value_pair_view>::value),bool>::type environment::operator >(const T & l,const U & r)
```

AST · строки 1223–1223

```
1223 Возвращает key_value_pair_view(l) > key_value_pair_view(r)
```

<a id="sym-1731339"></a>

## environment::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1227 · prototype

```
bool environment::operator ==(const key_value_pair_view &,const key_value_pair_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731340"></a>

## environment::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1228 · prototype

```
bool environment::operator !=(const key_value_pair_view &,const key_value_pair_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731341"></a>

## environment::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1229 · prototype

```
bool environment::operator <=(const key_value_pair_view &,const key_value_pair_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731342"></a>

## environment::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1230 · prototype

```
bool environment::operator <(const key_value_pair_view &,const key_value_pair_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731343"></a>

## environment::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1231 · prototype

```
bool environment::operator >(const key_value_pair_view &,const key_value_pair_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731344"></a>

## environment::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1232 · prototype

```
bool environment::operator >=(const key_value_pair_view &,const key_value_pair_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731345"></a>

## environment::key_value_pair::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1238 · function

```
key_view environment::key_value_pair::get() const
```

Возвращает результат key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1238–1241

```
1240 Возвращает key()
```

<a id="sym-1731346"></a>

## environment::key_value_pair::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1244 · function

```
value_view environment::key_value_pair::get() const
```

Возвращает результат value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1244–1247

```
1246 Возвращает value()
```

<a id="sym-1731347"></a>

## std::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1273 · function

```
std::tuple_element<Idx,BOOST_PROCESS_V2_NAMESPACE::environment::key_value_pair>::type std::get(const BOOST_PROCESS_V2_NAMESPACE::environment::key_value_pair & kvp)
```

AST · строки 1273–1277

```
1276 Возвращает kvp.get<Idx>()
```

<a id="sym-1731348"></a>

## std::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1297 · function

```
std::tuple_element<Idx,BOOST_PROCESS_V2_NAMESPACE::environment::key_value_pair_view>::type std::get(BOOST_PROCESS_V2_NAMESPACE::environment::key_value_pair_view kvp)
```

AST · строки 1297–1301

```
1300 Возвращает kvp.get<Idx>()
```

<a id="sym-1731349"></a>

## environment::current_view::current_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1334 · prototype

```
environment::current_view::current_view()
```

Явное объявление · строки 1334–1334

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731350"></a>

## environment::current_view::current_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1335 · prototype

```
environment::current_view::current_view(current_view && nt)
```

Явное объявление · строки 1335–1335

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731351"></a>

## environment::current_view::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1337 · function

```
native_handle_type environment::current_view::native_handle()
```

Возвращает результат handle_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1337–1337

```
1337 Возвращает handle_.get()
```

<a id="sym-1731352"></a>

## environment::current_view::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1347 · prototype

```
environment::current_view::iterator::iterator()
```

Явное объявление · строки 1347–1347

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731353"></a>

## environment::current_view::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1348 · prototype

```
environment::current_view::iterator::iterator(const iterator &)
```

Явное объявление · строки 1348–1348

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731354"></a>

## environment::current_view::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1349 · function

```
environment::current_view::iterator::iterator(const native_iterator & native_handle)
```

AST · строки 1349–1349

```
1349 Инициализирует — : iterator_(native_handle)
1349 Пустое тело функции.
```

<a id="sym-1731355"></a>

## environment::current_view::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1351 · function

```
iterator & environment::current_view::iterator::operator ++()
```

Границы Ctags · строки 1351–1355

```
1353 Записывает в iterator_ значение detail::next(iterator_)
1354 Возвращает *this
```

<a id="sym-1731356"></a>

## environment::current_view::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1357 · function

```
iterator environment::current_view::iterator::operator ++(int)
```

AST · строки 1357–1362

```
1359 Объявляет — auto last = *this;
1360 Записывает в iterator_ значение detail::next(iterator_)
1361 Возвращает last
```

<a id="sym-1731357"></a>

## environment::current_view::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1363 · function

```
key_value_pair_view environment::current_view::iterator::operator *() const
```

Возвращает результат detail::dereference с аргументами iterator_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1363–1366

```
1365 Возвращает detail::dereference(iterator_)
```

<a id="sym-1731358"></a>

## environment::current_view::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1368 · function

```
bool environment::current_view::operator ==(const iterator & l,const iterator & r)
```

Результат определяет оператор == для левого операнда l.iterator_ и правого операнда r.iterator_.

AST · строки 1368–1368

```
1368 Возвращает l.iterator_ == r.iterator_
```

<a id="sym-1731359"></a>

## environment::current_view::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1369 · function

```
bool environment::current_view::operator !=(const iterator & l,const iterator & r)
```

Результат определяет оператор != для левого операнда l.iterator_ и правого операнда r.iterator_.

AST · строки 1369–1369

```
1369 Возвращает l.iterator_ != r.iterator_
```

<a id="sym-1731360"></a>

## environment::current_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1375 · function

```
iterator environment::current_view::begin() const
```

AST · строки 1375–1375

```
1375 Возвращает iterator(handle_.get())
```

<a id="sym-1731361"></a>

## environment::current_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1376 · function

```
iterator environment::current_view::end() const
```

AST · строки 1376–1376

```
1376 Возвращает iterator(detail::find_end(handle_.get()))
```

<a id="sym-1731362"></a>

## environment::current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1385 · function

```
current_view environment::current()
```

Возвращает результат current_view без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1385–1385

```
1385 Возвращает current_view()
```

<a id="sym-1731363"></a>

## environment::detail::find_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1391 · function

```
std::enable_if<std::is_convertible<decltype(* std::begin (env)) ,key_value_pair_view>::value,value_view>::type environment::detail::find_key(Environment & env,key_view ky)
```

AST · строки 1391–1408

```
1394 Объявляет — const auto itr = std::find_if(std::begin(env), std::end(env), [&](key_value_pair_view vp) { auto tmp = std::get<0>(vp) == ky; if (tmp) return true; else return false; });
1404 Если (itr != std::end(env))
1405   Возвращает key_value_pair_view(*itr).value()
1406 Иначе
1407   Возвращает {}
```

<a id="sym-1731364"></a>

## environment::detail::find_key::__anon585c911a0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1396 · function

```
environment::detail::find_key::__anon585c911a0202(key_value_pair_view vp)
```

Лямбда AST · строки 1396–1402

```
1395 Захват лямбды — [&]
1397 Объявляет — auto tmp = std::get<0>(vp) == ky;
1398 Если (tmp)
1399   Возвращает true
1400 Иначе
1401   Возвращает false
```

<a id="sym-1731365"></a>

## environment::detail::find_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1411 · function

```
environment::detail::find_key(Environment & env,key_view ky)
```

AST · строки 1411–1430

```
1417 Объявляет — const auto itr = std::find_if(std::begin(env), std::end(env), [&](key_value_pair vp) { auto tmp = std::get<0>(vp) == ky; if (tmp) return true; else return false; });
1426 Если (itr != std::end(env))
1427   Возвращает key_value_pair(*itr).value()
1428 Иначе
1429   Возвращает {}
```

<a id="sym-1731366"></a>

## environment::detail::find_key::__anon585c911a0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1419 · function

```
environment::detail::find_key::__anon585c911a0302(key_value_pair vp)
```

Лямбда AST · строки 1419–1425

```
1418 Захват лямбды — [&]
1420 Объявляет — auto tmp = std::get<0>(vp) == ky;
1421 Если (tmp)
1422   Возвращает true
1423 Иначе
1424   Возвращает false
```

<a id="sym-1731367"></a>

## environment::home

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1451 · function

```
filesystem::path environment::home(Environment && env=current ())
```

AST · строки 1451–1459

```
1453 Ветка препроцессора — #if defined(BOOST_PROCESS_V2_WINDOWS)
1454   Возвращает detail::find_key(env, L"HOMEDRIVE").native_string() + detail::find_key(env, L"HOMEPATH").native_string()
1456   Ветка препроцессора — #else
1457     Возвращает detail::find_key(env, "HOME").native_string()
```

<a id="sym-1731368"></a>

## environment::find_executable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1477 · function

```
BOOST_PROCESS_V2_NAMESPACE::filesystem::path environment::find_executable(BOOST_PROCESS_V2_NAMESPACE::filesystem::path name,Environment && env=current ())
```

AST · строки 1477–1519

```
1482 Ветка препроцессора — #if defined(BOOST_PROCESS_V2_WINDOWS)
1483   Объявляет — auto path = detail::find_key(env, L"PATH");
1484   Объявляет — auto pathext = detail::find_key(env, L"PATHEXT");
1485   Перебор — for (auto pp_view : path)
1488     Объявляет — BOOST_PROCESS_V2_NAMESPACE::filesystem::path full_nm(name);
1489     Объявляет — BOOST_PROCESS_V2_NAMESPACE::filesystem::path pp(pp_view.begin(), pp_view.end());
1490     Объявляет — auto p = pp / full_nm;
1491     Объявляет — error_code ec;
1493     Если (detail::is_executable(p, ec) && !ec)
1494       Возвращает p
1496     Перебор — for (auto ext : pathext)
1498       Вызывает ec.clear()
1499       Объявляет — BOOST_PROCESS_V2_NAMESPACE::filesystem::path nm(name);
1500       Вызывает nm.concat(ext.begin(), ext.end())
1502       Объявляет — auto p = pp / nm;
1504       Если (detail::is_executable(p, ec) && !ec)
1505         Возвращает p
1508   Ветка препроцессора — #else
1509     Перебор — for (auto pp_view : detail::find_key(env, "PATH"))
1511       Объявляет — auto p = BOOST_PROCESS_V2_NAMESPACE::filesystem::path(pp_view.begin(), pp_view.end()) / name;
1512       Объявляет — error_code ec;
1513       Объявляет — bool is_exec = detail::is_executable(p, ec);
1514       Если (!ec && is_exec)
1515         Возвращает p
1518 Возвращает {}
```

<a id="sym-1731369"></a>

## environment::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1522 · function

```
value environment::get(const key & k,error_code & ec)
```

AST · строки 1522–1522

```
1522 Возвращает detail::get(k.c_str(), ec)
```

<a id="sym-1731370"></a>

## environment::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1524 · function

```
value environment::get(const key & k)
```

AST · строки 1524–1530

```
1526 Объявляет — error_code ec;
1527 Объявляет — auto tmp = detail::get(k.c_str(), ec);
1528 Вызывает BOOST_PROCESS_V2_NAMESPACE::detail::throw_error(ec, "environment::get")
1529 Возвращает tmp
```

<a id="sym-1731371"></a>

## environment::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1533 · function

```
value environment::get(basic_cstring_ref<char_type,key_char_traits<char_type>> k,error_code & ec)
```

Возвращает результат detail::get с аргументами k, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1533–1536

```
1535 Возвращает detail::get(k, ec)
```

<a id="sym-1731372"></a>

## environment::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1538 · function

```
value environment::get(basic_cstring_ref<char_type,key_char_traits<char_type>> k)
```

AST · строки 1538–1544

```
1540 Объявляет — error_code ec;
1541 Объявляет — auto tmp = detail::get(k, ec);
1542 Вызывает BOOST_PROCESS_V2_NAMESPACE::detail::throw_error(ec, "environment::get")
1543 Возвращает tmp
```

<a id="sym-1731373"></a>

## environment::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1548 · function

```
value environment::get(const char_type * c,error_code & ec)
```

Возвращает результат detail::get с аргументами c, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1548–1548

```
1548 Возвращает detail::get(c, ec)
```

<a id="sym-1731374"></a>

## environment::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1550 · function

```
value environment::get(const char_type * c)
```

AST · строки 1550–1556

```
1552 Объявляет — error_code ec;
1553 Объявляет — auto tmp = detail::get(c, ec);
1554 Вызывает BOOST_PROCESS_V2_NAMESPACE::detail::throw_error(ec, "environment::get")
1555 Возвращает tmp
```

<a id="sym-1731375"></a>

## environment::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1559 · function

```
void environment::set(const key & k,value_view vw,error_code & ec)
```

Передаёт управление detail::set с аргументами k, vw, ec. Сам вызов записан как отдельная инструкция.

AST · строки 1559–1559

```
1559 Вызывает detail::set(k, vw, ec)
```

<a id="sym-1731376"></a>

## environment::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1561 · function

```
void environment::set(const key & k,value_view vw)
```

AST · строки 1561–1566

```
1563 Объявляет — error_code ec;
1564 Вызывает detail::set(k, vw, ec)
1565 Вызывает BOOST_PROCESS_V2_NAMESPACE::detail::throw_error(ec, "environment::set")
```

<a id="sym-1731377"></a>

## environment::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1569 · function

```
void environment::set(basic_cstring_ref<char_type,key_char_traits<char_type>> k,value_view vw,error_code & ec)
```

Передаёт управление detail::set с аргументами k, vw, ec. Сам вызов записан как отдельная инструкция.

AST · строки 1569–1569

```
1569 Вызывает detail::set(k, vw, ec)
```

<a id="sym-1731378"></a>

## environment::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1571 · function

```
void environment::set(basic_cstring_ref<char_type,key_char_traits<char_type>> k,value_view vw)
```

AST · строки 1571–1576

```
1573 Объявляет — error_code ec;
1574 Вызывает detail::set(k, vw, ec)
1575 Вызывает BOOST_PROCESS_V2_NAMESPACE::detail::throw_error(ec, "environment::set")
```

<a id="sym-1731379"></a>

## environment::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1580 · function

```
void environment::set(const char_type * k,value_view vw,error_code & ec)
```

Передаёт управление detail::set с аргументами k, vw, ec. Сам вызов записан как отдельная инструкция.

AST · строки 1580–1580

```
1580 Вызывает detail::set(k, vw, ec)
```

<a id="sym-1731380"></a>

## environment::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1582 · function

```
void environment::set(const char_type * k,value_view vw)
```

AST · строки 1582–1587

```
1584 Объявляет — error_code ec;
1585 Вызывает detail::set(k, vw, ec)
1586 Вызывает BOOST_PROCESS_V2_NAMESPACE::detail::throw_error(ec, "environment::set")
```

<a id="sym-1731381"></a>

## environment::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1591 · function

```
void environment::set(const key & k,const Char * vw,error_code & ec)
```

AST · строки 1591–1595

```
1593 Объявляет — value val{vw};
1594 Вызывает detail::set(k, val, ec)
```

<a id="sym-1731382"></a>

## environment::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1598 · function

```
void environment::set(const key & k,const Char * vw)
```

AST · строки 1598–1604

```
1600 Объявляет — error_code ec;
1601 Объявляет — value val{vw};
1602 Вызывает detail::set(k, val, ec)
1603 Вызывает BOOST_PROCESS_V2_NAMESPACE::detail::throw_error(ec, "environment::set")
```

<a id="sym-1731383"></a>

## environment::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1608 · function

```
void environment::set(basic_cstring_ref<char_type,key_char_traits<char_type>> k,const Char * vw,error_code & ec)
```

AST · строки 1608–1612

```
1610 Объявляет — value val{vw};
1611 Вызывает detail::set(k, val, ec)
```

<a id="sym-1731384"></a>

## environment::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1616 · function

```
void environment::set(basic_cstring_ref<char_type,key_char_traits<char_type>> k,const Char * vw)
```

AST · строки 1616–1622

```
1618 Объявляет — error_code ec;
1619 Объявляет — value val{vw};
1620 Вызывает detail::set(k, val, ec)
1621 Вызывает BOOST_PROCESS_V2_NAMESPACE::detail::throw_error(ec, "environment::set")
```

<a id="sym-1731385"></a>

## environment::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1626 · function

```
void environment::set(const char_type * k,const Char * vw,error_code & ec)
```

AST · строки 1626–1630

```
1628 Объявляет — value val{vw};
1629 Вызывает detail::set(k, val, ec)
```

<a id="sym-1731386"></a>

## environment::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1634 · function

```
void environment::set(const char_type * k,const Char * vw)
```

AST · строки 1634–1640

```
1636 Объявляет — error_code ec;
1637 Объявляет — value val{vw};
1638 Вызывает detail::set(k, val, ec)
1639 Вызывает BOOST_PROCESS_V2_NAMESPACE::detail::throw_error(ec, "environment::set")
```

<a id="sym-1731387"></a>

## environment::unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1644 · function

```
void environment::unset(const key & k,error_code & ec)
```

Передаёт управление detail::unset с аргументами k, ec. Сам вызов записан как отдельная инструкция.

AST · строки 1644–1644

```
1644 Вызывает detail::unset(k, ec)
```

<a id="sym-1731388"></a>

## environment::unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1646 · function

```
void environment::unset(const key & k)
```

AST · строки 1646–1651

```
1648 Объявляет — error_code ec;
1649 Вызывает detail::unset(k, ec)
1650 Вызывает BOOST_PROCESS_V2_NAMESPACE::detail::throw_error(ec, "environment::unset")
```

<a id="sym-1731389"></a>

## environment::unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1654 · function

```
void environment::unset(basic_cstring_ref<char_type,key_char_traits<char_type>> k,error_code & ec)
```

Передаёт управление detail::unset с аргументами k, ec. Сам вызов записан как отдельная инструкция.

AST · строки 1654–1657

```
1656 Вызывает detail::unset(k, ec)
```

<a id="sym-1731390"></a>

## environment::unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1660 · function

```
void environment::unset(basic_cstring_ref<char_type,key_char_traits<char_type>> k)
```

AST · строки 1660–1665

```
1662 Объявляет — error_code ec;
1663 Вызывает detail::unset(k, ec)
1664 Вызывает BOOST_PROCESS_V2_NAMESPACE::detail::throw_error(ec, "environment::unset")
```

<a id="sym-1731391"></a>

## environment::unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1668 · function

```
void environment::unset(const char_type * c,error_code & ec)
```

Передаёт управление detail::unset с аргументами c, ec. Сам вызов записан как отдельная инструкция.

AST · строки 1668–1668

```
1668 Вызывает detail::unset(c, ec)
```

<a id="sym-1731392"></a>

## environment::unset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1671 · function

```
void environment::unset(const char_type * c)
```

AST · строки 1671–1676

```
1673 Объявляет — error_code ec;
1674 Вызывает detail::unset(c, ec)
1675 Вызывает BOOST_PROCESS_V2_NAMESPACE::detail::throw_error(ec, "environment::unset")
```

<a id="sym-1731393"></a>

## process_environment::build_env

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1718 · function

```
std::vector<wchar_t> process_environment::build_env(Args && args,typename std::enable_if<std::is_convertible<decltype(* std::begin (std::declval<Args> ())) ,wcstring_ref>::value>::type * =nullptr)
```

AST · строки 1718–1736

```
1724 Объявляет — std::vector<wchar_t> res;
1725 Объявляет — std::size_t sz = 1;
1726 Перебор — for (wcstring_ref cs : std::forward<Args>(args))
1727   Записывает в sz значение + cs.size() + 1
1728 Вызывает res.reserve(sz)
1730 Перебор — for (wcstring_ref cs : std::forward<Args>(args))
1731   Вызывает res.insert(res.end(), cs.begin(), std::next(cs.end()))
1734 Вызывает res.push_back(L'\0')
1735 Возвращает res
```

<a id="sym-1731394"></a>

## process_environment::build_env

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1739 · function

```
std::vector<wchar_t> process_environment::build_env(Args && args,typename std::enable_if<!std::is_convertible<decltype(* std::begin (std::declval<Args> ())) ,wcstring_ref>::value>::type * =nullptr)
```

AST · строки 1739–1748

```
1745 Перебор — for (auto && arg: std::forward<Args>(args))
1746   Вызывает env_buffer.emplace_back(arg)
1747 Возвращает build_env(env_buffer)
```

<a id="sym-1731395"></a>

## process_environment::process_environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1750 · function

```
process_environment::process_environment(std::initializer_list<string_view> sv)
```

AST · строки 1750–1750

```
1750 Инициализирует — : unicode_env{build_env(sv)}
1750 Пустое тело функции.
```

<a id="sym-1731396"></a>

## process_environment::process_environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1751 · function

```
process_environment::process_environment(std::initializer_list<wstring_view> sv)
```

AST · строки 1751–1751

```
1751 Инициализирует — : unicode_env{build_env(sv)}
1751 Пустое тело функции.
```

<a id="sym-1731397"></a>

## process_environment::process_environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1754 · function

```
process_environment::process_environment(Args && args)
```

AST · строки 1754–1756

```
1754 Инициализирует — : unicode_env{build_env(std::forward<Args>(args))}
1755 Пустое тело функции.
```

<a id="sym-1731398"></a>

## process_environment::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1758 · function

```
error_code process_environment::error()
```

AST · строки 1758–1758

```
1758 Возвращает ec
```

<a id="sym-1731399"></a>

## process_environment::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1764 · prototype

```
BOOST_PROCESS_V2_DECL error_code process_environment::on_setup(windows::default_launcher & launcher,const filesystem::path &,const std::wstring &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731400"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1834 · function

```
std::size_t std::hash::operator ()(BOOST_PROCESS_V2_NAMESPACE::environment::key_view kv) const
```

Возвращает результат BOOST_PROCESS_V2_NAMESPACE::environment::hash_value с аргументами kv. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1834–1837

```
1836 Возвращает BOOST_PROCESS_V2_NAMESPACE::environment::hash_value(kv)
```

<a id="sym-1731401"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1844 · function

```
std::size_t std::hash::operator ()(BOOST_PROCESS_V2_NAMESPACE::environment::value_view kv) const
```

Возвращает результат BOOST_PROCESS_V2_NAMESPACE::environment::hash_value с аргументами kv. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1844–1847

```
1846 Возвращает BOOST_PROCESS_V2_NAMESPACE::environment::hash_value(kv)
```

<a id="sym-1731402"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1853 · function

```
std::size_t std::hash::operator ()(BOOST_PROCESS_V2_NAMESPACE::environment::key_value_pair_view kv) const
```

Возвращает результат BOOST_PROCESS_V2_NAMESPACE::environment::hash_value с аргументами kv. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1853–1856

```
1855 Возвращает BOOST_PROCESS_V2_NAMESPACE::environment::hash_value(kv)
```

<a id="sym-1731403"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1863 · function

```
std::size_t std::hash::operator ()(BOOST_PROCESS_V2_NAMESPACE::environment::key_view kv) const
```

Возвращает результат BOOST_PROCESS_V2_NAMESPACE::environment::hash_value с аргументами kv. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1863–1866

```
1865 Возвращает BOOST_PROCESS_V2_NAMESPACE::environment::hash_value(kv)
```

<a id="sym-1731404"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1873 · function

```
std::size_t std::hash::operator ()(BOOST_PROCESS_V2_NAMESPACE::environment::value_view kv) const
```

Возвращает результат BOOST_PROCESS_V2_NAMESPACE::environment::hash_value с аргументами kv. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1873–1876

```
1875 Возвращает BOOST_PROCESS_V2_NAMESPACE::environment::hash_value(kv)
```

<a id="sym-1731405"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/environment.hpp, строка 1882 · function

```
std::size_t std::hash::operator ()(BOOST_PROCESS_V2_NAMESPACE::environment::key_value_pair_view kv) const
```

Возвращает результат BOOST_PROCESS_V2_NAMESPACE::environment::hash_value с аргументами kv. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1882–1885

```
1884 Возвращает BOOST_PROCESS_V2_NAMESPACE::environment::hash_value(kv)
```

<a id="sym-1731406"></a>

## error::get_utf8_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/error.hpp, строка 22 · prototype

```
BOOST_PROCESS_V2_DECL const error_category & error::get_utf8_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1731407"></a>

## error::get_exit_code_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/error.hpp, строка 25 · prototype

```
BOOST_PROCESS_V2_DECL const error_category & error::get_exit_code_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1731408"></a>

## execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/execute.hpp, строка 28 · function

```
BOOST_PROCESS_V2_BEGIN_NAMESPACE int execute(basic_process<Executor> proc)
```

Возвращает результат proc.wait без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает proc.wait()
```

<a id="sym-1731409"></a>

## execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/execute.hpp, строка 35 · function

```
int execute(basic_process<Executor> proc,error_code & ec)
```

Возвращает результат proc.wait с аргументами ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает proc.wait(ec)
```

<a id="sym-1731410"></a>

## detail::execute_op::cancel::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/execute.hpp, строка 52 · function

```
detail::execute_op::cancel::cancel(basic_process<Executor> * proc)
```

AST · строки 52–52

```
52 Инициализирует — : proc(proc)
52 Пустое тело функции.
```

<a id="sym-1731411"></a>

## detail::execute_op::cancel::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/execute.hpp, строка 54 · function

```
void detail::execute_op::cancel::operator ()(cancellation_type tp)
```

AST · строки 54–63

```
56 Объявляет — error_code ign;
57 Если ((tp & cancellation_type::total) != cancellation_type::none)
58   Вызывает proc->interrupt(ign)
59 Иначе
59   Если ((tp & cancellation_type::partial) != cancellation_type::none)
60     Вызывает proc->request_exit(ign)
61   Иначе
61     Если ((tp & cancellation_type::terminal) != cancellation_type::none)
62       Вызывает proc->terminate(ign)
```

<a id="sym-1731412"></a>

## detail::execute_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/execute.hpp, строка 67 · function

```
void detail::execute_op::operator ()(Self && self)
```

AST · строки 67–79

```
69 Вызывает self.reset_cancellation_state(net::enable_total_cancellation())
70 Объявляет — net::cancellation_slot s = self.get_cancellation_state().slot();
71 Если (s.is_connected())
72   Вызывает s.emplace<cancel>(proc.get())
74 Объявляет — auto pro_ = proc.get();
75 Вызывает pro_->async_wait( net::bind_cancellation_slot( net::cancellation_slot(), std::move(self)))
```

<a id="sym-1731413"></a>

## detail::execute_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/execute.hpp, строка 82 · function

```
void detail::execute_op::operator ()(Self && self,error_code ec,int res)
```

AST · строки 82–86

```
84 Вызывает self.get_cancellation_state().slot().clear()
85 Вызывает self.complete(ec, res)
```

<a id="sym-1731414"></a>

## async_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/execute.hpp, строка 108 · function

```
decltype(net::async_compose<WaitHandler,void (error_code,int)> (detail::execute_op<Executor>{nullptr},handler,std::declval<Executor> ())) async_execute(basic_process<Executor> proc,WaitHandler && handler=net::default_completion_token_t<Executor> ())
```

AST · строки 108–117

```
113 Объявляет — std::unique_ptr<basic_process<Executor>> pro_(new basic_process<Executor>(std::move(proc)));
114 Объявляет — auto exec = pro_->get_executor();
115 Возвращает net::async_compose<WaitHandler, void(error_code, int)>( detail::execute_op<Executor>{std::move(pro_)}, handler, exec)
```

<a id="sym-1731415"></a>

## process_is_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/exit_code.hpp, строка 42 · prototype

```
bool process_is_running(native_exit_code_type code)
```

Комментарий исходника

```
Check if the native exit code indicates the process is still running
```

<a id="sym-1731416"></a>

## evaluate_exit_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/exit_code.hpp, строка 45 · prototype

```
int evaluate_exit_code(native_exit_code_type code)
```

Комментарий исходника

```
Obtain the portable part of the exit code, i.e. what the subprocess has returned from main.
```

<a id="sym-1731417"></a>

## check_exit_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/exit_code.hpp, строка 122 · function

```
error_code check_exit_code(error_code & ec,native_exit_code_type native_code,const error_category & category=error::get_exit_code_category ())
```

AST · строки 122–129

```
126 Если (!ec)
127   Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, native_code, category)
128 Возвращает ec
```

<a id="sym-1731418"></a>

## ext::cmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/cmd.hpp, строка 25 · prototype

```
BOOST_PROCESS_V2_DECL shell ext::cmd(HANDLE handle,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731419"></a>

## ext::cmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/cmd.hpp, строка 26 · prototype

```
BOOST_PROCESS_V2_DECL shell ext::cmd(HANDLE handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731420"></a>

## ext::cmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/cmd.hpp, строка 31 · prototype

```
BOOST_PROCESS_V2_DECL shell ext::cmd(pid_type pid,error_code & ec)
```

Комментарий исходника

```
@{
Get the argument vector of another process
```

<a id="sym-1731421"></a>

## ext::cmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/cmd.hpp, строка 32 · prototype

```
BOOST_PROCESS_V2_DECL shell ext::cmd(pid_type pid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731422"></a>

## ext::cmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/cmd.hpp, строка 35 · prototype

```
BOOST_PROCESS_V2_DECL shell ext::cmd(HANDLE handle,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731423"></a>

## ext::cmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/cmd.hpp, строка 36 · prototype

```
BOOST_PROCESS_V2_DECL shell ext::cmd(HANDLE handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731424"></a>

## ext::cmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/cmd.hpp, строка 40 · function

```
shell ext::cmd(basic_process_handle<Executor> & handle,error_code & ec)
```

AST · строки 40–47

```
42 Ветка препроцессора — #if defined(BOOST_PROCESS_V2_WINDOWS)
43   Возвращает cmd(handle.native_handle(), ec)
44   Ветка препроцессора — #else
45     Возвращает cmd(handle.id(), ec)
```

<a id="sym-1731425"></a>

## ext::cmd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/cmd.hpp, строка 50 · function

```
shell ext::cmd(basic_process_handle<Executor> & handle)
```

AST · строки 50–57

```
52 Ветка препроцессора — #if defined(BOOST_PROCESS_V2_WINDOWS)
53   Возвращает cmd(handle.native_handle())
54   Ветка препроцессора — #else
55     Возвращает cmd(handle.id())
```

<a id="sym-1731426"></a>

## ext::cwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/cwd.hpp, строка 20 · prototype

```
BOOST_PROCESS_V2_DECL filesystem::path ext::cwd(HANDLE handle,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731427"></a>

## ext::cwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/cwd.hpp, строка 21 · prototype

```
BOOST_PROCESS_V2_DECL filesystem::path ext::cwd(HANDLE handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731428"></a>

## ext::cwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/cwd.hpp, строка 26 · prototype

```
BOOST_PROCESS_V2_DECL filesystem::path ext::cwd(pid_type pid,error_code & ec)
```

Комментарий исходника

```
@{
Obtain the current path of another process
```

<a id="sym-1731429"></a>

## ext::cwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/cwd.hpp, строка 27 · prototype

```
BOOST_PROCESS_V2_DECL filesystem::path ext::cwd(pid_type pid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731430"></a>

## ext::cwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/cwd.hpp, строка 30 · function

```
filesystem::path ext::cwd(basic_process_handle<Executor> & handle,error_code & ec)
```

AST · строки 30–37

```
32 Ветка препроцессора — #if defined(BOOST_PROCESS_V2_WINDOWS)
33   Возвращает cwd(handle.native_handle(), ec)
34   Ветка препроцессора — #else
35     Возвращает cwd(handle.id(), ec)
```

<a id="sym-1731431"></a>

## ext::cwd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/cwd.hpp, строка 40 · function

```
filesystem::path ext::cwd(basic_process_handle<Executor> & handle)
```

AST · строки 40–47

```
42 Ветка препроцессора — #if defined(BOOST_PROCESS_V2_WINDOWS)
43   Возвращает cwd(handle.native_handle())
44   Ветка препроцессора — #else
45     Возвращает cwd(handle.id())
```

<a id="sym-1731432"></a>

## RtlNtStatusToDosError

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/detail/proc_info.hpp, строка 21 · prototype

```
ULONG NTAPI RtlNtStatusToDosError(NTSTATUS Status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731433"></a>

## detail::ext::cwd_cmd_from_proc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/detail/proc_info.hpp, строка 108 · prototype

```
BOOST_PROCESS_V2_DECL std::wstring detail::ext::cwd_cmd_from_proc(HANDLE proc,int type,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731434"></a>

## detail::ext::open_process_with_debug_privilege

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/detail/proc_info.hpp, строка 109 · prototype

```
BOOST_PROCESS_V2_DECL HANDLE detail::ext::open_process_with_debug_privilege(boost::process::v2::pid_type pid,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731435"></a>

## detail::ext::native_env_handle_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 37 · prototype

```
BOOST_PROCESS_V2_DECL void detail::ext::native_env_handle_deleter::operator ()(native_env_handle_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1731436"></a>

## detail::ext::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 40 · prototype

```
BOOST_PROCESS_V2_DECL native_env_iterator detail::ext::next(native_env_iterator nh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731437"></a>

## detail::ext::find_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 41 · prototype

```
BOOST_PROCESS_V2_DECL native_env_iterator detail::ext::find_end(native_env_iterator nh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731438"></a>

## detail::ext::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 42 · prototype

```
BOOST_PROCESS_V2_DECL const environment::char_type * detail::ext::dereference(native_env_iterator iterator)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 87](symbols-1732.md#sym-1731447)

<a id="sym-1731439"></a>

## ext::env_view::env_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 55 · prototype

```
ext::env_view::env_view()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731440"></a>

## ext::env_view::env_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 56 · prototype

```
ext::env_view::env_view(env_view && nt)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731441"></a>

## ext::env_view::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 58 · function

```
native_handle_type ext::env_view::native_handle()
```

Возвращает результат handle_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает handle_.get()
```

<a id="sym-1731442"></a>

## ext::env_view::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 69 · prototype

```
ext::env_view::iterator::iterator()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731443"></a>

## ext::env_view::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 70 · prototype

```
ext::env_view::iterator::iterator(const iterator &)
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731444"></a>

## ext::env_view::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 71 · function

```
ext::env_view::iterator::iterator(const detail::ext::native_env_iterator & native_handle)
```

AST · строки 71–71

```
71 Инициализирует — : iterator_(native_handle)
71 Пустое тело функции.
```

<a id="sym-1731445"></a>

## ext::env_view::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 73 · function

```
iterator & ext::env_view::iterator::operator ++()
```

Границы Ctags · строки 73–77

```
75 Записывает в iterator_ значение detail::ext::next(iterator_)
76 Возвращает *this
```

<a id="sym-1731446"></a>

## ext::env_view::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 79 · function

```
iterator ext::env_view::iterator::operator ++(int)
```

AST · строки 79–84

```
81 Объявляет — auto last = *this;
82 Записывает в iterator_ значение detail::ext::next(iterator_)
83 Возвращает last
```

<a id="sym-1731447"></a>

## ext::env_view::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 85 · function

```
environment::key_value_pair_view ext::env_view::iterator::operator *() const
```

Возвращает результат detail::ext::dereference с аргументами iterator_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает detail::ext::dereference(iterator_)
```

<a id="sym-1731448"></a>

## ext::env_view::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 90 · function

```
bool ext::env_view::operator ==(const iterator & l,const iterator & r)
```

Результат определяет оператор == для левого операнда l.iterator_ и правого операнда r.iterator_.

AST · строки 90–90

```
90 Возвращает l.iterator_ == r.iterator_
```

<a id="sym-1731449"></a>

## ext::env_view::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 91 · function

```
bool ext::env_view::operator !=(const iterator & l,const iterator & r)
```

Результат определяет оператор != для левого операнда l.iterator_ и правого операнда r.iterator_.

AST · строки 91–91

```
91 Возвращает l.iterator_ != r.iterator_
```

<a id="sym-1731450"></a>

## ext::env_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 97 · function

```
iterator ext::env_view::begin() const
```

AST · строки 97–97

```
97 Возвращает iterator(handle_.get())
```

<a id="sym-1731451"></a>

## ext::env_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 98 · function

```
iterator ext::env_view::end() const
```

AST · строки 98–98

```
98 Возвращает iterator(detail::ext::find_end(handle_.get()))
```

<a id="sym-1731452"></a>

## ext::env

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 111 · prototype

```
BOOST_PROCESS_V2_DECL env_view ext::env(HANDLE handle,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731453"></a>

## ext::env

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 112 · prototype

```
BOOST_PROCESS_V2_DECL env_view ext::env(HANDLE handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731454"></a>

## ext::env

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 117 · prototype

```
BOOST_PROCESS_V2_DECL env_view ext::env(pid_type pid,error_code & ec)
```

Комментарий исходника

```
@{
Get the environment of another process.
```

<a id="sym-1731455"></a>

## ext::env

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 118 · prototype

```
BOOST_PROCESS_V2_DECL env_view ext::env(pid_type pid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731456"></a>

## ext::env

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 121 · function

```
env_view ext::env(basic_process_handle<Executor> & handle,error_code & ec)
```

AST · строки 121–128

```
123 Ветка препроцессора — #if defined(BOOST_PROCESS_V2_WINDOWS)
124   Возвращает env(handle.native_handle(), ec)
125   Ветка препроцессора — #else
126     Возвращает env(handle.id(), ec)
```

<a id="sym-1731457"></a>

## ext::env

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/env.hpp, строка 131 · function

```
env_view ext::env(basic_process_handle<Executor> & handle)
```

AST · строки 131–138

```
133 Ветка препроцессора — #if defined(BOOST_PROCESS_V2_WINDOWS)
134   Возвращает env(handle.native_handle())
135   Ветка препроцессора — #else
136     Возвращает env(handle.id())
```

<a id="sym-1731458"></a>

## ext::exe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/exe.hpp, строка 20 · prototype

```
BOOST_PROCESS_V2_DECL filesystem::path ext::exe(HANDLE handle,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731459"></a>

## ext::exe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/exe.hpp, строка 21 · prototype

```
BOOST_PROCESS_V2_DECL filesystem::path ext::exe(HANDLE handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731460"></a>

## ext::exe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/exe.hpp, строка 26 · prototype

```
BOOST_PROCESS_V2_DECL filesystem::path ext::exe(pid_type pid,error_code & ec)
```

Комментарий исходника

```
@{
Return the executable of another process by pid or handle.
```

<a id="sym-1731461"></a>

## ext::exe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/exe.hpp, строка 27 · prototype

```
BOOST_PROCESS_V2_DECL filesystem::path ext::exe(pid_type pid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731462"></a>

## ext::exe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/exe.hpp, строка 32 · function

```
filesystem::path ext::exe(basic_process_handle<Executor> & handle,error_code & ec)
```

AST · строки 32–39

```
34 Ветка препроцессора — #if defined(BOOST_PROCESS_V2_WINDOWS)
35   Возвращает exe(handle.native_handle(), ec)
36   Ветка препроцессора — #else
37     Возвращает exe(handle.id(), ec)
```

<a id="sym-1731463"></a>

## ext::exe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/ext/exe.hpp, строка 42 · function

```
filesystem::path ext::exe(basic_process_handle<Executor> & handle)
```

AST · строки 42–49

```
44 Ветка препроцессора — #if defined(BOOST_PROCESS_V2_WINDOWS)
45   Возвращает exe(handle.native_handle())
46   Ветка препроцессора — #else
47     Возвращает exe(handle.id())
```

<a id="sym-1731464"></a>

## current_pid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/pid.hpp, строка 42 · prototype

```
BOOST_PROCESS_V2_DECL pid_type current_pid()
```

Комментарий исходника

```
Get the process id of the current process.
```

<a id="sym-1731465"></a>

## all_pids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/pid.hpp, строка 45 · prototype

```
BOOST_PROCESS_V2_DECL std::vector<pid_type> all_pids(error_code & ec)
```

Комментарий исходника

```
List all available pids.
```

<a id="sym-1731466"></a>

## all_pids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/pid.hpp, строка 48 · prototype

```
BOOST_PROCESS_V2_DECL std::vector<pid_type> all_pids()
```

Комментарий исходника

```
List all available pids.
```

<a id="sym-1731467"></a>

## parent_pid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/pid.hpp, строка 51 · prototype

```
BOOST_PROCESS_V2_DECL pid_type parent_pid(pid_type pid,error_code & ec)
```

Комментарий исходника

```
return parent pid of pid.
```

<a id="sym-1731468"></a>

## parent_pid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/pid.hpp, строка 54 · prototype

```
BOOST_PROCESS_V2_DECL pid_type parent_pid(pid_type pid)
```

Комментарий исходника

```
return parent pid of pid.
```

<a id="sym-1731469"></a>

## child_pids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/pid.hpp, строка 57 · prototype

```
BOOST_PROCESS_V2_DECL std::vector<pid_type> child_pids(pid_type pid,error_code & ec)
```

Комментарий исходника

```
return child pids of pid.
```

<a id="sym-1731470"></a>

## child_pids

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/pid.hpp, строка 60 · prototype

```
BOOST_PROCESS_V2_DECL std::vector<pid_type> child_pids(pid_type pid)
```

Комментарий исходника

```
return child pids of pid.
```

<a id="sym-1731471"></a>

## basic_popen::basic_popen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 52 · prototype

```
basic_popen::basic_popen(basic_popen &&)
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731472"></a>

## basic_popen::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 54 · prototype

```
basic_popen & basic_popen::operator =(basic_popen &&)
```

Явное объявление · строки 54–54

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1731473"></a>

## basic_popen::basic_popen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 58 · function

```
basic_popen::basic_popen(basic_popen<Executor1> && lhs)
```

AST · строки 58–62

```
59 Инициализирует — : basic_process<Executor>(std::move(lhs)), stdin_(std::move(lhs.stdin_)), stdout_(std::move(lhs.stdout_))
61 Пустое тело функции.
```

<a id="sym-1731474"></a>

## basic_popen::basic_popen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 65 · function

```
basic_popen::basic_popen(executor_type exec)
```

AST · строки 65–65

```
65 Инициализирует — : basic_process<Executor>{std::move(exec)}
65 Пустое тело функции.
```

<a id="sym-1731475"></a>

## basic_popen::basic_popen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 69 · function

```
basic_popen::basic_popen(ExecutionContext & context,typename std::enable_if<is_convertible<ExecutionContext &,net::execution_context &>::value,void * >::type=nullptr)
```

AST файла · строки 69–75

```
73 Инициализирует — : basic_process<Executor>{context}
74 Пустое тело функции.
```

<a id="sym-1731476"></a>

## basic_popen::basic_popen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 79 · function

```
basic_popen::basic_popen(executor_type executor,const filesystem::path & exe,std::initializer_list<string_view> args,Inits &&...inits)
```

AST · строки 79–92

```
84 Инициализирует — : basic_process<Executor>(executor)
86 Операция — this->basic_process<Executor>::operator=( default_process_launcher()( this->get_executor(), exe, args, std::forward<Inits>(inits)..., process_stdio{stdin_, stdout_} ))
```

<a id="sym-1731477"></a>

## basic_popen::basic_popen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 96 · function

```
basic_popen::basic_popen(Launcher && launcher,executor_type executor,const filesystem::path & exe,std::initializer_list<string_view> args,Inits &&...inits)
```

AST · строки 96–110

```
102 Инициализирует — : basic_process<Executor>(executor)
104 Операция — this->basic_process<Executor>::operator=( std::forward<Launcher>(launcher)( this->get_executor(), exe, args, std::forward<Inits>(inits)..., process_stdio{stdin_, stdout_} ))
```

<a id="sym-1731478"></a>

## basic_popen::basic_popen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 114 · function

```
basic_popen::basic_popen(executor_type executor,const filesystem::path & exe,Args && args,Inits &&...inits)
```

AST · строки 114–126

```
118 Инициализирует — : basic_process<Executor>(executor)
120 Операция — this->basic_process<Executor>::operator=( default_process_launcher()( std::move(executor), exe, args, std::forward<Inits>(inits)..., process_stdio{stdin_, stdout_} ))
```

<a id="sym-1731479"></a>

## basic_popen::basic_popen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 130 · function

```
basic_popen::basic_popen(Launcher && launcher,executor_type executor,const filesystem::path & exe,Args && args,Inits &&...inits)
```

AST · строки 130–143

```
135 Инициализирует — : basic_process<Executor>(executor)
137 Операция — this->basic_process<Executor>::operator=( std::forward<Launcher>(launcher)( std::move(executor), exe, args, std::forward<Inits>(inits)..., process_stdio{stdin_, stdout_} ))
```

<a id="sym-1731480"></a>

## basic_popen::basic_popen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 147 · function

```
basic_popen::basic_popen(ExecutionContext & context,typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,const filesystem::path &>::type exe,std::initializer_list<string_view> args,Inits &&...inits)
```

AST · строки 147–163

```
155 Инициализирует — : basic_process<Executor>(context)
157 Операция — this->basic_process<Executor>::operator=( default_process_launcher()( this->get_executor(), exe, args, std::forward<Inits>(inits)..., process_stdio{stdin_, stdout_, {}} ))
```

<a id="sym-1731481"></a>

## basic_popen::basic_popen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 167 · function

```
basic_popen::basic_popen(Launcher && launcher,ExecutionContext & context,typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,const filesystem::path &>::type exe,std::initializer_list<string_view> args,Inits &&...inits)
```

AST · строки 167–184

```
176 Инициализирует — : basic_process<Executor>(context)
178 Операция — this->basic_process<Executor>::operator=( std::forward<Launcher>(launcher)( this->get_executor(), exe, args, std::forward<Inits>(inits)..., process_stdio{stdin_, stdout_, {}} ))
```

<a id="sym-1731482"></a>

## basic_popen::basic_popen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 188 · function

```
basic_popen::basic_popen(ExecutionContext & context,typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,const filesystem::path &>::type exe,Args && args,Inits &&...inits)
```

AST · строки 188–203

```
195 Инициализирует — : basic_process<Executor>(context)
197 Операция — this->basic_process<Executor>::operator=( default_process_launcher()( this->get_executor(), exe, args, std::forward<Inits>(inits)..., process_stdio{stdin_, stdout_} ))
```

<a id="sym-1731483"></a>

## basic_popen::basic_popen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 207 · function

```
basic_popen::basic_popen(Launcher && launcher,ExecutionContext & context,typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,const filesystem::path &>::type exe,Args && args,Inits &&...inits)
```

AST · строки 207–223

```
215 Инициализирует — : basic_process<Executor>(context)
217 Операция — this->basic_process<Executor>::operator=( std::forward<Launcher>(launcher)( this->get_executor(), exe, args, std::forward<Inits>(inits)..., process_stdio{stdin_, stdout_} ))
```

<a id="sym-1731484"></a>

## basic_popen::get_stdin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 232 · function

```
stdin_type & basic_popen::get_stdin()
```

Границы Ctags · строки 232–232

```
232 Возвращает stdin_
```

<a id="sym-1731485"></a>

## basic_popen::get_stdout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 234 · function

```
stdout_type & basic_popen::get_stdout()
```

Границы Ctags · строки 234–234

```
234 Возвращает stdout_
```

<a id="sym-1731486"></a>

## basic_popen::get_stdin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 237 · function

```
const stdin_type & basic_popen::get_stdin() const
```

Границы Ctags · строки 237–237

```
237 Возвращает stdin_
```

<a id="sym-1731487"></a>

## basic_popen::get_stdout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 239 · function

```
const stdout_type & basic_popen::get_stdout() const
```

Границы Ctags · строки 239–239

```
239 Возвращает stdout_
```

<a id="sym-1731488"></a>

## basic_popen::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 269 · function

```
std::size_t basic_popen::write_some(const ConstBufferSequence & buffers)
```

Возвращает результат stdin_.write_some с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает stdin_.write_some(buffers)
```

<a id="sym-1731489"></a>

## basic_popen::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 291 · function

```
std::size_t basic_popen::write_some(const ConstBufferSequence & buffers,error_code & ec)
```

Возвращает результат stdin_.write_some с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–295

```
294 Возвращает stdin_.write_some(buffers, ec)
```

<a id="sym-1731490"></a>

## basic_popen::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 341 · function

```
decltype(std::declval<stdin_type &> ().async_write_some (buffers,std::forward<WriteToken> (token))) basic_popen::async_write_some(const ConstBufferSequence & buffers,WriteToken && token=net::default_completion_token_t<executor_type> ())
```

AST · строки 341–346

```
345 Возвращает stdin_.async_write_some(buffers, std::forward<WriteToken>(token))
```

<a id="sym-1731491"></a>

## basic_popen::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 378 · function

```
std::size_t basic_popen::read_some(const MutableBufferSequence & buffers)
```

Возвращает результат stdout_.read_some с аргументами buffers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает stdout_.read_some(buffers)
```

<a id="sym-1731492"></a>

## basic_popen::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 401 · function

```
std::size_t basic_popen::read_some(const MutableBufferSequence & buffers,error_code & ec)
```

Возвращает результат stdout_.read_some с аргументами buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–405

```
404 Возвращает stdout_.read_some(buffers, ec)
```

<a id="sym-1731493"></a>

## basic_popen::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/popen.hpp, строка 453 · function

```
decltype(std::declval<stdout_type &> ().async_read_some (buffers,std::forward<ReadToken> (token))) basic_popen::async_read_some(const MutableBufferSequence & buffers,BOOST_ASIO_MOVE_ARG (ReadToken)token=net::default_completion_token_t<executor_type> ())
```

AST · строки 453–459

```
458 Возвращает stdout_.async_read_some(buffers, std::forward<ReadToken>(token))
```

<a id="sym-1731494"></a>

## posix::bind_fd::~bind_fd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/bind_fd.hpp, строка 25 · function

```
posix::bind_fd::~bind_fd()
```

AST · строки 25–29

```
27 Если (fd_needs_closing)
28   Вызывает ::close(fd)
```

<a id="sym-1731495"></a>

## posix::bind_fd::bind_fd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/bind_fd.hpp, строка 31 · prototype

```
posix::bind_fd::bind_fd()
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1731496"></a>

## posix::bind_fd::bind_fd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/bind_fd.hpp, строка 39 · function

```
posix::bind_fd::bind_fd(int target)
```

AST · строки 39–39

```
39 Инициализирует — : target(target), fd(target)
39 Пустое тело функции.
```

<a id="sym-1731497"></a>

## posix::bind_fd::bind_fd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/bind_fd.hpp, строка 62 · function

```
posix::bind_fd::bind_fd(int target,FILE * f)
```

AST · строки 62–62

```
62 Инициализирует — : bind_fd(target, fileno(f))
62 Пустое тело функции.
```

<a id="sym-1731498"></a>

## posix::bind_fd::bind_fd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/bind_fd.hpp, строка 71 · function

```
posix::bind_fd::bind_fd(int target,int fd)
```

AST · строки 71–71

```
71 Инициализирует — : target(target), fd(fd)
71 Пустое тело функции.
```

<a id="sym-1731499"></a>

## posix::bind_fd::bind_fd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/bind_fd.hpp, строка 80 · function

```
posix::bind_fd::bind_fd(int target,std::nullptr_t)
```

AST · строки 80–80

```
80 Инициализирует — : bind_fd(target, filesystem::path("/dev/null"))
80 Пустое тело функции.
```

<a id="sym-1731500"></a>

## posix::bind_fd::bind_fd

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/bind_fd.hpp, строка 89 · function

```
posix::bind_fd::bind_fd(int target,const filesystem::path & pth,int flags=O_RDWR|O_CREAT)
```

AST · строки 89–92

```
90 Инициализирует — : target(target), fd(::open(pth.c_str(), flags, 0660)), fd_needs_closing(true)
91 Пустое тело функции.
```

<a id="sym-1731501"></a>

## posix::bind_fd::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/bind_fd.hpp, строка 94 · function

```
error_code posix::bind_fd::on_setup(posix::default_launcher & launcher,const filesystem::path &,const char * const *)
```

AST · строки 94–98

```
96 Вызывает launcher.fd_whitelist.push_back(target)
97 Возвращает {}
```

<a id="sym-1731502"></a>

## posix::bind_fd::on_exec_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/bind_fd.hpp, строка 101 · function

```
error_code posix::bind_fd::on_exec_setup(posix::default_launcher &,const filesystem::path &,const char * const *)
```

AST · строки 101–106

```
103 Если (::dup2(fd, target) == -1)
104   Возвращает error_code(errno, system_category())
105 Возвращает error_code ()
```

<a id="sym-1731503"></a>

## posix::detail::invoke_on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 58 · function

```
error_code posix::detail::invoke_on_setup(Launcher &,const filesystem::path &,const char * const * (&),Init &&,base &&)
```

AST · строки 58–63

```
62 Возвращает error_code{}
```

<a id="sym-1731504"></a>

## posix::detail::invoke_on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 66 · function

```
decltype(init.on_setup (launcher,executable,cmd_line)) posix::detail::invoke_on_setup(Launcher & launcher,const filesystem::path & executable,const char * const * (& cmd_line),Init && init,derived &&)
```

Возвращает результат init.on_setup с аргументами launcher, executable, cmd_line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–72

```
71 Возвращает init.on_setup(launcher, executable, cmd_line)
```

<a id="sym-1731505"></a>

## posix::detail::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 75 · function

```
error_code posix::detail::on_setup(Launcher &,const filesystem::path &,const char * const * (&))
```

AST · строки 75–79

```
78 Возвращает error_code{}
```

<a id="sym-1731506"></a>

## posix::detail::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 82 · function

```
error_code posix::detail::on_setup(Launcher & launcher,const filesystem::path & executable,const char * const * (& cmd_line),Init1 && init1,Inits &&...inits)
```

AST · строки 82–91

```
86 Объявляет — auto ec = invoke_on_setup(launcher, executable, cmd_line, init1, derived{});
87 Если (ec)
88   Возвращает ec
89 Иначе
90   Возвращает on_setup(launcher, executable, cmd_line, inits...)
```

<a id="sym-1731507"></a>

## posix::detail::invoke_on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 95 · function

```
void posix::detail::invoke_on_error(Launcher &,const filesystem::path &,const char * const * (&),const error_code &,Init &&,base &&)
```

AST · строки 95–99

```
98 Пустое тело функции.
```

<a id="sym-1731508"></a>

## posix::detail::invoke_on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 102 · function

```
decltype(init.on_error (launcher,executable,cmd_line,ec)) posix::detail::invoke_on_error(Launcher & launcher,const filesystem::path & executable,const char * const * (& cmd_line),const error_code & ec,Init && init,derived &&)
```

Передаёт управление init.on_error с аргументами launcher, executable, cmd_line, ec. Сам вызов записан как отдельная инструкция.

AST · строки 102–108

```
107 Вызывает init.on_error(launcher, executable, cmd_line, ec)
```

<a id="sym-1731509"></a>

## posix::detail::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 111 · function

```
void posix::detail::on_error(Launcher &,const filesystem::path &,const char * const * (&),const error_code &)
```

AST · строки 111–115

```
114 Пустое тело функции.
```

<a id="sym-1731510"></a>

## posix::detail::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 118 · function

```
void posix::detail::on_error(Launcher & launcher,const filesystem::path & executable,const char * const * (& cmd_line),const error_code & ec,Init1 && init1,Inits &&...inits)
```

AST · строки 118–125

```
123 Вызывает invoke_on_error(launcher, executable, cmd_line, ec, init1, derived{})
124 Вызывает on_error(launcher, executable, cmd_line, ec, inits...)
```

<a id="sym-1731511"></a>

## posix::detail::invoke_on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 128 · function

```
void posix::detail::invoke_on_success(Launcher &,const filesystem::path &,const char * const * (&),Init &&,base &&)
```

AST · строки 128–132

```
131 Пустое тело функции.
```

<a id="sym-1731512"></a>

## posix::detail::invoke_on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 135 · function

```
decltype(init.on_success (launcher,executable,cmd_line)) posix::detail::invoke_on_success(Launcher & launcher,const filesystem::path & executable,const char * const * (& cmd_line),Init && init,derived &&)
```

Передаёт управление init.on_success с аргументами launcher, executable, cmd_line. Сам вызов записан как отдельная инструкция.

AST · строки 135–141

```
140 Вызывает init.on_success(launcher, executable, cmd_line)
```

<a id="sym-1731513"></a>

## posix::detail::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 144 · function

```
void posix::detail::on_success(Launcher &,const filesystem::path &,const char * const * (&))
```

AST · строки 144–147

```
146 Пустое тело функции.
```

<a id="sym-1731514"></a>

## posix::detail::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 150 · function

```
void posix::detail::on_success(Launcher & launcher,const filesystem::path & executable,const char * const * (& cmd_line),Init1 && init1,Inits &&...inits)
```

AST · строки 150–156

```
154 Вызывает invoke_on_success(launcher, executable, cmd_line, init1, derived{})
155 Вызывает on_success(launcher, executable, cmd_line, inits...)
```

<a id="sym-1731515"></a>

## posix::detail::invoke_on_fork_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 159 · function

```
void posix::detail::invoke_on_fork_error(Launcher &,const filesystem::path &,const char * const * (&),const error_code &,Init &&,base &&)
```

AST · строки 159–163

```
162 Пустое тело функции.
```

<a id="sym-1731516"></a>

## posix::detail::invoke_on_fork_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 166 · function

```
decltype(init.on_fork_error (launcher,executable,cmd_line,ec)) posix::detail::invoke_on_fork_error(Launcher & launcher,const filesystem::path & executable,const char * const * (& cmd_line),const error_code & ec,Init && init,derived &&)
```

Передаёт управление init.on_fork_error с аргументами launcher, executable, cmd_line, ec. Сам вызов записан как отдельная инструкция.

AST · строки 166–172

```
171 Вызывает init.on_fork_error(launcher, executable, cmd_line, ec)
```

<a id="sym-1731517"></a>

## posix::detail::on_fork_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 175 · function

```
void posix::detail::on_fork_error(Launcher &,const filesystem::path &,const char * const * (&),const error_code &)
```

AST · строки 175–179

```
178 Пустое тело функции.
```

<a id="sym-1731518"></a>

## posix::detail::on_fork_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 182 · function

```
void posix::detail::on_fork_error(Launcher & launcher,const filesystem::path & executable,const char * const * (& cmd_line),const error_code & ec,Init1 && init1,Inits &&...inits)
```

AST · строки 182–189

```
187 Вызывает invoke_on_fork_error(launcher, executable, cmd_line, ec, init1, derived{})
188 Вызывает on_fork_error(launcher, executable, cmd_line, ec, inits...)
```

<a id="sym-1731519"></a>

## posix::detail::invoke_on_exec_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 192 · function

```
error_code posix::detail::invoke_on_exec_setup(Launcher &,const filesystem::path &,const char * const * (&),Init &&,base &&)
```

AST · строки 192–197

```
196 Возвращает error_code{}
```

<a id="sym-1731520"></a>

## posix::detail::invoke_on_exec_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 200 · function

```
decltype(init.on_exec_setup (launcher,executable,cmd_line)) posix::detail::invoke_on_exec_setup(Launcher & launcher,const filesystem::path & executable,const char * const * (& cmd_line),Init && init,derived &&)
```

Возвращает результат init.on_exec_setup с аргументами launcher, executable, cmd_line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–206

```
205 Возвращает init.on_exec_setup(launcher, executable, cmd_line)
```

<a id="sym-1731521"></a>

## posix::detail::on_exec_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 209 · function

```
error_code posix::detail::on_exec_setup(Launcher &,const filesystem::path &,const char * const * (&))
```

AST · строки 209–213

```
212 Возвращает error_code{}
```

<a id="sym-1731522"></a>

## posix::detail::on_exec_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 216 · function

```
error_code posix::detail::on_exec_setup(Launcher & launcher,const filesystem::path & executable,const char * const * (& cmd_line),Init1 && init1,Inits &&...inits)
```

AST · строки 216–225

```
220 Объявляет — auto ec = invoke_on_exec_setup(launcher, executable, cmd_line, init1, derived{});
221 Если (ec)
222   Возвращает ec
223 Иначе
224   Возвращает on_exec_setup(launcher, executable, cmd_line, inits...)
```

<a id="sym-1731523"></a>

## posix::detail::invoke_on_exec_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 230 · function

```
void posix::detail::invoke_on_exec_error(Launcher &,const filesystem::path &,const char * const * (&),const error_code &,Init &&,base &&)
```

AST · строки 230–234

```
233 Пустое тело функции.
```

<a id="sym-1731524"></a>

## posix::detail::invoke_on_exec_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 237 · function

```
decltype(init.on_exec_error (launcher,executable,cmd_line,ec)) posix::detail::invoke_on_exec_error(Launcher & launcher,const filesystem::path & executable,const char * const * (& cmd_line),const error_code & ec,Init && init,derived &&)
```

Передаёт управление init.on_exec_error с аргументами launcher, executable, cmd_line, ec. Сам вызов записан как отдельная инструкция.

AST · строки 237–243

```
242 Вызывает init.on_exec_error(launcher, executable, cmd_line, ec)
```

<a id="sym-1731525"></a>

## posix::detail::on_exec_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 246 · function

```
void posix::detail::on_exec_error(Launcher &,const filesystem::path &,const char * const * (&),const error_code &)
```

AST · строки 246–250

```
249 Пустое тело функции.
```

<a id="sym-1731526"></a>

## posix::detail::on_exec_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 253 · function

```
void posix::detail::on_exec_error(Launcher & launcher,const filesystem::path & executable,const char * const * (& cmd_line),const error_code & ec,Init1 && init1,Inits &&...inits)
```

AST · строки 253–260

```
258 Вызывает invoke_on_exec_error(launcher, executable, cmd_line, ec, init1, derived{})
259 Вызывает on_exec_error(launcher, executable, cmd_line, ec, inits...)
```

<a id="sym-1731527"></a>

## posix::default_launcher::default_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 274 · prototype

```
posix::default_launcher::default_launcher()
```

Явное объявление · строки 274–274

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731528"></a>

## posix::default_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 277 · function

```
basic_process<typename ExecutionContext::executor_type> posix::default_launcher::operator ()(ExecutionContext & context,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 277–291

```
284 Объявляет — error_code ec;
285 Объявляет — auto proc = (*this)(context, ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
287 Если (ec)
288   Вызывает v2::detail::throw_error(ec, "default_launcher")
290 Возвращает proc
```

<a id="sym-1731529"></a>

## posix::default_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 295 · function

```
basic_process<typename ExecutionContext::executor_type> posix::default_launcher::operator ()(ExecutionContext & context,error_code & ec,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 295–304

```
303 Возвращает (*this)(context.get_executor(), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...)
```

<a id="sym-1731530"></a>

## posix::default_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 307 · function

```
basic_process<Executor> posix::default_launcher::operator ()(Executor exec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 307–322

```
315 Объявляет — error_code ec;
316 Объявляет — auto proc = (*this)(std::move(exec), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
318 Если (ec)
319   Вызывает v2::detail::throw_error(ec, "default_launcher")
321 Возвращает proc
```

<a id="sym-1731531"></a>

## posix::default_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 325 · function

```
basic_process<Executor> posix::default_launcher::operator ()(Executor exec,error_code & ec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 325–422

```
334 Объявляет — auto argv = this->build_argv_(executable, std::forward<Args>(args));
336 Объявляет — pipe_guard pg;
337 Если (::pipe(pg.p))
339   Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, errno, system_category())
340   Возвращает basic_process<Executor>{exec}
342 Если (::fcntl(pg.p[1], F_SETFD, FD_CLOEXEC))
344   Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, errno, system_category())
345   Возвращает basic_process<Executor>{exec}
347 Записывает в ec значение detail::on_setup(*this, executable, argv, inits ...)
348 Если (ec)
350   Вызывает detail::on_error(*this, executable, argv, ec, inits...)
351   Возвращает basic_process<Executor>(exec)
353 Вызывает fd_whitelist.push_back(pg.p[1])
355 Объявляет — auto & ctx = net::query( exec, net::execution::context);
357 Ветка препроцессора — #if !defined(BOOST_PROCESS_V2_DISABLE_NOTIFY_FORK)
358   Вызывает ctx.notify_fork(net::execution_context::fork_prepare)
360 Записывает в pid значение ::fork()
361 Если (pid == -1)
363   Ветка препроцессора — #if !defined(BOOST_PROCESS_V2_DISABLE_NOTIFY_FORK)
364     Вызывает ctx.notify_fork(net::execution_context::fork_parent)
366   Вызывает detail::on_fork_error(*this, executable, argv, ec, inits...)
367   Вызывает detail::on_error(*this, executable, argv, ec, inits...)
369   Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, errno, system_category())
370   Возвращает basic_process<Executor>{exec}
372 Иначе
372   Если (pid == 0)
374     Вызывает ::close(pg.p[0])
375     Ветка препроцессора — #if !defined(BOOST_PROCESS_V2_DISABLE_NOTIFY_FORK)
376       Вызывает ctx.notify_fork(net::execution_context::fork_child)
378     Записывает в ec значение detail::on_exec_setup(*this, executable, argv, inits...)
379     Если (!ec)
381       Вызывает close_all_fds(ec)
383     Если (!ec)
384       Вызывает ::execve(executable.c_str(), const_cast<char * const *>(argv), const_cast<char * const *>(env))
386     Вызывает ignore_unused(::write(pg.p[1], &errno, sizeof(int)))
387     Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, errno, system_category())
388     Вызывает detail::on_exec_error(*this, executable, argv, ec, inits...)
389     Вызывает ::exit(EXIT_FAILURE)
390     Возвращает basic_process<Executor>{exec}
392 Ветка препроцессора — #if !defined(BOOST_PROCESS_V2_DISABLE_NOTIFY_FORK)
393   Вызывает ctx.notify_fork(net::execution_context::fork_parent)
395 Вызывает ::close(pg.p[1])
396 Записывает в pg.p[1] значение -1
397 Объявляет — int child_error{0};
398 Объявляет — int count = -1;
399 Цикл с условием — while ((count = ::read(pg.p[0], &child_error, sizeof(child_error))) == -1)
401   Объявляет — int err = errno;
402   Если ((err != EAGAIN) && (err != EINTR))
404     Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, err, system_category())
405     Выходит из ближайшего цикла или switch — break;
408 Если (count != 0)
409   Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, child_error, system_category())
411 Если (ec)
413   Вызывает detail::on_error(*this, executable, argv, ec, inits...)
414   Тело цикла — do
414     Вызывает ::waitpid(pid, nullptr, 0)
414   Условие продолжения — (errno == EINTR)
415   Возвращает basic_process<Executor>{exec}
418 Объявляет — basic_process<Executor> proc(exec, pid);
419 Вызывает detail::on_success(*this, executable, argv, ec, inits...)
420 Возвращает proc
```

<a id="sym-1731532"></a>

## posix::default_launcher::ignore_unused

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 425 · function

```
void posix::default_launcher::ignore_unused(std::size_t)
```

AST · строки 425–425

```
425 Пустое тело функции.
```

<a id="sym-1731533"></a>

## posix::default_launcher::close_all_fds

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 426 · function

```
void posix::default_launcher::close_all_fds(error_code & ec)
```

AST · строки 426–431

```
428 Вызывает std::sort(fd_whitelist.begin(), fd_whitelist.end())
429 Вызывает detail::close_all(fd_whitelist, ec)
430 Записывает в fd_whitelist значение {STDIN_FILENO, STDOUT_FILENO, STDERR_FILENO}
```

<a id="sym-1731534"></a>

## posix::default_launcher::pipe_guard::pipe_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 436 · function

```
posix::default_launcher::pipe_guard::pipe_guard()
```

AST · строки 436–436

```
436 Инициализирует — : p{-1,-1}
436 Пустое тело функции.
```

<a id="sym-1731535"></a>

## posix::default_launcher::pipe_guard::~pipe_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 438 · function

```
posix::default_launcher::pipe_guard::~pipe_guard()
```

AST · строки 438–444

```
440 Если (p[0] != -1)
441   Вызывает ::close(p[0])
442 Если (p[1] != -1)
443   Вызывает ::close(p[1])
```

<a id="sym-1731536"></a>

## posix::default_launcher::build_argv_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 452 · function

```
const char * const * posix::default_launcher::build_argv_(const filesystem::path & pt,const Args & args,typename std::enable_if<std::is_convertible<decltype(* std::begin (std::declval<Args> ())) ,cstring_ref>::value>::type * =nullptr)
```

AST · строки 452–466

```
458 Объявляет — const auto arg_cnt = std::distance(std::begin(args), std::end(args));
459 Вызывает argv_.reserve(arg_cnt + 2)
460 Вызывает argv_.push_back(pt.native().data())
461 Перебор — for (auto && arg : args)
462   Вызывает argv_.push_back(arg.c_str())
464 Вызывает argv_.push_back(nullptr)
465 Возвращает argv_.data()
```

<a id="sym-1731537"></a>

## posix::default_launcher::build_argv_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 468 · function

```
const char * const * posix::default_launcher::build_argv_(const filesystem::path &,const char ** argv)
```

AST · строки 468–471

```
470 Возвращает argv
```

<a id="sym-1731538"></a>

## posix::default_launcher::build_argv_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/default_launcher.hpp, строка 474 · function

```
const char * const * posix::default_launcher::build_argv_(const filesystem::path & pt,const Args & args,typename std::enable_if<!std::is_convertible<decltype(* std::begin (std::declval<Args> ())) ,cstring_ref>::value>::type * =nullptr)
```

AST · строки 474–495

```
480 Объявляет — const auto arg_cnt = std::distance(std::begin(args), std::end(args));
481 Вызывает argv_.reserve(arg_cnt + 2)
482 Вызывает argv_buffer_.reserve(arg_cnt)
483 Вызывает argv_.push_back(pt.native().data())
485 Операция — using char_type = typename decay<decltype((*std::begin(std::declval<Args>()))[0])>::type;
487 Перебор — for (basic_string_view<char_type> arg : args)
488   Вызывает argv_buffer_.push_back(v2::detail::conv_string<char>(arg.data(), arg.size()))
490 Перебор — for (auto && arg : argv_buffer_)
491   Вызывает argv_.push_back(arg.c_str())
493 Вызывает argv_.push_back(nullptr)
494 Возвращает argv_.data()
```

<a id="sym-1731539"></a>

## posix::detail::close_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/detail/close_handles.hpp, строка 20 · prototype

```
BOOST_PROCESS_V2_DECL void posix::detail::close_all(const std::vector<int> & whitelist,error_code & ec)
```

Комментарий исходника

```
whitelist must be ordered
```

<a id="sym-1731540"></a>

## posix::fork_and_forget_launcher::fork_and_forget_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/fork_and_forget_launcher.hpp, строка 18 · prototype

```
posix::fork_and_forget_launcher::fork_and_forget_launcher()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731541"></a>

## posix::fork_and_forget_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/fork_and_forget_launcher.hpp, строка 21 · function

```
basic_process<typename ExecutionContext::executor_type> posix::fork_and_forget_launcher::operator ()(ExecutionContext & context,const typename std::enable_if<is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 21–35

```
28 Объявляет — error_code ec;
29 Объявляет — auto proc = (*this)(context, ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
31 Если (ec)
32   Вызывает v2::detail::throw_error(ec, "fork_and_forget_launcher")
34 Возвращает proc
```

<a id="sym-1731542"></a>

## posix::fork_and_forget_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/fork_and_forget_launcher.hpp, строка 39 · function

```
basic_process<typename ExecutionContext::executor_type> posix::fork_and_forget_launcher::operator ()(ExecutionContext & context,error_code & ec,const typename std::enable_if<is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 39–48

```
47 Возвращает (*this)(context.get_executor(), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...)
```

<a id="sym-1731543"></a>

## posix::fork_and_forget_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/fork_and_forget_launcher.hpp, строка 51 · function

```
basic_process<Executor> posix::fork_and_forget_launcher::operator ()(Executor exec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 51–66

```
59 Объявляет — error_code ec;
60 Объявляет — auto proc = (*this)(std::move(exec), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
62 Если (ec)
63   Вызывает v2::detail::throw_error(ec, "fork_and_forget_launcher")
65 Возвращает proc
```

<a id="sym-1731544"></a>

## posix::fork_and_forget_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/fork_and_forget_launcher.hpp, строка 69 · function

```
basic_process<Executor> posix::fork_and_forget_launcher::operator ()(Executor exec,error_code & ec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 69–135

```
78 Объявляет — auto argv = this->build_argv_(executable, std::forward<Args>(args));
80 Записывает в ec значение detail::on_setup(*this, executable, argv, inits ...)
81 Если (ec)
83   Вызывает detail::on_error(*this, executable, argv, ec, inits...)
84   Возвращает basic_process<Executor>(exec)
87 Объявляет — auto & ctx = net::query( exec, net::execution::context);
89 Ветка препроцессора — #if !defined(BOOST_PROCESS_V2_DISABLE_NOTIFY_FORK)
90   Вызывает ctx.notify_fork(net::execution_context::fork_prepare)
92 Записывает в pid значение ::fork()
93 Если (pid == -1)
95   Ветка препроцессора — #if !defined(BOOST_PROCESS_V2_DISABLE_NOTIFY_FORK)
96     Вызывает ctx.notify_fork(net::execution_context::fork_parent)
98   Вызывает detail::on_fork_error(*this, executable, argv, ec, inits...)
99   Вызывает detail::on_fork_error(*this, executable, argv, ec, inits...)
100   Вызывает detail::on_error(*this, executable, argv, ec, inits...)
102   Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, errno, system_category())
103   Возвращает basic_process<Executor>{exec}
105 Иначе
105   Если (pid == 0)
107     Ветка препроцессора — #if !defined(BOOST_PROCESS_V2_DISABLE_NOTIFY_FORK)
108       Вызывает ctx.notify_fork(net::execution_context::fork_child)
110     Записывает в ec значение detail::on_exec_setup(*this, executable, argv, inits...)
111     Если (!ec)
112       Вызывает close_all_fds(ec)
113     Если (!ec)
114       Вызывает ::execve(executable.c_str(), const_cast<char * const *>(argv), const_cast<char * const *>(env))
116     Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, errno, system_category())
117     Вызывает detail::on_exec_error(*this, executable, argv, ec, inits...)
118     Вызывает ::exit(EXIT_FAILURE)
119     Возвращает basic_process<Executor>{exec}
121 Ветка препроцессора — #if !defined(BOOST_PROCESS_V2_DISABLE_NOTIFY_FORK)
122   Вызывает ctx.notify_fork(net::execution_context::fork_parent)
124 Если (ec)
126   Вызывает detail::on_error(*this, executable, argv, ec, inits...)
127   Тело цикла — do
127     Вызывает ::waitpid(pid, nullptr, 0)
127   Условие продолжения — (errno == EINTR)
128   Возвращает basic_process<Executor>{exec}
131 Объявляет — basic_process<Executor> proc(exec, pid);
132 Вызывает detail::on_success(*this, executable, argv, ec, inits...)
133 Возвращает proc
```

<a id="sym-1731545"></a>

## posix::pdfork_launcher::pdfork_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/pdfork_launcher.hpp, строка 23 · prototype

```
posix::pdfork_launcher::pdfork_launcher()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731546"></a>

## posix::pdfork_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/pdfork_launcher.hpp, строка 26 · function

```
basic_process<typename ExecutionContext::executor_type> posix::pdfork_launcher::operator ()(ExecutionContext & context,const typename std::enable_if<is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 26–40

```
33 Объявляет — error_code ec;
34 Объявляет — auto proc = (*this)(context, ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
36 Если (ec)
37   Вызывает v2::detail::throw_error(ec, "pdfork_launcher")
39 Возвращает proc
```

<a id="sym-1731547"></a>

## posix::pdfork_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/pdfork_launcher.hpp, строка 44 · function

```
basic_process<typename ExecutionContext::executor_type> posix::pdfork_launcher::operator ()(ExecutionContext & context,error_code & ec,const typename std::enable_if<is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 44–53

```
52 Возвращает (*this)(context.get_executor(), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...)
```

<a id="sym-1731548"></a>

## posix::pdfork_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/pdfork_launcher.hpp, строка 56 · function

```
basic_process<Executor> posix::pdfork_launcher::operator ()(Executor exec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 56–71

```
64 Объявляет — error_code ec;
65 Объявляет — auto proc = (*this)(std::move(exec), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
67 Если (ec)
68   Вызывает v2::detail::throw_error(ec, "pdfork_launcher")
70 Возвращает proc
```

<a id="sym-1731549"></a>

## posix::pdfork_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/pdfork_launcher.hpp, строка 74 · function

```
basic_process<Executor> posix::pdfork_launcher::operator ()(Executor exec,error_code & ec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 74–171

```
83 Объявляет — auto argv = this->build_argv_(executable, std::forward<Args>(args));
85 Объявляет — pipe_guard pg;
86 Если (::pipe(pg.p))
88   Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, errno, system_category())
89   Возвращает basic_process<Executor>{exec}
91 Если (::fcntl(pg.p[1], F_SETFD, FD_CLOEXEC))
93   Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, errno, system_category())
94   Возвращает basic_process<Executor>{exec}
96 Записывает в ec значение detail::on_setup(*this, executable, argv, inits ...)
97 Если (ec)
99   Вызывает detail::on_error(*this, executable, argv, ec, inits...)
100   Возвращает basic_process<Executor>(exec)
102 Вызывает fd_whitelist.push_back(pg.p[1])
104 Объявляет — auto & ctx = net::query( exec, net::execution::context);
106 Ветка препроцессора — #if !defined(BOOST_PROCESS_V2_DISABLE_NOTIFY_FORK)
107   Вызывает ctx.notify_fork(net::execution_context::fork_prepare)
109 Записывает в pid значение ::pdfork(&fd, PD_DAEMON | PD_CLOEXEC)
110 Если (pid == -1)
112   Ветка препроцессора — #if !defined(BOOST_PROCESS_V2_DISABLE_NOTIFY_FORK)
113     Вызывает ctx.notify_fork(net::execution_context::fork_parent)
115   Вызывает detail::on_fork_error(*this, executable, argv, ec, inits...)
116   Вызывает detail::on_error(*this, executable, argv, ec, inits...)
118   Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, errno, system_category())
119   Возвращает basic_process<Executor>{exec}
121 Иначе
121   Если (pid == 0)
123     Ветка препроцессора — #if !defined(BOOST_PROCESS_V2_DISABLE_NOTIFY_FORK)
124       Вызывает ctx.notify_fork(net::execution_context::fork_child)
126     Вызывает ::close(pg.p[0])
128     Записывает в ec значение detail::on_exec_setup(*this, executable, argv, inits...)
129     Если (!ec)
131       Вызывает close_all_fds(ec)
133     Если (!ec)
134       Вызывает ::execve(executable.c_str(), const_cast<char * const *>(argv), const_cast<char * const *>(env))
136     Вызывает default_launcher::ignore_unused(::write(pg.p[1], &errno, sizeof(int)))
137     Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, errno, system_category())
138     Вызывает detail::on_exec_error(*this, executable, argv, ec, inits...)
139     Вызывает ::exit(EXIT_FAILURE)
140     Возвращает basic_process<Executor>{exec}
142 Ветка препроцессора — #if !defined(BOOST_PROCESS_V2_DISABLE_NOTIFY_FORK)
143   Вызывает ctx.notify_fork(net::execution_context::fork_parent)
145 Вызывает ::close(pg.p[1])
146 Записывает в pg.p[1] значение -1
147 Объявляет — int child_error{0};
148 Объявляет — int count = -1;
149 Цикл с условием — while ((count = ::read(pg.p[0], &child_error, sizeof(child_error))) == -1)
151   Объявляет — int err = errno;
152   Если ((err != EAGAIN) && (err != EINTR))
154     Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, err, system_category())
155     Выходит из ближайшего цикла или switch — break;
158 Если (count != 0)
159   Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, child_error, system_category())
161 Если (ec)
163   Вызывает detail::on_error(*this, executable, argv, ec, inits...)
164   Тело цикла — do
164     Вызывает ::waitpid(pid, nullptr, 0)
164   Условие продолжения — (errno == EINTR)
165   Возвращает basic_process<Executor>{exec}
168 Объявляет — basic_process<Executor> proc(exec, pid, fd);
169 Вызывает detail::on_success(*this, executable, argv, ec, inits...)
170 Возвращает proc
```

<a id="sym-1731550"></a>

## posix::vfork_launcher::vfork_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/vfork_launcher.hpp, строка 20 · prototype

```
posix::vfork_launcher::vfork_launcher()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731551"></a>

## posix::vfork_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/vfork_launcher.hpp, строка 23 · function

```
basic_process<typename ExecutionContext::executor_type> posix::vfork_launcher::operator ()(ExecutionContext & context,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 23–37

```
30 Объявляет — error_code ec;
31 Объявляет — auto proc = (*this)(context, ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
33 Если (ec)
34   Вызывает v2::detail::throw_error(ec, "default_launcher")
36 Возвращает proc
```

<a id="sym-1731552"></a>

## posix::vfork_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/vfork_launcher.hpp, строка 41 · function

```
basic_process<typename ExecutionContext::executor_type> posix::vfork_launcher::operator ()(ExecutionContext & context,error_code & ec,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 41–50

```
49 Возвращает (*this)(context.get_executor(), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...)
```

<a id="sym-1731553"></a>

## posix::vfork_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/vfork_launcher.hpp, строка 53 · function

```
basic_process<Executor> posix::vfork_launcher::operator ()(Executor exec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 53–68

```
61 Объявляет — error_code ec;
62 Объявляет — auto proc = (*this)(std::move(exec), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
64 Если (ec)
65   Вызывает v2::detail::throw_error(ec, "default_launcher")
67 Возвращает proc
```

<a id="sym-1731554"></a>

## posix::vfork_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/posix/vfork_launcher.hpp, строка 71 · function

```
basic_process<Executor> posix::vfork_launcher::operator ()(Executor exec,error_code & ec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 71–132

```
80 Объявляет — auto argv = this->build_argv_(executable, std::forward<Args>(args));
82 Записывает в ec значение detail::on_setup(*this, executable, argv, inits ...)
83 Если (ec)
85   Вызывает detail::on_error(*this, executable, argv, ec, inits...)
86   Возвращает basic_process<Executor>(exec)
89 Объявляет — auto & ctx = net::query(exec, net::execution::context);
90 Ветка препроцессора — #if !defined(BOOST_PROCESS_V2_DISABLE_NOTIFY_FORK)
91   Вызывает ctx.notify_fork(net::execution_context::fork_prepare)
93 Записывает в pid значение ::vfork()
94 Если (pid == -1)
96   Ветка препроцессора — #if !defined(BOOST_PROCESS_V2_DISABLE_NOTIFY_FORK)
97     Вызывает ctx.notify_fork(net::execution_context::fork_parent)
99   Вызывает detail::on_fork_error(*this, executable, argv, ec, inits...)
100   Вызывает detail::on_error(*this, executable, argv, ec, inits...)
102   Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, errno, system_category())
103   Возвращает basic_process<Executor>{exec}
105 Иначе
105   Если (pid == 0)
107     Записывает в ec значение detail::on_exec_setup(*this, executable, argv, inits...)
108     Если (!ec)
109       Вызывает close_all_fds(ec)
110     Если (!ec)
111       Вызывает ::execve(executable.c_str(), const_cast<char * const *>(argv), const_cast<char * const *>(env))
113     Вызывает BOOST_PROCESS_V2_ASSIGN_EC(ec, errno, system_category())
114     Вызывает detail::on_exec_error(*this, executable, argv, ec, inits...)
115     Вызывает ::_exit(EXIT_FAILURE)
116     Возвращает basic_process<Executor>{exec}
118 Ветка препроцессора — #if !defined(BOOST_PROCESS_V2_DISABLE_NOTIFY_FORK)
119   Вызывает ctx.notify_fork(net::execution_context::fork_parent)
121 Если (ec)
123   Вызывает detail::on_error(*this, executable, argv, ec, inits...)
124   Тело цикла — do
124     Вызывает ::waitpid(pid, nullptr, 0)
124   Условие продолжения — (errno == EINTR)
125   Возвращает basic_process<Executor>{exec}
128 Объявляет — basic_process<Executor> proc(exec, pid);
129 Вызывает detail::on_success(*this, executable, argv, ec, inits...)
130 Возвращает proc
```

<a id="sym-1731555"></a>

## basic_process::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 43 · function

```
executor_type basic_process::get_executor()
```

Возвращает результат process_handle_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает process_handle_.get_executor()
```

<a id="sym-1731556"></a>

## basic_process::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 49 · function

```
handle_type & basic_process::handle()
```

Границы Ctags · строки 49–49

```
49 Возвращает process_handle_
```

<a id="sym-1731557"></a>

## basic_process::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 52 · function

```
const handle_type & basic_process::handle() const
```

Границы Ctags · строки 52–52

```
52 Возвращает process_handle_
```

<a id="sym-1731558"></a>

## basic_process::basic_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 67 · prototype

```
basic_process::basic_process()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731559"></a>

## basic_process::basic_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 69 · prototype

```
basic_process::basic_process(const basic_process &)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1731560"></a>

## basic_process::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 70 · prototype

```
basic_process & basic_process::operator =(const basic_process &)
```

Явное объявление · строки 70–70

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1731561"></a>

## basic_process::basic_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 73 · prototype

```
basic_process::basic_process(basic_process && lhs)
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731562"></a>

## basic_process::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 76 · prototype

```
basic_process & basic_process::operator =(basic_process && lhs)
```

Явное объявление · строки 76–76

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1731563"></a>

## basic_process::basic_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 80 · function

```
basic_process::basic_process(basic_process<Executor1> && lhs)
```

AST · строки 80–84

```
81 Инициализирует — : process_handle_(std::move(lhs.process_handle_)), exit_status_{lhs.exit_status_}
83 Пустое тело функции.
```

<a id="sym-1731564"></a>

## basic_process::basic_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 88 · function

```
basic_process::basic_process(executor_type executor,const filesystem::path & exe,std::initializer_list<string_view> args,Inits &&...inits)
```

AST · строки 88–95

```
93 Инициализирует — : basic_process(default_process_launcher()(std::move(executor), exe, args, std::forward<Inits>(inits)...))
94 Пустое тело функции.
```

<a id="sym-1731565"></a>

## basic_process::basic_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 99 · function

```
basic_process::basic_process(executor_type executor,const filesystem::path & exe,Args && args,Inits &&...inits)
```

AST · строки 99–106

```
103 Инициализирует — : basic_process(default_process_launcher()(std::move(executor), exe, std::forward<Args>(args), std::forward<Inits>(inits)...))
105 Пустое тело функции.
```

<a id="sym-1731566"></a>

## basic_process::basic_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 110 · function

```
basic_process::basic_process(ExecutionContext & context,typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,const filesystem::path &>::type exe,std::initializer_list<string_view> args,Inits &&...inits)
```

AST · строки 110–121

```
118 Инициализирует — : basic_process(default_process_launcher()(executor_type(context.get_executor()), exe, args, std::forward<Inits>(inits)...))
120 Пустое тело функции.
```

<a id="sym-1731567"></a>

## basic_process::basic_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 124 · function

```
basic_process::basic_process(ExecutionContext & context,typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,const filesystem::path &>::type exe,Args && args,Inits &&...inits)
```

AST · строки 124–134

```
131 Инициализирует — : basic_process(default_process_launcher()(executor_type(context.get_executor()), exe, std::forward<Args>(args), std::forward<Inits>(inits)...))
133 Пустое тело функции.
```

<a id="sym-1731568"></a>

## basic_process::basic_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 137 · function

```
basic_process::basic_process(executor_type exec,pid_type pid)
```

AST · строки 137–137

```
137 Инициализирует — : process_handle_(std::move(exec), pid)
137 Пустое тело функции.
```

<a id="sym-1731569"></a>

## basic_process::basic_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 140 · function

```
basic_process::basic_process(executor_type exec,pid_type pid,native_handle_type native_handle)
```

AST · строки 140–141

```
141 Инициализирует — : process_handle_(std::move(exec), pid, native_handle)
141 Пустое тело функции.
```

<a id="sym-1731570"></a>

## basic_process::basic_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 144 · function

```
basic_process::basic_process(executor_type exec)
```

AST · строки 144–144

```
144 Инициализирует — : process_handle_{std::move(exec)}
144 Пустое тело функции.
```

<a id="sym-1731571"></a>

## basic_process::basic_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 148 · function

```
basic_process::basic_process(ExecutionContext & context,pid_type pid,typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,void * >::type=nullptr)
```

AST · строки 148–152

```
152 Инициализирует — : process_handle_(context, pid)
152 Пустое тело функции.
```

<a id="sym-1731572"></a>

## basic_process::basic_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 156 · function

```
basic_process::basic_process(ExecutionContext & context,pid_type pid,native_handle_type native_handle,typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,void * >::type=nullptr)
```

AST · строки 156–160

```
160 Инициализирует — : process_handle_(context.get_executor(), pid, native_handle)
160 Пустое тело функции.
```

<a id="sym-1731573"></a>

## basic_process::basic_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 164 · function

```
basic_process::basic_process(ExecutionContext & context,typename std::enable_if<is_convertible<ExecutionContext &,net::execution_context &>::value,void * >::type=nullptr)
```

AST · строки 164–168

```
168 Инициализирует — : process_handle_(context.get_executor())
168 Пустое тело функции.
```

<a id="sym-1731574"></a>

## basic_process::~basic_process

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 173 · function

```
basic_process::~basic_process()
```

Передаёт управление process_handle_.terminate_if_running без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает process_handle_.terminate_if_running()
```

<a id="sym-1731575"></a>

## basic_process::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 180 · function

```
void basic_process::interrupt()
```

AST · строки 180–187

```
182 Объявляет — error_code ec;
183 Вызывает interrupt(ec)
184 Если (ec)
185   Выбрасывает исключение — throw system_error(ec, "interrupt failed");
```

<a id="sym-1731576"></a>

## basic_process::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 189 · function

```
void basic_process::interrupt(error_code & ec)
```

Передаёт управление process_handle_.interrupt с аргументами ec. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает process_handle_.interrupt(ec)
```

<a id="sym-1731577"></a>

## basic_process::request_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 195 · function

```
void basic_process::request_exit()
```

AST · строки 195–201

```
197 Объявляет — error_code ec;
198 Вызывает request_exit(ec)
199 Если (ec)
200   Выбрасывает исключение — throw system_error(ec, "request_exit failed");
```

<a id="sym-1731578"></a>

## basic_process::request_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 203 · function

```
void basic_process::request_exit(error_code & ec)
```

Передаёт управление process_handle_.request_exit с аргументами ec. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает process_handle_.request_exit(ec)
```

<a id="sym-1731579"></a>

## basic_process::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 209 · function

```
void basic_process::suspend(error_code & ec)
```

Передаёт управление process_handle_.suspend с аргументами ec. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает process_handle_.suspend(ec)
```

<a id="sym-1731580"></a>

## basic_process::suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 215 · function

```
void basic_process::suspend()
```

AST · строки 215–221

```
217 Объявляет — error_code ec;
218 Вызывает suspend(ec)
219 Если (ec)
220   Вызывает detail::throw_error(ec, "suspend")
```

<a id="sym-1731581"></a>

## basic_process::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 225 · function

```
void basic_process::resume(error_code & ec)
```

Передаёт управление process_handle_.resume с аргументами ec. Сам вызов записан как отдельная инструкция.

AST · строки 225–228

```
227 Вызывает process_handle_.resume(ec)
```

<a id="sym-1731582"></a>

## basic_process::resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 231 · function

```
void basic_process::resume()
```

AST · строки 231–237

```
233 Объявляет — error_code ec;
234 Вызывает suspend(ec)
235 Если (ec)
236   Вызывает detail::throw_error(ec, "resume")
```

<a id="sym-1731583"></a>

## basic_process::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 240 · function

```
void basic_process::terminate()
```

AST · строки 240–246

```
242 Объявляет — error_code ec;
243 Вызывает terminate(ec)
244 Если (ec)
245   Вызывает detail::throw_error(ec, "terminate failed")
```

<a id="sym-1731584"></a>

## basic_process::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 248 · function

```
void basic_process::terminate(error_code & ec)
```

Передаёт управление process_handle_.terminate с аргументами exit_status_, ec. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает process_handle_.terminate(exit_status_, ec)
```

<a id="sym-1731585"></a>

## basic_process::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 254 · function

```
int basic_process::wait()
```

AST · строки 254–262

```
256 Объявляет — error_code ec;
257 Если (running(ec))
258   Вызывает process_handle_.wait(exit_status_, ec)
259 Если (ec)
260   Вызывает detail::throw_error(ec, "wait failed")
261 Возвращает exit_code()
```

<a id="sym-1731586"></a>

## basic_process::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 264 · function

```
int basic_process::wait(error_code & ec)
```

AST · строки 264–269

```
266 Если (running(ec))
267   Вызывает process_handle_.wait(exit_status_, ec)
268 Возвращает exit_code()
```

<a id="sym-1731587"></a>

## basic_process::detach

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 272 · function

```
handle_type basic_process::detach()
```

AST · строки 272–279

```
274 Ветка препроцессора — #if defined(BOOST_PROCESS_V2_STANDALONE)
275   Возвращает std::exchange(process_handle_, get_executor())
276   Ветка препроцессора — #else
277     Возвращает boost::exchange(process_handle_, get_executor())
```

<a id="sym-1731588"></a>

## basic_process::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 281 · function

```
native_handle_type basic_process::native_handle()
```

Возвращает результат process_handle_.native_handle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–281

```
281 Возвращает process_handle_.native_handle()
```

<a id="sym-1731589"></a>

## basic_process::exit_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 283 · function

```
int basic_process::exit_code() const
```

Возвращает результат evaluate_exit_code с аргументами exit_status_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает evaluate_exit_code(exit_status_)
```

<a id="sym-1731590"></a>

## basic_process::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 289 · function

```
pid_type basic_process::id() const
```

Возвращает результат process_handle_.id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–289

```
289 Возвращает process_handle_.id()
```

<a id="sym-1731591"></a>

## basic_process::native_exit_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 293 · function

```
native_exit_code_type basic_process::native_exit_code() const
```

AST · строки 293–296

```
295 Возвращает exit_status_
```

<a id="sym-1731592"></a>

## basic_process::running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 301 · function

```
bool basic_process::running()
```

AST · строки 301–312

```
303 Объявляет — error_code ec;
304 Объявляет — native_exit_code_type exit_code{};
305 Объявляет — auto r = process_handle_.running(exit_code, ec);
306 Если (!ec && !r)
307   Записывает в exit_status_ значение exit_code
308 Иначе
309   Вызывает detail::throw_error(ec, "running failed")
311 Возвращает r
```

<a id="sym-1731593"></a>

## basic_process::running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 315 · function

```
bool basic_process::running(error_code & ec)
```

AST · строки 315–322

```
317 Объявляет — native_exit_code_type exit_code{};
318 Объявляет — auto r = process_handle_.running(exit_code, ec);
319 Если (!ec && !r)
320   Записывает в exit_status_ значение exit_code
321 Возвращает r
```

<a id="sym-1731594"></a>

## basic_process::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 326 · function

```
bool basic_process::is_open() const
```

Возвращает результат process_handle_.is_open без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–326

```
326 Возвращает process_handle_.is_open()
```

<a id="sym-1731595"></a>

## basic_process::async_wait_op_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 344 · function

```
void basic_process::async_wait_op_::operator ()(Self && self)
```

AST · строки 344–363

```
346 Если (!process_is_running(res))
348   Операция — struct completer { int code; typename std::decay<Self>::type self; void operator()() { self.complete(error_code{}, evaluate_exit_code(code)); } }
358   Вызывает net::post(handle.get_executor(), completer{static_cast<int>(res), std::move(self)})
361 Иначе
362   Вызывает handle.async_wait(std::move(self))
```

<a id="sym-1731596"></a>

## basic_process::async_wait_op_::operator ()::completer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 352 · function

```
void basic_process::async_wait_op_::operator ()::completer::operator ()()
```

AST · строки 352–355

```
354 Вызывает self.complete(error_code{}, evaluate_exit_code(code))
```

<a id="sym-1731597"></a>

## basic_process::async_wait_op_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 366 · function

```
void basic_process::async_wait_op_::operator ()(Self && self,error_code ec,native_exit_code_type code)
```

AST · строки 366–376

```
368 Если (!ec && process_is_running(code))
369   Вызывает handle.async_wait(std::move(self))
370 Иначе
372   Если (!ec)
373     Записывает в res значение code
374   Вызывает std::move(self).complete(ec, evaluate_exit_code(code))
```

<a id="sym-1731598"></a>

## basic_process::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process.hpp, строка 383 · function

```
decltype(net::async_compose<WaitHandler,void (error_code,int)> (async_wait_op_{process_handle_, exit_status_},handler,process_handle_)) basic_process::async_wait(WaitHandler && handler=net::default_completion_token_t<executor_type> ())
```

AST · строки 383–389

```
387 Возвращает net::async_compose<WaitHandler, void (error_code, int)>( async_wait_op_{process_handle_, exit_status_}, handler, process_handle_)
```

<a id="sym-1731599"></a>

## basic_process_handle::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 46 · prototype

```
executor_type basic_process_handle::get_executor()
```

Комментарий исходника

```
Getter for the executor
```

<a id="sym-1731600"></a>

## basic_process_handle::basic_process_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 62 · prototype

```
basic_process_handle::basic_process_handle(ExecutionContext & context)
```

Комментарий исходника

```
@tparam ExecutionContext The context must fulfill the asio::execution_context requirements
```

<a id="sym-1731601"></a>

## basic_process_handle::basic_process_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 65 · prototype

```
basic_process_handle::basic_process_handle(executor_type executor)
```

Комментарий исходника

```
Construct an empty process_handle from an executor.
```

<a id="sym-1731602"></a>

## basic_process_handle::basic_process_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 71 · prototype

```
basic_process_handle::basic_process_handle(executor_type executor,pid_type pid)
```

Комментарий исходника

```
On NON-linux posix systems this call is not able to obtain a file-descriptor and will thus 
rely on signals.
```

<a id="sym-1731603"></a>

## basic_process_handle::basic_process_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 76 · prototype

```
basic_process_handle::basic_process_handle(executor_type executor,pid_type pid,native_handle_type process_handle)
```

Комментарий исходника

```
On some non-linux posix systems this overload is not present.
```

<a id="sym-1731604"></a>

## basic_process_handle::basic_process_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 80 · prototype

```
basic_process_handle::basic_process_handle(basic_process_handle<Executor1> && handle)
```

Комментарий исходника

```
Move construct and rebind the executor.
```

<a id="sym-1731605"></a>

## basic_process_handle::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 83 · function

```
pid_type basic_process_handle::id() const
```

AST · строки 83–84

```
84 Возвращает pid_
```

<a id="sym-1731606"></a>

## basic_process_handle::terminate_if_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 87 · prototype

```
void basic_process_handle::terminate_if_running(error_code &)
```

Комментарий исходника

```
Terminate the process if it's still running and ignore the result
```

<a id="sym-1731607"></a>

## basic_process_handle::terminate_if_running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 90 · prototype

```
void basic_process_handle::terminate_if_running()
```

Комментарий исходника

```
Throwing @overload void terminate_if_running(error_code & ec;
```

<a id="sym-1731608"></a>

## basic_process_handle::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 92 · prototype

```
void basic_process_handle::wait(native_exit_code_type & exit_status,error_code & ec)
```

Комментарий исходника

```
wait for the process to exit and store the exit code in exit_status.
```

<a id="sym-1731609"></a>

## basic_process_handle::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 94 · prototype

```
void basic_process_handle::wait(native_exit_code_type & exit_status)
```

Комментарий исходника

```
Throwing @overload wait(native_exit_code_type &exit_code, error_code & ec)
```

<a id="sym-1731610"></a>

## basic_process_handle::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 98 · prototype

```
void basic_process_handle::interrupt(error_code & ec)
```

Комментарий исходника

```
Maybe be ignored by the subprocess.
```

<a id="sym-1731611"></a>

## basic_process_handle::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 101 · prototype

```
void basic_process_handle::interrupt()
```

Комментарий исходника

```
Throwing @overload void interrupt()
```

<a id="sym-1731612"></a>

## basic_process_handle::request_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 104 · prototype

```
void basic_process_handle::request_exit(error_code & ec)
```

Комментарий исходника

```
Sends the process a signal to ask for a graceful shutdown. Maybe be ignored by the subprocess.
```

<a id="sym-1731613"></a>

## basic_process_handle::request_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 107 · prototype

```
void basic_process_handle::request_exit()
```

Комментарий исходника

```
Throwing @overload void request_exit(error_code & ec)
```

<a id="sym-1731614"></a>

## basic_process_handle::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 112 · prototype

```
void basic_process_handle::terminate(native_exit_code_type & exit_status)
```

Комментарий исходника

```
Throwing @overload void terminate(native_exit_code_type &exit_code, error_code & ec)
```

<a id="sym-1731615"></a>

## basic_process_handle::running

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 119 · prototype

```
bool basic_process_handle::running(native_exit_code_type & exit_code)
```

Комментарий исходника

```
Throwing @overload bool running(native_exit_code_type &exit_code, error_code & ec)
```

<a id="sym-1731616"></a>

## basic_process_handle::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 122 · prototype

```
bool basic_process_handle::is_open() const
```

Комментарий исходника

```
Check if the process handle is referring to an existing process.
```

<a id="sym-1731617"></a>

## basic_process_handle::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/process_handle.hpp, строка 127 · prototype

```
auto basic_process_handle::async_wait(WaitHandler && handler=net::default_completion_token_t<executor_type> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-1731618"></a>

## get_shell_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 20 · prototype

```
BOOST_PROCESS_V2_BEGIN_NAMESPACE BOOST_PROCESS_V2_DECL const error_category & get_shell_category()
```

Комментарий исходника

```
Error category used by the shell parser.
```

<a id="sym-1731619"></a>

## shell::shell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 57 · prototype

```
shell::shell()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731620"></a>

## shell::shell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 60 · function

```
shell::shell(basic_string_view<Char,Traits> input)
```

AST · строки 60–64

```
61 Инициализирует — : buffer_(detail::conv_string<char_type>(input.data(), input.size()))
63 Вызывает parse_()
```

<a id="sym-1731621"></a>

## shell::shell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 66 · function

```
shell::shell(basic_cstring_ref<char_type> input)
```

AST · строки 66–66

```
66 Инициализирует — : input_(input)
66 Вызывает parse_()
```

<a id="sym-1731622"></a>

## shell::shell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 67 · function

```
shell::shell(basic_string_view<typename std::conditional<std::is_same<char_type,char>::value,wchar_t,char>::type> input)
```

AST · строки 67–73

```
70 Инициализирует — : buffer_(detail::conv_string<char_type>(input.data(), input.size()))
72 Вызывает parse_()
```

<a id="sym-1731623"></a>

## shell::shell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 75 · prototype

```
shell::shell(const shell &)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1731624"></a>

## shell::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 76 · prototype

```
shell & shell::operator =(const shell &)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1731625"></a>

## shell::shell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 78 · function

```
shell::shell(shell && lhs)
```

AST · строки 78–87

```
79 Инициализирует — : buffer_(std::move(lhs.buffer_)), input_(std::move(lhs.input_)), argc_(boost::exchange(lhs.argc_, 0)), argv_(boost::exchange(lhs.argv_, nullptr)) #if defined(BOOST_PROCESS_V2_POSIX) , free_argv_(boost::exchange(lhs.free_argv_, nullptr))
86 Пустое тело функции.
```

<a id="sym-1731626"></a>

## shell::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 88 · function

```
shell & shell::operator =(shell && lhs)
```

Границы Ctags · строки 88–99

```
90 Объявляет — shell tmp(std::move(*this));
91 Записывает в buffer_ значение std::move(lhs.buffer_)
92 Записывает в input_ значение std::move(lhs.input_)
93 Записывает в argc_ значение boost::exchange(lhs.argc_, 0)
94 Записывает в argv_ значение boost::exchange(lhs.argv_, nullptr)
95 Ветка препроцессора — #if defined(BOOST_PROCESS_V2_POSIX)
96   Записывает в free_argv_ значение boost::exchange(lhs.free_argv_, nullptr)
98 Возвращает *this
```

<a id="sym-1731627"></a>

## shell::argc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 102 · function

```
int shell::argc() const
```

AST · строки 102–102

```
102 Возвращает argc_
```

<a id="sym-1731628"></a>

## shell::argv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 103 · function

```
char_type ** shell::argv() const
```

AST · строки 103–103

```
103 Возвращает argv_
```

<a id="sym-1731629"></a>

## shell::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 105 · function

```
char_type ** shell::begin() const
```

Возвращает результат argv без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–105

```
105 Возвращает argv()
```

<a id="sym-1731630"></a>

## shell::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 106 · function

```
char_type ** shell::end() const
```

AST · строки 106–106

```
106 Возвращает argv() + argc()
```

<a id="sym-1731631"></a>

## shell::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 108 · function

```
bool shell::empty() const
```

AST · строки 108–108

```
108 Возвращает argc() == 0
```

<a id="sym-1731632"></a>

## shell::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 109 · function

```
std::size_t shell::size() const
```

AST · строки 109–109

```
109 Возвращает static_cast<std::size_t>(argc())
```

<a id="sym-1731633"></a>

## shell::args

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 111 · prototype

```
BOOST_PROCESS_V2_DECL args_type shell::args() const
```

Комментарий исходника

```
Native representation of the arguments to be used - excluding the executable
```

<a id="sym-1731634"></a>

## shell::exe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 113 · function

```
filesystem::path shell::exe(Environment && env=environment::current ()) const
```

AST · строки 113–119

```
115 Если (argc() == 0)
116   Возвращает ""
117 Иначе
118   Возвращает environment::find_executable(0[argv()], std::forward<Environment>(env))
```

<a id="sym-1731635"></a>

## shell::~shell

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 120 · prototype

```
BOOST_PROCESS_V2_DECL shell::~shell()
```

Реализация для этой записи пока не установлена.

<a id="sym-1731636"></a>

## shell::parse_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/shell.hpp, строка 126 · prototype

```
BOOST_PROCESS_V2_DECL void shell::parse_()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 63](symbols-1732.md#sym-1731620) · [строка 66](symbols-1732.md#sym-1731621) · [строка 72](symbols-1732.md#sym-1731622)

<a id="sym-1731637"></a>

## process_start_dir::process_start_dir

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/start_dir.hpp, строка 24 · function

```
process_start_dir::process_start_dir(filesystem::path start_dir)
```

AST · строки 24–26

```
24 Инициализирует — : start_dir(std::move(start_dir))
25 Пустое тело функции.
```

<a id="sym-1731638"></a>

## process_start_dir::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/start_dir.hpp, строка 29 · function

```
error_code process_start_dir::on_setup(windows::default_launcher & launcher,const filesystem::path &,const std::wstring &)
```

AST · строки 29–34

```
32 Записывает в launcher.current_directory значение start_dir
33 Возвращает error_code {}
```

<a id="sym-1731639"></a>

## process_start_dir::on_exec_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/start_dir.hpp, строка 37 · function

```
error_code process_start_dir::on_exec_setup(posix::default_launcher &,const filesystem::path &,const char * const *)
```

AST · строки 37–44

```
40 Если (::chdir(start_dir.c_str()) == -1)
41   Возвращает detail::get_last_error()
42 Иначе
43   Возвращает error_code ()
```

<a id="sym-1731640"></a>

## detail::handle_closer::handle_closer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/stdio.hpp, строка 40 · prototype

```
detail::handle_closer::handle_closer()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731641"></a>

## detail::handle_closer::handle_closer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/stdio.hpp, строка 41 · function

```
detail::handle_closer::handle_closer(bool close)
```

AST · строки 41–41

```
41 Инициализирует — : close(close)
41 Пустое тело функции.
```

<a id="sym-1731642"></a>

## detail::handle_closer::handle_closer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/stdio.hpp, строка 42 · function

```
detail::handle_closer::handle_closer(DWORD flags)
```

AST · строки 42–42

```
42 Инициализирует — : close(false), flags{flags}
42 Пустое тело функции.
```

<a id="sym-1731643"></a>

## detail::handle_closer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/stdio.hpp, строка 45 · function

```
void detail::handle_closer::operator ()(HANDLE h) const
```

AST · строки 45–52

```
47 Если (close)
48   Вызывает ::CloseHandle(h)
49 Иначе
49   Если (flags != 0xFFFFFFFFu)
50     Вызывает ::SetHandleInformation(h, 0xFFFFFFFFu, flags)
```

<a id="sym-1731644"></a>

## detail::process_io_binding::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/stdio.hpp, строка 61 · function

```
HANDLE detail::process_io_binding::prepare()
```

AST · строки 61–66

```
63 Объявляет — auto hh = h.get();
64 Вызывает ::SetHandleInformation(hh, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT)
65 Возвращает hh
```

<a id="sym-1731645"></a>

## detail::process_io_binding::get_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/stdio.hpp, строка 70 · function

```
DWORD detail::process_io_binding::get_flags(HANDLE h)
```

AST · строки 70–80

```
72 Объявляет — DWORD res;
73 Если (!::GetHandleInformation(h, &res))
75   Объявляет — error_code ec;
76   Вызывает BOOST_PROCESS_V2_ASSIGN_LAST_ERROR(ec)
77   Выбрасывает исключение — throw system_error(ec, "get_flags");
79 Возвращает res
```

<a id="sym-1731646"></a>

## detail::process_io_binding::process_io_binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/stdio.hpp, строка 82 · prototype

```
detail::process_io_binding::process_io_binding()
```

Явное объявление · строки 82–82

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731647"></a>

## detail::process_io_binding::process_io_binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/stdio.hpp, строка 89 · function

```
detail::process_io_binding::process_io_binding(FILE * f)
```

AST · строки 89–89

```
89 Инициализирует — : process_io_binding(reinterpret_cast<HANDLE>(::_get_osfhandle(_fileno(f))))
89 Пустое тело функции.
```

<a id="sym-1731648"></a>

## detail::process_io_binding::process_io_binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/stdio.hpp, строка 90 · function

```
detail::process_io_binding::process_io_binding(HANDLE h)
```

AST · строки 90–90

```
90 Инициализирует — : h{h, get_flags(h)}
90 Пустое тело функции.
```

<a id="sym-1731649"></a>

## detail::process_io_binding::process_io_binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/stdio.hpp, строка 91 · function

```
detail::process_io_binding::process_io_binding(std::nullptr_t)
```

AST · строки 91–91

```
91 Инициализирует — : process_io_binding(filesystem::path("NUL"))
91 Пустое тело функции.
```

<a id="sym-1731650"></a>

## detail::process_io_binding::process_io_binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/stdio.hpp, строка 93 · function

```
detail::process_io_binding::process_io_binding(const T & pth)
```

AST · строки 93–104

```
94 Инициализирует — : h(::CreateFileW( pth.c_str(), Target == STD_INPUT_HANDLE ? GENERIC_READ : GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, nullptr, OPEN_ALWAYS, FILE_ATTRIBUTE_NORMAL, nullptr ), true)
103 Пустое тело функции.
```

<a id="sym-1731651"></a>

## detail::process_io_binding::process_io_binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/stdio.hpp, строка 108 · function

```
detail::process_io_binding::process_io_binding(net::basic_readable_pipe<Executor> & pipe)
```

AST · строки 108–125

```
110 Если (Target == STD_INPUT_HANDLE)
112   Объявляет — auto h_ = pipe.native_handle();
113   Записывает в h значение std::unique_ptr<void, handle_closer>{h_, get_flags(h_)}
114   Завершает вызов без значения
117 Объявляет — net::detail::native_pipe_handle p[2];
118 Объявляет — error_code ec;
119 Вызывает net::detail::create_pipe(p, ec)
120 Если (ec)
121   Вызывает detail::throw_error(ec, "create_pipe")
123 Записывает в h значение std::unique_ptr<void, handle_closer>{p[1], true}
124 Вызывает pipe.assign(p[0])
```

<a id="sym-1731652"></a>

## detail::process_io_binding::process_io_binding

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/stdio.hpp, строка 129 · function

```
detail::process_io_binding::process_io_binding(net::basic_writable_pipe<Executor> & pipe)
```

AST · строки 129–145

```
131 Если (Target != STD_INPUT_HANDLE)
133   Объявляет — auto h_ = pipe.native_handle();
134   Записывает в h значение std::unique_ptr<void, handle_closer>{h_, get_flags(h_)}
135   Завершает вызов без значения
137 Объявляет — net::detail::native_pipe_handle p[2];
138 Объявляет — error_code ec;
139 Вызывает net::detail::create_pipe(p, ec)
140 Если (ec)
141   Вызывает detail::throw_error(ec, "create_pipe")
143 Записывает в h значение std::unique_ptr<void, handle_closer>{p[0], true}
144 Вызывает pipe.assign(p[1])
```

<a id="sym-1731653"></a>

## process_stdio::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/stdio.hpp, строка 331 · function

```
error_code process_stdio::on_setup(windows::default_launcher & launcher,const filesystem::path &,const std::wstring &)
```

AST · строки 331–342

```
333 Обновляет launcher.startup_info.StartupInfo.dwFlags операцией |= с STARTF_USESTDHANDLES
334 Записывает в launcher.startup_info.StartupInfo.hStdInput значение in.prepare()
335 Записывает в launcher.startup_info.StartupInfo.hStdOutput значение out.prepare()
336 Записывает в launcher.startup_info.StartupInfo.hStdError значение err.prepare()
337 Вызывает launcher.inherited_handles.reserve(launcher.inherited_handles.size() + 3)
338 Вызывает launcher.inherited_handles.push_back(launcher.startup_info.StartupInfo.hStdInput)
339 Вызывает launcher.inherited_handles.push_back(launcher.startup_info.StartupInfo.hStdOutput)
340 Вызывает launcher.inherited_handles.push_back(launcher.startup_info.StartupInfo.hStdError)
341 Возвращает error_code {}
```

<a id="sym-1731654"></a>

## process_stdio::on_exec_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/stdio.hpp, строка 344 · function

```
error_code process_stdio::on_exec_setup(posix::default_launcher &,const filesystem::path &,const char * const *)
```

AST · строки 344–356

```
346 Если (::dup2(in.fd, in.target) == -1)
347   Возвращает error_code(errno, system_category())
349 Если (::dup2(out.fd, out.target) == -1)
350   Возвращает error_code(errno, system_category())
352 Если (::dup2(err.fd, err.target) == -1)
353   Возвращает error_code(errno, system_category())
355 Возвращает error_code {}
```

<a id="sym-1731655"></a>

## windows::as_user_launcher::as_user_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/as_user_launcher.hpp, строка 26 · function

```
windows::as_user_launcher::as_user_launcher(HANDLE token=INVALID_HANDLE_VALUE)
```

AST · строки 26–26

```
26 Инициализирует — : token(token)
26 Пустое тело функции.
```

<a id="sym-1731656"></a>

## windows::as_user_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/as_user_launcher.hpp, строка 29 · function

```
basic_process<typename ExecutionContext::executor_type> windows::as_user_launcher::operator ()(ExecutionContext & context,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 29–43

```
36 Объявляет — error_code ec;
37 Объявляет — auto proc = (*this)(context, ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
39 Если (ec)
40   Вызывает v2::detail::throw_error(ec, "as_user_launcher")
42 Возвращает proc
```

<a id="sym-1731657"></a>

## windows::as_user_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/as_user_launcher.hpp, строка 47 · function

```
basic_process<typename ExecutionContext::executor_type> windows::as_user_launcher::operator ()(ExecutionContext & context,error_code & ec,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 47–56

```
55 Возвращает (*this)(context.get_executor(), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...)
```

<a id="sym-1731658"></a>

## windows::as_user_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/as_user_launcher.hpp, строка 59 · function

```
basic_process<Executor> windows::as_user_launcher::operator ()(Executor exec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 59–74

```
67 Объявляет — error_code ec;
68 Объявляет — auto proc = (*this)(std::move(exec), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
70 Если (ec)
71   Вызывает detail::throw_error(ec, "as_user_launcher")
73 Возвращает proc
```

<a id="sym-1731659"></a>

## windows::as_user_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/as_user_launcher.hpp, строка 77 · function

```
basic_process<Executor> windows::as_user_launcher::operator ()(Executor exec,error_code & ec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 77–138

```
86 Объявляет — auto command_line = this->build_command_line(executable, args);
88 Записывает в ec значение detail::on_setup(*this, executable, command_line, inits...)
89 Если (ec)
91   Вызывает detail::on_error(*this, executable, command_line, ec, inits...)
92   Возвращает basic_process<Executor>(exec)
95 Если (!inherited_handles.empty())
97   Вызывает set_handle_list(ec)
98   Если (ec)
99     Возвращает basic_process<Executor>(exec)
102 Объявляет — auto ok = ::CreateProcessAsUserW( token, executable.empty() ? nullptr : executable.c_str(), command_line.empty() ? nullptr : &command_line.front(), process_attributes, thread_attributes, inherited_handles.empty() ? FALSE : TRUE, creation_flags, environment, current_directory.empty() ? nullptr : current_directory.c_str(), &startup_info.StartupInfo, &process_information);
116 Если (ok == 0)
118   Вызывает BOOST_PROCESS_V2_ASSIGN_LAST_ERROR(ec)
119   Вызывает detail::on_error(*this, executable, command_line, ec, inits...)
121   Если (process_information.hProcess != INVALID_HANDLE_VALUE)
122     Вызывает ::CloseHandle(process_information.hProcess)
123   Если (process_information.hThread != INVALID_HANDLE_VALUE)
124     Вызывает ::CloseHandle(process_information.hThread)
126   Возвращает basic_process<Executor>(exec)
127 Иначе
129   Вызывает detail::on_success(*this, executable, command_line, inits...)
131   Если (process_information.hThread != INVALID_HANDLE_VALUE)
132     Вызывает ::CloseHandle(process_information.hThread)
134   Возвращает basic_process<Executor>(exec, this->process_information.dwProcessId, this->process_information.hProcess)
```

<a id="sym-1731660"></a>

## windows::process_creation_flags::process_creation_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/creation_flags.hpp, строка 28 · function

```
windows::process_creation_flags::process_creation_flags()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1731661"></a>

## windows::process_creation_flags::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/creation_flags.hpp, строка 30 · function

```
error_code windows::process_creation_flags::on_setup(windows::default_launcher & launcher,const filesystem::path &,const std::wstring &) const
```

AST · строки 30–36

```
34 Обновляет launcher.creation_flags операцией |= с Flags
35 Возвращает error_code {}
```

<a id="sym-1731662"></a>

## detail::invoke_on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 48 · function

```
error_code detail::invoke_on_setup(Launcher &,const filesystem::path & executable,std::wstring & cmd_line,Init &&,base &&)
```

AST · строки 48–52

```
51 Возвращает error_code{}
```

<a id="sym-1731663"></a>

## detail::invoke_on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 55 · function

```
decltype(init.on_setup (launcher,executable,cmd_line)) detail::invoke_on_setup(Launcher & launcher,const filesystem::path & executable,std::wstring & cmd_line,Init && init,derived &&)
```

Возвращает результат init.on_setup с аргументами launcher, executable, cmd_line. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–60

```
59 Возвращает init.on_setup(launcher, executable, cmd_line)
```

<a id="sym-1731664"></a>

## detail::probe_on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 63 · prototype

```
std::false_type detail::probe_on_setup(Launcher & launcher,Init && init,base &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731665"></a>

## detail::probe_on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 67 · prototype

```
std::is_same<error_code,decltype(init.on_setup (launcher,std::declval<const filesystem::path &> (),std::declval<std::wstring &> ())) > detail::probe_on_setup(Launcher & launcher,Init && init,derived &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731666"></a>

## detail::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 74 · function

```
error_code detail::on_setup(Launcher &,const filesystem::path &,std::wstring &)
```

AST · строки 74–77

```
76 Возвращает error_code{}
```

<a id="sym-1731667"></a>

## detail::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 80 · function

```
error_code detail::on_setup(Launcher & launcher,const filesystem::path & executable,std::wstring & cmd_line,Init1 && init1,Inits &&...inits)
```

AST · строки 80–88

```
83 Объявляет — auto ec = invoke_on_setup(launcher, executable, cmd_line, init1, derived{});
84 Если (ec)
85   Возвращает ec
86 Иначе
87   Возвращает on_setup(launcher, executable, cmd_line, inits...)
```

<a id="sym-1731668"></a>

## detail::invoke_on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 92 · function

```
void detail::invoke_on_error(Launcher &,const filesystem::path &,std::wstring &,const error_code &,Init &&,base &&)
```

AST · строки 92–95

```
94 Пустое тело функции.
```

<a id="sym-1731669"></a>

## detail::invoke_on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 98 · function

```
decltype(init.on_error (launcher,executable,cmd_line,ec)) detail::invoke_on_error(Launcher & launcher,const filesystem::path & executable,std::wstring & cmd_line,const error_code & ec,Init && init,derived &&)
```

Передаёт управление init.on_error с аргументами launcher, executable, cmd_line, ec. Сам вызов записан как отдельная инструкция.

AST · строки 98–103

```
102 Вызывает init.on_error(launcher, executable, cmd_line, ec)
```

<a id="sym-1731670"></a>

## detail::probe_on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 107 · prototype

```
std::false_type detail::probe_on_error(Launcher & launcher,Init && init,base &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731671"></a>

## detail::probe_on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 111 · prototype

```
std::is_same<error_code,decltype(init.on_error (launcher,std::declval<const filesystem::path &> (),std::declval<std::wstring &> (),std::declval<std::error_code &> ())) > detail::probe_on_error(Launcher & launcher,Init && init,derived &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731672"></a>

## detail::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 119 · function

```
void detail::on_error(Launcher &,const filesystem::path &,std::wstring &,const error_code &)
```

AST · строки 119–122

```
121 Пустое тело функции.
```

<a id="sym-1731673"></a>

## detail::on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 125 · function

```
void detail::on_error(Launcher & launcher,const filesystem::path & executable,std::wstring & cmd_line,const error_code & ec,Init1 && init1,Inits &&...inits)
```

AST · строки 125–132

```
130 Вызывает invoke_on_error(launcher, executable, cmd_line, ec, init1, derived{})
131 Вызывает on_error(launcher, executable, cmd_line, ec, inits...)
```

<a id="sym-1731674"></a>

## detail::invoke_on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 135 · function

```
void detail::invoke_on_success(Launcher &,const filesystem::path &,std::wstring &,Init &&,base &&)
```

AST · строки 135–138

```
137 Пустое тело функции.
```

<a id="sym-1731675"></a>

## detail::invoke_on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 141 · function

```
decltype(init.on_success (launcher,executable,cmd_line)) detail::invoke_on_success(Launcher & launcher,const filesystem::path & executable,std::wstring & cmd_line,Init && init,derived &&)
```

Передаёт управление init.on_success с аргументами launcher, executable, cmd_line. Сам вызов записан как отдельная инструкция.

AST · строки 141–146

```
145 Вызывает init.on_success(launcher, executable, cmd_line)
```

<a id="sym-1731676"></a>

## detail::probe_on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 149 · prototype

```
std::false_type detail::probe_on_success(Launcher & launcher,Init && init,base &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731677"></a>

## detail::probe_on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 153 · prototype

```
std::is_same<error_code,decltype(init.on_success (launcher,std::declval<const filesystem::path &> (),std::declval<std::wstring &> ())) > detail::probe_on_success(Launcher & launcher,Init && init,derived &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731678"></a>

## detail::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 160 · function

```
void detail::on_success(Launcher &,const filesystem::path &,std::wstring &)
```

AST · строки 160–162

```
161 Пустое тело функции.
```

<a id="sym-1731679"></a>

## detail::on_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 165 · function

```
void detail::on_success(Launcher & launcher,const filesystem::path & executable,std::wstring & cmd_line,Init1 && init1,Inits &&...inits)
```

AST · строки 165–170

```
168 Вызывает invoke_on_success(launcher, executable, cmd_line, init1, derived{})
169 Вызывает on_success(launcher, executable, cmd_line, inits...)
```

<a id="sym-1731680"></a>

## windows::default_launcher::default_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 236 · prototype

```
windows::default_launcher::default_launcher()
```

Явное объявление · строки 236–236

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1731681"></a>

## windows::default_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 239 · function

```
enable_init<typename ExecutionContext::executor_type,Inits...> windows::default_launcher::operator ()(ExecutionContext & context,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 239–253

```
246 Объявляет — error_code ec;
247 Объявляет — auto proc = (*this)(context, ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
249 Если (ec)
250   Вызывает v2::detail::throw_error(ec, "default_launcher")
252 Возвращает proc
```

<a id="sym-1731682"></a>

## windows::default_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 257 · function

```
enable_init<typename ExecutionContext::executor_type,Inits...> windows::default_launcher::operator ()(ExecutionContext & context,error_code & ec,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 257–266

```
265 Возвращает (*this)(context.get_executor(), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...)
```

<a id="sym-1731683"></a>

## windows::default_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 269 · function

```
enable_init<Executor,Inits...> windows::default_launcher::operator ()(Executor exec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 269–284

```
277 Объявляет — error_code ec;
278 Объявляет — auto proc = (*this)(std::move(exec), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
280 Если (ec)
281   Вызывает detail::throw_error(ec, "default_launcher")
283 Возвращает proc
```

<a id="sym-1731684"></a>

## windows::default_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 287 · function

```
enable_init<Executor,Inits...> windows::default_launcher::operator ()(Executor exec,error_code & ec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 287–348

```
296 Объявляет — auto command_line = this->build_command_line(executable, std::forward<Args>(args));
298 Записывает в ec значение detail::on_setup(*this, executable, command_line, inits...)
300 Если (ec)
302   Вызывает detail::on_error(*this, executable, command_line, ec, inits...)
303   Возвращает basic_process<Executor>(exec)
306 Если (!inherited_handles.empty())
308   Вызывает set_handle_list(ec)
309   Если (ec)
310     Возвращает basic_process<Executor>(exec)
313 Объявляет — auto ok = ::CreateProcessW( executable.empty() ? nullptr : executable.c_str(), command_line.empty() ? nullptr : &command_line.front(), process_attributes, thread_attributes, inherited_handles.empty() ? FALSE : TRUE, creation_flags, environment, current_directory.empty() ? nullptr : current_directory.c_str(), &startup_info.StartupInfo, &process_information);
325 Если (ok == 0)
327   Вызывает BOOST_PROCESS_V2_ASSIGN_LAST_ERROR(ec)
328   Вызывает detail::on_error(*this, executable, command_line, ec, inits...)
330   Если (process_information.hProcess != INVALID_HANDLE_VALUE)
331     Вызывает ::CloseHandle(process_information.hProcess)
332   Если (process_information.hThread != INVALID_HANDLE_VALUE)
333     Вызывает ::CloseHandle(process_information.hThread)
335   Возвращает basic_process<Executor>(exec)
337 Иначе
339   Вызывает detail::on_success(*this, executable, command_line, inits...)
341   Если (process_information.hThread != INVALID_HANDLE_VALUE)
342     Вызывает ::CloseHandle(process_information.hThread)
344   Возвращает basic_process<Executor>(exec, this->process_information.dwProcessId, this->process_information.hProcess)
```

<a id="sym-1731685"></a>

## windows::default_launcher::escaped_argv_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 351 · prototype

```
BOOST_PROCESS_V2_DECL std::size_t windows::default_launcher::escaped_argv_length(basic_string_view<wchar_t> ws)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731686"></a>

## windows::default_launcher::escape_argv_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 353 · prototype

```
BOOST_PROCESS_V2_DECL std::size_t windows::default_launcher::escape_argv_string(wchar_t * itr,std::size_t max_size,basic_string_view<wchar_t> ws)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731687"></a>

## windows::default_launcher::build_command_line_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 360 · function

```
std::wstring windows::default_launcher::build_command_line_impl(const filesystem::path & pt,const Argv & argv,basic_string_view<wchar_t> args)
```

AST · строки 360–383

```
365 Объявляет — std::size_t req_size = std::accumulate( std::begin(argv), std::end(argv), escaped_argv_length(pt.native()), [](std::size_t sz, basic_string_view<wchar_t> arg) -> std::size_t { return sz + 1u + escaped_argv_length(arg); });
372 Объявляет — std::wstring res;
373 Вызывает res.resize(req_size, L' ')
375 Объявляет — wchar_t * itr = &res.front();
376 Обновляет itr операцией += с escape_argv_string(itr, res.size(), pt.native())
377 Перебор — for (const auto & a : argv)
379   Операция — itr++
380   Обновляет itr операцией += с escape_argv_string(itr, std::distance(itr, &res.back() + 1), a)
382 Возвращает res
```

<a id="sym-1731688"></a>

## windows::default_launcher::build_command_line_impl::__anon336c9dd50102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 368 · function

```
std::size_t windows::default_launcher::build_command_line_impl::__anon336c9dd50102(std::size_t sz, basic_string_view<wchar_t> arg)
```

Лямбда AST · строки 368–370

```
367 Захват лямбды — []
369 Возвращает sz + 1u + escaped_argv_length(arg)
```

<a id="sym-1731689"></a>

## windows::default_launcher::build_command_line_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 386 · function

```
std::wstring windows::default_launcher::build_command_line_impl(const filesystem::path & pt,const Argv & argv,basic_string_view<char> args)
```

AST · строки 386–399

```
391 Объявляет — std::vector<std::wstring> argw;
392 Вызывает argw.resize(std::distance(std::begin(argv), std::end(argv)))
393 Вызывает std::transform(std::begin(argv), std::end(argv), argw.begin(), [](basic_string_view <char> arg) { return detail::conv_string<wchar_t>(arg.data(), arg.size()); })
398 Возвращает build_command_line_impl(pt, argw, L"")
```

<a id="sym-1731690"></a>

## windows::default_launcher::build_command_line_impl::__anon336c9dd50202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 395 · function

```
windows::default_launcher::build_command_line_impl::__anon336c9dd50202(basic_string_view <char> arg)
```

Лямбда AST · строки 395–397

```
394 Захват лямбды — []
396 Возвращает detail::conv_string<wchar_t>(arg.data(), arg.size())
```

<a id="sym-1731691"></a>

## windows::default_launcher::build_command_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 403 · function

```
std::wstring windows::default_launcher::build_command_line(const filesystem::path & pt,const Args & args)
```

AST · строки 403–409

```
405 Если (std::begin(args) == std::end(args))
406   Возвращает pt.native()
408 Возвращает build_command_line_impl(pt, args, *std::begin(args))
```

<a id="sym-1731692"></a>

## windows::default_launcher::build_command_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 411 · function

```
std::wstring windows::default_launcher::build_command_line(const filesystem::path & pt,const wchar_t * args)
```

AST · строки 411–414

```
413 Возвращает args
```

<a id="sym-1731693"></a>

## windows::default_launcher::lpproc_thread_closer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 418 · function

```
void windows::default_launcher::lpproc_thread_closer::operator ()(::LPPROC_THREAD_ATTRIBUTE_LIST l)
```

AST · строки 418–422

```
420 Вызывает ::DeleteProcThreadAttributeList(l)
421 Вызывает ::HeapFree(GetProcessHeap(), 0, l)
```

<a id="sym-1731694"></a>

## windows::default_launcher::get_thread_attribute_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 426 · prototype

```
BOOST_PROCESS_V2_DECL LPPROC_THREAD_ATTRIBUTE_LIST windows::default_launcher::get_thread_attribute_list(error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731695"></a>

## windows::default_launcher::set_handle_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/default_launcher.hpp, строка 427 · prototype

```
BOOST_PROCESS_V2_DECL void windows::default_launcher::set_handle_list(error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 308](symbols-1732.md#sym-1731684)

<a id="sym-1731696"></a>

## windows::process_show_window::process_show_window

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/show_window.hpp, строка 24 · function

```
windows::process_show_window::process_show_window()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1731697"></a>

## windows::process_show_window::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/show_window.hpp, строка 26 · function

```
error_code windows::process_show_window::on_setup(windows::default_launcher & launcher,const filesystem::path &,const std::wstring &) const
```

AST · строки 26–34

```
30 Обновляет launcher.startup_info.StartupInfo.dwFlags операцией |= с STARTF_USESHOWWINDOW
31 Обновляет launcher.startup_info.StartupInfo.wShowWindow операцией |= с Flags
33 Возвращает error_code {}
```

<a id="sym-1731698"></a>

## windows::with_logon_launcher::with_logon_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/with_logon_launcher.hpp, строка 26 · function

```
windows::with_logon_launcher::with_logon_launcher(std::wstring username=L"",std::wstring password=L"",std::wstring domain=L"",DWORD logon_flags=0u)
```

AST · строки 26–35

```
29 Инициализирует — : username(std::move(username)), password(std::move(password)), domain(std::move(domain)), logon_flags(logon_flags)
34 Пустое тело функции.
```

<a id="sym-1731699"></a>

## windows::with_logon_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/with_logon_launcher.hpp, строка 39 · function

```
basic_process<typename ExecutionContext::executor_type> windows::with_logon_launcher::operator ()(ExecutionContext & context,error_code & ec,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 39–48

```
47 Возвращает (*this)(context.get_executor(), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...)
```

<a id="sym-1731700"></a>

## windows::with_logon_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/with_logon_launcher.hpp, строка 52 · function

```
basic_process<typename ExecutionContext::executor_type> windows::with_logon_launcher::operator ()(ExecutionContext & context,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 52–60

```
59 Возвращает (*this)(context.get_executor(), executable, std::forward<Args>(args), std::forward<Inits>(inits)...)
```

<a id="sym-1731701"></a>

## windows::with_logon_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/with_logon_launcher.hpp, строка 63 · function

```
basic_process<Executor> windows::with_logon_launcher::operator ()(Executor exec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 63–78

```
71 Объявляет — error_code ec;
72 Объявляет — auto proc = (*this)(std::move(exec), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
74 Если (ec)
75   Вызывает v2::detail::throw_error(ec, "with_logon_launcher")
77 Возвращает proc
```

<a id="sym-1731702"></a>

## windows::with_logon_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/with_logon_launcher.hpp, строка 81 · function

```
basic_process<Executor> windows::with_logon_launcher::operator ()(Executor exec,error_code & ec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 81–134

```
90 Объявляет — auto command_line = this->build_command_line(executable, args);
92 Записывает в ec значение detail::on_setup(*this, executable, command_line, inits...)
93 Если (ec)
95   Вызывает detail::on_error(*this, executable, command_line, ec, inits...)
96   Возвращает basic_process<Executor>(exec)
98 Объявляет — auto ok = ::CreateProcessWithLogonW( username.c_str(), domain.empty() ? nullptr : domain.c_str(), password.c_str(), logon_flags, executable.empty() ? nullptr : executable.c_str(), command_line.empty() ? nullptr : &command_line.front(), creation_flags, environment, current_directory.empty() ? nullptr : current_directory.c_str(), &startup_info.StartupInfo, &process_information);
112 Если (ok == 0)
114   Вызывает BOOST_PROCESS_V2_ASSIGN_LAST_ERROR(ec)
115   Вызывает detail::on_error(*this, executable, command_line, ec, inits...)
117   Если (process_information.hProcess != INVALID_HANDLE_VALUE)
118     Вызывает ::CloseHandle(process_information.hProcess)
119   Если (process_information.hThread != INVALID_HANDLE_VALUE)
120     Вызывает ::CloseHandle(process_information.hThread)
122   Возвращает basic_process<Executor>(exec)
123 Иначе
125   Вызывает detail::on_success(*this, executable, command_line, inits...)
127   Если (process_information.hThread != INVALID_HANDLE_VALUE)
128     Вызывает ::CloseHandle(process_information.hThread)
130   Возвращает basic_process<Executor>(exec, this->process_information.dwProcessId, this->process_information.hProcess)
```

<a id="sym-1731703"></a>

## windows::with_token_launcher::with_token_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/with_token_launcher.hpp, строка 25 · function

```
windows::with_token_launcher::with_token_launcher(HANDLE token=INVALID_HANDLE_VALUE,DWORD logon_flags=0u)
```

AST · строки 25–26

```
26 Инициализирует — : token(token), logon_flags(logon_flags)
26 Пустое тело функции.
```

<a id="sym-1731704"></a>

## windows::with_token_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/with_token_launcher.hpp, строка 30 · function

```
basic_process<typename ExecutionContext::executor_type> windows::with_token_launcher::operator ()(ExecutionContext & context,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 30–44

```
37 Объявляет — error_code ec;
38 Объявляет — auto proc = (*this)(context, ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
40 Если (ec)
41   Вызывает v2::detail::throw_error(ec, "with_token_launcher")
43 Возвращает proc
```

<a id="sym-1731705"></a>

## windows::with_token_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/with_token_launcher.hpp, строка 48 · function

```
basic_process<typename ExecutionContext::executor_type> windows::with_token_launcher::operator ()(ExecutionContext & context,error_code & ec,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 48–57

```
56 Возвращает (*this)(context.get_executor(), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...)
```

<a id="sym-1731706"></a>

## windows::with_token_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/with_token_launcher.hpp, строка 60 · function

```
basic_process<Executor> windows::with_token_launcher::operator ()(Executor exec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 60–75

```
68 Объявляет — error_code ec;
69 Объявляет — auto proc = (*this)(std::move(exec), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
71 Если (ec)
72   Вызывает detail::throw_error(ec, "with_token_launcher")
74 Возвращает proc
```

<a id="sym-1731707"></a>

## windows::with_token_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/v2/windows/with_token_launcher.hpp, строка 78 · function

```
basic_process<Executor> windows::with_token_launcher::operator ()(Executor exec,error_code & ec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 78–129

```
87 Объявляет — auto command_line = this->build_command_line(executable, args);
89 Записывает в ec значение detail::on_setup(*this, executable, command_line, inits...)
90 Если (ec)
92   Вызывает detail::on_error(*this, executable, command_line, ec, inits...)
93   Возвращает basic_process<Executor>(exec)
95 Объявляет — auto ok = ::CreateProcessWithTokenW( token, logon_flags, executable.empty() ? nullptr : executable.c_str(), command_line.empty() ? nullptr : &command_line.front(), creation_flags, environment, current_directory.empty() ? nullptr : current_directory.c_str(), &startup_info.StartupInfo, &process_information);
107 Если (ok == 0)
109   Вызывает BOOST_PROCESS_V2_ASSIGN_LAST_ERROR(ec)
110   Вызывает detail::on_error(*this, executable, command_line, ec, inits...)
112   Если (process_information.hProcess != INVALID_HANDLE_VALUE)
113     Вызывает ::CloseHandle(process_information.hProcess)
114   Если (process_information.hThread != INVALID_HANDLE_VALUE)
115     Вызывает ::CloseHandle(process_information.hThread)
117   Возвращает basic_process<Executor>(exec)
118 Иначе
120   Вызывает detail::on_success(*this, executable, command_line, inits...)
122   Если (process_information.hThread != INVALID_HANDLE_VALUE)
123     Вызывает ::CloseHandle(process_information.hThread)
125   Возвращает basic_process<Executor>(exec, this->process_information.dwProcessId, this->process_information.hProcess)
```

<a id="sym-1731708"></a>

## windows::process_show_window::process_show_window

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/windows/show_window.hpp, строка 24 · function

```
windows::process_show_window::process_show_window()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1731709"></a>

## windows::process_show_window::on_setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/windows/show_window.hpp, строка 26 · function

```
error_code windows::process_show_window::on_setup(windows::default_launcher & launcher,const filesystem::path &,const std::wstring &) const
```

AST · строки 26–34

```
30 Обновляет launcher.startup_info.StartupInfo.dwFlags операцией |= с STARTF_USESHOWWINDOW
31 Обновляет launcher.startup_info.StartupInfo.wShowWindow операцией |= с Flags
33 Возвращает error_code {}
```

<a id="sym-1731710"></a>

## windows::with_logon_launcher::with_logon_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/windows/with_logon_launcher.hpp, строка 26 · function

```
windows::with_logon_launcher::with_logon_launcher(std::wstring username=L"",std::wstring password=L"",std::wstring domain=L"",DWORD logon_flags=0u)
```

AST · строки 26–35

```
29 Инициализирует — : username(std::move(username)), password(std::move(password)), domain(std::move(domain)), logon_flags(logon_flags)
34 Пустое тело функции.
```

<a id="sym-1731711"></a>

## windows::with_logon_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/windows/with_logon_launcher.hpp, строка 39 · function

```
basic_process<typename ExecutionContext::executor_type> windows::with_logon_launcher::operator ()(ExecutionContext & context,error_code & ec,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 39–48

```
47 Возвращает (*this)(context.get_executor(), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...)
```

<a id="sym-1731712"></a>

## windows::with_logon_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/windows/with_logon_launcher.hpp, строка 52 · function

```
basic_process<typename ExecutionContext::executor_type> windows::with_logon_launcher::operator ()(ExecutionContext & context,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 52–60

```
59 Возвращает (*this)(context.get_executor(), executable, std::forward<Args>(args), std::forward<Inits>(inits)...)
```

<a id="sym-1731713"></a>

## windows::with_logon_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/windows/with_logon_launcher.hpp, строка 63 · function

```
basic_process<Executor> windows::with_logon_launcher::operator ()(Executor exec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 63–78

```
71 Объявляет — error_code ec;
72 Объявляет — auto proc = (*this)(std::move(exec), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
74 Если (ec)
75   Вызывает v2::detail::throw_error(ec, "with_logon_launcher")
77 Возвращает proc
```

<a id="sym-1731714"></a>

## windows::with_logon_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/windows/with_logon_launcher.hpp, строка 81 · function

```
basic_process<Executor> windows::with_logon_launcher::operator ()(Executor exec,error_code & ec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 81–134

```
90 Объявляет — auto command_line = this->build_command_line(executable, args);
92 Записывает в ec значение detail::on_setup(*this, executable, command_line, inits...)
93 Если (ec)
95   Вызывает detail::on_error(*this, executable, command_line, ec, inits...)
96   Возвращает basic_process<Executor>(exec)
98 Объявляет — auto ok = ::CreateProcessWithLogonW( username.c_str(), domain.empty() ? nullptr : domain.c_str(), password.c_str(), logon_flags, executable.empty() ? nullptr : executable.c_str(), command_line.empty() ? nullptr : &command_line.front(), creation_flags, environment, current_directory.empty() ? nullptr : current_directory.c_str(), &startup_info.StartupInfo, &process_information);
112 Если (ok == 0)
114   Вызывает BOOST_PROCESS_V2_ASSIGN_LAST_ERROR(ec)
115   Вызывает detail::on_error(*this, executable, command_line, ec, inits...)
117   Если (process_information.hProcess != INVALID_HANDLE_VALUE)
118     Вызывает ::CloseHandle(process_information.hProcess)
119   Если (process_information.hThread != INVALID_HANDLE_VALUE)
120     Вызывает ::CloseHandle(process_information.hThread)
122   Возвращает basic_process<Executor>(exec)
123 Иначе
125   Вызывает detail::on_success(*this, executable, command_line, inits...)
127   Если (process_information.hThread != INVALID_HANDLE_VALUE)
128     Вызывает ::CloseHandle(process_information.hThread)
130   Возвращает basic_process<Executor>(exec, this->process_information.dwProcessId, this->process_information.hProcess)
```

<a id="sym-1731715"></a>

## windows::with_token_launcher::with_token_launcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/windows/with_token_launcher.hpp, строка 25 · function

```
windows::with_token_launcher::with_token_launcher(HANDLE token=INVALID_HANDLE_VALUE,DWORD logon_flags=0u)
```

AST · строки 25–26

```
26 Инициализирует — : token(token), logon_flags(logon_flags)
26 Пустое тело функции.
```

<a id="sym-1731716"></a>

## windows::with_token_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/windows/with_token_launcher.hpp, строка 30 · function

```
basic_process<typename ExecutionContext::executor_type> windows::with_token_launcher::operator ()(ExecutionContext & context,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 30–44

```
37 Объявляет — error_code ec;
38 Объявляет — auto proc = (*this)(context, ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
40 Если (ec)
41   Вызывает v2::detail::throw_error(ec, "with_token_launcher")
43 Возвращает proc
```

<a id="sym-1731717"></a>

## windows::with_token_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/windows/with_token_launcher.hpp, строка 48 · function

```
basic_process<typename ExecutionContext::executor_type> windows::with_token_launcher::operator ()(ExecutionContext & context,error_code & ec,const typename std::enable_if<std::is_convertible<ExecutionContext &,net::execution_context &>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 48–57

```
56 Возвращает (*this)(context.get_executor(), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...)
```

<a id="sym-1731718"></a>

## windows::with_token_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/windows/with_token_launcher.hpp, строка 60 · function

```
basic_process<Executor> windows::with_token_launcher::operator ()(Executor exec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 60–75

```
68 Объявляет — error_code ec;
69 Объявляет — auto proc = (*this)(std::move(exec), ec, executable, std::forward<Args>(args), std::forward<Inits>(inits)...);
71 Если (ec)
72   Вызывает detail::throw_error(ec, "with_token_launcher")
74 Возвращает proc
```

<a id="sym-1731719"></a>

## windows::with_token_launcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/process/windows/with_token_launcher.hpp, строка 78 · function

```
basic_process<Executor> windows::with_token_launcher::operator ()(Executor exec,error_code & ec,const typename std::enable_if<net::execution::is_executor<Executor>::value||net::is_executor<Executor>::value,filesystem::path>::type & executable,Args && args,Inits &&...inits)
```

AST · строки 78–129

```
87 Объявляет — auto command_line = this->build_command_line(executable, args);
89 Записывает в ec значение detail::on_setup(*this, executable, command_line, inits...)
90 Если (ec)
92   Вызывает detail::on_error(*this, executable, command_line, ec, inits...)
93   Возвращает basic_process<Executor>(exec)
95 Объявляет — auto ok = ::CreateProcessWithTokenW( token, logon_flags, executable.empty() ? nullptr : executable.c_str(), command_line.empty() ? nullptr : &command_line.front(), creation_flags, environment, current_directory.empty() ? nullptr : current_directory.c_str(), &startup_info.StartupInfo, &process_information);
107 Если (ok == 0)
109   Вызывает BOOST_PROCESS_V2_ASSIGN_LAST_ERROR(ec)
110   Вызывает detail::on_error(*this, executable, command_line, ec, inits...)
112   Если (process_information.hProcess != INVALID_HANDLE_VALUE)
113     Вызывает ::CloseHandle(process_information.hProcess)
114   Если (process_information.hThread != INVALID_HANDLE_VALUE)
115     Вызывает ::CloseHandle(process_information.hThread)
117   Возвращает basic_process<Executor>(exec)
118 Иначе
120   Вызывает detail::on_success(*this, executable, command_line, inits...)
122   Если (process_information.hThread != INVALID_HANDLE_VALUE)
123     Вызывает ::CloseHandle(process_information.hThread)
125   Возвращает basic_process<Executor>(exec, this->process_information.dwProcessId, this->process_information.hProcess)
```

<a id="sym-1731720"></a>

## boost::program_options::detail::cmdline::cmdline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 78 · prototype

```
boost::program_options::detail::cmdline::cmdline(const std::vector<std::string> & args)
```

Комментарий исходника

```
Constructs a command line parser for (argc, argv) pair. Uses
style options passed in 'style', which should be binary or'ed values
of style_t enum. It can also be zero, in which case a "default"
style will be used. If 'allow_unregistered' is true, then allows 
unregistered options. They will be assigned index 1 and are
assumed to have optional parameter.
```

<a id="sym-1731721"></a>

## boost::program_options::detail::cmdline::cmdline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 81 · prototype

```
boost::program_options::detail::cmdline::cmdline(int argc,const char * const * argv)
```

Комментарий исходника

```
@overload
```

<a id="sym-1731722"></a>

## boost::program_options::detail::cmdline::style

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 83 · prototype

```
void boost::program_options::detail::cmdline::style(int style)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731723"></a>

## boost::program_options::detail::cmdline::get_canonical_option_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 94 · prototype

```
int boost::program_options::detail::cmdline::get_canonical_option_prefix()
```

Комментарий исходника

```
returns the canonical option prefix associated with the command_line_style
 In order of precedence:
     allow_long           : allow_long
     allow_long_disguise  : allow_long_disguise
     allow_dash_for_short : allow_short | allow_dash_for_short
     allow_slash_for_short: allow_short | allow_slash_for_short
 
     This is mainly used for the diagnostic messages in exceptions
```

<a id="sym-1731724"></a>

## boost::program_options::detail::cmdline::allow_unregistered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 96 · prototype

```
void boost::program_options::detail::cmdline::allow_unregistered()
```

Реализация для этой записи пока не установлена.

<a id="sym-1731725"></a>

## boost::program_options::detail::cmdline::set_options_description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 98 · prototype

```
void boost::program_options::detail::cmdline::set_options_description(const options_description & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731726"></a>

## boost::program_options::detail::cmdline::set_positional_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 99 · prototype

```
void boost::program_options::detail::cmdline::set_positional_options(const positional_options_description & m_positional)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731727"></a>

## boost::program_options::detail::cmdline::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 102 · prototype

```
std::vector<option> boost::program_options::detail::cmdline::run()
```

Реализация для этой записи пока не установлена.

<a id="sym-1731728"></a>

## boost::program_options::detail::cmdline::parse_long_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 104 · prototype

```
std::vector<option> boost::program_options::detail::cmdline::parse_long_option(std::vector<std::string> & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731729"></a>

## boost::program_options::detail::cmdline::parse_short_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 105 · prototype

```
std::vector<option> boost::program_options::detail::cmdline::parse_short_option(std::vector<std::string> & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731730"></a>

## boost::program_options::detail::cmdline::parse_dos_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 106 · prototype

```
std::vector<option> boost::program_options::detail::cmdline::parse_dos_option(std::vector<std::string> & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731731"></a>

## boost::program_options::detail::cmdline::parse_disguised_long_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 107 · prototype

```
std::vector<option> boost::program_options::detail::cmdline::parse_disguised_long_option(std::vector<std::string> & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731732"></a>

## boost::program_options::detail::cmdline::parse_terminator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 109 · prototype

```
std::vector<option> boost::program_options::detail::cmdline::parse_terminator(std::vector<std::string> & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731733"></a>

## boost::program_options::detail::cmdline::handle_additional_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 111 · prototype

```
std::vector<option> boost::program_options::detail::cmdline::handle_additional_parser(std::vector<std::string> & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731734"></a>

## boost::program_options::detail::cmdline::set_additional_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 123 · prototype

```
void boost::program_options::detail::cmdline::set_additional_parser(additional_parser p)
```

Комментарий исходника

```
Set additional parser. This will be called for each token
of command line. If first string in pair is not empty,
then the token is considered matched by this parser,
and the first string will be considered an option name
(which can be long or short), while the second will be
option's parameter (if not empty). 
Note that additional parser can match only one token.
```

<a id="sym-1731735"></a>

## boost::program_options::detail::cmdline::extra_style_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 125 · prototype

```
void boost::program_options::detail::cmdline::extra_style_parser(style_parser s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731736"></a>

## boost::program_options::detail::cmdline::check_style

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 127 · prototype

```
void boost::program_options::detail::cmdline::check_style(int style) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1731737"></a>

## boost::program_options::detail::cmdline::is_style_active

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 129 · prototype

```
bool boost::program_options::detail::cmdline::is_style_active(style_t style) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1731738"></a>

## boost::program_options::detail::cmdline::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 131 · prototype

```
void boost::program_options::detail::cmdline::init(const std::vector<std::string> & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731739"></a>

## boost::program_options::detail::cmdline::finish_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 134 · prototype

```
void boost::program_options::detail::cmdline::finish_option(option & opt,std::vector<std::string> & other_tokens,const std::vector<style_parser> & style_parsers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731740"></a>

## boost::program_options::detail::test_cmdline_detail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/cmdline.hpp, строка 150 · prototype

```
void boost::program_options::detail::test_cmdline_detail()
```

Реализация для этой записи пока не установлена.

<a id="sym-1731741"></a>

## boost::program_options::detail::common_config_file_iterator::common_config_file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/config_file.hpp, строка 74 · function

```
boost::program_options::detail::common_config_file_iterator::common_config_file_iterator()
```

Передаёт управление found_eof без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–74

```
74 Вызывает found_eof()
```

<a id="sym-1731742"></a>

## boost::program_options::detail::common_config_file_iterator::common_config_file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/config_file.hpp, строка 75 · prototype

```
boost::program_options::detail::common_config_file_iterator::common_config_file_iterator(const std::set<std::string> & allowed_options,bool allow_unregistered=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731743"></a>

## boost::program_options::detail::common_config_file_iterator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/config_file.hpp, строка 83 · prototype

```
void boost::program_options::detail::common_config_file_iterator::get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1731744"></a>

## boost::program_options::detail::common_config_file_iterator::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/config_file.hpp, строка 86 · function

```
void boost::program_options::detail::common_config_file_iterator::decrement()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1731745"></a>

## boost::program_options::detail::common_config_file_iterator::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/config_file.hpp, строка 87 · function

```
void boost::program_options::detail::common_config_file_iterator::advance(difference_type)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1731746"></a>

## boost::program_options::detail::common_config_file_iterator::getline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/config_file.hpp, строка 97 · function

```
bool boost::program_options::detail::common_config_file_iterator::getline(std::string &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-1731747"></a>

## boost::program_options::detail::common_config_file_iterator::add_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/config_file.hpp, строка 104 · prototype

```
void boost::program_options::detail::common_config_file_iterator::add_option(const char * name)
```

Комментарий исходника

```
Adds another allowed option. If the 'name' ends with
'*', then all options with the same prefix are
allowed. For example, if 'name' is 'foo*', then 'foo1' and
'foo_bar' are allowed.
```

<a id="sym-1731748"></a>

## boost::program_options::detail::common_config_file_iterator::allowed_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/config_file.hpp, строка 107 · prototype

```
bool boost::program_options::detail::common_config_file_iterator::allowed_option(const std::string & s) const
```

Комментарий исходника

```
Returns true if 's' is a registered option name.
```

<a id="sym-1731749"></a>

## boost::program_options::detail::basic_config_file_iterator::basic_config_file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/config_file.hpp, строка 121 · function

```
boost::program_options::detail::basic_config_file_iterator::basic_config_file_iterator()
```

Передаёт управление found_eof без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает found_eof()
```

<a id="sym-1731750"></a>

## boost::program_options::detail::basic_config_file_iterator::basic_config_file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/config_file.hpp, строка 128 · prototype

```
boost::program_options::detail::basic_config_file_iterator::basic_config_file_iterator(std::basic_istream<charT> & is,const std::set<std::string> & allowed_options,bool allow_unregistered=false)
```

[Разбор связанной реализации](symbols-1732.md#sym-1731753)

Комментарий исходника

```
Creates a config file parser for the specified stream.
```

<a id="sym-1731751"></a>

## boost::program_options::detail::basic_config_file_iterator::getline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/config_file.hpp, строка 134 · prototype

```
bool boost::program_options::detail::basic_config_file_iterator::getline(std::string &)
```

[Разбор связанной реализации](symbols-1732.md#sym-1731754)

<a id="sym-1731752"></a>

## boost::program_options::detail::null_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/config_file.hpp, строка 146 · function

```
void boost::program_options::detail::null_deleter::operator ()(void const *) const
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1731753"></a>

## boost::program_options::detail::basic_config_file_iterator::basic_config_file_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/config_file.hpp, строка 152 · function

```
boost::program_options::detail::basic_config_file_iterator::basic_config_file_iterator(std::basic_istream<charT> & is,const std::set<std::string> & allowed_options,bool allow_unregistered)
```

AST · строки 152–159

```
155 Инициализирует — : common_config_file_iterator(allowed_options, allow_unregistered)
157 Вызывает this->is.reset(&is, null_deleter())
158 Вызывает get()
```

<a id="sym-1731754"></a>

## boost::program_options::detail::basic_config_file_iterator::getline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/config_file.hpp, строка 167 · function

```
bool boost::program_options::detail::basic_config_file_iterator::getline(std::string & s)
```

AST · строки 167–176

```
169 Объявляет — std::basic_string<charT> in;
170 Если (std::getline(*is, in))
171   Записывает в s значение to_internal(in)
172   Возвращает true
173 Иначе
174   Возвращает false
```

<a id="sym-1731755"></a>

## boost::program_options::detail::basic_config_file_iterator::getline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/config_file.hpp, строка 183 · prototype

```
bool boost::program_options::detail::basic_config_file_iterator::getline(std::string & s)
```

[Разбор связанной реализации](symbols-1732.md#sym-1731754)

<a id="sym-1731756"></a>

## boost::from_8_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/convert.hpp, строка 35 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL std::wstring boost::from_8_bit(const std::string & s,const std::codecvt<wchar_t,char,std::mbstate_t> & cvt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731757"></a>

## boost::to_8_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/convert.hpp, строка 41 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL std::string boost::to_8_bit(const std::wstring & s,const std::codecvt<wchar_t,char,std::mbstate_t> & cvt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731758"></a>

## boost::from_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/convert.hpp, строка 48 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL std::wstring boost::from_utf8(const std::string & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731759"></a>

## boost::to_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/convert.hpp, строка 52 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL std::string boost::to_utf8(const std::wstring & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731760"></a>

## boost::to_local_8_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/convert.hpp, строка 57 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL std::string boost::to_local_8_bit(const std::wstring & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731761"></a>

## boost::from_local_8_bit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/convert.hpp, строка 62 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL std::wstring boost::from_local_8_bit(const std::string & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731762"></a>

## boost::program_options::to_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/convert.hpp, строка 70 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL std::string boost::program_options::to_internal(const std::string &)
```

Комментарий исходника

```
Convert the input string into internal encoding used by
program_options. Presence of this function allows to avoid
specializing all methods which access input on wchar_t.
```

<a id="sym-1731763"></a>

## boost::program_options::to_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/convert.hpp, строка 72 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL std::string boost::program_options::to_internal(const std::wstring &)
```

Комментарий исходника

```
@overload
```

<a id="sym-1731764"></a>

## boost::program_options::to_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/convert.hpp, строка 75 · function

```
std::vector<std::string> boost::program_options::to_internal(const std::vector<T> & s)
```

AST · строки 75–81

```
77 Объявляет — std::vector<std::string> result;
78 Цикл — for (unsigned i = 0; i < s.size(); ++i)
79   Вызывает result.push_back(to_internal(s[i]))
80 Возвращает result
```

<a id="sym-1731765"></a>

## boost::program_options::to_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/convert.hpp, строка 94 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL std::string boost::program_options::to_internal(const std::string &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731766"></a>

## boost::program_options::to_internal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/convert.hpp, строка 97 · function

```
std::vector<std::string> boost::program_options::to_internal(const std::vector<T> & s)
```

AST · строки 97–103

```
99 Объявляет — std::vector<std::string> result;
100 Цикл — for (unsigned i = 0; i < s.size(); ++i)
101   Вызывает result.push_back(to_internal(s[i]))
102 Возвращает result
```

<a id="sym-1731767"></a>

## boost::program_options::basic_command_line_parser::basic_command_line_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/parsers.hpp, строка 17 · function

```
boost::program_options::basic_command_line_parser::basic_command_line_parser(const std::vector<std::basic_string<charT>> & xargs)
```

AST · строки 17–20

```
19 Инициализирует — : detail::cmdline(to_internal(xargs))
20 Пустое тело функции.
```

<a id="sym-1731768"></a>

## boost::program_options::basic_command_line_parser::basic_command_line_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/parsers.hpp, строка 25 · function

```
boost::program_options::basic_command_line_parser::basic_command_line_parser(int argc,const charT * const argv[])
```

AST · строки 25–29

```
26 Инициализирует — : detail::cmdline( to_internal(std::vector<std::basic_string<charT> >(argc ? argv+1 : argv, argv+argc))), m_desc()
29 Пустое тело функции.
```

<a id="sym-1731769"></a>

## boost::program_options::basic_command_line_parser::options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/parsers.hpp, строка 34 · function

```
basic_command_line_parser<charT> & boost::program_options::basic_command_line_parser::options(const options_description & desc)
```

AST · строки 34–39

```
36 Вызывает detail::cmdline::set_options_description(desc)
37 Записывает в m_desc значение &desc
38 Возвращает *this
```

<a id="sym-1731770"></a>

## boost::program_options::basic_command_line_parser::positional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/parsers.hpp, строка 43 · function

```
basic_command_line_parser<charT> & boost::program_options::basic_command_line_parser::positional(const positional_options_description & desc)
```

AST · строки 43–48

```
46 Вызывает detail::cmdline::set_positional_options(desc)
47 Возвращает *this
```

<a id="sym-1731771"></a>

## boost::program_options::basic_command_line_parser::style

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/parsers.hpp, строка 52 · function

```
basic_command_line_parser<charT> & boost::program_options::basic_command_line_parser::style(int xstyle)
```

AST · строки 52–56

```
54 Вызывает detail::cmdline::style(xstyle)
55 Возвращает *this
```

<a id="sym-1731772"></a>

## boost::program_options::basic_command_line_parser::extra_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/parsers.hpp, строка 60 · function

```
basic_command_line_parser<charT> & boost::program_options::basic_command_line_parser::extra_parser(ext_parser ext)
```

AST · строки 60–64

```
62 Вызывает detail::cmdline::set_additional_parser(ext)
63 Возвращает *this
```

<a id="sym-1731773"></a>

## boost::program_options::basic_command_line_parser::allow_unregistered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/parsers.hpp, строка 68 · function

```
basic_command_line_parser<charT> & boost::program_options::basic_command_line_parser::allow_unregistered()
```

AST · строки 68–72

```
70 Вызывает detail::cmdline::allow_unregistered()
71 Возвращает *this
```

<a id="sym-1731774"></a>

## boost::program_options::basic_command_line_parser::extra_style_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/parsers.hpp, строка 76 · function

```
basic_command_line_parser<charT> & boost::program_options::basic_command_line_parser::extra_style_parser(style_parser s)
```

AST · строки 76–80

```
78 Вызывает detail::cmdline::extra_style_parser(s)
79 Возвращает *this
```

<a id="sym-1731775"></a>

## boost::program_options::basic_command_line_parser::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/parsers.hpp, строка 86 · function

```
basic_parsed_options<charT> boost::program_options::basic_command_line_parser::run()
```

AST · строки 86–98

```
92 Объявляет — parsed_options result(m_desc, detail::cmdline::get_canonical_option_prefix());
93 Записывает в result.options значение detail::cmdline::run()
97 Возвращает basic_parsed_options<charT>(result)
```

<a id="sym-1731776"></a>

## boost::program_options::parse_command_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/parsers.hpp, строка 103 · function

```
basic_parsed_options<charT> boost::program_options::parse_command_line(int argc,const charT * const argv[],const options_description & desc,int style,function1<std::pair<std::string,std::string>,const std::string &> ext)
```

AST · строки 103–111

```
109 Возвращает basic_command_line_parser<charT>(argc, argv).options(desc). style(style).extra_parser(ext).run()
```

<a id="sym-1731777"></a>

## boost::program_options::collect_unrecognized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/parsers.hpp, строка 115 · function

```
std::vector<std::basic_string<charT>> boost::program_options::collect_unrecognized(const std::vector<basic_option<charT>> & options,enum collect_unrecognized_mode mode)
```

AST · строки 115–130

```
118 Объявляет — std::vector< std::basic_string<charT> > result;
119 Цикл — for(unsigned i = 0; i < options.size(); ++i)
121   Если (options[i].unregistered || (mode == include_positional && options[i].position_key != -1))
124     Вызывает copy(options[i].original_tokens.begin(), options[i].original_tokens.end(), back_inserter(result))
129 Возвращает result
```

<a id="sym-1731778"></a>

## boost::program_options::typed_value::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/value_semantic.hpp, строка 20 · function

```
std::string boost::program_options::typed_value::name() const
```

AST · строки 20–34

```
22 Объявляет — std::string const& var = (m_value_name.empty() ? arg : m_value_name);
23 Если (!m_implicit_value.empty() && !m_implicit_value_as_text.empty())
24   Объявляет — std::string msg = "[=" + var + "(=" + m_implicit_value_as_text + ")]";
25   Если (!m_default_value.empty() && !m_default_value_as_text.empty())
26     Обновляет msg операцией += с " (=" + m_default_value_as_text + ")"
27   Возвращает msg
29 Иначе
29   Если (!m_default_value.empty() && !m_default_value_as_text.empty())
30     Возвращает var + " (=" + m_default_value_as_text + ")"
31   Иначе
32     Возвращает var
```

<a id="sym-1731779"></a>

## boost::program_options::typed_value::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/value_semantic.hpp, строка 38 · function

```
void boost::program_options::typed_value::notify(const boost::any & value_store) const
```

AST · строки 38–47

```
40 Объявляет — const T* value = boost::any_cast<T>(&value_store);
41 Если (m_store_to)
42   Записывает в *m_store_to значение *value
44 Если (m_notifier)
45   Вызывает m_notifier(*value)
```

<a id="sym-1731780"></a>

## boost::program_options::validators::get_single_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/value_semantic.hpp, строка 56 · function

```
const std::basic_string<charT> & boost::program_options::validators::get_single_string(const std::vector<std::basic_string<charT>> & v,bool allow_empty=false)
```

Границы Ctags · строки 56–68

```
60 Объявляет — static std::basic_string<charT> empty;
61 Если (v.size() > 1)
62   Вызывает boost::throw_exception(validation_error(validation_error::multiple_values_not_allowed))
63 Иначе
63   Если (v.size() == 1)
64     Возвращает v.front()
65   Иначе
65     Если (!allow_empty)
66       Вызывает boost::throw_exception(validation_error(validation_error::at_least_one_value_required))
67 Возвращает empty
```

<a id="sym-1731781"></a>

## boost::program_options::validators::check_first_occurrence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/value_semantic.hpp, строка 72 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL void boost::program_options::validators::check_first_occurrence(const boost::any & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731782"></a>

## boost::program_options::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/value_semantic.hpp, строка 85 · function

```
void boost::program_options::validate(boost::any & v,const std::vector<std::basic_string<charT>> & xs,T *,long)
```

AST · строки 85–97

```
89 Вызывает validators::check_first_occurrence(v)
90 Объявляет — std::basic_string<charT> s(validators::get_single_string(xs));
91 Защищённый блок — try
92   Записывает в v значение any(lexical_cast<T>(s))
94   Обработчик исключения — catch(const bad_lexical_cast&)
95     Вызывает boost::throw_exception(invalid_option_value(s))
```

<a id="sym-1731783"></a>

## boost::program_options::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/value_semantic.hpp, строка 99 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL void boost::program_options::validate(boost::any & v,const std::vector<std::string> & xs,bool *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731784"></a>

## boost::program_options::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/value_semantic.hpp, строка 105 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL void boost::program_options::validate(boost::any & v,const std::vector<std::wstring> & xs,bool *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731785"></a>

## boost::program_options::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/value_semantic.hpp, строка 114 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL void boost::program_options::validate(boost::any & v,const std::vector<std::string> & xs,std::string *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731786"></a>

## boost::program_options::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/value_semantic.hpp, строка 120 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL void boost::program_options::validate(boost::any & v,const std::vector<std::wstring> & xs,std::string *,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731787"></a>

## boost::program_options::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/value_semantic.hpp, строка 130 · function

```
void boost::program_options::validate(boost::any & v,const std::vector<std::basic_string<charT>> & s,std::vector<T> *,int)
```

AST · строки 130–156

```
135 Если (v.empty())
136   Записывает в v значение boost::any(std::vector<T>())
138 Объявляет — std::vector<T>* tv = boost::any_cast< std::vector<T> >(&v);
139 Вызывает assert(NULL != tv)
140 Цикл — for (unsigned i = 0; i < s.size(); ++i)
142   Защищённый блок — try
146     Объявляет — boost::any a;
147     Объявляет — std::vector<std::basic_string<charT> > cv;
148     Вызывает cv.push_back(s[i])
149     Вызывает validate(a, cv, (T*)0, 0)
150     Вызывает tv->push_back(boost::any_cast<T>(a))
152     Обработчик исключения — catch(const bad_lexical_cast& /*e*/)
153       Вызывает boost::throw_exception(invalid_option_value(s[i]))
```

<a id="sym-1731788"></a>

## boost::program_options::validate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/value_semantic.hpp, строка 160 · function

```
void boost::program_options::validate(boost::any & v,const std::vector<std::basic_string<charT>> & s,boost::optional<T> *,int)
```

AST · строки 160–170

```
165 Вызывает validators::check_first_occurrence(v)
166 Вызывает validators::get_single_string(s)
167 Объявляет — boost::any a;
168 Вызывает validate(a, s, (T*)0, 0)
169 Записывает в v значение boost::any(boost::optional<T>(boost::any_cast<T>(a)))
```

<a id="sym-1731789"></a>

## boost::program_options::typed_value::xparse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/value_semantic.hpp, строка 175 · function

```
void boost::program_options::typed_value::xparse(boost::any & value_store,const std::vector<std::basic_string<charT>> & new_tokens) const
```

AST · строки 175–185

```
181 Если (new_tokens.empty() && !m_implicit_value.empty())
182   Записывает в value_store значение m_implicit_value
183 Иначе
184   Вызывает validate(value_store, new_tokens, (T*)0, 0)
```

<a id="sym-1731790"></a>

## boost::program_options::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/value_semantic.hpp, строка 189 · function

```
typed_value<T> * boost::program_options::value()
```

AST · строки 189–193

```
192 Возвращает boost::program_options::value<T>(0)
```

<a id="sym-1731791"></a>

## boost::program_options::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/value_semantic.hpp, строка 197 · function

```
typed_value<T> * boost::program_options::value(T * v)
```

AST · строки 197–202

```
199 Объявляет — typed_value<T>* r = new typed_value<T>(v);
201 Возвращает r
```

<a id="sym-1731792"></a>

## boost::program_options::wvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/value_semantic.hpp, строка 206 · function

```
typed_value<T,wchar_t> * boost::program_options::wvalue()
```

AST · строки 206–209

```
208 Возвращает wvalue<T>(0)
```

<a id="sym-1731793"></a>

## boost::program_options::wvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/detail/value_semantic.hpp, строка 213 · function

```
typed_value<T,wchar_t> * boost::program_options::wvalue(T * v)
```

AST · строки 213–218

```
215 Объявляет — typed_value<T, wchar_t>* r = new typed_value<T, wchar_t>(v);
217 Возвращает r
```

<a id="sym-1731794"></a>

## boost::environment_iterator::environment_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/environment_iterator.hpp, строка 22 · function

```
boost::environment_iterator::environment_iterator(char ** environment)
```

AST · строки 22–26

```
23 Инициализирует — : m_environment(environment)
25 Вызывает get()
```

<a id="sym-1731795"></a>

## boost::environment_iterator::environment_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/environment_iterator.hpp, строка 28 · function

```
boost::environment_iterator::environment_iterator()
```

Передаёт управление found_eof без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает found_eof()
```

<a id="sym-1731796"></a>

## boost::environment_iterator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/environment_iterator.hpp, строка 33 · function

```
void boost::environment_iterator::get()
```

AST · строки 33–46

```
35 Если (*m_environment == 0)
36   Вызывает found_eof()
37 Иначе
38   Объявляет — std::string s(*m_environment);
39   Объявляет — std::string::size_type n = s.find('=');
40   Вызывает assert(n != s.npos)
41   Записывает в value().first значение s.substr(0, n)
42   Записывает в value().second значение s.substr(n+1)
44   Операция — ++m_environment
```

<a id="sym-1731797"></a>

## boost::eof_iterator::eof_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/eof_iterator.hpp, строка 49 · function

```
boost::eof_iterator::eof_iterator()
```

AST · строки 49–51

```
50 Инициализирует — : m_at_eof(false)
51 Пустое тело функции.
```

<a id="sym-1731798"></a>

## boost::eof_iterator::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/eof_iterator.hpp, строка 57 · function

```
ValueType & boost::eof_iterator::value()
```

Границы Ctags · строки 57–60

```
59 Возвращает m_value
```

<a id="sym-1731799"></a>

## boost::eof_iterator::found_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/eof_iterator.hpp, строка 64 · function

```
void boost::eof_iterator::found_eof()
```

Выполняет присваивание m_at_eof из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в m_at_eof значение true
```

<a id="sym-1731800"></a>

## boost::eof_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/eof_iterator.hpp, строка 77 · function

```
void boost::eof_iterator::increment()
```

AST · строки 77–80

```
79 Вызывает static_cast<Derived&>(*this).get()
```

<a id="sym-1731801"></a>

## boost::eof_iterator::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/eof_iterator.hpp, строка 82 · function

```
bool boost::eof_iterator::equal(const eof_iterator & other) const
```

AST · строки 82–88

```
84 Если (m_at_eof && other.m_at_eof)
85   Возвращает true
86 Иначе
87   Возвращает false
```

<a id="sym-1731802"></a>

## boost::eof_iterator::dereference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/eof_iterator.hpp, строка 90 · function

```
const ValueType & boost::eof_iterator::dereference() const
```

Границы Ctags · строки 90–93

```
92 Возвращает m_value
```

<a id="sym-1731803"></a>

## boost::program_options::strip_prefixes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 26 · function

```
std::string boost::program_options::strip_prefixes(const std::string & text)
```

AST · строки 26–35

```
29 Объявляет — std::string::size_type i = text.find_first_not_of("-/");
30 Если (i == std::string::npos)
31   Возвращает text
32 Иначе
33   Возвращает text.substr(i)
```

<a id="sym-1731804"></a>

## boost::program_options::error::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 40 · function

```
boost::program_options::error::error(const std::string & xwhat)
```

AST · строки 40–40

```
40 Инициализирует — : std::logic_error(xwhat)
40 Пустое тело функции.
```

<a id="sym-1731805"></a>

## boost::program_options::too_many_positional_options_error::too_many_positional_options_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 49 · function

```
boost::program_options::too_many_positional_options_error::too_many_positional_options_error()
```

AST · строки 49–51

```
50 Инициализирует — : error("too many positional options have been specified on the command line")
51 Пустое тело функции.
```

<a id="sym-1731806"></a>

## boost::program_options::invalid_command_line_style::invalid_command_line_style

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 57 · function

```
boost::program_options::invalid_command_line_style::invalid_command_line_style(const std::string & msg)
```

AST · строки 57–59

```
58 Инициализирует — : error(msg)
59 Пустое тело функции.
```

<a id="sym-1731807"></a>

## boost::program_options::reading_file::reading_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 65 · function

```
boost::program_options::reading_file::reading_file(const char * filename)
```

AST · строки 65–67

```
66 Инициализирует — : error(std::string("can not read options configuration file '").append(filename).append("'"))
67 Пустое тело функции.
```

<a id="sym-1731808"></a>

## boost::program_options::error_with_option_name::error_with_option_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 116 · prototype

```
boost::program_options::error_with_option_name::error_with_option_name(const std::string & template_,const std::string & option_name="",const std::string & original_token="",int option_style=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731809"></a>

## boost::program_options::error_with_option_name::~error_with_option_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 124 · function

```
BOOST_DEFAULTED_FUNCTION (BOOST_NOEXCEPT_OR_NOTHROW,{})void set_substitute (const std::string & parameter_name,const std::string & value) boost::program_options::error_with_option_name::~error_with_option_name()
```

Границы Ctags · строки 124–148

```
148 Записывает в m_substitutions[parameter_name] значение value
```

<a id="sym-1731810"></a>

## boost::program_options::error_with_option_name::set_substitute_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 152 · function

```
void boost::program_options::error_with_option_name::set_substitute_default(const std::string & parameter_name,const std::string & from,const std::string & to)
```

AST · строки 152–157

```
156 Записывает в m_substitution_defaults[parameter_name] значение std::make_pair(from, to)
```

<a id="sym-1731811"></a>

## boost::program_options::error_with_option_name::add_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 161 · function

```
void boost::program_options::error_with_option_name::add_context(const std::string & option_name,const std::string & original_token,int option_style)
```

AST · строки 161–168

```
165 Вызывает set_option_name(option_name)
166 Вызывает set_original_token(original_token)
167 Вызывает set_prefix(option_style)
```

<a id="sym-1731812"></a>

## boost::program_options::error_with_option_name::set_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 170 · function

```
void boost::program_options::error_with_option_name::set_prefix(int option_style)
```

Выполняет присваивание m_option_style из option_style. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–171

```
171 Записывает в m_option_style значение option_style
```

<a id="sym-1731813"></a>

## boost::program_options::error_with_option_name::set_option_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 174 · function

```
void boost::program_options::error_with_option_name::set_option_name(const std::string & option_name)
```

Передаёт управление set_substitute с аргументами "option", option_name. Сам вызов записан как отдельная инструкция.

AST · строки 174–175

```
175 Вызывает set_substitute("option", option_name)
```

<a id="sym-1731814"></a>

## boost::program_options::error_with_option_name::get_option_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 177 · function

```
std::string boost::program_options::error_with_option_name::get_option_name() const
```

Возвращает результат get_canonical_option_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–178

```
178 Возвращает get_canonical_option_name()
```

<a id="sym-1731815"></a>

## boost::program_options::error_with_option_name::set_original_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 180 · function

```
void boost::program_options::error_with_option_name::set_original_token(const std::string & original_token)
```

Передаёт управление set_substitute с аргументами "original_token", original_token. Сам вызов записан как отдельная инструкция.

AST · строки 180–181

```
181 Вызывает set_substitute("original_token", original_token)
```

<a id="sym-1731816"></a>

## boost::program_options::error_with_option_name::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 186 · prototype

```
const char * boost::program_options::error_with_option_name::what() const
```

Комментарий исходника

```
Creates the error_message on the fly
     Currently a thin wrapper for substitute_placeholders()
```

<a id="sym-1731817"></a>

## boost::program_options::error_with_option_name::substitute_placeholders

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 193 · prototype

```
void boost::program_options::error_with_option_name::substitute_placeholders(const std::string & error_template) const
```

Комментарий исходника

```
Makes all substitutions using the template
```

<a id="sym-1731818"></a>

## boost::program_options::error_with_option_name::replace_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 196 · prototype

```
void boost::program_options::error_with_option_name::replace_token(const std::string & from,const std::string & to) const
```

Комментарий исходника

```
helper function for substitute_placeholders
```

<a id="sym-1731819"></a>

## boost::program_options::error_with_option_name::get_canonical_option_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 200 · prototype

```
std::string boost::program_options::error_with_option_name::get_canonical_option_name() const
```

Комментарий исходника

```
Construct option name in accordance with the appropriate
 prefix style: i.e. long dash or short slash etc
```

<a id="sym-1731820"></a>

## boost::program_options::error_with_option_name::get_canonical_option_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 201 · prototype

```
std::string boost::program_options::error_with_option_name::get_canonical_option_prefix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1731821"></a>

## boost::program_options::multiple_values::multiple_values

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 209 · function

```
boost::program_options::multiple_values::multiple_values()
```

AST · строки 209–210

```
210 Инициализирует — : error_with_option_name("option '%canonical_option%' only takes a single argument")
210 Пустое тело функции.
```

<a id="sym-1731822"></a>

## boost::program_options::multiple_occurrences::multiple_occurrences

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 220 · function

```
boost::program_options::multiple_occurrences::multiple_occurrences()
```

AST · строки 220–221

```
221 Инициализирует — : error_with_option_name("option '%canonical_option%' cannot be specified more than once")
221 Пустое тело функции.
```

<a id="sym-1731823"></a>

## boost::program_options::required_option::required_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 231 · function

```
boost::program_options::required_option::required_option(const std::string & option_name)
```

AST · строки 231–234

```
232 Инициализирует — : error_with_option_name("the option '%canonical_option%' is required but missing", "", option_name)
233 Пустое тело функции.
```

<a id="sym-1731824"></a>

## boost::program_options::error_with_no_option_name::error_with_no_option_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 252 · function

```
boost::program_options::error_with_no_option_name::error_with_no_option_name(const std::string & template_,const std::string & original_token="")
```

AST · строки 252–256

```
254 Инициализирует — : error_with_option_name(template_, "", original_token)
255 Пустое тело функции.
```

<a id="sym-1731825"></a>

## boost::program_options::error_with_no_option_name::set_option_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 259 · function

```
void boost::program_options::error_with_no_option_name::set_option_name(const std::string &)
```

AST · строки 259–259

```
259 Пустое тело функции.
```

<a id="sym-1731826"></a>

## boost::program_options::unknown_option::unknown_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 268 · function

```
boost::program_options::unknown_option::unknown_option(const std::string & original_token="")
```

AST · строки 268–271

```
269 Инициализирует — : error_with_no_option_name("unrecognised option '%canonical_option%'", original_token)
270 Пустое тело функции.
```

<a id="sym-1731827"></a>

## boost::program_options::ambiguous_option::ambiguous_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 281 · function

```
boost::program_options::ambiguous_option::ambiguous_option(const std::vector<std::string> & xalternatives)
```

AST · строки 281–284

```
282 Инициализирует — : error_with_no_option_name("option '%canonical_option%' is ambiguous"), m_alternatives(xalternatives)
284 Пустое тело функции.
```

<a id="sym-1731828"></a>

## boost::program_options::ambiguous_option::~ambiguous_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 286 · function

```
BOOST_DEFAULTED_FUNCTION (BOOST_NOEXCEPT_OR_NOTHROW,{})const std::vector<std::string> & alternatives ()const BOOST_NOEXCEPT_OR_NOTHROW boost::program_options::ambiguous_option::~ambiguous_option()
```

Границы Ctags · строки 286–288

```
288 Возвращает m_alternatives
```

<a id="sym-1731829"></a>

## boost::program_options::ambiguous_option::substitute_placeholders

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 292 · prototype

```
void boost::program_options::ambiguous_option::substitute_placeholders(const std::string & error_template) const
```

Комментарий исходника

```
Makes all substitutions using the template
```

<a id="sym-1731830"></a>

## boost::program_options::invalid_syntax::invalid_syntax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 314 · function

```
boost::program_options::invalid_syntax::invalid_syntax(kind_t kind,const std::string & option_name="",const std::string & original_token="",int option_style=0)
```

AST · строки 314–321

```
317 Инициализирует — : error_with_option_name(get_template(kind), option_name, original_token, option_style), m_kind(kind)
320 Пустое тело функции.
```

<a id="sym-1731831"></a>

## boost::program_options::invalid_syntax::~invalid_syntax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 323 · function

```
boost::program_options::invalid_syntax::~invalid_syntax()
```

Границы Ctags · строки 323–325

```
325 Возвращает m_kind
```

<a id="sym-1731832"></a>

## boost::program_options::invalid_syntax::tokens

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 328 · function

```
std::string boost::program_options::invalid_syntax::tokens() const
```

Возвращает результат get_option_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–328

```
328 Возвращает get_option_name()
```

<a id="sym-1731833"></a>

## boost::program_options::invalid_syntax::get_template

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 331 · prototype

```
std::string boost::program_options::invalid_syntax::get_template(kind_t kind)
```

Комментарий исходника

```
Used to convert kind_t to a related error text
```

<a id="sym-1731834"></a>

## boost::program_options::invalid_config_file_syntax::invalid_config_file_syntax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 337 · function

```
boost::program_options::invalid_config_file_syntax::invalid_config_file_syntax(const std::string & invalid_line,kind_t kind)
```

AST · строки 337–341

```
337 Инициализирует — : invalid_syntax(kind)
340 Записывает в m_substitutions["invalid_line"] значение invalid_line
```

<a id="sym-1731835"></a>

## boost::program_options::invalid_config_file_syntax::~invalid_config_file_syntax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 343 · function

```
boost::program_options::invalid_config_file_syntax::~invalid_config_file_syntax()
```

Границы Ctags · строки 343–346

```
346 Возвращает m_substitutions.find("invalid_line")->second
```

<a id="sym-1731836"></a>

## boost::program_options::invalid_command_line_syntax::invalid_command_line_syntax

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 353 · function

```
boost::program_options::invalid_command_line_syntax::invalid_command_line_syntax(kind_t kind,const std::string & option_name="",const std::string & original_token="",int option_style=0)
```

AST · строки 353–357

```
356 Инициализирует — : invalid_syntax(kind, option_name, original_token, option_style)
357 Пустое тело функции.
```

<a id="sym-1731837"></a>

## boost::program_options::validation_error::validation_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 374 · function

```
boost::program_options::validation_error::validation_error(kind_t kind,const std::string & option_name="",const std::string & original_token="",int option_style=0)
```

AST · строки 374–381

```
377 Инициализирует — : error_with_option_name(get_template(kind), option_name, original_token, option_style), m_kind(kind)
380 Пустое тело функции.
```

<a id="sym-1731838"></a>

## boost::program_options::validation_error::~validation_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 383 · function

```
boost::program_options::validation_error::~validation_error()
```

Границы Ctags · строки 383–385

```
385 Возвращает m_kind
```

<a id="sym-1731839"></a>

## boost::program_options::validation_error::get_template

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 389 · prototype

```
std::string boost::program_options::validation_error::get_template(kind_t kind)
```

Комментарий исходника

```
Used to convert kind_t to a related error text
```

<a id="sym-1731840"></a>

## boost::program_options::invalid_option_value::invalid_option_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 398 · prototype

```
boost::program_options::invalid_option_value::invalid_option_value(const std::string & value)
```

Вхождение вызова · строки 398–398

```
398 В теле другой функции вызывается invalid_option_value(const std::string& value). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1731841"></a>

## boost::program_options::invalid_option_value::invalid_option_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 400 · prototype

```
boost::program_options::invalid_option_value::invalid_option_value(const std::wstring & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731842"></a>

## boost::program_options::invalid_bool_value::invalid_bool_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/errors.hpp, строка 409 · prototype

```
boost::program_options::invalid_bool_value::invalid_bool_value(const std::string & value)
```

Вхождение вызова · строки 409–409

```
409 В теле другой функции вызывается invalid_bool_value(const std::string& value). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1731843"></a>

## boost::program_options::basic_option::basic_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/option.hpp, строка 26 · function

```
boost::program_options::basic_option::basic_option()
```

AST · строки 26–30

```
27 Инициализирует — : position_key(-1) , unregistered(false) , case_insensitive(false)
30 Пустое тело функции.
```

<a id="sym-1731844"></a>

## boost::program_options::basic_option::basic_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/option.hpp, строка 31 · function

```
boost::program_options::basic_option::basic_option(const std::string & xstring_key,const std::vector<std::string> & xvalue)
```

AST · строки 31–38

```
33 Инициализирует — : string_key(xstring_key) , position_key(-1) , value(xvalue) , unregistered(false) , case_insensitive(false)
38 Пустое тело функции.
```

<a id="sym-1731845"></a>

## boost::program_options::option_description::option_description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 51 · prototype

```
boost::program_options::option_description::option_description()
```

Вхождение вызова · строки 51–51

```
51 В теле другой функции вызывается option_description(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1731846"></a>

## boost::program_options::option_description::option_description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 77 · prototype

```
boost::program_options::option_description::option_description(const char * name,const value_semantic * s)
```

Комментарий исходника

```
Initializes the object with the passed data.

Note: it would be nice to make the second parameter auto_ptr,
to explicitly pass ownership. Unfortunately, it's often needed to
create objects of types derived from 'value_semantic':
options_description d;
d.add_options()("a", parameter<int>("n")->default_value(1));
Here, the static type returned by 'parameter' should be derived
from value_semantic.

Alas, derived->base conversion for auto_ptr does not really work,
see
http://www.open-std.org/jtc1/sc22/wg21/docs/papers/2000/n1232.pdf
http://www.open-std.org/jtc1/sc22/wg21/docs/cwg_defects.html#84

So, we have to use plain old pointers. Besides, users are not
expected to use the constructor directly.


The 'name' parameter is interpreted by the following rules:
- if there's no "," character in 'name', it specifies long name
- otherwise, the part before "," specifies long name and the part
after \-- short name.
```

<a id="sym-1731847"></a>

## boost::program_options::option_description::option_description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 82 · prototype

```
boost::program_options::option_description::option_description(const char * name,const value_semantic * s,const char * description)
```

Комментарий исходника

```
Initializes the class with the passed data.
```

<a id="sym-1731848"></a>

## boost::program_options::option_description::~option_description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 86 · prototype

```
boost::program_options::option_description::~option_description()
```

Реализация для этой записи пока не установлена.

<a id="sym-1731849"></a>

## boost::program_options::option_description::match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 93 · prototype

```
match_result boost::program_options::option_description::match(const std::string & option,bool approx,bool long_ignore_case,bool short_ignore_case) const
```

Комментарий исходника

```
Given 'option', specified in the input source,
returns 'true' if 'option' specifies *this.
```

<a id="sym-1731850"></a>

## boost::program_options::option_description::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 104 · prototype

```
const std::string & boost::program_options::option_description::key(const std::string & option) const
```

Комментарий исходника

```
Returns the key that should identify the option, in
particular in the variables_map class.
The 'option' parameter is the option spelling from the
input source.
If option name contains '*', returns 'option'.
If long name was specified, it's the long name, otherwise
it's a short name with prepended '-'.
```

<a id="sym-1731851"></a>

## boost::program_options::option_description::canonical_display_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 114 · prototype

```
std::string boost::program_options::option_description::canonical_display_name(int canonical_option_style=0) const
```

Комментарий исходника

```
Returns the canonical name for the option description to enable the user to
recognised a matching option.
1) For short options ('-', '/'), returns the short name prefixed.
2) For long options ('--' / '-') returns the first long name prefixed
3) All other cases, returns the first long name (if present) or the short
name, unprefixed.
```

<a id="sym-1731852"></a>

## boost::program_options::option_description::long_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 116 · prototype

```
const std::string & boost::program_options::option_description::long_name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1731853"></a>

## boost::program_options::option_description::long_names

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 118 · prototype

```
const std::pair<const std::string *,std::size_t> boost::program_options::option_description::long_names() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1731854"></a>

## boost::program_options::option_description::description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 121 · prototype

```
const std::string & boost::program_options::option_description::description() const
```

Комментарий исходника

```
Explanation of this option
```

<a id="sym-1731855"></a>

## boost::program_options::option_description::semantic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 124 · prototype

```
shared_ptr<const value_semantic> boost::program_options::option_description::semantic() const
```

Комментарий исходника

```
Semantic of option's value
```

<a id="sym-1731856"></a>

## boost::program_options::option_description::format_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 127 · prototype

```
std::string boost::program_options::option_description::format_name() const
```

Комментарий исходника

```
Returns the option name, formatted suitably for usage message.
```

<a id="sym-1731857"></a>

## boost::program_options::option_description::format_parameter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 131 · prototype

```
std::string boost::program_options::option_description::format_parameter() const
```

Комментарий исходника

```
Returns the parameter name and properties, formatted suitably for
usage message.
```

<a id="sym-1731858"></a>

## boost::program_options::option_description::set_names

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 135 · prototype

```
option_description & boost::program_options::option_description::set_names(const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731859"></a>

## boost::program_options::options_description_easy_init::options_description_easy_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 164 · prototype

```
boost::program_options::options_description_easy_init::options_description_easy_init(options_description * owner)
```

Вхождение вызова · строки 164–164

```
164 В теле другой функции вызывается options_description_easy_init(options_description* owner). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1731860"></a>

## boost::program_options::options_description_easy_init::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 167 · prototype

```
options_description_easy_init & boost::program_options::options_description_easy_init::operator ()(const char * name,const char * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731861"></a>

## boost::program_options::options_description_easy_init::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 171 · prototype

```
options_description_easy_init & boost::program_options::options_description_easy_init::operator ()(const char * name,const value_semantic * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731862"></a>

## boost::program_options::options_description_easy_init::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 175 · prototype

```
options_description_easy_init & boost::program_options::options_description_easy_init::operator ()(const char * name,const value_semantic * s,const char * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731863"></a>

## boost::program_options::options_description::options_description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 196 · prototype

```
boost::program_options::options_description::options_description(unsigned line_length=m_default_line_length,unsigned min_description_length=m_default_line_length/2)
```

Комментарий исходника

```
Creates the instance.
```

<a id="sym-1731864"></a>

## boost::program_options::options_description::options_description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 205 · prototype

```
boost::program_options::options_description::options_description(const std::string & caption,unsigned line_length=m_default_line_length,unsigned min_description_length=m_default_line_length/2)
```

Комментарий исходника

```
Creates the instance. The 'caption' parameter gives the name of
this 'options_description' instance. Primarily useful for output.
The 'description_length' specifies the number of columns that
should be reserved for the description text; if the option text
encroaches into this, then the description will start on the next
line.
```

<a id="sym-1731865"></a>

## boost::program_options::options_description::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 211 · prototype

```
void boost::program_options::options_description::add(shared_ptr<option_description> desc)
```

Комментарий исходника

```
Adds new variable description. Throws duplicate_variable_error if
either short or long name matches that of already present one.
```

<a id="sym-1731866"></a>

## boost::program_options::options_description::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 218 · prototype

```
options_description & boost::program_options::options_description::add(const options_description & desc)
```

Комментарий исходника

```
Adds a group of option description. This has the same
effect as adding all option_descriptions in 'desc' 
individually, except that output operator will show
a separate group.
Returns *this.
```

<a id="sym-1731867"></a>

## boost::program_options::options_description::get_option_column_width

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 222 · prototype

```
unsigned boost::program_options::options_description::get_option_column_width() const
```

Комментарий исходника

```
Find the maximum width of the option column, including options 
in groups.
```

<a id="sym-1731868"></a>

## boost::program_options::options_description::add_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 231 · prototype

```
options_description_easy_init boost::program_options::options_description::add_options()
```

Комментарий исходника

```
Returns an object of implementation-defined type suitable for adding
options to options_description. The returned object will
have overloaded operator() with parameter type matching 
'option_description' constructors. Calling the operator will create
new option_description instance and add it.
```

<a id="sym-1731869"></a>

## boost::program_options::options_description::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 233 · prototype

```
const option_description & boost::program_options::options_description::find(const std::string & name,bool approx,bool long_ignore_case=false,bool short_ignore_case=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1731870"></a>

## boost::program_options::options_description::find_nothrow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 238 · prototype

```
const option_description * boost::program_options::options_description::find_nothrow(const std::string & name,bool approx,bool long_ignore_case=false,bool short_ignore_case=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1731871"></a>

## boost::program_options::options_description::options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 244 · prototype

```
const std::vector<shared_ptr<option_description>> & boost::program_options::options_description::options() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1731872"></a>

## boost::program_options::options_description::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 254 · prototype

```
void boost::program_options::options_description::print(std::ostream & os,unsigned width=0) const
```

Комментарий исходника

```
Outputs 'desc' to the specified stream, calling 'f' to output each
option_description element.
```

<a id="sym-1731873"></a>

## boost::program_options::options_description::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 259 · prototype

```
options_description & boost::program_options::options_description::operator =(const options_description &)
```

Комментарий исходника

```
prevent warning C4512: assignment operator could not be generated
```

<a id="sym-1731874"></a>

## boost::program_options::duplicate_option_error::duplicate_option_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/options_description.hpp, строка 293 · function

```
boost::program_options::duplicate_option_error::duplicate_option_error(const std::string & xwhat)
```

AST · строки 293–293

```
293 Инициализирует — : error(xwhat)
293 Пустое тело функции.
```

<a id="sym-1731875"></a>

## boost::program_options::basic_parsed_options::basic_parsed_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 39 · function

```
boost::program_options::basic_parsed_options::basic_parsed_options(const options_description * xdescription,int options_prefix=0)
```

AST · строки 39–40

```
40 Инициализирует — : description(xdescription), m_options_prefix(options_prefix)
40 Пустое тело функции.
```

<a id="sym-1731876"></a>

## boost::program_options::basic_parsed_options::basic_parsed_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 70 · prototype

```
boost::program_options::basic_parsed_options::basic_parsed_options(const basic_parsed_options<char> & po)
```

Комментарий исходника

```
Constructs wrapped options from options in UTF8 encoding.
```

<a id="sym-1731877"></a>

## boost::program_options::basic_command_line_parser::basic_command_line_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 120 · prototype

```
boost::program_options::basic_command_line_parser::basic_command_line_parser(const std::vector<std::basic_string<charT>> & args)
```

[Разбор связанной реализации](symbols-1732.md#sym-1731767)

Комментарий исходника

```
Creates a command line parser for the specified arguments
list. The 'args' parameter should not include program name.
```

<a id="sym-1731878"></a>

## boost::program_options::basic_command_line_parser::basic_command_line_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 129 · prototype

```
boost::program_options::basic_command_line_parser::basic_command_line_parser(int argc,const charT * const argv[])
```

[Разбор связанной реализации](symbols-1732.md#sym-1731768)

Комментарий исходника

```
Creates a command line parser for the specified arguments
list. The parameters should be the same as passed to 'main', meaning:
@param argc Must be non-negative i.e. >= 0
@param argv Argv[argc] must be 0 e.g. nullptr and
if argc is >0 argv[0] up to argv[argc-1] must point to
null terminated strings
```

<a id="sym-1731879"></a>

## boost::program_options::basic_command_line_parser::options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 132 · prototype

```
basic_command_line_parser & boost::program_options::basic_command_line_parser::options(const options_description & desc)
```

Комментарий исходника

```
Sets options descriptions to use.
```

<a id="sym-1731880"></a>

## boost::program_options::basic_command_line_parser::positional

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 134 · prototype

```
basic_command_line_parser & boost::program_options::basic_command_line_parser::positional(const positional_options_description & desc)
```

Комментарий исходника

```
Sets positional options description to use.
```

<a id="sym-1731881"></a>

## boost::program_options::basic_command_line_parser::style

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 138 · prototype

```
basic_command_line_parser & boost::program_options::basic_command_line_parser::style(int)
```

Комментарий исходника

```
Sets the command line style.
```

<a id="sym-1731882"></a>

## boost::program_options::basic_command_line_parser::extra_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 140 · prototype

```
basic_command_line_parser & boost::program_options::basic_command_line_parser::extra_parser(ext_parser)
```

Комментарий исходника

```
Sets the extra parsers.
```

<a id="sym-1731883"></a>

## boost::program_options::basic_command_line_parser::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 145 · prototype

```
basic_parsed_options<charT> boost::program_options::basic_command_line_parser::run()
```

[Разбор связанной реализации](symbols-1732.md#sym-1731775)

Комментарий исходника

```
Parses the options and returns the result of parsing.
Throws on error.
```

<a id="sym-1731884"></a>

## boost::program_options::basic_command_line_parser::allow_unregistered

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 155 · prototype

```
basic_command_line_parser & boost::program_options::basic_command_line_parser::allow_unregistered()
```

Комментарий исходника

```
Specifies that unregistered options are allowed and should
be passed though. For each command like token that looks
like an option but does not contain a recognized name, an
instance of basic_option<charT> will be added to result,
with 'unrecognized' field set to 'true'. It's possible to
collect all unrecognized options with the 'collect_unrecognized'
funciton.
```

<a id="sym-1731885"></a>

## boost::program_options::basic_command_line_parser::extra_style_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 159 · prototype

```
basic_command_line_parser & boost::program_options::basic_command_line_parser::extra_style_parser(style_parser s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731886"></a>

## boost::program_options::parse_command_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 173 · prototype

```
basic_parsed_options<charT> boost::program_options::parse_command_line(int argc,const charT * const argv[],const options_description &,int style=0,function1<std::pair<std::string,std::string>,const std::string &> ext=ext_parser ())
```

[Разбор связанной реализации](symbols-1732.md#sym-1731776)

<a id="sym-1731887"></a>

## boost::program_options::parse_config_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 189 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL basic_parsed_options<charT> boost::program_options::parse_config_file(std::basic_istream<charT> &,const options_description &,bool allow_unregistered=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731888"></a>

## boost::program_options::parse_config_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 206 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL basic_parsed_options<charT> boost::program_options::parse_config_file(const char * filename,const options_description &,bool allow_unregistered=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731889"></a>

## boost::program_options::collect_unrecognized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 222 · prototype

```
std::vector<std::basic_string<charT>> boost::program_options::collect_unrecognized(const std::vector<basic_option<charT>> & options,enum collect_unrecognized_mode mode)
```

[Разбор связанной реализации](symbols-1732.md#sym-1731777)

<a id="sym-1731890"></a>

## boost::program_options::parse_environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 235 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL parsed_options boost::program_options::parse_environment(const options_description &,const function1<std::string,std::string> & name_mapper)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731891"></a>

## boost::program_options::parse_environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 245 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL parsed_options boost::program_options::parse_environment(const options_description &,const std::string & prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731892"></a>

## boost::program_options::parse_environment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 253 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL parsed_options boost::program_options::parse_environment(const options_description &,const char * prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731893"></a>

## boost::program_options::split_unix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 263 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL std::vector<std::string> boost::program_options::split_unix(const std::string & cmdline,const std::string & seperator=" \t",const std::string & quote="'\"",const std::string & escape="\\")
```

Реализация для этой записи пока не установлена.

<a id="sym-1731894"></a>

## boost::program_options::split_unix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 269 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL std::vector<std::wstring> boost::program_options::split_unix(const std::wstring & cmdline,const std::wstring & seperator=L" \t",const std::wstring & quote=L"'\"",const std::wstring & escape=L"\\")
```

Реализация для этой записи пока не установлена.

<a id="sym-1731895"></a>

## boost::program_options::split_winmain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 281 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL std::vector<std::string> boost::program_options::split_winmain(const std::string & cmdline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731896"></a>

## boost::program_options::split_winmain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/parsers.hpp, строка 286 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL std::vector<std::wstring> boost::program_options::split_winmain(const std::wstring & cmdline)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731897"></a>

## boost::program_options::positional_options_description::positional_options_description

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/positional_options.hpp, строка 38 · prototype

```
boost::program_options::positional_options_description::positional_options_description()
```

Вхождение вызова · строки 38–38

```
38 В теле другой функции вызывается positional_options_description(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1731898"></a>

## boost::program_options::positional_options_description::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/positional_options.hpp, строка 46 · prototype

```
positional_options_description & boost::program_options::positional_options_description::add(const char * name,int max_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731899"></a>

## boost::program_options::positional_options_description::max_total_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/positional_options.hpp, строка 51 · prototype

```
unsigned boost::program_options::positional_options_description::max_total_count() const
```

Комментарий исходника

```
Returns the maximum number of positional options that can
be present. Can return (numeric_limits<unsigned>::max)() to
indicate unlimited number.
```

<a id="sym-1731900"></a>

## boost::program_options::positional_options_description::name_for_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/positional_options.hpp, строка 57 · prototype

```
const std::string & boost::program_options::positional_options_description::name_for_position(unsigned position) const
```

Комментарий исходника

```
Returns the name that should be associated with positional
options at 'position'. 
Precondition: position < max_total_count()
```

<a id="sym-1731901"></a>

## boost::program_options::value_semantic::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 31 · prototype

```
std::string boost::program_options::value_semantic::name() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1731902"></a>

## boost::program_options::value_semantic::min_tokens

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 35 · prototype

```
unsigned boost::program_options::value_semantic::min_tokens() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1731903"></a>

## boost::program_options::value_semantic::max_tokens

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 39 · prototype

```
unsigned boost::program_options::value_semantic::max_tokens() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1731904"></a>

## boost::program_options::value_semantic::is_composing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 45 · prototype

```
bool boost::program_options::value_semantic::is_composing() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1731905"></a>

## boost::program_options::value_semantic::is_required

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 50 · prototype

```
bool boost::program_options::value_semantic::is_required() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1731906"></a>

## boost::program_options::value_semantic::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 57 · prototype

```
void boost::program_options::value_semantic::parse(boost::any & value_store,const std::vector<std::string> & new_tokens,bool utf8) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1731907"></a>

## boost::program_options::value_semantic::apply_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 65 · prototype

```
bool boost::program_options::value_semantic::apply_default(boost::any & value_store) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1731908"></a>

## boost::program_options::value_semantic::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 69 · prototype

```
void boost::program_options::value_semantic::notify(const boost::any & value_store) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1731909"></a>

## boost::program_options::value_semantic::~value_semantic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 71 · function

```
boost::program_options::value_semantic::~value_semantic()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1731910"></a>

## boost::program_options::value_semantic_codecvt_helper::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 93 · prototype

```
void boost::program_options::value_semantic_codecvt_helper::parse(boost::any & value_store,const std::vector<std::string> & new_tokens,bool utf8) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1731911"></a>

## boost::program_options::value_semantic_codecvt_helper::xparse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 97 · prototype

```
void boost::program_options::value_semantic_codecvt_helper::xparse(boost::any & value_store,const std::vector<std::string> & new_tokens) const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1731912"></a>

## boost::program_options::value_semantic_codecvt_helper::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 113 · prototype

```
void boost::program_options::value_semantic_codecvt_helper::parse(boost::any & value_store,const std::vector<std::string> & new_tokens,bool utf8) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1731913"></a>

## boost::program_options::value_semantic_codecvt_helper::xparse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 118 · prototype

```
void boost::program_options::value_semantic_codecvt_helper::xparse(boost::any & value_store,const std::vector<std::wstring> & new_tokens) const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1731914"></a>

## boost::program_options::untyped_value::untyped_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 129 · function

```
boost::program_options::untyped_value::untyped_value(bool zero_tokens=false)
```

AST · строки 129–131

```
130 Инициализирует — : m_zero_tokens(zero_tokens)
131 Пустое тело функции.
```

<a id="sym-1731915"></a>

## boost::program_options::untyped_value::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 133 · prototype

```
std::string boost::program_options::untyped_value::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1731916"></a>

## boost::program_options::untyped_value::min_tokens

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 135 · prototype

```
unsigned boost::program_options::untyped_value::min_tokens() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1731917"></a>

## boost::program_options::untyped_value::max_tokens

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 136 · prototype

```
unsigned boost::program_options::untyped_value::max_tokens() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1731918"></a>

## boost::program_options::untyped_value::is_composing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 138 · function

```
bool boost::program_options::untyped_value::is_composing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–138

```
138 Возвращает false
```

<a id="sym-1731919"></a>

## boost::program_options::untyped_value::is_required

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 140 · function

```
bool boost::program_options::untyped_value::is_required() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 140–140

```
140 Возвращает false
```

<a id="sym-1731920"></a>

## boost::program_options::untyped_value::xparse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 147 · prototype

```
void boost::program_options::untyped_value::xparse(boost::any & value_store,const std::vector<std::string> & new_tokens) const
```

Комментарий исходника

```
If 'value_store' is already initialized, or new_tokens
has more than one elements, throws. Otherwise, assigns
the first string from 'new_tokens' to 'value_store', without
any modifications.
```

<a id="sym-1731921"></a>

## boost::program_options::untyped_value::apply_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 151 · function

```
bool boost::program_options::untyped_value::apply_default(boost::any &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 151–151

```
151 Возвращает false
```

<a id="sym-1731922"></a>

## boost::program_options::untyped_value::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 154 · function

```
void boost::program_options::untyped_value::notify(const boost::any &) const
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-1731923"></a>

## boost::program_options::typed_value_base::value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 171 · prototype

```
const std::type_info & boost::program_options::typed_value_base::value_type() const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1731924"></a>

## boost::program_options::typed_value_base::~typed_value_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 174 · function

```
boost::program_options::typed_value_base::~typed_value_base()
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-1731925"></a>

## boost::program_options::typed_value::typed_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 189 · function

```
boost::program_options::typed_value::typed_value(T * store_to)
```

AST · строки 189–193

```
190 Инициализирует — : m_store_to(store_to), m_composing(false), m_implicit(false), m_multitoken(false), m_zero_tokens(false), m_required(false)
193 Пустое тело функции.
```

<a id="sym-1731926"></a>

## boost::program_options::typed_value::default_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 199 · function

```
typed_value * boost::program_options::typed_value::default_value(const T & v)
```

AST · строки 199–204

```
201 Записывает в m_default_value значение boost::any(v)
202 Записывает в m_default_value_as_text значение boost::lexical_cast<std::string>(v)
203 Возвращает this
```

<a id="sym-1731927"></a>

## boost::program_options::typed_value::default_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 212 · function

```
typed_value * boost::program_options::typed_value::default_value(const T & v,const std::string & textual)
```

AST · строки 212–217

```
214 Записывает в m_default_value значение boost::any(v)
215 Записывает в m_default_value_as_text значение textual
216 Возвращает this
```

<a id="sym-1731928"></a>

## boost::program_options::typed_value::implicit_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 223 · function

```
typed_value * boost::program_options::typed_value::implicit_value(const T & v)
```

AST · строки 223–229

```
225 Записывает в m_implicit_value значение boost::any(v)
226 Записывает в m_implicit_value_as_text значение boost::lexical_cast<std::string>(v)
228 Возвращает this
```

<a id="sym-1731929"></a>

## boost::program_options::typed_value::value_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 232 · function

```
typed_value * boost::program_options::typed_value::value_name(const std::string & name)
```

AST · строки 232–236

```
234 Записывает в m_value_name значение name
235 Возвращает this
```

<a id="sym-1731930"></a>

## boost::program_options::typed_value::implicit_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 248 · function

```
typed_value * boost::program_options::typed_value::implicit_value(const T & v,const std::string & textual)
```

AST · строки 248–253

```
250 Записывает в m_implicit_value значение boost::any(v)
251 Записывает в m_implicit_value_as_text значение textual
252 Возвращает this
```

<a id="sym-1731931"></a>

## boost::program_options::typed_value::notifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 257 · function

```
typed_value * boost::program_options::typed_value::notifier(function1<void,const T &> f)
```

AST · строки 257–261

```
259 Записывает в m_notifier значение f
260 Возвращает this
```

<a id="sym-1731932"></a>

## boost::program_options::typed_value::composing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 266 · function

```
typed_value * boost::program_options::typed_value::composing()
```

AST · строки 266–270

```
268 Записывает в m_composing значение true
269 Возвращает this
```

<a id="sym-1731933"></a>

## boost::program_options::typed_value::multitoken

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 274 · function

```
typed_value * boost::program_options::typed_value::multitoken()
```

AST · строки 274–278

```
276 Записывает в m_multitoken значение true
277 Возвращает this
```

<a id="sym-1731934"></a>

## boost::program_options::typed_value::zero_tokens

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 287 · function

```
typed_value * boost::program_options::typed_value::zero_tokens()
```

AST · строки 287–291

```
289 Записывает в m_zero_tokens значение true
290 Возвращает this
```

<a id="sym-1731935"></a>

## boost::program_options::typed_value::required

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 294 · function

```
typed_value * boost::program_options::typed_value::required()
```

AST · строки 294–298

```
296 Записывает в m_required значение true
297 Возвращает this
```

<a id="sym-1731936"></a>

## boost::program_options::typed_value::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 302 · prototype

```
std::string boost::program_options::typed_value::name() const
```

[Разбор связанной реализации](symbols-1732.md#sym-1731778)

<a id="sym-1731937"></a>

## boost::program_options::typed_value::is_composing

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 304 · function

```
bool boost::program_options::typed_value::is_composing() const
```

AST · строки 304–304

```
304 Возвращает m_composing
```

<a id="sym-1731938"></a>

## boost::program_options::typed_value::min_tokens

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 306 · function

```
unsigned boost::program_options::typed_value::min_tokens() const
```

AST · строки 306–313

```
308 Если (m_zero_tokens || !m_implicit_value.empty())
309   Возвращает 0
310 Иначе
311   Возвращает 1
```

<a id="sym-1731939"></a>

## boost::program_options::typed_value::max_tokens

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 315 · function

```
unsigned boost::program_options::typed_value::max_tokens() const
```

AST с фрагментами · строки 315–323

```
316 Если (m_multitoken)
317   Возвращает std::numeric_limits<unsigned>::max BOOST_PREVENT_MACRO_SUBSTITUTION()
318 Иначе
318   Если (m_zero_tokens)
319     Возвращает 0
320   Иначе
321     Возвращает 1
```

<a id="sym-1731940"></a>

## boost::program_options::typed_value::is_required

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 325 · function

```
bool boost::program_options::typed_value::is_required() const
```

AST · строки 325–325

```
325 Возвращает m_required
```

<a id="sym-1731941"></a>

## boost::program_options::typed_value::xparse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 329 · prototype

```
void boost::program_options::typed_value::xparse(boost::any & value_store,const std::vector<std::basic_string<charT>> & new_tokens) const
```

[Разбор связанной реализации](symbols-1732.md#sym-1731789)

Комментарий исходника

```
Creates an instance of the 'validator' class and calls
its operator() to perform the actual conversion.
```

<a id="sym-1731942"></a>

## boost::program_options::typed_value::apply_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 337 · function

```
bool boost::program_options::typed_value::apply_default(boost::any & value_store) const
```

AST · строки 337–345

```
339 Если (m_default_value.empty())
340   Возвращает false
341 Иначе
342   Записывает в value_store значение m_default_value
343   Возвращает true
```

<a id="sym-1731943"></a>

## boost::program_options::typed_value::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 350 · prototype

```
void boost::program_options::typed_value::notify(const boost::any & value_store) const
```

[Разбор связанной реализации](symbols-1732.md#sym-1731779)

Комментарий исходника

```
If an address of variable to store value was specified
when creating *this, stores the value there. Otherwise,
does nothing.
```

<a id="sym-1731944"></a>

## boost::program_options::typed_value::value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 355 · function

```
const std::type_info & boost::program_options::typed_value::value_type() const
```

Возвращает результат typeid с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 355–358

```
357 Возвращает typeid(T)
```

<a id="sym-1731945"></a>

## boost::program_options::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 385 · prototype

```
typed_value<T> * boost::program_options::value()
```

[Разбор связанной реализации](symbols-1732.md#sym-1731790)

<a id="sym-1731946"></a>

## boost::program_options::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 391 · prototype

```
typed_value<T> * boost::program_options::value(T * v)
```

[Разбор связанной реализации](symbols-1732.md#sym-1731791)

<a id="sym-1731947"></a>

## boost::program_options::wvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 399 · prototype

```
typed_value<T,wchar_t> * boost::program_options::wvalue()
```

[Разбор связанной реализации](symbols-1732.md#sym-1731792)

<a id="sym-1731948"></a>

## boost::program_options::wvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 405 · prototype

```
typed_value<T,wchar_t> * boost::program_options::wvalue(T * v)
```

[Разбор связанной реализации](symbols-1732.md#sym-1731793)

<a id="sym-1731949"></a>

## boost::program_options::bool_switch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 412 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL typed_value<bool> * boost::program_options::bool_switch()
```

Реализация для этой записи пока не установлена.

<a id="sym-1731950"></a>

## boost::program_options::bool_switch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/value_semantic.hpp, строка 417 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL typed_value<bool> * boost::program_options::bool_switch(bool * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731951"></a>

## boost::program_options::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 39 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL void boost::program_options::store(const basic_parsed_options<char> & options,variables_map & m,bool utf8=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731952"></a>

## boost::program_options::store

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 48 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL void boost::program_options::store(const basic_parsed_options<wchar_t> & options,variables_map & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731953"></a>

## boost::program_options::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 53 · prototype

```
BOOST_PROGRAM_OPTIONS_DECL void boost::program_options::notify(variables_map & m)
```

Комментарий исходника

```
Runs all 'notify' function for options in 'm'.
```

<a id="sym-1731954"></a>

## boost::program_options::variable_value::variable_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 60 · function

```
boost::program_options::variable_value::variable_value()
```

AST · строки 60–60

```
60 Инициализирует — : m_defaulted(false)
60 Пустое тело функции.
```

<a id="sym-1731955"></a>

## boost::program_options::variable_value::variable_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 61 · function

```
boost::program_options::variable_value::variable_value(const boost::any & xv,bool xdefaulted)
```

AST · строки 61–63

```
62 Инициализирует — : v(xv), m_defaulted(xdefaulted)
63 Пустое тело функции.
```

<a id="sym-1731956"></a>

## boost::program_options::variable_value::as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 68 · function

```
const T & boost::program_options::variable_value::as() const
```

Границы Ctags · строки 68–70

```
69 Возвращает boost::any_cast<const T&>(v)
```

<a id="sym-1731957"></a>

## boost::program_options::variable_value::as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 73 · function

```
T & boost::program_options::variable_value::as()
```

Границы Ctags · строки 73–75

```
74 Возвращает boost::any_cast<T&>(v)
```

<a id="sym-1731958"></a>

## boost::program_options::variable_value::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 78 · prototype

```
bool boost::program_options::variable_value::empty() const
```

[Разбор связанной реализации](symbols-1732.md#sym-1731974)

Комментарий исходника

```
Returns true if no value is stored.
```

<a id="sym-1731959"></a>

## boost::program_options::variable_value::defaulted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 81 · prototype

```
bool boost::program_options::variable_value::defaulted() const
```

[Разбор связанной реализации](symbols-1732.md#sym-1731975)

Комментарий исходника

```
Returns true if the value was not explicitly
given, but has default value.
```

<a id="sym-1731960"></a>

## boost::program_options::variable_value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 83 · prototype

```
const boost::any & boost::program_options::variable_value::value() const
```

[Разбор связанной реализации](symbols-1732.md#sym-1731976)

Комментарий исходника

```
Returns the contained value.
```

<a id="sym-1731961"></a>

## boost::program_options::variable_value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 86 · prototype

```
boost::any & boost::program_options::variable_value::value()
```

[Разбор связанной реализации](symbols-1732.md#sym-1731977)

Комментарий исходника

```
Returns the contained value.
```

<a id="sym-1731962"></a>

## boost::program_options::abstract_variables_map::abstract_variables_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 108 · prototype

```
boost::program_options::abstract_variables_map::abstract_variables_map()
```

Вхождение вызова · строки 108–108

```
108 В теле другой функции вызывается abstract_variables_map(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1731963"></a>

## boost::program_options::abstract_variables_map::abstract_variables_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 109 · prototype

```
boost::program_options::abstract_variables_map::abstract_variables_map(const abstract_variables_map * next)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731964"></a>

## boost::program_options::abstract_variables_map::~abstract_variables_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 111 · function

```
boost::program_options::abstract_variables_map::~abstract_variables_map()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1731965"></a>

## boost::program_options::abstract_variables_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 127 · prototype

```
const variable_value & boost::program_options::abstract_variables_map::operator [](const std::string & name) const
```

Комментарий исходника

```
Obtains the value of variable 'name', from *this and
possibly from the chain of variable maps.

- if there's no value in *this.
- if there's next variable map, returns value from it
- otherwise, returns empty value

- if there's defaulted value
- if there's next variable map, which has a non-defaulted
value, return that
- otherwise, return value from *this

- if there's a non-defaulted value, returns it.
```

<a id="sym-1731966"></a>

## boost::program_options::abstract_variables_map::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 131 · prototype

```
void boost::program_options::abstract_variables_map::next(abstract_variables_map * next)
```

Комментарий исходника

```
Sets next variable map, which will be used to find
variables not found in *this.
```

<a id="sym-1731967"></a>

## boost::program_options::abstract_variables_map::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 136 · prototype

```
const variable_value & boost::program_options::abstract_variables_map::get(const std::string & name) const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1731968"></a>

## boost::program_options::variables_map::variables_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 150 · prototype

```
boost::program_options::variables_map::variables_map()
```

Реализация для этой записи пока не установлена.

<a id="sym-1731969"></a>

## boost::program_options::variables_map::variables_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 151 · prototype

```
boost::program_options::variables_map::variables_map(const abstract_variables_map * next)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731970"></a>

## boost::program_options::variables_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 154 · function

```
const variable_value & boost::program_options::variables_map::operator [](const std::string & name) const
```

Границы Ctags · строки 154–155

```
155 Возвращает abstract_variables_map::operator[](name)
```

<a id="sym-1731971"></a>

## boost::program_options::variables_map::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 158 · prototype

```
void boost::program_options::variables_map::clear()
```

Комментарий исходника

```
Override to clear some extra fields.
```

<a id="sym-1731972"></a>

## boost::program_options::variables_map::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 160 · prototype

```
void boost::program_options::variables_map::notify()
```

Реализация для этой записи пока не установлена.

<a id="sym-1731973"></a>

## boost::program_options::variables_map::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 165 · prototype

```
const variable_value & boost::program_options::variables_map::get(const std::string & name) const
```

Комментарий исходника

```
Implementation of abstract_variables_map::get
which does 'find' in *this.
```

<a id="sym-1731974"></a>

## boost::program_options::variable_value::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 189 · function

```
bool boost::program_options::variable_value::empty() const
```

Возвращает результат v.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает v.empty()
```

<a id="sym-1731975"></a>

## boost::program_options::variable_value::defaulted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 195 · function

```
bool boost::program_options::variable_value::defaulted() const
```

AST · строки 195–198

```
197 Возвращает m_defaulted
```

<a id="sym-1731976"></a>

## boost::program_options::variable_value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 202 · function

```
const boost::any & boost::program_options::variable_value::value() const
```

AST · строки 202–205

```
204 Возвращает v
```

<a id="sym-1731977"></a>

## boost::program_options::variable_value::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/program_options/variables_map.hpp, строка 209 · function

```
boost::any & boost::program_options::variable_value::value()
```

AST · строки 209–212

```
211 Возвращает v
```

<a id="sym-1731978"></a>

## boost::progress_timer::progress_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/progress.hpp, строка 45 · prototype

```
boost::progress_timer::progress_timer(progress_timer const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731979"></a>

## boost::progress_timer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/progress.hpp, строка 46 · prototype

```
progress_timer & boost::progress_timer::operator =(progress_timer const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731980"></a>

## boost::progress_timer::progress_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/progress.hpp, строка 49 · function

```
boost::progress_timer::progress_timer(std::ostream & os=std::cout)
```

AST · строки 49–51

```
51 Инициализирует — : timer(), m_os(os)
51 Пустое тело функции.
```

<a id="sym-1731981"></a>

## boost::progress_timer::~progress_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/progress.hpp, строка 52 · function

```
boost::progress_timer::~progress_timer()
```

AST · строки 52–71

```
58 Защищённый блок — try
61   Объявляет — std::istream::fmtflags old_flags = m_os.setf( std::istream::fixed, std::istream::floatfield );
63   Объявляет — std::streamsize old_prec = m_os.precision( 2 );
64   Операция — m_os << elapsed() << " s\n" // "s" is System International d'Unites std << std::endl
66   Вызывает m_os.flags( old_flags )
67   Вызывает m_os.precision( old_prec )
70   Обработчик исключения — catch (...)
```

<a id="sym-1731982"></a>

## boost::progress_display::progress_display

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/progress.hpp, строка 91 · prototype

```
boost::progress_display::progress_display(progress_display const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731983"></a>

## boost::progress_display::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/progress.hpp, строка 92 · prototype

```
progress_display & boost::progress_display::operator =(progress_display const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1731984"></a>

## boost::progress_display::progress_display

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/progress.hpp, строка 95 · function

```
boost::progress_display::progress_display(unsigned long expected_count_,std::ostream & os=std::cout,const std::string & s1="\n",const std::string & s2="",const std::string & s3="")
```

AST · строки 95–101

```
101 Инициализирует — : m_os(os), m_s1(s1), m_s2(s2), m_s3(s3)
101 Вызывает restart(expected_count_)
```

<a id="sym-1731985"></a>

## boost::progress_display::restart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/progress.hpp, строка 103 · function

```
void boost::progress_display::restart(unsigned long expected_count_)
```

AST · строки 103–115

```
107 Записывает в _count значение _next_tic_count = _tic = 0
108 Записывает в _expected_count значение expected_count_
110 Операция — m_os << m_s1 << "0%   10   20   30   40   50   60   70   80   90   100%\n" << m_s2 << "|----|----|----|----|----|----|----|----|----|----|" << std::endl // endl implies flush, which ensures display << m_s3
114 Если ( !_expected_count )
114   Записывает в _expected_count значение 1
```

<a id="sym-1731986"></a>

## boost::progress_display::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/progress.hpp, строка 117 · function

```
unsigned long boost::progress_display::operator +=(unsigned long increment)
```

AST · строки 117–124

```
122 Если ( (_count += increment) >= _next_tic_count )
122   Вызывает display_tic()
123 Возвращает _count
```

<a id="sym-1731987"></a>

## boost::progress_display::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/progress.hpp, строка 126 · function

```
unsigned long boost::progress_display::operator ++()
```

AST · строки 126–126

```
126 Возвращает operator+=( 1 )
```

<a id="sym-1731988"></a>

## boost::progress_display::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/progress.hpp, строка 127 · function

```
unsigned long boost::progress_display::count() const
```

AST · строки 127–127

```
127 Возвращает _count
```

<a id="sym-1731989"></a>

## boost::progress_display::expected_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/progress.hpp, строка 128 · function

```
unsigned long boost::progress_display::expected_count() const
```

AST · строки 128–128

```
128 Возвращает _expected_count
```

<a id="sym-1731990"></a>

## boost::progress_display::display_tic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/progress.hpp, строка 138 · function

```
void boost::progress_display::display_tic()
```

AST · строки 138–152

```
143 Объявляет — unsigned int tics_needed = static_cast<unsigned int>((static_cast<double>(_count) / static_cast<double>(_expected_count)) * 50.0);
145 Тело цикла — do
145   Операция — m_os << '*' << std::flush
145 Условие продолжения — ( ++_tic < tics_needed )
146 Записывает в _next_tic_count значение static_cast<unsigned long>((_tic/50.0) * static_cast<double>(_expected_count))
148 Если ( _count == _expected_count )
149   Если ( _tic < 51 )
149     Операция — m_os << '*'
150   Операция — m_os << std::endl
```

<a id="sym-1731991"></a>

## boost::compose_property_map::compose_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/compose_property_map.hpp, строка 32 · function

```
boost::compose_property_map::compose_property_map(const FPMap & f_p,const GPMap & g_p)
```

AST · строки 32–34

```
32 Инициализирует — : f(f_p), g(g_p)
34 Пустое тело функции.
```

<a id="sym-1731992"></a>

## boost::compose_property_map::compose_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/compose_property_map.hpp, строка 36 · function

```
boost::compose_property_map::compose_property_map()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1731993"></a>

## boost::compose_property_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/compose_property_map.hpp, строка 39 · function

```
reference boost::compose_property_map::operator [](const key_type & v) const
```

AST · строки 39–41

```
40 Возвращает f[get(g, v)]
```

<a id="sym-1731994"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/compose_property_map.hpp, строка 59 · function

```
boost::get(const compose_property_map & m,const key_type & k)
```

AST · строки 59–61

```
60 Возвращает get(m.f, get(m.g, k))
```

<a id="sym-1731995"></a>

## boost::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/compose_property_map.hpp, строка 64 · function

```
void boost::put(const compose_property_map & m,const key_type & k,const value_type & v)
```

AST · строки 64–66

```
65 Вызывает put(m.f, get(m.g, k), v)
```

<a id="sym-1731996"></a>

## boost::make_compose_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/compose_property_map.hpp, строка 75 · function

```
compose_property_map<FPMap,GPMap> boost::make_compose_property_map(const FPMap & f,const GPMap & g)
```

AST · строки 75–77

```
76 Возвращает compose_property_map<FPMap, GPMap>(f, g)
```

<a id="sym-1731997"></a>

## boost::detail::read_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 46 · function

```
Value boost::detail::read_value(const std::string & value)
```

AST · строки 46–47

```
47 Возвращает boost::lexical_cast<Value>(value)
```

<a id="sym-1731998"></a>

## boost::detail::read_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 50 · function

```
std::string boost::detail::read_value(const std::string & value)
```

AST · строки 50–51

```
51 Возвращает value
```

<a id="sym-1731999"></a>

## boost::dynamic_property_map::~dynamic_property_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 61 · function

```
boost::dynamic_property_map::~dynamic_property_map()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1732000"></a>

## boost::dynamic_property_map::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/property_map/dynamic_property_map.hpp, строка 63 · prototype

```
boost::any boost::dynamic_property_map::get(const any & key)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

