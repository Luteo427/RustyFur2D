# Записи 1615001–1616000

[По модулям](README.md) · [Предыдущий том](symbols-1615.md) · [Следующий том](symbols-1617.md)

<a id="sym-1615001"></a>

## boost::asio::detail::posix_thread::posix_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_thread.hpp, строка 43 · function

```
boost::asio::detail::posix_thread::posix_thread(Function f,unsigned int=0)
```

AST · строки 43–47

```
44 Инициализирует — : joined_(false)
46 Вызывает start_thread(new func<Function>(f))
```

<a id="sym-1615002"></a>

## boost::asio::detail::posix_thread::~posix_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_thread.hpp, строка 50 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::posix_thread::~posix_thread()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1615003"></a>

## boost::asio::detail::posix_thread::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_thread.hpp, строка 53 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::posix_thread::join()
```

Комментарий исходника

```
Wait for the thread to exit.
```

<a id="sym-1615004"></a>

## boost::asio::detail::posix_thread::hardware_concurrency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_thread.hpp, строка 56 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::posix_thread::hardware_concurrency()
```

Комментарий исходника

```
Get number of CPUs.
```

<a id="sym-1615005"></a>

## boost::asio::detail::posix_thread::func_base::~func_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_thread.hpp, строка 64 · function

```
boost::asio::detail::posix_thread::func_base::~func_base()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1615006"></a>

## boost::asio::detail::posix_thread::func_base::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_thread.hpp, строка 65 · prototype

```
void boost::asio::detail::posix_thread::func_base::run()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1615007"></a>

## boost::asio::detail::posix_thread::auto_func_base_ptr::~auto_func_base_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_thread.hpp, строка 71 · function

```
boost::asio::detail::posix_thread::auto_func_base_ptr::~auto_func_base_ptr()
```

AST · строки 71–71

```
71 Операция — delete ptr
```

<a id="sym-1615008"></a>

## boost::asio::detail::posix_thread::func::func

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_thread.hpp, строка 79 · function

```
boost::asio::detail::posix_thread::func::func(Function f)
```

AST · строки 79–82

```
80 Инициализирует — : f_(f)
81 Пустое тело функции.
```

<a id="sym-1615009"></a>

## boost::asio::detail::posix_thread::func::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_thread.hpp, строка 84 · function

```
void boost::asio::detail::posix_thread::func::run()
```

Передаёт управление f_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает f_()
```

<a id="sym-1615010"></a>

## boost::asio::detail::posix_thread::start_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_thread.hpp, строка 93 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::posix_thread::start_thread(func_base * arg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 46](symbols-1616.md#sym-1615001)

<a id="sym-1615011"></a>

## boost::asio::detail::posix_tss_ptr_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_tss_ptr.hpp, строка 32 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::posix_tss_ptr_create(pthread_key_t & key)
```

Комментарий исходника

```
Helper function to create thread-specific storage.
```

<a id="sym-1615012"></a>

## boost::asio::detail::posix_tss_ptr::posix_tss_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_tss_ptr.hpp, строка 40 · function

```
boost::asio::detail::posix_tss_ptr::posix_tss_ptr()
```

Передаёт управление posix_tss_ptr_create с аргументами tss_key_. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает posix_tss_ptr_create(tss_key_)
```

<a id="sym-1615013"></a>

## boost::asio::detail::posix_tss_ptr::~posix_tss_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_tss_ptr.hpp, строка 46 · function

```
boost::asio::detail::posix_tss_ptr::~posix_tss_ptr()
```

AST · строки 46–49

```
48 Вызывает ::pthread_key_delete(tss_key_)
```

<a id="sym-1615014"></a>

## boost::asio::detail::posix_tss_ptr::operator T*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_tss_ptr.hpp, строка 52 · function

```
boost::asio::detail::posix_tss_ptr::operator T*() const
```

Границы Ctags · строки 52–55

```
54 Возвращает static_cast<T*>(::pthread_getspecific(tss_key_))
```

<a id="sym-1615015"></a>

## boost::asio::detail::posix_tss_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_tss_ptr.hpp, строка 58 · function

```
void boost::asio::detail::posix_tss_ptr::operator =(T * value)
```

AST · строки 58–61

```
60 Вызывает ::pthread_setspecific(tss_key_, value)
```

<a id="sym-1615016"></a>

## boost::asio::detail::reactive_descriptor_service::implementation_type::implementation_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 62 · function

```
boost::asio::detail::reactive_descriptor_service::implementation_type::implementation_type()
```

AST · строки 62–66

```
63 Инициализирует — : descriptor_(-1), state_(0)
65 Пустое тело функции.
```

<a id="sym-1615017"></a>

## boost::asio::detail::reactive_descriptor_service::reactive_descriptor_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 83 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::reactive_descriptor_service::reactive_descriptor_service(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615018"></a>

## boost::asio::detail::reactive_descriptor_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 86 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::reactive_descriptor_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1615019"></a>

## boost::asio::detail::reactive_descriptor_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 89 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::reactive_descriptor_service::construct(implementation_type & impl)
```

Комментарий исходника

```
Construct a new descriptor implementation.
```

<a id="sym-1615020"></a>

## boost::asio::detail::reactive_descriptor_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 92 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::reactive_descriptor_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new descriptor implementation.
```

<a id="sym-1615021"></a>

## boost::asio::detail::reactive_descriptor_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 96 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::reactive_descriptor_service::move_assign(implementation_type & impl,reactive_descriptor_service & other_service,implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another descriptor implementation.
```

<a id="sym-1615022"></a>

## boost::asio::detail::reactive_descriptor_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 101 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::reactive_descriptor_service::destroy(implementation_type & impl)
```

Комментарий исходника

```
Destroy a descriptor implementation.
```

<a id="sym-1615023"></a>

## boost::asio::detail::reactive_descriptor_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 104 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::reactive_descriptor_service::assign(implementation_type & impl,const native_handle_type & native_descriptor,boost::system::error_code & ec)
```

Комментарий исходника

```
Assign a native descriptor to a descriptor implementation.
```

<a id="sym-1615024"></a>

## boost::asio::detail::reactive_descriptor_service::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 109 · function

```
bool boost::asio::detail::reactive_descriptor_service::is_open(const implementation_type & impl) const
```

Результат определяет оператор != для левого операнда impl.descriptor_ и правого операнда -1.

AST · строки 109–112

```
111 Возвращает impl.descriptor_ != -1
```

<a id="sym-1615025"></a>

## boost::asio::detail::reactive_descriptor_service::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 115 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::reactive_descriptor_service::close(implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Destroy a descriptor implementation.
```

<a id="sym-1615026"></a>

## boost::asio::detail::reactive_descriptor_service::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 119 · function

```
native_handle_type boost::asio::detail::reactive_descriptor_service::native_handle(const implementation_type & impl) const
```

AST · строки 119–122

```
121 Возвращает impl.descriptor_
```

<a id="sym-1615027"></a>

## boost::asio::detail::reactive_descriptor_service::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 125 · prototype

```
BOOST_ASIO_DECL native_handle_type boost::asio::detail::reactive_descriptor_service::release(implementation_type & impl)
```

Комментарий исходника

```
Release ownership of the native descriptor representation.
```

<a id="sym-1615028"></a>

## boost::asio::detail::reactive_descriptor_service::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 128 · function

```
native_handle_type boost::asio::detail::reactive_descriptor_service::release(implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 128–133

```
131 Записывает в ec значение success_ec_
132 Возвращает release(impl)
```

<a id="sym-1615029"></a>

## boost::asio::detail::reactive_descriptor_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 136 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::reactive_descriptor_service::cancel(implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the descriptor.
```

<a id="sym-1615030"></a>

## boost::asio::detail::reactive_descriptor_service::io_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 141 · function

```
boost::system::error_code boost::asio::detail::reactive_descriptor_service::io_control(implementation_type & impl,IO_Control_Command & command,boost::system::error_code & ec)
```

AST · строки 141–148

```
144 Вызывает descriptor_ops::ioctl(impl.descriptor_, impl.state_, command.name(), static_cast<ioctl_arg_type*>(command.data()), ec)
146 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
147 Возвращает ec
```

<a id="sym-1615031"></a>

## boost::asio::detail::reactive_descriptor_service::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 151 · function

```
bool boost::asio::detail::reactive_descriptor_service::non_blocking(const implementation_type & impl) const
```

AST · строки 151–154

```
153 Возвращает (impl.state_ & descriptor_ops::user_set_non_blocking) != 0
```

<a id="sym-1615032"></a>

## boost::asio::detail::reactive_descriptor_service::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 157 · function

```
boost::system::error_code boost::asio::detail::reactive_descriptor_service::non_blocking(implementation_type & impl,bool mode,boost::system::error_code & ec)
```

AST · строки 157–164

```
160 Вызывает descriptor_ops::set_user_non_blocking( impl.descriptor_, impl.state_, mode, ec)
162 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
163 Возвращает ec
```

<a id="sym-1615033"></a>

## boost::asio::detail::reactive_descriptor_service::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 167 · function

```
bool boost::asio::detail::reactive_descriptor_service::native_non_blocking(const implementation_type & impl) const
```

AST · строки 167–170

```
169 Возвращает (impl.state_ & descriptor_ops::internal_non_blocking) != 0
```

<a id="sym-1615034"></a>

## boost::asio::detail::reactive_descriptor_service::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 173 · function

```
boost::system::error_code boost::asio::detail::reactive_descriptor_service::native_non_blocking(implementation_type & impl,bool mode,boost::system::error_code & ec)
```

AST · строки 173–179

```
176 Вызывает descriptor_ops::set_internal_non_blocking( impl.descriptor_, impl.state_, mode, ec)
178 Возвращает ec
```

<a id="sym-1615035"></a>

## boost::asio::detail::reactive_descriptor_service::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 183 · function

```
boost::system::error_code boost::asio::detail::reactive_descriptor_service::wait(implementation_type & impl,posix::descriptor_base::wait_type w,boost::system::error_code & ec)
```

AST · строки 183–204

```
186 Выбор ветви — switch (w)
188   Ветка posix::descriptor_base::wait_read
189     Вызывает descriptor_ops::poll_read(impl.descriptor_, impl.state_, ec)
190     Выходит из ближайшего цикла или switch — break;
191   Ветка posix::descriptor_base::wait_write
192     Вызывает descriptor_ops::poll_write(impl.descriptor_, impl.state_, ec)
193     Выходит из ближайшего цикла или switch — break;
194   Ветка posix::descriptor_base::wait_error
195     Вызывает descriptor_ops::poll_error(impl.descriptor_, impl.state_, ec)
196     Выходит из ближайшего цикла или switch — break;
197   Ветка default
198     Записывает в ec значение boost::asio::error::invalid_argument
199     Выходит из ближайшего цикла или switch — break;
202 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
203 Возвращает ec
```

<a id="sym-1615036"></a>

## boost::asio::detail::reactive_descriptor_service::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 209 · function

```
void boost::asio::detail::reactive_descriptor_service::async_wait(implementation_type & impl,posix::descriptor_base::wait_type w,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 209–259

```
213 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
216 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
220 Операция — typedef reactive_wait_op<Handler, IoExecutor> op;
221 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
223 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
225 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_wait"))
228 Объявляет — int op_type;
229 Выбор ветви — switch (w)
231   Ветка posix::descriptor_base::wait_read
232     Записывает в op_type значение reactor::read_op
233     Выходит из ближайшего цикла или switch — break;
234   Ветка posix::descriptor_base::wait_write
235     Записывает в op_type значение reactor::write_op
236     Выходит из ближайшего цикла или switch — break;
237   Ветка posix::descriptor_base::wait_error
238     Записывает в op_type значение reactor::except_op
239     Выходит из ближайшего цикла или switch — break;
240   Ветка default
241     Записывает в p.p->ec_ значение boost::asio::error::invalid_argument
242     Вызывает start_op(impl, reactor::read_op, p.p, is_continuation, false, true, false, &io_ex, 0)
244     Записывает в p.v значение p.p = 0
245     Завершает вызов без значения
249 Если (slot.is_connected())
251   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.descriptor_, op_type)
256 Вызывает start_op(impl, op_type, p.p, is_continuation, false, false, false, &io_ex, 0)
258 Записывает в p.v значение p.p = 0
```

<a id="sym-1615037"></a>

## boost::asio::detail::reactive_descriptor_service::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 263 · function

```
size_t boost::asio::detail::reactive_descriptor_service::write_some(implementation_type & impl,const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 263–286

```
266 Операция — typedef buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence> bufs_type;
269 Объявляет — size_t n;
270 Если (bufs_type::is_single_buffer)
272   Записывает в n значение descriptor_ops::sync_write1(impl.descriptor_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), ec)
276 Иначе
278   Объявляет — bufs_type bufs(buffers);
280   Записывает в n значение descriptor_ops::sync_write(impl.descriptor_, impl.state_, bufs.buffers(), bufs.count(), bufs.all_empty(), ec)
284 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
285 Возвращает n
```

<a id="sym-1615038"></a>

## boost::asio::detail::reactive_descriptor_service::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 289 · function

```
size_t boost::asio::detail::reactive_descriptor_service::write_some(implementation_type & impl,const null_buffers &,boost::system::error_code & ec)
```

AST · строки 289–296

```
293 Вызывает descriptor_ops::poll_write(impl.descriptor_, impl.state_, ec)
294 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
295 Возвращает 0
```

<a id="sym-1615039"></a>

## boost::asio::detail::reactive_descriptor_service::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 301 · function

```
void boost::asio::detail::reactive_descriptor_service::async_write_some(implementation_type & impl,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 301–333

```
305 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
308 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
312 Операция — typedef descriptor_write_op<ConstBufferSequence, Handler, IoExecutor> op;
313 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
315 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, buffers, handler, io_ex)
318 Если (slot.is_connected())
320   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.descriptor_, reactor::write_op)
326 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_write_some"))
329 Вызывает start_op(impl, reactor::write_op, p.p, is_continuation, true, buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence>::all_empty(buffers), true, &io_ex, 0)
332 Записывает в p.v значение p.p = 0
```

<a id="sym-1615040"></a>

## boost::asio::detail::reactive_descriptor_service::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 337 · function

```
void boost::asio::detail::reactive_descriptor_service::async_write_some(implementation_type & impl,const null_buffers &,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 337–367

```
340 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
343 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
347 Операция — typedef reactive_null_buffers_op<Handler, IoExecutor> op;
348 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
350 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
353 Если (slot.is_connected())
355   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.descriptor_, reactor::write_op)
361 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_write_some(null_buffers)"))
364 Вызывает start_op(impl, reactor::write_op, p.p, is_continuation, false, false, false, &io_ex, 0)
366 Записывает в p.v значение p.p = 0
```

<a id="sym-1615041"></a>

## boost::asio::detail::reactive_descriptor_service::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 371 · function

```
size_t boost::asio::detail::reactive_descriptor_service::read_some(implementation_type & impl,const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 371–394

```
374 Операция — typedef buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs_type;
377 Объявляет — size_t n;
378 Если (bufs_type::is_single_buffer)
380   Записывает в n значение descriptor_ops::sync_read1(impl.descriptor_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), ec)
384 Иначе
386   Объявляет — bufs_type bufs(buffers);
388   Записывает в n значение descriptor_ops::sync_read(impl.descriptor_, impl.state_, bufs.buffers(), bufs.count(), bufs.all_empty(), ec)
392 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
393 Возвращает n
```

<a id="sym-1615042"></a>

## boost::asio::detail::reactive_descriptor_service::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 397 · function

```
size_t boost::asio::detail::reactive_descriptor_service::read_some(implementation_type & impl,const null_buffers &,boost::system::error_code & ec)
```

AST · строки 397–404

```
401 Вызывает descriptor_ops::poll_read(impl.descriptor_, impl.state_, ec)
402 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
403 Возвращает 0
```

<a id="sym-1615043"></a>

## boost::asio::detail::reactive_descriptor_service::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 410 · function

```
void boost::asio::detail::reactive_descriptor_service::async_read_some(implementation_type & impl,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 410–442

```
414 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
417 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
421 Операция — typedef descriptor_read_op<MutableBufferSequence, Handler, IoExecutor> op;
422 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
424 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, buffers, handler, io_ex)
427 Если (slot.is_connected())
429   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.descriptor_, reactor::read_op)
435 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_read_some"))
438 Вызывает start_op(impl, reactor::read_op, p.p, is_continuation, true, buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::all_empty(buffers), true, &io_ex, 0)
441 Записывает в p.v значение p.p = 0
```

<a id="sym-1615044"></a>

## boost::asio::detail::reactive_descriptor_service::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 446 · function

```
void boost::asio::detail::reactive_descriptor_service::async_read_some(implementation_type & impl,const null_buffers &,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 446–476

```
449 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
452 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
456 Операция — typedef reactive_null_buffers_op<Handler, IoExecutor> op;
457 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
459 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
462 Если (slot.is_connected())
464   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.descriptor_, reactor::read_op)
470 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_read_some(null_buffers)"))
473 Вызывает start_op(impl, reactor::read_op, p.p, is_continuation, false, false, false, &io_ex, 0)
475 Записывает в p.v значение p.p = 0
```

<a id="sym-1615045"></a>

## boost::asio::detail::reactive_descriptor_service::do_start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 480 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::reactive_descriptor_service::do_start_op(implementation_type & impl,int op_type,reactor_op * op,bool is_continuation,bool allow_speculative,bool noop,bool needs_non_blocking,void (* on_immediate)(operation * op,bool,const void *),const void * immediate_arg)
```

Комментарий исходника

```
Start the asynchronous operation.
```

<a id="sym-1615046"></a>

## boost::asio::detail::reactive_descriptor_service::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 489 · function

```
void boost::asio::detail::reactive_descriptor_service::start_op(implementation_type & impl,int op_type,Op * op,bool is_continuation,bool allow_speculative,bool noop,bool needs_non_blocking,const void * io_ex,...)
```

Возвращает результат do_start_op с аргументами impl, op_type, op, is_continuation, allow_speculative, noop, needs_non_blocking, &Op::do_immediate, io_ex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–495

```
493 Возвращает do_start_op(impl, op_type, op, is_continuation, allow_speculative, noop, needs_non_blocking, &Op::do_immediate, io_ex)
```

<a id="sym-1615047"></a>

## boost::asio::detail::reactive_descriptor_service::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 500 · function

```
void boost::asio::detail::reactive_descriptor_service::start_op(implementation_type & impl,int op_type,Op * op,bool is_continuation,bool allow_speculative,bool noop,bool needs_non_blocking,const void *,enable_if_t<is_same<typename associated_immediate_executor<typename Op::handler_type,typename Op::io_executor_type>::asio_associated_immediate_executor_is_unspecialised,void>::value> *)
```

Возвращает результат do_start_op с аргументами impl, op_type, op, is_continuation, allow_speculative, noop, needs_non_blocking, &reactor::call_post_immediate_completion, &reactor_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–516

```
513 Возвращает do_start_op(impl, op_type, op, is_continuation, allow_speculative, noop, needs_non_blocking, &reactor::call_post_immediate_completion, &reactor_)
```

<a id="sym-1615048"></a>

## boost::asio::detail::reactive_descriptor_service::reactor_op_cancellation::reactor_op_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 522 · function

```
boost::asio::detail::reactive_descriptor_service::reactor_op_cancellation::reactor_op_cancellation(reactor * r,reactor::per_descriptor_data * p,int d,int o)
```

AST · строки 522–529

```
524 Инициализирует — : reactor_(r), reactor_data_(p), descriptor_(d), op_type_(o)
528 Пустое тело функции.
```

<a id="sym-1615049"></a>

## boost::asio::detail::reactive_descriptor_service::reactor_op_cancellation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_descriptor_service.hpp, строка 531 · function

```
void boost::asio::detail::reactive_descriptor_service::reactor_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 531–541

```
533 Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
538   Вызывает reactor_->cancel_ops_by_key(descriptor_, *reactor_data_, op_type_, this)
```

<a id="sym-1615050"></a>

## boost::asio::detail::reactive_null_buffers_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_null_buffers_op.hpp, строка 39 · prototype

```
boost::asio::detail::reactive_null_buffers_op::BOOST_ASIO_DEFINE_HANDLER_PTR(reactive_null_buffers_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615051"></a>

## boost::asio::detail::reactive_null_buffers_op::reactive_null_buffers_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_null_buffers_op.hpp, строка 41 · function

```
boost::asio::detail::reactive_null_buffers_op::reactive_null_buffers_op(const boost::system::error_code & success_ec,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 41–48

```
43 Инициализирует — : reactor_op(success_ec, &reactive_null_buffers_op::do_perform, &reactive_null_buffers_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
47 Пустое тело функции.
```

<a id="sym-1615052"></a>

## boost::asio::detail::reactive_null_buffers_op::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_null_buffers_op.hpp, строка 50 · function

```
status boost::asio::detail::reactive_null_buffers_op::do_perform(reactor_op *)
```

AST · строки 50–53

```
52 Возвращает done
```

<a id="sym-1615053"></a>

## boost::asio::detail::reactive_null_buffers_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_null_buffers_op.hpp, строка 55 · function

```
void boost::asio::detail::reactive_null_buffers_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 55–90

```
60 Вызывает BOOST_ASIO_ASSUME(base != 0)
61 Объявляет — reactive_null_buffers_op* o(static_cast<reactive_null_buffers_op*>(base));
62 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
64 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
67 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
77 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
79 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
80 Вызывает p.reset()
83 Если (owner)
85   Объявляет — fenced_block b(fenced_block::half);
86   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
87   Вызывает w.complete(handler, handler.handler_)
88   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615054"></a>

## boost::asio::detail::reactive_null_buffers_op::do_immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_null_buffers_op.hpp, строка 92 · function

```
void boost::asio::detail::reactive_null_buffers_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 92–120

```
95 Вызывает BOOST_ASIO_ASSUME(base != 0)
96 Объявляет — reactive_null_buffers_op* o(static_cast<reactive_null_buffers_op*>(base));
97 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
99 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
102 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
112 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
114 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
115 Вызывает p.reset()
117 Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
118 Вызывает w.complete(handler, handler.handler_, io_ex)
119 Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615055"></a>

## boost::asio::detail::reactive_socket_accept_op_base::reactive_socket_accept_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_accept_op.hpp, строка 38 · function

```
boost::asio::detail::reactive_socket_accept_op_base::reactive_socket_accept_op_base(const boost::system::error_code & success_ec,socket_type socket,socket_ops::state_type state,Socket & peer,const Protocol & protocol,typename Protocol::endpoint * peer_endpoint,func_type complete_func)
```

AST · строки 38–51

```
42 Инициализирует — : reactor_op(success_ec, &reactive_socket_accept_op_base::do_perform, complete_func), socket_(socket), state_(state), peer_(peer), protocol_(protocol), peer_endpoint_(peer_endpoint), addrlen_(peer_endpoint ? peer_endpoint->capacity() : 0)
50 Пустое тело функции.
```

<a id="sym-1615056"></a>

## boost::asio::detail::reactive_socket_accept_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_accept_op.hpp, строка 53 · function

```
status boost::asio::detail::reactive_socket_accept_op_base::do_perform(reactor_op * base)
```

AST · строки 53–69

```
55 Вызывает BOOST_ASIO_ASSUME(base != 0)
56 Объявляет — reactive_socket_accept_op_base* o( static_cast<reactive_socket_accept_op_base*>(base));
59 Объявляет — socket_type new_socket = invalid_socket;
60 Объявляет — status result = socket_ops::non_blocking_accept(o->socket_, o->state_, o->peer_endpoint_ ? o->peer_endpoint_->data() : 0, o->peer_endpoint_ ? &o->addrlen_ : 0, o->ec_, new_socket) ? done : not_done;
64 Вызывает o->new_socket_.reset(new_socket)
66 Вызывает BOOST_ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_accept", o->ec_))
68 Возвращает result
```

<a id="sym-1615057"></a>

## boost::asio::detail::reactive_socket_accept_op_base::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_accept_op.hpp, строка 71 · function

```
void boost::asio::detail::reactive_socket_accept_op_base::do_assign()
```

AST · строки 71–81

```
73 Если (new_socket_.get() != invalid_socket)
75   Если (peer_endpoint_)
76     Вызывает peer_endpoint_->resize(addrlen_)
77   Вызывает peer_.assign(protocol_, new_socket_.get(), ec_)
78   Если (!ec_)
79     Вызывает new_socket_.release()
```

<a id="sym-1615058"></a>

## boost::asio::detail::reactive_socket_accept_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_accept_op.hpp, строка 102 · prototype

```
boost::asio::detail::reactive_socket_accept_op::BOOST_ASIO_DEFINE_HANDLER_PTR(reactive_socket_accept_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615059"></a>

## boost::asio::detail::reactive_socket_accept_op::reactive_socket_accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_accept_op.hpp, строка 104 · function

```
boost::asio::detail::reactive_socket_accept_op::reactive_socket_accept_op(const boost::system::error_code & success_ec,socket_type socket,socket_ops::state_type state,Socket & peer,const Protocol & protocol,typename Protocol::endpoint * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 104–114

```
108 Инициализирует — : reactive_socket_accept_op_base<Socket, Protocol>( success_ec, socket, state, peer, protocol, peer_endpoint, &reactive_socket_accept_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
113 Пустое тело функции.
```

<a id="sym-1615060"></a>

## boost::asio::detail::reactive_socket_accept_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_accept_op.hpp, строка 116 · function

```
void boost::asio::detail::reactive_socket_accept_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 116–157

```
121 Вызывает BOOST_ASIO_ASSUME(base != 0)
122 Объявляет — reactive_socket_accept_op* o(static_cast<reactive_socket_accept_op*>(base));
123 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
126 Если (owner)
127   Вызывает o->do_assign()
129 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
132 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
136 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
144 Объявляет — detail::binder1<Handler, boost::system::error_code> handler(o->handler_, o->ec_);
146 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
147 Вызывает p.reset()
150 Если (owner)
152   Объявляет — fenced_block b(fenced_block::half);
153   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
154   Вызывает w.complete(handler, handler.handler_)
155   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615061"></a>

## boost::asio::detail::reactive_socket_accept_op::do_immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_accept_op.hpp, строка 159 · function

```
void boost::asio::detail::reactive_socket_accept_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 159–192

```
162 Вызывает BOOST_ASIO_ASSUME(base != 0)
163 Объявляет — reactive_socket_accept_op* o(static_cast<reactive_socket_accept_op*>(base));
164 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
167 Вызывает o->do_assign()
169 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
172 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
176 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
184 Объявляет — detail::binder1<Handler, boost::system::error_code> handler(o->handler_, o->ec_);
186 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
187 Вызывает p.reset()
189 Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
190 Вызывает w.complete(handler, handler.handler_, io_ex)
191 Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615062"></a>

## boost::asio::detail::reactive_socket_move_accept_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_accept_op.hpp, строка 211 · prototype

```
boost::asio::detail::reactive_socket_move_accept_op::BOOST_ASIO_DEFINE_HANDLER_PTR(reactive_socket_move_accept_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615063"></a>

## boost::asio::detail::reactive_socket_move_accept_op::reactive_socket_move_accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_accept_op.hpp, строка 213 · function

```
boost::asio::detail::reactive_socket_move_accept_op::reactive_socket_move_accept_op(const boost::system::error_code & success_ec,const PeerIoExecutor & peer_io_ex,socket_type socket,socket_ops::state_type state,const Protocol & protocol,typename Protocol::endpoint * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 213–225

```
218 Инициализирует — : peer_socket_type(peer_io_ex), reactive_socket_accept_op_base<peer_socket_type, Protocol>( success_ec, socket, state, *this, protocol, peer_endpoint, &reactive_socket_move_accept_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
224 Пустое тело функции.
```

<a id="sym-1615064"></a>

## boost::asio::detail::reactive_socket_move_accept_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_accept_op.hpp, строка 227 · function

```
void boost::asio::detail::reactive_socket_move_accept_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 227–271

```
232 Вызывает BOOST_ASIO_ASSUME(base != 0)
233 Объявляет — reactive_socket_move_accept_op* o( static_cast<reactive_socket_move_accept_op*>(base));
235 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
238 Если (owner)
239   Вызывает o->do_assign()
241 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
244 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
248 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
256 Объявляет — detail::move_binder2<Handler, boost::system::error_code, peer_socket_type> handler(0, static_cast<Handler&&>(o->handler_), o->ec_, static_cast<peer_socket_type&&>(*o));
260 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
261 Вызывает p.reset()
264 Если (owner)
266   Объявляет — fenced_block b(fenced_block::half);
267   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, "..."))
268   Вызывает w.complete(handler, handler.handler_)
269   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615065"></a>

## boost::asio::detail::reactive_socket_move_accept_op::do_immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_accept_op.hpp, строка 273 · function

```
void boost::asio::detail::reactive_socket_move_accept_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 273–309

```
276 Вызывает BOOST_ASIO_ASSUME(base != 0)
277 Объявляет — reactive_socket_move_accept_op* o( static_cast<reactive_socket_move_accept_op*>(base));
279 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
282 Вызывает o->do_assign()
284 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
287 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
291 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
299 Объявляет — detail::move_binder2<Handler, boost::system::error_code, peer_socket_type> handler(0, static_cast<Handler&&>(o->handler_), o->ec_, static_cast<peer_socket_type&&>(*o));
303 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
304 Вызывает p.reset()
306 Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, "..."))
307 Вызывает w.complete(handler, handler.handler_, io_ex)
308 Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615066"></a>

## boost::asio::detail::reactive_socket_connect_op_base::reactive_socket_connect_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_connect_op.hpp, строка 36 · function

```
boost::asio::detail::reactive_socket_connect_op_base::reactive_socket_connect_op_base(const boost::system::error_code & success_ec,socket_type socket,func_type complete_func)
```

AST · строки 36–42

```
38 Инициализирует — : reactor_op(success_ec, &reactive_socket_connect_op_base::do_perform, complete_func), socket_(socket)
41 Пустое тело функции.
```

<a id="sym-1615067"></a>

## boost::asio::detail::reactive_socket_connect_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_connect_op.hpp, строка 44 · function

```
status boost::asio::detail::reactive_socket_connect_op_base::do_perform(reactor_op * base)
```

AST · строки 44–56

```
46 Вызывает BOOST_ASIO_ASSUME(base != 0)
47 Объявляет — reactive_socket_connect_op_base* o( static_cast<reactive_socket_connect_op_base*>(base));
50 Объявляет — status result = socket_ops::non_blocking_connect( o->socket_, o->ec_) ? done : not_done;
53 Вызывает BOOST_ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_connect", o->ec_))
55 Возвращает result
```

<a id="sym-1615068"></a>

## boost::asio::detail::reactive_socket_connect_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_connect_op.hpp, строка 69 · prototype

```
boost::asio::detail::reactive_socket_connect_op::BOOST_ASIO_DEFINE_HANDLER_PTR(reactive_socket_connect_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615069"></a>

## boost::asio::detail::reactive_socket_connect_op::reactive_socket_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_connect_op.hpp, строка 71 · function

```
boost::asio::detail::reactive_socket_connect_op::reactive_socket_connect_op(const boost::system::error_code & success_ec,socket_type socket,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 71–78

```
73 Инициализирует — : reactive_socket_connect_op_base(success_ec, socket, &reactive_socket_connect_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
77 Пустое тело функции.
```

<a id="sym-1615070"></a>

## boost::asio::detail::reactive_socket_connect_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_connect_op.hpp, строка 80 · function

```
void boost::asio::detail::reactive_socket_connect_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 80–118

```
85 Вызывает BOOST_ASIO_ASSUME(base != 0)
86 Объявляет — reactive_socket_connect_op* o (static_cast<reactive_socket_connect_op*>(base));
88 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
90 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
93 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
97 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
105 Объявляет — detail::binder1<Handler, boost::system::error_code> handler(o->handler_, o->ec_);
107 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
108 Вызывает p.reset()
111 Если (owner)
113   Объявляет — fenced_block b(fenced_block::half);
114   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
115   Вызывает w.complete(handler, handler.handler_)
116   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615071"></a>

## boost::asio::detail::reactive_socket_connect_op::do_immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_connect_op.hpp, строка 120 · function

```
void boost::asio::detail::reactive_socket_connect_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 120–151

```
123 Вызывает BOOST_ASIO_ASSUME(base != 0)
124 Объявляет — reactive_socket_connect_op* o (static_cast<reactive_socket_connect_op*>(base));
126 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
128 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
131 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
135 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
143 Объявляет — detail::binder1<Handler, boost::system::error_code> handler(o->handler_, o->ec_);
145 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
146 Вызывает p.reset()
148 Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
149 Вызывает w.complete(handler, handler.handler_, io_ex)
150 Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615072"></a>

## boost::asio::detail::reactive_socket_recv_op_base::reactive_socket_recv_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recv_op.hpp, строка 38 · function

```
boost::asio::detail::reactive_socket_recv_op_base::reactive_socket_recv_op_base(const boost::system::error_code & success_ec,socket_type socket,socket_ops::state_type state,const MutableBufferSequence & buffers,socket_base::message_flags flags,func_type complete_func)
```

AST · строки 38–49

```
42 Инициализирует — : reactor_op(success_ec, &reactive_socket_recv_op_base::do_perform, complete_func), socket_(socket), state_(state), buffers_(buffers), flags_(flags)
48 Пустое тело функции.
```

<a id="sym-1615073"></a>

## boost::asio::detail::reactive_socket_recv_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recv_op.hpp, строка 51 · function

```
status boost::asio::detail::reactive_socket_recv_op_base::do_perform(reactor_op * base)
```

AST · строки 51–87

```
53 Вызывает BOOST_ASIO_ASSUME(base != 0)
54 Объявляет — reactive_socket_recv_op_base* o( static_cast<reactive_socket_recv_op_base*>(base));
57 Операция — typedef buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs_type;
60 Объявляет — status result;
61 Если (bufs_type::is_single_buffer)
63   Записывает в result значение socket_ops::non_blocking_recv1(o->socket_, bufs_type::first(o->buffers_).data(), bufs_type::first(o->buffers_).size(), o->flags_, (o->state_ & socket_ops::stream_oriented) != 0, o->ec_, o->bytes_transferred_) ? done : not_done
69 Иначе
71   Объявляет — bufs_type bufs(o->buffers_);
72   Записывает в result значение socket_ops::non_blocking_recv(o->socket_, bufs.buffers(), bufs.count(), o->flags_, (o->state_ & socket_ops::stream_oriented) != 0, o->ec_, o->bytes_transferred_) ? done : not_done
78 Если (result == done)
79   Если ((o->state_ & socket_ops::stream_oriented) != 0)
80     Если (o->bytes_transferred_ == 0)
81       Записывает в result значение done_and_exhausted
83 Вызывает BOOST_ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_recv", o->ec_, o->bytes_transferred_))
86 Возвращает result
```

<a id="sym-1615074"></a>

## boost::asio::detail::reactive_socket_recv_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recv_op.hpp, строка 104 · prototype

```
boost::asio::detail::reactive_socket_recv_op::BOOST_ASIO_DEFINE_HANDLER_PTR(reactive_socket_recv_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615075"></a>

## boost::asio::detail::reactive_socket_recv_op::reactive_socket_recv_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recv_op.hpp, строка 106 · function

```
boost::asio::detail::reactive_socket_recv_op::reactive_socket_recv_op(const boost::system::error_code & success_ec,socket_type socket,socket_ops::state_type state,const MutableBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 106–115

```
110 Инициализирует — : reactive_socket_recv_op_base<MutableBufferSequence>(success_ec, socket, state, buffers, flags, &reactive_socket_recv_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
114 Пустое тело функции.
```

<a id="sym-1615076"></a>

## boost::asio::detail::reactive_socket_recv_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recv_op.hpp, строка 117 · function

```
void boost::asio::detail::reactive_socket_recv_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 117–154

```
122 Вызывает BOOST_ASIO_ASSUME(base != 0)
123 Объявляет — reactive_socket_recv_op* o(static_cast<reactive_socket_recv_op*>(base));
124 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
126 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
129 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
133 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
141 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
143 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
144 Вызывает p.reset()
147 Если (owner)
149   Объявляет — fenced_block b(fenced_block::half);
150   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
151   Вызывает w.complete(handler, handler.handler_)
152   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615077"></a>

## boost::asio::detail::reactive_socket_recv_op::do_immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recv_op.hpp, строка 156 · function

```
void boost::asio::detail::reactive_socket_recv_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 156–186

```
159 Вызывает BOOST_ASIO_ASSUME(base != 0)
160 Объявляет — reactive_socket_recv_op* o(static_cast<reactive_socket_recv_op*>(base));
161 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
163 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
166 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
170 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
178 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
180 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
181 Вызывает p.reset()
183 Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
184 Вызывает w.complete(handler, handler.handler_, io_ex)
185 Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615078"></a>

## boost::asio::detail::reactive_socket_recvfrom_op_base::reactive_socket_recvfrom_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recvfrom_op.hpp, строка 38 · function

```
boost::asio::detail::reactive_socket_recvfrom_op_base::reactive_socket_recvfrom_op_base(const boost::system::error_code & success_ec,socket_type socket,int protocol_type,const MutableBufferSequence & buffers,Endpoint & endpoint,socket_base::message_flags flags,func_type complete_func)
```

AST · строки 38–50

```
42 Инициализирует — : reactor_op(success_ec, &reactive_socket_recvfrom_op_base::do_perform, complete_func), socket_(socket), protocol_type_(protocol_type), buffers_(buffers), sender_endpoint_(endpoint), flags_(flags)
49 Пустое тело функции.
```

<a id="sym-1615079"></a>

## boost::asio::detail::reactive_socket_recvfrom_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recvfrom_op.hpp, строка 52 · function

```
status boost::asio::detail::reactive_socket_recvfrom_op_base::do_perform(reactor_op * base)
```

AST · строки 52–87

```
54 Вызывает BOOST_ASIO_ASSUME(base != 0)
55 Объявляет — reactive_socket_recvfrom_op_base* o( static_cast<reactive_socket_recvfrom_op_base*>(base));
58 Операция — typedef buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs_type;
61 Объявляет — std::size_t addr_len = o->sender_endpoint_.capacity();
62 Объявляет — status result;
63 Если (bufs_type::is_single_buffer)
65   Записывает в result значение socket_ops::non_blocking_recvfrom1( o->socket_, bufs_type::first(o->buffers_).data(), bufs_type::first(o->buffers_).size(), o->flags_, o->sender_endpoint_.data(), &addr_len, o->ec_, o->bytes_transferred_) ? done : not_done
71 Иначе
73   Объявляет — bufs_type bufs(o->buffers_);
74   Записывает в result значение socket_ops::non_blocking_recvfrom(o->socket_, bufs.buffers(), bufs.count(), o->flags_, o->sender_endpoint_.data(), &addr_len, o->ec_, o->bytes_transferred_) ? done : not_done
80 Если (result && !o->ec_)
81   Вызывает o->sender_endpoint_.resize(addr_len)
83 Вызывает BOOST_ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_recvfrom", o->ec_, o->bytes_transferred_))
86 Возвращает result
```

<a id="sym-1615080"></a>

## boost::asio::detail::reactive_socket_recvfrom_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recvfrom_op.hpp, строка 106 · prototype

```
boost::asio::detail::reactive_socket_recvfrom_op::BOOST_ASIO_DEFINE_HANDLER_PTR(reactive_socket_recvfrom_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615081"></a>

## boost::asio::detail::reactive_socket_recvfrom_op::reactive_socket_recvfrom_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recvfrom_op.hpp, строка 108 · function

```
boost::asio::detail::reactive_socket_recvfrom_op::reactive_socket_recvfrom_op(const boost::system::error_code & success_ec,socket_type socket,int protocol_type,const MutableBufferSequence & buffers,Endpoint & endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 108–119

```
113 Инициализирует — : reactive_socket_recvfrom_op_base<MutableBufferSequence, Endpoint>( success_ec, socket, protocol_type, buffers, endpoint, flags, &reactive_socket_recvfrom_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
118 Пустое тело функции.
```

<a id="sym-1615082"></a>

## boost::asio::detail::reactive_socket_recvfrom_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recvfrom_op.hpp, строка 121 · function

```
void boost::asio::detail::reactive_socket_recvfrom_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 121–159

```
126 Вызывает BOOST_ASIO_ASSUME(base != 0)
127 Объявляет — reactive_socket_recvfrom_op* o( static_cast<reactive_socket_recvfrom_op*>(base));
129 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
131 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
134 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
138 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
146 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
148 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
149 Вызывает p.reset()
152 Если (owner)
154   Объявляет — fenced_block b(fenced_block::half);
155   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
156   Вызывает w.complete(handler, handler.handler_)
157   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615083"></a>

## boost::asio::detail::reactive_socket_recvfrom_op::do_immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recvfrom_op.hpp, строка 161 · function

```
void boost::asio::detail::reactive_socket_recvfrom_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 161–192

```
164 Вызывает BOOST_ASIO_ASSUME(base != 0)
165 Объявляет — reactive_socket_recvfrom_op* o( static_cast<reactive_socket_recvfrom_op*>(base));
167 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
169 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
172 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
176 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
184 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
186 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
187 Вызывает p.reset()
189 Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
190 Вызывает w.complete(handler, handler.handler_, io_ex)
191 Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615084"></a>

## boost::asio::detail::reactive_socket_recvmsg_op_base::reactive_socket_recvmsg_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recvmsg_op.hpp, строка 39 · function

```
boost::asio::detail::reactive_socket_recvmsg_op_base::reactive_socket_recvmsg_op_base(const boost::system::error_code & success_ec,socket_type socket,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,func_type complete_func)
```

AST · строки 39–50

```
43 Инициализирует — : reactor_op(success_ec, &reactive_socket_recvmsg_op_base::do_perform, complete_func), socket_(socket), buffers_(buffers), in_flags_(in_flags), out_flags_(out_flags)
49 Пустое тело функции.
```

<a id="sym-1615085"></a>

## boost::asio::detail::reactive_socket_recvmsg_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recvmsg_op.hpp, строка 52 · function

```
status boost::asio::detail::reactive_socket_recvmsg_op_base::do_perform(reactor_op * base)
```

AST · строки 52–70

```
54 Вызывает BOOST_ASIO_ASSUME(base != 0)
55 Объявляет — reactive_socket_recvmsg_op_base* o( static_cast<reactive_socket_recvmsg_op_base*>(base));
58 Объявляет — buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs(o->buffers_);
61 Объявляет — status result = socket_ops::non_blocking_recvmsg(o->socket_, bufs.buffers(), bufs.count(), o->in_flags_, o->out_flags_, o->ec_, o->bytes_transferred_) ? done : not_done;
66 Вызывает BOOST_ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_recvmsg", o->ec_, o->bytes_transferred_))
69 Возвращает result
```

<a id="sym-1615086"></a>

## boost::asio::detail::reactive_socket_recvmsg_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recvmsg_op.hpp, строка 87 · prototype

```
boost::asio::detail::reactive_socket_recvmsg_op::BOOST_ASIO_DEFINE_HANDLER_PTR(reactive_socket_recvmsg_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615087"></a>

## boost::asio::detail::reactive_socket_recvmsg_op::reactive_socket_recvmsg_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recvmsg_op.hpp, строка 89 · function

```
boost::asio::detail::reactive_socket_recvmsg_op::reactive_socket_recvmsg_op(const boost::system::error_code & success_ec,socket_type socket,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 89–100

```
94 Инициализирует — : reactive_socket_recvmsg_op_base<MutableBufferSequence>( success_ec, socket, buffers, in_flags, out_flags, &reactive_socket_recvmsg_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
99 Пустое тело функции.
```

<a id="sym-1615088"></a>

## boost::asio::detail::reactive_socket_recvmsg_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recvmsg_op.hpp, строка 102 · function

```
void boost::asio::detail::reactive_socket_recvmsg_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 102–140

```
107 Вызывает BOOST_ASIO_ASSUME(base != 0)
108 Объявляет — reactive_socket_recvmsg_op* o( static_cast<reactive_socket_recvmsg_op*>(base));
110 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
112 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
115 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
119 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
127 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
129 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
130 Вызывает p.reset()
133 Если (owner)
135   Объявляет — fenced_block b(fenced_block::half);
136   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
137   Вызывает w.complete(handler, handler.handler_)
138   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615089"></a>

## boost::asio::detail::reactive_socket_recvmsg_op::do_immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_recvmsg_op.hpp, строка 142 · function

```
void boost::asio::detail::reactive_socket_recvmsg_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 142–173

```
145 Вызывает BOOST_ASIO_ASSUME(base != 0)
146 Объявляет — reactive_socket_recvmsg_op* o( static_cast<reactive_socket_recvmsg_op*>(base));
148 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
150 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
153 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
157 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
165 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
167 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
168 Вызывает p.reset()
170 Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
171 Вызывает w.complete(handler, handler.handler_, io_ex)
172 Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615090"></a>

## boost::asio::detail::reactive_socket_send_op_base::reactive_socket_send_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_send_op.hpp, строка 38 · function

```
boost::asio::detail::reactive_socket_send_op_base::reactive_socket_send_op_base(const boost::system::error_code & success_ec,socket_type socket,socket_ops::state_type state,const ConstBufferSequence & buffers,socket_base::message_flags flags,func_type complete_func)
```

AST · строки 38–49

```
42 Инициализирует — : reactor_op(success_ec, &reactive_socket_send_op_base::do_perform, complete_func), socket_(socket), state_(state), buffers_(buffers), flags_(flags)
48 Пустое тело функции.
```

<a id="sym-1615091"></a>

## boost::asio::detail::reactive_socket_send_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_send_op.hpp, строка 51 · function

```
status boost::asio::detail::reactive_socket_send_op_base::do_perform(reactor_op * base)
```

AST · строки 51–90

```
53 Вызывает BOOST_ASIO_ASSUME(base != 0)
54 Объявляет — reactive_socket_send_op_base* o( static_cast<reactive_socket_send_op_base*>(base));
57 Операция — typedef buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence> bufs_type;
60 Объявляет — status result;
61 Если (bufs_type::is_single_buffer)
63   Записывает в result значение socket_ops::non_blocking_send1(o->socket_, bufs_type::first(o->buffers_).data(), bufs_type::first(o->buffers_).size(), o->flags_, o->ec_, o->bytes_transferred_) ? done : not_done
68   Если (result == done)
69     Если ((o->state_ & socket_ops::stream_oriented) != 0)
70       Если (o->bytes_transferred_ < bufs_type::first(o->buffers_).size())
71         Записывает в result значение done_and_exhausted
73 Иначе
75   Объявляет — bufs_type bufs(o->buffers_);
76   Записывает в result значение socket_ops::non_blocking_send(o->socket_, bufs.buffers(), bufs.count(), o->flags_, o->ec_, o->bytes_transferred_) ? done : not_done
80   Если (result == done)
81     Если ((o->state_ & socket_ops::stream_oriented) != 0)
82       Если (o->bytes_transferred_ < bufs.total_size())
83         Записывает в result значение done_and_exhausted
86 Вызывает BOOST_ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_send", o->ec_, o->bytes_transferred_))
89 Возвращает result
```

<a id="sym-1615092"></a>

## boost::asio::detail::reactive_socket_send_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_send_op.hpp, строка 107 · prototype

```
boost::asio::detail::reactive_socket_send_op::BOOST_ASIO_DEFINE_HANDLER_PTR(reactive_socket_send_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615093"></a>

## boost::asio::detail::reactive_socket_send_op::reactive_socket_send_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_send_op.hpp, строка 109 · function

```
boost::asio::detail::reactive_socket_send_op::reactive_socket_send_op(const boost::system::error_code & success_ec,socket_type socket,socket_ops::state_type state,const ConstBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 109–118

```
113 Инициализирует — : reactive_socket_send_op_base<ConstBufferSequence>(success_ec, socket, state, buffers, flags, &reactive_socket_send_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
117 Пустое тело функции.
```

<a id="sym-1615094"></a>

## boost::asio::detail::reactive_socket_send_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_send_op.hpp, строка 120 · function

```
void boost::asio::detail::reactive_socket_send_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 120–157

```
125 Вызывает BOOST_ASIO_ASSUME(base != 0)
126 Объявляет — reactive_socket_send_op* o(static_cast<reactive_socket_send_op*>(base));
127 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
129 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
132 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
136 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
144 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
146 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
147 Вызывает p.reset()
150 Если (owner)
152   Объявляет — fenced_block b(fenced_block::half);
153   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
154   Вызывает w.complete(handler, handler.handler_)
155   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615095"></a>

## boost::asio::detail::reactive_socket_send_op::do_immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_send_op.hpp, строка 159 · function

```
void boost::asio::detail::reactive_socket_send_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 159–189

```
162 Вызывает BOOST_ASIO_ASSUME(base != 0)
163 Объявляет — reactive_socket_send_op* o(static_cast<reactive_socket_send_op*>(base));
164 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
166 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
169 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
173 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
181 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
183 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
184 Вызывает p.reset()
186 Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
187 Вызывает w.complete(handler, handler.handler_, io_ex)
188 Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615096"></a>

## boost::asio::detail::reactive_socket_sendto_op_base::reactive_socket_sendto_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_sendto_op.hpp, строка 38 · function

```
boost::asio::detail::reactive_socket_sendto_op_base::reactive_socket_sendto_op_base(const boost::system::error_code & success_ec,socket_type socket,const ConstBufferSequence & buffers,const Endpoint & endpoint,socket_base::message_flags flags,func_type complete_func)
```

AST · строки 38–49

```
42 Инициализирует — : reactor_op(success_ec, &reactive_socket_sendto_op_base::do_perform, complete_func), socket_(socket), buffers_(buffers), destination_(endpoint), flags_(flags)
48 Пустое тело функции.
```

<a id="sym-1615097"></a>

## boost::asio::detail::reactive_socket_sendto_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_sendto_op.hpp, строка 51 · function

```
status boost::asio::detail::reactive_socket_sendto_op_base::do_perform(reactor_op * base)
```

AST · строки 51–82

```
53 Вызывает BOOST_ASIO_ASSUME(base != 0)
54 Объявляет — reactive_socket_sendto_op_base* o( static_cast<reactive_socket_sendto_op_base*>(base));
57 Операция — typedef buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence> bufs_type;
60 Объявляет — status result;
61 Если (bufs_type::is_single_buffer)
63   Записывает в result значение socket_ops::non_blocking_sendto1(o->socket_, bufs_type::first(o->buffers_).data(), bufs_type::first(o->buffers_).size(), o->flags_, o->destination_.data(), o->destination_.size(), o->ec_, o->bytes_transferred_) ? done : not_done
69 Иначе
71   Объявляет — bufs_type bufs(o->buffers_);
72   Записывает в result значение socket_ops::non_blocking_sendto(o->socket_, bufs.buffers(), bufs.count(), o->flags_, o->destination_.data(), o->destination_.size(), o->ec_, o->bytes_transferred_) ? done : not_done
78 Вызывает BOOST_ASIO_HANDLER_REACTOR_OPERATION((*o, "non_blocking_sendto", o->ec_, o->bytes_transferred_))
81 Возвращает result
```

<a id="sym-1615098"></a>

## boost::asio::detail::reactive_socket_sendto_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_sendto_op.hpp, строка 100 · prototype

```
boost::asio::detail::reactive_socket_sendto_op::BOOST_ASIO_DEFINE_HANDLER_PTR(reactive_socket_sendto_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615099"></a>

## boost::asio::detail::reactive_socket_sendto_op::reactive_socket_sendto_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_sendto_op.hpp, строка 102 · function

```
boost::asio::detail::reactive_socket_sendto_op::reactive_socket_sendto_op(const boost::system::error_code & success_ec,socket_type socket,const ConstBufferSequence & buffers,const Endpoint & endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 102–112

```
106 Инициализирует — : reactive_socket_sendto_op_base<ConstBufferSequence, Endpoint>( success_ec, socket, buffers, endpoint, flags, &reactive_socket_sendto_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
111 Пустое тело функции.
```

<a id="sym-1615100"></a>

## boost::asio::detail::reactive_socket_sendto_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_sendto_op.hpp, строка 114 · function

```
void boost::asio::detail::reactive_socket_sendto_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 114–151

```
119 Вызывает BOOST_ASIO_ASSUME(base != 0)
120 Объявляет — reactive_socket_sendto_op* o(static_cast<reactive_socket_sendto_op*>(base));
121 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
123 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
126 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
130 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
138 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
140 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
141 Вызывает p.reset()
144 Если (owner)
146   Объявляет — fenced_block b(fenced_block::half);
147   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
148   Вызывает w.complete(handler, handler.handler_)
149   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615101"></a>

## boost::asio::detail::reactive_socket_sendto_op::do_immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_sendto_op.hpp, строка 153 · function

```
void boost::asio::detail::reactive_socket_sendto_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 153–183

```
156 Вызывает BOOST_ASIO_ASSUME(base != 0)
157 Объявляет — reactive_socket_sendto_op* o(static_cast<reactive_socket_sendto_op*>(base));
158 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
160 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
163 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
167 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
175 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
177 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
178 Вызывает p.reset()
180 Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
181 Вызывает w.complete(handler, handler.handler_, io_ex)
182 Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615102"></a>

## boost::asio::detail::reactive_socket_service::implementation_type::implementation_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 68 · function

```
boost::asio::detail::reactive_socket_service::implementation_type::implementation_type()
```

AST · строки 68–71

```
69 Инициализирует — : protocol_(endpoint_type().protocol())
70 Пустое тело функции.
```

<a id="sym-1615103"></a>

## boost::asio::detail::reactive_socket_service::reactive_socket_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 78 · function

```
boost::asio::detail::reactive_socket_service::reactive_socket_service(execution_context & context)
```

AST · строки 78–83

```
79 Инициализирует — : execution_context_service_base< reactive_socket_service<Protocol>>(context), reactive_socket_service_base(context)
82 Пустое тело функции.
```

<a id="sym-1615104"></a>

## boost::asio::detail::reactive_socket_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 86 · function

```
void boost::asio::detail::reactive_socket_service::shutdown()
```

Передаёт управление this->base_shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает this->base_shutdown()
```

<a id="sym-1615105"></a>

## boost::asio::detail::reactive_socket_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 92 · function

```
void boost::asio::detail::reactive_socket_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

AST · строки 92–99

```
95 Вызывает this->base_move_construct(impl, other_impl)
97 Записывает в impl.protocol_ значение other_impl.protocol_
98 Записывает в other_impl.protocol_ значение endpoint_type().protocol()
```

<a id="sym-1615106"></a>

## boost::asio::detail::reactive_socket_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 102 · function

```
void boost::asio::detail::reactive_socket_service::move_assign(implementation_type & impl,reactive_socket_service_base & other_service,implementation_type & other_impl)
```

AST · строки 102–110

```
106 Вызывает this->base_move_assign(impl, other_service, other_impl)
108 Записывает в impl.protocol_ значение other_impl.protocol_
109 Записывает в other_impl.protocol_ значение endpoint_type().protocol()
```

<a id="sym-1615107"></a>

## boost::asio::detail::reactive_socket_service::converting_move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 114 · function

```
void boost::asio::detail::reactive_socket_service::converting_move_construct(implementation_type & impl,reactive_socket_service<Protocol1> &,typename reactive_socket_service<Protocol1>::implementation_type & other_impl)
```

AST с фрагментами · строки 114–123

```
119 Вызывает this->base_move_construct(impl, other_impl)
121 Записывает в impl.protocol_ значение protocol_type(other_impl.protocol_)
122 Обновляет other_impl.protocol_ операцией = typename с Protocol1::endpoint().protocol()
```

<a id="sym-1615108"></a>

## boost::asio::detail::reactive_socket_service::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 126 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service::open(implementation_type & impl,const protocol_type & protocol,boost::system::error_code & ec)
```

AST · строки 126–135

```
129 Если (!do_open(impl, protocol.family(), protocol.type(), protocol.protocol(), ec))
131   Записывает в impl.protocol_ значение protocol
133 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
134 Возвращает ec
```

<a id="sym-1615109"></a>

## boost::asio::detail::reactive_socket_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 138 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service::assign(implementation_type & impl,const protocol_type & protocol,const native_handle_type & native_socket,boost::system::error_code & ec)
```

AST · строки 138–147

```
142 Если (!do_assign(impl, protocol.type(), native_socket, ec))
143   Записывает в impl.protocol_ значение protocol
145 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
146 Возвращает ec
```

<a id="sym-1615110"></a>

## boost::asio::detail::reactive_socket_service::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 150 · function

```
native_handle_type boost::asio::detail::reactive_socket_service::native_handle(implementation_type & impl)
```

AST · строки 150–153

```
152 Возвращает impl.socket_
```

<a id="sym-1615111"></a>

## boost::asio::detail::reactive_socket_service::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 156 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service::bind(implementation_type & impl,const endpoint_type & endpoint,boost::system::error_code & ec)
```

AST · строки 156–163

```
159 Вызывает socket_ops::bind(impl.socket_, endpoint.data(), endpoint.size(), ec)
161 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
162 Возвращает ec
```

<a id="sym-1615112"></a>

## boost::asio::detail::reactive_socket_service::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 167 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service::set_option(implementation_type & impl,const Option & option,boost::system::error_code & ec)
```

AST · строки 167–176

```
170 Вызывает socket_ops::setsockopt(impl.socket_, impl.state_, option.level(impl.protocol_), option.name(impl.protocol_), option.data(impl.protocol_), option.size(impl.protocol_), ec)
174 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
175 Возвращает ec
```

<a id="sym-1615113"></a>

## boost::asio::detail::reactive_socket_service::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 180 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service::get_option(const implementation_type & impl,Option & option,boost::system::error_code & ec) const
```

AST · строки 180–192

```
183 Объявляет — std::size_t size = option.size(impl.protocol_);
184 Вызывает socket_ops::getsockopt(impl.socket_, impl.state_, option.level(impl.protocol_), option.name(impl.protocol_), option.data(impl.protocol_), &size, ec)
187 Если (!ec)
188   Вызывает option.resize(impl.protocol_, size)
190 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
191 Возвращает ec
```

<a id="sym-1615114"></a>

## boost::asio::detail::reactive_socket_service::local_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 195 · function

```
endpoint_type boost::asio::detail::reactive_socket_service::local_endpoint(const implementation_type & impl,boost::system::error_code & ec) const
```

AST · строки 195–207

```
198 Объявляет — endpoint_type endpoint;
199 Объявляет — std::size_t addr_len = endpoint.capacity();
200 Если (socket_ops::getsockname(impl.socket_, endpoint.data(), &addr_len, ec))
202   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
203   Возвращает endpoint_type()
205 Вызывает endpoint.resize(addr_len)
206 Возвращает endpoint
```

<a id="sym-1615115"></a>

## boost::asio::detail::reactive_socket_service::remote_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 210 · function

```
endpoint_type boost::asio::detail::reactive_socket_service::remote_endpoint(const implementation_type & impl,boost::system::error_code & ec) const
```

AST · строки 210–223

```
213 Объявляет — endpoint_type endpoint;
214 Объявляет — std::size_t addr_len = endpoint.capacity();
215 Если (socket_ops::getpeername(impl.socket_, endpoint.data(), &addr_len, false, ec))
218   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
219   Возвращает endpoint_type()
221 Вызывает endpoint.resize(addr_len)
222 Возвращает endpoint
```

<a id="sym-1615116"></a>

## boost::asio::detail::reactive_socket_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 226 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service::shutdown(base_implementation_type & impl,socket_base::shutdown_type what,boost::system::error_code & ec)
```

AST · строки 226–233

```
229 Вызывает socket_ops::shutdown(impl.socket_, what, ec)
231 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
232 Возвращает ec
```

<a id="sym-1615117"></a>

## boost::asio::detail::reactive_socket_service::send_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 238 · function

```
size_t boost::asio::detail::reactive_socket_service::send_to(implementation_type & impl,const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST · строки 238–263

```
242 Операция — typedef buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence> bufs_type;
245 Объявляет — size_t n;
246 Если (bufs_type::is_single_buffer)
248   Записывает в n значение socket_ops::sync_sendto1(impl.socket_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), flags, destination.data(), destination.size(), ec)
253 Иначе
255   Объявляет — bufs_type bufs(buffers);
256   Записывает в n значение socket_ops::sync_sendto(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, destination.data(), destination.size(), ec)
261 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
262 Возвращает n
```

<a id="sym-1615118"></a>

## boost::asio::detail::reactive_socket_service::send_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 266 · function

```
size_t boost::asio::detail::reactive_socket_service::send_to(implementation_type & impl,const null_buffers &,const endpoint_type &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 266–275

```
271 Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
273 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
274 Возвращает 0
```

<a id="sym-1615119"></a>

## boost::asio::detail::reactive_socket_service::async_send_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 280 · function

```
void boost::asio::detail::reactive_socket_service::async_send_to(implementation_type & impl,const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 280–313

```
285 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
288 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
292 Операция — typedef reactive_socket_sendto_op<ConstBufferSequence, endpoint_type, Handler, IoExecutor> op;
294 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
296 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, buffers, destination, flags, handler, io_ex)
300 Если (slot.is_connected())
302   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::write_op)
307 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_send_to"))
310 Вызывает start_op(impl, reactor::write_op, p.p, is_continuation, true, false, true, &io_ex, 0)
312 Записывает в p.v значение p.p = 0
```

<a id="sym-1615120"></a>

## boost::asio::detail::reactive_socket_service::async_send_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 317 · function

```
void boost::asio::detail::reactive_socket_service::async_send_to(implementation_type & impl,const null_buffers &,const endpoint_type &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 317–347

```
321 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
324 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
328 Операция — typedef reactive_null_buffers_op<Handler, IoExecutor> op;
329 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
331 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
334 Если (slot.is_connected())
336   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::write_op)
341 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_send_to(null_buffers)"))
344 Вызывает start_op(impl, reactor::write_op, p.p, is_continuation, false, false, false, &io_ex, 0)
346 Записывает в p.v значение p.p = 0
```

<a id="sym-1615121"></a>

## boost::asio::detail::reactive_socket_service::receive_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 352 · function

```
size_t boost::asio::detail::reactive_socket_service::receive_from(implementation_type & impl,const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST · строки 352–380

```
357 Операция — typedef buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs_type;
360 Объявляет — std::size_t addr_len = sender_endpoint.capacity();
361 Объявляет — std::size_t n;
362 Если (bufs_type::is_single_buffer)
364   Записывает в n значение socket_ops::sync_recvfrom1(impl.socket_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), flags, sender_endpoint.data(), &addr_len, ec)
368 Иначе
370   Объявляет — bufs_type bufs(buffers);
371   Записывает в n значение socket_ops::sync_recvfrom(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, sender_endpoint.data(), &addr_len, ec)
375 Если (!ec)
376   Вызывает sender_endpoint.resize(addr_len)
378 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
379 Возвращает n
```

<a id="sym-1615122"></a>

## boost::asio::detail::reactive_socket_service::receive_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 383 · function

```
size_t boost::asio::detail::reactive_socket_service::receive_from(implementation_type & impl,const null_buffers &,endpoint_type & sender_endpoint,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 383–395

```
388 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
391 Записывает в sender_endpoint значение endpoint_type()
393 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
394 Возвращает 0
```

<a id="sym-1615123"></a>

## boost::asio::detail::reactive_socket_service::async_receive_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 402 · function

```
void boost::asio::detail::reactive_socket_service::async_receive_from(implementation_type & impl,const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 402–438

```
407 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
410 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
414 Операция — typedef reactive_socket_recvfrom_op<MutableBufferSequence, endpoint_type, Handler, IoExecutor> op;
416 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
418 Объявляет — int protocol = impl.protocol_.type();
419 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, protocol, buffers, sender_endpoint, flags, handler, io_ex)
423 Если (slot.is_connected())
425   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::read_op)
430 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive_from"))
433 Вызывает start_op(impl, (flags & socket_base::message_out_of_band) ? reactor::except_op : reactor::read_op, p.p, is_continuation, true, false, true, &io_ex, 0)
437 Записывает в p.v значение p.p = 0
```

<a id="sym-1615124"></a>

## boost::asio::detail::reactive_socket_service::async_receive_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 442 · function

```
void boost::asio::detail::reactive_socket_service::async_receive_from(implementation_type & impl,const null_buffers &,endpoint_type & sender_endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 442–477

```
446 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
449 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
453 Операция — typedef reactive_null_buffers_op<Handler, IoExecutor> op;
454 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
456 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
459 Если (slot.is_connected())
461   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::read_op)
466 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive_from(null_buffers)"))
470 Записывает в sender_endpoint значение endpoint_type()
472 Вызывает start_op(impl, (flags & socket_base::message_out_of_band) ? reactor::except_op : reactor::read_op, p.p, is_continuation, false, false, false, &io_ex, 0)
476 Записывает в p.v значение p.p = 0
```

<a id="sym-1615125"></a>

## boost::asio::detail::reactive_socket_service::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 481 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service::accept(implementation_type & impl,Socket & peer,endpoint_type * peer_endpoint,boost::system::error_code & ec)
```

AST · строки 481–509

```
485 Если (peer.is_open())
487   Записывает в ec значение boost::asio::error::already_open
488   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
489   Возвращает ec
492 Объявляет — std::size_t addr_len = peer_endpoint ? peer_endpoint->capacity() : 0;
493 Объявляет — socket_holder new_socket(socket_ops::sync_accept(impl.socket_, impl.state_, peer_endpoint ? peer_endpoint->data() : 0, peer_endpoint ? &addr_len : 0, ec));
498 Если (new_socket.get() != invalid_socket)
500   Если (peer_endpoint)
501     Вызывает peer_endpoint->resize(addr_len)
502   Вызывает peer.assign(impl.protocol_, new_socket.get(), ec)
503   Если (!ec)
504     Вызывает new_socket.release()
507 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
508 Возвращает ec
```

<a id="sym-1615126"></a>

## boost::asio::detail::reactive_socket_service::async_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 514 · function

```
void boost::asio::detail::reactive_socket_service::async_accept(implementation_type & impl,Socket & peer,endpoint_type * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 514–543

```
517 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
520 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
524 Операция — typedef reactive_socket_accept_op<Socket, Protocol, Handler, IoExecutor> op;
525 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
527 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, peer, impl.protocol_, peer_endpoint, handler, io_ex)
531 Если (slot.is_connected() && !peer.is_open())
533   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::read_op)
538 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_accept"))
541 Вызывает start_accept_op(impl, p.p, is_continuation, peer.is_open(), &io_ex, 0)
542 Записывает в p.v значение p.p = 0
```

<a id="sym-1615127"></a>

## boost::asio::detail::reactive_socket_service::async_move_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 548 · function

```
void boost::asio::detail::reactive_socket_service::async_move_accept(implementation_type & impl,const PeerIoExecutor & peer_io_ex,endpoint_type * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 548–579

```
552 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
555 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
559 Операция — typedef reactive_socket_move_accept_op<Protocol, PeerIoExecutor, Handler, IoExecutor> op;
561 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
563 Записывает в p.p значение new (p.v) op(success_ec_, peer_io_ex, impl.socket_, impl.state_, impl.protocol_, peer_endpoint, handler, io_ex)
567 Если (slot.is_connected())
569   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::read_op)
574 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_accept"))
577 Вызывает start_accept_op(impl, p.p, is_continuation, false, &io_ex, 0)
578 Записывает в p.v значение p.p = 0
```

<a id="sym-1615128"></a>

## boost::asio::detail::reactive_socket_service::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 582 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service::connect(implementation_type & impl,const endpoint_type & peer_endpoint,boost::system::error_code & ec)
```

AST · строки 582–589

```
585 Вызывает socket_ops::sync_connect(impl.socket_, peer_endpoint.data(), peer_endpoint.size(), ec)
587 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
588 Возвращает ec
```

<a id="sym-1615129"></a>

## boost::asio::detail::reactive_socket_service::async_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service.hpp, строка 593 · function

```
void boost::asio::detail::reactive_socket_service::async_connect(implementation_type & impl,const endpoint_type & peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 593–623

```
597 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
600 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
604 Операция — typedef reactive_socket_connect_op<Handler, IoExecutor> op;
605 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
607 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, handler, io_ex)
610 Если (slot.is_connected())
612   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::connect_op)
617 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_connect"))
620 Вызывает start_connect_op(impl, p.p, is_continuation, peer_endpoint.data(), peer_endpoint.size(), &io_ex, 0)
622 Записывает в p.v значение p.p = 0
```

<a id="sym-1615130"></a>

## boost::asio::detail::reactive_socket_service_base::reactive_socket_service_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 69 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::reactive_socket_service_base::reactive_socket_service_base(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615131"></a>

## boost::asio::detail::reactive_socket_service_base::base_shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 72 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::reactive_socket_service_base::base_shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1615132"></a>

## boost::asio::detail::reactive_socket_service_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 75 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::reactive_socket_service_base::construct(base_implementation_type & impl)
```

Комментарий исходника

```
Construct a new socket implementation.
```

<a id="sym-1615133"></a>

## boost::asio::detail::reactive_socket_service_base::base_move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 78 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::reactive_socket_service_base::base_move_construct(base_implementation_type & impl,base_implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new socket implementation.
```

<a id="sym-1615134"></a>

## boost::asio::detail::reactive_socket_service_base::base_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 82 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::reactive_socket_service_base::base_move_assign(base_implementation_type & impl,reactive_socket_service_base & other_service,base_implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another socket implementation.
```

<a id="sym-1615135"></a>

## boost::asio::detail::reactive_socket_service_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 87 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::reactive_socket_service_base::destroy(base_implementation_type & impl)
```

Комментарий исходника

```
Destroy a socket implementation.
```

<a id="sym-1615136"></a>

## boost::asio::detail::reactive_socket_service_base::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 90 · function

```
bool boost::asio::detail::reactive_socket_service_base::is_open(const base_implementation_type & impl) const
```

Результат определяет оператор != для левого операнда impl.socket_ и правого операнда invalid_socket.

AST · строки 90–93

```
92 Возвращает impl.socket_ != invalid_socket
```

<a id="sym-1615137"></a>

## boost::asio::detail::reactive_socket_service_base::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 96 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::reactive_socket_service_base::close(base_implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Destroy a socket implementation.
```

<a id="sym-1615138"></a>

## boost::asio::detail::reactive_socket_service_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 100 · prototype

```
BOOST_ASIO_DECL socket_type boost::asio::detail::reactive_socket_service_base::release(base_implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Release ownership of the socket.
```

<a id="sym-1615139"></a>

## boost::asio::detail::reactive_socket_service_base::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 104 · function

```
native_handle_type boost::asio::detail::reactive_socket_service_base::native_handle(base_implementation_type & impl)
```

AST · строки 104–107

```
106 Возвращает impl.socket_
```

<a id="sym-1615140"></a>

## boost::asio::detail::reactive_socket_service_base::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 110 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::reactive_socket_service_base::cancel(base_implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the socket.
```

<a id="sym-1615141"></a>

## boost::asio::detail::reactive_socket_service_base::at_mark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 114 · function

```
bool boost::asio::detail::reactive_socket_service_base::at_mark(const base_implementation_type & impl,boost::system::error_code & ec) const
```

Возвращает результат socket_ops::sockatmark с аргументами impl.socket_, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–118

```
117 Возвращает socket_ops::sockatmark(impl.socket_, ec)
```

<a id="sym-1615142"></a>

## boost::asio::detail::reactive_socket_service_base::available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 121 · function

```
std::size_t boost::asio::detail::reactive_socket_service_base::available(const base_implementation_type & impl,boost::system::error_code & ec) const
```

Возвращает результат socket_ops::available с аргументами impl.socket_, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–125

```
124 Возвращает socket_ops::available(impl.socket_, ec)
```

<a id="sym-1615143"></a>

## boost::asio::detail::reactive_socket_service_base::listen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 128 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service_base::listen(base_implementation_type & impl,int backlog,boost::system::error_code & ec)
```

AST · строки 128–133

```
131 Вызывает socket_ops::listen(impl.socket_, backlog, ec)
132 Возвращает ec
```

<a id="sym-1615144"></a>

## boost::asio::detail::reactive_socket_service_base::io_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 137 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service_base::io_control(base_implementation_type & impl,IO_Control_Command & command,boost::system::error_code & ec)
```

AST · строки 137–143

```
140 Вызывает socket_ops::ioctl(impl.socket_, impl.state_, command.name(), static_cast<ioctl_arg_type*>(command.data()), ec)
142 Возвращает ec
```

<a id="sym-1615145"></a>

## boost::asio::detail::reactive_socket_service_base::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 146 · function

```
bool boost::asio::detail::reactive_socket_service_base::non_blocking(const base_implementation_type & impl) const
```

AST · строки 146–149

```
148 Возвращает (impl.state_ & socket_ops::user_set_non_blocking) != 0
```

<a id="sym-1615146"></a>

## boost::asio::detail::reactive_socket_service_base::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 152 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service_base::non_blocking(base_implementation_type & impl,bool mode,boost::system::error_code & ec)
```

AST · строки 152–157

```
155 Вызывает socket_ops::set_user_non_blocking(impl.socket_, impl.state_, mode, ec)
156 Возвращает ec
```

<a id="sym-1615147"></a>

## boost::asio::detail::reactive_socket_service_base::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 160 · function

```
bool boost::asio::detail::reactive_socket_service_base::native_non_blocking(const base_implementation_type & impl) const
```

AST · строки 160–163

```
162 Возвращает (impl.state_ & socket_ops::internal_non_blocking) != 0
```

<a id="sym-1615148"></a>

## boost::asio::detail::reactive_socket_service_base::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 166 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service_base::native_non_blocking(base_implementation_type & impl,bool mode,boost::system::error_code & ec)
```

AST · строки 166–171

```
169 Вызывает socket_ops::set_internal_non_blocking(impl.socket_, impl.state_, mode, ec)
170 Возвращает ec
```

<a id="sym-1615149"></a>

## boost::asio::detail::reactive_socket_service_base::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 175 · function

```
boost::system::error_code boost::asio::detail::reactive_socket_service_base::wait(base_implementation_type & impl,socket_base::wait_type w,boost::system::error_code & ec)
```

AST · строки 175–195

```
178 Выбор ветви — switch (w)
180   Ветка socket_base::wait_read
181     Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
182     Выходит из ближайшего цикла или switch — break;
183   Ветка socket_base::wait_write
184     Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
185     Выходит из ближайшего цикла или switch — break;
186   Ветка socket_base::wait_error
187     Вызывает socket_ops::poll_error(impl.socket_, impl.state_, -1, ec)
188     Выходит из ближайшего цикла или switch — break;
189   Ветка default
190     Записывает в ec значение boost::asio::error::invalid_argument
191     Выходит из ближайшего цикла или switch — break;
194 Возвращает ec
```

<a id="sym-1615150"></a>

## boost::asio::detail::reactive_socket_service_base::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 200 · function

```
void boost::asio::detail::reactive_socket_service_base::async_wait(base_implementation_type & impl,socket_base::wait_type w,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 200–249

```
203 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
206 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
210 Операция — typedef reactive_wait_op<Handler, IoExecutor> op;
211 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
213 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
215 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_wait"))
218 Объявляет — int op_type;
219 Выбор ветви — switch (w)
221   Ветка socket_base::wait_read
222     Записывает в op_type значение reactor::read_op
223     Выходит из ближайшего цикла или switch — break;
224   Ветка socket_base::wait_write
225     Записывает в op_type значение reactor::write_op
226     Выходит из ближайшего цикла или switch — break;
227   Ветка socket_base::wait_error
228     Записывает в op_type значение reactor::except_op
229     Выходит из ближайшего цикла или switch — break;
230   Ветка default
231     Записывает в p.p->ec_ значение boost::asio::error::invalid_argument
232     Вызывает start_op(impl, reactor::read_op, p.p, is_continuation, false, true, false, &io_ex, 0)
234     Записывает в p.v значение p.p = 0
235     Завершает вызов без значения
239 Если (slot.is_connected())
241   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, op_type)
246 Вызывает start_op(impl, op_type, p.p, is_continuation, false, false, false, &io_ex, 0)
248 Записывает в p.v значение p.p = 0
```

<a id="sym-1615151"></a>

## boost::asio::detail::reactive_socket_service_base::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 253 · function

```
size_t boost::asio::detail::reactive_socket_service_base::send(base_implementation_type & impl,const ConstBufferSequence & buffers,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST · строки 253–272

```
257 Операция — typedef buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence> bufs_type;
260 Если (bufs_type::is_single_buffer)
262   Возвращает socket_ops::sync_send1(impl.socket_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), flags, ec)
266 Иначе
268   Объявляет — bufs_type bufs(buffers);
269   Возвращает socket_ops::sync_send(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, bufs.all_empty(), ec)
```

<a id="sym-1615152"></a>

## boost::asio::detail::reactive_socket_service_base::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 275 · function

```
size_t boost::asio::detail::reactive_socket_service_base::send(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 275–282

```
279 Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
281 Возвращает 0
```

<a id="sym-1615153"></a>

## boost::asio::detail::reactive_socket_service_base::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 287 · function

```
void boost::asio::detail::reactive_socket_service_base::async_send(base_implementation_type & impl,const ConstBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 287–321

```
291 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
294 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
298 Операция — typedef reactive_socket_send_op< ConstBufferSequence, Handler, IoExecutor> op;
300 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
302 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, buffers, flags, handler, io_ex)
306 Если (slot.is_connected())
308   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::write_op)
313 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_send"))
316 Вызывает start_op(impl, reactor::write_op, p.p, is_continuation, true, ((impl.state_ & socket_ops::stream_oriented) && buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence>::all_empty(buffers)), true, &io_ex, 0)
320 Записывает в p.v значение p.p = 0
```

<a id="sym-1615154"></a>

## boost::asio::detail::reactive_socket_service_base::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 325 · function

```
void boost::asio::detail::reactive_socket_service_base::async_send(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 325–354

```
328 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
331 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
335 Операция — typedef reactive_null_buffers_op<Handler, IoExecutor> op;
336 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
338 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
341 Если (slot.is_connected())
343   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::write_op)
348 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_send(null_buffers)"))
351 Вызывает start_op(impl, reactor::write_op, p.p, is_continuation, false, false, false, &io_ex, 0)
353 Записывает в p.v значение p.p = 0
```

<a id="sym-1615155"></a>

## boost::asio::detail::reactive_socket_service_base::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 358 · function

```
size_t boost::asio::detail::reactive_socket_service_base::receive(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST · строки 358–377

```
362 Операция — typedef buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs_type;
365 Если (bufs_type::is_single_buffer)
367   Возвращает socket_ops::sync_recv1(impl.socket_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), flags, ec)
371 Иначе
373   Объявляет — bufs_type bufs(buffers);
374   Возвращает socket_ops::sync_recv(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, bufs.all_empty(), ec)
```

<a id="sym-1615156"></a>

## boost::asio::detail::reactive_socket_service_base::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 380 · function

```
size_t boost::asio::detail::reactive_socket_service_base::receive(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 380–387

```
384 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
386 Возвращает 0
```

<a id="sym-1615157"></a>

## boost::asio::detail::reactive_socket_service_base::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 393 · function

```
void boost::asio::detail::reactive_socket_service_base::async_receive(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 393–431

```
397 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
400 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
404 Операция — typedef reactive_socket_recv_op< MutableBufferSequence, Handler, IoExecutor> op;
406 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
408 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, buffers, flags, handler, io_ex)
412 Если (slot.is_connected())
414   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::read_op)
419 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive"))
422 Вызывает start_op(impl, (flags & socket_base::message_out_of_band) ? reactor::except_op : reactor::read_op, p.p, is_continuation, (flags & socket_base::message_out_of_band) == 0, ((impl.state_ & socket_ops::stream_oriented) && buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::all_empty(buffers)), true, &io_ex, 0)
430 Записывает в p.v значение p.p = 0
```

<a id="sym-1615158"></a>

## boost::asio::detail::reactive_socket_service_base::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 435 · function

```
void boost::asio::detail::reactive_socket_service_base::async_receive(base_implementation_type & impl,const null_buffers &,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 435–467

```
439 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
442 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
446 Операция — typedef reactive_null_buffers_op<Handler, IoExecutor> op;
447 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
449 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
452 Если (slot.is_connected())
454   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::read_op)
459 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive(null_buffers)"))
462 Вызывает start_op(impl, (flags & socket_base::message_out_of_band) ? reactor::except_op : reactor::read_op, p.p, is_continuation, false, false, false, &io_ex, 0)
466 Записывает в p.v значение p.p = 0
```

<a id="sym-1615159"></a>

## boost::asio::detail::reactive_socket_service_base::receive_with_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 472 · function

```
size_t boost::asio::detail::reactive_socket_service_base::receive_with_flags(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,boost::system::error_code & ec)
```

AST · строки 472–482

```
477 Объявляет — buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs(buffers);
480 Возвращает socket_ops::sync_recvmsg(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), in_flags, out_flags, ec)
```

<a id="sym-1615160"></a>

## boost::asio::detail::reactive_socket_service_base::receive_with_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 485 · function

```
size_t boost::asio::detail::reactive_socket_service_base::receive_with_flags(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,socket_base::message_flags & out_flags,boost::system::error_code & ec)
```

AST · строки 485–497

```
490 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
494 Записывает в out_flags значение 0
496 Возвращает 0
```

<a id="sym-1615161"></a>

## boost::asio::detail::reactive_socket_service_base::async_receive_with_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 503 · function

```
void boost::asio::detail::reactive_socket_service_base::async_receive_with_flags(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 503–540

```
508 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
511 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
515 Операция — typedef reactive_socket_recvmsg_op< MutableBufferSequence, Handler, IoExecutor> op;
517 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
519 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, buffers, in_flags, out_flags, handler, io_ex)
523 Если (slot.is_connected())
525   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::read_op)
530 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive_with_flags"))
533 Вызывает start_op(impl, (in_flags & socket_base::message_out_of_band) ? reactor::except_op : reactor::read_op, p.p, is_continuation, (in_flags & socket_base::message_out_of_band) == 0, false, true, &io_ex, 0)
539 Записывает в p.v значение p.p = 0
```

<a id="sym-1615162"></a>

## boost::asio::detail::reactive_socket_service_base::async_receive_with_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 544 · function

```
void boost::asio::detail::reactive_socket_service_base::async_receive_with_flags(base_implementation_type & impl,const null_buffers &,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 544–581

```
549 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
552 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
556 Операция — typedef reactive_null_buffers_op<Handler, IoExecutor> op;
557 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
559 Записывает в p.p значение new (p.v) op(success_ec_, handler, io_ex)
562 Если (slot.is_connected())
564   Записывает в p.p->cancellation_key_ значение &slot.template emplace<reactor_op_cancellation>( &reactor_, &impl.reactor_data_, impl.socket_, reactor::read_op)
569 Вызывает BOOST_ASIO_HANDLER_CREATION((reactor_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive_with_flags(null_buffers)"))
574 Записывает в out_flags значение 0
576 Вызывает start_op(impl, (in_flags & socket_base::message_out_of_band) ? reactor::except_op : reactor::read_op, p.p, is_continuation, false, false, false, &io_ex, 0)
580 Записывает в p.v значение p.p = 0
```

<a id="sym-1615163"></a>

## boost::asio::detail::reactive_socket_service_base::do_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 585 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::reactive_socket_service_base::do_open(base_implementation_type & impl,int af,int type,int protocol,boost::system::error_code & ec)
```

Комментарий исходника

```
Open a new socket implementation.
```

<a id="sym-1615164"></a>

## boost::asio::detail::reactive_socket_service_base::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 590 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::reactive_socket_service_base::do_assign(base_implementation_type & impl,int type,const native_handle_type & native_socket,boost::system::error_code & ec)
```

Комментарий исходника

```
Assign a native socket to a socket implementation.
```

<a id="sym-1615165"></a>

## boost::asio::detail::reactive_socket_service_base::do_start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 595 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::reactive_socket_service_base::do_start_op(base_implementation_type & impl,int op_type,reactor_op * op,bool is_continuation,bool allow_speculative,bool noop,bool needs_non_blocking,void (* on_immediate)(operation * op,bool,const void *),const void * immediate_arg)
```

Комментарий исходника

```
Start the asynchronous read or write operation.
```

<a id="sym-1615166"></a>

## boost::asio::detail::reactive_socket_service_base::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 604 · function

```
void boost::asio::detail::reactive_socket_service_base::start_op(base_implementation_type & impl,int op_type,Op * op,bool is_continuation,bool allow_speculative,bool noop,bool needs_non_blocking,const void * io_ex,...)
```

Возвращает результат do_start_op с аргументами impl, op_type, op, is_continuation, allow_speculative, noop, needs_non_blocking, &Op::do_immediate, io_ex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–610

```
608 Возвращает do_start_op(impl, op_type, op, is_continuation, allow_speculative, noop, needs_non_blocking, &Op::do_immediate, io_ex)
```

<a id="sym-1615167"></a>

## boost::asio::detail::reactive_socket_service_base::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 615 · function

```
void boost::asio::detail::reactive_socket_service_base::start_op(base_implementation_type & impl,int op_type,Op * op,bool is_continuation,bool allow_speculative,bool noop,bool needs_non_blocking,const void *,enable_if_t<is_same<typename associated_immediate_executor<typename Op::handler_type,typename Op::io_executor_type>::asio_associated_immediate_executor_is_unspecialised,void>::value> *)
```

Возвращает результат do_start_op с аргументами impl, op_type, op, is_continuation, allow_speculative, noop, needs_non_blocking, &reactor::call_post_immediate_completion, &reactor_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–631

```
628 Возвращает do_start_op(impl, op_type, op, is_continuation, allow_speculative, noop, needs_non_blocking, &reactor::call_post_immediate_completion, &reactor_)
```

<a id="sym-1615168"></a>

## boost::asio::detail::reactive_socket_service_base::do_start_accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 634 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::reactive_socket_service_base::do_start_accept_op(base_implementation_type & impl,reactor_op * op,bool is_continuation,bool peer_is_open,void (* on_immediate)(operation * op,bool,const void *),const void * immediate_arg)
```

Комментарий исходника

```
Start the asynchronous accept operation.
```

<a id="sym-1615169"></a>

## boost::asio::detail::reactive_socket_service_base::start_accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 642 · function

```
void boost::asio::detail::reactive_socket_service_base::start_accept_op(base_implementation_type & impl,Op * op,bool is_continuation,bool peer_is_open,const void * io_ex,...)
```

Возвращает результат do_start_accept_op с аргументами impl, op, is_continuation, peer_is_open, &Op::do_immediate, io_ex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 642–647

```
645 Возвращает do_start_accept_op(impl, op, is_continuation, peer_is_open, &Op::do_immediate, io_ex)
```

<a id="sym-1615170"></a>

## boost::asio::detail::reactive_socket_service_base::start_accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 652 · function

```
void boost::asio::detail::reactive_socket_service_base::start_accept_op(base_implementation_type & impl,Op * op,bool is_continuation,bool peer_is_open,const void *,enable_if_t<is_same<typename associated_immediate_executor<typename Op::handler_type,typename Op::io_executor_type>::asio_associated_immediate_executor_is_unspecialised,void>::value> *)
```

Возвращает результат do_start_accept_op с аргументами impl, op, is_continuation, peer_is_open, &reactor::call_post_immediate_completion, &reactor_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 652–666

```
664 Возвращает do_start_accept_op(impl, op, is_continuation, peer_is_open, &reactor::call_post_immediate_completion, &reactor_)
```

<a id="sym-1615171"></a>

## boost::asio::detail::reactive_socket_service_base::do_start_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 669 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::reactive_socket_service_base::do_start_connect_op(base_implementation_type & impl,reactor_op * op,bool is_continuation,const void * addr,size_t addrlen,void (* on_immediate)(operation * op,bool,const void *),const void * immediate_arg)
```

Комментарий исходника

```
Start the asynchronous connect operation.
```

<a id="sym-1615172"></a>

## boost::asio::detail::reactive_socket_service_base::start_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 677 · function

```
void boost::asio::detail::reactive_socket_service_base::start_connect_op(base_implementation_type & impl,Op * op,bool is_continuation,const void * addr,size_t addrlen,const void * io_ex,...)
```

Возвращает результат do_start_connect_op с аргументами impl, op, is_continuation, addr, addrlen, &Op::do_immediate, io_ex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 677–683

```
681 Возвращает do_start_connect_op(impl, op, is_continuation, addr, addrlen, &Op::do_immediate, io_ex)
```

<a id="sym-1615173"></a>

## boost::asio::detail::reactive_socket_service_base::start_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 688 · function

```
void boost::asio::detail::reactive_socket_service_base::start_connect_op(base_implementation_type & impl,Op * op,bool is_continuation,const void * addr,size_t addrlen,const void *,enable_if_t<is_same<typename associated_immediate_executor<typename Op::handler_type,typename Op::io_executor_type>::asio_associated_immediate_executor_is_unspecialised,void>::value> *)
```

Возвращает результат do_start_connect_op с аргументами impl, op, is_continuation, addr, addrlen, &reactor::call_post_immediate_completion, &reactor_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–702

```
700 Возвращает do_start_connect_op(impl, op, is_continuation, addr, addrlen, &reactor::call_post_immediate_completion, &reactor_)
```

<a id="sym-1615174"></a>

## boost::asio::detail::reactive_socket_service_base::reactor_op_cancellation::reactor_op_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 708 · function

```
boost::asio::detail::reactive_socket_service_base::reactor_op_cancellation::reactor_op_cancellation(reactor * r,reactor::per_descriptor_data * p,socket_type d,int o)
```

AST · строки 708–715

```
710 Инициализирует — : reactor_(r), reactor_data_(p), descriptor_(d), op_type_(o)
714 Пустое тело функции.
```

<a id="sym-1615175"></a>

## boost::asio::detail::reactive_socket_service_base::reactor_op_cancellation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_socket_service_base.hpp, строка 717 · function

```
void boost::asio::detail::reactive_socket_service_base::reactor_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 717–727

```
719 Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
724   Вызывает reactor_->cancel_ops_by_key(descriptor_, *reactor_data_, op_type_, this)
```

<a id="sym-1615176"></a>

## boost::asio::detail::reactive_wait_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_wait_op.hpp, строка 39 · prototype

```
boost::asio::detail::reactive_wait_op::BOOST_ASIO_DEFINE_HANDLER_PTR(reactive_wait_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615177"></a>

## boost::asio::detail::reactive_wait_op::reactive_wait_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_wait_op.hpp, строка 41 · function

```
boost::asio::detail::reactive_wait_op::reactive_wait_op(const boost::system::error_code & success_ec,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 41–48

```
43 Инициализирует — : reactor_op(success_ec, &reactive_wait_op::do_perform, &reactive_wait_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
47 Пустое тело функции.
```

<a id="sym-1615178"></a>

## boost::asio::detail::reactive_wait_op::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_wait_op.hpp, строка 50 · function

```
status boost::asio::detail::reactive_wait_op::do_perform(reactor_op *)
```

AST · строки 50–53

```
52 Возвращает done
```

<a id="sym-1615179"></a>

## boost::asio::detail::reactive_wait_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_wait_op.hpp, строка 55 · function

```
void boost::asio::detail::reactive_wait_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 55–90

```
60 Вызывает BOOST_ASIO_ASSUME(base != 0)
61 Объявляет — reactive_wait_op* o(static_cast<reactive_wait_op*>(base));
62 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
64 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
67 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
77 Объявляет — detail::binder1<Handler, boost::system::error_code> handler(o->handler_, o->ec_);
79 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
80 Вызывает p.reset()
83 Если (owner)
85   Объявляет — fenced_block b(fenced_block::half);
86   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
87   Вызывает w.complete(handler, handler.handler_)
88   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615180"></a>

## boost::asio::detail::reactive_wait_op::do_immediate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactive_wait_op.hpp, строка 92 · function

```
void boost::asio::detail::reactive_wait_op::do_immediate(operation * base,bool,const void * io_ex)
```

AST · строки 92–120

```
95 Вызывает BOOST_ASIO_ASSUME(base != 0)
96 Объявляет — reactive_wait_op* o(static_cast<reactive_wait_op*>(base));
97 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
99 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
102 Объявляет — immediate_handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
112 Объявляет — detail::binder1<Handler, boost::system::error_code> handler(o->handler_, o->ec_);
114 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
115 Вызывает p.reset()
117 Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
118 Вызывает w.complete(handler, handler.handler_, io_ex)
119 Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615181"></a>

## boost::asio::detail::reactor_op::perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op.hpp, строка 45 · function

```
status boost::asio::detail::reactor_op::perform()
```

Возвращает результат perform_func_ с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает perform_func_(this)
```

<a id="sym-1615182"></a>

## boost::asio::detail::reactor_op::reactor_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op.hpp, строка 53 · function

```
boost::asio::detail::reactor_op::reactor_op(const boost::system::error_code & success_ec,perform_func_type perform_func,func_type complete_func)
```

AST · строки 53–61

```
55 Инициализирует — : operation(complete_func), ec_(success_ec), cancellation_key_(0), bytes_transferred_(0), perform_func_(perform_func)
60 Пустое тело функции.
```

<a id="sym-1615183"></a>

## boost::asio::detail::reactor_op_queue::mapped_type::mapped_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op_queue.hpp, строка 40 · function

```
boost::asio::detail::reactor_op_queue::mapped_type::mapped_type()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1615184"></a>

## boost::asio::detail::reactor_op_queue::mapped_type::mapped_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op_queue.hpp, строка 41 · function

```
boost::asio::detail::reactor_op_queue::mapped_type::mapped_type(const mapped_type &)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1615185"></a>

## boost::asio::detail::reactor_op_queue::mapped_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op_queue.hpp, строка 42 · function

```
void boost::asio::detail::reactor_op_queue::mapped_type::operator =(const mapped_type &)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-1615186"></a>

## boost::asio::detail::reactor_op_queue::reactor_op_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op_queue.hpp, строка 49 · function

```
boost::asio::detail::reactor_op_queue::reactor_op_queue()
```

AST · строки 49–52

```
50 Инициализирует — : operations_()
51 Пустое тело функции.
```

<a id="sym-1615187"></a>

## boost::asio::detail::reactor_op_queue::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op_queue.hpp, строка 55 · function

```
iterator boost::asio::detail::reactor_op_queue::begin()
```

Возвращает результат operations_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает operations_.begin()
```

<a id="sym-1615188"></a>

## boost::asio::detail::reactor_op_queue::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op_queue.hpp, строка 56 · function

```
iterator boost::asio::detail::reactor_op_queue::end()
```

Возвращает результат operations_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает operations_.end()
```

<a id="sym-1615189"></a>

## boost::asio::detail::reactor_op_queue::enqueue_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op_queue.hpp, строка 61 · function

```
bool boost::asio::detail::reactor_op_queue::enqueue_operation(Descriptor descriptor,reactor_op * op)
```

AST · строки 61–67

```
63 Объявляет — std::pair<iterator, bool> entry = operations_.insert(value_type(descriptor, mapped_type()));
65 Вызывает entry.first->second.push(op)
66 Возвращает entry.second
```

<a id="sym-1615190"></a>

## boost::asio::detail::reactor_op_queue::cancel_operations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op_queue.hpp, строка 74 · function

```
bool boost::asio::detail::reactor_op_queue::cancel_operations(iterator i,op_queue<operation> & ops,const boost::system::error_code & ec=boost::asio::error::operation_aborted)
```

AST · строки 74–91

```
78 Если (i != operations_.end())
80   Цикл с условием — while (reactor_op* op = i->second.front())
82     Записывает в op->ec_ значение ec
83     Вызывает i->second.pop()
84     Вызывает ops.push(op)
86   Вызывает operations_.erase(i)
87   Возвращает true
90 Возвращает false
```

<a id="sym-1615191"></a>

## boost::asio::detail::reactor_op_queue::cancel_operations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op_queue.hpp, строка 97 · function

```
bool boost::asio::detail::reactor_op_queue::cancel_operations(Descriptor descriptor,op_queue<operation> & ops,const boost::system::error_code & ec=boost::asio::error::operation_aborted)
```

AST · строки 97–102

```
101 Возвращает this->cancel_operations(operations_.find(descriptor), ops, ec)
```

<a id="sym-1615192"></a>

## boost::asio::detail::reactor_op_queue::cancel_operations_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op_queue.hpp, строка 109 · function

```
bool boost::asio::detail::reactor_op_queue::cancel_operations_by_key(iterator i,op_queue<operation> & ops,void * cancellation_key,const boost::system::error_code & ec=boost::asio::error::operation_aborted)
```

AST · строки 109–134

```
113 Объявляет — bool result = false;
114 Если (i != operations_.end())
116   Объявляет — op_queue<reactor_op> other_ops;
117   Цикл с условием — while (reactor_op* op = i->second.front())
119     Вызывает i->second.pop()
120     Если (op->cancellation_key_ == cancellation_key)
122       Записывает в op->ec_ значение ec
123       Вызывает ops.push(op)
124       Записывает в result значение true
126     Иначе
127       Вызывает other_ops.push(op)
129   Вызывает i->second.push(other_ops)
130   Если (i->second.empty())
131     Вызывает operations_.erase(i)
133 Возвращает result
```

<a id="sym-1615193"></a>

## boost::asio::detail::reactor_op_queue::cancel_operations_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op_queue.hpp, строка 140 · function

```
bool boost::asio::detail::reactor_op_queue::cancel_operations_by_key(Descriptor descriptor,op_queue<operation> & ops,void * cancellation_key,const boost::system::error_code & ec=boost::asio::error::operation_aborted)
```

AST · строки 140–146

```
144 Возвращает this->cancel_operations_by_key( operations_.find(descriptor), ops, cancellation_key, ec)
```

<a id="sym-1615194"></a>

## boost::asio::detail::reactor_op_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op_queue.hpp, строка 149 · function

```
bool boost::asio::detail::reactor_op_queue::empty() const
```

Возвращает результат operations_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает operations_.empty()
```

<a id="sym-1615195"></a>

## boost::asio::detail::reactor_op_queue::has_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op_queue.hpp, строка 155 · function

```
bool boost::asio::detail::reactor_op_queue::has_operation(Descriptor descriptor) const
```

AST · строки 155–158

```
157 Возвращает operations_.find(descriptor) != operations_.end()
```

<a id="sym-1615196"></a>

## boost::asio::detail::reactor_op_queue::perform_operations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op_queue.hpp, строка 163 · function

```
bool boost::asio::detail::reactor_op_queue::perform_operations(iterator i,op_queue<operation> & ops)
```

AST · строки 163–182

```
165 Если (i != operations_.end())
167   Цикл с условием — while (reactor_op* op = i->second.front())
169     Если (op->perform())
171       Вызывает i->second.pop()
172       Вызывает ops.push(op)
174     Иначе
176       Возвращает true
179   Вызывает operations_.erase(i)
181 Возвращает false
```

<a id="sym-1615197"></a>

## boost::asio::detail::reactor_op_queue::perform_operations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op_queue.hpp, строка 186 · function

```
bool boost::asio::detail::reactor_op_queue::perform_operations(Descriptor descriptor,op_queue<operation> & ops)
```

AST · строки 186–189

```
188 Возвращает this->perform_operations(operations_.find(descriptor), ops)
```

<a id="sym-1615198"></a>

## boost::asio::detail::reactor_op_queue::get_all_operations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/reactor_op_queue.hpp, строка 192 · function

```
void boost::asio::detail::reactor_op_queue::get_all_operations(op_queue<operation> & ops)
```

AST · строки 192–201

```
194 Объявляет — iterator i = operations_.begin();
195 Цикл с условием — while (i != operations_.end())
197   Объявляет — iterator op_iter = i++;
198   Вызывает ops.push(op_iter->second)
199   Вызывает operations_.erase(op_iter)
```

<a id="sym-1615199"></a>

## boost::asio::detail::recycling_allocator::recycling_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/recycling_allocator.hpp, строка 41 · function

```
boost::asio::detail::recycling_allocator::recycling_allocator()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1615200"></a>

## boost::asio::detail::recycling_allocator::recycling_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/recycling_allocator.hpp, строка 46 · function

```
boost::asio::detail::recycling_allocator::recycling_allocator(const recycling_allocator<U,Purpose> &)
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-1615201"></a>

## boost::asio::detail::recycling_allocator::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/recycling_allocator.hpp, строка 50 · function

```
T * boost::asio::detail::recycling_allocator::allocate(std::size_t n)
```

AST · строки 50–60

```
52 Ветка препроцессора — #if !defined(BOOST_ASIO_DISABLE_SMALL_BLOCK_RECYCLING)
53   Объявляет — void* p = thread_info_base::allocate(Purpose(), thread_context::top_of_thread_call_stack(), sizeof(T) * n, alignof(T));
56   Ветка препроцессора — #else // !defined(BOOST_ASIO_DISABLE_SMALL_BLOCK_RECYCLING)
57     Объявляет — void* p = boost::asio::aligned_new(alignof(T), sizeof(T) * n);
59 Возвращает static_cast<T*>(p)
```

<a id="sym-1615202"></a>

## boost::asio::detail::recycling_allocator::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/recycling_allocator.hpp, строка 62 · function

```
void boost::asio::detail::recycling_allocator::deallocate(T * p,std::size_t n)
```

AST · строки 62–71

```
64 Ветка препроцессора — #if !defined(BOOST_ASIO_DISABLE_SMALL_BLOCK_RECYCLING)
65   Вызывает thread_info_base::deallocate(Purpose(), thread_context::top_of_thread_call_stack(), p, sizeof(T) * n)
67   Ветка препроцессора — #else // !defined(BOOST_ASIO_DISABLE_SMALL_BLOCK_RECYCLING)
68     Операция — (void)n
69     Вызывает boost::asio::aligned_delete(p)
```

<a id="sym-1615203"></a>

## boost::asio::detail::recycling_allocator::recycling_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/recycling_allocator.hpp, строка 86 · function

```
boost::asio::detail::recycling_allocator::recycling_allocator()
```

AST · строки 86–88

```
87 Пустое тело функции.
```

<a id="sym-1615204"></a>

## boost::asio::detail::recycling_allocator::recycling_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/recycling_allocator.hpp, строка 91 · function

```
boost::asio::detail::recycling_allocator::recycling_allocator(const recycling_allocator<U,Purpose> &)
```

AST · строки 91–93

```
92 Пустое тело функции.
```

<a id="sym-1615205"></a>

## boost::asio::detail::get_recycling_allocator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/recycling_allocator.hpp, строка 100 · function

```
type boost::asio::detail::get_recycling_allocator::get(const Allocator & a)
```

AST · строки 100–100

```
100 Возвращает a
```

<a id="sym-1615206"></a>

## boost::asio::detail::get_recycling_allocator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/recycling_allocator.hpp, строка 107 · function

```
type boost::asio::detail::get_recycling_allocator::get(const std::allocator<T> &)
```

Возвращает результат type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает type()
```

<a id="sym-1615207"></a>

## boost::asio::detail::resolve_endpoint_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolve_endpoint_op.hpp, строка 45 · prototype

```
boost::asio::detail::resolve_endpoint_op::BOOST_ASIO_DEFINE_HANDLER_PTR(resolve_endpoint_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615208"></a>

## boost::asio::detail::resolve_endpoint_op::resolve_endpoint_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolve_endpoint_op.hpp, строка 56 · function

```
boost::asio::detail::resolve_endpoint_op::resolve_endpoint_op(socket_ops::weak_cancel_token_type cancel_token,const endpoint_type & endpoint,scheduler_impl & sched,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 56–66

```
59 Инициализирует — : resolve_op(&resolve_endpoint_op::do_complete), cancel_token_(cancel_token), endpoint_(endpoint), scheduler_(sched), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
65 Пустое тело функции.
```

<a id="sym-1615209"></a>

## boost::asio::detail::resolve_endpoint_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolve_endpoint_op.hpp, строка 68 · function

```
void boost::asio::detail::resolve_endpoint_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 68–125

```
73 Вызывает BOOST_ASIO_ASSUME(base != 0)
74 Объявляет — resolve_endpoint_op* o(static_cast<resolve_endpoint_op*>(base));
75 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
77 Если (owner && owner != &o->scheduler_)
83   Объявляет — char host_name[NI_MAXHOST] = "";
84   Объявляет — char service_name[NI_MAXSERV] = "";
85   Вызывает socket_ops::background_getnameinfo(o->cancel_token_, o->endpoint_.data(), o->endpoint_.size(), host_name, NI_MAXHOST, service_name, NI_MAXSERV, o->endpoint_.protocol().type(), o->ec_)
88   Записывает в o->results_ значение results_type::create(o->endpoint_, host_name, service_name)
91   Вызывает o->scheduler_.post_deferred_completion(o)
92   Записывает в p.v значение p.p = 0
94 Иначе
99   Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
102   Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
112   Объявляет — detail::binder2<Handler, boost::system::error_code, results_type> handler(o->handler_, o->ec_, o->results_);
114   Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
115   Вызывает p.reset()
117   Если (owner)
119     Объявляет — fenced_block b(fenced_block::half);
120     Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, "..."))
121     Вызывает w.complete(handler, handler.handler_)
122     Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615210"></a>

## boost::asio::detail::resolve_op::resolve_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolve_op.hpp, строка 35 · function

```
boost::asio::detail::resolve_op::resolve_op(func_type complete_func)
```

AST · строки 35–38

```
36 Инициализирует — : operation(complete_func)
37 Пустое тело функции.
```

<a id="sym-1615211"></a>

## boost::asio::detail::resolve_query_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolve_query_op.hpp, строка 46 · prototype

```
boost::asio::detail::resolve_query_op::BOOST_ASIO_DEFINE_HANDLER_PTR(resolve_query_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615212"></a>

## boost::asio::detail::resolve_query_op::resolve_query_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolve_query_op.hpp, строка 57 · function

```
boost::asio::detail::resolve_query_op::resolve_query_op(socket_ops::weak_cancel_token_type cancel_token,const query_type & qry,scheduler_impl & sched,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 57–68

```
60 Инициализирует — : resolve_op(&resolve_query_op::do_complete), cancel_token_(cancel_token), query_(qry), scheduler_(sched), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex), addrinfo_(0)
67 Пустое тело функции.
```

<a id="sym-1615213"></a>

## boost::asio::detail::resolve_query_op::~resolve_query_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolve_query_op.hpp, строка 70 · function

```
boost::asio::detail::resolve_query_op::~resolve_query_op()
```

AST · строки 70–74

```
72 Если (addrinfo_)
73   Вызывает socket_ops::freeaddrinfo(addrinfo_)
```

<a id="sym-1615214"></a>

## boost::asio::detail::resolve_query_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolve_query_op.hpp, строка 76 · function

```
void boost::asio::detail::resolve_query_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 76–135

```
81 Вызывает BOOST_ASIO_ASSUME(base != 0)
82 Объявляет — resolve_query_op* o(static_cast<resolve_query_op*>(base));
83 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
85 Если (owner && owner != &o->scheduler_)
91   Вызывает socket_ops::background_getaddrinfo(o->cancel_token_, o->query_.host_name().c_str(), o->query_.service_name().c_str(), o->query_.hints(), &o->addrinfo_, o->ec_)
96   Вызывает o->scheduler_.post_deferred_completion(o)
97   Записывает в p.v значение p.p = 0
99 Иначе
104   Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
107   Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
117   Объявляет — detail::binder2<Handler, boost::system::error_code, results_type> handler(o->handler_, o->ec_, results_type());
119   Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
120   Если (o->addrinfo_)
122     Записывает в handler.arg2_ значение results_type::create(o->addrinfo_, o->query_.host_name(), o->query_.service_name())
125   Вызывает p.reset()
127   Если (owner)
129     Объявляет — fenced_block b(fenced_block::half);
130     Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, "..."))
131     Вызывает w.complete(handler, handler.handler_)
132     Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615215"></a>

## boost::asio::detail::resolver_service::resolver_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service.hpp, строка 55 · function

```
boost::asio::detail::resolver_service::resolver_service(execution_context & context)
```

AST · строки 55–59

```
56 Инициализирует — : execution_context_service_base<resolver_service<Protocol>>(context), resolver_service_base(context)
58 Пустое тело функции.
```

<a id="sym-1615216"></a>

## boost::asio::detail::resolver_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service.hpp, строка 62 · function

```
void boost::asio::detail::resolver_service::shutdown()
```

Передаёт управление this->base_shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает this->base_shutdown()
```

<a id="sym-1615217"></a>

## boost::asio::detail::resolver_service::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service.hpp, строка 68 · function

```
void boost::asio::detail::resolver_service::notify_fork(execution_context::fork_event fork_ev)
```

Передаёт управление this->base_notify_fork с аргументами fork_ev. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает this->base_notify_fork(fork_ev)
```

<a id="sym-1615218"></a>

## boost::asio::detail::resolver_service::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service.hpp, строка 74 · function

```
results_type boost::asio::detail::resolver_service::resolve(implementation_type &,const query_type & qry,boost::system::error_code & ec)
```

AST · строки 74–86

```
77 Объявляет — boost::asio::detail::addrinfo_type* address_info = 0;
79 Вызывает socket_ops::getaddrinfo(qry.host_name().c_str(), qry.service_name().c_str(), qry.hints(), &address_info, ec)
81 Объявляет — auto_addrinfo auto_address_info(address_info);
83 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
84 Возвращает ec ? results_type() : results_type::create( address_info, qry.host_name(), qry.service_name())
```

<a id="sym-1615219"></a>

## boost::asio::detail::resolver_service::async_resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service.hpp, строка 90 · function

```
void boost::asio::detail::resolver_service::async_resolve(implementation_type & impl,const query_type & qry,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 90–104

```
94 Операция — typedef resolve_query_op<Protocol, Handler, IoExecutor> op;
95 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
97 Записывает в p.p значение new (p.v) op(impl, qry, scheduler_, handler, io_ex)
99 Вызывает BOOST_ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "resolver", &impl, 0, "async_resolve"))
102 Вызывает start_resolve_op(p.p)
103 Записывает в p.v значение p.p = 0
```

<a id="sym-1615220"></a>

## boost::asio::detail::resolver_service::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service.hpp, строка 107 · function

```
results_type boost::asio::detail::resolver_service::resolve(implementation_type &,const endpoint_type & endpoint,boost::system::error_code & ec)
```

AST · строки 107–119

```
110 Объявляет — char host_name[NI_MAXHOST];
111 Объявляет — char service_name[NI_MAXSERV];
112 Вызывает socket_ops::sync_getnameinfo(endpoint.data(), endpoint.size(), host_name, NI_MAXHOST, service_name, NI_MAXSERV, endpoint.protocol().type(), ec)
116 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
117 Возвращает ec ? results_type() : results_type::create( endpoint, host_name, service_name)
```

<a id="sym-1615221"></a>

## boost::asio::detail::resolver_service::async_resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service.hpp, строка 123 · function

```
void boost::asio::detail::resolver_service::async_resolve(implementation_type & impl,const endpoint_type & endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 123–137

```
127 Операция — typedef resolve_endpoint_op<Protocol, Handler, IoExecutor> op;
128 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
130 Записывает в p.p значение new (p.v) op(impl, endpoint, scheduler_, handler, io_ex)
132 Вызывает BOOST_ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "resolver", &impl, 0, "async_resolve"))
135 Вызывает start_resolve_op(p.p)
136 Записывает в p.v значение p.p = 0
```

<a id="sym-1615222"></a>

## boost::asio::detail::resolver_service_base::resolver_service_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service_base.hpp, строка 49 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::resolver_service_base::resolver_service_base(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615223"></a>

## boost::asio::detail::resolver_service_base::~resolver_service_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service_base.hpp, строка 52 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::resolver_service_base::~resolver_service_base()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1615224"></a>

## boost::asio::detail::resolver_service_base::base_shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service_base.hpp, строка 55 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::resolver_service_base::base_shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1615225"></a>

## boost::asio::detail::resolver_service_base::base_notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service_base.hpp, строка 58 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::resolver_service_base::base_notify_fork(execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Perform any fork-related housekeeping.
```

<a id="sym-1615226"></a>

## boost::asio::detail::resolver_service_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service_base.hpp, строка 62 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::resolver_service_base::construct(implementation_type & impl)
```

Комментарий исходника

```
Construct a new resolver implementation.
```

<a id="sym-1615227"></a>

## boost::asio::detail::resolver_service_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service_base.hpp, строка 65 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::resolver_service_base::destroy(implementation_type &)
```

Комментарий исходника

```
Destroy a resolver implementation.
```

<a id="sym-1615228"></a>

## boost::asio::detail::resolver_service_base::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service_base.hpp, строка 68 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::resolver_service_base::move_construct(implementation_type & impl,implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new resolver implementation.
```

<a id="sym-1615229"></a>

## boost::asio::detail::resolver_service_base::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service_base.hpp, строка 72 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::resolver_service_base::move_assign(implementation_type & impl,resolver_service_base & other_service,implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another resolver implementation.
```

<a id="sym-1615230"></a>

## boost::asio::detail::resolver_service_base::converting_move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service_base.hpp, строка 77 · function

```
void boost::asio::detail::resolver_service_base::converting_move_construct(implementation_type & impl,resolver_service_base &,implementation_type & other_impl)
```

Передаёт управление move_construct с аргументами impl, other_impl. Сам вызов записан как отдельная инструкция.

AST · строки 77–81

```
80 Вызывает move_construct(impl, other_impl)
```

<a id="sym-1615231"></a>

## boost::asio::detail::resolver_service_base::converting_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service_base.hpp, строка 84 · function

```
void boost::asio::detail::resolver_service_base::converting_move_assign(implementation_type & impl,resolver_service_base & other_service,implementation_type & other_impl)
```

Передаёт управление move_assign с аргументами impl, other_service, other_impl. Сам вызов записан как отдельная инструкция.

AST · строки 84–89

```
88 Вызывает move_assign(impl, other_service, other_impl)
```

<a id="sym-1615232"></a>

## boost::asio::detail::resolver_service_base::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service_base.hpp, строка 92 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::resolver_service_base::cancel(implementation_type & impl)
```

Комментарий исходника

```
Cancel pending asynchronous operations.
```

<a id="sym-1615233"></a>

## boost::asio::detail::resolver_service_base::start_resolve_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service_base.hpp, строка 96 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::resolver_service_base::start_resolve_op(resolve_op * op)
```

Комментарий исходника

```
Helper function to start an asynchronous resolve operation.
```

<a id="sym-1615234"></a>

## boost::asio::detail::resolver_service_base::auto_addrinfo::auto_addrinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service_base.hpp, строка 104 · function

```
boost::asio::detail::resolver_service_base::auto_addrinfo::auto_addrinfo(boost::asio::detail::addrinfo_type * ai)
```

AST · строки 104–107

```
105 Инициализирует — : ai_(ai)
106 Пустое тело функции.
```

<a id="sym-1615235"></a>

## boost::asio::detail::resolver_service_base::auto_addrinfo::~auto_addrinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service_base.hpp, строка 109 · function

```
boost::asio::detail::resolver_service_base::auto_addrinfo::~auto_addrinfo()
```

AST · строки 109–113

```
111 Если (ai_)
112   Вызывает socket_ops::freeaddrinfo(ai_)
```

<a id="sym-1615236"></a>

## boost::asio::detail::resolver_service_base::auto_addrinfo::operator boost::asio::detail::addrinfo_type*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service_base.hpp, строка 115 · function

```
boost::asio::detail::resolver_service_base::auto_addrinfo::operator boost::asio::detail::addrinfo_type*()
```

Границы Ctags · строки 115–118

```
117 Возвращает ai_
```

<a id="sym-1615237"></a>

## boost::asio::detail::resolver_service_base::start_work_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/resolver_service_base.hpp, строка 129 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::resolver_service_base::start_work_thread()
```

Комментарий исходника

```
Start the work scheduler if it's not already running.
```

<a id="sym-1615238"></a>

## boost::asio::detail::scheduler::scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 51 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::scheduler::scheduler(boost::asio::execution_context & ctx,bool own_thread=true,get_task_func_type get_task=& scheduler::get_default_task)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615239"></a>

## boost::asio::detail::scheduler::~scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 56 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::scheduler::~scheduler()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1615240"></a>

## boost::asio::detail::scheduler::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 59 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::scheduler::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1615241"></a>

## boost::asio::detail::scheduler::init_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 62 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::scheduler::init_task()
```

Комментарий исходника

```
Initialise the task, if required.
```

<a id="sym-1615242"></a>

## boost::asio::detail::scheduler::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 65 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::scheduler::run(boost::system::error_code & ec)
```

Комментарий исходника

```
Run the event loop until interrupted or no more work.
```

<a id="sym-1615243"></a>

## boost::asio::detail::scheduler::run_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 68 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::scheduler::run_one(boost::system::error_code & ec)
```

Комментарий исходника

```
Run until interrupted or one operation is performed.
```

<a id="sym-1615244"></a>

## boost::asio::detail::scheduler::wait_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 71 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::scheduler::wait_one(long usec,boost::system::error_code & ec)
```

Комментарий исходника

```
Run until timeout, interrupted, or one operation is performed.
```

<a id="sym-1615245"></a>

## boost::asio::detail::scheduler::poll

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 75 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::scheduler::poll(boost::system::error_code & ec)
```

Комментарий исходника

```
Poll for operations without blocking.
```

<a id="sym-1615246"></a>

## boost::asio::detail::scheduler::poll_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 78 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::scheduler::poll_one(boost::system::error_code & ec)
```

Комментарий исходника

```
Poll for one operation without blocking.
```

<a id="sym-1615247"></a>

## boost::asio::detail::scheduler::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 81 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::scheduler::stop()
```

Комментарий исходника

```
Interrupt the event processing loop.
```

<a id="sym-1615248"></a>

## boost::asio::detail::scheduler::stopped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 84 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::scheduler::stopped() const
```

Комментарий исходника

```
Determine whether the scheduler is stopped.
```

<a id="sym-1615249"></a>

## boost::asio::detail::scheduler::restart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 87 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::scheduler::restart()
```

Комментарий исходника

```
Restart in preparation for a subsequent run invocation.
```

<a id="sym-1615250"></a>

## boost::asio::detail::scheduler::work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 90 · function

```
void boost::asio::detail::scheduler::work_started()
```

AST · строки 90–93

```
92 Операция — ++outstanding_work_
```

<a id="sym-1615251"></a>

## boost::asio::detail::scheduler::compensating_work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 97 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::scheduler::compensating_work_started()
```

Комментарий исходника

```
Used to compensate for a forthcoming work_finished call. Must be called
from within a scheduler-owned thread.
```

<a id="sym-1615252"></a>

## boost::asio::detail::scheduler::work_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 100 · function

```
void boost::asio::detail::scheduler::work_finished()
```

AST · строки 100–104

```
102 Если (--outstanding_work_ == 0)
103   Вызывает stop()
```

<a id="sym-1615253"></a>

## boost::asio::detail::scheduler::can_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 107 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::scheduler::can_dispatch()
```

Комментарий исходника

```
Return whether a handler can be dispatched immediately.
```

<a id="sym-1615254"></a>

## boost::asio::detail::scheduler::capture_current_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 110 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::scheduler::capture_current_exception()
```

Комментарий исходника

```
Capture the current exception so it can be rethrown from a run function.
```

<a id="sym-1615255"></a>

## boost::asio::detail::scheduler::post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 114 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::scheduler::post_immediate_completion(operation * op,bool is_continuation)
```

Комментарий исходника

```
Request invocation of the given operation and return immediately. Assumes
that work_started() has not yet been called for the operation.
```

<a id="sym-1615256"></a>

## boost::asio::detail::scheduler::post_immediate_completions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 119 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::scheduler::post_immediate_completions(std::size_t n,op_queue<operation> & ops,bool is_continuation)
```

Комментарий исходника

```
Request invocation of the given operations and return immediately. Assumes
that work_started() has not yet been called for the operations.
```

<a id="sym-1615257"></a>

## boost::asio::detail::scheduler::post_deferred_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 124 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::scheduler::post_deferred_completion(operation * op)
```

Комментарий исходника

```
Request invocation of the given operation and return immediately. Assumes
that work_started() was previously called for the operation.
```

<a id="sym-1615258"></a>

## boost::asio::detail::scheduler::post_deferred_completions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 128 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::scheduler::post_deferred_completions(op_queue<operation> & ops)
```

Комментарий исходника

```
Request invocation of the given operations and return immediately. Assumes
that work_started() was previously called for each operation.
```

<a id="sym-1615259"></a>

## boost::asio::detail::scheduler::do_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 132 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::scheduler::do_dispatch(operation * op)
```

Комментарий исходника

```
Enqueue the given operation following a failed attempt to dispatch the
operation for immediate invocation.
```

<a id="sym-1615260"></a>

## boost::asio::detail::scheduler::abandon_operations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 136 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::scheduler::abandon_operations(op_queue<operation> & ops)
```

Комментарий исходника

```
Process unfinished operations as part of a shutdownoperation. Assumes that
work_started() was previously called for the operations.
```

<a id="sym-1615261"></a>

## boost::asio::detail::scheduler::do_run_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 149 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::scheduler::do_run_one(mutex::scoped_lock & lock,thread_info & this_thread,const boost::system::error_code & ec)
```

Комментарий исходника

```
Run at most one operation. May block.
```

<a id="sym-1615262"></a>

## boost::asio::detail::scheduler::do_wait_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 153 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::scheduler::do_wait_one(mutex::scoped_lock & lock,thread_info & this_thread,long usec,const boost::system::error_code & ec)
```

Комментарий исходника

```
Run at most one operation with a timeout. May block.
```

<a id="sym-1615263"></a>

## boost::asio::detail::scheduler::do_poll_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 157 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::scheduler::do_poll_one(mutex::scoped_lock & lock,thread_info & this_thread,const boost::system::error_code & ec)
```

Комментарий исходника

```
Poll for at most one operation.
```

<a id="sym-1615264"></a>

## boost::asio::detail::scheduler::stop_all_threads

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 161 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::scheduler::stop_all_threads(mutex::scoped_lock & lock)
```

Комментарий исходника

```
Stop the task and all idle threads.
```

<a id="sym-1615265"></a>

## boost::asio::detail::scheduler::wake_one_thread_and_unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 164 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::scheduler::wake_one_thread_and_unlock(mutex::scoped_lock & lock)
```

Комментарий исходника

```
Wake a single idle thread, or the task, and always unlock the mutex.
```

<a id="sym-1615266"></a>

## boost::asio::detail::scheduler::get_default_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 168 · prototype

```
BOOST_ASIO_DECL scheduler_task * boost::asio::detail::scheduler::get_default_task(boost::asio::execution_context & ctx)
```

Комментарий исходника

```
Get the default task.
```

<a id="sym-1615267"></a>

## boost::asio::detail::scheduler::task_operation::task_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler.hpp, строка 201 · function

```
boost::asio::detail::scheduler::task_operation::task_operation()
```

AST · строки 201–201

```
201 Инициализирует — : operation(0)
201 Пустое тело функции.
```

<a id="sym-1615268"></a>

## boost::asio::detail::BOOST_ASIO_INHERIT_TRACKED_HANDLER::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler_operation.hpp, строка 37 · function

```
void boost::asio::detail::BOOST_ASIO_INHERIT_TRACKED_HANDLER::complete(void * owner,const boost::system::error_code & ec,std::size_t bytes_transferred)
```

Передаёт управление func_ с аргументами owner, this, ec, bytes_transferred. Сам вызов записан как отдельная инструкция.

AST · строки 37–41

```
40 Вызывает func_(owner, this, ec, bytes_transferred)
```

<a id="sym-1615269"></a>

## boost::asio::detail::BOOST_ASIO_INHERIT_TRACKED_HANDLER::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler_operation.hpp, строка 43 · function

```
void boost::asio::detail::BOOST_ASIO_INHERIT_TRACKED_HANDLER::destroy()
```

AST · строки 43–46

```
45 Вызывает func_(0, this, boost::system::error_code(), 0)
```

<a id="sym-1615270"></a>

## boost::asio::detail::BOOST_ASIO_INHERIT_TRACKED_HANDLER::scheduler_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler_operation.hpp, строка 53 · function

```
boost::asio::detail::BOOST_ASIO_INHERIT_TRACKED_HANDLER::scheduler_operation(func_type func)
```

AST · строки 53–58

```
54 Инициализирует — : next_(0), func_(func), task_result_(0)
57 Пустое тело функции.
```

<a id="sym-1615271"></a>

## boost::asio::detail::BOOST_ASIO_INHERIT_TRACKED_HANDLER::~scheduler_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler_operation.hpp, строка 61 · function

```
boost::asio::detail::BOOST_ASIO_INHERIT_TRACKED_HANDLER::~scheduler_operation()
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-1615272"></a>

## boost::asio::detail::scheduler_task::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler_task.hpp, строка 33 · prototype

```
void boost::asio::detail::scheduler_task::run(long usec,op_queue<scheduler_operation> & ops)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1615273"></a>

## boost::asio::detail::scheduler_task::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler_task.hpp, строка 36 · prototype

```
void boost::asio::detail::scheduler_task::interrupt()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1615274"></a>

## boost::asio::detail::scheduler_task::~scheduler_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scheduler_task.hpp, строка 40 · function

```
boost::asio::detail::scheduler_task::~scheduler_task()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1615275"></a>

## boost::asio::detail::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scoped_lock.hpp, строка 36 · function

```
boost::asio::detail::scoped_lock::scoped_lock(Mutex & m,adopt_lock_t)
```

AST · строки 36–40

```
37 Инициализирует — : mutex_(m), locked_(true)
39 Пустое тело функции.
```

<a id="sym-1615276"></a>

## boost::asio::detail::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scoped_lock.hpp, строка 43 · function

```
boost::asio::detail::scoped_lock::scoped_lock(Mutex & m)
```

AST · строки 43–48

```
44 Инициализирует — : mutex_(m)
46 Вызывает mutex_.lock()
47 Записывает в locked_ значение true
```

<a id="sym-1615277"></a>

## boost::asio::detail::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scoped_lock.hpp, строка 51 · function

```
boost::asio::detail::scoped_lock::~scoped_lock()
```

AST · строки 51–55

```
53 Если (locked_)
54   Вызывает mutex_.unlock()
```

<a id="sym-1615278"></a>

## boost::asio::detail::scoped_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scoped_lock.hpp, строка 58 · function

```
void boost::asio::detail::scoped_lock::lock()
```

AST · строки 58–65

```
60 Если (!locked_)
62   Вызывает mutex_.lock()
63   Записывает в locked_ значение true
```

<a id="sym-1615279"></a>

## boost::asio::detail::scoped_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scoped_lock.hpp, строка 68 · function

```
void boost::asio::detail::scoped_lock::unlock()
```

AST · строки 68–75

```
70 Если (locked_)
72   Вызывает mutex_.unlock()
73   Записывает в locked_ значение false
```

<a id="sym-1615280"></a>

## boost::asio::detail::scoped_lock::locked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scoped_lock.hpp, строка 78 · function

```
bool boost::asio::detail::scoped_lock::locked() const
```

AST · строки 78–81

```
80 Возвращает locked_
```

<a id="sym-1615281"></a>

## boost::asio::detail::scoped_lock::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scoped_lock.hpp, строка 84 · function

```
Mutex & boost::asio::detail::scoped_lock::mutex()
```

Границы Ctags · строки 84–87

```
86 Возвращает mutex_
```

<a id="sym-1615282"></a>

## boost::asio::detail::scoped_ptr::scoped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scoped_ptr.hpp, строка 31 · function

```
boost::asio::detail::scoped_ptr::scoped_ptr(T * p=0)
```

AST · строки 31–34

```
32 Инициализирует — : p_(p)
33 Пустое тело функции.
```

<a id="sym-1615283"></a>

## boost::asio::detail::scoped_ptr::~scoped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scoped_ptr.hpp, строка 37 · function

```
boost::asio::detail::scoped_ptr::~scoped_ptr()
```

AST · строки 37–40

```
39 Операция — delete p_
```

<a id="sym-1615284"></a>

## boost::asio::detail::scoped_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scoped_ptr.hpp, строка 43 · function

```
T * boost::asio::detail::scoped_ptr::get()
```

AST · строки 43–46

```
45 Возвращает p_
```

<a id="sym-1615285"></a>

## boost::asio::detail::scoped_ptr::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scoped_ptr.hpp, строка 49 · function

```
T * boost::asio::detail::scoped_ptr::operator ->()
```

AST · строки 49–52

```
51 Возвращает p_
```

<a id="sym-1615286"></a>

## boost::asio::detail::scoped_ptr::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scoped_ptr.hpp, строка 55 · function

```
T & boost::asio::detail::scoped_ptr::operator *()
```

Границы Ctags · строки 55–58

```
57 Возвращает *p_
```

<a id="sym-1615287"></a>

## boost::asio::detail::scoped_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scoped_ptr.hpp, строка 61 · function

```
void boost::asio::detail::scoped_ptr::reset(T * p=0)
```

AST · строки 61–65

```
63 Операция — delete p_
64 Записывает в p_ значение p
```

<a id="sym-1615288"></a>

## boost::asio::detail::scoped_ptr::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scoped_ptr.hpp, строка 68 · function

```
T * boost::asio::detail::scoped_ptr::release()
```

AST · строки 68–73

```
70 Объявляет — T* tmp = p_;
71 Записывает в p_ значение 0
72 Возвращает tmp
```

<a id="sym-1615289"></a>

## boost::asio::detail::scoped_ptr::scoped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scoped_ptr.hpp, строка 77 · prototype

```
boost::asio::detail::scoped_ptr::scoped_ptr(const scoped_ptr &)
```

Комментарий исходника

```
Disallow copying and assignment.
```

<a id="sym-1615290"></a>

## boost::asio::detail::scoped_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/scoped_ptr.hpp, строка 78 · prototype

```
scoped_ptr & boost::asio::detail::scoped_ptr::operator =(const scoped_ptr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615291"></a>

## boost::asio::detail::select_reactor::select_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 72 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::select_reactor::select_reactor(boost::asio::execution_context & ctx)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615292"></a>

## boost::asio::detail::select_reactor::~select_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 75 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::select_reactor::~select_reactor()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1615293"></a>

## boost::asio::detail::select_reactor::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 78 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1615294"></a>

## boost::asio::detail::select_reactor::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 81 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::notify_fork(boost::asio::execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Recreate internal descriptors following a fork.
```

<a id="sym-1615295"></a>

## boost::asio::detail::select_reactor::init_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 85 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::init_task()
```

Комментарий исходника

```
Initialise the task, but only if the reactor is not in its own thread.
```

<a id="sym-1615296"></a>

## boost::asio::detail::select_reactor::register_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 89 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::select_reactor::register_descriptor(socket_type,per_descriptor_data &)
```

Комментарий исходника

```
Register a socket with the reactor. Returns 0 on success, system error
code on failure.
```

<a id="sym-1615297"></a>

## boost::asio::detail::select_reactor::register_internal_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 93 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::select_reactor::register_internal_descriptor(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op)
```

Комментарий исходника

```
Register a descriptor with an associated single operation. Returns 0 on
success, system error code on failure.
```

<a id="sym-1615298"></a>

## boost::asio::detail::select_reactor::post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 98 · prototype

```
void boost::asio::detail::select_reactor::post_immediate_completion(operation * op,bool is_continuation) const
```

[Разбор связанной реализации](symbols-1614.md#sym-1613988)

Комментарий исходника

```
Post a reactor operation for immediate completion.
```

<a id="sym-1615299"></a>

## boost::asio::detail::select_reactor::call_post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 101 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::call_post_immediate_completion(operation * op,bool is_continuation,const void * self)
```

Комментарий исходника

```
Post a reactor operation for immediate completion.
```

<a id="sym-1615300"></a>

## boost::asio::detail::select_reactor::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 106 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::start_op(int op_type,socket_type descriptor,per_descriptor_data &,reactor_op * op,bool is_continuation,bool,void (* on_immediate)(operation *,bool,const void *),const void * immediate_arg)
```

Комментарий исходника

```
Start a new operation. The reactor operation will be performed when the
given descriptor is flagged as ready, or an error has occurred.
```

<a id="sym-1615301"></a>

## boost::asio::detail::select_reactor::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 113 · function

```
void boost::asio::detail::select_reactor::start_op(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op,bool is_continuation,bool allow_speculative)
```

Передаёт управление start_op с аргументами op_type, descriptor, descriptor_data, op, is_continuation, allow_speculative, &select_reactor::call_post_immediate_completion, this. Сам вызов записан как отдельная инструкция.

AST · строки 113–120

```
117 Вызывает start_op(op_type, descriptor, descriptor_data, op, is_continuation, allow_speculative, &select_reactor::call_post_immediate_completion, this)
```

<a id="sym-1615302"></a>

## boost::asio::detail::select_reactor::cancel_ops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 125 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::cancel_ops(socket_type descriptor,per_descriptor_data &)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor. The
handlers associated with the descriptor will be invoked with the
operation_aborted error.
```

<a id="sym-1615303"></a>

## boost::asio::detail::select_reactor::cancel_ops_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 130 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::cancel_ops_by_key(socket_type descriptor,per_descriptor_data & descriptor_data,int op_type,void * cancellation_key)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor and key. The
handlers associated with the descriptor will be invoked with the
operation_aborted error.
```

<a id="sym-1615304"></a>

## boost::asio::detail::select_reactor::deregister_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 137 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::deregister_descriptor(socket_type descriptor,per_descriptor_data &,bool closing)
```

Комментарий исходника

```
Cancel any operations that are running against the descriptor and remove
its registration from the reactor. The reactor resources associated with
the descriptor must be released by calling cleanup_descriptor_data.
```

<a id="sym-1615305"></a>

## boost::asio::detail::select_reactor::deregister_internal_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 143 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::deregister_internal_descriptor(socket_type descriptor,per_descriptor_data &)
```

Комментарий исходника

```
Remove the descriptor's registration from the reactor. The reactor
resources associated with the descriptor must be released by calling
cleanup_descriptor_data.
```

<a id="sym-1615306"></a>

## boost::asio::detail::select_reactor::cleanup_descriptor_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 148 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::cleanup_descriptor_data(per_descriptor_data &)
```

Комментарий исходника

```
Perform any post-deregistration cleanup tasks associated with the
descriptor data.
```

<a id="sym-1615307"></a>

## boost::asio::detail::select_reactor::move_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 151 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::move_descriptor(socket_type descriptor,per_descriptor_data & target_descriptor_data,per_descriptor_data & source_descriptor_data)
```

Комментарий исходника

```
Move descriptor registration from one descriptor_data object to another.
```

<a id="sym-1615308"></a>

## boost::asio::detail::select_reactor::add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 157 · prototype

```
void boost::asio::detail::select_reactor::add_timer_queue(timer_queue<Time_Traits> & queue)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613989)

Комментарий исходника

```
Add a new timer queue to the reactor.
```

<a id="sym-1615309"></a>

## boost::asio::detail::select_reactor::remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 161 · prototype

```
void boost::asio::detail::select_reactor::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613990)

Комментарий исходника

```
Remove a timer queue from the reactor.
```

<a id="sym-1615310"></a>

## boost::asio::detail::select_reactor::schedule_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 166 · prototype

```
void boost::asio::detail::select_reactor::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613991)

Комментарий исходника

```
Schedule a new operation in the given timer queue to expire at the
specified absolute time.
```

<a id="sym-1615311"></a>

## boost::asio::detail::select_reactor::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 173 · prototype

```
std::size_t boost::asio::detail::select_reactor::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-1614.md#sym-1613992)

Комментарий исходника

```
Cancel the timer operations associated with the given token. Returns the
number of operations that have been posted or dispatched.
```

<a id="sym-1615312"></a>

## boost::asio::detail::select_reactor::cancel_timer_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 179 · prototype

```
void boost::asio::detail::select_reactor::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613993)

Комментарий исходника

```
Cancel the timer operations associated with the given key.
```

<a id="sym-1615313"></a>

## boost::asio::detail::select_reactor::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 185 · prototype

```
void boost::asio::detail::select_reactor::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613994)

Комментарий исходника

```
Move the timer operations associated with the given timer.
```

<a id="sym-1615314"></a>

## boost::asio::detail::select_reactor::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 190 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::run(long usec,op_queue<operation> & ops)
```

Комментарий исходника

```
Run select once until interrupted or events are ready to be dispatched.
```

<a id="sym-1615315"></a>

## boost::asio::detail::select_reactor::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 193 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::interrupt()
```

Комментарий исходника

```
Interrupt the select loop.
```

<a id="sym-1615316"></a>

## boost::asio::detail::select_reactor::run_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 198 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::run_thread()
```

Комментарий исходника

```
Run the select loop in the thread.
```

<a id="sym-1615317"></a>

## boost::asio::detail::select_reactor::do_add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 202 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::do_add_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to add a new timer queue.
```

<a id="sym-1615318"></a>

## boost::asio::detail::select_reactor::do_remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 205 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::do_remove_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to remove a timer queue.
```

<a id="sym-1615319"></a>

## boost::asio::detail::select_reactor::get_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 208 · prototype

```
BOOST_ASIO_DECL timeval * boost::asio::detail::select_reactor::get_timeout(long usec,timeval & tv)
```

Комментарий исходника

```
Get the timeout value for the select call.
```

<a id="sym-1615320"></a>

## boost::asio::detail::select_reactor::cancel_ops_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 212 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::cancel_ops_unlocked(socket_type descriptor,const boost::system::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor. This function
does not acquire the select_reactor's mutex.
```

<a id="sym-1615321"></a>

## boost::asio::detail::select_reactor::restart_reactor::restart_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 253 · function

```
boost::asio::detail::select_reactor::restart_reactor::restart_reactor(select_reactor * r)
```

AST · строки 253–257

```
254 Инициализирует — : operation(&restart_reactor::do_complete), reactor_(r)
256 Пустое тело функции.
```

<a id="sym-1615322"></a>

## boost::asio::detail::select_reactor::restart_reactor::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/select_reactor.hpp, строка 259 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::select_reactor::restart_reactor::do_complete(void * owner,operation * base,const boost::system::error_code & ec,std::size_t bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615323"></a>

## boost::asio::detail::service_registry::service_registry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 42 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::service_registry::service_registry(execution_context & owner)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615324"></a>

## boost::asio::detail::service_registry::~service_registry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 45 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::service_registry::~service_registry()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1615325"></a>

## boost::asio::detail::service_registry::shutdown_services

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 48 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::service_registry::shutdown_services()
```

Комментарий исходника

```
Shutdown all services.
```

<a id="sym-1615326"></a>

## boost::asio::detail::service_registry::destroy_services

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 51 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::service_registry::destroy_services()
```

Комментарий исходника

```
Destroy all services.
```

<a id="sym-1615327"></a>

## boost::asio::detail::service_registry::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 54 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::service_registry::notify_fork(execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Notify all services of a fork event.
```

<a id="sym-1615328"></a>

## boost::asio::detail::service_registry::use_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 60 · prototype

```
Service & boost::asio::detail::service_registry::use_service()
```

[Разбор связанной реализации](symbols-1615.md#sym-1614020)

Комментарий исходника

```
Get the service object corresponding to the specified service type. Will
create a new service object automatically if no such object already
exists. Ownership of the service object is not transferred to the caller.
```

<a id="sym-1615329"></a>

## boost::asio::detail::service_registry::use_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 68 · prototype

```
Service & boost::asio::detail::service_registry::use_service(io_context & owner)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614021)

Комментарий исходника

```
Get the service object corresponding to the specified service type. Will
create a new service object automatically if no such object already
exists. Ownership of the service object is not transferred to the caller.
This overload is used for backwards compatibility with services that
inherit from io_context::service.
```

<a id="sym-1615330"></a>

## boost::asio::detail::service_registry::add_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 73 · prototype

```
void boost::asio::detail::service_registry::add_service(Service * new_service)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614022)

Комментарий исходника

```
Add a service object. Throws on error, in which case ownership of the
object is retained by the caller.
```

<a id="sym-1615331"></a>

## boost::asio::detail::service_registry::has_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 77 · prototype

```
bool boost::asio::detail::service_registry::has_service() const
```

[Разбор связанной реализации](symbols-1615.md#sym-1614023)

Комментарий исходника

```
Check whether a service object of the specified type already exists.
```

<a id="sym-1615332"></a>

## boost::asio::detail::service_registry::init_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 82 · prototype

```
void boost::asio::detail::service_registry::init_key(execution_context::service::key & key,...)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614024)

Комментарий исходника

```
Initialise a service's key when the key_type typedef is not available.
```

<a id="sym-1615333"></a>

## boost::asio::detail::service_registry::init_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 87 · prototype

```
void boost::asio::detail::service_registry::init_key(execution_context::service::key & key,enable_if_t<is_base_of<typename Service::key_type,Service>::value> *)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614025)

Комментарий исходника

```
Initialise a service's key when the key_type typedef is available.
```

<a id="sym-1615334"></a>

## boost::asio::detail::service_registry::init_key_from_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 92 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::service_registry::init_key_from_id(execution_context::service::key & key,const execution_context::id & id)
```

Комментарий исходника

```
Initialise a service's key based on its id.
```

<a id="sym-1615335"></a>

## boost::asio::detail::service_registry::init_key_from_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 99 · prototype

```
void boost::asio::detail::service_registry::init_key_from_id(execution_context::service::key & key,const service_id<Service> &)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614026)

Комментарий исходника

```
Initialise a service's key based on its id.
```

<a id="sym-1615336"></a>

## boost::asio::detail::service_registry::keys_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 104 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::service_registry::keys_match(const execution_context::service::key & key1,const execution_context::service::key & key2)
```

Комментарий исходника

```
Check if a service matches the given id.
```

<a id="sym-1615337"></a>

## boost::asio::detail::service_registry::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 113 · prototype

```
execution_context::service * boost::asio::detail::service_registry::create(void * owner)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614027)

Комментарий исходника

```
Factory function for creating a service instance.
```

<a id="sym-1615338"></a>

## boost::asio::detail::service_registry::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 116 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::service_registry::destroy(execution_context::service * service)
```

Комментарий исходника

```
Destroy a service instance.
```

<a id="sym-1615339"></a>

## boost::asio::detail::service_registry::auto_service_ptr::~auto_service_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 124 · function

```
boost::asio::detail::service_registry::auto_service_ptr::~auto_service_ptr()
```

Передаёт управление destroy с аргументами ptr_. Сам вызов записан как отдельная инструкция.

AST · строки 124–124

```
124 Вызывает destroy(ptr_)
```

<a id="sym-1615340"></a>

## boost::asio::detail::service_registry::do_use_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 130 · prototype

```
BOOST_ASIO_DECL execution_context::service * boost::asio::detail::service_registry::do_use_service(const execution_context::service::key & key,factory_type factory,void * owner)
```

Комментарий исходника

```
Get the service object corresponding to the specified service key. Will
create a new service object automatically if no such object already
exists. Ownership of the service object is not transferred to the caller.
```

<a id="sym-1615341"></a>

## boost::asio::detail::service_registry::do_add_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 136 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::service_registry::do_add_service(const execution_context::service::key & key,execution_context::service * new_service)
```

Комментарий исходника

```
Add a service object. Throws on error, in which case ownership of the
object is retained by the caller.
```

<a id="sym-1615342"></a>

## boost::asio::detail::service_registry::do_has_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/service_registry.hpp, строка 141 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::service_registry::do_has_service(const execution_context::service::key & key) const
```

Комментарий исходника

```
Check whether a service object with the specified key already exists.
```

<a id="sym-1615343"></a>

## boost::asio::detail::signal_handler::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_handler.hpp, строка 36 · prototype

```
boost::asio::detail::signal_handler::BOOST_ASIO_DEFINE_HANDLER_PTR(signal_handler)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615344"></a>

## boost::asio::detail::signal_handler::signal_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_handler.hpp, строка 38 · function

```
boost::asio::detail::signal_handler::signal_handler(Handler & h,const IoExecutor & io_ex)
```

AST · строки 38–43

```
39 Инициализирует — : signal_op(&signal_handler::do_complete), handler_(static_cast<Handler&&>(h)), work_(handler_, io_ex)
42 Пустое тело функции.
```

<a id="sym-1615345"></a>

## boost::asio::detail::signal_handler::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_handler.hpp, строка 45 · function

```
void boost::asio::detail::signal_handler::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 45–79

```
50 Объявляет — signal_handler* h(static_cast<signal_handler*>(base));
51 Объявляет — ptr p = { boost::asio::detail::addressof(h->handler_), h, h };
53 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*h))
56 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( h->work_));
66 Объявляет — detail::binder2<Handler, boost::system::error_code, int> handler(h->handler_, h->ec_, h->signal_number_);
68 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
69 Вызывает p.reset()
72 Если (owner)
74   Объявляет — fenced_block b(fenced_block::half);
75   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
76   Вызывает w.complete(handler, handler.handler_)
77   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615346"></a>

## boost::asio::detail::signal_init::signal_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_init.hpp, строка 35 · function

```
boost::asio::detail::signal_init::signal_init()
```

Передаёт управление std::signal с аргументами Signal, SIG_IGN. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает std::signal(Signal, SIG_IGN)
```

<a id="sym-1615347"></a>

## boost::asio::detail::signal_op::signal_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_op.hpp, строка 41 · function

```
boost::asio::detail::signal_op::signal_op(func_type func)
```

AST · строки 41–46

```
42 Инициализирует — : operation(func), cancellation_key_(0), signal_number_(0)
45 Пустое тело функции.
```

<a id="sym-1615348"></a>

## boost::asio::detail::get_signal_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 60 · prototype

```
BOOST_ASIO_DECL struct signal_state * boost::asio::detail::get_signal_state()
```

Реализация для этой записи пока не установлена.

<a id="sym-1615349"></a>

## boost::asio::detail::boost_asio_signal_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 62 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::boost_asio_signal_handler(int signal_number)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615350"></a>

## boost::asio::detail::signal_set_service::registration::registration

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 73 · function

```
boost::asio::detail::signal_set_service::registration::registration()
```

AST · строки 73–81

```
74 Инициализирует — : signal_number_(0), queue_(0), undelivered_(0), next_in_table_(0), prev_in_table_(0), next_in_set_(0)
80 Пустое тело функции.
```

<a id="sym-1615351"></a>

## boost::asio::detail::signal_set_service::implementation_type::implementation_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 109 · function

```
boost::asio::detail::signal_set_service::implementation_type::implementation_type()
```

AST · строки 109–112

```
110 Инициализирует — : signals_(0)
111 Пустое тело функции.
```

<a id="sym-1615352"></a>

## boost::asio::detail::signal_set_service::signal_set_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 126 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::signal_set_service::signal_set_service(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615353"></a>

## boost::asio::detail::signal_set_service::~signal_set_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 129 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::signal_set_service::~signal_set_service()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1615354"></a>

## boost::asio::detail::signal_set_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 132 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::signal_set_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1615355"></a>

## boost::asio::detail::signal_set_service::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 135 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::signal_set_service::notify_fork(boost::asio::execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Perform fork-related housekeeping.
```

<a id="sym-1615356"></a>

## boost::asio::detail::signal_set_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 139 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::signal_set_service::construct(implementation_type & impl)
```

Комментарий исходника

```
Construct a new signal_set implementation.
```

<a id="sym-1615357"></a>

## boost::asio::detail::signal_set_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 142 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::signal_set_service::destroy(implementation_type & impl)
```

Комментарий исходника

```
Destroy a signal_set implementation.
```

<a id="sym-1615358"></a>

## boost::asio::detail::signal_set_service::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 145 · function

```
boost::system::error_code boost::asio::detail::signal_set_service::add(implementation_type & impl,int signal_number,boost::system::error_code & ec)
```

Возвращает результат add с аргументами impl, signal_number, signal_set_base::flags::dont_care, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–149

```
148 Возвращает add(impl, signal_number, signal_set_base::flags::dont_care, ec)
```

<a id="sym-1615359"></a>

## boost::asio::detail::signal_set_service::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 152 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::signal_set_service::add(implementation_type & impl,int signal_number,signal_set_base::flags_t f,boost::system::error_code & ec)
```

Комментарий исходника

```
Add a signal to a signal_set with the specified flags.
```

<a id="sym-1615360"></a>

## boost::asio::detail::signal_set_service::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 157 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::signal_set_service::remove(implementation_type & impl,int signal_number,boost::system::error_code & ec)
```

Комментарий исходника

```
Remove a signal to a signal_set.
```

<a id="sym-1615361"></a>

## boost::asio::detail::signal_set_service::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 161 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::signal_set_service::clear(implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Remove all signals from a signal_set.
```

<a id="sym-1615362"></a>

## boost::asio::detail::signal_set_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 165 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::signal_set_service::cancel(implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the signal set.
```

<a id="sym-1615363"></a>

## boost::asio::detail::signal_set_service::cancel_ops_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 169 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::signal_set_service::cancel_ops_by_key(implementation_type & impl,void * cancellation_key)
```

Комментарий исходника

```
Cancel a specific operation associated with the signal set.
```

<a id="sym-1615364"></a>

## boost::asio::detail::signal_set_service::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 174 · function

```
void boost::asio::detail::signal_set_service::async_wait(implementation_type & impl,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 174–198

```
177 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
181 Операция — typedef signal_handler<Handler, IoExecutor> op;
182 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
184 Записывает в p.p значение new (p.v) op(handler, io_ex)
187 Если (slot.is_connected())
189   Записывает в p.p->cancellation_key_ значение &slot.template emplace<signal_op_cancellation>(this, &impl)
193 Вызывает BOOST_ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "signal_set", &impl, 0, "async_wait"))
196 Вызывает start_wait_op(impl, p.p)
197 Записывает в p.v значение p.p = 0
```

<a id="sym-1615365"></a>

## boost::asio::detail::signal_set_service::deliver_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 201 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::signal_set_service::deliver_signal(int signal_number)
```

Комментарий исходника

```
Deliver notification that a particular signal occurred.
```

<a id="sym-1615366"></a>

## boost::asio::detail::signal_set_service::add_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 205 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::signal_set_service::add_service(signal_set_service * service)
```

Комментарий исходника

```
Helper function to add a service to the global signal state.
```

<a id="sym-1615367"></a>

## boost::asio::detail::signal_set_service::remove_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 208 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::signal_set_service::remove_service(signal_set_service * service)
```

Комментарий исходника

```
Helper function to remove a service from the global signal state.
```

<a id="sym-1615368"></a>

## boost::asio::detail::signal_set_service::open_descriptors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 211 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::signal_set_service::open_descriptors()
```

Комментарий исходника

```
Helper function to create the pipe descriptors.
```

<a id="sym-1615369"></a>

## boost::asio::detail::signal_set_service::close_descriptors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 214 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::signal_set_service::close_descriptors()
```

Комментарий исходника

```
Helper function to close the pipe descriptors.
```

<a id="sym-1615370"></a>

## boost::asio::detail::signal_set_service::start_wait_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 217 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::signal_set_service::start_wait_op(implementation_type & impl,signal_op * op)
```

Комментарий исходника

```
Helper function to start a wait operation.
```

<a id="sym-1615371"></a>

## boost::asio::detail::signal_set_service::signal_op_cancellation::signal_op_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 223 · function

```
boost::asio::detail::signal_set_service::signal_op_cancellation::signal_op_cancellation(signal_set_service * s,implementation_type * i)
```

AST · строки 223–227

```
224 Инициализирует — : service_(s), implementation_(i)
226 Пустое тело функции.
```

<a id="sym-1615372"></a>

## boost::asio::detail::signal_set_service::signal_op_cancellation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/signal_set_service.hpp, строка 229 · function

```
void boost::asio::detail::signal_set_service::signal_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 229–238

```
231 Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
236   Вызывает service_->cancel_ops_by_key(*implementation_, this)
```

<a id="sym-1615373"></a>

## boost::asio::detail::socket_holder::socket_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_holder.hpp, строка 34 · function

```
boost::asio::detail::socket_holder::socket_holder()
```

AST · строки 34–37

```
35 Инициализирует — : socket_(invalid_socket)
36 Пустое тело функции.
```

<a id="sym-1615374"></a>

## boost::asio::detail::socket_holder::socket_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_holder.hpp, строка 40 · function

```
boost::asio::detail::socket_holder::socket_holder(socket_type s)
```

AST · строки 40–43

```
41 Инициализирует — : socket_(s)
42 Пустое тело функции.
```

<a id="sym-1615375"></a>

## boost::asio::detail::socket_holder::~socket_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_holder.hpp, строка 46 · function

```
boost::asio::detail::socket_holder::~socket_holder()
```

AST · строки 46–54

```
48 Если (socket_ != invalid_socket)
50   Объявляет — boost::system::error_code ec;
51   Объявляет — socket_ops::state_type state = 0;
52   Вызывает socket_ops::close(socket_, state, true, ec)
```

<a id="sym-1615376"></a>

## boost::asio::detail::socket_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_holder.hpp, строка 57 · function

```
socket_type boost::asio::detail::socket_holder::get() const
```

AST · строки 57–60

```
59 Возвращает socket_
```

<a id="sym-1615377"></a>

## boost::asio::detail::socket_holder::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_holder.hpp, строка 63 · function

```
void boost::asio::detail::socket_holder::reset()
```

AST · строки 63–72

```
65 Если (socket_ != invalid_socket)
67   Объявляет — boost::system::error_code ec;
68   Объявляет — socket_ops::state_type state = 0;
69   Вызывает socket_ops::close(socket_, state, true, ec)
70   Записывает в socket_ значение invalid_socket
```

<a id="sym-1615378"></a>

## boost::asio::detail::socket_holder::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_holder.hpp, строка 75 · function

```
void boost::asio::detail::socket_holder::reset(socket_type s)
```

AST · строки 75–79

```
77 Вызывает reset()
78 Записывает в socket_ значение s
```

<a id="sym-1615379"></a>

## boost::asio::detail::socket_holder::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_holder.hpp, строка 82 · function

```
socket_type boost::asio::detail::socket_holder::release()
```

AST · строки 82–87

```
84 Объявляет — socket_type tmp = socket_;
85 Записывает в socket_ значение invalid_socket
86 Возвращает tmp
```

<a id="sym-1615380"></a>

## boost::asio::detail::socket_ops::noop_deleter::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 61 · function

```
void boost::asio::detail::socket_ops::noop_deleter::operator ()(void *)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1615381"></a>

## boost::asio::detail::socket_ops::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 67 · prototype

```
BOOST_ASIO_DECL socket_type boost::asio::detail::socket_ops::accept(socket_type s,void * addr,std::size_t * addrlen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615382"></a>

## boost::asio::detail::socket_ops::sync_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 70 · prototype

```
BOOST_ASIO_DECL socket_type boost::asio::detail::socket_ops::sync_accept(socket_type s,state_type state,void * addr,std::size_t * addrlen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615383"></a>

## boost::asio::detail::socket_ops::complete_iocp_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 75 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::socket_ops::complete_iocp_accept(socket_type s,void * output_buffer,DWORD address_length,void * addr,std::size_t * addrlen,socket_type new_socket,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615384"></a>

## boost::asio::detail::socket_ops::non_blocking_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 81 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::socket_ops::non_blocking_accept(socket_type s,state_type state,void * addr,std::size_t * addrlen,boost::system::error_code & ec,socket_type & new_socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615385"></a>

## boost::asio::detail::socket_ops::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 87 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::bind(socket_type s,const void * addr,std::size_t addrlen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615386"></a>

## boost::asio::detail::socket_ops::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 90 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::close(socket_type s,state_type & state,bool destruction,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 76](symbols-1619.md#sym-1618587)

<a id="sym-1615387"></a>

## boost::asio::detail::socket_ops::set_user_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 93 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::socket_ops::set_user_non_blocking(socket_type s,state_type & state,bool value,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615388"></a>

## boost::asio::detail::socket_ops::set_internal_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 96 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::socket_ops::set_internal_non_blocking(socket_type s,state_type & state,bool value,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615389"></a>

## boost::asio::detail::socket_ops::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 99 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::shutdown(socket_type s,int what,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615390"></a>

## boost::asio::detail::socket_ops::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 102 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::connect(socket_type s,const void * addr,std::size_t addrlen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615391"></a>

## boost::asio::detail::socket_ops::sync_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 105 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::socket_ops::sync_connect(socket_type s,const void * addr,std::size_t addrlen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615392"></a>

## boost::asio::detail::socket_ops::complete_iocp_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 110 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::socket_ops::complete_iocp_connect(socket_type s,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615393"></a>

## boost::asio::detail::socket_ops::non_blocking_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 115 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::socket_ops::non_blocking_connect(socket_type s,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615394"></a>

## boost::asio::detail::socket_ops::socketpair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 118 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::socketpair(int af,int type,int protocol,socket_type sv[2],boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615395"></a>

## boost::asio::detail::socket_ops::sockatmark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 121 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::socket_ops::sockatmark(socket_type s,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615396"></a>

## boost::asio::detail::socket_ops::available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 123 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::socket_ops::available(socket_type s,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615397"></a>

## boost::asio::detail::socket_ops::listen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 125 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::listen(socket_type s,int backlog,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615398"></a>

## boost::asio::detail::socket_ops::init_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 134 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::socket_ops::init_buf(buf & b,void * data,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615399"></a>

## boost::asio::detail::socket_ops::init_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 136 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::socket_ops::init_buf(buf & b,const void * data,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615400"></a>

## boost::asio::detail::socket_ops::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 138 · prototype

```
BOOST_ASIO_DECL signed_size_type boost::asio::detail::socket_ops::recv(socket_type s,buf * bufs,size_t count,int flags,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615401"></a>

## boost::asio::detail::socket_ops::recv1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 141 · prototype

```
BOOST_ASIO_DECL signed_size_type boost::asio::detail::socket_ops::recv1(socket_type s,void * data,size_t size,int flags,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615402"></a>

## boost::asio::detail::socket_ops::sync_recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 144 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::socket_ops::sync_recv(socket_type s,state_type state,buf * bufs,size_t count,int flags,bool all_empty,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615403"></a>

## boost::asio::detail::socket_ops::sync_recv1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 147 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::socket_ops::sync_recv1(socket_type s,state_type state,void * data,size_t size,int flags,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615404"></a>

## boost::asio::detail::socket_ops::complete_iocp_recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 152 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::socket_ops::complete_iocp_recv(state_type state,const weak_cancel_token_type & cancel_token,bool all_empty,boost::system::error_code & ec,size_t bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615405"></a>

## boost::asio::detail::socket_ops::non_blocking_recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 158 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::socket_ops::non_blocking_recv(socket_type s,buf * bufs,size_t count,int flags,bool is_stream,boost::system::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615406"></a>

## boost::asio::detail::socket_ops::non_blocking_recv1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 162 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::socket_ops::non_blocking_recv1(socket_type s,void * data,size_t size,int flags,bool is_stream,boost::system::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615407"></a>

## boost::asio::detail::socket_ops::recvfrom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 168 · prototype

```
BOOST_ASIO_DECL signed_size_type boost::asio::detail::socket_ops::recvfrom(socket_type s,buf * bufs,size_t count,int flags,void * addr,std::size_t * addrlen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615408"></a>

## boost::asio::detail::socket_ops::recvfrom1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 172 · prototype

```
BOOST_ASIO_DECL signed_size_type boost::asio::detail::socket_ops::recvfrom1(socket_type s,void * data,size_t size,int flags,void * addr,std::size_t * addrlen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615409"></a>

## boost::asio::detail::socket_ops::sync_recvfrom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 176 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::socket_ops::sync_recvfrom(socket_type s,state_type state,buf * bufs,size_t count,int flags,void * addr,std::size_t * addrlen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615410"></a>

## boost::asio::detail::socket_ops::sync_recvfrom1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 180 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::socket_ops::sync_recvfrom1(socket_type s,state_type state,void * data,size_t size,int flags,void * addr,std::size_t * addrlen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615411"></a>

## boost::asio::detail::socket_ops::complete_iocp_recvfrom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 186 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::socket_ops::complete_iocp_recvfrom(const weak_cancel_token_type & cancel_token,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615412"></a>

## boost::asio::detail::socket_ops::non_blocking_recvfrom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 192 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::socket_ops::non_blocking_recvfrom(socket_type s,buf * bufs,size_t count,int flags,void * addr,std::size_t * addrlen,boost::system::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615413"></a>

## boost::asio::detail::socket_ops::non_blocking_recvfrom1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 196 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::socket_ops::non_blocking_recvfrom1(socket_type s,void * data,size_t size,int flags,void * addr,std::size_t * addrlen,boost::system::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615414"></a>

## boost::asio::detail::socket_ops::recvmsg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 202 · prototype

```
BOOST_ASIO_DECL signed_size_type boost::asio::detail::socket_ops::recvmsg(socket_type s,buf * bufs,size_t count,int in_flags,int & out_flags,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615415"></a>

## boost::asio::detail::socket_ops::sync_recvmsg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 206 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::socket_ops::sync_recvmsg(socket_type s,state_type state,buf * bufs,size_t count,int in_flags,int & out_flags,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615416"></a>

## boost::asio::detail::socket_ops::complete_iocp_recvmsg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 212 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::socket_ops::complete_iocp_recvmsg(const weak_cancel_token_type & cancel_token,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615417"></a>

## boost::asio::detail::socket_ops::non_blocking_recvmsg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 218 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::socket_ops::non_blocking_recvmsg(socket_type s,buf * bufs,size_t count,int in_flags,int & out_flags,boost::system::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615418"></a>

## boost::asio::detail::socket_ops::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 224 · prototype

```
BOOST_ASIO_DECL signed_size_type boost::asio::detail::socket_ops::send(socket_type s,const buf * bufs,size_t count,int flags,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615419"></a>

## boost::asio::detail::socket_ops::send1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 227 · prototype

```
BOOST_ASIO_DECL signed_size_type boost::asio::detail::socket_ops::send1(socket_type s,const void * data,size_t size,int flags,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615420"></a>

## boost::asio::detail::socket_ops::sync_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 230 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::socket_ops::sync_send(socket_type s,state_type state,const buf * bufs,size_t count,int flags,bool all_empty,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615421"></a>

## boost::asio::detail::socket_ops::sync_send1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 234 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::socket_ops::sync_send1(socket_type s,state_type state,const void * data,size_t size,int flags,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615422"></a>

## boost::asio::detail::socket_ops::complete_iocp_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 239 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::socket_ops::complete_iocp_send(const weak_cancel_token_type & cancel_token,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615423"></a>

## boost::asio::detail::socket_ops::non_blocking_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 245 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::socket_ops::non_blocking_send(socket_type s,const buf * bufs,size_t count,int flags,boost::system::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615424"></a>

## boost::asio::detail::socket_ops::non_blocking_send1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 249 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::socket_ops::non_blocking_send1(socket_type s,const void * data,size_t size,int flags,boost::system::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615425"></a>

## boost::asio::detail::socket_ops::sendto

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 255 · prototype

```
BOOST_ASIO_DECL signed_size_type boost::asio::detail::socket_ops::sendto(socket_type s,const buf * bufs,size_t count,int flags,const void * addr,std::size_t addrlen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615426"></a>

## boost::asio::detail::socket_ops::sendto1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 259 · prototype

```
BOOST_ASIO_DECL signed_size_type boost::asio::detail::socket_ops::sendto1(socket_type s,const void * data,size_t size,int flags,const void * addr,std::size_t addrlen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615427"></a>

## boost::asio::detail::socket_ops::sync_sendto

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 263 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::socket_ops::sync_sendto(socket_type s,state_type state,const buf * bufs,size_t count,int flags,const void * addr,std::size_t addrlen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615428"></a>

## boost::asio::detail::socket_ops::sync_sendto1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 267 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::socket_ops::sync_sendto1(socket_type s,state_type state,const void * data,size_t size,int flags,const void * addr,std::size_t addrlen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615429"></a>

## boost::asio::detail::socket_ops::non_blocking_sendto

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 273 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::socket_ops::non_blocking_sendto(socket_type s,const buf * bufs,size_t count,int flags,const void * addr,std::size_t addrlen,boost::system::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615430"></a>

## boost::asio::detail::socket_ops::non_blocking_sendto1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 277 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::socket_ops::non_blocking_sendto1(socket_type s,const void * data,size_t size,int flags,const void * addr,std::size_t addrlen,boost::system::error_code & ec,size_t & bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615431"></a>

## boost::asio::detail::socket_ops::socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 283 · prototype

```
BOOST_ASIO_DECL socket_type boost::asio::detail::socket_ops::socket(int af,int type,int protocol,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615432"></a>

## boost::asio::detail::socket_ops::setsockopt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 286 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::setsockopt(socket_type s,state_type & state,int level,int optname,const void * optval,std::size_t optlen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615433"></a>

## boost::asio::detail::socket_ops::getsockopt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 290 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::getsockopt(socket_type s,state_type state,int level,int optname,void * optval,size_t * optlen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615434"></a>

## boost::asio::detail::socket_ops::getpeername

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 294 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::getpeername(socket_type s,void * addr,std::size_t * addrlen,bool cached,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615435"></a>

## boost::asio::detail::socket_ops::getsockname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 297 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::getsockname(socket_type s,void * addr,std::size_t * addrlen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615436"></a>

## boost::asio::detail::socket_ops::ioctl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 300 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::ioctl(socket_type s,state_type & state,int cmd,ioctl_arg_type * arg,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615437"></a>

## boost::asio::detail::socket_ops::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 303 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::select(int nfds,fd_set * readfds,fd_set * writefds,fd_set * exceptfds,timeval * timeout,boost::system::error_code & ec)
```

[Одноимённые определения макроса](macros.md#macro-2340)

<a id="sym-1615438"></a>

## boost::asio::detail::socket_ops::poll_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 306 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::poll_read(socket_type s,state_type state,int msec,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615439"></a>

## boost::asio::detail::socket_ops::poll_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 309 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::poll_write(socket_type s,state_type state,int msec,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615440"></a>

## boost::asio::detail::socket_ops::poll_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 312 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::poll_error(socket_type s,state_type state,int msec,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615441"></a>

## boost::asio::detail::socket_ops::poll_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 315 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::poll_connect(socket_type s,int msec,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615442"></a>

## boost::asio::detail::socket_ops::inet_ntop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 320 · prototype

```
BOOST_ASIO_DECL const char * boost::asio::detail::socket_ops::inet_ntop(int af,const void * src,char * dest,size_t length,unsigned long scope_id,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615443"></a>

## boost::asio::detail::socket_ops::inet_pton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 323 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::inet_pton(int af,const char * src,void * dest,unsigned long * scope_id,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615444"></a>

## boost::asio::detail::socket_ops::gethostname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 326 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::socket_ops::gethostname(char * name,int namelen,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615445"></a>

## boost::asio::detail::socket_ops::getaddrinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 331 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::socket_ops::getaddrinfo(const char * host,const char * service,const addrinfo_type & hints,addrinfo_type ** result,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615446"></a>

## boost::asio::detail::socket_ops::background_getaddrinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 335 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::socket_ops::background_getaddrinfo(const weak_cancel_token_type & cancel_token,const char * host,const char * service,const addrinfo_type & hints,addrinfo_type ** result,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615447"></a>

## boost::asio::detail::socket_ops::freeaddrinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 340 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::socket_ops::freeaddrinfo(addrinfo_type * ai)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615448"></a>

## boost::asio::detail::socket_ops::getnameinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 342 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::socket_ops::getnameinfo(const void * addr,std::size_t addrlen,char * host,std::size_t hostlen,char * serv,std::size_t servlen,int flags,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615449"></a>

## boost::asio::detail::socket_ops::sync_getnameinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 346 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::socket_ops::sync_getnameinfo(const void * addr,std::size_t addrlen,char * host,std::size_t hostlen,char * serv,std::size_t servlen,int sock_type,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615450"></a>

## boost::asio::detail::socket_ops::background_getnameinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 350 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::socket_ops::background_getnameinfo(const weak_cancel_token_type & cancel_token,const void * addr,std::size_t addrlen,char * host,std::size_t hostlen,char * serv,std::size_t servlen,int sock_type,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615451"></a>

## boost::asio::detail::socket_ops::network_to_host_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 358 · prototype

```
BOOST_ASIO_DECL u_long_type boost::asio::detail::socket_ops::network_to_host_long(u_long_type value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 71](symbols-1619.md#sym-1618410)

<a id="sym-1615452"></a>

## boost::asio::detail::socket_ops::host_to_network_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 360 · prototype

```
BOOST_ASIO_DECL u_long_type boost::asio::detail::socket_ops::host_to_network_long(u_long_type value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615453"></a>

## boost::asio::detail::socket_ops::network_to_host_short

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 362 · prototype

```
BOOST_ASIO_DECL u_short_type boost::asio::detail::socket_ops::network_to_host_short(u_short_type value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 114](symbols-1619.md#sym-1618318)

<a id="sym-1615454"></a>

## boost::asio::detail::socket_ops::host_to_network_short

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_ops.hpp, строка 364 · prototype

```
BOOST_ASIO_DECL u_short_type boost::asio::detail::socket_ops::host_to_network_short(u_short_type value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615455"></a>

## boost::asio::detail::socket_option::boolean::boolean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 37 · function

```
boost::asio::detail::socket_option::boolean::boolean()
```

AST · строки 37–40

```
38 Инициализирует — : value_(0)
39 Пустое тело функции.
```

<a id="sym-1615456"></a>

## boost::asio::detail::socket_option::boolean::boolean

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 43 · function

```
boost::asio::detail::socket_option::boolean::boolean(bool v)
```

AST · строки 43–46

```
44 Инициализирует — : value_(v ? 1 : 0)
45 Пустое тело функции.
```

<a id="sym-1615457"></a>

## boost::asio::detail::socket_option::boolean::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 49 · function

```
boolean & boost::asio::detail::socket_option::boolean::operator =(bool v)
```

Границы Ctags · строки 49–53

```
51 Записывает в value_ значение v ? 1 : 0
52 Возвращает *this
```

<a id="sym-1615458"></a>

## boost::asio::detail::socket_option::boolean::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 56 · function

```
bool boost::asio::detail::socket_option::boolean::value() const
```

AST · строки 56–59

```
58 Возвращает !!value_
```

<a id="sym-1615459"></a>

## boost::asio::detail::socket_option::boolean::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 62 · function

```
boost::asio::detail::socket_option::boolean::operator bool() const
```

Границы Ctags · строки 62–65

```
64 Возвращает !!value_
```

<a id="sym-1615460"></a>

## boost::asio::detail::socket_option::boolean::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 68 · function

```
bool boost::asio::detail::socket_option::boolean::operator !() const
```

Возвращает результат применения оператора ! к value_.

AST · строки 68–71

```
70 Возвращает !value_
```

<a id="sym-1615461"></a>

## boost::asio::detail::socket_option::boolean::level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 75 · function

```
int boost::asio::detail::socket_option::boolean::level(const Protocol &) const
```

AST · строки 75–78

```
77 Возвращает Level
```

<a id="sym-1615462"></a>

## boost::asio::detail::socket_option::boolean::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 82 · function

```
int boost::asio::detail::socket_option::boolean::name(const Protocol &) const
```

AST · строки 82–85

```
84 Возвращает Name
```

<a id="sym-1615463"></a>

## boost::asio::detail::socket_option::boolean::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 89 · function

```
int * boost::asio::detail::socket_option::boolean::data(const Protocol &)
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 89–92

```
91 Возвращает &value_
```

<a id="sym-1615464"></a>

## boost::asio::detail::socket_option::boolean::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 96 · function

```
const int * boost::asio::detail::socket_option::boolean::data(const Protocol &) const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 96–99

```
98 Возвращает &value_
```

<a id="sym-1615465"></a>

## boost::asio::detail::socket_option::boolean::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 103 · function

```
std::size_t boost::asio::detail::socket_option::boolean::size(const Protocol &) const
```

Возвращает результат sizeof с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает sizeof(value_)
```

<a id="sym-1615466"></a>

## boost::asio::detail::socket_option::boolean::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 110 · function

```
void boost::asio::detail::socket_option::boolean::resize(const Protocol &,std::size_t s)
```

AST · строки 110–128

```
115 Выбор ветви — switch (s)
117   Ветка sizeof(char)
118     Записывает в value_ значение *reinterpret_cast<char*>(&value_) ? 1 : 0
119     Выходит из ближайшего цикла или switch — break;
120   Ветка sizeof(value_)
121     Выходит из ближайшего цикла или switch — break;
122   Ветка default
124     Объявляет — std::length_error ex("boolean socket option resize");
125     Вызывает boost::asio::detail::throw_exception(ex)
```

<a id="sym-1615467"></a>

## boost::asio::detail::socket_option::integer::integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 140 · function

```
boost::asio::detail::socket_option::integer::integer()
```

AST · строки 140–143

```
141 Инициализирует — : value_(0)
142 Пустое тело функции.
```

<a id="sym-1615468"></a>

## boost::asio::detail::socket_option::integer::integer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 146 · function

```
boost::asio::detail::socket_option::integer::integer(int v)
```

AST · строки 146–149

```
147 Инициализирует — : value_(v)
148 Пустое тело функции.
```

<a id="sym-1615469"></a>

## boost::asio::detail::socket_option::integer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 152 · function

```
integer & boost::asio::detail::socket_option::integer::operator =(int v)
```

Границы Ctags · строки 152–156

```
154 Записывает в value_ значение v
155 Возвращает *this
```

<a id="sym-1615470"></a>

## boost::asio::detail::socket_option::integer::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 159 · function

```
int boost::asio::detail::socket_option::integer::value() const
```

AST · строки 159–162

```
161 Возвращает value_
```

<a id="sym-1615471"></a>

## boost::asio::detail::socket_option::integer::level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 166 · function

```
int boost::asio::detail::socket_option::integer::level(const Protocol &) const
```

AST · строки 166–169

```
168 Возвращает Level
```

<a id="sym-1615472"></a>

## boost::asio::detail::socket_option::integer::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 173 · function

```
int boost::asio::detail::socket_option::integer::name(const Protocol &) const
```

AST · строки 173–176

```
175 Возвращает Name
```

<a id="sym-1615473"></a>

## boost::asio::detail::socket_option::integer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 180 · function

```
int * boost::asio::detail::socket_option::integer::data(const Protocol &)
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 180–183

```
182 Возвращает &value_
```

<a id="sym-1615474"></a>

## boost::asio::detail::socket_option::integer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 187 · function

```
const int * boost::asio::detail::socket_option::integer::data(const Protocol &) const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 187–190

```
189 Возвращает &value_
```

<a id="sym-1615475"></a>

## boost::asio::detail::socket_option::integer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 194 · function

```
std::size_t boost::asio::detail::socket_option::integer::size(const Protocol &) const
```

Возвращает результат sizeof с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает sizeof(value_)
```

<a id="sym-1615476"></a>

## boost::asio::detail::socket_option::integer::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 201 · function

```
void boost::asio::detail::socket_option::integer::resize(const Protocol &,std::size_t s)
```

AST · строки 201–208

```
203 Если (s != sizeof(value_))
205   Объявляет — std::length_error ex("integer socket option resize");
206   Вызывает boost::asio::detail::throw_exception(ex)
```

<a id="sym-1615477"></a>

## boost::asio::detail::socket_option::linger::linger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 220 · function

```
boost::asio::detail::socket_option::linger::linger()
```

AST · строки 220–224

```
222 Записывает в value_.l_onoff значение 0
223 Записывает в value_.l_linger значение 0
```

<a id="sym-1615478"></a>

## boost::asio::detail::socket_option::linger::linger

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 227 · function

```
boost::asio::detail::socket_option::linger::linger(bool e,int t)
```

AST · строки 227–231

```
229 Вызывает enabled(e)
230 Объявляет — timeout BOOST_ASIO_PREVENT_MACRO_SUBSTITUTION(t);
```

<a id="sym-1615479"></a>

## boost::asio::detail::socket_option::linger::enabled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 234 · function

```
void boost::asio::detail::socket_option::linger::enabled(bool value)
```

AST · строки 234–237

```
236 Записывает в value_.l_onoff значение value ? 1 : 0
```

<a id="sym-1615480"></a>

## boost::asio::detail::socket_option::linger::enabled

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 240 · function

```
bool boost::asio::detail::socket_option::linger::enabled() const
```

Результат определяет оператор != для левого операнда value_.l_onoff и правого операнда 0.

AST · строки 240–243

```
242 Возвращает value_.l_onoff != 0
```

<a id="sym-1615481"></a>

## boost::asio::detail::socket_option::linger::BOOST_ASIO_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 246 · function

```
void timeout boost::asio::detail::socket_option::linger::BOOST_ASIO_PREVENT_MACRO_SUBSTITUTION(int value)
```

AST · строки 246–253

```
248 Ветка препроцессора — #if defined(WIN32)
249   Записывает в value_.l_linger значение static_cast<u_short>(value)
250   Ветка препроцессора — #else
251     Записывает в value_.l_linger значение value
```

<a id="sym-1615482"></a>

## boost::asio::detail::socket_option::linger::BOOST_ASIO_PREVENT_MACRO_SUBSTITUTION

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 256 · function

```
int timeout boost::asio::detail::socket_option::linger::BOOST_ASIO_PREVENT_MACRO_SUBSTITUTION() const
```

AST · строки 256–259

```
258 Возвращает static_cast<int>(value_.l_linger)
```

<a id="sym-1615483"></a>

## boost::asio::detail::socket_option::linger::level

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 263 · function

```
int boost::asio::detail::socket_option::linger::level(const Protocol &) const
```

AST · строки 263–266

```
265 Возвращает Level
```

<a id="sym-1615484"></a>

## boost::asio::detail::socket_option::linger::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 270 · function

```
int boost::asio::detail::socket_option::linger::name(const Protocol &) const
```

AST · строки 270–273

```
272 Возвращает Name
```

<a id="sym-1615485"></a>

## boost::asio::detail::socket_option::linger::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 277 · function

```
detail::linger_type * boost::asio::detail::socket_option::linger::data(const Protocol &)
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 277–280

```
279 Возвращает &value_
```

<a id="sym-1615486"></a>

## boost::asio::detail::socket_option::linger::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 284 · function

```
const detail::linger_type * boost::asio::detail::socket_option::linger::data(const Protocol &) const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 284–287

```
286 Возвращает &value_
```

<a id="sym-1615487"></a>

## boost::asio::detail::socket_option::linger::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 291 · function

```
std::size_t boost::asio::detail::socket_option::linger::size(const Protocol &) const
```

Возвращает результат sizeof с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–294

```
293 Возвращает sizeof(value_)
```

<a id="sym-1615488"></a>

## boost::asio::detail::socket_option::linger::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_option.hpp, строка 298 · function

```
void boost::asio::detail::socket_option::linger::resize(const Protocol &,std::size_t s)
```

AST · строки 298–305

```
300 Если (s != sizeof(value_))
302   Объявляет — std::length_error ex("linger socket option resize");
303   Вызывает boost::asio::detail::throw_exception(ex)
```

<a id="sym-1615489"></a>

## boost::asio::detail::socket_select_interrupter::socket_select_interrupter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_select_interrupter.hpp, строка 38 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::socket_select_interrupter::socket_select_interrupter()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615490"></a>

## boost::asio::detail::socket_select_interrupter::~socket_select_interrupter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_select_interrupter.hpp, строка 41 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::socket_select_interrupter::~socket_select_interrupter()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1615491"></a>

## boost::asio::detail::socket_select_interrupter::recreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_select_interrupter.hpp, строка 44 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::socket_select_interrupter::recreate()
```

Комментарий исходника

```
Recreate the interrupter's descriptors. Used after a fork.
```

<a id="sym-1615492"></a>

## boost::asio::detail::socket_select_interrupter::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_select_interrupter.hpp, строка 47 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::socket_select_interrupter::interrupt()
```

Комментарий исходника

```
Interrupt the select call.
```

<a id="sym-1615493"></a>

## boost::asio::detail::socket_select_interrupter::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_select_interrupter.hpp, строка 50 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::socket_select_interrupter::reset()
```

Комментарий исходника

```
Reset the select interrupter. Returns true if the reset was successful.
```

<a id="sym-1615494"></a>

## boost::asio::detail::socket_select_interrupter::read_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_select_interrupter.hpp, строка 53 · function

```
socket_type boost::asio::detail::socket_select_interrupter::read_descriptor() const
```

AST · строки 53–56

```
55 Возвращает read_descriptor_
```

<a id="sym-1615495"></a>

## boost::asio::detail::socket_select_interrupter::open_descriptors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_select_interrupter.hpp, строка 60 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::socket_select_interrupter::open_descriptors()
```

Комментарий исходника

```
Open the descriptors. Throws on error.
```

<a id="sym-1615496"></a>

## boost::asio::detail::socket_select_interrupter::close_descriptors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/socket_select_interrupter.hpp, строка 63 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::socket_select_interrupter::close_descriptors()
```

Комментарий исходника

```
Close the descriptors.
```

<a id="sym-1615497"></a>

## boost::asio::detail::std_event::std_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_event.hpp, строка 35 · function

```
boost::asio::detail::std_event::std_event()
```

AST · строки 35–38

```
36 Инициализирует — : state_(0)
37 Пустое тело функции.
```

<a id="sym-1615498"></a>

## boost::asio::detail::std_event::~std_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_event.hpp, строка 41 · function

```
boost::asio::detail::std_event::~std_event()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1615499"></a>

## boost::asio::detail::std_event::signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_event.hpp, строка 47 · function

```
void boost::asio::detail::std_event::signal(Lock & lock)
```

Передаёт управление this->signal_all с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает this->signal_all(lock)
```

<a id="sym-1615500"></a>

## boost::asio::detail::std_event::signal_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_event.hpp, строка 54 · function

```
void boost::asio::detail::std_event::signal_all(Lock & lock)
```

AST · строки 54–60

```
56 Вызывает BOOST_ASIO_ASSERT(lock.locked())
57 Операция — (void)lock
58 Обновляет state_ операцией |= с 1
59 Вызывает cond_.notify_all()
```

<a id="sym-1615501"></a>

## boost::asio::detail::std_event::unlock_and_signal_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_event.hpp, строка 64 · function

```
void boost::asio::detail::std_event::unlock_and_signal_one(Lock & lock)
```

AST · строки 64–72

```
66 Вызывает BOOST_ASIO_ASSERT(lock.locked())
67 Обновляет state_ операцией |= с 1
68 Объявляет — bool have_waiters = (state_ > 1);
69 Вызывает lock.unlock()
70 Если (have_waiters)
71   Вызывает cond_.notify_one()
```

<a id="sym-1615502"></a>

## boost::asio::detail::std_event::unlock_and_signal_one_for_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_event.hpp, строка 76 · function

```
void boost::asio::detail::std_event::unlock_and_signal_one_for_destruction(Lock & lock)
```

AST · строки 76–84

```
78 Вызывает BOOST_ASIO_ASSERT(lock.locked())
79 Обновляет state_ операцией |= с 1
80 Объявляет — bool have_waiters = (state_ > 1);
81 Если (have_waiters)
82   Вызывает cond_.notify_one()
83 Вызывает lock.unlock()
```

<a id="sym-1615503"></a>

## boost::asio::detail::std_event::maybe_unlock_and_signal_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_event.hpp, строка 88 · function

```
bool boost::asio::detail::std_event::maybe_unlock_and_signal_one(Lock & lock)
```

AST · строки 88–99

```
90 Вызывает BOOST_ASIO_ASSERT(lock.locked())
91 Обновляет state_ операцией |= с 1
92 Если (state_ > 1)
94   Вызывает lock.unlock()
95   Вызывает cond_.notify_one()
96   Возвращает true
98 Возвращает false
```

<a id="sym-1615504"></a>

## boost::asio::detail::std_event::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_event.hpp, строка 103 · function

```
void boost::asio::detail::std_event::clear(Lock & lock)
```

AST · строки 103–108

```
105 Вызывает BOOST_ASIO_ASSERT(lock.locked())
106 Операция — (void)lock
107 Обновляет state_ операцией &= с ~std::size_t(1)
```

<a id="sym-1615505"></a>

## boost::asio::detail::std_event::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_event.hpp, строка 112 · function

```
void boost::asio::detail::std_event::wait(Lock & lock)
```

AST · строки 112–121

```
114 Вызывает BOOST_ASIO_ASSERT(lock.locked())
115 Объявляет — unique_lock_adapter u_lock(lock);
116 Цикл с условием — while ((state_ & 1) == 0)
118   Объявляет — waiter w(state_);
119   Вызывает cond_.wait(u_lock.unique_lock_)
```

<a id="sym-1615506"></a>

## boost::asio::detail::std_event::wait_for_usec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_event.hpp, строка 125 · function

```
bool boost::asio::detail::std_event::wait_for_usec(Lock & lock,long usec)
```

AST · строки 125–135

```
127 Вызывает BOOST_ASIO_ASSERT(lock.locked())
128 Объявляет — unique_lock_adapter u_lock(lock);
129 Если ((state_ & 1) == 0)
131   Объявляет — waiter w(state_);
132   Вызывает cond_.wait_for(u_lock.unique_lock_, std::chrono::microseconds(usec))
134 Возвращает (state_ & 1) != 0
```

<a id="sym-1615507"></a>

## boost::asio::detail::std_event::unique_lock_adapter::unique_lock_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_event.hpp, строка 143 · function

```
boost::asio::detail::std_event::unique_lock_adapter::unique_lock_adapter(Lock & lock)
```

AST · строки 143–146

```
144 Инициализирует — : unique_lock_(lock.mutex().mutex_, std::adopt_lock)
145 Пустое тело функции.
```

<a id="sym-1615508"></a>

## boost::asio::detail::std_event::unique_lock_adapter::~unique_lock_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_event.hpp, строка 148 · function

```
boost::asio::detail::std_event::unique_lock_adapter::~unique_lock_adapter()
```

Передаёт управление unique_lock_.release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает unique_lock_.release()
```

<a id="sym-1615509"></a>

## boost::asio::detail::std_event::waiter::waiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_event.hpp, строка 160 · function

```
boost::asio::detail::std_event::waiter::waiter(std::size_t & state)
```

AST · строки 160–164

```
161 Инициализирует — : state_(state)
163 Обновляет state_ операцией += с 2
```

<a id="sym-1615510"></a>

## boost::asio::detail::std_event::waiter::~waiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_event.hpp, строка 166 · function

```
boost::asio::detail::std_event::waiter::~waiter()
```

AST · строки 166–169

```
168 Обновляет state_ операцией -= с 2
```

<a id="sym-1615511"></a>

## boost::asio::detail::std_fenced_block::std_fenced_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_fenced_block.hpp, строка 36 · function

```
boost::asio::detail::std_fenced_block::std_fenced_block(half_t)
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1615512"></a>

## boost::asio::detail::std_fenced_block::std_fenced_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_fenced_block.hpp, строка 41 · function

```
boost::asio::detail::std_fenced_block::std_fenced_block(full_t)
```

Передаёт управление std::atomic_thread_fence с аргументами std::memory_order_acquire. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает std::atomic_thread_fence(std::memory_order_acquire)
```

<a id="sym-1615513"></a>

## boost::asio::detail::std_fenced_block::~std_fenced_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_fenced_block.hpp, строка 47 · function

```
boost::asio::detail::std_fenced_block::~std_fenced_block()
```

Передаёт управление std::atomic_thread_fence с аргументами std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает std::atomic_thread_fence(std::memory_order_release)
```

<a id="sym-1615514"></a>

## boost::asio::detail::std_global_impl::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_global.hpp, строка 32 · function

```
void boost::asio::detail::std_global_impl::do_init()
```

AST · строки 32–35

```
34 Записывает в instance_.ptr_ значение new T
```

<a id="sym-1615515"></a>

## boost::asio::detail::std_global_impl::~std_global_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_global.hpp, строка 38 · function

```
boost::asio::detail::std_global_impl::~std_global_impl()
```

AST · строки 38–41

```
40 Операция — delete ptr_
```

<a id="sym-1615516"></a>

## boost::asio::detail::std_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_global.hpp, строка 55 · function

```
T & boost::asio::detail::std_global()
```

Границы Ctags · строки 55–59

```
57 Вызывает std::call_once(std_global_impl<T>::init_once_, &std_global_impl<T>::do_init)
58 Возвращает *std_global_impl<T>::instance_.ptr_
```

<a id="sym-1615517"></a>

## boost::asio::detail::std_mutex::std_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_mutex.hpp, строка 38 · function

```
boost::asio::detail::std_mutex::std_mutex()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1615518"></a>

## boost::asio::detail::std_mutex::~std_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_mutex.hpp, строка 43 · function

```
boost::asio::detail::std_mutex::~std_mutex()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1615519"></a>

## boost::asio::detail::std_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_mutex.hpp, строка 48 · function

```
bool boost::asio::detail::std_mutex::try_lock()
```

Возвращает результат mutex_.try_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает mutex_.try_lock()
```

<a id="sym-1615520"></a>

## boost::asio::detail::std_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_mutex.hpp, строка 54 · function

```
void boost::asio::detail::std_mutex::lock()
```

Передаёт управление mutex_.lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает mutex_.lock()
```

<a id="sym-1615521"></a>

## boost::asio::detail::std_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_mutex.hpp, строка 60 · function

```
void boost::asio::detail::std_mutex::unlock()
```

Передаёт управление mutex_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает mutex_.unlock()
```

<a id="sym-1615522"></a>

## boost::asio::detail::std_static_mutex::std_static_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_static_mutex.hpp, строка 38 · function

```
boost::asio::detail::std_static_mutex::std_static_mutex(int)
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1615523"></a>

## boost::asio::detail::std_static_mutex::~std_static_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_static_mutex.hpp, строка 43 · function

```
boost::asio::detail::std_static_mutex::~std_static_mutex()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1615524"></a>

## boost::asio::detail::std_static_mutex::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_static_mutex.hpp, строка 48 · function

```
void boost::asio::detail::std_static_mutex::init()
```

AST · строки 48–51

```
49 Пустое тело функции.
```

<a id="sym-1615525"></a>

## boost::asio::detail::std_static_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_static_mutex.hpp, строка 54 · function

```
void boost::asio::detail::std_static_mutex::lock()
```

Передаёт управление mutex_.lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает mutex_.lock()
```

<a id="sym-1615526"></a>

## boost::asio::detail::std_static_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_static_mutex.hpp, строка 60 · function

```
void boost::asio::detail::std_static_mutex::unlock()
```

Передаёт управление mutex_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает mutex_.unlock()
```

<a id="sym-1615527"></a>

## boost::asio::detail::std_thread::std_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_thread.hpp, строка 34 · function

```
boost::asio::detail::std_thread::std_thread(Function f,unsigned int=0)
```

AST · строки 34–37

```
35 Инициализирует — : thread_(f)
36 Пустое тело функции.
```

<a id="sym-1615528"></a>

## boost::asio::detail::std_thread::~std_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_thread.hpp, строка 40 · function

```
boost::asio::detail::std_thread::~std_thread()
```

Передаёт управление join без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает join()
```

<a id="sym-1615529"></a>

## boost::asio::detail::std_thread::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_thread.hpp, строка 46 · function

```
void boost::asio::detail::std_thread::join()
```

AST · строки 46–50

```
48 Если (thread_.joinable())
49   Вызывает thread_.join()
```

<a id="sym-1615530"></a>

## boost::asio::detail::std_thread::hardware_concurrency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/std_thread.hpp, строка 53 · function

```
std::size_t boost::asio::detail::std_thread::hardware_concurrency()
```

Возвращает результат std::thread::hardware_concurrency без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает std::thread::hardware_concurrency()
```

<a id="sym-1615531"></a>

## boost::asio::detail::strand_executor_service::strand_impl::~strand_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_executor_service.hpp, строка 45 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::strand_executor_service::strand_impl::~strand_impl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1615532"></a>

## boost::asio::detail::strand_executor_service::strand_executor_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_executor_service.hpp, строка 83 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::strand_executor_service::strand_executor_service(execution_context & context)
```

Комментарий исходника

```
Construct a new strand service for the specified context.
```

<a id="sym-1615533"></a>

## boost::asio::detail::strand_executor_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_executor_service.hpp, строка 86 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::strand_executor_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1615534"></a>

## boost::asio::detail::strand_executor_service::create_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_executor_service.hpp, строка 89 · prototype

```
BOOST_ASIO_DECL implementation_type boost::asio::detail::strand_executor_service::create_implementation()
```

Комментарий исходника

```
Create a new strand_executor implementation.
```

<a id="sym-1615535"></a>

## boost::asio::detail::strand_executor_service::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_executor_service.hpp, строка 93 · prototype

```
void boost::asio::detail::strand_executor_service::execute(const implementation_type & impl,Executor & ex,Function && function,enable_if_t<can_query<Executor,execution::allocator_t<void>>::value> * =0)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614194)

Комментарий исходника

```
Request invocation of the given function.
```

<a id="sym-1615536"></a>

## boost::asio::detail::strand_executor_service::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_executor_service.hpp, строка 101 · prototype

```
void boost::asio::detail::strand_executor_service::execute(const implementation_type & impl,Executor & ex,Function && function,enable_if_t<!can_query<Executor,execution::allocator_t<void>>::value> * =0)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614195)

Комментарий исходника

```
Request invocation of the given function.
```

<a id="sym-1615537"></a>

## boost::asio::detail::strand_executor_service::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_executor_service.hpp, строка 109 · prototype

```
void boost::asio::detail::strand_executor_service::dispatch(const implementation_type & impl,Executor & ex,Function && function,const Allocator & a)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614197)

Комментарий исходника

```
Request invocation of the given function.
```

<a id="sym-1615538"></a>

## boost::asio::detail::strand_executor_service::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_executor_service.hpp, строка 114 · prototype

```
void boost::asio::detail::strand_executor_service::post(const implementation_type & impl,Executor & ex,Function && function,const Allocator & a)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614198)

Комментарий исходника

```
Request invocation of the given function and return immediately.
```

<a id="sym-1615539"></a>

## boost::asio::detail::strand_executor_service::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_executor_service.hpp, строка 119 · prototype

```
void boost::asio::detail::strand_executor_service::defer(const implementation_type & impl,Executor & ex,Function && function,const Allocator & a)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614199)

Комментарий исходника

```
Request invocation of the given function and return immediately.
```

<a id="sym-1615540"></a>

## boost::asio::detail::strand_executor_service::running_in_this_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_executor_service.hpp, строка 123 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::strand_executor_service::running_in_this_thread(const implementation_type & impl)
```

Комментарий исходника

```
Determine whether the strand is running in the current thread.
```

<a id="sym-1615541"></a>

## boost::asio::detail::strand_executor_service::enqueue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_executor_service.hpp, строка 132 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::strand_executor_service::enqueue(const implementation_type & impl,scheduler_operation * op)
```

Комментарий исходника

```
Adds a function to the strand. Returns true if it acquires the lock.
```

<a id="sym-1615542"></a>

## boost::asio::detail::strand_executor_service::push_waiting_to_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_executor_service.hpp, строка 137 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::strand_executor_service::push_waiting_to_ready(implementation_type & impl)
```

Комментарий исходника

```
Transfers waiting handlers to the ready queue. Returns true if one or more
handlers were transferred.
```

<a id="sym-1615543"></a>

## boost::asio::detail::strand_executor_service::run_ready_handlers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_executor_service.hpp, строка 140 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::strand_executor_service::run_ready_handlers(implementation_type & impl)
```

Комментарий исходника

```
Invokes all ready-to-run handlers.
```

<a id="sym-1615544"></a>

## boost::asio::detail::strand_executor_service::do_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_executor_service.hpp, строка 144 · prototype

```
void boost::asio::detail::strand_executor_service::do_execute(const implementation_type & impl,Executor & ex,Function && function,const Allocator & a)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614196)

Комментарий исходника

```
Helper function to request invocation of the given function.
```

<a id="sym-1615545"></a>

## boost::asio::detail::strand_service::strand_impl::strand_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_service.hpp, строка 49 · prototype

```
boost::asio::detail::strand_service::strand_impl::strand_impl()
```

[Разбор связанной реализации](symbols-1615.md#sym-1614208)

<a id="sym-1615546"></a>

## boost::asio::detail::strand_service::strand_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_service.hpp, строка 79 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::strand_service::strand_service(boost::asio::io_context & io_context)
```

Комментарий исходника

```
Construct a new strand service for the specified io_context.
```

<a id="sym-1615547"></a>

## boost::asio::detail::strand_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_service.hpp, строка 82 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::strand_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1615548"></a>

## boost::asio::detail::strand_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_service.hpp, строка 85 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::strand_service::construct(implementation_type & impl)
```

Комментарий исходника

```
Construct a new strand implementation.
```

<a id="sym-1615549"></a>

## boost::asio::detail::strand_service::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_service.hpp, строка 89 · prototype

```
void boost::asio::detail::strand_service::dispatch(implementation_type & impl,Handler & handler)
```

Комментарий исходника

```
Request the io_context to invoke the given handler.
```

<a id="sym-1615550"></a>

## boost::asio::detail::strand_service::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_service.hpp, строка 93 · prototype

```
void boost::asio::detail::strand_service::post(implementation_type & impl,Handler & handler)
```

Комментарий исходника

```
Request the io_context to invoke the given handler and return immediately.
```

<a id="sym-1615551"></a>

## boost::asio::detail::strand_service::running_in_this_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_service.hpp, строка 96 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::strand_service::running_in_this_thread(const implementation_type & impl) const
```

Комментарий исходника

```
Determine whether the strand is running in the current thread.
```

<a id="sym-1615552"></a>

## boost::asio::detail::strand_service::do_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_service.hpp, строка 101 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::strand_service::do_dispatch(implementation_type & impl,operation * op)
```

Комментарий исходника

```
Helper function to dispatch a handler.
```

<a id="sym-1615553"></a>

## boost::asio::detail::strand_service::do_post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_service.hpp, строка 104 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::strand_service::do_post(implementation_type & impl,operation * op,bool is_continuation)
```

Комментарий исходника

```
Helper function to post a handler.
```

<a id="sym-1615554"></a>

## boost::asio::detail::strand_service::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/strand_service.hpp, строка 107 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::strand_service::do_complete(void * owner,operation * base,const boost::system::error_code & ec,std::size_t bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615555"></a>

## boost::asio::detail::thread_context::top_of_thread_call_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/thread_context.hpp, строка 36 · prototype

```
BOOST_ASIO_DECL thread_info_base * boost::asio::detail::thread_context::top_of_thread_call_stack()
```

Комментарий исходника

```
Obtain a pointer to the top of the thread call stack. Returns null when
not running inside a thread context.
```

<a id="sym-1615556"></a>

## boost::asio::detail::thread_group::thread_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/thread_group.hpp, строка 32 · function

```
boost::asio::detail::thread_group::thread_group()
```

AST · строки 32–35

```
33 Инициализирует — : first_(0)
34 Пустое тело функции.
```

<a id="sym-1615557"></a>

## boost::asio::detail::thread_group::~thread_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/thread_group.hpp, строка 38 · function

```
boost::asio::detail::thread_group::~thread_group()
```

Передаёт управление join без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает join()
```

<a id="sym-1615558"></a>

## boost::asio::detail::thread_group::create_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/thread_group.hpp, строка 45 · function

```
void boost::asio::detail::thread_group::create_thread(Function f)
```

AST · строки 45–48

```
47 Записывает в first_ значение new item(f, first_)
```

<a id="sym-1615559"></a>

## boost::asio::detail::thread_group::create_threads

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/thread_group.hpp, строка 52 · function

```
void boost::asio::detail::thread_group::create_threads(Function f,std::size_t num_threads)
```

AST · строки 52–56

```
54 Цикл — for (std::size_t i = 0; i < num_threads; ++i)
55   Вызывает create_thread(f)
```

<a id="sym-1615560"></a>

## boost::asio::detail::thread_group::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/thread_group.hpp, строка 59 · function

```
void boost::asio::detail::thread_group::join()
```

AST · строки 59–68

```
61 Цикл с условием — while (first_)
63   Вызывает first_->thread_.join()
64   Объявляет — item* tmp = first_;
65   Записывает в first_ значение first_->next_
66   Операция — delete tmp
```

<a id="sym-1615561"></a>

## boost::asio::detail::thread_group::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/thread_group.hpp, строка 71 · function

```
bool boost::asio::detail::thread_group::empty() const
```

Результат определяет оператор == для левого операнда first_ и правого операнда 0.

AST · строки 71–74

```
73 Возвращает first_ == 0
```

<a id="sym-1615562"></a>

## boost::asio::detail::thread_group::item::item

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/thread_group.hpp, строка 81 · function

```
boost::asio::detail::thread_group::item::item(Function f,item * next)
```

AST · строки 81–85

```
82 Инициализирует — : thread_(f), next_(next)
84 Пустое тело функции.
```

<a id="sym-1615563"></a>

## boost::asio::detail::thread_info_base::thread_info_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/thread_info_base.hpp, строка 105 · function

```
boost::asio::detail::thread_info_base::thread_info_base()
```

Границы Ctags · строки 105–112

```
110 Цикл — for (int i = 0; i < max_mem_index; ++i)
111   Записывает в reusable_memory_[i] значение 0
```

<a id="sym-1615564"></a>

## boost::asio::detail::thread_info_base::~thread_info_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/thread_info_base.hpp, строка 114 · function

```
boost::asio::detail::thread_info_base::~thread_info_base()
```

AST · строки 114–124

```
116 Цикл — for (int i = 0; i < max_mem_index; ++i)
121   Если (reusable_memory_[i])
122     Вызывает aligned_delete(reusable_memory_[i])
```

<a id="sym-1615565"></a>

## boost::asio::detail::thread_info_base::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/thread_info_base.hpp, строка 126 · function

```
void * boost::asio::detail::thread_info_base::allocate(thread_info_base * this_thread,std::size_t size,std::size_t align=BOOST_ASIO_DEFAULT_ALIGN)
```

AST · строки 126–130

```
129 Возвращает allocate(default_tag(), this_thread, size, align)
```

<a id="sym-1615566"></a>

## boost::asio::detail::thread_info_base::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/thread_info_base.hpp, строка 132 · function

```
void boost::asio::detail::thread_info_base::deallocate(thread_info_base * this_thread,void * pointer,std::size_t size)
```

AST · строки 132–136

```
135 Вызывает deallocate(default_tag(), this_thread, pointer, size)
```

<a id="sym-1615567"></a>

## boost::asio::detail::thread_info_base::allocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/thread_info_base.hpp, строка 139 · function

```
void * boost::asio::detail::thread_info_base::allocate(Purpose,thread_info_base * this_thread,std::size_t size,std::size_t align=BOOST_ASIO_DEFAULT_ALIGN)
```

AST · строки 139–180

```
142 Объявляет — std::size_t chunks = (size + chunk_size - 1) / chunk_size;
144 Если (this_thread)
146   Цикл — for (int mem_index = Purpose::begin_mem_index; mem_index < Purpose::end_mem_index; ++mem_index)
149     Если (this_thread->reusable_memory_[mem_index])
151       Объявляет — void* const pointer = this_thread->reusable_memory_[mem_index];
152       Объявляет — unsigned char* const mem = static_cast<unsigned char*>(pointer);
153       Если (static_cast<std::size_t>(mem[0]) >= chunks && reinterpret_cast<std::size_t>(pointer) % align == 0)
156         Записывает в this_thread->reusable_memory_[mem_index] значение 0
157         Записывает в mem[size] значение mem[0]
158         Возвращает pointer
163   Цикл — for (int mem_index = Purpose::begin_mem_index; mem_index < Purpose::end_mem_index; ++mem_index)
166     Если (this_thread->reusable_memory_[mem_index])
168       Объявляет — void* const pointer = this_thread->reusable_memory_[mem_index];
169       Записывает в this_thread->reusable_memory_[mem_index] значение 0
170       Вызывает aligned_delete(pointer)
171       Выходит из ближайшего цикла или switch — break;
176 Объявляет — void* const pointer = aligned_new(align, chunks * chunk_size + 1);
177 Объявляет — unsigned char* const mem = static_cast<unsigned char*>(pointer);
178 Записывает в mem[size] значение (chunks <= UCHAR_MAX) ? static_cast<unsigned char>(chunks) : 0
179 Возвращает pointer
```

<a id="sym-1615568"></a>

## boost::asio::detail::thread_info_base::deallocate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/thread_info_base.hpp, строка 183 · function

```
void boost::asio::detail::thread_info_base::deallocate(Purpose,thread_info_base * this_thread,void * pointer,std::size_t size)
```

AST · строки 183–205

```
186 Если (size <= chunk_size * UCHAR_MAX)
188   Если (this_thread)
190     Цикл — for (int mem_index = Purpose::begin_mem_index; mem_index < Purpose::end_mem_index; ++mem_index)
193       Если (this_thread->reusable_memory_[mem_index] == 0)
195         Объявляет — unsigned char* const mem = static_cast<unsigned char*>(pointer);
196         Записывает в mem[0] значение mem[size]
197         Записывает в this_thread->reusable_memory_[mem_index] значение pointer
198         Завершает вызов без значения
204 Вызывает aligned_delete(pointer)
```

<a id="sym-1615569"></a>

## boost::asio::detail::thread_info_base::capture_current_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/thread_info_base.hpp, строка 207 · function

```
void boost::asio::detail::thread_info_base::capture_current_exception()
```

AST · строки 207–226

```
209 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
210   Выбор ветви — switch (has_pending_exception_)
212     Ветка 0
213       Записывает в has_pending_exception_ значение 1
214       Записывает в pending_exception_ значение std::current_exception()
215       Выходит из ближайшего цикла или switch — break;
216     Ветка 1
217       Записывает в has_pending_exception_ значение 2
218       Записывает в pending_exception_ значение std::make_exception_ptr<multiple_exceptions>( multiple_exceptions(pending_exception_))
221       Выходит из ближайшего цикла или switch — break;
222     Ветка default
223       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1615570"></a>

## boost::asio::detail::thread_info_base::rethrow_pending_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/thread_info_base.hpp, строка 228 · function

```
void boost::asio::detail::thread_info_base::rethrow_pending_exception()
```

AST · строки 228–240

```
230 Ветка препроцессора — #if !defined(BOOST_ASIO_NO_EXCEPTIONS)
231   Если (has_pending_exception_ > 0)
233     Записывает в has_pending_exception_ значение 0
234     Объявляет — std::exception_ptr ex( static_cast<std::exception_ptr&&>( pending_exception_));
237     Вызывает std::rethrow_exception(ex)
```

<a id="sym-1615571"></a>

## boost::asio::detail::do_throw_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/throw_error.hpp, строка 28 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::do_throw_error(const boost::system::error_code & err BOOST_ASIO_SOURCE_LOCATION_PARAM)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 42](symbols-1616.md#sym-1615573) · [строка 51](symbols-1616.md#sym-1615574)

<a id="sym-1615572"></a>

## boost::asio::detail::do_throw_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/throw_error.hpp, строка 32 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::do_throw_error(const boost::system::error_code & err,const char * location BOOST_ASIO_SOURCE_LOCATION_PARAM)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 42](symbols-1616.md#sym-1615573) · [строка 51](symbols-1616.md#sym-1615574)

<a id="sym-1615573"></a>

## boost::asio::detail::throw_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/throw_error.hpp, строка 37 · function

```
void boost::asio::detail::throw_error(const boost::system::error_code & err BOOST_ASIO_SOURCE_LOCATION_DEFAULTED_PARAM)
```

AST с фрагментами · строки 37–43

```
41 Если (err)
42   Вызывает do_throw_error(err BOOST_ASIO_SOURCE_LOCATION_ARG)
```

<a id="sym-1615574"></a>

## boost::asio::detail::throw_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/throw_error.hpp, строка 45 · function

```
void boost::asio::detail::throw_error(const boost::system::error_code & err,const char * location BOOST_ASIO_SOURCE_LOCATION_DEFAULTED_PARAM)
```

AST с фрагментами · строки 45–52

```
50 Если (err)
51   Вызывает do_throw_error(err, location BOOST_ASIO_SOURCE_LOCATION_ARG)
```

<a id="sym-1615575"></a>

## boost::asio::detail::timed_cancel_op::BOOST_ASIO_DEFINE_TAGGED_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 47 · prototype

```
boost::asio::detail::timed_cancel_op::BOOST_ASIO_DEFINE_TAGGED_HANDLER_PTR(thread_info_base::timed_cancel_tag,timed_cancel_op)
```

[Одноимённые определения макроса](macros.md#macro-49)

<a id="sym-1615576"></a>

## boost::asio::detail::timed_cancel_op::timed_cancel_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 50 · function

```
boost::asio::detail::timed_cancel_op::timed_cancel_op(Handler & handler,Timer timer,cancellation_type_t cancel_type)
```

AST · строки 50–60

```
52 Инициализирует — : ref_count_(2), handler_(static_cast<Handler&&>(handler)), timer_(static_cast<Timer&&>(timer)), cancellation_type_(cancel_type), cancel_proxy_(nullptr), has_payload_(false), has_pending_timer_wait_(true)
59 Пустое тело функции.
```

<a id="sym-1615577"></a>

## boost::asio::detail::timed_cancel_op::~timed_cancel_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 62 · function

```
boost::asio::detail::timed_cancel_op::~timed_cancel_op()
```

AST · строки 62–66

```
64 Если (has_payload_)
65   Вызывает payload_storage_.payload_.~payload_type()
```

<a id="sym-1615578"></a>

## boost::asio::detail::timed_cancel_op::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 68 · function

```
cancellation_slot boost::asio::detail::timed_cancel_op::get_cancellation_slot()
```

Возвращает результат cancellation_signal_.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает cancellation_signal_.slot()
```

<a id="sym-1615579"></a>

## boost::asio::detail::timed_cancel_op::start

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 74 · function

```
void boost::asio::detail::timed_cancel_op::start(Initiation && initiation,Args &&...args)
```

AST · строки 74–94

```
76 Операция — using op_handler_type = timed_cancel_op_handler<timed_cancel_op, Signatures...>;
78 Объявляет — op_handler_type op_handler(this);
80 Операция — using timer_handler_type = timed_cancel_timer_handler<timed_cancel_op>;
82 Объявляет — timer_handler_type timer_handler(this);
84 Объявляет — associated_cancellation_slot_t<Handler> slot = (get_associated_cancellation_slot)(handler_);
86 Если (slot.is_connected())
87   Записывает в cancel_proxy_ значение &slot.template emplace<cancel_proxy>(this)
89 Вызывает timer_.async_wait(static_cast<timer_handler_type&&>(timer_handler))
90 Вызывает async_initiate<op_handler_type, Signatures...>( static_cast<Initiation&&>(initiation), static_cast<op_handler_type&>(op_handler), static_cast<Args&&>(args)...)
```

<a id="sym-1615580"></a>

## boost::asio::detail::timed_cancel_op::handle_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 97 · function

```
void boost::asio::detail::timed_cancel_op::handle_op(Message && message)
```

AST · строки 97–115

```
99 Если (cancel_proxy_)
100   Записывает в cancel_proxy_->op_ значение nullptr
102 Операция — new (&payload_storage_.payload_) payload_type( static_cast<Message&&>(message))
104 Записывает в has_payload_ значение true
106 Если (has_pending_timer_wait_)
108   Вызывает timer_.cancel()
109   Вызывает release()
111 Иначе
113   Вызывает complete()
```

<a id="sym-1615581"></a>

## boost::asio::detail::timed_cancel_op::handle_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 117 · function

```
void boost::asio::detail::timed_cancel_op::handle_timer()
```

AST · строки 117–130

```
119 Записывает в has_pending_timer_wait_ значение false
121 Если (has_payload_)
123   Вызывает complete()
125 Иначе
127   Вызывает cancellation_signal_.emit(cancellation_type_)
128   Вызывает release()
```

<a id="sym-1615582"></a>

## boost::asio::detail::timed_cancel_op::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 132 · function

```
void boost::asio::detail::timed_cancel_op::release()
```

AST · строки 132–141

```
134 Если (--ref_count_ == 0)
136   Объявляет — ptr p = { boost::asio::detail::addressof(handler_), this, this };
137   Объявляет — Handler handler(static_cast<Handler&&>(handler_));
138   Записывает в p.h значение boost::asio::detail::addressof(handler)
139   Вызывает p.reset()
```

<a id="sym-1615583"></a>

## boost::asio::detail::timed_cancel_op::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 143 · function

```
void boost::asio::detail::timed_cancel_op::complete()
```

AST · строки 143–154

```
145 Если (--ref_count_ == 0)
147   Объявляет — ptr p = { boost::asio::detail::addressof(handler_), this, this };
148   Объявляет — completion_payload_handler<payload_type, Handler> handler( static_cast<payload_type&&>(payload_storage_.payload_), handler_);
150   Записывает в p.h значение boost::asio::detail::addressof(handler.handler())
151   Вызывает p.reset()
152   Вызывает handler()
```

<a id="sym-1615584"></a>

## boost::asio::detail::timed_cancel_op::cancel_proxy::cancel_proxy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 161 · function

```
boost::asio::detail::timed_cancel_op::cancel_proxy::cancel_proxy(timed_cancel_op * op)
```

AST · строки 161–164

```
162 Инициализирует — : op_(op)
163 Пустое тело функции.
```

<a id="sym-1615585"></a>

## boost::asio::detail::timed_cancel_op::cancel_proxy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 166 · function

```
void boost::asio::detail::timed_cancel_op::cancel_proxy::operator ()(cancellation_type_t type)
```

AST · строки 166–170

```
168 Если (op_)
169   Вызывает op_->cancellation_signal_.emit(type)
```

<a id="sym-1615586"></a>

## boost::asio::detail::timed_cancel_op::payload_storage::payload_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 194 · function

```
boost::asio::detail::timed_cancel_op::payload_storage::payload_storage()
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-1615587"></a>

## boost::asio::detail::timed_cancel_op::payload_storage::~payload_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 195 · function

```
boost::asio::detail::timed_cancel_op::payload_storage::~payload_storage()
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-1615588"></a>

## boost::asio::detail::timed_cancel_op_handler::timed_cancel_op_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 214 · function

```
boost::asio::detail::timed_cancel_op_handler::timed_cancel_op_handler(Op * op)
```

AST · строки 214–217

```
215 Инициализирует — : op_(op)
216 Пустое тело функции.
```

<a id="sym-1615589"></a>

## boost::asio::detail::timed_cancel_op_handler::timed_cancel_op_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 219 · function

```
boost::asio::detail::timed_cancel_op_handler::timed_cancel_op_handler(timed_cancel_op_handler && other)
```

AST · строки 219–223

```
220 Инициализирует — : op_(other.op_)
222 Записывает в other.op_ значение nullptr
```

<a id="sym-1615590"></a>

## boost::asio::detail::timed_cancel_op_handler::~timed_cancel_op_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 225 · function

```
boost::asio::detail::timed_cancel_op_handler::~timed_cancel_op_handler()
```

AST · строки 225–229

```
227 Если (op_)
228   Вызывает op_->release()
```

<a id="sym-1615591"></a>

## boost::asio::detail::timed_cancel_op_handler::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 231 · function

```
cancellation_slot_type boost::asio::detail::timed_cancel_op_handler::get_cancellation_slot() const
```

Возвращает результат op_->get_cancellation_slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает op_->get_cancellation_slot()
```

<a id="sym-1615592"></a>

## boost::asio::detail::timed_cancel_op_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 239 · function

```
enable_if_t<is_constructible<completion_message<R (Args...)>,int,Args2...>::value> boost::asio::detail::timed_cancel_op_handler::operator ()(Args2 &&...args)
```

AST · строки 239–245

```
241 Объявляет — Op* op = op_;
242 Записывает в op_ значение nullptr
243 Операция — typedef completion_message<R(Args...)> message_type;
244 Вызывает op->handle_op(message_type(0, static_cast<Args2&&>(args)...))
```

<a id="sym-1615593"></a>

## boost::asio::detail::timed_cancel_op_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 262 · function

```
enable_if_t<is_constructible<completion_message<R (Args...)>,int,Args2...>::value> boost::asio::detail::timed_cancel_op_handler::operator ()(Args2 &&...args)
```

AST · строки 262–268

```
264 Объявляет — Op* op = this->op_;
265 Записывает в this->op_ значение nullptr
266 Операция — typedef completion_message<R(Args...)> message_type;
267 Вызывает op->handle_op(message_type(0, static_cast<Args2&&>(args)...))
```

<a id="sym-1615594"></a>

## boost::asio::detail::timed_cancel_timer_handler::timed_cancel_timer_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 277 · function

```
boost::asio::detail::timed_cancel_timer_handler::timed_cancel_timer_handler(Op * op)
```

AST · строки 277–280

```
278 Инициализирует — : op_(op)
279 Пустое тело функции.
```

<a id="sym-1615595"></a>

## boost::asio::detail::timed_cancel_timer_handler::timed_cancel_timer_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 282 · function

```
boost::asio::detail::timed_cancel_timer_handler::timed_cancel_timer_handler(timed_cancel_timer_handler && other)
```

AST · строки 282–286

```
283 Инициализирует — : op_(other.op_)
285 Записывает в other.op_ значение nullptr
```

<a id="sym-1615596"></a>

## boost::asio::detail::timed_cancel_timer_handler::~timed_cancel_timer_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 288 · function

```
boost::asio::detail::timed_cancel_timer_handler::~timed_cancel_timer_handler()
```

AST · строки 288–292

```
290 Если (op_)
291   Вызывает op_->release()
```

<a id="sym-1615597"></a>

## boost::asio::detail::timed_cancel_timer_handler::get_cancellation_slot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 294 · function

```
cancellation_slot_type boost::asio::detail::timed_cancel_timer_handler::get_cancellation_slot() const
```

Возвращает результат cancellation_slot_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает cancellation_slot_type()
```

<a id="sym-1615598"></a>

## boost::asio::detail::timed_cancel_timer_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 299 · function

```
void boost::asio::detail::timed_cancel_timer_handler::operator ()(const boost::system::error_code &)
```

AST · строки 299–304

```
301 Объявляет — Op* op = op_;
302 Записывает в op_ значение nullptr
303 Вызывает op->handle_timer()
```

<a id="sym-1615599"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 319 · function

```
Associator<typename Op::handler_type,DefaultCandidate>::type boost::asio::associator::get(const detail::timed_cancel_op_handler<Op,Signatures...> & h)
```

AST · строки 319–323

```
321 Возвращает Associator<typename Op::handler_type, DefaultCandidate>::get( h.op_->handler_)
```

<a id="sym-1615600"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 325 · function

```
auto boost::asio::associator::get(const detail::timed_cancel_op_handler<Op,Signatures...> & h,const DefaultCandidate & c)
```

AST · строки 325–332

```
330 Возвращает Associator<typename Op::handler_type, DefaultCandidate>::get( h.op_->handler_, c)
```

<a id="sym-1615601"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 342 · function

```
Associator<typename Op::handler_type,DefaultCandidate>::type boost::asio::associator::get(const detail::timed_cancel_timer_handler<Op> & h)
```

AST · строки 342–346

```
344 Возвращает Associator<typename Op::handler_type, DefaultCandidate>::get( h.op_->handler_)
```

<a id="sym-1615602"></a>

## boost::asio::associator::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timed_cancel_op.hpp, строка 348 · function

```
auto boost::asio::associator::get(const detail::timed_cancel_timer_handler<Op> & h,const DefaultCandidate & c)
```

AST · строки 348–355

```
353 Возвращает Associator<typename Op::handler_type, DefaultCandidate>::get( h.op_->handler_, c)
```

<a id="sym-1615603"></a>

## boost::asio::detail::timer_queue::per_timer_data::per_timer_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 50 · function

```
boost::asio::detail::timer_queue::per_timer_data::per_timer_data()
```

AST · строки 50–54

```
50 Инициализирует — : heap_index_((std::numeric_limits<std::size_t>::max)()), next_(0), prev_(0)
53 Пустое тело функции.
```

<a id="sym-1615604"></a>

## boost::asio::detail::timer_queue::timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 71 · function

```
boost::asio::detail::timer_queue::timer_queue()
```

AST · строки 71–75

```
72 Инициализирует — : timers_(), heap_()
74 Пустое тело функции.
```

<a id="sym-1615605"></a>

## boost::asio::detail::timer_queue::enqueue_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 80 · function

```
bool boost::asio::detail::timer_queue::enqueue_timer(const time_type & time,per_timer_data & timer,wait_op * op)
```

AST · строки 80–113

```
83 Если (timer.prev_ == 0 && &timer != timers_)
85   Если (this->is_positive_infinity(time))
88     Записывает в timer.heap_index_ значение (std::numeric_limits<std::size_t>::max)()
90   Иначе
94     Записывает в timer.heap_index_ значение heap_.size()
95     Объявляет — heap_entry entry = { time, &timer };
96     Вызывает heap_.push_back(entry)
97     Вызывает up_heap(heap_.size() - 1)
101   Записывает в timer.next_ значение timers_
102   Записывает в timer.prev_ значение 0
103   Если (timers_)
104     Записывает в timers_->prev_ значение &timer
105   Записывает в timers_ значение &timer
109 Вызывает timer.op_queue_.push(op)
112 Возвращает timer.heap_index_ == 0 && timer.op_queue_.front() == op
```

<a id="sym-1615606"></a>

## boost::asio::detail::timer_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 116 · function

```
bool boost::asio::detail::timer_queue::empty() const
```

Результат определяет оператор == для левого операнда timers_ и правого операнда 0.

AST · строки 116–119

```
118 Возвращает timers_ == 0
```

<a id="sym-1615607"></a>

## boost::asio::detail::timer_queue::wait_duration_msec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 122 · function

```
long boost::asio::detail::timer_queue::wait_duration_msec(long max_duration) const
```

AST · строки 122–131

```
124 Если (heap_.empty())
125   Возвращает max_duration
127 Возвращает this->to_msec( Time_Traits::to_posix_duration( Time_Traits::subtract(heap_[0].time_, Time_Traits::now())), max_duration)
```

<a id="sym-1615608"></a>

## boost::asio::detail::timer_queue::wait_duration_usec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 134 · function

```
long boost::asio::detail::timer_queue::wait_duration_usec(long max_duration) const
```

AST · строки 134–143

```
136 Если (heap_.empty())
137   Возвращает max_duration
139 Возвращает this->to_usec( Time_Traits::to_posix_duration( Time_Traits::subtract(heap_[0].time_, Time_Traits::now())), max_duration)
```

<a id="sym-1615609"></a>

## boost::asio::detail::timer_queue::get_ready_timers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 146 · function

```
void boost::asio::detail::timer_queue::get_ready_timers(op_queue<operation> & ops)
```

AST · строки 146–163

```
148 Если (!heap_.empty())
150   Объявляет — const time_type now = Time_Traits::now();
151   Цикл с условием — while (!heap_.empty() && !Time_Traits::less_than(now, heap_[0].time_))
153     Объявляет — per_timer_data* timer = heap_[0].timer_;
154     Цикл с условием — while (wait_op* op = timer->op_queue_.front())
156       Вызывает timer->op_queue_.pop()
157       Записывает в op->ec_ значение boost::system::error_code()
158       Вызывает ops.push(op)
160     Вызывает remove_timer(*timer)
```

<a id="sym-1615610"></a>

## boost::asio::detail::timer_queue::get_all_timers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 166 · function

```
void boost::asio::detail::timer_queue::get_all_timers(op_queue<operation> & ops)
```

AST · строки 166–178

```
168 Цикл с условием — while (timers_)
170   Объявляет — per_timer_data* timer = timers_;
171   Записывает в timers_ значение timers_->next_
172   Вызывает ops.push(timer->op_queue_)
173   Записывает в timer->next_ значение 0
174   Записывает в timer->prev_ значение 0
177 Вызывает heap_.clear()
```

<a id="sym-1615611"></a>

## boost::asio::detail::timer_queue::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 181 · function

```
std::size_t boost::asio::detail::timer_queue::cancel_timer(per_timer_data & timer,op_queue<operation> & ops,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

AST · строки 181–199

```
184 Объявляет — std::size_t num_cancelled = 0;
185 Если (timer.prev_ != 0 || &timer == timers_)
187   Цикл с условием — while (wait_op* op = (num_cancelled != max_cancelled) ? timer.op_queue_.front() : 0)
190     Записывает в op->ec_ значение boost::asio::error::operation_aborted
191     Вызывает timer.op_queue_.pop()
192     Вызывает ops.push(op)
193     Операция — ++num_cancelled
195   Если (timer.op_queue_.empty())
196     Вызывает remove_timer(timer)
198 Возвращает num_cancelled
```

<a id="sym-1615612"></a>

## boost::asio::detail::timer_queue::cancel_timer_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 202 · function

```
void boost::asio::detail::timer_queue::cancel_timer_by_key(per_timer_data * timer,op_queue<operation> & ops,void * cancellation_key)
```

AST · строки 202–223

```
205 Если (timer->prev_ != 0 || timer == timers_)
207   Объявляет — op_queue<wait_op> other_ops;
208   Цикл с условием — while (wait_op* op = timer->op_queue_.front())
210     Вызывает timer->op_queue_.pop()
211     Если (op->cancellation_key_ == cancellation_key)
213       Записывает в op->ec_ значение boost::asio::error::operation_aborted
214       Вызывает ops.push(op)
216     Иначе
217       Вызывает other_ops.push(op)
219   Вызывает timer->op_queue_.push(other_ops)
220   Если (timer->op_queue_.empty())
221     Вызывает remove_timer(*timer)
```

<a id="sym-1615613"></a>

## boost::asio::detail::timer_queue::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 226 · function

```
void boost::asio::detail::timer_queue::move_timer(per_timer_data & target,per_timer_data & source)
```

AST · строки 226–246

```
228 Вызывает target.op_queue_.push(source.op_queue_)
230 Записывает в target.heap_index_ значение source.heap_index_
231 Записывает в source.heap_index_ значение (std::numeric_limits<std::size_t>::max)()
233 Если (target.heap_index_ < heap_.size())
234   Записывает в heap_[target.heap_index_].timer_ значение &target
236 Если (timers_ == &source)
237   Записывает в timers_ значение &target
238 Если (source.prev_)
239   Записывает в source.prev_->next_ значение &target
240 Если (source.next_)
241   Записывает в source.next_->prev_ значение &target
242 Записывает в target.next_ значение source.next_
243 Записывает в target.prev_ значение source.prev_
244 Записывает в source.next_ значение 0
245 Записывает в source.prev_ значение 0
```

<a id="sym-1615614"></a>

## boost::asio::detail::timer_queue::up_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 250 · function

```
void boost::asio::detail::timer_queue::up_heap(std::size_t index)
```

AST · строки 250–260

```
252 Цикл с условием — while (index > 0)
254   Объявляет — std::size_t parent = (index - 1) / 2;
255   Если (!Time_Traits::less_than(heap_[index].time_, heap_[parent].time_))
256     Выходит из ближайшего цикла или switch — break;
257   Вызывает swap_heap(index, parent)
258   Записывает в index значение parent
```

<a id="sym-1615615"></a>

## boost::asio::detail::timer_queue::down_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 263 · function

```
void boost::asio::detail::timer_queue::down_heap(std::size_t index)
```

AST · строки 263–278

```
265 Объявляет — std::size_t child = index * 2 + 1;
266 Цикл с условием — while (child < heap_.size())
268   Объявляет — std::size_t min_child = (child + 1 == heap_.size() || Time_Traits::less_than( heap_[child].time_, heap_[child + 1].time_)) ? child : child + 1;
272   Если (Time_Traits::less_than(heap_[index].time_, heap_[min_child].time_))
273     Выходит из ближайшего цикла или switch — break;
274   Вызывает swap_heap(index, min_child)
275   Записывает в index значение min_child
276   Записывает в child значение index * 2 + 1
```

<a id="sym-1615616"></a>

## boost::asio::detail::timer_queue::swap_heap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 281 · function

```
void boost::asio::detail::timer_queue::swap_heap(std::size_t index1,std::size_t index2)
```

AST · строки 281–288

```
283 Объявляет — heap_entry tmp = heap_[index1];
284 Записывает в heap_[index1] значение heap_[index2]
285 Записывает в heap_[index2] значение tmp
286 Записывает в heap_[index1].timer_->heap_index_ значение index1
287 Записывает в heap_[index2].timer_->heap_index_ значение index2
```

<a id="sym-1615617"></a>

## boost::asio::detail::timer_queue::remove_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 291 · function

```
void boost::asio::detail::timer_queue::remove_timer(per_timer_data & timer)
```

AST · строки 291–324

```
294 Объявляет — std::size_t index = timer.heap_index_;
295 Если (!heap_.empty() && index < heap_.size())
297   Если (index == heap_.size() - 1)
299     Записывает в timer.heap_index_ значение (std::numeric_limits<std::size_t>::max)()
300     Вызывает heap_.pop_back()
302   Иначе
304     Вызывает swap_heap(index, heap_.size() - 1)
305     Записывает в timer.heap_index_ значение (std::numeric_limits<std::size_t>::max)()
306     Вызывает heap_.pop_back()
307     Если (index > 0 && Time_Traits::less_than( heap_[index].time_, heap_[(index - 1) / 2].time_))
309       Вызывает up_heap(index)
310     Иначе
311       Вызывает down_heap(index)
316 Если (timers_ == &timer)
317   Записывает в timers_ значение timer.next_
318 Если (timer.prev_)
319   Записывает в timer.prev_->next_ значение timer.next_
320 Если (timer.next_)
321   Записывает в timer.next_->prev_ значение timer.prev_
322 Записывает в timer.next_ значение 0
323 Записывает в timer.prev_ значение 0
```

<a id="sym-1615618"></a>

## boost::asio::detail::timer_queue::is_positive_infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 328 · function

```
bool boost::asio::detail::timer_queue::is_positive_infinity(const Time_Type &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 328–331

```
330 Возвращает false
```

<a id="sym-1615619"></a>

## boost::asio::detail::timer_queue::is_positive_infinity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 335 · function

```
bool boost::asio::detail::timer_queue::is_positive_infinity(const boost::date_time::base_time<T,TimeSystem> & time)
```

Возвращает результат time.is_pos_infinity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–339

```
338 Возвращает time.is_pos_infinity()
```

<a id="sym-1615620"></a>

## boost::asio::detail::timer_queue::to_msec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 343 · function

```
long boost::asio::detail::timer_queue::to_msec(const Duration & d,long max_duration) const
```

AST · строки 343–353

```
345 Если (d.ticks() <= 0)
346   Возвращает 0
347 Объявляет — int64_t msec = d.total_milliseconds();
348 Если (msec == 0)
349   Возвращает 1
350 Если (msec > max_duration)
351   Возвращает max_duration
352 Возвращает static_cast<long>(msec)
```

<a id="sym-1615621"></a>

## boost::asio::detail::timer_queue::to_usec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue.hpp, строка 357 · function

```
long boost::asio::detail::timer_queue::to_usec(const Duration & d,long max_duration) const
```

AST · строки 357–367

```
359 Если (d.ticks() <= 0)
360   Возвращает 0
361 Объявляет — int64_t usec = d.total_microseconds();
362 Если (usec == 0)
363   Возвращает 1
364 Если (usec > max_duration)
365   Возвращает max_duration
366 Возвращает static_cast<long>(usec)
```

<a id="sym-1615622"></a>

## boost::asio::detail::timer_queue_base::timer_queue_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_base.hpp, строка 34 · function

```
boost::asio::detail::timer_queue_base::timer_queue_base()
```

AST · строки 34–34

```
34 Инициализирует — : next_(0)
34 Пустое тело функции.
```

<a id="sym-1615623"></a>

## boost::asio::detail::timer_queue_base::~timer_queue_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_base.hpp, строка 37 · function

```
boost::asio::detail::timer_queue_base::~timer_queue_base()
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1615624"></a>

## boost::asio::detail::timer_queue_base::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_base.hpp, строка 40 · prototype

```
bool boost::asio::detail::timer_queue_base::empty() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1615625"></a>

## boost::asio::detail::timer_queue_base::wait_duration_msec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_base.hpp, строка 43 · prototype

```
long boost::asio::detail::timer_queue_base::wait_duration_msec(long max_duration) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1615626"></a>

## boost::asio::detail::timer_queue_base::wait_duration_usec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_base.hpp, строка 46 · prototype

```
long boost::asio::detail::timer_queue_base::wait_duration_usec(long max_duration) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1615627"></a>

## boost::asio::detail::timer_queue_base::get_ready_timers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_base.hpp, строка 49 · prototype

```
void boost::asio::detail::timer_queue_base::get_ready_timers(op_queue<operation> & ops)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1615628"></a>

## boost::asio::detail::timer_queue_base::get_all_timers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_base.hpp, строка 52 · prototype

```
void boost::asio::detail::timer_queue_base::get_all_timers(op_queue<operation> & ops)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1615629"></a>

## boost::asio::detail::timer_queue::timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_ptime.hpp, строка 52 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::timer_queue::timer_queue()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615630"></a>

## boost::asio::detail::timer_queue::~timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_ptime.hpp, строка 55 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::timer_queue::~timer_queue()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1615631"></a>

## boost::asio::detail::timer_queue::enqueue_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_ptime.hpp, строка 60 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::timer_queue::enqueue_timer(const time_type & time,per_timer_data & timer,wait_op * op)
```

Комментарий исходника

```
Add a new timer to the queue. Returns true if this is the timer that is
earliest in the queue, in which case the reactor's event demultiplexing
function call may need to be interrupted and restarted.
```

<a id="sym-1615632"></a>

## boost::asio::detail::timer_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_ptime.hpp, строка 64 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::timer_queue::empty() const
```

Комментарий исходника

```
Whether there are no timers in the queue.
```

<a id="sym-1615633"></a>

## boost::asio::detail::timer_queue::wait_duration_msec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_ptime.hpp, строка 67 · prototype

```
BOOST_ASIO_DECL long boost::asio::detail::timer_queue::wait_duration_msec(long max_duration) const
```

Комментарий исходника

```
Get the time for the timer that is earliest in the queue.
```

<a id="sym-1615634"></a>

## boost::asio::detail::timer_queue::wait_duration_usec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_ptime.hpp, строка 70 · prototype

```
BOOST_ASIO_DECL long boost::asio::detail::timer_queue::wait_duration_usec(long max_duration) const
```

Комментарий исходника

```
Get the time for the timer that is earliest in the queue.
```

<a id="sym-1615635"></a>

## boost::asio::detail::timer_queue::get_ready_timers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_ptime.hpp, строка 73 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::timer_queue::get_ready_timers(op_queue<operation> & ops)
```

Комментарий исходника

```
Dequeue all timers not later than the current time.
```

<a id="sym-1615636"></a>

## boost::asio::detail::timer_queue::get_all_timers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_ptime.hpp, строка 76 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::timer_queue::get_all_timers(op_queue<operation> & ops)
```

Комментарий исходника

```
Dequeue all timers.
```

<a id="sym-1615637"></a>

## boost::asio::detail::timer_queue::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_ptime.hpp, строка 79 · prototype

```
BOOST_ASIO_DECL std::size_t boost::asio::detail::timer_queue::cancel_timer(per_timer_data & timer,op_queue<operation> & ops,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

Комментарий исходника

```
Cancel and dequeue operations for the given timer.
```

<a id="sym-1615638"></a>

## boost::asio::detail::timer_queue::cancel_timer_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_ptime.hpp, строка 84 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::timer_queue::cancel_timer_by_key(per_timer_data * timer,op_queue<operation> & ops,void * cancellation_key)
```

Комментарий исходника

```
Cancel and dequeue operations for the given timer and key.
```

<a id="sym-1615639"></a>

## boost::asio::detail::timer_queue::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_ptime.hpp, строка 88 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::timer_queue::move_timer(per_timer_data & target,per_timer_data & source)
```

Комментарий исходника

```
Move operations from one timer to another, empty timer.
```

<a id="sym-1615640"></a>

## boost::asio::detail::timer_queue_set::timer_queue_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_set.hpp, строка 31 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::timer_queue_set::timer_queue_set()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615641"></a>

## boost::asio::detail::timer_queue_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_set.hpp, строка 34 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::timer_queue_set::insert(timer_queue_base * q)
```

Комментарий исходника

```
Add a timer queue to the set.
```

<a id="sym-1615642"></a>

## boost::asio::detail::timer_queue_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_set.hpp, строка 37 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::timer_queue_set::erase(timer_queue_base * q)
```

Комментарий исходника

```
Remove a timer queue from the set.
```

<a id="sym-1615643"></a>

## boost::asio::detail::timer_queue_set::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_set.hpp, строка 40 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::timer_queue_set::all_empty() const
```

Комментарий исходника

```
Determine whether all queues are empty.
```

<a id="sym-1615644"></a>

## boost::asio::detail::timer_queue_set::wait_duration_msec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_set.hpp, строка 43 · prototype

```
BOOST_ASIO_DECL long boost::asio::detail::timer_queue_set::wait_duration_msec(long max_duration) const
```

Комментарий исходника

```
Get the wait duration in milliseconds.
```

<a id="sym-1615645"></a>

## boost::asio::detail::timer_queue_set::wait_duration_usec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_set.hpp, строка 46 · prototype

```
BOOST_ASIO_DECL long boost::asio::detail::timer_queue_set::wait_duration_usec(long max_duration) const
```

Комментарий исходника

```
Get the wait duration in microseconds.
```

<a id="sym-1615646"></a>

## boost::asio::detail::timer_queue_set::get_ready_timers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_set.hpp, строка 49 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::timer_queue_set::get_ready_timers(op_queue<operation> & ops)
```

Комментарий исходника

```
Dequeue all ready timers.
```

<a id="sym-1615647"></a>

## boost::asio::detail::timer_queue_set::get_all_timers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/timer_queue_set.hpp, строка 52 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::timer_queue_set::get_all_timers(op_queue<operation> & ops)
```

Комментарий исходника

```
Dequeue all timers.
```

<a id="sym-1615648"></a>

## boost::asio::detail::tss_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/tss_ptr.hpp, строка 51 · function

```
void boost::asio::detail::tss_ptr::operator =(T * value)
```

AST · строки 51–62

```
53 Ветка препроцессора — #if !defined(BOOST_ASIO_HAS_THREADS)
54   Вызывает null_tss_ptr<T>::operator=(value)
55   Ветка препроцессора — #elif defined(BOOST_ASIO_HAS_THREAD_KEYWORD_EXTENSION)
56     Вызывает keyword_tss_ptr<T>::operator=(value)
57     Ветка препроцессора — #elif defined(BOOST_ASIO_WINDOWS)
58       Вызывает win_tss_ptr<T>::operator=(value)
59       Ветка препроцессора — #elif defined(BOOST_ASIO_HAS_PTHREADS)
60         Вызывает posix_tss_ptr<T>::operator=(value)
```

<a id="sym-1615649"></a>

## boost::asio::defaulted_constraint::defaulted_constraint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/type_traits.hpp, строка 174 · function

```
boost::asio::defaulted_constraint::defaulted_constraint()
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-1615650"></a>

## boost::asio::detail::wait_handler::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wait_handler.hpp, строка 36 · prototype

```
boost::asio::detail::wait_handler::BOOST_ASIO_DEFINE_HANDLER_PTR(wait_handler)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615651"></a>

## boost::asio::detail::wait_handler::wait_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wait_handler.hpp, строка 38 · function

```
boost::asio::detail::wait_handler::wait_handler(Handler & h,const IoExecutor & io_ex)
```

AST · строки 38–43

```
39 Инициализирует — : wait_op(&wait_handler::do_complete), handler_(static_cast<Handler&&>(h)), work_(handler_, io_ex)
42 Пустое тело функции.
```

<a id="sym-1615652"></a>

## boost::asio::detail::wait_handler::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wait_handler.hpp, строка 45 · function

```
void boost::asio::detail::wait_handler::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 45–79

```
50 Объявляет — wait_handler* h(static_cast<wait_handler*>(base));
51 Объявляет — ptr p = { boost::asio::detail::addressof(h->handler_), h, h };
53 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*h))
56 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( h->work_));
66 Объявляет — detail::binder1<Handler, boost::system::error_code> handler(h->handler_, h->ec_);
68 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
69 Вызывает p.reset()
72 Если (owner)
74   Объявляет — fenced_block b(fenced_block::half);
75   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
76   Вызывает w.complete(handler, handler.handler_)
77   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615653"></a>

## boost::asio::detail::wait_op::wait_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/wait_op.hpp, строка 38 · function

```
boost::asio::detail::wait_op::wait_op(func_type func)
```

AST · строки 38–42

```
39 Инициализирует — : operation(func), cancellation_key_(0)
41 Пустое тело функции.
```

<a id="sym-1615654"></a>

## boost::asio::detail::win_event::win_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_event.hpp, строка 38 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::win_event::win_event()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615655"></a>

## boost::asio::detail::win_event::~win_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_event.hpp, строка 41 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::win_event::~win_event()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1615656"></a>

## boost::asio::detail::win_event::signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_event.hpp, строка 45 · function

```
void boost::asio::detail::win_event::signal(Lock & lock)
```

Передаёт управление this->signal_all с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает this->signal_all(lock)
```

<a id="sym-1615657"></a>

## boost::asio::detail::win_event::signal_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_event.hpp, строка 52 · function

```
void boost::asio::detail::win_event::signal_all(Lock & lock)
```

AST · строки 52–58

```
54 Вызывает BOOST_ASIO_ASSERT(lock.locked())
55 Операция — (void)lock
56 Обновляет state_ операцией |= с 1
57 Вызывает ::SetEvent(events_[0])
```

<a id="sym-1615658"></a>

## boost::asio::detail::win_event::unlock_and_signal_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_event.hpp, строка 62 · function

```
void boost::asio::detail::win_event::unlock_and_signal_one(Lock & lock)
```

AST · строки 62–70

```
64 Вызывает BOOST_ASIO_ASSERT(lock.locked())
65 Обновляет state_ операцией |= с 1
66 Объявляет — bool have_waiters = (state_ > 1);
67 Вызывает lock.unlock()
68 Если (have_waiters)
69   Вызывает ::SetEvent(events_[1])
```

<a id="sym-1615659"></a>

## boost::asio::detail::win_event::unlock_and_signal_one_for_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_event.hpp, строка 74 · function

```
void boost::asio::detail::win_event::unlock_and_signal_one_for_destruction(Lock & lock)
```

AST · строки 74–82

```
76 Вызывает BOOST_ASIO_ASSERT(lock.locked())
77 Обновляет state_ операцией |= с 1
78 Объявляет — bool have_waiters = (state_ > 1);
79 Если (have_waiters)
80   Вызывает ::SetEvent(events_[1])
81 Вызывает lock.unlock()
```

<a id="sym-1615660"></a>

## boost::asio::detail::win_event::maybe_unlock_and_signal_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_event.hpp, строка 86 · function

```
bool boost::asio::detail::win_event::maybe_unlock_and_signal_one(Lock & lock)
```

AST · строки 86–97

```
88 Вызывает BOOST_ASIO_ASSERT(lock.locked())
89 Обновляет state_ операцией |= с 1
90 Если (state_ > 1)
92   Вызывает lock.unlock()
93   Вызывает ::SetEvent(events_[1])
94   Возвращает true
96 Возвращает false
```

<a id="sym-1615661"></a>

## boost::asio::detail::win_event::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_event.hpp, строка 101 · function

```
void boost::asio::detail::win_event::clear(Lock & lock)
```

AST · строки 101–107

```
103 Вызывает BOOST_ASIO_ASSERT(lock.locked())
104 Операция — (void)lock
105 Вызывает ::ResetEvent(events_[0])
106 Обновляет state_ операцией &= с ~std::size_t(1)
```

<a id="sym-1615662"></a>

## boost::asio::detail::win_event::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_event.hpp, строка 111 · function

```
void boost::asio::detail::win_event::wait(Lock & lock)
```

AST · строки 111–126

```
113 Вызывает BOOST_ASIO_ASSERT(lock.locked())
114 Цикл с условием — while ((state_ & 1) == 0)
116   Обновляет state_ операцией += с 2
117   Вызывает lock.unlock()
118   Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_APP)
119     Вызывает ::WaitForMultipleObjectsEx(2, events_, false, INFINITE, false)
120     Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS_APP)
121       Вызывает ::WaitForMultipleObjects(2, events_, false, INFINITE)
123   Вызывает lock.lock()
124   Обновляет state_ операцией -= с 2
```

<a id="sym-1615663"></a>

## boost::asio::detail::win_event::wait_for_usec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_event.hpp, строка 130 · function

```
bool boost::asio::detail::win_event::wait_for_usec(Lock & lock,long usec)
```

AST · строки 130–147

```
132 Вызывает BOOST_ASIO_ASSERT(lock.locked())
133 Если ((state_ & 1) == 0)
135   Обновляет state_ операцией += с 2
136   Вызывает lock.unlock()
137   Объявляет — DWORD msec = usec > 0 ? (usec < 1000 ? 1 : usec / 1000) : 0;
138   Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_APP)
139     Вызывает ::WaitForMultipleObjectsEx(2, events_, false, msec, false)
140     Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS_APP)
141       Вызывает ::WaitForMultipleObjects(2, events_, false, msec)
143   Вызывает lock.lock()
144   Обновляет state_ операцией -= с 2
146 Возвращает (state_ & 1) != 0
```

<a id="sym-1615664"></a>

## boost::asio::detail::win_fd_set_adapter::win_fd_set_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_fd_set_adapter.hpp, строка 38 · function

```
boost::asio::detail::win_fd_set_adapter::win_fd_set_adapter()
```

AST · строки 38–46

```
39 Инициализирует — : capacity_(default_fd_set_size), max_descriptor_(invalid_socket)
42 Записывает в fd_set_ значение static_cast<win_fd_set*>(::operator new( sizeof(win_fd_set) - sizeof(SOCKET) + sizeof(SOCKET) * (capacity_)))
45 Записывает в fd_set_->fd_count значение 0
```

<a id="sym-1615665"></a>

## boost::asio::detail::win_fd_set_adapter::~win_fd_set_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_fd_set_adapter.hpp, строка 48 · function

```
boost::asio::detail::win_fd_set_adapter::~win_fd_set_adapter()
```

AST · строки 48–51

```
50 Вызывает ::operator delete(fd_set_)
```

<a id="sym-1615666"></a>

## boost::asio::detail::win_fd_set_adapter::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_fd_set_adapter.hpp, строка 53 · function

```
void boost::asio::detail::win_fd_set_adapter::reset()
```

AST · строки 53–57

```
55 Записывает в fd_set_->fd_count значение 0
56 Записывает в max_descriptor_ значение invalid_socket
```

<a id="sym-1615667"></a>

## boost::asio::detail::win_fd_set_adapter::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_fd_set_adapter.hpp, строка 59 · function

```
bool boost::asio::detail::win_fd_set_adapter::set(socket_type descriptor)
```

AST · строки 59–68

```
61 Цикл — for (u_int i = 0; i < fd_set_->fd_count; ++i)
62   Если (fd_set_->fd_array[i] == descriptor)
63     Возвращает true
65 Вызывает reserve(fd_set_->fd_count + 1)
66 Записывает в fd_set_->fd_array[fd_set_->fd_count++] значение descriptor
67 Возвращает true
```

<a id="sym-1615668"></a>

## boost::asio::detail::win_fd_set_adapter::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_fd_set_adapter.hpp, строка 70 · function

```
void boost::asio::detail::win_fd_set_adapter::set(reactor_op_queue<socket_type> & operations,op_queue<operation> &)
```

AST · строки 70–79

```
72 Объявляет — reactor_op_queue<socket_type>::iterator i = operations.begin();
73 Цикл с условием — while (i != operations.end())
75   Объявляет — reactor_op_queue<socket_type>::iterator op_iter = i++;
76   Вызывает reserve(fd_set_->fd_count + 1)
77   Записывает в fd_set_->fd_array[fd_set_->fd_count++] значение op_iter->first
```

<a id="sym-1615669"></a>

## boost::asio::detail::win_fd_set_adapter::is_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_fd_set_adapter.hpp, строка 81 · function

```
bool boost::asio::detail::win_fd_set_adapter::is_set(socket_type descriptor) const
```

AST · строки 81–85

```
83 Возвращает !!__WSAFDIsSet(descriptor, const_cast<fd_set*>(reinterpret_cast<const fd_set*>(fd_set_)))
```

<a id="sym-1615670"></a>

## boost::asio::detail::win_fd_set_adapter::operator fd_set*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_fd_set_adapter.hpp, строка 87 · function

```
boost::asio::detail::win_fd_set_adapter::operator fd_set*()
```

Границы Ctags · строки 87–90

```
89 Возвращает reinterpret_cast<fd_set*>(fd_set_)
```

<a id="sym-1615671"></a>

## boost::asio::detail::win_fd_set_adapter::max_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_fd_set_adapter.hpp, строка 92 · function

```
socket_type boost::asio::detail::win_fd_set_adapter::max_descriptor() const
```

AST · строки 92–95

```
94 Возвращает max_descriptor_
```

<a id="sym-1615672"></a>

## boost::asio::detail::win_fd_set_adapter::perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_fd_set_adapter.hpp, строка 97 · function

```
void boost::asio::detail::win_fd_set_adapter::perform(reactor_op_queue<socket_type> & operations,op_queue<operation> & ops) const
```

AST · строки 97–102

```
100 Цикл — for (u_int i = 0; i < fd_set_->fd_count; ++i)
101   Вызывает operations.perform_operations(fd_set_->fd_array[i], ops)
```

<a id="sym-1615673"></a>

## boost::asio::detail::win_fd_set_adapter::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_fd_set_adapter.hpp, строка 116 · function

```
void boost::asio::detail::win_fd_set_adapter::reserve(u_int n)
```

AST · строки 116–136

```
118 Если (n <= capacity_)
119   Завершает вызов без значения
121 Объявляет — u_int new_capacity = capacity_ + capacity_ / 2;
122 Если (new_capacity < n)
123   Записывает в new_capacity значение n
125 Объявляет — win_fd_set* new_fd_set = static_cast<win_fd_set*>(::operator new( sizeof(win_fd_set) - sizeof(SOCKET) + sizeof(SOCKET) * (new_capacity)));
129 Записывает в new_fd_set->fd_count значение fd_set_->fd_count
130 Цикл — for (u_int i = 0; i < fd_set_->fd_count; ++i)
131   Записывает в new_fd_set->fd_array[i] значение fd_set_->fd_array[i]
133 Вызывает ::operator delete(fd_set_)
134 Записывает в fd_set_ значение new_fd_set
135 Записывает в capacity_ значение new_capacity
```

<a id="sym-1615674"></a>

## boost::asio::detail::win_global_impl::~win_global_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_global.hpp, строка 32 · function

```
boost::asio::detail::win_global_impl::~win_global_impl()
```

AST · строки 32–35

```
34 Операция — delete ptr_
```

<a id="sym-1615675"></a>

## boost::asio::detail::win_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_global.hpp, строка 53 · function

```
T & boost::asio::detail::win_global()
```

Границы Ctags · строки 53–65

```
55 Если (static_cast<T*>(win_global_impl<T>::tss_ptr_) == 0)
57   Вызывает win_global_impl<T>::mutex_.init()
58   Объявляет — static_mutex::scoped_lock lock(win_global_impl<T>::mutex_);
59   Если (win_global_impl<T>::instance_.ptr_ == 0)
60     Записывает в win_global_impl<T>::instance_.ptr_ значение new T
61   Записывает в win_global_impl<T>::tss_ptr_ значение win_global_impl<T>::instance_.ptr_
64 Возвращает *win_global_impl<T>::tss_ptr_
```

<a id="sym-1615676"></a>

## boost::asio::detail::win_iocp_file_service::win_iocp_file_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 55 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::win_iocp_file_service::win_iocp_file_service(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615677"></a>

## boost::asio::detail::win_iocp_file_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 58 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_file_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1615678"></a>

## boost::asio::detail::win_iocp_file_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 61 · function

```
void boost::asio::detail::win_iocp_file_service::construct(implementation_type & impl)
```

AST · строки 61–66

```
63 Вызывает handle_service_.construct(impl)
64 Записывает в impl.offset_ значение 0
65 Записывает в impl.is_stream_ значение false
```

<a id="sym-1615679"></a>

## boost::asio::detail::win_iocp_file_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 69 · function

```
void boost::asio::detail::win_iocp_file_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

AST · строки 69–76

```
72 Вызывает handle_service_.move_construct(impl, other_impl)
73 Записывает в impl.offset_ значение other_impl.offset_
74 Записывает в impl.is_stream_ значение other_impl.is_stream_
75 Записывает в other_impl.offset_ значение 0
```

<a id="sym-1615680"></a>

## boost::asio::detail::win_iocp_file_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 79 · function

```
void boost::asio::detail::win_iocp_file_service::move_assign(implementation_type & impl,win_iocp_file_service & other_service,implementation_type & other_impl)
```

AST · строки 79–88

```
83 Вызывает handle_service_.move_assign(impl, other_service.handle_service_, other_impl)
85 Записывает в impl.offset_ значение other_impl.offset_
86 Записывает в impl.is_stream_ значение other_impl.is_stream_
87 Записывает в other_impl.offset_ значение 0
```

<a id="sym-1615681"></a>

## boost::asio::detail::win_iocp_file_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 91 · function

```
void boost::asio::detail::win_iocp_file_service::destroy(implementation_type & impl)
```

Передаёт управление handle_service_.destroy с аргументами impl. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает handle_service_.destroy(impl)
```

<a id="sym-1615682"></a>

## boost::asio::detail::win_iocp_file_service::set_is_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 97 · function

```
void boost::asio::detail::win_iocp_file_service::set_is_stream(implementation_type & impl,bool is_stream)
```

Выполняет присваивание impl.is_stream_ из is_stream. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в impl.is_stream_ значение is_stream
```

<a id="sym-1615683"></a>

## boost::asio::detail::win_iocp_file_service::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 103 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_iocp_file_service::open(implementation_type & impl,const char * path,file_base::flags open_flags,boost::system::error_code & ec)
```

Комментарий исходника

```
Open the file using the specified path name.
```

<a id="sym-1615684"></a>

## boost::asio::detail::win_iocp_file_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 108 · function

```
boost::system::error_code boost::asio::detail::win_iocp_file_service::assign(implementation_type & impl,const native_handle_type & native_handle,boost::system::error_code & ec)
```

Возвращает результат handle_service_.assign с аргументами impl, native_handle, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–113

```
112 Возвращает handle_service_.assign(impl, native_handle, ec)
```

<a id="sym-1615685"></a>

## boost::asio::detail::win_iocp_file_service::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 116 · function

```
bool boost::asio::detail::win_iocp_file_service::is_open(const implementation_type & impl) const
```

Возвращает результат handle_service_.is_open с аргументами impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает handle_service_.is_open(impl)
```

<a id="sym-1615686"></a>

## boost::asio::detail::win_iocp_file_service::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 122 · function

```
boost::system::error_code boost::asio::detail::win_iocp_file_service::close(implementation_type & impl,boost::system::error_code & ec)
```

Возвращает результат handle_service_.close с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–126

```
125 Возвращает handle_service_.close(impl, ec)
```

<a id="sym-1615687"></a>

## boost::asio::detail::win_iocp_file_service::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 129 · function

```
native_handle_type boost::asio::detail::win_iocp_file_service::native_handle(const implementation_type & impl) const
```

Возвращает результат handle_service_.native_handle с аргументами impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает handle_service_.native_handle(impl)
```

<a id="sym-1615688"></a>

## boost::asio::detail::win_iocp_file_service::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 135 · function

```
native_handle_type boost::asio::detail::win_iocp_file_service::release(implementation_type & impl,boost::system::error_code & ec)
```

Возвращает результат handle_service_.release с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–139

```
138 Возвращает handle_service_.release(impl, ec)
```

<a id="sym-1615689"></a>

## boost::asio::detail::win_iocp_file_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 142 · function

```
boost::system::error_code boost::asio::detail::win_iocp_file_service::cancel(implementation_type & impl,boost::system::error_code & ec)
```

Возвращает результат handle_service_.cancel с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–146

```
145 Возвращает handle_service_.cancel(impl, ec)
```

<a id="sym-1615690"></a>

## boost::asio::detail::win_iocp_file_service::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 149 · prototype

```
BOOST_ASIO_DECL uint64_t boost::asio::detail::win_iocp_file_service::size(const implementation_type & impl,boost::system::error_code & ec) const
```

Комментарий исходника

```
Get the size of the file.
```

<a id="sym-1615691"></a>

## boost::asio::detail::win_iocp_file_service::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 153 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_iocp_file_service::resize(implementation_type & impl,uint64_t n,boost::system::error_code & ec)
```

Комментарий исходника

```
Alter the size of the file.
```

<a id="sym-1615692"></a>

## boost::asio::detail::win_iocp_file_service::sync_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 157 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_iocp_file_service::sync_all(implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Synchronise the file to disk.
```

<a id="sym-1615693"></a>

## boost::asio::detail::win_iocp_file_service::sync_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 161 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_iocp_file_service::sync_data(implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Synchronise the file data to disk.
```

<a id="sym-1615694"></a>

## boost::asio::detail::win_iocp_file_service::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 165 · prototype

```
BOOST_ASIO_DECL uint64_t boost::asio::detail::win_iocp_file_service::seek(implementation_type & impl,int64_t offset,file_base::seek_basis whence,boost::system::error_code & ec)
```

Комментарий исходника

```
Seek to a position in the file.
```

<a id="sym-1615695"></a>

## boost::asio::detail::win_iocp_file_service::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 170 · function

```
size_t boost::asio::detail::win_iocp_file_service::write_some(implementation_type & impl,const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 170–176

```
173 Объявляет — uint64_t offset = impl.offset_;
174 Обновляет impl.offset_ операцией += с boost::asio::buffer_size(buffers)
175 Возвращает handle_service_.write_some_at(impl, offset, buffers, ec)
```

<a id="sym-1615696"></a>

## boost::asio::detail::win_iocp_file_service::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 181 · function

```
void boost::asio::detail::win_iocp_file_service::async_write_some(implementation_type & impl,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 181–188

```
185 Объявляет — uint64_t offset = impl.offset_;
186 Обновляет impl.offset_ операцией += с boost::asio::buffer_size(buffers)
187 Вызывает handle_service_.async_write_some_at(impl, offset, buffers, handler, io_ex)
```

<a id="sym-1615697"></a>

## boost::asio::detail::win_iocp_file_service::write_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 193 · function

```
size_t boost::asio::detail::win_iocp_file_service::write_some_at(implementation_type & impl,uint64_t offset,const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат handle_service_.write_some_at с аргументами impl, offset, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–197

```
196 Возвращает handle_service_.write_some_at(impl, offset, buffers, ec)
```

<a id="sym-1615698"></a>

## boost::asio::detail::win_iocp_file_service::async_write_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 202 · function

```
void boost::asio::detail::win_iocp_file_service::async_write_some_at(implementation_type & impl,uint64_t offset,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление handle_service_.async_write_some_at с аргументами impl, offset, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 202–207

```
206 Вызывает handle_service_.async_write_some_at(impl, offset, buffers, handler, io_ex)
```

<a id="sym-1615699"></a>

## boost::asio::detail::win_iocp_file_service::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 211 · function

```
size_t boost::asio::detail::win_iocp_file_service::read_some(implementation_type & impl,const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 211–217

```
214 Объявляет — uint64_t offset = impl.offset_;
215 Обновляет impl.offset_ операцией += с boost::asio::buffer_size(buffers)
216 Возвращает handle_service_.read_some_at(impl, offset, buffers, ec)
```

<a id="sym-1615700"></a>

## boost::asio::detail::win_iocp_file_service::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 223 · function

```
void boost::asio::detail::win_iocp_file_service::async_read_some(implementation_type & impl,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 223–230

```
227 Объявляет — uint64_t offset = impl.offset_;
228 Обновляет impl.offset_ операцией += с boost::asio::buffer_size(buffers)
229 Вызывает handle_service_.async_read_some_at(impl, offset, buffers, handler, io_ex)
```

<a id="sym-1615701"></a>

## boost::asio::detail::win_iocp_file_service::read_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 234 · function

```
size_t boost::asio::detail::win_iocp_file_service::read_some_at(implementation_type & impl,uint64_t offset,const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат handle_service_.read_some_at с аргументами impl, offset, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–238

```
237 Возвращает handle_service_.read_some_at(impl, offset, buffers, ec)
```

<a id="sym-1615702"></a>

## boost::asio::detail::win_iocp_file_service::async_read_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_file_service.hpp, строка 244 · function

```
void boost::asio::detail::win_iocp_file_service::async_read_some_at(implementation_type & impl,uint64_t offset,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление handle_service_.async_read_some_at с аргументами impl, offset, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 244–249

```
248 Вызывает handle_service_.async_read_some_at(impl, offset, buffers, handler, io_ex)
```

<a id="sym-1615703"></a>

## boost::asio::detail::win_iocp_handle_read_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_read_op.hpp, строка 42 · prototype

```
boost::asio::detail::win_iocp_handle_read_op::BOOST_ASIO_DEFINE_HANDLER_PTR(win_iocp_handle_read_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615704"></a>

## boost::asio::detail::win_iocp_handle_read_op::win_iocp_handle_read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_read_op.hpp, строка 44 · function

```
boost::asio::detail::win_iocp_handle_read_op::win_iocp_handle_read_op(const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 44–51

```
46 Инициализирует — : operation(&win_iocp_handle_read_op::do_complete), buffers_(buffers), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
50 Пустое тело функции.
```

<a id="sym-1615705"></a>

## boost::asio::detail::win_iocp_handle_read_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_read_op.hpp, строка 53 · function

```
void boost::asio::detail::win_iocp_handle_read_op::do_complete(void * owner,operation * base,const boost::system::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 53–105

```
57 Объявляет — boost::system::error_code ec(result_ec);
60 Вызывает BOOST_ASIO_ASSUME(base != 0)
61 Объявляет — win_iocp_handle_read_op* o(static_cast<win_iocp_handle_read_op*>(base));
62 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
64 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
67 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
71 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING)
72   Если (owner)
75     Вызывает buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::validate(o->buffers_)
81 Если (ec.value() == ERROR_HANDLE_EOF)
82   Записывает в ec значение boost::asio::error::eof
84 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
92 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, ec, bytes_transferred);
94 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
95 Вызывает p.reset()
98 Если (owner)
100   Объявляет — fenced_block b(fenced_block::half);
101   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
102   Вызывает w.complete(handler, handler.handler_)
103   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615706"></a>

## boost::asio::detail::win_iocp_handle_service::implementation_type::implementation_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 54 · function

```
boost::asio::detail::win_iocp_handle_service::implementation_type::implementation_type()
```

AST · строки 54–60

```
55 Инициализирует — : handle_(INVALID_HANDLE_VALUE), safe_cancellation_thread_id_(0), next_(0), prev_(0)
59 Пустое тело функции.
```

<a id="sym-1615707"></a>

## boost::asio::detail::win_iocp_handle_service::win_iocp_handle_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 80 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::win_iocp_handle_service::win_iocp_handle_service(execution_context & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615708"></a>

## boost::asio::detail::win_iocp_handle_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 83 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_handle_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1615709"></a>

## boost::asio::detail::win_iocp_handle_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 86 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_handle_service::construct(implementation_type & impl)
```

Комментарий исходника

```
Construct a new handle implementation.
```

<a id="sym-1615710"></a>

## boost::asio::detail::win_iocp_handle_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 89 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_handle_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new handle implementation.
```

<a id="sym-1615711"></a>

## boost::asio::detail::win_iocp_handle_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 93 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_handle_service::move_assign(implementation_type & impl,win_iocp_handle_service & other_service,implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another handle implementation.
```

<a id="sym-1615712"></a>

## boost::asio::detail::win_iocp_handle_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 98 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_handle_service::destroy(implementation_type & impl)
```

Комментарий исходника

```
Destroy a handle implementation.
```

<a id="sym-1615713"></a>

## boost::asio::detail::win_iocp_handle_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 101 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_iocp_handle_service::assign(implementation_type & impl,const native_handle_type & handle,boost::system::error_code & ec)
```

Комментарий исходника

```
Assign a native handle to a handle implementation.
```

<a id="sym-1615714"></a>

## boost::asio::detail::win_iocp_handle_service::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 105 · function

```
bool boost::asio::detail::win_iocp_handle_service::is_open(const implementation_type & impl) const
```

Результат определяет оператор != для левого операнда impl.handle_ и правого операнда INVALID_HANDLE_VALUE.

AST · строки 105–108

```
107 Возвращает impl.handle_ != INVALID_HANDLE_VALUE
```

<a id="sym-1615715"></a>

## boost::asio::detail::win_iocp_handle_service::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 111 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_iocp_handle_service::close(implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Destroy a handle implementation.
```

<a id="sym-1615716"></a>

## boost::asio::detail::win_iocp_handle_service::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 115 · prototype

```
BOOST_ASIO_DECL native_handle_type boost::asio::detail::win_iocp_handle_service::release(implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Release ownership of a handle.
```

<a id="sym-1615717"></a>

## boost::asio::detail::win_iocp_handle_service::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 119 · function

```
native_handle_type boost::asio::detail::win_iocp_handle_service::native_handle(const implementation_type & impl) const
```

AST · строки 119–122

```
121 Возвращает impl.handle_
```

<a id="sym-1615718"></a>

## boost::asio::detail::win_iocp_handle_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 125 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_iocp_handle_service::cancel(implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the handle.
```

<a id="sym-1615719"></a>

## boost::asio::detail::win_iocp_handle_service::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 130 · function

```
size_t boost::asio::detail::win_iocp_handle_service::write_some(implementation_type & impl,const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат write_some_at с аргументами impl, 0, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–134

```
133 Возвращает write_some_at(impl, 0, buffers, ec)
```

<a id="sym-1615720"></a>

## boost::asio::detail::win_iocp_handle_service::write_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 139 · function

```
size_t boost::asio::detail::win_iocp_handle_service::write_some_at(implementation_type & impl,uint64_t offset,const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 139–147

```
142 Объявляет — boost::asio::const_buffer buffer = buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence>::first(buffers);
146 Возвращает do_write(impl, offset, buffer, ec)
```

<a id="sym-1615721"></a>

## boost::asio::detail::win_iocp_handle_service::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 152 · function

```
void boost::asio::detail::win_iocp_handle_service::async_write_some(implementation_type & impl,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 152–177

```
156 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
160 Операция — typedef win_iocp_handle_write_op< ConstBufferSequence, Handler, IoExecutor> op;
162 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
164 Объявляет — operation* o = p.p = new (p.v) op(buffers, handler, io_ex);
166 Вызывает BOOST_ASIO_HANDLER_CREATION((iocp_service_.context(), *p.p, "handle", &impl, reinterpret_cast<uintmax_t>(impl.handle_), "async_write_some"))
170 Если (slot.is_connected())
171   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.handle_, o)
173 Вызывает start_write_op(impl, 0, buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence>::first(buffers), o)
176 Записывает в p.v значение p.p = 0
```

<a id="sym-1615722"></a>

## boost::asio::detail::win_iocp_handle_service::async_write_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 182 · function

```
void boost::asio::detail::win_iocp_handle_service::async_write_some_at(implementation_type & impl,uint64_t offset,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 182–207

```
186 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
190 Операция — typedef win_iocp_handle_write_op< ConstBufferSequence, Handler, IoExecutor> op;
192 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
194 Объявляет — operation* o = p.p = new (p.v) op(buffers, handler, io_ex);
196 Вызывает BOOST_ASIO_HANDLER_CREATION((iocp_service_.context(), *p.p, "handle", &impl, reinterpret_cast<uintmax_t>(impl.handle_), "async_write_some_at"))
200 Если (slot.is_connected())
201   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.handle_, o)
203 Вызывает start_write_op(impl, offset, buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence>::first(buffers), o)
206 Записывает в p.v значение p.p = 0
```

<a id="sym-1615723"></a>

## boost::asio::detail::win_iocp_handle_service::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 211 · function

```
size_t boost::asio::detail::win_iocp_handle_service::read_some(implementation_type & impl,const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат read_some_at с аргументами impl, 0, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–215

```
214 Возвращает read_some_at(impl, 0, buffers, ec)
```

<a id="sym-1615724"></a>

## boost::asio::detail::win_iocp_handle_service::read_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 219 · function

```
size_t boost::asio::detail::win_iocp_handle_service::read_some_at(implementation_type & impl,uint64_t offset,const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 219–227

```
222 Объявляет — boost::asio::mutable_buffer buffer = buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::first(buffers);
226 Возвращает do_read(impl, offset, buffer, ec)
```

<a id="sym-1615725"></a>

## boost::asio::detail::win_iocp_handle_service::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 233 · function

```
void boost::asio::detail::win_iocp_handle_service::async_read_some(implementation_type & impl,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 233–258

```
237 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
241 Операция — typedef win_iocp_handle_read_op< MutableBufferSequence, Handler, IoExecutor> op;
243 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
245 Объявляет — operation* o = p.p = new (p.v) op(buffers, handler, io_ex);
247 Вызывает BOOST_ASIO_HANDLER_CREATION((iocp_service_.context(), *p.p, "handle", &impl, reinterpret_cast<uintmax_t>(impl.handle_), "async_read_some"))
251 Если (slot.is_connected())
252   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.handle_, o)
254 Вызывает start_read_op(impl, 0, buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::first(buffers), o)
257 Записывает в p.v значение p.p = 0
```

<a id="sym-1615726"></a>

## boost::asio::detail::win_iocp_handle_service::async_read_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 265 · function

```
void boost::asio::detail::win_iocp_handle_service::async_read_some_at(implementation_type & impl,uint64_t offset,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 265–290

```
269 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
273 Операция — typedef win_iocp_handle_read_op< MutableBufferSequence, Handler, IoExecutor> op;
275 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
277 Объявляет — operation* o = p.p = new (p.v) op(buffers, handler, io_ex);
279 Вызывает BOOST_ASIO_HANDLER_CREATION((iocp_service_.context(), *p.p, "handle", &impl, reinterpret_cast<uintmax_t>(impl.handle_), "async_read_some_at"))
283 Если (slot.is_connected())
284   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.handle_, o)
286 Вызывает start_read_op(impl, offset, buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::first(buffers), o)
289 Записывает в p.v значение p.p = 0
```

<a id="sym-1615727"></a>

## boost::asio::detail::win_iocp_handle_service::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 294 · prototype

```
size_t boost::asio::detail::win_iocp_handle_service::write_some(implementation_type & impl,const null_buffers & buffers,boost::system::error_code & ec)
```

Комментарий исходника

```
Prevent the use of the null_buffers type with this service.
```

<a id="sym-1615728"></a>

## boost::asio::detail::win_iocp_handle_service::write_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 296 · prototype

```
size_t boost::asio::detail::win_iocp_handle_service::write_some_at(implementation_type & impl,uint64_t offset,const null_buffers & buffers,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 133](symbols-1616.md#sym-1615719)

<a id="sym-1615729"></a>

## boost::asio::detail::win_iocp_handle_service::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 299 · prototype

```
void boost::asio::detail::win_iocp_handle_service::async_write_some(implementation_type & impl,const null_buffers & buffers,Handler & handler,const IoExecutor & io_ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615730"></a>

## boost::asio::detail::win_iocp_handle_service::async_write_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 303 · prototype

```
void boost::asio::detail::win_iocp_handle_service::async_write_some_at(implementation_type & impl,uint64_t offset,const null_buffers & buffers,Handler & handler,const IoExecutor & io_ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615731"></a>

## boost::asio::detail::win_iocp_handle_service::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 305 · prototype

```
size_t boost::asio::detail::win_iocp_handle_service::read_some(implementation_type & impl,const null_buffers & buffers,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615732"></a>

## boost::asio::detail::win_iocp_handle_service::read_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 307 · prototype

```
size_t boost::asio::detail::win_iocp_handle_service::read_some_at(implementation_type & impl,uint64_t offset,const null_buffers & buffers,boost::system::error_code & ec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 214](symbols-1616.md#sym-1615723)

<a id="sym-1615733"></a>

## boost::asio::detail::win_iocp_handle_service::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 310 · prototype

```
void boost::asio::detail::win_iocp_handle_service::async_read_some(implementation_type & impl,const null_buffers & buffers,Handler & handler,const IoExecutor & io_ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615734"></a>

## boost::asio::detail::win_iocp_handle_service::async_read_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 314 · prototype

```
void boost::asio::detail::win_iocp_handle_service::async_read_some_at(implementation_type & impl,uint64_t offset,const null_buffers & buffers,Handler & handler,const IoExecutor & io_ex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615735"></a>

## boost::asio::detail::win_iocp_handle_service::do_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 321 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::win_iocp_handle_service::do_write(implementation_type & impl,uint64_t offset,const boost::asio::const_buffer & buffer,boost::system::error_code & ec)
```

Комментарий исходника

```
Helper function to perform a synchronous write operation.
```

<a id="sym-1615736"></a>

## boost::asio::detail::win_iocp_handle_service::start_write_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 326 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_handle_service::start_write_op(implementation_type & impl,uint64_t offset,const boost::asio::const_buffer & buffer,operation * op)
```

Комментарий исходника

```
Helper function to start a write operation.
```

<a id="sym-1615737"></a>

## boost::asio::detail::win_iocp_handle_service::do_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 331 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::win_iocp_handle_service::do_read(implementation_type & impl,uint64_t offset,const boost::asio::mutable_buffer & buffer,boost::system::error_code & ec)
```

Комментарий исходника

```
Helper function to perform a synchronous write operation.
```

<a id="sym-1615738"></a>

## boost::asio::detail::win_iocp_handle_service::start_read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 336 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_handle_service::start_read_op(implementation_type & impl,uint64_t offset,const boost::asio::mutable_buffer & buffer,operation * op)
```

Комментарий исходника

```
Helper function to start a read operation.
```

<a id="sym-1615739"></a>

## boost::asio::detail::win_iocp_handle_service::update_cancellation_thread_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 341 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_handle_service::update_cancellation_thread_id(implementation_type & impl)
```

Комментарий исходника

```
Update the ID of the thread from which cancellation is safe.
```

<a id="sym-1615740"></a>

## boost::asio::detail::win_iocp_handle_service::close_for_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 345 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_handle_service::close_for_destruction(implementation_type & impl)
```

Комментарий исходника

```
Helper function to close a handle when the associated object is being
destroyed.
```

<a id="sym-1615741"></a>

## boost::asio::detail::win_iocp_handle_service::get_nt_set_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 354 · prototype

```
BOOST_ASIO_DECL nt_set_info_fn boost::asio::detail::win_iocp_handle_service::get_nt_set_info()
```

Комментарий исходника

```
Helper function to get the NtSetInformationFile function pointer. If no
NtSetInformationFile pointer has been obtained yet, one is obtained using
GetProcAddress and the pointer is cached. Returns a null pointer if
NtSetInformationFile is not available.
```

<a id="sym-1615742"></a>

## boost::asio::detail::win_iocp_handle_service::interlocked_compare_exchange_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 360 · prototype

```
BOOST_ASIO_DECL void * boost::asio::detail::win_iocp_handle_service::interlocked_compare_exchange_pointer(void ** dest,void * exch,void * cmp)
```

Комментарий исходника

```
Helper function to emulate InterlockedCompareExchangePointer functionality
for:
- very old Platform SDKs; and
- platform SDKs where MSVC's /Wp64 option causes spurious warnings.
```

<a id="sym-1615743"></a>

## boost::asio::detail::win_iocp_handle_service::interlocked_exchange_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 366 · prototype

```
BOOST_ASIO_DECL void * boost::asio::detail::win_iocp_handle_service::interlocked_exchange_pointer(void ** dest,void * val)
```

Комментарий исходника

```
Helper function to emulate InterlockedExchangePointer functionality for:
- very old Platform SDKs; and
- platform SDKs where MSVC's /Wp64 option causes spurious warnings.
```

<a id="sym-1615744"></a>

## boost::asio::detail::win_iocp_handle_service::iocp_op_cancellation::iocp_op_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 372 · function

```
boost::asio::detail::win_iocp_handle_service::iocp_op_cancellation::iocp_op_cancellation(HANDLE h,operation * target)
```

AST · строки 372–377

```
373 Инициализирует — : operation(&iocp_op_cancellation::do_complete), handle_(h), target_(target)
376 Пустое тело функции.
```

<a id="sym-1615745"></a>

## boost::asio::detail::win_iocp_handle_service::iocp_op_cancellation::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 379 · function

```
void boost::asio::detail::win_iocp_handle_service::iocp_op_cancellation::do_complete(void * owner,operation * base,const boost::system::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 379–385

```
383 Объявляет — iocp_op_cancellation* o = static_cast<iocp_op_cancellation*>(base);
384 Вызывает o->target_->complete(owner, result_ec, bytes_transferred)
```

<a id="sym-1615746"></a>

## boost::asio::detail::win_iocp_handle_service::iocp_op_cancellation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_service.hpp, строка 387 · function

```
void boost::asio::detail::win_iocp_handle_service::iocp_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 387–400

```
389 Ветка препроцессора — #if defined(_WIN32_WINNT) && (_WIN32_WINNT >= 0x0600)
390   Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
395     Вызывает ::CancelIoEx(handle_, this)
397   Ветка препроцессора — #else // defined(_WIN32_WINNT) && (_WIN32_WINNT >= 0x0600)
398     Операция — (void)type
```

<a id="sym-1615747"></a>

## boost::asio::detail::win_iocp_handle_write_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_write_op.hpp, строка 42 · prototype

```
boost::asio::detail::win_iocp_handle_write_op::BOOST_ASIO_DEFINE_HANDLER_PTR(win_iocp_handle_write_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615748"></a>

## boost::asio::detail::win_iocp_handle_write_op::win_iocp_handle_write_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_write_op.hpp, строка 44 · function

```
boost::asio::detail::win_iocp_handle_write_op::win_iocp_handle_write_op(const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 44–51

```
46 Инициализирует — : operation(&win_iocp_handle_write_op::do_complete), buffers_(buffers), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
50 Пустое тело функции.
```

<a id="sym-1615749"></a>

## boost::asio::detail::win_iocp_handle_write_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_handle_write_op.hpp, строка 53 · function

```
void boost::asio::detail::win_iocp_handle_write_op::do_complete(void * owner,operation * base,const boost::system::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 53–100

```
56 Объявляет — boost::system::error_code ec(result_ec);
59 Вызывает BOOST_ASIO_ASSUME(base != 0)
60 Объявляет — win_iocp_handle_write_op* o(static_cast<win_iocp_handle_write_op*>(base));
61 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
63 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
66 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
70 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING)
71   Если (owner)
74     Вызывает buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence>::validate(o->buffers_)
79 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
87 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, ec, bytes_transferred);
89 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
90 Вызывает p.reset()
93 Если (owner)
95   Объявляет — fenced_block b(fenced_block::half);
96   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
97   Вызывает w.complete(handler, handler.handler_)
98   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615750"></a>

## boost::asio::detail::win_iocp_io_context::win_iocp_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 50 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::win_iocp_io_context::win_iocp_io_context(boost::asio::execution_context & ctx,bool own_thread=true)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615751"></a>

## boost::asio::detail::win_iocp_io_context::~win_iocp_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 54 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::win_iocp_io_context::~win_iocp_io_context()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1615752"></a>

## boost::asio::detail::win_iocp_io_context::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 57 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_io_context::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1615753"></a>

## boost::asio::detail::win_iocp_io_context::init_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 60 · function

```
void boost::asio::detail::win_iocp_io_context::init_task()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1615754"></a>

## boost::asio::detail::win_iocp_io_context::register_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 65 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_iocp_io_context::register_handle(HANDLE handle,boost::system::error_code & ec)
```

Комментарий исходника

```
Register a handle with the IO completion port.
```

<a id="sym-1615755"></a>

## boost::asio::detail::win_iocp_io_context::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 69 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::win_iocp_io_context::run(boost::system::error_code & ec)
```

Комментарий исходника

```
Run the event loop until stopped or no more work.
```

<a id="sym-1615756"></a>

## boost::asio::detail::win_iocp_io_context::run_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 72 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::win_iocp_io_context::run_one(boost::system::error_code & ec)
```

Комментарий исходника

```
Run until stopped or one operation is performed.
```

<a id="sym-1615757"></a>

## boost::asio::detail::win_iocp_io_context::wait_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 75 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::win_iocp_io_context::wait_one(long usec,boost::system::error_code & ec)
```

Комментарий исходника

```
Run until timeout, interrupted, or one operation is performed.
```

<a id="sym-1615758"></a>

## boost::asio::detail::win_iocp_io_context::poll

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 78 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::win_iocp_io_context::poll(boost::system::error_code & ec)
```

Комментарий исходника

```
Poll for operations without blocking.
```

<a id="sym-1615759"></a>

## boost::asio::detail::win_iocp_io_context::poll_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 81 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::win_iocp_io_context::poll_one(boost::system::error_code & ec)
```

Комментарий исходника

```
Poll for one operation without blocking.
```

<a id="sym-1615760"></a>

## boost::asio::detail::win_iocp_io_context::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 84 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_io_context::stop()
```

Комментарий исходника

```
Stop the event processing loop.
```

<a id="sym-1615761"></a>

## boost::asio::detail::win_iocp_io_context::stopped

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 87 · function

```
bool boost::asio::detail::win_iocp_io_context::stopped() const
```

AST · строки 87–90

```
89 Возвращает ::InterlockedExchangeAdd(&stopped_, 0) != 0
```

<a id="sym-1615762"></a>

## boost::asio::detail::win_iocp_io_context::restart

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 93 · function

```
void boost::asio::detail::win_iocp_io_context::restart()
```

AST · строки 93–96

```
95 Вызывает ::InterlockedExchange(&stopped_, 0)
```

<a id="sym-1615763"></a>

## boost::asio::detail::win_iocp_io_context::work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 99 · function

```
void boost::asio::detail::win_iocp_io_context::work_started()
```

AST · строки 99–102

```
101 Вызывает ::InterlockedIncrement(&outstanding_work_)
```

<a id="sym-1615764"></a>

## boost::asio::detail::win_iocp_io_context::work_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 105 · function

```
void boost::asio::detail::win_iocp_io_context::work_finished()
```

AST · строки 105–109

```
107 Если (::InterlockedDecrement(&outstanding_work_) == 0)
108   Вызывает stop()
```

<a id="sym-1615765"></a>

## boost::asio::detail::win_iocp_io_context::can_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 112 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::win_iocp_io_context::can_dispatch()
```

Комментарий исходника

```
Return whether a handler can be dispatched immediately.
```

<a id="sym-1615766"></a>

## boost::asio::detail::win_iocp_io_context::capture_current_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 115 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_io_context::capture_current_exception()
```

Комментарий исходника

```
Capture the current exception so it can be rethrown from a run function.
```

<a id="sym-1615767"></a>

## boost::asio::detail::win_iocp_io_context::post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 119 · function

```
void boost::asio::detail::win_iocp_io_context::post_immediate_completion(win_iocp_operation * op,bool)
```

AST · строки 119–123

```
121 Вызывает work_started()
122 Вызывает post_deferred_completion(op)
```

<a id="sym-1615768"></a>

## boost::asio::detail::win_iocp_io_context::post_deferred_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 127 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_io_context::post_deferred_completion(win_iocp_operation * op)
```

Комментарий исходника

```
Request invocation of the given operation and return immediately. Assumes
that work_started() was previously called for the operation.
```

<a id="sym-1615769"></a>

## boost::asio::detail::win_iocp_io_context::post_deferred_completions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 131 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_io_context::post_deferred_completions(op_queue<win_iocp_operation> & ops)
```

Комментарий исходника

```
Request invocation of the given operation and return immediately. Assumes
that work_started() was previously called for the operations.
```

<a id="sym-1615770"></a>

## boost::asio::detail::win_iocp_io_context::post_private_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 137 · function

```
void boost::asio::detail::win_iocp_io_context::post_private_immediate_completion(win_iocp_operation * op)
```

Передаёт управление post_immediate_completion с аргументами op, false. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает post_immediate_completion(op, false)
```

<a id="sym-1615771"></a>

## boost::asio::detail::win_iocp_io_context::post_private_deferred_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 145 · function

```
void boost::asio::detail::win_iocp_io_context::post_private_deferred_completion(win_iocp_operation * op)
```

Передаёт управление post_deferred_completion с аргументами op. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает post_deferred_completion(op)
```

<a id="sym-1615772"></a>

## boost::asio::detail::win_iocp_io_context::do_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 152 · function

```
void boost::asio::detail::win_iocp_io_context::do_dispatch(operation * op)
```

Передаёт управление post_immediate_completion с аргументами op, false. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает post_immediate_completion(op, false)
```

<a id="sym-1615773"></a>

## boost::asio::detail::win_iocp_io_context::abandon_operations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 159 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_io_context::abandon_operations(op_queue<operation> & ops)
```

Комментарий исходника

```
Process unfinished operations as part of a shutdown operation. Assumes
that work_started() was previously called for the operations.
```

<a id="sym-1615774"></a>

## boost::asio::detail::win_iocp_io_context::on_pending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 164 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_io_context::on_pending(win_iocp_operation * op)
```

Комментарий исходника

```
Called after starting an overlapped I/O operation that did not complete
immediately. The caller must have already called work_started() prior to
starting the operation.
```

<a id="sym-1615775"></a>

## boost::asio::detail::win_iocp_io_context::on_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 169 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_io_context::on_completion(win_iocp_operation * op,DWORD last_error=0,DWORD bytes_transferred=0)
```

Комментарий исходника

```
Called after starting an overlapped I/O operation that completed
immediately. The caller must have already called work_started() prior to
starting the operation.
```

<a id="sym-1615776"></a>

## boost::asio::detail::win_iocp_io_context::on_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 175 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_io_context::on_completion(win_iocp_operation * op,const boost::system::error_code & ec,DWORD bytes_transferred=0)
```

Комментарий исходника

```
Called after starting an overlapped I/O operation that completed
immediately. The caller must have already called work_started() prior to
starting the operation.
```

<a id="sym-1615777"></a>

## boost::asio::detail::win_iocp_io_context::add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 180 · prototype

```
void boost::asio::detail::win_iocp_io_context::add_timer_queue(timer_queue<Time_Traits> & timer_queue)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614273)

Комментарий исходника

```
Add a new timer queue to the service.
```

<a id="sym-1615778"></a>

## boost::asio::detail::win_iocp_io_context::remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 184 · prototype

```
void boost::asio::detail::win_iocp_io_context::remove_timer_queue(timer_queue<Time_Traits> & timer_queue)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614274)

Комментарий исходника

```
Remove a timer queue from the service.
```

<a id="sym-1615779"></a>

## boost::asio::detail::win_iocp_io_context::schedule_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 189 · prototype

```
void boost::asio::detail::win_iocp_io_context::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614275)

Комментарий исходника

```
Schedule a new operation in the given timer queue to expire at the
specified absolute time.
```

<a id="sym-1615780"></a>

## boost::asio::detail::win_iocp_io_context::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 196 · prototype

```
std::size_t boost::asio::detail::win_iocp_io_context::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-1615.md#sym-1614276)

Комментарий исходника

```
Cancel the timer associated with the given token. Returns the number of
handlers that have been posted or dispatched.
```

<a id="sym-1615781"></a>

## boost::asio::detail::win_iocp_io_context::cancel_timer_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 202 · prototype

```
void boost::asio::detail::win_iocp_io_context::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614277)

Комментарий исходника

```
Cancel the timer operations associated with the given key.
```

<a id="sym-1615782"></a>

## boost::asio::detail::win_iocp_io_context::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 208 · prototype

```
void boost::asio::detail::win_iocp_io_context::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & to,typename timer_queue<Time_Traits>::per_timer_data & from)
```

[Разбор связанной реализации](symbols-1615.md#sym-1614278)

Комментарий исходника

```
Move the timer operations associated with the given timer.
```

<a id="sym-1615783"></a>

## boost::asio::detail::win_iocp_io_context::do_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 224 · prototype

```
BOOST_ASIO_DECL size_t boost::asio::detail::win_iocp_io_context::do_one(DWORD msec,win_iocp_thread_info & this_thread,boost::system::error_code & ec)
```

Комментарий исходника

```
Dequeues at most one operation from the I/O completion port, and then
executes it. Returns the number of operations that were dequeued (i.e.
either 0 or 1).
```

<a id="sym-1615784"></a>

## boost::asio::detail::win_iocp_io_context::get_gqcs_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 228 · prototype

```
BOOST_ASIO_DECL DWORD boost::asio::detail::win_iocp_io_context::get_gqcs_timeout()
```

Комментарий исходника

```
Helper to calculate the GetQueuedCompletionStatus timeout.
```

<a id="sym-1615785"></a>

## boost::asio::detail::win_iocp_io_context::do_add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 231 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_io_context::do_add_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to add a new timer queue.
```

<a id="sym-1615786"></a>

## boost::asio::detail::win_iocp_io_context::do_remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 234 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_io_context::do_remove_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to remove a timer queue.
```

<a id="sym-1615787"></a>

## boost::asio::detail::win_iocp_io_context::update_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 237 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_io_context::update_timeout()
```

Комментарий исходника

```
Called to recalculate and update the timeout.
```

<a id="sym-1615788"></a>

## boost::asio::detail::win_iocp_io_context::auto_handle::auto_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 246 · function

```
boost::asio::detail::win_iocp_io_context::auto_handle::auto_handle()
```

AST · строки 246–246

```
246 Инициализирует — : handle(0)
246 Пустое тело функции.
```

<a id="sym-1615789"></a>

## boost::asio::detail::win_iocp_io_context::auto_handle::~auto_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_io_context.hpp, строка 247 · function

```
boost::asio::detail::win_iocp_io_context::auto_handle::~auto_handle()
```

AST · строки 247–247

```
247 Если (handle)
247   Вызывает ::CloseHandle(handle)
```

<a id="sym-1615790"></a>

## boost::asio::detail::win_iocp_null_buffers_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_null_buffers_op.hpp, строка 41 · prototype

```
boost::asio::detail::win_iocp_null_buffers_op::BOOST_ASIO_DEFINE_HANDLER_PTR(win_iocp_null_buffers_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615791"></a>

## boost::asio::detail::win_iocp_null_buffers_op::win_iocp_null_buffers_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_null_buffers_op.hpp, строка 43 · function

```
boost::asio::detail::win_iocp_null_buffers_op::win_iocp_null_buffers_op(socket_ops::weak_cancel_token_type cancel_token,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 43–52

```
45 Инициализирует — : reactor_op(boost::system::error_code(), &win_iocp_null_buffers_op::do_perform, &win_iocp_null_buffers_op::do_complete), cancel_token_(cancel_token), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
51 Пустое тело функции.
```

<a id="sym-1615792"></a>

## boost::asio::detail::win_iocp_null_buffers_op::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_null_buffers_op.hpp, строка 54 · function

```
status boost::asio::detail::win_iocp_null_buffers_op::do_perform(reactor_op *)
```

AST · строки 54–57

```
56 Возвращает done
```

<a id="sym-1615793"></a>

## boost::asio::detail::win_iocp_null_buffers_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_null_buffers_op.hpp, строка 59 · function

```
void boost::asio::detail::win_iocp_null_buffers_op::do_complete(void * owner,operation * base,const boost::system::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 59–115

```
63 Объявляет — boost::system::error_code ec(result_ec);
66 Вызывает BOOST_ASIO_ASSUME(base != 0)
67 Объявляет — win_iocp_null_buffers_op* o(static_cast<win_iocp_null_buffers_op*>(base));
68 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
70 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
73 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
78 Если (o->ec_)
79   Записывает в ec значение o->ec_
82 Если (ec.value() == ERROR_NETNAME_DELETED)
84   Если (o->cancel_token_.expired())
85     Записывает в ec значение boost::asio::error::operation_aborted
86   Иначе
87     Записывает в ec значение boost::asio::error::connection_reset
89 Иначе
89   Если (ec.value() == ERROR_PORT_UNREACHABLE)
91     Записывает в ec значение boost::asio::error::connection_refused
94 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
102 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, ec, bytes_transferred);
104 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
105 Вызывает p.reset()
108 Если (owner)
110   Объявляет — fenced_block b(fenced_block::half);
111   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
112   Вызывает w.complete(handler, handler.handler_)
113   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615794"></a>

## boost::asio::detail::win_iocp_operation::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_operation.hpp, строка 44 · function

```
void boost::asio::detail::win_iocp_operation::complete(void * owner,const boost::system::error_code & ec,std::size_t bytes_transferred)
```

Передаёт управление func_ с аргументами owner, this, ec, bytes_transferred. Сам вызов записан как отдельная инструкция.

AST · строки 44–48

```
47 Вызывает func_(owner, this, ec, bytes_transferred)
```

<a id="sym-1615795"></a>

## boost::asio::detail::win_iocp_operation::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_operation.hpp, строка 50 · function

```
void boost::asio::detail::win_iocp_operation::destroy()
```

AST · строки 50–53

```
52 Вызывает func_(0, this, boost::system::error_code(), 0)
```

<a id="sym-1615796"></a>

## boost::asio::detail::win_iocp_operation::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_operation.hpp, строка 55 · function

```
void boost::asio::detail::win_iocp_operation::reset()
```

AST · строки 55–63

```
57 Записывает в Internal значение 0
58 Записывает в InternalHigh значение 0
59 Записывает в Offset значение 0
60 Записывает в OffsetHigh значение 0
61 Записывает в hEvent значение 0
62 Записывает в ready_ значение 0
```

<a id="sym-1615797"></a>

## boost::asio::detail::win_iocp_operation::win_iocp_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_operation.hpp, строка 70 · function

```
boost::asio::detail::win_iocp_operation::win_iocp_operation(func_type func)
```

AST · строки 70–75

```
71 Инициализирует — : next_(0), func_(func)
74 Вызывает reset()
```

<a id="sym-1615798"></a>

## boost::asio::detail::win_iocp_operation::~win_iocp_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_operation.hpp, строка 78 · function

```
boost::asio::detail::win_iocp_operation::~win_iocp_operation()
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1615799"></a>

## boost::asio::detail::win_iocp_overlapped_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_overlapped_op.hpp, строка 40 · prototype

```
boost::asio::detail::win_iocp_overlapped_op::BOOST_ASIO_DEFINE_HANDLER_PTR(win_iocp_overlapped_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615800"></a>

## boost::asio::detail::win_iocp_overlapped_op::win_iocp_overlapped_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_overlapped_op.hpp, строка 42 · function

```
boost::asio::detail::win_iocp_overlapped_op::win_iocp_overlapped_op(Handler & handler,const IoExecutor & io_ex)
```

AST · строки 42–47

```
43 Инициализирует — : operation(&win_iocp_overlapped_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
46 Пустое тело функции.
```

<a id="sym-1615801"></a>

## boost::asio::detail::win_iocp_overlapped_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_overlapped_op.hpp, строка 49 · function

```
void boost::asio::detail::win_iocp_overlapped_op::do_complete(void * owner,operation * base,const boost::system::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 49–87

```
52 Объявляет — boost::system::error_code ec(result_ec);
55 Вызывает BOOST_ASIO_ASSUME(base != 0)
56 Объявляет — win_iocp_overlapped_op* o(static_cast<win_iocp_overlapped_op*>(base));
57 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
59 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
62 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
66 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
74 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, ec, bytes_transferred);
76 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
77 Вызывает p.reset()
80 Если (owner)
82   Объявляет — fenced_block b(fenced_block::half);
83   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
84   Вызывает w.complete(handler, handler.handler_)
85   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615802"></a>

## boost::asio::detail::win_iocp_overlapped_ptr::win_iocp_overlapped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_overlapped_ptr.hpp, строка 42 · function

```
boost::asio::detail::win_iocp_overlapped_ptr::win_iocp_overlapped_ptr()
```

AST · строки 42–46

```
43 Инициализирует — : ptr_(0), iocp_service_(0)
45 Пустое тело функции.
```

<a id="sym-1615803"></a>

## boost::asio::detail::win_iocp_overlapped_ptr::win_iocp_overlapped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_overlapped_ptr.hpp, строка 50 · function

```
boost::asio::detail::win_iocp_overlapped_ptr::win_iocp_overlapped_ptr(const Executor & ex,Handler && handler)
```

AST · строки 50–56

```
52 Инициализирует — : ptr_(0), iocp_service_(0)
55 Вызывает this->reset(ex, static_cast<Handler&&>(handler))
```

<a id="sym-1615804"></a>

## boost::asio::detail::win_iocp_overlapped_ptr::~win_iocp_overlapped_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_overlapped_ptr.hpp, строка 59 · function

```
boost::asio::detail::win_iocp_overlapped_ptr::~win_iocp_overlapped_ptr()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает reset()
```

<a id="sym-1615805"></a>

## boost::asio::detail::win_iocp_overlapped_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_overlapped_ptr.hpp, строка 65 · function

```
void boost::asio::detail::win_iocp_overlapped_ptr::reset()
```

AST · строки 65–74

```
67 Если (ptr_)
69   Вызывает ptr_->destroy()
70   Записывает в ptr_ значение 0
71   Вызывает iocp_service_->work_finished()
72   Записывает в iocp_service_ значение 0
```

<a id="sym-1615806"></a>

## boost::asio::detail::win_iocp_overlapped_ptr::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_overlapped_ptr.hpp, строка 79 · function

```
void boost::asio::detail::win_iocp_overlapped_ptr::reset(const Executor & ex,Handler handler)
```

AST · строки 79–96

```
81 Объявляет — win_iocp_io_context* iocp_service = this->get_iocp_service(ex);
83 Операция — typedef win_iocp_overlapped_op<Handler, Executor> op;
84 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
86 Записывает в p.p значение new (p.v) op(handler, ex)
88 Вызывает BOOST_ASIO_HANDLER_CREATION((ex.context(), *p.p, "iocp_service", iocp_service, 0, "overlapped"))
91 Вызывает iocp_service->work_started()
92 Вызывает reset()
93 Записывает в ptr_ значение p.p
94 Записывает в p.v значение p.p = 0
95 Записывает в iocp_service_ значение iocp_service
```

<a id="sym-1615807"></a>

## boost::asio::detail::win_iocp_overlapped_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_overlapped_ptr.hpp, строка 99 · function

```
OVERLAPPED * boost::asio::detail::win_iocp_overlapped_ptr::get()
```

AST · строки 99–102

```
101 Возвращает ptr_
```

<a id="sym-1615808"></a>

## boost::asio::detail::win_iocp_overlapped_ptr::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_overlapped_ptr.hpp, строка 105 · function

```
const OVERLAPPED * boost::asio::detail::win_iocp_overlapped_ptr::get() const
```

AST · строки 105–108

```
107 Возвращает ptr_
```

<a id="sym-1615809"></a>

## boost::asio::detail::win_iocp_overlapped_ptr::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_overlapped_ptr.hpp, строка 111 · function

```
OVERLAPPED * boost::asio::detail::win_iocp_overlapped_ptr::release()
```

AST · строки 111–120

```
113 Если (ptr_)
114   Вызывает iocp_service_->on_pending(ptr_)
116 Объявляет — OVERLAPPED* tmp = ptr_;
117 Записывает в ptr_ значение 0
118 Записывает в iocp_service_ значение 0
119 Возвращает tmp
```

<a id="sym-1615810"></a>

## boost::asio::detail::win_iocp_overlapped_ptr::complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_overlapped_ptr.hpp, строка 123 · function

```
void boost::asio::detail::win_iocp_overlapped_ptr::complete(const boost::system::error_code & ec,std::size_t bytes_transferred)
```

AST · строки 123–133

```
126 Если (ptr_)
128   Вызывает iocp_service_->on_completion(ptr_, ec, static_cast<DWORD>(bytes_transferred))
130   Записывает в ptr_ значение 0
131   Записывает в iocp_service_ значение 0
```

<a id="sym-1615811"></a>

## boost::asio::detail::win_iocp_overlapped_ptr::get_iocp_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_overlapped_ptr.hpp, строка 137 · function

```
win_iocp_io_context * boost::asio::detail::win_iocp_overlapped_ptr::get_iocp_service(const Executor & ex,enable_if_t<can_query<const Executor &,execution::context_t>::value> * =0)
```

AST · строки 137–144

```
142 Возвращает &use_service<win_iocp_io_context>( boost::asio::query(ex, execution::context))
```

<a id="sym-1615812"></a>

## boost::asio::detail::win_iocp_overlapped_ptr::get_iocp_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_overlapped_ptr.hpp, строка 147 · function

```
win_iocp_io_context * boost::asio::detail::win_iocp_overlapped_ptr::get_iocp_service(const Executor & ex,enable_if_t<!can_query<const Executor &,execution::context_t>::value> * =0)
```

AST · строки 147–153

```
152 Возвращает &use_service<win_iocp_io_context>(ex.context())
```

<a id="sym-1615813"></a>

## boost::asio::detail::win_iocp_overlapped_ptr::get_iocp_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_overlapped_ptr.hpp, строка 155 · function

```
win_iocp_io_context * boost::asio::detail::win_iocp_overlapped_ptr::get_iocp_service(const io_context::executor_type & ex)
```

AST · строки 155–159

```
158 Возвращает &boost::asio::query(ex, execution::context).impl_
```

<a id="sym-1615814"></a>

## boost::asio::detail::win_iocp_serial_port_service::win_iocp_serial_port_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 46 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::win_iocp_serial_port_service::win_iocp_serial_port_service(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615815"></a>

## boost::asio::detail::win_iocp_serial_port_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 49 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_serial_port_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1615816"></a>

## boost::asio::detail::win_iocp_serial_port_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 52 · function

```
void boost::asio::detail::win_iocp_serial_port_service::construct(implementation_type & impl)
```

Передаёт управление handle_service_.construct с аргументами impl. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает handle_service_.construct(impl)
```

<a id="sym-1615817"></a>

## boost::asio::detail::win_iocp_serial_port_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 58 · function

```
void boost::asio::detail::win_iocp_serial_port_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

Передаёт управление handle_service_.move_construct с аргументами impl, other_impl. Сам вызов записан как отдельная инструкция.

AST · строки 58–62

```
61 Вызывает handle_service_.move_construct(impl, other_impl)
```

<a id="sym-1615818"></a>

## boost::asio::detail::win_iocp_serial_port_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 65 · function

```
void boost::asio::detail::win_iocp_serial_port_service::move_assign(implementation_type & impl,win_iocp_serial_port_service & other_service,implementation_type & other_impl)
```

Передаёт управление handle_service_.move_assign с аргументами impl, other_service.handle_service_, other_impl. Сам вызов записан как отдельная инструкция.

AST · строки 65–71

```
69 Вызывает handle_service_.move_assign(impl, other_service.handle_service_, other_impl)
```

<a id="sym-1615819"></a>

## boost::asio::detail::win_iocp_serial_port_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 74 · function

```
void boost::asio::detail::win_iocp_serial_port_service::destroy(implementation_type & impl)
```

Передаёт управление handle_service_.destroy с аргументами impl. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает handle_service_.destroy(impl)
```

<a id="sym-1615820"></a>

## boost::asio::detail::win_iocp_serial_port_service::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 80 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_iocp_serial_port_service::open(implementation_type & impl,const std::string & device,boost::system::error_code & ec)
```

Комментарий исходника

```
Open the serial port using the specified device name.
```

<a id="sym-1615821"></a>

## boost::asio::detail::win_iocp_serial_port_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 84 · function

```
boost::system::error_code boost::asio::detail::win_iocp_serial_port_service::assign(implementation_type & impl,const native_handle_type & handle,boost::system::error_code & ec)
```

Возвращает результат handle_service_.assign с аргументами impl, handle, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–88

```
87 Возвращает handle_service_.assign(impl, handle, ec)
```

<a id="sym-1615822"></a>

## boost::asio::detail::win_iocp_serial_port_service::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 91 · function

```
bool boost::asio::detail::win_iocp_serial_port_service::is_open(const implementation_type & impl) const
```

Возвращает результат handle_service_.is_open с аргументами impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает handle_service_.is_open(impl)
```

<a id="sym-1615823"></a>

## boost::asio::detail::win_iocp_serial_port_service::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 97 · function

```
boost::system::error_code boost::asio::detail::win_iocp_serial_port_service::close(implementation_type & impl,boost::system::error_code & ec)
```

Возвращает результат handle_service_.close с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–101

```
100 Возвращает handle_service_.close(impl, ec)
```

<a id="sym-1615824"></a>

## boost::asio::detail::win_iocp_serial_port_service::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 104 · function

```
native_handle_type boost::asio::detail::win_iocp_serial_port_service::native_handle(implementation_type & impl)
```

Возвращает результат handle_service_.native_handle с аргументами impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает handle_service_.native_handle(impl)
```

<a id="sym-1615825"></a>

## boost::asio::detail::win_iocp_serial_port_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 110 · function

```
boost::system::error_code boost::asio::detail::win_iocp_serial_port_service::cancel(implementation_type & impl,boost::system::error_code & ec)
```

Возвращает результат handle_service_.cancel с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–114

```
113 Возвращает handle_service_.cancel(impl, ec)
```

<a id="sym-1615826"></a>

## boost::asio::detail::win_iocp_serial_port_service::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 118 · function

```
boost::system::error_code boost::asio::detail::win_iocp_serial_port_service::set_option(implementation_type & impl,const SettableSerialPortOption & option,boost::system::error_code & ec)
```

Возвращает результат do_set_option с аргументами impl, &win_iocp_serial_port_service::store_option<SettableSerialPortOption>, &option, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–124

```
121 Возвращает do_set_option(impl, &win_iocp_serial_port_service::store_option<SettableSerialPortOption>, &option, ec)
```

<a id="sym-1615827"></a>

## boost::asio::detail::win_iocp_serial_port_service::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 128 · function

```
boost::system::error_code boost::asio::detail::win_iocp_serial_port_service::get_option(const implementation_type & impl,GettableSerialPortOption & option,boost::system::error_code & ec) const
```

Возвращает результат do_get_option с аргументами impl, &win_iocp_serial_port_service::load_option<GettableSerialPortOption>, &option, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–134

```
131 Возвращает do_get_option(impl, &win_iocp_serial_port_service::load_option<GettableSerialPortOption>, &option, ec)
```

<a id="sym-1615828"></a>

## boost::asio::detail::win_iocp_serial_port_service::send_break

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 137 · function

```
boost::system::error_code boost::asio::detail::win_iocp_serial_port_service::send_break(implementation_type &,boost::system::error_code & ec)
```

AST · строки 137–143

```
140 Записывает в ec значение boost::asio::error::operation_not_supported
141 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
142 Возвращает ec
```

<a id="sym-1615829"></a>

## boost::asio::detail::win_iocp_serial_port_service::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 147 · function

```
size_t boost::asio::detail::win_iocp_serial_port_service::write_some(implementation_type & impl,const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат handle_service_.write_some с аргументами impl, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–151

```
150 Возвращает handle_service_.write_some(impl, buffers, ec)
```

<a id="sym-1615830"></a>

## boost::asio::detail::win_iocp_serial_port_service::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 156 · function

```
void boost::asio::detail::win_iocp_serial_port_service::async_write_some(implementation_type & impl,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление handle_service_.async_write_some с аргументами impl, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 156–161

```
160 Вызывает handle_service_.async_write_some(impl, buffers, handler, io_ex)
```

<a id="sym-1615831"></a>

## boost::asio::detail::win_iocp_serial_port_service::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 165 · function

```
size_t boost::asio::detail::win_iocp_serial_port_service::read_some(implementation_type & impl,const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат handle_service_.read_some с аргументами impl, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–169

```
168 Возвращает handle_service_.read_some(impl, buffers, ec)
```

<a id="sym-1615832"></a>

## boost::asio::detail::win_iocp_serial_port_service::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 175 · function

```
void boost::asio::detail::win_iocp_serial_port_service::async_read_some(implementation_type & impl,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление handle_service_.async_read_some с аргументами impl, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 175–180

```
179 Вызывает handle_service_.async_read_some(impl, buffers, handler, io_ex)
```

<a id="sym-1615833"></a>

## boost::asio::detail::win_iocp_serial_port_service::store_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 189 · function

```
boost::system::error_code boost::asio::detail::win_iocp_serial_port_service::store_option(const void * option,::DCB & storage,boost::system::error_code & ec)
```

AST · строки 189–194

```
192 Вызывает static_cast<const SettableSerialPortOption*>(option)->store(storage, ec)
193 Возвращает ec
```

<a id="sym-1615834"></a>

## boost::asio::detail::win_iocp_serial_port_service::do_set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 197 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_iocp_serial_port_service::do_set_option(implementation_type & impl,store_function_type store,const void * option,boost::system::error_code & ec)
```

Комментарий исходника

```
Helper function to set a serial port option.
```

<a id="sym-1615835"></a>

## boost::asio::detail::win_iocp_serial_port_service::load_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 207 · function

```
boost::system::error_code boost::asio::detail::win_iocp_serial_port_service::load_option(void * option,const::DCB & storage,boost::system::error_code & ec)
```

AST · строки 207–212

```
210 Вызывает static_cast<GettableSerialPortOption*>(option)->load(storage, ec)
211 Возвращает ec
```

<a id="sym-1615836"></a>

## boost::asio::detail::win_iocp_serial_port_service::do_get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_serial_port_service.hpp, строка 215 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_iocp_serial_port_service::do_get_option(const implementation_type & impl,load_function_type load,void * option,boost::system::error_code & ec) const
```

Комментарий исходника

```
Helper function to get a serial port option.
```

<a id="sym-1615837"></a>

## boost::asio::detail::win_iocp_socket_accept_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_accept_op.hpp, строка 43 · prototype

```
boost::asio::detail::win_iocp_socket_accept_op::BOOST_ASIO_DEFINE_HANDLER_PTR(win_iocp_socket_accept_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615838"></a>

## boost::asio::detail::win_iocp_socket_accept_op::win_iocp_socket_accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_accept_op.hpp, строка 45 · function

```
boost::asio::detail::win_iocp_socket_accept_op::win_iocp_socket_accept_op(win_iocp_socket_service_base & socket_service,socket_type socket,Socket & peer,const Protocol & protocol,typename Protocol::endpoint * peer_endpoint,bool enable_connection_aborted,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 45–61

```
49 Инициализирует — : operation(&win_iocp_socket_accept_op::do_complete), socket_service_(socket_service), socket_(socket), peer_(peer), protocol_(protocol), peer_endpoint_(peer_endpoint), enable_connection_aborted_(enable_connection_aborted), proxy_op_(0), cancel_requested_(0), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
60 Пустое тело функции.
```

<a id="sym-1615839"></a>

## boost::asio::detail::win_iocp_socket_accept_op::new_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_accept_op.hpp, строка 63 · function

```
socket_holder & boost::asio::detail::win_iocp_socket_accept_op::new_socket()
```

Границы Ctags · строки 63–66

```
65 Возвращает new_socket_
```

<a id="sym-1615840"></a>

## boost::asio::detail::win_iocp_socket_accept_op::output_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_accept_op.hpp, строка 68 · function

```
void * boost::asio::detail::win_iocp_socket_accept_op::output_buffer()
```

AST · строки 68–71

```
70 Возвращает output_buffer_
```

<a id="sym-1615841"></a>

## boost::asio::detail::win_iocp_socket_accept_op::address_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_accept_op.hpp, строка 73 · function

```
DWORD boost::asio::detail::win_iocp_socket_accept_op::address_length()
```

AST · строки 73–76

```
75 Возвращает sizeof(sockaddr_storage_type) + 16
```

<a id="sym-1615842"></a>

## boost::asio::detail::win_iocp_socket_accept_op::enable_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_accept_op.hpp, строка 78 · function

```
void boost::asio::detail::win_iocp_socket_accept_op::enable_cancellation(long * cancel_requested,operation * proxy_op)
```

AST · строки 78–82

```
80 Записывает в cancel_requested_ значение cancel_requested
81 Записывает в proxy_op_ значение proxy_op
```

<a id="sym-1615843"></a>

## boost::asio::detail::win_iocp_socket_accept_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_accept_op.hpp, строка 84 · function

```
void boost::asio::detail::win_iocp_socket_accept_op::do_complete(void * owner,operation * base,const boost::system::error_code & result_ec,std::size_t)
```

AST с фрагментами · строки 84–165

```
88 Объявляет — boost::system::error_code ec(result_ec);
91 Вызывает BOOST_ASIO_ASSUME(base != 0)
92 Объявляет — win_iocp_socket_accept_op* o(static_cast<win_iocp_socket_accept_op*>(base));
93 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
95 Если (owner)
97   Объявляет — typename Protocol::endpoint peer_endpoint;
98   Объявляет — std::size_t addr_len = peer_endpoint.capacity();
99   Вызывает socket_ops::complete_iocp_accept(o->socket_, o->output_buffer(), o->address_length(), peer_endpoint.data(), &addr_len, o->new_socket_.get(), ec)
106   Если (ec == boost::asio::error::connection_aborted && !o->enable_connection_aborted_)
109     Вызывает o->reset()
110     Если (o->proxy_op_)
111       Вызывает o->proxy_op_->reset()
112     Вызывает o->socket_service_.restart_accept_op(o->socket_, o->new_socket_, o->protocol_.family(), o->protocol_.type(), o->protocol_.protocol(), o->output_buffer(), o->address_length(), o->cancel_requested_, o->proxy_op_ ? o->proxy_op_ : o)
117     Записывает в p.v значение p.p = 0
118     Завершает вызов без значения
123   Если (!ec)
125     Вызывает o->peer_.assign(o->protocol_, typename Socket::native_handle_type( o->new_socket_.get(), peer_endpoint), ec)
128     Если (!ec)
129       Вызывает o->new_socket_.release()
133   Если (o->peer_endpoint_)
134     Записывает в *o->peer_endpoint_ значение peer_endpoint
137 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
140 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
144 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
152 Объявляет — detail::binder1<Handler, boost::system::error_code> handler(o->handler_, ec);
154 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
155 Вызывает p.reset()
158 Если (owner)
160   Объявляет — fenced_block b(fenced_block::half);
161   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
162   Вызывает w.complete(handler, handler.handler_)
163   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615844"></a>

## boost::asio::detail::win_iocp_socket_move_accept_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_accept_op.hpp, строка 187 · prototype

```
boost::asio::detail::win_iocp_socket_move_accept_op::BOOST_ASIO_DEFINE_HANDLER_PTR(win_iocp_socket_move_accept_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615845"></a>

## boost::asio::detail::win_iocp_socket_move_accept_op::win_iocp_socket_move_accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_accept_op.hpp, строка 189 · function

```
boost::asio::detail::win_iocp_socket_move_accept_op::win_iocp_socket_move_accept_op(win_iocp_socket_service_base & socket_service,socket_type socket,const Protocol & protocol,const PeerIoExecutor & peer_io_ex,typename Protocol::endpoint * peer_endpoint,bool enable_connection_aborted,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 189–206

```
194 Инициализирует — : operation(&win_iocp_socket_move_accept_op::do_complete), socket_service_(socket_service), socket_(socket), peer_(peer_io_ex), protocol_(protocol), peer_endpoint_(peer_endpoint), enable_connection_aborted_(enable_connection_aborted), cancel_requested_(0), proxy_op_(0), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
205 Пустое тело функции.
```

<a id="sym-1615846"></a>

## boost::asio::detail::win_iocp_socket_move_accept_op::new_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_accept_op.hpp, строка 208 · function

```
socket_holder & boost::asio::detail::win_iocp_socket_move_accept_op::new_socket()
```

Границы Ctags · строки 208–211

```
210 Возвращает new_socket_
```

<a id="sym-1615847"></a>

## boost::asio::detail::win_iocp_socket_move_accept_op::output_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_accept_op.hpp, строка 213 · function

```
void * boost::asio::detail::win_iocp_socket_move_accept_op::output_buffer()
```

AST · строки 213–216

```
215 Возвращает output_buffer_
```

<a id="sym-1615848"></a>

## boost::asio::detail::win_iocp_socket_move_accept_op::address_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_accept_op.hpp, строка 218 · function

```
DWORD boost::asio::detail::win_iocp_socket_move_accept_op::address_length()
```

AST · строки 218–221

```
220 Возвращает sizeof(sockaddr_storage_type) + 16
```

<a id="sym-1615849"></a>

## boost::asio::detail::win_iocp_socket_move_accept_op::enable_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_accept_op.hpp, строка 223 · function

```
void boost::asio::detail::win_iocp_socket_move_accept_op::enable_cancellation(long * cancel_requested,operation * proxy_op)
```

AST · строки 223–227

```
225 Записывает в cancel_requested_ значение cancel_requested
226 Записывает в proxy_op_ значение proxy_op
```

<a id="sym-1615850"></a>

## boost::asio::detail::win_iocp_socket_move_accept_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_accept_op.hpp, строка 229 · function

```
void boost::asio::detail::win_iocp_socket_move_accept_op::do_complete(void * owner,operation * base,const boost::system::error_code & result_ec,std::size_t)
```

AST с фрагментами · строки 229–313

```
233 Объявляет — boost::system::error_code ec(result_ec);
236 Вызывает BOOST_ASIO_ASSUME(base != 0)
237 Объявляет — win_iocp_socket_move_accept_op* o( static_cast<win_iocp_socket_move_accept_op*>(base));
239 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
241 Если (owner)
243   Объявляет — typename Protocol::endpoint peer_endpoint;
244   Объявляет — std::size_t addr_len = peer_endpoint.capacity();
245   Вызывает socket_ops::complete_iocp_accept(o->socket_, o->output_buffer(), o->address_length(), peer_endpoint.data(), &addr_len, o->new_socket_.get(), ec)
252   Если (ec == boost::asio::error::connection_aborted && !o->enable_connection_aborted_)
255     Вызывает o->reset()
256     Если (o->proxy_op_)
257       Вызывает o->proxy_op_->reset()
258     Вызывает o->socket_service_.restart_accept_op(o->socket_, o->new_socket_, o->protocol_.family(), o->protocol_.type(), o->protocol_.protocol(), o->output_buffer(), o->address_length(), o->cancel_requested_, o->proxy_op_ ? o->proxy_op_ : o)
263     Записывает в p.v значение p.p = 0
264     Завершает вызов без значения
269   Если (!ec)
271     Вызывает o->peer_.assign(o->protocol_, typename Protocol::socket::native_handle_type( o->new_socket_.get(), peer_endpoint), ec)
274     Если (!ec)
275       Вызывает o->new_socket_.release()
279   Если (o->peer_endpoint_)
280     Записывает в *o->peer_endpoint_ значение peer_endpoint
283 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
286 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
290 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
298 Объявляет — detail::move_binder2<Handler, boost::system::error_code, peer_socket_type> handler(0, static_cast<Handler&&>(o->handler_), ec, static_cast<peer_socket_type&&>(o->peer_));
302 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
303 Вызывает p.reset()
306 Если (owner)
308   Объявляет — fenced_block b(fenced_block::half);
309   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, "..."))
310   Вызывает w.complete(handler, handler.handler_)
311   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615851"></a>

## boost::asio::detail::win_iocp_socket_connect_op_base::win_iocp_socket_connect_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_connect_op.hpp, строка 40 · function

```
boost::asio::detail::win_iocp_socket_connect_op_base::win_iocp_socket_connect_op_base(socket_type socket,func_type complete_func)
```

AST · строки 40–46

```
41 Инициализирует — : reactor_op(boost::system::error_code(), &win_iocp_socket_connect_op_base::do_perform, complete_func), socket_(socket), connect_ex_(false)
45 Пустое тело функции.
```

<a id="sym-1615852"></a>

## boost::asio::detail::win_iocp_socket_connect_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_connect_op.hpp, строка 48 · function

```
status boost::asio::detail::win_iocp_socket_connect_op_base::do_perform(reactor_op * base)
```

AST · строки 48–56

```
50 Вызывает BOOST_ASIO_ASSUME(base != 0)
51 Объявляет — win_iocp_socket_connect_op_base* o( static_cast<win_iocp_socket_connect_op_base*>(base));
54 Возвращает socket_ops::non_blocking_connect( o->socket_, o->ec_) ? done : not_done
```

<a id="sym-1615853"></a>

## boost::asio::detail::win_iocp_socket_connect_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_connect_op.hpp, строка 66 · prototype

```
boost::asio::detail::win_iocp_socket_connect_op::BOOST_ASIO_DEFINE_HANDLER_PTR(win_iocp_socket_connect_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615854"></a>

## boost::asio::detail::win_iocp_socket_connect_op::win_iocp_socket_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_connect_op.hpp, строка 68 · function

```
boost::asio::detail::win_iocp_socket_connect_op::win_iocp_socket_connect_op(socket_type socket,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 68–75

```
70 Инициализирует — : win_iocp_socket_connect_op_base(socket, &win_iocp_socket_connect_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
74 Пустое тело функции.
```

<a id="sym-1615855"></a>

## boost::asio::detail::win_iocp_socket_connect_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_connect_op.hpp, строка 77 · function

```
void boost::asio::detail::win_iocp_socket_connect_op::do_complete(void * owner,operation * base,const boost::system::error_code & result_ec,std::size_t)
```

AST · строки 77–125

```
81 Объявляет — boost::system::error_code ec(result_ec);
84 Вызывает BOOST_ASIO_ASSUME(base != 0)
85 Объявляет — win_iocp_socket_connect_op* o( static_cast<win_iocp_socket_connect_op*>(base));
87 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
89 Если (owner)
91   Если (o->connect_ex_)
92     Вызывает socket_ops::complete_iocp_connect(o->socket_, ec)
93   Иначе
94     Записывает в ec значение o->ec_
97 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
100 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
104 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
112 Объявляет — detail::binder1<Handler, boost::system::error_code> handler(o->handler_, ec);
114 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
115 Вызывает p.reset()
118 Если (owner)
120   Объявляет — fenced_block b(fenced_block::half);
121   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
122   Вызывает w.complete(handler, handler.handler_)
123   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615856"></a>

## boost::asio::detail::win_iocp_socket_recv_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_recv_op.hpp, строка 42 · prototype

```
boost::asio::detail::win_iocp_socket_recv_op::BOOST_ASIO_DEFINE_HANDLER_PTR(win_iocp_socket_recv_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615857"></a>

## boost::asio::detail::win_iocp_socket_recv_op::win_iocp_socket_recv_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_recv_op.hpp, строка 44 · function

```
boost::asio::detail::win_iocp_socket_recv_op::win_iocp_socket_recv_op(socket_ops::state_type state,socket_ops::weak_cancel_token_type cancel_token,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 44–55

```
48 Инициализирует — : operation(&win_iocp_socket_recv_op::do_complete), state_(state), cancel_token_(cancel_token), buffers_(buffers), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
54 Пустое тело функции.
```

<a id="sym-1615858"></a>

## boost::asio::detail::win_iocp_socket_recv_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_recv_op.hpp, строка 57 · function

```
void boost::asio::detail::win_iocp_socket_recv_op::do_complete(void * owner,operation * base,const boost::system::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 57–110

```
61 Объявляет — boost::system::error_code ec(result_ec);
64 Вызывает BOOST_ASIO_ASSUME(base != 0)
65 Объявляет — win_iocp_socket_recv_op* o(static_cast<win_iocp_socket_recv_op*>(base));
66 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
68 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
71 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
75 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING)
77   Если (owner)
79     Вызывает buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::validate(o->buffers_)
84 Вызывает socket_ops::complete_iocp_recv(o->state_, o->cancel_token_, buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::all_empty(o->buffers_), ec, bytes_transferred)
89 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
97 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, ec, bytes_transferred);
99 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
100 Вызывает p.reset()
103 Если (owner)
105   Объявляет — fenced_block b(fenced_block::half);
106   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
107   Вызывает w.complete(handler, handler.handler_)
108   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615859"></a>

## boost::asio::detail::win_iocp_socket_recvfrom_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_recvfrom_op.hpp, строка 43 · prototype

```
boost::asio::detail::win_iocp_socket_recvfrom_op::BOOST_ASIO_DEFINE_HANDLER_PTR(win_iocp_socket_recvfrom_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615860"></a>

## boost::asio::detail::win_iocp_socket_recvfrom_op::win_iocp_socket_recvfrom_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_recvfrom_op.hpp, строка 45 · function

```
boost::asio::detail::win_iocp_socket_recvfrom_op::win_iocp_socket_recvfrom_op(Endpoint & endpoint,socket_ops::weak_cancel_token_type cancel_token,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 45–57

```
49 Инициализирует — : operation(&win_iocp_socket_recvfrom_op::do_complete), endpoint_(endpoint), endpoint_size_(static_cast<int>(endpoint.capacity())), cancel_token_(cancel_token), buffers_(buffers), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
56 Пустое тело функции.
```

<a id="sym-1615861"></a>

## boost::asio::detail::win_iocp_socket_recvfrom_op::endpoint_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_recvfrom_op.hpp, строка 59 · function

```
int & boost::asio::detail::win_iocp_socket_recvfrom_op::endpoint_size()
```

Границы Ctags · строки 59–62

```
61 Возвращает endpoint_size_
```

<a id="sym-1615862"></a>

## boost::asio::detail::win_iocp_socket_recvfrom_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_recvfrom_op.hpp, строка 64 · function

```
void boost::asio::detail::win_iocp_socket_recvfrom_op::do_complete(void * owner,operation * base,const boost::system::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 64–118

```
68 Объявляет — boost::system::error_code ec(result_ec);
71 Вызывает BOOST_ASIO_ASSUME(base != 0)
72 Объявляет — win_iocp_socket_recvfrom_op* o( static_cast<win_iocp_socket_recvfrom_op*>(base));
74 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
76 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
79 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
83 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING)
85   Если (owner)
87     Вызывает buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::validate(o->buffers_)
92 Вызывает socket_ops::complete_iocp_recvfrom(o->cancel_token_, ec)
95 Вызывает o->endpoint_.resize(o->endpoint_size_)
97 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
105 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, ec, bytes_transferred);
107 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
108 Вызывает p.reset()
111 Если (owner)
113   Объявляет — fenced_block b(fenced_block::half);
114   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
115   Вызывает w.complete(handler, handler.handler_)
116   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615863"></a>

## boost::asio::detail::win_iocp_socket_recvmsg_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_recvmsg_op.hpp, строка 43 · prototype

```
boost::asio::detail::win_iocp_socket_recvmsg_op::BOOST_ASIO_DEFINE_HANDLER_PTR(win_iocp_socket_recvmsg_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615864"></a>

## boost::asio::detail::win_iocp_socket_recvmsg_op::win_iocp_socket_recvmsg_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_recvmsg_op.hpp, строка 45 · function

```
boost::asio::detail::win_iocp_socket_recvmsg_op::win_iocp_socket_recvmsg_op(socket_ops::weak_cancel_token_type cancel_token,const MutableBufferSequence & buffers,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 45–57

```
50 Инициализирует — : operation(&win_iocp_socket_recvmsg_op::do_complete), cancel_token_(cancel_token), buffers_(buffers), out_flags_(out_flags), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
56 Пустое тело функции.
```

<a id="sym-1615865"></a>

## boost::asio::detail::win_iocp_socket_recvmsg_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_recvmsg_op.hpp, строка 59 · function

```
void boost::asio::detail::win_iocp_socket_recvmsg_op::do_complete(void * owner,operation * base,const boost::system::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 59–111

```
63 Объявляет — boost::system::error_code ec(result_ec);
66 Вызывает BOOST_ASIO_ASSUME(base != 0)
67 Объявляет — win_iocp_socket_recvmsg_op* o( static_cast<win_iocp_socket_recvmsg_op*>(base));
69 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
71 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
74 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
78 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING)
80   Если (owner)
82     Вызывает buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::validate(o->buffers_)
87 Вызывает socket_ops::complete_iocp_recvmsg(o->cancel_token_, ec)
88 Записывает в o->out_flags_ значение 0
90 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
98 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, ec, bytes_transferred);
100 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
101 Вызывает p.reset()
104 Если (owner)
106   Объявляет — fenced_block b(fenced_block::half);
107   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
108   Вызывает w.complete(handler, handler.handler_)
109   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615866"></a>

## boost::asio::detail::win_iocp_socket_send_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_send_op.hpp, строка 42 · prototype

```
boost::asio::detail::win_iocp_socket_send_op::BOOST_ASIO_DEFINE_HANDLER_PTR(win_iocp_socket_send_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615867"></a>

## boost::asio::detail::win_iocp_socket_send_op::win_iocp_socket_send_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_send_op.hpp, строка 44 · function

```
boost::asio::detail::win_iocp_socket_send_op::win_iocp_socket_send_op(socket_ops::weak_cancel_token_type cancel_token,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 44–53

```
47 Инициализирует — : operation(&win_iocp_socket_send_op::do_complete), cancel_token_(cancel_token), buffers_(buffers), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
52 Пустое тело функции.
```

<a id="sym-1615868"></a>

## boost::asio::detail::win_iocp_socket_send_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_send_op.hpp, строка 55 · function

```
void boost::asio::detail::win_iocp_socket_send_op::do_complete(void * owner,operation * base,const boost::system::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 55–105

```
59 Объявляет — boost::system::error_code ec(result_ec);
62 Вызывает BOOST_ASIO_ASSUME(base != 0)
63 Объявляет — win_iocp_socket_send_op* o(static_cast<win_iocp_socket_send_op*>(base));
64 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
66 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
69 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
73 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING)
75   Если (owner)
77     Вызывает buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence>::validate(o->buffers_)
82 Вызывает socket_ops::complete_iocp_send(o->cancel_token_, ec)
84 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
92 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, ec, bytes_transferred);
94 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
95 Вызывает p.reset()
98 Если (owner)
100   Объявляет — fenced_block b(fenced_block::half);
101   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
102   Вызывает w.complete(handler, handler.handler_)
103   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615869"></a>

## boost::asio::detail::win_iocp_socket_service::native_handle_type::native_handle_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 68 · function

```
boost::asio::detail::win_iocp_socket_service::native_handle_type::native_handle_type(socket_type s)
```

AST · строки 68–72

```
69 Инициализирует — : socket_(s), have_remote_endpoint_(false)
71 Пустое тело функции.
```

<a id="sym-1615870"></a>

## boost::asio::detail::win_iocp_socket_service::native_handle_type::native_handle_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 74 · function

```
boost::asio::detail::win_iocp_socket_service::native_handle_type::native_handle_type(socket_type s,const endpoint_type & ep)
```

AST · строки 74–79

```
75 Инициализирует — : socket_(s), have_remote_endpoint_(true), remote_endpoint_(ep)
78 Пустое тело функции.
```

<a id="sym-1615871"></a>

## boost::asio::detail::win_iocp_socket_service::native_handle_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 81 · function

```
void boost::asio::detail::win_iocp_socket_service::native_handle_type::operator =(socket_type s)
```

AST · строки 81–86

```
83 Записывает в socket_ значение s
84 Записывает в have_remote_endpoint_ значение false
85 Записывает в remote_endpoint_ значение endpoint_type()
```

<a id="sym-1615872"></a>

## boost::asio::detail::win_iocp_socket_service::native_handle_type::operator socket_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 88 · function

```
boost::asio::detail::win_iocp_socket_service::native_handle_type::operator socket_type() const
```

Границы Ctags · строки 88–91

```
90 Возвращает socket_
```

<a id="sym-1615873"></a>

## boost::asio::detail::win_iocp_socket_service::native_handle_type::have_remote_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 93 · function

```
bool boost::asio::detail::win_iocp_socket_service::native_handle_type::have_remote_endpoint() const
```

AST · строки 93–96

```
95 Возвращает have_remote_endpoint_
```

<a id="sym-1615874"></a>

## boost::asio::detail::win_iocp_socket_service::native_handle_type::remote_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 98 · function

```
endpoint_type boost::asio::detail::win_iocp_socket_service::native_handle_type::remote_endpoint() const
```

AST · строки 98–101

```
100 Возвращает remote_endpoint_
```

<a id="sym-1615875"></a>

## boost::asio::detail::win_iocp_socket_service::implementation_type::implementation_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 114 · function

```
boost::asio::detail::win_iocp_socket_service::implementation_type::implementation_type()
```

AST · строки 114–119

```
115 Инициализирует — : protocol_(endpoint_type().protocol()), have_remote_endpoint_(false), remote_endpoint_()
118 Пустое тело функции.
```

<a id="sym-1615876"></a>

## boost::asio::detail::win_iocp_socket_service::win_iocp_socket_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 132 · function

```
boost::asio::detail::win_iocp_socket_service::win_iocp_socket_service(execution_context & context)
```

AST · строки 132–137

```
133 Инициализирует — : execution_context_service_base< win_iocp_socket_service<Protocol>>(context), win_iocp_socket_service_base(context)
136 Пустое тело функции.
```

<a id="sym-1615877"></a>

## boost::asio::detail::win_iocp_socket_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 140 · function

```
void boost::asio::detail::win_iocp_socket_service::shutdown()
```

Передаёт управление this->base_shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает this->base_shutdown()
```

<a id="sym-1615878"></a>

## boost::asio::detail::win_iocp_socket_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 146 · function

```
void boost::asio::detail::win_iocp_socket_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

AST · строки 146–159

```
149 Вызывает this->base_move_construct(impl, other_impl)
151 Записывает в impl.protocol_ значение other_impl.protocol_
152 Записывает в other_impl.protocol_ значение endpoint_type().protocol()
154 Записывает в impl.have_remote_endpoint_ значение other_impl.have_remote_endpoint_
155 Записывает в other_impl.have_remote_endpoint_ значение false
157 Записывает в impl.remote_endpoint_ значение other_impl.remote_endpoint_
158 Записывает в other_impl.remote_endpoint_ значение endpoint_type()
```

<a id="sym-1615879"></a>

## boost::asio::detail::win_iocp_socket_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 162 · function

```
void boost::asio::detail::win_iocp_socket_service::move_assign(implementation_type & impl,win_iocp_socket_service_base & other_service,implementation_type & other_impl)
```

AST · строки 162–176

```
166 Вызывает this->base_move_assign(impl, other_service, other_impl)
168 Записывает в impl.protocol_ значение other_impl.protocol_
169 Записывает в other_impl.protocol_ значение endpoint_type().protocol()
171 Записывает в impl.have_remote_endpoint_ значение other_impl.have_remote_endpoint_
172 Записывает в other_impl.have_remote_endpoint_ значение false
174 Записывает в impl.remote_endpoint_ значение other_impl.remote_endpoint_
175 Записывает в other_impl.remote_endpoint_ значение endpoint_type()
```

<a id="sym-1615880"></a>

## boost::asio::detail::win_iocp_socket_service::converting_move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 180 · function

```
void boost::asio::detail::win_iocp_socket_service::converting_move_construct(implementation_type & impl,win_iocp_socket_service<Protocol1> &,typename win_iocp_socket_service<Protocol1>::implementation_type & other_impl)
```

AST с фрагментами · строки 180–195

```
185 Вызывает this->base_move_construct(impl, other_impl)
187 Записывает в impl.protocol_ значение protocol_type(other_impl.protocol_)
188 Обновляет other_impl.protocol_ операцией = typename с Protocol1::endpoint().protocol()
190 Записывает в impl.have_remote_endpoint_ значение other_impl.have_remote_endpoint_
191 Записывает в other_impl.have_remote_endpoint_ значение false
193 Записывает в impl.remote_endpoint_ значение other_impl.remote_endpoint_
194 Обновляет other_impl.remote_endpoint_ операцией = typename с Protocol1::endpoint()
```

<a id="sym-1615881"></a>

## boost::asio::detail::win_iocp_socket_service::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 198 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service::open(implementation_type & impl,const protocol_type & protocol,boost::system::error_code & ec)
```

AST · строки 198–211

```
201 Если (!do_open(impl, protocol.family(), protocol.type(), protocol.protocol(), ec))
204   Записывает в impl.protocol_ значение protocol
205   Записывает в impl.have_remote_endpoint_ значение false
206   Записывает в impl.remote_endpoint_ значение endpoint_type()
209 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
210 Возвращает ec
```

<a id="sym-1615882"></a>

## boost::asio::detail::win_iocp_socket_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 214 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service::assign(implementation_type & impl,const protocol_type & protocol,const native_handle_type & native_socket,boost::system::error_code & ec)
```

AST · строки 214–227

```
218 Если (!do_assign(impl, protocol.type(), native_socket, ec))
220   Записывает в impl.protocol_ значение protocol
221   Записывает в impl.have_remote_endpoint_ значение native_socket.have_remote_endpoint()
222   Записывает в impl.remote_endpoint_ значение native_socket.remote_endpoint()
225 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
226 Возвращает ec
```

<a id="sym-1615883"></a>

## boost::asio::detail::win_iocp_socket_service::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 230 · function

```
native_handle_type boost::asio::detail::win_iocp_socket_service::native_handle(implementation_type & impl)
```

AST · строки 230–235

```
232 Если (impl.have_remote_endpoint_)
233   Возвращает native_handle_type(impl.socket_, impl.remote_endpoint_)
234 Возвращает native_handle_type(impl.socket_)
```

<a id="sym-1615884"></a>

## boost::asio::detail::win_iocp_socket_service::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 238 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service::bind(implementation_type & impl,const endpoint_type & endpoint,boost::system::error_code & ec)
```

AST · строки 238–245

```
241 Вызывает socket_ops::bind(impl.socket_, endpoint.data(), endpoint.size(), ec)
243 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
244 Возвращает ec
```

<a id="sym-1615885"></a>

## boost::asio::detail::win_iocp_socket_service::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 249 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service::set_option(implementation_type & impl,const Option & option,boost::system::error_code & ec)
```

AST · строки 249–258

```
252 Вызывает socket_ops::setsockopt(impl.socket_, impl.state_, option.level(impl.protocol_), option.name(impl.protocol_), option.data(impl.protocol_), option.size(impl.protocol_), ec)
256 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
257 Возвращает ec
```

<a id="sym-1615886"></a>

## boost::asio::detail::win_iocp_socket_service::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 262 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service::get_option(const implementation_type & impl,Option & option,boost::system::error_code & ec) const
```

AST · строки 262–274

```
265 Объявляет — std::size_t size = option.size(impl.protocol_);
266 Вызывает socket_ops::getsockopt(impl.socket_, impl.state_, option.level(impl.protocol_), option.name(impl.protocol_), option.data(impl.protocol_), &size, ec)
269 Если (!ec)
270   Вызывает option.resize(impl.protocol_, size)
272 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
273 Возвращает ec
```

<a id="sym-1615887"></a>

## boost::asio::detail::win_iocp_socket_service::local_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 277 · function

```
endpoint_type boost::asio::detail::win_iocp_socket_service::local_endpoint(const implementation_type & impl,boost::system::error_code & ec) const
```

AST · строки 277–289

```
280 Объявляет — endpoint_type endpoint;
281 Объявляет — std::size_t addr_len = endpoint.capacity();
282 Если (socket_ops::getsockname(impl.socket_, endpoint.data(), &addr_len, ec))
284   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
285   Возвращает endpoint_type()
287 Вызывает endpoint.resize(addr_len)
288 Возвращает endpoint
```

<a id="sym-1615888"></a>

## boost::asio::detail::win_iocp_socket_service::remote_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 292 · function

```
endpoint_type boost::asio::detail::win_iocp_socket_service::remote_endpoint(const implementation_type & impl,boost::system::error_code & ec) const
```

AST · строки 292–305

```
295 Объявляет — endpoint_type endpoint = impl.remote_endpoint_;
296 Объявляет — std::size_t addr_len = endpoint.capacity();
297 Если (socket_ops::getpeername(impl.socket_, endpoint.data(), &addr_len, impl.have_remote_endpoint_, ec))
300   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
301   Возвращает endpoint_type()
303 Вызывает endpoint.resize(addr_len)
304 Возвращает endpoint
```

<a id="sym-1615889"></a>

## boost::asio::detail::win_iocp_socket_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 308 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service::shutdown(base_implementation_type & impl,socket_base::shutdown_type what,boost::system::error_code & ec)
```

AST · строки 308–313

```
311 Вызывает socket_ops::shutdown(impl.socket_, what, ec)
312 Возвращает ec
```

<a id="sym-1615890"></a>

## boost::asio::detail::win_iocp_socket_service::send_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 318 · function

```
size_t boost::asio::detail::win_iocp_socket_service::send_to(implementation_type & impl,const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST · строки 318–331

```
322 Объявляет — buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence> bufs(buffers);
325 Объявляет — size_t n = socket_ops::sync_sendto(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, destination.data(), destination.size(), ec);
329 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
330 Возвращает n
```

<a id="sym-1615891"></a>

## boost::asio::detail::win_iocp_socket_service::send_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 334 · function

```
size_t boost::asio::detail::win_iocp_socket_service::send_to(implementation_type & impl,const null_buffers &,const endpoint_type &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 334–342

```
339 Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
340 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
341 Возвращает 0
```

<a id="sym-1615892"></a>

## boost::asio::detail::win_iocp_socket_service::async_send_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 347 · function

```
void boost::asio::detail::win_iocp_socket_service::async_send_to(implementation_type & impl,const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 347–377

```
352 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
356 Операция — typedef win_iocp_socket_send_op< ConstBufferSequence, Handler, IoExecutor> op;
358 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
360 Объявляет — operation* o = p.p = new (p.v) op( impl.cancel_token_, buffers, handler, io_ex);
363 Вызывает BOOST_ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_send_to"))
366 Объявляет — buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence> bufs(buffers);
370 Если (slot.is_connected())
371   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.socket_, o)
373 Вызывает start_send_to_op(impl, bufs.buffers(), bufs.count(), destination.data(), static_cast<int>(destination.size()), flags, o)
376 Записывает в p.v значение p.p = 0
```

<a id="sym-1615893"></a>

## boost::asio::detail::win_iocp_socket_service::async_send_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 381 · function

```
void boost::asio::detail::win_iocp_socket_service::async_send_to(implementation_type & impl,const null_buffers &,const endpoint_type &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 381–396

```
386 Операция — typedef win_iocp_null_buffers_op<Handler, IoExecutor> op;
387 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
389 Объявляет — reactor_op* o = p.p = new (p.v) op(impl.cancel_token_, handler, io_ex);
391 Вызывает BOOST_ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_send_to(null_buffers)"))
394 Вызывает start_reactor_op(impl, select_reactor::write_op, o)
395 Записывает в p.v значение p.p = 0
```

<a id="sym-1615894"></a>

## boost::asio::detail::win_iocp_socket_service::receive_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 401 · function

```
size_t boost::asio::detail::win_iocp_socket_service::receive_from(implementation_type & impl,const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST · строки 401–419

```
406 Объявляет — buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs(buffers);
409 Объявляет — std::size_t addr_len = sender_endpoint.capacity();
410 Объявляет — std::size_t n = socket_ops::sync_recvfrom(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, sender_endpoint.data(), &addr_len, ec);
414 Если (!ec)
415   Вызывает sender_endpoint.resize(addr_len)
417 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
418 Возвращает n
```

<a id="sym-1615895"></a>

## boost::asio::detail::win_iocp_socket_service::receive_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 422 · function

```
size_t boost::asio::detail::win_iocp_socket_service::receive_from(implementation_type & impl,const null_buffers &,endpoint_type & sender_endpoint,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 422–434

```
427 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
430 Записывает в sender_endpoint значение endpoint_type()
432 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
433 Возвращает 0
```

<a id="sym-1615896"></a>

## boost::asio::detail::win_iocp_socket_service::async_receive_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 441 · function

```
void boost::asio::detail::win_iocp_socket_service::async_receive_from(implementation_type & impl,const MutableBufferSequence & buffers,endpoint_type & sender_endp,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 441–470

```
446 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
450 Операция — typedef win_iocp_socket_recvfrom_op<MutableBufferSequence, endpoint_type, Handler, IoExecutor> op;
452 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
454 Объявляет — operation* o = p.p = new (p.v) op(sender_endp, impl.cancel_token_, buffers, handler, io_ex);
457 Вызывает BOOST_ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_receive_from"))
460 Объявляет — buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs(buffers);
464 Если (slot.is_connected())
465   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.socket_, o)
467 Вызывает start_receive_from_op(impl, bufs.buffers(), bufs.count(), sender_endp.data(), flags, &p.p->endpoint_size(), o)
469 Записывает в p.v значение p.p = 0
```

<a id="sym-1615897"></a>

## boost::asio::detail::win_iocp_socket_service::async_receive_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 474 · function

```
void boost::asio::detail::win_iocp_socket_service::async_receive_from(implementation_type & impl,const null_buffers &,endpoint_type & sender_endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 474–511

```
478 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
482 Операция — typedef win_iocp_null_buffers_op<Handler, IoExecutor> op;
483 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
485 Записывает в p.p значение new (p.v) op(impl.cancel_token_, handler, io_ex)
487 Вызывает BOOST_ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_receive_from(null_buffers)"))
491 Записывает в sender_endpoint значение endpoint_type()
494 Объявляет — operation* iocp_op = p.p;
495 Если (slot.is_connected())
497   Записывает в p.p->cancellation_key_ значение iocp_op = &slot.template emplace<reactor_op_cancellation>( impl.socket_, iocp_op)
502 Объявляет — int op_type = start_null_buffers_receive_op(impl, flags, p.p, iocp_op);
503 Записывает в p.v значение p.p = 0
506 Если (slot.is_connected() && op_type != -1)
508   Вызывает static_cast<reactor_op_cancellation*>(iocp_op)->use_reactor( &get_reactor(), &impl.reactor_data_, op_type)
```

<a id="sym-1615898"></a>

## boost::asio::detail::win_iocp_socket_service::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 515 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service::accept(implementation_type & impl,Socket & peer,endpoint_type * peer_endpoint,boost::system::error_code & ec)
```

AST · строки 515–543

```
519 Если (peer.is_open())
521   Записывает в ec значение boost::asio::error::already_open
522   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
523   Возвращает ec
526 Объявляет — std::size_t addr_len = peer_endpoint ? peer_endpoint->capacity() : 0;
527 Объявляет — socket_holder new_socket(socket_ops::sync_accept(impl.socket_, impl.state_, peer_endpoint ? peer_endpoint->data() : 0, peer_endpoint ? &addr_len : 0, ec));
532 Если (new_socket.get() != invalid_socket)
534   Если (peer_endpoint)
535     Вызывает peer_endpoint->resize(addr_len)
536   Вызывает peer.assign(impl.protocol_, new_socket.get(), ec)
537   Если (!ec)
538     Вызывает new_socket.release()
541 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
542 Возвращает ec
```

<a id="sym-1615899"></a>

## boost::asio::detail::win_iocp_socket_service::async_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 548 · function

```
void boost::asio::detail::win_iocp_socket_service::async_accept(implementation_type & impl,Socket & peer,endpoint_type * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 548–581

```
551 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
555 Операция — typedef win_iocp_socket_accept_op<Socket, protocol_type, Handler, IoExecutor> op;
557 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
559 Объявляет — bool enable_connection_aborted = (impl.state_ & socket_ops::enable_connection_aborted) != 0;
561 Объявляет — operation* o = p.p = new (p.v) op(*this, impl.socket_, peer, impl.protocol_, peer_endpoint, enable_connection_aborted, handler, io_ex);
564 Вызывает BOOST_ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_accept"))
568 Если (slot.is_connected())
570   Объявляет — accept_op_cancellation* c = &slot.template emplace<accept_op_cancellation>(impl.socket_, o);
572   Вызывает p.p->enable_cancellation(c->get_cancel_requested(), c)
573   Записывает в o значение c
576 Вызывает start_accept_op(impl, peer.is_open(), p.p->new_socket(), impl.protocol_.family(), impl.protocol_.type(), impl.protocol_.protocol(), p.p->output_buffer(), p.p->address_length(), o)
580 Записывает в p.v значение p.p = 0
```

<a id="sym-1615900"></a>

## boost::asio::detail::win_iocp_socket_service::async_move_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 586 · function

```
void boost::asio::detail::win_iocp_socket_service::async_move_accept(implementation_type & impl,const PeerIoExecutor & peer_io_ex,endpoint_type * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 586–621

```
590 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
594 Операция — typedef win_iocp_socket_move_accept_op< protocol_type, PeerIoExecutor, Handler, IoExecutor> op;
596 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
598 Объявляет — bool enable_connection_aborted = (impl.state_ & socket_ops::enable_connection_aborted) != 0;
600 Объявляет — operation* o = p.p = new (p.v) op(*this, impl.socket_, impl.protocol_, peer_io_ex, peer_endpoint, enable_connection_aborted, handler, io_ex);
604 Вызывает BOOST_ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_accept"))
608 Если (slot.is_connected())
610   Объявляет — accept_op_cancellation* c = &slot.template emplace<accept_op_cancellation>(impl.socket_, o);
612   Вызывает p.p->enable_cancellation(c->get_cancel_requested(), c)
613   Записывает в o значение c
616 Вызывает start_accept_op(impl, false, p.p->new_socket(), impl.protocol_.family(), impl.protocol_.type(), impl.protocol_.protocol(), p.p->output_buffer(), p.p->address_length(), o)
620 Записывает в p.v значение p.p = 0
```

<a id="sym-1615901"></a>

## boost::asio::detail::win_iocp_socket_service::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 624 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service::connect(implementation_type & impl,const endpoint_type & peer_endpoint,boost::system::error_code & ec)
```

AST · строки 624–631

```
627 Вызывает socket_ops::sync_connect(impl.socket_, peer_endpoint.data(), peer_endpoint.size(), ec)
629 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
630 Возвращает ec
```

<a id="sym-1615902"></a>

## boost::asio::detail::win_iocp_socket_service::async_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service.hpp, строка 635 · function

```
void boost::asio::detail::win_iocp_socket_service::async_connect(implementation_type & impl,const endpoint_type & peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 635–671

```
639 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
643 Операция — typedef win_iocp_socket_connect_op<Handler, IoExecutor> op;
644 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
646 Записывает в p.p значение new (p.v) op(impl.socket_, handler, io_ex)
648 Вызывает BOOST_ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_connect"))
652 Объявляет — operation* iocp_op = p.p;
653 Если (slot.is_connected())
655   Записывает в p.p->cancellation_key_ значение iocp_op = &slot.template emplace<reactor_op_cancellation>( impl.socket_, iocp_op)
660 Объявляет — int op_type = start_connect_op(impl, impl.protocol_.family(), impl.protocol_.type(), peer_endpoint.data(), static_cast<int>(peer_endpoint.size()), p.p, iocp_op);
663 Записывает в p.v значение p.p = 0
666 Если (slot.is_connected() && op_type != -1)
668   Вызывает static_cast<reactor_op_cancellation*>(iocp_op)->use_reactor( &get_reactor(), &impl.reactor_data_, op_type)
```

<a id="sym-1615903"></a>

## boost::asio::detail::win_iocp_socket_service_base::win_iocp_socket_service_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 89 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::win_iocp_socket_service_base::win_iocp_socket_service_base(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615904"></a>

## boost::asio::detail::win_iocp_socket_service_base::base_shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 92 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_socket_service_base::base_shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1615905"></a>

## boost::asio::detail::win_iocp_socket_service_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 95 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_socket_service_base::construct(base_implementation_type & impl)
```

Комментарий исходника

```
Construct a new socket implementation.
```

<a id="sym-1615906"></a>

## boost::asio::detail::win_iocp_socket_service_base::base_move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 98 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_socket_service_base::base_move_construct(base_implementation_type & impl,base_implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new socket implementation.
```

<a id="sym-1615907"></a>

## boost::asio::detail::win_iocp_socket_service_base::base_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 102 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_socket_service_base::base_move_assign(base_implementation_type & impl,win_iocp_socket_service_base & other_service,base_implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another socket implementation.
```

<a id="sym-1615908"></a>

## boost::asio::detail::win_iocp_socket_service_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 107 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_socket_service_base::destroy(base_implementation_type & impl)
```

Комментарий исходника

```
Destroy a socket implementation.
```

<a id="sym-1615909"></a>

## boost::asio::detail::win_iocp_socket_service_base::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 110 · function

```
bool boost::asio::detail::win_iocp_socket_service_base::is_open(const base_implementation_type & impl) const
```

Результат определяет оператор != для левого операнда impl.socket_ и правого операнда invalid_socket.

AST · строки 110–113

```
112 Возвращает impl.socket_ != invalid_socket
```

<a id="sym-1615910"></a>

## boost::asio::detail::win_iocp_socket_service_base::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 116 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_iocp_socket_service_base::close(base_implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Destroy a socket implementation.
```

<a id="sym-1615911"></a>

## boost::asio::detail::win_iocp_socket_service_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 120 · prototype

```
BOOST_ASIO_DECL socket_type boost::asio::detail::win_iocp_socket_service_base::release(base_implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Release ownership of the socket.
```

<a id="sym-1615912"></a>

## boost::asio::detail::win_iocp_socket_service_base::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 124 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_iocp_socket_service_base::cancel(base_implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the socket.
```

<a id="sym-1615913"></a>

## boost::asio::detail::win_iocp_socket_service_base::at_mark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 128 · function

```
bool boost::asio::detail::win_iocp_socket_service_base::at_mark(const base_implementation_type & impl,boost::system::error_code & ec) const
```

Возвращает результат socket_ops::sockatmark с аргументами impl.socket_, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–132

```
131 Возвращает socket_ops::sockatmark(impl.socket_, ec)
```

<a id="sym-1615914"></a>

## boost::asio::detail::win_iocp_socket_service_base::available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 135 · function

```
std::size_t boost::asio::detail::win_iocp_socket_service_base::available(const base_implementation_type & impl,boost::system::error_code & ec) const
```

Возвращает результат socket_ops::available с аргументами impl.socket_, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–139

```
138 Возвращает socket_ops::available(impl.socket_, ec)
```

<a id="sym-1615915"></a>

## boost::asio::detail::win_iocp_socket_service_base::listen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 142 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service_base::listen(base_implementation_type & impl,int backlog,boost::system::error_code & ec)
```

AST · строки 142–147

```
145 Вызывает socket_ops::listen(impl.socket_, backlog, ec)
146 Возвращает ec
```

<a id="sym-1615916"></a>

## boost::asio::detail::win_iocp_socket_service_base::io_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 151 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service_base::io_control(base_implementation_type & impl,IO_Control_Command & command,boost::system::error_code & ec)
```

AST · строки 151–157

```
154 Вызывает socket_ops::ioctl(impl.socket_, impl.state_, command.name(), static_cast<ioctl_arg_type*>(command.data()), ec)
156 Возвращает ec
```

<a id="sym-1615917"></a>

## boost::asio::detail::win_iocp_socket_service_base::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 160 · function

```
bool boost::asio::detail::win_iocp_socket_service_base::non_blocking(const base_implementation_type & impl) const
```

AST · строки 160–163

```
162 Возвращает (impl.state_ & socket_ops::user_set_non_blocking) != 0
```

<a id="sym-1615918"></a>

## boost::asio::detail::win_iocp_socket_service_base::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 166 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service_base::non_blocking(base_implementation_type & impl,bool mode,boost::system::error_code & ec)
```

AST · строки 166–171

```
169 Вызывает socket_ops::set_user_non_blocking(impl.socket_, impl.state_, mode, ec)
170 Возвращает ec
```

<a id="sym-1615919"></a>

## boost::asio::detail::win_iocp_socket_service_base::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 174 · function

```
bool boost::asio::detail::win_iocp_socket_service_base::native_non_blocking(const base_implementation_type & impl) const
```

AST · строки 174–177

```
176 Возвращает (impl.state_ & socket_ops::internal_non_blocking) != 0
```

<a id="sym-1615920"></a>

## boost::asio::detail::win_iocp_socket_service_base::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 180 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service_base::native_non_blocking(base_implementation_type & impl,bool mode,boost::system::error_code & ec)
```

AST · строки 180–185

```
183 Вызывает socket_ops::set_internal_non_blocking(impl.socket_, impl.state_, mode, ec)
184 Возвращает ec
```

<a id="sym-1615921"></a>

## boost::asio::detail::win_iocp_socket_service_base::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 189 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service_base::wait(base_implementation_type & impl,socket_base::wait_type w,boost::system::error_code & ec)
```

AST · строки 189–209

```
192 Выбор ветви — switch (w)
194   Ветка socket_base::wait_read
195     Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
196     Выходит из ближайшего цикла или switch — break;
197   Ветка socket_base::wait_write
198     Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
199     Выходит из ближайшего цикла или switch — break;
200   Ветка socket_base::wait_error
201     Вызывает socket_ops::poll_error(impl.socket_, impl.state_, -1, ec)
202     Выходит из ближайшего цикла или switch — break;
203   Ветка default
204     Записывает в ec значение boost::asio::error::invalid_argument
205     Выходит из ближайшего цикла или switch — break;
208 Возвращает ec
```

<a id="sym-1615922"></a>

## boost::asio::detail::win_iocp_socket_service_base::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 214 · function

```
void boost::asio::detail::win_iocp_socket_service_base::async_wait(base_implementation_type & impl,socket_base::wait_type w,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 214–269

```
217 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
220 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
224 Операция — typedef win_iocp_wait_op<Handler, IoExecutor> op;
225 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
227 Записывает в p.p значение new (p.v) op(impl.cancel_token_, handler, io_ex)
229 Вызывает BOOST_ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_wait"))
233 Объявляет — operation* iocp_op = p.p;
234 Если (slot.is_connected())
236   Записывает в p.p->cancellation_key_ значение iocp_op = &slot.template emplace<reactor_op_cancellation>( impl.socket_, iocp_op)
241 Объявляет — int op_type = -1;
242 Выбор ветви — switch (w)
244   Ветка socket_base::wait_read
245     Записывает в op_type значение start_null_buffers_receive_op(impl, 0, p.p, iocp_op)
246     Выходит из ближайшего цикла или switch — break;
247   Ветка socket_base::wait_write
248     Записывает в op_type значение select_reactor::write_op
249     Вызывает start_reactor_op(impl, select_reactor::write_op, p.p)
250     Выходит из ближайшего цикла или switch — break;
251   Ветка socket_base::wait_error
252     Записывает в op_type значение select_reactor::read_op
253     Вызывает start_reactor_op(impl, select_reactor::except_op, p.p)
254     Выходит из ближайшего цикла или switch — break;
255   Ветка default
256     Записывает в p.p->ec_ значение boost::asio::error::invalid_argument
257     Вызывает iocp_service_.post_immediate_completion(p.p, is_continuation)
258     Выходит из ближайшего цикла или switch — break;
261 Записывает в p.v значение p.p = 0
264 Если (slot.is_connected() && op_type != -1)
266   Вызывает static_cast<reactor_op_cancellation*>(iocp_op)->use_reactor( &get_reactor(), &impl.reactor_data_, op_type)
```

<a id="sym-1615923"></a>

## boost::asio::detail::win_iocp_socket_service_base::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 273 · function

```
size_t boost::asio::detail::win_iocp_socket_service_base::send(base_implementation_type & impl,const ConstBufferSequence & buffers,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST · строки 273–282

```
277 Объявляет — buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence> bufs(buffers);
280 Возвращает socket_ops::sync_send(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, bufs.all_empty(), ec)
```

<a id="sym-1615924"></a>

## boost::asio::detail::win_iocp_socket_service_base::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 285 · function

```
size_t boost::asio::detail::win_iocp_socket_service_base::send(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 285–292

```
289 Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
291 Возвращает 0
```

<a id="sym-1615925"></a>

## boost::asio::detail::win_iocp_socket_service_base::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 297 · function

```
void boost::asio::detail::win_iocp_socket_service_base::async_send(base_implementation_type & impl,const ConstBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 297–326

```
301 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
305 Операция — typedef win_iocp_socket_send_op< ConstBufferSequence, Handler, IoExecutor> op;
307 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
309 Объявляет — operation* o = p.p = new (p.v) op( impl.cancel_token_, buffers, handler, io_ex);
312 Вызывает BOOST_ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_send"))
315 Объявляет — buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence> bufs(buffers);
319 Если (slot.is_connected())
320   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.socket_, o)
322 Вызывает start_send_op(impl, bufs.buffers(), bufs.count(), flags, (impl.state_ & socket_ops::stream_oriented) != 0 && bufs.all_empty(), o)
325 Записывает в p.v значение p.p = 0
```

<a id="sym-1615926"></a>

## boost::asio::detail::win_iocp_socket_service_base::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 330 · function

```
void boost::asio::detail::win_iocp_socket_service_base::async_send(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 330–344

```
334 Операция — typedef win_iocp_null_buffers_op<Handler, IoExecutor> op;
335 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
337 Записывает в p.p значение new (p.v) op(impl.cancel_token_, handler, io_ex)
339 Вызывает BOOST_ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_send(null_buffers)"))
342 Вызывает start_reactor_op(impl, select_reactor::write_op, p.p)
343 Записывает в p.v значение p.p = 0
```

<a id="sym-1615927"></a>

## boost::asio::detail::win_iocp_socket_service_base::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 348 · function

```
size_t boost::asio::detail::win_iocp_socket_service_base::receive(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST · строки 348–357

```
352 Объявляет — buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs(buffers);
355 Возвращает socket_ops::sync_recv(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, bufs.all_empty(), ec)
```

<a id="sym-1615928"></a>

## boost::asio::detail::win_iocp_socket_service_base::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 360 · function

```
size_t boost::asio::detail::win_iocp_socket_service_base::receive(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 360–367

```
364 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
366 Возвращает 0
```

<a id="sym-1615929"></a>

## boost::asio::detail::win_iocp_socket_service_base::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 373 · function

```
void boost::asio::detail::win_iocp_socket_service_base::async_receive(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 373–402

```
377 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
381 Операция — typedef win_iocp_socket_recv_op< MutableBufferSequence, Handler, IoExecutor> op;
383 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
385 Объявляет — operation* o = p.p = new (p.v) op(impl.state_, impl.cancel_token_, buffers, handler, io_ex);
388 Вызывает BOOST_ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_receive"))
391 Объявляет — buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs(buffers);
395 Если (slot.is_connected())
396   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.socket_, o)
398 Вызывает start_receive_op(impl, bufs.buffers(), bufs.count(), flags, (impl.state_ & socket_ops::stream_oriented) != 0 && bufs.all_empty(), o)
401 Записывает в p.v значение p.p = 0
```

<a id="sym-1615930"></a>

## boost::asio::detail::win_iocp_socket_service_base::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 406 · function

```
void boost::asio::detail::win_iocp_socket_service_base::async_receive(base_implementation_type & impl,const null_buffers &,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 406–440

```
410 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
414 Операция — typedef win_iocp_null_buffers_op<Handler, IoExecutor> op;
415 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
417 Записывает в p.p значение new (p.v) op(impl.cancel_token_, handler, io_ex)
419 Вызывает BOOST_ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_receive(null_buffers)"))
423 Объявляет — operation* iocp_op = p.p;
424 Если (slot.is_connected())
426   Записывает в p.p->cancellation_key_ значение iocp_op = &slot.template emplace<reactor_op_cancellation>( impl.socket_, iocp_op)
431 Объявляет — int op_type = start_null_buffers_receive_op(impl, flags, p.p, iocp_op);
432 Записывает в p.v значение p.p = 0
435 Если (slot.is_connected() && op_type != -1)
437   Вызывает static_cast<reactor_op_cancellation*>(iocp_op)->use_reactor( &get_reactor(), &impl.reactor_data_, op_type)
```

<a id="sym-1615931"></a>

## boost::asio::detail::win_iocp_socket_service_base::receive_with_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 445 · function

```
size_t boost::asio::detail::win_iocp_socket_service_base::receive_with_flags(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,boost::system::error_code & ec)
```

AST · строки 445–455

```
450 Объявляет — buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs(buffers);
453 Возвращает socket_ops::sync_recvmsg(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), in_flags, out_flags, ec)
```

<a id="sym-1615932"></a>

## boost::asio::detail::win_iocp_socket_service_base::receive_with_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 458 · function

```
size_t boost::asio::detail::win_iocp_socket_service_base::receive_with_flags(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,socket_base::message_flags & out_flags,boost::system::error_code & ec)
```

AST · строки 458–470

```
463 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
467 Записывает в out_flags значение 0
469 Возвращает 0
```

<a id="sym-1615933"></a>

## boost::asio::detail::win_iocp_socket_service_base::async_receive_with_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 476 · function

```
void boost::asio::detail::win_iocp_socket_service_base::async_receive_with_flags(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 476–504

```
481 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
485 Операция — typedef win_iocp_socket_recvmsg_op< MutableBufferSequence, Handler, IoExecutor> op;
487 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
489 Объявляет — operation* o = p.p = new (p.v) op(impl.cancel_token_, buffers, out_flags, handler, io_ex);
492 Вызывает BOOST_ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_receive_with_flags"))
495 Объявляет — buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs(buffers);
499 Если (slot.is_connected())
500   Записывает в o значение &slot.template emplace<iocp_op_cancellation>(impl.socket_, o)
502 Вызывает start_receive_op(impl, bufs.buffers(), bufs.count(), in_flags, false, o)
503 Записывает в p.v значение p.p = 0
```

<a id="sym-1615934"></a>

## boost::asio::detail::win_iocp_socket_service_base::async_receive_with_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 508 · function

```
void boost::asio::detail::win_iocp_socket_service_base::async_receive_with_flags(base_implementation_type & impl,const null_buffers &,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 508–546

```
513 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
517 Операция — typedef win_iocp_null_buffers_op<Handler, IoExecutor> op;
518 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
520 Записывает в p.p значение new (p.v) op(impl.cancel_token_, handler, io_ex)
522 Вызывает BOOST_ASIO_HANDLER_CREATION((context_, *p.p, "socket", &impl, impl.socket_, "async_receive_with_flags(null_buffers)"))
526 Записывает в out_flags значение 0
529 Объявляет — operation* iocp_op = p.p;
530 Если (slot.is_connected())
532   Записывает в p.p->cancellation_key_ значение iocp_op = &slot.template emplace<reactor_op_cancellation>( impl.socket_, iocp_op)
537 Объявляет — int op_type = start_null_buffers_receive_op(impl, in_flags, p.p, iocp_op);
538 Записывает в p.v значение p.p = 0
541 Если (slot.is_connected() && op_type != -1)
543   Вызывает static_cast<reactor_op_cancellation*>(iocp_op)->use_reactor( &get_reactor(), &impl.reactor_data_, op_type)
```

<a id="sym-1615935"></a>

## boost::asio::detail::win_iocp_socket_service_base::restart_accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 549 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_socket_service_base::restart_accept_op(socket_type s,socket_holder & new_socket,int family,int type,int protocol,void * output_buffer,DWORD address_length,long * cancel_requested,operation * op)
```

Комментарий исходника

```
Helper function to restart an asynchronous accept operation.
```

<a id="sym-1615936"></a>

## boost::asio::detail::win_iocp_socket_service_base::do_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 556 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_iocp_socket_service_base::do_open(base_implementation_type & impl,int family,int type,int protocol,boost::system::error_code & ec)
```

Комментарий исходника

```
Open a new socket implementation.
```

<a id="sym-1615937"></a>

## boost::asio::detail::win_iocp_socket_service_base::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 561 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_iocp_socket_service_base::do_assign(base_implementation_type & impl,int type,socket_type native_socket,boost::system::error_code & ec)
```

Комментарий исходника

```
Assign a native socket to a socket implementation.
```

<a id="sym-1615938"></a>

## boost::asio::detail::win_iocp_socket_service_base::start_send_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 566 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_socket_service_base::start_send_op(base_implementation_type & impl,WSABUF * buffers,std::size_t buffer_count,socket_base::message_flags flags,bool noop,operation * op)
```

Комментарий исходника

```
Helper function to start an asynchronous send operation.
```

<a id="sym-1615939"></a>

## boost::asio::detail::win_iocp_socket_service_base::start_send_to_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 571 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_socket_service_base::start_send_to_op(base_implementation_type & impl,WSABUF * buffers,std::size_t buffer_count,const void * addr,int addrlen,socket_base::message_flags flags,operation * op)
```

Комментарий исходника

```
Helper function to start an asynchronous send_to operation.
```

<a id="sym-1615940"></a>

## boost::asio::detail::win_iocp_socket_service_base::start_receive_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 576 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_socket_service_base::start_receive_op(base_implementation_type & impl,WSABUF * buffers,std::size_t buffer_count,socket_base::message_flags flags,bool noop,operation * op)
```

Комментарий исходника

```
Helper function to start an asynchronous receive operation.
```

<a id="sym-1615941"></a>

## boost::asio::detail::win_iocp_socket_service_base::start_null_buffers_receive_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 581 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::win_iocp_socket_service_base::start_null_buffers_receive_op(base_implementation_type & impl,socket_base::message_flags flags,reactor_op * op,operation * iocp_op)
```

Комментарий исходника

```
Helper function to start an asynchronous null_buffers receive operation.
```

<a id="sym-1615942"></a>

## boost::asio::detail::win_iocp_socket_service_base::start_receive_from_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 586 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_socket_service_base::start_receive_from_op(base_implementation_type & impl,WSABUF * buffers,std::size_t buffer_count,void * addr,socket_base::message_flags flags,int * addrlen,operation * op)
```

Комментарий исходника

```
Helper function to start an asynchronous receive_from operation.
```

<a id="sym-1615943"></a>

## boost::asio::detail::win_iocp_socket_service_base::start_accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 591 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_socket_service_base::start_accept_op(base_implementation_type & impl,bool peer_is_open,socket_holder & new_socket,int family,int type,int protocol,void * output_buffer,DWORD address_length,operation * op)
```

Комментарий исходника

```
Helper function to start an asynchronous accept operation.
```

<a id="sym-1615944"></a>

## boost::asio::detail::win_iocp_socket_service_base::start_reactor_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 596 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_socket_service_base::start_reactor_op(base_implementation_type & impl,int op_type,reactor_op * op)
```

Комментарий исходника

```
Start an asynchronous read or write operation using the reactor.
```

<a id="sym-1615945"></a>

## boost::asio::detail::win_iocp_socket_service_base::start_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 600 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::win_iocp_socket_service_base::start_connect_op(base_implementation_type & impl,int family,int type,const void * remote_addr,std::size_t remote_addrlen,win_iocp_socket_connect_op_base * op,operation * iocp_op)
```

Комментарий исходника

```
Start the asynchronous connect operation using the reactor.
```

<a id="sym-1615946"></a>

## boost::asio::detail::win_iocp_socket_service_base::close_for_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 606 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_socket_service_base::close_for_destruction(base_implementation_type & impl)
```

Комментарий исходника

```
Helper function to close a socket when the associated object is being
destroyed.
```

<a id="sym-1615947"></a>

## boost::asio::detail::win_iocp_socket_service_base::update_cancellation_thread_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 609 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_iocp_socket_service_base::update_cancellation_thread_id(base_implementation_type & impl)
```

Комментарий исходника

```
Update the ID of the thread from which cancellation is safe.
```

<a id="sym-1615948"></a>

## boost::asio::detail::win_iocp_socket_service_base::get_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 615 · prototype

```
BOOST_ASIO_DECL select_reactor & boost::asio::detail::win_iocp_socket_service_base::get_reactor()
```

Комментарий исходника

```
Helper function to get the reactor. If no reactor has been created yet, a
new one is obtained from the execution context and a pointer to it is
cached in this service.
```

<a id="sym-1615949"></a>

## boost::asio::detail::win_iocp_socket_service_base::get_connect_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 624 · prototype

```
BOOST_ASIO_DECL connect_ex_fn boost::asio::detail::win_iocp_socket_service_base::get_connect_ex(base_implementation_type & impl,int type)
```

Комментарий исходника

```
Helper function to get the ConnectEx pointer. If no ConnectEx pointer has
been obtained yet, one is obtained using WSAIoctl and the pointer is
cached. Returns a null pointer if ConnectEx is not available.
```

<a id="sym-1615950"></a>

## boost::asio::detail::win_iocp_socket_service_base::get_nt_set_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 634 · prototype

```
BOOST_ASIO_DECL nt_set_info_fn boost::asio::detail::win_iocp_socket_service_base::get_nt_set_info()
```

Комментарий исходника

```
Helper function to get the NtSetInformationFile function pointer. If no
NtSetInformationFile pointer has been obtained yet, one is obtained using
GetProcAddress and the pointer is cached. Returns a null pointer if
NtSetInformationFile is not available.
```

<a id="sym-1615951"></a>

## boost::asio::detail::win_iocp_socket_service_base::interlocked_compare_exchange_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 640 · prototype

```
BOOST_ASIO_DECL void * boost::asio::detail::win_iocp_socket_service_base::interlocked_compare_exchange_pointer(void ** dest,void * exch,void * cmp)
```

Комментарий исходника

```
Helper function to emulate InterlockedCompareExchangePointer functionality
for:
- very old Platform SDKs; and
- platform SDKs where MSVC's /Wp64 option causes spurious warnings.
```

<a id="sym-1615952"></a>

## boost::asio::detail::win_iocp_socket_service_base::interlocked_exchange_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 646 · prototype

```
BOOST_ASIO_DECL void * boost::asio::detail::win_iocp_socket_service_base::interlocked_exchange_pointer(void ** dest,void * val)
```

Комментарий исходника

```
Helper function to emulate InterlockedExchangePointer functionality for:
- very old Platform SDKs; and
- platform SDKs where MSVC's /Wp64 option causes spurious warnings.
```

<a id="sym-1615953"></a>

## boost::asio::detail::win_iocp_socket_service_base::iocp_op_cancellation::iocp_op_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 652 · function

```
boost::asio::detail::win_iocp_socket_service_base::iocp_op_cancellation::iocp_op_cancellation(SOCKET s,operation * target)
```

AST · строки 652–657

```
653 Инициализирует — : operation(&iocp_op_cancellation::do_complete), socket_(s), target_(target)
656 Пустое тело функции.
```

<a id="sym-1615954"></a>

## boost::asio::detail::win_iocp_socket_service_base::iocp_op_cancellation::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 659 · function

```
void boost::asio::detail::win_iocp_socket_service_base::iocp_op_cancellation::do_complete(void * owner,operation * base,const boost::system::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 659–665

```
663 Объявляет — iocp_op_cancellation* o = static_cast<iocp_op_cancellation*>(base);
664 Вызывает o->target_->complete(owner, result_ec, bytes_transferred)
```

<a id="sym-1615955"></a>

## boost::asio::detail::win_iocp_socket_service_base::iocp_op_cancellation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 667 · function

```
void boost::asio::detail::win_iocp_socket_service_base::iocp_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 667–681

```
669 Ветка препроцессора — #if defined(_WIN32_WINNT) && (_WIN32_WINNT >= 0x0600)
670   Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
675     Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(socket_);
676     Вызывает ::CancelIoEx(sock_as_handle, this)
678   Ветка препроцессора — #else // defined(_WIN32_WINNT) && (_WIN32_WINNT >= 0x0600)
679     Операция — (void)type
```

<a id="sym-1615956"></a>

## boost::asio::detail::win_iocp_socket_service_base::accept_op_cancellation::accept_op_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 692 · function

```
boost::asio::detail::win_iocp_socket_service_base::accept_op_cancellation::accept_op_cancellation(SOCKET s,operation * target)
```

AST · строки 692–698

```
693 Инициализирует — : operation(&iocp_op_cancellation::do_complete), socket_(s), target_(target), cancel_requested_(0)
697 Пустое тело функции.
```

<a id="sym-1615957"></a>

## boost::asio::detail::win_iocp_socket_service_base::accept_op_cancellation::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 700 · function

```
void boost::asio::detail::win_iocp_socket_service_base::accept_op_cancellation::do_complete(void * owner,operation * base,const boost::system::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 700–706

```
704 Объявляет — accept_op_cancellation* o = static_cast<accept_op_cancellation*>(base);
705 Вызывает o->target_->complete(owner, result_ec, bytes_transferred)
```

<a id="sym-1615958"></a>

## boost::asio::detail::win_iocp_socket_service_base::accept_op_cancellation::get_cancel_requested

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 708 · function

```
long * boost::asio::detail::win_iocp_socket_service_base::accept_op_cancellation::get_cancel_requested()
```

Применяет унарный оператор & к cancel_requested_ и возвращает результат.

AST · строки 708–711

```
710 Возвращает &cancel_requested_
```

<a id="sym-1615959"></a>

## boost::asio::detail::win_iocp_socket_service_base::accept_op_cancellation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 713 · function

```
void boost::asio::detail::win_iocp_socket_service_base::accept_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 713–727

```
715 Ветка препроцессора — #if defined(_WIN32_WINNT) && (_WIN32_WINNT >= 0x0600)
716   Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
721     Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(socket_);
722     Вызывает ::CancelIoEx(sock_as_handle, this)
724   Ветка препроцессора — #else // defined(_WIN32_WINNT) && (_WIN32_WINNT >= 0x0600)
725     Операция — (void)type
```

<a id="sym-1615960"></a>

## boost::asio::detail::win_iocp_socket_service_base::reactor_op_cancellation::reactor_op_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 739 · function

```
boost::asio::detail::win_iocp_socket_service_base::reactor_op_cancellation::reactor_op_cancellation(SOCKET s,operation * base)
```

AST · строки 739–747

```
740 Инициализирует — : operation(&reactor_op_cancellation::do_complete), socket_(s), target_(base), reactor_(0), reactor_data_(0), op_type_(-1)
746 Пустое тело функции.
```

<a id="sym-1615961"></a>

## boost::asio::detail::win_iocp_socket_service_base::reactor_op_cancellation::use_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 749 · function

```
void boost::asio::detail::win_iocp_socket_service_base::reactor_op_cancellation::use_reactor(select_reactor * r,select_reactor::per_descriptor_data * p,int o)
```

AST · строки 749–755

```
752 Записывает в reactor_ значение r
753 Записывает в reactor_data_ значение p
754 Записывает в op_type_ значение o
```

<a id="sym-1615962"></a>

## boost::asio::detail::win_iocp_socket_service_base::reactor_op_cancellation::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 757 · function

```
void boost::asio::detail::win_iocp_socket_service_base::reactor_op_cancellation::do_complete(void * owner,operation * base,const boost::system::error_code & result_ec,std::size_t bytes_transferred)
```

AST · строки 757–763

```
761 Объявляет — reactor_op_cancellation* o = static_cast<reactor_op_cancellation*>(base);
762 Вызывает o->target_->complete(owner, result_ec, bytes_transferred)
```

<a id="sym-1615963"></a>

## boost::asio::detail::win_iocp_socket_service_base::reactor_op_cancellation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_socket_service_base.hpp, строка 765 · function

```
void boost::asio::detail::win_iocp_socket_service_base::reactor_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 765–785

```
767 Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
772   Если (reactor_)
774     Вызывает reactor_->cancel_ops_by_key(socket_, *reactor_data_, op_type_, this)
777   Иначе
779     Ветка препроцессора — #if defined(_WIN32_WINNT) && (_WIN32_WINNT >= 0x0600)
780       Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(socket_);
781       Вызывает ::CancelIoEx(sock_as_handle, this)
```

<a id="sym-1615964"></a>

## boost::asio::detail::win_iocp_wait_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_wait_op.hpp, строка 42 · prototype

```
boost::asio::detail::win_iocp_wait_op::BOOST_ASIO_DEFINE_HANDLER_PTR(win_iocp_wait_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1615965"></a>

## boost::asio::detail::win_iocp_wait_op::win_iocp_wait_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_wait_op.hpp, строка 44 · function

```
boost::asio::detail::win_iocp_wait_op::win_iocp_wait_op(socket_ops::weak_cancel_token_type cancel_token,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 44–53

```
46 Инициализирует — : reactor_op(boost::system::error_code(), &win_iocp_wait_op::do_perform, &win_iocp_wait_op::do_complete), cancel_token_(cancel_token), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
52 Пустое тело функции.
```

<a id="sym-1615966"></a>

## boost::asio::detail::win_iocp_wait_op::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_wait_op.hpp, строка 55 · function

```
status boost::asio::detail::win_iocp_wait_op::do_perform(reactor_op *)
```

AST · строки 55–58

```
57 Возвращает done
```

<a id="sym-1615967"></a>

## boost::asio::detail::win_iocp_wait_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_iocp_wait_op.hpp, строка 60 · function

```
void boost::asio::detail::win_iocp_wait_op::do_complete(void * owner,operation * base,const boost::system::error_code & result_ec,std::size_t)
```

AST · строки 60–116

```
64 Объявляет — boost::system::error_code ec(result_ec);
67 Вызывает BOOST_ASIO_ASSUME(base != 0)
68 Объявляет — win_iocp_wait_op* o(static_cast<win_iocp_wait_op*>(base));
69 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
71 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
74 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
79 Если (o->ec_)
80   Записывает в ec значение o->ec_
83 Если (ec.value() == ERROR_NETNAME_DELETED)
85   Если (o->cancel_token_.expired())
86     Записывает в ec значение boost::asio::error::operation_aborted
87   Иначе
88     Записывает в ec значение boost::asio::error::connection_reset
90 Иначе
90   Если (ec.value() == ERROR_PORT_UNREACHABLE)
92     Записывает в ec значение boost::asio::error::connection_refused
95 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
103 Объявляет — detail::binder1<Handler, boost::system::error_code> handler(o->handler_, ec);
105 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
106 Вызывает p.reset()
109 Если (owner)
111   Объявляет — fenced_block b(fenced_block::half);
112   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
113   Вызывает w.complete(handler, handler.handler_)
114   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1615968"></a>

## boost::asio::detail::win_mutex::win_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_mutex.hpp, строка 39 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::win_mutex::win_mutex()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615969"></a>

## boost::asio::detail::win_mutex::~win_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_mutex.hpp, строка 42 · function

```
boost::asio::detail::win_mutex::~win_mutex()
```

AST · строки 42–45

```
44 Вызывает ::DeleteCriticalSection(&crit_section_)
```

<a id="sym-1615970"></a>

## boost::asio::detail::win_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_mutex.hpp, строка 48 · function

```
bool boost::asio::detail::win_mutex::try_lock()
```

AST · строки 48–51

```
50 Возвращает ::TryEnterCriticalSection(&crit_section_) != 0
```

<a id="sym-1615971"></a>

## boost::asio::detail::win_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_mutex.hpp, строка 54 · function

```
void boost::asio::detail::win_mutex::lock()
```

AST · строки 54–57

```
56 Вызывает ::EnterCriticalSection(&crit_section_)
```

<a id="sym-1615972"></a>

## boost::asio::detail::win_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_mutex.hpp, строка 60 · function

```
void boost::asio::detail::win_mutex::unlock()
```

AST · строки 60–63

```
62 Вызывает ::LeaveCriticalSection(&crit_section_)
```

<a id="sym-1615973"></a>

## boost::asio::detail::win_mutex::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_mutex.hpp, строка 69 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::win_mutex::do_init()
```

Комментарий исходника

```
Initialisation must be performed in a separate function to the constructor
since the compiler does not support the use of structured exceptions and
C++ exceptions in the same function.
```

<a id="sym-1615974"></a>

## boost::asio::detail::win_object_handle_service::implementation_type::implementation_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 52 · function

```
boost::asio::detail::win_object_handle_service::implementation_type::implementation_type()
```

AST · строки 52–59

```
53 Инициализирует — : handle_(INVALID_HANDLE_VALUE), wait_handle_(INVALID_HANDLE_VALUE), owner_(0), next_(0), prev_(0)
58 Пустое тело функции.
```

<a id="sym-1615975"></a>

## boost::asio::detail::win_object_handle_service::win_object_handle_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 88 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::win_object_handle_service::win_object_handle_service(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1615976"></a>

## boost::asio::detail::win_object_handle_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 91 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_object_handle_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1615977"></a>

## boost::asio::detail::win_object_handle_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 94 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_object_handle_service::construct(implementation_type & impl)
```

Комментарий исходника

```
Construct a new handle implementation.
```

<a id="sym-1615978"></a>

## boost::asio::detail::win_object_handle_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 97 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_object_handle_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new handle implementation.
```

<a id="sym-1615979"></a>

## boost::asio::detail::win_object_handle_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 101 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_object_handle_service::move_assign(implementation_type & impl,win_object_handle_service & other_service,implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another handle implementation.
```

<a id="sym-1615980"></a>

## boost::asio::detail::win_object_handle_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 106 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_object_handle_service::destroy(implementation_type & impl)
```

Комментарий исходника

```
Destroy a handle implementation.
```

<a id="sym-1615981"></a>

## boost::asio::detail::win_object_handle_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 109 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_object_handle_service::assign(implementation_type & impl,const native_handle_type & handle,boost::system::error_code & ec)
```

Комментарий исходника

```
Assign a native handle to a handle implementation.
```

<a id="sym-1615982"></a>

## boost::asio::detail::win_object_handle_service::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 113 · function

```
bool boost::asio::detail::win_object_handle_service::is_open(const implementation_type & impl) const
```

AST · строки 113–116

```
115 Возвращает impl.handle_ != INVALID_HANDLE_VALUE && impl.handle_ != 0
```

<a id="sym-1615983"></a>

## boost::asio::detail::win_object_handle_service::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 119 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_object_handle_service::close(implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Destroy a handle implementation.
```

<a id="sym-1615984"></a>

## boost::asio::detail::win_object_handle_service::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 123 · function

```
native_handle_type boost::asio::detail::win_object_handle_service::native_handle(const implementation_type & impl) const
```

AST · строки 123–126

```
125 Возвращает impl.handle_
```

<a id="sym-1615985"></a>

## boost::asio::detail::win_object_handle_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 129 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::win_object_handle_service::cancel(implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the handle.
```

<a id="sym-1615986"></a>

## boost::asio::detail::win_object_handle_service::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 133 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_object_handle_service::wait(implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Perform a synchronous wait for the object to enter a signalled state.
```

<a id="sym-1615987"></a>

## boost::asio::detail::win_object_handle_service::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 138 · function

```
void boost::asio::detail::win_object_handle_service::async_wait(implementation_type & impl,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 138–152

```
142 Операция — typedef wait_handler<Handler, IoExecutor> op;
143 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
145 Записывает в p.p значение new (p.v) op(handler, io_ex)
147 Вызывает BOOST_ASIO_HANDLER_CREATION((scheduler_.context(), *p.p, "object_handle", &impl, reinterpret_cast<uintmax_t>(impl.wait_handle_), "async_wait"))
150 Вызывает start_wait_op(impl, p.p)
151 Записывает в p.v значение p.p = 0
```

<a id="sym-1615988"></a>

## boost::asio::detail::win_object_handle_service::start_wait_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 156 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_object_handle_service::start_wait_op(implementation_type & impl,wait_op * op)
```

Комментарий исходника

```
Helper function to start an asynchronous wait operation.
```

<a id="sym-1615989"></a>

## boost::asio::detail::win_object_handle_service::register_wait_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 159 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_object_handle_service::register_wait_callback(implementation_type & impl,mutex::scoped_lock & lock)
```

Комментарий исходника

```
Helper function to register a wait operation.
```

<a id="sym-1615990"></a>

## boost::asio::detail::win_object_handle_service::wait_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_object_handle_service.hpp, строка 163 · prototype

```
BOOST_ASIO_DECL VOID CALLBACK boost::asio::detail::win_object_handle_service::wait_callback(PVOID param,BOOLEAN timeout)
```

Комментарий исходника

```
Callback function invoked when the registered wait completes.
```

<a id="sym-1615991"></a>

## boost::asio::detail::win_static_mutex::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_static_mutex.hpp, строка 35 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::win_static_mutex::init()
```

Комментарий исходника

```
Initialise the mutex.
```

<a id="sym-1615992"></a>

## boost::asio::detail::win_static_mutex::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_static_mutex.hpp, строка 40 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::win_static_mutex::do_init()
```

Комментарий исходника

```
Initialisation must be performed in a separate function to the "public"
init() function since the compiler does not support the use of structured
exceptions and C++ exceptions in the same function.
```

<a id="sym-1615993"></a>

## boost::asio::detail::win_static_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_static_mutex.hpp, строка 43 · function

```
void boost::asio::detail::win_static_mutex::lock()
```

AST · строки 43–46

```
45 Вызывает ::EnterCriticalSection(&crit_section_)
```

<a id="sym-1615994"></a>

## boost::asio::detail::win_static_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_static_mutex.hpp, строка 49 · function

```
void boost::asio::detail::win_static_mutex::unlock()
```

AST · строки 49–52

```
51 Вызывает ::LeaveCriticalSection(&crit_section_)
```

<a id="sym-1615995"></a>

## boost::asio::detail::win_thread_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_thread.hpp, строка 34 · prototype

```
BOOST_ASIO_DECL unsigned int __stdcall boost::asio::detail::win_thread_function(void * arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615996"></a>

## boost::asio::detail::apc_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_thread.hpp, строка 37 · prototype

```
BOOST_ASIO_DECL void __stdcall boost::asio::detail::apc_function(ULONG data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615997"></a>

## boost::asio::detail::apc_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_thread.hpp, строка 39 · prototype

```
BOOST_ASIO_DECL void __stdcall boost::asio::detail::apc_function(ULONG_PTR data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1615998"></a>

## boost::asio::detail::win_thread_base::terminate_threads

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_thread.hpp, строка 46 · function

```
bool boost::asio::detail::win_thread_base::terminate_threads()
```

AST · строки 46–49

```
48 Возвращает ::InterlockedExchangeAdd(&terminate_threads_, 0) != 0
```

<a id="sym-1615999"></a>

## boost::asio::detail::win_thread_base::set_terminate_threads

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_thread.hpp, строка 51 · function

```
void boost::asio::detail::win_thread_base::set_terminate_threads(bool b)
```

AST · строки 51–54

```
53 Вызывает ::InterlockedExchange(&terminate_threads_, b ? 1 : 0)
```

<a id="sym-1616000"></a>

## boost::asio::detail::win_thread::win_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/win_thread.hpp, строка 70 · function

```
boost::asio::detail::win_thread::win_thread(Function f,unsigned int stack_size=0)
```

AST · строки 70–75

```
71 Инициализирует — : thread_(0), exit_event_(0)
74 Вызывает start_thread(new func<Function>(f), stack_size)
```

