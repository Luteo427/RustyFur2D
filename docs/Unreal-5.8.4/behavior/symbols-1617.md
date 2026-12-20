# Записи 1616001–1617000

[По модулям](README.md) · [Предыдущий том](symbols-1616.md) · [Следующий том](symbols-1618.md)

<a id="sym-1616001"></a>

## boost::asio::detail::win_thread::~win_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_thread.hpp, строка 78 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::win_thread::~win_thread()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1616002"></a>

## boost::asio::detail::win_thread::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_thread.hpp, строка 81 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_thread::join()
```

Комментарий исходника

```
Wait for the thread to exit.
```

<a id="sym-1616003"></a>

## boost::asio::detail::win_thread::hardware_concurrency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_thread.hpp, строка 84 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::win_thread::hardware_concurrency()
```

Комментарий исходника

```
Get number of CPUs.
```

<a id="sym-1616004"></a>

## boost::asio::detail::win_thread::func_base::~func_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_thread.hpp, строка 98 · function

```
boost::asio::detail::win_thread::func_base::~func_base()
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-1616005"></a>

## boost::asio::detail::win_thread::func_base::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_thread.hpp, строка 99 · prototype

```
void boost::asio::detail::win_thread::func_base::run()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616006"></a>

## boost::asio::detail::win_thread::auto_func_base_ptr::~auto_func_base_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_thread.hpp, строка 107 · function

```
boost::asio::detail::win_thread::auto_func_base_ptr::~auto_func_base_ptr()
```

AST · строки 107–107

```
107 Операция — delete ptr
```

<a id="sym-1616007"></a>

## boost::asio::detail::win_thread::func::func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_thread.hpp, строка 115 · function

```
boost::asio::detail::win_thread::func::func(Function f)
```

AST · строки 115–118

```
116 Инициализирует — : f_(f)
117 Пустое тело функции.
```

<a id="sym-1616008"></a>

## boost::asio::detail::win_thread::func::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_thread.hpp, строка 120 · function

```
void boost::asio::detail::win_thread::func::run()
```

Передаёт управление f_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает f_()
```

<a id="sym-1616009"></a>

## boost::asio::detail::win_thread::start_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_thread.hpp, строка 129 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_thread::start_thread(func_base * arg,unsigned int stack_size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 74](symbols-1616.md#sym-1616000)

<a id="sym-1616010"></a>

## boost::asio::detail::win_tss_ptr_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_tss_ptr.hpp, строка 32 · prototype

```
BOOST_ASIO_DECL DWORD boost::asio::detail::win_tss_ptr_create()
```

Комментарий исходника

```
Helper function to create thread-specific storage.
```

<a id="sym-1616011"></a>

## boost::asio::detail::win_tss_ptr::win_tss_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_tss_ptr.hpp, строка 40 · function

```
boost::asio::detail::win_tss_ptr::win_tss_ptr()
```

AST · строки 40–43

```
41 Инициализирует — : tss_key_(win_tss_ptr_create())
42 Пустое тело функции.
```

<a id="sym-1616012"></a>

## boost::asio::detail::win_tss_ptr::~win_tss_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_tss_ptr.hpp, строка 46 · function

```
boost::asio::detail::win_tss_ptr::~win_tss_ptr()
```

AST · строки 46–49

```
48 Вызывает ::TlsFree(tss_key_)
```

<a id="sym-1616013"></a>

## boost::asio::detail::win_tss_ptr::operator T*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_tss_ptr.hpp, строка 52 · function

```
boost::asio::detail::win_tss_ptr::operator T*() const
```

Границы Ctags · строки 52–55

```
54 Возвращает static_cast<T*>(::TlsGetValue(tss_key_))
```

<a id="sym-1616014"></a>

## boost::asio::detail::win_tss_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_tss_ptr.hpp, строка 58 · function

```
void boost::asio::detail::win_tss_ptr::operator =(T * value)
```

AST · строки 58–61

```
60 Вызывает ::TlsSetValue(tss_key_, value)
```

<a id="sym-1616015"></a>

## boost::asio::detail::winapp_thread_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winapp_thread.hpp, строка 34 · prototype

```
DWORD WINAPI boost::asio::detail::winapp_thread_function(LPVOID arg)
```

[Разбор связанной реализации](symbols-1617.md#sym-1616024)

<a id="sym-1616016"></a>

## boost::asio::detail::winapp_thread::winapp_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winapp_thread.hpp, строка 42 · function

```
boost::asio::detail::winapp_thread::winapp_thread(Function f,unsigned int=0)
```

AST · строки 42–56

```
44 Объявляет — scoped_ptr<func_base> arg(new func<Function>(f));
45 Объявляет — DWORD thread_id = 0;
46 Записывает в thread_ значение ::CreateThread(0, 0, winapp_thread_function, arg.get(), 0, &thread_id)
48 Если (!thread_)
50   Объявляет — DWORD last_error = ::GetLastError();
51   Объявляет — boost::system::error_code ec(last_error, boost::asio::error::get_system_category());
53   Вызывает boost::asio::detail::throw_error(ec, "thread")
55 Вызывает arg.release()
```

<a id="sym-1616017"></a>

## boost::asio::detail::winapp_thread::~winapp_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winapp_thread.hpp, строка 59 · function

```
boost::asio::detail::winapp_thread::~winapp_thread()
```

AST · строки 59–62

```
61 Вызывает ::CloseHandle(thread_)
```

<a id="sym-1616018"></a>

## boost::asio::detail::winapp_thread::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winapp_thread.hpp, строка 65 · function

```
void boost::asio::detail::winapp_thread::join()
```

AST · строки 65–68

```
67 Вызывает ::WaitForSingleObjectEx(thread_, INFINITE, false)
```

<a id="sym-1616019"></a>

## boost::asio::detail::winapp_thread::hardware_concurrency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winapp_thread.hpp, строка 71 · function

```
std::size_t boost::asio::detail::winapp_thread::hardware_concurrency()
```

AST · строки 71–76

```
73 Объявляет — SYSTEM_INFO system_info;
74 Вызывает ::GetNativeSystemInfo(&system_info)
75 Возвращает system_info.dwNumberOfProcessors
```

<a id="sym-1616020"></a>

## boost::asio::detail::winapp_thread::func_base::~func_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winapp_thread.hpp, строка 84 · function

```
boost::asio::detail::winapp_thread::func_base::~func_base()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1616021"></a>

## boost::asio::detail::winapp_thread::func_base::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winapp_thread.hpp, строка 85 · prototype

```
void boost::asio::detail::winapp_thread::func_base::run()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616022"></a>

## boost::asio::detail::winapp_thread::func::func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winapp_thread.hpp, строка 93 · function

```
boost::asio::detail::winapp_thread::func::func(Function f)
```

AST · строки 93–96

```
94 Инициализирует — : f_(f)
95 Пустое тело функции.
```

<a id="sym-1616023"></a>

## boost::asio::detail::winapp_thread::func::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winapp_thread.hpp, строка 98 · function

```
void boost::asio::detail::winapp_thread::func::run()
```

Передаёт управление f_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает f_()
```

<a id="sym-1616024"></a>

## boost::asio::detail::winapp_thread_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winapp_thread.hpp, строка 110 · function

```
DWORD WINAPI boost::asio::detail::winapp_thread_function(LPVOID arg)
```

AST · строки 110–116

```
112 Объявляет — scoped_ptr<winapp_thread::func_base> func( static_cast<winapp_thread::func_base*>(arg));
114 Вызывает func->run()
115 Возвращает 0
```

<a id="sym-1616025"></a>

## boost::asio::detail::wince_thread_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wince_thread.hpp, строка 34 · prototype

```
DWORD WINAPI boost::asio::detail::wince_thread_function(LPVOID arg)
```

[Разбор связанной реализации](symbols-1617.md#sym-1616034)

<a id="sym-1616026"></a>

## boost::asio::detail::wince_thread::wince_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wince_thread.hpp, строка 42 · function

```
boost::asio::detail::wince_thread::wince_thread(Function f,unsigned int=0)
```

AST · строки 42–56

```
44 Объявляет — scoped_ptr<func_base> arg(new func<Function>(f));
45 Объявляет — DWORD thread_id = 0;
46 Записывает в thread_ значение ::CreateThread(0, 0, wince_thread_function, arg.get(), 0, &thread_id)
48 Если (!thread_)
50   Объявляет — DWORD last_error = ::GetLastError();
51   Объявляет — boost::system::error_code ec(last_error, boost::asio::error::get_system_category());
53   Вызывает boost::asio::detail::throw_error(ec, "thread")
55 Вызывает arg.release()
```

<a id="sym-1616027"></a>

## boost::asio::detail::wince_thread::~wince_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wince_thread.hpp, строка 59 · function

```
boost::asio::detail::wince_thread::~wince_thread()
```

AST · строки 59–62

```
61 Вызывает ::CloseHandle(thread_)
```

<a id="sym-1616028"></a>

## boost::asio::detail::wince_thread::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wince_thread.hpp, строка 65 · function

```
void boost::asio::detail::wince_thread::join()
```

AST · строки 65–68

```
67 Вызывает ::WaitForSingleObject(thread_, INFINITE)
```

<a id="sym-1616029"></a>

## boost::asio::detail::wince_thread::hardware_concurrency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wince_thread.hpp, строка 71 · function

```
std::size_t boost::asio::detail::wince_thread::hardware_concurrency()
```

AST · строки 71–76

```
73 Объявляет — SYSTEM_INFO system_info;
74 Вызывает ::GetSystemInfo(&system_info)
75 Возвращает system_info.dwNumberOfProcessors
```

<a id="sym-1616030"></a>

## boost::asio::detail::wince_thread::func_base::~func_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wince_thread.hpp, строка 84 · function

```
boost::asio::detail::wince_thread::func_base::~func_base()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1616031"></a>

## boost::asio::detail::wince_thread::func_base::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wince_thread.hpp, строка 85 · prototype

```
void boost::asio::detail::wince_thread::func_base::run()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616032"></a>

## boost::asio::detail::wince_thread::func::func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wince_thread.hpp, строка 93 · function

```
boost::asio::detail::wince_thread::func::func(Function f)
```

AST · строки 93–96

```
94 Инициализирует — : f_(f)
95 Пустое тело функции.
```

<a id="sym-1616033"></a>

## boost::asio::detail::wince_thread::func::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wince_thread.hpp, строка 98 · function

```
void boost::asio::detail::wince_thread::func::run()
```

Передаёт управление f_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает f_()
```

<a id="sym-1616034"></a>

## boost::asio::detail::wince_thread_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wince_thread.hpp, строка 110 · function

```
DWORD WINAPI boost::asio::detail::wince_thread_function(LPVOID arg)
```

AST · строки 110–116

```
112 Объявляет — scoped_ptr<wince_thread::func_base> func( static_cast<wince_thread::func_base*>(arg));
114 Вызывает func->run()
115 Возвращает 0
```

<a id="sym-1616035"></a>

## boost::asio::detail::winrt_async_manager::winrt_async_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_async_manager.hpp, строка 45 · function

```
boost::asio::detail::winrt_async_manager::winrt_async_manager(execution_context & context)
```

AST · строки 45–50

```
46 Инициализирует — : execution_context_service_base<winrt_async_manager>(context), scheduler_(use_service<scheduler_impl>(context)), outstanding_ops_(1)
49 Пустое тело функции.
```

<a id="sym-1616036"></a>

## boost::asio::detail::winrt_async_manager::~winrt_async_manager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_async_manager.hpp, строка 53 · function

```
boost::asio::detail::winrt_async_manager::~winrt_async_manager()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1616037"></a>

## boost::asio::detail::winrt_async_manager::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_async_manager.hpp, строка 58 · function

```
void boost::asio::detail::winrt_async_manager::shutdown()
```

AST · строки 58–66

```
60 Если (--outstanding_ops_ > 0)
63   Объявляет — std::future<void> f = promise_.get_future();
64   Вызывает f.wait()
```

<a id="sym-1616038"></a>

## boost::asio::detail::winrt_async_manager::__anon211bf9880102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_async_manager.hpp, строка 79 · function

```
boost::asio::detail::winrt_async_manager::__anon211bf9880102(IAsyncAction^ action, AsyncStatus status)
```

Лямбда AST · строки 79–94

```
78 Захват лямбды — [promise]
80 Выбор ветви — switch (status)
82   Ветка AsyncStatus::Canceled
83     Вызывает promise->set_value(boost::asio::error::operation_aborted)
84     Выходит из ближайшего цикла или switch — break;
85   Ветка AsyncStatus::Error
86   Ветка AsyncStatus::Completed
87   Ветка default
88     Объявляет — boost::system::error_code ec( action->ErrorCode.Value, boost::system::system_category());
91     Вызывает promise->set_value(ec)
92     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1616039"></a>

## boost::asio::detail::winrt_async_manager::__anon211bf9880202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_async_manager.hpp, строка 111 · function

```
boost::asio::detail::winrt_async_manager::__anon211bf9880202(IAsyncOperation<TResult>^ operation, AsyncStatus status)
```

Лямбда AST · строки 111–126

```
110 Захват лямбды — [promise]
112 Выбор ветви — switch (status)
114   Ветка AsyncStatus::Canceled
115     Вызывает promise->set_value(boost::asio::error::operation_aborted)
116     Выходит из ближайшего цикла или switch — break;
117   Ветка AsyncStatus::Error
118   Ветка AsyncStatus::Completed
119   Ветка default
120     Объявляет — boost::system::error_code ec( operation->ErrorCode.Value, boost::system::system_category());
123     Вызывает promise->set_value(ec)
124     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1616040"></a>

## boost::asio::detail::winrt_async_manager::__anon211bf9880302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_async_manager.hpp, строка 148 · function

```
boost::asio::detail::winrt_async_manager::__anon211bf9880302(IAsyncOperationWithProgress<TResult, TProgress>^ operation, AsyncStatus status)
```

Лямбда AST · строки 148–165

```
146 Захват лямбды — [promise]
149 Выбор ветви — switch (status)
151   Ветка AsyncStatus::Canceled
152     Вызывает promise->set_value(boost::asio::error::operation_aborted)
153     Выходит из ближайшего цикла или switch — break;
154   Ветка AsyncStatus::Started
155     Выходит из ближайшего цикла или switch — break;
156   Ветка AsyncStatus::Error
157   Ветка AsyncStatus::Completed
158   Ветка default
159     Объявляет — boost::system::error_code ec( operation->ErrorCode.Value, boost::system::system_category());
162     Вызывает promise->set_value(ec)
163     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1616041"></a>

## boost::asio::detail::winrt_async_manager::__anon211bf9880402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_async_manager.hpp, строка 179 · function

```
boost::asio::detail::winrt_async_manager::__anon211bf9880402(IAsyncAction^ action, AsyncStatus status)
```

Лямбда AST · строки 179–198

```
178 Захват лямбды — [this, handler]
180 Выбор ветви — switch (status)
182   Ветка AsyncStatus::Canceled
183     Записывает в handler->ec_ значение boost::asio::error::operation_aborted
184     Выходит из ближайшего цикла или switch — break;
185   Ветка AsyncStatus::Started
186     Завершает вызов без значения
187   Ветка AsyncStatus::Completed
188   Ветка AsyncStatus::Error
189   Ветка default
190     Записывает в handler->ec_ значение boost::system::error_code( action->ErrorCode.Value, boost::system::system_category())
193     Выходит из ближайшего цикла или switch — break;
195 Вызывает scheduler_.post_deferred_completion(handler)
196 Если (--outstanding_ops_ == 0)
197   Вызывает promise_.set_value()
```

<a id="sym-1616042"></a>

## boost::asio::detail::winrt_async_manager::work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_async_manager.hpp, строка 200 · prototype

```
scheduler_. boost::asio::detail::winrt_async_manager::work_started()
```

Реализация для этой записи пока не установлена.

<a id="sym-1616043"></a>

## boost::asio::detail::winrt_async_manager::__anon211bf9880502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_async_manager.hpp, строка 214 · function

```
boost::asio::detail::winrt_async_manager::__anon211bf9880502(IAsyncOperation<TResult>^ operation, AsyncStatus status)
```

Лямбда AST · строки 214–235

```
213 Захват лямбды — [this, handler]
215 Выбор ветви — switch (status)
217   Ветка AsyncStatus::Canceled
218     Записывает в handler->ec_ значение boost::asio::error::operation_aborted
219     Выходит из ближайшего цикла или switch — break;
220   Ветка AsyncStatus::Started
221     Завершает вызов без значения
222   Ветка AsyncStatus::Completed
223     Записывает в handler->result_ значение operation->GetResults()
225   Ветка AsyncStatus::Error
226   Ветка default
227     Записывает в handler->ec_ значение boost::system::error_code( operation->ErrorCode.Value, boost::system::system_category())
230     Выходит из ближайшего цикла или switch — break;
232 Вызывает scheduler_.post_deferred_completion(handler)
233 Если (--outstanding_ops_ == 0)
234   Вызывает promise_.set_value()
```

<a id="sym-1616044"></a>

## boost::asio::detail::winrt_async_manager::work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_async_manager.hpp, строка 237 · prototype

```
scheduler_. boost::asio::detail::winrt_async_manager::work_started()
```

Реализация для этой записи пока не установлена.

<a id="sym-1616045"></a>

## boost::asio::detail::winrt_async_manager::__anon211bf9880602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_async_manager.hpp, строка 255 · function

```
boost::asio::detail::winrt_async_manager::__anon211bf9880602(IAsyncOperationWithProgress< TResult, TProgress>^ operation, AsyncStatus status)
```

Лямбда AST · строки 255–276

```
253 Захват лямбды — [this, handler]
256 Выбор ветви — switch (status)
258   Ветка AsyncStatus::Canceled
259     Записывает в handler->ec_ значение boost::asio::error::operation_aborted
260     Выходит из ближайшего цикла или switch — break;
261   Ветка AsyncStatus::Started
262     Завершает вызов без значения
263   Ветка AsyncStatus::Completed
264     Записывает в handler->result_ значение operation->GetResults()
266   Ветка AsyncStatus::Error
267   Ветка default
268     Записывает в handler->ec_ значение boost::system::error_code( operation->ErrorCode.Value, boost::system::system_category())
271     Выходит из ближайшего цикла или switch — break;
273 Вызывает scheduler_.post_deferred_completion(handler)
274 Если (--outstanding_ops_ == 0)
275   Вызывает promise_.set_value()
```

<a id="sym-1616046"></a>

## boost::asio::detail::winrt_async_manager::work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_async_manager.hpp, строка 278 · prototype

```
scheduler_. boost::asio::detail::winrt_async_manager::work_started()
```

Реализация для этой записи пока не установлена.

<a id="sym-1616047"></a>

## boost::asio::detail::winrt_async_op::winrt_async_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_async_op.hpp, строка 39 · function

```
boost::asio::detail::winrt_async_op::winrt_async_op(func_type complete_func)
```

AST · строки 39–43

```
40 Инициализирует — : operation(complete_func), result_()
42 Пустое тело функции.
```

<a id="sym-1616048"></a>

## boost::asio::detail::winrt_async_op::winrt_async_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_async_op.hpp, строка 55 · function

```
boost::asio::detail::winrt_async_op::winrt_async_op(func_type complete_func)
```

AST · строки 55–58

```
56 Инициализирует — : operation(complete_func)
57 Пустое тело функции.
```

<a id="sym-1616049"></a>

## boost::asio::detail::winrt_resolve_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_resolve_op.hpp, строка 44 · prototype

```
boost::asio::detail::winrt_resolve_op::BOOST_ASIO_DEFINE_HANDLER_PTR(winrt_resolve_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1616050"></a>

## boost::asio::detail::winrt_resolve_op::winrt_resolve_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_resolve_op.hpp, строка 50 · function

```
boost::asio::detail::winrt_resolve_op::winrt_resolve_op(const query_type & query,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 50–60

```
52 Инициализирует — : winrt_async_op< Windows::Foundation::Collections::IVectorView< Windows::Networking::EndpointPair^>^>( &winrt_resolve_op::do_complete), query_(query), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
59 Пустое тело функции.
```

<a id="sym-1616051"></a>

## boost::asio::detail::winrt_resolve_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_resolve_op.hpp, строка 62 · function

```
void boost::asio::detail::winrt_resolve_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST с фрагментами · строки 62–111

```
66 Вызывает BOOST_ASIO_ASSUME(base != 0)
67 Объявляет — winrt_resolve_op* o(static_cast<winrt_resolve_op*>(base));
68 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
70 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
73 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
77 Объявляет — results_type results = results_type();
78 Если (!o->ec_)
80   Защищённый блок — try
82     Записывает в results значение results_type::create(o->result_, o->query_.hints(), o->query_.host_name(), o->query_.service_name())
85     Обработчик исключения — catch (Platform::Exception^ e)
87       Записывает в o->ec_ значение boost::system::error_code(e->HResult, boost::system::system_category())
98 Объявляет — detail::binder2<Handler, boost::system::error_code, results_type> handler(o->handler_, o->ec_, results);
100 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
101 Вызывает p.reset()
104 Если (owner)
106   Объявляет — fenced_block b(fenced_block::half);
107   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, "..."))
108   Вызывает w.complete(handler, handler.handler_)
109   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1616052"></a>

## boost::asio::detail::winrt_resolver_service::winrt_resolver_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_resolver_service.hpp, строка 64 · function

```
boost::asio::detail::winrt_resolver_service::winrt_resolver_service(execution_context & context)
```

AST · строки 64–70

```
65 Инициализирует — : execution_context_service_base< winrt_resolver_service<Protocol>>(context), scheduler_(use_service<scheduler_impl>(context)), async_manager_(use_service<winrt_async_manager>(context))
69 Пустое тело функции.
```

<a id="sym-1616053"></a>

## boost::asio::detail::winrt_resolver_service::~winrt_resolver_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_resolver_service.hpp, строка 73 · function

```
boost::asio::detail::winrt_resolver_service::~winrt_resolver_service()
```

AST · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-1616054"></a>

## boost::asio::detail::winrt_resolver_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_resolver_service.hpp, строка 78 · function

```
void boost::asio::detail::winrt_resolver_service::shutdown()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1616055"></a>

## boost::asio::detail::winrt_resolver_service::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_resolver_service.hpp, строка 83 · function

```
void boost::asio::detail::winrt_resolver_service::notify_fork(execution_context::fork_event)
```

AST · строки 83–85

```
84 Пустое тело функции.
```

<a id="sym-1616056"></a>

## boost::asio::detail::winrt_resolver_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_resolver_service.hpp, строка 88 · function

```
void boost::asio::detail::winrt_resolver_service::construct(implementation_type &)
```

AST · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-1616057"></a>

## boost::asio::detail::winrt_resolver_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_resolver_service.hpp, строка 93 · function

```
void boost::asio::detail::winrt_resolver_service::move_construct(implementation_type &,implementation_type &)
```

AST · строки 93–96

```
95 Пустое тело функции.
```

<a id="sym-1616058"></a>

## boost::asio::detail::winrt_resolver_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_resolver_service.hpp, строка 99 · function

```
void boost::asio::detail::winrt_resolver_service::move_assign(implementation_type &,winrt_resolver_service &,implementation_type &)
```

AST · строки 99–102

```
101 Пустое тело функции.
```

<a id="sym-1616059"></a>

## boost::asio::detail::winrt_resolver_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_resolver_service.hpp, строка 105 · function

```
void boost::asio::detail::winrt_resolver_service::destroy(implementation_type &)
```

AST · строки 105–107

```
106 Пустое тело функции.
```

<a id="sym-1616060"></a>

## boost::asio::detail::winrt_resolver_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_resolver_service.hpp, строка 110 · function

```
void boost::asio::detail::winrt_resolver_service::cancel(implementation_type &)
```

AST · строки 110–112

```
111 Пустое тело функции.
```

<a id="sym-1616061"></a>

## boost::asio::detail::winrt_resolver_service::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_resolver_service.hpp, строка 115 · function

```
results_type boost::asio::detail::winrt_resolver_service::resolve(implementation_type &,const query_type & query,boost::system::error_code & ec)
```

AST с фрагментами · строки 115–139

```
118 Защищённый блок — try
120   Объявляет — using namespace Windows::Networking::Sockets;
121   Объявляет — auto endpoint_pairs = async_manager_.sync( DatagramSocket::GetEndpointPairsAsync( winrt_utils::host_name(query.host_name()), winrt_utils::string(query.service_name())), ec);
126   Если (ec)
127     Возвращает results_type()
129   Возвращает results_type::create( endpoint_pairs, query.hints(), query.host_name(), query.service_name())
133   Обработчик исключения — catch (Platform::Exception^ e)
135     Записывает в ec значение boost::system::error_code(e->HResult, boost::system::system_category())
137     Возвращает results_type()
```

<a id="sym-1616062"></a>

## boost::asio::detail::winrt_resolver_service::async_resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_resolver_service.hpp, строка 143 · function

```
void boost::asio::detail::winrt_resolver_service::async_resolve(implementation_type & impl,const query_type & query,Handler & handler,const IoExecutor & io_ex)
```

AST с фрагментами · строки 143–174

```
146 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
150 Операция — typedef winrt_resolve_op<Protocol, Handler, IoExecutor> op;
151 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
153 Записывает в p.p значение new (p.v) op(query, handler, io_ex)
155 Вызывает BOOST_ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "resolver", &impl, 0, "async_resolve"))
157 Операция — (void)impl
159 Защищённый блок — try
161   Объявляет — using namespace Windows::Networking::Sockets;
162   Вызывает async_manager_.async(DatagramSocket::GetEndpointPairsAsync( winrt_utils::host_name(query.host_name()), winrt_utils::string(query.service_name())), p.p)
165   Записывает в p.v значение p.p = 0
167   Обработчик исключения — catch (Platform::Exception^ e)
169     Записывает в p.p->ec_ значение boost::system::error_code( e->HResult, boost::system::system_category())
171     Вызывает scheduler_.post_immediate_completion(p.p, is_continuation)
172     Записывает в p.v значение p.p = 0
```

<a id="sym-1616063"></a>

## boost::asio::detail::winrt_resolver_service::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_resolver_service.hpp, строка 177 · function

```
results_type boost::asio::detail::winrt_resolver_service::resolve(implementation_type &,const endpoint_type &,boost::system::error_code & ec)
```

AST · строки 177–182

```
180 Записывает в ec значение boost::asio::error::operation_not_supported
181 Возвращает results_type()
```

<a id="sym-1616064"></a>

## boost::asio::detail::winrt_resolver_service::async_resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_resolver_service.hpp, строка 186 · function

```
void boost::asio::detail::winrt_resolver_service::async_resolve(implementation_type &,const endpoint_type &,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 186–192

```
189 Объявляет — boost::system::error_code ec = boost::asio::error::operation_not_supported;
190 Объявляет — const results_type results;
191 Вызывает boost::asio::post(io_ex, detail::bind_handler(handler, ec, results))
```

<a id="sym-1616065"></a>

## boost::asio::detail::winrt_socket_connect_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_socket_connect_op.hpp, строка 42 · prototype

```
boost::asio::detail::winrt_socket_connect_op::BOOST_ASIO_DEFINE_HANDLER_PTR(winrt_socket_connect_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1616066"></a>

## boost::asio::detail::winrt_socket_connect_op::winrt_socket_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_socket_connect_op.hpp, строка 44 · function

```
boost::asio::detail::winrt_socket_connect_op::winrt_socket_connect_op(Handler & handler,const IoExecutor & io_ex)
```

AST · строки 44–49

```
45 Инициализирует — : winrt_async_op<void>(&winrt_socket_connect_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
48 Пустое тело функции.
```

<a id="sym-1616067"></a>

## boost::asio::detail::winrt_socket_connect_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_socket_connect_op.hpp, строка 51 · function

```
void boost::asio::detail::winrt_socket_connect_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 51–85

```
55 Вызывает BOOST_ASIO_ASSUME(base != 0)
56 Объявляет — winrt_socket_connect_op* o(static_cast<winrt_socket_connect_op*>(base));
57 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
59 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
62 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
72 Объявляет — detail::binder1<Handler, boost::system::error_code> handler(o->handler_, o->ec_);
74 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
75 Вызывает p.reset()
78 Если (owner)
80   Объявляет — fenced_block b(fenced_block::half);
81   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
82   Вызывает w.complete(handler, handler.handler_)
83   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1616068"></a>

## boost::asio::detail::winrt_socket_recv_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_socket_recv_op.hpp, строка 42 · prototype

```
boost::asio::detail::winrt_socket_recv_op::BOOST_ASIO_DEFINE_HANDLER_PTR(winrt_socket_recv_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1616069"></a>

## boost::asio::detail::winrt_socket_recv_op::winrt_socket_recv_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_socket_recv_op.hpp, строка 44 · function

```
boost::asio::detail::winrt_socket_recv_op::winrt_socket_recv_op(const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 44–52

```
46 Инициализирует — : winrt_async_op<Windows::Storage::Streams::IBuffer^>( &winrt_socket_recv_op::do_complete), buffers_(buffers), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
51 Пустое тело функции.
```

<a id="sym-1616070"></a>

## boost::asio::detail::winrt_socket_recv_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_socket_recv_op.hpp, строка 54 · function

```
void boost::asio::detail::winrt_socket_recv_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 54–105

```
58 Вызывает BOOST_ASIO_ASSUME(base != 0)
59 Объявляет — winrt_socket_recv_op* o(static_cast<winrt_socket_recv_op*>(base));
60 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
62 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
65 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
69 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING)
71   Если (owner)
73     Вызывает buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::validate(o->buffers_)
78 Объявляет — std::size_t bytes_transferred = o->result_ ? o->result_->Length : 0;
79 Если (bytes_transferred == 0 && !o->ec_ && !buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::all_empty(o->buffers_))
83   Записывает в o->ec_ значение boost::asio::error::eof
92 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, bytes_transferred);
94 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
95 Вызывает p.reset()
98 Если (owner)
100   Объявляет — fenced_block b(fenced_block::half);
101   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
102   Вызывает w.complete(handler, handler.handler_)
103   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1616071"></a>

## boost::asio::detail::winrt_socket_send_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_socket_send_op.hpp, строка 42 · prototype

```
boost::asio::detail::winrt_socket_send_op::BOOST_ASIO_DEFINE_HANDLER_PTR(winrt_socket_send_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1616072"></a>

## boost::asio::detail::winrt_socket_send_op::winrt_socket_send_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_socket_send_op.hpp, строка 44 · function

```
boost::asio::detail::winrt_socket_send_op::winrt_socket_send_op(const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 44–51

```
46 Инициализирует — : winrt_async_op<unsigned int>(&winrt_socket_send_op::do_complete), buffers_(buffers), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
50 Пустое тело функции.
```

<a id="sym-1616073"></a>

## boost::asio::detail::winrt_socket_send_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_socket_send_op.hpp, строка 53 · function

```
void boost::asio::detail::winrt_socket_send_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 53–96

```
57 Вызывает BOOST_ASIO_ASSUME(base != 0)
58 Объявляет — winrt_socket_send_op* o(static_cast<winrt_socket_send_op*>(base));
59 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
61 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
64 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
68 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING)
70   Если (owner)
72     Вызывает buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence>::validate(o->buffers_)
83 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->result_);
85 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
86 Вызывает p.reset()
89 Если (owner)
91   Объявляет — fenced_block b(fenced_block::half);
92   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
93   Вызывает w.complete(handler, handler.handler_)
94   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1616074"></a>

## boost::asio::detail::winrt_ssocket_service::implementation_type::implementation_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service.hpp, строка 54 · function

```
boost::asio::detail::winrt_ssocket_service::implementation_type::implementation_type()
```

AST · строки 54–58

```
55 Инициализирует — : base_implementation_type(), protocol_(endpoint_type().protocol())
57 Пустое тело функции.
```

<a id="sym-1616075"></a>

## boost::asio::detail::winrt_ssocket_service::winrt_ssocket_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service.hpp, строка 65 · function

```
boost::asio::detail::winrt_ssocket_service::winrt_ssocket_service(execution_context & context)
```

AST · строки 65–69

```
66 Инициализирует — : execution_context_service_base<winrt_ssocket_service<Protocol>>(context), winrt_ssocket_service_base(context)
68 Пустое тело функции.
```

<a id="sym-1616076"></a>

## boost::asio::detail::winrt_ssocket_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service.hpp, строка 72 · function

```
void boost::asio::detail::winrt_ssocket_service::shutdown()
```

Передаёт управление this->base_shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает this->base_shutdown()
```

<a id="sym-1616077"></a>

## boost::asio::detail::winrt_ssocket_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service.hpp, строка 78 · function

```
void boost::asio::detail::winrt_ssocket_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

AST · строки 78–85

```
81 Вызывает this->base_move_construct(impl, other_impl)
83 Записывает в impl.protocol_ значение other_impl.protocol_
84 Записывает в other_impl.protocol_ значение endpoint_type().protocol()
```

<a id="sym-1616078"></a>

## boost::asio::detail::winrt_ssocket_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service.hpp, строка 88 · function

```
void boost::asio::detail::winrt_ssocket_service::move_assign(implementation_type & impl,winrt_ssocket_service & other_service,implementation_type & other_impl)
```

AST · строки 88–96

```
92 Вызывает this->base_move_assign(impl, other_service, other_impl)
94 Записывает в impl.protocol_ значение other_impl.protocol_
95 Записывает в other_impl.protocol_ значение endpoint_type().protocol()
```

<a id="sym-1616079"></a>

## boost::asio::detail::winrt_ssocket_service::converting_move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service.hpp, строка 100 · function

```
void boost::asio::detail::winrt_ssocket_service::converting_move_construct(implementation_type & impl,winrt_ssocket_service<Protocol1> &,typename winrt_ssocket_service<Protocol1>::implementation_type & other_impl)
```

AST с фрагментами · строки 100–109

```
105 Вызывает this->base_move_construct(impl, other_impl)
107 Записывает в impl.protocol_ значение protocol_type(other_impl.protocol_)
108 Обновляет other_impl.protocol_ операцией = typename с Protocol1::endpoint().protocol()
```

<a id="sym-1616080"></a>

## boost::asio::detail::winrt_ssocket_service::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service.hpp, строка 112 · function

```
boost::system::error_code boost::asio::detail::winrt_ssocket_service::open(implementation_type & impl,const protocol_type & protocol,boost::system::error_code & ec)
```

AST с фрагментами · строки 112–134

```
115 Если (is_open(impl))
117   Записывает в ec значение boost::asio::error::already_open
118   Возвращает ec
121 Защищённый блок — try
123   Обновляет impl.socket_ операцией = ref с new Windows::Networking::Sockets::StreamSocket
124   Записывает в impl.protocol_ значение protocol
125   Записывает в ec значение boost::system::error_code()
127   Обработчик исключения — catch (Platform::Exception^ e)
129     Записывает в ec значение boost::system::error_code(e->HResult, boost::system::system_category())
133 Возвращает ec
```

<a id="sym-1616081"></a>

## boost::asio::detail::winrt_ssocket_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service.hpp, строка 137 · function

```
boost::system::error_code boost::asio::detail::winrt_ssocket_service::assign(implementation_type & impl,const protocol_type & protocol,const native_handle_type & native_socket,boost::system::error_code & ec)
```

AST · строки 137–152

```
141 Если (is_open(impl))
143   Записывает в ec значение boost::asio::error::already_open
144   Возвращает ec
147 Записывает в impl.socket_ значение native_socket
148 Записывает в impl.protocol_ значение protocol
149 Записывает в ec значение boost::system::error_code()
151 Возвращает ec
```

<a id="sym-1616082"></a>

## boost::asio::detail::winrt_ssocket_service::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service.hpp, строка 155 · function

```
boost::system::error_code boost::asio::detail::winrt_ssocket_service::bind(implementation_type &,const endpoint_type &,boost::system::error_code & ec)
```

AST · строки 155–160

```
158 Записывает в ec значение boost::asio::error::operation_not_supported
159 Возвращает ec
```

<a id="sym-1616083"></a>

## boost::asio::detail::winrt_ssocket_service::local_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service.hpp, строка 163 · function

```
endpoint_type boost::asio::detail::winrt_ssocket_service::local_endpoint(const implementation_type & impl,boost::system::error_code & ec) const
```

AST · строки 163–170

```
166 Объявляет — endpoint_type endpoint;
167 Вызывает endpoint.resize(do_get_endpoint(impl, true, endpoint.data(), endpoint.size(), ec))
169 Возвращает endpoint
```

<a id="sym-1616084"></a>

## boost::asio::detail::winrt_ssocket_service::remote_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service.hpp, строка 173 · function

```
endpoint_type boost::asio::detail::winrt_ssocket_service::remote_endpoint(const implementation_type & impl,boost::system::error_code & ec) const
```

AST · строки 173–180

```
176 Объявляет — endpoint_type endpoint;
177 Вызывает endpoint.resize(do_get_endpoint(impl, false, endpoint.data(), endpoint.size(), ec))
179 Возвращает endpoint
```

<a id="sym-1616085"></a>

## boost::asio::detail::winrt_ssocket_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service.hpp, строка 183 · function

```
boost::system::error_code boost::asio::detail::winrt_ssocket_service::shutdown(implementation_type &,socket_base::shutdown_type,boost::system::error_code & ec)
```

AST · строки 183–188

```
186 Записывает в ec значение boost::asio::error::operation_not_supported
187 Возвращает ec
```

<a id="sym-1616086"></a>

## boost::asio::detail::winrt_ssocket_service::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service.hpp, строка 192 · function

```
boost::system::error_code boost::asio::detail::winrt_ssocket_service::set_option(implementation_type & impl,const Option & option,boost::system::error_code & ec)
```

AST · строки 192–198

```
195 Возвращает do_set_option(impl, option.level(impl.protocol_), option.name(impl.protocol_), option.data(impl.protocol_), option.size(impl.protocol_), ec)
```

<a id="sym-1616087"></a>

## boost::asio::detail::winrt_ssocket_service::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service.hpp, строка 202 · function

```
boost::system::error_code boost::asio::detail::winrt_ssocket_service::get_option(const implementation_type & impl,Option & option,boost::system::error_code & ec) const
```

AST · строки 202–212

```
205 Объявляет — std::size_t size = option.size(impl.protocol_);
206 Вызывает do_get_option(impl, option.level(impl.protocol_), option.name(impl.protocol_), option.data(impl.protocol_), &size, ec)
209 Если (!ec)
210   Вызывает option.resize(impl.protocol_, size)
211 Возвращает ec
```

<a id="sym-1616088"></a>

## boost::asio::detail::winrt_ssocket_service::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service.hpp, строка 215 · function

```
boost::system::error_code boost::asio::detail::winrt_ssocket_service::connect(implementation_type & impl,const endpoint_type & peer_endpoint,boost::system::error_code & ec)
```

AST · строки 215–219

```
218 Возвращает do_connect(impl, peer_endpoint.data(), ec)
```

<a id="sym-1616089"></a>

## boost::asio::detail::winrt_ssocket_service::async_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service.hpp, строка 223 · function

```
void boost::asio::detail::winrt_ssocket_service::async_connect(implementation_type & impl,const endpoint_type & peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 223–241

```
227 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
231 Операция — typedef winrt_socket_connect_op<Handler, IoExecutor> op;
232 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
234 Записывает в p.p значение new (p.v) op(handler, io_ex)
236 Вызывает BOOST_ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "socket", &impl, 0, "async_connect"))
239 Вызывает start_connect_op(impl, peer_endpoint.data(), p.p, is_continuation)
240 Записывает в p.v значение p.p = 0
```

<a id="sym-1616090"></a>

## boost::asio::detail::winrt_ssocket_service_base::base_implementation_type::base_implementation_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 55 · function

```
boost::asio::detail::winrt_ssocket_service_base::base_implementation_type::base_implementation_type()
```

AST · строки 55–60

```
56 Инициализирует — : socket_(nullptr), next_(0), prev_(0)
59 Пустое тело функции.
```

<a id="sym-1616091"></a>

## boost::asio::detail::winrt_ssocket_service_base::winrt_ssocket_service_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 71 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::winrt_ssocket_service_base::winrt_ssocket_service_base(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1616092"></a>

## boost::asio::detail::winrt_ssocket_service_base::base_shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 74 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winrt_ssocket_service_base::base_shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1616093"></a>

## boost::asio::detail::winrt_ssocket_service_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 77 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winrt_ssocket_service_base::construct(base_implementation_type &)
```

Комментарий исходника

```
Construct a new socket implementation.
```

<a id="sym-1616094"></a>

## boost::asio::detail::winrt_ssocket_service_base::base_move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 80 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winrt_ssocket_service_base::base_move_construct(base_implementation_type & impl,base_implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new socket implementation.
```

<a id="sym-1616095"></a>

## boost::asio::detail::winrt_ssocket_service_base::base_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 84 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winrt_ssocket_service_base::base_move_assign(base_implementation_type & impl,winrt_ssocket_service_base & other_service,base_implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another socket implementation.
```

<a id="sym-1616096"></a>

## boost::asio::detail::winrt_ssocket_service_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 89 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winrt_ssocket_service_base::destroy(base_implementation_type & impl)
```

Комментарий исходника

```
Destroy a socket implementation.
```

<a id="sym-1616097"></a>

## boost::asio::detail::winrt_ssocket_service_base::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 92 · function

```
bool boost::asio::detail::winrt_ssocket_service_base::is_open(const base_implementation_type & impl) const
```

Результат определяет оператор != для левого операнда impl.socket_ и правого операнда nullptr.

AST · строки 92–95

```
94 Возвращает impl.socket_ != nullptr
```

<a id="sym-1616098"></a>

## boost::asio::detail::winrt_ssocket_service_base::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 98 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::winrt_ssocket_service_base::close(base_implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Destroy a socket implementation.
```

<a id="sym-1616099"></a>

## boost::asio::detail::winrt_ssocket_service_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 102 · prototype

```
BOOST_ASIO_DECL native_handle_type boost::asio::detail::winrt_ssocket_service_base::release(base_implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Release ownership of the socket.
```

<a id="sym-1616100"></a>

## boost::asio::detail::winrt_ssocket_service_base::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 106 · function

```
native_handle_type boost::asio::detail::winrt_ssocket_service_base::native_handle(base_implementation_type & impl)
```

AST · строки 106–109

```
108 Возвращает impl.socket_
```

<a id="sym-1616101"></a>

## boost::asio::detail::winrt_ssocket_service_base::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 112 · function

```
boost::system::error_code boost::asio::detail::winrt_ssocket_service_base::cancel(base_implementation_type &,boost::system::error_code & ec)
```

AST · строки 112–117

```
115 Записывает в ec значение boost::asio::error::operation_not_supported
116 Возвращает ec
```

<a id="sym-1616102"></a>

## boost::asio::detail::winrt_ssocket_service_base::at_mark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 120 · function

```
bool boost::asio::detail::winrt_ssocket_service_base::at_mark(const base_implementation_type &,boost::system::error_code & ec) const
```

AST · строки 120–125

```
123 Записывает в ec значение boost::asio::error::operation_not_supported
124 Возвращает false
```

<a id="sym-1616103"></a>

## boost::asio::detail::winrt_ssocket_service_base::available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 128 · function

```
std::size_t boost::asio::detail::winrt_ssocket_service_base::available(const base_implementation_type &,boost::system::error_code & ec) const
```

AST · строки 128–133

```
131 Записывает в ec значение boost::asio::error::operation_not_supported
132 Возвращает 0
```

<a id="sym-1616104"></a>

## boost::asio::detail::winrt_ssocket_service_base::io_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 137 · function

```
boost::system::error_code boost::asio::detail::winrt_ssocket_service_base::io_control(base_implementation_type &,IO_Control_Command &,boost::system::error_code & ec)
```

AST · строки 137–142

```
140 Записывает в ec значение boost::asio::error::operation_not_supported
141 Возвращает ec
```

<a id="sym-1616105"></a>

## boost::asio::detail::winrt_ssocket_service_base::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 145 · function

```
bool boost::asio::detail::winrt_ssocket_service_base::non_blocking(const base_implementation_type &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 145–148

```
147 Возвращает false
```

<a id="sym-1616106"></a>

## boost::asio::detail::winrt_ssocket_service_base::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 151 · function

```
boost::system::error_code boost::asio::detail::winrt_ssocket_service_base::non_blocking(base_implementation_type &,bool,boost::system::error_code & ec)
```

AST · строки 151–156

```
154 Записывает в ec значение boost::asio::error::operation_not_supported
155 Возвращает ec
```

<a id="sym-1616107"></a>

## boost::asio::detail::winrt_ssocket_service_base::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 159 · function

```
bool boost::asio::detail::winrt_ssocket_service_base::native_non_blocking(const base_implementation_type &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 159–162

```
161 Возвращает false
```

<a id="sym-1616108"></a>

## boost::asio::detail::winrt_ssocket_service_base::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 165 · function

```
boost::system::error_code boost::asio::detail::winrt_ssocket_service_base::native_non_blocking(base_implementation_type &,bool,boost::system::error_code & ec)
```

AST · строки 165–170

```
168 Записывает в ec значение boost::asio::error::operation_not_supported
169 Возвращает ec
```

<a id="sym-1616109"></a>

## boost::asio::detail::winrt_ssocket_service_base::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 174 · function

```
std::size_t boost::asio::detail::winrt_ssocket_service_base::send(base_implementation_type & impl,const ConstBufferSequence & buffers,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST · строки 174–181

```
178 Возвращает do_send(impl, buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence>::first(buffers), flags, ec)
```

<a id="sym-1616110"></a>

## boost::asio::detail::winrt_ssocket_service_base::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 184 · function

```
std::size_t boost::asio::detail::winrt_ssocket_service_base::send(base_implementation_type &,const null_buffers &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 184–189

```
187 Записывает в ec значение boost::asio::error::operation_not_supported
188 Возвращает 0
```

<a id="sym-1616111"></a>

## boost::asio::detail::winrt_ssocket_service_base::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 194 · function

```
void boost::asio::detail::winrt_ssocket_service_base::async_send(base_implementation_type & impl,const ConstBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 194–215

```
198 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
202 Операция — typedef winrt_socket_send_op<ConstBufferSequence, Handler, IoExecutor> op;
203 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
205 Записывает в p.p значение new (p.v) op(buffers, handler, io_ex)
207 Вызывает BOOST_ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "socket", &impl, 0, "async_send"))
210 Вызывает start_send_op(impl, buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence>::first(buffers), flags, p.p, is_continuation)
214 Записывает в p.v значение p.p = 0
```

<a id="sym-1616112"></a>

## boost::asio::detail::winrt_ssocket_service_base::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 219 · function

```
void boost::asio::detail::winrt_ssocket_service_base::async_send(base_implementation_type &,const null_buffers &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 219–226

```
222 Объявляет — boost::system::error_code ec = boost::asio::error::operation_not_supported;
223 Объявляет — const std::size_t bytes_transferred = 0;
224 Вызывает boost::asio::post(io_ex, detail::bind_handler(handler, ec, bytes_transferred))
```

<a id="sym-1616113"></a>

## boost::asio::detail::winrt_ssocket_service_base::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 230 · function

```
std::size_t boost::asio::detail::winrt_ssocket_service_base::receive(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST · строки 230–237

```
234 Возвращает do_receive(impl, buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::first(buffers), flags, ec)
```

<a id="sym-1616114"></a>

## boost::asio::detail::winrt_ssocket_service_base::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 240 · function

```
std::size_t boost::asio::detail::winrt_ssocket_service_base::receive(base_implementation_type &,const null_buffers &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 240–245

```
243 Записывает в ec значение boost::asio::error::operation_not_supported
244 Возвращает 0
```

<a id="sym-1616115"></a>

## boost::asio::detail::winrt_ssocket_service_base::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 251 · function

```
void boost::asio::detail::winrt_ssocket_service_base::async_receive(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 251–272

```
255 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
259 Операция — typedef winrt_socket_recv_op<MutableBufferSequence, Handler, IoExecutor> op;
260 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
262 Записывает в p.p значение new (p.v) op(buffers, handler, io_ex)
264 Вызывает BOOST_ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "socket", &impl, 0, "async_receive"))
267 Вызывает start_receive_op(impl, buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::first(buffers), flags, p.p, is_continuation)
271 Записывает в p.v значение p.p = 0
```

<a id="sym-1616116"></a>

## boost::asio::detail::winrt_ssocket_service_base::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 276 · function

```
void boost::asio::detail::winrt_ssocket_service_base::async_receive(base_implementation_type &,const null_buffers &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 276–283

```
279 Объявляет — boost::system::error_code ec = boost::asio::error::operation_not_supported;
280 Объявляет — const std::size_t bytes_transferred = 0;
281 Вызывает boost::asio::post(io_ex, detail::bind_handler(handler, ec, bytes_transferred))
```

<a id="sym-1616117"></a>

## boost::asio::detail::winrt_ssocket_service_base::do_get_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 287 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::winrt_ssocket_service_base::do_get_endpoint(const base_implementation_type & impl,bool local,void * addr,std::size_t addr_len,boost::system::error_code & ec) const
```

Комментарий исходника

```
Helper function to obtain endpoints associated with the connection.
```

<a id="sym-1616118"></a>

## boost::asio::detail::winrt_ssocket_service_base::do_set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 292 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::winrt_ssocket_service_base::do_set_option(base_implementation_type & impl,int level,int optname,const void * optval,std::size_t optlen,boost::system::error_code & ec)
```

Комментарий исходника

```
Helper function to set a socket option.
```

<a id="sym-1616119"></a>

## boost::asio::detail::winrt_ssocket_service_base::do_get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 298 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winrt_ssocket_service_base::do_get_option(const base_implementation_type & impl,int level,int optname,void * optval,std::size_t * optlen,boost::system::error_code & ec) const
```

Комментарий исходника

```
Helper function to get a socket option.
```

<a id="sym-1616120"></a>

## boost::asio::detail::winrt_ssocket_service_base::do_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 304 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::winrt_ssocket_service_base::do_connect(base_implementation_type & impl,const void * addr,boost::system::error_code & ec)
```

Комментарий исходника

```
Helper function to perform a synchronous connect.
```

<a id="sym-1616121"></a>

## boost::asio::detail::winrt_ssocket_service_base::start_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 309 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winrt_ssocket_service_base::start_connect_op(base_implementation_type & impl,const void * addr,winrt_async_op<void> * op,bool is_continuation)
```

Комментарий исходника

```
Helper function to start an asynchronous connect.
```

<a id="sym-1616122"></a>

## boost::asio::detail::winrt_ssocket_service_base::do_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 314 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::winrt_ssocket_service_base::do_send(base_implementation_type & impl,const boost::asio::const_buffer & data,socket_base::message_flags flags,boost::system::error_code & ec)
```

Комментарий исходника

```
Helper function to perform a synchronous send.
```

<a id="sym-1616123"></a>

## boost::asio::detail::winrt_ssocket_service_base::start_send_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 319 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winrt_ssocket_service_base::start_send_op(base_implementation_type & impl,const boost::asio::const_buffer & data,socket_base::message_flags flags,winrt_async_op<unsigned int> * op,bool is_continuation)
```

Комментарий исходника

```
Helper function to start an asynchronous send.
```

<a id="sym-1616124"></a>

## boost::asio::detail::winrt_ssocket_service_base::do_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 324 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::winrt_ssocket_service_base::do_receive(base_implementation_type & impl,const boost::asio::mutable_buffer & data,socket_base::message_flags flags,boost::system::error_code & ec)
```

Комментарий исходника

```
Helper function to perform a synchronous receive.
```

<a id="sym-1616125"></a>

## boost::asio::detail::winrt_ssocket_service_base::start_receive_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_ssocket_service_base.hpp, строка 329 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winrt_ssocket_service_base::start_receive_op(base_implementation_type & impl,const boost::asio::mutable_buffer & data,socket_base::message_flags flags,winrt_async_op<Windows::Storage::Streams::IBuffer^> * op,bool is_continuation)
```

Комментарий исходника

```
Helper function to start an asynchronous receive.
```

<a id="sym-1616126"></a>

## boost::asio::detail::winrt_timer_scheduler::winrt_timer_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_timer_scheduler.hpp, строка 54 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::winrt_timer_scheduler::winrt_timer_scheduler(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1616127"></a>

## boost::asio::detail::winrt_timer_scheduler::~winrt_timer_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_timer_scheduler.hpp, строка 57 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::winrt_timer_scheduler::~winrt_timer_scheduler()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1616128"></a>

## boost::asio::detail::winrt_timer_scheduler::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_timer_scheduler.hpp, строка 60 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winrt_timer_scheduler::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1616129"></a>

## boost::asio::detail::winrt_timer_scheduler::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_timer_scheduler.hpp, строка 63 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winrt_timer_scheduler::notify_fork(execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Recreate internal descriptors following a fork.
```

<a id="sym-1616130"></a>

## boost::asio::detail::winrt_timer_scheduler::init_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_timer_scheduler.hpp, строка 66 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winrt_timer_scheduler::init_task()
```

Комментарий исходника

```
Initialise the task. No effect as this class uses its own thread.
```

<a id="sym-1616131"></a>

## boost::asio::detail::winrt_timer_scheduler::add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_timer_scheduler.hpp, строка 70 · prototype

```
void boost::asio::detail::winrt_timer_scheduler::add_timer_queue(timer_queue<Time_Traits> & queue)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614380)

Комментарий исходника

```
Add a new timer queue to the reactor.
```

<a id="sym-1616132"></a>

## boost::asio::detail::winrt_timer_scheduler::remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_timer_scheduler.hpp, строка 74 · prototype

```
void boost::asio::detail::winrt_timer_scheduler::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614381)

Комментарий исходника

```
Remove a timer queue from the reactor.
```

<a id="sym-1616133"></a>

## boost::asio::detail::winrt_timer_scheduler::schedule_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_timer_scheduler.hpp, строка 79 · prototype

```
void boost::asio::detail::winrt_timer_scheduler::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614382)

Комментарий исходника

```
Schedule a new operation in the given timer queue to expire at the
specified absolute time.
```

<a id="sym-1616134"></a>

## boost::asio::detail::winrt_timer_scheduler::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_timer_scheduler.hpp, строка 86 · prototype

```
std::size_t boost::asio::detail::winrt_timer_scheduler::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-1615.md#sym-1614383)

Комментарий исходника

```
Cancel the timer operations associated with the given token. Returns the
number of operations that have been posted or dispatched.
```

<a id="sym-1616135"></a>

## boost::asio::detail::winrt_timer_scheduler::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_timer_scheduler.hpp, строка 92 · prototype

```
void boost::asio::detail::winrt_timer_scheduler::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & to,typename timer_queue<Time_Traits>::per_timer_data & from)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614384)

Комментарий исходника

```
Move the timer operations associated with the given timer.
```

<a id="sym-1616136"></a>

## boost::asio::detail::winrt_timer_scheduler::run_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_timer_scheduler.hpp, строка 98 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winrt_timer_scheduler::run_thread()
```

Комментарий исходника

```
Run the select loop in the thread.
```

<a id="sym-1616137"></a>

## boost::asio::detail::winrt_timer_scheduler::call_run_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_timer_scheduler.hpp, строка 101 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winrt_timer_scheduler::call_run_thread(winrt_timer_scheduler * reactor)
```

Комментарий исходника

```
Entry point for the select loop thread.
```

<a id="sym-1616138"></a>

## boost::asio::detail::winrt_timer_scheduler::do_add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_timer_scheduler.hpp, строка 104 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winrt_timer_scheduler::do_add_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to add a new timer queue.
```

<a id="sym-1616139"></a>

## boost::asio::detail::winrt_timer_scheduler::do_remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_timer_scheduler.hpp, строка 107 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winrt_timer_scheduler::do_remove_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to remove a timer queue.
```

<a id="sym-1616140"></a>

## boost::asio::detail::winrt_utils::boost::asio::buffer_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winrt_utils.hpp, строка 94 · prototype

```
boost::asio::detail::winrt_utils::boost::asio::buffer_copy(boost::asio::buffer (bytes,size),buffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1616141"></a>

## boost::asio::detail::winsock_init_base::startup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winsock_init.hpp, строка 39 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winsock_init_base::startup(data & d,unsigned char major,unsigned char minor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1616142"></a>

## boost::asio::detail::winsock_init_base::manual_startup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winsock_init.hpp, строка 42 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winsock_init_base::manual_startup(data & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1616143"></a>

## boost::asio::detail::winsock_init_base::cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winsock_init.hpp, строка 44 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winsock_init_base::cleanup(data & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1616144"></a>

## boost::asio::detail::winsock_init_base::manual_cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winsock_init.hpp, строка 46 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winsock_init_base::manual_cleanup(data & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1616145"></a>

## boost::asio::detail::winsock_init_base::throw_on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winsock_init.hpp, строка 48 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::winsock_init_base::throw_on_error(data & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1616146"></a>

## boost::asio::detail::winsock_init::winsock_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winsock_init.hpp, строка 55 · function

```
boost::asio::detail::winsock_init::winsock_init(bool allow_throw=true)
```

AST · строки 55–60

```
57 Вызывает startup(data_, Major, Minor)
58 Если (allow_throw)
59   Вызывает throw_on_error(data_)
```

<a id="sym-1616147"></a>

## boost::asio::detail::winsock_init::winsock_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winsock_init.hpp, строка 62 · function

```
boost::asio::detail::winsock_init::winsock_init(const winsock_init &)
```

AST · строки 62–66

```
64 Вызывает startup(data_, Major, Minor)
65 Вызывает throw_on_error(data_)
```

<a id="sym-1616148"></a>

## boost::asio::detail::winsock_init::~winsock_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winsock_init.hpp, строка 68 · function

```
boost::asio::detail::winsock_init::~winsock_init()
```

Передаёт управление cleanup с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает cleanup(data_)
```

<a id="sym-1616149"></a>

## boost::asio::detail::winsock_init::manual::manual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winsock_init.hpp, строка 90 · function

```
boost::asio::detail::winsock_init::manual::manual()
```

Передаёт управление manual_startup с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает manual_startup(data_)
```

<a id="sym-1616150"></a>

## boost::asio::detail::winsock_init::manual::manual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winsock_init.hpp, строка 95 · function

```
boost::asio::detail::winsock_init::manual::manual(const manual &)
```

Передаёт управление manual_startup с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает manual_startup(data_)
```

<a id="sym-1616151"></a>

## boost::asio::detail::winsock_init::manual::~manual

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/winsock_init.hpp, строка 100 · function

```
boost::asio::detail::winsock_init::manual::~manual()
```

Передаёт управление manual_cleanup с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает manual_cleanup(data_)
```

<a id="sym-1616152"></a>

## boost::asio::detail::work_dispatcher::work_dispatcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/work_dispatcher.hpp, строка 58 · function

```
boost::asio::detail::work_dispatcher::work_dispatcher(CompletionHandler && handler,const Executor & handler_ex)
```

AST · строки 58–64

```
60 Инициализирует — : handler_(static_cast<CompletionHandler&&>(handler)), executor_(boost::asio::prefer(handler_ex, execution::outstanding_work.tracked))
63 Пустое тело функции.
```

<a id="sym-1616153"></a>

## boost::asio::detail::work_dispatcher::work_dispatcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/work_dispatcher.hpp, строка 66 · function

```
boost::asio::detail::work_dispatcher::work_dispatcher(const work_dispatcher & other)
```

AST · строки 66–70

```
67 Инициализирует — : handler_(other.handler_), executor_(other.executor_)
69 Пустое тело функции.
```

<a id="sym-1616154"></a>

## boost::asio::detail::work_dispatcher::work_dispatcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/work_dispatcher.hpp, строка 72 · function

```
boost::asio::detail::work_dispatcher::work_dispatcher(work_dispatcher && other)
```

AST · строки 72–76

```
73 Инициализирует — : handler_(static_cast<Handler&&>(other.handler_)), executor_(static_cast<work_executor_type&&>(other.executor_))
75 Пустое тело функции.
```

<a id="sym-1616155"></a>

## boost::asio::detail::work_dispatcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/work_dispatcher.hpp, строка 78 · function

```
void boost::asio::detail::work_dispatcher::operator ()()
```

AST · строки 78–84

```
80 Объявляет — associated_allocator_t<Handler> alloc((get_associated_allocator)(handler_));
81 Вызывает boost::asio::prefer(executor_, execution::allocator(alloc)).execute( boost::asio::detail::bind_handler( static_cast<Handler&&>(handler_)))
```

<a id="sym-1616156"></a>

## boost::asio::detail::work_dispatcher::work_dispatcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/work_dispatcher.hpp, строка 105 · function

```
boost::asio::detail::work_dispatcher::work_dispatcher(CompletionHandler && handler,const Executor & handler_ex)
```

AST · строки 105–109

```
106 Инициализирует — : work_(handler_ex), handler_(static_cast<CompletionHandler&&>(handler))
108 Пустое тело функции.
```

<a id="sym-1616157"></a>

## boost::asio::detail::work_dispatcher::work_dispatcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/work_dispatcher.hpp, строка 111 · function

```
boost::asio::detail::work_dispatcher::work_dispatcher(const work_dispatcher & other)
```

AST · строки 111–115

```
112 Инициализирует — : work_(other.work_), handler_(other.handler_)
114 Пустое тело функции.
```

<a id="sym-1616158"></a>

## boost::asio::detail::work_dispatcher::work_dispatcher

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/work_dispatcher.hpp, строка 117 · function

```
boost::asio::detail::work_dispatcher::work_dispatcher(work_dispatcher && other)
```

AST · строки 117–121

```
118 Инициализирует — : work_(static_cast<executor_work_guard<Executor>&&>(other.work_)), handler_(static_cast<Handler&&>(other.handler_))
120 Пустое тело функции.
```

<a id="sym-1616159"></a>

## boost::asio::detail::work_dispatcher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/work_dispatcher.hpp, строка 123 · function

```
void boost::asio::detail::work_dispatcher::operator ()()
```

AST · строки 123–130

```
125 Объявляет — associated_allocator_t<Handler> alloc((get_associated_allocator)(handler_));
126 Вызывает work_.get_executor().dispatch( boost::asio::detail::bind_handler( static_cast<Handler&&>(handler_)), alloc)
129 Вызывает work_.reset()
```

<a id="sym-1616160"></a>

## boost::asio::detail::is_continuation_delegated::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 31 · function

```
bool boost::asio::detail::is_continuation_delegated::operator ()(Dispatcher &,Handler & handler) const
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает boost_asio_handler_cont_helpers::is_continuation(handler)
```

<a id="sym-1616161"></a>

## boost::asio::detail::is_continuation_if_running::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 40 · function

```
bool boost::asio::detail::is_continuation_if_running::operator ()(Dispatcher & dispatcher,Handler &) const
```

Возвращает результат dispatcher.running_in_this_thread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает dispatcher.running_in_this_thread()
```

<a id="sym-1616162"></a>

## boost::asio::detail::wrapped_executor::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 51 · function

```
const Dispatcher & boost::asio::detail::wrapped_executor::get(const Dispatcher & dispatcher)
```

Границы Ctags · строки 51–54

```
53 Возвращает dispatcher
```

<a id="sym-1616163"></a>

## boost::asio::detail::wrapped_executor::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 63 · function

```
executor_type boost::asio::detail::wrapped_executor::get(const Dispatcher & dispatcher)
```

Возвращает результат dispatcher.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает dispatcher.get_executor()
```

<a id="sym-1616164"></a>

## boost::asio::detail::wrapped_handler::wrapped_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 77 · function

```
boost::asio::detail::wrapped_handler::wrapped_handler(Dispatcher dispatcher,Handler & handler)
```

AST · строки 77–81

```
78 Инициализирует — : dispatcher_(dispatcher), handler_(static_cast<Handler&&>(handler))
80 Пустое тело функции.
```

<a id="sym-1616165"></a>

## boost::asio::detail::wrapped_handler::wrapped_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 83 · function

```
boost::asio::detail::wrapped_handler::wrapped_handler(const wrapped_handler & other)
```

AST · строки 83–87

```
84 Инициализирует — : dispatcher_(other.dispatcher_), handler_(other.handler_)
86 Пустое тело функции.
```

<a id="sym-1616166"></a>

## boost::asio::detail::wrapped_handler::wrapped_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 89 · function

```
boost::asio::detail::wrapped_handler::wrapped_handler(wrapped_handler && other)
```

AST · строки 89–93

```
90 Инициализирует — : dispatcher_(other.dispatcher_), handler_(static_cast<Handler&&>(other.handler_))
92 Пустое тело функции.
```

<a id="sym-1616167"></a>

## boost::asio::detail::wrapped_handler::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 95 · function

```
executor_type boost::asio::detail::wrapped_handler::get_executor() const
```

AST · строки 95–98

```
97 Возвращает wrapped_executor<Dispatcher>::get(dispatcher_)
```

<a id="sym-1616168"></a>

## boost::asio::detail::wrapped_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 100 · function

```
void boost::asio::detail::wrapped_handler::operator ()()
```

AST · строки 100–104

```
102 Вызывает detail::initiate_dispatch_with_executor<executor_type>( this->get_executor())(static_cast<Handler&&>(handler_))
```

<a id="sym-1616169"></a>

## boost::asio::detail::wrapped_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 106 · function

```
void boost::asio::detail::wrapped_handler::operator ()() const
```

AST · строки 106–110

```
108 Вызывает detail::initiate_dispatch_with_executor<executor_type>( this->get_executor())(handler_)
```

<a id="sym-1616170"></a>

## boost::asio::detail::wrapped_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 113 · function

```
void boost::asio::detail::wrapped_handler::operator ()(const Arg1 & arg1)
```

AST · строки 113–117

```
115 Вызывает detail::initiate_dispatch_with_executor<executor_type>( this->get_executor())(detail::bind_handler(handler_, arg1))
```

<a id="sym-1616171"></a>

## boost::asio::detail::wrapped_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 120 · function

```
void boost::asio::detail::wrapped_handler::operator ()(const Arg1 & arg1) const
```

AST · строки 120–124

```
122 Вызывает detail::initiate_dispatch_with_executor<executor_type>( this->get_executor())(detail::bind_handler(handler_, arg1))
```

<a id="sym-1616172"></a>

## boost::asio::detail::wrapped_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 127 · function

```
void boost::asio::detail::wrapped_handler::operator ()(const Arg1 & arg1,const Arg2 & arg2)
```

AST · строки 127–131

```
129 Вызывает detail::initiate_dispatch_with_executor<executor_type>( this->get_executor())(detail::bind_handler(handler_, arg1, arg2))
```

<a id="sym-1616173"></a>

## boost::asio::detail::wrapped_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 134 · function

```
void boost::asio::detail::wrapped_handler::operator ()(const Arg1 & arg1,const Arg2 & arg2) const
```

AST · строки 134–138

```
136 Вызывает detail::initiate_dispatch_with_executor<executor_type>( this->get_executor())(detail::bind_handler(handler_, arg1, arg2))
```

<a id="sym-1616174"></a>

## boost::asio::detail::wrapped_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 141 · function

```
void boost::asio::detail::wrapped_handler::operator ()(const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3)
```

AST · строки 141–145

```
143 Вызывает detail::initiate_dispatch_with_executor<executor_type>( this->get_executor())(detail::bind_handler(handler_, arg1, arg2, arg3))
```

<a id="sym-1616175"></a>

## boost::asio::detail::wrapped_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 148 · function

```
void boost::asio::detail::wrapped_handler::operator ()(const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3) const
```

AST · строки 148–152

```
150 Вызывает detail::initiate_dispatch_with_executor<executor_type>( this->get_executor())(detail::bind_handler(handler_, arg1, arg2, arg3))
```

<a id="sym-1616176"></a>

## boost::asio::detail::wrapped_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 155 · function

```
void boost::asio::detail::wrapped_handler::operator ()(const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4)
```

AST · строки 155–161

```
158 Вызывает detail::initiate_dispatch_with_executor<executor_type>( this->get_executor())( detail::bind_handler(handler_, arg1, arg2, arg3, arg4))
```

<a id="sym-1616177"></a>

## boost::asio::detail::wrapped_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 164 · function

```
void boost::asio::detail::wrapped_handler::operator ()(const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4) const
```

AST · строки 164–170

```
167 Вызывает detail::initiate_dispatch_with_executor<executor_type>( this->get_executor())( detail::bind_handler(handler_, arg1, arg2, arg3, arg4))
```

<a id="sym-1616178"></a>

## boost::asio::detail::wrapped_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 174 · function

```
void boost::asio::detail::wrapped_handler::operator ()(const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4,const Arg5 & arg5)
```

AST · строки 174–180

```
177 Вызывает detail::initiate_dispatch_with_executor<executor_type>( this->get_executor())( detail::bind_handler(handler_, arg1, arg2, arg3, arg4, arg5))
```

<a id="sym-1616179"></a>

## boost::asio::detail::wrapped_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 184 · function

```
void boost::asio::detail::wrapped_handler::operator ()(const Arg1 & arg1,const Arg2 & arg2,const Arg3 & arg3,const Arg4 & arg4,const Arg5 & arg5) const
```

AST · строки 184–190

```
187 Вызывает detail::initiate_dispatch_with_executor<executor_type>( this->get_executor())( detail::bind_handler(handler_, arg1, arg2, arg3, arg4, arg5))
```

<a id="sym-1616180"></a>

## boost::asio::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wrapped_handler.hpp, строка 198 · function

```
bool boost::asio::detail::asio_handler_is_continuation(wrapped_handler<Dispatcher,Handler,IsContinuation> * this_handler)
```

AST · строки 198–202

```
201 Возвращает IsContinuation()(this_handler->dispatcher_, this_handler->handler_)
```

<a id="sym-1616181"></a>

## boost::asio::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/dispatch.hpp, строка 73 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_dispatch> (),token)) boost::asio::dispatch(NullaryToken && token)
```

AST · строки 73–80

```
78 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_dispatch(), token)
```

<a id="sym-1616182"></a>

## boost::asio::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/dispatch.hpp, строка 147 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_dispatch_with_executor<Executor>> (),token)) boost::asio::dispatch(const Executor & ex,NullaryToken && token=default_completion_token_t<Executor> (),constraint_t<execution::is_executor<Executor>::value||is_executor<Executor>::value>=0)
```

AST · строки 147–158

```
156 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_dispatch_with_executor<Executor>(ex), token)
```

<a id="sym-1616183"></a>

## boost::asio::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/dispatch.hpp, строка 177 · function

```
decltype(async_initiate<NullaryToken,void ()> (declval<detail::initiate_dispatch_with_executor<typename ExecutionContext::executor_type>> (),token)) boost::asio::dispatch(ExecutionContext & ctx,NullaryToken && token=default_completion_token_t<typename ExecutionContext::executor_type> (),constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 177–192

```
188 Возвращает async_initiate<NullaryToken, void()>( detail::initiate_dispatch_with_executor< typename ExecutionContext::executor_type>( ctx.get_executor()), token)
```

<a id="sym-1616184"></a>

## boost::asio::disposition_traits::not_an_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 42 · prototype

```
bool boost::asio::disposition_traits::not_an_error(const T & d)
```

Комментарий исходника

```
Determine whether a disposition represents no error.
```

<a id="sym-1616185"></a>

## boost::asio::disposition_traits::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 45 · prototype

```
void boost::asio::disposition_traits::throw_exception(T d)
```

Комментарий исходника

```
Throw an exception if the disposition represents an error.
```

<a id="sym-1616186"></a>

## boost::asio::disposition_traits::to_exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 48 · prototype

```
std::exception_ptr boost::asio::disposition_traits::to_exception_ptr(T d)
```

Комментарий исходника

```
Convert a disposition into an @c exception_ptr.
```

<a id="sym-1616187"></a>

## boost::asio::disposition_traits::not_an_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 143 · function

```
bool boost::asio::disposition_traits::not_an_error(const boost::system::error_code & ec)
```

Возвращает результат применения оператора ! к ec.

AST · строки 143–146

```
145 Возвращает !ec
```

<a id="sym-1616188"></a>

## boost::asio::disposition_traits::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 148 · function

```
void boost::asio::disposition_traits::throw_exception(const boost::system::error_code & ec)
```

AST · строки 148–151

```
150 Вызывает detail::throw_exception(boost::system::system_error(ec))
```

<a id="sym-1616189"></a>

## boost::asio::disposition_traits::to_exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 153 · function

```
std::exception_ptr boost::asio::disposition_traits::to_exception_ptr(const boost::system::error_code & ec)
```

AST · строки 153–159

```
156 Возвращает ec ? std::make_exception_ptr(boost::system::system_error(ec)) : nullptr
```

<a id="sym-1616190"></a>

## boost::asio::disposition_traits::not_an_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 166 · function

```
bool boost::asio::disposition_traits::not_an_error(const std::exception_ptr & e)
```

Возвращает результат применения оператора ! к e.

AST · строки 166–169

```
168 Возвращает !e
```

<a id="sym-1616191"></a>

## boost::asio::disposition_traits::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 171 · function

```
void boost::asio::disposition_traits::throw_exception(std::exception_ptr e)
```

AST · строки 171–174

```
173 Вызывает std::rethrow_exception(static_cast<std::exception_ptr&&>(e))
```

<a id="sym-1616192"></a>

## boost::asio::disposition_traits::to_exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 176 · function

```
std::exception_ptr boost::asio::disposition_traits::to_exception_ptr(std::exception_ptr e)
```

AST · строки 176–179

```
178 Возвращает e
```

<a id="sym-1616193"></a>

## boost::asio::no_error_t::no_error_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 186 · function

```
boost::asio::no_error_t::no_error_t()
```

AST · строки 186–188

```
187 Пустое тело функции.
```

<a id="sym-1616194"></a>

## boost::asio::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 191 · function

```
bool boost::asio::operator ==(const no_error_t &,const no_error_t &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 191–195

```
194 Возвращает true
```

<a id="sym-1616195"></a>

## boost::asio::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 198 · function

```
bool boost::asio::operator !=(const no_error_t &,const no_error_t &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 198–202

```
201 Возвращает false
```

<a id="sym-1616196"></a>

## boost::asio::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 208 · function

```
constraint_t<is_disposition<Disposition>::value,bool> boost::asio::operator ==(const no_error_t &,const Disposition & d)
```

AST · строки 208–211

```
210 Возвращает disposition_traits<Disposition>::not_an_error(d)
```

<a id="sym-1616197"></a>

## boost::asio::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 217 · function

```
constraint_t<is_disposition<Disposition>::value,bool> boost::asio::operator ==(const Disposition & d,const no_error_t &)
```

AST · строки 217–220

```
219 Возвращает disposition_traits<Disposition>::not_an_error(d)
```

<a id="sym-1616198"></a>

## boost::asio::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 225 · function

```
constraint_t<is_disposition<Disposition>::value,bool> boost::asio::operator !=(const no_error_t &,const Disposition & d)
```

AST · строки 225–228

```
227 Возвращает !disposition_traits<Disposition>::not_an_error(d)
```

<a id="sym-1616199"></a>

## boost::asio::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 233 · function

```
constraint_t<is_disposition<Disposition>::value,bool> boost::asio::operator !=(const Disposition & d,const no_error_t &)
```

AST · строки 233–236

```
235 Возвращает !disposition_traits<Disposition>::not_an_error(d)
```

<a id="sym-1616200"></a>

## boost::asio::disposition_traits::not_an_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 246 · function

```
bool boost::asio::disposition_traits::not_an_error(no_error_t)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 246–249

```
248 Возвращает true
```

<a id="sym-1616201"></a>

## boost::asio::disposition_traits::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 251 · function

```
void boost::asio::disposition_traits::throw_exception(no_error_t)
```

AST · строки 251–253

```
252 Пустое тело функции.
```

<a id="sym-1616202"></a>

## boost::asio::disposition_traits::to_exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 255 · function

```
std::exception_ptr boost::asio::disposition_traits::to_exception_ptr(no_error_t)
```

Возвращает результат std::exception_ptr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает std::exception_ptr()
```

<a id="sym-1616203"></a>

## boost::asio::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 263 · function

```
void boost::asio::throw_exception(Disposition && d,constraint_t<is_disposition<decay_t<Disposition>>::value>=0)
```

AST · строки 263–268

```
266 Вызывает disposition_traits<decay_t<Disposition>>::throw_exception( static_cast<Disposition&&>(d))
```

<a id="sym-1616204"></a>

## boost::asio::to_exception_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/disposition.hpp, строка 272 · function

```
std::exception_ptr boost::asio::to_exception_ptr(Disposition && d,constraint_t<is_disposition<decay_t<Disposition>>::value>=0)
```

AST · строки 272–277

```
275 Возвращает disposition_traits<decay_t<Disposition>>::to_exception_ptr( static_cast<Disposition&&>(d))
```

<a id="sym-1616205"></a>

## boost::asio::error::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/error.hpp, строка 252 · function

```
void boost::asio::error::clear(boost::system::error_code & ec)
```

AST · строки 252–255

```
254 Записывает в ec значение boost::system::error_code()
```

<a id="sym-1616206"></a>

## boost::asio::error::get_system_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/error.hpp, строка 257 · function

```
const boost::system::error_category & boost::asio::error::get_system_category()
```

Возвращает результат boost::system::system_category без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 257–260

```
259 Возвращает boost::system::system_category()
```

<a id="sym-1616207"></a>

## boost::asio::error::get_netdb_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/error.hpp, строка 265 · prototype

```
BOOST_ASIO_DECL const boost::system::error_category & boost::asio::error::get_netdb_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1616208"></a>

## boost::asio::error::get_addrinfo_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/error.hpp, строка 268 · prototype

```
BOOST_ASIO_DECL const boost::system::error_category & boost::asio::error::get_addrinfo_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1616209"></a>

## boost::asio::error::get_netdb_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/error.hpp, строка 272 · function

```
const boost::system::error_category & boost::asio::error::get_netdb_category()
```

Возвращает результат get_system_category без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 272–275

```
274 Возвращает get_system_category()
```

<a id="sym-1616210"></a>

## boost::asio::error::get_addrinfo_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/error.hpp, строка 277 · function

```
const boost::system::error_category & boost::asio::error::get_addrinfo_category()
```

Возвращает результат get_system_category без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 277–280

```
279 Возвращает get_system_category()
```

<a id="sym-1616211"></a>

## boost::asio::error::get_misc_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/error.hpp, строка 285 · prototype

```
BOOST_ASIO_DECL const boost::system::error_category & boost::asio::error::get_misc_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1616212"></a>

## boost::asio::error::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/error.hpp, строка 334 · function

```
boost::system::error_code boost::asio::error::make_error_code(basic_errors e)
```

AST · строки 334–338

```
336 Возвращает boost::system::error_code( static_cast<int>(e), get_system_category())
```

<a id="sym-1616213"></a>

## boost::asio::error::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/error.hpp, строка 340 · function

```
boost::system::error_code boost::asio::error::make_error_code(netdb_errors e)
```

AST · строки 340–344

```
342 Возвращает boost::system::error_code( static_cast<int>(e), get_netdb_category())
```

<a id="sym-1616214"></a>

## boost::asio::error::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/error.hpp, строка 346 · function

```
boost::system::error_code boost::asio::error::make_error_code(addrinfo_errors e)
```

AST · строки 346–350

```
348 Возвращает boost::system::error_code( static_cast<int>(e), get_addrinfo_category())
```

<a id="sym-1616215"></a>

## boost::asio::error::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/error.hpp, строка 352 · function

```
boost::system::error_code boost::asio::error::make_error_code(misc_errors e)
```

AST · строки 352–356

```
354 Возвращает boost::system::error_code( static_cast<int>(e), get_misc_category())
```

<a id="sym-1616216"></a>

## boost::asio::execution::allocator_t::allocator_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/allocator.hpp, строка 50 · prototype

```
boost::asio::execution::allocator_t::allocator_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616217"></a>

## boost::asio::execution::allocator_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/allocator.hpp, строка 56 · prototype

```
ProtoAllocator boost::asio::execution::allocator_t::value() const
```

Комментарий исходника

```
Present only if @c ProtoAllocator is non-void.
```

<a id="sym-1616218"></a>

## boost::asio::execution::any_executor::any_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 52 · prototype

```
boost::asio::execution::any_executor::any_executor()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616219"></a>

## boost::asio::execution::any_executor::any_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 55 · prototype

```
boost::asio::execution::any_executor::any_executor(nullptr_t)
```

Комментарий исходника

```
Construct in an empty state. Equivalent effects to default constructor.
```

<a id="sym-1616220"></a>

## boost::asio::execution::any_executor::any_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 58 · prototype

```
boost::asio::execution::any_executor::any_executor(const any_executor & e)
```

Комментарий исходника

```
Copy constructor.
```

<a id="sym-1616221"></a>

## boost::asio::execution::any_executor::any_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 61 · prototype

```
boost::asio::execution::any_executor::any_executor(any_executor && e)
```

Комментарий исходника

```
Move constructor.
```

<a id="sym-1616222"></a>

## boost::asio::execution::any_executor::any_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 65 · prototype

```
boost::asio::execution::any_executor::any_executor(any_executor<OtherSupportableProperties...> e)
```

Комментарий исходника

```
Construct to point to the same target as another any_executor.
```

<a id="sym-1616223"></a>

## boost::asio::execution::any_executor::any_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 69 · prototype

```
boost::asio::execution::any_executor::any_executor(std::nothrow_t,any_executor<OtherSupportableProperties...> e)
```

Комментарий исходника

```
Construct to point to the same target as another any_executor.
```

<a id="sym-1616224"></a>

## boost::asio::execution::any_executor::any_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 73 · prototype

```
boost::asio::execution::any_executor::any_executor(std::nothrow_t,const any_executor & e)
```

Комментарий исходника

```
Construct to point to the same target as another any_executor.
```

<a id="sym-1616225"></a>

## boost::asio::execution::any_executor::any_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 76 · prototype

```
boost::asio::execution::any_executor::any_executor(std::nothrow_t,any_executor && e)
```

Комментарий исходника

```
Construct to point to the same target as another any_executor.
```

<a id="sym-1616226"></a>

## boost::asio::execution::any_executor::any_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 80 · prototype

```
boost::asio::execution::any_executor::any_executor(Executor e)
```

Комментарий исходника

```
Construct a polymorphic wrapper for the specified executor.
```

<a id="sym-1616227"></a>

## boost::asio::execution::any_executor::any_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 84 · prototype

```
boost::asio::execution::any_executor::any_executor(std::nothrow_t,Executor e)
```

Комментарий исходника

```
Construct a polymorphic wrapper for the specified executor.
```

<a id="sym-1616228"></a>

## boost::asio::execution::any_executor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 87 · prototype

```
any_executor & boost::asio::execution::any_executor::operator =(const any_executor & e)
```

Комментарий исходника

```
Assignment operator.
```

<a id="sym-1616229"></a>

## boost::asio::execution::any_executor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 90 · prototype

```
any_executor & boost::asio::execution::any_executor::operator =(any_executor && e)
```

Комментарий исходника

```
Move assignment operator.
```

<a id="sym-1616230"></a>

## boost::asio::execution::any_executor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 93 · prototype

```
any_executor & boost::asio::execution::any_executor::operator =(nullptr_t)
```

Комментарий исходника

```
Assignment operator that sets the polymorphic wrapper to the empty state.
```

<a id="sym-1616231"></a>

## boost::asio::execution::any_executor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 98 · prototype

```
any_executor & boost::asio::execution::any_executor::operator =(Executor e)
```

Комментарий исходника

```
Assignment operator to create a polymorphic wrapper for the specified
executor.
```

<a id="sym-1616232"></a>

## boost::asio::execution::any_executor::~any_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 101 · prototype

```
boost::asio::execution::any_executor::~any_executor()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1616233"></a>

## boost::asio::execution::any_executor::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 104 · prototype

```
void boost::asio::execution::any_executor::swap(any_executor & other)
```

Комментарий исходника

```
Swap targets with another polymorphic wrapper.
```

<a id="sym-1616234"></a>

## boost::asio::execution::any_executor::require

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 116 · prototype

```
any_executor boost::asio::execution::any_executor::require(Property) const
```

Комментарий исходника

```
Do not call this function directly. It is intended for use with the
boost::asio::require and boost::asio::prefer customisation points.

For example:
@code execution::any_executor<execution::blocking_t::possibly_t> ex = ...;
auto ex2 = boost::asio::require(ex, execution::blocking.possibly); @endcode
```

<a id="sym-1616235"></a>

## boost::asio::execution::any_executor::prefer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 128 · prototype

```
any_executor boost::asio::execution::any_executor::prefer(Property) const
```

Комментарий исходника

```
Do not call this function directly. It is intended for use with the
boost::asio::prefer customisation point.

For example:
@code execution::any_executor<execution::blocking_t::possibly_t> ex = ...;
auto ex2 = boost::asio::prefer(ex, execution::blocking.possibly); @endcode
```

<a id="sym-1616236"></a>

## boost::asio::execution::any_executor::query

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 140 · prototype

```
Property::polymorphic_query_result_type boost::asio::execution::any_executor::query(Property) const
```

Комментарий исходника

```
Do not call this function directly. It is intended for use with the
boost::asio::query customisation point.

For example:
@code execution::any_executor<execution::occupancy_t> ex = ...;
size_t n = boost::asio::query(ex, execution::occupancy); @endcode
```

<a id="sym-1616237"></a>

## boost::asio::execution::any_executor::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 147 · prototype

```
void boost::asio::execution::any_executor::execute(Function && f) const
```

Комментарий исходника

```
Throws boost::asio::bad_executor if the polymorphic wrapper has no target.
```

<a id="sym-1616238"></a>

## boost::asio::execution::any_executor::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 155 · prototype

```
automatically_determined boost::asio::execution::any_executor::context() const
```

Комментарий исходника

```
This function is provided for backward compatibility. It is automatically
defined when the @c SupportableProperties... list includes a property of
type <tt>execution::context_as<U></tt>, for some type <tt>U</tt>.
```

<a id="sym-1616239"></a>

## boost::asio::execution::any_executor::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 162 · prototype

```
boost::asio::execution::any_executor::operator bool() const
```

Комментарий исходника

```
@returns @c true if the polymorphic wrapper has a target executor,
otherwise false.
```

<a id="sym-1616240"></a>

## boost::asio::execution::any_executor::target_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 165 · prototype

```
const type_info & boost::asio::execution::any_executor::target_type() const
```

Комментарий исходника

```
Get the type of the target executor.
```

<a id="sym-1616241"></a>

## boost::asio::execution::any_executor::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 168 · prototype

```
Executor * boost::asio::execution::any_executor::target()
```

Комментарий исходника

```
Get a pointer to the target executor.
```

<a id="sym-1616242"></a>

## boost::asio::execution::any_executor::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 171 · prototype

```
const Executor * boost::asio::execution::any_executor::target() const
```

Комментарий исходника

```
Get a pointer to the target executor.
```

<a id="sym-1616243"></a>

## boost::asio::execution::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 179 · prototype

```
bool boost::asio::execution::operator ==(const any_executor<SupportableProperties...> & a,const any_executor<SupportableProperties...> & b)
```

Комментарий исходника

```
@relates any_executor
```

<a id="sym-1616244"></a>

## boost::asio::execution::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 187 · prototype

```
bool boost::asio::execution::operator ==(const any_executor<SupportableProperties...> & a,nullptr_t)
```

Комментарий исходника

```
@relates any_executor
```

<a id="sym-1616245"></a>

## boost::asio::execution::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 195 · prototype

```
bool boost::asio::execution::operator ==(nullptr_t,const any_executor<SupportableProperties...> & b)
```

Комментарий исходника

```
@relates any_executor
```

<a id="sym-1616246"></a>

## boost::asio::execution::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 203 · prototype

```
bool boost::asio::execution::operator !=(const any_executor<SupportableProperties...> & a,const any_executor<SupportableProperties...> & b)
```

Комментарий исходника

```
@relates any_executor
```

<a id="sym-1616247"></a>

## boost::asio::execution::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 211 · prototype

```
bool boost::asio::execution::operator !=(const any_executor<SupportableProperties...> & a,nullptr_t)
```

Комментарий исходника

```
@relates any_executor
```

<a id="sym-1616248"></a>

## boost::asio::execution::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/any_executor.hpp, строка 219 · prototype

```
bool boost::asio::execution::operator !=(nullptr_t,const any_executor<SupportableProperties...> & b)
```

Комментарий исходника

```
@relates any_executor
```

<a id="sym-1616249"></a>

## boost::asio::execution::bad_executor::bad_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/bad_executor.hpp, строка 32 · prototype

```
BOOST_ASIO_DECL boost::asio::execution::bad_executor::bad_executor()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1616250"></a>

## boost::asio::execution::bad_executor::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/bad_executor.hpp, строка 35 · prototype

```
BOOST_ASIO_DECL const char * boost::asio::execution::bad_executor::what() const
```

Комментарий исходника

```
Obtain message associated with exception.
```

<a id="sym-1616251"></a>

## boost::asio::execution::blocking_t::possibly_t::possibly_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking.hpp, строка 77 · prototype

```
boost::asio::execution::blocking_t::possibly_t::possibly_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616252"></a>

## boost::asio::execution::blocking_t::possibly_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking.hpp, строка 83 · prototype

```
blocking_t boost::asio::execution::blocking_t::possibly_t::value()
```

Комментарий исходника

```
@returns possibly_t();
```

<a id="sym-1616253"></a>

## boost::asio::execution::blocking_t::always_t::always_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking.hpp, строка 105 · prototype

```
boost::asio::execution::blocking_t::always_t::always_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616254"></a>

## boost::asio::execution::blocking_t::always_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking.hpp, строка 111 · prototype

```
blocking_t boost::asio::execution::blocking_t::always_t::value()
```

Комментарий исходника

```
@returns always_t();
```

<a id="sym-1616255"></a>

## boost::asio::execution::blocking_t::never_t::never_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking.hpp, строка 133 · prototype

```
boost::asio::execution::blocking_t::never_t::never_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616256"></a>

## boost::asio::execution::blocking_t::never_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking.hpp, строка 139 · prototype

```
blocking_t boost::asio::execution::blocking_t::never_t::value()
```

Комментарий исходника

```
@returns never_t();
```

<a id="sym-1616257"></a>

## boost::asio::execution::blocking_t::blocking_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking.hpp, строка 152 · prototype

```
boost::asio::execution::blocking_t::blocking_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616258"></a>

## boost::asio::execution::blocking_t::blocking_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking.hpp, строка 155 · prototype

```
boost::asio::execution::blocking_t::blocking_t(possibly_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-1616259"></a>

## boost::asio::execution::blocking_t::blocking_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking.hpp, строка 158 · prototype

```
boost::asio::execution::blocking_t::blocking_t(always_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-1616260"></a>

## boost::asio::execution::blocking_t::blocking_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking.hpp, строка 161 · prototype

```
boost::asio::execution::blocking_t::blocking_t(never_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-1616261"></a>

## boost::asio::execution::blocking_adaptation_t::disallowed_t::disallowed_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking_adaptation.hpp, строка 78 · prototype

```
boost::asio::execution::blocking_adaptation_t::disallowed_t::disallowed_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616262"></a>

## boost::asio::execution::blocking_adaptation_t::disallowed_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking_adaptation.hpp, строка 84 · prototype

```
blocking_adaptation_t boost::asio::execution::blocking_adaptation_t::disallowed_t::value()
```

Комментарий исходника

```
@returns disallowed_t();
```

<a id="sym-1616263"></a>

## boost::asio::execution::blocking_adaptation_t::allowed_t::allowed_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking_adaptation.hpp, строка 104 · prototype

```
boost::asio::execution::blocking_adaptation_t::allowed_t::allowed_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616264"></a>

## boost::asio::execution::blocking_adaptation_t::allowed_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking_adaptation.hpp, строка 110 · prototype

```
blocking_adaptation_t boost::asio::execution::blocking_adaptation_t::allowed_t::value()
```

Комментарий исходника

```
@returns allowed_t();
```

<a id="sym-1616265"></a>

## boost::asio::execution::blocking_adaptation_t::blocking_adaptation_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking_adaptation.hpp, строка 122 · prototype

```
boost::asio::execution::blocking_adaptation_t::blocking_adaptation_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616266"></a>

## boost::asio::execution::blocking_adaptation_t::blocking_adaptation_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking_adaptation.hpp, строка 125 · prototype

```
boost::asio::execution::blocking_adaptation_t::blocking_adaptation_t(disallowed_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-1616267"></a>

## boost::asio::execution::blocking_adaptation_t::blocking_adaptation_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/blocking_adaptation.hpp, строка 128 · prototype

```
boost::asio::execution::blocking_adaptation_t::blocking_adaptation_t(allowed_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-1616268"></a>

## boost::asio::execution::bad_executor::bad_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/impl/bad_executor.ipp, строка 27 · function

```
boost::asio::execution::bad_executor::bad_executor()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1616269"></a>

## boost::asio::execution::bad_executor::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/impl/bad_executor.ipp, строка 31 · function

```
const char * boost::asio::execution::bad_executor::what() const
```

AST · строки 31–34

```
33 Возвращает "bad executor"
```

<a id="sym-1616270"></a>

## boost::asio::execution::invocable_archetype::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/invocable_archetype.hpp, строка 33 · function

```
void boost::asio::execution::invocable_archetype::operator ()(Args &&...)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1616271"></a>

## boost::asio::execution::mapping_t::thread_t::thread_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/mapping.hpp, строка 73 · prototype

```
boost::asio::execution::mapping_t::thread_t::thread_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616272"></a>

## boost::asio::execution::mapping_t::thread_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/mapping.hpp, строка 79 · prototype

```
mapping_t boost::asio::execution::mapping_t::thread_t::value()
```

Комментарий исходника

```
@returns thread_t();
```

<a id="sym-1616273"></a>

## boost::asio::execution::mapping_t::new_thread_t::new_thread_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/mapping.hpp, строка 100 · prototype

```
boost::asio::execution::mapping_t::new_thread_t::new_thread_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616274"></a>

## boost::asio::execution::mapping_t::new_thread_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/mapping.hpp, строка 106 · prototype

```
mapping_t boost::asio::execution::mapping_t::new_thread_t::value()
```

Комментарий исходника

```
@returns new_thread_t();
```

<a id="sym-1616275"></a>

## boost::asio::execution::mapping_t::other_t::other_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/mapping.hpp, строка 127 · prototype

```
boost::asio::execution::mapping_t::other_t::other_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616276"></a>

## boost::asio::execution::mapping_t::other_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/mapping.hpp, строка 133 · prototype

```
mapping_t boost::asio::execution::mapping_t::other_t::value()
```

Комментарий исходника

```
@returns other_t();
```

<a id="sym-1616277"></a>

## boost::asio::execution::mapping_t::mapping_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/mapping.hpp, строка 146 · prototype

```
boost::asio::execution::mapping_t::mapping_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616278"></a>

## boost::asio::execution::mapping_t::mapping_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/mapping.hpp, строка 149 · prototype

```
boost::asio::execution::mapping_t::mapping_t(thread_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-1616279"></a>

## boost::asio::execution::mapping_t::mapping_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/mapping.hpp, строка 152 · prototype

```
boost::asio::execution::mapping_t::mapping_t(new_thread_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-1616280"></a>

## boost::asio::execution::mapping_t::mapping_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/mapping.hpp, строка 155 · prototype

```
boost::asio::execution::mapping_t::mapping_t(other_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-1616281"></a>

## boost::asio::execution::outstanding_work_t::untracked_t::untracked_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/outstanding_work.hpp, строка 72 · prototype

```
boost::asio::execution::outstanding_work_t::untracked_t::untracked_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616282"></a>

## boost::asio::execution::outstanding_work_t::untracked_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/outstanding_work.hpp, строка 78 · prototype

```
outstanding_work_t boost::asio::execution::outstanding_work_t::untracked_t::value()
```

Комментарий исходника

```
@returns untracked_t();
```

<a id="sym-1616283"></a>

## boost::asio::execution::outstanding_work_t::tracked_t::tracked_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/outstanding_work.hpp, строка 99 · prototype

```
boost::asio::execution::outstanding_work_t::tracked_t::tracked_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616284"></a>

## boost::asio::execution::outstanding_work_t::tracked_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/outstanding_work.hpp, строка 105 · prototype

```
outstanding_work_t boost::asio::execution::outstanding_work_t::tracked_t::value()
```

Комментарий исходника

```
@returns tracked_t();
```

<a id="sym-1616285"></a>

## boost::asio::execution::outstanding_work_t::outstanding_work_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/outstanding_work.hpp, строка 117 · prototype

```
boost::asio::execution::outstanding_work_t::outstanding_work_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616286"></a>

## boost::asio::execution::outstanding_work_t::outstanding_work_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/outstanding_work.hpp, строка 120 · prototype

```
boost::asio::execution::outstanding_work_t::outstanding_work_t(untracked_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-1616287"></a>

## boost::asio::execution::outstanding_work_t::outstanding_work_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/outstanding_work.hpp, строка 123 · prototype

```
boost::asio::execution::outstanding_work_t::outstanding_work_t(tracked_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-1616288"></a>

## boost::asio::execution::relationship_t::fork_t::fork_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/relationship.hpp, строка 73 · prototype

```
boost::asio::execution::relationship_t::fork_t::fork_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616289"></a>

## boost::asio::execution::relationship_t::fork_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/relationship.hpp, строка 79 · prototype

```
relationship_t boost::asio::execution::relationship_t::fork_t::value()
```

Комментарий исходника

```
@returns fork_t();
```

<a id="sym-1616290"></a>

## boost::asio::execution::relationship_t::continuation_t::continuation_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/relationship.hpp, строка 100 · prototype

```
boost::asio::execution::relationship_t::continuation_t::continuation_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616291"></a>

## boost::asio::execution::relationship_t::continuation_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/relationship.hpp, строка 106 · prototype

```
relationship_t boost::asio::execution::relationship_t::continuation_t::value()
```

Комментарий исходника

```
@returns continuation_t();
```

<a id="sym-1616292"></a>

## boost::asio::execution::relationship_t::relationship_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/relationship.hpp, строка 117 · prototype

```
boost::asio::execution::relationship_t::relationship_t()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616293"></a>

## boost::asio::execution::relationship_t::relationship_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/relationship.hpp, строка 120 · prototype

```
boost::asio::execution::relationship_t::relationship_t(fork_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-1616294"></a>

## boost::asio::execution::relationship_t::relationship_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution/relationship.hpp, строка 123 · prototype

```
boost::asio::execution::relationship_t::relationship_t(continuation_t)
```

Комментарий исходника

```
Construct from a sub-property value.
```

<a id="sym-1616295"></a>

## boost::asio::use_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 33 · prototype

```
Service & boost::asio::use_service(execution_context &)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617391)

<a id="sym-1616296"></a>

## boost::asio::use_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 34 · prototype

```
Service & boost::asio::use_service(io_context &)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617452)

<a id="sym-1616297"></a>

## boost::asio::add_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 35 · prototype

```
void boost::asio::add_service(execution_context &,Service *)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617393)

<a id="sym-1616298"></a>

## boost::asio::has_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 36 · prototype

```
bool boost::asio::has_service(execution_context &)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617394)

<a id="sym-1616299"></a>

## boost::asio::execution_context::execution_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 115 · prototype

```
BOOST_ASIO_DECL boost::asio::execution_context::execution_context()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1616300"></a>

## boost::asio::execution_context::execution_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 125 · prototype

```
BOOST_ASIO_DECL boost::asio::execution_context::execution_context(const service_maker & initial_services)
```

Комментарий исходника

```
Construct with a service maker, to create an initial set of services that
will be installed into the execution context at construction time.

@param initial_services Used to create the initial services. The @c make
function will be called once at the end of execution_context construction.
```

<a id="sym-1616301"></a>

## boost::asio::execution_context::~execution_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 129 · prototype

```
BOOST_ASIO_DECL boost::asio::execution_context::~execution_context()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1616302"></a>

## boost::asio::execution_context::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 140 · prototype

```
BOOST_ASIO_DECL void boost::asio::execution_context::shutdown()
```

Комментарий исходника

```
This function is implemented as follows:

@li For each service object @c svc in the execution_context set, in
reverse order of the beginning of service object lifetime, performs @c
svc->shutdown().
```

<a id="sym-1616303"></a>

## boost::asio::execution_context::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 150 · prototype

```
BOOST_ASIO_DECL void boost::asio::execution_context::destroy()
```

Комментарий исходника

```
This function is implemented as follows:

@li For each service object @c svc in the execution_context set, in
reverse order * of the beginning of service object lifetime, performs
<tt>delete static_cast<execution_context::service*>(svc)</tt>.
```

<a id="sym-1616304"></a>

## boost::asio::execution_context::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 206 · prototype

```
BOOST_ASIO_DECL void boost::asio::execution_context::notify_fork(fork_event event)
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

@throws boost::system::system_error Thrown on failure. If the notification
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

<a id="sym-1616305"></a>

## boost::asio::execution_context::id::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 300 · function

```
boost::asio::execution_context::id::id()
```

AST · строки 300–300

```
300 Пустое тело функции.
```

<a id="sym-1616306"></a>

## boost::asio::execution_context::service::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 309 · prototype

```
execution_context & boost::asio::execution_context::service::context()
```

[Разбор связанной реализации](symbols-1618.md#sym-1617395)

Комментарий исходника

```
Get the context object that owns the service.
```

<a id="sym-1616307"></a>

## boost::asio::execution_context::service::service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 316 · prototype

```
BOOST_ASIO_DECL boost::asio::execution_context::service::service(execution_context & owner)
```

Комментарий исходника

```
@param owner The execution_context object that owns the service.
```

<a id="sym-1616308"></a>

## boost::asio::execution_context::service::~service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 319 · prototype

```
BOOST_ASIO_DECL boost::asio::execution_context::service::~service()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1616309"></a>

## boost::asio::execution_context::service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 323 · prototype

```
void boost::asio::execution_context::service::shutdown()
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616310"></a>

## boost::asio::execution_context::service::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 331 · prototype

```
BOOST_ASIO_DECL void boost::asio::execution_context::service::notify_fork(execution_context::fork_event event)
```

Комментарий исходника

```
This function is not a pure virtual so that services only have to
implement it if necessary. The default implementation does nothing.
```

<a id="sym-1616311"></a>

## boost::asio::execution_context::service::key::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 337 · function

```
boost::asio::execution_context::service::key::key()
```

AST · строки 337–337

```
337 Инициализирует — : type_info_(0), id_(0)
337 Пустое тело функции.
```

<a id="sym-1616312"></a>

## boost::asio::execution_context::service_maker::make

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 356 · prototype

```
void boost::asio::execution_context::service_maker::make(execution_context & context) const
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616313"></a>

## boost::asio::execution_context::service_maker::~service_maker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 360 · prototype

```
BOOST_ASIO_DECL boost::asio::execution_context::service_maker::~service_maker()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1616314"></a>

## boost::asio::service_already_exists::service_already_exists

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 369 · prototype

```
BOOST_ASIO_DECL boost::asio::service_already_exists::service_already_exists()
```

Реализация для этой записи пока не установлена.

<a id="sym-1616315"></a>

## boost::asio::invalid_service_owner::invalid_service_owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 378 · prototype

```
BOOST_ASIO_DECL boost::asio::invalid_service_owner::invalid_service_owner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1616316"></a>

## boost::asio::detail::execution_context_service_base::execution_context_service_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/execution_context.hpp, строка 399 · function

```
boost::asio::detail::execution_context_service_base::execution_context_service_base(execution_context & e)
```

AST · строки 399–402

```
400 Инициализирует — : execution_context::service(e)
401 Пустое тело функции.
```

<a id="sym-1616317"></a>

## boost::asio::bad_executor::bad_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 41 · prototype

```
BOOST_ASIO_DECL boost::asio::bad_executor::bad_executor()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1616318"></a>

## boost::asio::bad_executor::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 44 · prototype

```
BOOST_ASIO_DECL const char * boost::asio::bad_executor::what() const
```

Комментарий исходника

```
Obtain message associated with exception.
```

<a id="sym-1616319"></a>

## boost::asio::executor::executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 53 · function

```
boost::asio::executor::executor()
```

AST · строки 53–56

```
54 Инициализирует — : impl_(0)
55 Пустое тело функции.
```

<a id="sym-1616320"></a>

## boost::asio::executor::executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 59 · function

```
boost::asio::executor::executor(nullptr_t)
```

AST · строки 59–62

```
60 Инициализирует — : impl_(0)
61 Пустое тело функции.
```

<a id="sym-1616321"></a>

## boost::asio::executor::executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 65 · function

```
boost::asio::executor::executor(const executor & other)
```

AST · строки 65–68

```
66 Инициализирует — : impl_(other.clone())
67 Пустое тело функции.
```

<a id="sym-1616322"></a>

## boost::asio::executor::executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 71 · function

```
boost::asio::executor::executor(executor && other)
```

AST · строки 71–75

```
72 Инициализирует — : impl_(other.impl_)
74 Записывает в other.impl_ значение 0
```

<a id="sym-1616323"></a>

## boost::asio::executor::executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 79 · prototype

```
boost::asio::executor::executor(Executor e)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617442)

Комментарий исходника

```
Construct a polymorphic wrapper for the specified executor.
```

<a id="sym-1616324"></a>

## boost::asio::executor::executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 83 · function

```
boost::asio::executor::executor(std::nothrow_t,const executor & other)
```

AST · строки 83–86

```
84 Инициализирует — : impl_(other.clone())
85 Пустое тело функции.
```

<a id="sym-1616325"></a>

## boost::asio::executor::executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 90 · function

```
boost::asio::executor::executor(std::nothrow_t,executor && other)
```

AST · строки 90–94

```
91 Инициализирует — : impl_(other.impl_)
93 Записывает в other.impl_ значение 0
```

<a id="sym-1616326"></a>

## boost::asio::executor::executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 98 · prototype

```
boost::asio::executor::executor(std::nothrow_t,Executor e)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617443)

Комментарий исходника

```
Construct a polymorphic wrapper for the specified executor.
```

<a id="sym-1616327"></a>

## boost::asio::executor::executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 103 · prototype

```
boost::asio::executor::executor(allocator_arg_t,const Allocator & a,Executor e)
```

[Разбор связанной реализации](symbols-1618.md#sym-1617444)

Комментарий исходника

```
Allocator-aware constructor to create a polymorphic wrapper for the
specified executor.
```

<a id="sym-1616328"></a>

## boost::asio::executor::~executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 106 · function

```
boost::asio::executor::~executor()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает destroy()
```

<a id="sym-1616329"></a>

## boost::asio::executor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 112 · function

```
executor & boost::asio::executor::operator =(const executor & other)
```

Границы Ctags · строки 112–117

```
114 Вызывает destroy()
115 Записывает в impl_ значение other.clone()
116 Возвращает *this
```

<a id="sym-1616330"></a>

## boost::asio::executor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 120 · function

```
executor & boost::asio::executor::operator =(executor && other)
```

Границы Ctags · строки 120–126

```
122 Вызывает destroy()
123 Записывает в impl_ значение other.impl_
124 Записывает в other.impl_ значение 0
125 Возвращает *this
```

<a id="sym-1616331"></a>

## boost::asio::executor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 129 · function

```
executor & boost::asio::executor::operator =(nullptr_t)
```

Границы Ctags · строки 129–134

```
131 Вызывает destroy()
132 Записывает в impl_ значение 0
133 Возвращает *this
```

<a id="sym-1616332"></a>

## boost::asio::executor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 139 · function

```
executor & boost::asio::executor::operator =(Executor && e)
```

Границы Ctags · строки 139–146

```
141 Объявляет — executor tmp(static_cast<Executor&&>(e));
142 Вызывает destroy()
143 Записывает в impl_ значение tmp.impl_
144 Записывает в tmp.impl_ значение 0
145 Возвращает *this
```

<a id="sym-1616333"></a>

## boost::asio::executor::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 149 · function

```
execution_context & boost::asio::executor::context() const
```

Границы Ctags · строки 149–152

```
151 Возвращает get_impl()->context()
```

<a id="sym-1616334"></a>

## boost::asio::executor::on_work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 155 · function

```
void boost::asio::executor::on_work_started() const
```

AST · строки 155–158

```
157 Вызывает get_impl()->on_work_started()
```

<a id="sym-1616335"></a>

## boost::asio::executor::on_work_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 161 · function

```
void boost::asio::executor::on_work_finished() const
```

AST · строки 161–164

```
163 Вызывает get_impl()->on_work_finished()
```

<a id="sym-1616336"></a>

## boost::asio::executor::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 180 · prototype

```
void boost::asio::executor::dispatch(Function && f,const Allocator & a) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617445)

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

<a id="sym-1616337"></a>

## boost::asio::executor::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 196 · prototype

```
void boost::asio::executor::post(Function && f,const Allocator & a) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617446)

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

<a id="sym-1616338"></a>

## boost::asio::executor::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 212 · prototype

```
void boost::asio::executor::defer(Function && f,const Allocator & a) const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617447)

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

<a id="sym-1616339"></a>

## boost::asio::executor::unspecified_bool_true

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 216 · function

```
void boost::asio::executor::unspecified_bool_true(unspecified_bool_type_t)
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-1616340"></a>

## boost::asio::executor::operator unspecified_bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 219 · function

```
boost::asio::executor::operator unspecified_bool_type() const
```

Границы Ctags · строки 219–222

```
221 Возвращает impl_ ? &executor::unspecified_bool_true : 0
```

<a id="sym-1616341"></a>

## boost::asio::executor::target_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 230 · function

```
const std::type_info & boost::asio::executor::target_type() const
```

Границы Ctags с фрагментами · строки 230–233

```
232 Возвращает impl_ ? impl_->target_type() : typeid(void)
```

<a id="sym-1616342"></a>

## boost::asio::executor::target_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 235 · function

```
const void * boost::asio::executor::target_type() const
```

AST · строки 235–238

```
237 Возвращает impl_ ? impl_->target_type() : 0
```

<a id="sym-1616343"></a>

## boost::asio::executor::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 247 · prototype

```
Executor * boost::asio::executor::target()
```

[Разбор связанной реализации](symbols-1618.md#sym-1617448)

Комментарий исходника

```
@returns If <tt>target_type() == typeid(T)</tt>, a pointer to the stored
executor target; otherwise, a null pointer.
```

<a id="sym-1616344"></a>

## boost::asio::executor::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 255 · prototype

```
const Executor * boost::asio::executor::target() const
```

[Разбор связанной реализации](symbols-1618.md#sym-1617449)

Комментарий исходника

```
@returns If <tt>target_type() == typeid(T)</tt>, a pointer to the stored
executor target; otherwise, a null pointer.
```

<a id="sym-1616345"></a>

## boost::asio::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 258 · function

```
bool boost::asio::operator ==(const executor & a,const executor & b)
```

AST · строки 258–266

```
261 Если (a.impl_ == b.impl_)
262   Возвращает true
263 Если (!a.impl_ || !b.impl_)
264   Возвращает false
265 Возвращает a.impl_->equals(b.impl_)
```

<a id="sym-1616346"></a>

## boost::asio::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 269 · function

```
bool boost::asio::operator !=(const executor & a,const executor & b)
```

AST · строки 269–273

```
272 Возвращает !(a == b)
```

<a id="sym-1616347"></a>

## boost::asio::executor::type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 287 · function

```
type_id_result_type boost::asio::executor::type_id()
```

AST · строки 287–295

```
289 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_TYPEID)
290   Возвращает typeid(T)
291   Ветка препроцессора — #else // !defined(BOOST_ASIO_NO_TYPEID)
292     Объявляет — static int unique_id;
293     Возвращает &unique_id
```

<a id="sym-1616348"></a>

## boost::asio::executor::impl_base::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 301 · prototype

```
impl_base * boost::asio::executor::impl_base::clone() const
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616349"></a>

## boost::asio::executor::impl_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 302 · prototype

```
void boost::asio::executor::impl_base::destroy()
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616350"></a>

## boost::asio::executor::impl_base::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 303 · prototype

```
execution_context & boost::asio::executor::impl_base::context()
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616351"></a>

## boost::asio::executor::impl_base::on_work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 304 · prototype

```
void boost::asio::executor::impl_base::on_work_started()
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616352"></a>

## boost::asio::executor::impl_base::on_work_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 305 · prototype

```
void boost::asio::executor::impl_base::on_work_finished()
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616353"></a>

## boost::asio::executor::impl_base::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 306 · prototype

```
void boost::asio::executor::impl_base::dispatch(function &&)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616354"></a>

## boost::asio::executor::impl_base::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 307 · prototype

```
void boost::asio::executor::impl_base::post(function &&)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616355"></a>

## boost::asio::executor::impl_base::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 308 · prototype

```
void boost::asio::executor::impl_base::defer(function &&)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616356"></a>

## boost::asio::executor::impl_base::target_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 309 · prototype

```
type_id_result_type boost::asio::executor::impl_base::target_type() const
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616357"></a>

## boost::asio::executor::impl_base::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 310 · prototype

```
void * boost::asio::executor::impl_base::target()
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616358"></a>

## boost::asio::executor::impl_base::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 311 · prototype

```
const void * boost::asio::executor::impl_base::target() const
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616359"></a>

## boost::asio::executor::impl_base::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 312 · prototype

```
bool boost::asio::executor::impl_base::equals(const impl_base * e) const
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616360"></a>

## boost::asio::executor::impl_base::impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 315 · function

```
boost::asio::executor::impl_base::impl_base(bool fast_dispatch)
```

AST · строки 315–315

```
315 Инициализирует — : fast_dispatch_(fast_dispatch)
315 Пустое тело функции.
```

<a id="sym-1616361"></a>

## boost::asio::executor::impl_base::~impl_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 316 · function

```
boost::asio::executor::impl_base::~impl_base()
```

AST · строки 316–316

```
316 Пустое тело функции.
```

<a id="sym-1616362"></a>

## boost::asio::executor::get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 324 · function

```
impl_base * boost::asio::executor::get_impl() const
```

AST · строки 324–332

```
326 Если (!impl_)
328   Объявляет — bad_executor ex;
329   Вызывает boost::asio::detail::throw_exception(ex)
331 Возвращает impl_
```

<a id="sym-1616363"></a>

## boost::asio::executor::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 335 · function

```
impl_base * boost::asio::executor::clone() const
```

AST · строки 335–338

```
337 Возвращает impl_ ? impl_->clone() : 0
```

<a id="sym-1616364"></a>

## boost::asio::executor::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor.hpp, строка 341 · function

```
void boost::asio::executor::destroy()
```

AST · строки 341–345

```
343 Если (impl_)
344   Вызывает impl_->destroy()
```

<a id="sym-1616365"></a>

## boost::asio::executor_work_guard::executor_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 53 · prototype

```
boost::asio::executor_work_guard::executor_work_guard(const executor_type & e)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1617.md#sym-1616372) · [вариант 2](symbols-1617.md#sym-1616380)

Комментарий исходника

```
Stores a copy of @c e and calls <tt>on_work_started()</tt> on it.
```

<a id="sym-1616366"></a>

## boost::asio::executor_work_guard::executor_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 56 · prototype

```
boost::asio::executor_work_guard::executor_work_guard(const executor_work_guard & other)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1617.md#sym-1616373) · [вариант 2](symbols-1617.md#sym-1616381)

Комментарий исходника

```
Copy constructor.
```

<a id="sym-1616367"></a>

## boost::asio::executor_work_guard::executor_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 59 · prototype

```
boost::asio::executor_work_guard::executor_work_guard(executor_work_guard && other)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1617.md#sym-1616374) · [вариант 2](symbols-1617.md#sym-1616382)

Комментарий исходника

```
Move constructor.
```

<a id="sym-1616368"></a>

## boost::asio::executor_work_guard::~executor_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 66 · prototype

```
boost::asio::executor_work_guard::~executor_work_guard()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1617.md#sym-1616375) · [вариант 2](symbols-1617.md#sym-1616383)

Комментарий исходника

```
Unless the object has already been reset, or is in a moved-from state,
calls <tt>on_work_finished()</tt> on the stored executor.
```

<a id="sym-1616369"></a>

## boost::asio::executor_work_guard::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 69 · prototype

```
executor_type boost::asio::executor_work_guard::get_executor() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1617.md#sym-1616376) · [вариант 2](symbols-1617.md#sym-1616384)

Комментарий исходника

```
Obtain the associated executor.
```

<a id="sym-1616370"></a>

## boost::asio::executor_work_guard::owns_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 72 · prototype

```
bool boost::asio::executor_work_guard::owns_work() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1617.md#sym-1616377) · [вариант 2](symbols-1617.md#sym-1616385)

Комментарий исходника

```
Whether the executor_work_guard object owns some outstanding work.
```

<a id="sym-1616371"></a>

## boost::asio::executor_work_guard::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 79 · prototype

```
void boost::asio::executor_work_guard::reset()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1617.md#sym-1616378) · [вариант 2](symbols-1617.md#sym-1616386)

Комментарий исходника

```
Unless the object has already been reset, or is in a moved-from state,
calls <tt>on_work_finished()</tt> on the stored executor.
```

<a id="sym-1616372"></a>

## boost::asio::executor_work_guard::executor_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 97 · function

```
boost::asio::executor_work_guard::executor_work_guard(const executor_type & e)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
#if !defined(BOOST_ASIO_NO_TS_EXECUTORS)
```

AST · строки 97–102

```
98 Инициализирует — : executor_(e), owns_(true)
101 Вызывает executor_.on_work_started()
```

<a id="sym-1616373"></a>

## boost::asio::executor_work_guard::executor_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 104 · function

```
boost::asio::executor_work_guard::executor_work_guard(const executor_work_guard & other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
#if !defined(BOOST_ASIO_NO_TS_EXECUTORS)
```

AST · строки 104–110

```
105 Инициализирует — : executor_(other.executor_), owns_(other.owns_)
108 Если (owns_)
109   Вызывает executor_.on_work_started()
```

<a id="sym-1616374"></a>

## boost::asio::executor_work_guard::executor_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 112 · function

```
boost::asio::executor_work_guard::executor_work_guard(executor_work_guard && other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
#if !defined(BOOST_ASIO_NO_TS_EXECUTORS)
```

AST · строки 112–117

```
113 Инициализирует — : executor_(static_cast<Executor&&>(other.executor_)), owns_(other.owns_)
116 Записывает в other.owns_ значение false
```

<a id="sym-1616375"></a>

## boost::asio::executor_work_guard::~executor_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 119 · function

```
boost::asio::executor_work_guard::~executor_work_guard()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
#if !defined(BOOST_ASIO_NO_TS_EXECUTORS)
```

AST · строки 119–123

```
121 Если (owns_)
122   Вызывает executor_.on_work_finished()
```

<a id="sym-1616376"></a>

## boost::asio::executor_work_guard::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 125 · function

```
executor_type boost::asio::executor_work_guard::get_executor() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
#if !defined(BOOST_ASIO_NO_TS_EXECUTORS)
```

AST · строки 125–128

```
127 Возвращает executor_
```

<a id="sym-1616377"></a>

## boost::asio::executor_work_guard::owns_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 130 · function

```
bool boost::asio::executor_work_guard::owns_work() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
#if !defined(BOOST_ASIO_NO_TS_EXECUTORS)
```

AST · строки 130–133

```
132 Возвращает owns_
```

<a id="sym-1616378"></a>

## boost::asio::executor_work_guard::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 135 · function

```
void boost::asio::executor_work_guard::reset()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
#if !defined(BOOST_ASIO_NO_TS_EXECUTORS)
```

AST · строки 135–142

```
137 Если (owns_)
139   Вызывает executor_.on_work_finished()
140   Записывает в owns_ значение false
```

<a id="sym-1616379"></a>

## boost::asio::executor_work_guard::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 146 · prototype

```
executor_work_guard & boost::asio::executor_work_guard::operator =(const executor_work_guard &)
```

Комментарий исходника

```
Disallow assignment.
```

<a id="sym-1616380"></a>

## boost::asio::executor_work_guard::executor_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 166 · function

```
boost::asio::executor_work_guard::executor_work_guard(const executor_type & e)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
```

AST · строки 166–172

```
167 Инициализирует — : executor_(e), owns_(true)
170 Операция — new (&work_) work_type(boost::asio::prefer(executor_, execution::outstanding_work.tracked))
```

<a id="sym-1616381"></a>

## boost::asio::executor_work_guard::executor_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 174 · function

```
boost::asio::executor_work_guard::executor_work_guard(const executor_work_guard & other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
```

AST · строки 174–183

```
175 Инициализирует — : executor_(other.executor_), owns_(other.owns_)
178 Если (owns_)
180   Операция — new (&work_) work_type(boost::asio::prefer(executor_, execution::outstanding_work.tracked))
```

<a id="sym-1616382"></a>

## boost::asio::executor_work_guard::executor_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 185 · function

```
boost::asio::executor_work_guard::executor_work_guard(executor_work_guard && other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
```

AST · строки 185–197

```
186 Инициализирует — : executor_(static_cast<Executor&&>(other.executor_)), owns_(other.owns_)
189 Если (owns_)
191   Операция — new (&work_) work_type( static_cast<work_type&&>( *static_cast<work_type*>( static_cast<void*>(&other.work_))))
195   Записывает в other.owns_ значение false
```

<a id="sym-1616383"></a>

## boost::asio::executor_work_guard::~executor_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 199 · function

```
boost::asio::executor_work_guard::~executor_work_guard()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
```

AST · строки 199–203

```
201 Если (owns_)
202   Вызывает static_cast<work_type*>(static_cast<void*>(&work_))->~work_type()
```

<a id="sym-1616384"></a>

## boost::asio::executor_work_guard::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 205 · function

```
executor_type boost::asio::executor_work_guard::get_executor() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
```

AST · строки 205–208

```
207 Возвращает executor_
```

<a id="sym-1616385"></a>

## boost::asio::executor_work_guard::owns_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 210 · function

```
bool boost::asio::executor_work_guard::owns_work() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
```

AST · строки 210–213

```
212 Возвращает owns_
```

<a id="sym-1616386"></a>

## boost::asio::executor_work_guard::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 215 · function

```
void boost::asio::executor_work_guard::reset()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_ASIO_EXECUTOR_WORK_GUARD_HPP
#if !defined(GENERATING_DOCUMENTATION)
```

AST · строки 215–222

```
217 Если (owns_)
219   Вызывает static_cast<work_type*>(static_cast<void*>(&work_))->~work_type()
220   Записывает в owns_ значение false
```

<a id="sym-1616387"></a>

## boost::asio::executor_work_guard::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 226 · prototype

```
executor_work_guard & boost::asio::executor_work_guard::operator =(const executor_work_guard &)
```

Комментарий исходника

```
Disallow assignment.
```

<a id="sym-1616388"></a>

## boost::asio::make_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 250 · function

```
BOOST_ASIO_NODISCARD executor_work_guard<Executor> boost::asio::make_work_guard(const Executor & ex,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 250–256

```
255 Возвращает executor_work_guard<Executor>(ex)
```

<a id="sym-1616389"></a>

## boost::asio::make_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 268 · function

```
BOOST_ASIO_NODISCARD executor_work_guard<typename ExecutionContext::executor_type> boost::asio::make_work_guard(ExecutionContext & ctx,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 268–275

```
273 Возвращает executor_work_guard<typename ExecutionContext::executor_type>( ctx.get_executor())
```

<a id="sym-1616390"></a>

## boost::asio::make_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 294 · function

```
boost::asio::make_work_guard(const T & t)
```

AST · строки 294–298

```
296 Возвращает executor_work_guard<associated_executor_t<T>>( associated_executor<T>::get(t))
```

<a id="sym-1616391"></a>

## boost::asio::make_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 315 · function

```
BOOST_ASIO_NODISCARD executor_work_guard<associated_executor_t<T,Executor>> boost::asio::make_work_guard(const T & t,const Executor & ex,constraint_t<is_executor<Executor>::value||execution::is_executor<Executor>::value>=0)
```

AST · строки 315–322

```
320 Возвращает executor_work_guard<associated_executor_t<T, Executor>>( associated_executor<T, Executor>::get(t, ex))
```

<a id="sym-1616392"></a>

## boost::asio::make_work_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/executor_work_guard.hpp, строка 339 · function

```
BOOST_ASIO_NODISCARD executor_work_guard<associated_executor_t<T,typename ExecutionContext::executor_type>> boost::asio::make_work_guard(const T & t,ExecutionContext & ctx,constraint_t<!is_executor<T>::value>=0,constraint_t<!execution::is_executor<T>::value>=0,constraint_t<!is_convertible<T &,execution_context &>::value>=0,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value>=0)
```

AST · строки 339–357

```
353 Возвращает executor_work_guard< associated_executor_t<T, typename ExecutionContext::executor_type>>( associated_executor<T, typename ExecutionContext::executor_type>::get( t, ctx.get_executor()))
```

<a id="sym-1616393"></a>

## boost::asio::experimental::as_single_t::as_single_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/as_single.hpp, строка 51 · function

```
boost::asio::experimental::as_single_t::as_single_t(default_constructor_tag=default_constructor_tag (),CompletionToken token=CompletionToken ())
```

AST · строки 51–56

```
54 Инициализирует — : token_(static_cast<CompletionToken&&>(token))
55 Пустое тело функции.
```

<a id="sym-1616394"></a>

## boost::asio::experimental::as_single_t::as_single_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/as_single.hpp, строка 60 · function

```
boost::asio::experimental::as_single_t::as_single_t(T && completion_token)
```

AST · строки 60–64

```
62 Инициализирует — : token_(static_cast<T&&>(completion_token))
63 Пустое тело функции.
```

<a id="sym-1616395"></a>

## boost::asio::experimental::as_single_t::executor_with_default::executor_with_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/as_single.hpp, строка 75 · function

```
boost::asio::experimental::as_single_t::executor_with_default::executor_with_default(const InnerExecutor & ex)
```

AST · строки 75–78

```
76 Инициализирует — : InnerExecutor(ex)
77 Пустое тело функции.
```

<a id="sym-1616396"></a>

## boost::asio::experimental::as_single_t::executor_with_default::executor_with_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/as_single.hpp, строка 83 · function

```
boost::asio::experimental::as_single_t::executor_with_default::executor_with_default(const OtherExecutor & ex,constraint_t<is_convertible<OtherExecutor,InnerExecutor>::value>=0)
```

AST · строки 83–89

```
87 Инициализирует — : InnerExecutor(ex)
88 Пустое тело функции.
```

<a id="sym-1616397"></a>

## boost::asio::experimental::as_single_t::as_default_on

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/as_single.hpp, строка 104 · function

```
decay_t<T>::rebind_executor::other boost::asio::experimental::as_single_t::as_default_on(T && object)
```

AST с фрагментами · строки 104–109

```
106 Возвращает typename decay_t<T>::template rebind_executor< executor_with_default<typename decay_t<T>::executor_type> >::other(static_cast<T&&>(object))
```

<a id="sym-1616398"></a>

## boost::asio::experimental::as_single

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/as_single.hpp, строка 120 · function

```
BOOST_ASIO_NODISCARD as_single_t<decay_t<CompletionToken>> boost::asio::experimental::as_single(CompletionToken && completion_token)
```

AST · строки 120–124

```
122 Возвращает as_single_t<decay_t<CompletionToken>>( static_cast<CompletionToken&&>(completion_token))
```

<a id="sym-1616399"></a>

## boost::asio::experimental::awaitable_operators::detail::awaitable_wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 40 · function

```
awaitable<T,Executor> boost::asio::experimental::awaitable_operators::detail::awaitable_wrap(awaitable<T,Executor> a,constraint_t<is_constructible<T>::value> * =0)
```

AST · строки 40–44

```
43 Возвращает a
```

<a id="sym-1616400"></a>

## boost::asio::experimental::awaitable_operators::detail::awaitable_wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 47 · function

```
awaitable<std::optional<T>,Executor> boost::asio::experimental::awaitable_operators::detail::awaitable_wrap(awaitable<T,Executor> a,constraint_t<!is_constructible<T>::value> * =0)
```

AST · строки 47–51

```
50 Завершает корутину — co_return std::optional<T>(co_await std::move(a));
```

<a id="sym-1616401"></a>

## boost::asio::experimental::awaitable_operators::detail::awaitable_unwrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 54 · function

```
T & boost::asio::experimental::awaitable_operators::detail::awaitable_unwrap(conditional_t<true,T,void> & r,constraint_t<is_constructible<T>::value> * =0)
```

Границы Ctags · строки 54–58

```
57 Возвращает r
```

<a id="sym-1616402"></a>

## boost::asio::experimental::awaitable_operators::detail::awaitable_unwrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 61 · function

```
T & boost::asio::experimental::awaitable_operators::detail::awaitable_unwrap(std::optional<conditional_t<true,T,void>> & r,constraint_t<!is_constructible<T>::value> * =0)
```

Границы Ctags · строки 61–65

```
64 Возвращает *r
```

<a id="sym-1616403"></a>

## boost::asio::experimental::awaitable_operators::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 75 · function

```
awaitable<void,Executor> boost::asio::experimental::awaitable_operators::operator &&(awaitable<void,Executor> t,awaitable<void,Executor> u)
```

AST · строки 75–96

```
78 Объявляет — auto ex = co_await this_coro::executor;
80 Объявляет — auto [order, ex0, ex1] = co_await make_parallel_group( co_spawn(ex, std::move(t), deferred), co_spawn(ex, std::move(u), deferred) ).async_wait( wait_for_one_error(), deferred );
89 Если (ex0 && ex1)
90   Выбрасывает исключение — throw multiple_exceptions(ex0);
91 Если (ex0)
92   Вызывает std::rethrow_exception(ex0)
93 Если (ex1)
94   Вызывает std::rethrow_exception(ex1)
95 Завершает корутину — co_return;
```

<a id="sym-1616404"></a>

## boost::asio::experimental::awaitable_operators::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 104 · function

```
awaitable<U,Executor> boost::asio::experimental::awaitable_operators::operator &&(awaitable<void,Executor> t,awaitable<U,Executor> u)
```

AST · строки 104–125

```
107 Объявляет — auto ex = co_await this_coro::executor;
109 Объявляет — auto [order, ex0, ex1, r1] = co_await make_parallel_group( co_spawn(ex, std::move(t), deferred), co_spawn(ex, detail::awaitable_wrap(std::move(u)), deferred) ).async_wait( wait_for_one_error(), deferred );
118 Если (ex0 && ex1)
119   Выбрасывает исключение — throw multiple_exceptions(ex0);
120 Если (ex0)
121   Вызывает std::rethrow_exception(ex0)
122 Если (ex1)
123   Вызывает std::rethrow_exception(ex1)
124 Завершает корутину — co_return std::move(detail::awaitable_unwrap<U>(r1));
```

<a id="sym-1616405"></a>

## boost::asio::experimental::awaitable_operators::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 133 · function

```
awaitable<T,Executor> boost::asio::experimental::awaitable_operators::operator &&(awaitable<T,Executor> t,awaitable<void,Executor> u)
```

AST · строки 133–154

```
136 Объявляет — auto ex = co_await this_coro::executor;
138 Объявляет — auto [order, ex0, r0, ex1] = co_await make_parallel_group( co_spawn(ex, detail::awaitable_wrap(std::move(t)), deferred), co_spawn(ex, std::move(u), deferred) ).async_wait( wait_for_one_error(), deferred );
147 Если (ex0 && ex1)
148   Выбрасывает исключение — throw multiple_exceptions(ex0);
149 Если (ex0)
150   Вызывает std::rethrow_exception(ex0)
151 Если (ex1)
152   Вызывает std::rethrow_exception(ex1)
153 Завершает корутину — co_return std::move(detail::awaitable_unwrap<T>(r0));
```

<a id="sym-1616406"></a>

## boost::asio::experimental::awaitable_operators::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 162 · function

```
awaitable<std::tuple<T,U>,Executor> boost::asio::experimental::awaitable_operators::operator &&(awaitable<T,Executor> t,awaitable<U,Executor> u)
```

AST · строки 162–185

```
165 Объявляет — auto ex = co_await this_coro::executor;
167 Объявляет — auto [order, ex0, r0, ex1, r1] = co_await make_parallel_group( co_spawn(ex, detail::awaitable_wrap(std::move(t)), deferred), co_spawn(ex, detail::awaitable_wrap(std::move(u)), deferred) ).async_wait( wait_for_one_error(), deferred );
176 Если (ex0 && ex1)
177   Выбрасывает исключение — throw multiple_exceptions(ex0);
178 Если (ex0)
179   Вызывает std::rethrow_exception(ex0)
180 Если (ex1)
181   Вызывает std::rethrow_exception(ex1)
182 Завершает корутину — co_return std::make_tuple( std::move(detail::awaitable_unwrap<T>(r0)), std::move(detail::awaitable_unwrap<U>(r1)));
```

<a id="sym-1616407"></a>

## boost::asio::experimental::awaitable_operators::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 193 · function

```
awaitable<std::tuple<T...,std::monostate>,Executor> boost::asio::experimental::awaitable_operators::operator &&(awaitable<std::tuple<T...>,Executor> t,awaitable<void,Executor> u)
```

AST · строки 193–214

```
196 Объявляет — auto ex = co_await this_coro::executor;
198 Объявляет — auto [order, ex0, r0, ex1, r1] = co_await make_parallel_group( co_spawn(ex, detail::awaitable_wrap(std::move(t)), deferred), co_spawn(ex, std::move(u), deferred) ).async_wait( wait_for_one_error(), deferred );
207 Если (ex0 && ex1)
208   Выбрасывает исключение — throw multiple_exceptions(ex0);
209 Если (ex0)
210   Вызывает std::rethrow_exception(ex0)
211 Если (ex1)
212   Вызывает std::rethrow_exception(ex1)
213 Завершает корутину — co_return std::move(detail::awaitable_unwrap<std::tuple<T...>>(r0));
```

<a id="sym-1616408"></a>

## boost::asio::experimental::awaitable_operators::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 222 · function

```
awaitable<std::tuple<T...,U>,Executor> boost::asio::experimental::awaitable_operators::operator &&(awaitable<std::tuple<T...>,Executor> t,awaitable<U,Executor> u)
```

AST · строки 222–245

```
225 Объявляет — auto ex = co_await this_coro::executor;
227 Объявляет — auto [order, ex0, r0, ex1, r1] = co_await make_parallel_group( co_spawn(ex, detail::awaitable_wrap(std::move(t)), deferred), co_spawn(ex, detail::awaitable_wrap(std::move(u)), deferred) ).async_wait( wait_for_one_error(), deferred );
236 Если (ex0 && ex1)
237   Выбрасывает исключение — throw multiple_exceptions(ex0);
238 Если (ex0)
239   Вызывает std::rethrow_exception(ex0)
240 Если (ex1)
241   Вызывает std::rethrow_exception(ex1)
242 Завершает корутину — co_return std::tuple_cat( std::move(detail::awaitable_unwrap<std::tuple<T...>>(r0)), std::make_tuple(std::move(detail::awaitable_unwrap<U>(r1))));
```

<a id="sym-1616409"></a>

## boost::asio::experimental::awaitable_operators::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 253 · function

```
awaitable<std::variant<std::monostate,std::monostate>,Executor> boost::asio::experimental::awaitable_operators::operator ||(awaitable<void,Executor> t,awaitable<void,Executor> u)
```

AST · строки 253–287

```
256 Объявляет — auto ex = co_await this_coro::executor;
258 Объявляет — auto [order, ex0, ex1] = co_await make_parallel_group( co_spawn(ex, std::move(t), deferred), co_spawn(ex, std::move(u), deferred) ).async_wait( wait_for_one_success(), deferred );
267 Если (order[0] == 0)
269   Если (!ex0)
270     Завершает корутину — co_return std::variant<std::monostate, std::monostate>{ std::in_place_index<0>};
272   Если (!ex1)
273     Завершает корутину — co_return std::variant<std::monostate, std::monostate>{ std::in_place_index<1>};
275   Выбрасывает исключение — throw multiple_exceptions(ex0);
277 Иначе
279   Если (!ex1)
280     Завершает корутину — co_return std::variant<std::monostate, std::monostate>{ std::in_place_index<1>};
282   Если (!ex0)
283     Завершает корутину — co_return std::variant<std::monostate, std::monostate>{ std::in_place_index<0>};
285   Выбрасывает исключение — throw multiple_exceptions(ex1);
```

<a id="sym-1616410"></a>

## boost::asio::experimental::awaitable_operators::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 295 · function

```
awaitable<std::variant<std::monostate,U>,Executor> boost::asio::experimental::awaitable_operators::operator ||(awaitable<void,Executor> t,awaitable<U,Executor> u)
```

AST · строки 295–331

```
298 Объявляет — auto ex = co_await this_coro::executor;
300 Объявляет — auto [order, ex0, ex1, r1] = co_await make_parallel_group( co_spawn(ex, std::move(t), deferred), co_spawn(ex, detail::awaitable_wrap(std::move(u)), deferred) ).async_wait( wait_for_one_success(), deferred );
309 Если (order[0] == 0)
311   Если (!ex0)
312     Завершает корутину — co_return std::variant<std::monostate, U>{ std::in_place_index<0>};
314   Если (!ex1)
315     Завершает корутину — co_return std::variant<std::monostate, U>{ std::in_place_index<1>, std::move(detail::awaitable_unwrap<U>(r1))};
318   Выбрасывает исключение — throw multiple_exceptions(ex0);
320 Иначе
322   Если (!ex1)
323     Завершает корутину — co_return std::variant<std::monostate, U>{ std::in_place_index<1>, std::move(detail::awaitable_unwrap<U>(r1))};
326   Если (!ex0)
327     Завершает корутину — co_return std::variant<std::monostate, U>{ std::in_place_index<0>};
329   Выбрасывает исключение — throw multiple_exceptions(ex1);
```

<a id="sym-1616411"></a>

## boost::asio::experimental::awaitable_operators::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 339 · function

```
awaitable<std::variant<T,std::monostate>,Executor> boost::asio::experimental::awaitable_operators::operator ||(awaitable<T,Executor> t,awaitable<void,Executor> u)
```

AST · строки 339–375

```
342 Объявляет — auto ex = co_await this_coro::executor;
344 Объявляет — auto [order, ex0, r0, ex1] = co_await make_parallel_group( co_spawn(ex, detail::awaitable_wrap(std::move(t)), deferred), co_spawn(ex, std::move(u), deferred) ).async_wait( wait_for_one_success(), deferred );
353 Если (order[0] == 0)
355   Если (!ex0)
356     Завершает корутину — co_return std::variant<T, std::monostate>{ std::in_place_index<0>, std::move(detail::awaitable_unwrap<T>(r0))};
359   Если (!ex1)
360     Завершает корутину — co_return std::variant<T, std::monostate>{ std::in_place_index<1>};
362   Выбрасывает исключение — throw multiple_exceptions(ex0);
364 Иначе
366   Если (!ex1)
367     Завершает корутину — co_return std::variant<T, std::monostate>{ std::in_place_index<1>};
369   Если (!ex0)
370     Завершает корутину — co_return std::variant<T, std::monostate>{ std::in_place_index<0>, std::move(detail::awaitable_unwrap<T>(r0))};
373   Выбрасывает исключение — throw multiple_exceptions(ex1);
```

<a id="sym-1616412"></a>

## boost::asio::experimental::awaitable_operators::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 383 · function

```
awaitable<std::variant<T,U>,Executor> boost::asio::experimental::awaitable_operators::operator ||(awaitable<T,Executor> t,awaitable<U,Executor> u)
```

AST · строки 383–421

```
386 Объявляет — auto ex = co_await this_coro::executor;
388 Объявляет — auto [order, ex0, r0, ex1, r1] = co_await make_parallel_group( co_spawn(ex, detail::awaitable_wrap(std::move(t)), deferred), co_spawn(ex, detail::awaitable_wrap(std::move(u)), deferred) ).async_wait( wait_for_one_success(), deferred );
397 Если (order[0] == 0)
399   Если (!ex0)
400     Завершает корутину — co_return std::variant<T, U>{ std::in_place_index<0>, std::move(detail::awaitable_unwrap<T>(r0))};
403   Если (!ex1)
404     Завершает корутину — co_return std::variant<T, U>{ std::in_place_index<1>, std::move(detail::awaitable_unwrap<U>(r1))};
407   Выбрасывает исключение — throw multiple_exceptions(ex0);
409 Иначе
411   Если (!ex1)
412     Завершает корутину — co_return std::variant<T, U>{ std::in_place_index<1>, std::move(detail::awaitable_unwrap<U>(r1))};
415   Если (!ex0)
416     Завершает корутину — co_return std::variant<T, U>{ std::in_place_index<0>, std::move(detail::awaitable_unwrap<T>(r0))};
419   Выбрасывает исключение — throw multiple_exceptions(ex1);
```

<a id="sym-1616413"></a>

## boost::asio::experimental::awaitable_operators::detail::widen_variant::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 429 · function

```
std::variant<T...> boost::asio::experimental::awaitable_operators::detail::widen_variant::call(SourceVariant & source)
```

AST · строки 429–438

```
431 Если (source.index() == I)
432   Возвращает std::variant<T...>{ std::in_place_index<I>, std::move(std::get<I>(source))}
434 Иначе
434   Если (I + 1 < std::variant_size_v<SourceVariant>)
435     Возвращает call<I + 1>(source)
436   Иначе
437     Выбрасывает исключение — throw std::logic_error("empty variant");
```

<a id="sym-1616414"></a>

## boost::asio::experimental::awaitable_operators::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 449 · function

```
awaitable<std::variant<T...,std::monostate>,Executor> boost::asio::experimental::awaitable_operators::operator ||(awaitable<std::variant<T...>,Executor> t,awaitable<void,Executor> u)
```

AST · строки 449–484

```
452 Объявляет — auto ex = co_await this_coro::executor;
454 Объявляет — auto [order, ex0, r0, ex1] = co_await make_parallel_group( co_spawn(ex, detail::awaitable_wrap(std::move(t)), deferred), co_spawn(ex, std::move(u), deferred) ).async_wait( wait_for_one_success(), deferred );
463 Операция — using widen = detail::widen_variant<T..., std::monostate>;
464 Если (order[0] == 0)
466   Если (!ex0)
467     Завершает корутину — co_return widen::template call<0>( detail::awaitable_unwrap<std::variant<T...>>(r0));
469   Если (!ex1)
470     Завершает корутину — co_return std::variant<T..., std::monostate>{ std::in_place_index<sizeof...(T)>};
472   Выбрасывает исключение — throw multiple_exceptions(ex0);
474 Иначе
476   Если (!ex1)
477     Завершает корутину — co_return std::variant<T..., std::monostate>{ std::in_place_index<sizeof...(T)>};
479   Если (!ex0)
480     Завершает корутину — co_return widen::template call<0>( detail::awaitable_unwrap<std::variant<T...>>(r0));
482   Выбрасывает исключение — throw multiple_exceptions(ex1);
```

<a id="sym-1616415"></a>

## boost::asio::experimental::awaitable_operators::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/awaitable_operators.hpp, строка 492 · function

```
awaitable<std::variant<T...,U>,Executor> boost::asio::experimental::awaitable_operators::operator ||(awaitable<std::variant<T...>,Executor> t,awaitable<U,Executor> u)
```

AST · строки 492–529

```
495 Объявляет — auto ex = co_await this_coro::executor;
497 Объявляет — auto [order, ex0, r0, ex1, r1] = co_await make_parallel_group( co_spawn(ex, detail::awaitable_wrap(std::move(t)), deferred), co_spawn(ex, detail::awaitable_wrap(std::move(u)), deferred) ).async_wait( wait_for_one_success(), deferred );
506 Операция — using widen = detail::widen_variant<T..., U>;
507 Если (order[0] == 0)
509   Если (!ex0)
510     Завершает корутину — co_return widen::template call<0>( detail::awaitable_unwrap<std::variant<T...>>(r0));
512   Если (!ex1)
513     Завершает корутину — co_return std::variant<T..., U>{ std::in_place_index<sizeof...(T)>, std::move(detail::awaitable_unwrap<U>(r1))};
516   Выбрасывает исключение — throw multiple_exceptions(ex0);
518 Иначе
520   Если (!ex1)
521     Завершает корутину — co_return std::variant<T..., U>{ std::in_place_index<sizeof...(T)>, std::move(detail::awaitable_unwrap<U>(r1))};
524   Если (!ex0)
525     Завершает корутину — co_return widen::template call<0>( detail::awaitable_unwrap<std::variant<T...>>(r0));
527   Выбрасывает исключение — throw multiple_exceptions(ex1);
```

<a id="sym-1616416"></a>

## boost::asio::experimental::basic_channel::do_async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 114 · function

```
decltype(async_initiate<CompletionToken,PayloadSignatures...> (declval<initiate_async_receive> (),token)) boost::asio::experimental::basic_channel::do_async_receive(boost::asio::detail::completion_payload<PayloadSignatures...> *,CompletionToken && token)
```

AST · строки 114–123

```
121 Возвращает async_initiate<CompletionToken, PayloadSignatures...>( initiate_async_receive(this), token)
```

<a id="sym-1616417"></a>

## boost::asio::experimental::basic_channel::basic_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 150 · function

```
boost::asio::experimental::basic_channel::basic_channel(const executor_type & ex,std::size_t max_buffer_size=0)
```

AST · строки 150–157

```
151 Инициализирует — : service_(&boost::asio::use_service<service_type>( basic_channel::get_context(ex))), impl_(), executor_(ex)
156 Вызывает service_->construct(impl_, max_buffer_size)
```

<a id="sym-1616418"></a>

## boost::asio::experimental::basic_channel::basic_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 171 · function

```
boost::asio::experimental::basic_channel::basic_channel(ExecutionContext & context,std::size_t max_buffer_size=0,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 171–181

```
176 Инициализирует — : service_(&boost::asio::use_service<service_type>(context)), impl_(), executor_(context.get_executor())
180 Вызывает service_->construct(impl_, max_buffer_size)
```

<a id="sym-1616419"></a>

## boost::asio::experimental::basic_channel::basic_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 192 · function

```
boost::asio::experimental::basic_channel::basic_channel(basic_channel && other)
```

AST · строки 192–197

```
193 Инициализирует — : service_(other.service_), executor_(other.executor_)
196 Вызывает service_->move_construct(impl_, other.impl_)
```

<a id="sym-1616420"></a>

## boost::asio::experimental::basic_channel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 211 · function

```
basic_channel & boost::asio::experimental::basic_channel::operator =(basic_channel && other)
```

Границы Ctags · строки 211–221

```
213 Если (this != &other)
215   Вызывает service_->move_assign(impl_, *other.service_, other.impl_)
216   Вызывает executor_.~executor_type()
217   Операция — new (&executor_) executor_type(other.executor_)
218   Записывает в service_ значение other.service_
220 Возвращает *this
```

<a id="sym-1616421"></a>

## boost::asio::experimental::basic_channel::basic_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 238 · function

```
boost::asio::experimental::basic_channel::basic_channel(basic_channel<Executor1,Traits,Signatures...> && other,constraint_t<is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 238–247

```
243 Инициализирует — : service_(other.service_), executor_(other.executor_)
246 Вызывает service_->move_construct(impl_, other.impl_)
```

<a id="sym-1616422"></a>

## boost::asio::experimental::basic_channel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 266 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_channel &> boost::asio::experimental::basic_channel::operator =(basic_channel<Executor1,Traits,Signatures...> && other)
```

AST · строки 266–276

```
268 Если (this != &other)
270   Вызывает service_->move_assign(impl_, *other.service_, other.impl_)
271   Вызывает executor_.~executor_type()
272   Операция — new (&executor_) executor_type(other.executor_)
273   Записывает в service_ значение other.service_
275 Возвращает *this
```

<a id="sym-1616423"></a>

## boost::asio::experimental::basic_channel::~basic_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 279 · function

```
boost::asio::experimental::basic_channel::~basic_channel()
```

Передаёт управление service_->destroy с аргументами impl_. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает service_->destroy(impl_)
```

<a id="sym-1616424"></a>

## boost::asio::experimental::basic_channel::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 285 · function

```
const executor_type & boost::asio::experimental::basic_channel::get_executor()
```

Границы Ctags · строки 285–288

```
287 Возвращает executor_
```

<a id="sym-1616425"></a>

## boost::asio::experimental::basic_channel::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 291 · function

```
std::size_t boost::asio::experimental::basic_channel::capacity()
```

Возвращает результат service_->capacity с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает service_->capacity(impl_)
```

<a id="sym-1616426"></a>

## boost::asio::experimental::basic_channel::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 297 · function

```
bool boost::asio::experimental::basic_channel::is_open() const
```

Возвращает результат service_->is_open с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает service_->is_open(impl_)
```

<a id="sym-1616427"></a>

## boost::asio::experimental::basic_channel::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 303 · function

```
void boost::asio::experimental::basic_channel::reset()
```

Передаёт управление service_->reset с аргументами impl_. Сам вызов записан как отдельная инструкция.

AST · строки 303–306

```
305 Вызывает service_->reset(impl_)
```

<a id="sym-1616428"></a>

## boost::asio::experimental::basic_channel::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 309 · function

```
void boost::asio::experimental::basic_channel::close()
```

Передаёт управление service_->close с аргументами impl_. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает service_->close(impl_)
```

<a id="sym-1616429"></a>

## boost::asio::experimental::basic_channel::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 320 · function

```
void boost::asio::experimental::basic_channel::cancel()
```

Передаёт управление service_->cancel с аргументами impl_. Сам вызов записан как отдельная инструкция.

AST · строки 320–323

```
322 Вызывает service_->cancel(impl_)
```

<a id="sym-1616430"></a>

## boost::asio::experimental::basic_channel::ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 326 · function

```
bool boost::asio::experimental::basic_channel::ready() const
```

Возвращает результат service_->ready с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает service_->ready(impl_)
```

<a id="sym-1616431"></a>

## boost::asio::experimental::basic_channel::try_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 340 · prototype

```
bool boost::asio::experimental::basic_channel::try_send(Args &&...args)
```

Комментарий исходника

```
Fails if the buffer is full and there are no waiting receive operations.

@returns @c true on success, @c false on failure.
```

<a id="sym-1616432"></a>

## boost::asio::experimental::basic_channel::try_send_via_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 353 · prototype

```
bool boost::asio::experimental::basic_channel::try_send_via_dispatch(Args &&...args)
```

Комментарий исходника

```
Fails if the buffer is full and there are no waiting receive operations.

The receive operation's completion handler may be called from inside this
function.

@returns @c true on success, @c false on failure.
```

<a id="sym-1616433"></a>

## boost::asio::experimental::basic_channel::try_send_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 360 · prototype

```
std::size_t boost::asio::experimental::basic_channel::try_send_n(std::size_t count,Args &&...args)
```

Комментарий исходника

```
@returns The number of messages that were sent.
```

<a id="sym-1616434"></a>

## boost::asio::experimental::basic_channel::try_send_n_via_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 371 · prototype

```
std::size_t boost::asio::experimental::basic_channel::try_send_n_via_dispatch(std::size_t count,Args &&...args)
```

Комментарий исходника

```
The receive operations' completion handlers may be called from inside this
function.

@returns The number of messages that were sent.
```

<a id="sym-1616435"></a>

## boost::asio::experimental::basic_channel::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 381 · prototype

```
auto boost::asio::experimental::basic_channel::async_send(Args &&...args,CompletionToken && token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1616436"></a>

## boost::asio::experimental::basic_channel::try_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 393 · function

```
bool boost::asio::experimental::basic_channel::try_receive(Handler && handler)
```

AST · строки 393–396

```
395 Возвращает service_->try_receive(impl_, static_cast<Handler&&>(handler))
```

<a id="sym-1616437"></a>

## boost::asio::experimental::basic_channel::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 406 · function

```
decltype(this->do_async_receive (static_cast<payload_type * > (0),static_cast<CompletionToken &&> (token))) boost::asio::experimental::basic_channel::async_receive(CompletionToken && token BOOST_ASIO_DEFAULT_COMPLETION_TOKEN (Executor))
```

Границы Ctags · строки 406–417

```
415 Возвращает this->do_async_receive(static_cast<payload_type*>(0), static_cast<CompletionToken&&>(token))
```

<a id="sym-1616438"></a>

## boost::asio::experimental::basic_channel::basic_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 421 · prototype

```
boost::asio::experimental::basic_channel::basic_channel(const basic_channel &)
```

Явное объявление · строки 421–421

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1616439"></a>

## boost::asio::experimental::basic_channel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 422 · prototype

```
basic_channel & boost::asio::experimental::basic_channel::operator =(const basic_channel &)
```

Явное объявление · строки 422–422

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1616440"></a>

## boost::asio::experimental::basic_channel::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 429 · function

```
execution_context & boost::asio::experimental::basic_channel::get_context(const T & t,enable_if_t<execution::is_executor<T>::value> * =0)
```

Возвращает результат boost::asio::query с аргументами t, execution::context. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 429–433

```
432 Возвращает boost::asio::query(t, execution::context)
```

<a id="sym-1616441"></a>

## boost::asio::experimental::basic_channel::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 437 · function

```
execution_context & boost::asio::experimental::basic_channel::get_context(const T & t,enable_if_t<!execution::is_executor<T>::value> * =0)
```

Возвращает результат t.context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 437–441

```
440 Возвращает t.context()
```

<a id="sym-1616442"></a>

## boost::asio::experimental::basic_channel::initiate_async_send::initiate_async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 448 · function

```
boost::asio::experimental::basic_channel::initiate_async_send::initiate_async_send(basic_channel * self)
```

AST · строки 448–451

```
449 Инициализирует — : self_(self)
450 Пустое тело функции.
```

<a id="sym-1616443"></a>

## boost::asio::experimental::basic_channel::initiate_async_send::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 453 · function

```
const executor_type & boost::asio::experimental::basic_channel::initiate_async_send::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 453–456

```
455 Возвращает self_->get_executor()
```

<a id="sym-1616444"></a>

## boost::asio::experimental::basic_channel::initiate_async_send::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 459 · function

```
void boost::asio::experimental::basic_channel::initiate_async_send::operator ()(SendHandler && handler,payload_type && payload) const
```

AST · строки 459–466

```
462 Объявляет — boost::asio::detail::non_const_lvalue<SendHandler> handler2(handler);
463 Вызывает self_->service_->async_send(self_->impl_, static_cast<payload_type&&>(payload), handler2.value, self_->get_executor())
```

<a id="sym-1616445"></a>

## boost::asio::experimental::basic_channel::initiate_async_receive::initiate_async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 477 · function

```
boost::asio::experimental::basic_channel::initiate_async_receive::initiate_async_receive(basic_channel * self)
```

AST · строки 477–480

```
478 Инициализирует — : self_(self)
479 Пустое тело функции.
```

<a id="sym-1616446"></a>

## boost::asio::experimental::basic_channel::initiate_async_receive::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 482 · function

```
const executor_type & boost::asio::experimental::basic_channel::initiate_async_receive::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 482–485

```
484 Возвращает self_->get_executor()
```

<a id="sym-1616447"></a>

## boost::asio::experimental::basic_channel::initiate_async_receive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_channel.hpp, строка 488 · function

```
void boost::asio::experimental::basic_channel::initiate_async_receive::operator ()(ReceiveHandler && handler) const
```

AST · строки 488–493

```
490 Объявляет — boost::asio::detail::non_const_lvalue<ReceiveHandler> handler2(handler);
491 Вызывает self_->service_->async_receive(self_->impl_, handler2.value, self_->get_executor())
```

<a id="sym-1616448"></a>

## boost::asio::experimental::basic_concurrent_channel::do_async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 114 · function

```
decltype(async_initiate<CompletionToken,PayloadSignatures...> (declval<initiate_async_receive> (),token)) boost::asio::experimental::basic_concurrent_channel::do_async_receive(boost::asio::detail::completion_payload<PayloadSignatures...> *,CompletionToken && token)
```

AST · строки 114–123

```
121 Возвращает async_initiate<CompletionToken, PayloadSignatures...>( initiate_async_receive(this), token)
```

<a id="sym-1616449"></a>

## boost::asio::experimental::basic_concurrent_channel::basic_concurrent_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 150 · function

```
boost::asio::experimental::basic_concurrent_channel::basic_concurrent_channel(const executor_type & ex,std::size_t max_buffer_size=0)
```

AST · строки 150–158

```
152 Инициализирует — : service_(&boost::asio::use_service<service_type>( basic_concurrent_channel::get_context(ex))), impl_(), executor_(ex)
157 Вызывает service_->construct(impl_, max_buffer_size)
```

<a id="sym-1616450"></a>

## boost::asio::experimental::basic_concurrent_channel::basic_concurrent_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 172 · function

```
boost::asio::experimental::basic_concurrent_channel::basic_concurrent_channel(ExecutionContext & context,std::size_t max_buffer_size=0,constraint_t<is_convertible<ExecutionContext &,execution_context &>::value,defaulted_constraint>=defaulted_constraint ())
```

AST · строки 172–183

```
178 Инициализирует — : service_(&boost::asio::use_service<service_type>(context)), impl_(), executor_(context.get_executor())
182 Вызывает service_->construct(impl_, max_buffer_size)
```

<a id="sym-1616451"></a>

## boost::asio::experimental::basic_concurrent_channel::basic_concurrent_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 196 · function

```
boost::asio::experimental::basic_concurrent_channel::basic_concurrent_channel(basic_concurrent_channel && other)
```

AST · строки 196–201

```
197 Инициализирует — : service_(other.service_), executor_(other.executor_)
200 Вызывает service_->move_construct(impl_, other.impl_)
```

<a id="sym-1616452"></a>

## boost::asio::experimental::basic_concurrent_channel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 216 · function

```
basic_concurrent_channel & boost::asio::experimental::basic_concurrent_channel::operator =(basic_concurrent_channel && other)
```

Границы Ctags · строки 216–226

```
218 Если (this != &other)
220   Вызывает service_->move_assign(impl_, *other.service_, other.impl_)
221   Вызывает executor_.~executor_type()
222   Операция — new (&executor_) executor_type(other.executor_)
223   Записывает в service_ значение other.service_
225 Возвращает *this
```

<a id="sym-1616453"></a>

## boost::asio::experimental::basic_concurrent_channel::basic_concurrent_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 244 · function

```
boost::asio::experimental::basic_concurrent_channel::basic_concurrent_channel(basic_concurrent_channel<Executor1,Traits,Signatures...> && other,constraint_t<is_convertible<Executor1,Executor>::value>=0)
```

AST · строки 244–253

```
249 Инициализирует — : service_(other.service_), executor_(other.executor_)
252 Вызывает service_->move_construct(impl_, other.impl_)
```

<a id="sym-1616454"></a>

## boost::asio::experimental::basic_concurrent_channel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 272 · function

```
constraint_t<is_convertible<Executor1,Executor>::value,basic_concurrent_channel &> boost::asio::experimental::basic_concurrent_channel::operator =(basic_concurrent_channel<Executor1,Traits,Signatures...> && other)
```

AST · строки 272–283

```
275 Если (this != &other)
277   Вызывает service_->move_assign(impl_, *other.service_, other.impl_)
278   Вызывает executor_.~executor_type()
279   Операция — new (&executor_) executor_type(other.executor_)
280   Записывает в service_ значение other.service_
282 Возвращает *this
```

<a id="sym-1616455"></a>

## boost::asio::experimental::basic_concurrent_channel::~basic_concurrent_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 286 · function

```
boost::asio::experimental::basic_concurrent_channel::~basic_concurrent_channel()
```

Передаёт управление service_->destroy с аргументами impl_. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает service_->destroy(impl_)
```

<a id="sym-1616456"></a>

## boost::asio::experimental::basic_concurrent_channel::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 292 · function

```
const executor_type & boost::asio::experimental::basic_concurrent_channel::get_executor()
```

Границы Ctags · строки 292–295

```
294 Возвращает executor_
```

<a id="sym-1616457"></a>

## boost::asio::experimental::basic_concurrent_channel::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 298 · function

```
std::size_t boost::asio::experimental::basic_concurrent_channel::capacity()
```

Возвращает результат service_->capacity с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает service_->capacity(impl_)
```

<a id="sym-1616458"></a>

## boost::asio::experimental::basic_concurrent_channel::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 304 · function

```
bool boost::asio::experimental::basic_concurrent_channel::is_open() const
```

Возвращает результат service_->is_open с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает service_->is_open(impl_)
```

<a id="sym-1616459"></a>

## boost::asio::experimental::basic_concurrent_channel::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 310 · function

```
void boost::asio::experimental::basic_concurrent_channel::reset()
```

Передаёт управление service_->reset с аргументами impl_. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает service_->reset(impl_)
```

<a id="sym-1616460"></a>

## boost::asio::experimental::basic_concurrent_channel::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 316 · function

```
void boost::asio::experimental::basic_concurrent_channel::close()
```

Передаёт управление service_->close с аргументами impl_. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает service_->close(impl_)
```

<a id="sym-1616461"></a>

## boost::asio::experimental::basic_concurrent_channel::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 327 · function

```
void boost::asio::experimental::basic_concurrent_channel::cancel()
```

Передаёт управление service_->cancel с аргументами impl_. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает service_->cancel(impl_)
```

<a id="sym-1616462"></a>

## boost::asio::experimental::basic_concurrent_channel::ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 333 · function

```
bool boost::asio::experimental::basic_concurrent_channel::ready() const
```

Возвращает результат service_->ready с аргументами impl_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–336

```
335 Возвращает service_->ready(impl_)
```

<a id="sym-1616463"></a>

## boost::asio::experimental::basic_concurrent_channel::try_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 347 · prototype

```
bool boost::asio::experimental::basic_concurrent_channel::try_send(Args &&...args)
```

Комментарий исходника

```
Fails if the buffer is full and there are no waiting receive operations.

@returns @c true on success, @c false on failure.
```

<a id="sym-1616464"></a>

## boost::asio::experimental::basic_concurrent_channel::try_send_via_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 360 · prototype

```
bool boost::asio::experimental::basic_concurrent_channel::try_send_via_dispatch(Args &&...args)
```

Комментарий исходника

```
Fails if the buffer is full and there are no waiting receive operations.

The receive operation's completion handler may be called from inside this
function.

@returns @c true on success, @c false on failure.
```

<a id="sym-1616465"></a>

## boost::asio::experimental::basic_concurrent_channel::try_send_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 367 · prototype

```
std::size_t boost::asio::experimental::basic_concurrent_channel::try_send_n(std::size_t count,Args &&...args)
```

Комментарий исходника

```
@returns The number of messages that were sent.
```

<a id="sym-1616466"></a>

## boost::asio::experimental::basic_concurrent_channel::try_send_n_via_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 378 · prototype

```
std::size_t boost::asio::experimental::basic_concurrent_channel::try_send_n_via_dispatch(std::size_t count,Args &&...args)
```

Комментарий исходника

```
The receive operations' completion handlers may be called from inside this
function.

@returns The number of messages that were sent.
```

<a id="sym-1616467"></a>

## boost::asio::experimental::basic_concurrent_channel::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 384 · prototype

```
auto boost::asio::experimental::basic_concurrent_channel::async_send(Args &&...args,CompletionToken && token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1616468"></a>

## boost::asio::experimental::basic_concurrent_channel::try_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 396 · function

```
bool boost::asio::experimental::basic_concurrent_channel::try_receive(Handler && handler)
```

AST · строки 396–399

```
398 Возвращает service_->try_receive(impl_, static_cast<Handler&&>(handler))
```

<a id="sym-1616469"></a>

## boost::asio::experimental::basic_concurrent_channel::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 404 · function

```
decltype(this->do_async_receive (static_cast<payload_type * > (0),static_cast<CompletionToken &&> (token))) boost::asio::experimental::basic_concurrent_channel::async_receive(CompletionToken && token BOOST_ASIO_DEFAULT_COMPLETION_TOKEN (Executor))
```

Границы Ctags · строки 404–415

```
413 Возвращает this->do_async_receive(static_cast<payload_type*>(0), static_cast<CompletionToken&&>(token))
```

<a id="sym-1616470"></a>

## boost::asio::experimental::basic_concurrent_channel::basic_concurrent_channel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 419 · prototype

```
boost::asio::experimental::basic_concurrent_channel::basic_concurrent_channel(const basic_concurrent_channel &)
```

Явное объявление · строки 419–419

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1616471"></a>

## boost::asio::experimental::basic_concurrent_channel::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 421 · prototype

```
basic_concurrent_channel & boost::asio::experimental::basic_concurrent_channel::operator =(const basic_concurrent_channel &)
```

Явное объявление · строки 421–421

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1616472"></a>

## boost::asio::experimental::basic_concurrent_channel::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 429 · function

```
execution_context & boost::asio::experimental::basic_concurrent_channel::get_context(const T & t,enable_if_t<execution::is_executor<T>::value> * =0)
```

Возвращает результат boost::asio::query с аргументами t, execution::context. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 429–433

```
432 Возвращает boost::asio::query(t, execution::context)
```

<a id="sym-1616473"></a>

## boost::asio::experimental::basic_concurrent_channel::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 437 · function

```
execution_context & boost::asio::experimental::basic_concurrent_channel::get_context(const T & t,enable_if_t<!execution::is_executor<T>::value> * =0)
```

Возвращает результат t.context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 437–441

```
440 Возвращает t.context()
```

<a id="sym-1616474"></a>

## boost::asio::experimental::basic_concurrent_channel::initiate_async_send::initiate_async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 448 · function

```
boost::asio::experimental::basic_concurrent_channel::initiate_async_send::initiate_async_send(basic_concurrent_channel * self)
```

AST · строки 448–451

```
449 Инициализирует — : self_(self)
450 Пустое тело функции.
```

<a id="sym-1616475"></a>

## boost::asio::experimental::basic_concurrent_channel::initiate_async_send::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 453 · function

```
const executor_type & boost::asio::experimental::basic_concurrent_channel::initiate_async_send::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 453–456

```
455 Возвращает self_->get_executor()
```

<a id="sym-1616476"></a>

## boost::asio::experimental::basic_concurrent_channel::initiate_async_send::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 459 · function

```
void boost::asio::experimental::basic_concurrent_channel::initiate_async_send::operator ()(SendHandler && handler,payload_type && payload) const
```

AST · строки 459–466

```
462 Объявляет — boost::asio::detail::non_const_lvalue<SendHandler> handler2(handler);
463 Вызывает self_->service_->async_send(self_->impl_, static_cast<payload_type&&>(payload), handler2.value, self_->get_executor())
```

<a id="sym-1616477"></a>

## boost::asio::experimental::basic_concurrent_channel::initiate_async_receive::initiate_async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 477 · function

```
boost::asio::experimental::basic_concurrent_channel::initiate_async_receive::initiate_async_receive(basic_concurrent_channel * self)
```

AST · строки 477–480

```
478 Инициализирует — : self_(self)
479 Пустое тело функции.
```

<a id="sym-1616478"></a>

## boost::asio::experimental::basic_concurrent_channel::initiate_async_receive::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 482 · function

```
const executor_type & boost::asio::experimental::basic_concurrent_channel::initiate_async_receive::get_executor() const
```

Возвращает результат self_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 482–485

```
484 Возвращает self_->get_executor()
```

<a id="sym-1616479"></a>

## boost::asio::experimental::basic_concurrent_channel::initiate_async_receive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/basic_concurrent_channel.hpp, строка 488 · function

```
void boost::asio::experimental::basic_concurrent_channel::initiate_async_receive::operator ()(ReceiveHandler && handler) const
```

AST · строки 488–493

```
490 Объявляет — boost::asio::detail::non_const_lvalue<ReceiveHandler> handler2(handler);
491 Вызывает self_->service_->async_receive(self_->impl_, handler2.value, self_->get_executor())
```

<a id="sym-1616480"></a>

## boost::asio::experimental::wait_for_all::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/cancellation_condition.hpp, строка 34 · function

```
cancellation_type_t boost::asio::experimental::wait_for_all::operator ()(Args &&...) const
```

AST · строки 34–37

```
36 Возвращает cancellation_type::none
```

<a id="sym-1616481"></a>

## boost::asio::experimental::wait_for_one::wait_for_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/cancellation_condition.hpp, строка 44 · function

```
boost::asio::experimental::wait_for_one::wait_for_one(cancellation_type_t cancel_type=cancellation_type::all)
```

AST · строки 44–48

```
46 Инициализирует — : cancel_type_(cancel_type)
47 Пустое тело функции.
```

<a id="sym-1616482"></a>

## boost::asio::experimental::wait_for_one::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/cancellation_condition.hpp, строка 51 · function

```
cancellation_type_t boost::asio::experimental::wait_for_one::operator ()(Args &&...) const
```

AST · строки 51–54

```
53 Возвращает cancel_type_
```

<a id="sym-1616483"></a>

## boost::asio::experimental::wait_for_one_success::wait_for_one_success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/cancellation_condition.hpp, строка 68 · function

```
boost::asio::experimental::wait_for_one_success::wait_for_one_success(cancellation_type_t cancel_type=cancellation_type::all)
```

AST · строки 68–72

```
70 Инициализирует — : cancel_type_(cancel_type)
71 Пустое тело функции.
```

<a id="sym-1616484"></a>

## boost::asio::experimental::wait_for_one_success::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/cancellation_condition.hpp, строка 75 · function

```
cancellation_type_t boost::asio::experimental::wait_for_one_success::operator ()() const
```

AST · строки 75–78

```
77 Возвращает cancel_type_
```

<a id="sym-1616485"></a>

## boost::asio::experimental::wait_for_one_success::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/cancellation_condition.hpp, строка 82 · function

```
constraint_t<!is_disposition<E>::value,cancellation_type_t> boost::asio::experimental::wait_for_one_success::operator ()(const E &,Args &&...) const
```

AST · строки 82–85

```
84 Возвращает cancel_type_
```

<a id="sym-1616486"></a>

## boost::asio::experimental::wait_for_one_success::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/cancellation_condition.hpp, строка 89 · function

```
constraint_t<is_disposition<E>::value,cancellation_type_t> boost::asio::experimental::wait_for_one_success::operator ()(const E & e,Args &&...) const
```

AST · строки 89–92

```
91 Возвращает e != no_error ? cancellation_type::none : cancel_type_
```

<a id="sym-1616487"></a>

## boost::asio::experimental::wait_for_one_error::wait_for_one_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/cancellation_condition.hpp, строка 106 · function

```
boost::asio::experimental::wait_for_one_error::wait_for_one_error(cancellation_type_t cancel_type=cancellation_type::all)
```

AST · строки 106–110

```
108 Инициализирует — : cancel_type_(cancel_type)
109 Пустое тело функции.
```

<a id="sym-1616488"></a>

## boost::asio::experimental::wait_for_one_error::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/cancellation_condition.hpp, строка 112 · function

```
cancellation_type_t boost::asio::experimental::wait_for_one_error::operator ()() const
```

AST · строки 112–115

```
114 Возвращает cancellation_type::none
```

<a id="sym-1616489"></a>

## boost::asio::experimental::wait_for_one_error::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/cancellation_condition.hpp, строка 119 · function

```
constraint_t<!is_disposition<E>::value,cancellation_type_t> boost::asio::experimental::wait_for_one_error::operator ()(const E &,Args &&...) const
```

AST · строки 119–122

```
121 Возвращает cancellation_type::none
```

<a id="sym-1616490"></a>

## boost::asio::experimental::wait_for_one_error::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/cancellation_condition.hpp, строка 126 · function

```
constraint_t<is_disposition<E>::value,cancellation_type_t> boost::asio::experimental::wait_for_one_error::operator ()(const E & e,Args &&...) const
```

AST · строки 126–129

```
128 Возвращает e != no_error ? cancel_type_ : cancellation_type::none
```

<a id="sym-1616491"></a>

## boost::asio::experimental::error::get_channel_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/channel_error.hpp, строка 38 · prototype

```
BOOST_ASIO_DECL const boost::system::error_category & boost::asio::experimental::error::get_channel_category()
```

Реализация для этой записи пока не установлена.

<a id="sym-1616492"></a>

## boost::asio::experimental::error::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/channel_error.hpp, строка 71 · function

```
boost::system::error_code boost::asio::experimental::error::make_error_code(channel_errors e)
```

AST · строки 71–75

```
73 Возвращает boost::system::error_code( static_cast<int>(e), get_channel_category())
```

<a id="sym-1616493"></a>

## boost::asio::experimental::channel_traits::invoke_receive_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/channel_traits.hpp, строка 62 · prototype

```
void boost::asio::experimental::channel_traits::invoke_receive_cancelled(F f)
```

Комментарий исходника

```
Invoke the specified handler with a cancellation notification.
```

<a id="sym-1616494"></a>

## boost::asio::experimental::channel_traits::invoke_receive_closed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/channel_traits.hpp, строка 69 · prototype

```
void boost::asio::experimental::channel_traits::invoke_receive_closed(F f)
```

Комментарий исходника

```
Invoke the specified handler with a closed notification.
```

<a id="sym-1616495"></a>

## boost::asio::experimental::detail::coro_spawn_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/co_spawn.hpp, строка 39 · function

```
void boost::asio::experimental::detail::coro_spawn_op::operator ()(auto & self)
```

AST · строки 39–43

```
41 Объявляет — auto op = c.async_resume(deferred);
42 Вызывает std::move(op)((prepend)(std::move(self), 0))
```

<a id="sym-1616496"></a>

## boost::asio::experimental::detail::coro_spawn_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/co_spawn.hpp, строка 45 · function

```
void boost::asio::experimental::detail::coro_spawn_op::operator ()(auto & self,int,auto...res)
```

AST · строки 45–48

```
47 Вызывает self.complete(std::move(res)...)
```

<a id="sym-1616497"></a>

## boost::asio::experimental::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/co_spawn.hpp, строка 65 · function

```
boost::asio::experimental::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr,T))
```

Границы Ctags · строки 65–73

```
69 Объявляет — auto exec = c.get_executor();
70 Возвращает async_compose<CompletionToken, void(std::exception_ptr, T)>( detail::coro_spawn_op<void, T, Executor>{std::move(c)}, token, exec)
```

<a id="sym-1616498"></a>

## boost::asio::experimental::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/co_spawn.hpp, строка 87 · function

```
boost::asio::experimental::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr,T))
```

Границы Ctags · строки 87–95

```
91 Объявляет — auto exec = c.get_executor();
92 Возвращает async_compose<CompletionToken, void(std::exception_ptr, T)>( detail::coro_spawn_op<void(), T, Executor>{std::move(c)}, token, exec)
```

<a id="sym-1616499"></a>

## boost::asio::experimental::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/co_spawn.hpp, строка 109 · function

```
boost::asio::experimental::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (T))
```

Границы Ctags · строки 109–116

```
112 Объявляет — auto exec = c.get_executor();
113 Возвращает async_compose<CompletionToken, void(T)>( detail::coro_spawn_op<void() noexcept, T, Executor>{std::move(c)}, token, exec)
```

<a id="sym-1616500"></a>

## boost::asio::experimental::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/co_spawn.hpp, строка 130 · function

```
boost::asio::experimental::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr))
```

Границы Ctags · строки 130–138

```
134 Объявляет — auto exec = c.get_executor();
135 Возвращает async_compose<CompletionToken, void(std::exception_ptr)>( detail::coro_spawn_op<void, void, Executor>{std::move(c)}, token, exec)
```

<a id="sym-1616501"></a>

## boost::asio::experimental::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/co_spawn.hpp, строка 152 · function

```
boost::asio::experimental::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (std::exception_ptr))
```

Границы Ctags · строки 152–160

```
156 Объявляет — auto exec = c.get_executor();
157 Возвращает async_compose<CompletionToken, void(std::exception_ptr)>( detail::coro_spawn_op<void(), void, Executor>{std::move(c)}, token, exec)
```

<a id="sym-1616502"></a>

## boost::asio::experimental::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/co_spawn.hpp, строка 174 · function

```
boost::asio::experimental::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void ())
```

Границы Ctags · строки 174–181

```
177 Объявляет — auto exec = c.get_executor();
178 Возвращает async_compose<CompletionToken, void()>( detail::coro_spawn_op<void() noexcept, void, Executor>{std::move(c)}, token, exec)
```

<a id="sym-1616503"></a>

## boost::asio::experimental::coro::coro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 104 · prototype

```
boost::asio::experimental::coro::coro()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1616504"></a>

## boost::asio::experimental::coro::coro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 107 · function

```
boost::asio::experimental::coro::coro(coro && lhs)
```

AST · строки 107–110

```
108 Инициализирует — : coro_(std::exchange(lhs.coro_, nullptr))
109 Пустое тело функции.
```

<a id="sym-1616505"></a>

## boost::asio::experimental::coro::coro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 112 · prototype

```
boost::asio::experimental::coro::coro(const coro &)
```

Явное объявление · строки 112–112

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1616506"></a>

## boost::asio::experimental::coro::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 115 · function

```
coro & boost::asio::experimental::coro::operator =(coro && lhs)
```

Границы Ctags · строки 115–119

```
117 Вызывает std::swap(coro_, lhs.coro_)
118 Возвращает *this
```

<a id="sym-1616507"></a>

## boost::asio::experimental::coro::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 121 · prototype

```
coro & boost::asio::experimental::coro::operator =(const coro &)
```

Явное объявление · строки 121–121

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1616508"></a>

## boost::asio::experimental::coro::~coro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 129 · function

```
boost::asio::experimental::coro::~coro()
```

AST · строки 129–162

```
131 Если (coro_ != nullptr)
133   Операция — struct destroyer { detail::coroutine_handle<promise_type> handle; destroyer(const detail::coroutine_handle<promise_type>& handle) : handle(handle) { } destroyer(destroyer&& lhs) : handle(std::exchange(lhs.handle, nullptr)) { } destroyer(const destroyer&) = delete; void operator()() {} ~destroyer() { if (handle) handle.destroy(); } }
157   Объявляет — auto handle = detail::coroutine_handle<promise_type>::from_promise(*coro_);
159   Если (handle)
160     Вызывает boost::asio::dispatch(coro_->get_executor(), destroyer{handle})
```

<a id="sym-1616509"></a>

## boost::asio::experimental::coro::~coro::destroyer::destroyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 137 · function

```
boost::asio::experimental::coro::~coro::destroyer::destroyer(const detail::coroutine_handle<promise_type> & handle)
```

AST · строки 137–139

```
138 Инициализирует — : handle(handle)
139 Пустое тело функции.
```

<a id="sym-1616510"></a>

## boost::asio::experimental::coro::~coro::destroyer::destroyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 141 · function

```
boost::asio::experimental::coro::~coro::destroyer::destroyer(destroyer && lhs)
```

AST · строки 141–144

```
142 Инициализирует — : handle(std::exchange(lhs.handle, nullptr))
143 Пустое тело функции.
```

<a id="sym-1616511"></a>

## boost::asio::experimental::coro::~coro::destroyer::destroyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 146 · prototype

```
boost::asio::experimental::coro::~coro::destroyer::destroyer(const destroyer &)
```

Явное объявление · строки 146–146

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1616512"></a>

## boost::asio::experimental::coro::~coro::destroyer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 148 · function

```
void boost::asio::experimental::coro::~coro::destroyer::operator ()()
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-1616513"></a>

## boost::asio::experimental::coro::~coro::destroyer::~destroyer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 150 · function

```
boost::asio::experimental::coro::~coro::destroyer::~destroyer()
```

AST · строки 150–154

```
152 Если (handle)
153   Вызывает handle.destroy()
```

<a id="sym-1616514"></a>

## boost::asio::experimental::coro::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 165 · function

```
executor_type boost::asio::experimental::coro::get_executor() const
```

AST · строки 165–174

```
167 Если (coro_)
168   Возвращает coro_->get_executor()
170 Если (std::is_default_constructible_v<Executor>)
171   Возвращает Executor{}
172 Иначе
173   Выбрасывает исключение — throw std::logic_error("Coroutine has no executor");
```

<a id="sym-1616515"></a>

## boost::asio::experimental::coro::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 177 · function

```
allocator_type boost::asio::experimental::coro::get_allocator() const
```

AST · строки 177–187

```
179 Если (coro_)
180   Возвращает coro_->get_allocator()
182 Если (std::is_default_constructible_v<Allocator>)
183   Возвращает Allocator{}
184 Иначе
185   Выбрасывает исключение — throw std::logic_error( "Coroutine has no available allocator without a constructed promise");
```

<a id="sym-1616516"></a>

## boost::asio::experimental::coro::async_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 201 · function

```
requires std::is_void_v<input_type> auto boost::asio::experimental::coro::async_resume(CompletionToken && token)
```

AST · строки 201–206

```
203 Возвращает async_initiate<CompletionToken, typename traits::completion_handler>( initiate_async_resume(this), token)
```

<a id="sym-1616517"></a>

## boost::asio::experimental::coro::async_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 218 · function

```
auto boost::asio::experimental::coro::async_resume(T && ip,CompletionToken && token)
```

AST · строки 218–223

```
220 Возвращает async_initiate<CompletionToken, typename traits::completion_handler>( initiate_async_resume(this), token, std::forward<T>(ip))
```

<a id="sym-1616518"></a>

## boost::asio::experimental::coro::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 226 · function

```
auto boost::asio::experimental::coro::operator co_await()
```

AST · строки 226–229

```
228 Возвращает awaitable_t{*this}
```

<a id="sym-1616519"></a>

## boost::asio::experimental::coro::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 245 · function

```
auto boost::asio::experimental::coro::operator ()(T && ip)
```

AST · строки 245–249

```
247 Возвращает detail::coro_with_arg<std::decay_t<T>, coro>{ std::forward<T>(ip), *this}
```

<a id="sym-1616520"></a>

## boost::asio::experimental::coro::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 252 · function

```
bool boost::asio::experimental::coro::is_open() const
```

AST · строки 252–262

```
254 Если (coro_)
256   Объявляет — auto handle = detail::coroutine_handle<promise_type>::from_promise(*coro_);
258   Возвращает handle && !handle.done()
260 Иначе
261   Возвращает false
```

<a id="sym-1616521"></a>

## boost::asio::experimental::coro::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 265 · function

```
boost::asio::experimental::coro::operator bool() const
```

Возвращает результат is_open без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 265–265

```
265 Возвращает is_open()
```

<a id="sym-1616522"></a>

## boost::asio::experimental::coro::coro

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/coro.hpp, строка 272 · function

```
boost::asio::experimental::coro::coro(promise_type * const cr)
```

AST · строки 272–272

```
272 Инициализирует — : coro_(cr)
272 Пустое тело функции.
```

<a id="sym-1616523"></a>

## boost::asio::experimental::detail::BOOST_ASIO_INHERIT_TRACKED_HANDLER::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 49 · function

```
void boost::asio::experimental::detail::BOOST_ASIO_INHERIT_TRACKED_HANDLER::destroy()
```

Передаёт управление func_ с аргументами this, destroy_op, 0. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает func_(this, destroy_op, 0)
```

<a id="sym-1616524"></a>

## boost::asio::experimental::detail::BOOST_ASIO_INHERIT_TRACKED_HANDLER::channel_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 67 · function

```
boost::asio::experimental::detail::BOOST_ASIO_INHERIT_TRACKED_HANDLER::channel_operation(func_type func)
```

AST · строки 67–72

```
68 Инициализирует — : next_(0), func_(func), cancellation_key_(0)
71 Пустое тело функции.
```

<a id="sym-1616525"></a>

## boost::asio::experimental::detail::BOOST_ASIO_INHERIT_TRACKED_HANDLER::~channel_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 75 · function

```
boost::asio::experimental::detail::BOOST_ASIO_INHERIT_TRACKED_HANDLER::~channel_operation()
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1616526"></a>

## boost::asio::experimental::detail::channel_operation::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 98 · function

```
boost::asio::experimental::detail::channel_operation::handler_work_base::handler_work_base(int,const Executor & ex)
```

AST · строки 98–101

```
99 Инициализирует — : executor_(boost::asio::prefer(ex, execution::outstanding_work.tracked))
100 Пустое тело функции.
```

<a id="sym-1616527"></a>

## boost::asio::experimental::detail::channel_operation::handler_work_base::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 103 · function

```
const executor_type & boost::asio::experimental::detail::channel_operation::handler_work_base::get_executor() const
```

Границы Ctags · строки 103–106

```
105 Возвращает executor_
```

<a id="sym-1616528"></a>

## boost::asio::experimental::detail::channel_operation::handler_work_base::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 109 · function

```
void boost::asio::experimental::detail::channel_operation::handler_work_base::post(const IoExecutor & io_exec,Function & function,Handler &)
```

AST · строки 109–113

```
111 Вызывает (boost::asio::detail::initiate_post_with_executor<IoExecutor>(io_exec))( static_cast<Function&&>(function))
```

<a id="sym-1616529"></a>

## boost::asio::experimental::detail::channel_operation::handler_work_base::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 116 · function

```
void boost::asio::experimental::detail::channel_operation::handler_work_base::dispatch(Function & function,Handler & handler)
```

AST · строки 116–124

```
118 Объявляет — associated_allocator_t<Handler> allocator = (get_associated_allocator)(handler);
121 Вызывает boost::asio::prefer(executor_, execution::allocator(allocator) ).execute(static_cast<Function&&>(function))
```

<a id="sym-1616530"></a>

## boost::asio::experimental::detail::channel_operation::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 147 · function

```
boost::asio::experimental::detail::channel_operation::handler_work_base::handler_work_base(int,const Executor & ex)
```

AST · строки 147–150

```
148 Инициализирует — : executor_(boost::asio::prefer(ex, execution::outstanding_work.tracked))
149 Пустое тело функции.
```

<a id="sym-1616531"></a>

## boost::asio::experimental::detail::channel_operation::handler_work_base::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 152 · function

```
const executor_type & boost::asio::experimental::detail::channel_operation::handler_work_base::get_executor() const
```

Границы Ctags · строки 152–155

```
154 Возвращает executor_
```

<a id="sym-1616532"></a>

## boost::asio::experimental::detail::channel_operation::handler_work_base::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 158 · function

```
void boost::asio::experimental::detail::channel_operation::handler_work_base::post(const IoExecutor &,Function & function,Handler & handler)
```

AST · строки 158–167

```
160 Объявляет — associated_allocator_t<Handler> allocator = (get_associated_allocator)(handler);
163 Вызывает boost::asio::prefer( boost::asio::require(executor_, execution::blocking.never), execution::allocator(allocator) ).execute(static_cast<Function&&>(function))
```

<a id="sym-1616533"></a>

## boost::asio::experimental::detail::channel_operation::handler_work_base::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 170 · function

```
void boost::asio::experimental::detail::channel_operation::handler_work_base::dispatch(Function & function,Handler & handler)
```

AST · строки 170–178

```
172 Объявляет — associated_allocator_t<Handler> allocator = (get_associated_allocator)(handler);
175 Вызывает boost::asio::prefer(executor_, execution::allocator(allocator) ).execute(static_cast<Function&&>(function))
```

<a id="sym-1616534"></a>

## boost::asio::experimental::detail::channel_operation::handler_work_base::handler_work_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 196 · function

```
boost::asio::experimental::detail::channel_operation::handler_work_base::handler_work_base(int,const Executor & ex)
```

AST · строки 196–199

```
197 Инициализирует — : work_(ex)
198 Пустое тело функции.
```

<a id="sym-1616535"></a>

## boost::asio::experimental::detail::channel_operation::handler_work_base::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 201 · function

```
executor_type boost::asio::experimental::detail::channel_operation::handler_work_base::get_executor() const
```

Возвращает результат work_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает work_.get_executor()
```

<a id="sym-1616536"></a>

## boost::asio::experimental::detail::channel_operation::handler_work_base::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 207 · function

```
void boost::asio::experimental::detail::channel_operation::handler_work_base::post(const IoExecutor &,Function & function,Handler & handler)
```

AST · строки 207–214

```
209 Объявляет — associated_allocator_t<Handler> allocator = (get_associated_allocator)(handler);
212 Вызывает work_.get_executor().post( static_cast<Function&&>(function), allocator)
```

<a id="sym-1616537"></a>

## boost::asio::experimental::detail::channel_operation::handler_work_base::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 217 · function

```
void boost::asio::experimental::detail::channel_operation::handler_work_base::dispatch(Function & function,Handler & handler)
```

AST · строки 217–224

```
219 Объявляет — associated_allocator_t<Handler> allocator = (get_associated_allocator)(handler);
222 Вызывает work_.get_executor().dispatch( static_cast<Function&&>(function), allocator)
```

<a id="sym-1616538"></a>

## boost::asio::experimental::detail::channel_operation::handler_work::handler_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 245 · function

```
boost::asio::experimental::detail::channel_operation::handler_work::handler_work(Handler & handler,const IoExecutor & io_ex)
```

AST · строки 245–249

```
246 Инициализирует — : base1_type(0, io_ex), base2_type(0, (get_associated_executor)(handler, io_ex))
248 Пустое тело функции.
```

<a id="sym-1616539"></a>

## boost::asio::experimental::detail::channel_operation::handler_work::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 252 · function

```
void boost::asio::experimental::detail::channel_operation::handler_work::post(Function & function,Handler & handler)
```

AST · строки 252–255

```
254 Вызывает base2_type::post(base1_type::get_executor(), function, handler)
```

<a id="sym-1616540"></a>

## boost::asio::experimental::detail::channel_operation::handler_work::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 258 · function

```
void boost::asio::experimental::detail::channel_operation::handler_work::dispatch(Function & function,Handler & handler)
```

Передаёт управление base2_type::dispatch с аргументами function, handler. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает base2_type::dispatch(function, handler)
```

<a id="sym-1616541"></a>

## boost::asio::experimental::detail::channel_operation::handler_work::immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 264 · function

```
void boost::asio::experimental::detail::channel_operation::handler_work::immediate(Function & function,Handler & handler,...)
```

AST · строки 264–274

```
266 Операция — typedef associated_immediate_executor_t<Handler, typename base1_type::executor_type> immediate_ex_type;
269 Объявляет — immediate_ex_type immediate_ex = (get_associated_immediate_executor)( handler, base1_type::get_executor());
272 Вызывает (boost::asio::detail::initiate_dispatch_with_executor<immediate_ex_type>( immediate_ex))(static_cast<Function&&>(function))
```

<a id="sym-1616542"></a>

## boost::asio::experimental::detail::channel_operation::handler_work::immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 277 · function

```
void boost::asio::experimental::detail::channel_operation::handler_work::immediate(Function & function,Handler &,enable_if_t<is_same<typename associated_immediate_executor<conditional_t<false,Function,Handler>,typename base1_type::executor_type>::asio_associated_immediate_executor_is_unspecialised,void>::value> *)
```

AST · строки 277–292

```
288 Вызывает (boost::asio::detail::initiate_post_with_executor< typename base1_type::executor_type>( base1_type::get_executor()))( static_cast<Function&&>(function))
```

<a id="sym-1616543"></a>

## boost::asio::experimental::detail::channel_operation::handler_work::handler_work

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 310 · function

```
boost::asio::experimental::detail::channel_operation::handler_work::handler_work(Handler &,const IoExecutor & io_ex)
```

AST · строки 310–313

```
311 Инициализирует — : base1_type(0, io_ex)
312 Пустое тело функции.
```

<a id="sym-1616544"></a>

## boost::asio::experimental::detail::channel_operation::handler_work::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 316 · function

```
void boost::asio::experimental::detail::channel_operation::handler_work::post(Function & function,Handler & handler)
```

AST · строки 316–319

```
318 Вызывает base1_type::post(base1_type::get_executor(), function, handler)
```

<a id="sym-1616545"></a>

## boost::asio::experimental::detail::channel_operation::handler_work::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 322 · function

```
void boost::asio::experimental::detail::channel_operation::handler_work::dispatch(Function & function,Handler & handler)
```

Передаёт управление base1_type::dispatch с аргументами function, handler. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает base1_type::dispatch(function, handler)
```

<a id="sym-1616546"></a>

## boost::asio::experimental::detail::channel_operation::handler_work::immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 328 · function

```
void boost::asio::experimental::detail::channel_operation::handler_work::immediate(Function & function,Handler & handler,...)
```

AST · строки 328–338

```
330 Операция — typedef associated_immediate_executor_t<Handler, typename base1_type::executor_type> immediate_ex_type;
333 Объявляет — immediate_ex_type immediate_ex = (get_associated_immediate_executor)( handler, base1_type::get_executor());
336 Вызывает (boost::asio::detail::initiate_dispatch_with_executor<immediate_ex_type>( immediate_ex))(static_cast<Function&&>(function))
```

<a id="sym-1616547"></a>

## boost::asio::experimental::detail::channel_operation::handler_work::immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_operation.hpp, строка 341 · function

```
void boost::asio::experimental::detail::channel_operation::handler_work::immediate(Function & function,Handler & handler,enable_if_t<is_same<typename associated_immediate_executor<conditional_t<false,Function,Handler>,typename base1_type::executor_type>::asio_associated_immediate_executor_is_unspecialised,void>::value> *)
```

AST · строки 341–353

```
352 Вызывает base1_type::post(base1_type::get_executor(), function, handler)
```

<a id="sym-1616548"></a>

## boost::asio::experimental::detail::channel_receive::immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_receive_op.hpp, строка 36 · function

```
void boost::asio::experimental::detail::channel_receive::immediate(Payload payload)
```

Передаёт управление func_ с аргументами this, immediate_op, &payload. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает func_(this, immediate_op, &payload)
```

<a id="sym-1616549"></a>

## boost::asio::experimental::detail::channel_receive::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_receive_op.hpp, строка 41 · function

```
void boost::asio::experimental::detail::channel_receive::post(Payload payload)
```

Передаёт управление func_ с аргументами this, post_op, &payload. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает func_(this, post_op, &payload)
```

<a id="sym-1616550"></a>

## boost::asio::experimental::detail::channel_receive::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_receive_op.hpp, строка 46 · function

```
void boost::asio::experimental::detail::channel_receive::dispatch(Payload payload)
```

Передаёт управление func_ с аргументами this, dispatch_op, &payload. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает func_(this, dispatch_op, &payload)
```

<a id="sym-1616551"></a>

## boost::asio::experimental::detail::channel_receive::channel_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_receive_op.hpp, строка 52 · function

```
boost::asio::experimental::detail::channel_receive::channel_receive(func_type func)
```

AST · строки 52–55

```
53 Инициализирует — : channel_operation(func)
54 Пустое тело функции.
```

<a id="sym-1616552"></a>

## boost::asio::experimental::detail::channel_receive_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_receive_op.hpp, строка 62 · prototype

```
boost::asio::experimental::detail::channel_receive_op::BOOST_ASIO_DEFINE_HANDLER_PTR(channel_receive_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1616553"></a>

## boost::asio::experimental::detail::channel_receive_op::channel_receive_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_receive_op.hpp, строка 65 · function

```
boost::asio::experimental::detail::channel_receive_op::channel_receive_op(Handler & handler,const IoExecutor & io_ex)
```

AST · строки 65–70

```
66 Инициализирует — : channel_receive<Payload>(&channel_receive_op::do_action), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
69 Пустое тело функции.
```

<a id="sym-1616554"></a>

## boost::asio::experimental::detail::channel_receive_op::do_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_receive_op.hpp, строка 72 · function

```
void boost::asio::experimental::detail::channel_receive_op::do_action(channel_operation * base,channel_operation::action a,void * v)
```

AST с фрагментами · строки 72–114

```
76 Объявляет — channel_receive_op* o(static_cast<channel_receive_op*>(base));
77 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
79 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
82 Объявляет — channel_operation::handler_work<Handler, IoExecutor> w( static_cast<channel_operation::handler_work<Handler, IoExecutor>&&>( o->work_));
92 Если (a != channel_operation::destroy_op)
94   Объявляет — Payload* payload = static_cast<Payload*>(v);
95   Объявляет — boost::asio::detail::completion_payload_handler<Payload, Handler> handler( static_cast<Payload&&>(*payload), o->handler_);
97   Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
98   Вызывает p.reset()
99   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN(())
100   Если (a == channel_operation::immediate_op)
101     Вызывает w.immediate(handler, handler.handler_, 0)
102   Иначе
102     Если (a == channel_operation::dispatch_op)
103       Вызывает w.dispatch(handler, handler.handler_)
104     Иначе
105       Вызывает w.post(handler, handler.handler_)
106   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
108 Иначе
110   Объявляет — boost::asio::detail::binder0<Handler> handler(o->handler_);
111   Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
112   Вызывает p.reset()
```

<a id="sym-1616555"></a>

## boost::asio::experimental::detail::channel_send_functions::try_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_functions.hpp, строка 43 · function

```
enable_if_t<is_constructible<boost::asio::detail::completion_message<R (Args...)>,int,Args2...>::value,bool> boost::asio::experimental::detail::channel_send_functions::try_send(Args2 &&...args)
```

AST · строки 43–49

```
45 Операция — typedef boost::asio::detail::completion_message<R(Args...)> message_type;
46 Объявляет — Derived* self = static_cast<Derived*>(this);
47 Возвращает self->service_->template try_send<message_type>( self->impl_, false, static_cast<Args2&&>(args)...)
```

<a id="sym-1616556"></a>

## boost::asio::experimental::detail::channel_send_functions::try_send_via_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_functions.hpp, строка 56 · function

```
enable_if_t<is_constructible<boost::asio::detail::completion_message<R (Args...)>,int,Args2...>::value,bool> boost::asio::experimental::detail::channel_send_functions::try_send_via_dispatch(Args2 &&...args)
```

AST · строки 56–62

```
58 Операция — typedef boost::asio::detail::completion_message<R(Args...)> message_type;
59 Объявляет — Derived* self = static_cast<Derived*>(this);
60 Возвращает self->service_->template try_send<message_type>( self->impl_, true, static_cast<Args2&&>(args)...)
```

<a id="sym-1616557"></a>

## boost::asio::experimental::detail::channel_send_functions::try_send_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_functions.hpp, строка 69 · function

```
enable_if_t<is_constructible<boost::asio::detail::completion_message<R (Args...)>,int,Args2...>::value,std::size_t> boost::asio::experimental::detail::channel_send_functions::try_send_n(std::size_t count,Args2 &&...args)
```

AST · строки 69–75

```
71 Операция — typedef boost::asio::detail::completion_message<R(Args...)> message_type;
72 Объявляет — Derived* self = static_cast<Derived*>(this);
73 Возвращает self->service_->template try_send_n<message_type>( self->impl_, count, false, static_cast<Args2&&>(args)...)
```

<a id="sym-1616558"></a>

## boost::asio::experimental::detail::channel_send_functions::try_send_n_via_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_functions.hpp, строка 82 · function

```
enable_if_t<is_constructible<boost::asio::detail::completion_message<R (Args...)>,int,Args2...>::value,std::size_t> boost::asio::experimental::detail::channel_send_functions::try_send_n_via_dispatch(std::size_t count,Args2 &&...args)
```

AST · строки 82–88

```
84 Операция — typedef boost::asio::detail::completion_message<R(Args...)> message_type;
85 Объявляет — Derived* self = static_cast<Derived*>(this);
86 Возвращает self->service_->template try_send_n<message_type>( self->impl_, count, true, static_cast<Args2&&>(args)...)
```

<a id="sym-1616559"></a>

## boost::asio::experimental::detail::channel_send_functions::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_functions.hpp, строка 93 · function

```
decltype(async_initiate<CompletionToken,void (boost::system::error_code)> (declval<typename conditional_t<false,CompletionToken,Derived>::initiate_async_send> (),token,declval<typename conditional_t<false,CompletionToken,Derived>::payload_type> ())) boost::asio::experimental::detail::channel_send_functions::async_send(Args...args,CompletionToken && token BOOST_ASIO_DEFAULT_COMPLETION_TOKEN (Executor))
```

AST с фрагментами · строки 93–109

```
103 Операция — typedef typename Derived::payload_type payload_type;
104 Операция — typedef boost::asio::detail::completion_message<R(Args...)> message_type;
105 Объявляет — Derived* self = static_cast<Derived*>(this);
106 Возвращает async_initiate<CompletionToken, void (boost::system::error_code)>( typename Derived::initiate_async_send(self), token, payload_type(message_type(0, static_cast<Args&&>(args)...)))
```

<a id="sym-1616560"></a>

## boost::asio::experimental::detail::channel_send_functions::try_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_functions.hpp, строка 126 · function

```
enable_if_t<is_constructible<boost::asio::detail::completion_message<R (Args...)>,int,Args2...>::value,bool> boost::asio::experimental::detail::channel_send_functions::try_send(Args2 &&...args)
```

AST · строки 126–132

```
128 Операция — typedef boost::asio::detail::completion_message<R(Args...)> message_type;
129 Объявляет — Derived* self = static_cast<Derived*>(this);
130 Возвращает self->service_->template try_send<message_type>( self->impl_, false, static_cast<Args2&&>(args)...)
```

<a id="sym-1616561"></a>

## boost::asio::experimental::detail::channel_send_functions::try_send_via_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_functions.hpp, строка 139 · function

```
enable_if_t<is_constructible<boost::asio::detail::completion_message<R (Args...)>,int,Args2...>::value,bool> boost::asio::experimental::detail::channel_send_functions::try_send_via_dispatch(Args2 &&...args)
```

AST · строки 139–145

```
141 Операция — typedef boost::asio::detail::completion_message<R(Args...)> message_type;
142 Объявляет — Derived* self = static_cast<Derived*>(this);
143 Возвращает self->service_->template try_send<message_type>( self->impl_, true, static_cast<Args2&&>(args)...)
```

<a id="sym-1616562"></a>

## boost::asio::experimental::detail::channel_send_functions::try_send_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_functions.hpp, строка 152 · function

```
enable_if_t<is_constructible<boost::asio::detail::completion_message<R (Args...)>,int,Args2...>::value,std::size_t> boost::asio::experimental::detail::channel_send_functions::try_send_n(std::size_t count,Args2 &&...args)
```

AST · строки 152–158

```
154 Операция — typedef boost::asio::detail::completion_message<R(Args...)> message_type;
155 Объявляет — Derived* self = static_cast<Derived*>(this);
156 Возвращает self->service_->template try_send_n<message_type>( self->impl_, count, false, static_cast<Args2&&>(args)...)
```

<a id="sym-1616563"></a>

## boost::asio::experimental::detail::channel_send_functions::try_send_n_via_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_functions.hpp, строка 165 · function

```
enable_if_t<is_constructible<boost::asio::detail::completion_message<R (Args...)>,int,Args2...>::value,std::size_t> boost::asio::experimental::detail::channel_send_functions::try_send_n_via_dispatch(std::size_t count,Args2 &&...args)
```

AST · строки 165–171

```
167 Операция — typedef boost::asio::detail::completion_message<R(Args...)> message_type;
168 Объявляет — Derived* self = static_cast<Derived*>(this);
169 Возвращает self->service_->template try_send_n<message_type>( self->impl_, count, true, static_cast<Args2&&>(args)...)
```

<a id="sym-1616564"></a>

## boost::asio::experimental::detail::channel_send_functions::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_functions.hpp, строка 176 · function

```
decltype(async_initiate<CompletionToken,void (boost::system::error_code)> (declval<typename conditional_t<false,CompletionToken,Derived>::initiate_async_send> (),token,declval<typename conditional_t<false,CompletionToken,Derived>::payload_type> ())) boost::asio::experimental::detail::channel_send_functions::async_send(Args...args,CompletionToken && token BOOST_ASIO_DEFAULT_COMPLETION_TOKEN (Executor))
```

AST с фрагментами · строки 176–192

```
186 Операция — typedef typename Derived::payload_type payload_type;
187 Операция — typedef boost::asio::detail::completion_message<R(Args...)> message_type;
188 Объявляет — Derived* self = static_cast<Derived*>(this);
189 Возвращает async_initiate<CompletionToken, void (boost::system::error_code)>( typename Derived::initiate_async_send(self), token, payload_type(message_type(0, static_cast<Args&&>(args)...)))
```

<a id="sym-1616565"></a>

## boost::asio::experimental::detail::channel_send::get_payload

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_op.hpp, строка 36 · function

```
Payload boost::asio::experimental::detail::channel_send::get_payload()
```

AST · строки 36–39

```
38 Возвращает static_cast<Payload&&>(payload_)
```

<a id="sym-1616566"></a>

## boost::asio::experimental::detail::channel_send::immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_op.hpp, строка 41 · function

```
void boost::asio::experimental::detail::channel_send::immediate()
```

Передаёт управление func_ с аргументами this, immediate_op, 0. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает func_(this, immediate_op, 0)
```

<a id="sym-1616567"></a>

## boost::asio::experimental::detail::channel_send::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_op.hpp, строка 46 · function

```
void boost::asio::experimental::detail::channel_send::post()
```

Передаёт управление func_ с аргументами this, post_op, 0. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает func_(this, post_op, 0)
```

<a id="sym-1616568"></a>

## boost::asio::experimental::detail::channel_send::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_op.hpp, строка 51 · function

```
void boost::asio::experimental::detail::channel_send::cancel()
```

Передаёт управление func_ с аргументами this, cancel_op, 0. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает func_(this, cancel_op, 0)
```

<a id="sym-1616569"></a>

## boost::asio::experimental::detail::channel_send::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_op.hpp, строка 56 · function

```
void boost::asio::experimental::detail::channel_send::close()
```

Передаёт управление func_ с аргументами this, close_op, 0. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает func_(this, close_op, 0)
```

<a id="sym-1616570"></a>

## boost::asio::experimental::detail::channel_send::channel_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_op.hpp, строка 62 · function

```
boost::asio::experimental::detail::channel_send::channel_send(func_type func,Payload && payload)
```

AST · строки 62–66

```
63 Инициализирует — : channel_operation(func), payload_(static_cast<Payload&&>(payload))
65 Пустое тело функции.
```

<a id="sym-1616571"></a>

## boost::asio::experimental::detail::channel_send_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_op.hpp, строка 76 · prototype

```
boost::asio::experimental::detail::channel_send_op::BOOST_ASIO_DEFINE_HANDLER_PTR(channel_send_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1616572"></a>

## boost::asio::experimental::detail::channel_send_op::channel_send_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_op.hpp, строка 78 · function

```
boost::asio::experimental::detail::channel_send_op::channel_send_op(Payload && payload,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 78–85

```
80 Инициализирует — : channel_send<Payload>(&channel_send_op::do_action, static_cast<Payload&&>(payload)), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
84 Пустое тело функции.
```

<a id="sym-1616573"></a>

## boost::asio::experimental::detail::channel_send_op::do_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_send_op.hpp, строка 87 · function

```
void boost::asio::experimental::detail::channel_send_op::do_action(channel_operation * base,channel_operation::action a,void *)
```

AST · строки 87–135

```
91 Объявляет — channel_send_op* o(static_cast<channel_send_op*>(base));
92 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
94 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
97 Объявляет — channel_operation::handler_work<Handler, IoExecutor> w( static_cast<channel_operation::handler_work<Handler, IoExecutor>&&>( o->work_));
101 Объявляет — boost::system::error_code ec;
102 Выбор ветви — switch (a)
104   Ветка channel_operation::cancel_op
105     Записывает в ec значение error::channel_cancelled
106     Выходит из ближайшего цикла или switch — break;
107   Ветка channel_operation::close_op
108     Записывает в ec значение error::channel_closed
109     Выходит из ближайшего цикла или switch — break;
110   Ветка default
111     Выходит из ближайшего цикла или switch — break;
120 Объявляет — boost::asio::detail::binder1<Handler, boost::system::error_code> handler(o->handler_, ec);
122 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
123 Вызывает p.reset()
126 Если (a != channel_operation::destroy_op)
128   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
129   Если (a == channel_operation::immediate_op)
130     Вызывает w.immediate(handler, handler.handler_, 0)
131   Иначе
132     Вызывает w.post(handler, handler.handler_)
133   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1616574"></a>

## boost::asio::experimental::detail::channel_service::base_implementation_type::base_implementation_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 57 · function

```
boost::asio::experimental::detail::channel_service::base_implementation_type::base_implementation_type()
```

AST · строки 57–64

```
58 Инициализирует — : receive_state_(block), send_state_(block), max_buffer_size_(0), next_(0), prev_(0)
63 Пустое тело функции.
```

<a id="sym-1616575"></a>

## boost::asio::experimental::detail::channel_service::channel_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 89 · prototype

```
boost::asio::experimental::detail::channel_service::channel_service(boost::asio::execution_context & ctx)
```

[Разбор связанной реализации](symbols-1617.md#sym-1616654)

Комментарий исходника

```
Constructor.
```

<a id="sym-1616576"></a>

## boost::asio::experimental::detail::channel_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 92 · prototype

```
void boost::asio::experimental::detail::channel_service::shutdown()
```

[Разбор связанной реализации](symbols-1617.md#sym-1616655)

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1616577"></a>

## boost::asio::experimental::detail::channel_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 95 · prototype

```
void boost::asio::experimental::detail::channel_service::construct(base_implementation_type & impl,std::size_t max_buffer_size)
```

Комментарий исходника

```
Construct a new channel implementation.
```

<a id="sym-1616578"></a>

## boost::asio::experimental::detail::channel_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 99 · prototype

```
void boost::asio::experimental::detail::channel_service::destroy(implementation_type<Traits,Signatures...> & impl)
```

Комментарий исходника

```
Destroy a channel implementation.
```

<a id="sym-1616579"></a>

## boost::asio::experimental::detail::channel_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 103 · prototype

```
void boost::asio::experimental::detail::channel_service::move_construct(implementation_type<Traits,Signatures...> & impl,implementation_type<Traits,Signatures...> & other_impl)
```

Комментарий исходника

```
Move-construct a new channel implementation.
```

<a id="sym-1616580"></a>

## boost::asio::experimental::detail::channel_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 108 · prototype

```
void boost::asio::experimental::detail::channel_service::move_assign(implementation_type<Traits,Signatures...> & impl,channel_service & other_service,implementation_type<Traits,Signatures...> & other_impl)
```

Комментарий исходника

```
Move-assign from another channel implementation.
```

<a id="sym-1616581"></a>

## boost::asio::experimental::detail::channel_service::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 113 · prototype

```
std::size_t boost::asio::experimental::detail::channel_service::capacity(const base_implementation_type & impl) const
```

Комментарий исходника

```
Get the capacity of the channel.
```

<a id="sym-1616582"></a>

## boost::asio::experimental::detail::channel_service::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 117 · prototype

```
bool boost::asio::experimental::detail::channel_service::is_open(const base_implementation_type & impl) const
```

Комментарий исходника

```
Determine whether the channel is open.
```

<a id="sym-1616583"></a>

## boost::asio::experimental::detail::channel_service::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 121 · prototype

```
void boost::asio::experimental::detail::channel_service::reset(implementation_type<Traits,Signatures...> & impl)
```

Комментарий исходника

```
Reset the channel to its initial state.
```

<a id="sym-1616584"></a>

## boost::asio::experimental::detail::channel_service::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 125 · prototype

```
void boost::asio::experimental::detail::channel_service::close(implementation_type<Traits,Signatures...> & impl)
```

Комментарий исходника

```
Close the channel.
```

<a id="sym-1616585"></a>

## boost::asio::experimental::detail::channel_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 129 · prototype

```
void boost::asio::experimental::detail::channel_service::cancel(implementation_type<Traits,Signatures...> & impl)
```

Комментарий исходника

```
Cancel all operations associated with the channel.
```

<a id="sym-1616586"></a>

## boost::asio::experimental::detail::channel_service::cancel_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 133 · prototype

```
void boost::asio::experimental::detail::channel_service::cancel_by_key(implementation_type<Traits,Signatures...> & impl,void * cancellation_key)
```

Комментарий исходника

```
Cancel the operation associated with the channel that has the given key.
```

<a id="sym-1616587"></a>

## boost::asio::experimental::detail::channel_service::ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 137 · prototype

```
bool boost::asio::experimental::detail::channel_service::ready(const base_implementation_type & impl) const
```

Комментарий исходника

```
Determine whether a value can be read from the channel without blocking.
```

<a id="sym-1616588"></a>

## boost::asio::experimental::detail::channel_service::try_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 142 · prototype

```
bool boost::asio::experimental::detail::channel_service::try_send(implementation_type<Traits,Signatures...> & impl,bool via_dispatch,Args &&...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1616589"></a>

## boost::asio::experimental::detail::channel_service::try_send_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 148 · prototype

```
std::size_t boost::asio::experimental::detail::channel_service::try_send_n(implementation_type<Traits,Signatures...> & impl,std::size_t count,bool via_dispatch,Args &&...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1616590"></a>

## boost::asio::experimental::detail::channel_service::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 154 · function

```
void boost::asio::experimental::detail::channel_service::async_send(implementation_type<Traits,Signatures...> & impl,typename implementation_type<Traits,Signatures...>::payload_type && payload,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 154–184

```
159 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
163 Операция — typedef channel_send_op< typename implementation_type<Traits, Signatures...>::payload_type, Handler, IoExecutor> op;
166 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
168 Записывает в p.p значение new (p.v) op(static_cast<typename implementation_type< Traits, Signatures...>::payload_type&&>(payload), handler, io_ex)
172 Если (slot.is_connected())
174   Записывает в p.p->cancellation_key_ значение &slot.template emplace<op_cancellation<Traits, Signatures...>>( this, &impl)
179 Вызывает BOOST_ASIO_HANDLER_CREATION((this->context(), *p.p, "channel", &impl, 0, "async_send"))
182 Вызывает start_send_op(impl, p.p)
183 Записывает в p.v значение p.p = 0
```

<a id="sym-1616591"></a>

## boost::asio::experimental::detail::channel_service::try_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 188 · prototype

```
bool boost::asio::experimental::detail::channel_service::try_receive(implementation_type<Traits,Signatures...> & impl,Handler && handler)
```

Комментарий исходника

```
Synchronously receive a value from the channel.
```

<a id="sym-1616592"></a>

## boost::asio::experimental::detail::channel_service::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 194 · function

```
void boost::asio::experimental::detail::channel_service::async_receive(implementation_type<Traits,Signatures...> & impl,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 194–221

```
197 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
201 Операция — typedef channel_receive_op< typename implementation_type<Traits, Signatures...>::payload_type, Handler, IoExecutor> op;
204 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
206 Записывает в p.p значение new (p.v) op(handler, io_ex)
209 Если (slot.is_connected())
211   Записывает в p.p->cancellation_key_ значение &slot.template emplace<op_cancellation<Traits, Signatures...>>( this, &impl)
216 Вызывает BOOST_ASIO_HANDLER_CREATION((this->context(), *p.p, "channel", &impl, 0, "async_receive"))
219 Вызывает start_receive_op(impl, p.p)
220 Записывает в p.v значение p.p = 0
```

<a id="sym-1616593"></a>

## boost::asio::experimental::detail::channel_service::post_receive::post_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 228 · function

```
boost::asio::experimental::detail::channel_service::post_receive::post_receive(channel_receive<Payload> * op)
```

AST · строки 228–231

```
229 Инициализирует — : op_(op)
230 Пустое тело функции.
```

<a id="sym-1616594"></a>

## boost::asio::experimental::detail::channel_service::post_receive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 234 · function

```
void boost::asio::experimental::detail::channel_service::post_receive::operator ()(Args &&...args)
```

AST · строки 234–239

```
236 Вызывает op_->post( boost::asio::detail::completion_message<Signature>(0, static_cast<Args&&>(args)...))
```

<a id="sym-1616595"></a>

## boost::asio::experimental::detail::channel_service::base_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 245 · prototype

```
void boost::asio::experimental::detail::channel_service::base_destroy(base_implementation_type & impl)
```

Комментарий исходника

```
Destroy a base channel implementation.
```

<a id="sym-1616596"></a>

## boost::asio::experimental::detail::channel_service::start_send_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 249 · prototype

```
void boost::asio::experimental::detail::channel_service::start_send_op(implementation_type<Traits,Signatures...> & impl,channel_send<typename implementation_type<Traits,Signatures...>::payload_type> * send_op)
```

Комментарий исходника

```
Helper function to start an asynchronous put operation.
```

<a id="sym-1616597"></a>

## boost::asio::experimental::detail::channel_service::start_receive_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 255 · prototype

```
void boost::asio::experimental::detail::channel_service::start_receive_op(implementation_type<Traits,Signatures...> & impl,channel_receive<typename implementation_type<Traits,Signatures...>::payload_type> * receive_op)
```

Комментарий исходника

```
Helper function to start an asynchronous get operation.
```

<a id="sym-1616598"></a>

## boost::asio::experimental::detail::channel_service::op_cancellation::op_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 264 · function

```
boost::asio::experimental::detail::channel_service::op_cancellation::op_cancellation(channel_service * s,implementation_type<Traits,Signatures...> * impl)
```

AST · строки 264–269

```
266 Инициализирует — : service_(s), impl_(impl)
268 Пустое тело функции.
```

<a id="sym-1616599"></a>

## boost::asio::experimental::detail::channel_service::op_cancellation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 271 · function

```
void boost::asio::experimental::detail::channel_service::op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 271–280

```
273 Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
278   Вызывает service_->cancel_by_key(*impl_, this)
```

<a id="sym-1616600"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_move_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 338 · function

```
void boost::asio::experimental::detail::channel_service::implementation_type::buffer_move_from(implementation_type & other)
```

AST · строки 338–344

```
340 Записывает в buffer_ значение static_cast< typename traits_type::template container<payload_type>::type&&>( other.buffer_)
343 Вызывает other.buffer_clear()
```

<a id="sym-1616601"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 347 · function

```
std::size_t boost::asio::experimental::detail::channel_service::implementation_type::buffer_size() const
```

Возвращает результат buffer_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает buffer_.size()
```

<a id="sym-1616602"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 353 · function

```
void boost::asio::experimental::detail::channel_service::implementation_type::buffer_push(payload_type payload)
```

AST · строки 353–356

```
355 Вызывает buffer_.push_back(static_cast<payload_type&&>(payload))
```

<a id="sym-1616603"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_push_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 359 · function

```
std::size_t boost::asio::experimental::detail::channel_service::implementation_type::buffer_push_n(std::size_t count,payload_type payload)
```

AST · строки 359–365

```
361 Объявляет — std::size_t i = 0;
362 Цикл — for (; i < count && buffer_.size() < this->max_buffer_size_; ++i)
363   Вызывает buffer_.push_back(payload)
364 Возвращает i
```

<a id="sym-1616604"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 368 · function

```
payload_type boost::asio::experimental::detail::channel_service::implementation_type::buffer_front()
```

AST · строки 368–371

```
370 Возвращает static_cast<payload_type&&>(buffer_.front())
```

<a id="sym-1616605"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 374 · function

```
void boost::asio::experimental::detail::channel_service::implementation_type::buffer_pop()
```

Передаёт управление buffer_.pop_front без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 374–377

```
376 Вызывает buffer_.pop_front()
```

<a id="sym-1616606"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 380 · function

```
void boost::asio::experimental::detail::channel_service::implementation_type::buffer_clear()
```

Передаёт управление buffer_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 380–383

```
382 Вызывает buffer_.clear()
```

<a id="sym-1616607"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::implementation_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 435 · function

```
boost::asio::experimental::detail::channel_service::implementation_type::implementation_type()
```

AST · строки 435–438

```
436 Инициализирует — : buffer_(0)
437 Пустое тело функции.
```

<a id="sym-1616608"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_move_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 441 · function

```
void boost::asio::experimental::detail::channel_service::implementation_type::buffer_move_from(implementation_type & other)
```

AST · строки 441–445

```
443 Записывает в buffer_ значение other.buffer_
444 Записывает в other.buffer_ значение 0
```

<a id="sym-1616609"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 448 · function

```
std::size_t boost::asio::experimental::detail::channel_service::implementation_type::buffer_size() const
```

AST · строки 448–451

```
450 Возвращает buffer_
```

<a id="sym-1616610"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 454 · function

```
void boost::asio::experimental::detail::channel_service::implementation_type::buffer_push(payload_type)
```

AST · строки 454–457

```
456 Операция — ++buffer_
```

<a id="sym-1616611"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_push_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 460 · function

```
std::size_t boost::asio::experimental::detail::channel_service::implementation_type::buffer_push_n(std::size_t count,payload_type)
```

AST · строки 460–466

```
462 Объявляет — std::size_t available = this->max_buffer_size_ - buffer_;
463 Записывает в count значение (count < available) ? count : available
464 Обновляет buffer_ операцией += с count
465 Возвращает count
```

<a id="sym-1616612"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 469 · function

```
payload_type boost::asio::experimental::detail::channel_service::implementation_type::buffer_front()
```

AST · строки 469–472

```
471 Возвращает payload_type(boost::asio::detail::completion_message<R()>(0))
```

<a id="sym-1616613"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 475 · function

```
void boost::asio::experimental::detail::channel_service::implementation_type::buffer_pop()
```

AST · строки 475–478

```
477 Операция — --buffer_
```

<a id="sym-1616614"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 481 · function

```
void boost::asio::experimental::detail::channel_service::implementation_type::buffer_clear()
```

Выполняет присваивание buffer_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 481–484

```
483 Записывает в buffer_ значение 0
```

<a id="sym-1616615"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::implementation_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 538 · function

```
boost::asio::experimental::detail::channel_service::implementation_type::implementation_type()
```

AST · строки 538–542

```
539 Инициализирует — : size_(0)
541 Записывает в first_.count_ значение 0
```

<a id="sym-1616616"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_move_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 545 · function

```
void boost::asio::experimental::detail::channel_service::implementation_type::buffer_move_from(implementation_type & other)
```

AST · строки 545–555

```
547 Записывает в size_ значение other.buffer_
548 Записывает в other.size_ значение 0
549 Записывает в first_ значение other.first_
550 Записывает в other.first.count_ значение 0
551 Записывает в rest_ значение static_cast< typename traits_type::template container<buffered_value>::type&&>( other.rest_)
554 Вызывает other.buffer_clear()
```

<a id="sym-1616617"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 558 · function

```
std::size_t boost::asio::experimental::detail::channel_service::implementation_type::buffer_size() const
```

AST · строки 558–561

```
560 Возвращает size_
```

<a id="sym-1616618"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 564 · function

```
void boost::asio::experimental::detail::channel_service::implementation_type::buffer_push(payload_type payload)
```

AST · строки 564–584

```
566 Объявляет — buffered_value& last = rest_.empty() ? first_ : rest_.back();
567 Если (last.count_ == 0)
569   Объявляет — value_handler handler{last.value_};
570   Вызывает payload.receive(handler)
571   Записывает в last.count_ значение 1
573 Иначе
575   Объявляет — boost::system::error_code value{last.value_};
576   Объявляет — value_handler handler{value};
577   Вызывает payload.receive(handler)
578   Если (last.value_ == value)
579     Операция — ++last.count_
580   Иначе
581     Вызывает rest_.push_back({value, 1})
583 Операция — ++size_
```

<a id="sym-1616619"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_push_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 587 · function

```
std::size_t boost::asio::experimental::detail::channel_service::implementation_type::buffer_push_n(std::size_t count,payload_type payload)
```

AST · строки 587–611

```
589 Объявляет — std::size_t available = this->max_buffer_size_ - size_;
590 Записывает в count значение (count < available) ? count : available
591 Если (count > 0)
593   Объявляет — buffered_value& last = rest_.empty() ? first_ : rest_.back();
594   Если (last.count_ == 0)
596     Вызывает payload.receive(value_handler{last.value_})
597     Записывает в last.count_ значение count
599   Иначе
601     Объявляет — boost::system::error_code value{last.value_};
602     Вызывает payload.receive(value_handler{value})
603     Если (last.value_ == value)
604       Обновляет last.count_ операцией += с count
605     Иначе
606       Вызывает rest_.push_back({value, count})
608   Обновляет size_ операцией += с count
610 Возвращает count
```

<a id="sym-1616620"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 614 · function

```
payload_type boost::asio::experimental::detail::channel_service::implementation_type::buffer_front()
```

Возвращает результат payload_type с аргументами {0, first_.value_}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–617

```
616 Возвращает payload_type({0, first_.value_})
```

<a id="sym-1616621"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 620 · function

```
void boost::asio::experimental::detail::channel_service::implementation_type::buffer_pop()
```

AST · строки 620–628

```
622 Операция — --size_
623 Если (--first_.count_ == 0 && !rest_.empty())
625   Записывает в first_ значение rest_.front()
626   Вызывает rest_.pop_front()
```

<a id="sym-1616622"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::buffer_clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 631 · function

```
void boost::asio::experimental::detail::channel_service::implementation_type::buffer_clear()
```

AST · строки 631–636

```
633 Записывает в size_ значение 0
634 Операция — first_.count_ == 0
635 Вызывает rest_.clear()
```

<a id="sym-1616623"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::value_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 650 · function

```
void boost::asio::experimental::detail::channel_service::implementation_type::value_handler::operator ()(const boost::system::error_code & value,Args &&...)
```

Выполняет присваивание target_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 650–653

```
652 Записывает в target_ значение value
```

<a id="sym-1616624"></a>

## boost::asio::experimental::detail::channel_service::implementation_type::last_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/channel_service.hpp, строка 656 · function

```
buffered_value & boost::asio::experimental::detail::channel_service::implementation_type::last_value()
```

Границы Ctags · строки 656–659

```
658 Возвращает rest_.empty() ? first_ : rest_.back()
```

<a id="sym-1616625"></a>

## boost::asio::experimental::detail::coro_completion_handler::coro_completion_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 33 · function

```
boost::asio::experimental::detail::coro_completion_handler::coro_completion_handler(coroutine_handle<Promise> h,std::optional<std::tuple<Args...>> & result)
```

AST · строки 33–38

```
35 Инициализирует — : self(h), result(result)
37 Пустое тело функции.
```

<a id="sym-1616626"></a>

## boost::asio::experimental::detail::coro_completion_handler::coro_completion_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 40 · prototype

```
boost::asio::experimental::detail::coro_completion_handler::coro_completion_handler(coro_completion_handler &&)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1616627"></a>

## boost::asio::experimental::detail::coro_completion_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 48 · function

```
void boost::asio::experimental::detail::coro_completion_handler::operator ()(Args...args)
```

AST · строки 48–52

```
50 Вызывает result.emplace(std::move(args)...)
51 Вызывает self.resume()
```

<a id="sym-1616628"></a>

## boost::asio::experimental::detail::coro_completion_handler::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 55 · function

```
allocator_type boost::asio::experimental::detail::coro_completion_handler::get_allocator() const
```

AST · строки 55–58

```
57 Возвращает self.promise().get_allocator()
```

<a id="sym-1616629"></a>

## boost::asio::experimental::detail::coro_completion_handler::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 61 · function

```
executor_type boost::asio::experimental::detail::coro_completion_handler::get_executor() const
```

AST · строки 61–64

```
63 Возвращает self.promise().get_executor()
```

<a id="sym-1616630"></a>

## boost::asio::experimental::detail::coro_completion_handler::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 67 · function

```
cancellation_slot_type boost::asio::experimental::detail::coro_completion_handler::get_cancellation_slot() const
```

AST · строки 67–70

```
69 Возвращает self.promise().get_cancellation_slot()
```

<a id="sym-1616631"></a>

## boost::asio::experimental::detail::coro_interpret_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 89 · function

```
void boost::asio::experimental::detail::coro_interpret_result(std::tuple<> &&)
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-1616632"></a>

## boost::asio::experimental::detail::coro_interpret_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 94 · function

```
auto boost::asio::experimental::detail::coro_interpret_result(std::tuple<Args...> && args)
```

Возвращает результат std::move с аргументами args. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает std::move(args)
```

<a id="sym-1616633"></a>

## boost::asio::experimental::detail::coro_interpret_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 100 · function

```
auto boost::asio::experimental::detail::coro_interpret_result(std::tuple<std::exception_ptr,Args...> && args)
```

AST · строки 100–110

```
102 Если (std::get<0>(args))
103   Вызывает std::rethrow_exception(std::get<0>(args))
105 Возвращает std::apply( [](auto, auto&&... rest) { return std::make_tuple(std::move(rest)...); }, std::move(args))
```

<a id="sym-1616634"></a>

## boost::asio::experimental::detail::coro_interpret_result::__anoncbb8a1c30102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 107 · function

```
boost::asio::experimental::detail::coro_interpret_result::__anoncbb8a1c30102(auto, auto&&... rest)
```

Лямбда AST · строки 107–109

```
106 Захват лямбды — []
108 Возвращает std::make_tuple(std::move(rest)...)
```

<a id="sym-1616635"></a>

## boost::asio::experimental::detail::coro_interpret_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 113 · function

```
auto boost::asio::experimental::detail::coro_interpret_result(std::tuple<boost::system::error_code,Args...> && args)
```

AST · строки 113–125

```
116 Если (std::get<0>(args))
117   Вызывает boost::asio::detail::throw_exception( boost::system::system_error(std::get<0>(args)))
120 Возвращает std::apply( [](auto, auto&&... rest) { return std::make_tuple(std::move(rest)...); }, std::move(args))
```

<a id="sym-1616636"></a>

## boost::asio::experimental::detail::coro_interpret_result::__anoncbb8a1c30202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 122 · function

```
boost::asio::experimental::detail::coro_interpret_result::__anoncbb8a1c30202(auto, auto&&... rest)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — []
123 Возвращает std::make_tuple(std::move(rest)...)
```

<a id="sym-1616637"></a>

## boost::asio::experimental::detail::coro_interpret_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 128 · function

```
auto boost::asio::experimental::detail::coro_interpret_result(std::tuple<Arg> && args)
```

AST · строки 128–131

```
130 Возвращает std::get<0>(std::move(args))
```

<a id="sym-1616638"></a>

## boost::asio::experimental::detail::coro_interpret_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 134 · function

```
auto boost::asio::experimental::detail::coro_interpret_result(std::tuple<std::exception_ptr,Arg> && args)
```

AST · строки 134–139

```
136 Если (std::get<0>(args))
137   Вызывает std::rethrow_exception(std::get<0>(args))
138 Возвращает std::get<1>(std::move(args))
```

<a id="sym-1616639"></a>

## boost::asio::experimental::detail::coro_interpret_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 141 · function

```
auto boost::asio::experimental::detail::coro_interpret_result(std::tuple<boost::system::error_code> && args)
```

AST · строки 141–147

```
144 Если (std::get<0>(args))
145   Вызывает boost::asio::detail::throw_exception( boost::system::system_error(std::get<0>(args)))
```

<a id="sym-1616640"></a>

## boost::asio::experimental::detail::coro_interpret_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 149 · function

```
auto boost::asio::experimental::detail::coro_interpret_result(std::tuple<std::exception_ptr> && args)
```

AST · строки 149–153

```
151 Если (std::get<0>(args))
152   Вызывает std::rethrow_exception(std::get<0>(args))
```

<a id="sym-1616641"></a>

## boost::asio::experimental::detail::coro_interpret_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_completion_handler.hpp, строка 156 · function

```
auto boost::asio::experimental::detail::coro_interpret_result(std::tuple<boost::system::error_code,Arg> && args)
```

AST · строки 156–162

```
158 Если (std::get<0>(args))
159   Вызывает boost::asio::detail::throw_exception( boost::system::system_error(std::get<0>(args)))
161 Возвращает std::get<1>(std::move(args))
```

<a id="sym-1616642"></a>

## boost::asio::experimental::detail::allocate_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_promise_allocator.hpp, строка 26 · function

```
void * boost::asio::experimental::detail::allocate_coroutine(const std::size_t size,AllocatorType alloc_)
```

AST · строки 26–41

```
28 Операция — using alloc_type = typename std::allocator_traits<AllocatorType>::template rebind_alloc<unsigned char>;
30 Объявляет — alloc_type alloc{alloc_};
32 Объявляет — const auto align_needed = size % alignof(alloc_type);
33 Объявляет — const auto align_offset = align_needed != 0 ? alignof(alloc_type) - align_needed : 0ull;
35 Объявляет — const auto alloc_size = size + sizeof(alloc_type) + align_offset;
36 Объявляет — const auto raw = std::allocator_traits<alloc_type>::allocate(alloc, alloc_size);
38 Операция — new(raw + size + align_offset) alloc_type(std::move(alloc))
40 Возвращает raw
```

<a id="sym-1616643"></a>

## boost::asio::experimental::detail::deallocate_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_promise_allocator.hpp, строка 45 · function

```
void boost::asio::experimental::detail::deallocate_coroutine(void * raw_,const std::size_t size)
```

AST · строки 45–61

```
47 Операция — using alloc_type = typename std::allocator_traits<AllocatorType>::template rebind_alloc<unsigned char>;
50 Объявляет — const auto raw = static_cast<unsigned char *>(raw_);
52 Объявляет — const auto align_needed = size % alignof(alloc_type);
53 Объявляет — const auto align_offset = align_needed != 0 ? alignof(alloc_type) - align_needed : 0ull;
55 Объявляет — const auto alloc_size = size + sizeof(alloc_type) + align_offset;
57 Объявляет — auto alloc_p = reinterpret_cast<alloc_type *>(raw + size + align_offset);
58 Объявляет — auto alloc = std::move(*alloc_p);
59 Вызывает alloc_p->~alloc_type()
60 Вызывает std::allocator_traits<alloc_type>::deallocate(alloc, raw, alloc_size)
```

<a id="sym-1616644"></a>

## boost::asio::experimental::detail::variadic_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_promise_allocator.hpp, строка 64 · function

```
std::size_t boost::asio::experimental::detail::variadic_first(std::size_t=0u)
```

AST · строки 64–67

```
66 Возвращает std::numeric_limits<std::size_t>::max()
```

<a id="sym-1616645"></a>

## boost::asio::experimental::detail::variadic_first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_promise_allocator.hpp, строка 70 · function

```
std::size_t boost::asio::experimental::detail::variadic_first(std::size_t pos=0u)
```

AST · строки 70–76

```
72 Если (std::is_same_v<std::decay_t<First>, T>)
73   Возвращает pos
74 Иначе
75   Возвращает variadic_first<T, Args...>(pos+1)
```

<a id="sym-1616646"></a>

## boost::asio::experimental::detail::get_variadic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_promise_allocator.hpp, строка 80 · function

```
requires (Idx<=sizeof...(Args))decltype(auto) boost::asio::experimental::detail::get_variadic(First && first,Args &&...args)
```

AST · строки 80–86

```
82 Если (Idx == 0u)
83   Возвращает static_cast<First>(first)
84 Иначе
85   Возвращает get_variadic<Idx-1u>(static_cast<Args>(args)...)
```

<a id="sym-1616647"></a>

## boost::asio::experimental::detail::get_variadic

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_promise_allocator.hpp, строка 89 · prototype

```
decltype(auto) boost::asio::experimental::detail::get_variadic()
```

Реализация для этой записи пока не установлена.

<a id="sym-1616648"></a>

## boost::asio::experimental::detail::coro_promise_allocator::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_promise_allocator.hpp, строка 95 · function

```
allocator_type boost::asio::experimental::detail::coro_promise_allocator::get_allocator() const
```

AST · строки 95–95

```
95 Возвращает alloc_
```

<a id="sym-1616649"></a>

## boost::asio::experimental::detail::coro_promise_allocator::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_promise_allocator.hpp, строка 98 · function

```
void * boost::asio::experimental::detail::coro_promise_allocator::operator new(std::size_t size,Args &...args)
```

AST · строки 98–103

```
100 Возвращает allocate_coroutine(size, get_variadic<variadic_first<std::allocator_arg_t, std::decay_t<Args>...>() + 1u>(args...))
```

<a id="sym-1616650"></a>

## boost::asio::experimental::detail::coro_promise_allocator::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_promise_allocator.hpp, строка 105 · function

```
void boost::asio::experimental::detail::coro_promise_allocator::operator delete(void * raw,std::size_t size)
```

AST · строки 105–108

```
107 Вызывает deallocate_coroutine<allocator_type>(raw, size)
```

<a id="sym-1616651"></a>

## boost::asio::experimental::detail::coro_promise_allocator::coro_promise_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_promise_allocator.hpp, строка 111 · function

```
boost::asio::experimental::detail::coro_promise_allocator::coro_promise_allocator(Args &&...args)
```

AST · строки 111–116

```
112 Инициализирует — : alloc_( get_variadic<variadic_first<std::allocator_arg_t, std::decay_t<Args>...>() + 1u>(args...))
115 Пустое тело функции.
```

<a id="sym-1616652"></a>

## boost::asio::experimental::detail::coro_promise_allocator::coro_promise_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_promise_allocator.hpp, строка 128 · function

```
boost::asio::experimental::detail::coro_promise_allocator::coro_promise_allocator(Args &&...)
```

AST · строки 128–130

```
129 Пустое тело функции.
```

<a id="sym-1616653"></a>

## boost::asio::experimental::detail::coro_promise_allocator::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/coro_promise_allocator.hpp, строка 132 · function

```
allocator_type boost::asio::experimental::detail::coro_promise_allocator::get_allocator() const
```

AST · строки 132–135

```
134 Возвращает {}
```

<a id="sym-1616654"></a>

## boost::asio::experimental::detail::channel_service::channel_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 26 · function

```
boost::asio::experimental::detail::channel_service::channel_service(boost::asio::execution_context & ctx)
```

AST · строки 26–32

```
28 Инициализирует — : boost::asio::detail::execution_context_service_base<channel_service>(ctx), mutex_(), impl_list_(0)
31 Пустое тело функции.
```

<a id="sym-1616655"></a>

## boost::asio::experimental::detail::channel_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 35 · function

```
void boost::asio::experimental::detail::channel_service::shutdown()
```

AST · строки 35–46

```
38 Объявляет — boost::asio::detail::op_queue<channel_operation> ops;
39 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
40 Объявляет — base_implementation_type* impl = impl_list_;
41 Цикл с условием — while (impl)
43   Вызывает ops.push(impl->waiters_)
44   Записывает в impl значение impl->next_
```

<a id="sym-1616656"></a>

## boost::asio::experimental::detail::channel_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 49 · function

```
void boost::asio::experimental::detail::channel_service::construct(channel_service<Mutex>::base_implementation_type & impl,std::size_t max_buffer_size)
```

AST · строки 49–64

```
53 Записывает в impl.max_buffer_size_ значение max_buffer_size
54 Записывает в impl.receive_state_ значение block
55 Записывает в impl.send_state_ значение max_buffer_size ? buffer : block
58 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
59 Записывает в impl.next_ значение impl_list_
60 Записывает в impl.prev_ значение 0
61 Если (impl_list_)
62   Записывает в impl_list_->prev_ значение &impl
63 Записывает в impl_list_ значение &impl
```

<a id="sym-1616657"></a>

## boost::asio::experimental::detail::channel_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 68 · function

```
void boost::asio::experimental::detail::channel_service::destroy(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl)
```

AST · строки 68–73

```
71 Вызывает cancel(impl)
72 Вызывает base_destroy(impl)
```

<a id="sym-1616658"></a>

## boost::asio::experimental::detail::channel_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 77 · function

```
void boost::asio::experimental::detail::channel_service::move_construct(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl,channel_service<Mutex>::implementation_type<Traits,Signatures...> & other_impl)
```

AST · строки 77–96

```
82 Записывает в impl.max_buffer_size_ значение other_impl.max_buffer_size_
83 Записывает в impl.receive_state_ значение other_impl.receive_state_
84 Записывает в other_impl.receive_state_ значение block
85 Записывает в impl.send_state_ значение other_impl.send_state_
86 Записывает в other_impl.send_state_ значение other_impl.max_buffer_size_ ? buffer : block
87 Вызывает impl.buffer_move_from(other_impl)
90 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
91 Записывает в impl.next_ значение impl_list_
92 Записывает в impl.prev_ значение 0
93 Если (impl_list_)
94   Записывает в impl_list_->prev_ значение &impl
95 Записывает в impl_list_ значение &impl
```

<a id="sym-1616659"></a>

## boost::asio::experimental::detail::channel_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 100 · function

```
void boost::asio::experimental::detail::channel_service::move_assign(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl,channel_service & other_service,channel_service<Mutex>::implementation_type<Traits,Signatures...> & other_impl)
```

AST · строки 100–139

```
106 Вызывает cancel(impl)
108 Если (this != &other_service)
111   Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
112   Если (impl_list_ == &impl)
113     Записывает в impl_list_ значение impl.next_
114   Если (impl.prev_)
115     Записывает в impl.prev_->next_ значение impl.next_
116   Если (impl.next_)
117     Записывает в impl.next_->prev_ значение impl.prev_
118   Записывает в impl.next_ значение 0
119   Записывает в impl.prev_ значение 0
122 Записывает в impl.max_buffer_size_ значение other_impl.max_buffer_size_
123 Записывает в impl.receive_state_ значение other_impl.receive_state_
124 Записывает в other_impl.receive_state_ значение block
125 Записывает в impl.send_state_ значение other_impl.send_state_
126 Записывает в other_impl.send_state_ значение other_impl.max_buffer_size_ ? buffer : block
127 Вызывает impl.buffer_move_from(other_impl)
129 Если (this != &other_service)
132   Объявляет — boost::asio::detail::mutex::scoped_lock lock(other_service.mutex_);
133   Записывает в impl.next_ значение other_service.impl_list_
134   Записывает в impl.prev_ значение 0
135   Если (other_service.impl_list_)
136     Записывает в other_service.impl_list_->prev_ значение &impl
137   Записывает в other_service.impl_list_ значение &impl
```

<a id="sym-1616660"></a>

## boost::asio::experimental::detail::channel_service::base_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 142 · function

```
void boost::asio::experimental::detail::channel_service::base_destroy(channel_service<Mutex>::base_implementation_type & impl)
```

AST · строки 142–155

```
146 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
147 Если (impl_list_ == &impl)
148   Записывает в impl_list_ значение impl.next_
149 Если (impl.prev_)
150   Записывает в impl.prev_->next_ значение impl.next_
151 Если (impl.next_)
152   Записывает в impl.next_->prev_ значение impl.prev_
153 Записывает в impl.next_ значение 0
154 Записывает в impl.prev_ значение 0
```

<a id="sym-1616661"></a>

## boost::asio::experimental::detail::channel_service::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 158 · function

```
std::size_t boost::asio::experimental::detail::channel_service::capacity(const channel_service<Mutex>::base_implementation_type & impl) const
```

AST · строки 158–165

```
162 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
164 Возвращает impl.max_buffer_size_
```

<a id="sym-1616662"></a>

## boost::asio::experimental::detail::channel_service::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 168 · function

```
bool boost::asio::experimental::detail::channel_service::is_open(const channel_service<Mutex>::base_implementation_type & impl) const
```

AST · строки 168–175

```
172 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
174 Возвращает impl.send_state_ != closed
```

<a id="sym-1616663"></a>

## boost::asio::experimental::detail::channel_service::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 179 · function

```
void boost::asio::experimental::detail::channel_service::reset(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl)
```

AST · строки 179–189

```
182 Вызывает cancel(impl)
184 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
186 Записывает в impl.receive_state_ значение block
187 Записывает в impl.send_state_ значение impl.max_buffer_size_ ? buffer : block
188 Вызывает impl.buffer_clear()
```

<a id="sym-1616664"></a>

## boost::asio::experimental::detail::channel_service::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 193 · function

```
void boost::asio::experimental::detail::channel_service::close(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl)
```

AST · строки 193–218

```
196 Операция — typedef typename implementation_type<Traits, Signatures...>::traits_type traits_type;
198 Операция — typedef typename implementation_type<Traits, Signatures...>::payload_type payload_type;
201 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
203 Если (impl.receive_state_ == block)
205   Цикл с условием — while (channel_operation* op = impl.waiters_.front())
207     Вызывает impl.waiters_.pop()
208     Объявляет — traits_type::invoke_receive_closed( post_receive<payload_type, typename traits_type::receive_closed_signature>( static_cast<channel_receive<payload_type>*>(op)));
215 Записывает в impl.send_state_ значение closed
216 Если (impl.receive_state_ != buffer)
217   Записывает в impl.receive_state_ значение closed
```

<a id="sym-1616665"></a>

## boost::asio::experimental::detail::channel_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 222 · function

```
void boost::asio::experimental::detail::channel_service::cancel(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl)
```

AST · строки 222–253

```
225 Операция — typedef typename implementation_type<Traits, Signatures...>::traits_type traits_type;
227 Операция — typedef typename implementation_type<Traits, Signatures...>::payload_type payload_type;
230 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
232 Цикл с условием — while (channel_operation* op = impl.waiters_.front())
234   Если (impl.send_state_ == block)
236     Вызывает impl.waiters_.pop()
237     Вызывает static_cast<channel_send<payload_type>*>(op)->cancel()
239   Иначе
241     Вызывает impl.waiters_.pop()
242     Объявляет — traits_type::invoke_receive_cancelled( post_receive<payload_type, typename traits_type::receive_cancelled_signature>( static_cast<channel_receive<payload_type>*>(op)));
249 Если (impl.receive_state_ == waiter)
250   Записывает в impl.receive_state_ значение block
251 Если (impl.send_state_ == waiter)
252   Записывает в impl.send_state_ значение impl.max_buffer_size_ ? buffer : block
```

<a id="sym-1616666"></a>

## boost::asio::experimental::detail::channel_service::cancel_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 257 · function

```
void boost::asio::experimental::detail::channel_service::cancel_by_key(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl,void * cancellation_key)
```

AST · строки 257–302

```
261 Операция — typedef typename implementation_type<Traits, Signatures...>::traits_type traits_type;
263 Операция — typedef typename implementation_type<Traits, Signatures...>::payload_type payload_type;
266 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
268 Объявляет — boost::asio::detail::op_queue<channel_operation> other_ops;
269 Цикл с условием — while (channel_operation* op = impl.waiters_.front())
271   Если (op->cancellation_key_ == cancellation_key)
273     Если (impl.send_state_ == block)
275       Вызывает impl.waiters_.pop()
276       Вызывает static_cast<channel_send<payload_type>*>(op)->cancel()
278     Иначе
280       Вызывает impl.waiters_.pop()
281       Объявляет — traits_type::invoke_receive_cancelled( post_receive<payload_type, typename traits_type::receive_cancelled_signature>( static_cast<channel_receive<payload_type>*>(op)));
287   Иначе
289     Вызывает impl.waiters_.pop()
290     Вызывает other_ops.push(op)
293 Вызывает impl.waiters_.push(other_ops)
295 Если (impl.waiters_.empty())
297   Если (impl.receive_state_ == waiter)
298     Записывает в impl.receive_state_ значение block
299   Если (impl.send_state_ == waiter)
300     Записывает в impl.send_state_ значение impl.max_buffer_size_ ? buffer : block
```

<a id="sym-1616667"></a>

## boost::asio::experimental::detail::channel_service::ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 305 · function

```
bool boost::asio::experimental::detail::channel_service::ready(const channel_service<Mutex>::base_implementation_type & impl) const
```

AST · строки 305–312

```
309 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
311 Возвращает impl.receive_state_ != block
```

<a id="sym-1616668"></a>

## boost::asio::experimental::detail::channel_service::try_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 317 · function

```
bool boost::asio::experimental::detail::channel_service::try_send(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl,bool via_dispatch,Args &&...args)
```

AST · строки 317–361

```
321 Операция — typedef typename implementation_type<Traits, Signatures...>::payload_type payload_type;
324 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
326 Выбор ветви — switch (impl.send_state_)
328   Ветка block
330     Возвращает false
332   Ветка buffer
334     Вызывает impl.buffer_push(Message(0, static_cast<Args&&>(args)...))
335     Записывает в impl.receive_state_ значение buffer
336     Если (impl.buffer_size() == impl.max_buffer_size_)
337       Записывает в impl.send_state_ значение block
338     Возвращает true
340   Ветка waiter
342     Объявляет — payload_type payload(Message(0, static_cast<Args&&>(args)...));
343     Объявляет — channel_receive<payload_type>* receive_op = static_cast<channel_receive<payload_type>*>(impl.waiters_.front());
345     Вызывает impl.waiters_.pop()
346     Если (impl.waiters_.empty())
347       Записывает в impl.send_state_ значение impl.max_buffer_size_ ? buffer : block
348     Вызывает lock.unlock()
349     Если (via_dispatch)
350       Вызывает receive_op->dispatch(static_cast<payload_type&&>(payload))
351     Иначе
352       Вызывает receive_op->post(static_cast<payload_type&&>(payload))
353     Возвращает true
355   Ветка closed
356   Ветка default
358     Возвращает false
```

<a id="sym-1616669"></a>

## boost::asio::experimental::detail::channel_service::try_send_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 366 · function

```
std::size_t boost::asio::experimental::detail::channel_service::try_send_n(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl,std::size_t count,bool via_dispatch,Args &&...args)
```

AST · строки 366–432

```
370 Операция — typedef typename implementation_type<Traits, Signatures...>::payload_type payload_type;
373 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
375 Если (count == 0)
376   Возвращает 0
378 Выбор ветви — switch (impl.send_state_)
380   Ветка block
381     Возвращает 0
382   Ветка buffer
383   Ветка waiter
384     Выходит из ближайшего цикла или switch — break;
385   Ветка closed
386   Ветка default
387     Возвращает 0
390 Объявляет — payload_type payload(Message(0, static_cast<Args&&>(args)...));
392 Цикл — for (std::size_t i = 0; i < count; ++i)
394   Выбор ветви — switch (impl.send_state_)
396     Ветка block
398       Возвращает i
400     Ветка buffer
402       Обновляет i операцией += с impl.buffer_push_n(count - i, static_cast<payload_type&&>(payload))
404       Записывает в impl.receive_state_ значение buffer
405       Если (impl.buffer_size() == impl.max_buffer_size_)
406         Записывает в impl.send_state_ значение block
407       Возвращает i
409     Ветка waiter
411       Объявляет — channel_receive<payload_type>* receive_op = static_cast<channel_receive<payload_type>*>(impl.waiters_.front());
413       Вызывает impl.waiters_.pop()
414       Если (impl.waiters_.empty())
415         Записывает в impl.send_state_ значение impl.max_buffer_size_ ? buffer : block
416       Вызывает lock.unlock()
417       Если (via_dispatch)
418         Вызывает receive_op->dispatch(payload)
419       Иначе
420         Вызывает receive_op->post(payload)
421       Выходит из ближайшего цикла или switch — break;
423     Ветка closed
424     Ветка default
426       Возвращает i
431 Возвращает count
```

<a id="sym-1616670"></a>

## boost::asio::experimental::detail::channel_service::start_send_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 436 · function

```
void boost::asio::experimental::detail::channel_service::start_send_op(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl,channel_send<typename implementation_type<Traits,Signatures...>::payload_type> * send_op)
```

AST · строки 436–482

```
441 Операция — typedef typename implementation_type<Traits, Signatures...>::payload_type payload_type;
444 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
446 Выбор ветви — switch (impl.send_state_)
448   Ветка block
450     Вызывает impl.waiters_.push(send_op)
451     Если (impl.receive_state_ == block)
452       Записывает в impl.receive_state_ значение waiter
453     Завершает вызов без значения
455   Ветка buffer
457     Вызывает impl.buffer_push(send_op->get_payload())
458     Записывает в impl.receive_state_ значение buffer
459     Если (impl.buffer_size() == impl.max_buffer_size_)
460       Записывает в impl.send_state_ значение block
461     Вызывает send_op->immediate()
462     Выходит из ближайшего цикла или switch — break;
464   Ветка waiter
466     Объявляет — channel_receive<payload_type>* receive_op = static_cast<channel_receive<payload_type>*>(impl.waiters_.front());
468     Вызывает impl.waiters_.pop()
469     Если (impl.waiters_.empty())
470       Записывает в impl.send_state_ значение impl.max_buffer_size_ ? buffer : block
471     Вызывает receive_op->post(send_op->get_payload())
472     Вызывает send_op->immediate()
473     Выходит из ближайшего цикла или switch — break;
475   Ветка closed
476   Ветка default
478     Вызывает send_op->close()
479     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1616671"></a>

## boost::asio::experimental::detail::channel_service::try_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 486 · function

```
bool boost::asio::experimental::detail::channel_service::try_receive(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl,Handler && handler)
```

AST · строки 486–548

```
490 Операция — typedef typename implementation_type<Traits, Signatures...>::payload_type payload_type;
493 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
495 Выбор ветви — switch (impl.receive_state_)
497   Ветка block
499     Возвращает false
501   Ветка buffer
503     Объявляет — payload_type payload(impl.buffer_front());
504     Если (channel_send<payload_type>* send_op = static_cast<channel_send<payload_type>*>(impl.waiters_.front()))
507       Вызывает impl.buffer_pop()
508       Вызывает impl.buffer_push(send_op->get_payload())
509       Вызывает impl.waiters_.pop()
510       Вызывает send_op->post()
512     Иначе
514       Вызывает impl.buffer_pop()
515       Если (impl.buffer_size() == 0)
516         Записывает в impl.receive_state_ значение (impl.send_state_ == closed) ? closed : block
517       Записывает в impl.send_state_ значение (impl.send_state_ == closed) ? closed : buffer
519     Вызывает lock.unlock()
520     Объявляет — boost::asio::detail::non_const_lvalue<Handler> handler2(handler);
521     Вызывает boost::asio::detail::completion_payload_handler< payload_type, decay_t<Handler>>( static_cast<payload_type&&>(payload), handler2.value)()
524     Возвращает true
526   Ветка waiter
528     Объявляет — channel_send<payload_type>* send_op = static_cast<channel_send<payload_type>*>(impl.waiters_.front());
530     Объявляет — payload_type payload = send_op->get_payload();
531     Вызывает impl.waiters_.pop()
532     Если (impl.waiters_.front() == 0)
533       Записывает в impl.receive_state_ значение (impl.send_state_ == closed) ? closed : block
534     Вызывает send_op->post()
535     Вызывает lock.unlock()
536     Объявляет — boost::asio::detail::non_const_lvalue<Handler> handler2(handler);
537     Вызывает boost::asio::detail::completion_payload_handler< payload_type, decay_t<Handler>>( static_cast<payload_type&&>(payload), handler2.value)()
540     Возвращает true
542   Ветка closed
543   Ветка default
545     Возвращает false
```

<a id="sym-1616672"></a>

## boost::asio::experimental::detail::channel_service::start_receive_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/impl/channel_service.hpp, строка 552 · function

```
void boost::asio::experimental::detail::channel_service::start_receive_op(channel_service<Mutex>::implementation_type<Traits,Signatures...> & impl,channel_receive<typename implementation_type<Traits,Signatures...>::payload_type> * receive_op)
```

AST · строки 552–616

```
557 Операция — typedef typename implementation_type<Traits, Signatures...>::traits_type traits_type;
559 Операция — typedef typename implementation_type<Traits, Signatures...>::payload_type payload_type;
562 Объявляет — typename Mutex::scoped_lock lock(impl.mutex_);
564 Выбор ветви — switch (impl.receive_state_)
566   Ветка block
568     Вызывает impl.waiters_.push(receive_op)
569     Если (impl.send_state_ != closed)
570       Записывает в impl.send_state_ значение waiter
571     Завершает вызов без значения
573   Ветка buffer
575     Объявляет — payload_type payload( static_cast<payload_type&&>(impl.buffer_front()));
577     Если (channel_send<payload_type>* send_op = static_cast<channel_send<payload_type>*>(impl.waiters_.front()))
580       Вызывает impl.buffer_pop()
581       Вызывает impl.buffer_push(send_op->get_payload())
582       Вызывает impl.waiters_.pop()
583       Вызывает send_op->post()
585     Иначе
587       Вызывает impl.buffer_pop()
588       Если (impl.buffer_size() == 0)
589         Записывает в impl.receive_state_ значение (impl.send_state_ == closed) ? closed : block
590       Записывает в impl.send_state_ значение (impl.send_state_ == closed) ? closed : buffer
592     Вызывает receive_op->immediate(static_cast<payload_type&&>(payload))
593     Выходит из ближайшего цикла или switch — break;
595   Ветка waiter
597     Объявляет — channel_send<payload_type>* send_op = static_cast<channel_send<payload_type>*>(impl.waiters_.front());
599     Объявляет — payload_type payload = send_op->get_payload();
600     Вызывает impl.waiters_.pop()
601     Если (impl.waiters_.front() == 0)
602       Записывает в impl.receive_state_ значение (impl.send_state_ == closed) ? closed : block
603     Вызывает send_op->post()
604     Вызывает receive_op->immediate(static_cast<payload_type&&>(payload))
605     Выходит из ближайшего цикла или switch — break;
607   Ветка closed
608   Ветка default
610     Вызывает traits_type::invoke_receive_closed( post_receive<payload_type, typename traits_type::receive_closed_signature>(receive_op))
613     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1616673"></a>

## boost::asio::experimental::detail::partial_promise_base::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/partial_promise.hpp, строка 58 · function

```
void * boost::asio::experimental::detail::partial_promise_base::operator new(std::size_t size,Executor &,Token & tk,Args &...)
```

AST · строки 58–61

```
60 Возвращает allocate_coroutine<Allocator>(size, get_associated_allocator(tk))
```

<a id="sym-1616674"></a>

## boost::asio::experimental::detail::partial_promise_base::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/partial_promise.hpp, строка 63 · function

```
void boost::asio::experimental::detail::partial_promise_base::operator delete(void * raw,std::size_t size)
```

AST · строки 63–66

```
65 Вызывает deallocate_coroutine<Allocator>(raw, size)
```

<a id="sym-1616675"></a>

## boost::asio::experimental::detail::partial_promise::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/partial_promise.hpp, строка 77 · function

```
auto boost::asio::experimental::detail::partial_promise::initial_suspend()
```

AST · строки 77–80

```
79 Возвращает boost::asio::detail::suspend_always{}
```

<a id="sym-1616676"></a>

## boost::asio::experimental::detail::partial_promise::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/partial_promise.hpp, строка 82 · function

```
auto boost::asio::experimental::detail::partial_promise::final_suspend()
```

AST · строки 82–99

```
84 Операция — struct awaitable_t { partial_promise *p; constexpr bool await_ready() noexcept { return true; } auto await_suspend(boost::asio::detail::coroutine_handle<>) noexcept { p->get_return_object().handle.destroy(); } constexpr void await_resume() noexcept {} }
98 Возвращает awaitable_t{this}
```

<a id="sym-1616677"></a>

## boost::asio::experimental::detail::partial_promise::final_suspend::awaitable_t::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/partial_promise.hpp, строка 88 · function

```
bool boost::asio::experimental::detail::partial_promise::final_suspend::awaitable_t::await_ready()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–88

```
88 Возвращает true
```

<a id="sym-1616678"></a>

## boost::asio::experimental::detail::partial_promise::final_suspend::awaitable_t::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/partial_promise.hpp, строка 90 · function

```
auto boost::asio::experimental::detail::partial_promise::final_suspend::awaitable_t::await_suspend(boost::asio::detail::coroutine_handle<>)
```

AST · строки 90–93

```
92 Вызывает p->get_return_object().handle.destroy()
```

<a id="sym-1616679"></a>

## boost::asio::experimental::detail::partial_promise::final_suspend::awaitable_t::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/partial_promise.hpp, строка 95 · function

```
void boost::asio::experimental::detail::partial_promise::final_suspend::awaitable_t::await_resume()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1616680"></a>

## boost::asio::experimental::detail::partial_promise::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/partial_promise.hpp, строка 101 · function

```
void boost::asio::experimental::detail::partial_promise::return_void()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1616681"></a>

## boost::asio::experimental::detail::partial_promise::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/partial_promise.hpp, строка 103 · function

```
partial_coro boost::asio::experimental::detail::partial_promise::get_return_object()
```

AST · строки 103–106

```
105 Возвращает partial_coro{coroutine_handle<partial_promise>::from_promise(*this)}
```

<a id="sym-1616682"></a>

## boost::asio::experimental::detail::partial_promise::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/partial_promise.hpp, строка 108 · function

```
void boost::asio::experimental::detail::partial_promise::unhandled_exception()
```

Передаёт управление assert с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает assert(false)
```

<a id="sym-1616683"></a>

## boost::asio::experimental::detail::post_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/partial_promise.hpp, строка 160 · function

```
partial_coro boost::asio::experimental::detail::post_coroutine(Executor exec,CompletionToken token,Args &&...args)
```

AST · строки 160–165

```
163 Вызывает post(exec, boost::asio::append(std::move(token), std::move(args)...))
164 Завершает корутину — co_return;
```

<a id="sym-1616684"></a>

## boost::asio::experimental::detail::post_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/partial_promise.hpp, строка 169 · function

```
partial_coro boost::asio::experimental::detail::post_coroutine(Context & ctx,CompletionToken token,Args &&...args)
```

AST · строки 169–174

```
172 Вызывает post(ctx, boost::asio::append(std::move(token), std::move(args)...))
173 Завершает корутину — co_return;
```

<a id="sym-1616685"></a>

## boost::asio::experimental::detail::dispatch_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/partial_promise.hpp, строка 178 · function

```
partial_coro boost::asio::experimental::detail::dispatch_coroutine(Executor exec,CompletionToken token,Args &&...args)
```

AST · строки 178–183

```
181 Вызывает dispatch(exec, boost::asio::append(std::move(token), std::move(args)...))
182 Завершает корутину — co_return;
```

<a id="sym-1616686"></a>

## boost::asio::experimental::detail::dispatch_coroutine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/detail/partial_promise.hpp, строка 187 · function

```
partial_coro boost::asio::experimental::detail::dispatch_coroutine(Context & ctx,CompletionToken token,Args &&...args)
```

AST · строки 187–192

```
190 Вызывает dispatch(ctx, boost::asio::append(std::move(token), std::move(args)...))
191 Завершает корутину — co_return;
```

<a id="sym-1616687"></a>

## boost::asio::experimental::detail::as_single_handler::as_single_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/as_single.hpp, строка 41 · function

```
boost::asio::experimental::detail::as_single_handler::as_single_handler(as_single_t<CompletionToken> e)
```

AST · строки 41–44

```
42 Инициализирует — : handler_(static_cast<CompletionToken&&>(e.token_))
43 Пустое тело функции.
```

<a id="sym-1616688"></a>

## boost::asio::experimental::detail::as_single_handler::as_single_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/as_single.hpp, строка 47 · function

```
boost::asio::experimental::detail::as_single_handler::as_single_handler(RedirectedHandler && h)
```

AST · строки 47–50

```
48 Инициализирует — : handler_(static_cast<RedirectedHandler&&>(h))
49 Пустое тело функции.
```

<a id="sym-1616689"></a>

## boost::asio::experimental::detail::as_single_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/as_single.hpp, строка 52 · function

```
void boost::asio::experimental::detail::as_single_handler::operator ()()
```

AST · строки 52–55

```
54 Вызывает static_cast<Handler&&>(handler_)()
```

<a id="sym-1616690"></a>

## boost::asio::experimental::detail::as_single_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/as_single.hpp, строка 58 · function

```
void boost::asio::experimental::detail::as_single_handler::operator ()(Arg && arg)
```

AST · строки 58–61

```
60 Вызывает static_cast<Handler&&>(handler_)(static_cast<Arg&&>(arg))
```

<a id="sym-1616691"></a>

## boost::asio::experimental::detail::as_single_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/as_single.hpp, строка 64 · function

```
void boost::asio::experimental::detail::as_single_handler::operator ()(Args &&...args)
```

AST · строки 64–68

```
66 Вызывает static_cast<Handler&&>(handler_)( std::make_tuple(static_cast<Args&&>(args)...))
```

<a id="sym-1616692"></a>

## boost::asio::experimental::detail::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/as_single.hpp, строка 75 · function

```
bool boost::asio::experimental::detail::asio_handler_is_continuation(as_single_handler<Handler> * this_handler)
```

Возвращает результат boost_asio_handler_cont_helpers::is_continuation с аргументами  this_handler->handler_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–80

```
78 Возвращает boost_asio_handler_cont_helpers::is_continuation( this_handler->handler_)
```

<a id="sym-1616693"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/as_single.hpp, строка 120 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args)
```

AST · строки 120–126

```
122 Вызывает static_cast<Initiation&&>(*this)( experimental::detail::as_single_handler<decay_t<Handler>>( static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-1616694"></a>

## boost::asio::async_result::init_wrapper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/as_single.hpp, строка 129 · function

```
void boost::asio::async_result::init_wrapper::operator ()(Handler && handler,Args &&...args) const
```

AST · строки 129–135

```
131 Вызывает static_cast<const Initiation&>(*this)( experimental::detail::as_single_handler<decay_t<Handler>>( static_cast<Handler&&>(handler)), static_cast<Args&&>(args)...)
```

<a id="sym-1616695"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/as_single.hpp, строка 139 · function

```
decltype(async_initiate<CompletionToken,typename experimental::detail::as_single_signature<Signature>::type> (init_wrapper<decay_t<Initiation>> (static_cast<Initiation &&> (initiation)),token.token_,static_cast<Args &&> (args)...)) boost::asio::async_result::initiate(Initiation && initiation,RawCompletionToken && token,Args &&...args)
```

AST · строки 139–153

```
148 Возвращает async_initiate<CompletionToken, typename experimental::detail::as_single_signature<Signature>::type>( init_wrapper<decay_t<Initiation>>( static_cast<Initiation&&>(initiation)), token.token_, static_cast<Args&&>(args)...)
```

<a id="sym-1616696"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/as_single.hpp, строка 162 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const experimental::detail::as_single_handler<Handler> & h)
```

AST · строки 162–166

```
165 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1616697"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/as_single.hpp, строка 168 · function

```
auto boost::asio::associator::get(const experimental::detail::as_single_handler<Handler> & h,const DefaultCandidate & c)
```

AST · строки 168–173

```
172 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1616698"></a>

## boost::asio::experimental::error::detail::channel_category::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/channel_error.ipp, строка 32 · function

```
const char * boost::asio::experimental::error::detail::channel_category::name() const
```

AST · строки 32–35

```
34 Возвращает "asio.channel"
```

<a id="sym-1616699"></a>

## boost::asio::experimental::error::detail::channel_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/channel_error.ipp, строка 37 · function

```
std::string boost::asio::experimental::error::detail::channel_category::message(int value) const
```

AST · строки 37–45

```
39 Выбор ветви — switch (value)
41   Ветка channel_closed
41     Возвращает "Channel closed"
42   Ветка channel_cancelled
42     Возвращает "Channel cancelled"
43   Ветка default
43     Возвращает "asio.channel error"
```

<a id="sym-1616700"></a>

## boost::asio::experimental::error::get_channel_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/channel_error.ipp, строка 50 · function

```
const boost::system::error_category & boost::asio::experimental::error::get_channel_category()
```

Границы Ctags · строки 50–54

```
52 Объявляет — static detail::channel_category instance;
53 Возвращает instance
```

<a id="sym-1616701"></a>

## boost::asio::experimental::detail::coro_cancellation_source::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 43 · function

```
void boost::asio::experimental::detail::coro_cancellation_source::reset_cancellation_state()
```

AST · строки 43–46

```
45 Записывает в state значение cancellation_state(slot)
```

<a id="sym-1616702"></a>

## boost::asio::experimental::detail::coro_cancellation_source::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 49 · function

```
void boost::asio::experimental::detail::coro_cancellation_source::reset_cancellation_state(Filter && filter)
```

AST · строки 49–52

```
51 Записывает в state значение cancellation_state(slot, static_cast<Filter&&>(filter))
```

<a id="sym-1616703"></a>

## boost::asio::experimental::detail::coro_cancellation_source::reset_cancellation_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 55 · function

```
void boost::asio::experimental::detail::coro_cancellation_source::reset_cancellation_state(InFilter && in_filter,OutFilter && out_filter)
```

AST · строки 55–61

```
58 Записывает в state значение cancellation_state(slot, static_cast<InFilter&&>(in_filter), static_cast<OutFilter&&>(out_filter))
```

<a id="sym-1616704"></a>

## boost::asio::experimental::detail::coro_cancellation_source::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 63 · function

```
bool boost::asio::experimental::detail::coro_cancellation_source::throw_if_cancelled() const
```

AST · строки 63–66

```
65 Возвращает throw_if_cancelled_
```

<a id="sym-1616705"></a>

## boost::asio::experimental::detail::coro_cancellation_source::throw_if_cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 68 · function

```
void boost::asio::experimental::detail::coro_cancellation_source::throw_if_cancelled(bool value)
```

Выполняет присваивание throw_if_cancelled_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в throw_if_cancelled_ значение value
```

<a id="sym-1616706"></a>

## boost::asio::experimental::detail::coro_error::invalid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 102 · function

```
boost::system::error_code boost::asio::experimental::detail::coro_error::invalid()
```

AST · строки 102–105

```
104 Возвращает boost::asio::error::fault
```

<a id="sym-1616707"></a>

## boost::asio::experimental::detail::coro_error::cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 107 · function

```
boost::system::error_code boost::asio::experimental::detail::coro_error::cancelled()
```

AST · строки 107–110

```
109 Возвращает boost::asio::error::operation_aborted
```

<a id="sym-1616708"></a>

## boost::asio::experimental::detail::coro_error::interrupted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 112 · function

```
boost::system::error_code boost::asio::experimental::detail::coro_error::interrupted()
```

AST · строки 112–115

```
114 Возвращает boost::asio::error::interrupted
```

<a id="sym-1616709"></a>

## boost::asio::experimental::detail::coro_error::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 117 · function

```
boost::system::error_code boost::asio::experimental::detail::coro_error::done()
```

AST · строки 117–120

```
119 Возвращает boost::asio::error::broken_pipe
```

<a id="sym-1616710"></a>

## boost::asio::experimental::detail::coro_error::invalid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 126 · function

```
std::exception_ptr boost::asio::experimental::detail::coro_error::invalid()
```

AST · строки 126–131

```
128 Возвращает std::make_exception_ptr( boost::system::system_error( coro_error<boost::system::error_code>::invalid()))
```

<a id="sym-1616711"></a>

## boost::asio::experimental::detail::coro_error::cancelled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 133 · function

```
std::exception_ptr boost::asio::experimental::detail::coro_error::cancelled()
```

AST · строки 133–138

```
135 Возвращает std::make_exception_ptr( boost::system::system_error( coro_error<boost::system::error_code>::cancelled()))
```

<a id="sym-1616712"></a>

## boost::asio::experimental::detail::coro_error::interrupted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 140 · function

```
std::exception_ptr boost::asio::experimental::detail::coro_error::interrupted()
```

AST · строки 140–145

```
142 Возвращает std::make_exception_ptr( boost::system::system_error( coro_error<boost::system::error_code>::interrupted()))
```

<a id="sym-1616713"></a>

## boost::asio::experimental::detail::coro_error::done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 147 · function

```
std::exception_ptr boost::asio::experimental::detail::coro_error::done()
```

AST · строки 147–152

```
149 Возвращает std::make_exception_ptr( boost::system::system_error( coro_error<boost::system::error_code>::done()))
```

<a id="sym-1616714"></a>

## boost::asio::experimental::detail::coro_with_arg::awaitable_t::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 167 · function

```
bool boost::asio::experimental::detail::coro_with_arg::awaitable_t::await_ready()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 167–167

```
167 Возвращает false
```

<a id="sym-1616715"></a>

## boost::asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 170 · function

```
coroutine_handle<> boost::asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend(coroutine_handle<coro_promise<Y,R,E,A>> h)
```

AST · строки 170–242

```
173 Объявляет — auto& hp = h.promise();
175 Если (!coro_promise<Y, R, E, A>::is_noexcept)
177   Если ((hp.cancel->state.cancelled() != cancellation_type::none) && hp.cancel->throw_if_cancelled_)
180     Вызывает boost::asio::detail::throw_error( boost::asio::error::operation_aborted, "coro-cancelled")
185 Если (hp.get_executor() == coro.get_executor())
187   Записывает в coro.coro_->awaited_from значение h
188   Вызывает coro.coro_->reset_error()
189   Записывает в coro.coro_->input_ значение std::move(value)
190   Записывает в coro.coro_->cancel значение hp.cancel
191   Возвращает coro.coro_->get_handle()
193 Иначе
195   Записывает в coro.coro_->awaited_from значение dispatch_coroutine( boost::asio::prefer(hp.get_executor(), execution::outstanding_work.tracked), [h]() mutable { h.resume(); }).handle
201   Вызывает coro.coro_->reset_error()
202   Записывает в coro.coro_->input_ значение std::move(value)
204   Операция — struct cancel_handler { using src = std::pair<cancellation_signal, detail::coro_cancellation_source>; std::shared_ptr<src> st = std::make_shared<src>(); cancel_handler(E e, coro_t& coro) : e(e), coro_(coro.coro_) { st->second.state = cancellation_state(st->second.slot = st->first.slot()); } E e; typename coro_t::promise_type* coro_; void operator()(cancellation_type ct) { boost::asio::dispatch(e, [ct, st = st]() mutable { auto & [sig, state] = *st; sig.emit(ct); }); } }
230   Если (hp.cancel->state.slot().is_connected())
232     Вызывает hp.cancel->state.slot().template emplace<cancel_handler>( coro.get_executor(), coro)
236   Объявляет — auto hh = detail::coroutine_handle< typename coro_t::promise_type>::from_promise(*coro.coro_);
239   Возвращает dispatch_coroutine( coro.coro_->get_executor(), [hh]() mutable { hh.resume(); }).handle
```

<a id="sym-1616716"></a>

## boost::asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::__anon976917ac0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 199 · function

```
boost::asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::__anon976917ac0102()
```

Лямбда AST · строки 199–199

```
199 Захват лямбды — [h]
199 Вызывает h.resume()
```

<a id="sym-1616717"></a>

## boost::asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::cancel_handler::cancel_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 211 · function

```
boost::asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::cancel_handler::cancel_handler(E e,coro_t & coro)
```

AST · строки 211–215

```
211 Инициализирует — : e(e), coro_(coro.coro_)
213 Записывает в st->second.state значение cancellation_state(st->second.slot = st->first.slot())
```

<a id="sym-1616718"></a>

## boost::asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::cancel_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 220 · function

```
void boost::asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::cancel_handler::operator ()(cancellation_type ct)
```

AST · строки 220–227

```
222 Вызывает boost::asio::dispatch(e, [ct, st = st]() mutable { auto & [sig, state] = *st; sig.emit(ct); })
```

<a id="sym-1616719"></a>

## boost::asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::cancel_handler::operator ()::__anon976917ac0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 223 · function

```
boost::asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::cancel_handler::operator ()::__anon976917ac0202()
```

Лямбда AST · строки 223–226

```
222 Захват лямбды — [ct, st = st]
224 Объявляет — auto & [sig, state] = *st;
225 Вызывает sig.emit(ct)
```

<a id="sym-1616720"></a>

## boost::asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::__anon976917ac0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 240 · function

```
boost::asio::experimental::detail::coro_with_arg::awaitable_t::await_suspend::__anon976917ac0302()
```

Лямбда AST · строки 240–240

```
240 Захват лямбды — [hh]
240 Вызывает hh.resume()
```

<a id="sym-1616721"></a>

## boost::asio::experimental::detail::coro_with_arg::awaitable_t::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 244 · function

```
coro_t::result_type boost::asio::experimental::detail::coro_with_arg::awaitable_t::await_resume()
```

AST · строки 244–249

```
246 Записывает в coro.coro_->cancel значение nullptr
247 Вызывает coro.coro_->rethrow_if()
248 Возвращает std::move(coro.coro_->result_)
```

<a id="sym-1616722"></a>

## boost::asio::experimental::detail::coro_with_arg::async_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 253 · function

```
auto boost::asio::experimental::detail::coro_with_arg::async_resume(CompletionToken && token)
```

AST · строки 253–257

```
255 Возвращает coro.async_resume(std::move(value), std::forward<CompletionToken>(token))
```

<a id="sym-1616723"></a>

## boost::asio::experimental::detail::coro_with_arg::operator co_await

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 259 · function

```
auto boost::asio::experimental::detail::coro_with_arg::operator co_await()
```

AST · строки 259–262

```
261 Возвращает awaitable_t{std::move(value), coro}
```

<a id="sym-1616724"></a>

## boost::asio::experimental::detail::coro_promise_error::reset_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 273 · function

```
void boost::asio::experimental::detail::coro_promise_error::reset_error()
```

AST · строки 273–276

```
275 Записывает в error_ значение std::exception_ptr{}
```

<a id="sym-1616725"></a>

## boost::asio::experimental::detail::coro_promise_error::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 278 · function

```
void boost::asio::experimental::detail::coro_promise_error::unhandled_exception()
```

AST · строки 278–281

```
280 Записывает в error_ значение std::current_exception()
```

<a id="sym-1616726"></a>

## boost::asio::experimental::detail::coro_promise_error::rethrow_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 283 · function

```
void boost::asio::experimental::detail::coro_promise_error::rethrow_if()
```

AST · строки 283–287

```
285 Если (error_)
286   Вызывает std::rethrow_exception(error_)
```

<a id="sym-1616727"></a>

## boost::asio::experimental::detail::coro_promise_error::reset_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 305 · function

```
void boost::asio::experimental::detail::coro_promise_error::reset_error()
```

AST · строки 305–307

```
306 Пустое тело функции.
```

<a id="sym-1616728"></a>

## boost::asio::experimental::detail::coro_promise_error::unhandled_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 309 · function

```
void boost::asio::experimental::detail::coro_promise_error::unhandled_exception()
```

AST · строки 309–312

```
311 Выбрасывает исключение — throw;
```

<a id="sym-1616729"></a>

## boost::asio::experimental::detail::coro_promise_error::rethrow_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 314 · function

```
void boost::asio::experimental::detail::coro_promise_error::rethrow_if()
```

AST · строки 314–316

```
315 Пустое тело функции.
```

<a id="sym-1616730"></a>

## boost::asio::experimental::detail::yield_input::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 331 · function

```
bool boost::asio::experimental::detail::yield_input::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 331–334

```
333 Возвращает false
```

<a id="sym-1616731"></a>

## boost::asio::experimental::detail::yield_input::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 337 · function

```
coroutine_handle<> boost::asio::experimental::detail::yield_input::await_suspend(coroutine_handle<U>)
```

AST · строки 337–340

```
339 Возвращает std::exchange(awaited_from, noop_coroutine())
```

<a id="sym-1616732"></a>

## boost::asio::experimental::detail::yield_input::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 342 · function

```
T boost::asio::experimental::detail::yield_input::await_resume() const
```

Возвращает результат std::move с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает std::move(value)
```

<a id="sym-1616733"></a>

## boost::asio::experimental::detail::yield_input::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 353 · function

```
bool boost::asio::experimental::detail::yield_input::await_ready() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 353–356

```
355 Возвращает false
```

<a id="sym-1616734"></a>

## boost::asio::experimental::detail::yield_input::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 358 · function

```
auto boost::asio::experimental::detail::yield_input::await_suspend(coroutine_handle<>)
```

AST · строки 358–361

```
360 Возвращает std::exchange(awaited_from, noop_coroutine())
```

<a id="sym-1616735"></a>

## boost::asio::experimental::detail::yield_input::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 363 · function

```
void boost::asio::experimental::detail::yield_input::await_resume() const
```

AST · строки 363–365

```
364 Пустое тело функции.
```

<a id="sym-1616736"></a>

## boost::asio::experimental::detail::coro_awaited_from::final_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 372 · function

```
auto boost::asio::experimental::detail::coro_awaited_from::final_suspend()
```

AST · строки 372–394

```
374 Операция — struct suspendor { coroutine_handle<> awaited_from; constexpr static bool await_ready() noexcept { return false; } auto await_suspend(coroutine_handle<>) noexcept { return std::exchange(awaited_from, noop_coroutine()); } constexpr static void await_resume() noexcept { } }
393 Возвращает suspendor{std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-1616737"></a>

## boost::asio::experimental::detail::coro_awaited_from::final_suspend::suspendor::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 378 · function

```
bool boost::asio::experimental::detail::coro_awaited_from::final_suspend::suspendor::await_ready()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 378–381

```
380 Возвращает false
```

<a id="sym-1616738"></a>

## boost::asio::experimental::detail::coro_awaited_from::final_suspend::suspendor::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 383 · function

```
auto boost::asio::experimental::detail::coro_awaited_from::final_suspend::suspendor::await_suspend(coroutine_handle<>)
```

AST · строки 383–386

```
385 Возвращает std::exchange(awaited_from, noop_coroutine())
```

<a id="sym-1616739"></a>

## boost::asio::experimental::detail::coro_awaited_from::final_suspend::suspendor::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 388 · function

```
void boost::asio::experimental::detail::coro_awaited_from::final_suspend::suspendor::await_resume()
```

AST · строки 388–390

```
389 Пустое тело функции.
```

<a id="sym-1616740"></a>

## boost::asio::experimental::detail::coro_awaited_from::~coro_awaited_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 396 · function

```
boost::asio::experimental::detail::coro_awaited_from::~coro_awaited_from()
```

Передаёт управление awaited_from.resume без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 396–399

```
398 Вызывает awaited_from.resume()
```

<a id="sym-1616741"></a>

## boost::asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 410 · function

```
auto boost::asio::experimental::detail::coro_promise_exchange::yield_value(Yield && y)
```

AST · строки 410–415

```
412 Записывает в result_ значение std::move(y)
413 Возвращает yield_input<Input>{std::move(input_), std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-1616742"></a>

## boost::asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 417 · function

```
auto boost::asio::experimental::detail::coro_promise_exchange::yield_value(const Yield & y)
```

AST · строки 417–422

```
419 Записывает в result_ значение y
420 Возвращает yield_input<Input>{std::move(input_), std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-1616743"></a>

## boost::asio::experimental::detail::coro_promise_exchange::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 424 · function

```
void boost::asio::experimental::detail::coro_promise_exchange::return_value(const Return & r)
```

Выполняет присваивание result_ из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 424–427

```
426 Записывает в result_ значение r
```

<a id="sym-1616744"></a>

## boost::asio::experimental::detail::coro_promise_exchange::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 429 · function

```
void boost::asio::experimental::detail::coro_promise_exchange::return_value(Return && r)
```

AST · строки 429–432

```
431 Записывает в result_ значение std::move(r)
```

<a id="sym-1616745"></a>

## boost::asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 442 · function

```
auto boost::asio::experimental::detail::coro_promise_exchange::yield_value(const YieldReturn & y)
```

AST · строки 442–446

```
444 Записывает в result_ значение y
445 Возвращает yield_input<void>{std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-1616746"></a>

## boost::asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 448 · function

```
auto boost::asio::experimental::detail::coro_promise_exchange::yield_value(YieldReturn && y)
```

AST · строки 448–452

```
450 Записывает в result_ значение std::move(y)
451 Возвращает yield_input<void>{std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-1616747"></a>

## boost::asio::experimental::detail::coro_promise_exchange::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 454 · function

```
void boost::asio::experimental::detail::coro_promise_exchange::return_value(const YieldReturn & r)
```

Выполняет присваивание result_ из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 454–457

```
456 Записывает в result_ значение r
```

<a id="sym-1616748"></a>

## boost::asio::experimental::detail::coro_promise_exchange::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 459 · function

```
void boost::asio::experimental::detail::coro_promise_exchange::return_value(YieldReturn && r)
```

AST · строки 459–462

```
461 Записывает в result_ значение std::move(r)
```

<a id="sym-1616749"></a>

## boost::asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 472 · function

```
auto boost::asio::experimental::detail::coro_promise_exchange::yield_value(const Yield & y)
```

AST · строки 472–476

```
474 Вызывает result_.template emplace<0>(y)
475 Возвращает yield_input<void>{std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-1616750"></a>

## boost::asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 478 · function

```
auto boost::asio::experimental::detail::coro_promise_exchange::yield_value(Yield && y)
```

AST · строки 478–482

```
480 Вызывает result_.template emplace<0>(std::move(y))
481 Возвращает yield_input<void>{std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-1616751"></a>

## boost::asio::experimental::detail::coro_promise_exchange::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 484 · function

```
void boost::asio::experimental::detail::coro_promise_exchange::return_value(const Return & r)
```

AST · строки 484–487

```
486 Вызывает result_.template emplace<1>(r)
```

<a id="sym-1616752"></a>

## boost::asio::experimental::detail::coro_promise_exchange::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 489 · function

```
void boost::asio::experimental::detail::coro_promise_exchange::return_value(Return && r)
```

AST · строки 489–492

```
491 Вызывает result_.template emplace<1>(std::move(r))
```

<a id="sym-1616753"></a>

## boost::asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 503 · function

```
auto boost::asio::experimental::detail::coro_promise_exchange::yield_value(Yield && y)
```

AST · строки 503–508

```
505 Записывает в result_ значение std::move(y)
506 Возвращает yield_input<Input>{input_, std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-1616754"></a>

## boost::asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 510 · function

```
auto boost::asio::experimental::detail::coro_promise_exchange::yield_value(const Yield & y)
```

AST · строки 510–515

```
512 Записывает в result_ значение y
513 Возвращает yield_input<Input>{input_, std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-1616755"></a>

## boost::asio::experimental::detail::coro_promise_exchange::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 517 · function

```
void boost::asio::experimental::detail::coro_promise_exchange::return_void()
```

Передаёт управление result_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 517–520

```
519 Вызывает result_.reset()
```

<a id="sym-1616756"></a>

## boost::asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 530 · prototype

```
void boost::asio::experimental::detail::coro_promise_exchange::yield_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-1616757"></a>

## boost::asio::experimental::detail::coro_promise_exchange::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 532 · function

```
void boost::asio::experimental::detail::coro_promise_exchange::return_value(const Return & r)
```

Выполняет присваивание result_ из r. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 532–535

```
534 Записывает в result_ значение r
```

<a id="sym-1616758"></a>

## boost::asio::experimental::detail::coro_promise_exchange::return_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 537 · function

```
void boost::asio::experimental::detail::coro_promise_exchange::return_value(Return && r)
```

AST · строки 537–540

```
539 Записывает в result_ значение std::move(r)
```

<a id="sym-1616759"></a>

## boost::asio::experimental::detail::coro_promise_exchange::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 546 · function

```
void boost::asio::experimental::detail::coro_promise_exchange::return_void()
```

AST · строки 546–546

```
546 Пустое тело функции.
```

<a id="sym-1616760"></a>

## boost::asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 548 · prototype

```
void boost::asio::experimental::detail::coro_promise_exchange::yield_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-1616761"></a>

## boost::asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 558 · function

```
auto boost::asio::experimental::detail::coro_promise_exchange::yield_value(const Yield & y)
```

AST · строки 558–562

```
560 Записывает в result_ значение y
561 Возвращает yield_input<void>{std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-1616762"></a>

## boost::asio::experimental::detail::coro_promise_exchange::yield_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 564 · function

```
auto boost::asio::experimental::detail::coro_promise_exchange::yield_value(Yield && y)
```

AST · строки 564–568

```
566 Записывает в result_ значение std::move(y)
567 Возвращает yield_input<void>{std::exchange(awaited_from, noop_coroutine())}
```

<a id="sym-1616763"></a>

## boost::asio::experimental::detail::coro_promise_exchange::return_void

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 570 · function

```
void boost::asio::experimental::detail::coro_promise_exchange::return_void()
```

Передаёт управление result_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 570–573

```
572 Вызывает result_.reset()
```

<a id="sym-1616764"></a>

## boost::asio::experimental::detail::coro_promise::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 588 · function

```
auto boost::asio::experimental::detail::coro_promise::handle()
```

AST · строки 588–591

```
590 Возвращает coroutine_handle<coro_promise>::from_promise(this)
```

<a id="sym-1616765"></a>

## boost::asio::experimental::detail::coro_promise::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 602 · function

```
cancellation_slot_type boost::asio::experimental::detail::coro_promise::get_cancellation_slot() const
```

AST · строки 602–605

```
604 Возвращает cancel ? cancel->state.slot() : cancellation_slot_type{}
```

<a id="sym-1616766"></a>

## boost::asio::experimental::detail::coro_promise::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 619 · function

```
Executor boost::asio::experimental::detail::coro_promise::get_executor() const
```

AST · строки 619–622

```
621 Возвращает executor_
```

<a id="sym-1616767"></a>

## boost::asio::experimental::detail::coro_promise::get_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 624 · function

```
auto boost::asio::experimental::detail::coro_promise::get_handle()
```

AST · строки 624–627

```
626 Возвращает coroutine_handle<coro_promise>::from_promise(*this)
```

<a id="sym-1616768"></a>

## boost::asio::experimental::detail::coro_promise::coro_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 630 · function

```
boost::asio::experimental::detail::coro_promise::coro_promise(Executor executor,Args &&...args)
```

AST · строки 630–635

```
631 Инициализирует — : coro_promise_allocator<Allocator>( executor, std::forward<Args>(args)...), executor_(std::move(executor))
634 Пустое тело функции.
```

<a id="sym-1616769"></a>

## boost::asio::experimental::detail::coro_promise::coro_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 638 · function

```
boost::asio::experimental::detail::coro_promise::coro_promise(First && f,Executor executor,Args &&...args)
```

AST · строки 638–643

```
639 Инициализирует — : coro_promise_allocator<Allocator>( f, executor, std::forward<Args>(args)...), executor_(std::move(executor))
642 Пустое тело функции.
```

<a id="sym-1616770"></a>

## boost::asio::experimental::detail::coro_promise::coro_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 646 · function

```
boost::asio::experimental::detail::coro_promise::coro_promise(First && f,Context && ctx,Args &&...args)
```

AST · строки 646–651

```
647 Инициализирует — : coro_promise_allocator<Allocator>( f, ctx, std::forward<Args>(args)...), executor_(ctx.get_executor())
650 Пустое тело функции.
```

<a id="sym-1616771"></a>

## boost::asio::experimental::detail::coro_promise::coro_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 654 · function

```
boost::asio::experimental::detail::coro_promise::coro_promise(Context && ctx,Args &&...args)
```

AST · строки 654–659

```
655 Инициализирует — : coro_promise_allocator<Allocator>( ctx, std::forward<Args>(args)...), executor_(ctx.get_executor())
658 Пустое тело функции.
```

<a id="sym-1616772"></a>

## boost::asio::experimental::detail::coro_promise::get_return_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 661 · function

```
auto boost::asio::experimental::detail::coro_promise::get_return_object()
```

AST · строки 661–664

```
663 Возвращает coro<Yield, Return, Executor, Allocator>{this}
```

<a id="sym-1616773"></a>

## boost::asio::experimental::detail::coro_promise::initial_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 666 · function

```
auto boost::asio::experimental::detail::coro_promise::initial_suspend()
```

AST · строки 666–669

```
668 Возвращает suspend_always{}
```

<a id="sym-1616774"></a>

## boost::asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 676 · function

```
auto boost::asio::experimental::detail::coro_promise::await_transform(this_coro::executor_t) const
```

AST · строки 676–698

```
678 Операция — struct exec_helper { const executor_type& value; constexpr static bool await_ready() noexcept { return true; } constexpr static void await_suspend(coroutine_handle<>) noexcept { } executor_type await_resume() const noexcept { return value; } }
697 Возвращает exec_helper{executor_}
```

<a id="sym-1616775"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::exec_helper::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 682 · function

```
bool boost::asio::experimental::detail::coro_promise::await_transform::exec_helper::await_ready()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 682–685

```
684 Возвращает true
```

<a id="sym-1616776"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::exec_helper::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 687 · function

```
void boost::asio::experimental::detail::coro_promise::await_transform::exec_helper::await_suspend(coroutine_handle<>)
```

AST · строки 687–689

```
688 Пустое тело функции.
```

<a id="sym-1616777"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::exec_helper::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 691 · function

```
executor_type boost::asio::experimental::detail::coro_promise::await_transform::exec_helper::await_resume() const
```

AST · строки 691–694

```
693 Возвращает value
```

<a id="sym-1616778"></a>

## boost::asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 700 · function

```
auto boost::asio::experimental::detail::coro_promise::await_transform(this_coro::cancellation_state_t) const
```

AST · строки 700–722

```
702 Операция — struct exec_helper { const boost::asio::cancellation_state& value; constexpr static bool await_ready() noexcept { return true; } constexpr static void await_suspend(coroutine_handle<>) noexcept { } boost::asio::cancellation_state await_resume() const noexcept { return value; } }
720 Вызывает assert(cancel)
721 Возвращает exec_helper{cancel->state}
```

<a id="sym-1616779"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::exec_helper::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 706 · function

```
bool boost::asio::experimental::detail::coro_promise::await_transform::exec_helper::await_ready()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 706–709

```
708 Возвращает true
```

<a id="sym-1616780"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::exec_helper::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 711 · function

```
void boost::asio::experimental::detail::coro_promise::await_transform::exec_helper::await_suspend(coroutine_handle<>)
```

AST · строки 711–713

```
712 Пустое тело функции.
```

<a id="sym-1616781"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::exec_helper::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 715 · function

```
boost::asio::cancellation_state boost::asio::experimental::detail::coro_promise::await_transform::exec_helper::await_resume() const
```

AST · строки 715–718

```
717 Возвращает value
```

<a id="sym-1616782"></a>

## boost::asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 725 · function

```
auto boost::asio::experimental::detail::coro_promise::await_transform(this_coro::reset_cancellation_state_0_t)
```

AST · строки 725–747

```
727 Операция — struct result { detail::coro_cancellation_source * src_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() const { return src_->reset_cancellation_state(); } }
746 Возвращает result{cancel}
```

<a id="sym-1616783"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::result::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 731 · function

```
bool boost::asio::experimental::detail::coro_promise::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 731–734

```
733 Возвращает true
```

<a id="sym-1616784"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::result::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 736 · function

```
void boost::asio::experimental::detail::coro_promise::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 736–738

```
737 Пустое тело функции.
```

<a id="sym-1616785"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::result::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 740 · function

```
auto boost::asio::experimental::detail::coro_promise::await_transform::result::await_resume() const
```

Возвращает результат src_->reset_cancellation_state без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 740–743

```
742 Возвращает src_->reset_cancellation_state()
```

<a id="sym-1616786"></a>

## boost::asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 751 · function

```
auto boost::asio::experimental::detail::coro_promise::await_transform(this_coro::reset_cancellation_state_1_t<Filter> reset)
```

AST · строки 751–776

```
754 Операция — struct result { detail::coro_cancellation_source* src_; Filter filter_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() { return src_->reset_cancellation_state( static_cast<Filter&&>(filter_)); } }
775 Возвращает result{cancel, static_cast<Filter&&>(reset.filter)}
```

<a id="sym-1616787"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::result::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 759 · function

```
bool boost::asio::experimental::detail::coro_promise::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 759–762

```
761 Возвращает true
```

<a id="sym-1616788"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::result::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 764 · function

```
void boost::asio::experimental::detail::coro_promise::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 764–766

```
765 Пустое тело функции.
```

<a id="sym-1616789"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::result::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 768 · function

```
auto boost::asio::experimental::detail::coro_promise::await_transform::result::await_resume()
```

AST · строки 768–772

```
770 Возвращает src_->reset_cancellation_state( static_cast<Filter&&>(filter_))
```

<a id="sym-1616790"></a>

## boost::asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 780 · function

```
auto boost::asio::experimental::detail::coro_promise::await_transform(this_coro::reset_cancellation_state_2_t<InFilter,OutFilter> reset)
```

AST · строки 780–810

```
784 Операция — struct result { detail::coro_cancellation_source* src_; InFilter in_filter_; OutFilter out_filter_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() { return src_->reset_cancellation_state( static_cast<InFilter&&>(in_filter_), static_cast<OutFilter&&>(out_filter_)); } }
807 Возвращает result{cancel, static_cast<InFilter&&>(reset.in_filter), static_cast<OutFilter&&>(reset.out_filter)}
```

<a id="sym-1616791"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::result::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 790 · function

```
bool boost::asio::experimental::detail::coro_promise::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 790–793

```
792 Возвращает true
```

<a id="sym-1616792"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::result::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 795 · function

```
void boost::asio::experimental::detail::coro_promise::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 795–797

```
796 Пустое тело функции.
```

<a id="sym-1616793"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::result::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 799 · function

```
auto boost::asio::experimental::detail::coro_promise::await_transform::result::await_resume()
```

AST · строки 799–804

```
801 Возвращает src_->reset_cancellation_state( static_cast<InFilter&&>(in_filter_), static_cast<OutFilter&&>(out_filter_))
```

<a id="sym-1616794"></a>

## boost::asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 814 · function

```
auto boost::asio::experimental::detail::coro_promise::await_transform(this_coro::throw_if_cancelled_0_t)
```

AST · строки 814–837

```
817 Операция — struct result { detail::coro_cancellation_source* src_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() { return src_->throw_if_cancelled(); } }
836 Возвращает result{cancel}
```

<a id="sym-1616795"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::result::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 821 · function

```
bool boost::asio::experimental::detail::coro_promise::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 821–824

```
823 Возвращает true
```

<a id="sym-1616796"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::result::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 826 · function

```
void boost::asio::experimental::detail::coro_promise::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 826–828

```
827 Пустое тело функции.
```

<a id="sym-1616797"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::result::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 830 · function

```
auto boost::asio::experimental::detail::coro_promise::await_transform::result::await_resume()
```

Возвращает результат src_->throw_if_cancelled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 830–833

```
832 Возвращает src_->throw_if_cancelled()
```

<a id="sym-1616798"></a>

## boost::asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 841 · function

```
auto boost::asio::experimental::detail::coro_promise::await_transform(this_coro::throw_if_cancelled_1_t throw_if_cancelled)
```

AST · строки 841–866

```
845 Операция — struct result { detail::coro_cancellation_source* src_; bool value_; bool await_ready() const noexcept { return true; } void await_suspend(coroutine_handle<void>) noexcept { } auto await_resume() { src_->throw_if_cancelled(value_); } }
865 Возвращает result{cancel, throw_if_cancelled.value}
```

<a id="sym-1616799"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::result::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 850 · function

```
bool boost::asio::experimental::detail::coro_promise::await_transform::result::await_ready() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 850–853

```
852 Возвращает true
```

<a id="sym-1616800"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::result::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 855 · function

```
void boost::asio::experimental::detail::coro_promise::await_transform::result::await_suspend(coroutine_handle<void>)
```

AST · строки 855–857

```
856 Пустое тело функции.
```

<a id="sym-1616801"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::result::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 859 · function

```
auto boost::asio::experimental::detail::coro_promise::await_transform::result::await_resume()
```

Передаёт управление src_->throw_if_cancelled с аргументами value_. Сам вызов записан как отдельная инструкция.

AST · строки 859–862

```
861 Вызывает src_->throw_if_cancelled(value_)
```

<a id="sym-1616802"></a>

## boost::asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 870 · function

```
decltype(auto) boost::asio::experimental::detail::coro_promise::await_transform(coro<Yield_,Return_,Executor_,Allocator_> & kr)
```

AST · строки 870–874

```
873 Возвращает kr
```

<a id="sym-1616803"></a>

## boost::asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 878 · function

```
auto boost::asio::experimental::detail::coro_promise::await_transform(coro<Yield_,Return_,Executor_,Allocator_> && kr)
```

Возвращает результат std::move с аргументами kr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 878–881

```
880 Возвращает std::move(kr)
```

<a id="sym-1616804"></a>

## boost::asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 884 · function

```
decltype(auto) boost::asio::experimental::detail::coro_promise::await_transform(coro_with_arg<T_,Coroutine> && kr)
```

Возвращает результат std::move с аргументами kr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 884–887

```
886 Возвращает std::move(kr)
```

<a id="sym-1616805"></a>

## boost::asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 891 · function

```
decltype(auto) boost::asio::experimental::detail::coro_promise::await_transform(T_ & t)
```

AST · строки 891–894

```
893 Возвращает await_transform(t.async_wait(deferred))
```

<a id="sym-1616806"></a>

## boost::asio::experimental::detail::coro_promise::await_transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 897 · function

```
auto boost::asio::experimental::detail::coro_promise::await_transform(Op && op,constraint_t<is_async_operation<Op>::value>=0)
```

AST · строки 897–944

```
900 Если ((cancel->state.cancelled() != cancellation_type::none) && cancel->throw_if_cancelled_)
903   Вызывает boost::asio::detail::throw_error( boost::asio::error::operation_aborted, "coro-cancelled")
906 Операция — using signature = completion_signature_of_t<Op>;
907 Операция — using result_type = detail::coro_completion_handler_type_t<signature>;
908 Операция — using handler_type = typename detail::coro_completion_handler_type<signature>::template completion_handler<coro_promise>;
912 Операция — struct aw_t { Op op; std::optional<result_type> result; constexpr static bool await_ready() { return false; } void await_suspend(coroutine_handle<coro_promise> h) { std::move(op)(handler_type{h, result}); } auto await_resume() { if constexpr (is_noexcept) { if constexpr (std::tuple_size_v<result_type> == 0u) return; else if constexpr (std::tuple_size_v<result_type> == 1u) return std::get<0>(std::move(result).value()); else return std::move(result).value(); } else return detail::coro_interpret_result(std::move(result).value()); } }
943 Возвращает aw_t{std::move(op), {}}
```

<a id="sym-1616807"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::aw_t::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 917 · function

```
bool boost::asio::experimental::detail::coro_promise::await_transform::aw_t::await_ready()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 917–920

```
919 Возвращает false
```

<a id="sym-1616808"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::aw_t::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 922 · function

```
void boost::asio::experimental::detail::coro_promise::await_transform::aw_t::await_suspend(coroutine_handle<coro_promise> h)
```

AST · строки 922–925

```
924 Вызывает std::move(op)(handler_type{h, result})
```

<a id="sym-1616809"></a>

## boost::asio::experimental::detail::coro_promise::await_transform::aw_t::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 927 · function

```
auto boost::asio::experimental::detail::coro_promise::await_transform::aw_t::await_resume()
```

AST · строки 927–940

```
929 Если (is_noexcept)
931   Если (std::tuple_size_v<result_type> == 0u)
932     Завершает вызов без значения
933   Иначе
933     Если (std::tuple_size_v<result_type> == 1u)
934       Возвращает std::get<0>(std::move(result).value())
935     Иначе
936       Возвращает std::move(result).value()
938 Иначе
939   Возвращает detail::coro_interpret_result(std::move(result).value())
```

<a id="sym-1616810"></a>

## boost::asio::experimental::coro::awaitable_t::await_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 955 · function

```
bool boost::asio::experimental::coro::awaitable_t::await_ready()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 955–955

```
955 Возвращает false
```

<a id="sym-1616811"></a>

## boost::asio::experimental::coro::awaitable_t::await_suspend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 958 · function

```
detail::coroutine_handle<> boost::asio::experimental::coro::awaitable_t::await_suspend(detail::coroutine_handle<detail::coro_promise<Y,R,E,A>> h)
```

AST · строки 958–1034

```
962 Объявляет — auto& hp = h.promise();
964 Если (!detail::coro_promise<Y, R, E, A>::is_noexcept)
966   Если ((hp.cancel->state.cancelled() != cancellation_type::none) && hp.cancel->throw_if_cancelled_)
969     Вызывает boost::asio::detail::throw_error( boost::asio::error::operation_aborted, "coro-cancelled")
974 Если (hp.get_executor() == coro_.get_executor())
976   Записывает в coro_.coro_->awaited_from значение h
977   Записывает в coro_.coro_->cancel значение hp.cancel
978   Вызывает coro_.coro_->reset_error()
980   Возвращает coro_.coro_->get_handle()
982 Иначе
984   Записывает в coro_.coro_->awaited_from значение detail::dispatch_coroutine( boost::asio::prefer(hp.get_executor(), execution::outstanding_work.tracked), [h]() mutable { h.resume(); }).handle
992   Вызывает coro_.coro_->reset_error()
994   Операция — struct cancel_handler { std::shared_ptr<std::pair<cancellation_signal, detail::coro_cancellation_source>> st = std::make_shared< std::pair<cancellation_signal, detail::coro_cancellation_source>>(); cancel_handler(E e, coro& coro) : e(e), coro_(coro.coro_) { st->second.state = cancellation_state( st->second.slot = st->first.slot()); } E e; typename coro::promise_type* coro_; void operator()(cancellation_type ct) { boost::asio::dispatch(e, [ct, st = st]() mutable { auto & [sig, state] = *st; sig.emit(ct); }); } }
1020   Если (hp.cancel->state.slot().is_connected())
1022     Вызывает hp.cancel->state.slot().template emplace<cancel_handler>( coro_.get_executor(), coro_)
1026   Объявляет — auto hh = detail::coroutine_handle< detail::coro_promise<Yield, Return, Executor, Allocator>>::from_promise( *coro_.coro_);
1030   Возвращает detail::dispatch_coroutine( coro_.coro_->get_executor(), [hh]() mutable { hh.resume(); }).handle
```

<a id="sym-1616812"></a>

## boost::asio::experimental::coro::awaitable_t::await_suspend::__anon976917ac0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 988 · function

```
boost::asio::experimental::coro::awaitable_t::await_suspend::__anon976917ac0402()
```

Лямбда AST · строки 988–990

```
987 Захват лямбды — [h]
989 Вызывает h.resume()
```

<a id="sym-1616813"></a>

## boost::asio::experimental::coro::awaitable_t::await_suspend::cancel_handler::cancel_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1000 · function

```
boost::asio::experimental::coro::awaitable_t::await_suspend::cancel_handler::cancel_handler(E e,coro & coro)
```

AST · строки 1000–1004

```
1000 Инициализирует — : e(e), coro_(coro.coro_)
1002 Записывает в st->second.state значение cancellation_state( st->second.slot = st->first.slot())
```

<a id="sym-1616814"></a>

## boost::asio::experimental::coro::awaitable_t::await_suspend::cancel_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1009 · function

```
void boost::asio::experimental::coro::awaitable_t::await_suspend::cancel_handler::operator ()(cancellation_type ct)
```

AST · строки 1009–1017

```
1011 Вызывает boost::asio::dispatch(e, [ct, st = st]() mutable { auto & [sig, state] = *st; sig.emit(ct); })
```

<a id="sym-1616815"></a>

## boost::asio::experimental::coro::awaitable_t::await_suspend::cancel_handler::operator ()::__anon976917ac0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1013 · function

```
boost::asio::experimental::coro::awaitable_t::await_suspend::cancel_handler::operator ()::__anon976917ac0502()
```

Лямбда AST · строки 1013–1016

```
1012 Захват лямбды — [ct, st = st]
1014 Объявляет — auto & [sig, state] = *st;
1015 Вызывает sig.emit(ct)
```

<a id="sym-1616816"></a>

## boost::asio::experimental::coro::awaitable_t::await_suspend::__anon976917ac0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1032 · function

```
boost::asio::experimental::coro::awaitable_t::await_suspend::__anon976917ac0602()
```

Лямбда AST · строки 1032–1032

```
1032 Захват лямбды — [hh]
1032 Вызывает hh.resume()
```

<a id="sym-1616817"></a>

## boost::asio::experimental::coro::awaitable_t::await_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1036 · function

```
result_type boost::asio::experimental::coro::awaitable_t::await_resume()
```

AST · строки 1036–1042

```
1038 Записывает в coro_.coro_->cancel значение nullptr
1039 Вызывает coro_.coro_->rethrow_if()
1040 Если (!std::is_void_v<result_type>)
1041   Возвращает std::move(coro_.coro_->result_)
```

<a id="sym-1616818"></a>

## boost::asio::experimental::coro::initiate_async_resume::initiate_async_resume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1053 · function

```
boost::asio::experimental::coro::initiate_async_resume::initiate_async_resume(coro * self)
```

AST · строки 1053–1056

```
1054 Инициализирует — : coro_(self->coro_)
1055 Пустое тело функции.
```

<a id="sym-1616819"></a>

## boost::asio::experimental::coro::initiate_async_resume::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1058 · function

```
executor_type boost::asio::experimental::coro::initiate_async_resume::get_executor() const
```

Возвращает результат coro_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1058–1061

```
1060 Возвращает coro_->get_executor()
```

<a id="sym-1616820"></a>

## boost::asio::experimental::coro::initiate_async_resume::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1063 · function

```
allocator_type boost::asio::experimental::coro::initiate_async_resume::get_allocator() const
```

Возвращает результат coro_->get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1063–1066

```
1065 Возвращает coro_->get_allocator()
```

<a id="sym-1616821"></a>

## boost::asio::experimental::coro::initiate_async_resume::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1069 · function

```
auto boost::asio::experimental::coro::initiate_async_resume::handle(E exec,WaitHandler && handler,std::true_type,std::true_type)
```

AST · строки 1069–1086

```
1073 Возвращает [this, the_coro = coro_, h = std::forward<WaitHandler>(handler), exec = std::move(exec)]() mutable { assert(the_coro); auto ch = detail::coroutine_handle<promise_type>::from_promise(*the_coro); assert(ch && !ch.done()); the_coro->awaited_from = post_coroutine(std::move(exec), std::move(h)); the_coro->reset_error(); ch.resume(); }
```

<a id="sym-1616822"></a>

## boost::asio::experimental::coro::initiate_async_resume::handle::__anon976917ac0702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1076 · function

```
boost::asio::experimental::coro::initiate_async_resume::handle::__anon976917ac0702()
```

Лямбда AST · строки 1076–1085

```
1073 Захват лямбды — [this, the_coro = coro_, h = std::forward<WaitHandler>(handler), exec = std::move(exec)]
1077 Вызывает assert(the_coro)
1079 Объявляет — auto ch = detail::coroutine_handle<promise_type>::from_promise(*the_coro);
1080 Вызывает assert(ch && !ch.done())
1082 Записывает в the_coro->awaited_from значение post_coroutine(std::move(exec), std::move(h))
1083 Вызывает the_coro->reset_error()
1084 Вызывает ch.resume()
```

<a id="sym-1616823"></a>

## boost::asio::experimental::coro::initiate_async_resume::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1090 · function

```
requires (!std::is_void_v<result_type>)auto boost::asio::experimental::coro::initiate_async_resume::handle(E exec,WaitHandler && handler,std::true_type,std::false_type)
```

AST · строки 1090–1108

```
1094 Возвращает [the_coro = coro_, h = std::forward<WaitHandler>(handler), exec = std::move(exec)]() mutable { assert(the_coro); auto ch = detail::coroutine_handle<promise_type>::from_promise(*the_coro); assert(ch && !ch.done()); the_coro->awaited_from = detail::post_coroutine( exec, std::move(h), the_coro->result_).handle; the_coro->reset_error(); ch.resume(); }
```

<a id="sym-1616824"></a>

## boost::asio::experimental::coro::initiate_async_resume::handle::__anon976917ac0802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1097 · function

```
boost::asio::experimental::coro::initiate_async_resume::handle::__anon976917ac0802()
```

Лямбда AST · строки 1097–1107

```
1094 Захват лямбды — [the_coro = coro_, h = std::forward<WaitHandler>(handler), exec = std::move(exec)]
1098 Вызывает assert(the_coro)
1100 Объявляет — auto ch = detail::coroutine_handle<promise_type>::from_promise(*the_coro);
1101 Вызывает assert(ch && !ch.done())
1103 Записывает в the_coro->awaited_from значение detail::post_coroutine( exec, std::move(h), the_coro->result_).handle
1105 Вызывает the_coro->reset_error()
1106 Вызывает ch.resume()
```

<a id="sym-1616825"></a>

## boost::asio::experimental::coro::initiate_async_resume::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1111 · function

```
auto boost::asio::experimental::coro::initiate_async_resume::handle(E exec,WaitHandler && handler,std::false_type,std::true_type)
```

AST · строки 1111–1141

```
1115 Возвращает [the_coro = coro_, h = std::forward<WaitHandler>(handler), exec = std::move(exec)]() mutable { if (!the_coro) return boost::asio::post(exec, boost::asio::append(std::move(h), detail::coro_error<error_type>::invalid())); auto ch = detail::coroutine_handle<promise_type>::from_promise(*the_coro); if (!ch) return boost::asio::post(exec, boost::asio::append(std::move(h), detail::coro_error<error_type>::invalid())); else if (ch.done()) return boost::asio::post(exec, boost::asio::append(std::move(h), detail::coro_error<error_type>::done())); else { the_coro->awaited_from = detail::post_coroutine( exec, std::move(h), the_coro->error_).handle; the_coro->reset_error(); ch.resume(); } }
```

<a id="sym-1616826"></a>

## boost::asio::experimental::coro::initiate_async_resume::handle::__anon976917ac0902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1118 · function

```
boost::asio::experimental::coro::initiate_async_resume::handle::__anon976917ac0902()
```

Лямбда AST · строки 1118–1140

```
1115 Захват лямбды — [the_coro = coro_, h = std::forward<WaitHandler>(handler), exec = std::move(exec)]
1119 Если (!the_coro)
1120   Возвращает boost::asio::post(exec, boost::asio::append(std::move(h), detail::coro_error<error_type>::invalid()))
1124 Объявляет — auto ch = detail::coroutine_handle<promise_type>::from_promise(*the_coro);
1125 Если (!ch)
1126   Возвращает boost::asio::post(exec, boost::asio::append(std::move(h), detail::coro_error<error_type>::invalid()))
1129 Иначе
1129   Если (ch.done())
1130     Возвращает boost::asio::post(exec, boost::asio::append(std::move(h), detail::coro_error<error_type>::done()))
1133   Иначе
1135     Записывает в the_coro->awaited_from значение detail::post_coroutine( exec, std::move(h), the_coro->error_).handle
1137     Вызывает the_coro->reset_error()
1138     Вызывает ch.resume()
```

<a id="sym-1616827"></a>

## boost::asio::experimental::coro::initiate_async_resume::handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1144 · function

```
auto boost::asio::experimental::coro::initiate_async_resume::handle(E exec,WaitHandler && handler,std::false_type,std::false_type)
```

AST · строки 1144–1175

```
1148 Возвращает [the_coro = coro_, h = std::forward<WaitHandler>(handler), exec = std::move(exec)]() mutable { if (!the_coro) return boost::asio::post(exec, boost::asio::append(std::move(h), detail::coro_error<error_type>::invalid(), result_type{})); auto ch = detail::coroutine_handle<promise_type>::from_promise(*the_coro); if (!ch) return boost::asio::post(exec, boost::asio::append(std::move(h), detail::coro_error<error_type>::invalid(), result_type{})); else if (ch.done()) return boost::asio::post(exec, boost::asio::append(std::move(h), detail::coro_error<error_type>::done(), result_type{})); else { the_coro->awaited_from = detail::post_coroutine( exec, std::move(h), the_coro->error_, the_coro->result_).handle; the_coro->reset_error(); ch.resume(); } }
```

<a id="sym-1616828"></a>

## boost::asio::experimental::coro::initiate_async_resume::handle::__anon976917ac0a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1151 · function

```
boost::asio::experimental::coro::initiate_async_resume::handle::__anon976917ac0a02()
```

Лямбда AST · строки 1151–1174

```
1148 Захват лямбды — [the_coro = coro_, h = std::forward<WaitHandler>(handler), exec = std::move(exec)]
1152 Если (!the_coro)
1153   Возвращает boost::asio::post(exec, boost::asio::append(std::move(h), detail::coro_error<error_type>::invalid(), result_type{}))
1157 Объявляет — auto ch = detail::coroutine_handle<promise_type>::from_promise(*the_coro);
1159 Если (!ch)
1160   Возвращает boost::asio::post(exec, boost::asio::append(std::move(h), detail::coro_error<error_type>::invalid(), result_type{}))
1163 Иначе
1163   Если (ch.done())
1164     Возвращает boost::asio::post(exec, boost::asio::append(std::move(h), detail::coro_error<error_type>::done(), result_type{}))
1167   Иначе
1169     Записывает в the_coro->awaited_from значение detail::post_coroutine( exec, std::move(h), the_coro->error_, the_coro->result_).handle
1171     Вызывает the_coro->reset_error()
1172     Вызывает ch.resume()
```

<a id="sym-1616829"></a>

## boost::asio::experimental::coro::initiate_async_resume::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1178 · function

```
void boost::asio::experimental::coro::initiate_async_resume::operator ()(WaitHandler && handler)
```

AST · строки 1178–1191

```
1180 Объявляет — const auto exec = boost::asio::prefer( get_associated_executor(handler, get_executor()), execution::outstanding_work.tracked);
1184 Записывает в coro_->cancel значение &coro_->cancel_source.emplace()
1185 Записывает в coro_->cancel->state значение cancellation_state( coro_->cancel->slot = get_associated_cancellation_slot(handler))
1187 Вызывает boost::asio::dispatch(get_executor(), handle(exec, std::forward<WaitHandler>(handler), std::integral_constant<bool, is_noexcept>{}, std::is_void<result_type>{}))
```

<a id="sym-1616830"></a>

## boost::asio::experimental::coro::initiate_async_resume::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1194 · function

```
void boost::asio::experimental::coro::initiate_async_resume::operator ()(WaitHandler && handler,Input && input)
```

AST · строки 1194–1212

```
1196 Объявляет — const auto exec = boost::asio::prefer( get_associated_executor(handler, get_executor()), execution::outstanding_work.tracked);
1200 Записывает в coro_->cancel значение &coro_->cancel_source.emplace()
1201 Записывает в coro_->cancel->state значение cancellation_state( coro_->cancel->slot = get_associated_cancellation_slot(handler))
1203 Вызывает boost::asio::dispatch(get_executor(), [h = handle(exec, std::forward<WaitHandler>(handler), std::integral_constant<bool, is_noexcept>{}, std::is_void<result_type>{}), in = std::forward<Input>(input), the_coro = coro_]() mutable { the_coro->input_ = std::move(in); std::move(h)(); })
```

<a id="sym-1616831"></a>

## boost::asio::experimental::coro::initiate_async_resume::operator ()::__anon976917ac0b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/coro.hpp, строка 1208 · function

```
boost::asio::experimental::coro::initiate_async_resume::operator ()::__anon976917ac0b02()
```

Лямбда AST · строки 1208–1211

```
1204 Захват лямбды — [h = handle(exec, std::forward<WaitHandler>(handler), std::integral_constant<bool, is_noexcept>{}, std::is_void<result_type>{}), in = std::forward<Input>(input), the_coro = coro_]
1209 Записывает в the_coro->input_ значение std::move(in)
1210 Вызывает std::move(h)()
```

<a id="sym-1616832"></a>

## boost::asio::experimental::detail::parallel_group_op_result::parallel_group_op_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 41 · function

```
boost::asio::experimental::detail::parallel_group_op_result::parallel_group_op_result()
```

AST · строки 41–44

```
42 Инициализирует — : has_value_(false)
43 Пустое тело функции.
```

<a id="sym-1616833"></a>

## boost::asio::experimental::detail::parallel_group_op_result::parallel_group_op_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 46 · function

```
boost::asio::experimental::detail::parallel_group_op_result::parallel_group_op_result(parallel_group_op_result && other)
```

AST · строки 46–51

```
47 Инициализирует — : has_value_(other.has_value_)
49 Если (has_value_)
50   Операция — new (&u_.value_) T(std::move(other.get()))
```

<a id="sym-1616834"></a>

## boost::asio::experimental::detail::parallel_group_op_result::~parallel_group_op_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 53 · function

```
boost::asio::experimental::detail::parallel_group_op_result::~parallel_group_op_result()
```

AST · строки 53–57

```
55 Если (has_value_)
56   Вызывает u_.value_.~T()
```

<a id="sym-1616835"></a>

## boost::asio::experimental::detail::parallel_group_op_result::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 59 · function

```
T & boost::asio::experimental::detail::parallel_group_op_result::get()
```

Границы Ctags · строки 59–62

```
61 Возвращает u_.value_
```

<a id="sym-1616836"></a>

## boost::asio::experimental::detail::parallel_group_op_result::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 65 · function

```
void boost::asio::experimental::detail::parallel_group_op_result::emplace(Args &&...args)
```

AST · строки 65–69

```
67 Операция — new (&u_.value_) T(std::forward<Args>(args)...)
68 Записывает в has_value_ значение true
```

<a id="sym-1616837"></a>

## boost::asio::experimental::detail::parallel_group_op_result::u::u

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 74 · function

```
boost::asio::experimental::detail::parallel_group_op_result::u::u()
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1616838"></a>

## boost::asio::experimental::detail::parallel_group_op_result::u::~u

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 75 · function

```
boost::asio::experimental::detail::parallel_group_op_result::u::~u()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1616839"></a>

## boost::asio::experimental::detail::parallel_group_completion_handler::parallel_group_completion_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 95 · function

```
boost::asio::experimental::detail::parallel_group_completion_handler::parallel_group_completion_handler(Handler && h)
```

AST · строки 95–102

```
96 Инициализирует — : handler_(std::move(h)), executor_( boost::asio::prefer( boost::asio::get_associated_executor(handler_), execution::outstanding_work.tracked))
101 Пустое тело функции.
```

<a id="sym-1616840"></a>

## boost::asio::experimental::detail::parallel_group_completion_handler::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 104 · function

```
executor_type boost::asio::experimental::detail::parallel_group_completion_handler::get_executor() const
```

AST · строки 104–107

```
106 Возвращает executor_
```

<a id="sym-1616841"></a>

## boost::asio::experimental::detail::parallel_group_completion_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 109 · function

```
void boost::asio::experimental::detail::parallel_group_completion_handler::operator ()()
```

AST · строки 109–112

```
111 Вызывает this->invoke(boost::asio::detail::make_index_sequence<sizeof...(Ops)>())
```

<a id="sym-1616842"></a>

## boost::asio::experimental::detail::parallel_group_completion_handler::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 115 · function

```
void boost::asio::experimental::detail::parallel_group_completion_handler::invoke(boost::asio::detail::index_sequence<I...>)
```

AST · строки 115–118

```
117 Вызывает this->invoke(std::tuple_cat(std::move(std::get<I>(args_).get())...))
```

<a id="sym-1616843"></a>

## boost::asio::experimental::detail::parallel_group_completion_handler::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 121 · function

```
void boost::asio::experimental::detail::parallel_group_completion_handler::invoke(std::tuple<Args...> && args)
```

AST · строки 121–125

```
123 Вызывает this->invoke(std::move(args), boost::asio::detail::index_sequence_for<Args...>())
```

<a id="sym-1616844"></a>

## boost::asio::experimental::detail::parallel_group_completion_handler::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 128 · function

```
void boost::asio::experimental::detail::parallel_group_completion_handler::invoke(std::tuple<Args...> && args,boost::asio::detail::index_sequence<I...>)
```

AST · строки 128–132

```
131 Вызывает std::move(handler_)(completion_order_, std::move(std::get<I>(args))...)
```

<a id="sym-1616845"></a>

## boost::asio::experimental::detail::parallel_group_state::parallel_group_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 150 · function

```
boost::asio::experimental::detail::parallel_group_state::parallel_group_state(Condition && c,Handler && h)
```

AST · строки 150–154

```
151 Инициализирует — : cancellation_condition_(std::move(c)), handler_(std::move(h))
153 Пустое тело функции.
```

<a id="sym-1616846"></a>

## boost::asio::experimental::detail::parallel_group_op_handler::parallel_group_op_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 192 · function

```
boost::asio::experimental::detail::parallel_group_op_handler::parallel_group_op_handler(std::shared_ptr<parallel_group_state<Condition,Handler,Ops...>> state)
```

AST · строки 192–196

```
194 Инициализирует — : state_(std::move(state))
195 Пустое тело функции.
```

<a id="sym-1616847"></a>

## boost::asio::experimental::detail::parallel_group_op_handler::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 198 · function

```
cancellation_slot_type boost::asio::experimental::detail::parallel_group_op_handler::get_cancellation_slot() const
```

AST · строки 198–201

```
200 Возвращает state_->cancellation_signals_[I].slot()
```

<a id="sym-1616848"></a>

## boost::asio::experimental::detail::parallel_group_op_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 204 · function

```
void boost::asio::experimental::detail::parallel_group_op_handler::operator ()(Args...args)
```

AST · строки 204–232

```
207 Записывает в state_->handler_.completion_order_[state_->completed_++] значение I
211 Объявляет — cancellation_type_t cancel_type = state_->cancellation_condition_(args...);
214 Вызывает std::get<I>(state_->handler_.args_).emplace(std::move(args)...)
216 Если (cancel_type != cancellation_type::none)
219   Записывает в state_->cancel_type_ значение cancel_type
223   Если (state_->cancellations_requested_++ == 0)
224     Цикл — for (std::size_t i = 0; i < sizeof...(Ops); ++i)
225       Если (i != I)
226         Вызывает state_->cancellation_signals_[i].emit(cancel_type)
230 Если (--state_->outstanding_ == 0)
231   Вызывает boost::asio::dispatch(std::move(state_->handler_))
```

<a id="sym-1616849"></a>

## boost::asio::experimental::detail::parallel_group_op_handler_with_executor::parallel_group_op_handler_with_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 248 · function

```
boost::asio::experimental::detail::parallel_group_op_handler_with_executor::parallel_group_op_handler_with_executor(std::shared_ptr<parallel_group_state<Condition,Handler,Ops...>> state,executor_type ex)
```

AST · строки 248–256

```
251 Инициализирует — : parallel_group_op_handler<I, Condition, Handler, Ops...>(std::move(state))
253 Записывает в cancel_proxy_ значение &this->state_->cancellation_signals_[I].slot().template emplace<cancel_proxy>(this->state_, std::move(ex))
```

<a id="sym-1616850"></a>

## boost::asio::experimental::detail::parallel_group_op_handler_with_executor::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 258 · function

```
cancellation_slot_type boost::asio::experimental::detail::parallel_group_op_handler_with_executor::get_cancellation_slot() const
```

Возвращает результат cancel_proxy_->signal_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает cancel_proxy_->signal_.slot()
```

<a id="sym-1616851"></a>

## boost::asio::experimental::detail::parallel_group_op_handler_with_executor::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 263 · function

```
executor_type boost::asio::experimental::detail::parallel_group_op_handler_with_executor::get_executor() const
```

AST · строки 263–266

```
265 Возвращает cancel_proxy_->executor_
```

<a id="sym-1616852"></a>

## boost::asio::experimental::detail::parallel_group_op_handler_with_executor::cancel_proxy::cancel_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 271 · function

```
boost::asio::experimental::detail::parallel_group_op_handler_with_executor::cancel_proxy::cancel_proxy(std::shared_ptr<parallel_group_state<Condition,Handler,Ops...>> state,executor_type ex)
```

AST · строки 271–278

```
275 Инициализирует — : state_(std::move(state)), executor_(std::move(ex))
277 Пустое тело функции.
```

<a id="sym-1616853"></a>

## boost::asio::experimental::detail::parallel_group_op_handler_with_executor::cancel_proxy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 280 · function

```
void boost::asio::experimental::detail::parallel_group_op_handler_with_executor::cancel_proxy::operator ()(cancellation_type_t type)
```

AST · строки 280–288

```
282 Если (auto state = state_.lock())
284   Объявляет — boost::asio::cancellation_signal* sig = &signal_;
285   Вызывает boost::asio::dispatch(executor_, [state, sig, type]{ sig->emit(type); })
```

<a id="sym-1616854"></a>

## boost::asio::experimental::detail::parallel_group_op_handler_with_executor::cancel_proxy::operator ()::__anon326b03d20102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 286 · function

```
boost::asio::experimental::detail::parallel_group_op_handler_with_executor::cancel_proxy::operator ()::__anon326b03d20102
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — [state, sig, type]
286 Вызывает sig->emit(type)
```

<a id="sym-1616855"></a>

## boost::asio::experimental::detail::parallel_group_op_launcher::launch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 303 · function

```
void boost::asio::experimental::detail::parallel_group_op_launcher::launch(Op & op,const std::shared_ptr<parallel_group_state<Condition,Handler,Ops...>> & state)
```

AST · строки 303–312

```
307 Операция — typedef associated_executor_t<Op> ex_type;
308 Объявляет — ex_type ex = boost::asio::get_associated_executor(op);
309 Вызывает std::move(op)( parallel_group_op_handler_with_executor<ex_type, I, Condition, Handler, Ops...>(state, std::move(ex)))
```

<a id="sym-1616856"></a>

## boost::asio::experimental::detail::parallel_group_op_launcher::launch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 327 · function

```
void boost::asio::experimental::detail::parallel_group_op_launcher::launch(Op & op,const std::shared_ptr<parallel_group_state<Condition,Handler,Ops...>> & state)
```

AST · строки 327–333

```
331 Вызывает std::move(op)( parallel_group_op_handler<I, Condition, Handler, Ops...>(state))
```

<a id="sym-1616857"></a>

## boost::asio::experimental::detail::parallel_group_cancellation_handler::parallel_group_cancellation_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 339 · function

```
boost::asio::experimental::detail::parallel_group_cancellation_handler::parallel_group_cancellation_handler(std::shared_ptr<parallel_group_state<Condition,Handler,Ops...>> state)
```

AST · строки 339–343

```
341 Инициализирует — : state_(std::move(state))
342 Пустое тело функции.
```

<a id="sym-1616858"></a>

## boost::asio::experimental::detail::parallel_group_cancellation_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 345 · function

```
void boost::asio::experimental::detail::parallel_group_cancellation_handler::operator ()(cancellation_type_t cancel_type)
```

AST · строки 345–355

```
350 Если (cancel_type != cancellation_type::none)
351   Если (auto state = state_.lock())
352     Если (state->cancellations_requested_++ == 0)
353       Цикл — for (std::size_t i = 0; i < sizeof...(Ops); ++i)
354         Вызывает state->cancellation_signals_[i].emit(cancel_type)
```

<a id="sym-1616859"></a>

## boost::asio::experimental::detail::parallel_group_launch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 362 · function

```
void boost::asio::experimental::detail::parallel_group_launch(Condition cancellation_condition,Handler handler,std::tuple<Ops...> & ops,boost::asio::detail::index_sequence<I...>)
```

AST · строки 362–395

```
367 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
371 Операция — typedef parallel_group_state<Condition, Handler, Ops...> state_type;
372 Объявляет — std::shared_ptr<state_type> state = std::allocate_shared<state_type>( boost::asio::detail::recycling_allocator<state_type, boost::asio::detail::thread_info_base::parallel_group_tag>(), std::move(cancellation_condition), std::move(handler));
378 Объявляет — int fold[] = { 0, ( parallel_group_op_launcher<I, Ops>::launch(std::get<I>(ops), state), 0 )... };
382 Операция — (void)fold
386 Если ((state->cancellations_requested_ -= sizeof...(Ops)) > 0)
387   Перебор — for (auto& signal : state->cancellation_signals_)
388     Вызывает signal.emit(state->cancel_type_)
391 Если (slot.is_connected())
392   Вызывает slot.template emplace< parallel_group_cancellation_handler< Condition, Handler, Ops...>>(state)
```

<a id="sym-1616860"></a>

## boost::asio::experimental::detail::ranged_parallel_group_completion_handler::ranged_parallel_group_completion_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 416 · function

```
boost::asio::experimental::detail::ranged_parallel_group_completion_handler::ranged_parallel_group_completion_handler(Handler && h,std::size_t size,const Allocator & allocator)
```

AST · строки 416–430

```
418 Инициализирует — : handler_(std::move(h)), executor_( boost::asio::prefer( boost::asio::get_associated_executor(handler_), execution::outstanding_work.tracked)), allocator_(allocator), completion_order_(size, 0, BOOST_ASIO_REBIND_ALLOC(Allocator, std::size_t)(allocator)), args_(BOOST_ASIO_REBIND_ALLOC(Allocator, op_result_type)(allocator))
428 Цикл — for (std::size_t i = 0; i < size; ++i)
429   Вызывает args_.emplace_back()
```

<a id="sym-1616861"></a>

## boost::asio::experimental::detail::ranged_parallel_group_completion_handler::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 432 · function

```
executor_type boost::asio::experimental::detail::ranged_parallel_group_completion_handler::get_executor() const
```

AST · строки 432–435

```
434 Возвращает executor_
```

<a id="sym-1616862"></a>

## boost::asio::experimental::detail::ranged_parallel_group_completion_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 437 · function

```
void boost::asio::experimental::detail::ranged_parallel_group_completion_handler::operator ()()
```

AST · строки 437–442

```
439 Вызывает this->invoke( boost::asio::detail::make_index_sequence< std::tuple_size<op_tuple_type>::value>())
```

<a id="sym-1616863"></a>

## boost::asio::experimental::detail::ranged_parallel_group_completion_handler::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 445 · function

```
void boost::asio::experimental::detail::ranged_parallel_group_completion_handler::invoke(boost::asio::detail::index_sequence<I...>)
```

AST с фрагментами · строки 445–479

```
447 Операция — typedef typename parallel_op_signature_as_tuple< typename ranged_parallel_group_signature< completion_signature_of_t<Op>, Allocator >::raw_type >::type vectors_type;
455 Вложенное определение — vectors_type vectors{
```

<a id="sym-1616864"></a>

## boost::asio::experimental::detail::ranged_parallel_group_state::ranged_parallel_group_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 494 · function

```
boost::asio::experimental::detail::ranged_parallel_group_state::ranged_parallel_group_state(Condition && c,Handler && h,std::size_t size,const Allocator & allocator)
```

AST · строки 494–506

```
496 Инициализирует — : cancellations_requested_(size), outstanding_(size), cancellation_signals_( BOOST_ASIO_REBIND_ALLOC(Allocator, boost::asio::cancellation_signal)(allocator)), cancellation_condition_(std::move(c)), handler_(std::move(h), size, allocator)
504 Цикл — for (std::size_t i = 0; i < size; ++i)
505   Вызывает cancellation_signals_.emplace_back()
```

<a id="sym-1616865"></a>

## boost::asio::experimental::detail::ranged_parallel_group_op_handler::ranged_parallel_group_op_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 546 · function

```
boost::asio::experimental::detail::ranged_parallel_group_op_handler::ranged_parallel_group_op_handler(std::shared_ptr<ranged_parallel_group_state<Condition,Handler,Op,Allocator>> state,std::size_t idx)
```

AST · строки 546–553

```
550 Инициализирует — : state_(std::move(state)), idx_(idx)
552 Пустое тело функции.
```

<a id="sym-1616866"></a>

## boost::asio::experimental::detail::ranged_parallel_group_op_handler::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 555 · function

```
cancellation_slot_type boost::asio::experimental::detail::ranged_parallel_group_op_handler::get_cancellation_slot() const
```

AST · строки 555–558

```
557 Возвращает state_->cancellation_signals_[idx_].slot()
```

<a id="sym-1616867"></a>

## boost::asio::experimental::detail::ranged_parallel_group_op_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 561 · function

```
void boost::asio::experimental::detail::ranged_parallel_group_op_handler::operator ()(Args...args)
```

AST · строки 561–589

```
564 Записывает в state_->handler_.completion_order_[state_->completed_++] значение idx_
568 Объявляет — cancellation_type_t cancel_type = state_->cancellation_condition_(args...);
571 Вызывает state_->handler_.args_[idx_].emplace(std::move(args)...)
573 Если (cancel_type != cancellation_type::none)
576   Записывает в state_->cancel_type_ значение cancel_type
580   Если (state_->cancellations_requested_++ == 0)
581     Цикл — for (std::size_t i = 0; i < state_->cancellation_signals_.size(); ++i)
582       Если (i != idx_)
583         Вызывает state_->cancellation_signals_[i].emit(cancel_type)
587 Если (--state_->outstanding_ == 0)
588   Вызывает boost::asio::dispatch(std::move(state_->handler_))
```

<a id="sym-1616868"></a>

## boost::asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::ranged_parallel_group_op_handler_with_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 608 · function

```
boost::asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::ranged_parallel_group_op_handler_with_executor(std::shared_ptr<ranged_parallel_group_state<Condition,Handler,Op,Allocator>> state,executor_type ex,std::size_t idx)
```

AST · строки 608–618

```
612 Инициализирует — : ranged_parallel_group_op_handler<Condition, Handler, Op, Allocator>( std::move(state), idx)
615 Записывает в cancel_proxy_ значение &this->state_->cancellation_signals_[idx].slot().template emplace<cancel_proxy>(this->state_, std::move(ex))
```

<a id="sym-1616869"></a>

## boost::asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 620 · function

```
cancellation_slot_type boost::asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::get_cancellation_slot() const
```

Возвращает результат cancel_proxy_->signal_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–623

```
622 Возвращает cancel_proxy_->signal_.slot()
```

<a id="sym-1616870"></a>

## boost::asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 625 · function

```
executor_type boost::asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::get_executor() const
```

AST · строки 625–628

```
627 Возвращает cancel_proxy_->executor_
```

<a id="sym-1616871"></a>

## boost::asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::cancel_proxy::cancel_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 633 · function

```
boost::asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::cancel_proxy::cancel_proxy(std::shared_ptr<ranged_parallel_group_state<Condition,Handler,Op,Allocator>> state,executor_type ex)
```

AST · строки 633–640

```
637 Инициализирует — : state_(std::move(state)), executor_(std::move(ex))
639 Пустое тело функции.
```

<a id="sym-1616872"></a>

## boost::asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::cancel_proxy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 642 · function

```
void boost::asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::cancel_proxy::operator ()(cancellation_type_t type)
```

AST · строки 642–650

```
644 Если (auto state = state_.lock())
646   Объявляет — boost::asio::cancellation_signal* sig = &signal_;
647   Вызывает boost::asio::dispatch(executor_, [state, sig, type]{ sig->emit(type); })
```

<a id="sym-1616873"></a>

## boost::asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::cancel_proxy::operator ()::__anon326b03d20202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 648 · function

```
boost::asio::experimental::detail::ranged_parallel_group_op_handler_with_executor::cancel_proxy::operator ()::__anon326b03d20202
```

Лямбда AST · строки 648–648

```
648 Захват лямбды — [state, sig, type]
648 Вызывает sig->emit(type)
```

<a id="sym-1616874"></a>

## boost::asio::experimental::detail::ranged_parallel_group_cancellation_handler::ranged_parallel_group_cancellation_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 664 · function

```
boost::asio::experimental::detail::ranged_parallel_group_cancellation_handler::ranged_parallel_group_cancellation_handler(std::shared_ptr<ranged_parallel_group_state<Condition,Handler,Op,Allocator>> state)
```

AST · строки 664–669

```
667 Инициализирует — : state_(std::move(state))
668 Пустое тело функции.
```

<a id="sym-1616875"></a>

## boost::asio::experimental::detail::ranged_parallel_group_cancellation_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 671 · function

```
void boost::asio::experimental::detail::ranged_parallel_group_cancellation_handler::operator ()(cancellation_type_t cancel_type)
```

AST · строки 671–681

```
676 Если (cancel_type != cancellation_type::none)
677   Если (auto state = state_.lock())
678     Если (state->cancellations_requested_++ == 0)
679       Цикл — for (std::size_t i = 0; i < state->cancellation_signals_.size(); ++i)
680         Вызывает state->cancellation_signals_[i].emit(cancel_type)
```

<a id="sym-1616876"></a>

## boost::asio::experimental::detail::ranged_parallel_group_launch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 689 · function

```
void boost::asio::experimental::detail::ranged_parallel_group_launch(Condition cancellation_condition,Handler handler,Range && range,const Allocator & allocator)
```

AST · строки 689–732

```
694 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
698 Операция — typedef decay_t<decltype(*declval<typename Range::iterator>())> op_type;
701 Операция — typedef ranged_parallel_group_state<Condition, Handler, op_type, Allocator> state_type;
703 Объявляет — std::shared_ptr<state_type> state = std::allocate_shared<state_type>( boost::asio::detail::recycling_allocator<state_type, boost::asio::detail::thread_info_base::parallel_group_tag>(), std::move(cancellation_condition), std::move(handler), range.size(), allocator);
709 Объявляет — std::size_t idx = 0;
710 Объявляет — std::size_t range_size = range.size();
711 Перебор — for (auto&& op : std::forward<Range>(range))
713   Операция — typedef associated_executor_t<op_type> ex_type;
714   Объявляет — ex_type ex = boost::asio::get_associated_executor(op);
715   Вызывает std::move(op)( ranged_parallel_group_op_handler_with_executor< ex_type, Condition, Handler, op_type, Allocator>( state, std::move(ex), idx++))
723 Если ((state->cancellations_requested_ -= range_size) > 0)
724   Перебор — for (auto& signal : state->cancellation_signals_)
725     Вызывает signal.emit(state->cancel_type_)
728 Если (slot.is_connected())
729   Вызывает slot.template emplace< ranged_parallel_group_cancellation_handler< Condition, Handler, op_type, Allocator>>(state)
```

<a id="sym-1616877"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 744 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const experimental::detail::parallel_group_completion_handler<Handler,Ops...> & h)
```

AST · строки 744–749

```
748 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1616878"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 751 · function

```
auto boost::asio::associator::get(const experimental::detail::parallel_group_completion_handler<Handler,Ops...> & h,const DefaultCandidate & c)
```

AST · строки 751–758

```
757 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1616879"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 769 · function

```
Associator<Handler,DefaultCandidate>::type boost::asio::associator::get(const experimental::detail::ranged_parallel_group_completion_handler<Handler,Op,Allocator> & h)
```

AST · строки 769–774

```
773 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_)
```

<a id="sym-1616880"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/parallel_group.hpp, строка 776 · function

```
auto boost::asio::associator::get(const experimental::detail::ranged_parallel_group_completion_handler<Handler,Op,Allocator> & h,const DefaultCandidate & c)
```

AST · строки 776–783

```
782 Возвращает Associator<Handler, DefaultCandidate>::get(h.handler_, c)
```

<a id="sym-1616881"></a>

## boost::asio::experimental::detail::promise_impl::promise_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 46 · function

```
boost::asio::experimental::detail::promise_impl::promise_impl(Allocator allocator,Executor executor)
```

AST · строки 46–49

```
47 Инициализирует — : allocator(std::move(allocator)), executor(std::move(executor))
48 Пустое тело функции.
```

<a id="sym-1616882"></a>

## boost::asio::experimental::detail::promise_impl::promise_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 51 · prototype

```
boost::asio::experimental::detail::promise_impl::promise_impl(const promise_impl &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1616883"></a>

## boost::asio::experimental::detail::promise_impl::~promise_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 53 · function

```
boost::asio::experimental::detail::promise_impl::~promise_impl()
```

AST · строки 53–60

```
55 Если (completion)
56   Вызывает this->cancel_()
58 Если (done)
59   Вызывает reinterpret_cast<result_type*>(&result)->~result_type()
```

<a id="sym-1616884"></a>

## boost::asio::experimental::detail::promise_impl::apply_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 69 · function

```
void boost::asio::experimental::detail::promise_impl::apply_impl(Func f,boost::asio::detail::index_sequence<Idx...>)
```

AST · строки 69–73

```
71 Объявляет — auto& result_type = *reinterpret_cast<promise_impl::result_type*>(&result);
72 Вызывает f(std::get<Idx>(std::move(result_type))...)
```

<a id="sym-1616885"></a>

## boost::asio::experimental::detail::promise_impl::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 76 · function

```
allocator_type boost::asio::experimental::detail::promise_impl::get_allocator()
```

AST · строки 76–76

```
76 Возвращает allocator
```

<a id="sym-1616886"></a>

## boost::asio::experimental::detail::promise_impl::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 79 · function

```
executor_type boost::asio::experimental::detail::promise_impl::get_executor()
```

AST · строки 79–79

```
79 Возвращает executor
```

<a id="sym-1616887"></a>

## boost::asio::experimental::detail::promise_impl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 82 · function

```
void boost::asio::experimental::detail::promise_impl::apply(Func f)
```

AST · строки 82–86

```
84 Вызывает apply_impl(std::forward<Func>(f), boost::asio::detail::make_index_sequence<sizeof...(Ts)>{})
```

<a id="sym-1616888"></a>

## boost::asio::experimental::detail::promise_impl::completion_base::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 90 · prototype

```
void boost::asio::experimental::detail::promise_impl::completion_base::invoke(Ts &&...ts)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1616889"></a>

## boost::asio::experimental::detail::promise_impl::completion_impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 98 · function

```
void boost::asio::experimental::detail::promise_impl::completion_impl::invoke(Ts &&...ts)
```

AST · строки 98–110

```
100 Объявляет — auto h = std::move(handler);
102 Операция — using alloc_t = typename std::allocator_traits< typename boost::asio::decay<Alloc>::type>::template rebind_alloc<completion_impl>;
106 Объявляет — alloc_t alloc_{allocator};
107 Вызывает this->~completion_impl()
108 Вызывает std::allocator_traits<alloc_t>::deallocate(alloc_, this, 1u)
109 Вызывает std::move(h)(std::forward<Ts>(ts)...)
```

<a id="sym-1616890"></a>

## boost::asio::experimental::detail::promise_impl::completion_impl::completion_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 113 · function

```
boost::asio::experimental::detail::promise_impl::completion_impl::completion_impl(Alloc_ && alloc,Handler_ && wh)
```

AST · строки 113–117

```
114 Инициализирует — : handler(std::forward<Handler_>(wh)), allocator(std::forward<Alloc_>(alloc))
116 Пустое тело функции.
```

<a id="sym-1616891"></a>

## boost::asio::experimental::detail::promise_impl::set_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 125 · function

```
void boost::asio::experimental::detail::promise_impl::set_completion(Alloc && alloc,Handler && handler)
```

AST · строки 125–139

```
127 Если (completion)
128   Вызывает cancel_()
130 Операция — using impl_t = completion_impl< typename boost::asio::decay<Alloc>::type, Handler>;
132 Операция — using alloc_t = typename std::allocator_traits< typename boost::asio::decay<Alloc>::type>::template rebind_alloc<impl_t>;
135 Объявляет — alloc_t alloc_{alloc};
136 Объявляет — auto p = std::allocator_traits<alloc_t>::allocate(alloc_, 1u);
137 Записывает в completion значение new (p) impl_t(std::forward<Alloc>(alloc), std::forward<Handler>(handler))
```

<a id="sym-1616892"></a>

## boost::asio::experimental::detail::promise_impl::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 142 · function

```
void boost::asio::experimental::detail::promise_impl::complete(T_ &&...ts)
```

AST · строки 142–146

```
144 Вызывает assert(completion)
145 Вызывает std::exchange(completion, nullptr)->invoke(std::forward<T_>(ts)...)
```

<a id="sym-1616893"></a>

## boost::asio::experimental::detail::promise_impl::complete_with_result_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 149 · function

```
void boost::asio::experimental::detail::promise_impl::complete_with_result_impl(boost::asio::detail::index_sequence<Idx...>)
```

AST · строки 149–153

```
151 Объявляет — auto& result_type = *reinterpret_cast<promise_impl::result_type*>(&result);
152 Вызывает this->complete(std::get<Idx>(std::move(result_type))...)
```

<a id="sym-1616894"></a>

## boost::asio::experimental::detail::promise_impl::complete_with_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 155 · function

```
void boost::asio::experimental::detail::promise_impl::complete_with_result()
```

AST · строки 155–159

```
157 Вызывает complete_with_result_impl( boost::asio::detail::make_index_sequence<sizeof...(Ts)>{})
```

<a id="sym-1616895"></a>

## boost::asio::experimental::detail::promise_impl::cancel_impl_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 162 · function

```
void boost::asio::experimental::detail::promise_impl::cancel_impl_(std::exception_ptr *,T_ * ...)
```

AST · строки 162–169

```
164 Вызывает complete( std::make_exception_ptr( boost::system::system_error( boost::asio::error::operation_aborted)), T_{}...)
```

<a id="sym-1616896"></a>

## boost::asio::experimental::detail::promise_impl::cancel_impl_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 172 · function

```
void boost::asio::experimental::detail::promise_impl::cancel_impl_(boost::system::error_code *,T_ * ...)
```

Передаёт управление complete с аргументами boost::asio::error::operation_aborted, T_{}.... Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает complete(boost::asio::error::operation_aborted, T_{}...)
```

<a id="sym-1616897"></a>

## boost::asio::experimental::detail::promise_impl::cancel_impl_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 178 · function

```
void boost::asio::experimental::detail::promise_impl::cancel_impl_(T_ * ...)
```

Передаёт управление complete с аргументами T_{}.... Сам вызов записан как отдельная инструкция.

AST · строки 178–181

```
180 Вызывает complete(T_{}...)
```

<a id="sym-1616898"></a>

## boost::asio::experimental::detail::promise_impl::cancel_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 183 · function

```
void boost::asio::experimental::detail::promise_impl::cancel_()
```

AST · строки 183–186

```
185 Вызывает cancel_impl_(static_cast<Ts*>(nullptr)...)
```

<a id="sym-1616899"></a>

## boost::asio::experimental::detail::promise_handler::promise_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 199 · function

```
boost::asio::experimental::detail::promise_handler::promise_handler(Allocator allocator,Executor executor)
```

AST · строки 199–205

```
201 Инициализирует — : impl_( std::allocate_shared<promise_impl<void(Ts...), Executor, Allocator>>( allocator, allocator, executor))
204 Пустое тело функции.
```

<a id="sym-1616900"></a>

## boost::asio::experimental::detail::promise_handler::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 211 · function

```
cancellation_slot_type boost::asio::experimental::detail::promise_handler::get_cancellation_slot() const
```

Возвращает результат impl_->cancel.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает impl_->cancel.slot()
```

<a id="sym-1616901"></a>

## boost::asio::experimental::detail::promise_handler::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 218 · function

```
allocator_type boost::asio::experimental::detail::promise_handler::get_allocator() const
```

Возвращает результат impl_->get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает impl_->get_allocator()
```

<a id="sym-1616902"></a>

## boost::asio::experimental::detail::promise_handler::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 225 · function

```
Executor boost::asio::experimental::detail::promise_handler::get_executor() const
```

Возвращает результат impl_->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает impl_->get_executor()
```

<a id="sym-1616903"></a>

## boost::asio::experimental::detail::promise_handler::make_promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 230 · function

```
promise<void (Ts...),executor_type,allocator_type> boost::asio::experimental::detail::promise_handler::make_promise()
```

AST · строки 230–233

```
232 Возвращает promise<void(Ts...), executor_type, allocator_type>{impl_}
```

<a id="sym-1616904"></a>

## boost::asio::experimental::detail::promise_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/promise.hpp, строка 235 · function

```
void boost::asio::experimental::detail::promise_handler::operator ()(std::remove_reference_t<Ts>...ts)
```

AST · строки 235–247

```
237 Вызывает assert(impl_)
239 Операция — using result_type = typename promise_impl< void(Ts...), allocator_type, executor_type>::result_type ;
242 Операция — new (&impl_->result) result_type(std::move(ts)...)
243 Записывает в impl_->done значение true
245 Если (impl_->completion)
246   Вызывает impl_->complete_with_result()
```

<a id="sym-1616905"></a>

## boost::asio::async_result::initiate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 33 · function

```
experimental::coro<void ()noexcept,void,boost::asio::associated_executor_t<Initiation>,Allocator> boost::asio::async_result::initiate_impl(Initiation initiation,std::allocator_arg_t,Allocator,InitArgs...args)
```

AST · строки 33–40

```
38 Операция — co_await deferred_async_operation<R(), Initiation, InitArgs...>( deferred_init_tag{}, std::move(initiation), std::move(args)...)
```

<a id="sym-1616906"></a>

## boost::asio::async_result::initiate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 43 · prototype

```
experimental::coro<void (),void,boost::asio::any_io_executor,Allocator> boost::asio::async_result::initiate_impl(boost::asio::detail::initiation_archetype<R ()>,std::allocator_arg_t,Allocator,InitArgs...args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 52](symbols-1617.md#sym-1616907) · [строка 83](symbols-1617.md#sym-1616910) · [строка 114](symbols-1617.md#sym-1616913) · [строка 143](symbols-1617.md#sym-1616916)

<a id="sym-1616907"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 49 · function

```
auto boost::asio::async_result::initiate(Initiation initiation,experimental::use_coro_t<Allocator> tk,InitArgs &&...args)
```

AST · строки 49–54

```
52 Возвращает initiate_impl(std::move(initiation), std::allocator_arg, tk.get_allocator(), std::forward<InitArgs>(args)...)
```

<a id="sym-1616908"></a>

## boost::asio::async_result::initiate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 62 · function

```
experimental::coro<void ()noexcept,void,boost::asio::associated_executor_t<Initiation>,Allocator> boost::asio::async_result::initiate_impl(Initiation initiation,std::allocator_arg_t,Allocator,InitArgs...args)
```

AST · строки 62–70

```
67 Операция — co_await deferred_async_operation< R(boost::system::error_code), Initiation, InitArgs...>( deferred_init_tag{}, std::move(initiation), std::move(args)...)
```

<a id="sym-1616909"></a>

## boost::asio::async_result::initiate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 73 · prototype

```
experimental::coro<void (),void,boost::asio::any_io_executor,Allocator> boost::asio::async_result::initiate_impl(boost::asio::detail::initiation_archetype<R (boost::system::error_code)>,std::allocator_arg_t,Allocator,InitArgs...args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 52](symbols-1617.md#sym-1616907) · [строка 83](symbols-1617.md#sym-1616910) · [строка 114](symbols-1617.md#sym-1616913) · [строка 143](symbols-1617.md#sym-1616916)

<a id="sym-1616910"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 80 · function

```
auto boost::asio::async_result::initiate(Initiation initiation,experimental::use_coro_t<Allocator> tk,InitArgs &&...args)
```

AST · строки 80–85

```
83 Возвращает initiate_impl(std::move(initiation), std::allocator_arg, tk.get_allocator(), std::forward<InitArgs>(args)...)
```

<a id="sym-1616911"></a>

## boost::asio::async_result::initiate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 93 · function

```
experimental::coro<void (),void,boost::asio::associated_executor_t<Initiation>,Allocator> boost::asio::async_result::initiate_impl(Initiation initiation,std::allocator_arg_t,Allocator,InitArgs...args)
```

AST · строки 93–101

```
98 Операция — co_await deferred_async_operation< R(std::exception_ptr), Initiation, InitArgs...>( deferred_init_tag{}, std::move(initiation), std::move(args)...)
```

<a id="sym-1616912"></a>

## boost::asio::async_result::initiate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 104 · prototype

```
experimental::coro<void (),void,boost::asio::any_io_executor,Allocator> boost::asio::async_result::initiate_impl(boost::asio::detail::initiation_archetype<R (std::exception_ptr)>,std::allocator_arg_t,Allocator,InitArgs...args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 52](symbols-1617.md#sym-1616907) · [строка 83](symbols-1617.md#sym-1616910) · [строка 114](symbols-1617.md#sym-1616913) · [строка 143](symbols-1617.md#sym-1616916)

<a id="sym-1616913"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 111 · function

```
auto boost::asio::async_result::initiate(Initiation initiation,experimental::use_coro_t<Allocator> tk,InitArgs &&...args)
```

AST · строки 111–116

```
114 Возвращает initiate_impl(std::move(initiation), std::allocator_arg, tk.get_allocator(), std::forward<InitArgs>(args)...)
```

<a id="sym-1616914"></a>

## boost::asio::async_result::initiate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 124 · function

```
experimental::coro<void ()noexcept,T,boost::asio::associated_executor_t<Initiation>,Allocator> boost::asio::async_result::initiate_impl(Initiation initiation,std::allocator_arg_t,Allocator,InitArgs...args)
```

AST · строки 124–131

```
129 Завершает корутину — co_return co_await deferred_async_operation<R(T), Initiation, InitArgs...>( deferred_init_tag{}, std::move(initiation), std::move(args)...);
```

<a id="sym-1616915"></a>

## boost::asio::async_result::initiate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 134 · prototype

```
experimental::coro<void ()noexcept,T,boost::asio::any_io_executor,Allocator> boost::asio::async_result::initiate_impl(boost::asio::detail::initiation_archetype<R (T)>,std::allocator_arg_t,Allocator,InitArgs...args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 52](symbols-1617.md#sym-1616907) · [строка 83](symbols-1617.md#sym-1616910) · [строка 114](symbols-1617.md#sym-1616913) · [строка 143](symbols-1617.md#sym-1616916)

<a id="sym-1616916"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 140 · function

```
auto boost::asio::async_result::initiate(Initiation initiation,experimental::use_coro_t<Allocator> tk,InitArgs &&...args)
```

AST · строки 140–145

```
143 Возвращает initiate_impl(std::move(initiation), std::allocator_arg, tk.get_allocator(), std::forward<InitArgs>(args)...)
```

<a id="sym-1616917"></a>

## boost::asio::async_result::initiate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 153 · function

```
experimental::coro<void (),T,boost::asio::associated_executor_t<Initiation>,Allocator> boost::asio::async_result::initiate_impl(Initiation initiation,std::allocator_arg_t,Allocator,InitArgs...args)
```

AST · строки 153–161

```
158 Завершает корутину — co_return co_await deferred_async_operation< R(boost::system::error_code, T), Initiation, InitArgs...>( deferred_init_tag{}, std::move(initiation), std::move(args)...);
```

<a id="sym-1616918"></a>

## boost::asio::async_result::initiate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 164 · prototype

```
experimental::coro<void (),T,boost::asio::any_io_executor,Allocator> boost::asio::async_result::initiate_impl(boost::asio::detail::initiation_archetype<R (boost::system::error_code,T)>,std::allocator_arg_t,Allocator,InitArgs...args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 52](symbols-1617.md#sym-1616907) · [строка 83](symbols-1617.md#sym-1616910) · [строка 114](symbols-1617.md#sym-1616913) · [строка 143](symbols-1617.md#sym-1616916)

<a id="sym-1616919"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 171 · function

```
auto boost::asio::async_result::initiate(Initiation initiation,experimental::use_coro_t<Allocator> tk,InitArgs &&...args)
```

AST · строки 171–176

```
174 Возвращает initiate_impl(std::move(initiation), std::allocator_arg, tk.get_allocator(), std::forward<InitArgs>(args)...)
```

<a id="sym-1616920"></a>

## boost::asio::async_result::initiate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 184 · function

```
experimental::coro<void (),T,boost::asio::associated_executor_t<Initiation>,Allocator> boost::asio::async_result::initiate_impl(Initiation initiation,std::allocator_arg_t,Allocator,InitArgs...args)
```

AST · строки 184–192

```
189 Завершает корутину — co_return co_await deferred_async_operation< R(std::exception_ptr, T), Initiation, InitArgs...>( deferred_init_tag{}, std::move(initiation), std::move(args)...);
```

<a id="sym-1616921"></a>

## boost::asio::async_result::initiate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 195 · prototype

```
experimental::coro<void (),T,boost::asio::any_io_executor,Allocator> boost::asio::async_result::initiate_impl(boost::asio::detail::initiation_archetype<R (std::exception_ptr,T)>,std::allocator_arg_t,Allocator,InitArgs...args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 52](symbols-1617.md#sym-1616907) · [строка 83](symbols-1617.md#sym-1616910) · [строка 114](symbols-1617.md#sym-1616913) · [строка 143](symbols-1617.md#sym-1616916)

<a id="sym-1616922"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_coro.hpp, строка 201 · function

```
auto boost::asio::async_result::initiate(Initiation initiation,experimental::use_coro_t<Allocator> tk,InitArgs &&...args)
```

AST · строки 201–206

```
204 Возвращает initiate_impl(std::move(initiation), std::allocator_arg, tk.get_allocator(), std::forward<InitArgs>(args)...)
```

<a id="sym-1616923"></a>

## boost::asio::async_result::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/impl/use_promise.hpp, строка 46 · function

```
experimental::promise<void (decay_t<Args>...),boost::asio::associated_executor_t<Initiation>,Allocator> boost::asio::async_result::initiate(Initiation initiation,experimental::use_promise_t<Allocator> up,InitArgs...args)
```

AST · строки 46–58

```
51 Операция — using handler_type = experimental::detail::promise_handler< void(decay_t<Args>...), boost::asio::associated_executor_t<Initiation>, Allocator>;
55 Объявляет — handler_type ht{up.get_allocator(), get_associated_executor(initiation)};
56 Вызывает std::move(initiation)(ht, std::move(args)...)
57 Возвращает ht.make_promise()
```

<a id="sym-1616924"></a>

## boost::asio::experimental::detail::parallel_group_launch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/parallel_group.hpp, строка 83 · prototype

```
void boost::asio::experimental::detail::parallel_group_launch(Condition cancellation_condition,Handler handler,std::tuple<Ops...> & ops,boost::asio::detail::index_sequence<I...>)
```

[Разбор связанной реализации](symbols-1617.md#sym-1616859)

<a id="sym-1616925"></a>

## boost::asio::experimental::detail::ranged_parallel_group_launch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/parallel_group.hpp, строка 104 · prototype

```
void boost::asio::experimental::detail::ranged_parallel_group_launch(Condition cancellation_condition,Handler handler,Range && range,const Allocator & allocator)
```

[Разбор связанной реализации](symbols-1617.md#sym-1616876)

<a id="sym-1616926"></a>

## boost::asio::experimental::detail::parallel_group_has_iterator_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/parallel_group.hpp, строка 107 · prototype

```
char (&)[2] boost::asio::experimental::detail::parallel_group_has_iterator_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1616927"></a>

## boost::asio::experimental::detail::parallel_group_has_iterator_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/parallel_group.hpp, строка 110 · prototype

```
char boost::asio::experimental::detail::parallel_group_has_iterator_helper(T *,typename T::iterator * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1616928"></a>

## boost::asio::experimental::parallel_group::initiate_async_wait::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/parallel_group.hpp, строка 149 · function

```
void boost::asio::experimental::parallel_group::initiate_async_wait::operator ()(Handler && h,Condition && c,std::tuple<Ops...> && ops) const
```

AST · строки 149–154

```
151 Вызывает detail::parallel_group_launch( std::forward<Condition>(c), std::forward<Handler>(h), ops, boost::asio::detail::index_sequence_for<Ops...>())
```

<a id="sym-1616929"></a>

## boost::asio::experimental::parallel_group::parallel_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/parallel_group.hpp, строка 161 · function

```
boost::asio::experimental::parallel_group::parallel_group(Ops...ops)
```

AST · строки 161–164

```
162 Инициализирует — : ops_(std::move(ops)...)
163 Пустое тело функции.
```

<a id="sym-1616930"></a>

## boost::asio::experimental::parallel_group::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/parallel_group.hpp, строка 194 · function

```
decltype(boost::asio::async_initiate<CompletionToken,signature> (declval<initiate_async_wait> (),token,std::move (cancellation_condition),std::move (ops_))) boost::asio::experimental::parallel_group::async_wait(CancellationCondition cancellation_condition,CompletionToken && token)
```

AST · строки 194–204

```
201 Возвращает boost::asio::async_initiate<CompletionToken, signature>( initiate_async_wait(), token, std::move(cancellation_condition), std::move(ops_))
```

<a id="sym-1616931"></a>

## boost::asio::experimental::make_parallel_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/parallel_group.hpp, строка 276 · function

```
BOOST_ASIO_NODISCARD parallel_group<Ops...> boost::asio::experimental::make_parallel_group(Ops...ops)
```

AST · строки 276–279

```
278 Возвращает parallel_group<Ops...>(std::move(ops)...)
```

<a id="sym-1616932"></a>

## boost::asio::experimental::ranged_parallel_group::initiate_async_wait::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/parallel_group.hpp, строка 294 · function

```
void boost::asio::experimental::ranged_parallel_group::initiate_async_wait::operator ()(Handler && h,Condition && c,Range && range,const Allocator & allocator) const
```

AST · строки 294–299

```
297 Вызывает detail::ranged_parallel_group_launch(std::move(c), std::move(h), std::forward<Range>(range), allocator)
```

<a id="sym-1616933"></a>

## boost::asio::experimental::ranged_parallel_group::ranged_parallel_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/parallel_group.hpp, строка 307 · function

```
boost::asio::experimental::ranged_parallel_group::ranged_parallel_group(Range range,const Allocator & allocator=Allocator ())
```

AST · строки 307–312

```
309 Инициализирует — : range_(std::move(range)), allocator_(allocator)
311 Пустое тело функции.
```

<a id="sym-1616934"></a>

## boost::asio::experimental::ranged_parallel_group::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/parallel_group.hpp, строка 345 · function

```
decltype(boost::asio::async_initiate<CompletionToken,signature> (declval<initiate_async_wait> (),token,std::move (cancellation_condition),std::move (range_),allocator_)) boost::asio::experimental::ranged_parallel_group::async_wait(CancellationCondition cancellation_condition,CompletionToken && token)
```

AST · строки 345–357

```
353 Возвращает boost::asio::async_initiate<CompletionToken, signature>( initiate_async_wait(), token, std::move(cancellation_condition), std::move(range_), allocator_)
```

<a id="sym-1616935"></a>

## boost::asio::experimental::make_parallel_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/parallel_group.hpp, строка 393 · function

```
BOOST_ASIO_NODISCARD ranged_parallel_group<decay_t<Range>> boost::asio::experimental::make_parallel_group(Range && range,constraint_t<is_async_operation_range<decay_t<Range>>::value>=0)
```

AST · строки 393–399

```
398 Возвращает ranged_parallel_group<decay_t<Range>>(std::forward<Range>(range))
```

<a id="sym-1616936"></a>

## boost::asio::experimental::make_parallel_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/parallel_group.hpp, строка 440 · function

```
BOOST_ASIO_NODISCARD ranged_parallel_group<decay_t<Range>,Allocator> boost::asio::experimental::make_parallel_group(allocator_arg_t,const Allocator & allocator,Range && range,constraint_t<is_async_operation_range<decay_t<Range>>::value>=0)
```

AST · строки 440–447

```
445 Возвращает ranged_parallel_group<decay_t<Range>, Allocator>( std::forward<Range>(range), allocator)
```

<a id="sym-1616937"></a>

## boost::asio::experimental::promise::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/promise.hpp, строка 108 · function

```
void boost::asio::experimental::promise::cancel(cancellation_type level=cancellation_type::all)
```

AST · строки 108–115

```
110 Если (impl_ && !impl_->done)
112   Вызывает boost::asio::dispatch(impl_->executor, [level, impl = impl_]{ impl->cancel.emit(level); })
```

<a id="sym-1616938"></a>

## boost::asio::experimental::promise::cancel::__anon8e658dd70102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/promise.hpp, строка 113 · function

```
boost::asio::experimental::promise::cancel::__anon8e658dd70102
```

Лямбда AST · строки 113–113

```
113 Захват лямбды — [level, impl = impl_]
113 Вызывает impl->cancel.emit(level)
```

<a id="sym-1616939"></a>

## boost::asio::experimental::promise::completed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/promise.hpp, строка 118 · function

```
bool boost::asio::experimental::promise::completed() const
```

AST · строки 118–121

```
120 Возвращает impl_ && impl_->done
```

<a id="sym-1616940"></a>

## boost::asio::experimental::promise::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/promise.hpp, строка 125 · function

```
boost::asio::experimental::promise::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(CompletionToken,void (Ts...))
```

Границы Ctags · строки 125–132

```
128 Вызывает assert(impl_)
130 Возвращает async_initiate<CompletionToken, void(Ts...)>( initiate_async_wait{impl_}, token)
```

<a id="sym-1616941"></a>

## boost::asio::experimental::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/promise.hpp, строка 134 · prototype

```
boost::asio::experimental::promise::promise()
```

Явное объявление · строки 134–134

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1616942"></a>

## boost::asio::experimental::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/promise.hpp, строка 135 · prototype

```
boost::asio::experimental::promise::promise(const promise &)
```

Явное объявление · строки 135–135

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1616943"></a>

## boost::asio::experimental::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/promise.hpp, строка 136 · prototype

```
boost::asio::experimental::promise::promise(promise &&)
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1616944"></a>

## boost::asio::experimental::promise::~promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/promise.hpp, строка 142 · function

```
boost::asio::experimental::promise::~promise()
```

Передаёт управление cancel без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 142–142

```
142 Вызывает cancel()
```

<a id="sym-1616945"></a>

## boost::asio::experimental::promise::promise

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/promise.hpp, строка 153 · function

```
boost::asio::experimental::promise::promise(std::shared_ptr<detail::promise_impl<void (Ts...),Executor,Allocator>> impl)
```

AST · строки 153–158

```
156 Инициализирует — : impl_(impl)
157 Пустое тело функции.
```

<a id="sym-1616946"></a>

## boost::asio::experimental::promise::initiate_async_wait::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/promise.hpp, строка 166 · function

```
void boost::asio::experimental::promise::initiate_async_wait::operator ()(WaitHandler && handler) const
```

AST · строки 166–215

```
168 Объявляет — const auto alloc = get_associated_allocator( handler, self_->get_allocator());
171 Объявляет — auto cancel = get_associated_cancellation_slot(handler);
173 Если (self_->done)
175   Объявляет — auto exec = boost::asio::get_associated_executor( handler, self_->get_executor());
178   Вызывает boost::asio::post(exec, [self = std::move(self_), handler = std::forward<WaitHandler>(handler)]() mutable { self->apply(std::move(handler)); })
185 Иначе
187   Если (cancel.is_connected())
189     Операция — struct cancel_handler { std::weak_ptr<detail::promise_impl< void(Ts...), Executor, Allocator>> self; cancel_handler( std::weak_ptr<detail::promise_impl< void(Ts...), Executor, Allocator>> self) : self(std::move(self)) { } void operator()(cancellation_type level) const { if (auto p = self.lock()) { p->cancel.emit(level); p->cancel_(); } } }
210     Вызывает cancel.template emplace<cancel_handler>(self_)
213   Вызывает self_->set_completion(alloc, std::forward<WaitHandler>(handler))
```

<a id="sym-1616947"></a>

## boost::asio::experimental::promise::initiate_async_wait::operator ()::__anon8e658dd70202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/promise.hpp, строка 181 · function

```
boost::asio::experimental::promise::initiate_async_wait::operator ()::__anon8e658dd70202()
```

Лямбда AST · строки 181–183

```
179 Захват лямбды — [self = std::move(self_), handler = std::forward<WaitHandler>(handler)]
182 Вызывает self->apply(std::move(handler))
```

<a id="sym-1616948"></a>

## boost::asio::experimental::promise::initiate_async_wait::operator ()::cancel_handler::cancel_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/promise.hpp, строка 194 · function

```
boost::asio::experimental::promise::initiate_async_wait::operator ()::cancel_handler::cancel_handler(std::weak_ptr<detail::promise_impl<void (Ts...),Executor,Allocator>> self)
```

AST · строки 194–199

```
197 Инициализирует — : self(std::move(self))
198 Пустое тело функции.
```

<a id="sym-1616949"></a>

## boost::asio::experimental::promise::initiate_async_wait::operator ()::cancel_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/promise.hpp, строка 201 · function

```
void boost::asio::experimental::promise::initiate_async_wait::operator ()::cancel_handler::operator ()(cancellation_type level) const
```

AST · строки 201–208

```
203 Если (auto p = self.lock())
205   Вызывает p->cancel.emit(level)
206   Вызывает p->cancel_()
```

<a id="sym-1616950"></a>

## boost::asio::experimental::use_coro_t::use_coro_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/use_coro.hpp, строка 64 · function

```
boost::asio::experimental::use_coro_t::use_coro_t(allocator_type allocator=allocator_type{} ,boost::asio::detail::source_location location=boost::asio::detail::source_location::current ())
```

Границы Ctags · строки 64–86

```
85 Пустое тело функции.
```

<a id="sym-1616951"></a>

## boost::asio::experimental::use_coro_t::rebind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/use_coro.hpp, строка 90 · function

```
use_coro_t<OtherAllocator> boost::asio::experimental::use_coro_t::rebind(const OtherAllocator & allocator) const
```

AST · строки 90–93

```
92 Возвращает use_future_t<OtherAllocator>(allocator)
```

<a id="sym-1616952"></a>

## boost::asio::experimental::use_coro_t::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/use_coro.hpp, строка 96 · function

```
allocator_type boost::asio::experimental::use_coro_t::get_allocator() const
```

AST · строки 96–99

```
98 Возвращает allocator_
```

<a id="sym-1616953"></a>

## boost::asio::experimental::use_coro_t::use_coro_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/use_coro.hpp, строка 102 · function

```
boost::asio::experimental::use_coro_t::use_coro_t(const char * file_name,int line,const char * function_name,allocator_type allocator=allocator_type{})
```

Границы Ctags · строки 102–117

```
112 Ветка препроцессора — #if !defined(BOOST_ASIO_ENABLE_HANDLER_TRACKING)
113   Операция — (void)file_name
114   Операция — (void)line
115   Операция — (void)function_name
```

<a id="sym-1616954"></a>

## boost::asio::experimental::use_coro_t::executor_with_default::executor_with_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/use_coro.hpp, строка 129 · function

```
boost::asio::experimental::use_coro_t::executor_with_default::executor_with_default(const InnerExecutor1 & ex,constraint_t<conditional_t<!is_same<InnerExecutor1,executor_with_default>::value,is_convertible<InnerExecutor1,InnerExecutor>,false_type>::value>=0)
```

AST · строки 129–139

```
137 Инициализирует — : InnerExecutor(ex)
138 Пустое тело функции.
```

<a id="sym-1616955"></a>

## boost::asio::experimental::use_coro_t::as_default_on

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/use_coro.hpp, строка 154 · function

```
decay_t<T>::rebind_executor::other boost::asio::experimental::use_coro_t::as_default_on(T && object)
```

AST с фрагментами · строки 154–159

```
156 Возвращает typename decay_t<T>::template rebind_executor< executor_with_default<typename decay_t<T>::executor_type> >::other(static_cast<T&&>(object))
```

<a id="sym-1616956"></a>

## boost::asio::experimental::use_promise_t::use_promise_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/use_promise.hpp, строка 37 · function

```
boost::asio::experimental::use_promise_t::use_promise_t()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1616957"></a>

## boost::asio::experimental::use_promise_t::use_promise_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/use_promise.hpp, строка 42 · function

```
boost::asio::experimental::use_promise_t::use_promise_t(const Allocator & allocator)
```

AST · строки 42–45

```
43 Инициализирует — : allocator_(allocator)
44 Пустое тело функции.
```

<a id="sym-1616958"></a>

## boost::asio::experimental::use_promise_t::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/use_promise.hpp, строка 48 · function

```
allocator_type boost::asio::experimental::use_promise_t::get_allocator() const
```

AST · строки 48–51

```
50 Возвращает allocator_
```

<a id="sym-1616959"></a>

## boost::asio::experimental::use_promise_t::executor_with_default::executor_with_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/use_promise.hpp, строка 62 · function

```
boost::asio::experimental::use_promise_t::executor_with_default::executor_with_default(const InnerExecutor & ex)
```

AST · строки 62–65

```
63 Инициализирует — : InnerExecutor(ex)
64 Пустое тело функции.
```

<a id="sym-1616960"></a>

## boost::asio::experimental::use_promise_t::executor_with_default::executor_with_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/use_promise.hpp, строка 70 · function

```
boost::asio::experimental::use_promise_t::executor_with_default::executor_with_default(const OtherExecutor & ex,constraint_t<is_convertible<OtherExecutor,InnerExecutor>::value>=0)
```

AST · строки 70–76

```
74 Инициализирует — : InnerExecutor(ex)
75 Пустое тело функции.
```

<a id="sym-1616961"></a>

## boost::asio::experimental::use_promise_t::as_default_on

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/use_promise.hpp, строка 85 · function

```
decay_t<T>::rebind_executor::other boost::asio::experimental::use_promise_t::as_default_on(T && object)
```

AST с фрагментами · строки 85–90

```
87 Возвращает typename decay_t<T>::template rebind_executor< executor_with_default<typename decay_t<T>::executor_type> >::other(static_cast<T&&>(object))
```

<a id="sym-1616962"></a>

## boost::asio::experimental::use_promise_t::rebind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/experimental/use_promise.hpp, строка 94 · function

```
use_promise_t<OtherAllocator> boost::asio::experimental::use_promise_t::rebind(const OtherAllocator & allocator) const
```

AST · строки 94–97

```
96 Возвращает use_promise_t<OtherAllocator>(allocator)
```

<a id="sym-1616963"></a>

## boost::asio::file_base::~file_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/file_base.hpp, строка 155 · function

```
boost::asio::file_base::~file_base()
```

AST · строки 155–157

```
156 Пустое тело функции.
```

<a id="sym-1616964"></a>

## boost::asio::generic::basic_endpoint::basic_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 58 · function

```
boost::asio::generic::basic_endpoint::basic_endpoint()
```

AST · строки 58–60

```
59 Пустое тело функции.
```

<a id="sym-1616965"></a>

## boost::asio::generic::basic_endpoint::basic_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 63 · function

```
boost::asio::generic::basic_endpoint::basic_endpoint(const void * socket_address,std::size_t socket_address_size,int socket_protocol=0)
```

AST · строки 63–67

```
65 Инициализирует — : impl_(socket_address, socket_address_size, socket_protocol)
66 Пустое тело функции.
```

<a id="sym-1616966"></a>

## boost::asio::generic::basic_endpoint::basic_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 71 · function

```
boost::asio::generic::basic_endpoint::basic_endpoint(const Endpoint & endpoint)
```

AST · строки 71–74

```
72 Инициализирует — : impl_(endpoint.data(), endpoint.size(), endpoint.protocol().protocol())
73 Пустое тело функции.
```

<a id="sym-1616967"></a>

## boost::asio::generic::basic_endpoint::basic_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 77 · function

```
boost::asio::generic::basic_endpoint::basic_endpoint(const basic_endpoint & other)
```

AST · строки 77–80

```
78 Инициализирует — : impl_(other.impl_)
79 Пустое тело функции.
```

<a id="sym-1616968"></a>

## boost::asio::generic::basic_endpoint::basic_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 83 · function

```
boost::asio::generic::basic_endpoint::basic_endpoint(basic_endpoint && other)
```

AST · строки 83–86

```
84 Инициализирует — : impl_(other.impl_)
85 Пустое тело функции.
```

<a id="sym-1616969"></a>

## boost::asio::generic::basic_endpoint::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 89 · function

```
basic_endpoint & boost::asio::generic::basic_endpoint::operator =(const basic_endpoint & other)
```

Границы Ctags · строки 89–93

```
91 Записывает в impl_ значение other.impl_
92 Возвращает *this
```

<a id="sym-1616970"></a>

## boost::asio::generic::basic_endpoint::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 96 · function

```
basic_endpoint & boost::asio::generic::basic_endpoint::operator =(basic_endpoint && other)
```

Границы Ctags · строки 96–100

```
98 Записывает в impl_ значение other.impl_
99 Возвращает *this
```

<a id="sym-1616971"></a>

## boost::asio::generic::basic_endpoint::protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 103 · function

```
protocol_type boost::asio::generic::basic_endpoint::protocol() const
```

AST · строки 103–106

```
105 Возвращает protocol_type(impl_.family(), impl_.protocol())
```

<a id="sym-1616972"></a>

## boost::asio::generic::basic_endpoint::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 109 · function

```
data_type * boost::asio::generic::basic_endpoint::data()
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает impl_.data()
```

<a id="sym-1616973"></a>

## boost::asio::generic::basic_endpoint::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 115 · function

```
const data_type * boost::asio::generic::basic_endpoint::data() const
```

Возвращает результат impl_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает impl_.data()
```

<a id="sym-1616974"></a>

## boost::asio::generic::basic_endpoint::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 121 · function

```
std::size_t boost::asio::generic::basic_endpoint::size() const
```

Возвращает результат impl_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает impl_.size()
```

<a id="sym-1616975"></a>

## boost::asio::generic::basic_endpoint::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 127 · function

```
void boost::asio::generic::basic_endpoint::resize(std::size_t new_size)
```

Передаёт управление impl_.resize с аргументами new_size. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает impl_.resize(new_size)
```

<a id="sym-1616976"></a>

## boost::asio::generic::basic_endpoint::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 133 · function

```
std::size_t boost::asio::generic::basic_endpoint::capacity() const
```

Возвращает результат impl_.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает impl_.capacity()
```

<a id="sym-1616977"></a>

## boost::asio::generic::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 139 · function

```
bool boost::asio::generic::operator ==(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

Результат определяет оператор == для левого операнда e1.impl_ и правого операнда e2.impl_.

AST · строки 139–143

```
142 Возвращает e1.impl_ == e2.impl_
```

<a id="sym-1616978"></a>

## boost::asio::generic::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 146 · function

```
bool boost::asio::generic::operator !=(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

AST · строки 146–150

```
149 Возвращает !(e1.impl_ == e2.impl_)
```

<a id="sym-1616979"></a>

## boost::asio::generic::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 153 · function

```
bool boost::asio::generic::operator <(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

Результат определяет оператор < для левого операнда e1.impl_ и правого операнда e2.impl_.

AST · строки 153–157

```
156 Возвращает e1.impl_ < e2.impl_
```

<a id="sym-1616980"></a>

## boost::asio::generic::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 160 · function

```
bool boost::asio::generic::operator >(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

Результат определяет оператор < для левого операнда e2.impl_ и правого операнда e1.impl_.

AST · строки 160–164

```
163 Возвращает e2.impl_ < e1.impl_
```

<a id="sym-1616981"></a>

## boost::asio::generic::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 167 · function

```
bool boost::asio::generic::operator <=(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

AST · строки 167–171

```
170 Возвращает !(e2 < e1)
```

<a id="sym-1616982"></a>

## boost::asio::generic::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/basic_endpoint.hpp, строка 174 · function

```
bool boost::asio::generic::operator >=(const basic_endpoint<Protocol> & e1,const basic_endpoint<Protocol> & e2)
```

AST · строки 174–178

```
177 Возвращает !(e1 < e2)
```

<a id="sym-1616983"></a>

## boost::asio::generic::datagram_protocol::datagram_protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/datagram_protocol.hpp, строка 54 · function

```
boost::asio::generic::datagram_protocol::datagram_protocol(int address_family,int socket_protocol)
```

AST · строки 54–58

```
55 Инициализирует — : family_(address_family), protocol_(socket_protocol)
57 Пустое тело функции.
```

<a id="sym-1616984"></a>

## boost::asio::generic::datagram_protocol::datagram_protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/datagram_protocol.hpp, строка 65 · function

```
boost::asio::generic::datagram_protocol::datagram_protocol(const Protocol & source_protocol)
```

AST · строки 65–74

```
66 Инициализирует — : family_(source_protocol.family()), protocol_(source_protocol.protocol())
69 Если (source_protocol.type() != type())
71   Объявляет — std::bad_cast ex;
72   Вызывает boost::asio::detail::throw_exception(ex)
```

<a id="sym-1616985"></a>

## boost::asio::generic::datagram_protocol::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/datagram_protocol.hpp, строка 77 · function

```
int boost::asio::generic::datagram_protocol::type() const
```

Возвращает результат BOOST_ASIO_OS_DEF с аргументами SOCK_DGRAM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает BOOST_ASIO_OS_DEF(SOCK_DGRAM)
```

<a id="sym-1616986"></a>

## boost::asio::generic::datagram_protocol::protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/datagram_protocol.hpp, строка 83 · function

```
int boost::asio::generic::datagram_protocol::protocol() const
```

AST · строки 83–86

```
85 Возвращает protocol_
```

<a id="sym-1616987"></a>

## boost::asio::generic::datagram_protocol::family

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/datagram_protocol.hpp, строка 89 · function

```
int boost::asio::generic::datagram_protocol::family() const
```

AST · строки 89–92

```
91 Возвращает family_
```

<a id="sym-1616988"></a>

## boost::asio::generic::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/datagram_protocol.hpp, строка 95 · function

```
bool boost::asio::generic::operator ==(const datagram_protocol & p1,const datagram_protocol & p2)
```

AST · строки 95–99

```
98 Возвращает p1.family_ == p2.family_ && p1.protocol_ == p2.protocol_
```

<a id="sym-1616989"></a>

## boost::asio::generic::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/datagram_protocol.hpp, строка 102 · function

```
bool boost::asio::generic::operator !=(const datagram_protocol & p1,const datagram_protocol & p2)
```

AST · строки 102–106

```
105 Возвращает !(p1 == p2)
```

<a id="sym-1616990"></a>

## boost::asio::generic::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/endpoint.hpp, строка 35 · prototype

```
BOOST_ASIO_DECL boost::asio::generic::detail::endpoint::endpoint()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1616991"></a>

## boost::asio::generic::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/endpoint.hpp, строка 38 · prototype

```
BOOST_ASIO_DECL boost::asio::generic::detail::endpoint::endpoint(const void * sock_addr,std::size_t sock_addr_size,int sock_protocol)
```

Комментарий исходника

```
Construct an endpoint from the specified raw bytes.
```

<a id="sym-1616992"></a>

## boost::asio::generic::detail::endpoint::endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/endpoint.hpp, строка 42 · function

```
boost::asio::generic::detail::endpoint::endpoint(const endpoint & other)
```

AST · строки 42–47

```
43 Инициализирует — : data_(other.data_), size_(other.size_), protocol_(other.protocol_)
46 Пустое тело функции.
```

<a id="sym-1616993"></a>

## boost::asio::generic::detail::endpoint::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/endpoint.hpp, строка 50 · function

```
endpoint & boost::asio::generic::detail::endpoint::operator =(const endpoint & other)
```

Границы Ctags · строки 50–56

```
52 Записывает в data_ значение other.data_
53 Записывает в size_ значение other.size_
54 Записывает в protocol_ значение other.protocol_
55 Возвращает *this
```

<a id="sym-1616994"></a>

## boost::asio::generic::detail::endpoint::family

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/endpoint.hpp, строка 59 · function

```
int boost::asio::generic::detail::endpoint::family() const
```

AST · строки 59–62

```
61 Возвращает data_.base.sa_family
```

<a id="sym-1616995"></a>

## boost::asio::generic::detail::endpoint::protocol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/endpoint.hpp, строка 65 · function

```
int boost::asio::generic::detail::endpoint::protocol() const
```

AST · строки 65–68

```
67 Возвращает protocol_
```

<a id="sym-1616996"></a>

## boost::asio::generic::detail::endpoint::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/endpoint.hpp, строка 71 · function

```
boost::asio::detail::socket_addr_type * boost::asio::generic::detail::endpoint::data()
```

Применяет унарный оператор & к data_.base и возвращает результат.

AST · строки 71–74

```
73 Возвращает &data_.base
```

<a id="sym-1616997"></a>

## boost::asio::generic::detail::endpoint::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/endpoint.hpp, строка 77 · function

```
const boost::asio::detail::socket_addr_type * boost::asio::generic::detail::endpoint::data() const
```

Применяет унарный оператор & к data_.base и возвращает результат.

AST · строки 77–80

```
79 Возвращает &data_.base
```

<a id="sym-1616998"></a>

## boost::asio::generic::detail::endpoint::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/endpoint.hpp, строка 83 · function

```
std::size_t boost::asio::generic::detail::endpoint::size() const
```

AST · строки 83–86

```
85 Возвращает size_
```

<a id="sym-1616999"></a>

## boost::asio::generic::detail::endpoint::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/endpoint.hpp, строка 89 · prototype

```
BOOST_ASIO_DECL void boost::asio::generic::detail::endpoint::resize(std::size_t size)
```

Комментарий исходника

```
Set the underlying size of the endpoint in the native type.
```

<a id="sym-1617000"></a>

## boost::asio::generic::detail::endpoint::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/generic/detail/endpoint.hpp, строка 92 · function

```
std::size_t boost::asio::generic::detail::endpoint::capacity() const
```

Возвращает результат sizeof с аргументами boost::asio::detail::sockaddr_storage_type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает sizeof(boost::asio::detail::sockaddr_storage_type)
```

