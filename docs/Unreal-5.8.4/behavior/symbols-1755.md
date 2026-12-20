# Записи 1754001–1755000

[По модулям](README.md) · [Предыдущий том](symbols-1754.md) · [Следующий том](symbols-1756.md)

<a id="sym-1754001"></a>

## boost::stacktrace::impl::ref_capture_stacktraces_at_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 65 · prototype

```
BOOST_NOINLINE BOOST_SYMBOL_VISIBLE bool & boost::stacktrace::impl::ref_capture_stacktraces_at_throw()
```

Реализация для этой записи пока не установлена.

<a id="sym-1754002"></a>

## boost::stacktrace::basic_stacktrace::fill

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 79 · function

```
void boost::stacktrace::basic_stacktrace::fill(native_frame_ptr_t * begin,std::size_t size)
```

AST · строки 79–93

```
80 Если (!size)
81   Завершает вызов без значения
84 Вызывает impl_.reserve(static_cast<std::size_t>(size))
85 Цикл — for (std::size_t i = 0; i < size; ++i)
86   Если (!begin[i])
87     Завершает вызов без значения
89   Вызывает impl_.push_back( frame(begin[i]) )
```

<a id="sym-1754003"></a>

## boost::stacktrace::basic_stacktrace::frames_count_from_buffer_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 95 · function

```
std::size_t boost::stacktrace::basic_stacktrace::frames_count_from_buffer_size(std::size_t buffer_size)
```

AST · строки 95–98

```
96 Объявляет — const std::size_t ret = (buffer_size > sizeof(native_frame_ptr_t) ? buffer_size / sizeof(native_frame_ptr_t) : 0);
97 Возвращает (ret > 1024 ? 1024 : ret)
```

<a id="sym-1754004"></a>

## boost::stacktrace::basic_stacktrace::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 100 · function

```
BOOST_NOINLINE void boost::stacktrace::basic_stacktrace::init(std::size_t frames_to_skip,std::size_t max_depth)
```

AST с фрагментами · строки 100–136

```
101 Объявляет — constexpr std::size_t buffer_size = 128;
102 Если (!max_depth)
103   Завершает вызов без значения
106 Фрагмент с неоднозначным синтаксисом — BOOST_TRY { { // Fast path without additional allocations native_frame_ptr_t buffer[buffer_size]
108 Операция — ;
109 Объявляет — const std::size_t frames_count = boost::stacktrace::detail::this_thread_frames::collect(buffer, buffer_size < max_depth ? buffer_size : max_depth, frames_to_skip + 1);
110 Если (buffer_size > frames_count || frames_count == max_depth)
111   Вызывает fill(buffer, frames_count)
112   Завершает вызов без значения
```

<a id="sym-1754005"></a>

## boost::stacktrace::basic_stacktrace::basic_stacktrace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 158 · function

```
BOOST_FORCEINLINE boost::stacktrace::basic_stacktrace::basic_stacktrace()
```

Границы Ctags · строки 158–162

```
161 Вызывает init(0 , static_cast<std::size_t>(-1))
```

<a id="sym-1754006"></a>

## boost::stacktrace::basic_stacktrace::basic_stacktrace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 171 · function

```
BOOST_FORCEINLINE boost::stacktrace::basic_stacktrace::basic_stacktrace(const allocator_type & a)
```

Границы Ctags · строки 171–175

```
174 Вызывает init(0 , static_cast<std::size_t>(-1))
```

<a id="sym-1754007"></a>

## boost::stacktrace::basic_stacktrace::basic_stacktrace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 191 · function

```
BOOST_FORCEINLINE boost::stacktrace::basic_stacktrace::basic_stacktrace(std::size_t skip,std::size_t max_depth,const allocator_type & a=allocator_type ())
```

Передаёт управление init с аргументами skip , max_depth. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 191–195

```
194 Вызывает init(skip , max_depth)
```

<a id="sym-1754008"></a>

## boost::stacktrace::basic_stacktrace::basic_stacktrace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 200 · function

```
boost::stacktrace::basic_stacktrace::basic_stacktrace(const basic_stacktrace & st)
```

AST · строки 200–202

```
201 Инициализирует — : impl_(st.impl_)
202 Пустое тело функции.
```

<a id="sym-1754009"></a>

## boost::stacktrace::basic_stacktrace::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 207 · function

```
basic_stacktrace & boost::stacktrace::basic_stacktrace::operator =(const basic_stacktrace & st)
```

Границы Ctags · строки 207–210

```
208 Записывает в impl_ значение st.impl_
209 Возвращает *this
```

<a id="sym-1754010"></a>

## boost::stacktrace::basic_stacktrace::~basic_stacktrace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 216 · prototype

```
boost::stacktrace::basic_stacktrace::~basic_stacktrace()
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1754011"></a>

## boost::stacktrace::basic_stacktrace::basic_stacktrace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 223 · function

```
boost::stacktrace::basic_stacktrace::basic_stacktrace(basic_stacktrace && st)
```

AST · строки 223–225

```
224 Инициализирует — : impl_(std::move(st.impl_))
225 Пустое тело функции.
```

<a id="sym-1754012"></a>

## boost::stacktrace::basic_stacktrace::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 230 · function

```
basic_stacktrace & boost::stacktrace::basic_stacktrace::operator =(basic_stacktrace && st)
```

Границы Ctags · строки 230–239

```
237 Записывает в impl_ значение std::move(st.impl_)
238 Возвращает *this
```

<a id="sym-1754013"></a>

## boost::stacktrace::basic_stacktrace::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 247 · function

```
size_type boost::stacktrace::basic_stacktrace::size() const
```

Возвращает результат impl_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–249

```
248 Возвращает impl_.size()
```

<a id="sym-1754014"></a>

## boost::stacktrace::basic_stacktrace::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 259 · function

```
const_reference boost::stacktrace::basic_stacktrace::operator [](std::size_t frame_no) const
```

Возвращает результат индексирования impl_ значением frame_no. Проверка допустимости индекса внутри оператора [] зависит от типа impl_.

AST · строки 259–261

```
260 Возвращает impl_[frame_no]
```

<a id="sym-1754015"></a>

## boost::stacktrace::basic_stacktrace::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 266 · function

```
const_iterator boost::stacktrace::basic_stacktrace::begin() const
```

Возвращает результат impl_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает impl_.begin()
```

<a id="sym-1754016"></a>

## boost::stacktrace::basic_stacktrace::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 270 · function

```
const_iterator boost::stacktrace::basic_stacktrace::cbegin() const
```

Возвращает результат impl_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–270

```
270 Возвращает impl_.begin()
```

<a id="sym-1754017"></a>

## boost::stacktrace::basic_stacktrace::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 274 · function

```
const_iterator boost::stacktrace::basic_stacktrace::end() const
```

Возвращает результат impl_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–274

```
274 Возвращает impl_.end()
```

<a id="sym-1754018"></a>

## boost::stacktrace::basic_stacktrace::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 278 · function

```
const_iterator boost::stacktrace::basic_stacktrace::cend() const
```

Возвращает результат impl_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает impl_.end()
```

<a id="sym-1754019"></a>

## boost::stacktrace::basic_stacktrace::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 283 · function

```
const_reverse_iterator boost::stacktrace::basic_stacktrace::rbegin() const
```

Возвращает результат impl_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–283

```
283 Возвращает impl_.rbegin()
```

<a id="sym-1754020"></a>

## boost::stacktrace::basic_stacktrace::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 287 · function

```
const_reverse_iterator boost::stacktrace::basic_stacktrace::crbegin() const
```

Возвращает результат impl_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–287

```
287 Возвращает impl_.rbegin()
```

<a id="sym-1754021"></a>

## boost::stacktrace::basic_stacktrace::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 291 · function

```
const_reverse_iterator boost::stacktrace::basic_stacktrace::rend() const
```

Возвращает результат impl_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–291

```
291 Возвращает impl_.rend()
```

<a id="sym-1754022"></a>

## boost::stacktrace::basic_stacktrace::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 295 · function

```
const_reverse_iterator boost::stacktrace::basic_stacktrace::crend() const
```

Возвращает результат impl_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–295

```
295 Возвращает impl_.rend()
```

<a id="sym-1754023"></a>

## boost::stacktrace::basic_stacktrace::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 304 · function

```
boost::stacktrace::basic_stacktrace::operator bool() const
```

Границы Ctags · строки 304–304

```
304 Возвращает !empty()
```

<a id="sym-1754024"></a>

## boost::stacktrace::basic_stacktrace::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 312 · function

```
bool boost::stacktrace::basic_stacktrace::empty() const
```

AST · строки 312–312

```
312 Возвращает !size()
```

<a id="sym-1754025"></a>

## boost::stacktrace::basic_stacktrace::as_vector

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 314 · function

```
const std::vector<boost::stacktrace::frame,Allocator> & boost::stacktrace::basic_stacktrace::as_vector() const
```

Границы Ctags · строки 314–316

```
315 Возвращает impl_
```

<a id="sym-1754026"></a>

## boost::stacktrace::basic_stacktrace::from_dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 322 · function

```
basic_stacktrace boost::stacktrace::basic_stacktrace::from_dump(std::basic_istream<Char,Trait> & in,const allocator_type & a=allocator_type ())
```

AST · строки 322–347

```
323 Операция — typedef typename std::basic_istream<Char, Trait>::pos_type pos_type;
324 Объявляет — basic_stacktrace ret(0, 0, a);
327 Объявляет — const pos_type pos = in.tellg();
328 Вызывает in.seekg(0, in.end)
329 Объявляет — const std::size_t frames_count = frames_count_from_buffer_size(static_cast<std::size_t>(in.tellg()));
330 Вызывает in.seekg(pos)
332 Если (!frames_count)
333   Возвращает ret
336 Объявляет — native_frame_ptr_t ptr = 0;
337 Вызывает ret.impl_.reserve(frames_count)
338 Цикл с условием — while (in.read(reinterpret_cast<Char*>(&ptr), sizeof(ptr)))
339   Если (!ptr)
340     Выходит из ближайшего цикла или switch — break;
343   Вызывает ret.impl_.push_back(frame(ptr))
346 Возвращает ret
```

<a id="sym-1754027"></a>

## boost::stacktrace::basic_stacktrace::from_dump

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 356 · function

```
basic_stacktrace boost::stacktrace::basic_stacktrace::from_dump(const void * begin,std::size_t buffer_size_in_bytes,const allocator_type & a=allocator_type ())
```

AST · строки 356–375

```
357 Объявляет — basic_stacktrace ret(0, 0, a);
358 Объявляет — const native_frame_ptr_t* first = static_cast<const native_frame_ptr_t*>(begin);
359 Объявляет — const std::size_t frames_count = frames_count_from_buffer_size(buffer_size_in_bytes);
360 Если (!frames_count)
361   Возвращает ret
364 Объявляет — const native_frame_ptr_t* const last = first + frames_count;
365 Вызывает ret.impl_.reserve(frames_count)
366 Цикл — for (; first != last; ++first)
367   Если (!*first)
368     Выходит из ближайшего цикла или switch — break;
371   Вызывает ret.impl_.push_back(frame(*first))
374 Возвращает ret
```

<a id="sym-1754028"></a>

## boost::stacktrace::basic_stacktrace::from_current_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 394 · function

```
basic_stacktrace<Allocator> boost::stacktrace::basic_stacktrace::from_current_exception(const allocator_type & alloc=allocator_type ())
```

AST · строки 394–415

```
396 Объявляет — constexpr std::size_t kStacktraceDumpSize = 4096;
398 Объявляет — const char* trace = nullptr;
399 Ветка препроцессора — #if defined(__GNUC__) && defined(__ELF__)
400   Если (impl::current_exception_stacktrace)
401     Записывает в trace значение impl::current_exception_stacktrace()
403   Ветка препроцессора — #elif defined(BOOST_MSVC)
404     Записывает в trace значение boost_stacktrace_impl_current_exception_stacktrace()
407 Если (trace)
408   Защищённый блок — try
409     Возвращает basic_stacktrace<Allocator>::from_dump(trace, kStacktraceDumpSize, alloc)
410     Обработчик исключения — catch (const std::exception&)
414 Возвращает basic_stacktrace<Allocator>{0, 0, alloc}
```

<a id="sym-1754029"></a>

## boost::stacktrace::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 424 · function

```
bool boost::stacktrace::operator <(const basic_stacktrace<Allocator1> & lhs,const basic_stacktrace<Allocator2> & rhs)
```

AST · строки 424–426

```
425 Возвращает lhs.size() < rhs.size() || (lhs.size() == rhs.size() && lhs.as_vector() < rhs.as_vector())
```

<a id="sym-1754030"></a>

## boost::stacktrace::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 434 · function

```
bool boost::stacktrace::operator ==(const basic_stacktrace<Allocator1> & lhs,const basic_stacktrace<Allocator2> & rhs)
```

AST · строки 434–436

```
435 Возвращает lhs.as_vector() == rhs.as_vector()
```

<a id="sym-1754031"></a>

## boost::stacktrace::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 441 · function

```
bool boost::stacktrace::operator >(const basic_stacktrace<Allocator1> & lhs,const basic_stacktrace<Allocator2> & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 441–443

```
442 Возвращает rhs < lhs
```

<a id="sym-1754032"></a>

## boost::stacktrace::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 446 · function

```
bool boost::stacktrace::operator <=(const basic_stacktrace<Allocator1> & lhs,const basic_stacktrace<Allocator2> & rhs)
```

AST · строки 446–448

```
447 Возвращает !(lhs > rhs)
```

<a id="sym-1754033"></a>

## boost::stacktrace::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 451 · function

```
bool boost::stacktrace::operator >=(const basic_stacktrace<Allocator1> & lhs,const basic_stacktrace<Allocator2> & rhs)
```

AST · строки 451–453

```
452 Возвращает !(lhs < rhs)
```

<a id="sym-1754034"></a>

## boost::stacktrace::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 456 · function

```
bool boost::stacktrace::operator !=(const basic_stacktrace<Allocator1> & lhs,const basic_stacktrace<Allocator2> & rhs)
```

AST · строки 456–458

```
457 Возвращает !(lhs == rhs)
```

<a id="sym-1754035"></a>

## boost::stacktrace::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 462 · function

```
std::size_t boost::stacktrace::hash_value(const basic_stacktrace<Allocator> & st)
```

AST · строки 462–464

```
463 Возвращает boost::hash_range(st.as_vector().begin(), st.as_vector().end())
```

<a id="sym-1754036"></a>

## boost::stacktrace::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 468 · function

```
std::string boost::stacktrace::to_string(const basic_stacktrace<Allocator> & bt)
```

AST · строки 468–474

```
469 Если (!bt)
470   Возвращает std::string()
473 Возвращает boost::stacktrace::detail::to_string(&bt.as_vector()[0], bt.size())
```

<a id="sym-1754037"></a>

## boost::stacktrace::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/stacktrace.hpp, строка 478 · function

```
std::basic_ostream<CharT,TraitsT> & boost::stacktrace::operator <<(std::basic_ostream<CharT,TraitsT> & os,const basic_stacktrace<Allocator> & bt)
```

Границы Ctags · строки 478–480

```
479 Возвращает os << boost::stacktrace::to_string(bt)
```

<a id="sym-1754038"></a>

## boost::stacktrace::this_thread::set_capture_stacktraces_at_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/this_thread.hpp, строка 25 · function

```
void boost::stacktrace::this_thread::set_capture_stacktraces_at_throw(bool enable=true)
```

AST · строки 25–36

```
26 Ветка препроцессора — #if defined(__GNUC__) && defined(__ELF__)
27   Если (impl::ref_capture_stacktraces_at_throw)
28     Записывает в impl::ref_capture_stacktraces_at_throw() значение enable
30   Ветка препроцессора — #elif defined(BOOST_MSVC)
31     Если (bool* p = boost_stacktrace_impl_ref_capture_stacktraces_at_throw())
32       Записывает в *p значение enable
35 Операция — (void)enable
```

<a id="sym-1754039"></a>

## boost::stacktrace::this_thread::get_capture_stacktraces_at_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stacktrace/this_thread.hpp, строка 47 · function

```
bool boost::stacktrace::this_thread::get_capture_stacktraces_at_throw()
```

AST · строки 47–58

```
48 Ветка препроцессора — #if defined(__GNUC__) && defined(__ELF__)
49   Если (impl::ref_capture_stacktraces_at_throw)
50     Возвращает impl::ref_capture_stacktraces_at_throw()
52   Ветка препроцессора — #elif defined(BOOST_MSVC)
53     Если (bool* p = boost_stacktrace_impl_ref_capture_stacktraces_at_throw())
54       Возвращает *p
57 Возвращает false
```

<a id="sym-1754040"></a>

## boost::statechart::asynchronous_state_machine::asynchronous_state_machine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/asynchronous_state_machine.hpp, строка 47 · function

```
boost::statechart::asynchronous_state_machine::asynchronous_state_machine(typename processor_base::my_context ctx)
```

AST · строки 47–50

```
47 Инициализирует — : processor_base( ctx )
49 Пустое тело функции.
```

<a id="sym-1754041"></a>

## boost::statechart::asynchronous_state_machine::~asynchronous_state_machine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/asynchronous_state_machine.hpp, строка 52 · function

```
boost::statechart::asynchronous_state_machine::~asynchronous_state_machine()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1754042"></a>

## boost::statechart::asynchronous_state_machine::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/asynchronous_state_machine.hpp, строка 59 · function

```
void boost::statechart::asynchronous_state_machine::terminate()
```

Передаёт управление processor_base::terminate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает processor_base::terminate()
```

<a id="sym-1754043"></a>

## boost::statechart::asynchronous_state_machine::initiate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/asynchronous_state_machine.hpp, строка 66 · function

```
void boost::statechart::asynchronous_state_machine::initiate_impl()
```

Передаёт управление machine_base::initiate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает machine_base::initiate()
```

<a id="sym-1754044"></a>

## boost::statechart::asynchronous_state_machine::process_event_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/asynchronous_state_machine.hpp, строка 71 · function

```
void boost::statechart::asynchronous_state_machine::process_event_impl(const event_base & evt)
```

Передаёт управление machine_base::process_event с аргументами  evt . Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает machine_base::process_event( evt )
```

<a id="sym-1754045"></a>

## boost::statechart::asynchronous_state_machine::terminate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/asynchronous_state_machine.hpp, строка 76 · function

```
void boost::statechart::asynchronous_state_machine::terminate_impl()
```

Передаёт управление machine_base::terminate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает machine_base::terminate()
```

<a id="sym-1754046"></a>

## boost::statechart::custom_reaction::react

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/custom_reaction.hpp, строка 36 · function

```
detail::reaction_result boost::statechart::custom_reaction::react(State & stt,const EventBase & evt,const IdType & eventType)
```

AST · строки 36–48

```
39 Если ( eventType == Event::static_type() )
41   Возвращает detail::result_utility::get_result( stt.react( *polymorphic_downcast< const Event * >( &evt ) ) )
44 Иначе
46   Возвращает detail::no_reaction
```

<a id="sym-1754047"></a>

## boost::statechart::custom_reaction::react

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/custom_reaction.hpp, строка 60 · function

```
detail::reaction_result boost::statechart::custom_reaction::react(State & stt,const EventBase & evt,const IdType &)
```

AST · строки 60–64

```
63 Возвращает detail::result_utility::get_result( stt.react( evt ) )
```

<a id="sym-1754048"></a>

## boost::statechart::deep_history::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/deep_history.hpp, строка 34 · prototype

```
boost::statechart::deep_history::BOOST_STATIC_ASSERT(DefaultState::context_type::deep_history::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

Комментарий исходника

```

If you receive a
"use of undefined type 'boost::STATIC_ASSERTION_FAILURE<x>'" or similar
compiler error here then you forgot to pass either
statechart::has_deep_history or statechart::has_full_history as the
last parameter of DefaultState's context.
```

<a id="sym-1754049"></a>

## boost::statechart::deep_history::deep_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/deep_history.hpp, строка 47 · function

```
void boost::statechart::deep_history::deep_construct(const context_ptr_type & pContext,outermost_context_base_type & outermostContextBase)
```

AST · строки 47–53

```
51 Вызывает outermostContextBase.template construct_with_deep_history< DefaultState >( pContext )
```

<a id="sym-1754050"></a>

## boost::statechart::deferral::react

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/deferral.hpp, строка 34 · function

```
detail::reaction_result boost::statechart::deferral::react(State & stt,const EventBase &,const IdType & eventType)
```

AST · строки 34–45

```
37 Если ( eventType == Event::static_type() )
39   Возвращает detail::result_utility::get_result( stt.defer_event() )
41 Иначе
43   Возвращает detail::no_reaction
```

<a id="sym-1754051"></a>

## boost::statechart::deferral::react

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/deferral.hpp, строка 57 · function

```
detail::reaction_result boost::statechart::deferral::react(State & stt,const EventBase &,const IdType &)
```

AST · строки 57–61

```
60 Возвращает detail::result_utility::get_result( stt.defer_event() )
```

<a id="sym-1754052"></a>

## boost::statechart::detail::avoid_unused_warning

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/avoid_unused_warning.hpp, строка 21 · function

```
void boost::statechart::detail::avoid_unused_warning(const T &)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1754053"></a>

## boost::statechart::detail::outer_constructor::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/constructor.hpp, строка 67 · function

```
void boost::statechart::detail::outer_constructor::construct(const context_ptr_type & pContext,OutermostContextBase & outermostContextBase)
```

AST · строки 67–79

```
71 Объявляет — const inner_context_ptr_type pInnerContext = to_construct::shallow_construct( pContext, outermostContextBase );
73 Вызывает to_construct::template deep_construct_inner< first_inner_initial_list >( pInnerContext, outermostContextBase )
75 Вызывает constructor< inner_context_list, OutermostContextBase >::construct( pInnerContext, outermostContextBase )
77 Вызывает to_construct::template deep_construct_inner< last_inner_initial_list >( pInnerContext, outermostContextBase )
```

<a id="sym-1754054"></a>

## boost::statechart::detail::inner_constructor::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/constructor.hpp, строка 89 · function

```
void boost::statechart::detail::inner_constructor::construct(const context_ptr_type & pContext,OutermostContextBase & outermostContextBase)
```

Передаёт управление to_construct::deep_construct с аргументами  pContext, outermostContextBase . Сам вызов записан как отдельная инструкция.

AST · строки 89–94

```
93 Вызывает to_construct::deep_construct( pContext, outermostContextBase )
```

<a id="sym-1754055"></a>

## boost::statechart::detail::count_base::count_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/counted_base.hpp, строка 28 · function

```
boost::statechart::detail::count_base::count_base()
```

AST · строки 28–28

```
28 Инициализирует — : count_( 0 )
28 Пустое тело функции.
```

<a id="sym-1754056"></a>

## boost::statechart::detail::count_base::count_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/counted_base.hpp, строка 35 · function

```
boost::statechart::detail::count_base::count_base()
```

AST · строки 35–35

```
35 Инициализирует — : count_( 0 )
35 Пустое тело функции.
```

<a id="sym-1754057"></a>

## boost::statechart::detail::counted_base::ref_counted

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/counted_base.hpp, строка 46 · function

```
bool boost::statechart::detail::counted_base::ref_counted() const
```

Результат определяет оператор != для левого операнда base_type::count_ и правого операнда 0.

AST · строки 46–49

```
48 Возвращает base_type::count_ != 0
```

<a id="sym-1754058"></a>

## boost::statechart::detail::counted_base::ref_count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/counted_base.hpp, строка 51 · function

```
long boost::statechart::detail::counted_base::ref_count() const
```

AST · строки 51–54

```
53 Возвращает base_type::count_
```

<a id="sym-1754059"></a>

## boost::statechart::detail::counted_base::counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/counted_base.hpp, строка 58 · function

```
boost::statechart::detail::counted_base::counted_base()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1754060"></a>

## boost::statechart::detail::counted_base::~counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/counted_base.hpp, строка 59 · function

```
boost::statechart::detail::counted_base::~counted_base()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1754061"></a>

## boost::statechart::detail::counted_base::counted_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/counted_base.hpp, строка 64 · function

```
boost::statechart::detail::counted_base::counted_base(const counted_base &)
```

AST · строки 64–64

```
64 Инициализирует — : base_type()
64 Пустое тело функции.
```

<a id="sym-1754062"></a>

## boost::statechart::detail::counted_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/counted_base.hpp, строка 65 · function

```
counted_base & boost::statechart::detail::counted_base::operator =(const counted_base &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 65–65

```
65 Возвращает *this
```

<a id="sym-1754063"></a>

## boost::statechart::detail::counted_base::add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/counted_base.hpp, строка 72 · function

```
void boost::statechart::detail::counted_base::add_ref() const
```

AST · строки 72–75

```
74 Операция — ++base_type::count_
```

<a id="sym-1754064"></a>

## boost::statechart::detail::counted_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/counted_base.hpp, строка 77 · function

```
bool boost::statechart::detail::counted_base::release() const
```

AST · строки 77–81

```
79 Вызывает BOOST_ASSERT( base_type::count_ > 0 )
80 Возвращает --base_type::count_ == 0
```

<a id="sym-1754065"></a>

## boost::statechart::detail::leaf_state::leaf_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/leaf_state.hpp, строка 31 · function

```
boost::statechart::detail::leaf_state::leaf_state(typename RttiPolicy::id_provider_type idProvider)
```

AST · строки 31–34

```
31 Инициализирует — : base_type( idProvider )
33 Пустое тело функции.
```

<a id="sym-1754066"></a>

## boost::statechart::detail::leaf_state::~leaf_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/leaf_state.hpp, строка 36 · function

```
boost::statechart::detail::leaf_state::~leaf_state()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1754067"></a>

## boost::statechart::detail::leaf_state::set_list_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/leaf_state.hpp, строка 43 · function

```
void boost::statechart::detail::leaf_state::set_list_position(typename base_type::state_list_type::iterator listPosition)
```

Выполняет присваивание listPosition_ из listPosition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–47

```
46 Записывает в listPosition_ значение listPosition
```

<a id="sym-1754068"></a>

## boost::statechart::detail::leaf_state::remove_from_state_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/leaf_state.hpp, строка 52 · function

```
void boost::statechart::detail::leaf_state::remove_from_state_list(typename base_type::state_list_type::iterator & statesEnd,typename base_type::node_state_base_ptr_type & pOutermostUnstableState,bool performFullExit)
```

AST · строки 52–64

```
57 Операция — --statesEnd
58 Вызывает swap( *listPosition_, *statesEnd )
59 Вызывает ( *listPosition_ )->set_list_position( listPosition_ )
60 Объявляет — direct_state_base_ptr_type & pState = *statesEnd;
63 Вызывает pState->exit_impl( pState, pOutermostUnstableState, performFullExit )
```

<a id="sym-1754069"></a>

## boost::statechart::detail::leaf_state::exit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/leaf_state.hpp, строка 66 · prototype

```
void boost::statechart::detail::leaf_state::exit_impl(direct_state_base_ptr_type & pSelf,typename base_type::node_state_base_ptr_type & pOutermostUnstableState,bool performFullExit)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1754070"></a>

## boost::statechart::detail::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/memory.hpp, строка 43 · function

```
void * boost::statechart::detail::allocate(std::size_t size)
```

AST · строки 43–74

```
45 Вызывает avoid_unused_warning( size )
63 Вызывает BOOST_ASSERT( size == sizeof( MostDerived ) )
64 Операция — typedef typename boost::detail::allocator::rebind_to< Allocator, MostDerived >::type md_allocator;
67 Объявляет — md_allocator alloc;
68 Ветка препроцессора — #ifdef BOOST_NO_CXX11_ALLOCATOR
69   Возвращает alloc.allocate( 1, static_cast< MostDerived * >( 0 ) )
70   Ветка препроцессора — #else
71     Операция — typedef std::allocator_traits<md_allocator> md_traits;
72     Возвращает md_traits::allocate( alloc, 1, static_cast< MostDerived * >( 0 ) )
```

<a id="sym-1754071"></a>

## boost::statechart::detail::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/memory.hpp, строка 77 · function

```
void boost::statechart::detail::deallocate(void * pObject)
```

AST · строки 77–89

```
79 Операция — typedef typename boost::detail::allocator::rebind_to< Allocator, MostDerived >::type md_allocator;
82 Объявляет — md_allocator alloc;
83 Ветка препроцессора — #ifdef BOOST_NO_CXX11_ALLOCATOR
84   Вызывает alloc.deallocate( static_cast< MostDerived * >( pObject ), 1 )
85   Ветка препроцессора — #else
86     Операция — typedef std::allocator_traits<md_allocator> md_traits;
87     Вызывает md_traits::deallocate( alloc, static_cast< MostDerived * >( pObject ), 1 )
```

<a id="sym-1754072"></a>

## boost::statechart::detail::node_state_base::node_state_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/node_state.hpp, строка 35 · function

```
boost::statechart::detail::node_state_base::node_state_base(typename RttiPolicy::id_provider_type idProvider)
```

AST · строки 35–38

```
35 Инициализирует — : base_type( idProvider )
37 Пустое тело функции.
```

<a id="sym-1754073"></a>

## boost::statechart::detail::node_state_base::~node_state_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/node_state.hpp, строка 40 · function

```
boost::statechart::detail::node_state_base::~node_state_base()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1754074"></a>

## boost::statechart::detail::node_state_base::exit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/node_state.hpp, строка 49 · prototype

```
void boost::statechart::detail::node_state_base::exit_impl(direct_state_base_ptr_type & pSelf,typename base_type::node_state_base_ptr_type & pOutermostUnstableState,bool performFullExit)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1754075"></a>

## boost::statechart::detail::node_state::node_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/node_state.hpp, строка 62 · function

```
boost::statechart::detail::node_state::node_state(typename RttiPolicy::id_provider_type idProvider)
```

AST · строки 62–70

```
62 Инициализирует — : base_type( idProvider )
65 Цикл — for ( orthogonal_position_type pos = 0; pos < OrthogonalRegionCount::value; ++pos )
68   Записывает в pInnerStates[ pos ] значение 0
```

<a id="sym-1754076"></a>

## boost::statechart::detail::node_state::~node_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/node_state.hpp, строка 72 · function

```
boost::statechart::detail::node_state::~node_state()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1754077"></a>

## boost::statechart::detail::node_state::add_inner_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/node_state.hpp, строка 81 · function

```
void boost::statechart::detail::node_state::add_inner_state(orthogonal_position_type position,state_base_type * pInnerState)
```

AST · строки 81–87

```
84 Вызывает BOOST_ASSERT( ( position < OrthogonalRegionCount::value ) && ( pInnerStates[ position ] == 0 ) )
86 Записывает в pInnerStates[ position ] значение pInnerState
```

<a id="sym-1754078"></a>

## boost::statechart::detail::node_state::remove_inner_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/node_state.hpp, строка 89 · function

```
void boost::statechart::detail::node_state::remove_inner_state(orthogonal_position_type position)
```

AST · строки 89–93

```
91 Вызывает BOOST_ASSERT( position < OrthogonalRegionCount::value )
92 Записывает в pInnerStates[ position ] значение 0
```

<a id="sym-1754079"></a>

## boost::statechart::detail::node_state::remove_from_state_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/node_state.hpp, строка 95 · function

```
void boost::statechart::detail::node_state::remove_from_state_list(typename state_base_type::state_list_type::iterator & statesEnd,typename state_base_type::node_state_base_ptr_type & pOutermostUnstableState,bool performFullExit)
```

AST · строки 95–133

```
101 Объявляет — state_base_type ** const pPastEnd = &pInnerStates[ OrthogonalRegionCount::value ];
105 Объявляет — state_base_type ** const pFirstNonNull = std::find_if( &pInnerStates[ 0 ], pPastEnd, &node_state::is_not_null );
108 Если ( pFirstNonNull == pPastEnd )
112   Вызывает BOOST_ASSERT( get_pointer( pOutermostUnstableState ) == this )
113   Объявляет — typename state_base_type::node_state_base_ptr_type pSelf = pOutermostUnstableState;
115   Вызывает pSelf->exit_impl( pSelf, pOutermostUnstableState, performFullExit )
117 Иначе
120   Цикл — for ( state_base_type ** pState = pPastEnd; pState != pFirstNonNull; )
122     Операция — --pState
126     Если ( *pState != 0 )
128       Вызывает ( *pState )->remove_from_state_list( statesEnd, pOutermostUnstableState, performFullExit )
```

<a id="sym-1754080"></a>

## boost::statechart::detail::node_state::is_not_null

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/node_state.hpp, строка 140 · function

```
bool boost::statechart::detail::node_state::is_not_null(const state_base_type * pInner)
```

Результат определяет оператор != для левого операнда pInner и правого операнда 0.

AST · строки 140–143

```
142 Возвращает pInner != 0
```

<a id="sym-1754081"></a>

## boost::statechart::detail::no_context::no_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/reaction_dispatcher.hpp, строка 33 · prototype

```
void boost::statechart::detail::no_context::no_function(const Event &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1754082"></a>

## boost::statechart::detail::reaction_dispatcher::without_action::react

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/reaction_dispatcher.hpp, строка 45 · function

```
result boost::statechart::detail::reaction_dispatcher::without_action::react(State & stt,const EventBase &)
```

Возвращает результат Reactions::react_without_action с аргументами  stt . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает Reactions::react_without_action( stt )
```

<a id="sym-1754083"></a>

## boost::statechart::detail::reaction_dispatcher::base_with_action::react

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/reaction_dispatcher.hpp, строка 53 · function

```
result boost::statechart::detail::reaction_dispatcher::base_with_action::react(State & stt,const EventBase & evt)
```

Возвращает результат Reactions::react_with_action с аргументами  stt, evt . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает Reactions::react_with_action( stt, evt )
```

<a id="sym-1754084"></a>

## boost::statechart::detail::reaction_dispatcher::base::react

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/reaction_dispatcher.hpp, строка 61 · function

```
result boost::statechart::detail::reaction_dispatcher::base::react(State & stt,const EventBase & evt,const IdType &)
```

AST · строки 61–69

```
64 Операция — typedef typename mpl::if_< is_same< ActionContext, detail::no_context< Event > >, without_action, base_with_action >::type reaction;
68 Возвращает reaction::react( stt, evt )
```

<a id="sym-1754085"></a>

## boost::statechart::detail::reaction_dispatcher::derived_with_action::react

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/reaction_dispatcher.hpp, строка 74 · function

```
result boost::statechart::detail::reaction_dispatcher::derived_with_action::react(State & stt,const EventBase & evt)
```

AST · строки 74–78

```
76 Возвращает Reactions::react_with_action( stt, *polymorphic_downcast< const Event * >( &evt ) )
```

<a id="sym-1754086"></a>

## boost::statechart::detail::reaction_dispatcher::derived::react

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/reaction_dispatcher.hpp, строка 83 · function

```
result boost::statechart::detail::reaction_dispatcher::derived::react(State & stt,const EventBase & evt,const IdType & eventType)
```

AST · строки 83–98

```
86 Если ( eventType == Event::static_type() )
88   Операция — typedef typename mpl::if_< is_same< ActionContext, detail::no_context< Event > >, without_action, derived_with_action >::type reaction;
92   Возвращает reaction::react( stt, evt )
94 Иначе
96   Возвращает detail::result_utility::make_result( detail::no_reaction )
```

<a id="sym-1754087"></a>

## boost::statechart::detail::reaction_dispatcher::react

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/reaction_dispatcher.hpp, строка 102 · function

```
reaction_result boost::statechart::detail::reaction_dispatcher::react(State & stt,const EventBase & evt,const IdType & eventType)
```

AST · строки 102–110

```
105 Операция — typedef typename mpl::if_< is_same< Event, EventBase >, base, derived >::type reaction;
108 Возвращает result_utility::get_result( reaction::react( stt, evt, eventType ) )
```

<a id="sym-1754088"></a>

## boost::statechart::detail::rtti_policy::id_type::id_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 56 · function

```
boost::statechart::detail::rtti_policy::id_type::id_type(const std::type_info & id)
```

AST · строки 56–56

```
56 Инициализирует — : id_( id )
56 Пустое тело функции.
```

<a id="sym-1754089"></a>

## boost::statechart::detail::rtti_policy::id_type::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 58 · function

```
bool boost::statechart::detail::rtti_policy::id_type::operator ==(id_type right) const
```

AST · строки 58–61

```
60 Возвращает ( id_ == right.id_ ) != 0
```

<a id="sym-1754090"></a>

## boost::statechart::detail::rtti_policy::id_type::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 62 · function

```
bool boost::statechart::detail::rtti_policy::id_type::operator !=(id_type right) const
```

AST · строки 62–62

```
62 Возвращает !( *this == right )
```

<a id="sym-1754091"></a>

## boost::statechart::detail::rtti_policy::id_type::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 64 · function

```
bool boost::statechart::detail::rtti_policy::id_type::operator <(id_type right) const
```

AST · строки 64–67

```
66 Возвращает id_.before( right.id_ ) != 0
```

<a id="sym-1754092"></a>

## boost::statechart::detail::rtti_policy::id_type::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 68 · function

```
bool boost::statechart::detail::rtti_policy::id_type::operator >(id_type right) const
```

AST · строки 68–68

```
68 Возвращает right < *this
```

<a id="sym-1754093"></a>

## boost::statechart::detail::rtti_policy::id_type::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 69 · function

```
bool boost::statechart::detail::rtti_policy::id_type::operator >=(id_type right) const
```

AST · строки 69–69

```
69 Возвращает !( *this < right )
```

<a id="sym-1754094"></a>

## boost::statechart::detail::rtti_policy::id_type::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 70 · function

```
bool boost::statechart::detail::rtti_policy::id_type::operator <=(id_type right) const
```

AST · строки 70–70

```
70 Возвращает !( right < *this )
```

<a id="sym-1754095"></a>

## boost::statechart::detail::rtti_policy::rtti_base_type::dynamic_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 91 · function

```
id_type boost::statechart::detail::rtti_policy::rtti_base_type::dynamic_type() const
```

AST · строки 91–98

```
93 Ветка препроцессора — #ifdef BOOST_STATECHART_USE_NATIVE_RTTI
94   Возвращает id_type( typeid( *this ) )
95   Ветка препроцессора — #else
96     Возвращает idProvider_
```

<a id="sym-1754096"></a>

## boost::statechart::detail::rtti_policy::rtti_base_type::custom_dynamic_type_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 102 · function

```
const CustomId * boost::statechart::detail::rtti_policy::rtti_base_type::custom_dynamic_type_ptr() const
```

AST · строки 102–108

```
104 Вызывает BOOST_ASSERT( ( idProvider_->pCustomId_ == 0 ) || ( *idProvider_->pCustomIdType_ == typeid( CustomId ) ) )
107 Возвращает static_cast< const CustomId * >( idProvider_->pCustomId_ )
```

<a id="sym-1754097"></a>

## boost::statechart::detail::rtti_policy::rtti_base_type::rtti_base_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 113 · function

```
boost::statechart::detail::rtti_policy::rtti_base_type::rtti_base_type(id_provider_type)
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1754098"></a>

## boost::statechart::detail::rtti_policy::rtti_base_type::~rtti_base_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 123 · function

```
boost::statechart::detail::rtti_policy::rtti_base_type::~rtti_base_type()
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1754099"></a>

## boost::statechart::detail::rtti_policy::rtti_base_type::~rtti_base_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 125 · function

```
boost::statechart::detail::rtti_policy::rtti_base_type::~rtti_base_type()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1754100"></a>

## boost::statechart::detail::rtti_policy::rtti_base_type::dummy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 133 · function

```
void boost::statechart::detail::rtti_policy::rtti_base_type::dummy()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1754101"></a>

## boost::statechart::detail::rtti_policy::rtti_derived_type::static_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 156 · function

```
id_type boost::statechart::detail::rtti_policy::rtti_derived_type::static_type()
```

AST с фрагментами · строки 156–163

```
158 Ветка препроцессора — #ifdef BOOST_STATECHART_USE_NATIVE_RTTI
159   Возвращает id_type( typeid( const MostDerived ) )
160   Ветка препроцессора — #else
161     Возвращает &id_holder< MostDerived >::idProvider_
```

<a id="sym-1754102"></a>

## boost::statechart::detail::rtti_policy::rtti_derived_type::custom_static_type_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 167 · function

```
const CustomId * boost::statechart::detail::rtti_policy::rtti_derived_type::custom_static_type_ptr()
```

AST · строки 167–175

```
169 Вызывает BOOST_ASSERT( ( id_holder< MostDerived >::idProvider_.pCustomId_ == 0 ) || ( *id_holder< MostDerived >::idProvider_.pCustomIdType_ == typeid( CustomId ) ) )
173 Возвращает static_cast< const CustomId * >( id_holder< MostDerived >::idProvider_.pCustomId_ )
```

<a id="sym-1754103"></a>

## boost::statechart::detail::rtti_policy::rtti_derived_type::custom_static_type_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 178 · function

```
void boost::statechart::detail::rtti_policy::rtti_derived_type::custom_static_type_ptr(const CustomId * pCustomId)
```

AST · строки 178–185

```
180 Ветка препроцессора — #if defined( BOOST_ENABLE_ASSERT_HANDLER ) || !defined( NDEBUG )
181   Записывает в id_holder< MostDerived >::idProvider_.pCustomIdType_ значение &typeid( CustomId )
184 Записывает в id_holder< MostDerived >::idProvider_.pCustomId_ значение pCustomId
```

<a id="sym-1754104"></a>

## boost::statechart::detail::rtti_policy::rtti_derived_type::~rtti_derived_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 190 · function

```
boost::statechart::detail::rtti_policy::rtti_derived_type::~rtti_derived_type()
```

AST · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-1754105"></a>

## boost::statechart::detail::rtti_policy::rtti_derived_type::rtti_derived_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 193 · function

```
boost::statechart::detail::rtti_policy::rtti_derived_type::rtti_derived_type()
```

AST · строки 193–193

```
193 Инициализирует — : Base( false )
193 Пустое тело функции.
```

<a id="sym-1754106"></a>

## boost::statechart::detail::rtti_policy::rtti_derived_type::rtti_derived_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/rtti_policy.hpp, строка 195 · function

```
boost::statechart::detail::rtti_policy::rtti_derived_type::rtti_derived_type()
```

AST · строки 195–195

```
195 Инициализирует — : Base( &id_holder< MostDerived >::idProvider_ )
195 Пустое тело функции.
```

<a id="sym-1754107"></a>

## boost::statechart::detail::state_base::exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/state_base.hpp, строка 71 · function

```
void boost::statechart::detail::state_base::exit()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1754108"></a>

## boost::statechart::detail::state_base::outer_state_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/state_base.hpp, строка 73 · prototype

```
const state_base * boost::statechart::detail::state_base::outer_state_ptr() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1754109"></a>

## boost::statechart::detail::state_base::state_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/state_base.hpp, строка 77 · function

```
boost::statechart::detail::state_base::state_base(typename RttiPolicy::id_provider_type idProvider)
```

AST · строки 77–81

```
77 Инициализирует — : base_type( idProvider ), deferredEvents_( false )
80 Пустое тело функции.
```

<a id="sym-1754110"></a>

## boost::statechart::detail::state_base::~state_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/state_base.hpp, строка 90 · function

```
boost::statechart::detail::state_base::~state_base()
```

AST · строки 90–90

```
90 Пустое тело функции.
```

<a id="sym-1754111"></a>

## boost::statechart::detail::state_base::~state_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/state_base.hpp, строка 95 · function

```
boost::statechart::detail::state_base::~state_base()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1754112"></a>

## boost::statechart::detail::state_base::defer_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/state_base.hpp, строка 103 · function

```
void boost::statechart::detail::state_base::defer_event()
```

Выполняет присваивание deferredEvents_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в deferredEvents_ значение true
```

<a id="sym-1754113"></a>

## boost::statechart::detail::state_base::deferred_events

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/state_base.hpp, строка 108 · function

```
bool boost::statechart::detail::state_base::deferred_events() const
```

AST · строки 108–111

```
110 Возвращает deferredEvents_
```

<a id="sym-1754114"></a>

## boost::statechart::detail::state_base::set_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/state_base.hpp, строка 114 · function

```
void boost::statechart::detail::state_base::set_context(orthogonal_position_type position,Context * pContext)
```

Передаёт управление pContext->add_inner_state с аргументами  position, this . Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает pContext->add_inner_state( position, this )
```

<a id="sym-1754115"></a>

## boost::statechart::detail::state_base::react_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/state_base.hpp, строка 124 · prototype

```
detail::reaction_result boost::statechart::detail::state_base::react_impl(const event_base & evt,typename RttiPolicy::id_type eventType)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1754116"></a>

## boost::statechart::detail::state_base::remove_from_state_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/state_base.hpp, строка 138 · prototype

```
void boost::statechart::detail::state_base::remove_from_state_list(typename state_list_type::iterator & statesEnd,node_state_base_ptr_type & pOutermostUnstableState,bool performFullExit)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1754117"></a>

## boost::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/state_base.hpp, строка 158 · function

```
void boost::intrusive_ptr_add_ref(const::boost::statechart::detail::state_base<Allocator,RttiPolicy> * pBase)
```

Передаёт управление pBase->add_ref без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–162

```
161 Вызывает pBase->add_ref()
```

<a id="sym-1754118"></a>

## boost::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/detail/state_base.hpp, строка 165 · function

```
void boost::intrusive_ptr_release(const::boost::statechart::detail::state_base<Allocator,RttiPolicy> * pBase)
```

AST · строки 165–176

```
168 Если ( pBase->release() )
174   Вызывает BOOST_ASSERT( false )
```

<a id="sym-1754119"></a>

## boost::statechart::event::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event.hpp, строка 38 · function

```
void * boost::statechart::event::operator new(std::size_t size)
```

AST · строки 38–41

```
40 Возвращает detail::allocate< MostDerived, Allocator >( size )
```

<a id="sym-1754120"></a>

## boost::statechart::event::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event.hpp, строка 43 · function

```
void * boost::statechart::event::operator new(std::size_t,void * p)
```

AST · строки 43–46

```
45 Возвращает p
```

<a id="sym-1754121"></a>

## boost::statechart::event::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event.hpp, строка 48 · function

```
void boost::statechart::event::operator delete(void * pEvent)
```

AST · строки 48–51

```
50 Вызывает detail::deallocate< MostDerived, Allocator >( pEvent )
```

<a id="sym-1754122"></a>

## boost::statechart::event::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event.hpp, строка 53 · function

```
void boost::statechart::event::operator delete(void * pEvent,void * p)
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1754123"></a>

## boost::statechart::event::event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event.hpp, строка 59 · function

```
boost::statechart::event::event()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1754124"></a>

## boost::statechart::event::~event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event.hpp, строка 60 · function

```
boost::statechart::event::~event()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1754125"></a>

## boost::statechart::event::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event.hpp, строка 64 · function

```
intrusive_ptr<const event_base> boost::statechart::event::clone() const
```

AST · строки 64–68

```
66 Возвращает intrusive_ptr< const event_base >( new MostDerived( *polymorphic_downcast< const MostDerived * >( this ) ) )
```

<a id="sym-1754126"></a>

## boost::statechart::detail::delete_helper::delete_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_base.hpp, строка 36 · function

```
void boost::statechart::detail::delete_helper::delete_object(const T * pObject)
```

AST · строки 36–39

```
38 Операция — delete pObject
```

<a id="sym-1754127"></a>

## boost::statechart::event_base::intrusive_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_base.hpp, строка 56 · prototype

```
intrusive_ptr<const event_base> boost::statechart::event_base::intrusive_from_this() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1754128"></a>

## boost::statechart::event_base::event_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_base.hpp, строка 60 · function

```
boost::statechart::event_base::event_base(detail::rtti_policy::id_provider_type idProvider)
```

AST · строки 60–63

```
60 Инициализирует — : base_type( idProvider )
62 Пустое тело функции.
```

<a id="sym-1754129"></a>

## boost::statechart::event_base::~event_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_base.hpp, строка 65 · function

```
boost::statechart::event_base::~event_base()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1754130"></a>

## boost::statechart::event_base::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_base.hpp, строка 69 · prototype

```
intrusive_ptr<const event_base> boost::statechart::event_base::clone() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1754131"></a>

## boost::intrusive_ptr_add_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_base.hpp, строка 82 · function

```
void boost::intrusive_ptr_add_ref(const::boost::statechart::event_base * pBase)
```

Передаёт управление pBase->add_ref без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает pBase->add_ref()
```

<a id="sym-1754132"></a>

## boost::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_base.hpp, строка 87 · function

```
void boost::intrusive_ptr_release(const::boost::statechart::event_base * pBase)
```

AST · строки 87–93

```
89 Если ( pBase->release() )
91   Вызывает ::boost::statechart::detail::delete_helper::delete_object( pBase )
```

<a id="sym-1754133"></a>

## statechart::event_base::intrusive_from_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_base.hpp, строка 108 · function

```
intrusive_ptr<const event_base> statechart::event_base::intrusive_from_this() const
```

AST · строки 108–118

```
110 Если ( base_type::ref_counted() )
112   Возвращает intrusive_ptr< const event_base >( this )
114 Иначе
116   Возвращает clone()
```

<a id="sym-1754134"></a>

## boost::statechart::event_processor::~event_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_processor.hpp, строка 28 · function

```
boost::statechart::event_processor::~event_processor()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1754135"></a>

## boost::statechart::event_processor::my_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_processor.hpp, строка 30 · function

```
Scheduler & boost::statechart::event_processor::my_scheduler() const
```

Границы Ctags · строки 30–33

```
32 Возвращает myScheduler_
```

<a id="sym-1754136"></a>

## boost::statechart::event_processor::my_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_processor.hpp, строка 37 · function

```
processor_handle boost::statechart::event_processor::my_handle() const
```

AST · строки 37–40

```
39 Возвращает myHandle_
```

<a id="sym-1754137"></a>

## boost::statechart::event_processor::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_processor.hpp, строка 42 · function

```
void boost::statechart::event_processor::initiate()
```

Передаёт управление initiate_impl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает initiate_impl()
```

<a id="sym-1754138"></a>

## boost::statechart::event_processor::process_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_processor.hpp, строка 47 · function

```
void boost::statechart::event_processor::process_event(const event_base & evt)
```

Передаёт управление process_event_impl с аргументами  evt . Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает process_event_impl( evt )
```

<a id="sym-1754139"></a>

## boost::statechart::event_processor::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_processor.hpp, строка 52 · function

```
void boost::statechart::event_processor::terminate()
```

Передаёт управление terminate_impl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает terminate_impl()
```

<a id="sym-1754140"></a>

## boost::statechart::event_processor::event_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_processor.hpp, строка 61 · function

```
boost::statechart::event_processor::event_processor(my_context ctx)
```

AST · строки 61–65

```
61 Инициализирует — : myScheduler_( ctx.my_scheduler() ), myHandle_( ctx.my_handle() )
64 Пустое тело функции.
```

<a id="sym-1754141"></a>

## boost::statechart::event_processor::initiate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_processor.hpp, строка 69 · prototype

```
void boost::statechart::event_processor::initiate_impl()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1754142"></a>

## boost::statechart::event_processor::process_event_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_processor.hpp, строка 70 · prototype

```
void boost::statechart::event_processor::process_event_impl(const event_base & evt)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1754143"></a>

## boost::statechart::event_processor::terminate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_processor.hpp, строка 71 · prototype

```
void boost::statechart::event_processor::terminate_impl()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1754144"></a>

## boost::statechart::event_processor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/event_processor.hpp, строка 74 · prototype

```
event_processor & boost::statechart::event_processor::operator =(const event_processor &)
```

Комментарий исходника

```
avoids C4512 (assignment operator could not be generated)
```

<a id="sym-1754145"></a>

## boost::statechart::exception_translator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/exception_translator.hpp, строка 38 · function

```
result boost::statechart::exception_translator::operator ()(Action action,ExceptionEventHandler eventHandler)
```

AST · строки 38–48

```
40 Защищённый блок — try
42   Возвращает action()
44   Обработчик исключения — catch ( ... )
46     Возвращает eventHandler( ExceptionEvent() )
```

<a id="sym-1754146"></a>

## boost::statechart::fifo_scheduler::fifo_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 39 · function

```
boost::statechart::fifo_scheduler::fifo_scheduler(bool waitOnEmptyQueue=false)
```

AST · строки 39–42

```
39 Инициализирует — : worker_( waitOnEmptyQueue )
41 Пустое тело функции.
```

<a id="sym-1754147"></a>

## boost::statechart::fifo_scheduler::create_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 49 · function

```
processor_handle boost::statechart::fifo_scheduler::create_processor()
```

AST · строки 49–56

```
51 Объявляет — processor_handle result;
52 Объявляет — work_item item = container_.template create_processor< Processor >( result, *this );
54 Вызывает worker_.queue_work_item( item )
55 Возвращает result
```

<a id="sym-1754148"></a>

## boost::statechart::fifo_scheduler::create_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 59 · function

```
processor_handle boost::statechart::fifo_scheduler::create_processor(Arg1 arg1)
```

AST · строки 59–66

```
61 Объявляет — processor_handle result;
62 Объявляет — work_item item = container_.template create_processor< Processor >( result, *this, arg1 );
64 Вызывает worker_.queue_work_item( item )
65 Возвращает result
```

<a id="sym-1754149"></a>

## boost::statechart::fifo_scheduler::create_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 69 · function

```
processor_handle boost::statechart::fifo_scheduler::create_processor(Arg1 arg1,Arg2 arg2)
```

AST · строки 69–76

```
71 Объявляет — processor_handle result;
72 Объявляет — work_item item = container_.template create_processor< Processor >( result, *this, arg1, arg2 );
74 Вызывает worker_.queue_work_item( item )
75 Возвращает result
```

<a id="sym-1754150"></a>

## boost::statechart::fifo_scheduler::create_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 79 · function

```
processor_handle boost::statechart::fifo_scheduler::create_processor(Arg1 arg1,Arg2 arg2,Arg3 arg3)
```

AST · строки 79–86

```
81 Объявляет — processor_handle result;
82 Объявляет — work_item item = container_.template create_processor< Processor >( result, *this, arg1, arg2, arg3 );
84 Вызывает worker_.queue_work_item( item )
85 Возвращает result
```

<a id="sym-1754151"></a>

## boost::statechart::fifo_scheduler::create_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 91 · function

```
processor_handle boost::statechart::fifo_scheduler::create_processor(Arg1 arg1,Arg2 arg2,Arg3 arg3,Arg4 arg4)
```

AST · строки 91–99

```
94 Объявляет — processor_handle result;
95 Объявляет — work_item item = container_.template create_processor< Processor >( result, *this, arg1, arg2, arg3, arg4 );
97 Вызывает worker_.queue_work_item( item )
98 Возвращает result
```

<a id="sym-1754152"></a>

## boost::statechart::fifo_scheduler::create_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 104 · function

```
processor_handle boost::statechart::fifo_scheduler::create_processor(Arg1 arg1,Arg2 arg2,Arg3 arg3,Arg4 arg4,Arg5 arg5)
```

AST · строки 104–112

```
107 Объявляет — processor_handle result;
108 Объявляет — work_item item = container_.template create_processor< Processor >( result, *this, arg1, arg2, arg3, arg4, arg5 );
110 Вызывает worker_.queue_work_item( item )
111 Возвращает result
```

<a id="sym-1754153"></a>

## boost::statechart::fifo_scheduler::create_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 117 · function

```
processor_handle boost::statechart::fifo_scheduler::create_processor(Arg1 arg1,Arg2 arg2,Arg3 arg3,Arg4 arg4,Arg5 arg5,Arg6 arg6)
```

AST · строки 117–125

```
120 Объявляет — processor_handle result;
121 Объявляет — work_item item = container_.template create_processor< Processor >( result, *this, arg1, arg2, arg3, arg4, arg5, arg6 );
123 Вызывает worker_.queue_work_item( item )
124 Возвращает result
```

<a id="sym-1754154"></a>

## boost::statechart::fifo_scheduler::destroy_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 127 · function

```
void boost::statechart::fifo_scheduler::destroy_processor(const processor_handle & processor)
```

AST · строки 127–131

```
129 Объявляет — work_item item = container_.destroy_processor( processor );
130 Вызывает worker_.queue_work_item( item )
```

<a id="sym-1754155"></a>

## boost::statechart::fifo_scheduler::initiate_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 133 · function

```
void boost::statechart::fifo_scheduler::initiate_processor(const processor_handle & processor)
```

AST · строки 133–137

```
135 Объявляет — work_item item = container_.initiate_processor( processor );
136 Вызывает worker_.queue_work_item( item )
```

<a id="sym-1754156"></a>

## boost::statechart::fifo_scheduler::terminate_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 139 · function

```
void boost::statechart::fifo_scheduler::terminate_processor(const processor_handle & processor)
```

AST · строки 139–143

```
141 Объявляет — work_item item = container_.terminate_processor( processor );
142 Вызывает worker_.queue_work_item( item )
```

<a id="sym-1754157"></a>

## boost::statechart::fifo_scheduler::queue_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 147 · function

```
void boost::statechart::fifo_scheduler::queue_event(const processor_handle & processor,const event_ptr_type & pEvent)
```

AST · строки 147–152

```
150 Объявляет — work_item item = container_.queue_event( processor, pEvent );
151 Вызывает worker_.queue_work_item( item )
```

<a id="sym-1754158"></a>

## boost::statechart::fifo_scheduler::queue_work_item

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 159 · function

```
void boost::statechart::fifo_scheduler::queue_work_item(work_item & item)
```

Передаёт управление worker_.queue_work_item с аргументами  item . Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает worker_.queue_work_item( item )
```

<a id="sym-1754159"></a>

## boost::statechart::fifo_scheduler::queue_work_item

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 168 · function

```
void boost::statechart::fifo_scheduler::queue_work_item(const work_item & item)
```

Передаёт управление worker_.queue_work_item с аргументами  item . Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает worker_.queue_work_item( item )
```

<a id="sym-1754160"></a>

## boost::statechart::fifo_scheduler::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 173 · function

```
void boost::statechart::fifo_scheduler::terminate()
```

Передаёт управление worker_.terminate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает worker_.terminate()
```

<a id="sym-1754161"></a>

## boost::statechart::fifo_scheduler::terminated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 180 · function

```
bool boost::statechart::fifo_scheduler::terminated() const
```

Возвращает результат worker_.terminated без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает worker_.terminated()
```

<a id="sym-1754162"></a>

## boost::statechart::fifo_scheduler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_scheduler.hpp, строка 185 · function

```
unsigned long boost::statechart::fifo_scheduler::operator ()(unsigned long maxEventCount=0)
```

Возвращает результат worker_ с аргументами  maxEventCount . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает worker_( maxEventCount )
```

<a id="sym-1754163"></a>

## boost::statechart::fifo_worker::fifo_worker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_worker.hpp, строка 61 · function

```
boost::statechart::fifo_worker::fifo_worker(bool waitOnEmptyQueue=false)
```

AST · строки 61–68

```
61 Инициализирует — : waitOnEmptyQueue_( waitOnEmptyQueue ), #else fifo_worker() : #endif terminated_( false )
67 Пустое тело функции.
```

<a id="sym-1754164"></a>

## boost::statechart::fifo_worker::queue_work_item

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_worker.hpp, строка 75 · function

```
void boost::statechart::fifo_worker::queue_work_item(work_item & item)
```

AST · строки 75–92

```
77 Если ( item.empty() )
79   Завершает вызов без значения
82 Ветка препроцессора — #ifdef BOOST_HAS_THREADS
83   Объявляет — mutex::scoped_lock lock( mutex_ );
86 Вызывает workQueue_.push_back( work_item() )
87 Вызывает workQueue_.back().swap( item )
89 Ветка препроцессора — #ifdef BOOST_HAS_THREADS
90   Вызывает queueNotEmpty_.notify_one()
```

<a id="sym-1754165"></a>

## boost::statechart::fifo_worker::queue_work_item

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_worker.hpp, строка 98 · function

```
void boost::statechart::fifo_worker::queue_work_item(const work_item & item)
```

AST · строки 98–102

```
100 Объявляет — work_item copy = item;
101 Вызывает queue_work_item( copy )
```

<a id="sym-1754166"></a>

## boost::statechart::fifo_worker::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_worker.hpp, строка 104 · function

```
void boost::statechart::fifo_worker::terminate()
```

AST · строки 104–108

```
106 Объявляет — work_item item = boost::bind( &fifo_worker::terminate_impl, this );
107 Вызывает queue_work_item( item )
```

<a id="sym-1754167"></a>

## boost::statechart::fifo_worker::terminated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_worker.hpp, строка 112 · function

```
bool boost::statechart::fifo_worker::terminated() const
```

AST · строки 112–115

```
114 Возвращает terminated_
```

<a id="sym-1754168"></a>

## boost::statechart::fifo_worker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_worker.hpp, строка 117 · function

```
unsigned long boost::statechart::fifo_worker::operator ()(unsigned long maxItemCount=0)
```

AST · строки 117–139

```
119 Объявляет — unsigned long itemCount = 0;
121 Цикл с условием — while ( !terminated() && ( ( maxItemCount == 0 ) || ( itemCount < maxItemCount ) ) )
124   Объявляет — work_item item = dequeue_item();
126   Если ( item.empty() )
131     Возвращает itemCount
134   Вызывает item()
135   Операция — ++itemCount
138 Возвращает itemCount
```

<a id="sym-1754169"></a>

## boost::statechart::fifo_worker::dequeue_item

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_worker.hpp, строка 143 · function

```
work_item boost::statechart::fifo_worker::dequeue_item()
```

AST · строки 143–176

```
145 Ветка препроцессора — #ifdef BOOST_HAS_THREADS
146   Объявляет — mutex::scoped_lock lock( mutex_ );
148   Если ( !waitOnEmptyQueue_ && workQueue_.empty() )
150     Возвращает work_item()
153   Цикл с условием — while ( workQueue_.empty() )
155     Вызывает queueNotEmpty_.wait( lock )
157   Ветка препроцессора — #else
164     Если ( workQueue_.empty() )
166       Возвращает work_item()
172 Объявляет — work_item result;
173 Вызывает result.swap( workQueue_.front() )
174 Вызывает workQueue_.pop_front()
175 Возвращает result
```

<a id="sym-1754170"></a>

## boost::statechart::fifo_worker::terminate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/fifo_worker.hpp, строка 178 · function

```
void boost::statechart::fifo_worker::terminate_impl()
```

Выполняет присваивание terminated_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–181

```
180 Записывает в terminated_ значение true
```

<a id="sym-1754171"></a>

## boost::statechart::in_state_reaction::reactions::react_without_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/in_state_reaction.hpp, строка 38 · function

```
result boost::statechart::in_state_reaction::reactions::react_without_action(State & stt)
```

Возвращает результат stt.discard_event без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает stt.discard_event()
```

<a id="sym-1754172"></a>

## boost::statechart::in_state_reaction::reactions::react_with_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/in_state_reaction.hpp, строка 43 · function

```
result boost::statechart::in_state_reaction::reactions::react_with_action(State & stt,const Event & evt)
```

AST · строки 43–47

```
45 Вызывает ( stt.template context< ReactionContext >().*pAction )( evt )
46 Возвращает react_without_action( stt )
```

<a id="sym-1754173"></a>

## boost::statechart::in_state_reaction::react

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/in_state_reaction.hpp, строка 56 · function

```
detail::reaction_result boost::statechart::in_state_reaction::react(State & stt,const EventBase & evt,const IdType & eventType)
```

AST · строки 56–63

```
59 Операция — typedef detail::reaction_dispatcher< reactions< State >, State, EventBase, Event, ReactionContext, IdType > dispatcher;
62 Возвращает dispatcher::react( stt, evt, eventType )
```

<a id="sym-1754174"></a>

## boost::statechart::null_exception_translator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/null_exception_translator.hpp, строка 31 · function

```
result boost::statechart::null_exception_translator::operator ()(Action action,ExceptionEventHandler)
```

Возвращает результат action без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает action()
```

<a id="sym-1754175"></a>

## boost::statechart::processor_container::processor_context::processor_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 80 · function

```
boost::statechart::processor_container::processor_context::processor_context(Scheduler & scheduler,const processor_handle & handle)
```

AST · строки 80–86

```
82 Инициализирует — : scheduler_( scheduler ), handle_( handle )
85 Пустое тело функции.
```

<a id="sym-1754176"></a>

## boost::statechart::processor_container::processor_context::my_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 94 · function

```
Scheduler & boost::statechart::processor_container::processor_context::my_scheduler() const
```

Границы Ctags · строки 94–94

```
94 Возвращает scheduler_
```

<a id="sym-1754177"></a>

## boost::statechart::processor_container::processor_context::my_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 95 · function

```
const processor_handle & boost::statechart::processor_container::processor_context::my_handle() const
```

Границы Ctags · строки 95–95

```
95 Возвращает handle_
```

<a id="sym-1754178"></a>

## boost::statechart::processor_container::processor_context::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 102 · prototype

```
processor_context & boost::statechart::processor_container::processor_context::operator =(const processor_context &)
```

Комментарий исходника

```
avoids C4512 (assignment operator could not be generated)
```

<a id="sym-1754179"></a>

## boost::statechart::processor_container::create_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 112 · function

```
WorkItem boost::statechart::processor_container::create_processor(processor_handle & handle,Scheduler & scheduler)
```

AST с фрагментами · строки 112–124

```
114 Объявляет — processor_holder_ptr_type pProcessor = make_processor_holder();
115 Записывает в handle значение pProcessor
116 Операция — typedef void ( processor_container::*impl_fun_ptr )( const processor_holder_ptr_type &, const processor_context & );
118 Объявляет — impl_fun_ptr pImpl = &processor_container::template create_processor_impl0< Processor >;
120 Возвращает WorkItem( boost::bind( pImpl, this, pProcessor, processor_context( scheduler, handle ) ), Allocator() )
```

<a id="sym-1754180"></a>

## boost::statechart::processor_container::create_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 127 · function

```
WorkItem boost::statechart::processor_container::create_processor(processor_handle & handle,Scheduler & scheduler,Arg1 arg1)
```

AST с фрагментами · строки 127–143

```
130 Объявляет — processor_holder_ptr_type pProcessor = make_processor_holder();
131 Записывает в handle значение pProcessor
132 Операция — typedef typename detail::unwrap< Arg1 >::type arg1_type;
133 Операция — typedef void ( processor_container::*impl_fun_ptr )( const processor_holder_ptr_type &, const processor_context &, arg1_type );
136 Объявляет — impl_fun_ptr pImpl = &processor_container::template create_processor_impl1< Processor, arg1_type >;
139 Возвращает WorkItem( boost::bind( pImpl, this, pProcessor, processor_context( scheduler, handle ), arg1 ), Allocator() )
```

<a id="sym-1754181"></a>

## boost::statechart::processor_container::create_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 146 · function

```
WorkItem boost::statechart::processor_container::create_processor(processor_handle & handle,Scheduler & scheduler,Arg1 arg1,Arg2 arg2)
```

AST с фрагментами · строки 146–163

```
149 Объявляет — processor_holder_ptr_type pProcessor = make_processor_holder();
150 Записывает в handle значение pProcessor
151 Операция — typedef typename detail::unwrap< Arg1 >::type arg1_type;
152 Операция — typedef typename detail::unwrap< Arg2 >::type arg2_type;
153 Операция — typedef void ( processor_container::*impl_fun_ptr )( const processor_holder_ptr_type &, const processor_context &, arg1_type, arg2_type );
156 Объявляет — impl_fun_ptr pImpl = &processor_container::template create_processor_impl2< Processor, arg1_type, arg2_type >;
159 Возвращает WorkItem( boost::bind( pImpl, this, pProcessor, processor_context( scheduler, handle ), arg1, arg2 ), Allocator() )
```

<a id="sym-1754182"></a>

## boost::statechart::processor_container::create_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 166 · function

```
WorkItem boost::statechart::processor_container::create_processor(processor_handle & handle,Scheduler & scheduler,Arg1 arg1,Arg2 arg2,Arg3 arg3)
```

AST с фрагментами · строки 166–185

```
170 Объявляет — processor_holder_ptr_type pProcessor = make_processor_holder();
171 Записывает в handle значение pProcessor
172 Операция — typedef typename detail::unwrap< Arg1 >::type arg1_type;
173 Операция — typedef typename detail::unwrap< Arg2 >::type arg2_type;
174 Операция — typedef typename detail::unwrap< Arg3 >::type arg3_type;
175 Операция — typedef void ( processor_container::*impl_fun_ptr )( const processor_holder_ptr_type &, const processor_context &, arg1_type, arg2_type, arg3_type );
178 Объявляет — impl_fun_ptr pImpl = &processor_container::template create_processor_impl3< Processor, arg1_type, arg2_type, arg3_type >;
181 Возвращает WorkItem( boost::bind( pImpl, this, pProcessor, processor_context( scheduler, handle ), arg1, arg2, arg3 ), Allocator() )
```

<a id="sym-1754183"></a>

## boost::statechart::processor_container::create_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 190 · function

```
WorkItem boost::statechart::processor_container::create_processor(processor_handle & handle,Scheduler & scheduler,Arg1 arg1,Arg2 arg2,Arg3 arg3,Arg4 arg4)
```

AST с фрагментами · строки 190–210

```
194 Объявляет — processor_holder_ptr_type pProcessor = make_processor_holder();
195 Записывает в handle значение pProcessor
196 Операция — typedef typename detail::unwrap< Arg1 >::type arg1_type;
197 Операция — typedef typename detail::unwrap< Arg2 >::type arg2_type;
198 Операция — typedef typename detail::unwrap< Arg3 >::type arg3_type;
199 Операция — typedef typename detail::unwrap< Arg4 >::type arg4_type;
200 Операция — typedef void ( processor_container::*impl_fun_ptr )( const processor_holder_ptr_type &, const processor_context &, arg1_type, arg2_type, arg3_type, arg4_type );
203 Объявляет — impl_fun_ptr pImpl = &processor_container::template create_processor_impl4< Processor, arg1_type, arg2_type, arg3_type, arg4_type >;
206 Возвращает WorkItem( boost::bind( pImpl, this, pProcessor, processor_context( scheduler, handle ), arg1, arg2, arg3, arg4 ), Allocator() )
```

<a id="sym-1754184"></a>

## boost::statechart::processor_container::create_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 215 · function

```
WorkItem boost::statechart::processor_container::create_processor(processor_handle & handle,Scheduler & scheduler,Arg1 arg1,Arg2 arg2,Arg3 arg3,Arg4 arg4,Arg5 arg5)
```

AST с фрагментами · строки 215–236

```
219 Объявляет — processor_holder_ptr_type pProcessor = make_processor_holder();
220 Записывает в handle значение pProcessor
221 Операция — typedef typename detail::unwrap< Arg1 >::type arg1_type;
222 Операция — typedef typename detail::unwrap< Arg2 >::type arg2_type;
223 Операция — typedef typename detail::unwrap< Arg3 >::type arg3_type;
224 Операция — typedef typename detail::unwrap< Arg4 >::type arg4_type;
225 Операция — typedef typename detail::unwrap< Arg5 >::type arg5_type;
226 Операция — typedef void ( processor_container::*impl_fun_ptr )( const processor_holder_ptr_type &, const processor_context &, arg1_type, arg2_type, arg3_type, arg4_type, arg5_type );
229 Объявляет — impl_fun_ptr pImpl = &processor_container::template create_processor_impl5< Processor, arg1_type, arg2_type, arg3_type, arg4_type, arg5_type >;
232 Возвращает WorkItem( boost::bind( pImpl, this, pProcessor, processor_context( scheduler, handle ), arg1, arg2, arg3, arg4, arg5 ), Allocator() )
```

<a id="sym-1754185"></a>

## boost::statechart::processor_container::create_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 241 · function

```
WorkItem boost::statechart::processor_container::create_processor(processor_handle & handle,Scheduler & scheduler,Arg1 arg1,Arg2 arg2,Arg3 arg3,Arg4 arg4,Arg5 arg5,Arg6 arg6)
```

AST с фрагментами · строки 241–264

```
245 Объявляет — processor_holder_ptr_type pProcessor = make_processor_holder();
246 Записывает в handle значение pProcessor
247 Операция — typedef typename detail::unwrap< Arg1 >::type arg1_type;
248 Операция — typedef typename detail::unwrap< Arg2 >::type arg2_type;
249 Операция — typedef typename detail::unwrap< Arg3 >::type arg3_type;
250 Операция — typedef typename detail::unwrap< Arg4 >::type arg4_type;
251 Операция — typedef typename detail::unwrap< Arg5 >::type arg5_type;
252 Операция — typedef typename detail::unwrap< Arg6 >::type arg6_type;
253 Операция — typedef void ( processor_container::*impl_fun_ptr )( const processor_holder_ptr_type &, const processor_context &, arg1_type, arg2_type, arg3_type, arg4_type, arg5_type, arg6_type );
256 Объявляет — impl_fun_ptr pImpl = &processor_container::template create_processor_impl6< Processor, arg1_type, arg2_type, arg3_type, arg4_type, arg5_type, arg6_type >;
260 Возвращает WorkItem( boost::bind( pImpl, this, pProcessor, processor_context( scheduler, handle ), arg1, arg2, arg3, arg4, arg5, arg6 ), Allocator() )
```

<a id="sym-1754186"></a>

## boost::statechart::processor_container::destroy_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 266 · function

```
WorkItem boost::statechart::processor_container::destroy_processor(const processor_handle & processor)
```

AST · строки 266–271

```
268 Возвращает WorkItem( boost::bind( &processor_container::destroy_processor_impl, this, processor ), Allocator() )
```

<a id="sym-1754187"></a>

## boost::statechart::processor_container::initiate_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 273 · function

```
WorkItem boost::statechart::processor_container::initiate_processor(const processor_handle & processor)
```

AST · строки 273–279

```
275 Возвращает WorkItem( boost::bind( &processor_container::initiate_processor_impl, this, processor ), Allocator() )
```

<a id="sym-1754188"></a>

## boost::statechart::processor_container::terminate_processor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 281 · function

```
WorkItem boost::statechart::processor_container::terminate_processor(const processor_handle & processor)
```

AST · строки 281–287

```
283 Возвращает WorkItem( boost::bind( &processor_container::terminate_processor_impl, this, processor ), Allocator() )
```

<a id="sym-1754189"></a>

## boost::statechart::processor_container::queue_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 291 · function

```
WorkItem boost::statechart::processor_container::queue_event(const processor_handle & processor,const event_ptr_type & pEvent)
```

AST · строки 291–300

```
294 Вызывает BOOST_ASSERT( pEvent.get() != 0 )
296 Возвращает WorkItem( boost::bind( &processor_container::queue_event_impl, this, processor, pEvent ), Allocator() )
```

<a id="sym-1754190"></a>

## boost::statechart::processor_container::make_processor_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 304 · function

```
processor_holder_ptr_type boost::statechart::processor_container::make_processor_holder()
```

AST · строки 304–307

```
306 Возвращает processor_holder_ptr_type( new processor_holder_type() )
```

<a id="sym-1754191"></a>

## boost::statechart::processor_container::create_processor_impl0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 310 · function

```
void boost::statechart::processor_container::create_processor_impl0(const processor_holder_ptr_type & pProcessor,const processor_context & context)
```

AST · строки 310–316

```
314 Вызывает processorSet_.insert( pProcessor )
315 Записывает в *pProcessor значение processor_holder_type( new Processor( context ) )
```

<a id="sym-1754192"></a>

## boost::statechart::processor_container::create_processor_impl1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 319 · function

```
void boost::statechart::processor_container::create_processor_impl1(const processor_holder_ptr_type & pProcessor,const processor_context & context,Arg1 arg1)
```

AST · строки 319–325

```
323 Вызывает processorSet_.insert( pProcessor )
324 Записывает в *pProcessor значение processor_holder_type( new Processor( context, arg1 ) )
```

<a id="sym-1754193"></a>

## boost::statechart::processor_container::create_processor_impl2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 328 · function

```
void boost::statechart::processor_container::create_processor_impl2(const processor_holder_ptr_type & pProcessor,const processor_context & context,Arg1 arg1,Arg2 arg2)
```

AST · строки 328–334

```
332 Вызывает processorSet_.insert( pProcessor )
333 Записывает в *pProcessor значение processor_holder_type( new Processor( context, arg1, arg2 ) )
```

<a id="sym-1754194"></a>

## boost::statechart::processor_container::create_processor_impl3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 337 · function

```
void boost::statechart::processor_container::create_processor_impl3(const processor_holder_ptr_type & pProcessor,const processor_context & context,Arg1 arg1,Arg2 arg2,Arg3 arg3)
```

AST · строки 337–343

```
341 Вызывает processorSet_.insert( pProcessor )
342 Записывает в *pProcessor значение processor_holder_type( new Processor( context, arg1, arg2, arg3 ) )
```

<a id="sym-1754195"></a>

## boost::statechart::processor_container::create_processor_impl4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 348 · function

```
void boost::statechart::processor_container::create_processor_impl4(const processor_holder_ptr_type & pProcessor,const processor_context & context,Arg1 arg1,Arg2 arg2,Arg3 arg3,Arg4 arg4)
```

AST · строки 348–355

```
353 Вызывает processorSet_.insert( pProcessor )
354 Записывает в *pProcessor значение processor_holder_type( new Processor( context, arg1, arg2, arg3, arg4 ) )
```

<a id="sym-1754196"></a>

## boost::statechart::processor_container::create_processor_impl5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 360 · function

```
void boost::statechart::processor_container::create_processor_impl5(const processor_holder_ptr_type & pProcessor,const processor_context & context,Arg1 arg1,Arg2 arg2,Arg3 arg3,Arg4 arg4,Arg5 arg5)
```

AST · строки 360–367

```
365 Вызывает processorSet_.insert( pProcessor )
366 Записывает в *pProcessor значение processor_holder_type( new Processor( context, arg1, arg2, arg3, arg4, arg5 ) )
```

<a id="sym-1754197"></a>

## boost::statechart::processor_container::create_processor_impl6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 372 · function

```
void boost::statechart::processor_container::create_processor_impl6(const processor_holder_ptr_type & pProcessor,const processor_context & context,Arg1 arg1,Arg2 arg2,Arg3 arg3,Arg4 arg4,Arg5 arg5,Arg6 arg6)
```

AST · строки 372–379

```
377 Вызывает processorSet_.insert( pProcessor )
378 Записывает в *pProcessor значение processor_holder_type( new Processor( context, arg1, arg2, arg3, arg4, arg5, arg6 ) )
```

<a id="sym-1754198"></a>

## boost::statechart::processor_container::destroy_processor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 381 · function

```
void boost::statechart::processor_container::destroy_processor_impl(const processor_handle & processor)
```

AST · строки 381–389

```
383 Объявляет — const processor_holder_ptr_type pProcessor = processor.lock();
385 Если ( pProcessor != 0 )
387   Вызывает processorSet_.erase( pProcessor )
```

<a id="sym-1754199"></a>

## boost::statechart::processor_container::initiate_processor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 391 · function

```
void boost::statechart::processor_container::initiate_processor_impl(const processor_handle & processor)
```

AST · строки 391–399

```
393 Объявляет — const processor_holder_ptr_type pProcessor = processor.lock();
395 Если ( pProcessor != 0 )
397   Вызывает ( *pProcessor )->initiate()
```

<a id="sym-1754200"></a>

## boost::statechart::processor_container::terminate_processor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 401 · function

```
void boost::statechart::processor_container::terminate_processor_impl(const processor_handle & processor)
```

AST · строки 401–409

```
403 Объявляет — const processor_holder_ptr_type pProcessor = processor.lock();
405 Если ( pProcessor != 0 )
407   Вызывает ( *pProcessor )->terminate()
```

<a id="sym-1754201"></a>

## boost::statechart::processor_container::queue_event_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/processor_container.hpp, строка 411 · function

```
void boost::statechart::processor_container::queue_event_impl(const processor_handle & processor,const event_ptr_type & pEvent)
```

AST · строки 411–420

```
414 Объявляет — const processor_holder_ptr_type pProcessor = processor.lock();
416 Если ( pProcessor != 0 )
418   Вызывает ( *pProcessor )->process_event( *pEvent )
```

<a id="sym-1754202"></a>

## boost::statechart::detail::safe_reaction_result::safe_reaction_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/result.hpp, строка 41 · function

```
boost::statechart::detail::safe_reaction_result::safe_reaction_result(const safe_reaction_result & other)
```

AST · строки 41–49

```
41 Инициализирует — : reactionResult_( other.reactionResult_ )
47 Вызывает BOOST_ASSERT( reactionResult_ != consumed )
48 Записывает в other.reactionResult_ значение consumed
```

<a id="sym-1754203"></a>

## boost::statechart::detail::safe_reaction_result::~safe_reaction_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/result.hpp, строка 51 · function

```
boost::statechart::detail::safe_reaction_result::~safe_reaction_result()
```

Передаёт управление BOOST_ASSERT с аргументами  reactionResult_ == consumed . Сам вызов записан как отдельная инструкция.

AST · строки 51–59

```
58 Вызывает BOOST_ASSERT( reactionResult_ == consumed )
```

<a id="sym-1754204"></a>

## boost::statechart::detail::safe_reaction_result::safe_reaction_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/result.hpp, строка 63 · function

```
boost::statechart::detail::safe_reaction_result::safe_reaction_result(reaction_result reactionResult)
```

AST · строки 63–66

```
63 Инициализирует — : reactionResult_( reactionResult )
65 Пустое тело функции.
```

<a id="sym-1754205"></a>

## boost::statechart::detail::safe_reaction_result::operator reaction_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/result.hpp, строка 68 · function

```
boost::statechart::detail::safe_reaction_result::operator reaction_result() const
```

Границы Ctags · строки 68–73

```
70 Объявляет — const reaction_result val = reactionResult_;
71 Записывает в reactionResult_ значение consumed
72 Возвращает val
```

<a id="sym-1754206"></a>

## boost::statechart::detail::safe_reaction_result::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/result.hpp, строка 75 · prototype

```
safe_reaction_result & boost::statechart::detail::safe_reaction_result::operator =(const safe_reaction_result &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1754207"></a>

## boost::statechart::detail::result_utility::make_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/result.hpp, строка 103 · function

```
::boost::statechart::result boost::statechart::detail::result_utility::make_result(reaction_result value)
```

AST · строки 103–106

```
105 Возвращает value
```

<a id="sym-1754208"></a>

## boost::statechart::detail::result_utility::get_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/result.hpp, строка 108 · function

```
reaction_result boost::statechart::detail::result_utility::get_result(::boost::statechart::result value)
```

AST · строки 108–111

```
110 Возвращает value
```

<a id="sym-1754209"></a>

## boost::statechart::shallow_history::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/shallow_history.hpp, строка 34 · prototype

```
boost::statechart::shallow_history::BOOST_STATIC_ASSERT(DefaultState::context_type::shallow_history::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

Комментарий исходника

```

If you receive a
"use of undefined type 'boost::STATIC_ASSERTION_FAILURE<x>'" or similar
compiler error here then you forgot to pass either
statechart::has_deep_history or statechart::has_full_history as the
last parameter of DefaultState's context.
```

<a id="sym-1754210"></a>

## boost::statechart::shallow_history::deep_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/shallow_history.hpp, строка 47 · function

```
void boost::statechart::shallow_history::deep_construct(const context_ptr_type & pContext,outermost_context_base_type & outermostContextBase)
```

AST · строки 47–53

```
51 Вызывает outermostContextBase.template construct_with_shallow_history< DefaultState >( pContext )
```

<a id="sym-1754211"></a>

## boost::statechart::detail::no_transition_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 108 · function

```
void boost::statechart::detail::no_transition_function::operator ()(CommonContext &) const
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1754212"></a>

## boost::statechart::detail::transition_function::transition_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 115 · function

```
boost::statechart::detail::transition_function::transition_function(void (TransitionContext::* pTransitionAction)(const Event &),const Event & evt)
```

AST · строки 115–122

```
118 Инициализирует — : pTransitionAction_( pTransitionAction ), evt_( evt )
121 Пустое тело функции.
```

<a id="sym-1754213"></a>

## boost::statechart::detail::transition_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 125 · function

```
void boost::statechart::detail::transition_function::operator ()(CommonContext & commonContext) const
```

AST · строки 125–129

```
127 Вызывает ( commonContext.template context< TransitionContext >() .*pTransitionAction_ )( evt_ )
```

<a id="sym-1754214"></a>

## boost::statechart::detail::transition_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 133 · prototype

```
transition_function & boost::statechart::detail::transition_function::operator =(const transition_function &)
```

Комментарий исходника

```
avoids C4512 (assignment operator could not be generated)
```

<a id="sym-1754215"></a>

## boost::statechart::detail::deep_history_storer::store_deep_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 144 · function

```
void boost::statechart::detail::deep_history_storer::store_deep_history(Context &)
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-1754216"></a>

## boost::statechart::detail::deep_history_storer::store_deep_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 151 · function

```
void boost::statechart::detail::deep_history_storer::store_deep_history(Context & ctx)
```

AST · строки 151–154

```
153 Вызывает ctx.template store_deep_history_impl< LeafState >()
```

<a id="sym-1754217"></a>

## boost::statechart::detail::deep_history_storer::store_deep_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 161 · function

```
void boost::statechart::detail::deep_history_storer::store_deep_history(Context & ctx)
```

AST · строки 161–166

```
163 Вызывает ctx.outermost_context_base().template store_deep_history< HistorizedState, LeafState >()
165 Вызывает ctx.template store_deep_history_impl< LeafState >()
```

<a id="sym-1754218"></a>

## boost::statechart::simple_state::outermost_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 216 · function

```
outermost_context_type & boost::statechart::simple_state::outermost_context()
```

Границы Ctags · строки 216–223

```
221 Вызывает BOOST_ASSERT( get_pointer( pContext_ ) != 0 )
222 Возвращает pContext_->outermost_context()
```

<a id="sym-1754219"></a>

## boost::statechart::simple_state::outermost_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 225 · function

```
const outermost_context_type & boost::statechart::simple_state::outermost_context() const
```

Границы Ctags · строки 225–232

```
230 Вызывает BOOST_ASSERT( get_pointer( pContext_ ) != 0 )
231 Возвращает pContext_->outermost_context()
```

<a id="sym-1754220"></a>

## boost::statechart::simple_state::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 235 · function

```
OtherContext & boost::statechart::simple_state::context()
```

Границы Ctags · строки 235–243

```
237 Операция — typedef typename mpl::if_< is_base_of< OtherContext, MostDerived >, context_impl_this_context, context_impl_other_context >::type impl;
242 Возвращает impl::template context_impl< OtherContext >( *this )
```

<a id="sym-1754221"></a>

## boost::statechart::simple_state::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 246 · function

```
const OtherContext & boost::statechart::simple_state::context() const
```

Границы Ctags · строки 246–254

```
248 Операция — typedef typename mpl::if_< is_base_of< OtherContext, MostDerived >, context_impl_this_context, context_impl_other_context >::type impl;
253 Возвращает impl::template context_impl< OtherContext >( *this )
```

<a id="sym-1754222"></a>

## boost::statechart::simple_state::state_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 257 · function

```
Target boost::statechart::simple_state::state_cast() const
```

AST · строки 257–260

```
259 Возвращает outermost_context_base().template state_cast< Target >()
```

<a id="sym-1754223"></a>

## boost::statechart::simple_state::state_downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 263 · function

```
Target boost::statechart::simple_state::state_downcast() const
```

AST · строки 263–266

```
265 Возвращает outermost_context_base().template state_downcast< Target >()
```

<a id="sym-1754224"></a>

## boost::statechart::simple_state::state_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 271 · function

```
state_iterator boost::statechart::simple_state::state_begin() const
```

AST · строки 271–274

```
273 Возвращает outermost_context_base().state_begin()
```

<a id="sym-1754225"></a>

## boost::statechart::simple_state::state_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 276 · function

```
state_iterator boost::statechart::simple_state::state_end() const
```

AST · строки 276–279

```
278 Возвращает outermost_context_base().state_end()
```

<a id="sym-1754226"></a>

## boost::statechart::simple_state::post_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 284 · function

```
void boost::statechart::simple_state::post_event(const event_base_ptr_type & pEvent)
```

AST · строки 284–287

```
286 Вызывает outermost_context_base().post_event_impl( pEvent )
```

<a id="sym-1754227"></a>

## boost::statechart::simple_state::post_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 289 · function

```
void boost::statechart::simple_state::post_event(const event_base & evt)
```

AST · строки 289–292

```
291 Вызывает outermost_context_base().post_event_impl( evt )
```

<a id="sym-1754228"></a>

## boost::statechart::simple_state::discard_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 294 · function

```
result boost::statechart::simple_state::discard_event()
```

Возвращает результат detail::result_utility::make_result с аргументами  detail::do_discard_event . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает detail::result_utility::make_result( detail::do_discard_event )
```

<a id="sym-1754229"></a>

## boost::statechart::simple_state::forward_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 299 · function

```
result boost::statechart::simple_state::forward_event()
```

Возвращает результат detail::result_utility::make_result с аргументами  detail::do_forward_event . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает detail::result_utility::make_result( detail::do_forward_event )
```

<a id="sym-1754230"></a>

## boost::statechart::simple_state::defer_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 304 · function

```
result boost::statechart::simple_state::defer_event()
```

AST · строки 304–308

```
306 Вызывает this->state_base_type::defer_event()
307 Возвращает detail::result_utility::make_result( detail::do_defer_event )
```

<a id="sym-1754231"></a>

## boost::statechart::simple_state::transit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 311 · function

```
result boost::statechart::simple_state::transit()
```

AST · строки 311–315

```
313 Возвращает transit_impl< DestinationState, outermost_context_type >( detail::no_transition_function() )
```

<a id="sym-1754232"></a>

## boost::statechart::simple_state::transit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 318 · function

```
result boost::statechart::simple_state::transit(void (TransitionContext::* pTransitionAction)(const Event &),const Event & evt)
```

AST · строки 318–325

```
322 Возвращает transit_impl< DestinationState, TransitionContext >( detail::transition_function< TransitionContext, Event >( pTransitionAction, evt ) )
```

<a id="sym-1754233"></a>

## boost::statechart::simple_state::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 327 · function

```
result boost::statechart::simple_state::terminate()
```

AST · строки 327–331

```
329 Вызывает outermost_context_base().terminate_as_reaction( *this )
330 Возвращает detail::result_utility::make_result( detail::do_discard_event )
```

<a id="sym-1754234"></a>

## boost::statechart::simple_state::clear_shallow_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 336 · function

```
void boost::statechart::simple_state::clear_shallow_history()
```

AST · строки 336–340

```
338 Вызывает outermost_context_base().template clear_shallow_history< HistoryContext, orthogonalPosition >()
```

<a id="sym-1754235"></a>

## boost::statechart::simple_state::clear_deep_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 345 · function

```
void boost::statechart::simple_state::clear_deep_history()
```

AST · строки 345–349

```
347 Вызывает outermost_context_base().template clear_deep_history< HistoryContext, orthogonalPosition >()
```

<a id="sym-1754236"></a>

## boost::statechart::simple_state::triggering_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 351 · function

```
const event_base * boost::statechart::simple_state::triggering_event() const
```

AST · строки 351–354

```
353 Возвращает outermost_context_base().triggering_event()
```

<a id="sym-1754237"></a>

## boost::statechart::simple_state::simple_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 358 · function

```
boost::statechart::simple_state::simple_state()
```

AST · строки 358–358

```
358 Инициализирует — : pContext_( 0 )
358 Пустое тело функции.
```

<a id="sym-1754238"></a>

## boost::statechart::simple_state::~simple_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 360 · function

```
boost::statechart::simple_state::~simple_state()
```

AST · строки 360–373

```
364 Если ( get_pointer( pContext_ ) != 0 )
366   Если ( this->deferred_events() )
368     Вызывает outermost_context_base().release_events()
371   Вызывает pContext_->remove_inner_state( orthogonal_position::value )
```

<a id="sym-1754239"></a>

## boost::statechart::simple_state::operator new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 442 · function

```
void * boost::statechart::simple_state::operator new(std::size_t size)
```

AST · строки 442–446

```
444 Возвращает detail::allocate< MostDerived, typename outermost_context_type::allocator_type >( size )
```

<a id="sym-1754240"></a>

## boost::statechart::simple_state::operator delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 448 · function

```
void boost::statechart::simple_state::operator delete(void * pState)
```

AST · строки 448–452

```
450 Вызывает detail::deallocate< MostDerived, typename outermost_context_type::allocator_type >( pState )
```

<a id="sym-1754241"></a>

## boost::statechart::simple_state::outermost_context_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 454 · function

```
outermost_context_base_type & boost::statechart::simple_state::outermost_context_base()
```

Границы Ctags · строки 454–461

```
459 Вызывает BOOST_ASSERT( get_pointer( pContext_ ) != 0 )
460 Возвращает pContext_->outermost_context_base()
```

<a id="sym-1754242"></a>

## boost::statechart::simple_state::outermost_context_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 463 · function

```
const outermost_context_base_type & boost::statechart::simple_state::outermost_context_base() const
```

Границы Ctags · строки 463–470

```
468 Вызывает BOOST_ASSERT( get_pointer( pContext_ ) != 0 )
469 Возвращает pContext_->outermost_context_base()
```

<a id="sym-1754243"></a>

## boost::statechart::simple_state::outer_state_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 472 · function

```
const state_base_type * boost::statechart::simple_state::outer_state_ptr() const
```

AST · строки 472–480

```
474 Операция — typedef typename mpl::if_< is_same< outermost_context_type, context_type >, outer_state_ptr_impl_outermost, outer_state_ptr_impl_non_outermost >::type impl;
479 Возвращает impl::outer_state_ptr_impl( *this )
```

<a id="sym-1754244"></a>

## boost::statechart::simple_state::react_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 482 · function

```
detail::reaction_result boost::statechart::simple_state::react_impl(const event_base_type & evt,typename rtti_policy_type::id_type eventType)
```

AST · строки 482–502

```
486 Операция — typedef typename detail::make_list< typename MostDerived::reactions >::type reaction_list;
488 Объявляет — detail::reaction_result reactionResult = local_react< reaction_list >( evt, eventType );
493 Если ( reactionResult == detail::do_forward_event )
498   Записывает в reactionResult значение pContext_->react_impl( evt, eventType )
501 Возвращает reactionResult
```

<a id="sym-1754245"></a>

## boost::statechart::simple_state::exit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 504 · function

```
void boost::statechart::simple_state::exit_impl(typename base_type::direct_state_base_ptr_type & pSelf,typename state_base_type::node_state_base_ptr_type & pOutermostUnstableState,bool performFullExit)
```

AST · строки 504–514

```
510 Объявляет — inner_context_ptr_type pMostDerivedSelf = polymorphic_downcast< MostDerived * >( this );
512 Записывает в pSelf значение 0
513 Вызывает exit_impl( pMostDerivedSelf, pOutermostUnstableState, performFullExit )
```

<a id="sym-1754246"></a>

## boost::statechart::simple_state::exit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 516 · function

```
void boost::statechart::simple_state::exit_impl(inner_context_ptr_type & pSelf,typename state_base_type::node_state_base_ptr_type & pOutermostUnstableState,bool performFullExit)
```

AST · строки 516–560

```
522 Выбор ветви — switch ( this->ref_count() )
524   Ветка 2
525     Если ( get_pointer( pOutermostUnstableState ) == static_cast< state_base_type * >( this ) )
528       Вызывает pContext_->set_outermost_unstable_state( pOutermostUnstableState )
530       Операция — BOOST_FALLTHROUGH
532     Иначе
534       Выходит из ближайшего цикла или switch — break;
536   Ветка 1
538     Если ( get_pointer( pOutermostUnstableState ) == 0 )
540       Вызывает pContext_->set_outermost_unstable_state( pOutermostUnstableState )
544     Если ( performFullExit )
546       Вызывает pSelf->exit()
547       Вызывает check_store_shallow_history< stores_shallow_history >()
548       Вызывает check_store_deep_history< stores_deep_history >()
551     Объявляет — context_ptr_type pContext = pContext_;
552     Записывает в pSelf значение 0
553     Вызывает pContext->exit_impl( pContext, pOutermostUnstableState, performFullExit )
555     Выходит из ближайшего цикла или switch — break;
557   Ветка default
558     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1754247"></a>

## boost::statechart::simple_state::set_outermost_unstable_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 562 · function

```
void boost::statechart::simple_state::set_outermost_unstable_state(typename state_base_type::node_state_base_ptr_type & pOutermostUnstableState)
```

Выполняет присваивание pOutermostUnstableState из this. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 562–567

```
566 Записывает в pOutermostUnstableState значение this
```

<a id="sym-1754248"></a>

## boost::statechart::simple_state::context_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 570 · function

```
const typename OtherContext::inner_context_ptr_type & boost::statechart::simple_state::context_ptr() const
```

Границы Ctags · строки 570–579

```
572 Операция — typedef typename mpl::if_< is_same< OtherContext, context_type >, context_ptr_impl_my_context, context_ptr_impl_other_context >::type impl;
578 Возвращает impl::template context_ptr_impl< OtherContext >( *this )
```

<a id="sym-1754249"></a>

## boost::statechart::simple_state::initial_deep_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 581 · function

```
void boost::statechart::simple_state::initial_deep_construct(outermost_context_base_type & outermostContextBase)
```

Передаёт управление deep_construct с аргументами  &outermostContextBase, outermostContextBase . Сам вызов записан как отдельная инструкция.

AST · строки 581–585

```
584 Вызывает deep_construct( &outermostContextBase, outermostContextBase )
```

<a id="sym-1754250"></a>

## boost::statechart::simple_state::deep_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 587 · function

```
void boost::statechart::simple_state::deep_construct(const context_ptr_type & pContext,outermost_context_base_type & outermostContextBase)
```

AST · строки 587–595

```
591 Объявляет — const inner_context_ptr_type pInnerContext( shallow_construct( pContext, outermostContextBase ) );
593 Вызывает deep_construct_inner< inner_initial_list >( pInnerContext, outermostContextBase )
```

<a id="sym-1754251"></a>

## boost::statechart::simple_state::shallow_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 597 · function

```
inner_context_ptr_type boost::statechart::simple_state::shallow_construct(const context_ptr_type & pContext,outermost_context_base_type & outermostContextBase)
```

AST · строки 597–605

```
601 Объявляет — const inner_context_ptr_type pInnerContext( new MostDerived );
602 Вызывает pInnerContext->set_context( pContext )
603 Вызывает outermostContextBase.add( pInnerContext )
604 Возвращает pInnerContext
```

<a id="sym-1754252"></a>

## boost::statechart::simple_state::set_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 607 · function

```
void boost::statechart::simple_state::set_context(const context_ptr_type & pContext)
```

AST · строки 607–613

```
609 Вызывает BOOST_ASSERT( get_pointer( pContext ) != 0 )
610 Записывает в pContext_ значение pContext
611 Вызывает base_type::set_context( orthogonal_position::value, get_pointer( pContext ) )
```

<a id="sym-1754253"></a>

## boost::statechart::simple_state::deep_construct_inner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 616 · function

```
void boost::statechart::simple_state::deep_construct_inner(const inner_context_ptr_type & pInnerContext,outermost_context_base_type & outermostContextBase)
```

AST · строки 616–627

```
620 Операция — typedef typename mpl::if_< mpl::empty< InnerList >, deep_construct_inner_impl_empty, deep_construct_inner_impl_non_empty >::type impl;
625 Вызывает impl::template deep_construct_inner_impl< InnerList >( pInnerContext, outermostContextBase )
```

<a id="sym-1754254"></a>

## boost::statechart::simple_state::store_deep_history_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 630 · function

```
void boost::statechart::simple_state::store_deep_history_impl()
```

AST · строки 630–637

```
632 Вызывает detail::deep_history_storer< context_type::inherited_deep_history::value, context_type::deep_history::value >::template store_deep_history< MostDerived, LeafState >( *pContext_ )
```

<a id="sym-1754255"></a>

## boost::statechart::simple_state::context_ptr_impl_other_context::context_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 645 · function

```
const typename OtherContext::inner_context_ptr_type & boost::statechart::simple_state::context_ptr_impl_other_context::context_ptr_impl(const State & stt)
```

AST · строки 645–653

```
651 Вызывает BOOST_ASSERT( get_pointer( stt.pContext_ ) != 0 )
652 Возвращает stt.pContext_->template context_ptr< OtherContext >()
```

<a id="sym-1754256"></a>

## boost::statechart::simple_state::context_ptr_impl_my_context::context_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 661 · function

```
const typename OtherContext::inner_context_ptr_type & boost::statechart::simple_state::context_ptr_impl_my_context::context_ptr_impl(const State & stt)
```

AST · строки 661–669

```
667 Вызывает BOOST_ASSERT( get_pointer( stt.pContext_ ) != 0 )
668 Возвращает stt.pContext_
```

<a id="sym-1754257"></a>

## boost::statechart::simple_state::context_impl_other_context::context_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 676 · function

```
OtherContext & boost::statechart::simple_state::context_impl_other_context::context_impl(State & stt)
```

Границы Ctags · строки 676–684

```
682 Вызывает BOOST_ASSERT( get_pointer( stt.pContext_ ) != 0 )
683 Возвращает stt.pContext_->template context< OtherContext >()
```

<a id="sym-1754258"></a>

## boost::statechart::simple_state::context_impl_this_context::context_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 691 · function

```
OtherContext & boost::statechart::simple_state::context_impl_this_context::context_impl(State & stt)
```

Границы Ctags · строки 691–694

```
693 Возвращает *polymorphic_downcast< MostDerived * >( &stt )
```

<a id="sym-1754259"></a>

## boost::statechart::simple_state::transit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 701 · function

```
result boost::statechart::simple_state::transit_impl(const TransitionAction & transitionAction)
```

AST · строки 701–803

```
703 Операция — typedef typename mpl::find_if< context_type_list, mpl::contains< typename DestinationState::context_type_list, mpl::placeholders::_ > >::type common_context_iter;
708 Операция — typedef typename mpl::deref< common_context_iter >::type common_context_type;
710 Операция — typedef typename mpl::distance< typename mpl::begin< context_type_list >::type, common_context_iter >::type termination_state_position;
713 Операция — typedef typename mpl::push_front< context_type_list, MostDerived >::type possible_transition_contexts;
715 Операция — typedef typename mpl::at< possible_transition_contexts, termination_state_position >::type termination_state_type;
719 Объявляет — termination_state_type & terminationState( context< termination_state_type >() );
721 Объявляет — const typename common_context_type::inner_context_ptr_type pCommonContext( terminationState.template context_ptr< common_context_type >() );
724 Операция — outermost_context_base_type & outermostContextBase( pCommonContext->outermost_context_base() )
727 Ветка препроцессора — #ifdef BOOST_STATECHART_RELAX_TRANSITION_CONTEXT
728   Операция — typedef typename mpl::distance< typename mpl::begin< possible_transition_contexts >::type, typename mpl::find< possible_transition_contexts, TransitionContext >::type >::type proposed_transition_context_position;
734   Операция — typedef typename mpl::plus< termination_state_position, mpl::long_< 1 > >::type uml_transition_context_position;
739   Операция — typedef typename mpl::deref< typename mpl::max_element< mpl::list< proposed_transition_context_position, uml_transition_context_position >, mpl::greater< mpl::placeholders::_, mpl::placeholders::_ > >::type >::type real_transition_context_position;
746   Операция — typedef typename mpl::at< possible_transition_contexts, real_transition_context_position >::type real_transition_context_type;
750   Ветка препроцессора — #ifdef BOOST_MSVC
751     Операция — # pragma warning( push )
752     Операция — # pragma warning( disable: 4127 ) // conditional expression is constant
754   Если ( ( proposed_transition_context_position::value == 0 ) && ( inner_initial_list_size::value == 0 ) )
757     Вызывает transitionAction( *polymorphic_downcast< MostDerived * >( this ) )
758     Вызывает outermostContextBase.terminate_as_part_of_transit( terminationState )
760   Иначе
760     Если ( proposed_transition_context_position::value >= uml_transition_context_position::value )
763       Объявляет — real_transition_context_type & transitionContext = context< real_transition_context_type >();
765       Вызывает outermostContextBase.terminate_as_part_of_transit( terminationState )
766       Вызывает transitionAction( transitionContext )
768     Иначе
770       Объявляет — typename real_transition_context_type::inner_context_ptr_type pTransitionContext = context_ptr< real_transition_context_type >();
772       Вызывает outermostContextBase.terminate_as_part_of_transit( *pTransitionContext )
774       Вызывает transitionAction( *pTransitionContext )
775       Записывает в pTransitionContext значение 0
776       Вызывает outermostContextBase.terminate_as_part_of_transit( terminationState )
778   Ветка препроцессора — #ifdef BOOST_MSVC
779     Операция — # pragma warning( pop )
781   Ветка препроцессора — #else
782     Вызывает outermostContextBase.terminate_as_part_of_transit( terminationState )
783     Вызывает transitionAction( *pCommonContext )
786 Операция — typedef typename detail::make_context_list< common_context_type, DestinationState >::type context_list_type;
793 Вызывает BOOST_STATIC_ASSERT( ( mpl::equal_to< typename termination_state_type::orthogonal_position, typename mpl::front< context_list_type >::type::orthogonal_position >::value ) )
798 Вызывает detail::constructor< context_list_type, outermost_context_base_type >::construct( pCommonContext, outermostContextBase )
802 Возвращает detail::result_utility::make_result( detail::do_discard_event )
```

<a id="sym-1754260"></a>

## boost::statechart::simple_state::local_react_impl_non_empty::local_react_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 808 · function

```
detail::reaction_result boost::statechart::simple_state::local_react_impl_non_empty::local_react_impl(State & stt,const event_base_type & evt,typename rtti_policy_type::id_type eventType)
```

AST · строки 808–826

```
813 Объявляет — detail::reaction_result reactionResult = mpl::front< ReactionList >::type::react( *polymorphic_downcast< MostDerived * >( &stt ), evt, eventType );
818 Если ( reactionResult == detail::no_reaction )
820   Записывает в reactionResult значение stt.template local_react< typename mpl::pop_front< ReactionList >::type >( evt, eventType )
825 Возвращает reactionResult
```

<a id="sym-1754261"></a>

## boost::statechart::simple_state::local_react_impl_empty::local_react_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 833 · function

```
detail::reaction_result boost::statechart::simple_state::local_react_impl_empty::local_react_impl(State &,const event_base_type &,typename rtti_policy_type::id_type)
```

AST · строки 833–837

```
836 Возвращает detail::do_forward_event
```

<a id="sym-1754262"></a>

## boost::statechart::simple_state::local_react

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 841 · function

```
detail::reaction_result boost::statechart::simple_state::local_react(const event_base_type & evt,typename rtti_policy_type::id_type eventType)
```

AST · строки 841–852

```
845 Операция — typedef typename mpl::if_< mpl::empty< ReactionList >, local_react_impl_empty, local_react_impl_non_empty >::type impl;
850 Возвращает impl::template local_react_impl< ReactionList >( *this, evt, eventType )
```

<a id="sym-1754263"></a>

## boost::statechart::simple_state::outer_state_ptr_impl_non_outermost::outer_state_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 857 · function

```
const state_base_type * boost::statechart::simple_state::outer_state_ptr_impl_non_outermost::outer_state_ptr_impl(const State & stt)
```

Возвращает результат get_pointer с аргументами  stt.pContext_ . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 857–860

```
859 Возвращает get_pointer( stt.pContext_ )
```

<a id="sym-1754264"></a>

## boost::statechart::simple_state::outer_state_ptr_impl_outermost::outer_state_ptr_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 867 · function

```
const state_base_type * boost::statechart::simple_state::outer_state_ptr_impl_outermost::outer_state_ptr_impl(const State &)
```

AST · строки 867–870

```
869 Возвращает 0
```

<a id="sym-1754265"></a>

## boost::statechart::simple_state::deep_construct_inner_impl_non_empty::deep_construct_inner_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 876 · function

```
void boost::statechart::simple_state::deep_construct_inner_impl_non_empty::deep_construct_inner_impl(const inner_context_ptr_type & pInnerContext,outermost_context_base_type & outermostContextBase)
```

AST · строки 876–896

```
880 Операция — typedef typename mpl::front< InnerList >::type current_inner;
887 Вызывает BOOST_STATIC_ASSERT( ( is_same< current_inner, typename mpl::at< typename current_inner::context_type::inner_initial_list, typename current_inner::orthogonal_position >::type >::value ) )
893 Вызывает current_inner::deep_construct( pInnerContext, outermostContextBase )
894 Вызывает deep_construct_inner< typename mpl::pop_front< InnerList >::type >( pInnerContext, outermostContextBase )
```

<a id="sym-1754266"></a>

## boost::statechart::simple_state::deep_construct_inner_impl_empty::deep_construct_inner_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 902 · function

```
void boost::statechart::simple_state::deep_construct_inner_impl_empty::deep_construct_inner_impl(const inner_context_ptr_type &,outermost_context_base_type &)
```

AST · строки 902–903

```
903 Пустое тело функции.
```

<a id="sym-1754267"></a>

## boost::statechart::simple_state::check_store_shallow_history_impl_no::check_store_shallow_history_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 909 · function

```
void boost::statechart::simple_state::check_store_shallow_history_impl_no::check_store_shallow_history_impl(State &)
```

AST · строки 909–909

```
909 Пустое тело функции.
```

<a id="sym-1754268"></a>

## boost::statechart::simple_state::check_store_shallow_history_impl_yes::check_store_shallow_history_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 915 · function

```
void boost::statechart::simple_state::check_store_shallow_history_impl_yes::check_store_shallow_history_impl(State & stt)
```

AST · строки 915–919

```
917 Вызывает stt.outermost_context_base().template store_shallow_history< MostDerived >()
```

<a id="sym-1754269"></a>

## boost::statechart::simple_state::check_store_shallow_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 924 · function

```
void boost::statechart::simple_state::check_store_shallow_history()
```

AST · строки 924–932

```
926 Операция — typedef typename mpl::if_< StoreShallowHistory, check_store_shallow_history_impl_yes, check_store_shallow_history_impl_no >::type impl;
931 Вызывает impl::check_store_shallow_history_impl( *this )
```

<a id="sym-1754270"></a>

## boost::statechart::simple_state::check_store_deep_history_impl_no::check_store_deep_history_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 937 · function

```
void boost::statechart::simple_state::check_store_deep_history_impl_no::check_store_deep_history_impl(State &)
```

AST · строки 937–937

```
937 Пустое тело функции.
```

<a id="sym-1754271"></a>

## boost::statechart::simple_state::check_store_deep_history_impl_yes::check_store_deep_history_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 943 · function

```
void boost::statechart::simple_state::check_store_deep_history_impl_yes::check_store_deep_history_impl(State & stt)
```

AST · строки 943–946

```
945 Вызывает stt.template store_deep_history_impl< MostDerived >()
```

<a id="sym-1754272"></a>

## boost::statechart::simple_state::check_store_deep_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 951 · function

```
void boost::statechart::simple_state::check_store_deep_history()
```

AST · строки 951–959

```
953 Операция — typedef typename mpl::if_< StoreDeepHistory, check_store_deep_history_impl_yes, check_store_deep_history_impl_no >::type impl;
958 Вызывает impl::check_store_deep_history_impl( *this )
```

<a id="sym-1754273"></a>

## boost::intrusive_ptr_release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/simple_state.hpp, строка 975 · function

```
void boost::intrusive_ptr_release(const::boost::statechart::simple_state<MostDerived,Context,InnerInitial,historyMode> * pBase)
```

AST · строки 975–984

```
978 Если ( pBase->release() )
982   Операция — delete polymorphic_downcast< const MostDerived * >( pBase )
```

<a id="sym-1754274"></a>

## boost::statechart::state::my_context::my_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state.hpp, строка 38 · function

```
boost::statechart::state::my_context::my_context(typename base_type::context_ptr_type pContext)
```

AST · строки 38–41

```
38 Инициализирует — : pContext_( pContext )
40 Пустое тело функции.
```

<a id="sym-1754275"></a>

## boost::statechart::state::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state.hpp, строка 48 · function

```
boost::statechart::state::state(my_context ctx)
```

Передаёт управление this->set_context с аргументами  ctx.pContext_ . Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает this->set_context( ctx.pContext_ )
```

<a id="sym-1754276"></a>

## boost::statechart::state::~state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state.hpp, строка 53 · function

```
boost::statechart::state::~state()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1754277"></a>

## boost::statechart::state::initial_deep_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state.hpp, строка 67 · function

```
void boost::statechart::state::initial_deep_construct(outermost_context_base_type & outermostContextBase)
```

Передаёт управление deep_construct с аргументами  &outermostContextBase, outermostContextBase . Сам вызов записан как отдельная инструкция.

AST · строки 67–71

```
70 Вызывает deep_construct( &outermostContextBase, outermostContextBase )
```

<a id="sym-1754278"></a>

## boost::statechart::state::deep_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state.hpp, строка 74 · function

```
void boost::statechart::state::deep_construct(const context_ptr_type & pContext,outermost_context_base_type & outermostContextBase)
```

AST · строки 74–82

```
78 Объявляет — const inner_context_ptr_type pInnerContext( shallow_construct( pContext, outermostContextBase ) );
80 Вызывает base_type::template deep_construct_inner< inner_initial_list >( pInnerContext, outermostContextBase )
```

<a id="sym-1754279"></a>

## boost::statechart::state::shallow_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state.hpp, строка 84 · function

```
inner_context_ptr_type boost::statechart::state::shallow_construct(const context_ptr_type & pContext,outermost_context_base_type & outermostContextBase)
```

AST · строки 84–92

```
88 Объявляет — const inner_context_ptr_type pInnerContext( new MostDerived( my_context( pContext ) ) );
90 Вызывает outermostContextBase.add( pInnerContext )
91 Возвращает pInnerContext
```

<a id="sym-1754280"></a>

## boost::statechart::detail::send_function::send_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 75 · function

```
boost::statechart::detail::send_function::send_function(StateBaseType & toState,const EventBaseType & evt,IdType eventType)
```

AST · строки 75–82

```
79 Инициализирует — : toState_( toState ), evt_( evt ), eventType_( eventType )
81 Пустое тело функции.
```

<a id="sym-1754281"></a>

## boost::statechart::detail::send_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 84 · function

```
result boost::statechart::detail::send_function::operator ()()
```

AST · строки 84–88

```
86 Возвращает detail::result_utility::make_result( toState_.react_impl( evt_, eventType_ ) )
```

<a id="sym-1754282"></a>

## boost::statechart::detail::send_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 93 · prototype

```
send_function & boost::statechart::detail::send_function::operator =(const send_function &)
```

Комментарий исходника

```

avoids C4512 (assignment operator could not be generated)
```

<a id="sym-1754283"></a>

## boost::statechart::detail::state_cast_impl_pointer_target::deref_if_necessary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 107 · function

```
const StateBaseType * boost::statechart::detail::state_cast_impl_pointer_target::deref_if_necessary(const StateBaseType * pState)
```

AST · строки 107–111

```
110 Возвращает pState
```

<a id="sym-1754284"></a>

## boost::statechart::detail::state_cast_impl_pointer_target::type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 114 · function

```
IdType boost::statechart::detail::state_cast_impl_pointer_target::type_id()
```

AST · строки 114–118

```
116 Объявляет — Target p = 0;
117 Возвращает type_id_impl< IdType >( p )
```

<a id="sym-1754285"></a>

## boost::statechart::detail::state_cast_impl_pointer_target::found

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 120 · function

```
bool boost::statechart::detail::state_cast_impl_pointer_target::found(const void * pFound)
```

Результат определяет оператор != для левого операнда pFound и правого операнда 0.

AST · строки 120–123

```
122 Возвращает pFound != 0
```

<a id="sym-1754286"></a>

## boost::statechart::detail::state_cast_impl_pointer_target::not_found

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 126 · function

```
Target boost::statechart::detail::state_cast_impl_pointer_target::not_found()
```

AST · строки 126–129

```
128 Возвращает 0
```

<a id="sym-1754287"></a>

## boost::statechart::detail::state_cast_impl_pointer_target::type_id_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 134 · function

```
IdType boost::statechart::detail::state_cast_impl_pointer_target::type_id_impl(const Type *)
```

Возвращает результат Type::static_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает Type::static_type()
```

<a id="sym-1754288"></a>

## boost::statechart::detail::state_cast_impl_reference_target::deref_if_necessary

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 143 · function

```
const StateBaseType & boost::statechart::detail::state_cast_impl_reference_target::deref_if_necessary(const StateBaseType * pState)
```

Границы Ctags · строки 143–147

```
146 Возвращает *pState
```

<a id="sym-1754289"></a>

## boost::statechart::detail::state_cast_impl_reference_target::type_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 150 · function

```
IdType boost::statechart::detail::state_cast_impl_reference_target::type_id()
```

AST · строки 150–153

```
152 Возвращает remove_reference< Target >::type::static_type()
```

<a id="sym-1754290"></a>

## boost::statechart::detail::state_cast_impl_reference_target::found

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 156 · function

```
bool boost::statechart::detail::state_cast_impl_reference_target::found(const Dummy &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 156–159

```
158 Возвращает true
```

<a id="sym-1754291"></a>

## boost::statechart::detail::state_cast_impl_reference_target::not_found

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 162 · function

```
Target boost::statechart::detail::state_cast_impl_reference_target::not_found()
```

AST · строки 162–165

```
164 Выбрасывает исключение — throw std::bad_cast();
```

<a id="sym-1754292"></a>

## boost::statechart::detail::history_key::make_history_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 183 · function

```
history_key boost::statechart::detail::history_key::make_history_key()
```

AST · строки 183–188

```
185 Возвращает history_key( HistorizedState::context_type::static_type(), HistorizedState::orthogonal_position::value )
```

<a id="sym-1754293"></a>

## boost::statechart::detail::history_key::history_context_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 190 · function

```
RttiPolicy::id_type boost::statechart::detail::history_key::history_context_type() const
```

AST · строки 190–193

```
192 Возвращает historyContextType_
```

<a id="sym-1754294"></a>

## boost::statechart::detail::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 195 · function

```
bool boost::statechart::detail::operator <(const history_key & left,const history_key & right)
```

AST · строки 195–204

```
198 Возвращает std::less< typename RttiPolicy::id_type >()( left.historyContextType_, right.historyContextType_ ) || ( ( left.historyContextType_ == right.historyContextType_ ) && ( left.historizedOrthogonalRegion_ < right.historizedOrthogonalRegion_ ) )
```

<a id="sym-1754295"></a>

## boost::statechart::detail::history_key::history_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 208 · function

```
boost::statechart::detail::history_key::history_key(typename RttiPolicy::id_type historyContextType,orthogonal_position_type historizedOrthogonalRegion)
```

AST · строки 208–215

```
211 Инициализирует — : historyContextType_( historyContextType ), historizedOrthogonalRegion_( historizedOrthogonalRegion )
214 Пустое тело функции.
```

<a id="sym-1754296"></a>

## boost::statechart::detail::history_key::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 218 · prototype

```
history_key & boost::statechart::detail::history_key::operator =(const history_key &)
```

Комментарий исходника

```
avoids C4512 (assignment operator could not be generated)
```

<a id="sym-1754297"></a>

## boost::statechart::state_machine::initiate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 244 · function

```
void boost::statechart::state_machine::initiate()
```

AST · строки 244–257

```
246 Вызывает terminate()
249 Объявляет — terminator guard( *this, 0 );
250 Вызывает detail::result_utility::get_result( translator_( initial_construct_function( *this ), exception_event_handler( *this ) ) )
253 Вызывает guard.dismiss()
256 Вызывает process_queued_events()
```

<a id="sym-1754298"></a>

## boost::statechart::state_machine::terminate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 259 · function

```
void boost::statechart::state_machine::terminate()
```

AST · строки 259–266

```
261 Объявляет — terminator guard( *this, 0 );
262 Вызывает detail::result_utility::get_result( translator_( terminate_function( *this ), exception_event_handler( *this ) ) )
265 Вызывает guard.dismiss()
```

<a id="sym-1754299"></a>

## boost::statechart::state_machine::terminated

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 268 · function

```
bool boost::statechart::state_machine::terminated() const
```

Результат определяет оператор == для левого операнда pOutermostState_ и правого операнда 0.

AST · строки 268–271

```
270 Возвращает pOutermostState_ == 0
```

<a id="sym-1754300"></a>

## boost::statechart::state_machine::process_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 273 · function

```
void boost::statechart::state_machine::process_event(const event_base_type & evt)
```

AST · строки 273–281

```
275 Если ( send_event( evt ) == detail::do_defer_event )
277   Вызывает deferredEventQueue_.push_back( evt.intrusive_from_this() )
280 Вызывает process_queued_events()
```

<a id="sym-1754301"></a>

## boost::statechart::state_machine::state_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 284 · function

```
Target boost::statechart::state_machine::state_cast() const
```

AST с фрагментами · строки 284–323

```
286 Операция — typedef detail::state_cast_impl< Target > impl;
288 Цикл — for ( typename state_list_type::const_iterator pCurrentLeafState = currentStates_.begin(); pCurrentLeafState != currentStatesEnd_; ++pCurrentLeafState )
293   Объявляет — const state_base_type * pCurrentState( get_pointer( *pCurrentLeafState ) );
296   Цикл с условием — while ( pCurrentState != 0 )
300     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
301       Фрагмент с неоднозначным синтаксисом — try
304     Объявляет — Target result = dynamic_cast< Target >( impl::deref_if_necessary( pCurrentState ) );
307     Если ( impl::found( result ) )
309       Возвращает result
312     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
315       Вложенное определение — catch ( const std::bad_cast & ) {}
318     Записывает в pCurrentState значение pCurrentState->outer_state_ptr()
322 Возвращает impl::template not_found< Target >()
```

<a id="sym-1754302"></a>

## boost::statechart::state_machine::state_downcast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 326 · function

```
Target boost::statechart::state_machine::state_downcast() const
```

AST · строки 326–354

```
328 Операция — typedef detail::state_cast_impl< Target > impl;
330 Объявляет — typename rtti_policy_type::id_type targetType = impl::template type_id< Target, rtti_policy_type::id_type >();
333 Цикл — for ( typename state_list_type::const_iterator pCurrentLeafState = currentStates_.begin(); pCurrentLeafState != currentStatesEnd_; ++pCurrentLeafState )
338   Объявляет — const state_base_type * pCurrentState( get_pointer( *pCurrentLeafState ) );
341   Цикл с условием — while ( pCurrentState != 0 )
343     Если ( pCurrentState->dynamic_type() == targetType )
345       Возвращает static_cast< Target >( impl::deref_if_necessary( pCurrentState ) )
349     Записывает в pCurrentState значение pCurrentState->outer_state_ptr()
353 Возвращает impl::template not_found< Target >()
```

<a id="sym-1754303"></a>

## boost::statechart::state_machine::state_iterator::state_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 369 · function

```
boost::statechart::state_machine::state_iterator::state_iterator(typename state_base_type::state_list_type::const_iterator baseIterator)
```

AST · строки 369–372

```
372 Инициализирует — : baseIterator_( baseIterator )
372 Пустое тело функции.
```

<a id="sym-1754304"></a>

## boost::statechart::state_machine::state_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 374 · function

```
const state_base_type & boost::statechart::state_machine::state_iterator::operator *() const
```

Границы Ctags · строки 374–374

```
374 Возвращает **baseIterator_
```

<a id="sym-1754305"></a>

## boost::statechart::state_machine::state_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 375 · function

```
const state_base_type * boost::statechart::state_machine::state_iterator::operator ->() const
```

AST · строки 375–378

```
377 Возвращает &**baseIterator_
```

<a id="sym-1754306"></a>

## boost::statechart::state_machine::state_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 380 · function

```
state_iterator & boost::statechart::state_machine::state_iterator::operator ++()
```

Границы Ctags · строки 380–380

```
380 Операция — ++baseIterator_
380 Возвращает *this
```

<a id="sym-1754307"></a>

## boost::statechart::state_machine::state_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 381 · function

```
state_iterator boost::statechart::state_machine::state_iterator::operator ++(int)
```

Возвращает результат state_iterator с аргументами  baseIterator_++ . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает state_iterator( baseIterator_++ )
```

<a id="sym-1754308"></a>

## boost::statechart::state_machine::state_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 386 · function

```
bool boost::statechart::state_machine::state_iterator::operator ==(const state_iterator & right) const
```

Результат определяет оператор == для левого операнда baseIterator_ и правого операнда right.baseIterator_.

AST · строки 386–389

```
388 Возвращает baseIterator_ == right.baseIterator_
```

<a id="sym-1754309"></a>

## boost::statechart::state_machine::state_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 390 · function

```
bool boost::statechart::state_machine::state_iterator::operator !=(const state_iterator & right) const
```

AST · строки 390–393

```
392 Возвращает !( *this == right )
```

<a id="sym-1754310"></a>

## boost::statechart::state_machine::state_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 400 · function

```
state_iterator boost::statechart::state_machine::state_begin() const
```

AST · строки 400–403

```
402 Возвращает state_iterator( currentStates_.begin() )
```

<a id="sym-1754311"></a>

## boost::statechart::state_machine::state_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 405 · function

```
state_iterator boost::statechart::state_machine::state_end() const
```

Возвращает результат state_iterator с аргументами  currentStatesEnd_ . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает state_iterator( currentStatesEnd_ )
```

<a id="sym-1754312"></a>

## boost::statechart::state_machine::unconsumed_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 410 · function

```
void boost::statechart::state_machine::unconsumed_event(const event_base &)
```

AST · строки 410–410

```
410 Пустое тело функции.
```

<a id="sym-1754313"></a>

## boost::statechart::state_machine::state_machine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 414 · function

```
boost::statechart::state_machine::state_machine()
```

AST · строки 414–421

```
414 Инициализирует — : currentStatesEnd_( currentStates_.end() ), pOutermostState_( 0 ), isInnermostCommonOuter_( false ), performFullExit_( true ), pTriggeringEvent_( 0 )
420 Пустое тело функции.
```

<a id="sym-1754314"></a>

## boost::statechart::state_machine::~state_machine

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 425 · function

```
boost::statechart::state_machine::~state_machine()
```

Передаёт управление terminate_impl с аргументами  false . Сам вызов записан как отдельная инструкция.

AST · строки 425–428

```
427 Вызывает terminate_impl( false )
```

<a id="sym-1754315"></a>

## boost::statechart::state_machine::post_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 430 · function

```
void boost::statechart::state_machine::post_event(const event_base_ptr_type & pEvent)
```

Передаёт управление post_event_impl с аргументами  pEvent . Сам вызов записан как отдельная инструкция.

AST · строки 430–433

```
432 Вызывает post_event_impl( pEvent )
```

<a id="sym-1754316"></a>

## boost::statechart::state_machine::post_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 435 · function

```
void boost::statechart::state_machine::post_event(const event_base & evt)
```

Передаёт управление post_event_impl с аргументами  evt . Сам вызов записан как отдельная инструкция.

AST · строки 435–438

```
437 Вызывает post_event_impl( evt )
```

<a id="sym-1754317"></a>

## boost::statechart::state_machine::clear_shallow_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 448 · function

```
void boost::statechart::state_machine::clear_shallow_history()
```

AST · строки 448–466

```
456 Вызывает BOOST_STATIC_ASSERT( HistoryContext::shallow_history::value )
458 Операция — typedef typename mpl::at_c< typename HistoryContext::inner_initial_list, orthogonalPosition >::type historized_state;
462 Вызывает store_history_impl( shallowHistoryMap_, history_key_type::make_history_key< historized_state >(), 0 )
```

<a id="sym-1754318"></a>

## boost::statechart::state_machine::clear_deep_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 471 · function

```
void boost::statechart::state_machine::clear_deep_history()
```

AST · строки 471–489

```
479 Вызывает BOOST_STATIC_ASSERT( HistoryContext::deep_history::value )
481 Операция — typedef typename mpl::at_c< typename HistoryContext::inner_initial_list, orthogonalPosition >::type historized_state;
485 Вызывает store_history_impl( deepHistoryMap_, history_key_type::make_history_key< historized_state >(), 0 )
```

<a id="sym-1754319"></a>

## boost::statechart::state_machine::triggering_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 491 · function

```
const event_base_type * boost::statechart::state_machine::triggering_event() const
```

AST · строки 491–494

```
493 Возвращает pTriggeringEvent_
```

<a id="sym-1754320"></a>

## boost::statechart::state_machine::post_event_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 521 · function

```
void boost::statechart::state_machine::post_event_impl(const event_base_ptr_type & pEvent)
```

AST · строки 521–525

```
523 Вызывает BOOST_ASSERT( get_pointer( pEvent ) != 0 )
524 Вызывает eventQueue_.push_back( pEvent )
```

<a id="sym-1754321"></a>

## boost::statechart::state_machine::post_event_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 527 · function

```
void boost::statechart::state_machine::post_event_impl(const event_base & evt)
```

AST · строки 527–530

```
529 Вызывает post_event_impl( evt.intrusive_from_this() )
```

<a id="sym-1754322"></a>

## boost::statechart::state_machine::react_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 532 · function

```
detail::reaction_result boost::statechart::state_machine::react_impl(const event_base_type &,typename rtti_policy_type::id_type)
```

AST · строки 532–537

```
536 Возвращает detail::do_forward_event
```

<a id="sym-1754323"></a>

## boost::statechart::state_machine::exit_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 539 · function

```
void boost::statechart::state_machine::exit_impl(inner_context_ptr_type &,typename state_base_type::node_state_base_ptr_type &,bool)
```

AST · строки 539–542

```
542 Пустое тело функции.
```

<a id="sym-1754324"></a>

## boost::statechart::state_machine::set_outermost_unstable_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 544 · function

```
void boost::statechart::state_machine::set_outermost_unstable_state(typename state_base_type::node_state_base_ptr_type & pOutermostUnstableState)
```

Выполняет присваивание pOutermostUnstableState из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 544–549

```
548 Записывает в pOutermostUnstableState значение 0
```

<a id="sym-1754325"></a>

## boost::statechart::state_machine::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 555 · function

```
Context & boost::statechart::state_machine::context()
```

Границы Ctags · строки 555–560

```
559 Возвращает *polymorphic_downcast< MostDerived * >( this )
```

<a id="sym-1754326"></a>

## boost::statechart::state_machine::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 563 · function

```
const Context & boost::statechart::state_machine::context() const
```

Границы Ctags · строки 563–568

```
567 Возвращает *polymorphic_downcast< const MostDerived * >( this )
```

<a id="sym-1754327"></a>

## boost::statechart::state_machine::outermost_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 570 · function

```
outermost_context_type & boost::statechart::state_machine::outermost_context()
```

Границы Ctags · строки 570–573

```
572 Возвращает *polymorphic_downcast< MostDerived * >( this )
```

<a id="sym-1754328"></a>

## boost::statechart::state_machine::outermost_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 575 · function

```
const outermost_context_type & boost::statechart::state_machine::outermost_context() const
```

Границы Ctags · строки 575–578

```
577 Возвращает *polymorphic_downcast< const MostDerived * >( this )
```

<a id="sym-1754329"></a>

## boost::statechart::state_machine::outermost_context_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 580 · function

```
outermost_context_base_type & boost::statechart::state_machine::outermost_context_base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 580–583

```
582 Возвращает *this
```

<a id="sym-1754330"></a>

## boost::statechart::state_machine::outermost_context_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 585 · function

```
const outermost_context_base_type & boost::statechart::state_machine::outermost_context_base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 585–588

```
587 Возвращает *this
```

<a id="sym-1754331"></a>

## boost::statechart::state_machine::terminate_as_reaction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 590 · function

```
void boost::statechart::state_machine::terminate_as_reaction(state_base_type & theState)
```

AST · строки 590–594

```
592 Вызывает terminate_impl( theState, performFullExit_ )
593 Записывает в pOutermostUnstableState_ значение 0
```

<a id="sym-1754332"></a>

## boost::statechart::state_machine::terminate_as_part_of_transit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 596 · function

```
void boost::statechart::state_machine::terminate_as_part_of_transit(state_base_type & theState)
```

AST · строки 596–600

```
598 Вызывает terminate_impl( theState, performFullExit_ )
599 Записывает в isInnermostCommonOuter_ значение true
```

<a id="sym-1754333"></a>

## boost::statechart::state_machine::terminate_as_part_of_transit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 602 · function

```
void boost::statechart::state_machine::terminate_as_part_of_transit(state_machine &)
```

AST · строки 602–606

```
604 Вызывает terminate_impl( *pOutermostState_, performFullExit_ )
605 Записывает в isInnermostCommonOuter_ значение true
```

<a id="sym-1754334"></a>

## boost::statechart::state_machine::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 610 · function

```
void boost::statechart::state_machine::add(const intrusive_ptr<State> & pState)
```

AST · строки 610–625

```
614 Объявляет — node_state_base_ptr_type pNewOutermostUnstableStateCandidate = add_impl( pState, *pState );
617 Если ( isInnermostCommonOuter_ || ( is_in_highest_orthogonal_region< State >() && ( get_pointer( pOutermostUnstableState_ ) == pState->State::outer_state_ptr() ) ) )
622   Записывает в isInnermostCommonOuter_ значение false
623   Записывает в pOutermostUnstableState_ значение pNewOutermostUnstableStateCandidate
```

<a id="sym-1754335"></a>

## boost::statechart::state_machine::add_inner_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 628 · function

```
void boost::statechart::state_machine::add_inner_state(detail::orthogonal_position_type position,state_base_type * pOutermostState)
```

AST · строки 628–635

```
632 Вызывает BOOST_ASSERT( position == 0 )
633 Вызывает detail::avoid_unused_warning( position )
634 Записывает в pOutermostState_ значение pOutermostState
```

<a id="sym-1754336"></a>

## boost::statechart::state_machine::remove_inner_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 637 · function

```
void boost::statechart::state_machine::remove_inner_state(detail::orthogonal_position_type position)
```

AST · строки 637–642

```
639 Вызывает BOOST_ASSERT( position == 0 )
640 Вызывает detail::avoid_unused_warning( position )
641 Записывает в pOutermostState_ значение 0
```

<a id="sym-1754337"></a>

## boost::statechart::state_machine::release_events

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 645 · function

```
void boost::statechart::state_machine::release_events()
```

AST · строки 645–648

```
647 Вызывает eventQueue_.splice( eventQueue_.begin(), deferredEventQueue_ )
```

<a id="sym-1754338"></a>

## boost::statechart::state_machine::store_shallow_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 652 · function

```
void boost::statechart::state_machine::store_shallow_history()
```

AST · строки 652–661

```
657 Вызывает store_history_impl( shallowHistoryMap_, history_key_type::make_history_key< HistorizedState >(), reinterpret_cast< void (*)() >( &HistorizedState::deep_construct ) )
```

<a id="sym-1754339"></a>

## boost::statechart::state_machine::construct_with_shallow_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 664 · function

```
void boost::statechart::state_machine::construct_with_shallow_history(const typename DefaultState::context_ptr_type & pContext)
```

AST · строки 664–669

```
667 Вызывает construct_with_history_impl< DefaultState >( shallowHistoryMap_, pContext )
```

<a id="sym-1754340"></a>

## boost::statechart::state_machine::store_deep_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 673 · function

```
void boost::statechart::state_machine::store_deep_history()
```

AST · строки 673–687

```
675 Операция — typedef typename detail::make_context_list< typename HistorizedState::context_type, LeafState >::type history_context_list;
678 Операция — typedef detail::constructor< history_context_list, outermost_context_base_type > constructor_type;
683 Вызывает store_history_impl( deepHistoryMap_, history_key_type::make_history_key< HistorizedState >(), reinterpret_cast< void (*)() >( &constructor_type::construct ) )
```

<a id="sym-1754341"></a>

## boost::statechart::state_machine::construct_with_deep_history

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 690 · function

```
void boost::statechart::state_machine::construct_with_deep_history(const typename DefaultState::context_ptr_type & pContext)
```

AST · строки 690–695

```
693 Вызывает construct_with_history_impl< DefaultState >( deepHistoryMap_, pContext )
```

<a id="sym-1754342"></a>

## boost::statechart::state_machine::initial_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 699 · function

```
void boost::statechart::state_machine::initial_construct()
```

AST · строки 699–703

```
701 Вызывает InitialState::initial_deep_construct( *polymorphic_downcast< MostDerived * >( this ) )
```

<a id="sym-1754343"></a>

## boost::statechart::state_machine::initial_construct_function::initial_construct_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 709 · function

```
boost::statechart::state_machine::initial_construct_function::initial_construct_function(state_machine & machine)
```

AST · строки 709–712

```
709 Инициализирует — : machine_( machine )
711 Пустое тело функции.
```

<a id="sym-1754344"></a>

## boost::statechart::state_machine::initial_construct_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 714 · function

```
result boost::statechart::state_machine::initial_construct_function::operator ()()
```

AST · строки 714–719

```
716 Вызывает machine_.initial_construct()
717 Возвращает detail::result_utility::make_result( detail::do_discard_event )
```

<a id="sym-1754345"></a>

## boost::statechart::state_machine::initial_construct_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 724 · prototype

```
initial_construct_function & boost::statechart::state_machine::initial_construct_function::operator =(const initial_construct_function &)
```

Комментарий исходника

```

avoids C4512 (assignment operator could not be generated)
```

<a id="sym-1754346"></a>

## boost::statechart::state_machine::terminate_function::terminate_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 735 · function

```
boost::statechart::state_machine::terminate_function::terminate_function(state_machine & machine)
```

AST · строки 735–735

```
735 Инициализирует — : machine_( machine )
735 Пустое тело функции.
```

<a id="sym-1754347"></a>

## boost::statechart::state_machine::terminate_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 737 · function

```
result boost::statechart::state_machine::terminate_function::operator ()()
```

AST · строки 737–742

```
739 Вызывает machine_.terminate_impl( true )
740 Возвращает detail::result_utility::make_result( detail::do_discard_event )
```

<a id="sym-1754348"></a>

## boost::statechart::state_machine::terminate_function::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 747 · prototype

```
terminate_function & boost::statechart::state_machine::terminate_function::operator =(const terminate_function &)
```

Комментарий исходника

```

avoids C4512 (assignment operator could not be generated)
```

<a id="sym-1754349"></a>

## boost::statechart::state_machine::handle_exception_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 754 · function

```
detail::reaction_result boost::statechart::state_machine::handle_exception_event(const ExceptionEvent & exceptionEvent,state_base_type * pCurrentState)
```

AST · строки 754–802

```
758 Если ( terminated() )
761   Выбрасывает исключение — throw;
771 Объявляет — state_base_type * const pOutermostUnstableState = get_pointer( pOutermostUnstableState_ );
773 Объявляет — state_base_type * const pHandlingState = pOutermostUnstableState == 0 ? pCurrentState : pOutermostUnstableState;
776 Вызывает BOOST_ASSERT( pHandlingState != 0 )
777 Объявляет — terminator guard( *this, &exceptionEvent );
780 Вызывает guard.dismiss()
787 Записывает в performFullExit_ значение false
788 Объявляет — const detail::reaction_result reactionResult = pHandlingState->react_impl( exceptionEvent, exceptionEvent.dynamic_type() );
793 Записывает в performFullExit_ значение true
795 Если ( ( reactionResult != detail::do_discard_event ) || ( get_pointer( pOutermostUnstableState_ ) != 0 ) )
798   Выбрасывает исключение — throw;
801 Возвращает detail::do_discard_event
```

<a id="sym-1754350"></a>

## boost::statechart::state_machine::exception_event_handler::exception_event_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 808 · function

```
boost::statechart::state_machine::exception_event_handler::exception_event_handler(state_machine & machine,state_base_type * pCurrentState=0)
```

AST · строки 808–815

```
811 Инициализирует — : machine_( machine ), pCurrentState_( pCurrentState )
814 Пустое тело функции.
```

<a id="sym-1754351"></a>

## boost::statechart::state_machine::exception_event_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 818 · function

```
result boost::statechart::state_machine::exception_event_handler::operator ()(const ExceptionEvent & exceptionEvent)
```

AST · строки 818–824

```
821 Возвращает detail::result_utility::make_result( machine_.handle_exception_event( exceptionEvent, pCurrentState_ ) )
```

<a id="sym-1754352"></a>

## boost::statechart::state_machine::exception_event_handler::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 829 · prototype

```
exception_event_handler & boost::statechart::state_machine::exception_event_handler::operator =(const exception_event_handler &)
```

Комментарий исходника

```

avoids C4512 (assignment operator could not be generated)
```

<a id="sym-1754353"></a>

## boost::statechart::state_machine::terminator::terminator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 841 · function

```
boost::statechart::state_machine::terminator::terminator(state_machine & machine,const event_base * pNewTriggeringEvent)
```

AST · строки 841–848

```
842 Инициализирует — : machine_( machine ), pOldTriggeringEvent_(machine_.pTriggeringEvent_), dismissed_( false )
847 Записывает в machine_.pTriggeringEvent_ значение pNewTriggeringEvent
```

<a id="sym-1754354"></a>

## boost::statechart::state_machine::terminator::~terminator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 850 · function

```
boost::statechart::state_machine::terminator::~terminator()
```

AST · строки 850–854

```
852 Если ( !dismissed_ )
852   Вызывает machine_.terminate_impl( false )
853 Записывает в machine_.pTriggeringEvent_ значение pOldTriggeringEvent_
```

<a id="sym-1754355"></a>

## boost::statechart::state_machine::terminator::dismiss

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 856 · function

```
void boost::statechart::state_machine::terminator::dismiss()
```

Выполняет присваивание dismissed_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 856–856

```
856 Записывает в dismissed_ значение true
```

<a id="sym-1754356"></a>

## boost::statechart::state_machine::terminator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 861 · prototype

```
terminator & boost::statechart::state_machine::terminator::operator =(const terminator &)
```

Комментарий исходника

```

avoids C4512 (assignment operator could not be generated)
```

<a id="sym-1754357"></a>

## boost::statechart::state_machine::send_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 870 · function

```
detail::reaction_result boost::statechart::state_machine::send_event(const event_base_type & evt)
```

AST · строки 870–900

```
872 Объявляет — terminator guard( *this, &evt );
873 Вызывает BOOST_ASSERT( get_pointer( pOutermostUnstableState_ ) == 0 )
874 Объявляет — const typename rtti_policy_type::id_type eventType = evt.dynamic_type();
875 Объявляет — detail::reaction_result reactionResult = detail::do_forward_event;
877 Цикл — for ( typename state_list_type::iterator pState = currentStates_.begin(); ( reactionResult == detail::do_forward_event ) && ( pState != currentStatesEnd_ ); ++pState )
885   Записывает в reactionResult значение detail::result_utility::get_result( translator_( detail::send_function< state_base_type, event_base_type, rtti_policy_type::id_type >( **pState, evt, eventType ), exception_event_handler( *this, get_pointer( *pState ) ) ) )
892 Вызывает guard.dismiss()
894 Если ( reactionResult == detail::do_forward_event )
896   Вызывает polymorphic_downcast< MostDerived * >( this )->unconsumed_event( evt )
899 Возвращает reactionResult
```

<a id="sym-1754358"></a>

## boost::statechart::state_machine::process_queued_events

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 903 · function

```
void boost::statechart::state_machine::process_queued_events()
```

AST · строки 903–915

```
905 Цикл с условием — while ( !eventQueue_.empty() )
907   Объявляет — event_base_ptr_type pEvent = eventQueue_.front();
908   Вызывает eventQueue_.pop_front()
910   Если ( send_event( *pEvent ) == detail::do_defer_event )
912     Вызывает deferredEventQueue_.push_back( pEvent )
```

<a id="sym-1754359"></a>

## boost::statechart::state_machine::terminate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 918 · function

```
void boost::statechart::state_machine::terminate_impl(bool performFullExit)
```

AST · строки 918–931

```
920 Записывает в performFullExit_ значение true
922 Если ( !terminated() )
924   Вызывает terminate_impl( *pOutermostState_, performFullExit )
927 Вызывает eventQueue_.clear()
928 Вызывает deferredEventQueue_.clear()
929 Вызывает shallowHistoryMap_.clear()
930 Вызывает deepHistoryMap_.clear()
```

<a id="sym-1754360"></a>

## boost::statechart::state_machine::terminate_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 933 · function

```
void boost::statechart::state_machine::terminate_impl(state_base_type & theState,bool performFullExit)
```

AST · строки 933–966

```
935 Записывает в isInnermostCommonOuter_ значение false
940 Если ( get_pointer( pOutermostUnstableState_ ) != 0 )
942   Вызывает theState.remove_from_state_list( currentStatesEnd_, pOutermostUnstableState_, performFullExit )
950 Иначе
950   Если ( currentStates_.begin() == --currentStatesEnd_ )
955     Объявляет — leaf_state_ptr_type & pState = *currentStatesEnd_;
956     Вызывает pState->exit_impl( pState, pOutermostUnstableState_, performFullExit )
959   Иначе
961     Вызывает BOOST_ASSERT( currentStates_.size() > 1 )
963     Вызывает theState.remove_from_state_list( ++currentStatesEnd_, pOutermostUnstableState_, performFullExit )
```

<a id="sym-1754361"></a>

## boost::statechart::state_machine::add_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 969 · function

```
node_state_base_ptr_type boost::statechart::state_machine::add_impl(const leaf_state_ptr_type & pState,detail::leaf_state<allocator_type,rtti_policy_type> &)
```

AST · строки 969–986

```
973 Если ( currentStatesEnd_ == currentStates_.end() )
975   Вызывает pState->set_list_position( currentStates_.insert( currentStatesEnd_, pState ) )
978 Иначе
980   Записывает в *currentStatesEnd_ значение pState
981   Вызывает pState->set_list_position( currentStatesEnd_ )
982   Операция — ++currentStatesEnd_
985 Возвращает 0
```

<a id="sym-1754362"></a>

## boost::statechart::state_machine::add_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 988 · function

```
node_state_base_ptr_type boost::statechart::state_machine::add_impl(const node_state_base_ptr_type & pState,state_base_type &)
```

AST · строки 988–993

```
992 Возвращает pState
```

<a id="sym-1754363"></a>

## boost::statechart::state_machine::is_in_highest_orthogonal_region

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 996 · function

```
bool boost::statechart::state_machine::is_in_highest_orthogonal_region()
```

AST · строки 996–1004

```
998 Возвращает mpl::equal_to< typename State::orthogonal_position, mpl::minus< typename State::context_type::no_of_orthogonal_regions, mpl::integral_c< detail::orthogonal_position_type, 1 > > >::value
```

<a id="sym-1754364"></a>

## boost::statechart::state_machine::store_history_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 1017 · function

```
void boost::statechart::state_machine::store_history_impl(history_map_type & historyMap,const history_key_type & historyId,void (* pConstructFunction)())
```

AST · строки 1017–1023

```
1022 Записывает в historyMap[ historyId ] значение pConstructFunction
```

<a id="sym-1754365"></a>

## boost::statechart::state_machine::construct_with_history_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/state_machine.hpp, строка 1026 · function

```
void boost::statechart::state_machine::construct_with_history_impl(history_map_type & historyMap,const typename DefaultState::context_ptr_type & pContext)
```

AST · строки 1026–1052

```
1030 Объявляет — typename history_map_type::iterator pFoundSlot = historyMap.find( history_key_type::make_history_key< DefaultState >() );
1033 Если ( ( pFoundSlot == historyMap.end() ) || ( pFoundSlot->second == 0 ) )
1036   Вызывает DefaultState::deep_construct( pContext, *polymorphic_downcast< MostDerived * >( this ) )
1039 Иначе
1041   Операция — typedef void construct_function( const typename DefaultState::context_ptr_type &, typename DefaultState::outermost_context_base_type & );
1047   Объявляет — construct_function * const pConstructFunction = reinterpret_cast< construct_function * >( pFoundSlot->second );
1049   Вызывает (*pConstructFunction)( pContext, *polymorphic_downcast< MostDerived * >( this ) )
```

<a id="sym-1754366"></a>

## boost::statechart::termination::react

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/termination.hpp, строка 34 · function

```
detail::reaction_result boost::statechart::termination::react(State & stt,const EventBase &,const IdType & eventType)
```

AST · строки 34–45

```
37 Если ( eventType == Event::static_type() )
39   Возвращает detail::result_utility::get_result( stt.terminate() )
41 Иначе
43   Возвращает detail::no_reaction
```

<a id="sym-1754367"></a>

## boost::statechart::termination::react

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/termination.hpp, строка 57 · function

```
detail::reaction_result boost::statechart::termination::react(State & stt,const EventBase &,const IdType &)
```

AST · строки 57–61

```
60 Возвращает detail::result_utility::get_result( stt.terminate() )
```

<a id="sym-1754368"></a>

## boost::statechart::transition::reactions::react_without_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/transition.hpp, строка 36 · function

```
result boost::statechart::transition::reactions::react_without_action(State & stt)
```

AST · строки 36–39

```
38 Возвращает stt.template transit< Destination >()
```

<a id="sym-1754369"></a>

## boost::statechart::transition::reactions::react_with_action

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/transition.hpp, строка 41 · function

```
result boost::statechart::transition::reactions::react_with_action(State & stt,const Event & evt)
```

AST · строки 41–44

```
43 Возвращает stt.template transit< Destination >( pTransitionAction, evt )
```

<a id="sym-1754370"></a>

## boost::statechart::transition::react

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/statechart/transition.hpp, строка 53 · function

```
detail::reaction_result boost::statechart::transition::react(State & stt,const EventBase & evt,const IdType & eventType)
```

AST · строки 53–60

```
56 Операция — typedef detail::reaction_dispatcher< reactions< State >, State, EventBase, Event, TransitionContext, IdType > dispatcher;
59 Возвращает dispatcher::react( stt, evt, eventType )
```

<a id="sym-1754371"></a>

## boost::static_strings::detail::is_nothrow_convertible_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 100 · prototype

```
void boost::static_strings::detail::is_nothrow_convertible_helper(To)
```

Комментарий исходника

```
std::is_nothrow_convertible is C++20
```

<a id="sym-1754372"></a>

## boost::static_strings::detail::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 279 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR std::size_t boost::static_strings::detail::distance(ForwardIt first,ForwardIt last)
```

AST · строки 279–284

```
281 Объявляет — std::size_t dist = 0;
282 Цикл — for (; first != last; ++first, ++dist)
282   Операция — ;
283 Возвращает dist
```

<a id="sym-1754373"></a>

## boost::static_strings::detail::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 291 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR std::size_t boost::static_strings::detail::distance(RandomIt first,RandomIt last)
```

AST · строки 291–294

```
293 Возвращает last - first
```

<a id="sym-1754374"></a>

## boost::static_strings::detail::copy_with_traits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 300 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::detail::copy_with_traits(InputIt first,InputIt last,CharT * out)
```

AST · строки 300–307

```
305 Цикл — for (; first != last; ++first, ++out)
306   Вызывает Traits::assign(*out, *first)
```

<a id="sym-1754375"></a>

## boost::static_strings::detail::static_string_base::static_string_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 320 · function

```
BOOST_STATIC_STRING_CPP11_CONSTEXPR boost::static_strings::detail::static_string_base::static_string_base()
```

AST · строки 320–320

```
320 Пустое тело функции.
```

<a id="sym-1754376"></a>

## boost::static_strings::detail::static_string_base::data_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 324 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR pointer boost::static_strings::detail::static_string_base::data_impl()
```

AST · строки 324–327

```
326 Возвращает data_
```

<a id="sym-1754377"></a>

## boost::static_strings::detail::static_string_base::data_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 331 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR const_pointer boost::static_strings::detail::static_string_base::data_impl() const
```

AST · строки 331–334

```
333 Возвращает data_
```

<a id="sym-1754378"></a>

## boost::static_strings::detail::static_string_base::size_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 338 · function

```
BOOST_STATIC_STRING_CPP11_CONSTEXPR std::size_t boost::static_strings::detail::static_string_base::size_impl() const
```

AST · строки 338–341

```
340 Возвращает size_
```

<a id="sym-1754379"></a>

## boost::static_strings::detail::static_string_base::set_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 345 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR std::size_t boost::static_strings::detail::static_string_base::set_size(std::size_t n)
```

AST · строки 345–352

```
351 Возвращает size_ = size_type(n)
```

<a id="sym-1754380"></a>

## boost::static_strings::detail::static_string_base::term_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 356 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::detail::static_string_base::term_impl()
```

AST · строки 356–359

```
358 Вызывает Traits::assign(data_[size_], value_type())
```

<a id="sym-1754381"></a>

## boost::static_strings::detail::static_string_base::static_string_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 375 · function

```
BOOST_STATIC_STRING_CPP11_CONSTEXPR boost::static_strings::detail::static_string_base::static_string_base()
```

AST · строки 375–375

```
375 Пустое тело функции.
```

<a id="sym-1754382"></a>

## boost::static_strings::detail::static_string_base::data_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 380 · function

```
BOOST_STATIC_STRING_CPP11_CONSTEXPR pointer boost::static_strings::detail::static_string_base::data_impl() const
```

AST · строки 380–383

```
382 Возвращает const_cast<pointer>(&null_)
```

<a id="sym-1754383"></a>

## boost::static_strings::detail::static_string_base::size_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 387 · function

```
BOOST_STATIC_STRING_CPP11_CONSTEXPR std::size_t boost::static_strings::detail::static_string_base::size_impl() const
```

AST · строки 387–390

```
389 Возвращает 0
```

<a id="sym-1754384"></a>

## boost::static_strings::detail::static_string_base::set_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 394 · function

```
BOOST_STATIC_STRING_CPP11_CONSTEXPR std::size_t boost::static_strings::detail::static_string_base::set_size(std::size_t) const
```

AST · строки 394–397

```
396 Возвращает 0
```

<a id="sym-1754385"></a>

## boost::static_strings::detail::static_string_base::term_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 401 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::detail::static_string_base::term_impl() const
```

AST · строки 401–401

```
401 Пустое тело функции.
```

<a id="sym-1754386"></a>

## boost::static_strings::detail::lexicographical_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 422 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR int boost::static_strings::detail::lexicographical_compare(const CharT * s1,std::size_t n1,const CharT * s2,std::size_t n2)
```

AST · строки 422–435

```
428 Если (n1 < n2)
429   Возвращает Traits::compare( s1, s2, n1) <= 0 ? -1 : 1
431 Если (n1 > n2)
432   Возвращает Traits::compare( s1, s2, n2) >= 0 ? 1 : -1
434 Возвращает Traits::compare(s1, s2, n1)
```

<a id="sym-1754387"></a>

## boost::static_strings::detail::integer_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 440 · function

```
char * boost::static_strings::detail::integer_to_string(char * str_end,Integer value,std::true_type)
```

AST · строки 440–472

```
445 Если (value == 0)
447   Вызывает Traits::assign(*--str_end, '0')
448   Возвращает str_end
450 Если (value < 0)
452   Объявляет — const bool is_min = value == (std::numeric_limits<Integer>::min)();
454   Если (is_min)
455     Записывает в value значение (std::numeric_limits<Integer>::max)()
456   Иначе
457     Записывает в value значение -value
458   Объявляет — const auto last_char = str_end - 1;
459   Цикл — for (; value > 0; value /= 10)
460     Вызывает Traits::assign(*--str_end, "0123456789"[value % 10])
463   Если (is_min)
464     Вызывает Traits::assign(*last_char, Traits::to_char_type( Traits::to_int_type(*last_char) + 1))
466   Вызывает Traits::assign(*--str_end, '-')
467   Возвращает str_end
469 Цикл — for (; value > 0; value /= 10)
470   Вызывает Traits::assign(*--str_end, "0123456789"[value % 10])
471 Возвращает str_end
```

<a id="sym-1754388"></a>

## boost::static_strings::detail::integer_to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 477 · function

```
char * boost::static_strings::detail::integer_to_string(char * str_end,Integer value,std::false_type)
```

AST · строки 477–490

```
482 Если (value == 0)
484   Вызывает Traits::assign(*--str_end, '0')
485   Возвращает str_end
487 Цикл — for (; value > 0; value /= 10)
488   Вызывает Traits::assign(*--str_end, "0123456789"[value % 10])
489 Возвращает str_end
```

<a id="sym-1754389"></a>

## boost::static_strings::detail::integer_to_wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 495 · function

```
wchar_t * boost::static_strings::detail::integer_to_wstring(wchar_t * str_end,Integer value,std::true_type)
```

AST · строки 495–527

```
500 Если (value == 0)
502   Вызывает Traits::assign(*--str_end, L'0')
503   Возвращает str_end
505 Если (value < 0)
507   Объявляет — const bool is_min = value == (std::numeric_limits<Integer>::min)();
509   Если (is_min)
510     Записывает в value значение (std::numeric_limits<Integer>::max)()
511   Иначе
512     Записывает в value значение -value
513   Объявляет — const auto last_char = str_end - 1;
514   Цикл — for (; value > 0; value /= 10)
515     Вызывает Traits::assign(*--str_end, L"0123456789"[value % 10])
518   Если (is_min)
519     Вызывает Traits::assign(*last_char, Traits::to_char_type( Traits::to_int_type(*last_char) + 1))
521   Вызывает Traits::assign(*--str_end, L'-')
522   Возвращает str_end
524 Цикл — for (; value > 0; value /= 10)
525   Вызывает Traits::assign(*--str_end, L"0123456789"[value % 10])
526 Возвращает str_end
```

<a id="sym-1754390"></a>

## boost::static_strings::detail::integer_to_wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 532 · function

```
wchar_t * boost::static_strings::detail::integer_to_wstring(wchar_t * str_end,Integer value,std::false_type)
```

AST · строки 532–545

```
537 Если (value == 0)
539   Вызывает Traits::assign(*--str_end, L'0')
540   Возвращает str_end
542 Цикл — for (; value > 0; value /= 10)
543   Вызывает Traits::assign(*--str_end, L"0123456789"[value % 10])
544 Возвращает str_end
```

<a id="sym-1754391"></a>

## boost::static_strings::detail::to_static_string_int_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 550 · function

```
static_string<N> boost::static_strings::detail::to_static_string_int_impl(Integer value)
```

AST · строки 550–557

```
552 Объявляет — char buffer[N];
553 Объявляет — const auto digits_end = std::end(buffer);
554 Объявляет — const auto digits_begin = integer_to_string<std::char_traits<char>, Integer>( digits_end, value, std::is_signed<Integer>{});
556 Возвращает static_string<N>(digits_begin, std::distance(digits_begin, digits_end))
```

<a id="sym-1754392"></a>

## boost::static_strings::detail::to_static_wstring_int_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 563 · function

```
static_wstring<N> boost::static_strings::detail::to_static_wstring_int_impl(Integer value)
```

AST · строки 563–570

```
565 Объявляет — wchar_t buffer[N];
566 Объявляет — const auto digits_end = std::end(buffer);
567 Объявляет — const auto digits_begin = integer_to_wstring<std::char_traits<wchar_t>, Integer>( digits_end, value, std::is_signed<Integer>{});
569 Возвращает static_wstring<N>(digits_begin, std::distance(digits_begin, digits_end))
```

<a id="sym-1754393"></a>

## boost::static_strings::detail::count_digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 576 · function

```
BOOST_STATIC_STRING_CPP11_CONSTEXPR int boost::static_strings::detail::count_digits(std::size_t value)
```

AST · строки 576–579

```
578 Возвращает value < 10 ? 1 : count_digits(value / 10) + 1
```

<a id="sym-1754394"></a>

## boost::static_strings::detail::to_static_string_float_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 592 · function

```
static_string<N> boost::static_strings::detail::to_static_string_float_impl(double value)
```

AST · строки 592–616

```
596 Объявляет — const long long narrow = static_cast<long long>(N);
599 Объявляет — char buffer[N + 1];
602 Если (std::size_t(std::snprintf(buffer, N + 1, "%f", value)) > N)
606   Объявляет — const int reserved_count = (std::max)(2, count_digits( std::numeric_limits<double>::max_exponent10)) + 4;
609   Объявляет — const int precision = narrow > reserved_count ? N - reserved_count : 0;
612   Вызывает std::snprintf(buffer, N + 1, "%.*e", precision, value)
615 Возвращает static_string<N>(buffer)
```

<a id="sym-1754395"></a>

## boost::static_strings::detail::to_static_string_float_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 621 · function

```
static_string<N> boost::static_strings::detail::to_static_string_float_impl(long double value)
```

AST · строки 621–647

```
625 Объявляет — const long long narrow = static_cast<long long>(N);
628 Объявляет — char buffer[N + 1];
633 Если (std::size_t(std::snprintf(buffer, N + 1, "%Lf", value)) > N)
637   Объявляет — const int reserved_count = (std::max)(2, count_digits( std::numeric_limits<long double>::max_exponent10)) + 4;
640   Объявляет — const int precision = narrow > reserved_count ? N - reserved_count : 0;
643   Вызывает std::snprintf(buffer, N + 1, "%.*Le", precision, value)
646 Возвращает static_string<N>(buffer)
```

<a id="sym-1754396"></a>

## boost::static_strings::detail::to_static_wstring_float_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 653 · function

```
static_wstring<N> boost::static_strings::detail::to_static_wstring_float_impl(double value)
```

AST · строки 653–685

```
657 Объявляет — const long long narrow = static_cast<long long>(N);
660 Объявляет — wchar_t buffer[N + 1];
668 Объявляет — const long long num_written = std::swprintf(buffer, N + 1, L"%f", value);
670 Если (num_written < 0 || num_written > narrow)
675   Объявляет — const int reserved_count = (std::max)(2, count_digits( std::numeric_limits<double>::max_exponent10)) + 4;
678   Объявляет — const int precision = narrow > reserved_count ? N - reserved_count : 0;
681   Вызывает std::swprintf(buffer, N + 1, L"%.*e", precision, value)
684 Возвращает static_wstring<N>(buffer)
```

<a id="sym-1754397"></a>

## boost::static_strings::detail::to_static_wstring_float_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 690 · function

```
static_wstring<N> boost::static_strings::detail::to_static_wstring_float_impl(long double value)
```

AST · строки 690–722

```
694 Объявляет — const long long narrow = static_cast<long long>(N);
697 Объявляет — wchar_t buffer[N + 1];
705 Объявляет — const long long num_written = std::swprintf(buffer, N + 1, L"%Lf", value);
707 Если (num_written < 0 || num_written > narrow)
712   Объявляет — const int reserved_count = (std::max)(2, count_digits( std::numeric_limits<long double>::max_exponent10)) + 4;
715   Объявляет — const int precision = narrow > reserved_count ? N - reserved_count : 0;
718   Вызывает std::swprintf(buffer, N + 1, L"%.*Le", precision, value)
721 Возвращает static_wstring<N>(buffer)
```

<a id="sym-1754398"></a>

## boost::static_strings::detail::find_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 733 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR ForwardIterator boost::static_strings::detail::find_not_of(ForwardIterator first,ForwardIterator last,const CharT * str,std::size_t n)
```

AST · строки 733–743

```
739 Цикл — for (; first != last; ++first)
740   Если (!Traits::find(str, n, *first))
741     Возвращает first
742 Возвращает last
```

<a id="sym-1754399"></a>

## boost::static_strings::detail::search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 750 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR ForwardIt1 boost::static_strings::detail::search(ForwardIt1 first,ForwardIt1 last,ForwardIt2 s_first,ForwardIt2 s_last,BinaryPredicate p)
```

AST · строки 750–770

```
757 Цикл — for (; ; ++first)
759   Объявляет — ForwardIt1 it = first;
760   Цикл — for (ForwardIt2 s_it = s_first; ; ++it, ++s_it)
762     Если (s_it == s_last)
763       Возвращает first
764     Если (it == last)
765       Возвращает last
766     Если (!p(*it, *s_it))
767       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1754400"></a>

## boost::static_strings::detail::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 776 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR InputIt boost::static_strings::detail::find_first_of(InputIt first,InputIt last,ForwardIt s_first,ForwardIt s_last,BinaryPredicate p)
```

AST · строки 776–788

```
783 Цикл — for (; first != last; ++first)
784   Цикл — for (ForwardIt it = s_first; it != s_last; ++it)
785     Если (p(*first, *it))
786       Возвращает first
787 Возвращает last
```

<a id="sym-1754401"></a>

## boost::static_strings::detail::ptr_in_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 799 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::detail::ptr_in_range(const T * src_first,const T * src_last,const T * ptr)
```

AST · строки 799–834

```
804 Ветка препроцессора — #if defined(BOOST_STATIC_STRING_CPP14) && \
809   Если (BOOST_STATIC_STRING_IS_CONST_EVAL)
811     Цикл — for (; src_first != src_last; ++src_first)
812       Если (ptr == src_first)
813         Возвращает true
814     Возвращает false
823 Ветка препроцессора — #if defined(BOOST_STATIC_STRING_CPP14) && \
827   Возвращает ptr >= src_first && ptr < src_last
828   Ветка препроцессора — #else
831     Возвращает std::greater_equal<const T*>()(ptr, src_first) && std::less<const T*>()(ptr, src_last)
```

<a id="sym-1754402"></a>

## boost::static_strings::detail::throw_exception::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 846 · function

```
BOOST_STATIC_STRING_NORETURN BOOST_STATIC_STRING_CPP14_CONSTEXPR boost::static_strings::detail::throw_exception::throw_exception(const char * msg)
```

AST · строки 846–849

```
848 Вызывает BOOST_STATIC_STRING_THROW(Exception(msg))
```

<a id="sym-1754403"></a>

## boost::static_strings::detail::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 856 · function

```
BOOST_STATIC_STRING_NORETURN void boost::static_strings::detail::throw_exception(const char * msg)
```

AST · строки 856–859

```
858 Вызывает BOOST_STATIC_STRING_THROW(Exception(msg))
```

<a id="sym-1754404"></a>

## boost::static_strings::basic_static_string::basic_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1002 · function

```
BOOST_STATIC_STRING_CPP11_CONSTEXPR boost::static_strings::basic_static_string::basic_static_string()
```

AST · строки 1002–1007

```
1004 Ветка препроцессора — #ifdef BOOST_STATIC_STRING_CPP20
1005   Вызывает term()
```

<a id="sym-1754405"></a>

## boost::static_strings::basic_static_string::basic_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1016 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR boost::static_strings::basic_static_string::basic_static_string(size_type count,value_type ch)
```

Передаёт управление assign с аргументами count, ch. Сам вызов записан как отдельная инструкция.

AST · строки 1016–1021

```
1020 Вызывает assign(count, ch)
```

<a id="sym-1754406"></a>

## boost::static_strings::basic_static_string::basic_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1029 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR boost::static_strings::basic_static_string::basic_static_string(const basic_static_string<M,CharT,Traits> & other,size_type pos)
```

Передаёт управление assign с аргументами other, pos. Сам вызов записан как отдельная инструкция.

AST · строки 1029–1034

```
1033 Вызывает assign(other, pos)
```

<a id="sym-1754407"></a>

## boost::static_strings::basic_static_string::basic_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1042 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR boost::static_strings::basic_static_string::basic_static_string(const basic_static_string<M,CharT,Traits> & other,size_type pos,size_type count)
```

Передаёт управление assign с аргументами other, pos, count. Сам вызов записан как отдельная инструкция.

AST · строки 1042–1048

```
1047 Вызывает assign(other, pos, count)
```

<a id="sym-1754408"></a>

## boost::static_strings::basic_static_string::basic_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1055 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR boost::static_strings::basic_static_string::basic_static_string(const_pointer s,size_type count)
```

Передаёт управление assign с аргументами s, count. Сам вызов записан как отдельная инструкция.

AST · строки 1055–1060

```
1059 Вызывает assign(s, count)
```

<a id="sym-1754409"></a>

## boost::static_strings::basic_static_string::basic_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1067 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR boost::static_strings::basic_static_string::basic_static_string(const_pointer s)
```

Передаёт управление assign с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 1067–1070

```
1069 Вызывает assign(s)
```

<a id="sym-1754410"></a>

## boost::static_strings::basic_static_string::basic_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1084 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR boost::static_strings::basic_static_string::basic_static_string(InputIterator first,InputIterator last)
```

Передаёт управление assign с аргументами first, last. Сам вызов записан как отдельная инструкция.

AST · строки 1084–1090

```
1089 Вызывает assign(first, last)
```

<a id="sym-1754411"></a>

## boost::static_strings::basic_static_string::basic_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1097 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR boost::static_strings::basic_static_string::basic_static_string(const basic_static_string & other)
```

Передаёт управление assign с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 1097–1100

```
1099 Вызывает assign(other)
```

<a id="sym-1754412"></a>

## boost::static_strings::basic_static_string::basic_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1108 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR boost::static_strings::basic_static_string::basic_static_string(const basic_static_string<M,CharT,Traits> & other)
```

Передаёт управление assign с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 1108–1112

```
1111 Вызывает assign(other)
```

<a id="sym-1754413"></a>

## boost::static_strings::basic_static_string::basic_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1119 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR boost::static_strings::basic_static_string::basic_static_string(std::initializer_list<value_type> init)
```

AST · строки 1119–1122

```
1121 Вызывает assign(init.begin(), init.size())
```

<a id="sym-1754414"></a>

## boost::static_strings::basic_static_string::basic_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1135 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR boost::static_strings::basic_static_string::basic_static_string(const T & t)
```

Передаёт управление assign с аргументами t. Сам вызов записан как отдельная инструкция.

AST · строки 1135–1138

```
1137 Вызывает assign(t)
```

<a id="sym-1754415"></a>

## boost::static_strings::basic_static_string::basic_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1154 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR boost::static_strings::basic_static_string::basic_static_string(const T & t,size_type pos,size_type n)
```

Передаёт управление assign с аргументами t, pos, n. Сам вызов записан как отдельная инструкция.

AST · строки 1154–1160

```
1159 Вызывает assign(t, pos, n)
```

<a id="sym-1754416"></a>

## boost::static_strings::basic_static_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1190 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::operator =(const basic_static_string & s)
```

Возвращает результат assign с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1190–1193

```
1192 Возвращает assign(s)
```

<a id="sym-1754417"></a>

## boost::static_strings::basic_static_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1220 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::operator =(const basic_static_string<M,CharT,Traits> & s)
```

Возвращает результат assign с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1220–1223

```
1222 Возвращает assign(s)
```

<a id="sym-1754418"></a>

## boost::static_strings::basic_static_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1246 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::operator =(const_pointer s)
```

Возвращает результат assign с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1246–1249

```
1248 Возвращает assign(s)
```

<a id="sym-1754419"></a>

## boost::static_strings::basic_static_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1272 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::operator =(value_type ch)
```

AST · строки 1272–1276

```
1274 Возвращает assign_char(ch, std::integral_constant<bool, (N > 0)>{})
```

<a id="sym-1754420"></a>

## boost::static_strings::basic_static_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1299 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::operator =(std::initializer_list<value_type> ilist)
```

Возвращает результат assign с аргументами ilist. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1299–1302

```
1301 Возвращает assign(ilist)
```

<a id="sym-1754421"></a>

## boost::static_strings::basic_static_string::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1344 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::operator =(const T & t)
```

Возвращает результат assign с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1344–1347

```
1346 Возвращает assign(t)
```

<a id="sym-1754422"></a>

## boost::static_strings::basic_static_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1373 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::assign(size_type count,value_type ch)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1020](symbols-1755.md#sym-1754405) · [строка 1033](symbols-1755.md#sym-1754406) · [строка 1047](symbols-1755.md#sym-1754407) · [строка 1059](symbols-1755.md#sym-1754408)

<a id="sym-1754423"></a>

## boost::static_strings::basic_static_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1406 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::assign(const basic_static_string<M,CharT,Traits> & s)
```

AST · строки 1406–1409

```
1408 Возвращает assign_unchecked(s.data(), s.size())
```

<a id="sym-1754424"></a>

## boost::static_strings::basic_static_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1414 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::assign(const basic_static_string & s)
```

AST · строки 1414–1419

```
1416 Если (data() == s.data())
1417   Возвращает *this
1418 Возвращает assign_unchecked(s.data(), s.size())
```

<a id="sym-1754425"></a>

## boost::static_strings::basic_static_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1425 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::assign(const basic_static_string<M,CharT,Traits> & s)
```

AST · строки 1425–1428

```
1427 Возвращает assign(s.data(), s.size())
```

<a id="sym-1754426"></a>

## boost::static_strings::basic_static_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1461 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::assign(const basic_static_string<M,CharT,Traits> & s,size_type pos,size_type count=npos)
```

AST · строки 1461–1467

```
1466 Возвращает assign(s.data() + pos, s.capped_length(pos, count))
```

<a id="sym-1754427"></a>

## boost::static_strings::basic_static_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1495 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::assign(const_pointer s,size_type count)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1020](symbols-1755.md#sym-1754405) · [строка 1033](symbols-1755.md#sym-1754406) · [строка 1047](symbols-1755.md#sym-1754407) · [строка 1059](symbols-1755.md#sym-1754408)

<a id="sym-1754428"></a>

## boost::static_strings::basic_static_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1520 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::assign(const_pointer s)
```

AST · строки 1520–1523

```
1522 Возвращает assign(s, traits_type::length(s))
```

<a id="sym-1754429"></a>

## boost::static_strings::basic_static_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1563 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::assign(InputIterator first,InputIterator last)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1020](symbols-1755.md#sym-1754405) · [строка 1033](symbols-1755.md#sym-1754406) · [строка 1047](symbols-1755.md#sym-1754407) · [строка 1059](symbols-1755.md#sym-1754408)

<a id="sym-1754430"></a>

## boost::static_strings::basic_static_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1588 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::assign(std::initializer_list<value_type> ilist)
```

AST · строки 1588–1592

```
1591 Возвращает assign(ilist.begin(), ilist.end())
```

<a id="sym-1754431"></a>

## boost::static_strings::basic_static_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1634 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::assign(const T & t)
```

AST · строки 1634–1638

```
1636 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
1637 Возвращает assign(sv.data(), sv.size())
```

<a id="sym-1754432"></a>

## boost::static_strings::basic_static_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1684 · function

```
basic_static_string & boost::static_strings::basic_static_string::assign(const T & t,size_type pos,size_type count=npos)
```

AST · строки 1684–1695

```
1689 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
1690 Если ( pos > sv.size() )
1691   Вызывает detail::throw_exception<std::out_of_range>( "pos >= t.size()")
1693 Объявляет — std::size_t rlen = (std::min)( count, sv.size() - pos );
1694 Возвращает assign(sv.data() + pos, rlen)
```

<a id="sym-1754433"></a>

## boost::static_strings::basic_static_string::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1722 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR reference boost::static_strings::basic_static_string::at(size_type pos)
```

AST · строки 1722–1728

```
1724 Если (pos >= size())
1725   Вызывает detail::throw_exception<std::out_of_range>( "pos >= size()")
1727 Возвращает data()[pos]
```

<a id="sym-1754434"></a>

## boost::static_strings::basic_static_string::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1749 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR const_reference boost::static_strings::basic_static_string::at(size_type pos) const
```

AST · строки 1749–1755

```
1751 Если (pos >= size())
1752   Вызывает detail::throw_exception<std::out_of_range>( "pos >= size()")
1754 Возвращает data()[pos]
```

<a id="sym-1754435"></a>

## boost::static_strings::basic_static_string::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1774 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR reference boost::static_strings::basic_static_string::operator [](size_type pos)
```

AST · строки 1774–1777

```
1776 Возвращает data()[pos]
```

<a id="sym-1754436"></a>

## boost::static_strings::basic_static_string::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1796 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR const_reference boost::static_strings::basic_static_string::operator [](size_type pos) const
```

AST · строки 1796–1799

```
1798 Возвращает data()[pos]
```

<a id="sym-1754437"></a>

## boost::static_strings::basic_static_string::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1815 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR reference boost::static_strings::basic_static_string::front()
```

AST · строки 1815–1818

```
1817 Возвращает data()[0]
```

<a id="sym-1754438"></a>

## boost::static_strings::basic_static_string::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1834 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR const_reference boost::static_strings::basic_static_string::front() const
```

AST · строки 1834–1837

```
1836 Возвращает data()[0]
```

<a id="sym-1754439"></a>

## boost::static_strings::basic_static_string::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1853 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR reference boost::static_strings::basic_static_string::back()
```

AST · строки 1853–1856

```
1855 Возвращает data()[size() - 1]
```

<a id="sym-1754440"></a>

## boost::static_strings::basic_static_string::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1872 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR const_reference boost::static_strings::basic_static_string::back() const
```

AST · строки 1872–1875

```
1874 Возвращает data()[size() - 1]
```

<a id="sym-1754441"></a>

## boost::static_strings::basic_static_string::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1893 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR pointer boost::static_strings::basic_static_string::data()
```

Возвращает результат this->data_impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1893–1896

```
1895 Возвращает this->data_impl()
```

<a id="sym-1754442"></a>

## boost::static_strings::basic_static_string::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1914 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR const_pointer boost::static_strings::basic_static_string::data() const
```

Возвращает результат this->data_impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1914–1917

```
1916 Возвращает this->data_impl()
```

<a id="sym-1754443"></a>

## boost::static_strings::basic_static_string::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1935 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR const_pointer boost::static_strings::basic_static_string::c_str() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1935–1938

```
1937 Возвращает data()
```

<a id="sym-1754444"></a>

## boost::static_strings::basic_static_string::operator string_view_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1951 · function

```
BOOST_STATIC_STRING_CPP11_CONSTEXPR boost::static_strings::basic_static_string::operator string_view_type() const
```

Границы Ctags · строки 1951–1954

```
1953 Возвращает string_view_type(data(), size())
```

<a id="sym-1754445"></a>

## boost::static_strings::basic_static_string::operator std::basic_string_view<CharT,Traits>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1958 · function

```
BOOST_STATIC_STRING_CPP11_CONSTEXPR boost::static_strings::basic_static_string::operator std::basic_string_view<CharT,Traits>() const
```

Границы Ctags · строки 1958–1961

```
1960 Возвращает std::basic_string_view<CharT, Traits>(data(), size())
```

<a id="sym-1754446"></a>

## boost::static_strings::basic_static_string::operator ::boost::basic_string_view<CharT,Traits>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1965 · function

```
BOOST_STATIC_STRING_CPP11_CONSTEXPR boost::static_strings::basic_static_string::operator ::boost::basic_string_view<CharT,Traits>() const
```

Границы Ctags · строки 1965–1968

```
1967 Возвращает ::boost::basic_string_view<CharT, Traits>(data(), size())
```

<a id="sym-1754447"></a>

## boost::static_strings::basic_static_string::operator ::boost::core::basic_string_view<CharT>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1971 · function

```
BOOST_STATIC_STRING_CPP11_CONSTEXPR boost::static_strings::basic_static_string::operator ::boost::core::basic_string_view<CharT>() const
```

Границы Ctags · строки 1971–1974

```
1973 Возвращает ::boost::core::basic_string_view<CharT>(data(), size())
```

<a id="sym-1754448"></a>

## boost::static_strings::basic_static_string::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1987 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR iterator boost::static_strings::basic_static_string::begin()
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1987–1990

```
1989 Возвращает data()
```

<a id="sym-1754449"></a>

## boost::static_strings::basic_static_string::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 1995 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR const_iterator boost::static_strings::basic_static_string::begin() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1995–1998

```
1997 Возвращает data()
```

<a id="sym-1754450"></a>

## boost::static_strings::basic_static_string::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2003 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR const_iterator boost::static_strings::basic_static_string::cbegin() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2003–2006

```
2005 Возвращает data()
```

<a id="sym-1754451"></a>

## boost::static_strings::basic_static_string::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2011 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR iterator boost::static_strings::basic_static_string::end()
```

AST · строки 2011–2014

```
2013 Возвращает data() + size()
```

<a id="sym-1754452"></a>

## boost::static_strings::basic_static_string::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2019 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR const_iterator boost::static_strings::basic_static_string::end() const
```

AST · строки 2019–2022

```
2021 Возвращает data() + size()
```

<a id="sym-1754453"></a>

## boost::static_strings::basic_static_string::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2027 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR const_iterator boost::static_strings::basic_static_string::cend() const
```

AST · строки 2027–2030

```
2029 Возвращает data() + size()
```

<a id="sym-1754454"></a>

## boost::static_strings::basic_static_string::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2035 · function

```
BOOST_STATIC_STRING_CPP17_CONSTEXPR reverse_iterator boost::static_strings::basic_static_string::rbegin()
```

AST · строки 2035–2038

```
2037 Возвращает reverse_iterator{end()}
```

<a id="sym-1754455"></a>

## boost::static_strings::basic_static_string::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2043 · function

```
BOOST_STATIC_STRING_CPP17_CONSTEXPR const_reverse_iterator boost::static_strings::basic_static_string::rbegin() const
```

AST · строки 2043–2046

```
2045 Возвращает const_reverse_iterator{cend()}
```

<a id="sym-1754456"></a>

## boost::static_strings::basic_static_string::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2051 · function

```
BOOST_STATIC_STRING_CPP17_CONSTEXPR const_reverse_iterator boost::static_strings::basic_static_string::crbegin() const
```

AST · строки 2051–2054

```
2053 Возвращает const_reverse_iterator{cend()}
```

<a id="sym-1754457"></a>

## boost::static_strings::basic_static_string::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2059 · function

```
BOOST_STATIC_STRING_CPP17_CONSTEXPR reverse_iterator boost::static_strings::basic_static_string::rend()
```

AST · строки 2059–2062

```
2061 Возвращает reverse_iterator{begin()}
```

<a id="sym-1754458"></a>

## boost::static_strings::basic_static_string::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2067 · function

```
BOOST_STATIC_STRING_CPP17_CONSTEXPR const_reverse_iterator boost::static_strings::basic_static_string::rend() const
```

AST · строки 2067–2070

```
2069 Возвращает const_reverse_iterator{cbegin()}
```

<a id="sym-1754459"></a>

## boost::static_strings::basic_static_string::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2075 · function

```
BOOST_STATIC_STRING_CPP17_CONSTEXPR const_reverse_iterator boost::static_strings::basic_static_string::crend() const
```

AST · строки 2075–2078

```
2077 Возвращает const_reverse_iterator{cbegin()}
```

<a id="sym-1754460"></a>

## boost::static_strings::basic_static_string::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2099 · function

```
BOOST_STATIC_STRING_NODISCARD BOOST_STATIC_STRING_CPP11_CONSTEXPR bool boost::static_strings::basic_static_string::empty() const
```

AST · строки 2099–2102

```
2101 Возвращает size() == 0
```

<a id="sym-1754461"></a>

## boost::static_strings::basic_static_string::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2115 · function

```
BOOST_STATIC_STRING_CPP11_CONSTEXPR size_type boost::static_strings::basic_static_string::size() const
```

Возвращает результат this->size_impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2115–2118

```
2117 Возвращает this->size_impl()
```

<a id="sym-1754462"></a>

## boost::static_strings::basic_static_string::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2131 · function

```
BOOST_STATIC_STRING_CPP11_CONSTEXPR size_type boost::static_strings::basic_static_string::length() const
```

Возвращает результат size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2131–2134

```
2133 Возвращает size()
```

<a id="sym-1754463"></a>

## boost::static_strings::basic_static_string::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2147 · function

```
BOOST_STATIC_STRING_CPP11_CONSTEXPR size_type boost::static_strings::basic_static_string::max_size() const
```

AST · строки 2147–2150

```
2149 Возвращает N
```

<a id="sym-1754464"></a>

## boost::static_strings::basic_static_string::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2160 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::basic_static_string::reserve(size_type n)
```

AST · строки 2160–2165

```
2162 Если (n > max_size())
2163   Вызывает detail::throw_exception<std::length_error>( "n > max_size()")
```

<a id="sym-1754465"></a>

## boost::static_strings::basic_static_string::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2178 · function

```
BOOST_STATIC_STRING_CPP11_CONSTEXPR size_type boost::static_strings::basic_static_string::capacity() const
```

Возвращает результат max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2178–2181

```
2180 Возвращает max_size()
```

<a id="sym-1754466"></a>

## boost::static_strings::basic_static_string::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2189 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::basic_static_string::shrink_to_fit()
```

AST · строки 2189–2189

```
2189 Пустое тело функции.
```

<a id="sym-1754467"></a>

## boost::static_strings::basic_static_string::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2212 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::basic_static_string::clear()
```

AST · строки 2212–2216

```
2214 Вызывает this->set_size(0)
2215 Вызывает term()
```

<a id="sym-1754468"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2241 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::insert(size_type index,size_type count,value_type ch)
```

AST · строки 2241–2251

```
2246 Если (index > size())
2247   Вызывает detail::throw_exception<std::out_of_range>( "index > size()")
2249 Вызывает insert(begin() + index, count, ch)
2250 Возвращает *this
```

<a id="sym-1754469"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2277 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::insert(size_type index,const_pointer s)
```

AST · строки 2277–2282

```
2281 Возвращает insert(index, s, traits_type::length(s))
```

<a id="sym-1754470"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2308 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::insert(size_type index,const_pointer s,size_type count)
```

AST · строки 2308–2318

```
2313 Если (index > size())
2314   Вызывает detail::throw_exception<std::out_of_range>( "index > size()")
2316 Вызывает insert(data() + index, s, s + count)
2317 Возвращает *this
```

<a id="sym-1754471"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2350 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::insert(size_type index,const basic_static_string<M,CharT,Traits> & str)
```

AST · строки 2350–2355

```
2354 Возвращает insert_unchecked(index, str.data(), str.size())
```

<a id="sym-1754472"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2360 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::insert(size_type index,const basic_static_string & str)
```

AST · строки 2360–2365

```
2364 Возвращает insert(index, str.data(), str.size())
```

<a id="sym-1754473"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2402 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::insert(size_type index,const basic_static_string<M,CharT,Traits> & str,size_type index_str,size_type count=npos)
```

AST · строки 2402–2409

```
2408 Возвращает insert_unchecked(index, str.data() + index_str, str.capped_length(index_str, count))
```

<a id="sym-1754474"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2414 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::insert(size_type index,const basic_static_string & str,size_type index_str,size_type count=npos)
```

AST · строки 2414–2421

```
2420 Возвращает insert(index, str.data() + index_str, str.capped_length(index_str, count))
```

<a id="sym-1754475"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2450 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR iterator boost::static_strings::basic_static_string::insert(const_iterator pos,value_type ch)
```

Возвращает результат insert с аргументами pos, 1, ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2450–2455

```
2454 Возвращает insert(pos, 1, ch)
```

<a id="sym-1754476"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2484 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR iterator boost::static_strings::basic_static_string::insert(const_iterator pos,size_type count,value_type ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1754477"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2535 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR iterator boost::static_strings::basic_static_string::insert(const_iterator pos,InputIterator first,InputIterator last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1754478"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2547 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR typename std::enable_if<detail::is_forward_iterator<ForwardIterator>::value,iterator>::type boost::static_strings::basic_static_string::insert(const_iterator pos,ForwardIterator first,ForwardIterator last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1754479"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2579 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR iterator boost::static_strings::basic_static_string::insert(const_iterator pos,std::initializer_list<value_type> ilist)
```

AST · строки 2579–2584

```
2583 Возвращает insert_unchecked(pos, ilist.begin(), ilist.size())
```

<a id="sym-1754480"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2626 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::insert(size_type index,const T & t)
```

AST · строки 2626–2632

```
2630 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
2631 Возвращает insert(index, sv.data(), sv.size())
```

<a id="sym-1754481"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2674 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::insert(size_type index,const T & t,size_type index_str,size_type count=npos)
```

AST · строки 2674–2684

```
2680 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv(t);
2681 Если ( index_str > sv.size() )
2682   Вызывает detail::throw_exception<std::out_of_range>("index_str > t.size()")
2683 Возвращает insert(index, sv.data() + index_str, (std::min)(sv.size() - index_str, count))
```

<a id="sym-1754482"></a>

## boost::static_strings::basic_static_string::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2711 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::erase(size_type index=0,size_type count=npos)
```

AST · строки 2711–2717

```
2715 Вызывает erase(data() + index, data() + index + capped_length(index, count))
2716 Возвращает *this
```

<a id="sym-1754483"></a>

## boost::static_strings::basic_static_string::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2742 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR iterator boost::static_strings::basic_static_string::erase(const_iterator pos)
```

AST · строки 2742–2746

```
2744 Вызывает BOOST_STATIC_STRING_ASSERT(!empty())
2745 Возвращает erase(pos, pos + 1)
```

<a id="sym-1754484"></a>

## boost::static_strings::basic_static_string::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2773 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR iterator boost::static_strings::basic_static_string::erase(const_iterator first,const_iterator last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1754485"></a>

## boost::static_strings::basic_static_string::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2791 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::basic_static_string::push_back(value_type ch)
```

[Разбор связанной реализации](symbols-1755.md#sym-1754648)

<a id="sym-1754486"></a>

## boost::static_strings::basic_static_string::pop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2803 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::basic_static_string::pop_back()
```

AST · строки 2803–2808

```
2805 Вызывает BOOST_STATIC_STRING_ASSERT(!empty())
2806 Вызывает this->set_size(size() - 1)
2807 Вызывает term()
```

<a id="sym-1754487"></a>

## boost::static_strings::basic_static_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2828 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::append(size_type count,value_type ch)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3117](symbols-1755.md#sym-1754496) · [строка 3160](symbols-1755.md#sym-1754498) · [строка 3183](symbols-1755.md#sym-1754499) · [строка 3220](symbols-1755.md#sym-1754500)

<a id="sym-1754488"></a>

## boost::static_strings::basic_static_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2851 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::append(const basic_static_string<M,CharT,Traits> & s)
```

AST · строки 2851–2855

```
2854 Возвращает append(s.data(), s.size())
```

<a id="sym-1754489"></a>

## boost::static_strings::basic_static_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2883 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::append(const basic_static_string<M,CharT,Traits> & s,size_type pos,size_type count=npos)
```

AST · строки 2883–2889

```
2888 Возвращает append(s.data() + pos, s.capped_length(pos, count))
```

<a id="sym-1754490"></a>

## boost::static_strings::basic_static_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2912 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::append(const_pointer s,size_type count)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3117](symbols-1755.md#sym-1754496) · [строка 3160](symbols-1755.md#sym-1754498) · [строка 3183](symbols-1755.md#sym-1754499) · [строка 3220](symbols-1755.md#sym-1754500)

<a id="sym-1754491"></a>

## boost::static_strings::basic_static_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2934 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::append(const_pointer s)
```

AST · строки 2934–2937

```
2936 Возвращает append(s, traits_type::length(s))
```

<a id="sym-1754492"></a>

## boost::static_strings::basic_static_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 2978 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::append(InputIterator first,InputIterator last)
```

AST · строки 2978–2984

```
2982 Вызывает this->set_size(size() + read_back(true, first, last))
2983 Возвращает term()
```

<a id="sym-1754493"></a>

## boost::static_strings::basic_static_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3003 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::append(std::initializer_list<value_type> ilist)
```

AST · строки 3003–3007

```
3006 Возвращает append(ilist.begin(), ilist.size())
```

<a id="sym-1754494"></a>

## boost::static_strings::basic_static_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3041 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::append(const T & t)
```

AST · строки 3041–3045

```
3043 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
3044 Возвращает append(sv.data(), sv.size())
```

<a id="sym-1754495"></a>

## boost::static_strings::basic_static_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3084 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::append(const T & t,size_type pos,size_type count=npos)
```

AST · строки 3084–3093

```
3089 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
3090 Если ( pos > sv.size() )
3091   Вызывает detail::throw_exception<std::out_of_range>("pos > t.size()")
3092 Возвращает append(sv.data() + pos, (std::min)(sv.size() - pos, count))
```

<a id="sym-1754496"></a>

## boost::static_strings::basic_static_string::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3114 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::operator +=(const basic_static_string<M,CharT,Traits> & s)
```

Возвращает результат append с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3114–3118

```
3117 Возвращает append(s)
```

<a id="sym-1754497"></a>

## boost::static_strings::basic_static_string::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3134 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::operator +=(value_type ch)
```

AST · строки 3134–3138

```
3136 Вызывает push_back(ch)
3137 Возвращает *this
```

<a id="sym-1754498"></a>

## boost::static_strings::basic_static_string::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3158 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::operator +=(const_pointer s)
```

Возвращает результат append с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3158–3161

```
3160 Возвращает append(s)
```

<a id="sym-1754499"></a>

## boost::static_strings::basic_static_string::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3180 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::operator +=(std::initializer_list<value_type> ilist)
```

Возвращает результат append с аргументами ilist. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3180–3184

```
3183 Возвращает append(ilist)
```

<a id="sym-1754500"></a>

## boost::static_strings::basic_static_string::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3218 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::operator +=(const T & t)
```

Возвращает результат append с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3218–3221

```
3220 Возвращает append(t)
```

<a id="sym-1754501"></a>

## boost::static_strings::basic_static_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3242 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR int boost::static_strings::basic_static_string::compare(const basic_static_string<M,CharT,Traits> & s) const
```

AST · строки 3242–3247

```
3245 Возвращает detail::lexicographical_compare<CharT, Traits>( data(), size(), s.data(), s.size())
```

<a id="sym-1754502"></a>

## boost::static_strings::basic_static_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3280 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR int boost::static_strings::basic_static_string::compare(size_type pos1,size_type count1,const basic_static_string<M,CharT,Traits> & s) const
```

AST · строки 3280–3287

```
3285 Возвращает detail::lexicographical_compare<CharT, Traits>( data() + pos1, capped_length(pos1, count1), s.data(), s.size())
```

<a id="sym-1754503"></a>

## boost::static_strings::basic_static_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3325 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR int boost::static_strings::basic_static_string::compare(size_type pos1,size_type count1,const basic_static_string<M,CharT,Traits> & s,size_type pos2,size_type count2=npos) const
```

AST · строки 3325–3335

```
3332 Возвращает detail::lexicographical_compare<CharT, Traits>( data() + pos1, capped_length(pos1, count1), s.data() + pos2, s.capped_length(pos2, count2))
```

<a id="sym-1754504"></a>

## boost::static_strings::basic_static_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3355 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR int boost::static_strings::basic_static_string::compare(const_pointer s) const
```

AST · строки 3355–3359

```
3357 Возвращает detail::lexicographical_compare<CharT, Traits>( data(), size(), s, traits_type::length(s))
```

<a id="sym-1754505"></a>

## boost::static_strings::basic_static_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3390 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR int boost::static_strings::basic_static_string::compare(size_type pos1,size_type count1,const_pointer s) const
```

AST · строки 3390–3397

```
3395 Возвращает detail::lexicographical_compare<CharT, Traits>( data() + pos1, capped_length(pos1, count1), s, traits_type::length(s))
```

<a id="sym-1754506"></a>

## boost::static_strings::basic_static_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3429 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR int boost::static_strings::basic_static_string::compare(size_type pos1,size_type count1,const_pointer s,size_type count2) const
```

AST · строки 3429–3437

```
3435 Возвращает detail::lexicographical_compare<CharT, Traits>( data() + pos1, capped_length(pos1, count1), s, count2)
```

<a id="sym-1754507"></a>

## boost::static_strings::basic_static_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3476 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR int boost::static_strings::basic_static_string::compare(const T & t) const
```

AST · строки 3476–3481

```
3478 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
3479 Возвращает detail::lexicographical_compare<CharT, Traits>( data(), size(), sv.data(), sv.size())
```

<a id="sym-1754508"></a>

## boost::static_strings::basic_static_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3525 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR int boost::static_strings::basic_static_string::compare(size_type pos1,size_type count1,const T & t) const
```

AST · строки 3525–3533

```
3530 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
3531 Возвращает detail::lexicographical_compare<CharT, Traits>( data() + pos1, capped_length(pos1, count1), sv.data(), sv.size())
```

<a id="sym-1754509"></a>

## boost::static_strings::basic_static_string::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3581 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR int boost::static_strings::basic_static_string::compare(size_type pos1,size_type count1,const T & t,size_type pos2,size_type count2=npos) const
```

AST · строки 3581–3594

```
3588 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
3589 Если ( pos2 > sv.size())
3590   Вызывает detail::throw_exception<std::out_of_range>("pos2 > sv.size()")
3591 Возвращает compare( pos1, count1, sv.data() + pos2, (std::min)(sv.size() - pos2, count2))
```

<a id="sym-1754510"></a>

## boost::static_strings::basic_static_string::substr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3618 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string boost::static_strings::basic_static_string::substr(size_type pos=0,size_type count=npos) const
```

AST · строки 3618–3624

```
3622 Возвращает basic_static_string( data() + pos, capped_length(pos, count))
```

<a id="sym-1754511"></a>

## boost::static_strings::basic_static_string::subview

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3647 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR string_view_type boost::static_strings::basic_static_string::subview(size_type pos=0,size_type count=npos) const
```

AST · строки 3647–3653

```
3651 Возвращает string_view_type( data() + pos, capped_length(pos, count))
```

<a id="sym-1754512"></a>

## boost::static_strings::basic_static_string::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3674 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::copy(pointer dest,size_type count,size_type pos=0) const
```

AST · строки 3674–3682

```
3679 Объявляет — const auto num_copied = capped_length(pos, count);
3680 Вызывает traits_type::copy(dest, data() + pos, num_copied)
3681 Возвращает num_copied
```

<a id="sym-1754513"></a>

## boost::static_strings::basic_static_string::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3696 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::basic_static_string::resize(size_type n)
```

AST · строки 3696–3699

```
3698 Вызывает resize(n, value_type())
```

<a id="sym-1754514"></a>

## boost::static_strings::basic_static_string::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3715 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::basic_static_string::resize(size_type n,value_type c)
```

[Разбор связанной реализации](symbols-1755.md#sym-1754651)

<a id="sym-1754515"></a>

## boost::static_strings::basic_static_string::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3737 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::basic_static_string::swap(basic_static_string & s)
```

[Разбор связанной реализации](symbols-1755.md#sym-1754652)

<a id="sym-1754516"></a>

## boost::static_strings::basic_static_string::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3762 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::basic_static_string::swap(basic_static_string<M,CharT,Traits> & s)
```

[Разбор связанной реализации](symbols-1755.md#sym-1754653)

<a id="sym-1754517"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3795 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(size_type pos1,size_type n1,const basic_static_string<M,CharT,Traits> & str)
```

AST · строки 3795–3801

```
3800 Возвращает replace_unchecked(pos1, n1, str.data(), str.size())
```

<a id="sym-1754518"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3806 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(size_type pos1,size_type n1,const basic_static_string & str)
```

AST · строки 3806–3812

```
3811 Возвращает replace(pos1, n1, str.data(), str.size())
```

<a id="sym-1754519"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3848 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(size_type pos1,size_type n1,const basic_static_string<M,CharT,Traits> & str,size_type pos2,size_type n2=npos)
```

AST · строки 3848–3856

```
3855 Возвращает replace_unchecked(pos1, n1, str.data() + pos2, str.capped_length(pos2, n2))
```

<a id="sym-1754520"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3861 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(size_type pos1,size_type n1,const basic_static_string & str,size_type pos2,size_type n2=npos)
```

AST · строки 3861–3869

```
3868 Возвращает replace(pos1, n1, str.data() + pos2, str.capped_length(pos2, n2))
```

<a id="sym-1754521"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3910 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(size_type pos1,size_type n1,const T & t)
```

AST · строки 3910–3917

```
3915 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
3916 Возвращает replace(pos1, n1, sv.data(), sv.size())
```

<a id="sym-1754522"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 3961 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(size_type pos1,size_type n1,const T & t,size_type pos2,size_type n2=npos)
```

AST · строки 3961–3974

```
3968 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
3969 Если ( pos2 > sv.size())
3970   Вызывает detail::throw_exception<std::out_of_range>("pos2 > t.size()")
3971 Возвращает replace( pos1, n1, sv.data() + pos2, (std::min)(sv.size() - pos2, n2))
```

<a id="sym-1754523"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4001 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(size_type pos,size_type n1,const_pointer s,size_type n2)
```

AST · строки 4001–4008

```
4007 Возвращает replace(data() + pos, data() + pos + capped_length(pos, n1), s, n2)
```

<a id="sym-1754524"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4035 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(size_type pos,size_type n1,const_pointer s)
```

AST · строки 4035–4041

```
4040 Возвращает replace(pos, n1, s, traits_type::length(s))
```

<a id="sym-1754525"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4068 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(size_type pos,size_type n1,size_type n2,value_type c)
```

AST · строки 4068–4075

```
4074 Возвращает replace(data() + pos, data() + pos + capped_length(pos, n1), n2, c)
```

<a id="sym-1754526"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4112 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(const_iterator i1,const_iterator i2,const basic_static_string<M,CharT,Traits> & str)
```

AST · строки 4112–4118

```
4117 Возвращает replace_unchecked(i1, i2, str.data(), str.size())
```

<a id="sym-1754527"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4123 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(const_iterator i1,const_iterator i2,const basic_static_string & str)
```

AST · строки 4123–4129

```
4128 Возвращает replace(i1, i2, str.data(), str.size())
```

<a id="sym-1754528"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4174 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(const_iterator i1,const_iterator i2,const T & t)
```

AST · строки 4174–4181

```
4179 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
4180 Возвращает replace(i1, i2, sv.data(), sv.data() + sv.size())
```

<a id="sym-1754529"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4212 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(const_iterator i1,const_iterator i2,const_pointer s,size_type n)
```

Возвращает результат replace с аргументами i1, i2, s, s + n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4212–4219

```
4218 Возвращает replace(i1, i2, s, s + n)
```

<a id="sym-1754530"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4249 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(const_iterator i1,const_iterator i2,const_pointer s)
```

AST · строки 4249–4255

```
4254 Возвращает replace(i1, i2, s, traits_type::length(s))
```

<a id="sym-1754531"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4286 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(const_iterator i1,const_iterator i2,size_type n,value_type c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1754532"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4341 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(const_iterator i1,const_iterator i2,InputIterator j1,InputIterator j2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1754533"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4354 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR typename std::enable_if<detail::is_forward_iterator<ForwardIterator>::value,basic_static_string<N,CharT,Traits> &>::type boost::static_strings::basic_static_string::replace(const_iterator i1,const_iterator i2,ForwardIterator j1,ForwardIterator j2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1754534"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4389 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace(const_iterator i1,const_iterator i2,std::initializer_list<value_type> il)
```

AST · строки 4389–4395

```
4394 Возвращает replace_unchecked(i1, i2, il.begin(), il.size())
```

<a id="sym-1754535"></a>

## boost::static_strings::basic_static_string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4438 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find(const T & t,size_type pos=0) const
```

Границы Ctags · строки 4438–4449

```
4447 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
4448 Возвращает find(sv.data(), pos, sv.size())
```

<a id="sym-1754536"></a>

## boost::static_strings::basic_static_string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4472 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find(const basic_static_string<M,CharT,Traits> & str,size_type pos=0) const
```

AST · строки 4472–4477

```
4476 Возвращает find(str.data(), pos, str.size())
```

<a id="sym-1754537"></a>

## boost::static_strings::basic_static_string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4501 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find(const_pointer s,size_type pos,size_type n) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1754538"></a>

## boost::static_strings::basic_static_string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4529 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find(const_pointer s,size_type pos=0) const
```

AST · строки 4529–4534

```
4533 Возвращает find(s, pos, traits_type::length(s))
```

<a id="sym-1754539"></a>

## boost::static_strings::basic_static_string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4554 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find(value_type c,size_type pos=0) const
```

Возвращает результат find с аргументами &c, pos, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4554–4559

```
4558 Возвращает find(&c, pos, 1)
```

<a id="sym-1754540"></a>

## boost::static_strings::basic_static_string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4596 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::rfind(const T & t,size_type pos=npos) const
```

Границы Ctags · строки 4596–4607

```
4605 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
4606 Возвращает rfind(sv.data(), pos, sv.size())
```

<a id="sym-1754541"></a>

## boost::static_strings::basic_static_string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4630 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::rfind(const basic_static_string<M,CharT,Traits> & str,size_type pos=npos) const
```

AST · строки 4630–4635

```
4634 Возвращает rfind(str.data(), pos, str.size())
```

<a id="sym-1754542"></a>

## boost::static_strings::basic_static_string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4658 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::rfind(const_pointer s,size_type pos,size_type n) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1754543"></a>

## boost::static_strings::basic_static_string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4684 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::rfind(const_pointer s,size_type pos=npos) const
```

AST · строки 4684–4689

```
4688 Возвращает rfind(s, pos, traits_type::length(s))
```

<a id="sym-1754544"></a>

## boost::static_strings::basic_static_string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4709 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::rfind(value_type c,size_type pos=npos) const
```

Возвращает результат rfind с аргументами &c, pos, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4709–4714

```
4713 Возвращает rfind(&c, pos, 1)
```

<a id="sym-1754545"></a>

## boost::static_strings::basic_static_string::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4749 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_first_of(const T & t,size_type pos=0) const
```

Границы Ctags · строки 4749–4760

```
4758 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
4759 Возвращает find_first_of(sv.data(), pos, sv.size())
```

<a id="sym-1754546"></a>

## boost::static_strings::basic_static_string::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4781 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_first_of(const basic_static_string<M,CharT,Traits> & str,size_type pos=0) const
```

AST · строки 4781–4786

```
4785 Возвращает find_first_of(str.data(), pos, str.size())
```

<a id="sym-1754547"></a>

## boost::static_strings::basic_static_string::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4807 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_first_of(const_pointer s,size_type pos,size_type n) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1754548"></a>

## boost::static_strings::basic_static_string::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4832 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_first_of(const_pointer s,size_type pos=0) const
```

AST · строки 4832–4837

```
4836 Возвращает find_first_of(s, pos, traits_type::length(s))
```

<a id="sym-1754549"></a>

## boost::static_strings::basic_static_string::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4857 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_first_of(value_type c,size_type pos=0) const
```

Возвращает результат find_first_of с аргументами &c, pos, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4857–4862

```
4861 Возвращает find_first_of(&c, pos, 1)
```

<a id="sym-1754550"></a>

## boost::static_strings::basic_static_string::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4897 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_last_of(const T & t,size_type pos=npos) const
```

Границы Ctags · строки 4897–4908

```
4906 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
4907 Возвращает find_last_of(sv.data(), pos, sv.size())
```

<a id="sym-1754551"></a>

## boost::static_strings::basic_static_string::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4929 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_last_of(const basic_static_string<M,CharT,Traits> & str,size_type pos=npos) const
```

AST · строки 4929–4934

```
4933 Возвращает find_last_of(str.data(), pos, str.size())
```

<a id="sym-1754552"></a>

## boost::static_strings::basic_static_string::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4955 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_last_of(const_pointer s,size_type pos,size_type n) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1754553"></a>

## boost::static_strings::basic_static_string::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 4980 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_last_of(const_pointer s,size_type pos=npos) const
```

AST · строки 4980–4985

```
4984 Возвращает find_last_of(s, pos, traits_type::length(s))
```

<a id="sym-1754554"></a>

## boost::static_strings::basic_static_string::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5005 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_last_of(value_type c,size_type pos=npos) const
```

Возвращает результат find_last_of с аргументами &c, pos, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5005–5010

```
5009 Возвращает find_last_of(&c, pos, 1)
```

<a id="sym-1754555"></a>

## boost::static_strings::basic_static_string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5044 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_first_not_of(const T & t,size_type pos=0) const
```

Границы Ctags · строки 5044–5055

```
5053 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
5054 Возвращает find_first_not_of(sv.data(), pos, sv.size())
```

<a id="sym-1754556"></a>

## boost::static_strings::basic_static_string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5076 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_first_not_of(const basic_static_string<M,CharT,Traits> & str,size_type pos=0) const
```

AST · строки 5076–5081

```
5080 Возвращает find_first_not_of(str.data(), pos, str.size())
```

<a id="sym-1754557"></a>

## boost::static_strings::basic_static_string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5102 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_first_not_of(const_pointer s,size_type pos,size_type n) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1754558"></a>

## boost::static_strings::basic_static_string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5126 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_first_not_of(const_pointer s,size_type pos=0) const
```

AST · строки 5126–5131

```
5130 Возвращает find_first_not_of(s, pos, traits_type::length(s))
```

<a id="sym-1754559"></a>

## boost::static_strings::basic_static_string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5151 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_first_not_of(value_type c,size_type pos=0) const
```

Возвращает результат find_first_not_of с аргументами &c, pos, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5151–5156

```
5155 Возвращает find_first_not_of(&c, pos, 1)
```

<a id="sym-1754560"></a>

## boost::static_strings::basic_static_string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5190 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_last_not_of(const T & t,size_type pos=npos) const
```

Границы Ctags · строки 5190–5201

```
5199 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
5200 Возвращает find_last_not_of(sv.data(), pos, sv.size())
```

<a id="sym-1754561"></a>

## boost::static_strings::basic_static_string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5222 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_last_not_of(const basic_static_string<M,CharT,Traits> & str,size_type pos=npos) const
```

AST · строки 5222–5227

```
5226 Возвращает find_last_not_of(str.data(), pos, str.size())
```

<a id="sym-1754562"></a>

## boost::static_strings::basic_static_string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5248 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_last_not_of(const_pointer s,size_type pos,size_type n) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1754563"></a>

## boost::static_strings::basic_static_string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5273 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_last_not_of(const_pointer s,size_type pos=npos) const
```

AST · строки 5273–5278

```
5277 Возвращает find_last_not_of(s, pos, traits_type::length(s))
```

<a id="sym-1754564"></a>

## boost::static_strings::basic_static_string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5298 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::find_last_not_of(value_type c,size_type pos=npos) const
```

Возвращает результат find_last_not_of с аргументами &c, pos, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5298–5303

```
5302 Возвращает find_last_not_of(&c, pos, 1)
```

<a id="sym-1754565"></a>

## boost::static_strings::basic_static_string::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5322 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::basic_static_string::starts_with(T const & t) const
```

AST · строки 5322–5328

```
5325 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
5326 Объявляет — const size_type len = sv.size();
5327 Возвращает size() >= len && !traits_type::compare(data(), sv.data(), len)
```

<a id="sym-1754566"></a>

## boost::static_strings::basic_static_string::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5342 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::basic_static_string::starts_with(value_type c) const
```

AST · строки 5342–5346

```
5345 Возвращает !empty() && traits_type::eq(front(), c)
```

<a id="sym-1754567"></a>

## boost::static_strings::basic_static_string::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5362 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::basic_static_string::starts_with(const_pointer s) const
```

AST · строки 5362–5367

```
5365 Объявляет — const size_type len = traits_type::length(s);
5366 Возвращает size() >= len && !traits_type::compare(data(), s, len)
```

<a id="sym-1754568"></a>

## boost::static_strings::basic_static_string::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5386 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::basic_static_string::ends_with(T const & t) const
```

AST · строки 5386–5392

```
5389 Объявляет — detail::common_string_view_type<T, CharT, Traits> sv = t;
5390 Объявляет — const size_type len = sv.size();
5391 Возвращает size() >= len && !traits_type::compare(data() + (size() - len), sv.data(), len)
```

<a id="sym-1754569"></a>

## boost::static_strings::basic_static_string::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5406 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::basic_static_string::ends_with(value_type c) const
```

AST · строки 5406–5410

```
5409 Возвращает !empty() && traits_type::eq(back(), c)
```

<a id="sym-1754570"></a>

## boost::static_strings::basic_static_string::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5426 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::basic_static_string::ends_with(const_pointer s) const
```

AST · строки 5426–5431

```
5429 Объявляет — const size_type len = traits_type::length(s);
5430 Возвращает size() >= len && !traits_type::compare(data() + (size() - len), s, len)
```

<a id="sym-1754571"></a>

## boost::static_strings::basic_static_string::term

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5436 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::term()
```

AST · строки 5436–5440

```
5438 Вызывает this->term_impl()
5439 Возвращает *this
```

<a id="sym-1754572"></a>

## boost::static_strings::basic_static_string::assign_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5444 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::assign_char(value_type ch,std::true_type)
```

AST · строки 5444–5449

```
5446 Вызывает this->set_size(1)
5447 Вызывает traits_type::assign(data()[0], ch)
5448 Возвращает term()
```

<a id="sym-1754573"></a>

## boost::static_strings::basic_static_string::assign_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5453 · function

```
BOOST_STATIC_STRING_NORETURN basic_static_string & boost::static_strings::basic_static_string::assign_char(value_type,std::false_type)
```

AST · строки 5453–5460

```
5455 Вызывает detail::throw_exception<std::length_error>("max_size() == 0")
5457 Ветка препроцессора — #ifdef BOOST_STATIC_STRING_NO_NORETURN
5458   Возвращает *this
```

<a id="sym-1754574"></a>

## boost::static_strings::basic_static_string::read_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5466 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::read_back(bool overwrite_null,InputIterator first,InputIterator last)
```

Реализация для этой записи пока не установлена.

<a id="sym-1754575"></a>

## boost::static_strings::basic_static_string::replace_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5473 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace_unchecked(size_type pos,size_type n1,const_pointer s,size_type n2)
```

AST · строки 5473–5483

```
5479 Если (pos > size())
5480   Вызывает detail::throw_exception<std::out_of_range>( "pos > size()")
5482 Возвращает replace_unchecked(data() + pos, data() + pos + capped_length(pos, n1), s, n2)
```

<a id="sym-1754576"></a>

## boost::static_strings::basic_static_string::replace_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5487 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::replace_unchecked(const_iterator i1,const_iterator i2,const_pointer s,size_type n2)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 3800](symbols-1755.md#sym-1754517) · [строка 3855](symbols-1755.md#sym-1754519) · [строка 4117](symbols-1755.md#sym-1754526) · [строка 4394](symbols-1755.md#sym-1754534)

<a id="sym-1754577"></a>

## boost::static_strings::basic_static_string::insert_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5495 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::insert_unchecked(size_type index,const_pointer s,size_type count)
```

AST · строки 5495–5505

```
5500 Если (index > size())
5501   Вызывает detail::throw_exception<std::out_of_range>( "index > size()")
5503 Вызывает insert_unchecked(data() + index, s, count)
5504 Возвращает *this
```

<a id="sym-1754578"></a>

## boost::static_strings::basic_static_string::insert_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5509 · prototype

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR iterator boost::static_strings::basic_static_string::insert_unchecked(const_iterator pos,const_pointer s,size_type count)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2354](symbols-1755.md#sym-1754471) · [строка 2408](symbols-1755.md#sym-1754473) · [строка 2583](symbols-1755.md#sym-1754479)

<a id="sym-1754579"></a>

## boost::static_strings::basic_static_string::assign_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5516 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string & boost::static_strings::basic_static_string::assign_unchecked(const_pointer s,size_type count)
```

AST · строки 5516–5523

```
5520 Вызывает this->set_size(count)
5521 Вызывает traits_type::copy(data(), s, size() + 1)
5522 Возвращает *this
```

<a id="sym-1754580"></a>

## boost::static_strings::basic_static_string::capped_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5527 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR size_type boost::static_strings::basic_static_string::capped_length(size_type index,size_type length) const
```

AST · строки 5527–5535

```
5531 Если (index > size())
5532   Вызывает detail::throw_exception<std::out_of_range>( "index > size()")
5534 Возвращает (std::min)(size() - index, length)
```

<a id="sym-1754581"></a>

## boost::static_strings::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5550 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator ==(const basic_static_string<N,CharT,Traits> & lhs,const basic_static_string<M,CharT,Traits> & rhs)
```

AST · строки 5550–5555

```
5554 Возвращает lhs.compare(rhs) == 0
```

<a id="sym-1754582"></a>

## boost::static_strings::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5563 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator !=(const basic_static_string<N,CharT,Traits> & lhs,const basic_static_string<M,CharT,Traits> & rhs)
```

AST · строки 5563–5568

```
5567 Возвращает lhs.compare(rhs) != 0
```

<a id="sym-1754583"></a>

## boost::static_strings::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5576 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator <(const basic_static_string<N,CharT,Traits> & lhs,const basic_static_string<M,CharT,Traits> & rhs)
```

AST · строки 5576–5581

```
5580 Возвращает lhs.compare(rhs) < 0
```

<a id="sym-1754584"></a>

## boost::static_strings::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5589 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator <=(const basic_static_string<N,CharT,Traits> & lhs,const basic_static_string<M,CharT,Traits> & rhs)
```

AST · строки 5589–5594

```
5593 Возвращает lhs.compare(rhs) <= 0
```

<a id="sym-1754585"></a>

## boost::static_strings::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5602 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator >(const basic_static_string<N,CharT,Traits> & lhs,const basic_static_string<M,CharT,Traits> & rhs)
```

AST · строки 5602–5607

```
5606 Возвращает lhs.compare(rhs) > 0
```

<a id="sym-1754586"></a>

## boost::static_strings::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5615 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator >=(const basic_static_string<N,CharT,Traits> & lhs,const basic_static_string<M,CharT,Traits> & rhs)
```

AST · строки 5615–5620

```
5619 Возвращает lhs.compare(rhs) >= 0
```

<a id="sym-1754587"></a>

## boost::static_strings::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5626 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator ==(const CharT * lhs,const basic_static_string<N,CharT,Traits> & rhs)
```

AST · строки 5626–5633

```
5630 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs, Traits::length(lhs), rhs.data(), rhs.size()) == 0
```

<a id="sym-1754588"></a>

## boost::static_strings::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5639 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator ==(const basic_static_string<N,CharT,Traits> & lhs,const CharT * rhs)
```

AST · строки 5639–5646

```
5643 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs.data(), lhs.size(), rhs, Traits::length(rhs)) == 0
```

<a id="sym-1754589"></a>

## boost::static_strings::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5656 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator ==(const T & lhs,const basic_static_string<N,CharT,Traits> & rhs)
```

AST · строки 5656–5664

```
5660 Объявляет — detail::common_string_view_type<T, CharT, Traits> lhsv = lhs;
5661 Возвращает detail::lexicographical_compare<CharT, Traits>( lhsv.data(), lhsv.size(), rhs.data(), rhs.size()) == 0
```

<a id="sym-1754590"></a>

## boost::static_strings::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5674 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator ==(const basic_static_string<N,CharT,Traits> & lhs,const T & rhs)
```

AST · строки 5674–5682

```
5678 Объявляет — detail::common_string_view_type<T, CharT, Traits> rhsv = rhs;
5679 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs.data(), lhs.size(), rhsv.data(), rhsv.size()) == 0
```

<a id="sym-1754591"></a>

## boost::static_strings::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5688 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator !=(const CharT * lhs,const basic_static_string<N,CharT,Traits> & rhs)
```

AST · строки 5688–5695

```
5692 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs, Traits::length(lhs), rhs.data(), rhs.size()) != 0
```

<a id="sym-1754592"></a>

## boost::static_strings::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5701 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator !=(const basic_static_string<N,CharT,Traits> & lhs,const CharT * rhs)
```

AST · строки 5701–5708

```
5705 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs.data(), lhs.size(), rhs, Traits::length(rhs)) != 0
```

<a id="sym-1754593"></a>

## boost::static_strings::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5718 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator !=(const T & lhs,const basic_static_string<N,CharT,Traits> & rhs)
```

AST · строки 5718–5726

```
5722 Объявляет — detail::common_string_view_type<T, CharT, Traits> lhsv = lhs;
5723 Возвращает detail::lexicographical_compare<CharT, Traits>( lhsv.data(), lhsv.size(), rhs.data(), rhs.size()) != 0
```

<a id="sym-1754594"></a>

## boost::static_strings::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5736 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator !=(const basic_static_string<N,CharT,Traits> & lhs,const T & rhs)
```

AST · строки 5736–5744

```
5740 Объявляет — detail::common_string_view_type<T, CharT, Traits> rhsv = rhs;
5741 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs.data(), lhs.size(), rhsv.data(), rhsv.size()) != 0
```

<a id="sym-1754595"></a>

## boost::static_strings::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5750 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator <(const CharT * lhs,const basic_static_string<N,CharT,Traits> & rhs)
```

AST · строки 5750–5757

```
5754 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs, Traits::length(lhs), rhs.data(), rhs.size()) < 0
```

<a id="sym-1754596"></a>

## boost::static_strings::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5763 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator <(const basic_static_string<N,CharT,Traits> & lhs,const CharT * rhs)
```

AST · строки 5763–5770

```
5767 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs.data(), lhs.size(), rhs, Traits::length(rhs)) < 0
```

<a id="sym-1754597"></a>

## boost::static_strings::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5780 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator <(const T & lhs,const basic_static_string<N,CharT,Traits> & rhs)
```

AST · строки 5780–5788

```
5784 Объявляет — detail::common_string_view_type<T, CharT, Traits> lhsv = lhs;
5785 Возвращает detail::lexicographical_compare<CharT, Traits>( lhsv.data(), lhsv.size(), rhs.data(), rhs.size()) < 0
```

<a id="sym-1754598"></a>

## boost::static_strings::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5798 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator <(const basic_static_string<N,CharT,Traits> & lhs,const T & rhs)
```

AST · строки 5798–5806

```
5802 Объявляет — detail::common_string_view_type<T, CharT, Traits> rhsv = rhs;
5803 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs.data(), lhs.size(), rhsv.data(), rhsv.size()) < 0
```

<a id="sym-1754599"></a>

## boost::static_strings::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5812 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator <=(const CharT * lhs,const basic_static_string<N,CharT,Traits> & rhs)
```

AST · строки 5812–5819

```
5816 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs, Traits::length(lhs), rhs.data(), rhs.size()) <= 0
```

<a id="sym-1754600"></a>

## boost::static_strings::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5825 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator <=(const basic_static_string<N,CharT,Traits> & lhs,const CharT * rhs)
```

AST · строки 5825–5832

```
5829 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs.data(), lhs.size(), rhs, Traits::length(rhs)) <= 0
```

<a id="sym-1754601"></a>

## boost::static_strings::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5842 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator <=(const T & lhs,const basic_static_string<N,CharT,Traits> & rhs)
```

AST · строки 5842–5850

```
5846 Объявляет — detail::common_string_view_type<T, CharT, Traits> lhsv = lhs;
5847 Возвращает detail::lexicographical_compare<CharT, Traits>( lhsv.data(), lhsv.size(), rhs.data(), rhs.size()) <= 0
```

<a id="sym-1754602"></a>

## boost::static_strings::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5860 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator <=(const basic_static_string<N,CharT,Traits> & lhs,const T & rhs)
```

AST · строки 5860–5868

```
5864 Объявляет — detail::common_string_view_type<T, CharT, Traits> rhsv = rhs;
5865 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs.data(), lhs.size(), rhsv.data(), rhsv.size()) <= 0
```

<a id="sym-1754603"></a>

## boost::static_strings::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5874 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator >(const CharT * lhs,const basic_static_string<N,CharT,Traits> & rhs)
```

AST · строки 5874–5881

```
5878 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs, Traits::length(lhs), rhs.data(), rhs.size()) > 0
```

<a id="sym-1754604"></a>

## boost::static_strings::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5887 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator >(const basic_static_string<N,CharT,Traits> & lhs,const CharT * rhs)
```

AST · строки 5887–5894

```
5891 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs.data(), lhs.size(), rhs, Traits::length(rhs)) > 0
```

<a id="sym-1754605"></a>

## boost::static_strings::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5904 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator >(const T & lhs,const basic_static_string<N,CharT,Traits> & rhs)
```

AST · строки 5904–5912

```
5908 Объявляет — detail::common_string_view_type<T, CharT, Traits> lhsv = lhs;
5909 Возвращает detail::lexicographical_compare<CharT, Traits>( lhsv.data(), lhsv.size(), rhs.data(), rhs.size()) > 0
```

<a id="sym-1754606"></a>

## boost::static_strings::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5922 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator >(const basic_static_string<N,CharT,Traits> & lhs,const T & rhs)
```

AST · строки 5922–5930

```
5926 Объявляет — detail::common_string_view_type<T, CharT, Traits> rhsv = rhs;
5927 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs.data(), lhs.size(), rhsv.data(), rhsv.size()) > 0
```

<a id="sym-1754607"></a>

## boost::static_strings::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5937 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator >=(const CharT * lhs,const basic_static_string<N,CharT,Traits> & rhs)
```

AST · строки 5937–5944

```
5941 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs, Traits::length(lhs), rhs.data(), rhs.size()) >= 0
```

<a id="sym-1754608"></a>

## boost::static_strings::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5950 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator >=(const basic_static_string<N,CharT,Traits> & lhs,const CharT * rhs)
```

AST · строки 5950–5957

```
5954 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs.data(), lhs.size(), rhs, Traits::length(rhs)) >= 0
```

<a id="sym-1754609"></a>

## boost::static_strings::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5967 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator >=(const T & lhs,const basic_static_string<N,CharT,Traits> & rhs)
```

AST · строки 5967–5975

```
5971 Объявляет — detail::common_string_view_type<T, CharT, Traits> lhsv = lhs;
5972 Возвращает detail::lexicographical_compare<CharT, Traits>( lhsv.data(), lhsv.size(), rhs.data(), rhs.size()) >= 0
```

<a id="sym-1754610"></a>

## boost::static_strings::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 5985 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR bool boost::static_strings::operator >=(const basic_static_string<N,CharT,Traits> & lhs,const T & rhs)
```

AST · строки 5985–5993

```
5989 Объявляет — detail::common_string_view_type<T, CharT, Traits> rhsv = rhs;
5990 Возвращает detail::lexicographical_compare<CharT, Traits>( lhs.data(), lhs.size(), rhsv.data(), rhsv.size()) >= 0
```

<a id="sym-1754611"></a>

## boost::static_strings::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6001 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string<N+M,CharT,Traits> boost::static_strings::operator +(const basic_static_string<N,CharT,Traits> & lhs,const basic_static_string<M,CharT,Traits> & rhs)
```

AST · строки 6001–6006

```
6005 Возвращает basic_static_string<N + M, CharT, Traits>(lhs) += rhs
```

<a id="sym-1754612"></a>

## boost::static_strings::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6012 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string<N+1,CharT,Traits> boost::static_strings::operator +(const basic_static_string<N,CharT,Traits> & lhs,CharT rhs)
```

AST · строки 6012–6017

```
6016 Возвращает basic_static_string<N + 1, CharT, Traits>(lhs) += rhs
```

<a id="sym-1754613"></a>

## boost::static_strings::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6023 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string<N+1,CharT,Traits> boost::static_strings::operator +(CharT lhs,const basic_static_string<N,CharT,Traits> & rhs)
```

AST · строки 6023–6030

```
6028 Возвращает basic_static_string<N + 1, CharT, Traits>(rhs).insert( std::size_t(0), 1, lhs)
```

<a id="sym-1754614"></a>

## boost::static_strings::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6039 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string<N+M,CharT,Traits> boost::static_strings::operator +(const basic_static_string<N,CharT,Traits> & lhs,const CharT (& rhs)[M])
```

AST · строки 6039–6044

```
6043 Возвращает basic_static_string<N + M, CharT, Traits>(lhs).append(+rhs)
```

<a id="sym-1754615"></a>

## boost::static_strings::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6053 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR basic_static_string<N+M,CharT,Traits> boost::static_strings::operator +(const CharT (& lhs)[N],const basic_static_string<M,CharT,Traits> & rhs)
```

AST · строки 6053–6060

```
6058 Возвращает basic_static_string<N + M, CharT, Traits>(rhs).insert( std::size_t(0), +lhs)
```

<a id="sym-1754616"></a>

## boost::static_strings::erase_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6074 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR typename basic_static_string<N,CharT,Traits>::size_type boost::static_strings::erase_if(basic_static_string<N,CharT,Traits> & str,UnaryPredicate pred)
```

AST · строки 6074–6085

```
6078 Объявляет — auto first = str.begin();
6079 Цикл — for (auto it = first; it != str.end(); ++it)
6080   Если (!pred(*it))
6081     Записывает в *first++ значение std::move(*it)
6082 Объявляет — const auto count = str.end() - first;
6083 Вызывает str.erase(first, str.end())
6084 Возвращает count
```

<a id="sym-1754617"></a>

## boost::static_strings::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6097 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::swap(basic_static_string<N,CharT,Traits> & lhs,basic_static_string<N,CharT,Traits> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 6097–6102

```
6101 Вызывает lhs.swap(rhs)
```

<a id="sym-1754618"></a>

## boost::static_strings::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6110 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::swap(basic_static_string<N,CharT,Traits> & lhs,basic_static_string<M,CharT,Traits> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 6110–6115

```
6114 Вызывает lhs.swap(rhs)
```

<a id="sym-1754619"></a>

## boost::static_strings::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6126 · function

```
std::basic_ostream<CharT,Traits> & boost::static_strings::operator <<(std::basic_ostream<CharT,Traits> & os,const basic_static_string<N,CharT,Traits> & s)
```

AST · строки 6126–6137

```
6130 Ветка препроцессора — #ifdef BOOST_STATIC_STRING_HAS_ANY_STRING_VIEW
6131   Возвращает os << basic_string_view<CharT, Traits>(s.data(), s.size())
6132   Ветка препроцессора — #else
6133     Перебор — for (auto c: s)
6134       Операция — os << c
6135     Возвращает os
```

<a id="sym-1754620"></a>

## boost::static_strings::to_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6157 · function

```
static_string<std::numeric_limits<int>::digits10+2> boost::static_strings::to_static_string(int value)
```

AST · строки 6157–6161

```
6159 Возвращает detail::to_static_string_int_impl< std::numeric_limits<int>::digits10 + 2>(value)
```

<a id="sym-1754621"></a>

## boost::static_strings::to_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6166 · function

```
static_string<std::numeric_limits<long>::digits10+2> boost::static_strings::to_static_string(long value)
```

AST · строки 6166–6170

```
6168 Возвращает detail::to_static_string_int_impl< std::numeric_limits<long>::digits10 + 2>(value)
```

<a id="sym-1754622"></a>

## boost::static_strings::to_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6175 · function

```
static_string<std::numeric_limits<long long>::digits10+2> boost::static_strings::to_static_string(long long value)
```

AST · строки 6175–6179

```
6177 Возвращает detail::to_static_string_int_impl< std::numeric_limits<long long>::digits10 + 2>(value)
```

<a id="sym-1754623"></a>

## boost::static_strings::to_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6184 · function

```
static_string<std::numeric_limits<unsigned int>::digits10+1> boost::static_strings::to_static_string(unsigned int value)
```

AST · строки 6184–6188

```
6186 Возвращает detail::to_static_string_int_impl< std::numeric_limits<unsigned int>::digits10 + 1>(value)
```

<a id="sym-1754624"></a>

## boost::static_strings::to_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6193 · function

```
static_string<std::numeric_limits<unsigned long>::digits10+1> boost::static_strings::to_static_string(unsigned long value)
```

AST · строки 6193–6197

```
6195 Возвращает detail::to_static_string_int_impl< std::numeric_limits<unsigned long>::digits10 + 1>(value)
```

<a id="sym-1754625"></a>

## boost::static_strings::to_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6202 · function

```
static_string<std::numeric_limits<unsigned long long>::digits10+1> boost::static_strings::to_static_string(unsigned long long value)
```

AST · строки 6202–6206

```
6204 Возвращает detail::to_static_string_int_impl< std::numeric_limits<unsigned long long>::digits10 + 1>(value)
```

<a id="sym-1754626"></a>

## boost::static_strings::to_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6211 · function

```
static_string<std::numeric_limits<float>::max_digits10+4> boost::static_strings::to_static_string(float value)
```

AST · строки 6211–6215

```
6213 Возвращает detail::to_static_string_float_impl< std::numeric_limits<float>::max_digits10 + 4>(value)
```

<a id="sym-1754627"></a>

## boost::static_strings::to_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6220 · function

```
static_string<std::numeric_limits<double>::max_digits10+4> boost::static_strings::to_static_string(double value)
```

AST · строки 6220–6224

```
6222 Возвращает detail::to_static_string_float_impl< std::numeric_limits<double>::max_digits10 + 4>(value)
```

<a id="sym-1754628"></a>

## boost::static_strings::to_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6229 · function

```
static_string<std::numeric_limits<long double>::max_digits10+4> boost::static_strings::to_static_string(long double value)
```

AST · строки 6229–6233

```
6231 Возвращает detail::to_static_string_float_impl< std::numeric_limits<long double>::max_digits10 + 4>(value)
```

<a id="sym-1754629"></a>

## boost::static_strings::to_static_wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6239 · function

```
static_wstring<std::numeric_limits<int>::digits10+2> boost::static_strings::to_static_wstring(int value)
```

AST · строки 6239–6243

```
6241 Возвращает detail::to_static_wstring_int_impl< std::numeric_limits<int>::digits10 + 2>(value)
```

<a id="sym-1754630"></a>

## boost::static_strings::to_static_wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6248 · function

```
static_wstring<std::numeric_limits<long>::digits10+2> boost::static_strings::to_static_wstring(long value)
```

AST · строки 6248–6252

```
6250 Возвращает detail::to_static_wstring_int_impl< std::numeric_limits<long>::digits10 + 2>(value)
```

<a id="sym-1754631"></a>

## boost::static_strings::to_static_wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6257 · function

```
static_wstring<std::numeric_limits<long long>::digits10+2> boost::static_strings::to_static_wstring(long long value)
```

AST · строки 6257–6261

```
6259 Возвращает detail::to_static_wstring_int_impl< std::numeric_limits<long long>::digits10 + 2>(value)
```

<a id="sym-1754632"></a>

## boost::static_strings::to_static_wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6266 · function

```
static_wstring<std::numeric_limits<unsigned int>::digits10+1> boost::static_strings::to_static_wstring(unsigned int value)
```

AST · строки 6266–6270

```
6268 Возвращает detail::to_static_wstring_int_impl< std::numeric_limits<unsigned int>::digits10 + 1>(value)
```

<a id="sym-1754633"></a>

## boost::static_strings::to_static_wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6275 · function

```
static_wstring<std::numeric_limits<unsigned long>::digits10+1> boost::static_strings::to_static_wstring(unsigned long value)
```

AST · строки 6275–6279

```
6277 Возвращает detail::to_static_wstring_int_impl< std::numeric_limits<unsigned long>::digits10 + 1>(value)
```

<a id="sym-1754634"></a>

## boost::static_strings::to_static_wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6284 · function

```
static_wstring<std::numeric_limits<unsigned long long>::digits10+1> boost::static_strings::to_static_wstring(unsigned long long value)
```

AST · строки 6284–6288

```
6286 Возвращает detail::to_static_wstring_int_impl< std::numeric_limits<unsigned long long>::digits10 + 1>(value)
```

<a id="sym-1754635"></a>

## boost::static_strings::to_static_wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6293 · function

```
static_wstring<std::numeric_limits<float>::max_digits10+4> boost::static_strings::to_static_wstring(float value)
```

AST · строки 6293–6297

```
6295 Возвращает detail::to_static_wstring_float_impl< std::numeric_limits<float>::max_digits10 + 4>(value)
```

<a id="sym-1754636"></a>

## boost::static_strings::to_static_wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6302 · function

```
static_wstring<std::numeric_limits<double>::max_digits10+4> boost::static_strings::to_static_wstring(double value)
```

AST · строки 6302–6306

```
6304 Возвращает detail::to_static_wstring_float_impl< std::numeric_limits<double>::max_digits10 + 4>(value)
```

<a id="sym-1754637"></a>

## boost::static_strings::to_static_wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6311 · function

```
static_wstring<std::numeric_limits<long double>::max_digits10+4> boost::static_strings::to_static_wstring(long double value)
```

AST · строки 6311–6315

```
6313 Возвращает detail::to_static_wstring_float_impl< std::numeric_limits<long double>::max_digits10 + 4>(value)
```

<a id="sym-1754638"></a>

## boost::static_strings::basic_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6326 · prototype

```
boost::static_strings::basic_static_string(const CharT (&)[N])
```

Реализация для этой записи пока не установлена.

<a id="sym-1754639"></a>

## boost::static_strings::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6342 · function

```
std::size_t boost::static_strings::hash_value(const basic_static_string<N,CharT,Traits> & str)
```

AST · строки 6342–6346

```
6345 Возвращает boost::hash_range(str.begin(), str.end())
```

<a id="sym-1754640"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6377 · function

```
std::size_t std::hash::operator ()(const boost::static_strings::basic_static_string<N,CharT,Traits> & str) const
```

AST · строки 6377–6411

```
6380 Ветка препроцессора — #if !defined(BOOST_STATIC_STRING_STANDALONE)
6381   Возвращает boost::hash_range(str.begin(), str.end())
6382   Ветка препроцессора — #elif defined(BOOST_STATIC_STRING_HAS_ANY_STRING_VIEW)
6383     Операция — using view_type = typename boost::static_strings::basic_string_view<CharT, Traits>;
6385     Возвращает std::hash<view_type>()(view_type(str.data(), str.size()))
6386     Ветка препроцессора — #else
6387       Объявляет — std::size_t seed = 0;
6388       Перебор — for (CharT const& c : str)
6390         Ветка препроцессора — #if BOOST_STATIC_STRING_ARCH == 64
6391           Обновляет seed операцией += с 0x9e3779b9 + std::hash<CharT>()( c )
6392           Объявляет — std::size_t const m = (std::size_t(0xe9846af) << 32) + 0x9b1a615d;
6393           Обновляет seed операцией ^= с seed >> 32
6394           Обновляет seed операцией *= с m
6395           Обновляет seed операцией ^= с seed >> 32
6396           Обновляет seed операцией *= с m
6397           Обновляет seed операцией ^= с seed >> 28
6398           Ветка препроцессора — #elif BOOST_STATIC_STRING_ARCH == 32
6399             Обновляет seed операцией += с 0x9e3779b9 + std::hash<CharT>()( c )
6400             Объявляет — std::size_t const m1 = 0x21f0aaad;
6401             Объявляет — std::size_t const m2 = 0x735a2d97;
6402             Обновляет seed операцией ^= с seed >> 16
6403             Обновляет seed операцией *= с m1
6404             Обновляет seed операцией ^= с seed >> 15
6405             Обновляет seed операцией *= с m2
6406             Обновляет seed операцией ^= с seed >> 15
6409       Возвращает seed
```

<a id="sym-1754641"></a>

## boost::static_strings::basic_static_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6429 · function

```
basic_static_string & boost::static_strings::basic_static_string::assign(size_type count,value_type ch)
```

AST · строки 6429–6440

```
6434 Если (count > max_size())
6435   Вызывает detail::throw_exception<std::length_error>( "count > max_size()")
6437 Вызывает this->set_size(count)
6438 Вызывает traits_type::assign(data(), size(), ch)
6439 Возвращает term()
```

<a id="sym-1754642"></a>

## boost::static_strings::basic_static_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6446 · function

```
basic_static_string & boost::static_strings::basic_static_string::assign(const_pointer s,size_type count)
```

AST · строки 6446–6457

```
6451 Если (count > max_size())
6452   Вызывает detail::throw_exception<std::length_error>( "count > max_size()")
6454 Вызывает this->set_size(count)
6455 Вызывает traits_type::move(data(), s, size())
6456 Возвращает term()
```

<a id="sym-1754643"></a>

## boost::static_strings::basic_static_string::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6464 · function

```
std::enable_if<detail::is_input_iterator<InputIterator>::value,basic_static_string &>::type boost::static_strings::basic_static_string::assign(InputIterator first,InputIterator last)
```

AST · строки 6464–6484

```
6471 Объявляет — auto ptr = data();
6472 Цикл — for (std::size_t i = 0; first != last; ++first, ++ptr, ++i)
6474   Если (i >= max_size())
6476     Вызывает this->set_size(i)
6477     Вызывает term()
6478     Вызывает detail::throw_exception<std::length_error>("n > max_size()")
6480   Вызывает traits_type::assign(*ptr, *first)
6482 Вызывает this->set_size(ptr - data())
6483 Возвращает term()
```

<a id="sym-1754644"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6490 · function

```
iterator boost::static_strings::basic_static_string::insert(const_iterator pos,size_type count,value_type ch)
```

AST · строки 6490–6506

```
6496 Объявляет — const auto curr_size = size();
6497 Объявляет — const auto curr_data = data();
6498 Если (count > max_size() - curr_size)
6499   Вызывает detail::throw_exception<std::length_error>( "count > max_size() - curr_size")
6501 Объявляет — const auto index = pos - curr_data;
6502 Вызывает traits_type::move(&curr_data[index + count], &curr_data[index], curr_size - index + 1)
6503 Вызывает traits_type::assign(&curr_data[index], count, ch)
6504 Вызывает this->set_size(curr_size + count)
6505 Возвращает &curr_data[index]
```

<a id="sym-1754645"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6513 · function

```
std::enable_if<detail::is_forward_iterator<ForwardIterator>::value,iterator>::type boost::static_strings::basic_static_string::insert(const_iterator pos,ForwardIterator first,ForwardIterator last)
```

AST · строки 6513–6559

```
6522 Объявляет — const std::size_t count = detail::distance(first, last);
6523 Объявляет — const auto first_addr = &*first;
6524 Объявляет — const auto last_addr = first_addr + count;
6527 Объявляет — const auto curr_size = size();
6528 Объявляет — const auto curr_data = data();
6529 Объявляет — const std::size_t index = pos - curr_data;
6530 Объявляет — auto dest = &curr_data[index];
6532 Если (count > max_size() - curr_size)
6533   Вызывает detail::throw_exception<std::length_error>( "count > max_size() - curr_size")
6536 Вызывает traits_type::move(dest + count, dest, curr_size - index + 1)
6537 Объявляет — const bool inside = detail::ptr_in_range(curr_data, curr_data + curr_size, first_addr);
6538 Если (!inside || last_addr <= pos)
6540   Вызывает detail::copy_with_traits<Traits>(first, last, dest)
6542 Иначе
6544   Объявляет — const size_type offset = first_addr - curr_data;
6545   Если (offset < index)
6547     Объявляет — const size_type diff = index - offset;
6548     Вызывает traits_type::copy(dest, &curr_data[offset], diff)
6549     Вызывает traits_type::copy(&curr_data[index + diff], dest + count, count - diff)
6551   Иначе
6553     Объявляет — auto src = &curr_data[offset + count];
6554     Вызывает traits_type::copy(dest, src, count)
6557 Вызывает this->set_size(curr_size + count)
6558 Возвращает curr_data + index
```

<a id="sym-1754646"></a>

## boost::static_strings::basic_static_string::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6566 · function

```
std::enable_if<detail::is_input_iterator<InputIterator>::value &&!detail::is_forward_iterator<InputIterator>::value,iterator>::type boost::static_strings::basic_static_string::insert(const_iterator pos,InputIterator first,InputIterator last)
```

AST · строки 6566–6583

```
6576 Объявляет — const auto curr_size = size();
6577 Объявляет — const auto curr_data = data();
6578 Объявляет — const auto count = read_back(false, first, last);
6579 Объявляет — const std::size_t index = pos - curr_data;
6580 Вызывает std::rotate(&curr_data[index], &curr_data[curr_size + 1], &curr_data[curr_size + count + 1])
6581 Вызывает this->set_size(curr_size + count)
6582 Возвращает curr_data + index
```

<a id="sym-1754647"></a>

## boost::static_strings::basic_static_string::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6589 · function

```
iterator boost::static_strings::basic_static_string::erase(const_iterator first,const_iterator last)
```

AST · строки 6589–6599

```
6594 Объявляет — const auto curr_data = data();
6595 Объявляет — const std::size_t index = first - curr_data;
6596 Вызывает traits_type::move(&curr_data[index], last, (end() - last) + 1)
6597 Вызывает this->set_size(size() - std::size_t(last - first))
6598 Возвращает curr_data + index
```

<a id="sym-1754648"></a>

## boost::static_strings::basic_static_string::push_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6605 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::basic_static_string::push_back(value_type ch)
```

AST · строки 6605–6615

```
6608 Объявляет — const auto curr_size = size();
6609 Если (curr_size >= max_size())
6610   Вызывает detail::throw_exception<std::length_error>( "curr_size >= max_size()")
6612 Вызывает traits_type::assign(data()[curr_size], ch)
6613 Вызывает this->set_size(curr_size + 1)
6614 Вызывает term()
```

<a id="sym-1754649"></a>

## boost::static_strings::basic_static_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6621 · function

```
basic_static_string & boost::static_strings::basic_static_string::append(size_type count,value_type ch)
```

AST · строки 6621–6633

```
6626 Объявляет — const auto curr_size = size();
6627 Если (count > max_size() - curr_size)
6628   Вызывает detail::throw_exception<std::length_error>( "count > max_size() - size()")
6630 Вызывает traits_type::assign(end(), count, ch)
6631 Вызывает this->set_size(curr_size + count)
6632 Возвращает term()
```

<a id="sym-1754650"></a>

## boost::static_strings::basic_static_string::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6639 · function

```
basic_static_string & boost::static_strings::basic_static_string::append(const_pointer s,size_type count)
```

AST · строки 6639–6651

```
6644 Объявляет — const auto curr_size = size();
6645 Если (count > max_size() - curr_size)
6646   Вызывает detail::throw_exception<std::length_error>( "count > max_size() - size()")
6648 Вызывает traits_type::copy(end(), s, count)
6649 Вызывает this->set_size(curr_size + count)
6650 Возвращает term()
```

<a id="sym-1754651"></a>

## boost::static_strings::basic_static_string::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6657 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::basic_static_string::resize(size_type n,value_type c)
```

AST · строки 6657–6667

```
6659 Если (n > max_size())
6660   Вызывает detail::throw_exception<std::length_error>( "n > max_size()")
6662 Объявляет — const auto curr_size = size();
6663 Если (n > curr_size)
6664   Вызывает traits_type::assign(data() + curr_size, n - curr_size, c)
6665 Вызывает this->set_size(n)
6666 Вызывает term()
```

<a id="sym-1754652"></a>

## boost::static_strings::basic_static_string::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6673 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::basic_static_string::swap(basic_static_string & s)
```

AST · строки 6673–6681

```
6675 Объявляет — const auto curr_size = size();
6676 Объявляет — basic_static_string tmp(s);
6677 Вызывает s.set_size(curr_size)
6678 Вызывает traits_type::copy(&s.data()[0], data(), curr_size + 1)
6679 Вызывает this->set_size(tmp.size())
6680 Вызывает traits_type::copy(data(), tmp.data(), size() + 1)
```

<a id="sym-1754653"></a>

## boost::static_strings::basic_static_string::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6688 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR void boost::static_strings::basic_static_string::swap(basic_static_string<M,CharT,Traits> & s)
```

AST · строки 6688–6702

```
6690 Объявляет — const auto curr_size = size();
6691 Если (curr_size > s.max_size())
6692   Вызывает detail::throw_exception<std::length_error>( "curr_size > s.max_size()")
6694 Если (s.size() > max_size())
6695   Вызывает detail::throw_exception<std::length_error>( "s.size() > max_size()")
6697 Объявляет — basic_static_string tmp(s);
6698 Вызывает s.set_size(curr_size)
6699 Вызывает traits_type::copy(&s.data()[0], data(), curr_size + 1)
6700 Вызывает this->set_size(tmp.size())
6701 Вызывает traits_type::copy(data(), &tmp.data()[0], size() + 1)
```

<a id="sym-1754654"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6708 · function

```
basic_static_string<N,CharT,Traits> & boost::static_strings::basic_static_string::replace(const_iterator i1,const_iterator i2,size_type n,value_type c)
```

AST · строки 6708–6726

```
6715 Объявляет — const auto curr_size = size();
6716 Объявляет — const auto curr_data = data();
6717 Объявляет — const std::size_t n1 = i2 - i1;
6718 Если (n > max_size() || curr_size - n1 >= max_size() - n)
6719   Вызывает detail::throw_exception<std::length_error>( "replaced string exceeds max_size()")
6721 Объявляет — const auto pos = i1 - curr_data;
6722 Вызывает traits_type::move(&curr_data[pos + n], i2, (end() - i2) + 1)
6723 Вызывает traits_type::assign(&curr_data[pos], n, c)
6724 Вызывает this->set_size((curr_size - n1) + n)
6725 Возвращает *this
```

<a id="sym-1754655"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6733 · function

```
std::enable_if<detail::is_forward_iterator<ForwardIterator>::value,basic_static_string<N,CharT,Traits> &>::type boost::static_strings::basic_static_string::replace(const_iterator i1,const_iterator i2,ForwardIterator j1,ForwardIterator j2)
```

AST · строки 6733–6787

```
6742 Объявляет — const auto curr_size = size();
6743 Объявляет — const auto curr_data = data();
6744 Объявляет — const auto first_addr = &*j1;
6745 Объявляет — const std::size_t n1 = i2 - i1;
6746 Объявляет — const std::size_t n2 = detail::distance(j1, j2);
6747 Объявляет — const std::size_t pos = i1 - curr_data;
6748 Если (n2 > max_size() || curr_size - (std::min)(n1, curr_size - pos) >= max_size() - n2)
6749   Вызывает detail::throw_exception<std::length_error>( "replaced string exceeds max_size()")
6751 Объявляет — const bool inside = detail::ptr_in_range(curr_data, curr_data + curr_size, first_addr);
6752 Если (inside && first_addr == i1 && n1 == n2)
6753   Возвращает *this
6755 Если (!inside || (inside && (first_addr + n2 <= i1)))
6758   Вызывает traits_type::move(&curr_data[pos + n2], &curr_data[pos + n1], curr_size - pos - n1 + 1)
6759   Вызывает detail::copy_with_traits<Traits>(j1, j2, &curr_data[pos])
6761 Иначе
6764   Объявляет — const size_type offset = first_addr - curr_data;
6765   Если (n2 >= n1)
6768     Объявляет — const size_type diff = offset <= pos + n1 ? (std::min)((pos + n1) - offset, n2) : 0;
6770     Вызывает traits_type::move(&curr_data[pos + n2], &curr_data[pos + n1], curr_size - pos - n1 + 1)
6772     Вызывает traits_type::move(&curr_data[pos], &curr_data[offset], diff)
6774     Вызывает traits_type::move(&curr_data[pos + diff], &curr_data[(offset - n1) + n2 + diff], n2 - diff)
6776   Иначе
6780     Вызывает traits_type::move(&curr_data[pos], &curr_data[offset], n2)
6782     Вызывает traits_type::move(&curr_data[pos + n2], &curr_data[pos + n1], curr_size - pos - n1 + 1)
6785 Вызывает this->set_size((curr_size - n1) + n2)
6786 Возвращает *this
```

<a id="sym-1754656"></a>

## boost::static_strings::basic_static_string::replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6794 · function

```
boost::static_strings::basic_static_string::replace(const_iterator i1,const_iterator i2,InputIterator j1,InputIterator j2)
```

AST · строки 6794–6819

```
6806 Объявляет — const auto curr_size = size();
6807 Объявляет — const auto curr_data = data();
6808 Объявляет — const std::size_t n1 = detail::distance(i1, i2);
6809 Объявляет — const std::size_t n2 = read_back(false, j1, j2);
6810 Объявляет — const std::size_t pos = i1 - curr_data;
6813 Вызывает std::rotate(&curr_data[pos], &curr_data[curr_size + 1], &curr_data[curr_size + n2 + 1])
6816 Вызывает traits_type::move(&curr_data[pos + n2], &curr_data[pos + n2 + n1], ((curr_size - n1) + n2) - pos)
6817 Вызывает this->set_size((curr_size - n1) + n2)
6818 Возвращает *this
```

<a id="sym-1754657"></a>

## boost::static_strings::basic_static_string::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6825 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR auto boost::static_strings::basic_static_string::find(const_pointer s,size_type pos,size_type n) const
```

AST · строки 6825–6838

```
6831 Объявляет — const auto curr_size = size();
6832 Если (pos > curr_size || n > curr_size - pos)
6833   Возвращает npos
6834 Если (!n)
6835   Возвращает pos
6836 Объявляет — const auto res = detail::search(data() + pos, data() + curr_size, s, s + n, traits_type::eq);
6837 Возвращает res == end() ? npos : detail::distance(data(), res)
```

<a id="sym-1754658"></a>

## boost::static_strings::basic_static_string::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6844 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR auto boost::static_strings::basic_static_string::rfind(const_pointer s,size_type pos,size_type n) const
```

AST · строки 6844–6862

```
6850 Объявляет — const auto curr_size = size();
6851 Объявляет — const auto curr_data = data();
6852 Если (curr_size < n)
6853   Возвращает npos
6854 Если (pos > curr_size - n)
6855   Записывает в pos значение curr_size - n
6856 Если (!n)
6857   Возвращает pos
6858 Цикл — for (auto sub = &curr_data[pos]; sub >= curr_data; --sub)
6859   Если (!traits_type::compare(sub, s, n))
6860     Возвращает detail::distance(curr_data, sub)
6861 Возвращает npos
```

<a id="sym-1754659"></a>

## boost::static_strings::basic_static_string::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6868 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR auto boost::static_strings::basic_static_string::find_first_of(const_pointer s,size_type pos,size_type n) const
```

AST · строки 6868–6879

```
6874 Объявляет — const auto curr_data = data();
6875 Если (pos >= size() || !n)
6876   Возвращает npos
6877 Объявляет — const auto res = detail::find_first_of(&curr_data[pos], &curr_data[size()], s, &s[n], traits_type::eq);
6878 Возвращает res == end() ? npos : detail::distance(curr_data, res)
```

<a id="sym-1754660"></a>

## boost::static_strings::basic_static_string::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6885 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR auto boost::static_strings::basic_static_string::find_last_of(const_pointer s,size_type pos,size_type n) const
```

AST · строки 6885–6900

```
6891 Объявляет — const auto curr_size = size();
6892 Если (!n)
6893   Возвращает npos
6894 Если (pos >= curr_size)
6895   Записывает в pos значение 0
6896 Иначе
6897   Записывает в pos значение curr_size - (pos + 1)
6898 Объявляет — const auto res = detail::find_first_of(rbegin() + pos, rend(), s, &s[n], traits_type::eq);
6899 Возвращает res == rend() ? npos : curr_size - 1 - detail::distance(rbegin(), res)
```

<a id="sym-1754661"></a>

## boost::static_strings::basic_static_string::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6906 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR auto boost::static_strings::basic_static_string::find_first_not_of(const_pointer s,size_type pos,size_type n) const
```

AST · строки 6906–6918

```
6912 Если (pos >= size())
6913   Возвращает npos
6914 Если (!n)
6915   Возвращает pos
6916 Объявляет — const auto res = detail::find_not_of<Traits>(data() + pos, data() + size(), s, n);
6917 Возвращает res == end() ? npos : detail::distance(data(), res)
```

<a id="sym-1754662"></a>

## boost::static_strings::basic_static_string::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6924 · function

```
BOOST_STATIC_STRING_CPP14_CONSTEXPR auto boost::static_strings::basic_static_string::find_last_not_of(const_pointer s,size_type pos,size_type n) const
```

AST · строки 6924–6938

```
6930 Объявляет — const auto curr_size = size();
6931 Если (pos >= curr_size)
6932   Записывает в pos значение curr_size - 1
6933 Если (!n)
6934   Возвращает pos
6935 Записывает в pos значение curr_size - (pos + 1)
6936 Объявляет — const auto res = detail::find_not_of<Traits>(rbegin() + pos, rend(), s, n);
6937 Возвращает res == rend() ? npos : curr_size - 1 - detail::distance(rbegin(), res)
```

<a id="sym-1754663"></a>

## boost::static_strings::basic_static_string::read_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6945 · function

```
size_type boost::static_strings::basic_static_string::read_back(bool overwrite_null,InputIterator first,InputIterator last)
```

AST · строки 6945–6967

```
6951 Объявляет — const auto curr_data = data();
6952 Объявляет — auto new_size = size();
6953 Цикл — for (; first != last; ++first)
6955   Если (new_size >= max_size())
6959     Если (overwrite_null)
6960       Вызывает term()
6961     Вызывает detail::throw_exception<std::length_error>( "count > max_size() - size()")
6964   Вызывает traits_type::assign(curr_data[new_size++ + (!overwrite_null)], *first)
6966 Возвращает new_size - size()
```

<a id="sym-1754664"></a>

## boost::static_strings::basic_static_string::replace_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6973 · function

```
basic_static_string & boost::static_strings::basic_static_string::replace_unchecked(const_iterator i1,const_iterator i2,const_pointer s,size_type n2)
```

AST · строки 6973–6991

```
6980 Объявляет — const auto curr_data = data();
6981 Объявляет — const auto curr_size = size();
6982 Объявляет — const std::size_t pos = i1 - curr_data;
6983 Объявляет — const std::size_t n1 = i2 - i1;
6984 Если (n2 > max_size() || curr_size - (std::min)(n1, curr_size - pos) >= max_size() - n2)
6985   Вызывает detail::throw_exception<std::length_error>( "replaced string exceeds max_size()")
6987 Вызывает traits_type::move(&curr_data[pos + n2], i2, (end() - i2) + 1)
6988 Вызывает traits_type::copy(&curr_data[pos], s, n2)
6989 Вызывает this->set_size((curr_size - n1) + n2)
6990 Возвращает *this
```

<a id="sym-1754665"></a>

## boost::static_strings::basic_static_string::insert_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/static_string/static_string.hpp, строка 6997 · function

```
iterator boost::static_strings::basic_static_string::insert_unchecked(const_iterator pos,const_pointer s,size_type count)
```

AST · строки 6997–7013

```
7003 Объявляет — const auto curr_data = data();
7004 Объявляет — const auto curr_size = size();
7005 Если (count > max_size() - curr_size)
7006   Вызывает detail::throw_exception<std::length_error>( "count > max_size() - curr_size")
7008 Объявляет — const std::size_t index = pos - curr_data;
7009 Вызывает traits_type::move(&curr_data[index + count], pos, (end() - pos) + 1)
7010 Вызывает traits_type::copy(&curr_data[index], s, count)
7011 Вызывает this->set_size(curr_size + count)
7012 Возвращает curr_data + index
```

<a id="sym-1754666"></a>

## boost::stl_interfaces::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/pipeable_view.hpp, строка 56 · function

```
boost::stl_interfaces::detail::operator |(T && t,U && u)
```

AST · строки 56–59

```
58 Возвращает view_pipeline<T, U>{(T &&) t, (U &&) u}
```

<a id="sym-1754667"></a>

## boost::stl_interfaces::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/pipeable_view.hpp, строка 66 · function

```
decltype(((Derived &&)d)((R &&)r)) boost::stl_interfaces::detail::operator |(R && r,Derived & d)
```

AST · строки 66–70

```
69 Возвращает ((Derived &&) d)((R &&) r)
```

<a id="sym-1754668"></a>

## boost::stl_interfaces::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/pipeable_view.hpp, строка 73 · function

```
decltype(((Derived &&)d)((R &&)r)) boost::stl_interfaces::detail::operator |(R && r,Derived const & d)
```

AST · строки 73–77

```
76 Возвращает ((Derived &&) d)((R &&) r)
```

<a id="sym-1754669"></a>

## boost::stl_interfaces::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/pipeable_view.hpp, строка 80 · function

```
decltype(((Derived &&)d)((R &&)r)) boost::stl_interfaces::detail::operator |(R && r,Derived && d)
```

AST · строки 80–84

```
83 Возвращает ((Derived &&) d)((R &&) r)
```

<a id="sym-1754670"></a>

## boost::stl_interfaces::detail::view_pipeline::view_pipeline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/pipeable_view.hpp, строка 94 · prototype

```
boost::stl_interfaces::detail::view_pipeline::view_pipeline()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1754671"></a>

## boost::stl_interfaces::detail::view_pipeline::view_pipeline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/pipeable_view.hpp, строка 96 · function

```
boost::stl_interfaces::detail::view_pipeline::view_pipeline(T && t,U && u)
```

AST · строки 96–98

```
96 Инициализирует — : left_(std::move(t)), right_(std::move(u))
98 Пустое тело функции.
```

<a id="sym-1754672"></a>

## boost::stl_interfaces::detail::view_pipeline::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/pipeable_view.hpp, строка 104 · function

```
boost::stl_interfaces::detail::view_pipeline::operator ()(R && r)
```

AST · строки 104–112

```
111 Возвращает right_(left_((R &&) r))
```

<a id="sym-1754673"></a>

## boost::stl_interfaces::detail::view_pipeline::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/pipeable_view.hpp, строка 118 · function

```
boost::stl_interfaces::detail::view_pipeline::operator ()(R && r) const
```

AST · строки 118–126

```
125 Возвращает right_(left_((R &&) r))
```

<a id="sym-1754674"></a>

## boost::stl_interfaces::detail::view_pipeline::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/pipeable_view.hpp, строка 132 · function

```
requires std::invocable<T,R> && std::invocable<U,std::invoke_result_t<T,R>> decltype(auto) boost::stl_interfaces::detail::view_pipeline::operator ()(R && r)
```

AST · строки 132–140

```
139 Возвращает std::move(right_)(std::move(left_)((R &&) r))
```

<a id="sym-1754675"></a>

## boost::stl_interfaces::detail::view_closure_impl::view_closure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/view_closure.hpp, строка 29 · prototype

```
boost::stl_interfaces::detail::view_closure_impl::view_closure_impl()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1754676"></a>

## boost::stl_interfaces::detail::view_closure_impl::view_closure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/view_closure.hpp, строка 30 · function

```
boost::stl_interfaces::detail::view_closure_impl::view_closure_impl(Func,T &&...x)
```

AST файла · строки 30–32

```
30 Инициализирует — : box<I, T>{std::move(x)}...
32 Пустое тело функции.
```

<a id="sym-1754677"></a>

## boost::stl_interfaces::detail::view_closure_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/view_closure.hpp, строка 39 · function

```
boost::stl_interfaces::detail::view_closure_impl::operator ()(R && r)
```

AST · строки 39–47

```
46 Возвращает Func{}((R &&) r, static_cast<box<I, T> &>(*this).value_...)
```

<a id="sym-1754678"></a>

## boost::stl_interfaces::detail::view_closure_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/view_closure.hpp, строка 54 · function

```
boost::stl_interfaces::detail::view_closure_impl::operator ()(R && r) const
```

AST · строки 54–63

```
61 Возвращает Func{}( (R &&) r, static_cast<box<I, T> const &>(*this).value_...)
```

<a id="sym-1754679"></a>

## boost::stl_interfaces::detail::view_closure_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/view_closure.hpp, строка 70 · function

```
boost::stl_interfaces::detail::view_closure_impl::operator ()(R && r)
```

AST · строки 70–78

```
77 Возвращает Func{}((R &&) r, static_cast<box<I, T> &&>(*this).value_...)
```

<a id="sym-1754680"></a>

## boost::stl_interfaces::detail::view_closure::view_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/view_closure.hpp, строка 93 · prototype

```
boost::stl_interfaces::detail::view_closure::view_closure()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1754681"></a>

## boost::stl_interfaces::detail::view_closure::view_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/view_closure.hpp, строка 95 · function

```
boost::stl_interfaces::detail::view_closure::view_closure(Func func,T &&...x)
```

AST · строки 95–97

```
95 Инициализирует — : base_type{func, std::move(x)...}
97 Пустое тело функции.
```

<a id="sym-1754682"></a>

## boost::stl_interfaces::detail::view_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/detail/view_closure.hpp, строка 102 · prototype

```
boost::stl_interfaces::detail::view_closure(Func,T...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1754683"></a>

## boost::stl_interfaces::access::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/iterator_interface.hpp, строка 27 · function

```
auto boost::stl_interfaces::access::base(D & d)
```

Возвращает результат d.base_reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–31

```
30 Возвращает d.base_reference()
```

<a id="sym-1754684"></a>

## boost::stl_interfaces::access::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/iterator_interface.hpp, строка 33 · function

```
auto boost::stl_interfaces::access::base(D const & d)
```

Возвращает результат d.base_reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–37

```
36 Возвращает d.base_reference()
```

<a id="sym-1754685"></a>

## boost::stl_interfaces::proxy_arrow_result::proxy_arrow_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/iterator_interface.hpp, строка 56 · function

```
boost::stl_interfaces::proxy_arrow_result::proxy_arrow_result(T const & value)
```

AST · строки 56–59

```
57 Инициализирует — : value_(value)
59 Пустое тело функции.
```

<a id="sym-1754686"></a>

## boost::stl_interfaces::proxy_arrow_result::proxy_arrow_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/iterator_interface.hpp, строка 60 · function

```
boost::stl_interfaces::proxy_arrow_result::proxy_arrow_result(T && value)
```

AST · строки 60–63

```
61 Инициализирует — : value_(std::move(value))
63 Пустое тело функции.
```

<a id="sym-1754687"></a>

## boost::stl_interfaces::proxy_arrow_result::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/iterator_interface.hpp, строка 65 · function

```
T const * boost::stl_interfaces::proxy_arrow_result::operator ->() const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 65–65

```
65 Возвращает &value_
```

<a id="sym-1754688"></a>

## boost::stl_interfaces::proxy_arrow_result::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/iterator_interface.hpp, строка 66 · function

```
T * boost::stl_interfaces::proxy_arrow_result::operator ->()
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 66–66

```
66 Возвращает &value_
```

<a id="sym-1754689"></a>

## boost::stl_interfaces::detail::make_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/iterator_interface.hpp, строка 74 · function

```
decltype(std::addressof (value)) boost::stl_interfaces::detail::make_pointer(T && value,std::enable_if_t<std::is_pointer<Pointer>::value && std::is_reference<Reference>::value,int>=0)
```

Возвращает результат std::addressof с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–82

```
81 Возвращает std::addressof(value)
```

<a id="sym-1754690"></a>

## boost::stl_interfaces::detail::make_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/iterator_interface.hpp, строка 85 · function

```
auto boost::stl_interfaces::detail::make_pointer(T && value,std::enable_if_t<!std::is_pointer<Pointer>::value &&!std::is_same<Pointer,void>::value && std::is_reference<Reference>::value,int>=0)
```

AST · строки 85–94

```
93 Возвращает Pointer(std::forward<T>(value))
```

<a id="sym-1754691"></a>

## boost::stl_interfaces::detail::common_eq::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/iterator_interface.hpp, строка 145 · function

```
auto boost::stl_interfaces::detail::common_eq::call(T lhs,U rhs)
```

AST · строки 145–149

```
147 Возвращает static_cast<common_t<T, U>>(lhs).derived() == static_cast<common_t<T, U>>(rhs).derived()
```

<a id="sym-1754692"></a>

## boost::stl_interfaces::detail::common_eq::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/iterator_interface.hpp, строка 154 · function

```
auto boost::stl_interfaces::detail::common_eq::call(T lhs,U rhs)
```

AST · строки 154–157

```
156 Возвращает access::base(lhs) == access::base(rhs)
```

<a id="sym-1754693"></a>

## boost::stl_interfaces::detail::common_diff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/iterator_interface.hpp, строка 161 · function

```
auto boost::stl_interfaces::detail::common_diff(T lhs,U rhs)
```

AST · строки 161–170

```
168 Возвращает static_cast<common_t<T, U>>(lhs) - static_cast<common_t<T, U>>(rhs)
```

<a id="sym-1754694"></a>

## boost::stl_interfaces::detail::n_iter::n_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/sequence_container_interface.hpp, строка 30 · function

```
boost::stl_interfaces::detail::n_iter::n_iter()
```

AST · строки 30–30

```
30 Инициализирует — : x_(nullptr), n_(0)
30 Пустое тело функции.
```

<a id="sym-1754695"></a>

## boost::stl_interfaces::detail::n_iter::n_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/sequence_container_interface.hpp, строка 31 · function

```
boost::stl_interfaces::detail::n_iter::n_iter(T const & x,SizeType n)
```

AST · строки 31–31

```
31 Инициализирует — : x_(&x), n_(n)
31 Пустое тело функции.
```

<a id="sym-1754696"></a>

## boost::stl_interfaces::detail::n_iter::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/sequence_container_interface.hpp, строка 33 · function

```
T const & boost::stl_interfaces::detail::n_iter::operator *() const
```

Границы Ctags · строки 33–33

```
33 Возвращает *x_
```

<a id="sym-1754697"></a>

## boost::stl_interfaces::detail::n_iter::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/sequence_container_interface.hpp, строка 34 · function

```
std::ptrdiff_t boost::stl_interfaces::detail::n_iter::operator -(n_iter other) const
```

AST · строки 34–37

```
36 Возвращает std::ptrdiff_t(n_) - std::ptrdiff_t(other.n_)
```

<a id="sym-1754698"></a>

## boost::stl_interfaces::detail::n_iter::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/sequence_container_interface.hpp, строка 38 · function

```
n_iter & boost::stl_interfaces::detail::n_iter::operator +=(std::ptrdiff_t offset)
```

Границы Ctags · строки 38–42

```
40 Обновляет n_ операцией += с offset
41 Возвращает *this
```

<a id="sym-1754699"></a>

## boost::stl_interfaces::detail::make_n_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/sequence_container_interface.hpp, строка 50 · function

```
auto boost::stl_interfaces::detail::make_n_iter(T const & x,SizeType n)
```

AST · строки 50–55

```
53 Операция — using result_type = n_iter<T, SizeType>;
54 Возвращает result_type(x, SizeType(0))
```

<a id="sym-1754700"></a>

## boost::stl_interfaces::detail::make_n_iter_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/sequence_container_interface.hpp, строка 57 · function

```
auto boost::stl_interfaces::detail::make_n_iter_end(T const & x,SizeType n)
```

AST · строки 57–61

```
60 Возвращает n_iter<T, SizeType>(x, n)
```

<a id="sym-1754701"></a>

## boost::stl_interfaces::detail::fake_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/sequence_container_interface.hpp, строка 64 · function

```
std::size_t boost::stl_interfaces::detail::fake_capacity(Container const & c)
```

AST · строки 64–67

```
66 Возвращает SIZE_MAX
```

<a id="sym-1754702"></a>

## boost::stl_interfaces::detail::fake_capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/sequence_container_interface.hpp, строка 72 · function

```
std::size_t boost::stl_interfaces::detail::fake_capacity(Container const & c)
```

Возвращает результат c.capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает c.capacity()
```

<a id="sym-1754703"></a>

## boost::stl_interfaces::detail::bind_back_t::bind_back_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/view_adaptor.hpp, строка 70 · function

```
boost::stl_interfaces::detail::bind_back_t::bind_back_t(int,F && f,Args &&...args)
```

AST · строки 70–74

```
70 Инициализирует — : f_((F &&) f), bound_args_((Args &&) args...)
73 Операция — static_assert(sizeof...(Args) == sizeof...(CapturedArgs), "");
```

<a id="sym-1754704"></a>

## boost::stl_interfaces::detail::bind_back_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/view_adaptor.hpp, строка 77 · function

```
decltype(auto) boost::stl_interfaces::detail::bind_back_t::operator ()(Args &&...args)
```

AST · строки 77–80

```
79 Возвращает call_impl(*this, indices(), (Args &&) args...)
```

<a id="sym-1754705"></a>

## boost::stl_interfaces::detail::bind_back_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/view_adaptor.hpp, строка 83 · function

```
decltype(auto) boost::stl_interfaces::detail::bind_back_t::operator ()(Args &&...args) const
```

AST · строки 83–86

```
85 Возвращает call_impl(*this, indices(), (Args &&) args...)
```

<a id="sym-1754706"></a>

## boost::stl_interfaces::detail::bind_back_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/view_adaptor.hpp, строка 89 · function

```
decltype(auto) boost::stl_interfaces::detail::bind_back_t::operator ()(Args &&...args)
```

AST · строки 89–93

```
91 Возвращает call_impl( std::move(*this), indices(), (Args &&) args...)
```

<a id="sym-1754707"></a>

## boost::stl_interfaces::detail::bind_back_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/view_adaptor.hpp, строка 96 · function

```
decltype(auto) boost::stl_interfaces::detail::bind_back_t::operator ()(Args &&...args) const
```

AST · строки 96–100

```
98 Возвращает call_impl( std::move(*this), indices(), (Args &&) args...)
```

<a id="sym-1754708"></a>

## boost::stl_interfaces::detail::bind_back_t::call_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/view_adaptor.hpp, строка 107 · function

```
decltype(auto) boost::stl_interfaces::detail::bind_back_t::call_impl(T && this_,std::index_sequence<I...>,Args &&...args)
```

AST · строки 107–112

```
109 Возвращает ((T &&) this_) .f_((Args &&) args..., std::get<I>(((T &&) this_).bound_args_)...)
```

<a id="sym-1754709"></a>

## boost::stl_interfaces::bind_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/view_adaptor.hpp, строка 125 · function

```
auto boost::stl_interfaces::bind_back(Func && f,Args &&...args)
```

AST · строки 125–129

```
127 Возвращает detail::bind_back_result<Func, Args...>( 0, (Func &&) f, (Args &&) args...)
```

<a id="sym-1754710"></a>

## boost::stl_interfaces::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/view_adaptor.hpp, строка 201 · function

```
requires std::invocable<D,T> decltype(auto) boost::stl_interfaces::operator |(T && t,D && d)
```

AST · строки 201–204

```
203 Возвращает std::move(d)((T &&) t)
```

<a id="sym-1754711"></a>

## boost::stl_interfaces::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/view_adaptor.hpp, строка 216 · function

```
requires std::invocable<D const &,T> decltype(auto) boost::stl_interfaces::operator |(T && t,D const & d)
```

AST · строки 216–219

```
218 Возвращает d((T &&) t)
```

<a id="sym-1754712"></a>

## boost::stl_interfaces::closure::closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/view_adaptor.hpp, строка 234 · function

```
boost::stl_interfaces::closure::closure(F f)
```

AST · строки 234–234

```
234 Инициализирует — : f_(f)
234 Пустое тело функции.
```

<a id="sym-1754713"></a>

## boost::stl_interfaces::closure::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/view_adaptor.hpp, строка 245 · function

```
requires std::invocable<F const &,T> decltype(auto) boost::stl_interfaces::closure::operator ()(T && t) const
```

AST · строки 245–248

```
247 Возвращает f_((T &&) t)
```

<a id="sym-1754714"></a>

## boost::stl_interfaces::closure::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/view_adaptor.hpp, строка 258 · function

```
requires std::invocable<F &&,T> decltype(auto) boost::stl_interfaces::closure::operator ()(T && t)
```

AST · строки 258–261

```
260 Возвращает std::move(f_)((T &&) t)
```

<a id="sym-1754715"></a>

## boost::stl_interfaces::detail::adaptor_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/view_adaptor.hpp, строка 273 · function

```
decltype(auto) boost::stl_interfaces::detail::adaptor_impl::call(F const & f,Args &&...args)
```

AST · строки 273–276

```
275 Возвращает f((Args &&) args...)
```

<a id="sym-1754716"></a>

## boost::stl_interfaces::detail::adaptor_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/view_adaptor.hpp, строка 282 · function

```
auto boost::stl_interfaces::detail::adaptor_impl::call(F const & f,Args &&...args)
```

AST · строки 282–289

```
284 Операция — using closure_func = std::decay_t<decltype(stl_interfaces::bind_back( f, (Args &&) args...))>;
287 Возвращает closure<closure_func>( stl_interfaces::bind_back(f, (Args &&) args...))
```

<a id="sym-1754717"></a>

## boost::stl_interfaces::adaptor::adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/view_adaptor.hpp, строка 302 · function

```
boost::stl_interfaces::adaptor::adaptor(F f)
```

AST · строки 302–302

```
302 Инициализирует — : f_(f)
302 Пустое тело функции.
```

<a id="sym-1754718"></a>

## boost::stl_interfaces::adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/stl_interfaces/view_adaptor.hpp, строка 306 · function

```
auto boost::stl_interfaces::adaptor::operator ()(Args &&...args) const
```

AST · строки 306–322

```
309 Ветка препроцессора — #if BOOST_STL_INTERFACES_USE_CONCEPTS
310   Если (std::is_invocable_v<F const &, Args...>)
311     Возвращает f_((Args &&) args...)
312   Иначе
313     Возвращает closure( stl_interfaces::bind_back(f_, (Args &&) args...))
316   Ветка препроцессора — #else
317     Возвращает detail::adaptor_impl< F const &, detail::is_invocable_v<F const &, Args...>, Args...>::call(f_, (Args &&) args...)
```

<a id="sym-1754719"></a>

## boost::system::detail::append_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/append_int.hpp, строка 20 · function

```
void boost::system::detail::append_int(std::string & s,int v)
```

AST · строки 20–26

```
22 Объявляет — char buffer[ 32 ];
23 Вызывает detail::snprintf( buffer, sizeof( buffer ), ":%d", v )
25 Обновляет s операцией += с buffer
```

<a id="sym-1754720"></a>

## boost::system::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 33 · prototype

```
std::size_t boost::system::hash_value(error_code const & ec)
```

[Разбор связанной реализации](symbols-1755.md#sym-1754801)

<a id="sym-1754721"></a>

## boost::system::detail::failed_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 38 · prototype

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::detail::failed_impl(int ev,error_category const & cat)
```

[Разбор связанной реализации](symbols-1755.md#sym-1754740)

<a id="sym-1754722"></a>

## boost::system::error_category::error_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 66 · prototype

```
boost::system::error_category::error_category(error_category const &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1754723"></a>

## boost::system::error_category::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 67 · prototype

```
error_category & boost::system::error_category::operator =(error_category const &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1754724"></a>

## boost::system::error_category::~error_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 85 · prototype

```
boost::system::error_category::~error_category()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1754725"></a>

## boost::system::error_category::error_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 87 · function

```
boost::system::error_category::error_category()
```

AST · строки 87–89

```
87 Инициализирует — : id_( 0 ), stdcat_(), sc_init_()
88 Пустое тело функции.
```

<a id="sym-1754726"></a>

## boost::system::error_category::error_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 91 · function

```
boost::system::error_category::error_category(boost::ulong_long_type id)
```

AST · строки 91–93

```
91 Инициализирует — : id_( id ), stdcat_(), sc_init_()
92 Пустое тело функции.
```

<a id="sym-1754727"></a>

## boost::system::error_category::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 97 · prototype

```
const char * boost::system::error_category::name() const
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1754728"></a>

## boost::system::error_category::default_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 99 · prototype

```
error_condition boost::system::error_category::default_error_condition(int ev) const
```

[Разбор связанной реализации](symbols-1755.md#sym-1754741)

<a id="sym-1754729"></a>

## boost::system::error_category::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 100 · prototype

```
bool boost::system::error_category::equivalent(int code,const error_condition & condition) const
```

[Разбор связанной реализации](symbols-1755.md#sym-1754742)

<a id="sym-1754730"></a>

## boost::system::error_category::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 101 · prototype

```
bool boost::system::error_category::equivalent(const error_code & code,int condition) const
```

[Разбор связанной реализации](symbols-1755.md#sym-1754743)

<a id="sym-1754731"></a>

## boost::system::error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 103 · prototype

```
std::string boost::system::error_category::message(int ev) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1754732"></a>

## boost::system::error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 104 · prototype

```
char const * boost::system::error_category::message(int ev,char * buffer,std::size_t len) const
```

[Разбор связанной реализации](symbols-1755.md#sym-1754744)

<a id="sym-1754733"></a>

## boost::system::error_category::failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 106 · function

```
bool boost::system::error_category::failed(int ev) const
```

Результат определяет оператор != для левого операнда ev и правого операнда 0.

AST · строки 106–109

```
108 Возвращает ev != 0
```

<a id="sym-1754734"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 111 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator ==(error_category const & lhs,error_category const & rhs)
```

AST · строки 111–114

```
113 Возвращает rhs.id_ == 0? &lhs == &rhs: lhs.id_ == rhs.id_
```

<a id="sym-1754735"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 116 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator !=(error_category const & lhs,error_category const & rhs)
```

AST · строки 116–119

```
118 Возвращает !( lhs == rhs )
```

<a id="sym-1754736"></a>

## boost::system::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 121 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator <(error_category const & lhs,error_category const & rhs)
```

AST · строки 121–139

```
123 Если ( lhs.id_ < rhs.id_ )
125   Возвращает true
128 Если ( lhs.id_ > rhs.id_ )
130   Возвращает false
133 Если ( rhs.id_ != 0 )
135   Возвращает false
138 Возвращает std::less<error_category const *>()( &lhs, &rhs )
```

<a id="sym-1754737"></a>

## boost::system::error_category::init_stdcat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 141 · prototype

```
void boost::system::error_category::init_stdcat() const
```

[Разбор связанной реализации](symbols-1755.md#sym-1754745)

<a id="sym-1754738"></a>

## boost::system::error_category::operator std::error_category const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 144 · prototype

```
boost::system::error_category::operator std::error_category const&() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1754739"></a>

## boost::system::error_category::operator std::error_category const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 146 · prototype

```
boost::system::error_category::operator std::error_category const&() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1754740"></a>

## boost::system::detail::failed_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category.hpp, строка 165 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::detail::failed_impl(int ev,error_category const & cat)
```

AST · строки 165–175

```
167 Если ( cat.id_ == system_category_id || cat.id_ == generic_category_id )
169   Возвращает ev != 0
171 Иначе
173   Возвращает cat.failed( ev )
```

<a id="sym-1754741"></a>

## boost::system::error_category::default_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category_impl.hpp, строка 29 · function

```
error_condition boost::system::error_category::default_error_condition(int ev) const
```

Возвращает результат error_condition с аргументами  ev, *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает error_condition( ev, *this )
```

<a id="sym-1754742"></a>

## boost::system::error_category::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category_impl.hpp, строка 34 · function

```
bool boost::system::error_category::equivalent(int code,const error_condition & condition) const
```

AST · строки 34–37

```
36 Возвращает default_error_condition( code ) == condition
```

<a id="sym-1754743"></a>

## boost::system::error_category::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category_impl.hpp, строка 39 · function

```
bool boost::system::error_category::equivalent(const error_code & code,int condition) const
```

Возвращает результат code.equals с аргументами  condition, *this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает code.equals( condition, *this )
```

<a id="sym-1754744"></a>

## boost::system::error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category_impl.hpp, строка 44 · function

```
char const * boost::system::error_category::message(int ev,char * buffer,std::size_t len) const
```

AST с фрагментами · строки 44–71

```
46 Если ( len == 0 )
48   Возвращает buffer
51 Если ( len == 1 )
53   Записывает в buffer[0] значение 0
54   Возвращает buffer
57 Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
58   Фрагмент с неоднозначным синтаксисом — try
61 Вызывает detail::snprintf( buffer, len, "%s", this->message( ev ).c_str() )
62 Возвращает buffer
64 Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
65   Вложенное определение — catch( ... )
```

<a id="sym-1754745"></a>

## boost::system::error_category::init_stdcat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category_impl.hpp, строка 87 · function

```
void boost::system::error_category::init_stdcat() const
```

AST · строки 87–112

```
89 Операция — static_assert( sizeof( stdcat_ ) >= sizeof( boost::system::detail::std_category ), "sizeof(stdcat_) is not enough for std_category" );
91 Ветка препроцессора — #if defined(BOOST_MSVC) && BOOST_MSVC < 1900
93   Ветка препроцессора — #else
95     Операция — static_assert( alignof( decltype(stdcat_align_) ) >= alignof( boost::system::detail::std_category ), "alignof(stdcat_) is not enough for std_category" );
103 Объявляет — static system::detail::mutex mx_;
105 Объявляет — system::detail::lock_guard<system::detail::mutex> lk( mx_ );
107 Если ( sc_init_.load( std::memory_order_acquire ) == 0 )
109   Операция — ::new( static_cast<void*>( stdcat_ ) ) boost::system::detail::std_category( this, system::detail::id_wrapper<0>() )
110   Вызывает sc_init_.store( 1, std::memory_order_release )
```

<a id="sym-1754746"></a>

## boost::system::error_category::operator std::error_category const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_category_impl.hpp, строка 119 · function

```
BOOST_NOINLINE boost::system::error_category::operator std::error_category const&() const
```

Границы Ctags · строки 119–157

```
121 Если ( id_ == detail::generic_category_id )
124   Ветка препроцессора — #if defined(BOOST_SYSTEM_AVOID_STD_GENERIC_CATEGORY)
126     Объявляет — static const boost::system::detail::std_category generic_instance( this, system::detail::id_wrapper<0x1F4D3>() );
127     Возвращает generic_instance
129     Ветка препроцессора — #else
131       Возвращает std::generic_category()
136 Если ( id_ == detail::system_category_id )
139   Ветка препроцессора — #if defined(BOOST_SYSTEM_AVOID_STD_SYSTEM_CATEGORY)
141     Объявляет — static const boost::system::detail::std_category system_instance( this, system::detail::id_wrapper<0x1F4D7>() );
142     Возвращает system_instance
144     Ветка препроцессора — #else
146       Возвращает std::system_category()
151 Если ( sc_init_.load( std::memory_order_acquire ) == 0 )
153   Вызывает init_stdcat()
156 Возвращает *static_cast<boost::system::detail::std_category const*>( static_cast<void const*>( stdcat_ ) )
```

<a id="sym-1754747"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 54 · prototype

```
bool boost::system::operator ==(const error_code & code,const error_condition & condition)
```

[Разбор связанной реализации](symbols-1755.md#sym-1754797)

<a id="sym-1754748"></a>

## boost::system::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 55 · prototype

```
std::size_t boost::system::hash_value(error_code const & ec)
```

[Разбор связанной реализации](symbols-1755.md#sym-1754801)

<a id="sym-1754749"></a>

## boost::system::error_code::category_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 87 · function

```
char const * boost::system::error_code::category_name() const
```

AST · строки 87–105

```
91 Если ( lc_flags_ == 0 )
94   Возвращает "system"
96 Иначе
96   Если ( lc_flags_ == 1 )
99     Возвращает "std:unknown"
101   Иначе
103     Возвращает d1_.cat_->name()
```

<a id="sym-1754750"></a>

## boost::system::error_code::error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 111 · function

```
boost::system::error_code::error_code()
```

AST · строки 111–114

```
111 Инициализирует — : d1_(), lc_flags_( 0 )
113 Пустое тело функции.
```

<a id="sym-1754751"></a>

## boost::system::error_code::error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 116 · function

```
BOOST_SYSTEM_CONSTEXPR boost::system::error_code::error_code(int val,const error_category & cat)
```

Границы Ctags · строки 116–121

```
119 Записывает в d1_.val_ значение val
120 Записывает в d1_.cat_ значение &cat
```

<a id="sym-1754752"></a>

## boost::system::error_code::error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 123 · function

```
boost::system::error_code::error_code(int val,const error_category & cat,source_location const * loc)
```

AST · строки 123–128

```
123 Инициализирует — : d1_(), lc_flags_( ( loc? reinterpret_cast<boost::uintptr_t>( loc ): 2 ) | +detail::failed_impl( val, cat ) )
126 Записывает в d1_.val_ значение val
127 Записывает в d1_.cat_ значение &cat
```

<a id="sym-1754753"></a>

## boost::system::error_code::error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 130 · function

```
BOOST_SYSTEM_CONSTEXPR boost::system::error_code::error_code(ErrorCodeEnum e,typename detail::enable_if<is_error_code_enum<ErrorCodeEnum>::value||std::is_error_code_enum<ErrorCodeEnum>::value>::type * =0)
```

AST · строки 130–137

```
136 Записывает в *this значение make_error_code( e )
```

<a id="sym-1754754"></a>

## boost::system::error_code::error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 139 · function

```
boost::system::error_code::error_code(error_code const & ec,source_location const * loc)
```

AST · строки 139–148

```
139 Инициализирует — : d1_(), lc_flags_( 0 )
142 Записывает в *this значение ec
144 Если ( ec.lc_flags_ != 0 && ec.lc_flags_ != 1 )
146   Записывает в lc_flags_ значение ( loc? reinterpret_cast<boost::uintptr_t>( loc ): 2 ) | ( ec.lc_flags_ & 1 )
```

<a id="sym-1754755"></a>

## boost::system::error_code::error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 150 · function

```
boost::system::error_code::error_code(std::error_code const & ec)
```

AST с фрагментами · строки 150–166

```
150 Инициализирует — : d1_(), lc_flags_( 0 )
153 Ветка препроцессора — #ifndef BOOST_NO_RTTI
155   Если ( detail::std_category const* pc2 = dynamic_cast< detail::std_category const* >( &ec.category() ) )
157     Записывает в *this значение boost::system::error_code( ec.value(), pc2->original_category() )
159   Фрагмент с неоднозначным синтаксисом — else
163 Операция — ::new( d2_ ) std::error_code( ec )
164 Записывает в lc_flags_ значение 1
```

<a id="sym-1754756"></a>

## boost::system::error_code::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 170 · function

```
BOOST_SYSTEM_CONSTEXPR void boost::system::error_code::assign(int val,const error_category & cat)
```

AST · строки 170–173

```
172 Записывает в *this значение error_code( val, cat )
```

<a id="sym-1754757"></a>

## boost::system::error_code::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 175 · function

```
void boost::system::error_code::assign(int val,const error_category & cat,source_location const * loc)
```

AST · строки 175–178

```
177 Записывает в *this значение error_code( val, cat, loc )
```

<a id="sym-1754758"></a>

## boost::system::error_code::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 180 · function

```
void boost::system::error_code::assign(error_code const & ec,source_location const * loc)
```

AST · строки 180–183

```
182 Записывает в *this значение error_code( ec, loc )
```

<a id="sym-1754759"></a>

## boost::system::error_code::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 187 · function

```
BOOST_SYSTEM_CONSTEXPR typename detail::enable_if<is_error_code_enum<ErrorCodeEnum>::value,error_code>::type & boost::system::error_code::operator =(ErrorCodeEnum val)
```

AST · строки 187–191

```
189 Записывает в *this значение make_error_code( val )
190 Возвращает *this
```

<a id="sym-1754760"></a>

## boost::system::error_code::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 193 · function

```
BOOST_SYSTEM_CONSTEXPR void boost::system::error_code::clear()
```

AST · строки 193–196

```
195 Записывает в *this значение error_code()
```

<a id="sym-1754761"></a>

## boost::system::error_code::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 200 · function

```
BOOST_SYSTEM_CONSTEXPR int boost::system::error_code::value() const
```

AST · строки 200–215

```
202 Если ( lc_flags_ != 1 )
204   Возвращает d1_.val_
206 Иначе
208   Объявляет — std::error_code const& ec = *reinterpret_cast<std::error_code const*>( d2_ );
210   Объявляет — unsigned cv = static_cast<unsigned>( ec.value() );
211   Объявляет — unsigned ch = static_cast<unsigned>( reinterpret_cast<boost::uintptr_t>( &ec.category() ) % 2097143 );
213   Возвращает static_cast<int>( cv + 1000 * ch )
```

<a id="sym-1754762"></a>

## boost::system::error_code::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 217 · function

```
BOOST_SYSTEM_CONSTEXPR const error_category & boost::system::error_code::category() const
```

Границы Ctags · строки 217–231

```
219 Если ( lc_flags_ == 0 )
221   Возвращает system_category()
223 Иначе
223   Если ( lc_flags_ == 1 )
225     Возвращает detail::interop_category()
227   Иначе
229     Возвращает *d1_.cat_
```

<a id="sym-1754763"></a>

## boost::system::error_code::default_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 234 · function

```
error_condition boost::system::error_code::default_error_condition() const
```

AST · строки 234–237

```
236 Возвращает category().default_error_condition( value() )
```

<a id="sym-1754764"></a>

## boost::system::error_code::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 239 · function

```
std::string boost::system::error_code::message() const
```

AST · строки 239–254

```
241 Если ( lc_flags_ == 1 )
243   Объявляет — std::error_code const& ec = *reinterpret_cast<std::error_code const*>( d2_ );
244   Возвращает ec.message()
246 Иначе
246   Если ( lc_flags_ == 0 )
248     Возвращает detail::system_error_category_message( value() )
250   Иначе
252     Возвращает category().message( value() )
```

<a id="sym-1754765"></a>

## boost::system::error_code::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 256 · function

```
char const * boost::system::error_code::message(char * buffer,std::size_t len) const
```

AST с фрагментами · строки 256–285

```
258 Если ( lc_flags_ == 1 )
260   Объявляет — std::error_code const& ec = *reinterpret_cast<std::error_code const*>( d2_ );
262   Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
263     Фрагмент с неоднозначным синтаксисом — try
266   Вызывает detail::snprintf( buffer, len, "%s", ec.message().c_str() )
267   Возвращает buffer
269   Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
270     Вложенное определение — catch( ... )
277 Иначе
277   Если ( lc_flags_ == 0 )
279     Возвращает detail::system_error_category_message( value(), buffer, len )
281   Иначе
283     Возвращает category().message( value(), buffer, len )
```

<a id="sym-1754766"></a>

## boost::system::error_code::failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 287 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::error_code::failed() const
```

AST · строки 287–303

```
289 Если ( lc_flags_ & 1 )
291   Если ( lc_flags_ == 1 )
293     Объявляет — std::error_code const& ec = *reinterpret_cast<std::error_code const*>( d2_ );
294     Возвращает ec.value() != 0
297   Возвращает true
299 Иначе
301   Возвращает false
```

<a id="sym-1754767"></a>

## boost::system::error_code::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 305 · function

```
BOOST_SYSTEM_CONSTEXPR boost::system::error_code::operator bool() const
```

Возвращает результат failed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 305–308

```
307 Возвращает failed()
```

<a id="sym-1754768"></a>

## boost::system::error_code::has_location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 310 · function

```
bool boost::system::error_code::has_location() const
```

Результат определяет оператор >= для левого операнда lc_flags_ и правого операнда 4.

AST · строки 310–313

```
312 Возвращает lc_flags_ >= 4
```

<a id="sym-1754769"></a>

## boost::system::error_code::location

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 315 · function

```
source_location const & boost::system::error_code::location() const
```

Границы Ctags с фрагментами · строки 315–319

```
317 Объявляет — BOOST_STATIC_CONSTEXPR source_location loc;
318 Возвращает lc_flags_ >= 4? *reinterpret_cast<source_location const*>( lc_flags_ &~ static_cast<boost::uintptr_t>( 1 ) ): loc
```

<a id="sym-1754770"></a>

## boost::system::error_code::equals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 329 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::error_code::equals(int val,error_category const & cat) const
```

AST · строки 329–343

```
331 Если ( lc_flags_ == 0 )
333   Возвращает val == 0 && cat.id_ == detail::system_category_id
335 Иначе
335   Если ( lc_flags_ == 1 )
337     Возвращает cat.id_ == detail::interop_category_id && val == value()
339   Иначе
341     Возвращает val == d1_.val_ && cat == *d1_.cat_
```

<a id="sym-1754771"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 350 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator ==(const error_code & lhs,const error_code & rhs)
```

AST · строки 350–368

```
352 Объявляет — bool s1 = lhs.lc_flags_ == 1;
353 Объявляет — bool s2 = rhs.lc_flags_ == 1;
355 Если ( s1 != s2 )
355   Возвращает false
357 Если ( s1 && s2 )
359   Объявляет — std::error_code const& e1 = *reinterpret_cast<std::error_code const*>( lhs.d2_ );
360   Объявляет — std::error_code const& e2 = *reinterpret_cast<std::error_code const*>( rhs.d2_ );
362   Возвращает e1 == e2
364 Иначе
366   Возвращает lhs.value() == rhs.value() && lhs.category() == rhs.category()
```

<a id="sym-1754772"></a>

## boost::system::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 370 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator <(const error_code & lhs,const error_code & rhs)
```

AST · строки 370–389

```
372 Объявляет — bool s1 = lhs.lc_flags_ == 1;
373 Объявляет — bool s2 = rhs.lc_flags_ == 1;
375 Если ( s1 < s2 )
375   Возвращает true
376 Если ( s2 < s1 )
376   Возвращает false
378 Если ( s1 && s2 )
380   Объявляет — std::error_code const& e1 = *reinterpret_cast<std::error_code const*>( lhs.d2_ );
381   Объявляет — std::error_code const& e2 = *reinterpret_cast<std::error_code const*>( rhs.d2_ );
383   Возвращает e1 < e2
385 Иначе
387   Возвращает lhs.category() < rhs.category() || (lhs.category() == rhs.category() && lhs.value() < rhs.value())
```

<a id="sym-1754773"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 391 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator !=(const error_code & lhs,const error_code & rhs)
```

AST · строки 391–394

```
393 Возвращает !( lhs == rhs )
```

<a id="sym-1754774"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 396 · function

```
bool boost::system::operator ==(std::error_code const & lhs,error_code const & rhs)
```

AST · строки 396–399

```
398 Возвращает lhs == static_cast< std::error_code >( rhs )
```

<a id="sym-1754775"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 401 · function

```
bool boost::system::operator ==(error_code const & lhs,std::error_code const & rhs)
```

AST · строки 401–404

```
403 Возвращает static_cast< std::error_code >( lhs ) == rhs
```

<a id="sym-1754776"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 406 · function

```
bool boost::system::operator !=(std::error_code const & lhs,error_code const & rhs)
```

AST · строки 406–409

```
408 Возвращает !( lhs == rhs )
```

<a id="sym-1754777"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 411 · function

```
bool boost::system::operator !=(error_code const & lhs,std::error_code const & rhs)
```

AST · строки 411–414

```
413 Возвращает !( lhs == rhs )
```

<a id="sym-1754778"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 419 · function

```
bool boost::system::operator ==(error_code const & lhs,E rhs)
```

AST · строки 419–422

```
421 Возвращает lhs == make_error_condition( rhs )
```

<a id="sym-1754779"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 425 · function

```
bool boost::system::operator ==(E lhs,error_code const & rhs)
```

AST · строки 425–428

```
427 Возвращает make_error_condition( lhs ) == rhs
```

<a id="sym-1754780"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 431 · function

```
bool boost::system::operator !=(error_code const & lhs,E rhs)
```

AST · строки 431–434

```
433 Возвращает !( lhs == rhs )
```

<a id="sym-1754781"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 437 · function

```
bool boost::system::operator !=(E lhs,error_code const & rhs)
```

AST · строки 437–440

```
439 Возвращает !( lhs == rhs )
```

<a id="sym-1754782"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 445 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator ==(error_code const & lhs,E rhs)
```

AST · строки 445–448

```
447 Возвращает lhs == make_error_code( rhs )
```

<a id="sym-1754783"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 451 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator ==(E lhs,error_code const & rhs)
```

AST · строки 451–454

```
453 Возвращает make_error_code( lhs ) == rhs
```

<a id="sym-1754784"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 457 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator !=(error_code const & lhs,E rhs)
```

AST · строки 457–460

```
459 Возвращает !( lhs == rhs )
```

<a id="sym-1754785"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 463 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator !=(E lhs,error_code const & rhs)
```

AST · строки 463–466

```
465 Возвращает !( lhs == rhs )
```

<a id="sym-1754786"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 470 · function

```
bool boost::system::operator ==(error_code const & lhs,std::error_condition const & rhs)
```

AST · строки 470–473

```
472 Возвращает static_cast< std::error_code >( lhs ) == rhs
```

<a id="sym-1754787"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 475 · function

```
bool boost::system::operator ==(std::error_condition const & lhs,error_code const & rhs)
```

AST · строки 475–478

```
477 Возвращает lhs == static_cast< std::error_code >( rhs )
```

<a id="sym-1754788"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 480 · function

```
bool boost::system::operator !=(error_code const & lhs,std::error_condition const & rhs)
```

AST · строки 480–483

```
482 Возвращает !( lhs == rhs )
```

<a id="sym-1754789"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 485 · function

```
bool boost::system::operator !=(std::error_condition const & lhs,error_code const & rhs)
```

AST · строки 485–488

```
487 Возвращает !( lhs == rhs )
```

<a id="sym-1754790"></a>

## boost::system::error_code::operator std::error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 494 · function

```
boost::system::error_code::operator std::error_code() const
```

Границы Ctags · строки 494–517

```
496 Если ( lc_flags_ == 1 )
498   Возвращает *reinterpret_cast<std::error_code const*>( d2_ )
500 Иначе
500   Если ( lc_flags_ == 0 )
503     Ветка препроцессора — #if defined(BOOST_SYSTEM_AVOID_STD_SYSTEM_CATEGORY)
505       Возвращает std::error_code( 0, boost::system::system_category() )
507       Ветка препроцессора — #else
509         Возвращает std::error_code()
513   Иначе
515     Возвращает std::error_code( d1_.val_, *d1_.cat_ )
```

<a id="sym-1754791"></a>

## boost::system::error_code::operator std::error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 519 · function

```
boost::system::error_code::operator std::error_code()
```

Границы Ctags · строки 519–522

```
521 Возвращает const_cast<error_code const&>( *this )
```

<a id="sym-1754792"></a>

## boost::system::error_code::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 526 · function

```
boost::system::error_code::operator T&()
```

Границы Ctags · строки 526–536

```
528 Если ( lc_flags_ != 1 )
530   Объявляет — std::error_code e2( *this );
531   Операция — ::new( d2_ ) std::error_code( e2 )
532   Записывает в lc_flags_ значение 1
535 Возвращает *reinterpret_cast<std::error_code*>( d2_ )
```

<a id="sym-1754793"></a>

## boost::system::error_code::operator T const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 542 · prototype

```
boost::system::error_code::operator T const&()
```

Явное объявление · строки 542–542

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1754794"></a>

## boost::system::error_code::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 546 · function

```
std::string boost::system::error_code::to_string() const
```

AST · строки 546–564

```
548 Если ( lc_flags_ == 1 )
550   Объявляет — std::error_code const& e2 = *reinterpret_cast<std::error_code const*>( d2_ );
552   Объявляет — std::string r( "std:" );
553   Обновляет r операцией += с e2.category().name()
554   Вызывает detail::append_int( r, e2.value() )
556   Возвращает r
558 Иначе
560   Объявляет — std::string r = category_name();
561   Вызывает detail::append_int( r, value() )
562   Возвращает r
```

<a id="sym-1754795"></a>

## boost::system::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 568 · function

```
std::basic_ostream<Ch,Tr> & boost::system::operator <<(std::basic_ostream<Ch,Tr> & os,error_code const & ec)
```

AST · строки 568–571

```
570 Возвращает os << ec.to_string().c_str()
```

<a id="sym-1754796"></a>

## boost::system::error_code::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 573 · function

```
std::string boost::system::error_code::what() const
```

AST · строки 573–588

```
575 Объявляет — std::string r = message();
577 Обновляет r операцией += с " ["
578 Обновляет r операцией += с to_string()
580 Если ( has_location() )
582   Обновляет r операцией += с " at "
583   Обновляет r операцией += с location().to_string()
586 Обновляет r операцией += с "]"
587 Возвращает r
```

<a id="sym-1754797"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 591 · function

```
bool boost::system::operator ==(const error_code & code,const error_condition & condition)
```

AST · строки 591–601

```
593 Если ( code.lc_flags_ == 1 )
595   Возвращает static_cast<std::error_code>( code ) == static_cast<std::error_condition>( condition )
597 Иначе
599   Возвращает code.category().equivalent( code.value(), condition ) || condition.category().equivalent( code, condition.value() )
```

<a id="sym-1754798"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 603 · function

```
bool boost::system::operator ==(const error_condition & condition,const error_code & code)
```

Результат определяет оператор == для левого операнда code и правого операнда condition.

AST · строки 603–606

```
605 Возвращает code == condition
```

<a id="sym-1754799"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 608 · function

```
bool boost::system::operator !=(const error_code & lhs,const error_condition & rhs)
```

AST · строки 608–611

```
610 Возвращает !( lhs == rhs )
```

<a id="sym-1754800"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 613 · function

```
bool boost::system::operator !=(const error_condition & lhs,const error_code & rhs)
```

AST · строки 613–616

```
615 Возвращает !( lhs == rhs )
```

<a id="sym-1754801"></a>

## boost::system::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_code.hpp, строка 618 · function

```
std::size_t boost::system::hash_value(error_code const & ec)
```

AST · строки 618–649

```
620 Если ( ec.lc_flags_ == 1 )
622   Объявляет — std::error_code const& e2 = *reinterpret_cast<std::error_code const*>( ec.d2_ );
623   Возвращает std::hash<std::error_code>()( e2 )
626 Объявляет — error_category const & cat = ec.category();
628 Объявляет — boost::ulong_long_type id_ = cat.id_;
630 Если ( id_ == 0 )
632   Записывает в id_ значение reinterpret_cast<boost::uintptr_t>( &cat )
635 Объявляет — boost::ulong_long_type hv = ( boost::ulong_long_type( 0xCBF29CE4 ) << 32 ) + 0x84222325;
636 Объявляет — boost::ulong_long_type const prime = ( boost::ulong_long_type( 0x00000100 ) << 32 ) + 0x000001B3;
640 Обновляет hv операцией ^= с id_
641 Обновляет hv операцией *= с prime
645 Обновляет hv операцией ^= с static_cast<unsigned>( ec.value() )
646 Обновляет hv операцией *= с prime
648 Возвращает static_cast<std::size_t>( hv )
```

<a id="sym-1754802"></a>

## boost::system::detail::generic_value_tag::generic_value_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 39 · function

```
BOOST_SYSTEM_CONSTEXPR boost::system::detail::generic_value_tag::generic_value_tag(int v)
```

Границы Ctags · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-1754803"></a>

## boost::system::error_condition::cat_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 53 · function

```
boost::ulong_long_type boost::system::error_condition::cat_id() const
```

Выбирает возвращаемое выражение по условию cat_. При истинном условии вычисляется cat_->id_, при ложном — detail::generic_category_id.

AST · строки 53–56

```
55 Возвращает cat_? cat_->id_: detail::generic_category_id
```

<a id="sym-1754804"></a>

## boost::system::error_condition::error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 62 · function

```
BOOST_SYSTEM_CONSTEXPR boost::system::error_condition::error_condition()
```

Границы Ctags · строки 62–65

```
64 Пустое тело функции.
```

<a id="sym-1754805"></a>

## boost::system::error_condition::error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 67 · function

```
BOOST_SYSTEM_CONSTEXPR boost::system::error_condition::error_condition(int val,const error_category & cat)
```

Границы Ctags · строки 67–70

```
69 Пустое тело функции.
```

<a id="sym-1754806"></a>

## boost::system::error_condition::error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 72 · function

```
BOOST_SYSTEM_CONSTEXPR boost::system::error_condition::error_condition(boost::system::detail::generic_value_tag vt)
```

Границы Ctags · строки 72–75

```
74 Пустое тело функции.
```

<a id="sym-1754807"></a>

## boost::system::error_condition::error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 77 · function

```
BOOST_SYSTEM_CONSTEXPR boost::system::error_condition::error_condition(ErrorConditionEnum e,typename detail::enable_if<is_error_condition_enum<ErrorConditionEnum>::value &&!boost::system::detail::is_same<ErrorConditionEnum,errc::errc_t>::value>::type * =0)
```

AST · строки 77–83

```
82 Записывает в *this значение make_error_condition( e )
```

<a id="sym-1754808"></a>

## boost::system::error_condition::error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 85 · function

```
BOOST_SYSTEM_CONSTEXPR boost::system::error_condition::error_condition(ErrorConditionEnum e,typename detail::enable_if<boost::system::detail::is_same<ErrorConditionEnum,errc::errc_t>::value>::type * =0)
```

Границы Ctags · строки 85–89

```
88 Пустое тело функции.
```

<a id="sym-1754809"></a>

## boost::system::error_condition::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 93 · function

```
BOOST_SYSTEM_CONSTEXPR void boost::system::error_condition::assign(int val,const error_category & cat)
```

AST · строки 93–97

```
95 Записывает в val_ значение val
96 Записывает в cat_ значение &cat
```

<a id="sym-1754810"></a>

## boost::system::error_condition::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 101 · function

```
BOOST_SYSTEM_CONSTEXPR typename detail::enable_if<is_error_condition_enum<ErrorConditionEnum>::value,error_condition>::type & boost::system::error_condition::operator =(ErrorConditionEnum val)
```

AST · строки 101–105

```
103 Записывает в *this значение error_condition( val )
104 Возвращает *this
```

<a id="sym-1754811"></a>

## boost::system::error_condition::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 107 · function

```
BOOST_SYSTEM_CONSTEXPR void boost::system::error_condition::clear()
```

AST · строки 107–111

```
109 Записывает в val_ значение 0
110 Записывает в cat_ значение 0
```

<a id="sym-1754812"></a>

## boost::system::error_condition::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 115 · function

```
BOOST_SYSTEM_CONSTEXPR int boost::system::error_condition::value() const
```

AST · строки 115–118

```
117 Возвращает val_
```

<a id="sym-1754813"></a>

## boost::system::error_condition::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 120 · function

```
BOOST_SYSTEM_CONSTEXPR const error_category & boost::system::error_condition::category() const
```

Границы Ctags · строки 120–123

```
122 Возвращает cat_? *cat_: generic_category()
```

<a id="sym-1754814"></a>

## boost::system::error_condition::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 125 · function

```
std::string boost::system::error_condition::message() const
```

AST · строки 125–135

```
127 Если ( cat_ )
129   Возвращает cat_->message( value() )
131 Иначе
133   Возвращает detail::generic_error_category_message( value() )
```

<a id="sym-1754815"></a>

## boost::system::error_condition::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 137 · function

```
char const * boost::system::error_condition::message(char * buffer,std::size_t len) const
```

AST · строки 137–147

```
139 Если ( cat_ )
141   Возвращает cat_->message( value(), buffer, len )
143 Иначе
145   Возвращает detail::generic_error_category_message( value(), buffer, len )
```

<a id="sym-1754816"></a>

## boost::system::error_condition::failed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 149 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::error_condition::failed() const
```

AST · строки 149–159

```
151 Если ( cat_ )
153   Возвращает detail::failed_impl( val_, *cat_ )
155 Иначе
157   Возвращает val_ != 0
```

<a id="sym-1754817"></a>

## boost::system::error_condition::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 161 · function

```
BOOST_SYSTEM_CONSTEXPR boost::system::error_condition::operator bool() const
```

Возвращает результат failed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 161–164

```
163 Возвращает failed()
```

<a id="sym-1754818"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 170 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator ==(const error_condition & lhs,const error_condition & rhs)
```

AST · строки 170–188

```
172 Если ( lhs.val_ != rhs.val_ )
174   Возвращает false
176 Иначе
176   Если ( lhs.cat_ == 0 )
178     Возвращает rhs.cat_id() == detail::generic_category_id
180   Иначе
180     Если ( rhs.cat_ == 0 )
182       Возвращает lhs.cat_id() == detail::generic_category_id
184     Иначе
186       Возвращает *lhs.cat_ == *rhs.cat_
```

<a id="sym-1754819"></a>

## boost::system::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 190 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator <(const error_condition & lhs,const error_condition & rhs)
```

AST · строки 190–195

```
192 Объявляет — error_category const& lcat = lhs.category();
193 Объявляет — error_category const& rcat = rhs.category();
194 Возвращает lcat < rcat || ( lcat == rcat && lhs.val_ < rhs.val_ )
```

<a id="sym-1754820"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 197 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator !=(const error_condition & lhs,const error_condition & rhs)
```

AST · строки 197–200

```
199 Возвращает !( lhs == rhs )
```

<a id="sym-1754821"></a>

## boost::system::error_condition::operator std::error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 202 · function

```
boost::system::error_condition::operator std::error_condition() const
```

Границы Ctags · строки 202–221

```
205 Ветка препроцессора — #if defined(BOOST_SYSTEM_AVOID_STD_GENERIC_CATEGORY)
207   Возвращает std::error_condition( value(), category() )
209   Ветка препроцессора — #else
211     Если ( cat_ )
213       Возвращает std::error_condition( val_, *cat_ )
215     Иначе
217       Возвращает std::error_condition( val_, std::generic_category() )
```

<a id="sym-1754822"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 223 · function

```
bool boost::system::operator ==(std::error_code const & lhs,error_condition const & rhs)
```

AST · строки 223–226

```
225 Возвращает lhs == static_cast< std::error_condition >( rhs )
```

<a id="sym-1754823"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 228 · function

```
bool boost::system::operator ==(error_condition const & lhs,std::error_code const & rhs)
```

AST · строки 228–231

```
230 Возвращает static_cast< std::error_condition >( lhs ) == rhs
```

<a id="sym-1754824"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 233 · function

```
bool boost::system::operator !=(std::error_code const & lhs,error_condition const & rhs)
```

AST · строки 233–236

```
235 Возвращает !( lhs == rhs )
```

<a id="sym-1754825"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 238 · function

```
bool boost::system::operator !=(error_condition const & lhs,std::error_code const & rhs)
```

AST · строки 238–241

```
240 Возвращает !( lhs == rhs )
```

<a id="sym-1754826"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 246 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator ==(error_condition const & lhs,E rhs)
```

AST · строки 246–249

```
248 Возвращает lhs == make_error_condition( rhs )
```

<a id="sym-1754827"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 252 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator ==(E lhs,error_condition const & rhs)
```

AST · строки 252–255

```
254 Возвращает make_error_condition( lhs ) == rhs
```

<a id="sym-1754828"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 258 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator !=(error_condition const & lhs,E rhs)
```

AST · строки 258–261

```
260 Возвращает !( lhs == rhs )
```

<a id="sym-1754829"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 264 · function

```
BOOST_SYSTEM_CONSTEXPR bool boost::system::operator !=(E lhs,error_condition const & rhs)
```

AST · строки 264–267

```
266 Возвращает !( lhs == rhs )
```

<a id="sym-1754830"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 272 · function

```
bool boost::system::operator ==(error_condition const & lhs,E rhs)
```

AST · строки 272–275

```
274 Возвращает lhs == make_error_code( rhs )
```

<a id="sym-1754831"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 278 · function

```
bool boost::system::operator ==(E lhs,error_condition const & rhs)
```

AST · строки 278–281

```
280 Возвращает make_error_code( lhs ) == rhs
```

<a id="sym-1754832"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 284 · function

```
bool boost::system::operator !=(error_condition const & lhs,E rhs)
```

AST · строки 284–287

```
286 Возвращает !( lhs == rhs )
```

<a id="sym-1754833"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 290 · function

```
bool boost::system::operator !=(E lhs,error_condition const & rhs)
```

AST · строки 290–293

```
292 Возвращает !( lhs == rhs )
```

<a id="sym-1754834"></a>

## boost::system::error_condition::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 295 · function

```
std::string boost::system::error_condition::to_string() const
```

AST · строки 295–311

```
297 Объявляет — std::string r( "cond:" );
299 Если ( cat_ )
301   Обновляет r операцией += с cat_->name()
303 Иначе
305   Обновляет r операцией += с "generic"
308 Вызывает detail::append_int( r, value() )
310 Возвращает r
```

<a id="sym-1754835"></a>

## boost::system::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/error_condition.hpp, строка 315 · function

```
std::basic_ostream<Ch,Tr> & boost::system::operator <<(std::basic_ostream<Ch,Tr> & os,error_condition const & en)
```

AST · строки 315–319

```
317 Операция — os << en.to_string()
318 Возвращает os
```

<a id="sym-1754836"></a>

## boost::system::detail::generic_error_category::generic_error_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/generic_category.hpp, строка 38 · function

```
BOOST_SYSTEM_CONSTEXPR boost::system::detail::generic_error_category::generic_error_category()
```

Границы Ctags · строки 38–41

```
40 Пустое тело функции.
```

<a id="sym-1754837"></a>

## boost::system::detail::generic_error_category::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/generic_category.hpp, строка 43 · function

```
const char * boost::system::detail::generic_error_category::name() const
```

AST · строки 43–46

```
45 Возвращает "generic"
```

<a id="sym-1754838"></a>

## boost::system::detail::generic_error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/generic_category.hpp, строка 48 · prototype

```
std::string boost::system::detail::generic_error_category::message(int ev) const
```

[Разбор связанной реализации](symbols-1755.md#sym-1754841)

<a id="sym-1754839"></a>

## boost::system::detail::generic_error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/generic_category.hpp, строка 49 · prototype

```
char const * boost::system::detail::generic_error_category::message(int ev,char * buffer,std::size_t len) const
```

[Разбор связанной реализации](symbols-1755.md#sym-1754840)

<a id="sym-1754840"></a>

## boost::system::detail::generic_error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/generic_category.hpp, строка 58 · function

```
char const * boost::system::detail::generic_error_category::message(int ev,char * buffer,std::size_t len) const
```

Возвращает результат generic_error_category_message с аргументами  ev, buffer, len . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает generic_error_category_message( ev, buffer, len )
```

<a id="sym-1754841"></a>

## boost::system::detail::generic_error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/generic_category.hpp, строка 63 · function

```
std::string boost::system::detail::generic_error_category::message(int ev) const
```

Возвращает результат generic_error_category_message с аргументами  ev . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает generic_error_category_message( ev )
```

<a id="sym-1754842"></a>

## boost::system::generic_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/generic_category.hpp, строка 89 · function

```
error_category const & boost::system::generic_category()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_SYSTEM_DETAIL_GENERIC_CATEGORY_HPP_INCLUDED
#if defined(BOOST_SYSTEM_HAS_CONSTEXPR)
```

Границы Ctags · строки 89–92

```
91 Возвращает detail::generic_cat_holder<void>::instance
```

<a id="sym-1754843"></a>

## boost::system::generic_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/generic_category.hpp, строка 97 · prototype

```
error_category const & boost::system::generic_category()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1755.md#sym-1754842) · [вариант 2](symbols-1755.md#sym-1754844)

Употребления имени в той же области · [строка 112](symbols-1755.md#sym-1754845) · [строка 113](symbols-1755.md#sym-1754846)

<a id="sym-1754844"></a>

## boost::system::generic_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/generic_category.hpp, строка 100 · function

```
error_category const & boost::system::generic_category()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_SYSTEM_DETAIL_GENERIC_CATEGORY_HPP_INCLUDED
#if defined(BOOST_SYSTEM_HAS_CONSTEXPR) → #else // #if defined(BOOST_SYSTEM_HAS_CONSTEXPR)
```

Границы Ctags · строки 100–104

```
102 Объявляет — static const detail::generic_error_category instance;
103 Возвращает instance
```

<a id="sym-1754845"></a>

## boost::system::get_generic_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/generic_category.hpp, строка 112 · function

```
BOOST_SYSTEM_DEPRECATED ("please use generic_category()")const error_category & boost::system::get_generic_category()
```

Возвращает результат generic_category без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 112–112

```
112 Возвращает generic_category()
```

<a id="sym-1754846"></a>

## boost::system::get_posix_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/generic_category.hpp, строка 113 · function

```
BOOST_SYSTEM_DEPRECATED ("please use generic_category()")const error_category & boost::system::get_posix_category()
```

Возвращает результат generic_category без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 113–113

```
113 Возвращает generic_category()
```

<a id="sym-1754847"></a>

## boost::system::detail::strerror_r_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/generic_category_message.hpp, строка 30 · function

```
char const * boost::system::detail::strerror_r_helper(char const * r,char const *)
```

AST · строки 30–33

```
32 Возвращает r
```

<a id="sym-1754848"></a>

## boost::system::detail::strerror_r_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/generic_category_message.hpp, строка 35 · function

```
char const * boost::system::detail::strerror_r_helper(int r,char const * buffer)
```

AST · строки 35–38

```
37 Возвращает r == 0? buffer: "Unknown error"
```

<a id="sym-1754849"></a>

## boost::system::detail::generic_error_category_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/generic_category_message.hpp, строка 40 · function

```
char const * boost::system::detail::generic_error_category_message(int ev,char * buffer,std::size_t len)
```

AST · строки 40–55

```
42 Если ( buffer != nullptr )
44   Возвращает strerror_r_helper( strerror_r( ev, buffer, len ), buffer )
46 Иначе
50   Объявляет — char tmp[ 1 ] = {};
51   Объявляет — char const* r = strerror_r_helper( strerror_r( ev, tmp, 0 ), buffer );
53   Возвращает r == tmp? nullptr: r
```

<a id="sym-1754850"></a>

## boost::system::detail::generic_error_category_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/generic_category_message.hpp, строка 57 · function

```
std::string boost::system::detail::generic_error_category_message(int ev)
```

AST · строки 57–61

```
59 Объявляет — char buffer[ 128 ];
60 Возвращает generic_error_category_message( ev, buffer, sizeof( buffer ) )
```

<a id="sym-1754851"></a>

## boost::system::detail::interop_error_category::interop_error_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/interop_category.hpp, строка 38 · function

```
BOOST_SYSTEM_CONSTEXPR boost::system::detail::interop_error_category::interop_error_category()
```

Границы Ctags · строки 38–41

```
40 Пустое тело функции.
```

<a id="sym-1754852"></a>

## boost::system::detail::interop_error_category::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/interop_category.hpp, строка 43 · function

```
const char * boost::system::detail::interop_error_category::name() const
```

AST · строки 43–46

```
45 Возвращает "std:unknown"
```

<a id="sym-1754853"></a>

## boost::system::detail::interop_error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/interop_category.hpp, строка 48 · prototype

```
std::string boost::system::detail::interop_error_category::message(int ev) const
```

[Разбор связанной реализации](symbols-1755.md#sym-1754856)

<a id="sym-1754854"></a>

## boost::system::detail::interop_error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/interop_category.hpp, строка 49 · prototype

```
char const * boost::system::detail::interop_error_category::message(int ev,char * buffer,std::size_t len) const
```

[Разбор связанной реализации](symbols-1755.md#sym-1754855)

<a id="sym-1754855"></a>

## boost::system::detail::interop_error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/interop_category.hpp, строка 56 · function

```
char const * boost::system::detail::interop_error_category::message(int ev,char * buffer,std::size_t len) const
```

AST · строки 56–60

```
58 Вызывает detail::snprintf( buffer, len, "Unknown interop error %d", ev )
59 Возвращает buffer
```

<a id="sym-1754856"></a>

## boost::system::detail::interop_error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/interop_category.hpp, строка 62 · function

```
std::string boost::system::detail::interop_error_category::message(int ev) const
```

AST · строки 62–66

```
64 Объявляет — char buffer[ 48 ];
65 Возвращает message( ev, buffer, sizeof( buffer ) )
```

<a id="sym-1754857"></a>

## boost::system::detail::interop_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/interop_category.hpp, строка 82 · function

```
error_category const & boost::system::detail::interop_category()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_SYSTEM_DETAIL_INTEROP_CATEGORY_HPP_INCLUDED
#if defined(BOOST_SYSTEM_HAS_CONSTEXPR)
```

Границы Ctags · строки 82–85

```
84 Возвращает interop_cat_holder<void>::instance
```

<a id="sym-1754858"></a>

## boost::system::detail::interop_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/interop_category.hpp, строка 90 · prototype

```
error_category const & boost::system::detail::interop_category()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1755.md#sym-1754857) · [вариант 2](symbols-1755.md#sym-1754859)

<a id="sym-1754859"></a>

## boost::system::detail::interop_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/interop_category.hpp, строка 93 · function

```
error_category const & boost::system::detail::interop_category()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_SYSTEM_DETAIL_INTEROP_CATEGORY_HPP_INCLUDED
#if defined(BOOST_SYSTEM_HAS_CONSTEXPR) → #else // #if defined(BOOST_SYSTEM_HAS_CONSTEXPR)
```

Границы Ctags · строки 93–97

```
95 Объявляет — static const detail::interop_error_category instance;
96 Возвращает instance
```

<a id="sym-1754860"></a>

## boost::system::detail::mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/mutex.hpp, строка 21 · function

```
void boost::system::detail::mutex::lock()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1754861"></a>

## boost::system::detail::mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/mutex.hpp, строка 25 · function

```
void boost::system::detail::mutex::unlock()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-1754862"></a>

## boost::system::detail::lock_guard::lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/mutex.hpp, строка 108 · prototype

```
boost::system::detail::lock_guard::lock_guard(lock_guard const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1754863"></a>

## boost::system::detail::lock_guard::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/mutex.hpp, строка 109 · prototype

```
lock_guard & boost::system::detail::lock_guard::operator =(lock_guard const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1754864"></a>

## boost::system::detail::lock_guard::lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/mutex.hpp, строка 113 · function

```
boost::system::detail::lock_guard::lock_guard(Mtx & mtx)
```

AST · строки 113–116

```
113 Инициализирует — : mtx_( mtx )
115 Вызывает mtx_.lock()
```

<a id="sym-1754865"></a>

## boost::system::detail::lock_guard::~lock_guard

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/mutex.hpp, строка 118 · function

```
boost::system::detail::lock_guard::~lock_guard()
```

Передаёт управление mtx_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает mtx_.unlock()
```

<a id="sym-1754866"></a>

## boost::system::detail::std_category::original_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/std_category.hpp, строка 38 · function

```
boost::system::error_category const & boost::system::detail::std_category::original_category() const
```

Границы Ctags · строки 38–41

```
40 Возвращает *pc_
```

<a id="sym-1754867"></a>

## boost::system::detail::std_category::std_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/std_category.hpp, строка 46 · function

```
boost::system::detail::std_category::std_category(boost::system::error_category const * pc,id_wrapper<Id>)
```

AST · строки 46–57

```
46 Инициализирует — : pc_( pc )
48 Ветка препроцессора — #if defined(_MSC_VER) && defined(_CPPLIB_VER) && _MSC_VER >= 1900 && _MSC_VER < 2000
54   Операция — static_assert( Id == 0, "This constructor should only be called with Id == 0 under MS STL 14.0+" );
```

<a id="sym-1754868"></a>

## boost::system::detail::std_category::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/std_category.hpp, строка 59 · function

```
const char * boost::system::detail::std_category::name() const
```

Возвращает результат pc_->name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает pc_->name()
```

<a id="sym-1754869"></a>

## boost::system::detail::std_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/std_category.hpp, строка 64 · function

```
std::string boost::system::detail::std_category::message(int ev) const
```

Возвращает результат pc_->message с аргументами  ev . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает pc_->message( ev )
```

<a id="sym-1754870"></a>

## boost::system::detail::std_category::default_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/std_category.hpp, строка 69 · function

```
std::error_condition boost::system::detail::std_category::default_error_condition(int ev) const
```

Возвращает результат pc_->default_error_condition с аргументами  ev . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает pc_->default_error_condition( ev )
```

<a id="sym-1754871"></a>

## boost::system::detail::std_category::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/std_category.hpp, строка 74 · prototype

```
bool boost::system::detail::std_category::equivalent(int code,const std::error_condition & condition) const
```

[Разбор связанной реализации](symbols-1755.md#sym-1754873)

<a id="sym-1754872"></a>

## boost::system::detail::std_category::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/std_category.hpp, строка 75 · prototype

```
bool boost::system::detail::std_category::equivalent(const std::error_code & code,int condition) const
```

[Разбор связанной реализации](symbols-1755.md#sym-1754874)

<a id="sym-1754873"></a>

## boost::system::detail::std_category::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/std_category_impl.hpp, строка 29 · function

```
bool boost::system::detail::std_category::equivalent(int code,const std::error_condition & condition) const
```

AST с фрагментами · строки 29–56

```
31 Если ( condition.category() == *this )
33   Объявляет — boost::system::error_condition bn( condition.value(), *pc_ );
34   Возвращает pc_->equivalent( code, bn )
36 Иначе
36   Если ( condition.category() == std::generic_category() || condition.category() == boost::system::generic_category() )
38     Объявляет — boost::system::error_condition bn( condition.value(), boost::system::generic_category() );
39     Возвращает pc_->equivalent( code, bn )
42 Ветка препроцессора — #ifndef BOOST_NO_RTTI
44   Вложенное определение — else if( std_category const* pc2 = dynamic_cast< std_category const* >( &condition.category() ) )
52 Операция — else { return default_error_condition( code ) == condition; }
```

<a id="sym-1754874"></a>

## boost::system::detail::std_category::equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/std_category_impl.hpp, строка 58 · function

```
bool boost::system::detail::std_category::equivalent(const std::error_code & code,int condition) const
```

AST с фрагментами · строки 58–89

```
60 Если ( code.category() == *this )
62   Объявляет — boost::system::error_code bc( code.value(), *pc_ );
63   Возвращает pc_->equivalent( bc, condition )
65 Иначе
65   Если ( code.category() == std::generic_category() || code.category() == boost::system::generic_category() )
67     Объявляет — boost::system::error_code bc( code.value(), boost::system::generic_category() );
68     Возвращает pc_->equivalent( bc, condition )
71 Ветка препроцессора — #ifndef BOOST_NO_RTTI
73   Вложенное определение — else if( std_category const* pc2 = dynamic_cast< std_category const* >( &code.category() ) )
81 Объявляет — else if( *pc_ == boost::system::generic_category() )
83 Возвращает std::generic_category().equivalent( code, condition )
85 Операция — else { return false; }
```

<a id="sym-1754875"></a>

## boost::system::detail::system_error_category::system_error_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category.hpp, строка 37 · function

```
BOOST_SYSTEM_CONSTEXPR boost::system::detail::system_error_category::system_error_category()
```

Границы Ctags · строки 37–40

```
39 Пустое тело функции.
```

<a id="sym-1754876"></a>

## boost::system::detail::system_error_category::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category.hpp, строка 42 · function

```
const char * boost::system::detail::system_error_category::name() const
```

AST · строки 42–45

```
44 Возвращает "system"
```

<a id="sym-1754877"></a>

## boost::system::detail::system_error_category::default_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category.hpp, строка 47 · prototype

```
error_condition boost::system::detail::system_error_category::default_error_condition(int ev) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1755.md#sym-1754885) · [вариант 2](symbols-1755.md#sym-1754886)

<a id="sym-1754878"></a>

## boost::system::detail::system_error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category.hpp, строка 49 · prototype

```
std::string boost::system::detail::system_error_category::message(int ev) const
```

[Разбор связанной реализации](symbols-1755.md#sym-1754887)

<a id="sym-1754879"></a>

## boost::system::detail::system_error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category.hpp, строка 50 · prototype

```
char const * boost::system::detail::system_error_category::message(int ev,char * buffer,std::size_t len) const
```

[Разбор связанной реализации](symbols-1755.md#sym-1754888)

<a id="sym-1754880"></a>

## boost::system::system_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category.hpp, строка 78 · function

```
error_category const & boost::system::system_category()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_SYSTEM_DETAIL_SYSTEM_CATEGORY_HPP_INCLUDED
#if defined(BOOST_SYSTEM_HAS_CONSTEXPR)
```

Границы Ctags · строки 78–81

```
80 Возвращает detail::system_cat_holder<void>::instance
```

<a id="sym-1754881"></a>

## boost::system::system_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category.hpp, строка 86 · prototype

```
error_category const & boost::system::system_category()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1755.md#sym-1754880) · [вариант 2](symbols-1755.md#sym-1754882)

Употребления имени в той же области · [строка 259](symbols-1617.md#sym-1616206) · [строка 101](symbols-1755.md#sym-1754883)

<a id="sym-1754882"></a>

## boost::system::system_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category.hpp, строка 89 · function

```
error_category const & boost::system::system_category()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_SYSTEM_DETAIL_SYSTEM_CATEGORY_HPP_INCLUDED
#if defined(BOOST_SYSTEM_HAS_CONSTEXPR) → #else // #if defined(BOOST_SYSTEM_HAS_CONSTEXPR)
```

Границы Ctags · строки 89–93

```
91 Объявляет — static const detail::system_error_category instance;
92 Возвращает instance
```

<a id="sym-1754883"></a>

## boost::system::get_system_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category.hpp, строка 101 · function

```
BOOST_SYSTEM_DEPRECATED ("please use system_category()")const error_category & boost::system::get_system_category()
```

Возвращает результат system_category без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101–101

```
101 Возвращает system_category()
```

<a id="sym-1754884"></a>

## boost::system::detail::system_category_condition_win32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category_condition_win32.hpp, строка 28 · function

```
int boost::system::detail::system_category_condition_win32(int ev)
```

AST · строки 28–149

```
34 Операция — #define BOOST_SYSTEM_FAILED(hr) ((hr) < 0)
35 Операция — #define BOOST_SYSTEM_HRESULT_FACILITY(hr) (((hr) >> 16) & 0x1fff)
36 Операция — #define BOOST_SYSTEM_HRESULT_CODE(hr) ((hr) & 0xFFFF)
37 Операция — #define BOOST_SYSTEM_FACILITY_WIN32 7
39 Если ( BOOST_SYSTEM_FAILED( ev ) && BOOST_SYSTEM_HRESULT_FACILITY( ev ) == BOOST_SYSTEM_FACILITY_WIN32 )
41   Записывает в ev значение BOOST_SYSTEM_HRESULT_CODE( ev )
44 Операция — #undef BOOST_SYSTEM_FAILED
45 Операция — #undef BOOST_SYSTEM_HRESULT_FACILITY
46 Операция — #undef BOOST_SYSTEM_HRESULT_CODE
47 Операция — #undef BOOST_SYSTEM_FACILITY_WIN32
49 Объявляет — using namespace boost::winapi;
50 Объявляет — using namespace errc;
55 Выбор ветви — switch ( ev )
57   Ветка 0
57     Возвращает success
59   Ветка ERROR_ACCESS_DENIED_
59     Возвращает permission_denied
60   Ветка ERROR_ALREADY_EXISTS_
60     Возвращает file_exists
61   Ветка ERROR_BAD_NETPATH_
61     Возвращает no_such_file_or_directory
62   Ветка ERROR_BAD_NET_NAME_
62     Возвращает no_such_file_or_directory
63   Ветка ERROR_BAD_UNIT_
63     Возвращает no_such_device
64   Ветка ERROR_BROKEN_PIPE_
64     Возвращает broken_pipe
65   Ветка ERROR_BUFFER_OVERFLOW_
65     Возвращает filename_too_long
66   Ветка ERROR_BUSY_
66     Возвращает device_or_resource_busy
67   Ветка ERROR_BUSY_DRIVE_
67     Возвращает device_or_resource_busy
68   Ветка ERROR_CANNOT_MAKE_
68     Возвращает permission_denied
69   Ветка ERROR_CANTOPEN_
69     Возвращает io_error
70   Ветка ERROR_CANTREAD_
70     Возвращает io_error
71   Ветка ERROR_CANTWRITE_
71     Возвращает io_error
72   Ветка ERROR_CONNECTION_ABORTED_
72     Возвращает connection_aborted
73   Ветка ERROR_CURRENT_DIRECTORY_
73     Возвращает permission_denied
74   Ветка ERROR_DEV_NOT_EXIST_
74     Возвращает no_such_device
75   Ветка ERROR_DEVICE_IN_USE_
75     Возвращает device_or_resource_busy
76   Ветка ERROR_DIR_NOT_EMPTY_
76     Возвращает directory_not_empty
77   Ветка ERROR_DIRECTORY_
77     Возвращает invalid_argument
78   Ветка ERROR_DISK_FULL_
78     Возвращает no_space_on_device
79   Ветка ERROR_FILENAME_EXCED_RANGE_
79     Возвращает filename_too_long
80   Ветка ERROR_FILE_EXISTS_
80     Возвращает file_exists
81   Ветка ERROR_FILE_NOT_FOUND_
81     Возвращает no_such_file_or_directory
82   Ветка ERROR_HANDLE_DISK_FULL_
82     Возвращает no_space_on_device
83   Ветка ERROR_INVALID_ACCESS_
83     Возвращает permission_denied
84   Ветка ERROR_INVALID_DRIVE_
84     Возвращает no_such_device
85   Ветка ERROR_INVALID_FUNCTION_
85     Возвращает function_not_supported
86   Ветка ERROR_INVALID_HANDLE_
86     Возвращает invalid_argument
87   Ветка ERROR_INVALID_NAME_
87     Возвращает no_such_file_or_directory
88   Ветка ERROR_INVALID_PARAMETER_
88     Возвращает invalid_argument
89   Ветка ERROR_LOCK_VIOLATION_
89     Возвращает no_lock_available
90   Ветка ERROR_LOCKED_
90     Возвращает no_lock_available
91   Ветка ERROR_NEGATIVE_SEEK_
91     Возвращает invalid_argument
92   Ветка ERROR_NOACCESS_
92     Возвращает permission_denied
93   Ветка ERROR_NOT_ENOUGH_MEMORY_
93     Возвращает not_enough_memory
94   Ветка ERROR_NOT_READY_
94     Возвращает resource_unavailable_try_again
95   Ветка ERROR_NOT_SAME_DEVICE_
95     Возвращает cross_device_link
96   Ветка ERROR_OPEN_FAILED_
96     Возвращает io_error
97   Ветка ERROR_OPEN_FILES_
97     Возвращает device_or_resource_busy
98   Ветка ERROR_OPERATION_ABORTED_
98     Возвращает operation_canceled
99   Ветка ERROR_OUTOFMEMORY_
99     Возвращает not_enough_memory
100   Ветка ERROR_PATH_NOT_FOUND_
100     Возвращает no_such_file_or_directory
101   Ветка ERROR_READ_FAULT_
101     Возвращает io_error
102   Ветка ERROR_REPARSE_TAG_INVALID_
102     Возвращает invalid_argument
103   Ветка ERROR_RETRY_
103     Возвращает resource_unavailable_try_again
104   Ветка ERROR_SEEK_
104     Возвращает io_error
105   Ветка ERROR_SEM_TIMEOUT_
105     Возвращает timed_out
106   Ветка ERROR_SHARING_VIOLATION_
106     Возвращает permission_denied
107   Ветка ERROR_NOT_SUPPORTED_
107     Возвращает not_supported
108   Ветка ERROR_TIMEOUT_
108     Возвращает timed_out
109   Ветка ERROR_TOO_MANY_OPEN_FILES_
109     Возвращает too_many_files_open
110   Ветка ERROR_WRITE_FAULT_
110     Возвращает io_error
111   Ветка ERROR_WRITE_PROTECT_
111     Возвращает permission_denied
113   Ветка 258
113     Возвращает timed_out
115   Ветка WSAEACCES_
115     Возвращает permission_denied
116   Ветка WSAEADDRINUSE_
116     Возвращает address_in_use
117   Ветка WSAEADDRNOTAVAIL_
117     Возвращает address_not_available
118   Ветка WSAEAFNOSUPPORT_
118     Возвращает address_family_not_supported
119   Ветка WSAEALREADY_
119     Возвращает connection_already_in_progress
120   Ветка WSAEBADF_
120     Возвращает bad_file_descriptor
121   Ветка WSAECONNABORTED_
121     Возвращает connection_aborted
122   Ветка WSAECONNREFUSED_
122     Возвращает connection_refused
123   Ветка WSAECONNRESET_
123     Возвращает connection_reset
124   Ветка WSAEDESTADDRREQ_
124     Возвращает destination_address_required
125   Ветка WSAEFAULT_
125     Возвращает bad_address
126   Ветка WSAEHOSTUNREACH_
126     Возвращает host_unreachable
127   Ветка WSAEINPROGRESS_
127     Возвращает operation_in_progress
128   Ветка WSAEINTR_
128     Возвращает interrupted
129   Ветка WSAEINVAL_
129     Возвращает invalid_argument
130   Ветка WSAEISCONN_
130     Возвращает already_connected
131   Ветка WSAEMFILE_
131     Возвращает too_many_files_open
132   Ветка WSAEMSGSIZE_
132     Возвращает message_size
133   Ветка WSAENAMETOOLONG_
133     Возвращает filename_too_long
134   Ветка WSAENETDOWN_
134     Возвращает network_down
135   Ветка WSAENETRESET_
135     Возвращает network_reset
136   Ветка WSAENETUNREACH_
136     Возвращает network_unreachable
137   Ветка WSAENOBUFS_
137     Возвращает no_buffer_space
138   Ветка WSAENOPROTOOPT_
138     Возвращает no_protocol_option
139   Ветка WSAENOTCONN_
139     Возвращает not_connected
140   Ветка WSAENOTSOCK_
140     Возвращает not_a_socket
141   Ветка WSAEOPNOTSUPP_
141     Возвращает operation_not_supported
142   Ветка WSAEPROTONOSUPPORT_
142     Возвращает protocol_not_supported
143   Ветка WSAEPROTOTYPE_
143     Возвращает wrong_protocol_type
144   Ветка WSAETIMEDOUT_
144     Возвращает timed_out
145   Ветка WSAEWOULDBLOCK_
145     Возвращает operation_would_block
147   Ветка default
147     Возвращает -1
```

<a id="sym-1754885"></a>

## boost::system::detail::system_error_category::default_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category_impl.hpp, строка 28 · function

```
boost::system::error_condition boost::system::detail::system_error_category::default_error_condition(int ev) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_SYSTEM_DETAIL_SYSTEM_CATEGORY_IMPL_HPP_INCLUDED
#if defined(BOOST_WINDOWS_API)
```

Границы Ctags · строки 28–40

```
30 Объявляет — int e2 = system_category_condition_win32( ev );
32 Если ( e2 == -1 )
34   Возвращает error_condition( ev, *this )
36 Иначе
38   Возвращает error_condition( boost::system::detail::generic_value_tag( e2 ) )
```

<a id="sym-1754886"></a>

## boost::system::detail::system_error_category::default_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category_impl.hpp, строка 44 · function

```
boost::system::error_condition boost::system::detail::system_error_category::default_error_condition(int ev) const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_SYSTEM_DETAIL_SYSTEM_CATEGORY_IMPL_HPP_INCLUDED
#if defined(BOOST_WINDOWS_API) → #else // #if defined(BOOST_WINDOWS_API)
```

Границы Ctags · строки 44–47

```
46 Возвращает error_condition( boost::system::detail::generic_value_tag( ev ) )
```

<a id="sym-1754887"></a>

## boost::system::detail::system_error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category_impl.hpp, строка 51 · function

```
std::string boost::system::detail::system_error_category::message(int ev) const
```

Возвращает результат system_error_category_message с аргументами  ev . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 51–54

```
53 Возвращает system_error_category_message( ev )
```

<a id="sym-1754888"></a>

## boost::system::detail::system_error_category::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category_impl.hpp, строка 56 · function

```
char const * boost::system::detail::system_error_category::message(int ev,char * buffer,std::size_t len) const
```

Возвращает результат system_error_category_message с аргументами  ev, buffer, len . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56–59

```
58 Возвращает system_error_category_message( ev, buffer, len )
```

<a id="sym-1754889"></a>

## boost::system::detail::system_error_category_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category_message.hpp, строка 30 · function

```
std::string boost::system::detail::system_error_category_message(int ev)
```

Возвращает результат system_category_message_win32 с аргументами  ev . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает system_category_message_win32( ev )
```

<a id="sym-1754890"></a>

## boost::system::detail::system_error_category_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category_message.hpp, строка 35 · function

```
char const * boost::system::detail::system_error_category_message(int ev,char * buffer,std::size_t len)
```

Возвращает результат system_category_message_win32 с аргументами  ev, buffer, len . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает system_category_message_win32( ev, buffer, len )
```

<a id="sym-1754891"></a>

## boost::system::detail::system_error_category_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category_message.hpp, строка 55 · function

```
std::string boost::system::detail::system_error_category_message(int ev)
```

Возвращает результат generic_error_category_message с аргументами  ev . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает generic_error_category_message( ev )
```

<a id="sym-1754892"></a>

## boost::system::detail::system_error_category_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category_message.hpp, строка 60 · function

```
char const * boost::system::detail::system_error_category_message(int ev,char * buffer,std::size_t len)
```

Возвращает результат generic_error_category_message с аргументами  ev, buffer, len . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает generic_error_category_message( ev, buffer, len )
```

<a id="sym-1754893"></a>

## boost::system::detail::unknown_message_win32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category_message_win32.hpp, строка 31 · function

```
char const * boost::system::detail::unknown_message_win32(int ev,char * buffer,std::size_t len)
```

AST · строки 31–35

```
33 Вызывает detail::snprintf( buffer, len, "Unknown error (%d)", ev )
34 Возвращает buffer
```

<a id="sym-1754894"></a>

## boost::system::detail::message_cp_win32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category_message_win32.hpp, строка 37 · function

```
boost::winapi::UINT_ boost::system::detail::message_cp_win32()
```

AST · строки 37–48

```
39 Ветка препроцессора — #if defined(BOOST_SYSTEM_USE_UTF8)
41   Возвращает boost::winapi::CP_UTF8_
43   Ветка препроцессора — #else
45     Возвращает boost::winapi::CP_ACP_
```

<a id="sym-1754895"></a>

## boost::system::detail::system_category_message_win32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category_message_win32.hpp, строка 50 · function

```
char const * boost::system::detail::system_category_message_win32(int ev,char * buffer,std::size_t len)
```

AST с фрагментами · строки 50–128

```
52 Если ( len == 0 )
54   Возвращает buffer
57 Если ( len == 1 )
59   Записывает в buffer[0] значение 0
60   Возвращает buffer
63 Объявляет — boost::winapi::UINT_ const code_page = message_cp_win32();
65 Объявляет — int r = 0;
67 Ветка препроцессора — #if !defined(BOOST_NO_ANSI_APIS)
69   Если ( code_page == boost::winapi::CP_ACP_ )
71     Объявляет — using namespace boost::winapi;
73     Объявляет — DWORD_ retval = boost::winapi::FormatMessageA( FORMAT_MESSAGE_FROM_SYSTEM_ | FORMAT_MESSAGE_IGNORE_INSERTS_, NULL, static_cast<DWORD_>(ev), MAKELANGID_( LANG_NEUTRAL_, SUBLANG_DEFAULT_ ), // Default language buffer, static_cast<DWORD_>( len ), NULL );
83     Записывает в r значение static_cast<int>( retval )
85   Фрагмент с неоднозначным синтаксисом — else
90 Объявляет — using namespace boost::winapi;
92 Объявляет — wchar_t * lpMsgBuf = 0;
94 Объявляет — DWORD_ retval = boost::winapi::FormatMessageW( FORMAT_MESSAGE_ALLOCATE_BUFFER_ | FORMAT_MESSAGE_FROM_SYSTEM_ | FORMAT_MESSAGE_IGNORE_INSERTS_, NULL, static_cast<DWORD_>(ev), MAKELANGID_( LANG_NEUTRAL_, SUBLANG_DEFAULT_ ), // Default language (LPWSTR_) &lpMsgBuf, 0, NULL );
104 Если ( retval != 0 )
106   Записывает в r значение boost::winapi::WideCharToMultiByte( code_page, 0, lpMsgBuf, -1, buffer, static_cast<int>( len ), NULL, NULL )
107   Вызывает boost::winapi::LocalFree( lpMsgBuf )
108   Если ( r != 0 )
108     Операция — --r
112 Если ( r == 0 )
114   Возвращает unknown_message_win32( ev, buffer, len )
117 Цикл с условием — while( r > 0 && ( buffer[ r-1 ] == '\n' || buffer[ r-1 ] == '\r' ) )
119   Записывает в buffer[ --r ] значение 0
122 Если ( r > 0 && buffer[ r-1 ] == '.' )
124   Записывает в buffer[ --r ] значение 0
127 Возвращает buffer
```

<a id="sym-1754896"></a>

## boost::system::detail::local_free::~local_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category_message_win32.hpp, строка 134 · function

```
boost::system::detail::local_free::~local_free()
```

Передаёт управление boost::winapi::LocalFree с аргументами  p_ . Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает boost::winapi::LocalFree( p_ )
```

<a id="sym-1754897"></a>

## boost::system::detail::unknown_message_win32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category_message_win32.hpp, строка 140 · function

```
std::string boost::system::detail::unknown_message_win32(int ev)
```

AST · строки 140–144

```
142 Объявляет — char buffer[ 38 ];
143 Возвращает unknown_message_win32( ev, buffer, sizeof( buffer ) )
```

<a id="sym-1754898"></a>

## boost::system::detail::system_category_message_win32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/system_category_message_win32.hpp, строка 146 · function

```
std::string boost::system::detail::system_category_message_win32(int ev)
```

AST · строки 146–203

```
148 Объявляет — using namespace boost::winapi;
150 Объявляет — wchar_t * lpMsgBuf = 0;
152 Объявляет — DWORD_ retval = boost::winapi::FormatMessageW( FORMAT_MESSAGE_ALLOCATE_BUFFER_ | FORMAT_MESSAGE_FROM_SYSTEM_ | FORMAT_MESSAGE_IGNORE_INSERTS_, NULL, static_cast<DWORD_>(ev), MAKELANGID_( LANG_NEUTRAL_, SUBLANG_DEFAULT_ ), // Default language (LPWSTR_) &lpMsgBuf, 0, NULL );
162 Если ( retval == 0 )
164   Возвращает unknown_message_win32( ev )
167 Объявляет — local_free lf_ = { lpMsgBuf };
168 Операция — (void)lf_
170 Объявляет — UINT_ const code_page = message_cp_win32();
172 Объявляет — int r = boost::winapi::WideCharToMultiByte( code_page, 0, lpMsgBuf, -1, 0, 0, NULL, NULL );
174 Если ( r == 0 )
176   Возвращает unknown_message_win32( ev )
179 Объявляет — std::string buffer( static_cast<std::size_t>(r), char() );
181 Записывает в r значение boost::winapi::WideCharToMultiByte( code_page, 0, lpMsgBuf, -1, &buffer[0], r, NULL, NULL )
183 Если ( r == 0 )
185   Возвращает unknown_message_win32( ev )
188 Операция — --r
190 Цикл с условием — while( r > 0 && ( buffer[ static_cast<std::size_t>(r)-1 ] == '\n' || buffer[ static_cast<std::size_t>(r)-1 ] == '\r' ) )
192   Операция — --r
195 Если ( r > 0 && buffer[ static_cast<std::size_t>(r)-1 ] == '.' )
197   Операция — --r
200 Вызывает buffer.resize( r )
202 Возвращает buffer
```

<a id="sym-1754899"></a>

## boost::detail::throws

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/throws.hpp, строка 36 · function

```
system::error_code * boost::detail::throws()
```

AST · строки 36–48

```
47 Возвращает reinterpret_cast<system::error_code*>(8)
```

<a id="sym-1754900"></a>

## boost::throws

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/detail/throws.hpp, строка 52 · function

```
system::error_code & boost::throws()
```

Границы Ctags · строки 52–55

```
54 Возвращает *detail::throws()
```

<a id="sym-1754901"></a>

## boost::system::errc::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/errc.hpp, строка 34 · function

```
BOOST_SYSTEM_CONSTEXPR error_code boost::system::errc::make_error_code(errc_t e)
```

AST · строки 34–37

```
36 Возвращает error_code( e, generic_category() )
```

<a id="sym-1754902"></a>

## boost::system::errc::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/errc.hpp, строка 40 · function

```
error_code boost::system::errc::make_error_code(errc_t e,boost::source_location const * loc)
```

AST · строки 40–43

```
42 Возвращает error_code( e, generic_category(), loc )
```

<a id="sym-1754903"></a>

## boost::system::errc::make_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/errc.hpp, строка 46 · function

```
BOOST_SYSTEM_CONSTEXPR error_condition boost::system::errc::make_error_condition(errc_t e)
```

AST · строки 46–49

```
48 Возвращает error_condition( e, generic_category() )
```

<a id="sym-1754904"></a>

## boost::system::linux_error::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/linux_error.hpp, строка 101 · function

```
error_code boost::system::linux_error::make_error_code(linux_errno e)
```

AST · строки 101–102

```
102 Возвращает error_code( e, system_category() )
```

<a id="sym-1754905"></a>

## boost::system::throw_exception_from_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 37 · function

```
BOOST_NORETURN BOOST_NOINLINE void boost::system::throw_exception_from_error(error_code const & e,boost::source_location const & loc)
```

AST · строки 37–40

```
39 Вызывает boost::throw_with_location( system_error( e ), loc )
```

<a id="sym-1754906"></a>

## boost::system::throw_exception_from_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 42 · function

```
BOOST_NORETURN BOOST_NOINLINE void boost::system::throw_exception_from_error(errc::errc_t const & e,boost::source_location const & loc)
```

AST · строки 42–45

```
44 Вызывает boost::throw_with_location( system_error( make_error_code( e ) ), loc )
```

<a id="sym-1754907"></a>

## boost::system::throw_exception_from_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 47 · function

```
BOOST_NORETURN BOOST_NOINLINE void boost::system::throw_exception_from_error(std::error_code const & e,boost::source_location const & loc)
```

AST · строки 47–50

```
49 Вызывает boost::throw_with_location( std::system_error( e ), loc )
```

<a id="sym-1754908"></a>

## boost::system::throw_exception_from_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 52 · function

```
BOOST_NORETURN BOOST_NOINLINE void boost::system::throw_exception_from_error(std::errc const & e,boost::source_location const & loc)
```

AST · строки 52–55

```
54 Вызывает boost::throw_with_location( std::system_error( make_error_code( e ) ), loc )
```

<a id="sym-1754909"></a>

## boost::system::throw_exception_from_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 57 · function

```
BOOST_NORETURN BOOST_NOINLINE void boost::system::throw_exception_from_error(std::exception_ptr const & p,boost::source_location const & loc)
```

AST · строки 57–67

```
59 Если ( p )
61   Вызывает std::rethrow_exception( p )
63 Иначе
65   Вызывает boost::throw_with_location( std::bad_exception(), loc )
```

<a id="sym-1754910"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 119 · function

```
boost::system::result::result()
```

AST · строки 119–123

```
121 Инициализирует — : v_( in_place_value )
122 Пустое тело функции.
```

<a id="sym-1754911"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 130 · function

```
boost::system::result::result(A && a)
```

AST · строки 130–134

```
132 Инициализирует — : v_( in_place_value, std::forward<A>(a) )
133 Пустое тело функции.
```

<a id="sym-1754912"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 140 · function

```
boost::system::result::result(A && a)
```

AST · строки 140–144

```
142 Инициализирует — : v_( in_place_error, std::forward<A>(a) )
143 Пустое тело функции.
```

<a id="sym-1754913"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 153 · function

```
::type>  boost::system::result::result(A &&...a)
```

AST · строки 153–157

```
155 Инициализирует — : v_( in_place_value, std::forward<A>(a)... )
156 Пустое тело функции.
```

<a id="sym-1754914"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 165 · function

```
::type>  boost::system::result::result(A &&...a)
```

AST · строки 165–169

```
167 Инициализирует — : v_( in_place_error, std::forward<A>(a)... )
168 Пустое тело функции.
```

<a id="sym-1754915"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 175 · function

```
boost::system::result::result(in_place_value_t,A &&...a)
```

AST · строки 175–179

```
177 Инициализирует — : v_( in_place_value, std::forward<A>(a)... )
178 Пустое тело функции.
```

<a id="sym-1754916"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 185 · function

```
boost::system::result::result(in_place_error_t,A &&...a)
```

AST · строки 185–189

```
187 Инициализирует — : v_( in_place_error, std::forward<A>(a)... )
188 Пустое тело функции.
```

<a id="sym-1754917"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 216 · function

```
BOOST_CXX14_CONSTEXPR boost::system::result::result(result<T2,E2> && r2)
```

Границы Ctags · строки 216–228

```
224 Если ( r2 )
226   Вызывает v_.template emplace<0>( std::move( *r2 ) )
```

<a id="sym-1754918"></a>

## boost::system::result::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 232 · function

```
bool boost::system::result::has_value() const
```

AST · строки 232–235

```
234 Возвращает v_.index() == 0
```

<a id="sym-1754919"></a>

## boost::system::result::has_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 237 · function

```
bool boost::system::result::has_error() const
```

AST · строки 237–240

```
239 Возвращает v_.index() == 1
```

<a id="sym-1754920"></a>

## boost::system::result::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 242 · function

```
boost::system::result::operator bool() const
```

Границы Ctags · строки 242–245

```
244 Возвращает v_.index() == 0
```

<a id="sym-1754921"></a>

## boost::system::result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 250 · function

```
BOOST_CXX14_CONSTEXPR T boost::system::result::value(boost::source_location const & loc=BOOST_CURRENT_LOCATION) const
```

AST · строки 250–260

```
252 Если ( has_value() )
254   Возвращает variant2::unsafe_get<0>( v_ )
256 Иначе
258   Вызывает throw_exception_from_error( variant2::unsafe_get<1>( v_ ), loc )
```

<a id="sym-1754922"></a>

## boost::system::result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 264 · function

```
BOOST_CXX14_CONSTEXPR T & boost::system::result::value(boost::source_location const & loc=BOOST_CURRENT_LOCATION)
```

Границы Ctags · строки 264–274

```
266 Если ( has_value() )
268   Возвращает variant2::unsafe_get<0>( v_ )
270 Иначе
272   Вызывает throw_exception_from_error( variant2::unsafe_get<1>( v_ ), loc )
```

<a id="sym-1754923"></a>

## boost::system::result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 276 · function

```
BOOST_CXX14_CONSTEXPR T const & boost::system::result::value(boost::source_location const & loc=BOOST_CURRENT_LOCATION) const
```

Границы Ctags · строки 276–286

```
278 Если ( has_value() )
280   Возвращает variant2::unsafe_get<0>( v_ )
282 Иначе
284   Вызывает throw_exception_from_error( variant2::unsafe_get<1>( v_ ), loc )
```

<a id="sym-1754924"></a>

## boost::system::result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 291 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<std::is_move_constructible<U>::value,T>::type boost::system::result::value(boost::source_location const & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 291–294

```
293 Возвращает std::move( value( loc ) )
```

<a id="sym-1754925"></a>

## boost::system::result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 299 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<!std::is_move_constructible<U>::value,T &&>::type boost::system::result::value(boost::source_location const & loc=BOOST_CURRENT_LOCATION)
```

AST · строки 299–302

```
301 Возвращает std::move( value( loc ) )
```

<a id="sym-1754926"></a>

## boost::system::result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 307 · prototype

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<std::is_move_constructible<U>::value,T>::type boost::system::result::value() const
```

Явное объявление · строки 307–307

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1754927"></a>

## boost::system::result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 312 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<!std::is_move_constructible<U>::value,T const &&>::type boost::system::result::value(boost::source_location const & loc=BOOST_CURRENT_LOCATION) const
```

AST · строки 312–315

```
314 Возвращает std::move( value( loc ) )
```

<a id="sym-1754928"></a>

## boost::system::result::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 321 · function

```
BOOST_CXX14_CONSTEXPR T * boost::system::result::operator ->()
```

AST · строки 321–324

```
323 Возвращает variant2::get_if<0>( &v_ )
```

<a id="sym-1754929"></a>

## boost::system::result::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 326 · function

```
BOOST_CXX14_CONSTEXPR T const * boost::system::result::operator ->() const
```

AST · строки 326–329

```
328 Возвращает variant2::get_if<0>( &v_ )
```

<a id="sym-1754930"></a>

## boost::system::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 333 · function

```
BOOST_CXX14_CONSTEXPR T & boost::system::result::operator *()
```

Границы Ctags с фрагментами · строки 333–337

```
335 Вызывает BOOST_ASSERT( has_value() )
336 Возвращает *operator->()
```

<a id="sym-1754931"></a>

## boost::system::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 339 · function

```
BOOST_CXX14_CONSTEXPR T const & boost::system::result::operator *() const
```

Границы Ctags с фрагментами · строки 339–343

```
341 Вызывает BOOST_ASSERT( has_value() )
342 Возвращает *operator->()
```

<a id="sym-1754932"></a>

## boost::system::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 347 · function

```
BOOST_CXX14_CONSTEXPR T & boost::system::result::operator *()
```

Границы Ctags с фрагментами · строки 347–351

```
349 Вызывает BOOST_ASSERT( has_value() )
350 Возвращает *operator->()
```

<a id="sym-1754933"></a>

## boost::system::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 353 · function

```
BOOST_CXX14_CONSTEXPR T const & boost::system::result::operator *() const
```

Границы Ctags с фрагментами · строки 353–357

```
355 Вызывает BOOST_ASSERT( has_value() )
356 Возвращает *operator->()
```

<a id="sym-1754934"></a>

## boost::system::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 362 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<std::is_move_constructible<U>::value,T>::type boost::system::result::operator *()
```

Возвращает результат std::move с аргументами **this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает std::move(**this)
```

<a id="sym-1754935"></a>

## boost::system::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 370 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<!std::is_move_constructible<U>::value,T &&>::type boost::system::result::operator *()
```

Возвращает результат std::move с аргументами **this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 370–373

```
372 Возвращает std::move(**this)
```

<a id="sym-1754936"></a>

## boost::system::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 378 · prototype

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<std::is_move_constructible<U>::value,T>::type boost::system::result::operator *() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1754937"></a>

## boost::system::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 383 · function

```
BOOST_CXX14_CONSTEXPR typename std::enable_if<!std::is_move_constructible<U>::value,T const &&>::type boost::system::result::operator *() const
```

Возвращает результат std::move с аргументами **this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает std::move(**this)
```

<a id="sym-1754938"></a>

## boost::system::result::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 392 · function

```
E boost::system::result::error() const
```

AST · строки 392–396

```
395 Возвращает has_error()? variant2::unsafe_get<1>( v_ ): E()
```

<a id="sym-1754939"></a>

## boost::system::result::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 398 · function

```
BOOST_CXX14_CONSTEXPR E boost::system::result::error()
```

AST · строки 398–402

```
401 Возвращает has_error()? std::move( variant2::unsafe_get<1>( v_ ) ): E()
```

<a id="sym-1754940"></a>

## boost::system::result::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 407 · function

```
BOOST_CXX14_CONSTEXPR T & boost::system::result::emplace(A &&...a)
```

Границы Ctags · строки 407–410

```
409 Возвращает v_.template emplace<0>( std::forward<A>(a)... )
```

<a id="sym-1754941"></a>

## boost::system::result::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 414 · function

```
BOOST_CXX14_CONSTEXPR void boost::system::result::swap(result & r)
```

Передаёт управление v_.swap с аргументами  r.v_ . Сам вызов записан как отдельная инструкция.

AST · строки 414–418

```
417 Вызывает v_.swap( r.v_ )
```

<a id="sym-1754942"></a>

## boost::system::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 420 · function

```
BOOST_CXX14_CONSTEXPR void boost::system::swap(result & r1,result & r2)
```

Передаёт управление r1.swap с аргументами  r2 . Сам вызов записан как отдельная инструкция.

AST · строки 420–424

```
423 Вызывает r1.swap( r2 )
```

<a id="sym-1754943"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 428 · function

```
bool boost::system::operator ==(result const & r1,result const & r2)
```

Результат определяет оператор == для левого операнда r1.v_ и правого операнда r2.v_.

AST · строки 428–432

```
431 Возвращает r1.v_ == r2.v_
```

<a id="sym-1754944"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 434 · function

```
bool boost::system::operator !=(result const & r1,result const & r2)
```

AST · строки 434–438

```
437 Возвращает !( r1 == r2 )
```

<a id="sym-1754945"></a>

## boost::system::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 448 · function

```
std::basic_ostream<Ch,Tr> & boost::system::operator <<(std::basic_ostream<Ch,Tr> & os,result<T,E> const & r)
```

Границы Ctags · строки 448–460

```
450 Если ( r.has_value() )
452   Операция — os << "value:" << *r
454 Иначе
456   Операция — os << "error:" << r.error()
459 Возвращает os
```

<a id="sym-1754946"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 483 · function

```
boost::system::result::result()
```

AST · строки 483–486

```
484 Инициализирует — : v_( in_place_value )
485 Пустое тело функции.
```

<a id="sym-1754947"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 493 · function

```
boost::system::result::result(A && a)
```

AST · строки 493–497

```
495 Инициализирует — : v_( in_place_error, std::forward<A>(a) )
496 Пустое тело функции.
```

<a id="sym-1754948"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 503 · function

```
boost::system::result::result(A && a)
```

AST · строки 503–507

```
505 Инициализирует — : v_( in_place_error, std::forward<A>(a) )
506 Пустое тело функции.
```

<a id="sym-1754949"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 514 · function

```
::type>  boost::system::result::result(A &&...a)
```

AST · строки 514–518

```
516 Инициализирует — : v_( in_place_error, std::forward<A>(a)... )
517 Пустое тело функции.
```

<a id="sym-1754950"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 521 · function

```
boost::system::result::result(in_place_value_t)
```

AST · строки 521–524

```
522 Инициализирует — : v_( in_place_value )
523 Пустое тело функции.
```

<a id="sym-1754951"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 530 · function

```
boost::system::result::result(in_place_error_t,A &&...a)
```

AST · строки 530–534

```
532 Инициализирует — : v_( in_place_error, std::forward<A>(a)... )
533 Пустое тело функции.
```

<a id="sym-1754952"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 540 · function

```
BOOST_CXX14_CONSTEXPR boost::system::result::result(result<void,E2> const & r2)
```

Границы Ctags · строки 540–551

```
547 Если ( r2 )
549   Вызывает this->emplace()
```

<a id="sym-1754953"></a>

## boost::system::result::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 555 · function

```
bool boost::system::result::has_value() const
```

AST · строки 555–558

```
557 Возвращает v_.index() == 0
```

<a id="sym-1754954"></a>

## boost::system::result::has_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 560 · function

```
bool boost::system::result::has_error() const
```

AST · строки 560–563

```
562 Возвращает v_.index() == 1
```

<a id="sym-1754955"></a>

## boost::system::result::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 565 · function

```
boost::system::result::operator bool() const
```

Границы Ctags · строки 565–568

```
567 Возвращает v_.index() == 0
```

<a id="sym-1754956"></a>

## boost::system::result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 572 · function

```
BOOST_CXX14_CONSTEXPR void boost::system::result::value(boost::source_location const & loc=BOOST_CURRENT_LOCATION) const
```

AST · строки 572–581

```
574 Если ( has_value() )
577 Иначе
579   Вызывает throw_exception_from_error( variant2::unsafe_get<1>( v_ ), loc )
```

<a id="sym-1754957"></a>

## boost::system::result::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 585 · function

```
BOOST_CXX14_CONSTEXPR void * boost::system::result::operator ->()
```

AST · строки 585–588

```
587 Возвращает variant2::get_if<0>( &v_ )
```

<a id="sym-1754958"></a>

## boost::system::result::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 590 · function

```
BOOST_CXX14_CONSTEXPR void const * boost::system::result::operator ->() const
```

AST · строки 590–593

```
592 Возвращает variant2::get_if<0>( &v_ )
```

<a id="sym-1754959"></a>

## boost::system::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 595 · function

```
BOOST_CXX14_CONSTEXPR void boost::system::result::operator *() const
```

AST · строки 595–598

```
597 Вызывает BOOST_ASSERT( has_value() )
```

<a id="sym-1754960"></a>

## boost::system::result::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 602 · function

```
E boost::system::result::error() const
```

AST · строки 602–606

```
605 Возвращает has_error()? variant2::unsafe_get<1>( v_ ): E()
```

<a id="sym-1754961"></a>

## boost::system::result::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 608 · function

```
BOOST_CXX14_CONSTEXPR E boost::system::result::error()
```

AST · строки 608–612

```
611 Возвращает has_error()? std::move( variant2::unsafe_get<1>( v_ ) ): E()
```

<a id="sym-1754962"></a>

## boost::system::result::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 616 · function

```
BOOST_CXX14_CONSTEXPR void boost::system::result::emplace()
```

AST · строки 616–619

```
618 Вызывает v_.template emplace<0>()
```

<a id="sym-1754963"></a>

## boost::system::result::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 623 · function

```
BOOST_CXX14_CONSTEXPR void boost::system::result::swap(result & r)
```

Передаёт управление v_.swap с аргументами  r.v_ . Сам вызов записан как отдельная инструкция.

AST · строки 623–627

```
626 Вызывает v_.swap( r.v_ )
```

<a id="sym-1754964"></a>

## boost::system::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 629 · function

```
BOOST_CXX14_CONSTEXPR void boost::system::swap(result & r1,result & r2)
```

Передаёт управление r1.swap с аргументами  r2 . Сам вызов записан как отдельная инструкция.

AST · строки 629–633

```
632 Вызывает r1.swap( r2 )
```

<a id="sym-1754965"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 637 · function

```
bool boost::system::operator ==(result const & r1,result const & r2)
```

Результат определяет оператор == для левого операнда r1.v_ и правого операнда r2.v_.

AST · строки 637–641

```
640 Возвращает r1.v_ == r2.v_
```

<a id="sym-1754966"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 643 · function

```
bool boost::system::operator !=(result const & r1,result const & r2)
```

AST · строки 643–647

```
646 Возвращает !( r1 == r2 )
```

<a id="sym-1754967"></a>

## boost::system::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 657 · function

```
std::basic_ostream<Ch,Tr> & boost::system::operator <<(std::basic_ostream<Ch,Tr> & os,result<void,E> const & r)
```

Границы Ctags · строки 657–669

```
659 Если ( r.has_value() )
661   Операция — os << "value:void"
663 Иначе
665   Операция — os << "error:" << r.error()
668 Возвращает os
```

<a id="sym-1754968"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 706 · function

```
boost::system::result::result(A && a)
```

AST · строки 706–710

```
708 Инициализирует — : v_( in_place_value, &static_cast<U&>( std::forward<A>(a) ) )
709 Пустое тело функции.
```

<a id="sym-1754969"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 716 · function

```
boost::system::result::result(A && a)
```

AST · строки 716–720

```
718 Инициализирует — : v_( in_place_error, std::forward<A>(a) )
719 Пустое тело функции.
```

<a id="sym-1754970"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 729 · function

```
boost::system::result::result(A && a)
```

AST · строки 729–733

```
731 Инициализирует — : v_( in_place_value, &static_cast<U&>( std::forward<A>(a) ) )
732 Пустое тело функции.
```

<a id="sym-1754971"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 741 · function

```
::type>  boost::system::result::result(A &&...a)
```

AST · строки 741–745

```
743 Инициализирует — : v_( in_place_error, std::forward<A>(a)... )
744 Пустое тело функции.
```

<a id="sym-1754972"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 752 · function

```
boost::system::result::result(in_place_value_t,A && a)
```

AST · строки 752–756

```
754 Инициализирует — : v_( in_place_value, &static_cast<U&>( std::forward<A>(a) ) )
755 Пустое тело функции.
```

<a id="sym-1754973"></a>

## boost::system::result::result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 762 · function

```
boost::system::result::result(in_place_error_t,A &&...a)
```

AST · строки 762–766

```
764 Инициализирует — : v_( in_place_error, std::forward<A>(a)... )
765 Пустое тело функции.
```

<a id="sym-1754974"></a>

## boost::system::result::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 791 · function

```
bool boost::system::result::has_value() const
```

AST · строки 791–794

```
793 Возвращает v_.index() == 0
```

<a id="sym-1754975"></a>

## boost::system::result::has_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 796 · function

```
bool boost::system::result::has_error() const
```

AST · строки 796–799

```
798 Возвращает v_.index() == 1
```

<a id="sym-1754976"></a>

## boost::system::result::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 801 · function

```
boost::system::result::operator bool() const
```

Границы Ctags · строки 801–804

```
803 Возвращает v_.index() == 0
```

<a id="sym-1754977"></a>

## boost::system::result::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 808 · function

```
BOOST_CXX14_CONSTEXPR U & boost::system::result::value(boost::source_location const & loc=BOOST_CURRENT_LOCATION) const
```

Границы Ctags · строки 808–818

```
810 Если ( has_value() )
812   Возвращает *variant2::unsafe_get<0>( v_ )
814 Иначе
816   Вызывает throw_exception_from_error( variant2::unsafe_get<1>( v_ ), loc )
```

<a id="sym-1754978"></a>

## boost::system::result::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 822 · function

```
BOOST_CXX14_CONSTEXPR U * boost::system::result::operator ->() const
```

AST · строки 822–825

```
824 Возвращает has_value()? variant2::unsafe_get<0>( v_ ): 0
```

<a id="sym-1754979"></a>

## boost::system::result::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 827 · function

```
BOOST_CXX14_CONSTEXPR U & boost::system::result::operator *() const
```

Границы Ctags с фрагментами · строки 827–831

```
829 Вызывает BOOST_ASSERT( has_value() )
830 Возвращает *operator->()
```

<a id="sym-1754980"></a>

## boost::system::result::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 835 · function

```
E boost::system::result::error() const
```

AST · строки 835–839

```
838 Возвращает has_error()? variant2::unsafe_get<1>( v_ ): E()
```

<a id="sym-1754981"></a>

## boost::system::result::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 841 · function

```
BOOST_CXX14_CONSTEXPR E boost::system::result::error()
```

AST · строки 841–845

```
844 Возвращает has_error()? std::move( variant2::unsafe_get<1>( v_ ) ): E()
```

<a id="sym-1754982"></a>

## boost::system::result::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 853 · function

```
BOOST_CXX14_CONSTEXPR U & boost::system::result::emplace(A && a)
```

Границы Ctags · строки 853–856

```
855 Возвращает *v_.template emplace<0>( &static_cast<U&>( a ) )
```

<a id="sym-1754983"></a>

## boost::system::result::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 860 · function

```
BOOST_CXX14_CONSTEXPR void boost::system::result::swap(result & r)
```

Передаёт управление v_.swap с аргументами  r.v_ . Сам вызов записан как отдельная инструкция.

AST · строки 860–864

```
863 Вызывает v_.swap( r.v_ )
```

<a id="sym-1754984"></a>

## boost::system::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 866 · function

```
BOOST_CXX14_CONSTEXPR void boost::system::swap(result & r1,result & r2)
```

Передаёт управление r1.swap с аргументами  r2 . Сам вызов записан как отдельная инструкция.

AST · строки 866–870

```
869 Вызывает r1.swap( r2 )
```

<a id="sym-1754985"></a>

## boost::system::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 874 · function

```
bool boost::system::operator ==(result const & r1,result const & r2)
```

AST · строки 874–878

```
877 Возвращает r1 && r2? *r1 == *r2: r1.v_ == r2.v_
```

<a id="sym-1754986"></a>

## boost::system::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 880 · function

```
bool boost::system::operator !=(result const & r1,result const & r2)
```

AST · строки 880–884

```
883 Возвращает !( r1 == r2 )
```

<a id="sym-1754987"></a>

## boost::system::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 924 · function

```
T boost::system::operator |(result<T,E> const & r,U && u)
```

AST · строки 924–934

```
926 Если ( r )
928   Возвращает *r
930 Иначе
932   Возвращает std::forward<U>( u )
```

<a id="sym-1754988"></a>

## boost::system::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 939 · function

```
T boost::system::operator |(result<T,E> && r,U && u)
```

AST · строки 939–949

```
941 Если ( r )
943   Возвращает *std::move( r )
945 Иначе
947   Возвращает std::forward<U>( u )
```

<a id="sym-1754989"></a>

## boost::system::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 957 · function

```
T boost::system::operator |(result<T,E> const & r,F && f)
```

AST · строки 957–967

```
959 Если ( r )
961   Возвращает *r
963 Иначе
965   Возвращает std::forward<F>( f )()
```

<a id="sym-1754990"></a>

## boost::system::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 973 · function

```
T boost::system::operator |(result<T,E> && r,F && f)
```

AST · строки 973–983

```
975 Если ( r )
977   Возвращает *std::move( r )
979 Иначе
981   Возвращает std::forward<F>( f )()
```

<a id="sym-1754991"></a>

## boost::system::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 992 · function

```
U boost::system::operator |(result<T,E> const & r,F && f)
```

AST · строки 992–1002

```
994 Если ( r )
996   Возвращает *r
998 Иначе
1000   Возвращает std::forward<F>( f )()
```

<a id="sym-1754992"></a>

## boost::system::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1009 · function

```
U boost::system::operator |(result<T,E> && r,F && f)
```

AST · строки 1009–1019

```
1011 Если ( r )
1013   Возвращает *std::move( r )
1015 Иначе
1017   Возвращает std::forward<F>( f )()
```

<a id="sym-1754993"></a>

## boost::system::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1026 · function

```
U boost::system::operator |(result<void,E> const & r,F && f)
```

AST · строки 1026–1036

```
1028 Если ( r )
1030   Возвращает {}
1032 Иначе
1034   Возвращает std::forward<F>( f )()
```

<a id="sym-1754994"></a>

## boost::system::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1043 · function

```
U boost::system::operator |(result<void,E> && r,F && f)
```

AST · строки 1043–1053

```
1045 Если ( r )
1047   Возвращает {}
1049 Иначе
1051   Возвращает std::forward<F>( f )()
```

<a id="sym-1754995"></a>

## boost::system::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1062 · function

```
result<T,E> & boost::system::operator |=(result<T,E> & r,U && u)
```

Границы Ctags · строки 1062–1070

```
1064 Если ( !r )
1066   Записывает в r значение std::forward<U>( u )
1069 Возвращает r
```

<a id="sym-1754996"></a>

## boost::system::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1078 · function

```
result<T,E> & boost::system::operator |=(result<T,E> & r,F && f)
```

Границы Ctags · строки 1078–1086

```
1080 Если ( !r )
1082   Записывает в r значение std::forward<F>( f )()
1085 Возвращает r
```

<a id="sym-1754997"></a>

## boost::system::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1096 · function

```
result<T,E> & boost::system::operator |=(result<T,E> & r,F && f)
```

Границы Ctags · строки 1096–1104

```
1098 Если ( !r )
1100   Записывает в r значение std::forward<F>( f )()
1103 Возвращает r
```

<a id="sym-1754998"></a>

## boost::system::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1115 · function

```
result<U,E> boost::system::operator &(result<T,E> const & r,F && f)
```

AST · строки 1115–1125

```
1117 Если ( r.has_error() )
1119   Возвращает r.error()
1121 Иначе
1123   Возвращает std::forward<F>( f )( *r )
```

<a id="sym-1754999"></a>

## boost::system::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1132 · function

```
result<U,E> boost::system::operator &(result<T,E> && r,F && f)
```

AST · строки 1132–1142

```
1134 Если ( r.has_error() )
1136   Возвращает r.error()
1138 Иначе
1140   Возвращает std::forward<F>( f )( *std::move( r ) )
```

<a id="sym-1755000"></a>

## boost::system::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/system/result.hpp, строка 1148 · function

```
result<U,E> boost::system::operator &(result<T,E> const & r,F && f)
```

AST · строки 1148–1159

```
1150 Если ( r.has_error() )
1152   Возвращает r.error()
1154 Иначе
1156   Вызывает std::forward<F>( f )( *r )
1157   Возвращает {}
```

