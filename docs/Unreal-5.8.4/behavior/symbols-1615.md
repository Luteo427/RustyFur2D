# Записи 1614001–1615000

[По модулям](README.md) · [Предыдущий том](symbols-1614.md) · [Следующий том](symbols-1616.md)

<a id="sym-1614001"></a>

## boost::asio::detail::select_reactor::init_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 126 · function

```
void boost::asio::detail::select_reactor::init_task()
```

Передаёт управление scheduler_.init_task без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает scheduler_.init_task()
```

<a id="sym-1614002"></a>

## boost::asio::detail::select_reactor::register_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 131 · function

```
int boost::asio::detail::select_reactor::register_descriptor(socket_type,select_reactor::per_descriptor_data &)
```

AST · строки 131–135

```
134 Возвращает 0
```

<a id="sym-1614003"></a>

## boost::asio::detail::select_reactor::register_internal_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 137 · function

```
int boost::asio::detail::select_reactor::register_internal_descriptor(int op_type,socket_type descriptor,select_reactor::per_descriptor_data &,reactor_op * op)
```

AST · строки 137–147

```
141 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
143 Вызывает op_queue_[op_type].enqueue_operation(descriptor, op)
144 Вызывает interrupter_.interrupt()
146 Возвращает 0
```

<a id="sym-1614004"></a>

## boost::asio::detail::select_reactor::move_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 149 · function

```
void boost::asio::detail::select_reactor::move_descriptor(socket_type,select_reactor::per_descriptor_data &,select_reactor::per_descriptor_data &)
```

AST · строки 149–153

```
152 Пустое тело функции.
```

<a id="sym-1614005"></a>

## boost::asio::detail::select_reactor::call_post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 155 · function

```
void boost::asio::detail::select_reactor::call_post_immediate_completion(operation * op,bool is_continuation,const void * self)
```

AST · строки 155–160

```
158 Вызывает static_cast<const select_reactor*>(self)->post_immediate_completion( op, is_continuation)
```

<a id="sym-1614006"></a>

## boost::asio::detail::select_reactor::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 162 · function

```
void boost::asio::detail::select_reactor::start_op(int op_type,socket_type descriptor,select_reactor::per_descriptor_data &,reactor_op * op,bool is_continuation,bool,void (* on_immediate)(operation *,bool,const void *),const void * immediate_arg)
```

AST · строки 162–179

```
167 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
169 Если (shutdown_)
171   Вызывает on_immediate(op, is_continuation, immediate_arg)
172   Завершает вызов без значения
175 Объявляет — bool first = op_queue_[op_type].enqueue_operation(descriptor, op);
176 Вызывает scheduler_.work_started()
177 Если (first)
178   Вызывает interrupter_.interrupt()
```

<a id="sym-1614007"></a>

## boost::asio::detail::select_reactor::cancel_ops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 181 · function

```
void boost::asio::detail::select_reactor::cancel_ops(socket_type descriptor,select_reactor::per_descriptor_data &)
```

AST · строки 181–186

```
184 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
185 Вызывает cancel_ops_unlocked(descriptor, boost::asio::error::operation_aborted)
```

<a id="sym-1614008"></a>

## boost::asio::detail::select_reactor::cancel_ops_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 188 · function

```
void boost::asio::detail::select_reactor::cancel_ops_by_key(socket_type descriptor,select_reactor::per_descriptor_data &,int op_type,void * cancellation_key)
```

AST · строки 188–199

```
192 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
193 Объявляет — op_queue<operation> ops;
194 Объявляет — bool need_interrupt = op_queue_[op_type].cancel_operations_by_key( descriptor, ops, cancellation_key, boost::asio::error::operation_aborted);
196 Вызывает scheduler_.post_deferred_completions(ops)
197 Если (need_interrupt)
198   Вызывает interrupter_.interrupt()
```

<a id="sym-1614009"></a>

## boost::asio::detail::select_reactor::deregister_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 201 · function

```
void boost::asio::detail::select_reactor::deregister_descriptor(socket_type descriptor,select_reactor::per_descriptor_data &,bool)
```

AST · строки 201–206

```
204 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
205 Вызывает cancel_ops_unlocked(descriptor, boost::asio::error::operation_aborted)
```

<a id="sym-1614010"></a>

## boost::asio::detail::select_reactor::deregister_internal_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 208 · function

```
void boost::asio::detail::select_reactor::deregister_internal_descriptor(socket_type descriptor,select_reactor::per_descriptor_data &)
```

AST · строки 208–215

```
211 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
212 Объявляет — op_queue<operation> ops;
213 Цикл — for (int i = 0; i < max_ops; ++i)
214   Вызывает op_queue_[i].cancel_operations(descriptor, ops)
```

<a id="sym-1614011"></a>

## boost::asio::detail::select_reactor::cleanup_descriptor_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 217 · function

```
void boost::asio::detail::select_reactor::cleanup_descriptor_data(select_reactor::per_descriptor_data &)
```

AST · строки 217–220

```
219 Пустое тело функции.
```

<a id="sym-1614012"></a>

## boost::asio::detail::select_reactor::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 222 · function

```
void boost::asio::detail::select_reactor::run(long usec,op_queue<operation> & ops)
```

AST · строки 222–306

```
224 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
226 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_IOCP)
228   Если (stop_thread_)
229     Завершает вызов без значения
233 Цикл — for (int i = 0; i < max_select_ops; ++i)
234   Вызывает fd_sets_[i].reset()
235 Вызывает fd_sets_[read_op].set(interrupter_.read_descriptor())
236 Объявляет — socket_type max_fd = 0;
237 Объявляет — bool have_work_to_do = !timer_queues_.all_empty();
238 Цикл — for (int i = 0; i < max_select_ops; ++i)
240   Записывает в have_work_to_do значение have_work_to_do || !op_queue_[i].empty()
241   Вызывает fd_sets_[i].set(op_queue_[i], ops)
242   Если (fd_sets_[i].max_descriptor() > max_fd)
243     Записывает в max_fd значение fd_sets_[i].max_descriptor()
246 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
248   Записывает в have_work_to_do значение have_work_to_do || !op_queue_[connect_op].empty()
249   Вызывает fd_sets_[write_op].set(op_queue_[connect_op], ops)
250   Если (fd_sets_[write_op].max_descriptor() > max_fd)
251     Записывает в max_fd значение fd_sets_[write_op].max_descriptor()
252   Вызывает fd_sets_[except_op].set(op_queue_[connect_op], ops)
253   Если (fd_sets_[except_op].max_descriptor() > max_fd)
254     Записывает в max_fd значение fd_sets_[except_op].max_descriptor()
259 Если (!usec && !have_work_to_do)
260   Завершает вызов без значения
263 Объявляет — timeval tv_buf = { 0, 0 };
264 Объявляет — timeval* tv = usec ? get_timeout(usec, tv_buf) : &tv_buf;
266 Вызывает lock.unlock()
269 Объявляет — boost::system::error_code ec;
270 Объявляет — int retval = socket_ops::select(static_cast<int>(max_fd + 1), fd_sets_[read_op], fd_sets_[write_op], fd_sets_[except_op], tv, ec);
274 Если (retval > 0 && fd_sets_[read_op].is_set(interrupter_.read_descriptor()))
276   Если (!interrupter_.reset())
278     Вызывает lock.lock()
279     Ветка препроцессора — #if defined(BOOST_ASIO_HAS_IOCP)
280       Записывает в stop_thread_ значение true
281       Вызывает scheduler_.post_immediate_completion(&restart_reactor_, false)
282       Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_IOCP)
283         Вызывает interrupter_.recreate()
286   Операция — --retval
289 Вызывает lock.lock()
292 Если (retval > 0)
294   Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
296     Вызывает fd_sets_[except_op].perform(op_queue_[connect_op], ops)
297     Вызывает fd_sets_[write_op].perform(op_queue_[connect_op], ops)
302   Цикл — for (int i = max_select_ops - 1; i >= 0; --i)
303     Вызывает fd_sets_[i].perform(op_queue_[i], ops)
305 Вызывает timer_queues_.get_ready_timers(ops)
```

<a id="sym-1614013"></a>

## boost::asio::detail::select_reactor::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 308 · function

```
void boost::asio::detail::select_reactor::interrupt()
```

Передаёт управление interrupter_.interrupt без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 308–311

```
310 Вызывает interrupter_.interrupt()
```

<a id="sym-1614014"></a>

## boost::asio::detail::select_reactor::run_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 314 · function

```
void boost::asio::detail::select_reactor::run_thread()
```

AST · строки 314–325

```
316 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
317 Цикл с условием — while (!stop_thread_)
319   Вызывает lock.unlock()
320   Объявляет — op_queue<operation> ops;
321   Вызывает run(-1, ops)
322   Вызывает scheduler_.post_deferred_completions(ops)
323   Вызывает lock.lock()
```

<a id="sym-1614015"></a>

## boost::asio::detail::select_reactor::restart_reactor::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 327 · function

```
void boost::asio::detail::select_reactor::restart_reactor::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

Границы Ctags · строки 327–350

```
330 Если (owner)
332   Объявляет — select_reactor* reactor = static_cast<restart_reactor*>(base)->reactor_;
334   Если (reactor->thread_)
336     Вызывает reactor->thread_->join()
337     Операция — delete reactor->thread_
338     Записывает в reactor->thread_ значение 0
341   Объявляет — boost::asio::detail::mutex::scoped_lock lock(reactor->mutex_);
342   Вызывает reactor->interrupter_.recreate()
343   Записывает в reactor->stop_thread_ значение false
344   Вызывает lock.unlock()
346   Объявляет — boost::asio::detail::signal_blocker sb;
347   Записывает в reactor->thread_ значение new boost::asio::detail::thread(thread_function(reactor))
```

<a id="sym-1614016"></a>

## boost::asio::detail::select_reactor::do_add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 353 · function

```
void boost::asio::detail::select_reactor::do_add_timer_queue(timer_queue_base & queue)
```

AST · строки 353–357

```
355 Объявляет — mutex::scoped_lock lock(mutex_);
356 Вызывает timer_queues_.insert(&queue)
```

<a id="sym-1614017"></a>

## boost::asio::detail::select_reactor::do_remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 359 · function

```
void boost::asio::detail::select_reactor::do_remove_timer_queue(timer_queue_base & queue)
```

AST · строки 359–363

```
361 Объявляет — mutex::scoped_lock lock(mutex_);
362 Вызывает timer_queues_.erase(&queue)
```

<a id="sym-1614018"></a>

## boost::asio::detail::select_reactor::get_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 365 · function

```
timeval * boost::asio::detail::select_reactor::get_timeout(long usec,timeval & tv)
```

AST · строки 365–375

```
369 Объявляет — const long max_usec = 5 * 60 * 1000 * 1000;
370 Записывает в usec значение timer_queues_.wait_duration_usec( (usec < 0 || max_usec < usec) ? max_usec : usec)
372 Записывает в tv.tv_sec значение usec / 1000000
373 Записывает в tv.tv_usec значение usec % 1000000
374 Возвращает &tv
```

<a id="sym-1614019"></a>

## boost::asio::detail::select_reactor::cancel_ops_unlocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/select_reactor.ipp, строка 377 · function

```
void boost::asio::detail::select_reactor::cancel_ops_unlocked(socket_type descriptor,const boost::system::error_code & ec)
```

AST · строки 377–388

```
380 Объявляет — bool need_interrupt = false;
381 Объявляет — op_queue<operation> ops;
382 Цикл — for (int i = 0; i < max_ops; ++i)
383   Записывает в need_interrupt значение op_queue_[i].cancel_operations( descriptor, ops, ec) || need_interrupt
385 Вызывает scheduler_.post_deferred_completions(ops)
386 Если (need_interrupt)
387   Вызывает interrupter_.interrupt()
```

<a id="sym-1614020"></a>

## boost::asio::detail::service_registry::use_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.hpp, строка 25 · function

```
Service & boost::asio::detail::service_registry::use_service()
```

Границы Ctags · строки 25–31

```
27 Объявляет — execution_context::service::key key;
28 Вызывает init_key<Service>(key, 0)
29 Объявляет — factory_type factory = &service_registry::create<Service, execution_context>;
30 Возвращает *static_cast<Service*>(do_use_service(key, factory, &owner_))
```

<a id="sym-1614021"></a>

## boost::asio::detail::service_registry::use_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.hpp, строка 34 · function

```
Service & boost::asio::detail::service_registry::use_service(io_context & owner)
```

Границы Ctags · строки 34–40

```
36 Объявляет — execution_context::service::key key;
37 Вызывает init_key<Service>(key, 0)
38 Объявляет — factory_type factory = &service_registry::create<Service, io_context>;
39 Возвращает *static_cast<Service*>(do_use_service(key, factory, &owner))
```

<a id="sym-1614022"></a>

## boost::asio::detail::service_registry::add_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.hpp, строка 43 · function

```
void boost::asio::detail::service_registry::add_service(Service * new_service)
```

AST · строки 43–48

```
45 Объявляет — execution_context::service::key key;
46 Вызывает init_key<Service>(key, 0)
47 Возвращает do_add_service(key, new_service)
```

<a id="sym-1614023"></a>

## boost::asio::detail::service_registry::has_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.hpp, строка 51 · function

```
bool boost::asio::detail::service_registry::has_service() const
```

AST · строки 51–56

```
53 Объявляет — execution_context::service::key key;
54 Вызывает init_key<Service>(key, 0)
55 Возвращает do_has_service(key)
```

<a id="sym-1614024"></a>

## boost::asio::detail::service_registry::init_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.hpp, строка 59 · function

```
void boost::asio::detail::service_registry::init_key(execution_context::service::key & key,...)
```

Передаёт управление init_key_from_id с аргументами key, Service::id. Сам вызов записан как отдельная инструкция.

AST · строки 59–63

```
62 Вызывает init_key_from_id(key, Service::id)
```

<a id="sym-1614025"></a>

## boost::asio::detail::service_registry::init_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.hpp, строка 67 · function

```
void boost::asio::detail::service_registry::init_key(execution_context::service::key & key,enable_if_t<is_base_of<typename Service::key_type,Service>::value> *)
```

AST · строки 67–72

```
70 Записывает в key.type_info_ значение &typeid(typeid_wrapper<Service>)
71 Записывает в key.id_ значение 0
```

<a id="sym-1614026"></a>

## boost::asio::detail::service_registry::init_key_from_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.hpp, строка 75 · function

```
void boost::asio::detail::service_registry::init_key_from_id(execution_context::service::key & key,const service_id<Service> &)
```

AST · строки 75–80

```
78 Записывает в key.type_info_ значение &typeid(typeid_wrapper<Service>)
79 Записывает в key.id_ значение 0
```

<a id="sym-1614027"></a>

## boost::asio::detail::service_registry::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.hpp, строка 84 · function

```
execution_context::service * boost::asio::detail::service_registry::create(void * owner)
```

AST · строки 84–87

```
86 Возвращает new Service(*static_cast<Owner*>(owner))
```

<a id="sym-1614028"></a>

## boost::asio::detail::service_registry::service_registry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.ipp, строка 29 · function

```
boost::asio::detail::service_registry::service_registry(execution_context & owner)
```

AST · строки 29–33

```
30 Инициализирует — : owner_(owner), first_service_(0)
32 Пустое тело функции.
```

<a id="sym-1614029"></a>

## boost::asio::detail::service_registry::~service_registry

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.ipp, строка 35 · function

```
boost::asio::detail::service_registry::~service_registry()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1614030"></a>

## boost::asio::detail::service_registry::shutdown_services

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.ipp, строка 39 · function

```
void boost::asio::detail::service_registry::shutdown_services()
```

AST · строки 39–47

```
41 Объявляет — execution_context::service* service = first_service_;
42 Цикл с условием — while (service)
44   Вызывает service->shutdown()
45   Записывает в service значение service->next_
```

<a id="sym-1614031"></a>

## boost::asio::detail::service_registry::destroy_services

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.ipp, строка 49 · function

```
void boost::asio::detail::service_registry::destroy_services()
```

AST · строки 49–57

```
51 Цикл с условием — while (first_service_)
53   Объявляет — execution_context::service* next_service = first_service_->next_;
54   Вызывает destroy(first_service_)
55   Записывает в first_service_ значение next_service
```

<a id="sym-1614032"></a>

## boost::asio::detail::service_registry::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.ipp, строка 59 · function

```
void boost::asio::detail::service_registry::notify_fork(execution_context::fork_event fork_ev)
```

AST · строки 59–86

```
64 Объявляет — std::vector<execution_context::service*> services;
66 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
67 Объявляет — execution_context::service* service = first_service_;
68 Цикл с условием — while (service)
70   Вызывает services.push_back(service)
71   Записывает в service значение service->next_
79 Объявляет — std::size_t num_services = services.size();
80 Если (fork_ev == execution_context::fork_prepare)
81   Цикл — for (std::size_t i = 0; i < num_services; ++i)
82     Вызывает services[i]->notify_fork(fork_ev)
83 Иначе
84   Цикл — for (std::size_t i = num_services; i > 0; --i)
85     Вызывает services[i - 1]->notify_fork(fork_ev)
```

<a id="sym-1614033"></a>

## boost::asio::detail::service_registry::init_key_from_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.ipp, строка 88 · function

```
void boost::asio::detail::service_registry::init_key_from_id(execution_context::service::key & key,const execution_context::id & id)
```

AST · строки 88–93

```
91 Записывает в key.type_info_ значение 0
92 Записывает в key.id_ значение &id
```

<a id="sym-1614034"></a>

## boost::asio::detail::service_registry::keys_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.ipp, строка 95 · function

```
bool boost::asio::detail::service_registry::keys_match(const execution_context::service::key & key1,const execution_context::service::key & key2)
```

AST · строки 95–106

```
99 Если (key1.id_ && key2.id_)
100   Если (key1.id_ == key2.id_)
101     Возвращает true
102 Если (key1.type_info_ && key2.type_info_)
103   Если (*key1.type_info_ == *key2.type_info_)
104     Возвращает true
105 Возвращает false
```

<a id="sym-1614035"></a>

## boost::asio::detail::service_registry::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.ipp, строка 108 · function

```
void boost::asio::detail::service_registry::destroy(execution_context::service * service)
```

AST · строки 108–111

```
110 Операция — delete service
```

<a id="sym-1614036"></a>

## boost::asio::detail::service_registry::do_use_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.ipp, строка 113 · function

```
execution_context::service * boost::asio::detail::service_registry::do_use_service(const execution_context::service::key & key,factory_type factory,void * owner)
```

AST · строки 113–151

```
117 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
120 Объявляет — execution_context::service* service = first_service_;
121 Цикл с условием — while (service)
123   Если (keys_match(service->key_, key))
124     Возвращает service
125   Записывает в service значение service->next_
131 Вызывает lock.unlock()
132 Объявляет — auto_service_ptr new_service = { factory(owner) };
133 Записывает в new_service.ptr_->key_ значение key
134 Вызывает lock.lock()
138 Записывает в service значение first_service_
139 Цикл с условием — while (service)
141   Если (keys_match(service->key_, key))
142     Возвращает service
143   Записывает в service значение service->next_
147 Записывает в new_service.ptr_->next_ значение first_service_
148 Записывает в first_service_ значение new_service.ptr_
149 Записывает в new_service.ptr_ значение 0
150 Возвращает first_service_
```

<a id="sym-1614037"></a>

## boost::asio::detail::service_registry::do_add_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.ipp, строка 153 · function

```
void boost::asio::detail::service_registry::do_add_service(const execution_context::service::key & key,execution_context::service * new_service)
```

AST · строки 153–175

```
157 Если (&owner_ != &new_service->context())
158   Вызывает boost::asio::detail::throw_exception(invalid_service_owner())
160 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
163 Объявляет — execution_context::service* service = first_service_;
164 Цикл с условием — while (service)
166   Если (keys_match(service->key_, key))
167     Вызывает boost::asio::detail::throw_exception(service_already_exists())
168   Записывает в service значение service->next_
172 Записывает в new_service->key_ значение key
173 Записывает в new_service->next_ значение first_service_
174 Записывает в first_service_ значение new_service
```

<a id="sym-1614038"></a>

## boost::asio::detail::service_registry::do_has_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/service_registry.ipp, строка 177 · function

```
bool boost::asio::detail::service_registry::do_has_service(const execution_context::service::key & key) const
```

AST · строки 177–191

```
180 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
182 Объявляет — execution_context::service* service = first_service_;
183 Цикл с условием — while (service)
185   Если (keys_match(service->key_, key))
186     Возвращает true
187   Записывает в service значение service->next_
190 Возвращает false
```

<a id="sym-1614039"></a>

## boost::asio::detail::get_signal_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 63 · function

```
signal_state * boost::asio::detail::get_signal_state()
```

AST · строки 63–69

```
65 Объявляет — static signal_state state = { BOOST_ASIO_STATIC_MUTEX_INIT, -1, -1, false, 0, { 0 }, { signal_set_base::flags_t() } };
68 Возвращает &state
```

<a id="sym-1614040"></a>

## boost::asio::detail::boost_asio_signal_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 71 · function

```
void boost::asio::detail::boost_asio_signal_handler(int signal_number)
```

AST · строки 71–93

```
73 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) \
76   Вызывает signal_set_service::deliver_signal(signal_number)
77   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS)
80     Объявляет — int saved_errno = errno;
81     Объявляет — signal_state* state = get_signal_state();
82     Объявляет — signed_size_type result = ::write(state->write_descriptor_, &signal_number, sizeof(signal_number));
84     Операция — (void)result
85     Записывает в errno значение saved_errno
90 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_SIGNAL) && !defined(BOOST_ASIO_HAS_SIGACTION)
91   Вызывает ::signal(signal_number, boost_asio_signal_handler)
```

<a id="sym-1614041"></a>

## boost::asio::detail::signal_set_service::pipe_read_op::pipe_read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 107 · function

```
boost::asio::detail::signal_set_service::pipe_read_op::pipe_read_op()
```

AST · строки 107–111

```
108 Инициализирует — : io_uring_operation(boost::system::error_code(), &pipe_read_op::do_prepare, &pipe_read_op::do_perform, pipe_read_op::do_complete)
110 Пустое тело функции.
```

<a id="sym-1614042"></a>

## boost::asio::detail::signal_set_service::pipe_read_op::do_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 113 · function

```
void boost::asio::detail::signal_set_service::pipe_read_op::do_prepare(io_uring_operation *,::io_uring_sqe * sqe)
```

AST · строки 113–119

```
115 Объявляет — signal_state* state = get_signal_state();
117 Объявляет — int fd = state->read_descriptor_;
118 Вызывает ::io_uring_prep_poll_add(sqe, fd, POLLIN)
```

<a id="sym-1614043"></a>

## boost::asio::detail::signal_set_service::pipe_read_op::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 121 · function

```
bool boost::asio::detail::signal_set_service::pipe_read_op::do_perform(io_uring_operation *,bool)
```

AST · строки 121–132

```
123 Объявляет — signal_state* state = get_signal_state();
125 Объявляет — int fd = state->read_descriptor_;
126 Объявляет — int signal_number = 0;
127 Цикл с условием — while (::read(fd, &signal_number, sizeof(int)) == sizeof(int))
128   Если (signal_number >= 0 && signal_number < max_signal_number)
129     Вызывает signal_set_service::deliver_signal(signal_number)
131 Возвращает false
```

<a id="sym-1614044"></a>

## boost::asio::detail::signal_set_service::pipe_read_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 154 · function

```
void boost::asio::detail::signal_set_service::pipe_read_op::do_complete(void *,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 154–160

```
158 Объявляет — pipe_read_op* o(static_cast<pipe_read_op*>(base));
159 Операция — delete o
```

<a id="sym-1614045"></a>

## boost::asio::detail::signal_set_service::signal_set_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 166 · function

```
boost::asio::detail::signal_set_service::signal_set_service(execution_context & context)
```

AST · строки 166–201

```
167 Инициализирует — : execution_context_service_base<signal_set_service>(context), scheduler_(boost::asio::use_service<scheduler_impl>(context)), #if !defined(BOOST_ASIO_WINDOWS) \ && !defined(BOOST_ASIO_WINDOWS_RUNTIME) \ && !defined(__CYGWIN__) # if defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT) io_uring_service_(boost::asio::use_service<io_uring_service>(context)), # else // defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT) reactor_(boost::asio::use_service<reactor>(context)), # endif // defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT) #endif // !defined(BOOST_ASIO_WINDOWS) // && !defined(BOOST_ASIO_WINDOWS_RUNTIME) // && !defined(__CYGWIN__) next_(0), prev_(0)
183 Вызывает get_signal_state()->mutex_.init()
185 Ветка препроцессора — #if !defined(BOOST_ASIO_WINDOWS) \
188   Ветка препроцессора — # if defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT)
189     Вызывает io_uring_service_.init_task()
190     Ветка препроцессора — # else // defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT)
191       Вызывает reactor_.init_task()
197 Цикл — for (int i = 0; i < max_signal_number; ++i)
198   Записывает в registrations_[i] значение 0
200 Вызывает add_service(this)
```

<a id="sym-1614046"></a>

## boost::asio::detail::signal_set_service::~signal_set_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 203 · function

```
boost::asio::detail::signal_set_service::~signal_set_service()
```

Передаёт управление remove_service с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает remove_service(this)
```

<a id="sym-1614047"></a>

## boost::asio::detail::signal_set_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 208 · function

```
void boost::asio::detail::signal_set_service::shutdown()
```

AST · строки 208–225

```
210 Вызывает remove_service(this)
212 Объявляет — op_queue<operation> ops;
214 Цикл — for (int i = 0; i < max_signal_number; ++i)
216   Объявляет — registration* reg = registrations_[i];
217   Цикл с условием — while (reg)
219     Вызывает ops.push(*reg->queue_)
220     Записывает в reg значение reg->next_in_table_
224 Вызывает scheduler_.abandon_operations(ops)
```

<a id="sym-1614048"></a>

## boost::asio::detail::signal_set_service::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 227 · function

```
void boost::asio::detail::signal_set_service::notify_fork(execution_context::fork_event fork_ev)
```

AST · строки 227–297

```
229 Ветка препроцессора — #if !defined(BOOST_ASIO_WINDOWS) \
232   Объявляет — signal_state* state = get_signal_state();
233   Объявляет — static_mutex::scoped_lock lock(state->mutex_);
235   Выбор ветви — switch (fork_ev)
237     Ветка execution_context::fork_prepare
239       Объявляет — int read_descriptor = state->read_descriptor_;
240       Записывает в state->fork_prepared_ значение true
241       Вызывает lock.unlock()
242       Ветка препроцессора — # if defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT)
243         Операция — (void)read_descriptor
244         Вызывает io_uring_service_.deregister_io_object(io_object_data_)
245         Вызывает io_uring_service_.cleanup_io_object(io_object_data_)
246         Ветка препроцессора — # else // defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT)
247           Вызывает reactor_.deregister_internal_descriptor(read_descriptor, reactor_data_)
248           Вызывает reactor_.cleanup_descriptor_data(reactor_data_)
251       Выходит из ближайшего цикла или switch — break;
252     Ветка execution_context::fork_parent
253       Если (state->fork_prepared_)
255         Объявляет — int read_descriptor = state->read_descriptor_;
256         Записывает в state->fork_prepared_ значение false
257         Вызывает lock.unlock()
258         Ветка препроцессора — # if defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT)
259           Операция — (void)read_descriptor
260           Вызывает io_uring_service_.register_internal_io_object(io_object_data_, io_uring_service::read_op, new pipe_read_op)
262           Ветка препроцессора — # else // defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT)
263             Вызывает reactor_.register_internal_descriptor(reactor::read_op, read_descriptor, reactor_data_, new pipe_read_op)
267       Выходит из ближайшего цикла или switch — break;
268     Ветка execution_context::fork_child
269       Если (state->fork_prepared_)
271         Объявляет — boost::asio::detail::signal_blocker blocker;
272         Вызывает close_descriptors()
273         Вызывает open_descriptors()
274         Объявляет — int read_descriptor = state->read_descriptor_;
275         Записывает в state->fork_prepared_ значение false
276         Вызывает lock.unlock()
277         Ветка препроцессора — # if defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT)
278           Операция — (void)read_descriptor
279           Вызывает io_uring_service_.register_internal_io_object(io_object_data_, io_uring_service::read_op, new pipe_read_op)
281           Ветка препроцессора — # else // defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT)
282             Вызывает reactor_.register_internal_descriptor(reactor::read_op, read_descriptor, reactor_data_, new pipe_read_op)
286       Выходит из ближайшего цикла или switch — break;
287     Ветка default
288       Выходит из ближайшего цикла или switch — break;
290   Ветка препроцессора — #else // !defined(BOOST_ASIO_WINDOWS)
293     Операция — (void)fork_ev
```

<a id="sym-1614049"></a>

## boost::asio::detail::signal_set_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 299 · function

```
void boost::asio::detail::signal_set_service::construct(signal_set_service::implementation_type & impl)
```

Выполняет присваивание impl.signals_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 299–303

```
302 Записывает в impl.signals_ значение 0
```

<a id="sym-1614050"></a>

## boost::asio::detail::signal_set_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 305 · function

```
void boost::asio::detail::signal_set_service::destroy(signal_set_service::implementation_type & impl)
```

AST · строки 305–311

```
308 Объявляет — boost::system::error_code ignored_ec;
309 Вызывает clear(impl, ignored_ec)
310 Вызывает cancel(impl, ignored_ec)
```

<a id="sym-1614051"></a>

## boost::asio::detail::signal_set_service::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 313 · function

```
boost::system::error_code boost::asio::detail::signal_set_service::add(signal_set_service::implementation_type & impl,int signal_number,signal_set_base::flags_t f,boost::system::error_code & ec)
```

AST с фрагментами · строки 313–428

```
318 Если (signal_number < 0 || signal_number >= max_signal_number)
320   Записывает в ec значение boost::asio::error::invalid_argument
321   Возвращает ec
325 Ветка препроцессора — #if !defined(BOOST_ASIO_HAS_SIGACTION)
326   Если (f != signal_set_base::flags::dont_care)
328     Записывает в ec значение boost::asio::error::operation_not_supported
329     Возвращает ec
333 Объявляет — signal_state* state = get_signal_state();
334 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
337 Объявляет — registration** insertion_point = &impl.signals_;
338 Объявляет — registration* next = impl.signals_;
339 Цикл с условием — while (next && next->signal_number_ < signal_number)
341   Записывает в insertion_point значение &next->next_in_set_
342   Записывает в next значение next->next_in_set_
346 Если (next == 0 || next->signal_number_ != signal_number)
348   Объявляет — registration* new_registration = new registration;
350   Ветка препроцессора — #if defined(BOOST_ASIO_HAS_SIGNAL) || defined(BOOST_ASIO_HAS_SIGACTION)
352     Если (state->registration_count_[signal_number] == 0)
354       Ветка препроцессора — # if defined(BOOST_ASIO_HAS_SIGACTION)
355         Объявляет — using namespace std;
356         Объявляет — struct sigaction sa;
357         Вызывает memset(&sa, 0, sizeof(sa))
358         Записывает в sa.sa_handler значение boost_asio_signal_handler
359         Вызывает sigfillset(&sa.sa_mask)
360         Если (f != signal_set_base::flags::dont_care)
361           Записывает в sa.sa_flags значение static_cast<int>(f)
362         Если (::sigaction(signal_number, &sa, 0) == -1)
364           Если (::signal(signal_number, boost_asio_signal_handler) == SIG_ERR)
364             Операция — 
367       Ветка препроцессора — # if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
368         Записывает в ec значение boost::asio::error::invalid_argument
369         Ветка препроцессора — # else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
370           Записывает в ec значение boost::system::error_code(errno, boost::asio::error::get_system_category())
373       Операция — delete new_registration
374       Возвращает ec
376       Ветка препроцессора — # if defined(BOOST_ASIO_HAS_SIGACTION)
377         Записывает в state->flags_[signal_number] значение f
380     Ветка препроцессора — # if defined(BOOST_ASIO_HAS_SIGACTION)
382       Объявляет — else if (f != signal_set_base::flags::dont_care)
384       Если (f != state->flags_[signal_number])
386         Объявляет — using namespace std;
387         Если (state->flags_[signal_number] != signal_set_base::flags::dont_care)
389           Записывает в ec значение boost::asio::error::invalid_argument
390           Операция — delete new_registration
391           Возвращает ec
393         Объявляет — struct sigaction sa;
394         Вызывает memset(&sa, 0, sizeof(sa))
395         Записывает в sa.sa_handler значение boost_asio_signal_handler
396         Вызывает sigfillset(&sa.sa_mask)
397         Записывает в sa.sa_flags значение static_cast<int>(f)
398         Если (::sigaction(signal_number, &sa, 0) == -1)
400           Записывает в ec значение boost::system::error_code(errno, boost::asio::error::get_system_category())
402           Операция — delete new_registration
403           Возвращает ec
405         Записывает в state->flags_[signal_number] значение f
412   Записывает в new_registration->signal_number_ значение signal_number
413   Записывает в new_registration->queue_ значение &impl.queue_
414   Записывает в new_registration->next_in_set_ значение next
415   Записывает в *insertion_point значение new_registration
418   Записывает в new_registration->next_in_table_ значение registrations_[signal_number]
419   Если (registrations_[signal_number])
420     Записывает в registrations_[signal_number]->prev_in_table_ значение new_registration
421   Записывает в registrations_[signal_number] значение new_registration
423   Операция — ++state->registration_count_[signal_number]
426 Записывает в ec значение boost::system::error_code()
427 Возвращает ec
```

<a id="sym-1614052"></a>

## boost::asio::detail::signal_set_service::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 430 · function

```
boost::system::error_code boost::asio::detail::signal_set_service::remove(signal_set_service::implementation_type & impl,int signal_number,boost::system::error_code & ec)
```

AST с фрагментами · строки 430–501

```
435 Если (signal_number < 0 || signal_number >= max_signal_number)
437   Записывает в ec значение boost::asio::error::invalid_argument
438   Возвращает ec
441 Объявляет — signal_state* state = get_signal_state();
442 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
445 Объявляет — registration** deletion_point = &impl.signals_;
446 Объявляет — registration* reg = impl.signals_;
447 Цикл с условием — while (reg && reg->signal_number_ < signal_number)
449   Записывает в deletion_point значение &reg->next_in_set_
450   Записывает в reg значение reg->next_in_set_
453 Если (reg != 0 && reg->signal_number_ == signal_number)
455   Ветка препроцессора — #if defined(BOOST_ASIO_HAS_SIGNAL) || defined(BOOST_ASIO_HAS_SIGACTION)
457     Если (state->registration_count_[signal_number] == 1)
459       Ветка препроцессора — # if defined(BOOST_ASIO_HAS_SIGACTION)
460         Объявляет — using namespace std;
461         Объявляет — struct sigaction sa;
462         Вызывает memset(&sa, 0, sizeof(sa))
463         Записывает в sa.sa_handler значение SIG_DFL
464         Если (::sigaction(signal_number, &sa, 0) == -1)
466           Если (::signal(signal_number, SIG_DFL) == SIG_ERR)
466             Операция — 
469       Ветка препроцессора — # if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
470         Записывает в ec значение boost::asio::error::invalid_argument
471         Ветка препроцессора — # else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
472           Записывает в ec значение boost::system::error_code(errno, boost::asio::error::get_system_category())
475       Возвращает ec
477       Ветка препроцессора — # if defined(BOOST_ASIO_HAS_SIGACTION)
478         Записывает в state->flags_[signal_number] значение signal_set_base::flags_t()
484   Записывает в *deletion_point значение reg->next_in_set_
487   Если (registrations_[signal_number] == reg)
488     Записывает в registrations_[signal_number] значение reg->next_in_table_
489   Если (reg->prev_in_table_)
490     Записывает в reg->prev_in_table_->next_in_table_ значение reg->next_in_table_
491   Если (reg->next_in_table_)
492     Записывает в reg->next_in_table_->prev_in_table_ значение reg->prev_in_table_
494   Операция — --state->registration_count_[signal_number]
496   Операция — delete reg
499 Записывает в ec значение boost::system::error_code()
500 Возвращает ec
```

<a id="sym-1614053"></a>

## boost::asio::detail::signal_set_service::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 503 · function

```
boost::system::error_code boost::asio::detail::signal_set_service::clear(signal_set_service::implementation_type & impl,boost::system::error_code & ec)
```

AST с фрагментами · строки 503–556

```
507 Объявляет — signal_state* state = get_signal_state();
508 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
510 Цикл с условием — while (registration* reg = impl.signals_)
512   Ветка препроцессора — #if defined(BOOST_ASIO_HAS_SIGNAL) || defined(BOOST_ASIO_HAS_SIGACTION)
514     Если (state->registration_count_[reg->signal_number_] == 1)
516       Ветка препроцессора — # if defined(BOOST_ASIO_HAS_SIGACTION)
517         Объявляет — using namespace std;
518         Объявляет — struct sigaction sa;
519         Вызывает memset(&sa, 0, sizeof(sa))
520         Записывает в sa.sa_handler значение SIG_DFL
521         Если (::sigaction(reg->signal_number_, &sa, 0) == -1)
523           Если (::signal(reg->signal_number_, SIG_DFL) == SIG_ERR)
523             Операция — 
526       Ветка препроцессора — # if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
527         Записывает в ec значение boost::asio::error::invalid_argument
528         Ветка препроцессора — # else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
529           Записывает в ec значение boost::system::error_code(errno, boost::asio::error::get_system_category())
532       Возвращает ec
534       Ветка препроцессора — # if defined(BOOST_ASIO_HAS_SIGACTION)
535         Записывает в state->flags_[reg->signal_number_] значение signal_set_base::flags_t()
541   Если (registrations_[reg->signal_number_] == reg)
542     Записывает в registrations_[reg->signal_number_] значение reg->next_in_table_
543   Если (reg->prev_in_table_)
544     Записывает в reg->prev_in_table_->next_in_table_ значение reg->next_in_table_
545   Если (reg->next_in_table_)
546     Записывает в reg->next_in_table_->prev_in_table_ значение reg->prev_in_table_
548   Операция — --state->registration_count_[reg->signal_number_]
550   Записывает в impl.signals_ значение reg->next_in_set_
551   Операция — delete reg
554 Записывает в ec значение boost::system::error_code()
555 Возвращает ec
```

<a id="sym-1614054"></a>

## boost::asio::detail::signal_set_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 558 · function

```
boost::system::error_code boost::asio::detail::signal_set_service::cancel(signal_set_service::implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 558–582

```
562 Вызывает BOOST_ASIO_HANDLER_OPERATION((scheduler_.context(), "signal_set", &impl, 0, "cancel"))
565 Объявляет — op_queue<operation> ops;
567 Объявляет — signal_state* state = get_signal_state();
568 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
570 Цикл с условием — while (signal_op* op = impl.queue_.front())
572   Записывает в op->ec_ значение boost::asio::error::operation_aborted
573   Вызывает impl.queue_.pop()
574   Вызывает ops.push(op)
578 Вызывает scheduler_.post_deferred_completions(ops)
580 Записывает в ec значение boost::system::error_code()
581 Возвращает ec
```

<a id="sym-1614055"></a>

## boost::asio::detail::signal_set_service::cancel_ops_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 584 · function

```
void boost::asio::detail::signal_set_service::cancel_ops_by_key(signal_set_service::implementation_type & impl,void * cancellation_key)
```

AST · строки 584–609

```
587 Объявляет — op_queue<operation> ops;
589 Объявляет — op_queue<signal_op> other_ops;
590 Объявляет — signal_state* state = get_signal_state();
591 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
593 Цикл с условием — while (signal_op* op = impl.queue_.front())
595   Вызывает impl.queue_.pop()
596   Если (op->cancellation_key_ == cancellation_key)
598     Записывает в op->ec_ значение boost::asio::error::operation_aborted
599     Вызывает ops.push(op)
601   Иначе
602     Вызывает other_ops.push(op)
605 Вызывает impl.queue_.push(other_ops)
608 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1614056"></a>

## boost::asio::detail::signal_set_service::deliver_signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 611 · function

```
void boost::asio::detail::signal_set_service::deliver_signal(int signal_number)
```

AST · строки 611–645

```
613 Объявляет — signal_state* state = get_signal_state();
614 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
616 Объявляет — signal_set_service* service = state->service_list_;
617 Цикл с условием — while (service)
619   Объявляет — op_queue<operation> ops;
621   Объявляет — registration* reg = service->registrations_[signal_number];
622   Цикл с условием — while (reg)
624     Если (reg->queue_->empty())
626       Операция — ++reg->undelivered_
628     Иначе
630       Цикл с условием — while (signal_op* op = reg->queue_->front())
632         Записывает в op->signal_number_ значение signal_number
633         Вызывает reg->queue_->pop()
634         Вызывает ops.push(op)
638     Записывает в reg значение reg->next_in_table_
641   Вызывает service->scheduler_.post_deferred_completions(ops)
643   Записывает в service значение service->next_
```

<a id="sym-1614057"></a>

## boost::asio::detail::signal_set_service::add_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 647 · function

```
void boost::asio::detail::signal_set_service::add_service(signal_set_service * service)
```

AST · строки 647–697

```
649 Объявляет — signal_state* state = get_signal_state();
650 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
652 Ветка препроцессора — #if !defined(BOOST_ASIO_WINDOWS) && !defined(__CYGWIN__)
654   Если (state->service_list_ == 0)
655     Вызывает open_descriptors()
660 Если (state->service_list_ != 0)
662   Если (!config(service->context()).get("scheduler", "locking", true) || !config(state->service_list_->context()).get( "scheduler", "locking", true))
666     Объявляет — std::logic_error ex( "Thread-unsafe execution context objects require " "exclusive access to signal handling.");
669     Вызывает boost::asio::detail::throw_exception(ex)
674 Записывает в service->next_ значение state->service_list_
675 Записывает в service->prev_ значение 0
676 Если (state->service_list_)
677   Записывает в state->service_list_->prev_ значение service
678 Записывает в state->service_list_ значение service
680 Ветка препроцессора — #if !defined(BOOST_ASIO_WINDOWS) \
684   Объявляет — int read_descriptor = state->read_descriptor_;
685   Вызывает lock.unlock()
686   Ветка препроцессора — # if defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT)
687     Операция — (void)read_descriptor
688     Вызывает service->io_uring_service_.register_internal_io_object( service->io_object_data_, io_uring_service::read_op, new pipe_read_op)
690     Ветка препроцессора — # else // defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT)
691       Вызывает service->reactor_.register_internal_descriptor(reactor::read_op, read_descriptor, service->reactor_data_, new pipe_read_op)
```

<a id="sym-1614058"></a>

## boost::asio::detail::signal_set_service::remove_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 699 · function

```
void boost::asio::detail::signal_set_service::remove_service(signal_set_service * service)
```

AST · строки 699–743

```
701 Объявляет — signal_state* state = get_signal_state();
702 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
704 Если (service->next_ || service->prev_ || state->service_list_ == service)
706   Ветка препроцессора — #if !defined(BOOST_ASIO_WINDOWS) \
710     Объявляет — int read_descriptor = state->read_descriptor_;
711     Вызывает lock.unlock()
712     Ветка препроцессора — # if defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT)
713       Операция — (void)read_descriptor
714       Вызывает service->io_uring_service_.deregister_io_object(service->io_object_data_)
715       Вызывает service->io_uring_service_.cleanup_io_object(service->io_object_data_)
716       Вызывает lock.lock()
717       Ветка препроцессора — # else // defined(BOOST_ASIO_HAS_IO_URING_AS_DEFAULT)
718         Вызывает service->reactor_.deregister_internal_descriptor( read_descriptor, service->reactor_data_)
720         Вызывает service->reactor_.cleanup_descriptor_data(service->reactor_data_)
721         Вызывает lock.lock()
728   Если (state->service_list_ == service)
729     Записывает в state->service_list_ значение service->next_
730   Если (service->prev_)
731     Записывает в service->prev_->next_ значение service->next_
732   Если (service->next_)
733     Записывает в service->next_->prev_ значение service->prev_
734   Записывает в service->next_ значение 0
735   Записывает в service->prev_ значение 0
737   Ветка препроцессора — #if !defined(BOOST_ASIO_WINDOWS) && !defined(__CYGWIN__)
739     Если (state->service_list_ == 0)
740       Вызывает close_descriptors()
```

<a id="sym-1614059"></a>

## boost::asio::detail::signal_set_service::open_descriptors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 745 · function

```
void boost::asio::detail::signal_set_service::open_descriptors()
```

AST · строки 745–775

```
747 Ветка препроцессора — #if !defined(BOOST_ASIO_WINDOWS) \
750   Объявляет — signal_state* state = get_signal_state();
752   Объявляет — int pipe_fds[2];
753   Если (::pipe(pipe_fds) == 0)
755     Записывает в state->read_descriptor_ значение pipe_fds[0]
756     Вызывает ::fcntl(state->read_descriptor_, F_SETFL, O_NONBLOCK)
758     Записывает в state->write_descriptor_ значение pipe_fds[1]
759     Вызывает ::fcntl(state->write_descriptor_, F_SETFL, O_NONBLOCK)
761     Ветка препроцессора — #if defined(FD_CLOEXEC)
762       Вызывает ::fcntl(state->read_descriptor_, F_SETFD, FD_CLOEXEC)
763       Вызывает ::fcntl(state->write_descriptor_, F_SETFD, FD_CLOEXEC)
766   Иначе
768     Объявляет — boost::system::error_code ec(errno, boost::asio::error::get_system_category());
770     Вызывает boost::asio::detail::throw_error(ec, "signal_set_service pipe")
```

<a id="sym-1614060"></a>

## boost::asio::detail::signal_set_service::close_descriptors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 777 · function

```
void boost::asio::detail::signal_set_service::close_descriptors()
```

AST · строки 777–794

```
779 Ветка препроцессора — #if !defined(BOOST_ASIO_WINDOWS) \
782   Объявляет — signal_state* state = get_signal_state();
784   Если (state->read_descriptor_ != -1)
785     Вызывает ::close(state->read_descriptor_)
786   Записывает в state->read_descriptor_ значение -1
788   Если (state->write_descriptor_ != -1)
789     Вызывает ::close(state->write_descriptor_)
790   Записывает в state->write_descriptor_ значение -1
```

<a id="sym-1614061"></a>

## boost::asio::detail::signal_set_service::start_wait_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/signal_set_service.ipp, строка 796 · function

```
void boost::asio::detail::signal_set_service::start_wait_op(signal_set_service::implementation_type & impl,signal_op * op)
```

AST · строки 796–819

```
799 Вызывает scheduler_.work_started()
801 Объявляет — signal_state* state = get_signal_state();
802 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
804 Объявляет — registration* reg = impl.signals_;
805 Цикл с условием — while (reg)
807   Если (reg->undelivered_ > 0)
809     Операция — --reg->undelivered_
810     Записывает в op->signal_number_ значение reg->signal_number_
811     Вызывает scheduler_.post_deferred_completion(op)
812     Завершает вызов без значения
815   Записывает в reg значение reg->next_in_set_
818 Вызывает impl.queue_.push(op)
```

<a id="sym-1614062"></a>

## boost::asio::detail::socket_ops::if_indextoname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 64 · prototype

```
char * boost::asio::detail::socket_ops::if_indextoname(unsigned int,char *)
```

Комментарий исходника

```
HP-UX doesn't declare these functions extern "C", so they are declared again
here to avoid linker errors about undefined symbols.
```

<a id="sym-1614063"></a>

## boost::asio::detail::socket_ops::if_nametoindex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 65 · prototype

```
unsigned int boost::asio::detail::socket_ops::if_nametoindex(const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614064"></a>

## boost::asio::detail::socket_ops::clear_last_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 70 · function

```
void boost::asio::detail::socket_ops::clear_last_error()
```

AST · строки 70–77

```
72 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
73   Вызывает WSASetLastError(0)
74   Ветка препроцессора — #else
75     Записывает в errno значение 0
```

<a id="sym-1614065"></a>

## boost::asio::detail::socket_ops::get_last_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 81 · function

```
void boost::asio::detail::socket_ops::get_last_error(boost::system::error_code & ec,bool is_error_condition)
```

AST · строки 81–98

```
84 Если (!is_error_condition)
86   Вызывает boost::asio::error::clear(ec)
88 Иначе
90   Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
91     Записывает в ec значение boost::system::error_code(WSAGetLastError(), boost::asio::error::get_system_category())
93     Ветка препроцессора — #else
94       Записывает в ec значение boost::system::error_code(errno, boost::asio::error::get_system_category())
```

<a id="sym-1614066"></a>

## boost::asio::detail::socket_ops::call_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 101 · function

```
socket_type boost::asio::detail::socket_ops::call_accept(SockLenType msghdr::*,socket_type s,void * addr,std::size_t * addrlen)
```

AST · строки 101–111

```
104 Объявляет — SockLenType tmp_addrlen = addrlen ? (SockLenType)*addrlen : 0;
105 Объявляет — socket_type result = ::accept(s, static_cast<socket_addr_type*>(addr), addrlen ? &tmp_addrlen : 0);
108 Если (addrlen)
109   Записывает в *addrlen значение (std::size_t)tmp_addrlen
110 Возвращает result
```

<a id="sym-1614067"></a>

## boost::asio::detail::socket_ops::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 113 · function

```
socket_type boost::asio::detail::socket_ops::accept(socket_type s,void * addr,std::size_t * addrlen,boost::system::error_code & ec)
```

AST · строки 113–141

```
116 Если (s == invalid_socket)
118   Записывает в ec значение boost::asio::error::bad_descriptor
119   Возвращает invalid_socket
122 Объявляет — socket_type new_s = call_accept(&msghdr::msg_namelen, s, addr, addrlen);
123 Вызывает get_last_error(ec, new_s == invalid_socket)
124 Если (new_s == invalid_socket)
125   Возвращает new_s
127 Ветка препроцессора — #if defined(__MACH__) && defined(__APPLE__) || defined(__FreeBSD__)
128   Объявляет — int optval = 1;
129   Объявляет — int result = ::setsockopt(new_s, SOL_SOCKET, SO_NOSIGPIPE, &optval, sizeof(optval));
131   Вызывает get_last_error(ec, result != 0)
132   Если (result != 0)
134     Вызывает ::close(new_s)
135     Возвращает invalid_socket
139 Вызывает boost::asio::error::clear(ec)
140 Возвращает new_s
```

<a id="sym-1614068"></a>

## boost::asio::detail::socket_ops::sync_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 143 · function

```
socket_type boost::asio::detail::socket_ops::sync_accept(socket_type s,state_type state,void * addr,std::size_t * addrlen,boost::system::error_code & ec)
```

AST с фрагментами · строки 143–185

```
147 Цикл — for (;;)
150   Объявляет — socket_type new_socket = socket_ops::accept(s, addr, addrlen, ec);
153   Если (new_socket != invalid_socket)
154     Возвращает new_socket
157   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
160     Если (state & user_set_non_blocking)
161       Возвращает invalid_socket
164   Иначе
164     Если (ec == boost::asio::error::connection_aborted)
166       Если (state & enable_connection_aborted)
167         Возвращает invalid_socket
170   Ветка препроцессора — #if defined(EPROTO)
171     Объявляет — else if (ec.value() == EPROTO)
173     Если (state & enable_connection_aborted)
174       Возвращает invalid_socket
178   Объявляет — else return invalid_socket;
182   Если (socket_ops::poll_read(s, 0, -1, ec) < 0)
183     Возвращает invalid_socket
```

<a id="sym-1614069"></a>

## boost::asio::detail::socket_ops::complete_iocp_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 189 · function

```
void boost::asio::detail::socket_ops::complete_iocp_accept(socket_type s,void * output_buffer,DWORD address_length,void * addr,std::size_t * addrlen,socket_type new_socket,boost::system::error_code & ec)
```

AST · строки 189–229

```
194 Если (ec.value() == ERROR_NETNAME_DELETED)
195   Записывает в ec значение boost::asio::error::connection_aborted
197 Если (!ec)
200   Если (addr && addrlen)
202     Объявляет — LPSOCKADDR local_addr = 0;
203     Объявляет — int local_addr_length = 0;
204     Объявляет — LPSOCKADDR remote_addr = 0;
205     Объявляет — int remote_addr_length = 0;
206     Вызывает GetAcceptExSockaddrs(output_buffer, 0, address_length, address_length, &local_addr, &local_addr_length, &remote_addr, &remote_addr_length)
209     Если (static_cast<std::size_t>(remote_addr_length) > *addrlen)
211       Записывает в ec значение boost::asio::error::invalid_argument
213     Иначе
215       Объявляет — using namespace std;
216       Вызывает memcpy(addr, remote_addr, remote_addr_length)
217       Записывает в *addrlen значение static_cast<std::size_t>(remote_addr_length)
223   Объявляет — SOCKET update_ctx_param = s;
224   Объявляет — socket_ops::state_type state = 0;
225   Вызывает socket_ops::setsockopt(new_socket, state, SOL_SOCKET, SO_UPDATE_ACCEPT_CONTEXT, &update_ctx_param, sizeof(SOCKET), ec)
```

<a id="sym-1614070"></a>

## boost::asio::detail::socket_ops::non_blocking_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 233 · function

```
bool boost::asio::detail::socket_ops::non_blocking_accept(socket_type s,state_type state,void * addr,std::size_t * addrlen,boost::system::error_code & ec,socket_type & new_socket)
```

AST с фрагментами · строки 233–275

```
237 Цикл — for (;;)
240   Записывает в new_socket значение socket_ops::accept(s, addr, addrlen, ec)
243   Если (new_socket != invalid_socket)
244     Возвращает true
247   Если (ec == boost::asio::error::interrupted)
248     Переходит к следующей итерации — continue;
251   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
256   Иначе
256     Если (ec == boost::asio::error::connection_aborted)
258       Если (state & enable_connection_aborted)
259         Возвращает true
262   Ветка препроцессора — #if defined(EPROTO)
263     Объявляет — else if (ec.value() == EPROTO)
265     Если (state & enable_connection_aborted)
266       Возвращает true
270   Объявляет — else return true;
273   Возвращает false
```

<a id="sym-1614071"></a>

## boost::asio::detail::socket_ops::call_bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 280 · function

```
int boost::asio::detail::socket_ops::call_bind(SockLenType msghdr::*,socket_type s,const void * addr,std::size_t addrlen)
```

AST · строки 280–285

```
283 Возвращает ::bind(s, static_cast<const socket_addr_type*>(addr), (SockLenType)addrlen)
```

<a id="sym-1614072"></a>

## boost::asio::detail::socket_ops::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 287 · function

```
int boost::asio::detail::socket_ops::bind(socket_type s,const void * addr,std::size_t addrlen,boost::system::error_code & ec)
```

AST · строки 287–299

```
290 Если (s == invalid_socket)
292   Записывает в ec значение boost::asio::error::bad_descriptor
293   Возвращает socket_error_retval
296 Объявляет — int result = call_bind(&msghdr::msg_namelen, s, addr, addrlen);
297 Вызывает get_last_error(ec, result != 0)
298 Возвращает result
```

<a id="sym-1614073"></a>

## boost::asio::detail::socket_ops::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 301 · function

```
int boost::asio::detail::socket_ops::close(socket_type s,state_type & state,bool destruction,boost::system::error_code & ec)
```

AST с фрагментами · строки 301–379

```
304 Объявляет — int result = 0;
305 Если (s != invalid_socket)
310   Если (destruction && (state & user_set_linger))
312     Объявляет — ::linger opt;
313     Записывает в opt.l_onoff значение 0
314     Записывает в opt.l_linger значение 0
315     Объявляет — boost::system::error_code ignored_ec;
316     Вызывает socket_ops::setsockopt(s, state, SOL_SOCKET, SO_LINGER, &opt, sizeof(opt), ignored_ec)
320   Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
321     Записывает в result значение ::closesocket(s)
322     Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
323       Записывает в result значение ::close(s)
325   Вызывает get_last_error(ec, result != 0)
327   Если (result != 0 && (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again))
337     Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
338       Объявляет — ioctl_arg_type arg = 0;
339       Вызывает ::ioctlsocket(s, FIONBIO, &arg)
340       Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
341         Ветка препроцессора — # if defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
342           Объявляет — int flags = ::fcntl(s, F_GETFL, 0);
343           Если (flags >= 0)
344             Вызывает ::fcntl(s, F_SETFL, flags & ~O_NONBLOCK)
345           Ветка препроцессора — # else // defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
346             Объявляет — ioctl_arg_type arg = 0;
347             Если ((state & possible_dup) == 0)
349               Записывает в result значение ::ioctl(s, FIONBIO, &arg)
350               Вызывает get_last_error(ec, result < 0)
352             Фрагмент с неоднозначным синтаксисом — if ((state & possible_dup) != 0
353             Ветка препроцессора — # if defined(ENOTTY)
354               Операция — || ec.value() == ENOTTY
356             Ветка препроцессора — # if defined(ENOTCAPABLE)
357               Операция — || ec.value() == ENOTCAPABLE # endif // defined(ENOTCAPABLE) ) { int flags = ::fcntl(s, F_GETFL, 0)
362               Если (flags >= 0)
363                 Вызывает ::fcntl(s, F_SETFL, flags & ~O_NONBLOCK)
364               Фрагмент с неоднозначным синтаксисом — }
367         Обновляет state операцией &= с ~non_blocking
369         Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
370           Записывает в result значение ::closesocket(s)
371           Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
372             Записывает в result значение ::close(s)
374         Вызывает get_last_error(ec, result != 0)
378 Возвращает result
```

<a id="sym-1614074"></a>

## boost::asio::detail::socket_ops::set_user_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 381 · function

```
bool boost::asio::detail::socket_ops::set_user_non_blocking(socket_type s,state_type & state,bool value,boost::system::error_code & ec)
```

AST с фрагментами · строки 381–446

```
384 Если (s == invalid_socket)
386   Записывает в ec значение boost::asio::error::bad_descriptor
387   Возвращает false
390 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
391   Объявляет — ioctl_arg_type arg = (value ? 1 : 0);
392   Объявляет — int result = ::ioctlsocket(s, FIONBIO, &arg);
393   Вызывает get_last_error(ec, result < 0)
394   Ветка препроцессора — #elif defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
395     Объявляет — int result = ::fcntl(s, F_GETFL, 0);
396     Вызывает get_last_error(ec, result < 0)
397     Если (result >= 0)
399       Объявляет — int flag = (value ? (result | O_NONBLOCK) : (result & ~O_NONBLOCK));
400       Записывает в result значение (flag != result) ? ::fcntl(s, F_SETFL, flag) : 0
401       Вызывает get_last_error(ec, result < 0)
403     Ветка препроцессора — #else // defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
404       Объявляет — ioctl_arg_type arg = (value ? 1 : 0);
405       Объявляет — int result = 0;
406       Если ((state & possible_dup) == 0)
408         Записывает в result значение ::ioctl(s, FIONBIO, &arg)
409         Вызывает get_last_error(ec, result < 0)
411       Фрагмент с неоднозначным синтаксисом — if ((state & possible_dup) != 0
412       Ветка препроцессора — # if defined(ENOTTY)
413         Операция — || ec.value() == ENOTTY
415       Ветка препроцессора — # if defined(ENOTCAPABLE)
416         Операция — || ec.value() == ENOTCAPABLE # endif // defined(ENOTCAPABLE) ) { result = ::fcntl(s, F_GETFL, 0)
421         Вызывает get_last_error(ec, result < 0)
422         Если (result >= 0)
424           Объявляет — int flag = (value ? (result | O_NONBLOCK) : (result & ~O_NONBLOCK));
425           Записывает в result значение (flag != result) ? ::fcntl(s, F_SETFL, flag) : 0
426           Вызывает get_last_error(ec, result < 0)
428         Фрагмент с неоднозначным синтаксисом — }
431       Если (result >= 0)
433         Если (value)
434           Обновляет state операцией |= с user_set_non_blocking
435         Иначе
440           Обновляет state операцией &= с ~(user_set_non_blocking | internal_non_blocking)
442         Возвращает true
445       Возвращает false
```

<a id="sym-1614075"></a>

## boost::asio::detail::socket_ops::set_internal_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 448 · function

```
bool boost::asio::detail::socket_ops::set_internal_non_blocking(socket_type s,state_type & state,bool value,boost::system::error_code & ec)
```

AST с фрагментами · строки 448–517

```
451 Если (s == invalid_socket)
453   Записывает в ec значение boost::asio::error::bad_descriptor
454   Возвращает false
457 Если (!value && (state & user_set_non_blocking))
462   Записывает в ec значение boost::asio::error::invalid_argument
463   Возвращает false
466 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
467   Объявляет — ioctl_arg_type arg = (value ? 1 : 0);
468   Объявляет — int result = ::ioctlsocket(s, FIONBIO, &arg);
469   Вызывает get_last_error(ec, result < 0)
470   Ветка препроцессора — #elif defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
471     Объявляет — int result = ::fcntl(s, F_GETFL, 0);
472     Вызывает get_last_error(ec, result < 0)
473     Если (result >= 0)
475       Объявляет — int flag = (value ? (result | O_NONBLOCK) : (result & ~O_NONBLOCK));
476       Записывает в result значение (flag != result) ? ::fcntl(s, F_SETFL, flag) : 0
477       Вызывает get_last_error(ec, result < 0)
479     Ветка препроцессора — #else // defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
480       Объявляет — ioctl_arg_type arg = (value ? 1 : 0);
481       Объявляет — int result = 0;
482       Если ((state & possible_dup) == 0)
484         Записывает в result значение ::ioctl(s, FIONBIO, &arg)
485         Вызывает get_last_error(ec, result < 0)
487       Фрагмент с неоднозначным синтаксисом — if ((state & possible_dup) != 0
488       Ветка препроцессора — # if defined(ENOTTY)
489         Операция — || ec.value() == ENOTTY
491       Ветка препроцессора — # if defined(ENOTCAPABLE)
492         Операция — || ec.value() == ENOTCAPABLE # endif // defined(ENOTCAPABLE) ) { result = ::fcntl(s, F_GETFL, 0)
497         Вызывает get_last_error(ec, result < 0)
498         Если (result >= 0)
500           Объявляет — int flag = (value ? (result | O_NONBLOCK) : (result & ~O_NONBLOCK));
501           Записывает в result значение (flag != result) ? ::fcntl(s, F_SETFL, flag) : 0
502           Вызывает get_last_error(ec, result < 0)
504         Фрагмент с неоднозначным синтаксисом — }
507       Если (result >= 0)
509         Если (value)
510           Обновляет state операцией |= с internal_non_blocking
511         Иначе
512           Обновляет state операцией &= с ~internal_non_blocking
513         Возвращает true
516       Возвращает false
```

<a id="sym-1614076"></a>

## boost::asio::detail::socket_ops::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 519 · function

```
int boost::asio::detail::socket_ops::shutdown(socket_type s,int what,boost::system::error_code & ec)
```

AST · строки 519–530

```
521 Если (s == invalid_socket)
523   Записывает в ec значение boost::asio::error::bad_descriptor
524   Возвращает socket_error_retval
527 Объявляет — int result = ::shutdown(s, what);
528 Вызывает get_last_error(ec, result != 0)
529 Возвращает result
```

<a id="sym-1614077"></a>

## boost::asio::detail::socket_ops::call_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 533 · function

```
int boost::asio::detail::socket_ops::call_connect(SockLenType msghdr::*,socket_type s,const void * addr,std::size_t addrlen)
```

AST · строки 533–538

```
536 Возвращает ::connect(s, static_cast<const socket_addr_type*>(addr), (SockLenType)addrlen)
```

<a id="sym-1614078"></a>

## boost::asio::detail::socket_ops::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 540 · function

```
int boost::asio::detail::socket_ops::connect(socket_type s,const void * addr,std::size_t addrlen,boost::system::error_code & ec)
```

AST · строки 540–561

```
543 Если (s == invalid_socket)
545   Записывает в ec значение boost::asio::error::bad_descriptor
546   Возвращает socket_error_retval
549 Объявляет — int result = call_connect(&msghdr::msg_namelen, s, addr, addrlen);
550 Вызывает get_last_error(ec, result != 0)
551 Ветка препроцессора — #if defined(__linux__)
552   Если (result != 0 && ec == boost::asio::error::try_again)
554     Если (static_cast<const socket_addr_type*>(addr)->sa_family == AF_UNIX)
555       Записывает в ec значение boost::asio::error::in_progress
556     Иначе
557       Записывает в ec значение boost::asio::error::no_buffer_space
560 Возвращает result
```

<a id="sym-1614079"></a>

## boost::asio::detail::socket_ops::sync_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 563 · function

```
void boost::asio::detail::socket_ops::sync_connect(socket_type s,const void * addr,std::size_t addrlen,boost::system::error_code & ec)
```

AST · строки 563–589

```
567 Вызывает socket_ops::connect(s, addr, addrlen, ec)
568 Если (ec != boost::asio::error::in_progress && ec != boost::asio::error::would_block)
572   Завершает вызов без значения
576 Если (socket_ops::poll_connect(s, -1, ec) < 0)
577   Завершает вызов без значения
580 Объявляет — int connect_error = 0;
581 Объявляет — size_t connect_error_len = sizeof(connect_error);
582 Если (socket_ops::getsockopt(s, 0, SOL_SOCKET, SO_ERROR, &connect_error, &connect_error_len, ec) == socket_error_retval)
584   Завершает вызов без значения
587 Записывает в ec значение boost::system::error_code(connect_error, boost::asio::error::get_system_category())
```

<a id="sym-1614080"></a>

## boost::asio::detail::socket_ops::complete_iocp_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 593 · function

```
void boost::asio::detail::socket_ops::complete_iocp_connect(socket_type s,boost::system::error_code & ec)
```

AST · строки 593–623

```
596 Выбор ветви — switch (ec.value())
598   Ветка ERROR_CONNECTION_REFUSED
599     Записывает в ec значение boost::asio::error::connection_refused
600     Выходит из ближайшего цикла или switch — break;
601   Ветка ERROR_NETWORK_UNREACHABLE
602     Записывает в ec значение boost::asio::error::network_unreachable
603     Выходит из ближайшего цикла или switch — break;
604   Ветка ERROR_HOST_UNREACHABLE
605     Записывает в ec значение boost::asio::error::host_unreachable
606     Выходит из ближайшего цикла или switch — break;
607   Ветка ERROR_SEM_TIMEOUT
608     Записывает в ec значение boost::asio::error::timed_out
609     Выходит из ближайшего цикла или switch — break;
610   Ветка default
611     Выходит из ближайшего цикла или switch — break;
614 Если (!ec)
618   Объявляет — socket_ops::state_type state = 0;
619   Объявляет — const int so_update_connect_context = 0x7010;
620   Вызывает socket_ops::setsockopt(s, state, SOL_SOCKET, so_update_connect_context, 0, 0, ec)
```

<a id="sym-1614081"></a>

## boost::asio::detail::socket_ops::non_blocking_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 627 · function

```
bool boost::asio::detail::socket_ops::non_blocking_connect(socket_type s,boost::system::error_code & ec)
```

AST · строки 627–677

```
631 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) \
634   Объявляет — fd_set write_fds;
635   Вызывает FD_ZERO(&write_fds)
636   Вызывает FD_SET(s, &write_fds)
637   Объявляет — fd_set except_fds;
638   Вызывает FD_ZERO(&except_fds)
639   Вызывает FD_SET(s, &except_fds)
640   Объявляет — timeval zero_timeout;
641   Записывает в zero_timeout.tv_sec значение 0
642   Записывает в zero_timeout.tv_usec значение 0
643   Объявляет — int ready = ::select(s + 1, 0, &write_fds, &except_fds, &zero_timeout);
644   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS)
647     Объявляет — pollfd fds;
648     Записывает в fds.fd значение s
649     Записывает в fds.events значение POLLOUT
650     Записывает в fds.revents значение 0
651     Объявляет — int ready = ::poll(&fds, 1, 0);
655 Если (ready == 0)
658   Возвращает false
662 Объявляет — int connect_error = 0;
663 Объявляет — size_t connect_error_len = sizeof(connect_error);
664 Если (socket_ops::getsockopt(s, 0, SOL_SOCKET, SO_ERROR, &connect_error, &connect_error_len, ec) == 0)
667   Если (connect_error)
669     Записывает в ec значение boost::system::error_code(connect_error, boost::asio::error::get_system_category())
672   Иначе
673     Вызывает boost::asio::error::clear(ec)
676 Возвращает true
```

<a id="sym-1614082"></a>

## boost::asio::detail::socket_ops::socketpair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 679 · function

```
int boost::asio::detail::socket_ops::socketpair(int af,int type,int protocol,socket_type sv[2],boost::system::error_code & ec)
```

AST · строки 679–694

```
682 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
683   Операция — (void)(af)
684   Операция — (void)(type)
685   Операция — (void)(protocol)
686   Операция — (void)(sv)
687   Записывает в ec значение boost::asio::error::operation_not_supported
688   Возвращает socket_error_retval
689   Ветка препроцессора — #else
690     Объявляет — int result = ::socketpair(af, type, protocol, sv);
691     Вызывает get_last_error(ec, result != 0)
692     Возвращает result
```

<a id="sym-1614083"></a>

## boost::asio::detail::socket_ops::sockatmark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 696 · function

```
bool boost::asio::detail::socket_ops::sockatmark(socket_type s,boost::system::error_code & ec)
```

AST · строки 696–722

```
698 Если (s == invalid_socket)
700   Записывает в ec значение boost::asio::error::bad_descriptor
701   Возвращает false
704 Ветка препроцессора — #if defined(SIOCATMARK)
705   Объявляет — ioctl_arg_type value = 0;
706   Ветка препроцессора — # if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
707     Объявляет — int result = ::ioctlsocket(s, SIOCATMARK, &value);
708     Ветка препроцессора — # else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
709       Объявляет — int result = ::ioctl(s, SIOCATMARK, &value);
711   Вызывает get_last_error(ec, result < 0)
712   Ветка препроцессора — # if defined(ENOTTY)
713     Если (ec.value() == ENOTTY)
714       Записывает в ec значение boost::asio::error::not_socket
716   Ветка препроцессора — #else // defined(SIOCATMARK)
717     Объявляет — int value = ::sockatmark(s);
718     Вызывает get_last_error(ec, value < 0)
721 Возвращает ec ? false : value != 0
```

<a id="sym-1614084"></a>

## boost::asio::detail::socket_ops::available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 724 · function

```
size_t boost::asio::detail::socket_ops::available(socket_type s,boost::system::error_code & ec)
```

AST · строки 724–745

```
726 Если (s == invalid_socket)
728   Записывает в ec значение boost::asio::error::bad_descriptor
729   Возвращает 0
732 Объявляет — ioctl_arg_type value = 0;
733 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
734   Объявляет — int result = ::ioctlsocket(s, FIONREAD, &value);
735   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
736     Объявляет — int result = ::ioctl(s, FIONREAD, &value);
738 Вызывает get_last_error(ec, result < 0)
739 Ветка препроцессора — #if defined(ENOTTY)
740   Если (ec.value() == ENOTTY)
741     Записывает в ec значение boost::asio::error::not_socket
744 Возвращает ec ? static_cast<size_t>(0) : static_cast<size_t>(value)
```

<a id="sym-1614085"></a>

## boost::asio::detail::socket_ops::listen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 747 · function

```
int boost::asio::detail::socket_ops::listen(socket_type s,int backlog,boost::system::error_code & ec)
```

AST · строки 747–758

```
749 Если (s == invalid_socket)
751   Записывает в ec значение boost::asio::error::bad_descriptor
752   Возвращает socket_error_retval
755 Объявляет — int result = ::listen(s, backlog);
756 Вызывает get_last_error(ec, result != 0)
757 Возвращает result
```

<a id="sym-1614086"></a>

## boost::asio::detail::socket_ops::init_buf_iov_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 760 · function

```
void boost::asio::detail::socket_ops::init_buf_iov_base(void * & base,void * addr)
```

Выполняет присваивание base из addr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 760–763

```
762 Записывает в base значение addr
```

<a id="sym-1614087"></a>

## boost::asio::detail::socket_ops::init_buf_iov_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 766 · function

```
void boost::asio::detail::socket_ops::init_buf_iov_base(T & base,void * addr)
```

AST · строки 766–769

```
768 Записывает в base значение static_cast<T>(addr)
```

<a id="sym-1614088"></a>

## boost::asio::detail::socket_ops::init_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 777 · function

```
void boost::asio::detail::socket_ops::init_buf(buf & b,void * data,size_t size)
```

AST · строки 777–786

```
779 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
780   Записывает в b.buf значение static_cast<char*>(data)
781   Записывает в b.len значение static_cast<u_long>(size)
782   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
783     Вызывает init_buf_iov_base(b.iov_base, data)
784     Записывает в b.iov_len значение size
```

<a id="sym-1614089"></a>

## boost::asio::detail::socket_ops::init_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 788 · function

```
void boost::asio::detail::socket_ops::init_buf(buf & b,const void * data,size_t size)
```

AST · строки 788–797

```
790 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
791   Записывает в b.buf значение static_cast<char*>(const_cast<void*>(data))
792   Записывает в b.len значение static_cast<u_long>(size)
793   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
794     Вызывает init_buf_iov_base(b.iov_base, const_cast<void*>(data))
795     Записывает в b.iov_len значение size
```

<a id="sym-1614090"></a>

## boost::asio::detail::socket_ops::init_msghdr_msg_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 799 · function

```
void boost::asio::detail::socket_ops::init_msghdr_msg_name(void * & name,void * addr)
```

AST · строки 799–802

```
801 Записывает в name значение static_cast<socket_addr_type*>(addr)
```

<a id="sym-1614091"></a>

## boost::asio::detail::socket_ops::init_msghdr_msg_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 804 · function

```
void boost::asio::detail::socket_ops::init_msghdr_msg_name(void * & name,const socket_addr_type * addr)
```

AST · строки 804–807

```
806 Записывает в name значение const_cast<socket_addr_type*>(addr)
```

<a id="sym-1614092"></a>

## boost::asio::detail::socket_ops::init_msghdr_msg_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 810 · function

```
void boost::asio::detail::socket_ops::init_msghdr_msg_name(T & name,void * addr)
```

AST · строки 810–813

```
812 Записывает в name значение static_cast<T>(addr)
```

<a id="sym-1614093"></a>

## boost::asio::detail::socket_ops::init_msghdr_msg_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 816 · function

```
void boost::asio::detail::socket_ops::init_msghdr_msg_name(T & name,const void * addr)
```

AST · строки 816–819

```
818 Записывает в name значение static_cast<T>(const_cast<void*>(addr))
```

<a id="sym-1614094"></a>

## boost::asio::detail::socket_ops::recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 821 · function

```
signed_size_type boost::asio::detail::socket_ops::recv(socket_type s,buf * bufs,size_t count,int flags,boost::system::error_code & ec)
```

AST · строки 821–850

```
824 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
826   Объявляет — DWORD recv_buf_count = static_cast<DWORD>(count);
827   Объявляет — DWORD bytes_transferred = 0;
828   Объявляет — DWORD recv_flags = flags;
829   Объявляет — int result = ::WSARecv(s, bufs, recv_buf_count, &bytes_transferred, &recv_flags, 0, 0);
831   Вызывает get_last_error(ec, true)
832   Если (ec.value() == ERROR_NETNAME_DELETED)
833     Записывает в ec значение boost::asio::error::connection_reset
834   Иначе
834     Если (ec.value() == ERROR_PORT_UNREACHABLE)
835       Записывает в ec значение boost::asio::error::connection_refused
836     Иначе
836       Если (ec.value() == WSAEMSGSIZE || ec.value() == ERROR_MORE_DATA)
837         Записывает в result значение 0
838   Если (result != 0)
839     Возвращает socket_error_retval
840   Вызывает boost::asio::error::clear(ec)
841   Возвращает bytes_transferred
842   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
843     Объявляет — msghdr msg = msghdr();
844     Записывает в msg.msg_iov значение bufs
845     Записывает в msg.msg_iovlen значение static_cast<int>(count)
846     Объявляет — signed_size_type result = ::recvmsg(s, &msg, flags);
847     Вызывает get_last_error(ec, result < 0)
848     Возвращает result
```

<a id="sym-1614095"></a>

## boost::asio::detail::socket_ops::recv1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 852 · function

```
signed_size_type boost::asio::detail::socket_ops::recv1(socket_type s,void * data,size_t size,int flags,boost::system::error_code & ec)
```

AST · строки 852–880

```
855 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
857   Объявляет — WSABUF buf;
858   Записывает в buf.buf значение const_cast<char*>(static_cast<const char*>(data))
859   Записывает в buf.len значение static_cast<ULONG>(size)
860   Объявляет — DWORD bytes_transferred = 0;
861   Объявляет — DWORD recv_flags = flags;
862   Объявляет — int result = ::WSARecv(s, &buf, 1, &bytes_transferred, &recv_flags, 0, 0);
864   Вызывает get_last_error(ec, true)
865   Если (ec.value() == ERROR_NETNAME_DELETED)
866     Записывает в ec значение boost::asio::error::connection_reset
867   Иначе
867     Если (ec.value() == ERROR_PORT_UNREACHABLE)
868       Записывает в ec значение boost::asio::error::connection_refused
869     Иначе
869       Если (ec.value() == WSAEMSGSIZE || ec.value() == ERROR_MORE_DATA)
870         Записывает в result значение 0
871   Если (result != 0)
872     Возвращает socket_error_retval
873   Вызывает boost::asio::error::clear(ec)
874   Возвращает bytes_transferred
875   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
876     Объявляет — signed_size_type result = ::recv(s, static_cast<char*>(data), size, flags);
877     Вызывает get_last_error(ec, result < 0)
878     Возвращает result
```

<a id="sym-1614096"></a>

## boost::asio::detail::socket_ops::sync_recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 882 · function

```
size_t boost::asio::detail::socket_ops::sync_recv(socket_type s,state_type state,buf * bufs,size_t count,int flags,bool all_empty,boost::system::error_code & ec)
```

AST · строки 882–925

```
885 Если (s == invalid_socket)
887   Записывает в ec значение boost::asio::error::bad_descriptor
888   Возвращает 0
892 Если (all_empty && (state & stream_oriented))
894   Вызывает boost::asio::error::clear(ec)
895   Возвращает 0
899 Цикл — for (;;)
902   Объявляет — signed_size_type bytes = socket_ops::recv(s, bufs, count, flags, ec);
905   Если ((state & stream_oriented) && bytes == 0)
907     Записывает в ec значение boost::asio::error::eof
908     Возвращает 0
912   Если (bytes >= 0)
913     Возвращает bytes
916   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
919     Возвращает 0
922   Если (socket_ops::poll_read(s, 0, -1, ec) < 0)
923     Возвращает 0
```

<a id="sym-1614097"></a>

## boost::asio::detail::socket_ops::sync_recv1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 927 · function

```
size_t boost::asio::detail::socket_ops::sync_recv1(socket_type s,state_type state,void * data,size_t size,int flags,boost::system::error_code & ec)
```

AST · строки 927–970

```
930 Если (s == invalid_socket)
932   Записывает в ec значение boost::asio::error::bad_descriptor
933   Возвращает 0
937 Если (size == 0 && (state & stream_oriented))
939   Вызывает boost::asio::error::clear(ec)
940   Возвращает 0
944 Цикл — for (;;)
947   Объявляет — signed_size_type bytes = socket_ops::recv1(s, data, size, flags, ec);
950   Если ((state & stream_oriented) && bytes == 0)
952     Записывает в ec значение boost::asio::error::eof
953     Возвращает 0
957   Если (bytes >= 0)
958     Возвращает bytes
961   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
964     Возвращает 0
967   Если (socket_ops::poll_read(s, 0, -1, ec) < 0)
968     Возвращает 0
```

<a id="sym-1614098"></a>

## boost::asio::detail::socket_ops::complete_iocp_recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 974 · function

```
void boost::asio::detail::socket_ops::complete_iocp_recv(state_type state,const weak_cancel_token_type & cancel_token,bool all_empty,boost::system::error_code & ec,size_t bytes_transferred)
```

AST · строки 974–1002

```
979 Если (ec.value() == ERROR_NETNAME_DELETED)
981   Если (cancel_token.expired())
982     Записывает в ec значение boost::asio::error::operation_aborted
983   Иначе
984     Записывает в ec значение boost::asio::error::connection_reset
986 Иначе
986   Если (ec.value() == ERROR_PORT_UNREACHABLE)
988     Записывает в ec значение boost::asio::error::connection_refused
990   Иначе
990     Если (ec.value() == WSAEMSGSIZE || ec.value() == ERROR_MORE_DATA)
992       Вызывает boost::asio::error::clear(ec)
996     Иначе
996       Если (!ec && bytes_transferred == 0 && (state & stream_oriented) != 0 && !all_empty)
1000         Записывает в ec значение boost::asio::error::eof
```

<a id="sym-1614099"></a>

## boost::asio::detail::socket_ops::non_blocking_recv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1006 · function

```
bool boost::asio::detail::socket_ops::non_blocking_recv(socket_type s,buf * bufs,size_t count,int flags,bool is_stream,boost::system::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1006–1042

```
1010 Цикл — for (;;)
1013   Объявляет — signed_size_type bytes = socket_ops::recv(s, bufs, count, flags, ec);
1016   Если (is_stream && bytes == 0)
1018     Записывает в ec значение boost::asio::error::eof
1019     Возвращает true
1023   Если (bytes >= 0)
1025     Записывает в bytes_transferred значение bytes
1026     Возвращает true
1030   Если (ec == boost::asio::error::interrupted)
1031     Переходит к следующей итерации — continue;
1034   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
1036     Возвращает false
1039   Записывает в bytes_transferred значение 0
1040   Возвращает true
```

<a id="sym-1614100"></a>

## boost::asio::detail::socket_ops::non_blocking_recv1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1044 · function

```
bool boost::asio::detail::socket_ops::non_blocking_recv1(socket_type s,void * data,size_t size,int flags,bool is_stream,boost::system::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1044–1080

```
1048 Цикл — for (;;)
1051   Объявляет — signed_size_type bytes = socket_ops::recv1(s, data, size, flags, ec);
1054   Если (is_stream && bytes == 0)
1056     Записывает в ec значение boost::asio::error::eof
1057     Возвращает true
1061   Если (bytes >= 0)
1063     Записывает в bytes_transferred значение bytes
1064     Возвращает true
1068   Если (ec == boost::asio::error::interrupted)
1069     Переходит к следующей итерации — continue;
1072   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
1074     Возвращает false
1077   Записывает в bytes_transferred значение 0
1078   Возвращает true
```

<a id="sym-1614101"></a>

## boost::asio::detail::socket_ops::recvfrom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1084 · function

```
signed_size_type boost::asio::detail::socket_ops::recvfrom(socket_type s,buf * bufs,size_t count,int flags,void * addr,std::size_t * addrlen,boost::system::error_code & ec)
```

AST · строки 1084–1118

```
1087 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
1089   Объявляет — DWORD recv_buf_count = static_cast<DWORD>(count);
1090   Объявляет — DWORD bytes_transferred = 0;
1091   Объявляет — DWORD recv_flags = flags;
1092   Объявляет — int tmp_addrlen = (int)*addrlen;
1093   Объявляет — int result = ::WSARecvFrom(s, bufs, recv_buf_count, &bytes_transferred, &recv_flags, static_cast<socket_addr_type*>(addr), &tmp_addrlen, 0, 0);
1095   Вызывает get_last_error(ec, true)
1096   Записывает в *addrlen значение (std::size_t)tmp_addrlen
1097   Если (ec.value() == ERROR_NETNAME_DELETED)
1098     Записывает в ec значение boost::asio::error::connection_reset
1099   Иначе
1099     Если (ec.value() == ERROR_PORT_UNREACHABLE)
1100       Записывает в ec значение boost::asio::error::connection_refused
1101     Иначе
1101       Если (ec.value() == WSAEMSGSIZE || ec.value() == ERROR_MORE_DATA)
1102         Записывает в result значение 0
1103   Если (result != 0)
1104     Возвращает socket_error_retval
1105   Вызывает boost::asio::error::clear(ec)
1106   Возвращает bytes_transferred
1107   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
1108     Объявляет — msghdr msg = msghdr();
1109     Вызывает init_msghdr_msg_name(msg.msg_name, addr)
1110     Записывает в msg.msg_namelen значение static_cast<int>(*addrlen)
1111     Записывает в msg.msg_iov значение bufs
1112     Записывает в msg.msg_iovlen значение static_cast<int>(count)
1113     Объявляет — signed_size_type result = ::recvmsg(s, &msg, flags);
1114     Вызывает get_last_error(ec, result < 0)
1115     Записывает в *addrlen значение msg.msg_namelen
1116     Возвращает result
```

<a id="sym-1614102"></a>

## boost::asio::detail::socket_ops::call_recvfrom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1121 · function

```
signed_size_type boost::asio::detail::socket_ops::call_recvfrom(SockLenType msghdr::*,socket_type s,void * data,size_t size,int flags,void * addr,std::size_t * addrlen)
```

AST · строки 1121–1130

```
1124 Объявляет — SockLenType tmp_addrlen = addrlen ? (SockLenType)*addrlen : 0;
1125 Объявляет — signed_size_type result = ::recvfrom(s, static_cast<char*>(data), size, flags, static_cast<socket_addr_type*>(addr), addrlen ? &tmp_addrlen : 0);
1127 Если (addrlen)
1128   Записывает в *addrlen значение (std::size_t)tmp_addrlen
1129 Возвращает result
```

<a id="sym-1614103"></a>

## boost::asio::detail::socket_ops::recvfrom1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1132 · function

```
signed_size_type boost::asio::detail::socket_ops::recvfrom1(socket_type s,void * data,size_t size,int flags,void * addr,std::size_t * addrlen,boost::system::error_code & ec)
```

AST · строки 1132–1163

```
1135 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
1137   Объявляет — WSABUF buf;
1138   Записывает в buf.buf значение static_cast<char*>(data)
1139   Записывает в buf.len значение static_cast<ULONG>(size)
1140   Объявляет — DWORD bytes_transferred = 0;
1141   Объявляет — DWORD recv_flags = flags;
1142   Объявляет — int tmp_addrlen = (int)*addrlen;
1143   Объявляет — int result = ::WSARecvFrom(s, &buf, 1, &bytes_transferred, &recv_flags, static_cast<socket_addr_type*>(addr), &tmp_addrlen, 0, 0);
1145   Вызывает get_last_error(ec, true)
1146   Записывает в *addrlen значение (std::size_t)tmp_addrlen
1147   Если (ec.value() == ERROR_NETNAME_DELETED)
1148     Записывает в ec значение boost::asio::error::connection_reset
1149   Иначе
1149     Если (ec.value() == ERROR_PORT_UNREACHABLE)
1150       Записывает в ec значение boost::asio::error::connection_refused
1151     Иначе
1151       Если (ec.value() == WSAEMSGSIZE || ec.value() == ERROR_MORE_DATA)
1152         Записывает в result значение 0
1153   Если (result != 0)
1154     Возвращает socket_error_retval
1155   Вызывает boost::asio::error::clear(ec)
1156   Возвращает bytes_transferred
1157   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
1158     Объявляет — signed_size_type result = call_recvfrom(&msghdr::msg_namelen, s, data, size, flags, addr, addrlen);
1160     Вызывает get_last_error(ec, result < 0)
1161     Возвращает result
```

<a id="sym-1614104"></a>

## boost::asio::detail::socket_ops::sync_recvfrom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1165 · function

```
size_t boost::asio::detail::socket_ops::sync_recvfrom(socket_type s,state_type state,buf * bufs,size_t count,int flags,void * addr,std::size_t * addrlen,boost::system::error_code & ec)
```

AST · строки 1165–1195

```
1168 Если (s == invalid_socket)
1170   Записывает в ec значение boost::asio::error::bad_descriptor
1171   Возвращает 0
1175 Цикл — for (;;)
1178   Объявляет — signed_size_type bytes = socket_ops::recvfrom( s, bufs, count, flags, addr, addrlen, ec);
1182   Если (bytes >= 0)
1183     Возвращает bytes
1186   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
1189     Возвращает 0
1192   Если (socket_ops::poll_read(s, 0, -1, ec) < 0)
1193     Возвращает 0
```

<a id="sym-1614105"></a>

## boost::asio::detail::socket_ops::sync_recvfrom1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1197 · function

```
size_t boost::asio::detail::socket_ops::sync_recvfrom1(socket_type s,state_type state,void * data,size_t size,int flags,void * addr,std::size_t * addrlen,boost::system::error_code & ec)
```

AST · строки 1197–1227

```
1200 Если (s == invalid_socket)
1202   Записывает в ec значение boost::asio::error::bad_descriptor
1203   Возвращает 0
1207 Цикл — for (;;)
1210   Объявляет — signed_size_type bytes = socket_ops::recvfrom1( s, data, size, flags, addr, addrlen, ec);
1214   Если (bytes >= 0)
1215     Возвращает bytes
1218   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
1221     Возвращает 0
1224   Если (socket_ops::poll_read(s, 0, -1, ec) < 0)
1225     Возвращает 0
```

<a id="sym-1614106"></a>

## boost::asio::detail::socket_ops::complete_iocp_recvfrom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1231 · function

```
void boost::asio::detail::socket_ops::complete_iocp_recvfrom(const weak_cancel_token_type & cancel_token,boost::system::error_code & ec)
```

AST · строки 1231–1251

```
1236 Если (ec.value() == ERROR_NETNAME_DELETED)
1238   Если (cancel_token.expired())
1239     Записывает в ec значение boost::asio::error::operation_aborted
1240   Иначе
1241     Записывает в ec значение boost::asio::error::connection_reset
1243 Иначе
1243   Если (ec.value() == ERROR_PORT_UNREACHABLE)
1245     Записывает в ec значение boost::asio::error::connection_refused
1247   Иначе
1247     Если (ec.value() == WSAEMSGSIZE || ec.value() == ERROR_MORE_DATA)
1249       Вызывает boost::asio::error::clear(ec)
```

<a id="sym-1614107"></a>

## boost::asio::detail::socket_ops::non_blocking_recvfrom

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1255 · function

```
bool boost::asio::detail::socket_ops::non_blocking_recvfrom(socket_type s,buf * bufs,size_t count,int flags,void * addr,std::size_t * addrlen,boost::system::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1255–1285

```
1259 Цикл — for (;;)
1262   Объявляет — signed_size_type bytes = socket_ops::recvfrom( s, bufs, count, flags, addr, addrlen, ec);
1266   Если (bytes >= 0)
1268     Записывает в bytes_transferred значение bytes
1269     Возвращает true
1273   Если (ec == boost::asio::error::interrupted)
1274     Переходит к следующей итерации — continue;
1277   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
1279     Возвращает false
1282   Записывает в bytes_transferred значение 0
1283   Возвращает true
```

<a id="sym-1614108"></a>

## boost::asio::detail::socket_ops::non_blocking_recvfrom1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1287 · function

```
bool boost::asio::detail::socket_ops::non_blocking_recvfrom1(socket_type s,void * data,size_t size,int flags,void * addr,std::size_t * addrlen,boost::system::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1287–1317

```
1291 Цикл — for (;;)
1294   Объявляет — signed_size_type bytes = socket_ops::recvfrom1( s, data, size, flags, addr, addrlen, ec);
1298   Если (bytes >= 0)
1300     Записывает в bytes_transferred значение bytes
1301     Возвращает true
1305   Если (ec == boost::asio::error::interrupted)
1306     Переходит к следующей итерации — continue;
1309   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
1311     Возвращает false
1314   Записывает в bytes_transferred значение 0
1315   Возвращает true
```

<a id="sym-1614109"></a>

## boost::asio::detail::socket_ops::recvmsg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1321 · function

```
signed_size_type boost::asio::detail::socket_ops::recvmsg(socket_type s,buf * bufs,size_t count,int in_flags,int & out_flags,boost::system::error_code & ec)
```

AST · строки 1321–1339

```
1324 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
1325   Записывает в out_flags значение 0
1326   Возвращает socket_ops::recv(s, bufs, count, in_flags, ec)
1327   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
1328     Объявляет — msghdr msg = msghdr();
1329     Записывает в msg.msg_iov значение bufs
1330     Записывает в msg.msg_iovlen значение static_cast<int>(count)
1331     Объявляет — signed_size_type result = ::recvmsg(s, &msg, in_flags);
1332     Вызывает get_last_error(ec, result < 0)
1333     Если (result >= 0)
1334       Записывает в out_flags значение msg.msg_flags
1335     Иначе
1336       Записывает в out_flags значение 0
1337     Возвращает result
```

<a id="sym-1614110"></a>

## boost::asio::detail::socket_ops::sync_recvmsg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1341 · function

```
size_t boost::asio::detail::socket_ops::sync_recvmsg(socket_type s,state_type state,buf * bufs,size_t count,int in_flags,int & out_flags,boost::system::error_code & ec)
```

AST · строки 1341–1372

```
1345 Если (s == invalid_socket)
1347   Записывает в ec значение boost::asio::error::bad_descriptor
1348   Возвращает 0
1352 Цикл — for (;;)
1355   Объявляет — signed_size_type bytes = socket_ops::recvmsg( s, bufs, count, in_flags, out_flags, ec);
1359   Если (bytes >= 0)
1360     Возвращает bytes
1363   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
1366     Возвращает 0
1369   Если (socket_ops::poll_read(s, 0, -1, ec) < 0)
1370     Возвращает 0
```

<a id="sym-1614111"></a>

## boost::asio::detail::socket_ops::complete_iocp_recvmsg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1376 · function

```
void boost::asio::detail::socket_ops::complete_iocp_recvmsg(const weak_cancel_token_type & cancel_token,boost::system::error_code & ec)
```

AST · строки 1376–1396

```
1381 Если (ec.value() == ERROR_NETNAME_DELETED)
1383   Если (cancel_token.expired())
1384     Записывает в ec значение boost::asio::error::operation_aborted
1385   Иначе
1386     Записывает в ec значение boost::asio::error::connection_reset
1388 Иначе
1388   Если (ec.value() == ERROR_PORT_UNREACHABLE)
1390     Записывает в ec значение boost::asio::error::connection_refused
1392   Иначе
1392     Если (ec.value() == WSAEMSGSIZE || ec.value() == ERROR_MORE_DATA)
1394       Вызывает boost::asio::error::clear(ec)
```

<a id="sym-1614112"></a>

## boost::asio::detail::socket_ops::non_blocking_recvmsg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1400 · function

```
bool boost::asio::detail::socket_ops::non_blocking_recvmsg(socket_type s,buf * bufs,size_t count,int in_flags,int & out_flags,boost::system::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1400–1430

```
1404 Цикл — for (;;)
1407   Объявляет — signed_size_type bytes = socket_ops::recvmsg( s, bufs, count, in_flags, out_flags, ec);
1411   Если (bytes >= 0)
1413     Записывает в bytes_transferred значение bytes
1414     Возвращает true
1418   Если (ec == boost::asio::error::interrupted)
1419     Переходит к следующей итерации — continue;
1422   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
1424     Возвращает false
1427   Записывает в bytes_transferred значение 0
1428   Возвращает true
```

<a id="sym-1614113"></a>

## boost::asio::detail::socket_ops::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1434 · function

```
signed_size_type boost::asio::detail::socket_ops::send(socket_type s,const buf * bufs,size_t count,int flags,boost::system::error_code & ec)
```

AST · строки 1434–1464

```
1437 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
1439   Объявляет — DWORD send_buf_count = static_cast<DWORD>(count);
1440   Объявляет — DWORD bytes_transferred = 0;
1441   Объявляет — DWORD send_flags = flags;
1442   Объявляет — int result = ::WSASend(s, const_cast<buf*>(bufs), send_buf_count, &bytes_transferred, send_flags, 0, 0);
1444   Вызывает get_last_error(ec, true)
1445   Если (ec.value() == ERROR_NETNAME_DELETED)
1446     Записывает в ec значение boost::asio::error::connection_reset
1447   Иначе
1447     Если (ec.value() == ERROR_PORT_UNREACHABLE)
1448       Записывает в ec значение boost::asio::error::connection_refused
1449   Если (result != 0)
1450     Возвращает socket_error_retval
1451   Вызывает boost::asio::error::clear(ec)
1452   Возвращает bytes_transferred
1453   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
1454     Объявляет — msghdr msg = msghdr();
1455     Записывает в msg.msg_iov значение const_cast<buf*>(bufs)
1456     Записывает в msg.msg_iovlen значение static_cast<int>(count)
1457     Ветка препроцессора — #if defined(BOOST_ASIO_HAS_MSG_NOSIGNAL)
1458       Обновляет flags операцией |= с MSG_NOSIGNAL
1460     Объявляет — signed_size_type result = ::sendmsg(s, &msg, flags);
1461     Вызывает get_last_error(ec, result < 0)
1462     Возвращает result
```

<a id="sym-1614114"></a>

## boost::asio::detail::socket_ops::send1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1466 · function

```
signed_size_type boost::asio::detail::socket_ops::send1(socket_type s,const void * data,size_t size,int flags,boost::system::error_code & ec)
```

AST · строки 1466–1496

```
1469 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
1471   Объявляет — WSABUF buf;
1472   Записывает в buf.buf значение const_cast<char*>(static_cast<const char*>(data))
1473   Записывает в buf.len значение static_cast<ULONG>(size)
1474   Объявляет — DWORD bytes_transferred = 0;
1475   Объявляет — DWORD send_flags = flags;
1476   Объявляет — int result = ::WSASend(s, &buf, 1, &bytes_transferred, send_flags, 0, 0);
1478   Вызывает get_last_error(ec, true)
1479   Если (ec.value() == ERROR_NETNAME_DELETED)
1480     Записывает в ec значение boost::asio::error::connection_reset
1481   Иначе
1481     Если (ec.value() == ERROR_PORT_UNREACHABLE)
1482       Записывает в ec значение boost::asio::error::connection_refused
1483   Если (result != 0)
1484     Возвращает socket_error_retval
1485   Вызывает boost::asio::error::clear(ec)
1486   Возвращает bytes_transferred
1487   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
1488     Ветка препроцессора — #if defined(BOOST_ASIO_HAS_MSG_NOSIGNAL)
1489       Обновляет flags операцией |= с MSG_NOSIGNAL
1491     Объявляет — signed_size_type result = ::send(s, static_cast<const char*>(data), size, flags);
1493     Вызывает get_last_error(ec, result < 0)
1494     Возвращает result
```

<a id="sym-1614115"></a>

## boost::asio::detail::socket_ops::sync_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1498 · function

```
size_t boost::asio::detail::socket_ops::sync_send(socket_type s,state_type state,const buf * bufs,size_t count,int flags,bool all_empty,boost::system::error_code & ec)
```

AST · строки 1498–1534

```
1501 Если (s == invalid_socket)
1503   Записывает в ec значение boost::asio::error::bad_descriptor
1504   Возвращает 0
1508 Если (all_empty && (state & stream_oriented))
1510   Вызывает boost::asio::error::clear(ec)
1511   Возвращает 0
1515 Цикл — for (;;)
1518   Объявляет — signed_size_type bytes = socket_ops::send(s, bufs, count, flags, ec);
1521   Если (bytes >= 0)
1522     Возвращает bytes
1525   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
1528     Возвращает 0
1531   Если (socket_ops::poll_write(s, 0, -1, ec) < 0)
1532     Возвращает 0
```

<a id="sym-1614116"></a>

## boost::asio::detail::socket_ops::sync_send1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1536 · function

```
size_t boost::asio::detail::socket_ops::sync_send1(socket_type s,state_type state,const void * data,size_t size,int flags,boost::system::error_code & ec)
```

AST · строки 1536–1572

```
1539 Если (s == invalid_socket)
1541   Записывает в ec значение boost::asio::error::bad_descriptor
1542   Возвращает 0
1546 Если (size == 0 && (state & stream_oriented))
1548   Вызывает boost::asio::error::clear(ec)
1549   Возвращает 0
1553 Цикл — for (;;)
1556   Объявляет — signed_size_type bytes = socket_ops::send1(s, data, size, flags, ec);
1559   Если (bytes >= 0)
1560     Возвращает bytes
1563   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
1566     Возвращает 0
1569   Если (socket_ops::poll_write(s, 0, -1, ec) < 0)
1570     Возвращает 0
```

<a id="sym-1614117"></a>

## boost::asio::detail::socket_ops::complete_iocp_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1576 · function

```
void boost::asio::detail::socket_ops::complete_iocp_send(const weak_cancel_token_type & cancel_token,boost::system::error_code & ec)
```

AST · строки 1576–1592

```
1581 Если (ec.value() == ERROR_NETNAME_DELETED)
1583   Если (cancel_token.expired())
1584     Записывает в ec значение boost::asio::error::operation_aborted
1585   Иначе
1586     Записывает в ec значение boost::asio::error::connection_reset
1588 Иначе
1588   Если (ec.value() == ERROR_PORT_UNREACHABLE)
1590     Записывает в ec значение boost::asio::error::connection_refused
```

<a id="sym-1614118"></a>

## boost::asio::detail::socket_ops::non_blocking_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1596 · function

```
bool boost::asio::detail::socket_ops::non_blocking_send(socket_type s,const buf * bufs,size_t count,int flags,boost::system::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1596–1625

```
1600 Цикл — for (;;)
1603   Объявляет — signed_size_type bytes = socket_ops::send(s, bufs, count, flags, ec);
1606   Если (bytes >= 0)
1608     Записывает в bytes_transferred значение bytes
1609     Возвращает true
1613   Если (ec == boost::asio::error::interrupted)
1614     Переходит к следующей итерации — continue;
1617   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
1619     Возвращает false
1622   Записывает в bytes_transferred значение 0
1623   Возвращает true
```

<a id="sym-1614119"></a>

## boost::asio::detail::socket_ops::non_blocking_send1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1627 · function

```
bool boost::asio::detail::socket_ops::non_blocking_send1(socket_type s,const void * data,size_t size,int flags,boost::system::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1627–1656

```
1631 Цикл — for (;;)
1634   Объявляет — signed_size_type bytes = socket_ops::send1(s, data, size, flags, ec);
1637   Если (bytes >= 0)
1639     Записывает в bytes_transferred значение bytes
1640     Возвращает true
1644   Если (ec == boost::asio::error::interrupted)
1645     Переходит к следующей итерации — continue;
1648   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
1650     Возвращает false
1653   Записывает в bytes_transferred значение 0
1654   Возвращает true
```

<a id="sym-1614120"></a>

## boost::asio::detail::socket_ops::sendto

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1660 · function

```
signed_size_type boost::asio::detail::socket_ops::sendto(socket_type s,const buf * bufs,size_t count,int flags,const void * addr,std::size_t addrlen,boost::system::error_code & ec)
```

AST · строки 1660–1694

```
1664 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
1666   Объявляет — DWORD send_buf_count = static_cast<DWORD>(count);
1667   Объявляет — DWORD bytes_transferred = 0;
1668   Объявляет — int result = ::WSASendTo(s, const_cast<buf*>(bufs), send_buf_count, &bytes_transferred, flags, static_cast<const socket_addr_type*>(addr), static_cast<int>(addrlen), 0, 0);
1672   Вызывает get_last_error(ec, true)
1673   Если (ec.value() == ERROR_NETNAME_DELETED)
1674     Записывает в ec значение boost::asio::error::connection_reset
1675   Иначе
1675     Если (ec.value() == ERROR_PORT_UNREACHABLE)
1676       Записывает в ec значение boost::asio::error::connection_refused
1677   Если (result != 0)
1678     Возвращает socket_error_retval
1679   Вызывает boost::asio::error::clear(ec)
1680   Возвращает bytes_transferred
1681   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
1682     Объявляет — msghdr msg = msghdr();
1683     Вызывает init_msghdr_msg_name(msg.msg_name, addr)
1684     Записывает в msg.msg_namelen значение static_cast<int>(addrlen)
1685     Записывает в msg.msg_iov значение const_cast<buf*>(bufs)
1686     Записывает в msg.msg_iovlen значение static_cast<int>(count)
1687     Ветка препроцессора — #if defined(BOOST_ASIO_HAS_MSG_NOSIGNAL)
1688       Обновляет flags операцией |= с MSG_NOSIGNAL
1690     Объявляет — signed_size_type result = ::sendmsg(s, &msg, flags);
1691     Вызывает get_last_error(ec, result < 0)
1692     Возвращает result
```

<a id="sym-1614121"></a>

## boost::asio::detail::socket_ops::call_sendto

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1697 · function

```
signed_size_type boost::asio::detail::socket_ops::call_sendto(SockLenType msghdr::*,socket_type s,const void * data,size_t size,int flags,const void * addr,std::size_t addrlen)
```

AST · строки 1697–1703

```
1701 Возвращает ::sendto(s, static_cast<char*>(const_cast<void*>(data)), size, flags, static_cast<const socket_addr_type*>(addr), (SockLenType)addrlen)
```

<a id="sym-1614122"></a>

## boost::asio::detail::socket_ops::sendto1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1705 · function

```
signed_size_type boost::asio::detail::socket_ops::sendto1(socket_type s,const void * data,size_t size,int flags,const void * addr,std::size_t addrlen,boost::system::error_code & ec)
```

AST · строки 1705–1736

```
1709 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
1711   Объявляет — WSABUF buf;
1712   Записывает в buf.buf значение const_cast<char*>(static_cast<const char*>(data))
1713   Записывает в buf.len значение static_cast<ULONG>(size)
1714   Объявляет — DWORD bytes_transferred = 0;
1715   Объявляет — int result = ::WSASendTo(s, &buf, 1, &bytes_transferred, flags, static_cast<const socket_addr_type*>(addr), static_cast<int>(addrlen), 0, 0);
1718   Вызывает get_last_error(ec, true)
1719   Если (ec.value() == ERROR_NETNAME_DELETED)
1720     Записывает в ec значение boost::asio::error::connection_reset
1721   Иначе
1721     Если (ec.value() == ERROR_PORT_UNREACHABLE)
1722       Записывает в ec значение boost::asio::error::connection_refused
1723   Если (result != 0)
1724     Возвращает socket_error_retval
1725   Вызывает boost::asio::error::clear(ec)
1726   Возвращает bytes_transferred
1727   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
1728     Ветка препроцессора — #if defined(BOOST_ASIO_HAS_MSG_NOSIGNAL)
1729       Обновляет flags операцией |= с MSG_NOSIGNAL
1731     Объявляет — signed_size_type result = call_sendto(&msghdr::msg_namelen, s, data, size, flags, addr, addrlen);
1733     Вызывает get_last_error(ec, result < 0)
1734     Возвращает result
```

<a id="sym-1614123"></a>

## boost::asio::detail::socket_ops::sync_sendto

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1738 · function

```
size_t boost::asio::detail::socket_ops::sync_sendto(socket_type s,state_type state,const buf * bufs,size_t count,int flags,const void * addr,std::size_t addrlen,boost::system::error_code & ec)
```

AST · строки 1738–1769

```
1742 Если (s == invalid_socket)
1744   Записывает в ec значение boost::asio::error::bad_descriptor
1745   Возвращает 0
1749 Цикл — for (;;)
1752   Объявляет — signed_size_type bytes = socket_ops::sendto( s, bufs, count, flags, addr, addrlen, ec);
1756   Если (bytes >= 0)
1757     Возвращает bytes
1760   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
1763     Возвращает 0
1766   Если (socket_ops::poll_write(s, 0, -1, ec) < 0)
1767     Возвращает 0
```

<a id="sym-1614124"></a>

## boost::asio::detail::socket_ops::sync_sendto1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1771 · function

```
size_t boost::asio::detail::socket_ops::sync_sendto1(socket_type s,state_type state,const void * data,size_t size,int flags,const void * addr,std::size_t addrlen,boost::system::error_code & ec)
```

AST · строки 1771–1802

```
1775 Если (s == invalid_socket)
1777   Записывает в ec значение boost::asio::error::bad_descriptor
1778   Возвращает 0
1782 Цикл — for (;;)
1785   Объявляет — signed_size_type bytes = socket_ops::sendto1( s, data, size, flags, addr, addrlen, ec);
1789   Если (bytes >= 0)
1790     Возвращает bytes
1793   Если ((state & user_set_non_blocking) || (ec != boost::asio::error::would_block && ec != boost::asio::error::try_again))
1796     Возвращает 0
1799   Если (socket_ops::poll_write(s, 0, -1, ec) < 0)
1800     Возвращает 0
```

<a id="sym-1614125"></a>

## boost::asio::detail::socket_ops::non_blocking_sendto

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1806 · function

```
bool boost::asio::detail::socket_ops::non_blocking_sendto(socket_type s,const buf * bufs,size_t count,int flags,const void * addr,std::size_t addrlen,boost::system::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1806–1837

```
1811 Цикл — for (;;)
1814   Объявляет — signed_size_type bytes = socket_ops::sendto( s, bufs, count, flags, addr, addrlen, ec);
1818   Если (bytes >= 0)
1820     Записывает в bytes_transferred значение bytes
1821     Возвращает true
1825   Если (ec == boost::asio::error::interrupted)
1826     Переходит к следующей итерации — continue;
1829   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
1831     Возвращает false
1834   Записывает в bytes_transferred значение 0
1835   Возвращает true
```

<a id="sym-1614126"></a>

## boost::asio::detail::socket_ops::non_blocking_sendto1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1839 · function

```
bool boost::asio::detail::socket_ops::non_blocking_sendto1(socket_type s,const void * data,size_t size,int flags,const void * addr,std::size_t addrlen,boost::system::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1839–1870

```
1844 Цикл — for (;;)
1847   Объявляет — signed_size_type bytes = socket_ops::sendto1( s, data, size, flags, addr, addrlen, ec);
1851   Если (bytes >= 0)
1853     Записывает в bytes_transferred значение bytes
1854     Возвращает true
1858   Если (ec == boost::asio::error::interrupted)
1859     Переходит к следующей итерации — continue;
1862   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
1864     Возвращает false
1867   Записывает в bytes_transferred значение 0
1868   Возвращает true
```

<a id="sym-1614127"></a>

## boost::asio::detail::socket_ops::socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1874 · function

```
socket_type boost::asio::detail::socket_ops::socket(int af,int type,int protocol,boost::system::error_code & ec)
```

AST · строки 1874–1916

```
1877 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
1878   Объявляет — socket_type s = ::WSASocketW(af, type, protocol, 0, 0, WSA_FLAG_OVERLAPPED);
1879   Вызывает get_last_error(ec, s == invalid_socket)
1880   Если (s == invalid_socket)
1881     Возвращает s
1883   Если (af == BOOST_ASIO_OS_DEF(AF_INET6))
1888     Объявляет — DWORD optval = 0;
1889     Вызывает ::setsockopt(s, IPPROTO_IPV6, IPV6_V6ONLY, reinterpret_cast<const char*>(&optval), sizeof(optval))
1893   Возвращает s
1894   Ветка препроцессора — #elif defined(__MACH__) && defined(__APPLE__) || defined(__FreeBSD__)
1895     Объявляет — socket_type s = ::socket(af, type, protocol);
1896     Вызывает get_last_error(ec, s == invalid_socket)
1897     Если (s == invalid_socket)
1898       Возвращает s
1900     Объявляет — int optval = 1;
1901     Объявляет — int result = ::setsockopt(s, SOL_SOCKET, SO_NOSIGPIPE, &optval, sizeof(optval));
1903     Вызывает get_last_error(ec, result != 0)
1904     Если (result != 0)
1906       Вызывает ::close(s)
1907       Возвращает invalid_socket
1910     Возвращает s
1911     Ветка препроцессора — #else
1912       Объявляет — int s = ::socket(af, type, protocol);
1913       Вызывает get_last_error(ec, s < 0)
1914       Возвращает s
```

<a id="sym-1614128"></a>

## boost::asio::detail::socket_ops::call_setsockopt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1919 · function

```
int boost::asio::detail::socket_ops::call_setsockopt(SockLenType msghdr::*,socket_type s,int level,int optname,const void * optval,std::size_t optlen)
```

AST · строки 1919–1925

```
1923 Возвращает ::setsockopt(s, level, optname, (const char*)optval, (SockLenType)optlen)
```

<a id="sym-1614129"></a>

## boost::asio::detail::socket_ops::setsockopt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 1927 · function

```
int boost::asio::detail::socket_ops::setsockopt(socket_type s,state_type & state,int level,int optname,const void * optval,std::size_t optlen,boost::system::error_code & ec)
```

AST с фрагментами · строки 1927–2002

```
1930 Если (s == invalid_socket)
1932   Записывает в ec значение boost::asio::error::bad_descriptor
1933   Возвращает socket_error_retval
1936 Если (level == custom_socket_option_level && optname == always_fail_option)
1938   Записывает в ec значение boost::asio::error::invalid_argument
1939   Возвращает socket_error_retval
1942 Если (level == custom_socket_option_level && optname == enable_connection_aborted_option)
1945   Если (optlen != sizeof(int))
1947     Записывает в ec значение boost::asio::error::invalid_argument
1948     Возвращает socket_error_retval
1951   Если (*static_cast<const int*>(optval))
1952     Обновляет state операцией |= с enable_connection_aborted
1953   Иначе
1954     Обновляет state операцией &= с ~enable_connection_aborted
1955   Вызывает boost::asio::error::clear(ec)
1956   Возвращает 0
1959 Если (level == SOL_SOCKET && optname == SO_LINGER)
1960   Обновляет state операцией |= с user_set_linger
1962 Ветка препроцессора — #if defined(__BORLANDC__)
1966   Если (HMODULE winsock_module = ::GetModuleHandleA("ws2_32"))
1968     Операция — typedef int (WSAAPI *sso_t)(SOCKET, int, int, const char*, int);
1969     Если (sso_t sso = (sso_t)::GetProcAddress(winsock_module, "setsockopt"))
1971       Объявляет — int result = sso(s, level, optname, reinterpret_cast<const char*>(optval), static_cast<int>(optlen));
1974       Вызывает get_last_error(ec, result != 0)
1975       Возвращает result
1978   Записывает в ec значение boost::asio::error::fault
1979   Возвращает socket_error_retval
1980   Ветка препроцессора — #else // defined(__BORLANDC__)
1981     Объявляет — int result = call_setsockopt(&msghdr::msg_namelen, s, level, optname, optval, optlen);
1983     Вызывает get_last_error(ec, result != 0)
1984     Если (result == 0)
1986       Ветка препроцессора — #if defined(__MACH__) && defined(__APPLE__) \
1991         Если ((state & datagram_oriented) && level == SOL_SOCKET && optname == SO_REUSEADDR)
1994           Вызывает call_setsockopt(&msghdr::msg_namelen, s, SOL_SOCKET, SO_REUSEPORT, optval, optlen)
2000     Возвращает result
```

<a id="sym-1614130"></a>

## boost::asio::detail::socket_ops::call_getsockopt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2005 · function

```
int boost::asio::detail::socket_ops::call_getsockopt(SockLenType msghdr::*,socket_type s,int level,int optname,void * optval,std::size_t * optlen)
```

AST · строки 2005–2013

```
2009 Объявляет — SockLenType tmp_optlen = (SockLenType)*optlen;
2010 Объявляет — int result = ::getsockopt(s, level, optname, (char*)optval, &tmp_optlen);
2011 Записывает в *optlen значение (std::size_t)tmp_optlen
2012 Возвращает result
```

<a id="sym-1614131"></a>

## boost::asio::detail::socket_ops::getsockopt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2015 · function

```
int boost::asio::detail::socket_ops::getsockopt(socket_type s,state_type state,int level,int optname,void * optval,size_t * optlen,boost::system::error_code & ec)
```

AST с фрагментами · строки 2015–2108

```
2018 Если (s == invalid_socket)
2020   Записывает в ec значение boost::asio::error::bad_descriptor
2021   Возвращает socket_error_retval
2024 Если (level == custom_socket_option_level && optname == always_fail_option)
2026   Записывает в ec значение boost::asio::error::invalid_argument
2027   Возвращает socket_error_retval
2030 Если (level == custom_socket_option_level && optname == enable_connection_aborted_option)
2033   Если (*optlen != sizeof(int))
2035     Записывает в ec значение boost::asio::error::invalid_argument
2036     Возвращает socket_error_retval
2039   Записывает в *static_cast<int*>(optval) значение (state & enable_connection_aborted) ? 1 : 0
2040   Вызывает boost::asio::error::clear(ec)
2041   Возвращает 0
2044 Ветка препроцессора — #if defined(__BORLANDC__)
2048   Если (HMODULE winsock_module = ::GetModuleHandleA("ws2_32"))
2050     Операция — typedef int (WSAAPI *gso_t)(SOCKET, int, int, char*, int*);
2051     Если (gso_t gso = (gso_t)::GetProcAddress(winsock_module, "getsockopt"))
2053       Объявляет — int tmp_optlen = static_cast<int>(*optlen);
2054       Объявляет — int result = gso(s, level, optname, reinterpret_cast<char*>(optval), &tmp_optlen);
2056       Вызывает get_last_error(ec, result != 0)
2057       Записывает в *optlen значение static_cast<size_t>(tmp_optlen)
2058       Если (result != 0 && level == IPPROTO_IPV6 && optname == IPV6_V6ONLY && ec.value() == WSAENOPROTOOPT && *optlen == sizeof(DWORD))
2066         Записывает в *static_cast<DWORD*>(optval) значение 1
2067         Вызывает boost::asio::error::clear(ec)
2069       Возвращает result
2072   Записывает в ec значение boost::asio::error::fault
2073   Возвращает socket_error_retval
2074   Ветка препроцессора — #elif defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
2075     Объявляет — int result = call_getsockopt(&msghdr::msg_namelen, s, level, optname, optval, optlen);
2077     Вызывает get_last_error(ec, result != 0)
2078     Если (result != 0 && level == IPPROTO_IPV6 && optname == IPV6_V6ONLY && ec.value() == WSAENOPROTOOPT && *optlen == sizeof(DWORD))
2086       Записывает в *static_cast<DWORD*>(optval) значение 1
2087       Вызывает boost::asio::error::clear(ec)
2089     Возвращает result
2090     Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
2091       Объявляет — int result = call_getsockopt(&msghdr::msg_namelen, s, level, optname, optval, optlen);
2093       Вызывает get_last_error(ec, result != 0)
2094       Ветка препроцессора — #if defined(__linux__)
2095         Если (result == 0 && level == SOL_SOCKET && *optlen == sizeof(int) && (optname == SO_SNDBUF || optname == SO_RCVBUF))
2103           Обновляет *static_cast<int*>(optval) операцией /= с 2
2106       Возвращает result
```

<a id="sym-1614132"></a>

## boost::asio::detail::socket_ops::call_getpeername

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2111 · function

```
int boost::asio::detail::socket_ops::call_getpeername(SockLenType msghdr::*,socket_type s,void * addr,std::size_t * addrlen)
```

AST · строки 2111–2119

```
2114 Объявляет — SockLenType tmp_addrlen = (SockLenType)*addrlen;
2115 Объявляет — int result = ::getpeername(s, static_cast<socket_addr_type*>(addr), &tmp_addrlen);
2117 Записывает в *addrlen значение (std::size_t)tmp_addrlen
2118 Возвращает result
```

<a id="sym-1614133"></a>

## boost::asio::detail::socket_ops::getpeername

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2121 · function

```
int boost::asio::detail::socket_ops::getpeername(socket_type s,void * addr,std::size_t * addrlen,bool cached,boost::system::error_code & ec)
```

AST · строки 2121–2161

```
2124 Если (s == invalid_socket)
2126   Записывает в ec значение boost::asio::error::bad_descriptor
2127   Возвращает socket_error_retval
2130 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) && !defined(BOOST_ASIO_WINDOWS_APP) \
2132   Если (cached)
2135     Объявляет — DWORD connect_time = 0;
2136     Объявляет — size_t connect_time_len = sizeof(connect_time);
2137     Если (socket_ops::getsockopt(s, 0, SOL_SOCKET, SO_CONNECT_TIME, &connect_time, &connect_time_len, ec) == socket_error_retval)
2140       Возвращает socket_error_retval
2142     Если (connect_time == 0xFFFFFFFF)
2144       Записывает в ec значение boost::asio::error::not_connected
2145       Возвращает socket_error_retval
2149     Вызывает boost::asio::error::clear(ec)
2150     Возвращает 0
2152   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) && !defined(BOOST_ASIO_WINDOWS_APP)
2154     Операция — (void)cached
2158 Объявляет — int result = call_getpeername(&msghdr::msg_namelen, s, addr, addrlen);
2159 Вызывает get_last_error(ec, result != 0)
2160 Возвращает result
```

<a id="sym-1614134"></a>

## boost::asio::detail::socket_ops::call_getsockname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2164 · function

```
int boost::asio::detail::socket_ops::call_getsockname(SockLenType msghdr::*,socket_type s,void * addr,std::size_t * addrlen)
```

AST · строки 2164–2172

```
2167 Объявляет — SockLenType tmp_addrlen = (SockLenType)*addrlen;
2168 Объявляет — int result = ::getsockname(s, static_cast<socket_addr_type*>(addr), &tmp_addrlen);
2170 Записывает в *addrlen значение (std::size_t)tmp_addrlen
2171 Возвращает result
```

<a id="sym-1614135"></a>

## boost::asio::detail::socket_ops::getsockname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2174 · function

```
int boost::asio::detail::socket_ops::getsockname(socket_type s,void * addr,std::size_t * addrlen,boost::system::error_code & ec)
```

AST · строки 2174–2186

```
2177 Если (s == invalid_socket)
2179   Записывает в ec значение boost::asio::error::bad_descriptor
2180   Возвращает socket_error_retval
2183 Объявляет — int result = call_getsockname(&msghdr::msg_namelen, s, addr, addrlen);
2184 Вызывает get_last_error(ec, result != 0)
2185 Возвращает result
```

<a id="sym-1614136"></a>

## boost::asio::detail::socket_ops::ioctl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2188 · function

```
int boost::asio::detail::socket_ops::ioctl(socket_type s,state_type & state,int cmd,ioctl_arg_type * arg,boost::system::error_code & ec)
```

AST · строки 2188–2230

```
2191 Если (s == invalid_socket)
2193   Записывает в ec значение boost::asio::error::bad_descriptor
2194   Возвращает socket_error_retval
2197 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
2198   Объявляет — int result = ::ioctlsocket(s, cmd, arg);
2199   Ветка препроцессора — #elif defined(__MACH__) && defined(__APPLE__) \
2201     Объявляет — int result = ::ioctl(s, static_cast<unsigned int>(cmd), arg);
2202     Ветка препроцессора — #else
2203       Объявляет — int result = ::ioctl(s, cmd, arg);
2205 Вызывает get_last_error(ec, result < 0)
2206 Если (result >= 0)
2213   Если (cmd == static_cast<int>(FIONBIO))
2215     Если (*arg)
2217       Обновляет state операцией |= с user_set_non_blocking
2219     Иначе
2224       Обновляет state операцией &= с ~(user_set_non_blocking | internal_non_blocking)
2229 Возвращает result
```

<a id="sym-1614137"></a>

## boost::asio::detail::socket_ops::select

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2232 · function

```
int boost::asio::detail::socket_ops::select(int nfds,fd_set * readfds,fd_set * writefds,fd_set * exceptfds,timeval * timeout,boost::system::error_code & ec)
```

AST · строки 2232–2271

```
2235 Ветка препроцессора — #if defined(__EMSCRIPTEN__)
2236   Записывает в exceptfds значение 0
2238 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
2239   Если (!readfds && !writefds && !exceptfds && timeout)
2241     Объявляет — DWORD milliseconds = timeout->tv_sec * 1000 + timeout->tv_usec / 1000;
2242     Если (milliseconds == 0)
2243       Записывает в milliseconds значение 1
2244     Вызывает ::Sleep(milliseconds)
2245     Вызывает boost::asio::error::clear(ec)
2246     Возвращает 0
2255   Если (timeout && timeout->tv_sec == 0 && timeout->tv_usec > 0 && timeout->tv_usec < 1000)
2257     Записывает в timeout->tv_usec значение 1000
2260 Ветка препроцессора — #if defined(__hpux) && defined(__SELECT)
2261   Объявляет — timespec ts;
2262   Записывает в ts.tv_sec значение timeout ? timeout->tv_sec : 0
2263   Записывает в ts.tv_nsec значение timeout ? timeout->tv_usec * 1000 : 0
2264   Объявляет — int result = ::pselect(nfds, readfds, writefds, exceptfds, timeout ? &ts : 0, 0);
2266   Ветка препроцессора — #else
2267     Объявляет — int result = ::select(nfds, readfds, writefds, exceptfds, timeout);
2269 Вызывает get_last_error(ec, result < 0)
2270 Возвращает result
```

<a id="sym-1614138"></a>

## boost::asio::detail::socket_ops::poll_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2273 · function

```
int boost::asio::detail::socket_ops::poll_read(socket_type s,state_type state,int msec,boost::system::error_code & ec)
```

AST · строки 2273–2323

```
2276 Если (s == invalid_socket)
2278   Записывает в ec значение boost::asio::error::bad_descriptor
2279   Возвращает socket_error_retval
2282 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) \
2285   Объявляет — fd_set fds;
2286   Вызывает FD_ZERO(&fds)
2287   Вызывает FD_SET(s, &fds)
2288   Объявляет — timeval timeout_obj;
2289   Объявляет — timeval* timeout;
2290   Если (state & user_set_non_blocking)
2292     Записывает в timeout_obj.tv_sec значение 0
2293     Записывает в timeout_obj.tv_usec значение 0
2294     Записывает в timeout значение &timeout_obj
2296   Иначе
2296     Если (msec >= 0)
2298       Записывает в timeout_obj.tv_sec значение msec / 1000
2299       Записывает в timeout_obj.tv_usec значение (msec % 1000) * 1000
2300       Записывает в timeout значение &timeout_obj
2302     Иначе
2303       Записывает в timeout значение 0
2304   Объявляет — int result = ::select(s + 1, &fds, 0, 0, timeout);
2305   Вызывает get_last_error(ec, result < 0)
2306   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS)
2309     Объявляет — pollfd fds;
2310     Записывает в fds.fd значение s
2311     Записывает в fds.events значение POLLIN
2312     Записывает в fds.revents значение 0
2313     Объявляет — int timeout = (state & user_set_non_blocking) ? 0 : msec;
2314     Объявляет — int result = ::poll(&fds, 1, timeout);
2315     Вызывает get_last_error(ec, result < 0)
2319 Если (result == 0)
2320   Если (state & user_set_non_blocking)
2321     Записывает в ec значение boost::asio::error::would_block
2322 Возвращает result
```

<a id="sym-1614139"></a>

## boost::asio::detail::socket_ops::poll_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2325 · function

```
int boost::asio::detail::socket_ops::poll_write(socket_type s,state_type state,int msec,boost::system::error_code & ec)
```

AST · строки 2325–2375

```
2328 Если (s == invalid_socket)
2330   Записывает в ec значение boost::asio::error::bad_descriptor
2331   Возвращает socket_error_retval
2334 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) \
2337   Объявляет — fd_set fds;
2338   Вызывает FD_ZERO(&fds)
2339   Вызывает FD_SET(s, &fds)
2340   Объявляет — timeval timeout_obj;
2341   Объявляет — timeval* timeout;
2342   Если (state & user_set_non_blocking)
2344     Записывает в timeout_obj.tv_sec значение 0
2345     Записывает в timeout_obj.tv_usec значение 0
2346     Записывает в timeout значение &timeout_obj
2348   Иначе
2348     Если (msec >= 0)
2350       Записывает в timeout_obj.tv_sec значение msec / 1000
2351       Записывает в timeout_obj.tv_usec значение (msec % 1000) * 1000
2352       Записывает в timeout значение &timeout_obj
2354     Иначе
2355       Записывает в timeout значение 0
2356   Объявляет — int result = ::select(s + 1, 0, &fds, 0, timeout);
2357   Вызывает get_last_error(ec, result < 0)
2358   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS)
2361     Объявляет — pollfd fds;
2362     Записывает в fds.fd значение s
2363     Записывает в fds.events значение POLLOUT
2364     Записывает в fds.revents значение 0
2365     Объявляет — int timeout = (state & user_set_non_blocking) ? 0 : msec;
2366     Объявляет — int result = ::poll(&fds, 1, timeout);
2367     Вызывает get_last_error(ec, result < 0)
2371 Если (result == 0)
2372   Если (state & user_set_non_blocking)
2373     Записывает в ec значение boost::asio::error::would_block
2374 Возвращает result
```

<a id="sym-1614140"></a>

## boost::asio::detail::socket_ops::poll_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2377 · function

```
int boost::asio::detail::socket_ops::poll_error(socket_type s,state_type state,int msec,boost::system::error_code & ec)
```

AST · строки 2377–2427

```
2380 Если (s == invalid_socket)
2382   Записывает в ec значение boost::asio::error::bad_descriptor
2383   Возвращает socket_error_retval
2386 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) \
2389   Объявляет — fd_set fds;
2390   Вызывает FD_ZERO(&fds)
2391   Вызывает FD_SET(s, &fds)
2392   Объявляет — timeval timeout_obj;
2393   Объявляет — timeval* timeout;
2394   Если (state & user_set_non_blocking)
2396     Записывает в timeout_obj.tv_sec значение 0
2397     Записывает в timeout_obj.tv_usec значение 0
2398     Записывает в timeout значение &timeout_obj
2400   Иначе
2400     Если (msec >= 0)
2402       Записывает в timeout_obj.tv_sec значение msec / 1000
2403       Записывает в timeout_obj.tv_usec значение (msec % 1000) * 1000
2404       Записывает в timeout значение &timeout_obj
2406     Иначе
2407       Записывает в timeout значение 0
2408   Объявляет — int result = ::select(s + 1, 0, 0, &fds, timeout);
2409   Вызывает get_last_error(ec, result < 0)
2410   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS)
2413     Объявляет — pollfd fds;
2414     Записывает в fds.fd значение s
2415     Записывает в fds.events значение POLLPRI | POLLERR | POLLHUP
2416     Записывает в fds.revents значение 0
2417     Объявляет — int timeout = (state & user_set_non_blocking) ? 0 : msec;
2418     Объявляет — int result = ::poll(&fds, 1, timeout);
2419     Вызывает get_last_error(ec, result < 0)
2423 Если (result == 0)
2424   Если (state & user_set_non_blocking)
2425     Записывает в ec значение boost::asio::error::would_block
2426 Возвращает result
```

<a id="sym-1614141"></a>

## boost::asio::detail::socket_ops::poll_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2429 · function

```
int boost::asio::detail::socket_ops::poll_connect(socket_type s,int msec,boost::system::error_code & ec)
```

AST · строки 2429–2472

```
2431 Если (s == invalid_socket)
2433   Записывает в ec значение boost::asio::error::bad_descriptor
2434   Возвращает socket_error_retval
2437 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) \
2440   Объявляет — fd_set write_fds;
2441   Вызывает FD_ZERO(&write_fds)
2442   Вызывает FD_SET(s, &write_fds)
2443   Объявляет — fd_set except_fds;
2444   Вызывает FD_ZERO(&except_fds)
2445   Вызывает FD_SET(s, &except_fds)
2446   Объявляет — timeval timeout_obj;
2447   Объявляет — timeval* timeout;
2448   Если (msec >= 0)
2450     Записывает в timeout_obj.tv_sec значение msec / 1000
2451     Записывает в timeout_obj.tv_usec значение (msec % 1000) * 1000
2452     Записывает в timeout значение &timeout_obj
2454   Иначе
2455     Записывает в timeout значение 0
2456   Объявляет — int result = ::select(s + 1, 0, &write_fds, &except_fds, timeout);
2457   Вызывает get_last_error(ec, result < 0)
2458   Возвращает result
2459   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS)
2462     Объявляет — pollfd fds;
2463     Записывает в fds.fd значение s
2464     Записывает в fds.events значение POLLOUT
2465     Записывает в fds.revents значение 0
2466     Объявляет — int result = ::poll(&fds, 1, msec);
2467     Вызывает get_last_error(ec, result < 0)
2468     Возвращает result
```

<a id="sym-1614142"></a>

## boost::asio::detail::socket_ops::inet_ntop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2476 · function

```
const char * boost::asio::detail::socket_ops::inet_ntop(int af,const void * src,char * dest,size_t length,unsigned long scope_id,boost::system::error_code & ec)
```

AST с фрагментами · строки 2476–2599

```
2479 Вызывает clear_last_error()
2480 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_RUNTIME)
2481   Объявляет — using namespace std;
2482   Объявляет — const unsigned char* bytes = static_cast<const unsigned char*>(src);
2483   Если (af == BOOST_ASIO_OS_DEF(AF_INET))
2485     Вызывает sprintf_s(dest, length, "%u.%u.%u.%u", bytes[0], bytes[1], bytes[2], bytes[3])
2487     Возвращает dest
2489   Иначе
2489     Если (af == BOOST_ASIO_OS_DEF(AF_INET6))
2491       Объявляет — size_t n = 0, b = 0, z = 0;
2492       Цикл с условием — while (n < length && b < 16)
2494         Если (bytes[b] == 0 && bytes[b + 1] == 0 && z == 0)
2496           Тело цикла — do
2496             Обновляет b операцией += с 2
2496           Условие продолжения — (b < 16 && bytes[b] == 0 && bytes[b + 1] == 0)
2497           Операция — n += sprintf_s(dest + n, length - n, ":%s", b < 16 ? "" : ":"), ++z
2499         Иначе
2501           Обновляет n операцией += с sprintf_s(dest + n, length - n, "%s%x", b ? ":" : "", (static_cast<u_long_type>(bytes[b]) << 8) | bytes[b + 1])
2503           Обновляет b операцией += с 2
2506       Если (scope_id)
2507         Обновляет n операцией += с sprintf_s(dest + n, length - n, "%%%lu", scope_id)
2508       Возвращает dest
2510     Иначе
2512       Записывает в ec значение boost::asio::error::address_family_not_supported
2513       Возвращает 0
2515   Ветка препроцессора — #elif defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
2516     Объявляет — using namespace std;
2518     Если (af != BOOST_ASIO_OS_DEF(AF_INET) && af != BOOST_ASIO_OS_DEF(AF_INET6))
2520       Записывает в ec значение boost::asio::error::address_family_not_supported
2521       Возвращает 0
2524     Объявляет — union { socket_addr_type base; sockaddr_storage_type storage; sockaddr_in4_type v4; sockaddr_in6_type v6; } address;
2531     Объявляет — DWORD address_length;
2532     Если (af == BOOST_ASIO_OS_DEF(AF_INET))
2534       Записывает в address_length значение sizeof(sockaddr_in4_type)
2535       Записывает в address.v4.sin_family значение BOOST_ASIO_OS_DEF(AF_INET)
2536       Записывает в address.v4.sin_port значение 0
2537       Вызывает memcpy(&address.v4.sin_addr, src, sizeof(in4_addr_type))
2539     Иначе
2541       Записывает в address_length значение sizeof(sockaddr_in6_type)
2542       Записывает в address.v6.sin6_family значение BOOST_ASIO_OS_DEF(AF_INET6)
2543       Записывает в address.v6.sin6_port значение 0
2544       Записывает в address.v6.sin6_flowinfo значение 0
2545       Записывает в address.v6.sin6_scope_id значение scope_id
2546       Вызывает memcpy(&address.v6.sin6_addr, src, sizeof(in6_addr_type))
2549     Объявляет — DWORD string_length = static_cast<DWORD>(length);
2550     Ветка препроцессора — #if defined(BOOST_NO_ANSI_APIS) || (defined(_MSC_VER) && (_MSC_VER >= 1800))
2551       Объявляет — LPWSTR string_buffer = (LPWSTR)_alloca(length * sizeof(WCHAR));
2552       Объявляет — int result = ::WSAAddressToStringW(&address.base, address_length, 0, string_buffer, &string_length);
2554       Вызывает get_last_error(ec, true)
2555       Вызывает ::WideCharToMultiByte(CP_ACP, 0, string_buffer, -1, dest, static_cast<int>(length), 0, 0)
2557       Ветка препроцессора — #else
2558         Объявляет — int result = ::WSAAddressToStringA(&address.base, address_length, 0, dest, &string_length);
2560         Вызывает get_last_error(ec, true)
2564     Если (result != socket_error_retval)
2565       Вызывает boost::asio::error::clear(ec)
2568     Иначе
2568       Если (result == socket_error_retval && !ec)
2569         Записывает в ec значение boost::asio::error::invalid_argument
2571     Возвращает result == socket_error_retval ? 0 : dest
2572     Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
2573       Объявляет — const char* result = ::inet_ntop(af, src, dest, static_cast<int>(length));
2574       Вызывает get_last_error(ec, true)
2575       Если (result == 0 && !ec)
2576         Записывает в ec значение boost::asio::error::invalid_argument
2577       Если (result != 0 && af == BOOST_ASIO_OS_DEF(AF_INET6) && scope_id != 0)
2579         Объявляет — using namespace std;
2580         Объявляет — char if_name[(IF_NAMESIZE > 21 ? IF_NAMESIZE : 21) + 1] = "%";
2581         Объявляет — const in6_addr_type* ipv6_address = static_cast<const in6_addr_type*>(src);
2582         Объявляет — bool is_link_local = ((ipv6_address->s6_addr[0] == 0xfe) && ((ipv6_address->s6_addr[1] & 0xc0) == 0x80));
2584         Объявляет — bool is_multicast_link_local = ((ipv6_address->s6_addr[0] == 0xff) && ((ipv6_address->s6_addr[1] & 0x0f) == 0x02));
2586         Если ((!is_link_local && !is_multicast_link_local) || if_indextoname(static_cast<unsigned>(scope_id), if_name + 1) == 0)
2587           Операция — 
2588         Ветка препроцессора — #if defined(BOOST_ASIO_HAS_SNPRINTF)
2589           Вызывает snprintf(if_name + 1, sizeof(if_name) - 1, "%lu", scope_id)
2590           Ветка препроцессора — #elif defined(BOOST_ASIO_HAS_SECURE_RTL)
2591             Вызывает sprintf_s(if_name + 1, sizeof(if_name) -1, "%lu", scope_id)
2592             Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_SECURE_RTL)
2593               Вызывает sprintf(if_name + 1, "%lu", scope_id)
2595         Вызывает strcat(dest, if_name)
2597       Возвращает result
```

<a id="sym-1614143"></a>

## boost::asio::detail::socket_ops::inet_pton

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2601 · function

```
int boost::asio::detail::socket_ops::inet_pton(int af,const char * src,void * dest,unsigned long * scope_id,boost::system::error_code & ec)
```

AST · строки 2601–2855

```
2604 Вызывает clear_last_error()
2605 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_RUNTIME)
2606   Объявляет — using namespace std;
2607   Объявляет — unsigned char* bytes = static_cast<unsigned char*>(dest);
2608   Если (af == BOOST_ASIO_OS_DEF(AF_INET))
2610     Объявляет — unsigned int b0, b1, b2, b3;
2611     Если (sscanf_s(src, "%u.%u.%u.%u", &b0, &b1, &b2, &b3) != 4)
2613       Записывает в ec значение boost::asio::error::invalid_argument
2614       Возвращает -1
2616     Если (b0 > 255 || b1 > 255 || b2 > 255 || b3 > 255)
2618       Записывает в ec значение boost::asio::error::invalid_argument
2619       Возвращает -1
2621     Записывает в bytes[0] значение static_cast<unsigned char>(b0)
2622     Записывает в bytes[1] значение static_cast<unsigned char>(b1)
2623     Записывает в bytes[2] значение static_cast<unsigned char>(b2)
2624     Записывает в bytes[3] значение static_cast<unsigned char>(b3)
2625     Вызывает boost::asio::error::clear(ec)
2626     Возвращает 1
2628   Иначе
2628     Если (af == BOOST_ASIO_OS_DEF(AF_INET6))
2630       Объявляет — unsigned char* bytes = static_cast<unsigned char*>(dest);
2631       Вызывает std::memset(bytes, 0, 16)
2632       Объявляет — unsigned char back_bytes[16] = { 0 };
2633       Объявляет — int num_front_bytes = 0, num_back_bytes = 0;
2634       Объявляет — const char* p = src;
2636       Объявляет — enum { fword, fcolon, bword, scope, done } state = fword;
2637       Объявляет — unsigned long current_word = 0;
2638       Цикл с условием — while (state != done)
2640         Если (current_word > 0xFFFF)
2642           Записывает в ec значение boost::asio::error::invalid_argument
2643           Возвращает -1
2646         Выбор ветви — switch (state)
2648           Ветка fword
2649             Если (*p >= '0' && *p <= '9')
2650               Записывает в current_word значение current_word * 16 + *p++ - '0'
2651             Иначе
2651               Если (*p >= 'a' && *p <= 'f')
2652                 Записывает в current_word значение current_word * 16 + *p++ - 'a' + 10
2653               Иначе
2653                 Если (*p >= 'A' && *p <= 'F')
2654                   Записывает в current_word значение current_word * 16 + *p++ - 'A' + 10
2655                 Иначе
2657                   Если (num_front_bytes == 16)
2659                     Записывает в ec значение boost::asio::error::invalid_argument
2660                     Возвращает -1
2663                   Записывает в bytes[num_front_bytes++] значение (current_word >> 8) & 0xFF
2664                   Записывает в bytes[num_front_bytes++] значение current_word & 0xFF
2665                   Записывает в current_word значение 0
2667                   Если (*p == ':')
2668                     Операция — state = fcolon, ++p
2669                   Иначе
2669                     Если (*p == '%')
2670                       Операция — state = scope, ++p
2671                     Иначе
2671                       Если (*p == 0)
2672                         Записывает в state значение done
2673                       Иначе
2675                         Записывает в ec значение boost::asio::error::invalid_argument
2676                         Возвращает -1
2679             Выходит из ближайшего цикла или switch — break;
2681           Ветка fcolon
2682             Если (*p == ':')
2683               Операция — state = bword, ++p
2684             Иначе
2685               Записывает в state значение fword
2686             Выходит из ближайшего цикла или switch — break;
2688           Ветка bword
2689             Если (*p >= '0' && *p <= '9')
2690               Записывает в current_word значение current_word * 16 + *p++ - '0'
2691             Иначе
2691               Если (*p >= 'a' && *p <= 'f')
2692                 Записывает в current_word значение current_word * 16 + *p++ - 'a' + 10
2693               Иначе
2693                 Если (*p >= 'A' && *p <= 'F')
2694                   Записывает в current_word значение current_word * 16 + *p++ - 'A' + 10
2695                 Иначе
2697                   Если (num_front_bytes + num_back_bytes == 16)
2699                     Записывает в ec значение boost::asio::error::invalid_argument
2700                     Возвращает -1
2703                   Записывает в back_bytes[num_back_bytes++] значение (current_word >> 8) & 0xFF
2704                   Записывает в back_bytes[num_back_bytes++] значение current_word & 0xFF
2705                   Записывает в current_word значение 0
2707                   Если (*p == ':')
2708                     Операция — state = bword, ++p
2709                   Иначе
2709                     Если (*p == '%')
2710                       Операция — state = scope, ++p
2711                     Иначе
2711                       Если (*p == 0)
2712                         Записывает в state значение done
2713                       Иначе
2715                         Записывает в ec значение boost::asio::error::invalid_argument
2716                         Возвращает -1
2719             Выходит из ближайшего цикла или switch — break;
2721           Ветка scope
2722             Если (*p >= '0' && *p <= '9')
2723               Записывает в current_word значение current_word * 10 + *p++ - '0'
2724             Иначе
2724               Если (*p == 0)
2725                 Операция — *scope_id = current_word, state = done
2726               Иначе
2728                 Записывает в ec значение boost::asio::error::invalid_argument
2729                 Возвращает -1
2731             Выходит из ближайшего цикла или switch — break;
2733           Ветка default
2734             Выходит из ближайшего цикла или switch — break;
2738       Цикл — for (int i = 0; i < num_back_bytes; ++i)
2739         Записывает в bytes[16 - num_back_bytes + i] значение back_bytes[i]
2741       Вызывает boost::asio::error::clear(ec)
2742       Возвращает 1
2744     Иначе
2746       Записывает в ec значение boost::asio::error::address_family_not_supported
2747       Возвращает -1
2749   Ветка препроцессора — #elif defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
2750     Объявляет — using namespace std;
2752     Если (af != BOOST_ASIO_OS_DEF(AF_INET) && af != BOOST_ASIO_OS_DEF(AF_INET6))
2754       Записывает в ec значение boost::asio::error::address_family_not_supported
2755       Возвращает -1
2758     Объявляет — union { socket_addr_type base; sockaddr_storage_type storage; sockaddr_in4_type v4; sockaddr_in6_type v6; } address;
2765     Объявляет — int address_length = sizeof(sockaddr_storage_type);
2766     Ветка препроцессора — #if defined(BOOST_NO_ANSI_APIS) || (defined(_MSC_VER) && (_MSC_VER >= 1800))
2767       Объявляет — int num_wide_chars = static_cast<int>(strlen(src)) + 1;
2768       Объявляет — LPWSTR wide_buffer = (LPWSTR)_alloca(num_wide_chars * sizeof(WCHAR));
2769       Вызывает ::MultiByteToWideChar(CP_ACP, 0, src, -1, wide_buffer, num_wide_chars)
2770       Объявляет — int result = ::WSAStringToAddressW(wide_buffer, af, 0, &address.base, &address_length);
2772       Вызывает get_last_error(ec, true)
2773       Ветка препроцессора — #else
2774         Объявляет — int result = ::WSAStringToAddressA(const_cast<char*>(src), af, 0, &address.base, &address_length);
2776         Вызывает get_last_error(ec, true)
2779     Если (af == BOOST_ASIO_OS_DEF(AF_INET))
2781       Если (result != socket_error_retval)
2783         Вызывает memcpy(dest, &address.v4.sin_addr, sizeof(in4_addr_type))
2784         Вызывает boost::asio::error::clear(ec)
2786       Иначе
2786         Если (strcmp(src, "255.255.255.255") == 0)
2788           Записывает в static_cast<in4_addr_type*>(dest)->s_addr значение INADDR_NONE
2789           Вызывает boost::asio::error::clear(ec)
2792     Иначе
2794       Если (result != socket_error_retval)
2796         Вызывает memcpy(dest, &address.v6.sin6_addr, sizeof(in6_addr_type))
2797         Если (scope_id)
2798           Записывает в *scope_id значение address.v6.sin6_scope_id
2799         Вызывает boost::asio::error::clear(ec)
2804     Если (result == socket_error_retval && !ec)
2805       Записывает в ec значение boost::asio::error::invalid_argument
2807     Если (result != socket_error_retval)
2808       Вызывает boost::asio::error::clear(ec)
2810     Возвращает result == socket_error_retval ? -1 : 1
2811     Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
2812       Объявляет — using namespace std;
2816       Объявляет — const bool is_v6 = (af == BOOST_ASIO_OS_DEF(AF_INET6));
2817       Объявляет — const char* if_name = is_v6 ? strchr(src, '%') : 0;
2818       Объявляет — char src_buf[max_addr_v6_str_len + 1];
2819       Объявляет — const char* src_ptr = src;
2820       Если (if_name != 0)
2822         Если (if_name - src > max_addr_v6_str_len)
2824           Записывает в ec значение boost::asio::error::invalid_argument
2825           Возвращает 0
2827         Вызывает memcpy(src_buf, src, if_name - src)
2828         Записывает в src_buf[if_name - src] значение 0
2829         Записывает в src_ptr значение src_buf
2832       Объявляет — int result = ::inet_pton(af, src_ptr, dest);
2833       Вызывает get_last_error(ec, true)
2834       Если (result <= 0 && !ec)
2835         Записывает в ec значение boost::asio::error::invalid_argument
2836       Если (result > 0 && is_v6 && scope_id)
2838         Объявляет — using namespace std;
2839         Записывает в *scope_id значение 0
2840         Если (if_name != 0)
2842           Объявляет — in6_addr_type* ipv6_address = static_cast<in6_addr_type*>(dest);
2843           Объявляет — bool is_link_local = ((ipv6_address->s6_addr[0] == 0xfe) && ((ipv6_address->s6_addr[1] & 0xc0) == 0x80));
2845           Объявляет — bool is_multicast_link_local = ((ipv6_address->s6_addr[0] == 0xff) && ((ipv6_address->s6_addr[1] & 0x0f) == 0x02));
2847           Если (is_link_local || is_multicast_link_local)
2848             Записывает в *scope_id значение if_nametoindex(if_name + 1)
2849           Если (*scope_id == 0)
2850             Записывает в *scope_id значение atoi(if_name + 1)
2853       Возвращает result
```

<a id="sym-1614144"></a>

## boost::asio::detail::socket_ops::gethostname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2857 · function

```
int boost::asio::detail::socket_ops::gethostname(char * name,int namelen,boost::system::error_code & ec)
```

AST с фрагментами · строки 2857–2893

```
2859 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_RUNTIME)
2860   Защищённый блок — try
2862     Объявляет — using namespace Windows::Foundation::Collections;
2863     Объявляет — using namespace Windows::Networking;
2864     Объявляет — using namespace Windows::Networking::Connectivity;
2865     Операция — IVectorView<HostName^>^ hostnames = NetworkInformation::GetHostNames()
2866     Цикл — for (unsigned i = 0; i < hostnames->Size; ++i)
2868       Операция — HostName^ hostname = hostnames->GetAt(i)
2869       Если (hostname->Type == HostNameType::DomainName)
2871         Объявляет — std::wstring_convert<std::codecvt_utf8<wchar_t>> converter;
2872         Объявляет — std::string raw_name = converter.to_bytes(hostname->RawName->Data());
2873         Если (namelen > 0 && raw_name.size() < static_cast<std::size_t>(namelen))
2875           Вызывает strcpy_s(name, namelen, raw_name.c_str())
2876           Возвращает 0
2880     Возвращает -1
2882     Обработчик исключения — catch (Platform::Exception^ e)
2884       Записывает в ec значение boost::system::error_code(e->HResult, boost::system::system_category())
2886       Возвращает -1
2888   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS_RUNTIME)
2889     Объявляет — int result = ::gethostname(name, namelen);
2890     Вызывает get_last_error(ec, result != 0)
2891     Возвращает result
```

<a id="sym-1614145"></a>

## boost::asio::detail::socket_ops::translate_netdb_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2902 · function

```
boost::system::error_code boost::asio::detail::socket_ops::translate_netdb_error(int error)
```

AST · строки 2902–2920

```
2904 Выбор ветви — switch (error)
2906   Ветка 0
2907     Возвращает boost::system::error_code()
2908   Ветка HOST_NOT_FOUND
2909     Возвращает boost::asio::error::host_not_found
2910   Ветка TRY_AGAIN
2911     Возвращает boost::asio::error::host_not_found_try_again
2912   Ветка NO_RECOVERY
2913     Возвращает boost::asio::error::no_recovery
2914   Ветка NO_DATA
2915     Возвращает boost::asio::error::no_data
2916   Ветка default
2917     Вызывает BOOST_ASIO_ASSERT(false)
2918     Возвращает boost::asio::error::invalid_argument
```

<a id="sym-1614146"></a>

## boost::asio::detail::socket_ops::gethostbyaddr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2922 · function

```
hostent * boost::asio::detail::socket_ops::gethostbyaddr(const char * addr,int length,int af,hostent * result,char * buffer,int buflength,boost::system::error_code & ec)
```

AST · строки 2922–2965

```
2925 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
2926   Операция — (void)(buffer)
2927   Операция — (void)(buflength)
2928   Объявляет — hostent* retval = ::gethostbyaddr(addr, length, af);
2929   Вызывает get_last_error(ec, !retval)
2930   Если (!retval)
2931     Возвращает 0
2932   Записывает в *result значение *retval
2933   Возвращает retval
2934   Ветка препроцессора — #elif defined(__sun) || defined(__QNX__)
2935     Объявляет — int error = 0;
2936     Объявляет — hostent* retval = ::gethostbyaddr_r(addr, length, af, result, buffer, buflength, &error);
2938     Вызывает get_last_error(ec, !retval)
2939     Если (error)
2940       Записывает в ec значение translate_netdb_error(error)
2941     Возвращает retval
2942     Ветка препроцессора — #elif defined(__MACH__) && defined(__APPLE__)
2943       Операция — (void)(buffer)
2944       Операция — (void)(buflength)
2945       Объявляет — int error = 0;
2946       Объявляет — hostent* retval = ::getipnodebyaddr(addr, length, af, &error);
2947       Вызывает get_last_error(ec, !retval)
2948       Если (error)
2949         Записывает в ec значение translate_netdb_error(error)
2950       Если (!retval)
2951         Возвращает 0
2952       Записывает в *result значение *retval
2953       Возвращает retval
2954       Ветка препроцессора — #else
2955         Объявляет — hostent* retval = 0;
2956         Объявляет — int error = 0;
2957         Вызывает clear_last_error()
2958         Вызывает ::gethostbyaddr_r(addr, length, af, result, buffer, buflength, &retval, &error)
2960         Вызывает get_last_error(ec, true)
2961         Если (error)
2962           Записывает в ec значение translate_netdb_error(error)
2963         Возвращает retval
```

<a id="sym-1614147"></a>

## boost::asio::detail::socket_ops::gethostbyname

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 2967 · function

```
hostent * boost::asio::detail::socket_ops::gethostbyname(const char * name,int af,struct hostent * result,char * buffer,int buflength,int ai_flags,boost::system::error_code & ec)
```

AST · строки 2967–3026

```
2970 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
2971   Операция — (void)(buffer)
2972   Операция — (void)(buflength)
2973   Операция — (void)(ai_flags)
2974   Если (af != BOOST_ASIO_OS_DEF(AF_INET))
2976     Записывает в ec значение boost::asio::error::address_family_not_supported
2977     Возвращает 0
2979   Объявляет — hostent* retval = ::gethostbyname(name);
2980   Вызывает get_last_error(ec, !retval)
2981   Если (!retval)
2982     Возвращает 0
2983   Записывает в *result значение *retval
2984   Возвращает result
2985   Ветка препроцессора — #elif defined(__sun) || defined(__QNX__)
2986     Операция — (void)(ai_flags)
2987     Если (af != BOOST_ASIO_OS_DEF(AF_INET))
2989       Записывает в ec значение boost::asio::error::address_family_not_supported
2990       Возвращает 0
2992     Объявляет — int error = 0;
2993     Объявляет — hostent* retval = ::gethostbyname_r(name, result, buffer, buflength, &error);
2994     Вызывает get_last_error(ec, !retval)
2995     Если (error)
2996       Записывает в ec значение translate_netdb_error(error)
2997     Возвращает retval
2998     Ветка препроцессора — #elif defined(__MACH__) && defined(__APPLE__)
2999       Операция — (void)(buffer)
3000       Операция — (void)(buflength)
3001       Объявляет — int error = 0;
3002       Объявляет — hostent* retval = ::getipnodebyname(name, af, ai_flags, &error);
3003       Вызывает get_last_error(ec, !retval)
3004       Если (error)
3005         Записывает в ec значение translate_netdb_error(error)
3006       Если (!retval)
3007         Возвращает 0
3008       Записывает в *result значение *retval
3009       Возвращает retval
3010       Ветка препроцессора — #else
3011         Операция — (void)(ai_flags)
3012         Если (af != BOOST_ASIO_OS_DEF(AF_INET))
3014           Записывает в ec значение boost::asio::error::address_family_not_supported
3015           Возвращает 0
3017         Объявляет — hostent* retval = 0;
3018         Объявляет — int error = 0;
3019         Вызывает clear_last_error()
3020         Вызывает ::gethostbyname_r(name, result, buffer, buflength, &retval, &error)
3021         Вызывает get_last_error(ec, true)
3022         Если (error)
3023           Записывает в ec значение translate_netdb_error(error)
3024         Возвращает retval
```

<a id="sym-1614148"></a>

## boost::asio::detail::socket_ops::freehostent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3028 · function

```
void boost::asio::detail::socket_ops::freehostent(hostent * h)
```

AST · строки 3028–3036

```
3030 Ветка препроцессора — #if defined(__MACH__) && defined(__APPLE__)
3031   Если (h)
3032     Вызывает ::freehostent(h)
3033   Ветка препроцессора — #else
3034     Операция — (void)(h)
```

<a id="sym-1614149"></a>

## boost::asio::detail::socket_ops::gai_nsearch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3047 · function

```
int boost::asio::detail::socket_ops::gai_nsearch(const char * host,const addrinfo_type * hints,gai_search (& search)[2])
```

AST · строки 3047–3136

```
3050 Объявляет — int search_count = 0;
3051 Если (host == 0 || host[0] == '\0')
3053   Если (hints->ai_flags & AI_PASSIVE)
3056     Выбор ветви — switch (hints->ai_family)
3058       Ветка BOOST_ASIO_OS_DEF(AF_INET)
3059         Записывает в search[search_count].host значение "0.0.0.0"
3060         Записывает в search[search_count].family значение BOOST_ASIO_OS_DEF(AF_INET)
3061         Операция — ++search_count
3062         Выходит из ближайшего цикла или switch — break;
3063       Ветка BOOST_ASIO_OS_DEF(AF_INET6)
3064         Записывает в search[search_count].host значение "0::0"
3065         Записывает в search[search_count].family значение BOOST_ASIO_OS_DEF(AF_INET6)
3066         Операция — ++search_count
3067         Выходит из ближайшего цикла или switch — break;
3068       Ветка BOOST_ASIO_OS_DEF(AF_UNSPEC)
3069         Записывает в search[search_count].host значение "0::0"
3070         Записывает в search[search_count].family значение BOOST_ASIO_OS_DEF(AF_INET6)
3071         Операция — ++search_count
3072         Записывает в search[search_count].host значение "0.0.0.0"
3073         Записывает в search[search_count].family значение BOOST_ASIO_OS_DEF(AF_INET)
3074         Операция — ++search_count
3075         Выходит из ближайшего цикла или switch — break;
3076       Ветка default
3077         Выходит из ближайшего цикла или switch — break;
3080   Иначе
3083     Выбор ветви — switch (hints->ai_family)
3085       Ветка BOOST_ASIO_OS_DEF(AF_INET)
3086         Записывает в search[search_count].host значение "localhost"
3087         Записывает в search[search_count].family значение BOOST_ASIO_OS_DEF(AF_INET)
3088         Операция — ++search_count
3089         Выходит из ближайшего цикла или switch — break;
3090       Ветка BOOST_ASIO_OS_DEF(AF_INET6)
3091         Записывает в search[search_count].host значение "localhost"
3092         Записывает в search[search_count].family значение BOOST_ASIO_OS_DEF(AF_INET6)
3093         Операция — ++search_count
3094         Выходит из ближайшего цикла или switch — break;
3095       Ветка BOOST_ASIO_OS_DEF(AF_UNSPEC)
3096         Записывает в search[search_count].host значение "localhost"
3097         Записывает в search[search_count].family значение BOOST_ASIO_OS_DEF(AF_INET6)
3098         Операция — ++search_count
3099         Записывает в search[search_count].host значение "localhost"
3100         Записывает в search[search_count].family значение BOOST_ASIO_OS_DEF(AF_INET)
3101         Операция — ++search_count
3102         Выходит из ближайшего цикла или switch — break;
3103       Ветка default
3104         Выходит из ближайшего цикла или switch — break;
3108 Иначе
3111   Выбор ветви — switch (hints->ai_family)
3113     Ветка BOOST_ASIO_OS_DEF(AF_INET)
3114       Записывает в search[search_count].host значение host
3115       Записывает в search[search_count].family значение BOOST_ASIO_OS_DEF(AF_INET)
3116       Операция — ++search_count
3117       Выходит из ближайшего цикла или switch — break;
3118     Ветка BOOST_ASIO_OS_DEF(AF_INET6)
3119       Записывает в search[search_count].host значение host
3120       Записывает в search[search_count].family значение BOOST_ASIO_OS_DEF(AF_INET6)
3121       Операция — ++search_count
3122       Выходит из ближайшего цикла или switch — break;
3123     Ветка BOOST_ASIO_OS_DEF(AF_UNSPEC)
3124       Записывает в search[search_count].host значение host
3125       Записывает в search[search_count].family значение BOOST_ASIO_OS_DEF(AF_INET6)
3126       Операция — ++search_count
3127       Записывает в search[search_count].host значение host
3128       Записывает в search[search_count].family значение BOOST_ASIO_OS_DEF(AF_INET)
3129       Операция — ++search_count
3130       Выходит из ближайшего цикла или switch — break;
3131     Ветка default
3132       Выходит из ближайшего цикла или switch — break;
3135 Возвращает search_count
```

<a id="sym-1614150"></a>

## boost::asio::detail::socket_ops::gai_alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3139 · function

```
T * boost::asio::detail::socket_ops::gai_alloc(std::size_t size=sizeof (T))
```

AST · строки 3139–3146

```
3141 Объявляет — using namespace std;
3142 Объявляет — T* p = static_cast<T*>(::operator new(size, std::nothrow));
3143 Если (p)
3144   Вызывает memset(p, 0, size)
3145 Возвращает p
```

<a id="sym-1614151"></a>

## boost::asio::detail::socket_ops::gai_free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3148 · function

```
void boost::asio::detail::socket_ops::gai_free(void * p)
```

AST · строки 3148–3151

```
3150 Вызывает ::operator delete(p)
```

<a id="sym-1614152"></a>

## boost::asio::detail::socket_ops::gai_strcpy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3153 · function

```
void boost::asio::detail::socket_ops::gai_strcpy(char * target,const char * source,std::size_t max_size)
```

AST · строки 3153–3163

```
3155 Объявляет — using namespace std;
3156 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_SECURE_RTL)
3157   Вызывает strcpy_s(target, max_size, source)
3158   Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_SECURE_RTL)
3159     Записывает в *target значение 0
3160     Если (max_size > 0)
3161       Вызывает strncat(target, source, max_size - 1)
```

<a id="sym-1614153"></a>

## boost::asio::detail::socket_ops::gai_aistruct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3167 · function

```
int boost::asio::detail::socket_ops::gai_aistruct(addrinfo_type *** next,const addrinfo_type * hints,const void * addr,int family)
```

AST · строки 3167–3216

```
3170 Объявляет — using namespace std;
3172 Объявляет — addrinfo_type* ai = gai_alloc<addrinfo_type>();
3173 Если (ai == 0)
3174   Возвращает EAI_MEMORY
3176 Записывает в ai->ai_next значение 0
3177 Записывает в **next значение ai
3178 Записывает в *next значение &ai->ai_next
3180 Записывает в ai->ai_canonname значение 0
3181 Записывает в ai->ai_socktype значение hints->ai_socktype
3182 Если (ai->ai_socktype == 0)
3183   Обновляет ai->ai_flags операцией |= с gai_clone_flag
3184 Записывает в ai->ai_protocol значение hints->ai_protocol
3185 Записывает в ai->ai_family значение family
3187 Выбор ветви — switch (ai->ai_family)
3189   Ветка BOOST_ASIO_OS_DEF(AF_INET)
3191     Объявляет — sockaddr_in4_type* sinptr = gai_alloc<sockaddr_in4_type>();
3192     Если (sinptr == 0)
3193       Возвращает EAI_MEMORY
3194     Записывает в sinptr->sin_family значение BOOST_ASIO_OS_DEF(AF_INET)
3195     Вызывает memcpy(&sinptr->sin_addr, addr, sizeof(in4_addr_type))
3196     Записывает в ai->ai_addr значение reinterpret_cast<sockaddr*>(sinptr)
3197     Записывает в ai->ai_addrlen значение sizeof(sockaddr_in4_type)
3198     Выходит из ближайшего цикла или switch — break;
3200   Ветка BOOST_ASIO_OS_DEF(AF_INET6)
3202     Объявляет — sockaddr_in6_type* sin6ptr = gai_alloc<sockaddr_in6_type>();
3203     Если (sin6ptr == 0)
3204       Возвращает EAI_MEMORY
3205     Записывает в sin6ptr->sin6_family значение BOOST_ASIO_OS_DEF(AF_INET6)
3206     Вызывает memcpy(&sin6ptr->sin6_addr, addr, sizeof(in6_addr_type))
3207     Записывает в ai->ai_addr значение reinterpret_cast<sockaddr*>(sin6ptr)
3208     Записывает в ai->ai_addrlen значение sizeof(sockaddr_in6_type)
3209     Выходит из ближайшего цикла или switch — break;
3211   Ветка default
3212     Выходит из ближайшего цикла или switch — break;
3215 Возвращает 0
```

<a id="sym-1614154"></a>

## boost::asio::detail::socket_ops::gai_clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3218 · function

```
addrinfo_type * boost::asio::detail::socket_ops::gai_clone(addrinfo_type * ai)
```

AST · строки 3218–3239

```
3220 Объявляет — using namespace std;
3222 Объявляет — addrinfo_type* new_ai = gai_alloc<addrinfo_type>();
3223 Если (new_ai == 0)
3224   Возвращает new_ai
3226 Записывает в new_ai->ai_next значение ai->ai_next
3227 Записывает в ai->ai_next значение new_ai
3229 Записывает в new_ai->ai_flags значение 0
3230 Записывает в new_ai->ai_family значение ai->ai_family
3231 Записывает в new_ai->ai_socktype значение ai->ai_socktype
3232 Записывает в new_ai->ai_protocol значение ai->ai_protocol
3233 Записывает в new_ai->ai_canonname значение 0
3234 Записывает в new_ai->ai_addrlen значение ai->ai_addrlen
3235 Записывает в new_ai->ai_addr значение gai_alloc<sockaddr>(ai->ai_addrlen)
3236 Вызывает memcpy(new_ai->ai_addr, ai->ai_addr, ai->ai_addrlen)
3238 Возвращает new_ai
```

<a id="sym-1614155"></a>

## boost::asio::detail::socket_ops::gai_port

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3241 · function

```
int boost::asio::detail::socket_ops::gai_port(addrinfo_type * aihead,int port,int socktype)
```

AST · строки 3241–3289

```
3243 Объявляет — int num_found = 0;
3245 Цикл — for (addrinfo_type* ai = aihead; ai; ai = ai->ai_next)
3247   Если (ai->ai_flags & gai_clone_flag)
3249     Если (ai->ai_socktype != 0)
3251       Записывает в ai значение gai_clone(ai)
3252       Если (ai == 0)
3253         Возвращает -1
3257   Иначе
3257     Если (ai->ai_socktype != socktype)
3260       Переходит к следующей итерации — continue;
3263   Записывает в ai->ai_socktype значение socktype
3265   Выбор ветви — switch (ai->ai_family)
3267     Ветка BOOST_ASIO_OS_DEF(AF_INET)
3269       Объявляет — sockaddr_in4_type* sinptr = reinterpret_cast<sockaddr_in4_type*>(ai->ai_addr);
3271       Записывает в sinptr->sin_port значение port
3272       Операция — ++num_found
3273       Выходит из ближайшего цикла или switch — break;
3275     Ветка BOOST_ASIO_OS_DEF(AF_INET6)
3277       Объявляет — sockaddr_in6_type* sin6ptr = reinterpret_cast<sockaddr_in6_type*>(ai->ai_addr);
3279       Записывает в sin6ptr->sin6_port значение port
3280       Операция — ++num_found
3281       Выходит из ближайшего цикла или switch — break;
3283     Ветка default
3284       Выходит из ближайшего цикла или switch — break;
3288 Возвращает num_found
```

<a id="sym-1614156"></a>

## boost::asio::detail::socket_ops::gai_serv

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3291 · function

```
int boost::asio::detail::socket_ops::gai_serv(addrinfo_type * aihead,const addrinfo_type * hints,const char * serv)
```

AST с фрагментами · строки 3291–3368

```
3294 Объявляет — using namespace std;
3296 Объявляет — int num_found = 0;
3298 Фрагмент с неоднозначным синтаксисом — if (
3299 Ветка препроцессора — #if defined(AI_NUMERICSERV)
3300   Фрагмент с неоднозначным синтаксисом — (hints->ai_flags & AI_NUMERICSERV) || #endif isdigit(static_cast<unsigned char>(serv[0])))
3304   Объявляет — int port = htons(atoi(serv));
3305   Если (hints->ai_socktype)
3308     Объявляет — int rc = gai_port(aihead, port, hints->ai_socktype);
3309     Если (rc < 0)
3310       Возвращает EAI_MEMORY
3311     Обновляет num_found операцией += с rc
3313   Иначе
3316     Объявляет — int rc = gai_port(aihead, port, SOCK_STREAM);
3317     Если (rc < 0)
3318       Возвращает EAI_MEMORY
3319     Обновляет num_found операцией += с rc
3320     Записывает в rc значение gai_port(aihead, port, SOCK_DGRAM)
3321     Если (rc < 0)
3322       Возвращает EAI_MEMORY
3323     Обновляет num_found операцией += с rc
3326   Операция — else { // Try service name with TCP first, then UDP. if (hints->ai_socktype == 0 || hints->ai_socktype == SOCK_STREAM) { servent* sptr = getservbyname(serv, "tcp"); if (sptr != 0) { int rc = gai_port(aihead, sptr->s_port, SOCK_STREAM); if (rc < 0) return EAI_MEMORY; num_found += rc; } } if (hints->ai_socktype == 0 || hints->ai_socktype == SOCK_DGRAM) { servent* sptr = getservbyname(serv, "udp"); if (sptr != 0) { int rc = gai_port(aihead, sptr->s_port, SOCK_DGRAM); if (rc < 0) return EAI_MEMORY; num_found += rc; } } }
3353   Если (num_found == 0)
3355     Если (hints->ai_socktype == 0)
3358       Возвращает EAI_NONAME
3360     Иначе
3363       Возвращает EAI_SERVICE
3367   Возвращает 0
```

<a id="sym-1614157"></a>

## boost::asio::detail::socket_ops::gai_echeck

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3370 · function

```
int boost::asio::detail::socket_ops::gai_echeck(const char * host,const char * service,int flags,int family,int socktype,int protocol)
```

AST · строки 3370–3397

```
3373 Операция — (void)(flags)
3374 Операция — (void)(protocol)
3377 Если (host == 0 || host[0] == '\0')
3378   Если (service == 0 || service[0] == '\0')
3379     Возвращает EAI_NONAME
3382 Выбор ветви — switch (family)
3384   Ветка BOOST_ASIO_OS_DEF(AF_UNSPEC)
3385     Выходит из ближайшего цикла или switch — break;
3386   Ветка BOOST_ASIO_OS_DEF(AF_INET)
3387   Ветка BOOST_ASIO_OS_DEF(AF_INET6)
3388     Если (service != 0 && service[0] != '\0')
3389       Если (socktype != 0 && socktype != SOCK_STREAM && socktype != SOCK_DGRAM)
3390         Возвращает EAI_SOCKTYPE
3391     Выходит из ближайшего цикла или switch — break;
3392   Ветка default
3393     Возвращает EAI_FAMILY
3396 Возвращает 0
```

<a id="sym-1614158"></a>

## boost::asio::detail::socket_ops::freeaddrinfo_emulation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3399 · function

```
void boost::asio::detail::socket_ops::freeaddrinfo_emulation(addrinfo_type * aihead)
```

AST · строки 3399–3410

```
3401 Объявляет — addrinfo_type* ai = aihead;
3402 Цикл с условием — while (ai)
3404   Вызывает gai_free(ai->ai_addr)
3405   Вызывает gai_free(ai->ai_canonname)
3406   Объявляет — addrinfo_type* ainext = ai->ai_next;
3407   Вызывает gai_free(ai)
3408   Записывает в ai значение ainext
```

<a id="sym-1614159"></a>

## boost::asio::detail::socket_ops::getaddrinfo_emulation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3412 · function

```
int boost::asio::detail::socket_ops::getaddrinfo_emulation(const char * host,const char * service,const addrinfo_type * hintsp,addrinfo_type ** result)
```

AST · строки 3412–3611

```
3416 Объявляет — addrinfo_type* aihead = 0;
3417 Объявляет — addrinfo_type** ainext = &aihead;
3418 Объявляет — char* canon = 0;
3421 Объявляет — addrinfo_type hints = addrinfo_type();
3422 Записывает в hints.ai_family значение BOOST_ASIO_OS_DEF(AF_UNSPEC)
3423 Если (hintsp)
3424   Записывает в hints значение *hintsp
3428 Ветка препроцессора — #if defined(AI_V4MAPPED)
3429   Если (hints.ai_family != BOOST_ASIO_OS_DEF(AF_INET6))
3430     Обновляет hints.ai_flags операцией &= с ~AI_V4MAPPED
3432 Ветка препроцессора — #if defined(AI_ALL)
3433   Если (hints.ai_family != BOOST_ASIO_OS_DEF(AF_INET6))
3434     Обновляет hints.ai_flags операцией &= с ~AI_ALL
3438 Объявляет — int rc = gai_echeck(host, service, hints.ai_flags, hints.ai_family, hints.ai_socktype, hints.ai_protocol);
3440 Если (rc != 0)
3442   Вызывает freeaddrinfo_emulation(aihead)
3443   Возвращает rc
3446 Объявляет — gai_search search[2];
3447 Объявляет — int search_count = gai_nsearch(host, &hints, search);
3448 Цикл — for (gai_search* sptr = search; sptr < search + search_count; ++sptr)
3451   Объявляет — in4_addr_type inaddr;
3452   Объявляет — boost::system::error_code ec;
3453   Если (socket_ops::inet_pton(BOOST_ASIO_OS_DEF(AF_INET), sptr->host, &inaddr, 0, ec) == 1)
3456     Если (hints.ai_family != BOOST_ASIO_OS_DEF(AF_UNSPEC) && hints.ai_family != BOOST_ASIO_OS_DEF(AF_INET))
3459       Вызывает freeaddrinfo_emulation(aihead)
3460       Вызывает gai_free(canon)
3461       Возвращает EAI_FAMILY
3463     Если (sptr->family == BOOST_ASIO_OS_DEF(AF_INET))
3465       Записывает в rc значение gai_aistruct(&ainext, &hints, &inaddr, BOOST_ASIO_OS_DEF(AF_INET))
3466       Если (rc != 0)
3468         Вызывает freeaddrinfo_emulation(aihead)
3469         Вызывает gai_free(canon)
3470         Возвращает rc
3473     Переходит к следующей итерации — continue;
3477   Объявляет — in6_addr_type in6addr;
3478   Если (socket_ops::inet_pton(BOOST_ASIO_OS_DEF(AF_INET6), sptr->host, &in6addr, 0, ec) == 1)
3481     Если (hints.ai_family != BOOST_ASIO_OS_DEF(AF_UNSPEC) && hints.ai_family != BOOST_ASIO_OS_DEF(AF_INET6))
3484       Вызывает freeaddrinfo_emulation(aihead)
3485       Вызывает gai_free(canon)
3486       Возвращает EAI_FAMILY
3488     Если (sptr->family == BOOST_ASIO_OS_DEF(AF_INET6))
3490       Записывает в rc значение gai_aistruct(&ainext, &hints, &in6addr, BOOST_ASIO_OS_DEF(AF_INET6))
3492       Если (rc != 0)
3494         Вызывает freeaddrinfo_emulation(aihead)
3495         Вызывает gai_free(canon)
3496         Возвращает rc
3499     Переходит к следующей итерации — continue;
3503   Объявляет — hostent hent;
3504   Объявляет — char hbuf[8192] = "";
3505   Объявляет — hostent* hptr = socket_ops::gethostbyname(sptr->host, sptr->family, &hent, hbuf, sizeof(hbuf), hints.ai_flags, ec);
3507   Если (hptr == 0)
3509     Если (search_count == 2)
3512       Переходит к следующей итерации — continue;
3514     Вызывает freeaddrinfo_emulation(aihead)
3515     Вызывает gai_free(canon)
3516     Если (ec == boost::asio::error::host_not_found)
3517       Возвращает EAI_NONAME
3518     Если (ec == boost::asio::error::host_not_found_try_again)
3519       Возвращает EAI_AGAIN
3520     Если (ec == boost::asio::error::no_recovery)
3521       Возвращает EAI_FAIL
3522     Если (ec == boost::asio::error::no_data)
3523       Возвращает EAI_NONAME
3524     Возвращает EAI_NONAME
3528   Если (hints.ai_family != BOOST_ASIO_OS_DEF(AF_UNSPEC) && hints.ai_family != hptr->h_addrtype)
3531     Вызывает freeaddrinfo_emulation(aihead)
3532     Вызывает gai_free(canon)
3533     Вызывает socket_ops::freehostent(hptr)
3534     Возвращает EAI_FAMILY
3538   Если (host != 0 && host[0] != '\0' && hptr->h_name && hptr->h_name[0] && (hints.ai_flags & AI_CANONNAME) && canon == 0)
3541     Объявляет — std::size_t canon_len = strlen(hptr->h_name) + 1;
3542     Записывает в canon значение gai_alloc<char>(canon_len)
3543     Если (canon == 0)
3545       Вызывает freeaddrinfo_emulation(aihead)
3546       Вызывает socket_ops::freehostent(hptr)
3547       Возвращает EAI_MEMORY
3549     Вызывает gai_strcpy(canon, hptr->h_name, canon_len)
3553   Цикл — for (char** ap = hptr->h_addr_list; *ap; ++ap)
3555     Записывает в rc значение gai_aistruct(&ainext, &hints, *ap, hptr->h_addrtype)
3556     Если (rc != 0)
3558       Вызывает freeaddrinfo_emulation(aihead)
3559       Вызывает gai_free(canon)
3560       Вызывает socket_ops::freehostent(hptr)
3561       Возвращает EAI_FAMILY
3565   Вызывает socket_ops::freehostent(hptr)
3569 Если (aihead == 0)
3571   Вызывает gai_free(canon)
3572   Возвращает EAI_NONAME
3576 Если (host != 0 && host[0] != '\0' && (hints.ai_flags & AI_CANONNAME))
3578   Если (canon)
3580     Записывает в aihead->ai_canonname значение canon
3581     Записывает в canon значение 0
3583   Иначе
3585     Объявляет — std::size_t canonname_len = strlen(search[0].host) + 1;
3586     Записывает в aihead->ai_canonname значение gai_alloc<char>(canonname_len)
3587     Если (aihead->ai_canonname == 0)
3589       Вызывает freeaddrinfo_emulation(aihead)
3590       Возвращает EAI_MEMORY
3592     Вызывает gai_strcpy(aihead->ai_canonname, search[0].host, canonname_len)
3595 Вызывает gai_free(canon)
3598 Если (service != 0 && service[0] != '\0')
3600   Записывает в rc значение gai_serv(aihead, &hints, service)
3601   Если (rc != 0)
3603     Вызывает freeaddrinfo_emulation(aihead)
3604     Возвращает rc
3609 Записывает в *result значение aihead
3610 Возвращает 0
```

<a id="sym-1614160"></a>

## boost::asio::detail::socket_ops::getnameinfo_emulation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3613 · function

```
boost::system::error_code boost::asio::detail::socket_ops::getnameinfo_emulation(const socket_addr_type * sa,std::size_t salen,char * host,std::size_t hostlen,char * serv,std::size_t servlen,int flags,boost::system::error_code & ec)
```

AST · строки 3613–3743

```
3618 Объявляет — using namespace std;
3620 Объявляет — const char* addr;
3621 Объявляет — size_t addr_len;
3622 Объявляет — unsigned short port;
3623 Выбор ветви — switch (sa->sa_family)
3625   Ветка BOOST_ASIO_OS_DEF(AF_INET)
3626     Если (salen != sizeof(sockaddr_in4_type))
3628       Возвращает ec = boost::asio::error::invalid_argument
3630     Записывает в addr значение reinterpret_cast<const char*>( &reinterpret_cast<const sockaddr_in4_type*>(sa)->sin_addr)
3632     Записывает в addr_len значение sizeof(in4_addr_type)
3633     Записывает в port значение reinterpret_cast<const sockaddr_in4_type*>(sa)->sin_port
3634     Выходит из ближайшего цикла или switch — break;
3635   Ветка BOOST_ASIO_OS_DEF(AF_INET6)
3636     Если (salen != sizeof(sockaddr_in6_type))
3638       Возвращает ec = boost::asio::error::invalid_argument
3640     Записывает в addr значение reinterpret_cast<const char*>( &reinterpret_cast<const sockaddr_in6_type*>(sa)->sin6_addr)
3642     Записывает в addr_len значение sizeof(in6_addr_type)
3643     Записывает в port значение reinterpret_cast<const sockaddr_in6_type*>(sa)->sin6_port
3644     Выходит из ближайшего цикла или switch — break;
3645   Ветка default
3646     Возвращает ec = boost::asio::error::address_family_not_supported
3649 Если (host && hostlen > 0)
3651   Если (flags & NI_NUMERICHOST)
3653     Если (socket_ops::inet_ntop(sa->sa_family, addr, host, hostlen, 0, ec) == 0)
3655       Возвращает ec
3658   Иначе
3660     Объявляет — hostent hent;
3661     Объявляет — char hbuf[8192] = "";
3662     Объявляет — hostent* hptr = socket_ops::gethostbyaddr(addr, static_cast<int>(addr_len), sa->sa_family, &hent, hbuf, sizeof(hbuf), ec);
3665     Если (hptr && hptr->h_name && hptr->h_name[0] != '\0')
3667       Если (flags & NI_NOFQDN)
3669         Объявляет — char* dot = strchr(hptr->h_name, '.');
3670         Если (dot)
3672           Записывает в *dot значение 0
3675       Вызывает gai_strcpy(host, hptr->h_name, hostlen)
3676       Вызывает socket_ops::freehostent(hptr)
3678     Иначе
3680       Вызывает socket_ops::freehostent(hptr)
3681       Если (flags & NI_NAMEREQD)
3683         Возвращает ec = boost::asio::error::host_not_found
3685       Если (socket_ops::inet_ntop(sa->sa_family, addr, host, hostlen, 0, ec) == 0)
3688         Возвращает ec
3694 Если (serv && servlen > 0)
3696   Если (flags & NI_NUMERICSERV)
3698     Если (servlen < 6)
3700       Возвращает ec = boost::asio::error::no_buffer_space
3702     Ветка препроцессора — #if defined(BOOST_ASIO_HAS_SNPRINTF)
3703       Вызывает snprintf(serv, servlen, "%u", ntohs(port))
3704       Ветка препроцессора — #elif defined(BOOST_ASIO_HAS_SECURE_RTL)
3705         Вызывает sprintf_s(serv, servlen, "%u", ntohs(port))
3706         Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_SECURE_RTL)
3707           Вызывает sprintf(serv, "%u", ntohs(port))
3710   Иначе
3712     Ветка препроцессора — #if defined(BOOST_ASIO_HAS_PTHREADS)
3713       Объявляет — static ::pthread_mutex_t mutex = PTHREAD_MUTEX_INITIALIZER;
3714       Вызывает ::pthread_mutex_lock(&mutex)
3716     Объявляет — servent* sptr = ::getservbyport(port, (flags & NI_DGRAM) ? "udp" : 0);
3717     Если (sptr && sptr->s_name && sptr->s_name[0] != '\0')
3719       Вызывает gai_strcpy(serv, sptr->s_name, servlen)
3721     Иначе
3723       Если (servlen < 6)
3725         Возвращает ec = boost::asio::error::no_buffer_space
3727       Ветка препроцессора — #if defined(BOOST_ASIO_HAS_SNPRINTF)
3728         Вызывает snprintf(serv, servlen, "%u", ntohs(port))
3729         Ветка препроцессора — #elif defined(BOOST_ASIO_HAS_SECURE_RTL)
3730           Вызывает sprintf_s(serv, servlen, "%u", ntohs(port))
3731           Ветка препроцессора — #else // defined(BOOST_ASIO_HAS_SECURE_RTL)
3732             Вызывает sprintf(serv, "%u", ntohs(port))
3735     Ветка препроцессора — #if defined(BOOST_ASIO_HAS_PTHREADS)
3736       Вызывает ::pthread_mutex_unlock(&mutex)
3741 Вызывает boost::asio::error::clear(ec)
3742 Возвращает ec
```

<a id="sym-1614161"></a>

## boost::asio::detail::socket_ops::translate_addrinfo_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3747 · function

```
boost::system::error_code boost::asio::detail::socket_ops::translate_addrinfo_error(int error)
```

AST · строки 3747–3784

```
3749 Выбор ветви — switch (error)
3751   Ветка 0
3752     Возвращает boost::system::error_code()
3753   Ветка EAI_AGAIN
3754     Возвращает boost::asio::error::host_not_found_try_again
3755   Ветка EAI_BADFLAGS
3756     Возвращает boost::asio::error::invalid_argument
3757   Ветка EAI_FAIL
3758     Возвращает boost::asio::error::no_recovery
3759   Ветка EAI_FAMILY
3760     Возвращает boost::asio::error::address_family_not_supported
3761   Ветка EAI_MEMORY
3762     Возвращает boost::asio::error::no_memory
3763   Ветка EAI_NONAME
3764   Ветка препроцессора — #if defined(EAI_ADDRFAMILY)
3765     Ветка EAI_ADDRFAMILY
3767   Ветка препроцессора — #if defined(EAI_NODATA) && (EAI_NODATA != EAI_NONAME)
3768     Ветка EAI_NODATA
3770   Возвращает boost::asio::error::host_not_found
3771   Ветка EAI_SERVICE
3772     Возвращает boost::asio::error::service_not_found
3773   Ветка EAI_SOCKTYPE
3774     Возвращает boost::asio::error::socket_type_not_supported
3775   Ветка default
3776   Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
3777     Возвращает boost::system::error_code( WSAGetLastError(), boost::asio::error::get_system_category())
3779     Ветка препроцессора — #else
3780       Возвращает boost::system::error_code( errno, boost::asio::error::get_system_category())
```

<a id="sym-1614162"></a>

## boost::asio::detail::socket_ops::getaddrinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3786 · function

```
boost::system::error_code boost::asio::detail::socket_ops::getaddrinfo(const char * host,const char * service,const addrinfo_type & hints,addrinfo_type ** result,boost::system::error_code & ec)
```

AST с фрагментами · строки 3786–3851

```
3790 Записывает в host значение (host && *host) ? host : 0
3791 Записывает в service значение (service && *service) ? service : 0
3792 Вызывает clear_last_error()
3793 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
3794   Ветка препроцессора — # if defined(BOOST_ASIO_HAS_GETADDRINFO)
3796     Объявляет — int error = ::getaddrinfo(host, service, &hints, result);
3797     Возвращает ec = translate_addrinfo_error(error)
3798     Ветка препроцессора — # else
3800       Операция — typedef int (WSAAPI *gai_t)(const char*, const char*, const addrinfo_type*, addrinfo_type**);
3802       Если (HMODULE winsock_module = ::GetModuleHandleA("ws2_32"))
3804         Если (gai_t gai = (gai_t)::GetProcAddress(winsock_module, "getaddrinfo"))
3806           Объявляет — int error = gai(host, service, &hints, result);
3807           Возвращает ec = translate_addrinfo_error(error)
3810       Объявляет — int error = getaddrinfo_emulation(host, service, &hints, result);
3811       Возвращает ec = translate_addrinfo_error(error)
3813   Ветка препроцессора — #elif !defined(BOOST_ASIO_HAS_GETADDRINFO)
3814     Объявляет — int error = getaddrinfo_emulation(host, service, &hints, result);
3815     Возвращает ec = translate_addrinfo_error(error)
3816     Ветка препроцессора — #else
3817       Объявляет — int error = ::getaddrinfo(host, service, &hints, result);
3818       Ветка препроцессора — #if defined(__MACH__) && defined(__APPLE__)
3819         Объявляет — using namespace std;
3820         Если (error == 0 && service && isdigit(static_cast<unsigned char>(service[0])))
3822           Объявляет — u_short_type port = host_to_network_short(atoi(service));
3823           Цикл — for (addrinfo_type* ai = *result; ai; ai = ai->ai_next)
3825             Выбор ветви — switch (ai->ai_family)
3827               Ветка BOOST_ASIO_OS_DEF(AF_INET)
3829                 Объявляет — sockaddr_in4_type* sinptr = reinterpret_cast<sockaddr_in4_type*>(ai->ai_addr);
3831                 Если (sinptr->sin_port == 0)
3832                   Записывает в sinptr->sin_port значение port
3833                 Выходит из ближайшего цикла или switch — break;
3835               Ветка BOOST_ASIO_OS_DEF(AF_INET6)
3837                 Объявляет — sockaddr_in6_type* sin6ptr = reinterpret_cast<sockaddr_in6_type*>(ai->ai_addr);
3839                 Если (sin6ptr->sin6_port == 0)
3840                   Записывает в sin6ptr->sin6_port значение port
3841                 Выходит из ближайшего цикла или switch — break;
3843               Ветка default
3844                 Выходит из ближайшего цикла или switch — break;
3849       Возвращает ec = translate_addrinfo_error(error)
```

<a id="sym-1614163"></a>

## boost::asio::detail::socket_ops::background_getaddrinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3853 · function

```
boost::system::error_code boost::asio::detail::socket_ops::background_getaddrinfo(const weak_cancel_token_type & cancel_token,const char * host,const char * service,const addrinfo_type & hints,addrinfo_type ** result,boost::system::error_code & ec)
```

AST · строки 3853–3863

```
3858 Если (cancel_token.expired())
3859   Записывает в ec значение boost::asio::error::operation_aborted
3860 Иначе
3861   Вызывает socket_ops::getaddrinfo(host, service, hints, result, ec)
3862 Возвращает ec
```

<a id="sym-1614164"></a>

## boost::asio::detail::socket_ops::freeaddrinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3865 · function

```
void boost::asio::detail::socket_ops::freeaddrinfo(addrinfo_type * ai)
```

AST с фрагментами · строки 3865–3889

```
3867 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
3868   Ветка препроцессора — # if defined(BOOST_ASIO_HAS_GETADDRINFO)
3870     Вызывает ::freeaddrinfo(ai)
3871     Ветка препроцессора — # else
3873       Операция — typedef int (WSAAPI *fai_t)(addrinfo_type*);
3874       Если (HMODULE winsock_module = ::GetModuleHandleA("ws2_32"))
3876         Если (fai_t fai = (fai_t)::GetProcAddress(winsock_module, "freeaddrinfo"))
3878           Вызывает fai(ai)
3879           Завершает вызов без значения
3882       Вызывает freeaddrinfo_emulation(ai)
3884   Ветка препроцессора — #elif !defined(BOOST_ASIO_HAS_GETADDRINFO)
3885     Вызывает freeaddrinfo_emulation(ai)
3886     Ветка препроцессора — #else
3887       Вызывает ::freeaddrinfo(ai)
```

<a id="sym-1614165"></a>

## boost::asio::detail::socket_ops::getnameinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3891 · function

```
boost::system::error_code boost::asio::detail::socket_ops::getnameinfo(const void * addr,std::size_t addrlen,char * host,std::size_t hostlen,char * serv,std::size_t servlen,int flags,boost::system::error_code & ec)
```

AST с фрагментами · строки 3891–3936

```
3895 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS) || defined(__CYGWIN__)
3896   Ветка препроцессора — # if defined(BOOST_ASIO_HAS_GETADDRINFO)
3898     Вызывает clear_last_error()
3899     Объявляет — int error = ::getnameinfo(static_cast<const socket_addr_type*>(addr), static_cast<socklen_t>(addrlen), host, static_cast<DWORD>(hostlen), serv, static_cast<DWORD>(servlen), flags);
3902     Возвращает ec = translate_addrinfo_error(error)
3903     Ветка препроцессора — # else
3905       Операция — typedef int (WSAAPI *gni_t)(const socket_addr_type*, int, char*, DWORD, char*, DWORD, int);
3907       Если (HMODULE winsock_module = ::GetModuleHandleA("ws2_32"))
3909         Если (gni_t gni = (gni_t)::GetProcAddress(winsock_module, "getnameinfo"))
3911           Вызывает clear_last_error()
3912           Объявляет — int error = gni(static_cast<const socket_addr_type*>(addr), static_cast<int>(addrlen), host, static_cast<DWORD>(hostlen), serv, static_cast<DWORD>(servlen), flags);
3915           Возвращает ec = translate_addrinfo_error(error)
3918       Вызывает clear_last_error()
3919       Возвращает getnameinfo_emulation(static_cast<const socket_addr_type*>(addr), addrlen, host, hostlen, serv, servlen, flags, ec)
3922   Ветка препроцессора — #elif !defined(BOOST_ASIO_HAS_GETADDRINFO)
3923     Объявляет — using namespace std;
3924     Объявляет — sockaddr_storage_type tmp_addr;
3925     Вызывает memcpy(&tmp_addr, addr, addrlen)
3926     Записывает в addr значение &tmp_addr
3927     Вызывает clear_last_error()
3928     Возвращает getnameinfo_emulation(static_cast<const socket_addr_type*>(addr), addrlen, host, hostlen, serv, servlen, flags, ec)
3930     Ветка препроцессора — #else
3931       Вызывает clear_last_error()
3932       Объявляет — int error = ::getnameinfo(static_cast<const socket_addr_type*>(addr), addrlen, host, hostlen, serv, servlen, flags);
3934       Возвращает ec = translate_addrinfo_error(error)
```

<a id="sym-1614166"></a>

## boost::asio::detail::socket_ops::sync_getnameinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3938 · function

```
boost::system::error_code boost::asio::detail::socket_ops::sync_getnameinfo(const void * addr,std::size_t addrlen,char * host,std::size_t hostlen,char * serv,std::size_t servlen,int sock_type,boost::system::error_code & ec)
```

AST · строки 3938–3954

```
3944 Объявляет — int flags = (sock_type == SOCK_DGRAM) ? NI_DGRAM : 0;
3945 Вызывает socket_ops::getnameinfo(addr, addrlen, host, hostlen, serv, servlen, flags, ec)
3947 Если (ec)
3949   Вызывает socket_ops::getnameinfo(addr, addrlen, host, hostlen, serv, servlen, flags | NI_NUMERICSERV, ec)
3953 Возвращает ec
```

<a id="sym-1614167"></a>

## boost::asio::detail::socket_ops::background_getnameinfo

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3956 · function

```
boost::system::error_code boost::asio::detail::socket_ops::background_getnameinfo(const weak_cancel_token_type & cancel_token,const void * addr,std::size_t addrlen,char * host,std::size_t hostlen,char * serv,std::size_t servlen,int sock_type,boost::system::error_code & ec)
```

AST · строки 3956–3981

```
3962 Если (cancel_token.expired())
3964   Записывает в ec значение boost::asio::error::operation_aborted
3966 Иначе
3970   Объявляет — int flags = (sock_type == SOCK_DGRAM) ? NI_DGRAM : 0;
3971   Вызывает socket_ops::getnameinfo(addr, addrlen, host, hostlen, serv, servlen, flags, ec)
3973   Если (ec)
3975     Вызывает socket_ops::getnameinfo(addr, addrlen, host, hostlen, serv, servlen, flags | NI_NUMERICSERV, ec)
3980 Возвращает ec
```

<a id="sym-1614168"></a>

## boost::asio::detail::socket_ops::network_to_host_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3985 · function

```
u_long_type boost::asio::detail::socket_ops::network_to_host_long(u_long_type value)
```

AST · строки 3985–3997

```
3987 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_RUNTIME)
3988   Объявляет — unsigned char* value_p = reinterpret_cast<unsigned char*>(&value);
3989   Объявляет — u_long_type result = (static_cast<u_long_type>(value_p[0]) << 24) | (static_cast<u_long_type>(value_p[1]) << 16) | (static_cast<u_long_type>(value_p[2]) << 8) | static_cast<u_long_type>(value_p[3]);
3993   Возвращает result
3994   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS_RUNTIME)
3995     Возвращает ntohl(value)
```

<a id="sym-1614169"></a>

## boost::asio::detail::socket_ops::host_to_network_long

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 3999 · function

```
u_long_type boost::asio::detail::socket_ops::host_to_network_long(u_long_type value)
```

AST · строки 3999–4012

```
4001 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_RUNTIME)
4002   Объявляет — u_long_type result;
4003   Объявляет — unsigned char* result_p = reinterpret_cast<unsigned char*>(&result);
4004   Записывает в result_p[0] значение static_cast<unsigned char>((value >> 24) & 0xFF)
4005   Записывает в result_p[1] значение static_cast<unsigned char>((value >> 16) & 0xFF)
4006   Записывает в result_p[2] значение static_cast<unsigned char>((value >> 8) & 0xFF)
4007   Записывает в result_p[3] значение static_cast<unsigned char>(value & 0xFF)
4008   Возвращает result
4009   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS_RUNTIME)
4010     Возвращает htonl(value)
```

<a id="sym-1614170"></a>

## boost::asio::detail::socket_ops::network_to_host_short

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 4014 · function

```
u_short_type boost::asio::detail::socket_ops::network_to_host_short(u_short_type value)
```

AST · строки 4014–4024

```
4016 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_RUNTIME)
4017   Объявляет — unsigned char* value_p = reinterpret_cast<unsigned char*>(&value);
4018   Объявляет — u_short_type result = (static_cast<u_short_type>(value_p[0]) << 8) | static_cast<u_short_type>(value_p[1]);
4020   Возвращает result
4021   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS_RUNTIME)
4022     Возвращает ntohs(value)
```

<a id="sym-1614171"></a>

## boost::asio::detail::socket_ops::host_to_network_short

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_ops.ipp, строка 4026 · function

```
u_short_type boost::asio::detail::socket_ops::host_to_network_short(u_short_type value)
```

AST · строки 4026–4037

```
4028 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_RUNTIME)
4029   Объявляет — u_short_type result;
4030   Объявляет — unsigned char* result_p = reinterpret_cast<unsigned char*>(&result);
4031   Записывает в result_p[0] значение static_cast<unsigned char>((value >> 8) & 0xFF)
4032   Записывает в result_p[1] значение static_cast<unsigned char>(value & 0xFF)
4033   Возвращает result
4034   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS_RUNTIME)
4035     Возвращает htons(value)
```

<a id="sym-1614172"></a>

## boost::asio::detail::socket_select_interrupter::socket_select_interrupter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_select_interrupter.ipp, строка 39 · function

```
boost::asio::detail::socket_select_interrupter::socket_select_interrupter()
```

Передаёт управление open_descriptors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает open_descriptors()
```

<a id="sym-1614173"></a>

## boost::asio::detail::socket_select_interrupter::open_descriptors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_select_interrupter.ipp, строка 44 · function

```
void boost::asio::detail::socket_select_interrupter::open_descriptors()
```

AST · строки 44–117

```
46 Объявляет — boost::system::error_code ec;
47 Объявляет — socket_holder acceptor(socket_ops::socket( AF_INET, SOCK_STREAM, IPPROTO_TCP, ec));
49 Если (acceptor.get() == invalid_socket)
50   Вызывает boost::asio::detail::throw_error(ec, "socket_select_interrupter")
52 Объявляет — int opt = 1;
53 Объявляет — socket_ops::state_type acceptor_state = 0;
54 Вызывает socket_ops::setsockopt(acceptor.get(), acceptor_state, SOL_SOCKET, SO_REUSEADDR, &opt, sizeof(opt), ec)
57 Объявляет — using namespace std;
58 Объявляет — sockaddr_in4_type addr;
59 Объявляет — std::size_t addr_len = sizeof(addr);
60 Вызывает memset(&addr, 0, sizeof(addr))
61 Записывает в addr.sin_family значение AF_INET
62 Записывает в addr.sin_addr.s_addr значение socket_ops::host_to_network_long(INADDR_LOOPBACK)
63 Записывает в addr.sin_port значение 0
64 Если (socket_ops::bind(acceptor.get(), &addr, addr_len, ec) == socket_error_retval)
66   Вызывает boost::asio::detail::throw_error(ec, "socket_select_interrupter")
68 Если (socket_ops::getsockname(acceptor.get(), &addr, &addr_len, ec) == socket_error_retval)
70   Вызывает boost::asio::detail::throw_error(ec, "socket_select_interrupter")
75 Если (addr.sin_addr.s_addr == socket_ops::host_to_network_long(INADDR_ANY))
76   Записывает в addr.sin_addr.s_addr значение socket_ops::host_to_network_long(INADDR_LOOPBACK)
78 Если (socket_ops::listen(acceptor.get(), SOMAXCONN, ec) == socket_error_retval)
80   Вызывает boost::asio::detail::throw_error(ec, "socket_select_interrupter")
82 Объявляет — socket_holder client(socket_ops::socket( AF_INET, SOCK_STREAM, IPPROTO_TCP, ec));
84 Если (client.get() == invalid_socket)
85   Вызывает boost::asio::detail::throw_error(ec, "socket_select_interrupter")
87 Если (socket_ops::connect(client.get(), &addr, addr_len, ec) == socket_error_retval)
89   Вызывает boost::asio::detail::throw_error(ec, "socket_select_interrupter")
91 Объявляет — socket_holder server(socket_ops::accept(acceptor.get(), 0, 0, ec));
92 Если (server.get() == invalid_socket)
93   Вызывает boost::asio::detail::throw_error(ec, "socket_select_interrupter")
95 Объявляет — ioctl_arg_type non_blocking = 1;
96 Объявляет — socket_ops::state_type client_state = 0;
97 Если (socket_ops::ioctl(client.get(), client_state, FIONBIO, &non_blocking, ec))
99   Вызывает boost::asio::detail::throw_error(ec, "socket_select_interrupter")
101 Записывает в opt значение 1
102 Вызывает socket_ops::setsockopt(client.get(), client_state, IPPROTO_TCP, TCP_NODELAY, &opt, sizeof(opt), ec)
105 Записывает в non_blocking значение 1
106 Объявляет — socket_ops::state_type server_state = 0;
107 Если (socket_ops::ioctl(server.get(), server_state, FIONBIO, &non_blocking, ec))
109   Вызывает boost::asio::detail::throw_error(ec, "socket_select_interrupter")
111 Записывает в opt значение 1
112 Вызывает socket_ops::setsockopt(server.get(), server_state, IPPROTO_TCP, TCP_NODELAY, &opt, sizeof(opt), ec)
115 Записывает в read_descriptor_ значение server.release()
116 Записывает в write_descriptor_ значение client.release()
```

<a id="sym-1614174"></a>

## boost::asio::detail::socket_select_interrupter::~socket_select_interrupter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_select_interrupter.ipp, строка 119 · function

```
boost::asio::detail::socket_select_interrupter::~socket_select_interrupter()
```

Передаёт управление close_descriptors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает close_descriptors()
```

<a id="sym-1614175"></a>

## boost::asio::detail::socket_select_interrupter::close_descriptors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_select_interrupter.ipp, строка 124 · function

```
void boost::asio::detail::socket_select_interrupter::close_descriptors()
```

AST · строки 124–132

```
126 Объявляет — boost::system::error_code ec;
127 Объявляет — socket_ops::state_type state = socket_ops::internal_non_blocking;
128 Если (read_descriptor_ != invalid_socket)
129   Вызывает socket_ops::close(read_descriptor_, state, true, ec)
130 Если (write_descriptor_ != invalid_socket)
131   Вызывает socket_ops::close(write_descriptor_, state, true, ec)
```

<a id="sym-1614176"></a>

## boost::asio::detail::socket_select_interrupter::recreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_select_interrupter.ipp, строка 134 · function

```
void boost::asio::detail::socket_select_interrupter::recreate()
```

AST · строки 134–142

```
136 Вызывает close_descriptors()
138 Записывает в write_descriptor_ значение invalid_socket
139 Записывает в read_descriptor_ значение invalid_socket
141 Вызывает open_descriptors()
```

<a id="sym-1614177"></a>

## boost::asio::detail::socket_select_interrupter::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_select_interrupter.ipp, строка 144 · function

```
void boost::asio::detail::socket_select_interrupter::interrupt()
```

AST · строки 144–151

```
146 Объявляет — char byte = 0;
147 Объявляет — socket_ops::buf b;
148 Вызывает socket_ops::init_buf(b, &byte, 1)
149 Объявляет — boost::system::error_code ec;
150 Вызывает socket_ops::send(write_descriptor_, &b, 1, 0, ec)
```

<a id="sym-1614178"></a>

## boost::asio::detail::socket_select_interrupter::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/socket_select_interrupter.ipp, строка 153 · function

```
bool boost::asio::detail::socket_select_interrupter::reset()
```

AST · строки 153–173

```
155 Объявляет — char data[1024];
156 Объявляет — socket_ops::buf b;
157 Вызывает socket_ops::init_buf(b, data, sizeof(data))
158 Объявляет — boost::system::error_code ec;
159 Цикл — for (;;)
161   Объявляет — int bytes_read = socket_ops::recv(read_descriptor_, &b, 1, 0, ec);
162   Если (bytes_read == sizeof(data))
163     Переходит к следующей итерации — continue;
164   Если (bytes_read > 0)
165     Возвращает true
166   Если (bytes_read == 0)
167     Возвращает false
168   Если (ec == boost::asio::error::would_block || ec == boost::asio::error::try_again)
170     Возвращает true
171   Возвращает false
```

<a id="sym-1614179"></a>

## boost::asio::detail::strand_executor_service::allocator_binder::allocator_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 37 · function

```
boost::asio::detail::strand_executor_service::allocator_binder::allocator_binder(F && f,const Allocator & a)
```

AST · строки 37–41

```
38 Инициализирует — : f_(static_cast<F&&>(f)), allocator_(a)
40 Пустое тело функции.
```

<a id="sym-1614180"></a>

## boost::asio::detail::strand_executor_service::allocator_binder::allocator_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 43 · function

```
boost::asio::detail::strand_executor_service::allocator_binder::allocator_binder(const allocator_binder & other)
```

AST · строки 43–47

```
44 Инициализирует — : f_(other.f_), allocator_(other.allocator_)
46 Пустое тело функции.
```

<a id="sym-1614181"></a>

## boost::asio::detail::strand_executor_service::allocator_binder::allocator_binder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 49 · function

```
boost::asio::detail::strand_executor_service::allocator_binder::allocator_binder(allocator_binder && other)
```

AST · строки 49–53

```
50 Инициализирует — : f_(static_cast<F&&>(other.f_)), allocator_(static_cast<allocator_type&&>(other.allocator_))
52 Пустое тело функции.
```

<a id="sym-1614182"></a>

## boost::asio::detail::strand_executor_service::allocator_binder::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 55 · function

```
allocator_type boost::asio::detail::strand_executor_service::allocator_binder::get_allocator() const
```

AST · строки 55–58

```
57 Возвращает allocator_
```

<a id="sym-1614183"></a>

## boost::asio::detail::strand_executor_service::allocator_binder::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 60 · function

```
void boost::asio::detail::strand_executor_service::allocator_binder::operator ()()
```

Передаёт управление f_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает f_()
```

<a id="sym-1614184"></a>

## boost::asio::detail::strand_executor_service::invoker::invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 77 · function

```
boost::asio::detail::strand_executor_service::invoker::invoker(const implementation_type & impl,Executor & ex)
```

AST · строки 77–81

```
78 Инициализирует — : impl_(impl), executor_(boost::asio::prefer(ex, execution::outstanding_work.tracked))
80 Пустое тело функции.
```

<a id="sym-1614185"></a>

## boost::asio::detail::strand_executor_service::invoker::invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 83 · function

```
boost::asio::detail::strand_executor_service::invoker::invoker(const invoker & other)
```

AST · строки 83–87

```
84 Инициализирует — : impl_(other.impl_), executor_(other.executor_)
86 Пустое тело функции.
```

<a id="sym-1614186"></a>

## boost::asio::detail::strand_executor_service::invoker::invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 89 · function

```
boost::asio::detail::strand_executor_service::invoker::invoker(invoker && other)
```

AST · строки 89–93

```
90 Инициализирует — : impl_(static_cast<implementation_type&&>(other.impl_)), executor_(static_cast<executor_type&&>(other.executor_))
92 Пустое тело функции.
```

<a id="sym-1614187"></a>

## boost::asio::detail::strand_executor_service::invoker::on_invoker_exit::~on_invoker_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 99 · function

```
boost::asio::detail::strand_executor_service::invoker::on_invoker_exit::~on_invoker_exit()
```

AST · строки 99–112

```
101 Если (push_waiting_to_ready(this_->impl_))
103   Объявляет — recycling_allocator<void> allocator;
104   Объявляет — executor_type ex = this_->executor_;
105   Вызывает boost::asio::prefer( boost::asio::require( static_cast<executor_type&&>(ex), execution::blocking.never), execution::allocator(allocator) ).execute(static_cast<invoker&&>(*this_))
```

<a id="sym-1614188"></a>

## boost::asio::detail::strand_executor_service::invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 115 · function

```
void boost::asio::detail::strand_executor_service::invoker::operator ()()
```

AST · строки 115–122

```
118 Объявляет — on_invoker_exit on_exit = { this };
119 Операция — (void)on_exit
121 Вызывает run_ready_handlers(impl_)
```

<a id="sym-1614189"></a>

## boost::asio::detail::strand_executor_service::invoker::invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 145 · function

```
boost::asio::detail::strand_executor_service::invoker::invoker(const implementation_type & impl,Executor & ex)
```

AST · строки 145–149

```
146 Инициализирует — : impl_(impl), work_(ex)
148 Пустое тело функции.
```

<a id="sym-1614190"></a>

## boost::asio::detail::strand_executor_service::invoker::invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 151 · function

```
boost::asio::detail::strand_executor_service::invoker::invoker(const invoker & other)
```

AST · строки 151–155

```
152 Инициализирует — : impl_(other.impl_), work_(other.work_)
154 Пустое тело функции.
```

<a id="sym-1614191"></a>

## boost::asio::detail::strand_executor_service::invoker::invoker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 157 · function

```
boost::asio::detail::strand_executor_service::invoker::invoker(invoker && other)
```

AST · строки 157–161

```
158 Инициализирует — : impl_(static_cast<implementation_type&&>(other.impl_)), work_(static_cast<executor_work_guard<Executor>&&>(other.work_))
160 Пустое тело функции.
```

<a id="sym-1614192"></a>

## boost::asio::detail::strand_executor_service::invoker::on_invoker_exit::~on_invoker_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 167 · function

```
boost::asio::detail::strand_executor_service::invoker::on_invoker_exit::~on_invoker_exit()
```

AST · строки 167–175

```
169 Если (push_waiting_to_ready(this_->impl_))
171   Объявляет — Executor ex(this_->work_.get_executor());
172   Объявляет — recycling_allocator<void> allocator;
173   Вызывает ex.post(static_cast<invoker&&>(*this_), allocator)
```

<a id="sym-1614193"></a>

## boost::asio::detail::strand_executor_service::invoker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 178 · function

```
void boost::asio::detail::strand_executor_service::invoker::operator ()()
```

AST · строки 178–185

```
181 Объявляет — on_invoker_exit on_exit = { this };
182 Операция — (void)on_exit
184 Вызывает run_ready_handlers(impl_)
```

<a id="sym-1614194"></a>

## boost::asio::detail::strand_executor_service::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 195 · function

```
void boost::asio::detail::strand_executor_service::execute(const implementation_type & impl,Executor & ex,Function && function,enable_if_t<can_query<Executor,execution::allocator_t<void>>::value> *)
```

AST · строки 195–204

```
201 Возвращает strand_executor_service::do_execute(impl, ex, static_cast<Function&&>(function), boost::asio::query(ex, execution::allocator))
```

<a id="sym-1614195"></a>

## boost::asio::detail::strand_executor_service::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 207 · function

```
void boost::asio::detail::strand_executor_service::execute(const implementation_type & impl,Executor & ex,Function && function,enable_if_t<!can_query<Executor,execution::allocator_t<void>>::value> *)
```

AST · строки 207–216

```
213 Возвращает strand_executor_service::do_execute(impl, ex, static_cast<Function&&>(function), std::allocator<void>())
```

<a id="sym-1614196"></a>

## boost::asio::detail::strand_executor_service::do_execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 219 · function

```
void boost::asio::detail::strand_executor_service::do_execute(const implementation_type & impl,Executor & ex,Function && function,const Allocator & a)
```

AST · строки 219–252

```
222 Операция — typedef decay_t<Function> function_type;
226 Если (boost::asio::query(ex, execution::blocking) != execution::blocking.never && running_in_this_thread(impl))
230   Объявляет — function_type tmp(static_cast<Function&&>(function));
232   Объявляет — fenced_block b(fenced_block::full);
233   Вызывает static_cast<function_type&&>(tmp)()
234   Завершает вызов без значения
238 Операция — typedef executor_op<function_type, Allocator> op;
239 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
240 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(function), a)
242 Вызывает BOOST_ASIO_HANDLER_CREATION((impl->service_->context(), *p.p, "strand_executor", impl.get(), 0, "execute"))
246 Объявляет — bool first = enqueue(impl, p.p);
247 Записывает в p.v значение p.p = 0
248 Если (first)
250   Вызывает ex.execute(invoker<Executor>(impl, ex))
```

<a id="sym-1614197"></a>

## boost::asio::detail::strand_executor_service::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 255 · function

```
void boost::asio::detail::strand_executor_service::dispatch(const implementation_type & impl,Executor & ex,Function && function,const Allocator & a)
```

AST · строки 255–288

```
258 Операция — typedef decay_t<Function> function_type;
261 Если (running_in_this_thread(impl))
264   Объявляет — function_type tmp(static_cast<Function&&>(function));
266   Объявляет — fenced_block b(fenced_block::full);
267   Вызывает static_cast<function_type&&>(tmp)()
268   Завершает вызов без значения
272 Операция — typedef executor_op<function_type, Allocator> op;
273 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
274 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(function), a)
276 Вызывает BOOST_ASIO_HANDLER_CREATION((impl->service_->context(), *p.p, "strand_executor", impl.get(), 0, "dispatch"))
280 Объявляет — bool first = enqueue(impl, p.p);
281 Записывает в p.v значение p.p = 0
282 Если (first)
284   Вызывает boost::asio::dispatch(ex, allocator_binder<invoker<Executor>, Allocator>( invoker<Executor>(impl, ex), a))
```

<a id="sym-1614198"></a>

## boost::asio::detail::strand_executor_service::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 292 · function

```
void boost::asio::detail::strand_executor_service::post(const implementation_type & impl,Executor & ex,Function && function,const Allocator & a)
```

AST · строки 292–314

```
295 Операция — typedef decay_t<Function> function_type;
298 Операция — typedef executor_op<function_type, Allocator> op;
299 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
300 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(function), a)
302 Вызывает BOOST_ASIO_HANDLER_CREATION((impl->service_->context(), *p.p, "strand_executor", impl.get(), 0, "post"))
306 Объявляет — bool first = enqueue(impl, p.p);
307 Записывает в p.v значение p.p = 0
308 Если (first)
310   Вызывает boost::asio::post(ex, allocator_binder<invoker<Executor>, Allocator>( invoker<Executor>(impl, ex), a))
```

<a id="sym-1614199"></a>

## boost::asio::detail::strand_executor_service::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.hpp, строка 318 · function

```
void boost::asio::detail::strand_executor_service::defer(const implementation_type & impl,Executor & ex,Function && function,const Allocator & a)
```

AST · строки 318–340

```
321 Операция — typedef decay_t<Function> function_type;
324 Операция — typedef executor_op<function_type, Allocator> op;
325 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
326 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(function), a)
328 Вызывает BOOST_ASIO_HANDLER_CREATION((impl->service_->context(), *p.p, "strand_executor", impl.get(), 0, "defer"))
332 Объявляет — bool first = enqueue(impl, p.p);
333 Записывает в p.v значение p.p = 0
334 Если (first)
336   Вызывает boost::asio::defer(ex, allocator_binder<invoker<Executor>, Allocator>( invoker<Executor>(impl, ex), a))
```

<a id="sym-1614200"></a>

## boost::asio::detail::strand_executor_service::strand_executor_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.ipp, строка 27 · function

```
boost::asio::detail::strand_executor_service::strand_executor_service(execution_context & ctx)
```

AST · строки 27–33

```
28 Инициализирует — : execution_context_service_base<strand_executor_service>(ctx), mutex_(), salt_(0), impl_list_(0)
32 Пустое тело функции.
```

<a id="sym-1614201"></a>

## boost::asio::detail::strand_executor_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.ipp, строка 35 · function

```
void boost::asio::detail::strand_executor_service::shutdown()
```

AST · строки 35–51

```
37 Объявляет — op_queue<scheduler_operation> ops;
39 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
41 Объявляет — strand_impl* impl = impl_list_;
42 Цикл с условием — while (impl)
44   Вызывает impl->mutex_->lock()
45   Записывает в impl->shutdown_ значение true
46   Вызывает ops.push(impl->waiting_queue_)
47   Вызывает ops.push(impl->ready_queue_)
48   Вызывает impl->mutex_->unlock()
49   Записывает в impl значение impl->next_
```

<a id="sym-1614202"></a>

## boost::asio::detail::strand_executor_service::create_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.ipp, строка 54 · function

```
strand_executor_service::implementation_type boost::asio::detail::strand_executor_service::create_implementation()
```

AST · строки 54–81

```
56 Объявляет — implementation_type new_impl(new strand_impl);
57 Записывает в new_impl->locked_ значение false
58 Записывает в new_impl->shutdown_ значение false
60 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
63 Объявляет — std::size_t salt = salt_++;
64 Объявляет — std::size_t mutex_index = reinterpret_cast<std::size_t>(new_impl.get());
65 Обновляет mutex_index операцией += с (reinterpret_cast<std::size_t>(new_impl.get()) >> 3)
66 Обновляет mutex_index операцией ^= с salt + 0x9e3779b9 + (mutex_index << 6) + (mutex_index >> 2)
67 Записывает в mutex_index значение mutex_index % num_mutexes
68 Если (!mutexes_[mutex_index].get())
69   Вызывает mutexes_[mutex_index].reset(new mutex)
70 Записывает в new_impl->mutex_ значение mutexes_[mutex_index].get()
73 Записывает в new_impl->next_ значение impl_list_
74 Записывает в new_impl->prev_ значение 0
75 Если (impl_list_)
76   Записывает в impl_list_->prev_ значение new_impl.get()
77 Записывает в impl_list_ значение new_impl.get()
78 Записывает в new_impl->service_ значение this
80 Возвращает new_impl
```

<a id="sym-1614203"></a>

## boost::asio::detail::strand_executor_service::strand_impl::~strand_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.ipp, строка 83 · function

```
boost::asio::detail::strand_executor_service::strand_impl::~strand_impl()
```

Границы Ctags · строки 83–94

```
85 Объявляет — boost::asio::detail::mutex::scoped_lock lock(service_->mutex_);
88 Если (service_->impl_list_ == this)
89   Записывает в service_->impl_list_ значение next_
90 Если (prev_)
91   Записывает в prev_->next_ значение next_
92 Если (next_)
93   Записывает в next_->prev_ значение prev_
```

<a id="sym-1614204"></a>

## boost::asio::detail::strand_executor_service::enqueue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.ipp, строка 96 · function

```
bool boost::asio::detail::strand_executor_service::enqueue(const implementation_type & impl,scheduler_operation * op)
```

AST · строки 96–122

```
99 Вызывает impl->mutex_->lock()
100 Если (impl->shutdown_)
102   Вызывает impl->mutex_->unlock()
103   Вызывает op->destroy()
104   Возвращает false
106 Иначе
106   Если (impl->locked_)
109     Вызывает impl->waiting_queue_.push(op)
110     Вызывает impl->mutex_->unlock()
111     Возвращает false
113   Иначе
117     Записывает в impl->locked_ значение true
118     Вызывает impl->mutex_->unlock()
119     Вызывает impl->ready_queue_.push(op)
120     Возвращает true
```

<a id="sym-1614205"></a>

## boost::asio::detail::strand_executor_service::running_in_this_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.ipp, строка 124 · function

```
bool boost::asio::detail::strand_executor_service::running_in_this_thread(const implementation_type & impl)
```

AST · строки 124–128

```
127 Возвращает !!call_stack<strand_impl>::contains(impl.get())
```

<a id="sym-1614206"></a>

## boost::asio::detail::strand_executor_service::push_waiting_to_ready

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.ipp, строка 130 · function

```
bool boost::asio::detail::strand_executor_service::push_waiting_to_ready(implementation_type & impl)
```

AST · строки 130–137

```
132 Вызывает impl->mutex_->lock()
133 Вызывает impl->ready_queue_.push(impl->waiting_queue_)
134 Объявляет — bool more_handlers = impl->locked_ = !impl->ready_queue_.empty();
135 Вызывает impl->mutex_->unlock()
136 Возвращает more_handlers
```

<a id="sym-1614207"></a>

## boost::asio::detail::strand_executor_service::run_ready_handlers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_executor_service.ipp, строка 139 · function

```
void boost::asio::detail::strand_executor_service::run_ready_handlers(implementation_type & impl)
```

AST · строки 139–152

```
142 Объявляет — call_stack<strand_impl>::context ctx(impl.get());
146 Объявляет — boost::system::error_code ec;
147 Цикл с условием — while (scheduler_operation* o = impl->ready_queue_.front())
149   Вызывает impl->ready_queue_.pop()
150   Вызывает o->complete(impl.get(), ec, 0)
```

<a id="sym-1614208"></a>

## boost::asio::detail::strand_service::strand_impl::strand_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_service.hpp, строка 29 · function

```
boost::asio::detail::strand_service::strand_impl::strand_impl()
```

Границы Ctags · строки 29–33

```
32 Пустое тело функции.
```

<a id="sym-1614209"></a>

## boost::asio::detail::strand_service::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_service.hpp, строка 36 · function

```
void boost::asio::detail::strand_service::dispatch(strand_service::implementation_type & impl,Handler & handler)
```

AST · строки 36–59

```
40 Если (running_in_this_thread(impl))
42   Объявляет — fenced_block b(fenced_block::full);
43   Вызывает static_cast<Handler&&>(handler)()
44   Завершает вызов без значения
48 Операция — typedef completion_handler<Handler, io_context::executor_type> op;
49 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
51 Записывает в p.p значение new (p.v) op(handler, io_context_.get_executor())
53 Вызывает BOOST_ASIO_HANDLER_CREATION((this->context(), *p.p, "strand", impl, 0, "dispatch"))
56 Объявляет — operation* o = p.p;
57 Записывает в p.v значение p.p = 0
58 Вызывает do_dispatch(impl, o)
```

<a id="sym-1614210"></a>

## boost::asio::detail::strand_service::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_service.hpp, строка 63 · function

```
void boost::asio::detail::strand_service::post(strand_service::implementation_type & impl,Handler & handler)
```

AST · строки 63–80

```
66 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
70 Операция — typedef completion_handler<Handler, io_context::executor_type> op;
71 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
73 Записывает в p.p значение new (p.v) op(handler, io_context_.get_executor())
75 Вызывает BOOST_ASIO_HANDLER_CREATION((this->context(), *p.p, "strand", impl, 0, "post"))
78 Вызывает do_post(impl, p.p, is_continuation)
79 Записывает в p.v значение p.p = 0
```

<a id="sym-1614211"></a>

## boost::asio::detail::strand_service::on_do_complete_exit::~on_do_complete_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_service.ipp, строка 33 · function

```
boost::asio::detail::strand_service::on_do_complete_exit::~on_do_complete_exit()
```

AST · строки 33–42

```
35 Вызывает impl_->mutex_.lock()
36 Вызывает impl_->ready_queue_.push(impl_->waiting_queue_)
37 Объявляет — bool more_handlers = impl_->locked_ = !impl_->ready_queue_.empty();
38 Вызывает impl_->mutex_.unlock()
40 Если (more_handlers)
41   Вызывает owner_->post_immediate_completion(impl_, true)
```

<a id="sym-1614212"></a>

## boost::asio::detail::strand_service::strand_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_service.ipp, строка 45 · function

```
boost::asio::detail::strand_service::strand_service(boost::asio::io_context & io_context)
```

AST · строки 45–52

```
46 Инициализирует — : boost::asio::detail::service_base<strand_service>(io_context), io_context_(io_context), io_context_impl_(boost::asio::use_service<io_context_impl>(io_context)), mutex_(), salt_(0)
51 Пустое тело функции.
```

<a id="sym-1614213"></a>

## boost::asio::detail::strand_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_service.ipp, строка 54 · function

```
void boost::asio::detail::strand_service::shutdown()
```

AST · строки 54–68

```
56 Объявляет — op_queue<operation> ops;
58 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
60 Цикл — for (std::size_t i = 0; i < num_implementations; ++i)
62   Если (strand_impl* impl = implementations_[i].get())
64     Вызывает ops.push(impl->waiting_queue_)
65     Вызывает ops.push(impl->ready_queue_)
```

<a id="sym-1614214"></a>

## boost::asio::detail::strand_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_service.ipp, строка 70 · function

```
void boost::asio::detail::strand_service::construct(strand_service::implementation_type & impl)
```

AST · строки 70–87

```
72 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
74 Объявляет — std::size_t salt = salt_++;
75 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_SEQUENTIAL_STRAND_ALLOCATION)
76   Объявляет — std::size_t index = salt;
77   Ветка препроцессора — #else // defined(BOOST_ASIO_ENABLE_SEQUENTIAL_STRAND_ALLOCATION)
78     Объявляет — std::size_t index = reinterpret_cast<std::size_t>(&impl);
79     Обновляет index операцией += с (reinterpret_cast<std::size_t>(&impl) >> 3)
80     Обновляет index операцией ^= с salt + 0x9e3779b9 + (index << 6) + (index >> 2)
82 Записывает в index значение index % num_implementations
84 Если (!implementations_[index].get())
85   Вызывает implementations_[index].reset(new strand_impl)
86 Записывает в impl значение implementations_[index].get()
```

<a id="sym-1614215"></a>

## boost::asio::detail::strand_service::running_in_this_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_service.ipp, строка 89 · function

```
bool boost::asio::detail::strand_service::running_in_this_thread(const implementation_type & impl) const
```

AST · строки 89–93

```
92 Возвращает call_stack<strand_impl>::contains(impl) != 0
```

<a id="sym-1614216"></a>

## boost::asio::detail::strand_service::on_dispatch_exit::~on_dispatch_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_service.ipp, строка 100 · function

```
boost::asio::detail::strand_service::on_dispatch_exit::~on_dispatch_exit()
```

AST · строки 100–109

```
102 Вызывает impl_->mutex_.lock()
103 Вызывает impl_->ready_queue_.push(impl_->waiting_queue_)
104 Объявляет — bool more_handlers = impl_->locked_ = !impl_->ready_queue_.empty();
105 Вызывает impl_->mutex_.unlock()
107 Если (more_handlers)
108   Вызывает io_context_impl_->post_immediate_completion(impl_, false)
```

<a id="sym-1614217"></a>

## boost::asio::detail::strand_service::do_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_service.ipp, строка 112 · function

```
void boost::asio::detail::strand_service::do_dispatch(implementation_type & impl,operation * op)
```

AST · строки 112–150

```
116 Объявляет — bool can_dispatch = io_context_impl_.can_dispatch();
117 Вызывает impl->mutex_.lock()
118 Если (can_dispatch && !impl->locked_)
121   Записывает в impl->locked_ значение true
122   Вызывает impl->mutex_.unlock()
125   Объявляет — call_stack<strand_impl>::context ctx(impl);
128   Объявляет — on_dispatch_exit on_exit = { &io_context_impl_, impl };
129   Операция — (void)on_exit
131   Вызывает op->complete(&io_context_impl_, boost::system::error_code(), 0)
132   Завершает вызов без значения
135 Если (impl->locked_)
138   Вызывает impl->waiting_queue_.push(op)
139   Вызывает impl->mutex_.unlock()
141 Иначе
145   Записывает в impl->locked_ значение true
146   Вызывает impl->mutex_.unlock()
147   Вызывает impl->ready_queue_.push(op)
148   Вызывает io_context_impl_.post_immediate_completion(impl, false)
```

<a id="sym-1614218"></a>

## boost::asio::detail::strand_service::do_post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_service.ipp, строка 152 · function

```
void boost::asio::detail::strand_service::do_post(implementation_type & impl,operation * op,bool is_continuation)
```

AST · строки 152–171

```
155 Вызывает impl->mutex_.lock()
156 Если (impl->locked_)
159   Вызывает impl->waiting_queue_.push(op)
160   Вызывает impl->mutex_.unlock()
162 Иначе
166   Записывает в impl->locked_ значение true
167   Вызывает impl->mutex_.unlock()
168   Вызывает impl->ready_queue_.push(op)
169   Вызывает io_context_impl_.post_immediate_completion(impl, is_continuation)
```

<a id="sym-1614219"></a>

## boost::asio::detail::strand_service::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/strand_service.ipp, строка 173 · function

```
void boost::asio::detail::strand_service::do_complete(void * owner,operation * base,const boost::system::error_code & ec,std::size_t)
```

AST · строки 173–196

```
176 Если (owner)
178   Объявляет — strand_impl* impl = static_cast<strand_impl*>(base);
181   Объявляет — call_stack<strand_impl>::context ctx(impl);
184   Объявляет — on_do_complete_exit on_exit;
185   Записывает в on_exit.owner_ значение static_cast<io_context_impl*>(owner)
186   Записывает в on_exit.impl_ значение impl
190   Цикл с условием — while (operation* o = impl->ready_queue_.front())
192     Вызывает impl->ready_queue_.pop()
193     Вызывает o->complete(owner, ec, 0)
```

<a id="sym-1614220"></a>

## boost::asio::detail::thread_context::top_of_thread_call_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/thread_context.ipp, строка 26 · function

```
thread_info_base * boost::asio::detail::thread_context::top_of_thread_call_stack()
```

Возвращает результат thread_call_stack::top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает thread_call_stack::top()
```

<a id="sym-1614221"></a>

## boost::asio::detail::do_throw_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/throw_error.ipp, строка 28 · function

```
void boost::asio::detail::do_throw_error(const boost::system::error_code & err BOOST_ASIO_SOURCE_LOCATION_PARAM)
```

AST с фрагментами · строки 28–34

```
32 Объявляет — boost::system::system_error e(err);
33 Фрагмент с неоднозначным синтаксисом — boost::asio::detail::throw_exception(e BOOST_ASIO_SOURCE_LOCATION_ARG)
33 Операция — ;
```

<a id="sym-1614222"></a>

## boost::asio::detail::do_throw_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/throw_error.ipp, строка 36 · function

```
void boost::asio::detail::do_throw_error(const boost::system::error_code & err,const char * location BOOST_ASIO_SOURCE_LOCATION_PARAM)
```

AST с фрагментами · строки 36–43

```
41 Объявляет — boost::system::system_error e(err, location);
42 Фрагмент с неоднозначным синтаксисом — boost::asio::detail::throw_exception(e BOOST_ASIO_SOURCE_LOCATION_ARG)
42 Операция — ;
```

<a id="sym-1614223"></a>

## boost::asio::detail::timer_queue::posix_time::ptime::timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_ptime.ipp, строка 32 · function

```
boost::asio::detail::timer_queue::posix_time::ptime::timer_queue()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1614224"></a>

## boost::asio::detail::timer_queue::posix_time::ptime::~timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_ptime.ipp, строка 36 · function

```
boost::asio::detail::timer_queue::posix_time::ptime::~timer_queue()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1614225"></a>

## boost::asio::detail::timer_queue::posix_time::ptime::enqueue_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_ptime.ipp, строка 40 · function

```
bool boost::asio::detail::timer_queue::posix_time::ptime::enqueue_timer(const time_type & time,per_timer_data & timer,wait_op * op)
```

Возвращает результат impl_.enqueue_timer с аргументами time, timer, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–44

```
43 Возвращает impl_.enqueue_timer(time, timer, op)
```

<a id="sym-1614226"></a>

## boost::asio::detail::timer_queue::posix_time::ptime::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_ptime.ipp, строка 46 · function

```
bool boost::asio::detail::timer_queue::posix_time::ptime::empty() const
```

Возвращает результат impl_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает impl_.empty()
```

<a id="sym-1614227"></a>

## boost::asio::detail::timer_queue::posix_time::ptime::wait_duration_msec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_ptime.ipp, строка 51 · function

```
long boost::asio::detail::timer_queue::posix_time::ptime::wait_duration_msec(long max_duration) const
```

Возвращает результат impl_.wait_duration_msec с аргументами max_duration. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–55

```
54 Возвращает impl_.wait_duration_msec(max_duration)
```

<a id="sym-1614228"></a>

## boost::asio::detail::timer_queue::posix_time::ptime::wait_duration_usec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_ptime.ipp, строка 57 · function

```
long boost::asio::detail::timer_queue::posix_time::ptime::wait_duration_usec(long max_duration) const
```

Возвращает результат impl_.wait_duration_usec с аргументами max_duration. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–61

```
60 Возвращает impl_.wait_duration_usec(max_duration)
```

<a id="sym-1614229"></a>

## boost::asio::detail::timer_queue::posix_time::ptime::get_ready_timers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_ptime.ipp, строка 63 · function

```
void boost::asio::detail::timer_queue::posix_time::ptime::get_ready_timers(op_queue<operation> & ops)
```

Передаёт управление impl_.get_ready_timers с аргументами ops. Сам вызов записан как отдельная инструкция.

AST · строки 63–67

```
66 Вызывает impl_.get_ready_timers(ops)
```

<a id="sym-1614230"></a>

## boost::asio::detail::timer_queue::posix_time::ptime::get_all_timers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_ptime.ipp, строка 69 · function

```
void boost::asio::detail::timer_queue::posix_time::ptime::get_all_timers(op_queue<operation> & ops)
```

Передаёт управление impl_.get_all_timers с аргументами ops. Сам вызов записан как отдельная инструкция.

AST · строки 69–73

```
72 Вызывает impl_.get_all_timers(ops)
```

<a id="sym-1614231"></a>

## boost::asio::detail::timer_queue::posix_time::ptime::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_ptime.ipp, строка 75 · function

```
std::size_t boost::asio::detail::timer_queue::posix_time::ptime::cancel_timer(per_timer_data & timer,op_queue<operation> & ops,std::size_t max_cancelled)
```

Возвращает результат impl_.cancel_timer с аргументами timer, ops, max_cancelled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–79

```
78 Возвращает impl_.cancel_timer(timer, ops, max_cancelled)
```

<a id="sym-1614232"></a>

## boost::asio::detail::timer_queue::posix_time::ptime::cancel_timer_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_ptime.ipp, строка 81 · function

```
void boost::asio::detail::timer_queue::posix_time::ptime::cancel_timer_by_key(per_timer_data * timer,op_queue<operation> & ops,void * cancellation_key)
```

Передаёт управление impl_.cancel_timer_by_key с аргументами timer, ops, cancellation_key. Сам вызов записан как отдельная инструкция.

AST · строки 81–85

```
84 Вызывает impl_.cancel_timer_by_key(timer, ops, cancellation_key)
```

<a id="sym-1614233"></a>

## boost::asio::detail::timer_queue::posix_time::ptime::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_ptime.ipp, строка 87 · function

```
void boost::asio::detail::timer_queue::posix_time::ptime::move_timer(per_timer_data & target,per_timer_data & source)
```

Передаёт управление impl_.move_timer с аргументами target, source. Сам вызов записан как отдельная инструкция.

AST · строки 87–91

```
90 Вызывает impl_.move_timer(target, source)
```

<a id="sym-1614234"></a>

## boost::asio::detail::timer_queue_set::timer_queue_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_set.ipp, строка 27 · function

```
boost::asio::detail::timer_queue_set::timer_queue_set()
```

AST · строки 27–30

```
28 Инициализирует — : first_(0)
29 Пустое тело функции.
```

<a id="sym-1614235"></a>

## boost::asio::detail::timer_queue_set::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_set.ipp, строка 32 · function

```
void boost::asio::detail::timer_queue_set::insert(timer_queue_base * q)
```

AST · строки 32–36

```
34 Записывает в q->next_ значение first_
35 Записывает в first_ значение q
```

<a id="sym-1614236"></a>

## boost::asio::detail::timer_queue_set::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_set.ipp, строка 38 · function

```
void boost::asio::detail::timer_queue_set::erase(timer_queue_base * q)
```

AST · строки 38–59

```
40 Если (first_)
42   Если (q == first_)
44     Записывает в first_ значение q->next_
45     Записывает в q->next_ значение 0
46     Завершает вызов без значения
49   Цикл — for (timer_queue_base* p = first_; p->next_; p = p->next_)
51     Если (p->next_ == q)
53       Записывает в p->next_ значение q->next_
54       Записывает в q->next_ значение 0
55       Завершает вызов без значения
```

<a id="sym-1614237"></a>

## boost::asio::detail::timer_queue_set::all_empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_set.ipp, строка 61 · function

```
bool boost::asio::detail::timer_queue_set::all_empty() const
```

AST · строки 61–67

```
63 Цикл — for (timer_queue_base* p = first_; p; p = p->next_)
64   Если (!p->empty())
65     Возвращает false
66 Возвращает true
```

<a id="sym-1614238"></a>

## boost::asio::detail::timer_queue_set::wait_duration_msec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_set.ipp, строка 69 · function

```
long boost::asio::detail::timer_queue_set::wait_duration_msec(long max_duration) const
```

AST · строки 69–75

```
71 Объявляет — long min_duration = max_duration;
72 Цикл — for (timer_queue_base* p = first_; p; p = p->next_)
73   Записывает в min_duration значение p->wait_duration_msec(min_duration)
74 Возвращает min_duration
```

<a id="sym-1614239"></a>

## boost::asio::detail::timer_queue_set::wait_duration_usec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_set.ipp, строка 77 · function

```
long boost::asio::detail::timer_queue_set::wait_duration_usec(long max_duration) const
```

AST · строки 77–83

```
79 Объявляет — long min_duration = max_duration;
80 Цикл — for (timer_queue_base* p = first_; p; p = p->next_)
81   Записывает в min_duration значение p->wait_duration_usec(min_duration)
82 Возвращает min_duration
```

<a id="sym-1614240"></a>

## boost::asio::detail::timer_queue_set::get_ready_timers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_set.ipp, строка 85 · function

```
void boost::asio::detail::timer_queue_set::get_ready_timers(op_queue<operation> & ops)
```

AST · строки 85–89

```
87 Цикл — for (timer_queue_base* p = first_; p; p = p->next_)
88   Вызывает p->get_ready_timers(ops)
```

<a id="sym-1614241"></a>

## boost::asio::detail::timer_queue_set::get_all_timers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/timer_queue_set.ipp, строка 91 · function

```
void boost::asio::detail::timer_queue_set::get_all_timers(op_queue<operation> & ops)
```

AST · строки 91–95

```
93 Цикл — for (timer_queue_base* p = first_; p; p = p->next_)
94   Вызывает p->get_all_timers(ops)
```

<a id="sym-1614242"></a>

## boost::asio::detail::win_event::win_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_event.ipp, строка 32 · function

```
boost::asio::detail::win_event::win_event()
```

AST · строки 32–62

```
33 Инициализирует — : state_(0)
35 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_APP)
36   Записывает в events_[0] значение ::CreateEventExW(0, 0, CREATE_EVENT_MANUAL_RESET, EVENT_ALL_ACCESS)
38   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS_APP)
39     Записывает в events_[0] значение ::CreateEventW(0, true, false, 0)
41 Если (!events_[0])
43   Объявляет — DWORD last_error = ::GetLastError();
44   Объявляет — boost::system::error_code ec(last_error, boost::asio::error::get_system_category());
46   Вызывает boost::asio::detail::throw_error(ec, "event")
49 Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_APP)
50   Записывает в events_[1] значение ::CreateEventExW(0, 0, 0, EVENT_ALL_ACCESS)
51   Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS_APP)
52     Записывает в events_[1] значение ::CreateEventW(0, false, false, 0)
54 Если (!events_[1])
56   Объявляет — DWORD last_error = ::GetLastError();
57   Вызывает ::CloseHandle(events_[0])
58   Объявляет — boost::system::error_code ec(last_error, boost::asio::error::get_system_category());
60   Вызывает boost::asio::detail::throw_error(ec, "event")
```

<a id="sym-1614243"></a>

## boost::asio::detail::win_event::~win_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_event.ipp, строка 64 · function

```
boost::asio::detail::win_event::~win_event()
```

AST · строки 64–68

```
66 Вызывает ::CloseHandle(events_[0])
67 Вызывает ::CloseHandle(events_[1])
```

<a id="sym-1614244"></a>

## boost::asio::detail::win_iocp_file_service::win_iocp_file_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_file_service.ipp, строка 33 · function

```
boost::asio::detail::win_iocp_file_service::win_iocp_file_service(execution_context & context)
```

AST · строки 33–45

```
35 Инициализирует — : execution_context_service_base<win_iocp_file_service>(context), handle_service_(context), nt_flush_buffers_file_ex_(0)
39 Если (FARPROC nt_flush_buffers_file_ex_ptr = ::GetProcAddress( ::GetModuleHandleA("NTDLL"), "NtFlushBuffersFileEx"))
42   Записывает в nt_flush_buffers_file_ex_ значение reinterpret_cast<nt_flush_buffers_file_ex_fn>( reinterpret_cast<void*>(nt_flush_buffers_file_ex_ptr))
```

<a id="sym-1614245"></a>

## boost::asio::detail::win_iocp_file_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_file_service.ipp, строка 47 · function

```
void boost::asio::detail::win_iocp_file_service::shutdown()
```

Передаёт управление handle_service_.shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает handle_service_.shutdown()
```

<a id="sym-1614246"></a>

## boost::asio::detail::win_iocp_file_service::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_file_service.ipp, строка 52 · function

```
boost::system::error_code boost::asio::detail::win_iocp_file_service::open(win_iocp_file_service::implementation_type & impl,const char * path,file_base::flags open_flags,boost::system::error_code & ec)
```

AST · строки 52–150

```
57 Если (is_open(impl))
59   Записывает в ec значение boost::asio::error::already_open
60   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
61   Возвращает ec
64 Объявляет — DWORD access = 0;
65 Если ((open_flags & file_base::read_only) != 0)
66   Записывает в access значение GENERIC_READ
67 Иначе
67   Если ((open_flags & file_base::write_only) != 0)
68     Записывает в access значение GENERIC_WRITE
69   Иначе
69     Если ((open_flags & file_base::read_write) != 0)
70       Записывает в access значение GENERIC_READ | GENERIC_WRITE
72 Объявляет — DWORD share = FILE_SHARE_READ | FILE_SHARE_WRITE;
74 Объявляет — DWORD disposition = 0;
75 Если ((open_flags & file_base::create) != 0)
77   Если ((open_flags & file_base::exclusive) != 0)
78     Записывает в disposition значение CREATE_NEW
79   Иначе
80     Записывает в disposition значение OPEN_ALWAYS
82 Иначе
84   Если ((open_flags & file_base::truncate) != 0)
85     Записывает в disposition значение TRUNCATE_EXISTING
86   Иначе
87     Записывает в disposition значение OPEN_EXISTING
90 Объявляет — DWORD flags = FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED;
91 Если (impl.is_stream_)
92   Обновляет flags операцией |= с FILE_FLAG_SEQUENTIAL_SCAN
93 Иначе
94   Обновляет flags операцией |= с FILE_FLAG_RANDOM_ACCESS
95 Если ((open_flags & file_base::sync_all_on_write) != 0)
96   Обновляет flags операцией |= с FILE_FLAG_WRITE_THROUGH
98 Записывает в impl.offset_ значение 0
99 Объявляет — HANDLE handle = ::CreateFileA(path, access, share, 0, disposition, flags, 0);
100 Если (handle != INVALID_HANDLE_VALUE)
102   Если (disposition == OPEN_ALWAYS)
104     Если ((open_flags & file_base::truncate) != 0)
106       Если (!::SetEndOfFile(handle))
108         Объявляет — DWORD last_error = ::GetLastError();
109         Вызывает ::CloseHandle(handle)
110         Вызывает ec.assign(last_error, boost::asio::error::get_system_category())
111         Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
112         Возвращает ec
116   Если (disposition == OPEN_ALWAYS || disposition == OPEN_EXISTING)
118     Если ((open_flags & file_base::append) != 0)
120       Объявляет — LARGE_INTEGER distance, new_offset;
121       Записывает в distance.QuadPart значение 0
122       Если (::SetFilePointerEx(handle, distance, &new_offset, FILE_END))
124         Записывает в impl.offset_ значение static_cast<uint64_t>(new_offset.QuadPart)
126       Иначе
128         Объявляет — DWORD last_error = ::GetLastError();
129         Вызывает ::CloseHandle(handle)
130         Вызывает ec.assign(last_error, boost::asio::error::get_system_category())
131         Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
132         Возвращает ec
137   Вызывает handle_service_.assign(impl, handle, ec)
138   Если (ec)
139     Вызывает ::CloseHandle(handle)
140   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
141   Возвращает ec
143 Иначе
145   Объявляет — DWORD last_error = ::GetLastError();
146   Вызывает ec.assign(last_error, boost::asio::error::get_system_category())
147   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
148   Возвращает ec
```

<a id="sym-1614247"></a>

## boost::asio::detail::win_iocp_file_service::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_file_service.ipp, строка 152 · function

```
uint64_t boost::asio::detail::win_iocp_file_service::size(const win_iocp_file_service::implementation_type & impl,boost::system::error_code & ec) const
```

AST · строки 152–169

```
156 Объявляет — LARGE_INTEGER result;
157 Если (::GetFileSizeEx(native_handle(impl), &result))
159   Вызывает boost::asio::error::clear(ec)
160   Возвращает static_cast<uint64_t>(result.QuadPart)
162 Иначе
164   Объявляет — DWORD last_error = ::GetLastError();
165   Вызывает ec.assign(last_error, boost::asio::error::get_system_category())
166   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
167   Возвращает 0
```

<a id="sym-1614248"></a>

## boost::asio::detail::win_iocp_file_service::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_file_service.ipp, строка 171 · function

```
boost::system::error_code boost::asio::detail::win_iocp_file_service::resize(win_iocp_file_service::implementation_type & impl,uint64_t n,boost::system::error_code & ec)
```

AST · строки 171–203

```
175 Объявляет — LARGE_INTEGER distance;
176 Записывает в distance.QuadPart значение n
177 Если (::SetFilePointerEx(native_handle(impl), distance, 0, FILE_BEGIN))
179   Объявляет — BOOL result = ::SetEndOfFile(native_handle(impl));
180   Объявляет — DWORD last_error = ::GetLastError();
182   Записывает в distance.QuadPart значение static_cast<LONGLONG>(impl.offset_)
183   Если (!::SetFilePointerEx(native_handle(impl), distance, 0, FILE_BEGIN))
185     Записывает в result значение FALSE
186     Записывает в last_error значение ::GetLastError()
189   Если (result)
190     Вызывает boost::asio::error::clear(ec)
191   Иначе
192     Вызывает ec.assign(last_error, boost::asio::error::get_system_category())
193   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
194   Возвращает ec
196 Иначе
198   Объявляет — DWORD last_error = ::GetLastError();
199   Вызывает ec.assign(last_error, boost::asio::error::get_system_category())
200   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
201   Возвращает ec
```

<a id="sym-1614249"></a>

## boost::asio::detail::win_iocp_file_service::sync_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_file_service.ipp, строка 205 · function

```
boost::system::error_code boost::asio::detail::win_iocp_file_service::sync_all(win_iocp_file_service::implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 205–222

```
209 Объявляет — BOOL result = ::FlushFileBuffers(native_handle(impl));
210 Если (result)
212   Вызывает boost::asio::error::clear(ec)
213   Возвращает ec
215 Иначе
217   Объявляет — DWORD last_error = ::GetLastError();
218   Вызывает ec.assign(last_error, boost::asio::error::get_system_category())
219   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
220   Возвращает ec
```

<a id="sym-1614250"></a>

## boost::asio::detail::win_iocp_file_service::sync_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_file_service.ipp, строка 224 · function

```
boost::system::error_code boost::asio::detail::win_iocp_file_service::sync_data(win_iocp_file_service::implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 224–239

```
228 Если (nt_flush_buffers_file_ex_)
230   Объявляет — io_status_block status = {};
231   Если (!nt_flush_buffers_file_ex_(native_handle(impl), flush_flags_file_data_sync_only, 0, 0, &status))
234     Вызывает boost::asio::error::clear(ec)
235     Возвращает ec
238 Возвращает sync_all(impl, ec)
```

<a id="sym-1614251"></a>

## boost::asio::detail::win_iocp_file_service::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_file_service.ipp, строка 241 · function

```
uint64_t boost::asio::detail::win_iocp_file_service::seek(win_iocp_file_service::implementation_type & impl,int64_t offset,file_base::seek_basis whence,boost::system::error_code & ec)
```

AST · строки 241–279

```
245 Объявляет — DWORD method;
246 Выбор ветви — switch (whence)
248   Ветка file_base::seek_set
249     Записывает в method значение FILE_BEGIN
250     Выходит из ближайшего цикла или switch — break;
251   Ветка file_base::seek_cur
252     Записывает в method значение FILE_BEGIN
253     Записывает в offset значение static_cast<int64_t>(impl.offset_) + offset
254     Выходит из ближайшего цикла или switch — break;
255   Ветка file_base::seek_end
256     Записывает в method значение FILE_END
257     Выходит из ближайшего цикла или switch — break;
258   Ветка default
259     Записывает в ec значение boost::asio::error::invalid_argument
260     Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
261     Возвращает 0
264 Объявляет — LARGE_INTEGER distance, new_offset;
265 Записывает в distance.QuadPart значение offset
266 Если (::SetFilePointerEx(native_handle(impl), distance, &new_offset, method))
268   Записывает в impl.offset_ значение new_offset.QuadPart
269   Вызывает boost::asio::error::clear(ec)
270   Возвращает impl.offset_
272 Иначе
274   Объявляет — DWORD last_error = ::GetLastError();
275   Вызывает ec.assign(last_error, boost::asio::error::get_system_category())
276   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
277   Возвращает 0
```

<a id="sym-1614252"></a>

## boost::asio::detail::win_iocp_handle_service::overlapped_wrapper::overlapped_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 35 · function

```
boost::asio::detail::win_iocp_handle_service::overlapped_wrapper::overlapped_wrapper(boost::system::error_code & ec)
```

AST · строки 35–58

```
37 Записывает в Internal значение 0
38 Записывает в InternalHigh значение 0
39 Записывает в Offset значение 0
40 Записывает в OffsetHigh значение 0
43 Записывает в hEvent значение ::CreateEventW(0, TRUE, FALSE, 0)
44 Если (hEvent)
49   Объявляет — DWORD_PTR tmp = reinterpret_cast<DWORD_PTR>(hEvent);
50   Записывает в hEvent значение reinterpret_cast<HANDLE>(tmp | 1)
52 Иначе
54   Объявляет — DWORD last_error = ::GetLastError();
55   Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
```

<a id="sym-1614253"></a>

## boost::asio::detail::win_iocp_handle_service::overlapped_wrapper::~overlapped_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 60 · function

```
boost::asio::detail::win_iocp_handle_service::overlapped_wrapper::~overlapped_wrapper()
```

AST · строки 60–66

```
62 Если (hEvent)
64   Вызывает ::CloseHandle(hEvent)
```

<a id="sym-1614254"></a>

## boost::asio::detail::win_iocp_handle_service::win_iocp_handle_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 69 · function

```
boost::asio::detail::win_iocp_handle_service::win_iocp_handle_service(execution_context & context)
```

AST · строки 69–76

```
70 Инициализирует — : execution_context_service_base<win_iocp_handle_service>(context), iocp_service_(boost::asio::use_service<win_iocp_io_context>(context)), nt_set_info_(0), mutex_(), impl_list_(0)
75 Пустое тело функции.
```

<a id="sym-1614255"></a>

## boost::asio::detail::win_iocp_handle_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 78 · function

```
void boost::asio::detail::win_iocp_handle_service::shutdown()
```

AST · строки 78–88

```
81 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
82 Объявляет — implementation_type* impl = impl_list_;
83 Цикл с условием — while (impl)
85   Вызывает close_for_destruction(*impl)
86   Записывает в impl значение impl->next_
```

<a id="sym-1614256"></a>

## boost::asio::detail::win_iocp_handle_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 90 · function

```
void boost::asio::detail::win_iocp_handle_service::construct(win_iocp_handle_service::implementation_type & impl)
```

AST · строки 90–103

```
93 Записывает в impl.handle_ значение INVALID_HANDLE_VALUE
94 Записывает в impl.safe_cancellation_thread_id_ значение 0
97 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
98 Записывает в impl.next_ значение impl_list_
99 Записывает в impl.prev_ значение 0
100 Если (impl_list_)
101   Записывает в impl_list_->prev_ значение &impl
102 Записывает в impl_list_ значение &impl
```

<a id="sym-1614257"></a>

## boost::asio::detail::win_iocp_handle_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 105 · function

```
void boost::asio::detail::win_iocp_handle_service::move_construct(win_iocp_handle_service::implementation_type & impl,win_iocp_handle_service::implementation_type & other_impl)
```

AST · строки 105–122

```
109 Записывает в impl.handle_ значение other_impl.handle_
110 Записывает в other_impl.handle_ значение INVALID_HANDLE_VALUE
112 Записывает в impl.safe_cancellation_thread_id_ значение other_impl.safe_cancellation_thread_id_
113 Записывает в other_impl.safe_cancellation_thread_id_ значение 0
116 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
117 Записывает в impl.next_ значение impl_list_
118 Записывает в impl.prev_ значение 0
119 Если (impl_list_)
120   Записывает в impl_list_->prev_ значение &impl
121 Записывает в impl_list_ значение &impl
```

<a id="sym-1614258"></a>

## boost::asio::detail::win_iocp_handle_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 124 · function

```
void boost::asio::detail::win_iocp_handle_service::move_assign(win_iocp_handle_service::implementation_type & impl,win_iocp_handle_service & other_service,win_iocp_handle_service::implementation_type & other_impl)
```

AST · строки 124–161

```
129 Вызывает close_for_destruction(impl)
131 Если (this != &other_service)
134   Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
135   Если (impl_list_ == &impl)
136     Записывает в impl_list_ значение impl.next_
137   Если (impl.prev_)
138     Записывает в impl.prev_->next_ значение impl.next_
139   Если (impl.next_)
140     Записывает в impl.next_->prev_ значение impl.prev_
141   Записывает в impl.next_ значение 0
142   Записывает в impl.prev_ значение 0
145 Записывает в impl.handle_ значение other_impl.handle_
146 Записывает в other_impl.handle_ значение INVALID_HANDLE_VALUE
148 Записывает в impl.safe_cancellation_thread_id_ значение other_impl.safe_cancellation_thread_id_
149 Записывает в other_impl.safe_cancellation_thread_id_ значение 0
151 Если (this != &other_service)
154   Объявляет — boost::asio::detail::mutex::scoped_lock lock(other_service.mutex_);
155   Записывает в impl.next_ значение other_service.impl_list_
156   Записывает в impl.prev_ значение 0
157   Если (other_service.impl_list_)
158     Записывает в other_service.impl_list_->prev_ значение &impl
159   Записывает в other_service.impl_list_ значение &impl
```

<a id="sym-1614259"></a>

## boost::asio::detail::win_iocp_handle_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 163 · function

```
void boost::asio::detail::win_iocp_handle_service::destroy(win_iocp_handle_service::implementation_type & impl)
```

AST · строки 163–178

```
166 Вызывает close_for_destruction(impl)
169 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
170 Если (impl_list_ == &impl)
171   Записывает в impl_list_ значение impl.next_
172 Если (impl.prev_)
173   Записывает в impl.prev_->next_ значение impl.next_
174 Если (impl.next_)
175   Записывает в impl.next_->prev_ значение impl.prev_
176 Записывает в impl.next_ значение 0
177 Записывает в impl.prev_ значение 0
```

<a id="sym-1614260"></a>

## boost::asio::detail::win_iocp_handle_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 180 · function

```
boost::system::error_code boost::asio::detail::win_iocp_handle_service::assign(win_iocp_handle_service::implementation_type & impl,const native_handle_type & handle,boost::system::error_code & ec)
```

AST · строки 180–200

```
184 Если (is_open(impl))
186   Записывает в ec значение boost::asio::error::already_open
187   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
188   Возвращает ec
191 Если (iocp_service_.register_handle(handle, ec))
193   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
194   Возвращает ec
197 Записывает в impl.handle_ значение handle
198 Записывает в ec значение boost::system::error_code()
199 Возвращает ec
```

<a id="sym-1614261"></a>

## boost::asio::detail::win_iocp_handle_service::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 202 · function

```
boost::system::error_code boost::asio::detail::win_iocp_handle_service::close(win_iocp_handle_service::implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 202–232

```
206 Если (is_open(impl))
208   Вызывает BOOST_ASIO_HANDLER_OPERATION((iocp_service_.context(), "handle", &impl, reinterpret_cast<uintmax_t>(impl.handle_), "close"))
211   Если (!::CloseHandle(impl.handle_))
213     Объявляет — DWORD last_error = ::GetLastError();
214     Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
217   Иначе
219     Записывает в ec значение boost::system::error_code()
222   Записывает в impl.handle_ значение INVALID_HANDLE_VALUE
223   Записывает в impl.safe_cancellation_thread_id_ значение 0
225 Иначе
227   Записывает в ec значение boost::system::error_code()
230 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
231 Возвращает ec
```

<a id="sym-1614262"></a>

## boost::asio::detail::win_iocp_handle_service::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 234 · function

```
win_iocp_handle_service::native_handle_type boost::asio::detail::win_iocp_handle_service::release(win_iocp_handle_service::implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 234–269

```
238 Если (!is_open(impl))
239   Возвращает INVALID_HANDLE_VALUE
241 Вызывает cancel(impl, ec)
242 Если (ec)
244   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
245   Возвращает INVALID_HANDLE_VALUE
248 Объявляет — nt_set_info_fn fn = get_nt_set_info();
249 Если (fn == 0)
251   Записывает в ec значение boost::asio::error::operation_not_supported
252   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
253   Возвращает INVALID_HANDLE_VALUE
256 Объявляет — ULONG_PTR iosb[2] = { 0, 0 };
257 Объявляет — void* info[2] = { 0, 0 };
258 Если (fn(impl.handle_, iosb, &info, sizeof(info), 61 /* FileReplaceCompletionInformation */))
261   Записывает в ec значение boost::asio::error::operation_not_supported
262   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
263   Возвращает INVALID_HANDLE_VALUE
266 Объявляет — native_handle_type tmp = impl.handle_;
267 Записывает в impl.handle_ значение INVALID_HANDLE_VALUE
268 Возвращает tmp
```

<a id="sym-1614263"></a>

## boost::asio::detail::win_iocp_handle_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 271 · function

```
boost::system::error_code boost::asio::detail::win_iocp_handle_service::cancel(win_iocp_handle_service::implementation_type & impl,boost::system::error_code & ec)
```

AST с фрагментами · строки 271–342

```
275 Если (!is_open(impl))
277   Записывает в ec значение boost::asio::error::bad_descriptor
278   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
279   Возвращает ec
282 Вызывает BOOST_ASIO_HANDLER_OPERATION((iocp_service_.context(), "handle", &impl, reinterpret_cast<uintmax_t>(impl.handle_), "cancel"))
285 Если (FARPROC cancel_io_ex_ptr = ::GetProcAddress( ::GetModuleHandleA("KERNEL32"), "CancelIoEx"))
289   Операция — typedef BOOL (WINAPI* cancel_io_ex_t)(HANDLE, LPOVERLAPPED);
290   Объявляет — cancel_io_ex_t cancel_io_ex = reinterpret_cast<cancel_io_ex_t>( reinterpret_cast<void*>(cancel_io_ex_ptr));
292   Если (!cancel_io_ex(impl.handle_, 0))
294     Объявляет — DWORD last_error = ::GetLastError();
295     Если (last_error == ERROR_NOT_FOUND)
300       Записывает в ec значение boost::system::error_code()
302     Иначе
304       Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
308   Иначе
310     Записывает в ec значение boost::system::error_code()
313 Иначе
313   Если (impl.safe_cancellation_thread_id_ == 0)
316     Записывает в ec значение boost::system::error_code()
318   Иначе
318     Если (impl.safe_cancellation_thread_id_ == ::GetCurrentThreadId())
322       Если (!::CancelIo(impl.handle_))
324         Объявляет — DWORD last_error = ::GetLastError();
325         Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
328       Иначе
330         Записывает в ec значение boost::system::error_code()
333     Иначе
337       Записывает в ec значение boost::asio::error::operation_not_supported
340 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
341 Возвращает ec
```

<a id="sym-1614264"></a>

## boost::asio::detail::win_iocp_handle_service::do_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 344 · function

```
size_t boost::asio::detail::win_iocp_handle_service::do_write(win_iocp_handle_service::implementation_type & impl,uint64_t offset,const boost::asio::const_buffer & buffer,boost::system::error_code & ec)
```

AST · строки 344–401

```
348 Если (!is_open(impl))
350   Записывает в ec значение boost::asio::error::bad_descriptor
351   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
352   Возвращает 0
356 Если (buffer.size() == 0)
358   Записывает в ec значение boost::system::error_code()
359   Возвращает 0
362 Объявляет — overlapped_wrapper overlapped(ec);
363 Если (ec)
365   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
366   Возвращает 0
370 Записывает в overlapped.Offset значение offset & 0xFFFFFFFF
371 Записывает в overlapped.OffsetHigh значение (offset >> 32) & 0xFFFFFFFF
372 Объявляет — BOOL ok = ::WriteFile(impl.handle_, buffer.data(), static_cast<DWORD>(buffer.size()), 0, &overlapped);
374 Если (!ok)
376   Объявляет — DWORD last_error = ::GetLastError();
377   Если (last_error != ERROR_IO_PENDING)
379     Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
381     Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
382     Возвращает 0
387 Объявляет — DWORD bytes_transferred = 0;
388 Записывает в ok значение ::GetOverlappedResult(impl.handle_, &overlapped, &bytes_transferred, TRUE)
390 Если (!ok)
392   Объявляет — DWORD last_error = ::GetLastError();
393   Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
395   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
396   Возвращает 0
399 Записывает в ec значение boost::system::error_code()
400 Возвращает bytes_transferred
```

<a id="sym-1614265"></a>

## boost::asio::detail::win_iocp_handle_service::start_write_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 403 · function

```
void boost::asio::detail::win_iocp_handle_service::start_write_op(win_iocp_handle_service::implementation_type & impl,uint64_t offset,const boost::asio::const_buffer & buffer,operation * op)
```

AST · строки 403–438

```
407 Вызывает update_cancellation_thread_id(impl)
408 Вызывает iocp_service_.work_started()
410 Если (!is_open(impl))
412   Вызывает iocp_service_.on_completion(op, boost::asio::error::bad_descriptor)
414 Иначе
414   Если (buffer.size() == 0)
417     Вызывает iocp_service_.on_completion(op)
419   Иначе
421     Объявляет — DWORD bytes_transferred = 0;
422     Записывает в op->Offset значение offset & 0xFFFFFFFF
423     Записывает в op->OffsetHigh значение (offset >> 32) & 0xFFFFFFFF
424     Объявляет — BOOL ok = ::WriteFile(impl.handle_, buffer.data(), static_cast<DWORD>(buffer.size()), &bytes_transferred, op);
427     Объявляет — DWORD last_error = ::GetLastError();
428     Если (!ok && last_error != ERROR_IO_PENDING && last_error != ERROR_MORE_DATA)
431       Вызывает iocp_service_.on_completion(op, last_error, bytes_transferred)
433     Иначе
435       Вызывает iocp_service_.on_pending(op)
```

<a id="sym-1614266"></a>

## boost::asio::detail::win_iocp_handle_service::do_read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 440 · function

```
size_t boost::asio::detail::win_iocp_handle_service::do_read(win_iocp_handle_service::implementation_type & impl,uint64_t offset,const boost::asio::mutable_buffer & buffer,boost::system::error_code & ec)
```

AST · строки 440–511

```
444 Если (!is_open(impl))
446   Записывает в ec значение boost::asio::error::bad_descriptor
447   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
448   Возвращает 0
452 Если (buffer.size() == 0)
454   Записывает в ec значение boost::system::error_code()
455   Возвращает 0
458 Объявляет — overlapped_wrapper overlapped(ec);
459 Если (ec)
461   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
462   Возвращает 0
466 Записывает в overlapped.Offset значение offset & 0xFFFFFFFF
467 Записывает в overlapped.OffsetHigh значение (offset >> 32) & 0xFFFFFFFF
468 Объявляет — BOOL ok = ::ReadFile(impl.handle_, buffer.data(), static_cast<DWORD>(buffer.size()), 0, &overlapped);
470 Если (!ok)
472   Объявляет — DWORD last_error = ::GetLastError();
473   Если (last_error != ERROR_IO_PENDING && last_error != ERROR_MORE_DATA)
475     Если (last_error == ERROR_HANDLE_EOF)
477       Записывает в ec значение boost::asio::error::eof
479     Иначе
481       Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
484     Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
485     Возвращает 0
490 Объявляет — DWORD bytes_transferred = 0;
491 Записывает в ok значение ::GetOverlappedResult(impl.handle_, &overlapped, &bytes_transferred, TRUE)
493 Если (!ok)
495   Объявляет — DWORD last_error = ::GetLastError();
496   Если (last_error == ERROR_HANDLE_EOF)
498     Записывает в ec значение boost::asio::error::eof
500   Иначе
502     Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
505   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
506   Возвращает (last_error == ERROR_MORE_DATA) ? bytes_transferred : 0
509 Записывает в ec значение boost::system::error_code()
510 Возвращает bytes_transferred
```

<a id="sym-1614267"></a>

## boost::asio::detail::win_iocp_handle_service::start_read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 513 · function

```
void boost::asio::detail::win_iocp_handle_service::start_read_op(win_iocp_handle_service::implementation_type & impl,uint64_t offset,const boost::asio::mutable_buffer & buffer,operation * op)
```

AST · строки 513–548

```
517 Вызывает update_cancellation_thread_id(impl)
518 Вызывает iocp_service_.work_started()
520 Если (!is_open(impl))
522   Вызывает iocp_service_.on_completion(op, boost::asio::error::bad_descriptor)
524 Иначе
524   Если (buffer.size() == 0)
527     Вызывает iocp_service_.on_completion(op)
529   Иначе
531     Объявляет — DWORD bytes_transferred = 0;
532     Записывает в op->Offset значение offset & 0xFFFFFFFF
533     Записывает в op->OffsetHigh значение (offset >> 32) & 0xFFFFFFFF
534     Объявляет — BOOL ok = ::ReadFile(impl.handle_, buffer.data(), static_cast<DWORD>(buffer.size()), &bytes_transferred, op);
537     Объявляет — DWORD last_error = ::GetLastError();
538     Если (!ok && last_error != ERROR_IO_PENDING && last_error != ERROR_MORE_DATA)
541       Вызывает iocp_service_.on_completion(op, last_error, bytes_transferred)
543     Иначе
545       Вызывает iocp_service_.on_pending(op)
```

<a id="sym-1614268"></a>

## boost::asio::detail::win_iocp_handle_service::update_cancellation_thread_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 550 · function

```
void boost::asio::detail::win_iocp_handle_service::update_cancellation_thread_id(win_iocp_handle_service::implementation_type & impl)
```

AST · строки 550–557

```
553 Если (impl.safe_cancellation_thread_id_ == 0)
554   Записывает в impl.safe_cancellation_thread_id_ значение ::GetCurrentThreadId()
555 Иначе
555   Если (impl.safe_cancellation_thread_id_ != ::GetCurrentThreadId())
556     Записывает в impl.safe_cancellation_thread_id_ значение ~DWORD(0)
```

<a id="sym-1614269"></a>

## boost::asio::detail::win_iocp_handle_service::close_for_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 559 · function

```
void boost::asio::detail::win_iocp_handle_service::close_for_destruction(implementation_type & impl)
```

AST · строки 559–570

```
561 Если (is_open(impl))
563   Вызывает BOOST_ASIO_HANDLER_OPERATION((iocp_service_.context(), "handle", &impl, reinterpret_cast<uintmax_t>(impl.handle_), "close"))
566   Вызывает ::CloseHandle(impl.handle_)
567   Записывает в impl.handle_ значение INVALID_HANDLE_VALUE
568   Записывает в impl.safe_cancellation_thread_id_ значение 0
```

<a id="sym-1614270"></a>

## boost::asio::detail::win_iocp_handle_service::get_nt_set_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 573 · function

```
win_iocp_handle_service::nt_set_info_fn boost::asio::detail::win_iocp_handle_service::get_nt_set_info()
```

AST · строки 573–588

```
575 Объявляет — void* ptr = interlocked_compare_exchange_pointer(&nt_set_info_, 0, 0);
576 Если (!ptr)
578   Если (HMODULE h = ::GetModuleHandleA("NTDLL.DLL"))
579     Записывает в ptr значение reinterpret_cast<void*>(GetProcAddress(h, "NtSetInformationFile"))
584   Вызывает interlocked_exchange_pointer(&nt_set_info_, ptr ? ptr : this)
587 Возвращает reinterpret_cast<nt_set_info_fn>(ptr == this ? 0 : ptr)
```

<a id="sym-1614271"></a>

## boost::asio::detail::win_iocp_handle_service::interlocked_compare_exchange_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 590 · function

```
void * boost::asio::detail::win_iocp_handle_service::interlocked_compare_exchange_pointer(void ** dest,void * exch,void * cmp)
```

AST · строки 590–600

```
593 Ветка препроцессора — #if defined(_M_IX86)
594   Возвращает reinterpret_cast<void*>(InterlockedCompareExchange( reinterpret_cast<PLONG>(dest), reinterpret_cast<LONG>(exch), reinterpret_cast<LONG>(cmp)))
597   Ветка препроцессора — #else
598     Возвращает InterlockedCompareExchangePointer(dest, exch, cmp)
```

<a id="sym-1614272"></a>

## boost::asio::detail::win_iocp_handle_service::interlocked_exchange_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_handle_service.ipp, строка 602 · function

```
void * boost::asio::detail::win_iocp_handle_service::interlocked_exchange_pointer(void ** dest,void * val)
```

AST · строки 602–611

```
605 Ветка препроцессора — #if defined(_M_IX86)
606   Возвращает reinterpret_cast<void*>(InterlockedExchange( reinterpret_cast<PLONG>(dest), reinterpret_cast<LONG>(val)))
608   Ветка препроцессора — #else
609     Возвращает InterlockedExchangePointer(dest, val)
```

<a id="sym-1614273"></a>

## boost::asio::detail::win_iocp_io_context::add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.hpp, строка 34 · function

```
void boost::asio::detail::win_iocp_io_context::add_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_add_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 34–38

```
37 Вызывает do_add_timer_queue(queue)
```

<a id="sym-1614274"></a>

## boost::asio::detail::win_iocp_io_context::remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.hpp, строка 41 · function

```
void boost::asio::detail::win_iocp_io_context::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_remove_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 41–45

```
44 Вызывает do_remove_timer_queue(queue)
```

<a id="sym-1614275"></a>

## boost::asio::detail::win_iocp_io_context::schedule_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.hpp, строка 48 · function

```
void boost::asio::detail::win_iocp_io_context::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

AST · строки 48–65

```
53 Если (::InterlockedExchangeAdd(&shutdown_, 0) != 0)
55   Вызывает post_immediate_completion(op, false)
56   Завершает вызов без значения
59 Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
61 Объявляет — bool earliest = queue.enqueue_timer(time, timer, op);
62 Вызывает work_started()
63 Если (earliest)
64   Вызывает update_timeout()
```

<a id="sym-1614276"></a>

## boost::asio::detail::win_iocp_io_context::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.hpp, строка 68 · function

```
std::size_t boost::asio::detail::win_iocp_io_context::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled)
```

AST · строки 68–82

```
73 Если (::InterlockedExchangeAdd(&shutdown_, 0) != 0)
74   Возвращает 0
76 Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
77 Объявляет — op_queue<win_iocp_operation> ops;
78 Объявляет — std::size_t n = queue.cancel_timer(timer, ops, max_cancelled);
79 Вызывает lock.unlock()
80 Вызывает post_deferred_completions(ops)
81 Возвращает n
```

<a id="sym-1614277"></a>

## boost::asio::detail::win_iocp_io_context::cancel_timer_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.hpp, строка 85 · function

```
void boost::asio::detail::win_iocp_io_context::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

AST · строки 85–98

```
90 Если (::InterlockedExchangeAdd(&shutdown_, 0) != 0)
91   Завершает вызов без значения
93 Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
94 Объявляет — op_queue<win_iocp_operation> ops;
95 Вызывает queue.cancel_timer_by_key(timer, ops, cancellation_key)
96 Вызывает lock.unlock()
97 Вызывает post_deferred_completions(ops)
```

<a id="sym-1614278"></a>

## boost::asio::detail::win_iocp_io_context::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.hpp, строка 101 · function

```
void boost::asio::detail::win_iocp_io_context::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & to,typename timer_queue<Time_Traits>::per_timer_data & from)
```

AST · строки 101–111

```
105 Объявляет — boost::asio::detail::mutex::scoped_lock lock(dispatch_mutex_);
106 Объявляет — op_queue<operation> ops;
107 Вызывает queue.cancel_timer(to, ops)
108 Вызывает queue.move_timer(to, from)
109 Вызывает lock.unlock()
110 Вызывает post_deferred_completions(ops)
```

<a id="sym-1614279"></a>

## boost::asio::detail::win_iocp_io_context::thread_function::thread_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 39 · function

```
boost::asio::detail::win_iocp_io_context::thread_function::thread_function(win_iocp_io_context * s)
```

AST · строки 39–42

```
40 Инициализирует — : this_(s)
41 Пустое тело функции.
```

<a id="sym-1614280"></a>

## boost::asio::detail::win_iocp_io_context::thread_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 44 · function

```
void boost::asio::detail::win_iocp_io_context::thread_function::operator ()()
```

AST · строки 44–48

```
46 Объявляет — boost::system::error_code ec;
47 Вызывает this_->run(ec)
```

<a id="sym-1614281"></a>

## boost::asio::detail::win_iocp_io_context::work_finished_on_block_exit::~work_finished_on_block_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 55 · function

```
boost::asio::detail::win_iocp_io_context::work_finished_on_block_exit::~work_finished_on_block_exit()
```

Передаёт управление io_context_->work_finished без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает io_context_->work_finished()
```

<a id="sym-1614282"></a>

## boost::asio::detail::win_iocp_io_context::timer_thread_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 65 · function

```
void boost::asio::detail::win_iocp_io_context::timer_thread_function::operator ()()
```

AST · строки 65–77

```
67 Цикл с условием — while (::InterlockedExchangeAdd(&io_context_->shutdown_, 0) == 0)
69   Если (::WaitForSingleObject(io_context_->waitable_timer_.handle, INFINITE) == WAIT_OBJECT_0)
72     Вызывает ::InterlockedExchange(&io_context_->dispatch_required_, 1)
73     Вызывает ::PostQueuedCompletionStatus(io_context_->iocp_.handle, 0, wake_for_dispatch, 0)
```

<a id="sym-1614283"></a>

## boost::asio::detail::win_iocp_io_context::win_iocp_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 82 · function

```
boost::asio::detail::win_iocp_io_context::win_iocp_io_context(boost::asio::execution_context & ctx,bool own_thread)
```

AST · строки 82–112

```
84 Инициализирует — : execution_context_service_base<win_iocp_io_context>(ctx), iocp_(), outstanding_work_(0), stopped_(0), stop_event_posted_(0), shutdown_(0), gqcs_timeout_(get_gqcs_timeout()), dispatch_required_(0), concurrency_hint_(config(ctx).get("scheduler", "concurrency_hint", -1))
94 Операция — BOOST_ASIO_HANDLER_TRACKING_INIT
96 Записывает в iocp_.handle значение ::CreateIoCompletionPort(INVALID_HANDLE_VALUE, 0, 0, static_cast<DWORD>(concurrency_hint_ >= 0 ? concurrency_hint_ : DWORD(~0)))
99 Если (!iocp_.handle)
101   Объявляет — DWORD last_error = ::GetLastError();
102   Объявляет — boost::system::error_code ec(last_error, boost::asio::error::get_system_category());
104   Вызывает boost::asio::detail::throw_error(ec, "iocp")
107 Если (own_thread)
109   Вызывает ::InterlockedIncrement(&outstanding_work_)
110   Вызывает thread_.reset(new boost::asio::detail::thread(thread_function(this)))
```

<a id="sym-1614284"></a>

## boost::asio::detail::win_iocp_io_context::~win_iocp_io_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 114 · function

```
boost::asio::detail::win_iocp_io_context::~win_iocp_io_context()
```

AST · строки 114–122

```
116 Если (thread_.get())
118   Вызывает stop()
119   Вызывает thread_->join()
120   Вызывает thread_.reset()
```

<a id="sym-1614285"></a>

## boost::asio::detail::win_iocp_io_context::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 124 · function

```
void boost::asio::detail::win_iocp_io_context::shutdown()
```

AST · строки 124–177

```
126 Вызывает ::InterlockedExchange(&shutdown_, 1)
128 Если (timer_thread_.get())
130   Объявляет — LARGE_INTEGER timeout;
131   Записывает в timeout.QuadPart значение 1
132   Вызывает ::SetWaitableTimer(waitable_timer_.handle, &timeout, 1, 0, 0, FALSE)
135 Если (thread_.get())
137   Вызывает stop()
138   Вызывает thread_->join()
139   Вызывает thread_.reset()
140   Вызывает ::InterlockedDecrement(&outstanding_work_)
143 Цикл с условием — while (::InterlockedExchangeAdd(&outstanding_work_, 0) > 0)
145   Объявляет — op_queue<win_iocp_operation> ops;
146   Вызывает timer_queues_.get_all_timers(ops)
147   Вызывает ops.push(completed_ops_)
148   Если (!ops.empty())
150     Цикл с условием — while (win_iocp_operation* op = ops.front())
152       Вызывает ops.pop()
153       Вызывает ::InterlockedDecrement(&outstanding_work_)
154       Вызывает op->destroy()
157   Иначе
159     Объявляет — DWORD bytes_transferred = 0;
160     Объявляет — dword_ptr_t completion_key = 0;
161     Объявляет — LPOVERLAPPED overlapped = 0;
162     Вызывает ::GetQueuedCompletionStatus(iocp_.handle, &bytes_transferred, &completion_key, &overlapped, gqcs_timeout_)
164     Если (overlapped)
166       Вызывает ::InterlockedDecrement(&outstanding_work_)
167       Вызывает static_cast<win_iocp_operation*>(overlapped)->destroy()
172 Если (timer_thread_.get())
174   Вызывает timer_thread_->join()
175   Вызывает timer_thread_.reset()
```

<a id="sym-1614286"></a>

## boost::asio::detail::win_iocp_io_context::register_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 179 · function

```
boost::system::error_code boost::asio::detail::win_iocp_io_context::register_handle(HANDLE handle,boost::system::error_code & ec)
```

AST · строки 179–193

```
182 Если (::CreateIoCompletionPort(handle, iocp_.handle, 0, 0) == 0)
184   Объявляет — DWORD last_error = ::GetLastError();
185   Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
188 Иначе
190   Записывает в ec значение boost::system::error_code()
192 Возвращает ec
```

<a id="sym-1614287"></a>

## boost::asio::detail::win_iocp_io_context::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 195 · function

```
size_t boost::asio::detail::win_iocp_io_context::run(boost::system::error_code & ec)
```

AST · строки 195–212

```
197 Если (::InterlockedExchangeAdd(&outstanding_work_, 0) == 0)
199   Вызывает stop()
200   Записывает в ec значение boost::system::error_code()
201   Возвращает 0
204 Объявляет — win_iocp_thread_info this_thread;
205 Объявляет — thread_call_stack::context ctx(this, this_thread);
207 Объявляет — size_t n = 0;
208 Цикл с условием — while (do_one(INFINITE, this_thread, ec))
209   Если (n != (std::numeric_limits<size_t>::max)())
210     Операция — ++n
211 Возвращает n
```

<a id="sym-1614288"></a>

## boost::asio::detail::win_iocp_io_context::run_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 214 · function

```
size_t boost::asio::detail::win_iocp_io_context::run_one(boost::system::error_code & ec)
```

AST · строки 214–227

```
216 Если (::InterlockedExchangeAdd(&outstanding_work_, 0) == 0)
218   Вызывает stop()
219   Записывает в ec значение boost::system::error_code()
220   Возвращает 0
223 Объявляет — win_iocp_thread_info this_thread;
224 Объявляет — thread_call_stack::context ctx(this, this_thread);
226 Возвращает do_one(INFINITE, this_thread, ec)
```

<a id="sym-1614289"></a>

## boost::asio::detail::win_iocp_io_context::wait_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 229 · function

```
size_t boost::asio::detail::win_iocp_io_context::wait_one(long usec,boost::system::error_code & ec)
```

AST · строки 229–242

```
231 Если (::InterlockedExchangeAdd(&outstanding_work_, 0) == 0)
233   Вызывает stop()
234   Записывает в ec значение boost::system::error_code()
235   Возвращает 0
238 Объявляет — win_iocp_thread_info this_thread;
239 Объявляет — thread_call_stack::context ctx(this, this_thread);
241 Возвращает do_one(usec < 0 ? INFINITE : ((usec - 1) / 1000 + 1), this_thread, ec)
```

<a id="sym-1614290"></a>

## boost::asio::detail::win_iocp_io_context::poll

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 244 · function

```
size_t boost::asio::detail::win_iocp_io_context::poll(boost::system::error_code & ec)
```

AST · строки 244–261

```
246 Если (::InterlockedExchangeAdd(&outstanding_work_, 0) == 0)
248   Вызывает stop()
249   Записывает в ec значение boost::system::error_code()
250   Возвращает 0
253 Объявляет — win_iocp_thread_info this_thread;
254 Объявляет — thread_call_stack::context ctx(this, this_thread);
256 Объявляет — size_t n = 0;
257 Цикл с условием — while (do_one(0, this_thread, ec))
258   Если (n != (std::numeric_limits<size_t>::max)())
259     Операция — ++n
260 Возвращает n
```

<a id="sym-1614291"></a>

## boost::asio::detail::win_iocp_io_context::poll_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 263 · function

```
size_t boost::asio::detail::win_iocp_io_context::poll_one(boost::system::error_code & ec)
```

AST · строки 263–276

```
265 Если (::InterlockedExchangeAdd(&outstanding_work_, 0) == 0)
267   Вызывает stop()
268   Записывает в ec значение boost::system::error_code()
269   Возвращает 0
272 Объявляет — win_iocp_thread_info this_thread;
273 Объявляет — thread_call_stack::context ctx(this, this_thread);
275 Возвращает do_one(0, this_thread, ec)
```

<a id="sym-1614292"></a>

## boost::asio::detail::win_iocp_io_context::stop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 278 · function

```
void boost::asio::detail::win_iocp_io_context::stop()
```

AST · строки 278–293

```
280 Если (::InterlockedExchange(&stopped_, 1) == 0)
282   Если (::InterlockedExchange(&stop_event_posted_, 1) == 0)
284     Если (!::PostQueuedCompletionStatus(iocp_.handle, 0, 0, 0))
286       Объявляет — DWORD last_error = ::GetLastError();
287       Объявляет — boost::system::error_code ec(last_error, boost::asio::error::get_system_category());
289       Вызывает boost::asio::detail::throw_error(ec, "pqcs")
```

<a id="sym-1614293"></a>

## boost::asio::detail::win_iocp_io_context::can_dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 295 · function

```
bool boost::asio::detail::win_iocp_io_context::can_dispatch()
```

AST · строки 295–298

```
297 Возвращает thread_call_stack::contains(this) != 0
```

<a id="sym-1614294"></a>

## boost::asio::detail::win_iocp_io_context::capture_current_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 300 · function

```
void boost::asio::detail::win_iocp_io_context::capture_current_exception()
```

AST · строки 300–304

```
302 Если (thread_info_base* this_thread = thread_call_stack::contains(this))
303   Вызывает this_thread->capture_current_exception()
```

<a id="sym-1614295"></a>

## boost::asio::detail::win_iocp_io_context::post_deferred_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 306 · function

```
void boost::asio::detail::win_iocp_io_context::post_deferred_completion(win_iocp_operation * op)
```

AST · строки 306–319

```
309 Записывает в op->ready_ значение 1
312 Если (!::PostQueuedCompletionStatus(iocp_.handle, 0, 0, op))
315   Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
316   Вызывает completed_ops_.push(op)
317   Вызывает ::InterlockedExchange(&dispatch_required_, 1)
```

<a id="sym-1614296"></a>

## boost::asio::detail::win_iocp_io_context::post_deferred_completions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 321 · function

```
void boost::asio::detail::win_iocp_io_context::post_deferred_completions(op_queue<win_iocp_operation> & ops)
```

AST · строки 321–341

```
324 Цикл с условием — while (win_iocp_operation* op = ops.front())
326   Вызывает ops.pop()
329   Записывает в op->ready_ значение 1
332   Если (!::PostQueuedCompletionStatus(iocp_.handle, 0, 0, op))
335     Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
336     Вызывает completed_ops_.push(op)
337     Вызывает completed_ops_.push(ops)
338     Вызывает ::InterlockedExchange(&dispatch_required_, 1)
```

<a id="sym-1614297"></a>

## boost::asio::detail::win_iocp_io_context::abandon_operations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 343 · function

```
void boost::asio::detail::win_iocp_io_context::abandon_operations(op_queue<win_iocp_operation> & ops)
```

AST · строки 343–352

```
346 Цикл с условием — while (win_iocp_operation* op = ops.front())
348   Вызывает ops.pop()
349   Вызывает ::InterlockedDecrement(&outstanding_work_)
350   Вызывает op->destroy()
```

<a id="sym-1614298"></a>

## boost::asio::detail::win_iocp_io_context::on_pending

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 354 · function

```
void boost::asio::detail::win_iocp_io_context::on_pending(win_iocp_operation * op)
```

AST · строки 354–368

```
356 Если (::InterlockedCompareExchange(&op->ready_, 1, 0) == 1)
359   Если (!::PostQueuedCompletionStatus(iocp_.handle, 0, overlapped_contains_result, op))
363     Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
364     Вызывает completed_ops_.push(op)
365     Вызывает ::InterlockedExchange(&dispatch_required_, 1)
```

<a id="sym-1614299"></a>

## boost::asio::detail::win_iocp_io_context::on_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 370 · function

```
void boost::asio::detail::win_iocp_io_context::on_completion(win_iocp_operation * op,DWORD last_error,DWORD bytes_transferred)
```

AST · строки 370–391

```
374 Записывает в op->ready_ значение 1
377 Записывает в op->Internal значение reinterpret_cast<ulong_ptr_t>( &boost::asio::error::get_system_category())
379 Записывает в op->Offset значение last_error
380 Записывает в op->OffsetHigh значение bytes_transferred
383 Если (!::PostQueuedCompletionStatus(iocp_.handle, 0, overlapped_contains_result, op))
387   Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
388   Вызывает completed_ops_.push(op)
389   Вызывает ::InterlockedExchange(&dispatch_required_, 1)
```

<a id="sym-1614300"></a>

## boost::asio::detail::win_iocp_io_context::on_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 393 · function

```
void boost::asio::detail::win_iocp_io_context::on_completion(win_iocp_operation * op,const boost::system::error_code & ec,DWORD bytes_transferred)
```

AST · строки 393–413

```
397 Записывает в op->ready_ значение 1
400 Записывает в op->Internal значение reinterpret_cast<ulong_ptr_t>(&ec.category())
401 Записывает в op->Offset значение ec.value()
402 Записывает в op->OffsetHigh значение bytes_transferred
405 Если (!::PostQueuedCompletionStatus(iocp_.handle, 0, overlapped_contains_result, op))
409   Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
410   Вызывает completed_ops_.push(op)
411   Вызывает ::InterlockedExchange(&dispatch_required_, 1)
```

<a id="sym-1614301"></a>

## boost::asio::detail::win_iocp_io_context::do_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 415 · function

```
size_t boost::asio::detail::win_iocp_io_context::do_one(DWORD msec,win_iocp_thread_info & this_thread,boost::system::error_code & ec)
```

AST · строки 415–531

```
418 Цикл — for (;;)
421   Если (::InterlockedCompareExchange(&dispatch_required_, 0, 1) == 1)
423     Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
426     Объявляет — op_queue<win_iocp_operation> ops;
427     Вызывает ops.push(completed_ops_)
428     Вызывает timer_queues_.get_ready_timers(ops)
429     Вызывает post_deferred_completions(ops)
430     Вызывает update_timeout()
434   Объявляет — DWORD bytes_transferred = 0;
435   Объявляет — dword_ptr_t completion_key = 0;
436   Объявляет — LPOVERLAPPED overlapped = 0;
437   Вызывает ::SetLastError(0)
438   Объявляет — BOOL ok = ::GetQueuedCompletionStatus(iocp_.handle, &bytes_transferred, &completion_key, &overlapped, msec < gqcs_timeout_ ? msec : gqcs_timeout_);
441   Объявляет — DWORD last_error = ::GetLastError();
443   Если (overlapped)
445     Объявляет — win_iocp_operation* op = static_cast<win_iocp_operation*>(overlapped);
446     Объявляет — boost::system::error_code result_ec(last_error, boost::asio::error::get_system_category());
451     Если (completion_key == overlapped_contains_result)
453       Записывает в result_ec значение boost::system::error_code(static_cast<int>(op->Offset), *reinterpret_cast<boost::system::error_category*>(op->Internal))
455       Записывает в bytes_transferred значение op->OffsetHigh
460     Иначе
462       Записывает в op->Internal значение reinterpret_cast<ulong_ptr_t>(&result_ec.category())
463       Записывает в op->Offset значение result_ec.value()
464       Записывает в op->OffsetHigh значение bytes_transferred
471     Если (::InterlockedCompareExchange(&op->ready_, 1, 0) == 1)
474       Объявляет — work_finished_on_block_exit on_exit = { this };
475       Операция — (void)on_exit
477       Вызывает op->complete(this, result_ec, bytes_transferred)
478       Вызывает this_thread.rethrow_pending_exception()
479       Записывает в ec значение boost::system::error_code()
480       Возвращает 1
483   Иначе
483     Если (!ok)
485       Если (last_error != WAIT_TIMEOUT)
487         Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
489         Возвращает 0
494       Если (msec == INFINITE)
495         Переходит к следующей итерации — continue;
497       Записывает в ec значение boost::system::error_code()
498       Возвращает 0
500     Иначе
500       Если (completion_key == wake_for_dispatch)
505       Иначе
508         Вызывает ::InterlockedExchange(&stop_event_posted_, 0)
512         Если (::InterlockedExchangeAdd(&stopped_, 0) != 0)
515           Если (::InterlockedExchange(&stop_event_posted_, 1) == 0)
517             Если (!::PostQueuedCompletionStatus(iocp_.handle, 0, 0, 0))
519               Записывает в last_error значение ::GetLastError()
520               Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
522               Возвращает 0
526           Записывает в ec значение boost::system::error_code()
527           Возвращает 0
```

<a id="sym-1614302"></a>

## boost::asio::detail::win_iocp_io_context::get_gqcs_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 533 · function

```
DWORD boost::asio::detail::win_iocp_io_context::get_gqcs_timeout()
```

AST · строки 533–551

```
535 Ветка препроцессора — #if !defined(_WIN32_WINNT) || (_WIN32_WINNT < 0x0600)
536   Объявляет — OSVERSIONINFOEX osvi;
537   Вызывает ZeroMemory(&osvi, sizeof(osvi))
538   Записывает в osvi.dwOSVersionInfoSize значение sizeof(osvi)
539   Записывает в osvi.dwMajorVersion значение 6ul
541   Объявляет — const uint64_t condition_mask = ::VerSetConditionMask( 0, VER_MAJORVERSION, VER_GREATER_EQUAL);
544   Если (!!::VerifyVersionInfo(&osvi, VER_MAJORVERSION, condition_mask))
545     Возвращает INFINITE
547   Возвращает default_gqcs_timeout
548   Ветка препроцессора — #else // !defined(_WIN32_WINNT) || (_WIN32_WINNT < 0x0600)
549     Возвращает INFINITE
```

<a id="sym-1614303"></a>

## boost::asio::detail::win_iocp_io_context::do_add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 553 · function

```
void boost::asio::detail::win_iocp_io_context::do_add_timer_queue(timer_queue_base & queue)
```

AST · строки 553–582

```
555 Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
557 Вызывает timer_queues_.insert(&queue)
559 Если (!waitable_timer_.handle)
561   Записывает в waitable_timer_.handle значение ::CreateWaitableTimer(0, FALSE, 0)
562   Если (waitable_timer_.handle == 0)
564     Объявляет — DWORD last_error = ::GetLastError();
565     Объявляет — boost::system::error_code ec(last_error, boost::asio::error::get_system_category());
567     Вызывает boost::asio::detail::throw_error(ec, "timer")
570   Объявляет — LARGE_INTEGER timeout;
571   Записывает в timeout.QuadPart значение -max_timeout_usec
572   Обновляет timeout.QuadPart операцией *= с 10
573   Вызывает ::SetWaitableTimer(waitable_timer_.handle, &timeout, max_timeout_msec, 0, 0, FALSE)
577 Если (!timer_thread_.get())
579   Объявляет — timer_thread_function thread_function = { this };
580   Вызывает timer_thread_.reset(new thread(thread_function, 65536))
```

<a id="sym-1614304"></a>

## boost::asio::detail::win_iocp_io_context::do_remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 584 · function

```
void boost::asio::detail::win_iocp_io_context::do_remove_timer_queue(timer_queue_base & queue)
```

AST · строки 584–589

```
586 Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
588 Вызывает timer_queues_.erase(&queue)
```

<a id="sym-1614305"></a>

## boost::asio::detail::win_iocp_io_context::update_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_io_context.ipp, строка 591 · function

```
void boost::asio::detail::win_iocp_io_context::update_timeout()
```

AST · строки 591–608

```
593 Если (timer_thread_.get())
598   Объявляет — long timeout_usec = timer_queues_.wait_duration_usec(max_timeout_usec);
599   Если (timeout_usec < max_timeout_usec)
601     Объявляет — LARGE_INTEGER timeout;
602     Записывает в timeout.QuadPart значение -timeout_usec
603     Обновляет timeout.QuadPart операцией *= с 10
604     Вызывает ::SetWaitableTimer(waitable_timer_.handle, &timeout, max_timeout_msec, 0, 0, FALSE)
```

<a id="sym-1614306"></a>

## boost::asio::detail::win_iocp_serial_port_service::win_iocp_serial_port_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_serial_port_service.ipp, строка 32 · function

```
boost::asio::detail::win_iocp_serial_port_service::win_iocp_serial_port_service(execution_context & context)
```

AST · строки 32–37

```
34 Инициализирует — : execution_context_service_base<win_iocp_serial_port_service>(context), handle_service_(context)
36 Пустое тело функции.
```

<a id="sym-1614307"></a>

## boost::asio::detail::win_iocp_serial_port_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_serial_port_service.ipp, строка 39 · function

```
void boost::asio::detail::win_iocp_serial_port_service::shutdown()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1614308"></a>

## boost::asio::detail::win_iocp_serial_port_service::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_serial_port_service.ipp, строка 43 · function

```
boost::system::error_code boost::asio::detail::win_iocp_serial_port_service::open(win_iocp_serial_port_service::implementation_type & impl,const std::string & device,boost::system::error_code & ec)
```

AST · строки 43–135

```
47 Если (is_open(impl))
49   Записывает в ec значение boost::asio::error::already_open
50   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
51   Возвращает ec
55 Объявляет — std::string name = (device[0] == '\\') ? device : "\\\\.\\" + device;
58 Объявляет — ::HANDLE handle = ::CreateFileA(name.c_str(), GENERIC_READ | GENERIC_WRITE, 0, 0, OPEN_EXISTING, FILE_FLAG_OVERLAPPED, 0);
61 Если (handle == INVALID_HANDLE_VALUE)
63   Объявляет — DWORD last_error = ::GetLastError();
64   Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
66   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
67   Возвращает ec
71 Объявляет — using namespace std;
72 Объявляет — ::DCB dcb;
73 Вызывает memset(&dcb, 0, sizeof(DCB))
74 Записывает в dcb.DCBlength значение sizeof(DCB)
75 Если (!::GetCommState(handle, &dcb))
77   Объявляет — DWORD last_error = ::GetLastError();
78   Вызывает ::CloseHandle(handle)
79   Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
81   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
82   Возвращает ec
87 Записывает в dcb.fBinary значение TRUE
88 Записывает в dcb.fNull значение FALSE
89 Записывает в dcb.fAbortOnError значение FALSE
90 Записывает в dcb.BaudRate значение CBR_9600
91 Записывает в dcb.ByteSize значение 8
92 Записывает в dcb.fOutxCtsFlow значение FALSE
93 Записывает в dcb.fOutxDsrFlow значение FALSE
94 Записывает в dcb.fDtrControl значение DTR_CONTROL_DISABLE
95 Записывает в dcb.fDsrSensitivity значение FALSE
96 Записывает в dcb.fOutX значение FALSE
97 Записывает в dcb.fInX значение FALSE
98 Записывает в dcb.fRtsControl значение RTS_CONTROL_DISABLE
99 Записывает в dcb.fParity значение FALSE
100 Записывает в dcb.Parity значение NOPARITY
101 Записывает в dcb.StopBits значение ONESTOPBIT
102 Если (!::SetCommState(handle, &dcb))
104   Объявляет — DWORD last_error = ::GetLastError();
105   Вызывает ::CloseHandle(handle)
106   Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
108   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
109   Возвращает ec
115 Объявляет — ::COMMTIMEOUTS timeouts;
116 Записывает в timeouts.ReadIntervalTimeout значение 1
117 Записывает в timeouts.ReadTotalTimeoutMultiplier значение 0
118 Записывает в timeouts.ReadTotalTimeoutConstant значение 0
119 Записывает в timeouts.WriteTotalTimeoutMultiplier значение 0
120 Записывает в timeouts.WriteTotalTimeoutConstant значение 0
121 Если (!::SetCommTimeouts(handle, &timeouts))
123   Объявляет — DWORD last_error = ::GetLastError();
124   Вызывает ::CloseHandle(handle)
125   Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
127   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
128   Возвращает ec
132 Если (handle_service_.assign(impl, handle, ec))
133   Вызывает ::CloseHandle(handle)
134 Возвращает ec
```

<a id="sym-1614309"></a>

## boost::asio::detail::win_iocp_serial_port_service::do_set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_serial_port_service.ipp, строка 137 · function

```
boost::system::error_code boost::asio::detail::win_iocp_serial_port_service::do_set_option(win_iocp_serial_port_service::implementation_type & impl,win_iocp_serial_port_service::store_function_type store,const void * option,boost::system::error_code & ec)
```

AST · строки 137–170

```
142 Объявляет — using namespace std;
144 Объявляет — ::DCB dcb;
145 Вызывает memset(&dcb, 0, sizeof(DCB))
146 Записывает в dcb.DCBlength значение sizeof(DCB)
147 Если (!::GetCommState(handle_service_.native_handle(impl), &dcb))
149   Объявляет — DWORD last_error = ::GetLastError();
150   Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
152   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
153   Возвращает ec
156 Если (store(option, dcb, ec))
157   Возвращает ec
159 Если (!::SetCommState(handle_service_.native_handle(impl), &dcb))
161   Объявляет — DWORD last_error = ::GetLastError();
162   Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
164   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
165   Возвращает ec
168 Записывает в ec значение boost::system::error_code()
169 Возвращает ec
```

<a id="sym-1614310"></a>

## boost::asio::detail::win_iocp_serial_port_service::do_get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_serial_port_service.ipp, строка 172 · function

```
boost::system::error_code boost::asio::detail::win_iocp_serial_port_service::do_get_option(const win_iocp_serial_port_service::implementation_type & impl,win_iocp_serial_port_service::load_function_type load,void * option,boost::system::error_code & ec) const
```

AST · строки 172–192

```
177 Объявляет — using namespace std;
179 Объявляет — ::DCB dcb;
180 Вызывает memset(&dcb, 0, sizeof(DCB))
181 Записывает в dcb.DCBlength значение sizeof(DCB)
182 Если (!::GetCommState(handle_service_.native_handle(impl), &dcb))
184   Объявляет — DWORD last_error = ::GetLastError();
185   Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
187   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
188   Возвращает ec
191 Возвращает load(option, dcb, ec)
```

<a id="sym-1614311"></a>

## boost::asio::detail::win_iocp_socket_service_base::win_iocp_socket_service_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 30 · function

```
boost::asio::detail::win_iocp_socket_service_base::win_iocp_socket_service_base(execution_context & context)
```

AST · строки 30–40

```
32 Инициализирует — : context_(context), iocp_service_(use_service<win_iocp_io_context>(context)), reactor_(0), connect_ex_(0), nt_set_info_(0), mutex_(), impl_list_(0)
39 Пустое тело функции.
```

<a id="sym-1614312"></a>

## boost::asio::detail::win_iocp_socket_service_base::base_shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 42 · function

```
void boost::asio::detail::win_iocp_socket_service_base::base_shutdown()
```

AST · строки 42–52

```
45 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
46 Объявляет — base_implementation_type* impl = impl_list_;
47 Цикл с условием — while (impl)
49   Вызывает close_for_destruction(*impl)
50   Записывает в impl значение impl->next_
```

<a id="sym-1614313"></a>

## boost::asio::detail::win_iocp_socket_service_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 54 · function

```
void boost::asio::detail::win_iocp_socket_service_base::construct(win_iocp_socket_service_base::base_implementation_type & impl)
```

AST · строки 54–71

```
57 Записывает в impl.socket_ значение invalid_socket
58 Записывает в impl.state_ значение 0
59 Вызывает impl.cancel_token_.reset()
60 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_CANCELIO)
61   Записывает в impl.safe_cancellation_thread_id_ значение 0
65 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
66 Записывает в impl.next_ значение impl_list_
67 Записывает в impl.prev_ значение 0
68 Если (impl_list_)
69   Записывает в impl_list_->prev_ значение &impl
70 Записывает в impl_list_ значение &impl
```

<a id="sym-1614314"></a>

## boost::asio::detail::win_iocp_socket_service_base::base_move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 73 · function

```
void boost::asio::detail::win_iocp_socket_service_base::base_move_construct(win_iocp_socket_service_base::base_implementation_type & impl,win_iocp_socket_service_base::base_implementation_type & other_impl)
```

AST · строки 73–99

```
78 Записывает в impl.socket_ значение other_impl.socket_
79 Записывает в other_impl.socket_ значение invalid_socket
81 Записывает в impl.state_ значение other_impl.state_
82 Записывает в other_impl.state_ значение 0
84 Записывает в impl.cancel_token_ значение other_impl.cancel_token_
85 Вызывает other_impl.cancel_token_.reset()
87 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_CANCELIO)
88   Записывает в impl.safe_cancellation_thread_id_ значение other_impl.safe_cancellation_thread_id_
89   Записывает в other_impl.safe_cancellation_thread_id_ значение 0
93 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
94 Записывает в impl.next_ значение impl_list_
95 Записывает в impl.prev_ значение 0
96 Если (impl_list_)
97   Записывает в impl_list_->prev_ значение &impl
98 Записывает в impl_list_ значение &impl
```

<a id="sym-1614315"></a>

## boost::asio::detail::win_iocp_socket_service_base::base_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 101 · function

```
void boost::asio::detail::win_iocp_socket_service_base::base_move_assign(win_iocp_socket_service_base::base_implementation_type & impl,win_iocp_socket_service_base & other_service,win_iocp_socket_service_base::base_implementation_type & other_impl)
```

AST · строки 101–146

```
106 Вызывает close_for_destruction(impl)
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
122 Записывает в impl.socket_ значение other_impl.socket_
123 Записывает в other_impl.socket_ значение invalid_socket
125 Записывает в impl.state_ значение other_impl.state_
126 Записывает в other_impl.state_ значение 0
128 Записывает в impl.cancel_token_ значение other_impl.cancel_token_
129 Вызывает other_impl.cancel_token_.reset()
131 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_CANCELIO)
132   Записывает в impl.safe_cancellation_thread_id_ значение other_impl.safe_cancellation_thread_id_
133   Записывает в other_impl.safe_cancellation_thread_id_ значение 0
136 Если (this != &other_service)
139   Объявляет — boost::asio::detail::mutex::scoped_lock lock(other_service.mutex_);
140   Записывает в impl.next_ значение other_service.impl_list_
141   Записывает в impl.prev_ значение 0
142   Если (other_service.impl_list_)
143     Записывает в other_service.impl_list_->prev_ значение &impl
144   Записывает в other_service.impl_list_ значение &impl
```

<a id="sym-1614316"></a>

## boost::asio::detail::win_iocp_socket_service_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 148 · function

```
void boost::asio::detail::win_iocp_socket_service_base::destroy(win_iocp_socket_service_base::base_implementation_type & impl)
```

AST · строки 148–163

```
151 Вызывает close_for_destruction(impl)
154 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
155 Если (impl_list_ == &impl)
156   Записывает в impl_list_ значение impl.next_
157 Если (impl.prev_)
158   Записывает в impl.prev_->next_ значение impl.next_
159 Если (impl.next_)
160   Записывает в impl.next_->prev_ значение impl.prev_
161 Записывает в impl.next_ значение 0
162 Записывает в impl.prev_ значение 0
```

<a id="sym-1614317"></a>

## boost::asio::detail::win_iocp_socket_service_base::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 165 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service_base::close(win_iocp_socket_service_base::base_implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 165–201

```
169 Если (is_open(impl))
171   Вызывает BOOST_ASIO_HANDLER_OPERATION((iocp_service_.context(), "socket", &impl, impl.socket_, "close"))
177   Объявляет — select_reactor* r = static_cast<select_reactor*>( interlocked_compare_exchange_pointer( reinterpret_cast<void**>(&reactor_), 0, 0));
180   Если (r)
181     Вызывает r->deregister_descriptor(impl.socket_, impl.reactor_data_, true)
183   Вызывает socket_ops::close(impl.socket_, impl.state_, false, ec)
185   Если (r)
186     Вызывает r->cleanup_descriptor_data(impl.reactor_data_)
188 Иначе
190   Записывает в ec значение boost::system::error_code()
193 Записывает в impl.socket_ значение invalid_socket
194 Записывает в impl.state_ значение 0
195 Вызывает impl.cancel_token_.reset()
196 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_CANCELIO)
197   Записывает в impl.safe_cancellation_thread_id_ значение 0
200 Возвращает ec
```

<a id="sym-1614318"></a>

## boost::asio::detail::win_iocp_socket_service_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 203 · function

```
socket_type boost::asio::detail::win_iocp_socket_service_base::release(win_iocp_socket_service_base::base_implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 203–234

```
207 Если (!is_open(impl))
208   Возвращает invalid_socket
210 Вызывает cancel(impl, ec)
211 Если (ec)
212   Возвращает invalid_socket
214 Объявляет — nt_set_info_fn fn = get_nt_set_info();
215 Если (fn == 0)
217   Записывает в ec значение boost::asio::error::operation_not_supported
218   Возвращает invalid_socket
221 Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(impl.socket_);
222 Объявляет — ULONG_PTR iosb[2] = { 0, 0 };
223 Объявляет — void* info[2] = { 0, 0 };
224 Если (fn(sock_as_handle, iosb, &info, sizeof(info), 61 /* FileReplaceCompletionInformation */))
227   Записывает в ec значение boost::asio::error::operation_not_supported
228   Возвращает invalid_socket
231 Объявляет — socket_type tmp = impl.socket_;
232 Записывает в impl.socket_ значение invalid_socket
233 Возвращает tmp
```

<a id="sym-1614319"></a>

## boost::asio::detail::win_iocp_socket_service_base::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 236 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service_base::cancel(win_iocp_socket_service_base::base_implementation_type & impl,boost::system::error_code & ec)
```

AST с фрагментами · строки 236–327

```
240 Если (!is_open(impl))
242   Записывает в ec значение boost::asio::error::bad_descriptor
243   Возвращает ec
246 Вызывает BOOST_ASIO_HANDLER_OPERATION((iocp_service_.context(), "socket", &impl, impl.socket_, "cancel"))
249 Если (FARPROC cancel_io_ex_ptr = ::GetProcAddress( ::GetModuleHandleA("KERNEL32"), "CancelIoEx"))
253   Операция — typedef BOOL (WINAPI* cancel_io_ex_t)(HANDLE, LPOVERLAPPED);
254   Объявляет — cancel_io_ex_t cancel_io_ex = reinterpret_cast<cancel_io_ex_t>( reinterpret_cast<void*>(cancel_io_ex_ptr));
256   Объявляет — socket_type sock = impl.socket_;
257   Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(sock);
258   Если (!cancel_io_ex(sock_as_handle, 0))
260     Объявляет — DWORD last_error = ::GetLastError();
261     Если (last_error == ERROR_NOT_FOUND)
266       Записывает в ec значение boost::system::error_code()
268     Иначе
270       Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
274   Иначе
276     Записывает в ec значение boost::system::error_code()
279 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_CANCELIO)
280   Объявляет — else if (impl.safe_cancellation_thread_id_ == 0)
283   Записывает в ec значение boost::system::error_code()
285   Объявляет — else if (impl.safe_cancellation_thread_id_ == ::GetCurrentThreadId())
289   Объявляет — socket_type sock = impl.socket_;
290   Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(sock);
291   Если (!::CancelIo(sock_as_handle))
293     Объявляет — DWORD last_error = ::GetLastError();
294     Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
297   Иначе
299     Записывает в ec значение boost::system::error_code()
302   Операция — else { // Asynchronous operations have been started from more than one thread, // so cancellation is not safe. ec = boost::asio::error::operation_not_supported; }
308   Ветка препроцессора — #else // defined(BOOST_ASIO_ENABLE_CANCELIO)
309     Операция — else { // Cancellation is not supported as CancelIo may not be used. ec = boost::asio::error::operation_not_supported; }
317 Если (!ec)
319   Объявляет — select_reactor* r = static_cast<select_reactor*>( interlocked_compare_exchange_pointer( reinterpret_cast<void**>(&reactor_), 0, 0));
322   Если (r)
323     Вызывает r->cancel_ops(impl.socket_, impl.reactor_data_)
326 Возвращает ec
```

<a id="sym-1614320"></a>

## boost::asio::detail::win_iocp_socket_service_base::do_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 329 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service_base::do_open(win_iocp_socket_service_base::base_implementation_type & impl,int family,int type,int protocol,boost::system::error_code & ec)
```

AST · строки 329–357

```
333 Если (is_open(impl))
335   Записывает в ec значение boost::asio::error::already_open
336   Возвращает ec
339 Объявляет — socket_holder sock(socket_ops::socket(family, type, protocol, ec));
340 Если (sock.get() == invalid_socket)
341   Возвращает ec
343 Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(sock.get());
344 Если (iocp_service_.register_handle(sock_as_handle, ec))
345   Возвращает ec
347 Записывает в impl.socket_ значение sock.release()
348 Выбор ветви — switch (type)
350   Ветка SOCK_STREAM
350     Записывает в impl.state_ значение socket_ops::stream_oriented
350     Выходит из ближайшего цикла или switch — break;
351   Ветка SOCK_DGRAM
351     Записывает в impl.state_ значение socket_ops::datagram_oriented
351     Выходит из ближайшего цикла или switch — break;
352   Ветка default
352     Записывает в impl.state_ значение 0
352     Выходит из ближайшего цикла или switch — break;
354 Вызывает impl.cancel_token_.reset(static_cast<void*>(0), socket_ops::noop_deleter())
355 Записывает в ec значение boost::system::error_code()
356 Возвращает ec
```

<a id="sym-1614321"></a>

## boost::asio::detail::win_iocp_socket_service_base::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 359 · function

```
boost::system::error_code boost::asio::detail::win_iocp_socket_service_base::do_assign(win_iocp_socket_service_base::base_implementation_type & impl,int type,socket_type native_socket,boost::system::error_code & ec)
```

AST · строки 359–383

```
363 Если (is_open(impl))
365   Записывает в ec значение boost::asio::error::already_open
366   Возвращает ec
369 Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(native_socket);
370 Если (iocp_service_.register_handle(sock_as_handle, ec))
371   Возвращает ec
373 Записывает в impl.socket_ значение native_socket
374 Выбор ветви — switch (type)
376   Ветка SOCK_STREAM
376     Записывает в impl.state_ значение socket_ops::stream_oriented
376     Выходит из ближайшего цикла или switch — break;
377   Ветка SOCK_DGRAM
377     Записывает в impl.state_ значение socket_ops::datagram_oriented
377     Выходит из ближайшего цикла или switch — break;
378   Ветка default
378     Записывает в impl.state_ значение 0
378     Выходит из ближайшего цикла или switch — break;
380 Вызывает impl.cancel_token_.reset(static_cast<void*>(0), socket_ops::noop_deleter())
381 Записывает в ec значение boost::system::error_code()
382 Возвращает ec
```

<a id="sym-1614322"></a>

## boost::asio::detail::win_iocp_socket_service_base::start_send_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 385 · function

```
void boost::asio::detail::win_iocp_socket_service_base::start_send_op(win_iocp_socket_service_base::base_implementation_type & impl,WSABUF * buffers,std::size_t buffer_count,socket_base::message_flags flags,bool noop,operation * op)
```

AST · строки 385–410

```
390 Вызывает update_cancellation_thread_id(impl)
391 Вызывает iocp_service_.work_started()
393 Если (noop)
394   Вызывает iocp_service_.on_completion(op)
395 Иначе
395   Если (!is_open(impl))
396     Вызывает iocp_service_.on_completion(op, boost::asio::error::bad_descriptor)
397   Иначе
399     Объявляет — DWORD bytes_transferred = 0;
400     Объявляет — int result = ::WSASend(impl.socket_, buffers, static_cast<DWORD>(buffer_count), &bytes_transferred, flags, op, 0);
402     Объявляет — DWORD last_error = ::WSAGetLastError();
403     Если (last_error == ERROR_PORT_UNREACHABLE)
404       Записывает в last_error значение WSAECONNREFUSED
405     Если (result != 0 && last_error != WSA_IO_PENDING)
406       Вызывает iocp_service_.on_completion(op, last_error, bytes_transferred)
407     Иначе
408       Вызывает iocp_service_.on_pending(op)
```

<a id="sym-1614323"></a>

## boost::asio::detail::win_iocp_socket_service_base::start_send_to_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 412 · function

```
void boost::asio::detail::win_iocp_socket_service_base::start_send_to_op(win_iocp_socket_service_base::base_implementation_type & impl,WSABUF * buffers,std::size_t buffer_count,const void * addr,int addrlen,socket_base::message_flags flags,operation * op)
```

AST · строки 412–436

```
417 Вызывает update_cancellation_thread_id(impl)
418 Вызывает iocp_service_.work_started()
420 Если (!is_open(impl))
421   Вызывает iocp_service_.on_completion(op, boost::asio::error::bad_descriptor)
422 Иначе
424   Объявляет — DWORD bytes_transferred = 0;
425   Объявляет — int result = ::WSASendTo(impl.socket_, buffers, static_cast<DWORD>(buffer_count), &bytes_transferred, flags, static_cast<const socket_addr_type*>(addr), addrlen, op, 0);
428   Объявляет — DWORD last_error = ::WSAGetLastError();
429   Если (last_error == ERROR_PORT_UNREACHABLE)
430     Записывает в last_error значение WSAECONNREFUSED
431   Если (result != 0 && last_error != WSA_IO_PENDING)
432     Вызывает iocp_service_.on_completion(op, last_error, bytes_transferred)
433   Иначе
434     Вызывает iocp_service_.on_pending(op)
```

<a id="sym-1614324"></a>

## boost::asio::detail::win_iocp_socket_service_base::start_receive_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 438 · function

```
void boost::asio::detail::win_iocp_socket_service_base::start_receive_op(win_iocp_socket_service_base::base_implementation_type & impl,WSABUF * buffers,std::size_t buffer_count,socket_base::message_flags flags,bool noop,operation * op)
```

AST · строки 438–467

```
443 Вызывает update_cancellation_thread_id(impl)
444 Вызывает iocp_service_.work_started()
446 Если (noop)
447   Вызывает iocp_service_.on_completion(op)
448 Иначе
448   Если (!is_open(impl))
449     Вызывает iocp_service_.on_completion(op, boost::asio::error::bad_descriptor)
450   Иначе
452     Объявляет — DWORD bytes_transferred = 0;
453     Объявляет — DWORD recv_flags = flags;
454     Объявляет — int result = ::WSARecv(impl.socket_, buffers, static_cast<DWORD>(buffer_count), &bytes_transferred, &recv_flags, op, 0);
457     Объявляет — DWORD last_error = ::WSAGetLastError();
458     Если (last_error == ERROR_NETNAME_DELETED)
459       Записывает в last_error значение WSAECONNRESET
460     Иначе
460       Если (last_error == ERROR_PORT_UNREACHABLE)
461         Записывает в last_error значение WSAECONNREFUSED
462     Если (result != 0 && last_error != WSA_IO_PENDING)
463       Вызывает iocp_service_.on_completion(op, last_error, bytes_transferred)
464     Иначе
465       Вызывает iocp_service_.on_pending(op)
```

<a id="sym-1614325"></a>

## boost::asio::detail::win_iocp_socket_service_base::start_null_buffers_receive_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 469 · function

```
int boost::asio::detail::win_iocp_socket_service_base::start_null_buffers_receive_op(win_iocp_socket_service_base::base_implementation_type & impl,socket_base::message_flags flags,reactor_op * op,operation * iocp_op)
```

AST · строки 469–488

```
473 Если ((impl.state_ & socket_ops::stream_oriented) != 0)
477   Объявляет — ::WSABUF buf = { 0, 0 };
478   Вызывает start_receive_op(impl, &buf, 1, flags, false, iocp_op)
479   Возвращает -1
481 Иначе
483   Объявляет — int op_type = (flags & socket_base::message_out_of_band) ? select_reactor::except_op : select_reactor::read_op;
485   Вызывает start_reactor_op(impl, op_type, op)
486   Возвращает op_type
```

<a id="sym-1614326"></a>

## boost::asio::detail::win_iocp_socket_service_base::start_receive_from_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 490 · function

```
void boost::asio::detail::win_iocp_socket_service_base::start_receive_from_op(win_iocp_socket_service_base::base_implementation_type & impl,WSABUF * buffers,std::size_t buffer_count,void * addr,socket_base::message_flags flags,int * addrlen,operation * op)
```

AST · строки 490–515

```
495 Вызывает update_cancellation_thread_id(impl)
496 Вызывает iocp_service_.work_started()
498 Если (!is_open(impl))
499   Вызывает iocp_service_.on_completion(op, boost::asio::error::bad_descriptor)
500 Иначе
502   Объявляет — DWORD bytes_transferred = 0;
503   Объявляет — DWORD recv_flags = flags;
504   Объявляет — int result = ::WSARecvFrom(impl.socket_, buffers, static_cast<DWORD>(buffer_count), &bytes_transferred, &recv_flags, static_cast<socket_addr_type*>(addr), addrlen, op, 0);
507   Объявляет — DWORD last_error = ::WSAGetLastError();
508   Если (last_error == ERROR_PORT_UNREACHABLE)
509     Записывает в last_error значение WSAECONNREFUSED
510   Если (result != 0 && last_error != WSA_IO_PENDING)
511     Вызывает iocp_service_.on_completion(op, last_error, bytes_transferred)
512   Иначе
513     Вызывает iocp_service_.on_pending(op)
```

<a id="sym-1614327"></a>

## boost::asio::detail::win_iocp_socket_service_base::start_accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 517 · function

```
void boost::asio::detail::win_iocp_socket_service_base::start_accept_op(win_iocp_socket_service_base::base_implementation_type & impl,bool peer_is_open,socket_holder & new_socket,int family,int type,int protocol,void * output_buffer,DWORD address_length,operation * op)
```

AST · строки 517–547

```
522 Вызывает update_cancellation_thread_id(impl)
523 Вызывает iocp_service_.work_started()
525 Если (!is_open(impl))
526   Вызывает iocp_service_.on_completion(op, boost::asio::error::bad_descriptor)
527 Иначе
527   Если (peer_is_open)
528     Вызывает iocp_service_.on_completion(op, boost::asio::error::already_open)
529   Иначе
531     Объявляет — boost::system::error_code ec;
532     Вызывает new_socket.reset(socket_ops::socket(family, type, protocol, ec))
533     Если (new_socket.get() == invalid_socket)
534       Вызывает iocp_service_.on_completion(op, ec)
535     Иначе
537       Объявляет — DWORD bytes_read = 0;
538       Объявляет — BOOL result = ::AcceptEx(impl.socket_, new_socket.get(), output_buffer, 0, address_length, address_length, &bytes_read, op);
540       Объявляет — DWORD last_error = ::WSAGetLastError();
541       Если (!result && last_error != WSA_IO_PENDING)
542         Вызывает iocp_service_.on_completion(op, last_error)
543       Иначе
544         Вызывает iocp_service_.on_pending(op)
```

<a id="sym-1614328"></a>

## boost::asio::detail::win_iocp_socket_service_base::restart_accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 549 · function

```
void boost::asio::detail::win_iocp_socket_service_base::restart_accept_op(socket_type s,socket_holder & new_socket,int family,int type,int protocol,void * output_buffer,DWORD address_length,long * cancel_requested,operation * op)
```

AST · строки 549–589

```
554 Вызывает new_socket.reset()
555 Вызывает iocp_service_.work_started()
558 Если (cancel_requested)
559   Если (::InterlockedExchangeAdd(cancel_requested, 0) == 1)
560     Вызывает iocp_service_.on_completion(op, boost::asio::error::operation_aborted)
562 Объявляет — boost::system::error_code ec;
563 Вызывает new_socket.reset(socket_ops::socket(family, type, protocol, ec))
564 Если (new_socket.get() == invalid_socket)
565   Вызывает iocp_service_.on_completion(op, ec)
566 Иначе
568   Объявляет — DWORD bytes_read = 0;
569   Объявляет — BOOL result = ::AcceptEx(s, new_socket.get(), output_buffer, 0, address_length, address_length, &bytes_read, op);
571   Объявляет — DWORD last_error = ::WSAGetLastError();
572   Если (!result && last_error != WSA_IO_PENDING)
573     Вызывает iocp_service_.on_completion(op, last_error)
574   Иначе
576     Ветка препроцессора — #if defined(_WIN32_WINNT) && (_WIN32_WINNT >= 0x0600)
577       Если (cancel_requested)
579         Если (::InterlockedExchangeAdd(cancel_requested, 0) == 1)
581           Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(s);
582           Вызывает ::CancelIoEx(sock_as_handle, op)
586     Вызывает iocp_service_.on_pending(op)
```

<a id="sym-1614329"></a>

## boost::asio::detail::win_iocp_socket_service_base::start_reactor_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 591 · function

```
void boost::asio::detail::win_iocp_socket_service_base::start_reactor_op(win_iocp_socket_service_base::base_implementation_type & impl,int op_type,reactor_op * op)
```

AST · строки 591–607

```
595 Объявляет — select_reactor& r = get_reactor();
596 Вызывает update_cancellation_thread_id(impl)
598 Если (is_open(impl))
600   Вызывает r.start_op(op_type, impl.socket_, impl.reactor_data_, op, false, false)
601   Завершает вызов без значения
603 Иначе
604   Записывает в op->ec_ значение boost::asio::error::bad_descriptor
606 Вызывает iocp_service_.post_immediate_completion(op, false)
```

<a id="sym-1614330"></a>

## boost::asio::detail::win_iocp_socket_service_base::start_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 609 · function

```
int boost::asio::detail::win_iocp_socket_service_base::start_connect_op(win_iocp_socket_service_base::base_implementation_type & impl,int family,int type,const void * addr,std::size_t addrlen,win_iocp_socket_connect_op_base * op,operation * iocp_op)
```

AST · строки 609–679

```
615 Если (family == BOOST_ASIO_OS_DEF(AF_INET) || family == BOOST_ASIO_OS_DEF(AF_INET6))
618   Если (connect_ex_fn connect_ex = get_connect_ex(impl, type))
620     Объявляет — union address_union { socket_addr_type base; sockaddr_in4_type v4; sockaddr_in6_type v6; } a;
627     Объявляет — using namespace std;
628     Вызывает memset(&a, 0, sizeof(a))
629     Записывает в a.base.sa_family значение family
631     Вызывает socket_ops::bind(impl.socket_, &a.base, family == BOOST_ASIO_OS_DEF(AF_INET) ? sizeof(a.v4) : sizeof(a.v6), op->ec_)
634     Если (op->ec_ && op->ec_ != boost::asio::error::invalid_argument)
636       Вызывает iocp_service_.post_immediate_completion(op, false)
637       Возвращает -1
640     Записывает в op->connect_ex_ значение true
641     Вызывает update_cancellation_thread_id(impl)
642     Вызывает iocp_service_.work_started()
644     Объявляет — BOOL result = connect_ex(impl.socket_, static_cast<const socket_addr_type*>(addr), static_cast<int>(addrlen), 0, 0, 0, iocp_op);
647     Объявляет — DWORD last_error = ::WSAGetLastError();
648     Если (!result && last_error != WSA_IO_PENDING)
649       Вызывает iocp_service_.on_completion(iocp_op, last_error)
650     Иначе
651       Вызывает iocp_service_.on_pending(iocp_op)
652     Возвращает -1
657 Объявляет — select_reactor& r = get_reactor();
658 Вызывает update_cancellation_thread_id(impl)
660 Если ((impl.state_ & socket_ops::non_blocking) != 0 || socket_ops::set_internal_non_blocking( impl.socket_, impl.state_, true, op->ec_))
664   Если (socket_ops::connect(impl.socket_, addr, addrlen, op->ec_) != 0)
666     Если (op->ec_ == boost::asio::error::in_progress || op->ec_ == boost::asio::error::would_block)
669       Записывает в op->ec_ значение boost::system::error_code()
670       Вызывает r.start_op(select_reactor::connect_op, impl.socket_, impl.reactor_data_, op, false, false)
672       Возвращает select_reactor::connect_op
677 Вызывает r.post_immediate_completion(op, false)
678 Возвращает -1
```

<a id="sym-1614331"></a>

## boost::asio::detail::win_iocp_socket_service_base::close_for_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 681 · function

```
void boost::asio::detail::win_iocp_socket_service_base::close_for_destruction(win_iocp_socket_service_base::base_implementation_type & impl)
```

AST · строки 681–711

```
684 Если (is_open(impl))
686   Вызывает BOOST_ASIO_HANDLER_OPERATION((iocp_service_.context(), "socket", &impl, impl.socket_, "close"))
692   Объявляет — select_reactor* r = static_cast<select_reactor*>( interlocked_compare_exchange_pointer( reinterpret_cast<void**>(&reactor_), 0, 0));
695   Если (r)
696     Вызывает r->deregister_descriptor(impl.socket_, impl.reactor_data_, true)
698   Объявляет — boost::system::error_code ignored_ec;
699   Вызывает socket_ops::close(impl.socket_, impl.state_, true, ignored_ec)
701   Если (r)
702     Вызывает r->cleanup_descriptor_data(impl.reactor_data_)
705 Записывает в impl.socket_ значение invalid_socket
706 Записывает в impl.state_ значение 0
707 Вызывает impl.cancel_token_.reset()
708 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_CANCELIO)
709   Записывает в impl.safe_cancellation_thread_id_ значение 0
```

<a id="sym-1614332"></a>

## boost::asio::detail::win_iocp_socket_service_base::update_cancellation_thread_id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 713 · function

```
void boost::asio::detail::win_iocp_socket_service_base::update_cancellation_thread_id(win_iocp_socket_service_base::base_implementation_type & impl)
```

AST · строки 713–724

```
716 Ветка препроцессора — #if defined(BOOST_ASIO_ENABLE_CANCELIO)
717   Если (impl.safe_cancellation_thread_id_ == 0)
718     Записывает в impl.safe_cancellation_thread_id_ значение ::GetCurrentThreadId()
719   Иначе
719     Если (impl.safe_cancellation_thread_id_ != ::GetCurrentThreadId())
720       Записывает в impl.safe_cancellation_thread_id_ значение ~DWORD(0)
721   Ветка препроцессора — #else // defined(BOOST_ASIO_ENABLE_CANCELIO)
722     Операция — (void)impl
```

<a id="sym-1614333"></a>

## boost::asio::detail::win_iocp_socket_service_base::get_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 726 · function

```
select_reactor & boost::asio::detail::win_iocp_socket_service_base::get_reactor()
```

Границы Ctags · строки 726–737

```
728 Объявляет — select_reactor* r = static_cast<select_reactor*>( interlocked_compare_exchange_pointer( reinterpret_cast<void**>(&reactor_), 0, 0));
731 Если (!r)
733   Записывает в r значение &(use_service<select_reactor>(context_))
734   Вызывает interlocked_exchange_pointer(reinterpret_cast<void**>(&reactor_), r)
736 Возвращает *r
```

<a id="sym-1614334"></a>

## boost::asio::detail::win_iocp_socket_service_base::get_connect_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 740 · function

```
win_iocp_socket_service_base::connect_ex_fn boost::asio::detail::win_iocp_socket_service_base::get_connect_ex(win_iocp_socket_service_base::base_implementation_type & impl,int type)
```

AST · строки 740–772

```
743 Ветка препроцессора — #if defined(BOOST_ASIO_DISABLE_CONNECTEX)
744   Операция — (void)impl
745   Операция — (void)type
746   Возвращает 0
747   Ветка препроцессора — #else // defined(BOOST_ASIO_DISABLE_CONNECTEX)
748     Если (type != BOOST_ASIO_OS_DEF(SOCK_STREAM) && type != BOOST_ASIO_OS_DEF(SOCK_SEQPACKET))
750       Возвращает 0
752     Объявляет — void* ptr = interlocked_compare_exchange_pointer(&connect_ex_, 0, 0);
753     Если (!ptr)
755       Объявляет — GUID guid = { 0x25a207b9, 0xddf3, 0x4660, { 0x8e, 0xe9, 0x76, 0xe5, 0x8c, 0x74, 0x06, 0x3e } };
758       Объявляет — DWORD bytes = 0;
759       Если (::WSAIoctl(impl.socket_, SIO_GET_EXTENSION_FUNCTION_POINTER, &guid, sizeof(guid), &ptr, sizeof(ptr), &bytes, 0, 0) != 0)
764         Записывает в ptr значение this
767       Вызывает interlocked_exchange_pointer(&connect_ex_, ptr)
770     Возвращает reinterpret_cast<connect_ex_fn>(ptr == this ? 0 : ptr)
```

<a id="sym-1614335"></a>

## boost::asio::detail::win_iocp_socket_service_base::get_nt_set_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 775 · function

```
win_iocp_socket_service_base::nt_set_info_fn boost::asio::detail::win_iocp_socket_service_base::get_nt_set_info()
```

AST · строки 775–790

```
777 Объявляет — void* ptr = interlocked_compare_exchange_pointer(&nt_set_info_, 0, 0);
778 Если (!ptr)
780   Если (HMODULE h = ::GetModuleHandleA("NTDLL.DLL"))
781     Записывает в ptr значение reinterpret_cast<void*>(GetProcAddress(h, "NtSetInformationFile"))
786   Вызывает interlocked_exchange_pointer(&nt_set_info_, ptr ? ptr : this)
789 Возвращает reinterpret_cast<nt_set_info_fn>(ptr == this ? 0 : ptr)
```

<a id="sym-1614336"></a>

## boost::asio::detail::win_iocp_socket_service_base::interlocked_compare_exchange_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 792 · function

```
void * boost::asio::detail::win_iocp_socket_service_base::interlocked_compare_exchange_pointer(void ** dest,void * exch,void * cmp)
```

AST · строки 792–802

```
795 Ветка препроцессора — #if defined(_M_IX86)
796   Возвращает reinterpret_cast<void*>(InterlockedCompareExchange( reinterpret_cast<PLONG>(dest), reinterpret_cast<LONG>(exch), reinterpret_cast<LONG>(cmp)))
799   Ветка препроцессора — #else
800     Возвращает InterlockedCompareExchangePointer(dest, exch, cmp)
```

<a id="sym-1614337"></a>

## boost::asio::detail::win_iocp_socket_service_base::interlocked_exchange_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 804 · function

```
void * boost::asio::detail::win_iocp_socket_service_base::interlocked_exchange_pointer(void ** dest,void * val)
```

AST · строки 804–813

```
807 Ветка препроцессора — #if defined(_M_IX86)
808   Возвращает reinterpret_cast<void*>(InterlockedExchange( reinterpret_cast<PLONG>(dest), reinterpret_cast<LONG>(val)))
810   Ветка препроцессора — #else
811     Возвращает InterlockedExchangePointer(dest, val)
```

<a id="sym-1614338"></a>

## boost::asio::detail::win_mutex::win_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_mutex.ipp, строка 32 · function

```
boost::asio::detail::win_mutex::win_mutex()
```

AST · строки 32–38

```
34 Объявляет — int error = do_init();
35 Объявляет — boost::system::error_code ec(error, boost::asio::error::get_system_category());
37 Вызывает boost::asio::detail::throw_error(ec, "mutex")
```

<a id="sym-1614339"></a>

## boost::asio::detail::win_mutex::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_mutex.ipp, строка 40 · function

```
int boost::asio::detail::win_mutex::do_init()
```

AST · строки 40–76

```
42 Ветка препроцессора — #if defined(__MINGW32__)
45   Ветка препроцессора — # if defined(UNDER_CE)
46     Вызывает ::InitializeCriticalSection(&crit_section_)
47     Ветка препроцессора — # elif defined(BOOST_ASIO_WINDOWS_APP)
48       Если (!::InitializeCriticalSectionEx(&crit_section_, 0, 0))
49         Возвращает ::GetLastError()
50       Ветка препроцессора — # else
51         Если (!::InitializeCriticalSectionAndSpinCount(&crit_section_, 0x80000000))
52           Возвращает ::GetLastError()
54   Возвращает 0
55   Ветка препроцессора — #else
56     Операция — __try { # if defined(UNDER_CE) ::InitializeCriticalSection(&crit_section_); # elif defined(BOOST_ASIO_WINDOWS_APP) if (!::InitializeCriticalSectionEx(&crit_section_, 0, 0)) return ::GetLastError(); # else if (!::InitializeCriticalSectionAndSpinCount(&crit_section_, 0x80000000)) return ::GetLastError(); # endif } __except(GetExceptionCode() == STATUS_NO_MEMORY ? EXCEPTION_EXECUTE_HANDLER : EXCEPTION_CONTINUE_SEARCH) { return ERROR_OUTOFMEMORY; }
74     Возвращает 0
```

<a id="sym-1614340"></a>

## boost::asio::detail::win_object_handle_service::win_object_handle_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_object_handle_service.ipp, строка 31 · function

```
boost::asio::detail::win_object_handle_service::win_object_handle_service(execution_context & context)
```

AST · строки 31–38

```
32 Инициализирует — : execution_context_service_base<win_object_handle_service>(context), scheduler_(boost::asio::use_service<scheduler_impl>(context)), mutex_(), impl_list_(0), shutdown_(false)
37 Пустое тело функции.
```

<a id="sym-1614341"></a>

## boost::asio::detail::win_object_handle_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_object_handle_service.ipp, строка 40 · function

```
void boost::asio::detail::win_object_handle_service::shutdown()
```

AST · строки 40–56

```
42 Объявляет — mutex::scoped_lock lock(mutex_);
47 Записывает в shutdown_ значение true
49 Объявляет — op_queue<operation> ops;
50 Цикл — for (implementation_type* impl = impl_list_; impl; impl = impl->next_)
51   Вызывает ops.push(impl->op_queue_)
53 Вызывает lock.unlock()
55 Вызывает scheduler_.abandon_operations(ops)
```

<a id="sym-1614342"></a>

## boost::asio::detail::win_object_handle_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_object_handle_service.ipp, строка 58 · function

```
void boost::asio::detail::win_object_handle_service::construct(win_object_handle_service::implementation_type & impl)
```

AST · строки 58–75

```
61 Записывает в impl.handle_ значение INVALID_HANDLE_VALUE
62 Записывает в impl.wait_handle_ значение INVALID_HANDLE_VALUE
63 Записывает в impl.owner_ значение this
66 Объявляет — mutex::scoped_lock lock(mutex_);
67 Если (!shutdown_)
69   Записывает в impl.next_ значение impl_list_
70   Записывает в impl.prev_ значение 0
71   Если (impl_list_)
72     Записывает в impl_list_->prev_ значение &impl
73   Записывает в impl_list_ значение &impl
```

<a id="sym-1614343"></a>

## boost::asio::detail::win_object_handle_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_object_handle_service.ipp, строка 77 · function

```
void boost::asio::detail::win_object_handle_service::move_construct(win_object_handle_service::implementation_type & impl,win_object_handle_service::implementation_type & other_impl)
```

AST · строки 77–110

```
81 Объявляет — mutex::scoped_lock lock(mutex_);
84 Если (!shutdown_)
86   Записывает в impl.next_ значение impl_list_
87   Записывает в impl.prev_ значение 0
88   Если (impl_list_)
89     Записывает в impl_list_->prev_ значение &impl
90   Записывает в impl_list_ значение &impl
93 Записывает в impl.handle_ значение other_impl.handle_
94 Записывает в other_impl.handle_ значение INVALID_HANDLE_VALUE
95 Записывает в impl.wait_handle_ значение other_impl.wait_handle_
96 Записывает в other_impl.wait_handle_ значение INVALID_HANDLE_VALUE
97 Вызывает impl.op_queue_.push(other_impl.op_queue_)
98 Записывает в impl.owner_ значение this
103 Вызывает lock.unlock()
105 Если (impl.wait_handle_ != INVALID_HANDLE_VALUE)
106   Вызывает ::UnregisterWaitEx(impl.wait_handle_, INVALID_HANDLE_VALUE)
108 Если (!impl.op_queue_.empty())
109   Вызывает register_wait_callback(impl, lock)
```

<a id="sym-1614344"></a>

## boost::asio::detail::win_object_handle_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_object_handle_service.ipp, строка 112 · function

```
void boost::asio::detail::win_object_handle_service::move_assign(win_object_handle_service::implementation_type & impl,win_object_handle_service & other_service,win_object_handle_service::implementation_type & other_impl)
```

AST · строки 112–162

```
117 Объявляет — boost::system::error_code ignored_ec;
118 Вызывает close(impl, ignored_ec)
120 Объявляет — mutex::scoped_lock lock(mutex_);
122 Если (this != &other_service)
125   Если (impl_list_ == &impl)
126     Записывает в impl_list_ значение impl.next_
127   Если (impl.prev_)
128     Записывает в impl.prev_->next_ значение impl.next_
129   Если (impl.next_)
130     Записывает в impl.next_->prev_ значение impl.prev_
131   Записывает в impl.next_ значение 0
132   Записывает в impl.prev_ значение 0
135 Записывает в impl.handle_ значение other_impl.handle_
136 Записывает в other_impl.handle_ значение INVALID_HANDLE_VALUE
137 Записывает в impl.wait_handle_ значение other_impl.wait_handle_
138 Записывает в other_impl.wait_handle_ значение INVALID_HANDLE_VALUE
139 Вызывает impl.op_queue_.push(other_impl.op_queue_)
140 Записывает в impl.owner_ значение this
142 Если (this != &other_service)
145   Записывает в impl.next_ значение other_service.impl_list_
146   Записывает в impl.prev_ значение 0
147   Если (other_service.impl_list_)
148     Записывает в other_service.impl_list_->prev_ значение &impl
149   Записывает в other_service.impl_list_ значение &impl
155 Вызывает lock.unlock()
157 Если (impl.wait_handle_ != INVALID_HANDLE_VALUE)
158   Вызывает ::UnregisterWaitEx(impl.wait_handle_, INVALID_HANDLE_VALUE)
160 Если (!impl.op_queue_.empty())
161   Вызывает register_wait_callback(impl, lock)
```

<a id="sym-1614345"></a>

## boost::asio::detail::win_object_handle_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_object_handle_service.ipp, строка 164 · function

```
void boost::asio::detail::win_object_handle_service::destroy(win_object_handle_service::implementation_type & impl)
```

AST · строки 164–208

```
167 Объявляет — mutex::scoped_lock lock(mutex_);
170 Если (impl_list_ == &impl)
171   Записывает в impl_list_ значение impl.next_
172 Если (impl.prev_)
173   Записывает в impl.prev_->next_ значение impl.next_
174 Если (impl.next_)
175   Записывает в impl.next_->prev_ значение impl.prev_
176 Записывает в impl.next_ значение 0
177 Записывает в impl.prev_ значение 0
179 Если (is_open(impl))
181   Вызывает BOOST_ASIO_HANDLER_OPERATION((scheduler_.context(), "object_handle", &impl, reinterpret_cast<uintmax_t>(impl.wait_handle_), "close"))
184   Объявляет — HANDLE wait_handle = impl.wait_handle_;
185   Записывает в impl.wait_handle_ значение INVALID_HANDLE_VALUE
187   Объявляет — op_queue<operation> ops;
188   Цикл с условием — while (wait_op* op = impl.op_queue_.front())
190     Записывает в op->ec_ значение boost::asio::error::operation_aborted
191     Вызывает impl.op_queue_.pop()
192     Вызывает ops.push(op)
198   Вызывает lock.unlock()
200   Если (wait_handle != INVALID_HANDLE_VALUE)
201     Вызывает ::UnregisterWaitEx(wait_handle, INVALID_HANDLE_VALUE)
203   Вызывает ::CloseHandle(impl.handle_)
204   Записывает в impl.handle_ значение INVALID_HANDLE_VALUE
206   Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1614346"></a>

## boost::asio::detail::win_object_handle_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_object_handle_service.ipp, строка 210 · function

```
boost::system::error_code boost::asio::detail::win_object_handle_service::assign(win_object_handle_service::implementation_type & impl,const native_handle_type & handle,boost::system::error_code & ec)
```

AST · строки 210–224

```
214 Если (is_open(impl))
216   Записывает в ec значение boost::asio::error::already_open
217   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
218   Возвращает ec
221 Записывает в impl.handle_ значение handle
222 Записывает в ec значение boost::system::error_code()
223 Возвращает ec
```

<a id="sym-1614347"></a>

## boost::asio::detail::win_object_handle_service::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_object_handle_service.ipp, строка 226 · function

```
boost::system::error_code boost::asio::detail::win_object_handle_service::close(win_object_handle_service::implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 226–277

```
230 Если (is_open(impl))
232   Вызывает BOOST_ASIO_HANDLER_OPERATION((scheduler_.context(), "object_handle", &impl, reinterpret_cast<uintmax_t>(impl.wait_handle_), "close"))
235   Объявляет — mutex::scoped_lock lock(mutex_);
237   Объявляет — HANDLE wait_handle = impl.wait_handle_;
238   Записывает в impl.wait_handle_ значение INVALID_HANDLE_VALUE
240   Объявляет — op_queue<operation> completed_ops;
241   Цикл с условием — while (wait_op* op = impl.op_queue_.front())
243     Вызывает impl.op_queue_.pop()
244     Записывает в op->ec_ значение boost::asio::error::operation_aborted
245     Вызывает completed_ops.push(op)
251   Вызывает lock.unlock()
253   Если (wait_handle != INVALID_HANDLE_VALUE)
254     Вызывает ::UnregisterWaitEx(wait_handle, INVALID_HANDLE_VALUE)
256   Если (::CloseHandle(impl.handle_))
258     Записывает в impl.handle_ значение INVALID_HANDLE_VALUE
259     Записывает в ec значение boost::system::error_code()
261   Иначе
263     Объявляет — DWORD last_error = ::GetLastError();
264     Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
268   Вызывает scheduler_.post_deferred_completions(completed_ops)
270 Иначе
272   Записывает в ec значение boost::system::error_code()
275 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
276 Возвращает ec
```

<a id="sym-1614348"></a>

## boost::asio::detail::win_object_handle_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_object_handle_service.ipp, строка 279 · function

```
boost::system::error_code boost::asio::detail::win_object_handle_service::cancel(win_object_handle_service::implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 279–320

```
283 Если (is_open(impl))
285   Вызывает BOOST_ASIO_HANDLER_OPERATION((scheduler_.context(), "object_handle", &impl, reinterpret_cast<uintmax_t>(impl.wait_handle_), "cancel"))
288   Объявляет — mutex::scoped_lock lock(mutex_);
290   Объявляет — HANDLE wait_handle = impl.wait_handle_;
291   Записывает в impl.wait_handle_ значение INVALID_HANDLE_VALUE
293   Объявляет — op_queue<operation> completed_ops;
294   Цикл с условием — while (wait_op* op = impl.op_queue_.front())
296     Записывает в op->ec_ значение boost::asio::error::operation_aborted
297     Вызывает impl.op_queue_.pop()
298     Вызывает completed_ops.push(op)
304   Вызывает lock.unlock()
306   Если (wait_handle != INVALID_HANDLE_VALUE)
307     Вызывает ::UnregisterWaitEx(wait_handle, INVALID_HANDLE_VALUE)
309   Записывает в ec значение boost::system::error_code()
311   Вызывает scheduler_.post_deferred_completions(completed_ops)
313 Иначе
315   Записывает в ec значение boost::asio::error::bad_descriptor
318 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
319 Возвращает ec
```

<a id="sym-1614349"></a>

## boost::asio::detail::win_object_handle_service::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_object_handle_service.ipp, строка 322 · function

```
void boost::asio::detail::win_object_handle_service::wait(win_object_handle_service::implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 322–342

```
326 Выбор ветви — switch (::WaitForSingleObject(impl.handle_, INFINITE))
328   Ветка WAIT_FAILED
330     Объявляет — DWORD last_error = ::GetLastError();
331     Записывает в ec значение boost::system::error_code(last_error, boost::asio::error::get_system_category())
333     Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
334     Выходит из ближайшего цикла или switch — break;
336   Ветка WAIT_OBJECT_0
337   Ветка WAIT_ABANDONED
338   Ветка default
339     Записывает в ec значение boost::system::error_code()
340     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1614350"></a>

## boost::asio::detail::win_object_handle_service::start_wait_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_object_handle_service.ipp, строка 344 · function

```
void boost::asio::detail::win_object_handle_service::start_wait_op(win_object_handle_service::implementation_type & impl,wait_op * op)
```

AST · строки 344–373

```
347 Вызывает scheduler_.work_started()
349 Если (is_open(impl))
351   Объявляет — mutex::scoped_lock lock(mutex_);
353   Если (!shutdown_)
355     Вызывает impl.op_queue_.push(op)
359     Если (impl.op_queue_.front() == op)
360       Вызывает register_wait_callback(impl, lock)
362   Иначе
364     Вызывает lock.unlock()
365     Вызывает scheduler_.post_deferred_completion(op)
368 Иначе
370   Записывает в op->ec_ значение boost::asio::error::bad_descriptor
371   Вызывает scheduler_.post_deferred_completion(op)
```

<a id="sym-1614351"></a>

## boost::asio::detail::win_object_handle_service::register_wait_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_object_handle_service.ipp, строка 375 · function

```
void boost::asio::detail::win_object_handle_service::register_wait_callback(win_object_handle_service::implementation_type & impl,mutex::scoped_lock & lock)
```

AST · строки 375–400

```
379 Вызывает lock.lock()
381 Если (!RegisterWaitForSingleObject(&impl.wait_handle_, impl.handle_, &win_object_handle_service::wait_callback, &impl, INFINITE, WT_EXECUTEONLYONCE))
385   Объявляет — DWORD last_error = ::GetLastError();
386   Объявляет — boost::system::error_code ec(last_error, boost::asio::error::get_system_category());
389   Объявляет — op_queue<operation> completed_ops;
390   Цикл с условием — while (wait_op* op = impl.op_queue_.front())
392     Записывает в op->ec_ значение ec
393     Вызывает impl.op_queue_.pop()
394     Вызывает completed_ops.push(op)
397   Вызывает lock.unlock()
398   Вызывает scheduler_.post_deferred_completions(completed_ops)
```

<a id="sym-1614352"></a>

## boost::asio::detail::win_object_handle_service::wait_callback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_object_handle_service.ipp, строка 402 · function

```
void boost::asio::detail::win_object_handle_service::wait_callback(PVOID param,BOOLEAN)
```

AST · строки 402–444

```
404 Объявляет — implementation_type* impl = static_cast<implementation_type*>(param);
405 Объявляет — mutex::scoped_lock lock(impl->owner_->mutex_);
407 Если (impl->wait_handle_ != INVALID_HANDLE_VALUE)
409   Вызывает ::UnregisterWaitEx(impl->wait_handle_, NULL)
410   Записывает в impl->wait_handle_ значение INVALID_HANDLE_VALUE
413 Если (wait_op* op = impl->op_queue_.front())
415   Объявляет — op_queue<operation> completed_ops;
417   Записывает в op->ec_ значение boost::system::error_code()
418   Вызывает impl->op_queue_.pop()
419   Вызывает completed_ops.push(op)
421   Если (!impl->op_queue_.empty())
423     Если (!RegisterWaitForSingleObject(&impl->wait_handle_, impl->handle_, &win_object_handle_service::wait_callback, param, INFINITE, WT_EXECUTEONLYONCE))
427       Объявляет — DWORD last_error = ::GetLastError();
428       Объявляет — boost::system::error_code ec(last_error, boost::asio::error::get_system_category());
431       Цикл с условием — while ((op = impl->op_queue_.front()) != 0)
433         Записывает в op->ec_ значение ec
434         Вызывает impl->op_queue_.pop()
435         Вызывает completed_ops.push(op)
440   Объявляет — scheduler_impl& sched = impl->owner_->scheduler_;
441   Вызывает lock.unlock()
442   Вызывает sched.post_deferred_completions(completed_ops)
```

<a id="sym-1614353"></a>

## boost::asio::detail::win_static_mutex::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_static_mutex.ipp, строка 33 · function

```
void boost::asio::detail::win_static_mutex::init()
```

AST · строки 33–39

```
35 Объявляет — int error = do_init();
36 Объявляет — boost::system::error_code ec(error, boost::asio::error::get_system_category());
38 Вызывает boost::asio::detail::throw_error(ec, "static_mutex")
```

<a id="sym-1614354"></a>

## boost::asio::detail::win_static_mutex::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_static_mutex.ipp, строка 41 · function

```
int boost::asio::detail::win_static_mutex::do_init()
```

AST с фрагментами · строки 41–128

```
43 Объявляет — using namespace std;
44 Объявляет — wchar_t mutex_name[128];
45 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_SECURE_RTL)
46   Вызывает swprintf_s( #else // defined(BOOST_ASIO_HAS_SECURE_RTL) _snwprintf( #endif // defined(BOOST_ASIO_HAS_SECURE_RTL) mutex_name, 128, L"asio-58CCDC44-6264-4842-90C2-F3C545CB8AA7-%u-%p", static_cast<unsigned int>(::GetCurrentProcessId()), this)
53   Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_APP)
54     Объявляет — HANDLE mutex = ::CreateMutexExW(0, mutex_name, CREATE_MUTEX_INITIAL_OWNER, 0);
55     Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS_APP)
56       Объявляет — HANDLE mutex = ::CreateMutexW(0, TRUE, mutex_name);
58   Объявляет — DWORD last_error = ::GetLastError();
59   Если (mutex == 0)
60     Возвращает ::GetLastError()
62   Если (last_error == ERROR_ALREADY_EXISTS)
64     Ветка препроцессора — #if defined(BOOST_ASIO_WINDOWS_APP)
65       Вызывает ::WaitForSingleObjectEx(mutex, INFINITE, false)
66       Ветка препроцессора — #else // defined(BOOST_ASIO_WINDOWS_APP)
67         Вызывает ::WaitForSingleObject(mutex, INFINITE)
71   Если (initialised_)
73     Вызывает ::ReleaseMutex(mutex)
74     Вызывает ::CloseHandle(mutex)
75     Возвращает 0
78   Ветка препроцессора — #if defined(__MINGW32__)
81     Ветка препроцессора — # if defined(UNDER_CE)
82       Вызывает ::InitializeCriticalSection(&crit_section_)
83       Ветка препроцессора — # else
84         Если (!::InitializeCriticalSectionAndSpinCount(&crit_section_, 0x80000000))
86           Записывает в last_error значение ::GetLastError()
87           Вызывает ::ReleaseMutex(mutex)
88           Вызывает ::CloseHandle(mutex)
89           Возвращает last_error
92     Ветка препроцессора — #else
93       Операция — __try { # if defined(UNDER_CE) ::InitializeCriticalSection(&crit_section_); # elif defined(BOOST_ASIO_WINDOWS_APP) if (!::InitializeCriticalSectionEx(&crit_section_, 0, 0)) { last_error = ::GetLastError(); ::ReleaseMutex(mutex); ::CloseHandle(mutex); return last_error; } # else if (!::InitializeCriticalSectionAndSpinCount(&crit_section_, 0x80000000)) { last_error = ::GetLastError(); ::ReleaseMutex(mutex); ::CloseHandle(mutex); return last_error; } # endif } __except(GetExceptionCode() == STATUS_NO_MEMORY ? EXCEPTION_EXECUTE_HANDLER : EXCEPTION_CONTINUE_SEARCH) { ::ReleaseMutex(mutex); ::CloseHandle(mutex); return ERROR_OUTOFMEMORY; }
124   Записывает в initialised_ значение true
125   Вызывает ::ReleaseMutex(mutex)
126   Вызывает ::CloseHandle(mutex)
127   Возвращает 0
```

<a id="sym-1614355"></a>

## boost::asio::detail::win_thread::~win_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_thread.ipp, строка 35 · function

```
boost::asio::detail::win_thread::~win_thread()
```

AST · строки 35–41

```
37 Вызывает ::CloseHandle(thread_)
```

<a id="sym-1614356"></a>

## boost::asio::detail::win_thread::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_thread.ipp, строка 43 · function

```
void boost::asio::detail::win_thread::join()
```

AST · строки 43–57

```
45 Объявляет — HANDLE handles[2] = { exit_event_, thread_ };
46 Вызывает ::WaitForMultipleObjects(2, handles, FALSE, INFINITE)
47 Вызывает ::CloseHandle(exit_event_)
48 Если (terminate_threads())
50   Вызывает ::TerminateThread(thread_, 0)
52 Иначе
54   Вызывает ::QueueUserAPC(apc_function, thread_, 0)
55   Вызывает ::WaitForSingleObject(thread_, INFINITE)
```

<a id="sym-1614357"></a>

## boost::asio::detail::win_thread::hardware_concurrency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_thread.ipp, строка 59 · function

```
std::size_t boost::asio::detail::win_thread::hardware_concurrency()
```

AST · строки 59–64

```
61 Объявляет — SYSTEM_INFO system_info;
62 Вызывает ::GetSystemInfo(&system_info)
63 Возвращает system_info.dwNumberOfProcessors
```

<a id="sym-1614358"></a>

## boost::asio::detail::win_thread::start_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_thread.ipp, строка 66 · function

```
void boost::asio::detail::win_thread::start_thread(func_base * arg,unsigned int stack_size)
```

AST · строки 66–110

```
68 Объявляет — ::HANDLE entry_event = 0;
69 Записывает в arg->entry_event_ значение entry_event = ::CreateEventW(0, true, false, 0)
70 Если (!entry_event)
72   Объявляет — DWORD last_error = ::GetLastError();
73   Операция — delete arg
74   Объявляет — boost::system::error_code ec(last_error, boost::asio::error::get_system_category());
76   Вызывает boost::asio::detail::throw_error(ec, "thread.entry_event")
79 Записывает в arg->exit_event_ значение exit_event_ = ::CreateEventW(0, true, false, 0)
80 Если (!exit_event_)
82   Объявляет — DWORD last_error = ::GetLastError();
83   Операция — delete arg
84   Объявляет — boost::system::error_code ec(last_error, boost::asio::error::get_system_category());
86   Вызывает boost::asio::detail::throw_error(ec, "thread.exit_event")
89 Объявляет — unsigned int thread_id = 0;
90 Записывает в thread_ значение reinterpret_cast<HANDLE>(::_beginthreadex(0, stack_size, win_thread_function, arg, 0, &thread_id))
92 Если (!thread_)
94   Объявляет — DWORD last_error = ::GetLastError();
95   Операция — delete arg
96   Если (entry_event)
97     Вызывает ::CloseHandle(entry_event)
98   Если (exit_event_)
99     Вызывает ::CloseHandle(exit_event_)
100   Объявляет — boost::system::error_code ec(last_error, boost::asio::error::get_system_category());
102   Вызывает boost::asio::detail::throw_error(ec, "thread")
105 Если (entry_event)
107   Вызывает ::WaitForSingleObject(entry_event, INFINITE)
108   Вызывает ::CloseHandle(entry_event)
```

<a id="sym-1614359"></a>

## boost::asio::detail::win_thread_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_thread.ipp, строка 112 · function

```
unsigned int __stdcall boost::asio::detail::win_thread_function(void * arg)
```

AST · строки 112–134

```
114 Объявляет — win_thread::auto_func_base_ptr func = { static_cast<win_thread::func_base*>(arg) };
117 Вызывает ::SetEvent(func.ptr->entry_event_)
119 Вызывает func.ptr->run()
127 Объявляет — HANDLE exit_event = func.ptr->exit_event_;
128 Операция — delete func.ptr
129 Записывает в func.ptr значение 0
130 Вызывает ::SetEvent(exit_event)
131 Вызывает ::SleepEx(INFINITE, TRUE)
133 Возвращает 0
```

<a id="sym-1614360"></a>

## boost::asio::detail::apc_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_thread.ipp, строка 137 · function

```
void __stdcall boost::asio::detail::apc_function(ULONG)
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-1614361"></a>

## boost::asio::detail::apc_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_thread.ipp, строка 139 · function

```
void __stdcall boost::asio::detail::apc_function(ULONG_PTR)
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1614362"></a>

## boost::asio::detail::win_tss_ptr_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/win_tss_ptr.ipp, строка 32 · function

```
DWORD boost::asio::detail::win_tss_ptr_create()
```

AST · строки 32–49

```
34 Ветка препроцессора — #if defined(UNDER_CE)
35   Объявляет — const DWORD out_of_indexes = 0xFFFFFFFF;
36   Ветка препроцессора — #else
37     Объявляет — const DWORD out_of_indexes = TLS_OUT_OF_INDEXES;
40 Объявляет — DWORD tss_key = ::TlsAlloc();
41 Если (tss_key == out_of_indexes)
43   Объявляет — DWORD last_error = ::GetLastError();
44   Объявляет — boost::system::error_code ec(last_error, boost::asio::error::get_system_category());
46   Вызывает boost::asio::detail::throw_error(ec, "tss")
48 Возвращает tss_key
```

<a id="sym-1614363"></a>

## boost::asio::detail::winrt_ssocket_service_base::winrt_ssocket_service_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 33 · function

```
boost::asio::detail::winrt_ssocket_service_base::winrt_ssocket_service_base(execution_context & context)
```

AST · строки 33–40

```
35 Инициализирует — : scheduler_(use_service<scheduler_impl>(context)), async_manager_(use_service<winrt_async_manager>(context)), mutex_(), impl_list_(0)
39 Пустое тело функции.
```

<a id="sym-1614364"></a>

## boost::asio::detail::winrt_ssocket_service_base::base_shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 42 · function

```
void boost::asio::detail::winrt_ssocket_service_base::base_shutdown()
```

AST · строки 42–53

```
45 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
46 Объявляет — base_implementation_type* impl = impl_list_;
47 Цикл с условием — while (impl)
49   Объявляет — boost::system::error_code ignored_ec;
50   Вызывает close(*impl, ignored_ec)
51   Записывает в impl значение impl->next_
```

<a id="sym-1614365"></a>

## boost::asio::detail::winrt_ssocket_service_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 55 · function

```
void boost::asio::detail::winrt_ssocket_service_base::construct(winrt_ssocket_service_base::base_implementation_type & impl)
```

AST · строки 55–65

```
59 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
60 Записывает в impl.next_ значение impl_list_
61 Записывает в impl.prev_ значение 0
62 Если (impl_list_)
63   Записывает в impl_list_->prev_ значение &impl
64 Записывает в impl_list_ значение &impl
```

<a id="sym-1614366"></a>

## boost::asio::detail::winrt_ssocket_service_base::base_move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 67 · function

```
void boost::asio::detail::winrt_ssocket_service_base::base_move_construct(winrt_ssocket_service_base::base_implementation_type & impl,winrt_ssocket_service_base::base_implementation_type & other_impl)
```

AST · строки 67–82

```
72 Записывает в impl.socket_ значение other_impl.socket_
73 Записывает в other_impl.socket_ значение nullptr
76 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
77 Записывает в impl.next_ значение impl_list_
78 Записывает в impl.prev_ значение 0
79 Если (impl_list_)
80   Записывает в impl_list_->prev_ значение &impl
81 Записывает в impl_list_ значение &impl
```

<a id="sym-1614367"></a>

## boost::asio::detail::winrt_ssocket_service_base::base_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 84 · function

```
void boost::asio::detail::winrt_ssocket_service_base::base_move_assign(winrt_ssocket_service_base::base_implementation_type & impl,winrt_ssocket_service_base & other_service,winrt_ssocket_service_base::base_implementation_type & other_impl)
```

AST · строки 84–119

```
89 Объявляет — boost::system::error_code ignored_ec;
90 Вызывает close(impl, ignored_ec)
92 Если (this != &other_service)
95   Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
96   Если (impl_list_ == &impl)
97     Записывает в impl_list_ значение impl.next_
98   Если (impl.prev_)
99     Записывает в impl.prev_->next_ значение impl.next_
100   Если (impl.next_)
101     Записывает в impl.next_->prev_ значение impl.prev_
102   Записывает в impl.next_ значение 0
103   Записывает в impl.prev_ значение 0
106 Записывает в impl.socket_ значение other_impl.socket_
107 Записывает в other_impl.socket_ значение nullptr
109 Если (this != &other_service)
112   Объявляет — boost::asio::detail::mutex::scoped_lock lock(other_service.mutex_);
113   Записывает в impl.next_ значение other_service.impl_list_
114   Записывает в impl.prev_ значение 0
115   Если (other_service.impl_list_)
116     Записывает в other_service.impl_list_->prev_ значение &impl
117   Записывает в other_service.impl_list_ значение &impl
```

<a id="sym-1614368"></a>

## boost::asio::detail::winrt_ssocket_service_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 121 · function

```
void boost::asio::detail::winrt_ssocket_service_base::destroy(winrt_ssocket_service_base::base_implementation_type & impl)
```

AST · строки 121–137

```
124 Объявляет — boost::system::error_code ignored_ec;
125 Вызывает close(impl, ignored_ec)
128 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
129 Если (impl_list_ == &impl)
130   Записывает в impl_list_ значение impl.next_
131 Если (impl.prev_)
132   Записывает в impl.prev_->next_ значение impl.next_
133 Если (impl.next_)
134   Записывает в impl.next_->prev_ значение impl.prev_
135 Записывает в impl.next_ значение 0
136 Записывает в impl.prev_ значение 0
```

<a id="sym-1614369"></a>

## boost::asio::detail::winrt_ssocket_service_base::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 139 · function

```
boost::system::error_code boost::asio::detail::winrt_ssocket_service_base::close(winrt_ssocket_service_base::base_implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 139–147

```
143 Операция — delete impl.socket_
144 Записывает в impl.socket_ значение nullptr
145 Записывает в ec значение boost::system::error_code()
146 Возвращает ec
```

<a id="sym-1614370"></a>

## boost::asio::detail::winrt_ssocket_service_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 150 · function

```
winrt_ssocket_service_base::native_handle_type boost::asio::detail::winrt_ssocket_service_base::release(winrt_ssocket_service_base::base_implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 150–164

```
154 Если (!is_open(impl))
155   Возвращает nullptr
157 Вызывает cancel(impl, ec)
158 Если (ec)
159   Возвращает nullptr
161 Объявляет — native_handle_type tmp = impl.socket_;
162 Записывает в impl.socket_ значение nullptr
163 Возвращает tmp
```

<a id="sym-1614371"></a>

## boost::asio::detail::winrt_ssocket_service_base::do_get_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 166 · function

```
std::size_t boost::asio::detail::winrt_ssocket_service_base::do_get_endpoint(const base_implementation_type & impl,bool local,void * addr,std::size_t addr_len,boost::system::error_code & ec) const
```

AST с фрагментами · строки 166–229

```
170 Если (!is_open(impl))
172   Записывает в ec значение boost::asio::error::bad_descriptor
173   Возвращает addr_len
176 Защищённый блок — try
178   Объявляет — std::string addr_string = winrt_utils::string(local ? impl.socket_->Information->LocalAddress->CanonicalName : impl.socket_->Information->RemoteAddress->CanonicalName);
181   Объявляет — unsigned short port = winrt_utils::integer(local ? impl.socket_->Information->LocalPort : impl.socket_->Information->RemotePort);
184   Объявляет — unsigned long scope = 0;
186   Выбор ветви — switch (static_cast<const socket_addr_type*>(addr)->sa_family)
188     Ветка BOOST_ASIO_OS_DEF(AF_INET)
189       Если (addr_len < sizeof(sockaddr_in4_type))
191         Записывает в ec значение boost::asio::error::invalid_argument
192         Возвращает addr_len
194       Иначе
196         Вызывает socket_ops::inet_pton(BOOST_ASIO_OS_DEF(AF_INET), addr_string.c_str(), &reinterpret_cast<sockaddr_in4_type*>(addr)->sin_addr, &scope, ec)
198         Записывает в reinterpret_cast<sockaddr_in4_type*>(addr)->sin_port значение socket_ops::host_to_network_short(port)
200         Записывает в ec значение boost::system::error_code()
201         Возвращает sizeof(sockaddr_in4_type)
203     Ветка BOOST_ASIO_OS_DEF(AF_INET6)
204       Если (addr_len < sizeof(sockaddr_in6_type))
206         Записывает в ec значение boost::asio::error::invalid_argument
207         Возвращает addr_len
209       Иначе
211         Вызывает socket_ops::inet_pton(BOOST_ASIO_OS_DEF(AF_INET6), addr_string.c_str(), &reinterpret_cast<sockaddr_in6_type*>(addr)->sin6_addr, &scope, ec)
213         Записывает в reinterpret_cast<sockaddr_in6_type*>(addr)->sin6_port значение socket_ops::host_to_network_short(port)
215         Записывает в ec значение boost::system::error_code()
216         Возвращает sizeof(sockaddr_in6_type)
218     Ветка default
219       Записывает в ec значение boost::asio::error::address_family_not_supported
220       Возвращает addr_len
223   Обработчик исключения — catch (Platform::Exception^ e)
225     Записывает в ec значение boost::system::error_code(e->HResult, boost::system::system_category())
227     Возвращает addr_len
```

<a id="sym-1614372"></a>

## boost::asio::detail::winrt_ssocket_service_base::do_set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 231 · function

```
boost::system::error_code boost::asio::detail::winrt_ssocket_service_base::do_set_option(winrt_ssocket_service_base::base_implementation_type & impl,int level,int optname,const void * optval,std::size_t optlen,boost::system::error_code & ec)
```

AST с фрагментами · строки 231–286

```
236 Если (!is_open(impl))
238   Записывает в ec значение boost::asio::error::bad_descriptor
239   Возвращает ec
242 Защищённый блок — try
244   Если (level == BOOST_ASIO_OS_DEF(SOL_SOCKET) && optname == BOOST_ASIO_OS_DEF(SO_KEEPALIVE))
247     Если (optlen == sizeof(int))
249       Объявляет — int value = 0;
250       Вызывает std::memcpy(&value, optval, optlen)
251       Записывает в impl.socket_->Control->KeepAlive значение !!value
252       Записывает в ec значение boost::system::error_code()
254     Иначе
256       Записывает в ec значение boost::asio::error::invalid_argument
259   Иначе
259     Если (level == BOOST_ASIO_OS_DEF(IPPROTO_TCP) && optname == BOOST_ASIO_OS_DEF(TCP_NODELAY))
262       Если (optlen == sizeof(int))
264         Объявляет — int value = 0;
265         Вызывает std::memcpy(&value, optval, optlen)
266         Записывает в impl.socket_->Control->NoDelay значение !!value
267         Записывает в ec значение boost::system::error_code()
269       Иначе
271         Записывает в ec значение boost::asio::error::invalid_argument
274     Иначе
276       Записывает в ec значение boost::asio::error::invalid_argument
279   Обработчик исключения — catch (Platform::Exception^ e)
281     Записывает в ec значение boost::system::error_code(e->HResult, boost::system::system_category())
285 Возвращает ec
```

<a id="sym-1614373"></a>

## boost::asio::detail::winrt_ssocket_service_base::do_get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 288 · function

```
void boost::asio::detail::winrt_ssocket_service_base::do_get_option(const winrt_ssocket_service_base::base_implementation_type & impl,int level,int optname,void * optval,std::size_t * optlen,boost::system::error_code & ec) const
```

AST с фрагментами · строки 288–341

```
293 Если (!is_open(impl))
295   Записывает в ec значение boost::asio::error::bad_descriptor
296   Завершает вызов без значения
299 Защищённый блок — try
301   Если (level == BOOST_ASIO_OS_DEF(SOL_SOCKET) && optname == BOOST_ASIO_OS_DEF(SO_KEEPALIVE))
304     Если (*optlen >= sizeof(int))
306       Объявляет — int value = impl.socket_->Control->KeepAlive ? 1 : 0;
307       Вызывает std::memcpy(optval, &value, sizeof(int))
308       Записывает в *optlen значение sizeof(int)
309       Записывает в ec значение boost::system::error_code()
311     Иначе
313       Записывает в ec значение boost::asio::error::invalid_argument
316   Иначе
316     Если (level == BOOST_ASIO_OS_DEF(IPPROTO_TCP) && optname == BOOST_ASIO_OS_DEF(TCP_NODELAY))
319       Если (*optlen >= sizeof(int))
321         Объявляет — int value = impl.socket_->Control->NoDelay ? 1 : 0;
322         Вызывает std::memcpy(optval, &value, sizeof(int))
323         Записывает в *optlen значение sizeof(int)
324         Записывает в ec значение boost::system::error_code()
326       Иначе
328         Записывает в ec значение boost::asio::error::invalid_argument
331     Иначе
333       Записывает в ec значение boost::asio::error::invalid_argument
336   Обработчик исключения — catch (Platform::Exception^ e)
338     Записывает в ec значение boost::system::error_code(e->HResult, boost::system::system_category())
```

<a id="sym-1614374"></a>

## boost::asio::detail::winrt_ssocket_service_base::do_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 343 · function

```
boost::system::error_code boost::asio::detail::winrt_ssocket_service_base::do_connect(winrt_ssocket_service_base::base_implementation_type & impl,const void * addr,boost::system::error_code & ec)
```

AST с фрагментами · строки 343–390

```
347 Если (!is_open(impl))
349   Записывает в ec значение boost::asio::error::bad_descriptor
350   Возвращает ec
353 Объявляет — char addr_string[max_addr_v6_str_len];
354 Объявляет — unsigned short port;
355 Выбор ветви — switch (static_cast<const socket_addr_type*>(addr)->sa_family)
357   Ветка BOOST_ASIO_OS_DEF(AF_INET)
358     Вызывает socket_ops::inet_ntop(BOOST_ASIO_OS_DEF(AF_INET), &reinterpret_cast<const sockaddr_in4_type*>(addr)->sin_addr, addr_string, sizeof(addr_string), 0, ec)
361     Записывает в port значение socket_ops::network_to_host_short( reinterpret_cast<const sockaddr_in4_type*>(addr)->sin_port)
363     Выходит из ближайшего цикла или switch — break;
364   Ветка BOOST_ASIO_OS_DEF(AF_INET6)
365     Вызывает socket_ops::inet_ntop(BOOST_ASIO_OS_DEF(AF_INET6), &reinterpret_cast<const sockaddr_in6_type*>(addr)->sin6_addr, addr_string, sizeof(addr_string), 0, ec)
368     Записывает в port значение socket_ops::network_to_host_short( reinterpret_cast<const sockaddr_in6_type*>(addr)->sin6_port)
370     Выходит из ближайшего цикла или switch — break;
371   Ветка default
372     Записывает в ec значение boost::asio::error::address_family_not_supported
373     Возвращает ec
376 Если (!ec)
376   Защищённый блок — try
378     Вызывает async_manager_.sync(impl.socket_->ConnectAsync( ref new Windows::Networking::HostName( winrt_utils::string(addr_string)), winrt_utils::string(port)), ec)
383     Обработчик исключения — catch (Platform::Exception^ e)
385       Записывает в ec значение boost::system::error_code(e->HResult, boost::system::system_category())
389 Возвращает ec
```

<a id="sym-1614375"></a>

## boost::asio::detail::winrt_ssocket_service_base::start_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 392 · function

```
void boost::asio::detail::winrt_ssocket_service_base::start_connect_op(winrt_ssocket_service_base::base_implementation_type & impl,const void * addr,winrt_async_op<void> * op,bool is_continuation)
```

AST с фрагментами · строки 392–445

```
396 Если (!is_open(impl))
398   Записывает в op->ec_ значение boost::asio::error::bad_descriptor
399   Вызывает scheduler_.post_immediate_completion(op, is_continuation)
400   Завершает вызов без значения
403 Объявляет — char addr_string[max_addr_v6_str_len];
404 Объявляет — unsigned short port = 0;
405 Выбор ветви — switch (static_cast<const socket_addr_type*>(addr)->sa_family)
407   Ветка BOOST_ASIO_OS_DEF(AF_INET)
408     Вызывает socket_ops::inet_ntop(BOOST_ASIO_OS_DEF(AF_INET), &reinterpret_cast<const sockaddr_in4_type*>(addr)->sin_addr, addr_string, sizeof(addr_string), 0, op->ec_)
411     Записывает в port значение socket_ops::network_to_host_short( reinterpret_cast<const sockaddr_in4_type*>(addr)->sin_port)
413     Выходит из ближайшего цикла или switch — break;
414   Ветка BOOST_ASIO_OS_DEF(AF_INET6)
415     Вызывает socket_ops::inet_ntop(BOOST_ASIO_OS_DEF(AF_INET6), &reinterpret_cast<const sockaddr_in6_type*>(addr)->sin6_addr, addr_string, sizeof(addr_string), 0, op->ec_)
418     Записывает в port значение socket_ops::network_to_host_short( reinterpret_cast<const sockaddr_in6_type*>(addr)->sin6_port)
420     Выходит из ближайшего цикла или switch — break;
421   Ветка default
422     Записывает в op->ec_ значение boost::asio::error::address_family_not_supported
423     Выходит из ближайшего цикла или switch — break;
426 Если (op->ec_)
428   Вызывает scheduler_.post_immediate_completion(op, is_continuation)
429   Завершает вызов без значения
432 Защищённый блок — try
434   Вызывает async_manager_.async(impl.socket_->ConnectAsync( ref new Windows::Networking::HostName( winrt_utils::string(addr_string)), winrt_utils::string(port)), op)
439   Обработчик исключения — catch (Platform::Exception^ e)
441     Записывает в op->ec_ значение boost::system::error_code( e->HResult, boost::system::system_category())
443     Вызывает scheduler_.post_immediate_completion(op, is_continuation)
```

<a id="sym-1614376"></a>

## boost::asio::detail::winrt_ssocket_service_base::do_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 447 · function

```
std::size_t boost::asio::detail::winrt_ssocket_service_base::do_send(winrt_ssocket_service_base::base_implementation_type & impl,const boost::asio::const_buffer & data,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST с фрагментами · строки 447–484

```
452 Если (flags)
454   Записывает в ec значение boost::asio::error::operation_not_supported
455   Возвращает 0
458 Если (!is_open(impl))
460   Записывает в ec значение boost::asio::error::bad_descriptor
461   Возвращает 0
464 Защищённый блок — try
466   Объявляет — buffer_sequence_adapter<boost::asio::const_buffer, boost::asio::const_buffer> bufs(boost::asio::buffer(data));
469   Если (bufs.all_empty())
471     Записывает в ec значение boost::system::error_code()
472     Возвращает 0
475   Возвращает async_manager_.sync( impl.socket_->OutputStream->WriteAsync(bufs.buffers()[0]), ec)
478   Обработчик исключения — catch (Platform::Exception^ e)
480     Записывает в ec значение boost::system::error_code(e->HResult, boost::system::system_category())
482     Возвращает 0
```

<a id="sym-1614377"></a>

## boost::asio::detail::winrt_ssocket_service_base::start_send_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 486 · function

```
void boost::asio::detail::winrt_ssocket_service_base::start_send_op(winrt_ssocket_service_base::base_implementation_type & impl,const boost::asio::const_buffer & data,socket_base::message_flags flags,winrt_async_op<unsigned int> * op,bool is_continuation)
```

AST с фрагментами · строки 486–525

```
491 Если (flags)
493   Записывает в op->ec_ значение boost::asio::error::operation_not_supported
494   Вызывает scheduler_.post_immediate_completion(op, is_continuation)
495   Завершает вызов без значения
498 Если (!is_open(impl))
500   Записывает в op->ec_ значение boost::asio::error::bad_descriptor
501   Вызывает scheduler_.post_immediate_completion(op, is_continuation)
502   Завершает вызов без значения
505 Защищённый блок — try
507   Объявляет — buffer_sequence_adapter<boost::asio::const_buffer, boost::asio::const_buffer> bufs(boost::asio::buffer(data));
510   Если (bufs.all_empty())
512     Вызывает scheduler_.post_immediate_completion(op, is_continuation)
513     Завершает вызов без значения
516   Вызывает async_manager_.async( impl.socket_->OutputStream->WriteAsync(bufs.buffers()[0]), op)
519   Обработчик исключения — catch (Platform::Exception^ e)
521     Записывает в op->ec_ значение boost::system::error_code(e->HResult, boost::system::system_category())
523     Вызывает scheduler_.post_immediate_completion(op, is_continuation)
```

<a id="sym-1614378"></a>

## boost::asio::detail::winrt_ssocket_service_base::do_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 527 · function

```
std::size_t boost::asio::detail::winrt_ssocket_service_base::do_receive(winrt_ssocket_service_base::base_implementation_type & impl,const boost::asio::mutable_buffer & data,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST с фрагментами · строки 527–574

```
532 Если (flags)
534   Записывает в ec значение boost::asio::error::operation_not_supported
535   Возвращает 0
538 Если (!is_open(impl))
540   Записывает в ec значение boost::asio::error::bad_descriptor
541   Возвращает 0
544 Защищённый блок — try
546   Объявляет — buffer_sequence_adapter<boost::asio::mutable_buffer, boost::asio::mutable_buffer> bufs(boost::asio::buffer(data));
549   Если (bufs.all_empty())
551     Записывает в ec значение boost::system::error_code()
552     Возвращает 0
555   Вызывает async_manager_.sync( impl.socket_->InputStream->ReadAsync( bufs.buffers()[0], bufs.buffers()[0]->Capacity, Windows::Storage::Streams::InputStreamOptions::Partial), ec)
560   Объявляет — std::size_t bytes_transferred = bufs.buffers()[0]->Length;
561   Если (bytes_transferred == 0 && !ec)
563     Записывает в ec значение boost::asio::error::eof
566   Возвращает bytes_transferred
568   Обработчик исключения — catch (Platform::Exception^ e)
570     Записывает в ec значение boost::system::error_code(e->HResult, boost::system::system_category())
572     Возвращает 0
```

<a id="sym-1614379"></a>

## boost::asio::detail::winrt_ssocket_service_base::start_receive_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 576 · function

```
void boost::asio::detail::winrt_ssocket_service_base::start_receive_op(winrt_ssocket_service_base::base_implementation_type & impl,const boost::asio::mutable_buffer & data,socket_base::message_flags flags,winrt_async_op<Windows::Storage::Streams::IBuffer^> * op,bool is_continuation)
```

AST с фрагментами · строки 576–618

```
582 Если (flags)
584   Записывает в op->ec_ значение boost::asio::error::operation_not_supported
585   Вызывает scheduler_.post_immediate_completion(op, is_continuation)
586   Завершает вызов без значения
589 Если (!is_open(impl))
591   Записывает в op->ec_ значение boost::asio::error::bad_descriptor
592   Вызывает scheduler_.post_immediate_completion(op, is_continuation)
593   Завершает вызов без значения
596 Защищённый блок — try
598   Объявляет — buffer_sequence_adapter<boost::asio::mutable_buffer, boost::asio::mutable_buffer> bufs(boost::asio::buffer(data));
601   Если (bufs.all_empty())
603     Вызывает scheduler_.post_immediate_completion(op, is_continuation)
604     Завершает вызов без значения
607   Вызывает async_manager_.async( impl.socket_->InputStream->ReadAsync( bufs.buffers()[0], bufs.buffers()[0]->Capacity, Windows::Storage::Streams::InputStreamOptions::Partial), op)
612   Обработчик исключения — catch (Platform::Exception^ e)
614     Записывает в op->ec_ значение boost::system::error_code(e->HResult, boost::system::system_category())
616     Вызывает scheduler_.post_immediate_completion(op, is_continuation)
```

<a id="sym-1614380"></a>

## boost::asio::detail::winrt_timer_scheduler::add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_timer_scheduler.hpp, строка 29 · function

```
void boost::asio::detail::winrt_timer_scheduler::add_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_add_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает do_add_timer_queue(queue)
```

<a id="sym-1614381"></a>

## boost::asio::detail::winrt_timer_scheduler::remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_timer_scheduler.hpp, строка 36 · function

```
void boost::asio::detail::winrt_timer_scheduler::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_remove_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает do_remove_timer_queue(queue)
```

<a id="sym-1614382"></a>

## boost::asio::detail::winrt_timer_scheduler::schedule_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_timer_scheduler.hpp, строка 42 · function

```
void boost::asio::detail::winrt_timer_scheduler::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

AST · строки 42–58

```
46 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
48 Если (shutdown_)
50   Вызывает scheduler_.post_immediate_completion(op, false)
51   Завершает вызов без значения
54 Объявляет — bool earliest = queue.enqueue_timer(time, timer, op);
55 Вызывает scheduler_.work_started()
56 Если (earliest)
57   Вызывает event_.signal(lock)
```

<a id="sym-1614383"></a>

## boost::asio::detail::winrt_timer_scheduler::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_timer_scheduler.hpp, строка 61 · function

```
std::size_t boost::asio::detail::winrt_timer_scheduler::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled)
```

AST · строки 61–71

```
65 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
66 Объявляет — op_queue<operation> ops;
67 Объявляет — std::size_t n = queue.cancel_timer(timer, ops, max_cancelled);
68 Вызывает lock.unlock()
69 Вызывает scheduler_.post_deferred_completions(ops)
70 Возвращает n
```

<a id="sym-1614384"></a>

## boost::asio::detail::winrt_timer_scheduler::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_timer_scheduler.hpp, строка 74 · function

```
void boost::asio::detail::winrt_timer_scheduler::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & to,typename timer_queue<Time_Traits>::per_timer_data & from)
```

AST · строки 74–84

```
78 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
79 Объявляет — op_queue<operation> ops;
80 Вызывает queue.cancel_timer(to, ops)
81 Вызывает queue.move_timer(to, from)
82 Вызывает lock.unlock()
83 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-1614385"></a>

## boost::asio::detail::winrt_timer_scheduler::winrt_timer_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_timer_scheduler.ipp, строка 31 · function

```
boost::asio::detail::winrt_timer_scheduler::winrt_timer_scheduler(execution_context & context)
```

AST · строки 31–43

```
32 Инициализирует — : execution_context_service_base<winrt_timer_scheduler>(context), scheduler_(use_service<scheduler_impl>(context)), mutex_(), event_(), timer_queues_(), thread_(0), stop_thread_(false), shutdown_(false)
41 Записывает в thread_ значение new boost::asio::detail::thread( bind_handler(&winrt_timer_scheduler::call_run_thread, this))
```

<a id="sym-1614386"></a>

## boost::asio::detail::winrt_timer_scheduler::~winrt_timer_scheduler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_timer_scheduler.ipp, строка 45 · function

```
boost::asio::detail::winrt_timer_scheduler::~winrt_timer_scheduler()
```

Передаёт управление shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает shutdown()
```

<a id="sym-1614387"></a>

## boost::asio::detail::winrt_timer_scheduler::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_timer_scheduler.ipp, строка 50 · function

```
void boost::asio::detail::winrt_timer_scheduler::shutdown()
```

AST · строки 50–68

```
52 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
53 Записывает в shutdown_ значение true
54 Записывает в stop_thread_ значение true
55 Вызывает event_.signal(lock)
56 Вызывает lock.unlock()
58 Если (thread_)
60   Вызывает thread_->join()
61   Операция — delete thread_
62   Записывает в thread_ значение 0
65 Объявляет — op_queue<operation> ops;
66 Вызывает timer_queues_.get_all_timers(ops)
67 Вызывает scheduler_.abandon_operations(ops)
```

<a id="sym-1614388"></a>

## boost::asio::detail::winrt_timer_scheduler::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_timer_scheduler.ipp, строка 70 · function

```
void boost::asio::detail::winrt_timer_scheduler::notify_fork(execution_context::fork_event)
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-1614389"></a>

## boost::asio::detail::winrt_timer_scheduler::init_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_timer_scheduler.ipp, строка 74 · function

```
void boost::asio::detail::winrt_timer_scheduler::init_task()
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-1614390"></a>

## boost::asio::detail::winrt_timer_scheduler::run_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_timer_scheduler.ipp, строка 78 · function

```
void boost::asio::detail::winrt_timer_scheduler::run_thread()
```

AST · строки 78–96

```
80 Объявляет — boost::asio::detail::mutex::scoped_lock lock(mutex_);
81 Цикл с условием — while (!stop_thread_)
83   Объявляет — const long max_wait_duration = 5 * 60 * 1000000;
84   Объявляет — long wait_duration = timer_queues_.wait_duration_usec(max_wait_duration);
85   Вызывает event_.wait_for_usec(lock, wait_duration)
86   Вызывает event_.clear(lock)
87   Объявляет — op_queue<operation> ops;
88   Вызывает timer_queues_.get_ready_timers(ops)
89   Если (!ops.empty())
91     Вызывает lock.unlock()
92     Вызывает scheduler_.post_deferred_completions(ops)
93     Вызывает lock.lock()
```

<a id="sym-1614391"></a>

## boost::asio::detail::winrt_timer_scheduler::call_run_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_timer_scheduler.ipp, строка 98 · function

```
void boost::asio::detail::winrt_timer_scheduler::call_run_thread(winrt_timer_scheduler * scheduler)
```

Передаёт управление scheduler->run_thread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает scheduler->run_thread()
```

<a id="sym-1614392"></a>

## boost::asio::detail::winrt_timer_scheduler::do_add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_timer_scheduler.ipp, строка 103 · function

```
void boost::asio::detail::winrt_timer_scheduler::do_add_timer_queue(timer_queue_base & queue)
```

AST · строки 103–107

```
105 Объявляет — mutex::scoped_lock lock(mutex_);
106 Вызывает timer_queues_.insert(&queue)
```

<a id="sym-1614393"></a>

## boost::asio::detail::winrt_timer_scheduler::do_remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winrt_timer_scheduler.ipp, строка 109 · function

```
void boost::asio::detail::winrt_timer_scheduler::do_remove_timer_queue(timer_queue_base & queue)
```

AST · строки 109–113

```
111 Объявляет — mutex::scoped_lock lock(mutex_);
112 Вызывает timer_queues_.erase(&queue)
```

<a id="sym-1614394"></a>

## boost::asio::detail::winsock_init_base::startup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winsock_init.ipp, строка 33 · function

```
void boost::asio::detail::winsock_init_base::startup(data & d,unsigned char major,unsigned char minor)
```

AST · строки 33–42

```
36 Если (::InterlockedIncrement(&d.init_count_) == 1)
38   Объявляет — WSADATA wsa_data;
39   Объявляет — long result = ::WSAStartup(MAKEWORD(major, minor), &wsa_data);
40   Вызывает ::InterlockedExchange(&d.result_, result)
```

<a id="sym-1614395"></a>

## boost::asio::detail::winsock_init_base::manual_startup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winsock_init.ipp, строка 44 · function

```
void boost::asio::detail::winsock_init_base::manual_startup(data & d)
```

AST · строки 44–50

```
46 Если (::InterlockedIncrement(&d.init_count_) == 1)
48   Вызывает ::InterlockedExchange(&d.result_, 0)
```

<a id="sym-1614396"></a>

## boost::asio::detail::winsock_init_base::cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winsock_init.ipp, строка 52 · function

```
void boost::asio::detail::winsock_init_base::cleanup(data & d)
```

AST · строки 52–58

```
54 Если (::InterlockedDecrement(&d.init_count_) == 0)
56   Вызывает ::WSACleanup()
```

<a id="sym-1614397"></a>

## boost::asio::detail::winsock_init_base::manual_cleanup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winsock_init.ipp, строка 60 · function

```
void boost::asio::detail::winsock_init_base::manual_cleanup(data & d)
```

AST · строки 60–63

```
62 Вызывает ::InterlockedDecrement(&d.init_count_)
```

<a id="sym-1614398"></a>

## boost::asio::detail::winsock_init_base::throw_on_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/impl/winsock_init.ipp, строка 65 · function

```
void boost::asio::detail::winsock_init_base::throw_on_error(data & d)
```

AST · строки 65–74

```
67 Объявляет — long result = ::InterlockedExchangeAdd(&d.result_, 0);
68 Если (result != 0)
70   Объявляет — boost::system::error_code ec(result, boost::asio::error::get_system_category());
72   Вызывает boost::asio::detail::throw_error(ec, "winsock")
```

<a id="sym-1614399"></a>

## boost::asio::detail::initiate_defer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_defer.hpp, строка 38 · function

```
void boost::asio::detail::initiate_defer::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<associated_executor_t<decay_t<CompletionHandler>>>::value> * =0) const
```

AST · строки 38–58

```
45 Объявляет — associated_executor_t<decay_t<CompletionHandler>> ex( (get_associated_executor)(handler));
48 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
51 Вызывает boost::asio::prefer( boost::asio::require(ex, execution::blocking.never), execution::relationship.continuation, execution::allocator(alloc) ).execute( boost::asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)))
```

<a id="sym-1614400"></a>

## boost::asio::detail::initiate_defer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_defer.hpp, строка 61 · function

```
void boost::asio::detail::initiate_defer::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<associated_executor_t<decay_t<CompletionHandler>>>::value> * =0) const
```

AST · строки 61–76

```
68 Объявляет — associated_executor_t<decay_t<CompletionHandler>> ex( (get_associated_executor)(handler));
71 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
74 Вызывает ex.defer(boost::asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)), alloc)
```

<a id="sym-1614401"></a>

## boost::asio::detail::initiate_defer_with_executor::initiate_defer_with_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_defer.hpp, строка 85 · function

```
boost::asio::detail::initiate_defer_with_executor::initiate_defer_with_executor(const Executor & ex)
```

AST · строки 85–88

```
86 Инициализирует — : ex_(ex)
87 Пустое тело функции.
```

<a id="sym-1614402"></a>

## boost::asio::detail::initiate_defer_with_executor::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_defer.hpp, строка 90 · function

```
executor_type boost::asio::detail::initiate_defer_with_executor::get_executor() const
```

AST · строки 90–93

```
92 Возвращает ex_
```

<a id="sym-1614403"></a>

## boost::asio::detail::initiate_defer_with_executor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_defer.hpp, строка 96 · function

```
void boost::asio::detail::initiate_defer_with_executor::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<!detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 96–119

```
109 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
112 Вызывает boost::asio::prefer( boost::asio::require(ex_, execution::blocking.never), execution::relationship.continuation, execution::allocator(alloc) ).execute( boost::asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)))
```

<a id="sym-1614404"></a>

## boost::asio::detail::initiate_defer_with_executor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_defer.hpp, строка 122 · function

```
void boost::asio::detail::initiate_defer_with_executor::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 122–150

```
135 Операция — typedef decay_t<CompletionHandler> handler_t;
137 Операция — typedef associated_executor_t<handler_t, Executor> handler_ex_t;
138 Объявляет — handler_ex_t handler_ex((get_associated_executor)(handler, ex_));
140 Объявляет — associated_allocator_t<handler_t> alloc( (get_associated_allocator)(handler));
143 Вызывает boost::asio::prefer( boost::asio::require(ex_, execution::blocking.never), execution::relationship.continuation, execution::allocator(alloc) ).execute( detail::work_dispatcher<handler_t, handler_ex_t>( static_cast<CompletionHandler&&>(handler), handler_ex))
```

<a id="sym-1614405"></a>

## boost::asio::detail::initiate_defer_with_executor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_defer.hpp, строка 153 · function

```
void boost::asio::detail::initiate_defer_with_executor::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<!detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 153–171

```
166 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
169 Вызывает ex_.defer(boost::asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)), alloc)
```

<a id="sym-1614406"></a>

## boost::asio::detail::initiate_defer_with_executor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_defer.hpp, строка 174 · function

```
void boost::asio::detail::initiate_defer_with_executor::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 174–197

```
187 Операция — typedef decay_t<CompletionHandler> handler_t;
189 Операция — typedef associated_executor_t<handler_t, Executor> handler_ex_t;
190 Объявляет — handler_ex_t handler_ex((get_associated_executor)(handler, ex_));
192 Объявляет — associated_allocator_t<handler_t> alloc( (get_associated_allocator)(handler));
195 Вызывает ex_.defer(detail::work_dispatcher<handler_t, handler_ex_t>( static_cast<CompletionHandler&&>(handler), handler_ex), alloc)
```

<a id="sym-1614407"></a>

## boost::asio::detail::initiate_dispatch::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_dispatch.hpp, строка 36 · function

```
void boost::asio::detail::initiate_dispatch::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<associated_executor_t<decay_t<CompletionHandler>>>::value> * =0) const
```

AST · строки 36–52

```
43 Объявляет — associated_executor_t<decay_t<CompletionHandler>> ex( (get_associated_executor)(handler));
46 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
49 Вызывает boost::asio::prefer(ex, execution::allocator(alloc)).execute( boost::asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)))
```

<a id="sym-1614408"></a>

## boost::asio::detail::initiate_dispatch::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_dispatch.hpp, строка 55 · function

```
void boost::asio::detail::initiate_dispatch::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<associated_executor_t<decay_t<CompletionHandler>>>::value> * =0) const
```

AST · строки 55–70

```
62 Объявляет — associated_executor_t<decay_t<CompletionHandler>> ex( (get_associated_executor)(handler));
65 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
68 Вызывает ex.dispatch(boost::asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)), alloc)
```

<a id="sym-1614409"></a>

## boost::asio::detail::initiate_dispatch_with_executor::initiate_dispatch_with_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_dispatch.hpp, строка 79 · function

```
boost::asio::detail::initiate_dispatch_with_executor::initiate_dispatch_with_executor(const Executor & ex)
```

AST · строки 79–82

```
80 Инициализирует — : ex_(ex)
81 Пустое тело функции.
```

<a id="sym-1614410"></a>

## boost::asio::detail::initiate_dispatch_with_executor::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_dispatch.hpp, строка 84 · function

```
executor_type boost::asio::detail::initiate_dispatch_with_executor::get_executor() const
```

AST · строки 84–87

```
86 Возвращает ex_
```

<a id="sym-1614411"></a>

## boost::asio::detail::initiate_dispatch_with_executor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_dispatch.hpp, строка 90 · function

```
void boost::asio::detail::initiate_dispatch_with_executor::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<!detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 90–109

```
103 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
106 Вызывает boost::asio::prefer(ex_, execution::allocator(alloc)).execute( boost::asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)))
```

<a id="sym-1614412"></a>

## boost::asio::detail::initiate_dispatch_with_executor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_dispatch.hpp, строка 112 · function

```
void boost::asio::detail::initiate_dispatch_with_executor::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 112–136

```
125 Операция — typedef decay_t<CompletionHandler> handler_t;
127 Операция — typedef associated_executor_t<handler_t, Executor> handler_ex_t;
128 Объявляет — handler_ex_t handler_ex((get_associated_executor)(handler, ex_));
130 Объявляет — associated_allocator_t<handler_t> alloc( (get_associated_allocator)(handler));
133 Вызывает boost::asio::prefer(ex_, execution::allocator(alloc)).execute( detail::work_dispatcher<handler_t, handler_ex_t>( static_cast<CompletionHandler&&>(handler), handler_ex))
```

<a id="sym-1614413"></a>

## boost::asio::detail::initiate_dispatch_with_executor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_dispatch.hpp, строка 139 · function

```
void boost::asio::detail::initiate_dispatch_with_executor::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<!detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 139–157

```
152 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
155 Вызывает ex_.dispatch(boost::asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)), alloc)
```

<a id="sym-1614414"></a>

## boost::asio::detail::initiate_dispatch_with_executor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_dispatch.hpp, строка 160 · function

```
void boost::asio::detail::initiate_dispatch_with_executor::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 160–183

```
173 Операция — typedef decay_t<CompletionHandler> handler_t;
175 Операция — typedef associated_executor_t<handler_t, Executor> handler_ex_t;
176 Объявляет — handler_ex_t handler_ex((get_associated_executor)(handler, ex_));
178 Объявляет — associated_allocator_t<handler_t> alloc( (get_associated_allocator)(handler));
181 Вызывает ex_.dispatch(detail::work_dispatcher<handler_t, handler_ex_t>( static_cast<CompletionHandler&&>(handler), handler_ex), alloc)
```

<a id="sym-1614415"></a>

## boost::asio::detail::initiate_post::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_post.hpp, строка 38 · function

```
void boost::asio::detail::initiate_post::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<associated_executor_t<decay_t<CompletionHandler>>>::value> * =0) const
```

AST · строки 38–58

```
45 Объявляет — associated_executor_t<decay_t<CompletionHandler>> ex( (get_associated_executor)(handler));
48 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
51 Вызывает boost::asio::prefer( boost::asio::require(ex, execution::blocking.never), execution::relationship.fork, execution::allocator(alloc) ).execute( boost::asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)))
```

<a id="sym-1614416"></a>

## boost::asio::detail::initiate_post::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_post.hpp, строка 61 · function

```
void boost::asio::detail::initiate_post::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<associated_executor_t<decay_t<CompletionHandler>>>::value> * =0) const
```

AST · строки 61–76

```
68 Объявляет — associated_executor_t<decay_t<CompletionHandler>> ex( (get_associated_executor)(handler));
71 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
74 Вызывает ex.post(boost::asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)), alloc)
```

<a id="sym-1614417"></a>

## boost::asio::detail::initiate_post_with_executor::initiate_post_with_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_post.hpp, строка 85 · function

```
boost::asio::detail::initiate_post_with_executor::initiate_post_with_executor(const Executor & ex)
```

AST · строки 85–88

```
86 Инициализирует — : ex_(ex)
87 Пустое тело функции.
```

<a id="sym-1614418"></a>

## boost::asio::detail::initiate_post_with_executor::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_post.hpp, строка 90 · function

```
executor_type boost::asio::detail::initiate_post_with_executor::get_executor() const
```

AST · строки 90–93

```
92 Возвращает ex_
```

<a id="sym-1614419"></a>

## boost::asio::detail::initiate_post_with_executor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_post.hpp, строка 96 · function

```
void boost::asio::detail::initiate_post_with_executor::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<!detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 96–119

```
109 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
112 Вызывает boost::asio::prefer( boost::asio::require(ex_, execution::blocking.never), execution::relationship.fork, execution::allocator(alloc) ).execute( boost::asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)))
```

<a id="sym-1614420"></a>

## boost::asio::detail::initiate_post_with_executor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_post.hpp, строка 122 · function

```
void boost::asio::detail::initiate_post_with_executor::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 122–150

```
135 Операция — typedef decay_t<CompletionHandler> handler_t;
137 Операция — typedef associated_executor_t<handler_t, Executor> handler_ex_t;
138 Объявляет — handler_ex_t handler_ex((get_associated_executor)(handler, ex_));
140 Объявляет — associated_allocator_t<handler_t> alloc( (get_associated_allocator)(handler));
143 Вызывает boost::asio::prefer( boost::asio::require(ex_, execution::blocking.never), execution::relationship.fork, execution::allocator(alloc) ).execute( detail::work_dispatcher<handler_t, handler_ex_t>( static_cast<CompletionHandler&&>(handler), handler_ex))
```

<a id="sym-1614421"></a>

## boost::asio::detail::initiate_post_with_executor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_post.hpp, строка 153 · function

```
void boost::asio::detail::initiate_post_with_executor::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<!detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 153–171

```
166 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
169 Вызывает ex_.post(boost::asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)), alloc)
```

<a id="sym-1614422"></a>

## boost::asio::detail::initiate_post_with_executor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiate_post.hpp, строка 174 · function

```
void boost::asio::detail::initiate_post_with_executor::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 174–197

```
187 Операция — typedef decay_t<CompletionHandler> handler_t;
189 Операция — typedef associated_executor_t<handler_t, Executor> handler_ex_t;
190 Объявляет — handler_ex_t handler_ex((get_associated_executor)(handler, ex_));
192 Объявляет — associated_allocator_t<handler_t> alloc( (get_associated_allocator)(handler));
195 Вызывает ex_.post(detail::work_dispatcher<handler_t, handler_ex_t>( static_cast<CompletionHandler&&>(handler), handler_ex), alloc)
```

<a id="sym-1614423"></a>

## boost::asio::detail::initiation_base::initiation_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiation_base.hpp, строка 32 · function

```
boost::asio::detail::initiation_base::initiation_base(I && initiation)
```

AST · строки 32–35

```
33 Инициализирует — : Initiation(static_cast<I&&>(initiation))
34 Пустое тело функции.
```

<a id="sym-1614424"></a>

## boost::asio::detail::initiation_base::initiation_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiation_base.hpp, строка 43 · function

```
boost::asio::detail::initiation_base::initiation_base(I && initiation)
```

AST · строки 43–46

```
44 Инициализирует — : initiation_(static_cast<I&&>(initiation))
45 Пустое тело функции.
```

<a id="sym-1614425"></a>

## boost::asio::detail::initiation_base::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/initiation_base.hpp, строка 49 · function

```
void boost::asio::detail::initiation_base::operator ()(Args &&...args) const
```

AST · строки 49–52

```
51 Вызывает initiation_(static_cast<Args&&>(args)...)
```

<a id="sym-1614426"></a>

## boost::asio::detail::io_control::bytes_readable::bytes_readable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_control.hpp, строка 34 · function

```
boost::asio::detail::io_control::bytes_readable::bytes_readable()
```

AST · строки 34–37

```
35 Инициализирует — : value_(0)
36 Пустое тело функции.
```

<a id="sym-1614427"></a>

## boost::asio::detail::io_control::bytes_readable::bytes_readable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_control.hpp, строка 40 · function

```
boost::asio::detail::io_control::bytes_readable::bytes_readable(std::size_t value)
```

AST · строки 40–43

```
41 Инициализирует — : value_(static_cast<detail::ioctl_arg_type>(value))
42 Пустое тело функции.
```

<a id="sym-1614428"></a>

## boost::asio::detail::io_control::bytes_readable::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_control.hpp, строка 46 · function

```
int boost::asio::detail::io_control::bytes_readable::name() const
```

AST · строки 46–49

```
48 Возвращает static_cast<int>(BOOST_ASIO_OS_DEF(FIONREAD))
```

<a id="sym-1614429"></a>

## boost::asio::detail::io_control::bytes_readable::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_control.hpp, строка 52 · function

```
void boost::asio::detail::io_control::bytes_readable::set(std::size_t value)
```

AST · строки 52–55

```
54 Записывает в value_ значение static_cast<detail::ioctl_arg_type>(value)
```

<a id="sym-1614430"></a>

## boost::asio::detail::io_control::bytes_readable::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_control.hpp, строка 58 · function

```
std::size_t boost::asio::detail::io_control::bytes_readable::get() const
```

AST · строки 58–61

```
60 Возвращает static_cast<std::size_t>(value_)
```

<a id="sym-1614431"></a>

## boost::asio::detail::io_control::bytes_readable::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_control.hpp, строка 64 · function

```
detail::ioctl_arg_type * boost::asio::detail::io_control::bytes_readable::data()
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 64–67

```
66 Возвращает &value_
```

<a id="sym-1614432"></a>

## boost::asio::detail::io_control::bytes_readable::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_control.hpp, строка 70 · function

```
const detail::ioctl_arg_type * boost::asio::detail::io_control::bytes_readable::data() const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 70–73

```
72 Возвращает &value_
```

<a id="sym-1614433"></a>

## boost::asio::detail::io_object_impl::io_object_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_object_impl.hpp, строка 47 · function

```
boost::asio::detail::io_object_impl::io_object_impl(int,const executor_type & ex)
```

AST · строки 47–53

```
48 Инициализирует — : service_(&boost::asio::use_service<IoObjectService>( io_object_impl::get_context(ex))), executor_(ex)
52 Вызывает service_->construct(implementation_)
```

<a id="sym-1614434"></a>

## boost::asio::detail::io_object_impl::io_object_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_object_impl.hpp, строка 57 · function

```
boost::asio::detail::io_object_impl::io_object_impl(int,int,ExecutionContext & context)
```

AST · строки 57–62

```
58 Инициализирует — : service_(&boost::asio::use_service<IoObjectService>(context)), executor_(context.get_executor())
61 Вызывает service_->construct(implementation_)
```

<a id="sym-1614435"></a>

## boost::asio::detail::io_object_impl::io_object_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_object_impl.hpp, строка 65 · function

```
boost::asio::detail::io_object_impl::io_object_impl(io_object_impl && other)
```

AST · строки 65–70

```
66 Инициализирует — : service_(&other.get_service()), executor_(other.get_executor())
69 Вызывает service_->move_construct(implementation_, other.implementation_)
```

<a id="sym-1614436"></a>

## boost::asio::detail::io_object_impl::io_object_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_object_impl.hpp, строка 74 · function

```
boost::asio::detail::io_object_impl::io_object_impl(io_object_impl<IoObjectService,Executor1> && other)
```

AST · строки 74–79

```
75 Инициализирует — : service_(&other.get_service()), executor_(other.get_executor())
78 Вызывает service_->move_construct(implementation_, other.get_implementation())
```

<a id="sym-1614437"></a>

## boost::asio::detail::io_object_impl::io_object_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_object_impl.hpp, строка 83 · function

```
boost::asio::detail::io_object_impl::io_object_impl(io_object_impl<IoObjectService1,Executor1> && other)
```

AST · строки 83–90

```
84 Инициализирует — : service_(&boost::asio::use_service<IoObjectService>( io_object_impl::get_context(other.get_executor()))), executor_(other.get_executor())
88 Вызывает service_->converting_move_construct(implementation_, other.get_service(), other.get_implementation())
```

<a id="sym-1614438"></a>

## boost::asio::detail::io_object_impl::~io_object_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_object_impl.hpp, строка 93 · function

```
boost::asio::detail::io_object_impl::~io_object_impl()
```

Передаёт управление service_->destroy с аргументами implementation_. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает service_->destroy(implementation_)
```

<a id="sym-1614439"></a>

## boost::asio::detail::io_object_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_object_impl.hpp, строка 99 · function

```
io_object_impl & boost::asio::detail::io_object_impl::operator =(io_object_impl && other)
```

Границы Ctags · строки 99–110

```
101 Если (this != &other)
103   Вызывает service_->move_assign(implementation_, *other.service_, other.implementation_)
105   Вызывает executor_.~executor_type()
106   Операция — new (&executor_) executor_type(other.executor_)
107   Записывает в service_ значение other.service_
109 Возвращает *this
```

<a id="sym-1614440"></a>

## boost::asio::detail::io_object_impl::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_object_impl.hpp, строка 113 · function

```
const executor_type & boost::asio::detail::io_object_impl::get_executor()
```

Границы Ctags · строки 113–116

```
115 Возвращает executor_
```

<a id="sym-1614441"></a>

## boost::asio::detail::io_object_impl::get_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_object_impl.hpp, строка 119 · function

```
service_type & boost::asio::detail::io_object_impl::get_service()
```

Границы Ctags · строки 119–122

```
121 Возвращает *service_
```

<a id="sym-1614442"></a>

## boost::asio::detail::io_object_impl::get_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_object_impl.hpp, строка 125 · function

```
const service_type & boost::asio::detail::io_object_impl::get_service() const
```

Границы Ctags · строки 125–128

```
127 Возвращает *service_
```

<a id="sym-1614443"></a>

## boost::asio::detail::io_object_impl::get_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_object_impl.hpp, строка 131 · function

```
implementation_type & boost::asio::detail::io_object_impl::get_implementation()
```

Границы Ctags · строки 131–134

```
133 Возвращает implementation_
```

<a id="sym-1614444"></a>

## boost::asio::detail::io_object_impl::get_implementation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_object_impl.hpp, строка 137 · function

```
const implementation_type & boost::asio::detail::io_object_impl::get_implementation() const
```

Границы Ctags · строки 137–140

```
139 Возвращает implementation_
```

<a id="sym-1614445"></a>

## boost::asio::detail::io_object_impl::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_object_impl.hpp, строка 145 · function

```
execution_context & boost::asio::detail::io_object_impl::get_context(const T & t,enable_if_t<execution::is_executor<T>::value> * =0)
```

Возвращает результат boost::asio::query с аргументами t, execution::context. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 145–149

```
148 Возвращает boost::asio::query(t, execution::context)
```

<a id="sym-1614446"></a>

## boost::asio::detail::io_object_impl::get_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_object_impl.hpp, строка 153 · function

```
execution_context & boost::asio::detail::io_object_impl::get_context(const T & t,enable_if_t<!execution::is_executor<T>::value> * =0)
```

Возвращает результат t.context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 153–157

```
156 Возвращает t.context()
```

<a id="sym-1614447"></a>

## boost::asio::detail::io_object_impl::io_object_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_object_impl.hpp, строка 160 · prototype

```
boost::asio::detail::io_object_impl::io_object_impl(const io_object_impl &)
```

Комментарий исходника

```
Disallow copying and copy assignment.
```

<a id="sym-1614448"></a>

## boost::asio::detail::io_object_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_object_impl.hpp, строка 161 · prototype

```
io_object_impl & boost::asio::detail::io_object_impl::operator =(const io_object_impl &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614449"></a>

## boost::asio::detail::io_uring_descriptor_read_at_op_base::io_uring_descriptor_read_at_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_read_at_op.hpp, строка 41 · function

```
boost::asio::detail::io_uring_descriptor_read_at_op_base::io_uring_descriptor_read_at_op_base(const boost::system::error_code & success_ec,int descriptor,descriptor_ops::state_type state,uint64_t offset,const MutableBufferSequence & buffers,func_type complete_func)
```

AST · строки 41–54

```
45 Инициализирует — : io_uring_operation(success_ec, &io_uring_descriptor_read_at_op_base::do_prepare, &io_uring_descriptor_read_at_op_base::do_perform, complete_func), descriptor_(descriptor), state_(state), offset_(offset), buffers_(buffers), bufs_(buffers)
53 Пустое тело функции.
```

<a id="sym-1614450"></a>

## boost::asio::detail::io_uring_descriptor_read_at_op_base::do_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_read_at_op.hpp, строка 56 · function

```
void boost::asio::detail::io_uring_descriptor_read_at_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 56–77

```
58 Вызывает BOOST_ASIO_ASSUME(base != 0)
59 Объявляет — io_uring_descriptor_read_at_op_base* o( static_cast<io_uring_descriptor_read_at_op_base*>(base));
62 Если ((o->state_ & descriptor_ops::internal_non_blocking) != 0)
64   Вызывает ::io_uring_prep_poll_add(sqe, o->descriptor_, POLLIN)
66 Иначе
66   Если (o->bufs_.is_single_buffer && o->bufs_.is_registered_buffer)
68     Вызывает ::io_uring_prep_read_fixed(sqe, o->descriptor_, o->bufs_.buffers()->iov_base, o->bufs_.buffers()->iov_len, o->offset_, o->bufs_.registered_id().native_handle())
72   Иначе
74     Вызывает ::io_uring_prep_readv(sqe, o->descriptor_, o->bufs_.buffers(), o->bufs_.count(), o->offset_)
```

<a id="sym-1614451"></a>

## boost::asio::detail::io_uring_descriptor_read_at_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_read_at_op.hpp, строка 79 · function

```
bool boost::asio::detail::io_uring_descriptor_read_at_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 79–114

```
81 Вызывает BOOST_ASIO_ASSUME(base != 0)
82 Объявляет — io_uring_descriptor_read_at_op_base* o( static_cast<io_uring_descriptor_read_at_op_base*>(base));
85 Если ((o->state_ & descriptor_ops::internal_non_blocking) != 0)
87   Если (o->bufs_.is_single_buffer)
89     Возвращает descriptor_ops::non_blocking_read_at1(o->descriptor_, o->offset_, o->bufs_.first(o->buffers_).data(), o->bufs_.first(o->buffers_).size(), o->ec_, o->bytes_transferred_)
94   Иначе
96     Возвращает descriptor_ops::non_blocking_read_at(o->descriptor_, o->offset_, o->bufs_.buffers(), o->bufs_.count(), o->ec_, o->bytes_transferred_)
101 Иначе
101   Если (after_completion)
103     Если (!o->ec_ && o->bytes_transferred_ == 0)
104       Записывает в o->ec_ значение boost::asio::error::eof
107 Если (o->ec_ && o->ec_ == boost::asio::error::would_block)
109   Обновляет o->state_ операцией |= с descriptor_ops::internal_non_blocking
110   Возвращает false
113 Возвращает after_completion
```

<a id="sym-1614452"></a>

## boost::asio::detail::io_uring_descriptor_read_at_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_read_at_op.hpp, строка 130 · prototype

```
boost::asio::detail::io_uring_descriptor_read_at_op::BOOST_ASIO_DEFINE_HANDLER_PTR(io_uring_descriptor_read_at_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1614453"></a>

## boost::asio::detail::io_uring_descriptor_read_at_op::io_uring_descriptor_read_at_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_read_at_op.hpp, строка 132 · function

```
boost::asio::detail::io_uring_descriptor_read_at_op::io_uring_descriptor_read_at_op(const boost::system::error_code & success_ec,int descriptor,descriptor_ops::state_type state,uint64_t offset,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 132–142

```
136 Инициализирует — : io_uring_descriptor_read_at_op_base<MutableBufferSequence>( success_ec, descriptor, state, offset, buffers, &io_uring_descriptor_read_at_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
141 Пустое тело функции.
```

<a id="sym-1614454"></a>

## boost::asio::detail::io_uring_descriptor_read_at_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_read_at_op.hpp, строка 144 · function

```
void boost::asio::detail::io_uring_descriptor_read_at_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 144–182

```
149 Вызывает BOOST_ASIO_ASSUME(base != 0)
150 Объявляет — io_uring_descriptor_read_at_op* o (static_cast<io_uring_descriptor_read_at_op*>(base));
152 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
154 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
157 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
161 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
169 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
171 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
172 Вызывает p.reset()
175 Если (owner)
177   Объявляет — fenced_block b(fenced_block::half);
178   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
179   Вызывает w.complete(handler, handler.handler_)
180   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1614455"></a>

## boost::asio::detail::io_uring_descriptor_read_op_base::io_uring_descriptor_read_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_read_op.hpp, строка 40 · function

```
boost::asio::detail::io_uring_descriptor_read_op_base::io_uring_descriptor_read_op_base(const boost::system::error_code & success_ec,int descriptor,descriptor_ops::state_type state,const MutableBufferSequence & buffers,func_type complete_func)
```

AST · строки 40–51

```
43 Инициализирует — : io_uring_operation(success_ec, &io_uring_descriptor_read_op_base::do_prepare, &io_uring_descriptor_read_op_base::do_perform, complete_func), descriptor_(descriptor), state_(state), buffers_(buffers), bufs_(buffers)
50 Пустое тело функции.
```

<a id="sym-1614456"></a>

## boost::asio::detail::io_uring_descriptor_read_op_base::do_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_read_op.hpp, строка 53 · function

```
void boost::asio::detail::io_uring_descriptor_read_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 53–74

```
55 Вызывает BOOST_ASIO_ASSUME(base != 0)
56 Объявляет — io_uring_descriptor_read_op_base* o( static_cast<io_uring_descriptor_read_op_base*>(base));
59 Если ((o->state_ & descriptor_ops::internal_non_blocking) != 0)
61   Вызывает ::io_uring_prep_poll_add(sqe, o->descriptor_, POLLIN)
63 Иначе
63   Если (o->bufs_.is_single_buffer && o->bufs_.is_registered_buffer)
65     Вызывает ::io_uring_prep_read_fixed(sqe, o->descriptor_, o->bufs_.buffers()->iov_base, o->bufs_.buffers()->iov_len, -1, o->bufs_.registered_id().native_handle())
69   Иначе
71     Вызывает ::io_uring_prep_readv(sqe, o->descriptor_, o->bufs_.buffers(), o->bufs_.count(), -1)
```

<a id="sym-1614457"></a>

## boost::asio::detail::io_uring_descriptor_read_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_read_op.hpp, строка 76 · function

```
bool boost::asio::detail::io_uring_descriptor_read_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 76–111

```
78 Вызывает BOOST_ASIO_ASSUME(base != 0)
79 Объявляет — io_uring_descriptor_read_op_base* o( static_cast<io_uring_descriptor_read_op_base*>(base));
82 Если ((o->state_ & descriptor_ops::internal_non_blocking) != 0)
84   Если (o->bufs_.is_single_buffer)
86     Возвращает descriptor_ops::non_blocking_read1( o->descriptor_, o->bufs_.first(o->buffers_).data(), o->bufs_.first(o->buffers_).size(), o->ec_, o->bytes_transferred_)
91   Иначе
93     Возвращает descriptor_ops::non_blocking_read( o->descriptor_, o->bufs_.buffers(), o->bufs_.count(), o->ec_, o->bytes_transferred_)
98 Иначе
98   Если (after_completion)
100     Если (!o->ec_ && o->bytes_transferred_ == 0)
101       Записывает в o->ec_ значение boost::asio::error::eof
104 Если (o->ec_ && o->ec_ == boost::asio::error::would_block)
106   Обновляет o->state_ операцией |= с descriptor_ops::internal_non_blocking
107   Возвращает false
110 Возвращает after_completion
```

<a id="sym-1614458"></a>

## boost::asio::detail::io_uring_descriptor_read_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_read_op.hpp, строка 126 · prototype

```
boost::asio::detail::io_uring_descriptor_read_op::BOOST_ASIO_DEFINE_HANDLER_PTR(io_uring_descriptor_read_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1614459"></a>

## boost::asio::detail::io_uring_descriptor_read_op::io_uring_descriptor_read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_read_op.hpp, строка 128 · function

```
boost::asio::detail::io_uring_descriptor_read_op::io_uring_descriptor_read_op(const boost::system::error_code & success_ec,int descriptor,descriptor_ops::state_type state,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 128–137

```
132 Инициализирует — : io_uring_descriptor_read_op_base<MutableBufferSequence>(success_ec, descriptor, state, buffers, &io_uring_descriptor_read_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
136 Пустое тело функции.
```

<a id="sym-1614460"></a>

## boost::asio::detail::io_uring_descriptor_read_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_read_op.hpp, строка 139 · function

```
void boost::asio::detail::io_uring_descriptor_read_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 139–177

```
144 Вызывает BOOST_ASIO_ASSUME(base != 0)
145 Объявляет — io_uring_descriptor_read_op* o (static_cast<io_uring_descriptor_read_op*>(base));
147 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
149 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
152 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
156 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
164 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
166 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
167 Вызывает p.reset()
170 Если (owner)
172   Объявляет — fenced_block b(fenced_block::half);
173   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
174   Вызывает w.complete(handler, handler.handler_)
175   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1614461"></a>

## boost::asio::detail::io_uring_descriptor_service::implementation_type::implementation_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 58 · function

```
boost::asio::detail::io_uring_descriptor_service::implementation_type::implementation_type()
```

AST · строки 58–62

```
59 Инициализирует — : descriptor_(-1), state_(0)
61 Пустое тело функции.
```

<a id="sym-1614462"></a>

## boost::asio::detail::io_uring_descriptor_service::io_uring_descriptor_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 79 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::io_uring_descriptor_service::io_uring_descriptor_service(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1614463"></a>

## boost::asio::detail::io_uring_descriptor_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 82 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_descriptor_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1614464"></a>

## boost::asio::detail::io_uring_descriptor_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 85 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_descriptor_service::construct(implementation_type & impl)
```

Комментарий исходника

```
Construct a new descriptor implementation.
```

<a id="sym-1614465"></a>

## boost::asio::detail::io_uring_descriptor_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 88 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_descriptor_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new descriptor implementation.
```

<a id="sym-1614466"></a>

## boost::asio::detail::io_uring_descriptor_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 92 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_descriptor_service::move_assign(implementation_type & impl,io_uring_descriptor_service & other_service,implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another descriptor implementation.
```

<a id="sym-1614467"></a>

## boost::asio::detail::io_uring_descriptor_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 97 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_descriptor_service::destroy(implementation_type & impl)
```

Комментарий исходника

```
Destroy a descriptor implementation.
```

<a id="sym-1614468"></a>

## boost::asio::detail::io_uring_descriptor_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 100 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::io_uring_descriptor_service::assign(implementation_type & impl,const native_handle_type & native_descriptor,boost::system::error_code & ec)
```

Комментарий исходника

```
Assign a native descriptor to a descriptor implementation.
```

<a id="sym-1614469"></a>

## boost::asio::detail::io_uring_descriptor_service::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 105 · function

```
bool boost::asio::detail::io_uring_descriptor_service::is_open(const implementation_type & impl) const
```

Результат определяет оператор != для левого операнда impl.descriptor_ и правого операнда -1.

AST · строки 105–108

```
107 Возвращает impl.descriptor_ != -1
```

<a id="sym-1614470"></a>

## boost::asio::detail::io_uring_descriptor_service::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 111 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::io_uring_descriptor_service::close(implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Destroy a descriptor implementation.
```

<a id="sym-1614471"></a>

## boost::asio::detail::io_uring_descriptor_service::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 115 · function

```
native_handle_type boost::asio::detail::io_uring_descriptor_service::native_handle(const implementation_type & impl) const
```

AST · строки 115–118

```
117 Возвращает impl.descriptor_
```

<a id="sym-1614472"></a>

## boost::asio::detail::io_uring_descriptor_service::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 121 · prototype

```
BOOST_ASIO_DECL native_handle_type boost::asio::detail::io_uring_descriptor_service::release(implementation_type & impl)
```

Комментарий исходника

```
Release ownership of the native descriptor representation.
```

<a id="sym-1614473"></a>

## boost::asio::detail::io_uring_descriptor_service::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 124 · function

```
native_handle_type boost::asio::detail::io_uring_descriptor_service::release(implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 124–129

```
127 Записывает в ec значение success_ec_
128 Возвращает release(impl)
```

<a id="sym-1614474"></a>

## boost::asio::detail::io_uring_descriptor_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 132 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::io_uring_descriptor_service::cancel(implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the descriptor.
```

<a id="sym-1614475"></a>

## boost::asio::detail::io_uring_descriptor_service::io_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 137 · function

```
boost::system::error_code boost::asio::detail::io_uring_descriptor_service::io_control(implementation_type & impl,IO_Control_Command & command,boost::system::error_code & ec)
```

AST · строки 137–144

```
140 Вызывает descriptor_ops::ioctl(impl.descriptor_, impl.state_, command.name(), static_cast<ioctl_arg_type*>(command.data()), ec)
142 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
143 Возвращает ec
```

<a id="sym-1614476"></a>

## boost::asio::detail::io_uring_descriptor_service::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 147 · function

```
bool boost::asio::detail::io_uring_descriptor_service::non_blocking(const implementation_type & impl) const
```

AST · строки 147–150

```
149 Возвращает (impl.state_ & descriptor_ops::user_set_non_blocking) != 0
```

<a id="sym-1614477"></a>

## boost::asio::detail::io_uring_descriptor_service::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 153 · function

```
boost::system::error_code boost::asio::detail::io_uring_descriptor_service::non_blocking(implementation_type & impl,bool mode,boost::system::error_code & ec)
```

AST · строки 153–160

```
156 Вызывает descriptor_ops::set_user_non_blocking( impl.descriptor_, impl.state_, mode, ec)
158 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
159 Возвращает ec
```

<a id="sym-1614478"></a>

## boost::asio::detail::io_uring_descriptor_service::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 163 · function

```
bool boost::asio::detail::io_uring_descriptor_service::native_non_blocking(const implementation_type & impl) const
```

AST · строки 163–166

```
165 Возвращает (impl.state_ & descriptor_ops::internal_non_blocking) != 0
```

<a id="sym-1614479"></a>

## boost::asio::detail::io_uring_descriptor_service::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 169 · function

```
boost::system::error_code boost::asio::detail::io_uring_descriptor_service::native_non_blocking(implementation_type & impl,bool mode,boost::system::error_code & ec)
```

AST · строки 169–176

```
172 Вызывает descriptor_ops::set_internal_non_blocking( impl.descriptor_, impl.state_, mode, ec)
174 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
175 Возвращает ec
```

<a id="sym-1614480"></a>

## boost::asio::detail::io_uring_descriptor_service::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 180 · function

```
boost::system::error_code boost::asio::detail::io_uring_descriptor_service::wait(implementation_type & impl,posix::descriptor_base::wait_type w,boost::system::error_code & ec)
```

AST · строки 180–201

```
183 Выбор ветви — switch (w)
185   Ветка posix::descriptor_base::wait_read
186     Вызывает descriptor_ops::poll_read(impl.descriptor_, impl.state_, ec)
187     Выходит из ближайшего цикла или switch — break;
188   Ветка posix::descriptor_base::wait_write
189     Вызывает descriptor_ops::poll_write(impl.descriptor_, impl.state_, ec)
190     Выходит из ближайшего цикла или switch — break;
191   Ветка posix::descriptor_base::wait_error
192     Вызывает descriptor_ops::poll_error(impl.descriptor_, impl.state_, ec)
193     Выходит из ближайшего цикла или switch — break;
194   Ветка default
195     Записывает в ec значение boost::asio::error::invalid_argument
196     Выходит из ближайшего цикла или switch — break;
199 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
200 Возвращает ec
```

<a id="sym-1614481"></a>

## boost::asio::detail::io_uring_descriptor_service::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 206 · function

```
void boost::asio::detail::io_uring_descriptor_service::async_wait(implementation_type & impl,posix::descriptor_base::wait_type w,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 206–258

```
210 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
213 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
216 Объявляет — int op_type;
217 Объявляет — int poll_flags;
218 Выбор ветви — switch (w)
220   Ветка posix::descriptor_base::wait_read
221     Записывает в op_type значение io_uring_service::read_op
222     Записывает в poll_flags значение POLLIN
223     Выходит из ближайшего цикла или switch — break;
224   Ветка posix::descriptor_base::wait_write
225     Записывает в op_type значение io_uring_service::write_op
226     Записывает в poll_flags значение POLLOUT
227     Выходит из ближайшего цикла или switch — break;
228   Ветка posix::descriptor_base::wait_error
229     Записывает в op_type значение io_uring_service::except_op
230     Записывает в poll_flags значение POLLPRI | POLLERR | POLLHUP
231     Выходит из ближайшего цикла или switch — break;
232   Ветка default
233     Записывает в op_type значение -1
234     Записывает в poll_flags значение -1
235     Завершает вызов без значения
239 Операция — typedef io_uring_wait_op<Handler, IoExecutor> op;
240 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
242 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, poll_flags, handler, io_ex)
246 Если (slot.is_connected() && op_type != -1)
248   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>( &io_uring_service_, &impl.io_object_data_, op_type)
253 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_wait"))
256 Вызывает start_op(impl, op_type, p.p, is_continuation, op_type == -1)
257 Записывает в p.v значение p.p = 0
```

<a id="sym-1614482"></a>

## boost::asio::detail::io_uring_descriptor_service::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 262 · function

```
size_t boost::asio::detail::io_uring_descriptor_service::write_some(implementation_type & impl,const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 262–285

```
265 Операция — typedef buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence> bufs_type;
268 Объявляет — size_t n;
269 Если (bufs_type::is_single_buffer)
271   Записывает в n значение descriptor_ops::sync_write1(impl.descriptor_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), ec)
275 Иначе
277   Объявляет — bufs_type bufs(buffers);
279   Записывает в n значение descriptor_ops::sync_write(impl.descriptor_, impl.state_, bufs.buffers(), bufs.count(), bufs.all_empty(), ec)
283 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
284 Возвращает n
```

<a id="sym-1614483"></a>

## boost::asio::detail::io_uring_descriptor_service::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 288 · function

```
size_t boost::asio::detail::io_uring_descriptor_service::write_some(implementation_type & impl,const null_buffers &,boost::system::error_code & ec)
```

AST · строки 288–296

```
292 Вызывает descriptor_ops::poll_write(impl.descriptor_, impl.state_, ec)
294 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
295 Возвращает 0
```

<a id="sym-1614484"></a>

## boost::asio::detail::io_uring_descriptor_service::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 301 · function

```
void boost::asio::detail::io_uring_descriptor_service::async_write_some(implementation_type & impl,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 301–334

```
305 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
308 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
312 Операция — typedef io_uring_descriptor_write_op< ConstBufferSequence, Handler, IoExecutor> op;
314 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
316 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, impl.state_, buffers, handler, io_ex)
320 Если (slot.is_connected())
322   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::write_op)
327 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_write_some"))
330 Вызывает start_op(impl, io_uring_service::write_op, p.p, is_continuation, buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence>::all_empty(buffers))
333 Записывает в p.v значение p.p = 0
```

<a id="sym-1614485"></a>

## boost::asio::detail::io_uring_descriptor_service::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 338 · function

```
void boost::asio::detail::io_uring_descriptor_service::async_write_some(implementation_type & impl,const null_buffers &,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 338–367

```
341 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
344 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
348 Операция — typedef io_uring_null_buffers_op<Handler, IoExecutor> op;
349 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
351 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, POLLOUT, handler, io_ex)
354 Если (slot.is_connected())
356   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::write_op)
361 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_write_some(null_buffers)"))
365 Вызывает start_op(impl, io_uring_service::write_op, p.p, is_continuation, false)
366 Записывает в p.v значение p.p = 0
```

<a id="sym-1614486"></a>

## boost::asio::detail::io_uring_descriptor_service::write_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 371 · function

```
size_t boost::asio::detail::io_uring_descriptor_service::write_some_at(implementation_type & impl,uint64_t offset,const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 371–394

```
374 Операция — typedef buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence> bufs_type;
377 Объявляет — size_t n;
378 Если (bufs_type::is_single_buffer)
380   Записывает в n значение descriptor_ops::sync_write_at1(impl.descriptor_, impl.state_, offset, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), ec)
384 Иначе
386   Объявляет — bufs_type bufs(buffers);
388   Записывает в n значение descriptor_ops::sync_write_at(impl.descriptor_, impl.state_, offset, bufs.buffers(), bufs.count(), bufs.all_empty(), ec)
392 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
393 Возвращает n
```

<a id="sym-1614487"></a>

## boost::asio::detail::io_uring_descriptor_service::write_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 397 · function

```
size_t boost::asio::detail::io_uring_descriptor_service::write_some_at(implementation_type & impl,uint64_t,const null_buffers & buffers,boost::system::error_code & ec)
```

Возвращает результат write_some с аргументами impl, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–401

```
400 Возвращает write_some(impl, buffers, ec)
```

<a id="sym-1614488"></a>

## boost::asio::detail::io_uring_descriptor_service::async_write_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 406 · function

```
void boost::asio::detail::io_uring_descriptor_service::async_write_some_at(implementation_type & impl,uint64_t offset,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 406–439

```
410 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
413 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
417 Операция — typedef io_uring_descriptor_write_at_op< ConstBufferSequence, Handler, IoExecutor> op;
419 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
421 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, impl.state_, offset, buffers, handler, io_ex)
425 Если (slot.is_connected())
427   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::write_op)
432 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_write_some"))
435 Вызывает start_op(impl, io_uring_service::write_op, p.p, is_continuation, buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence>::all_empty(buffers))
438 Записывает в p.v значение p.p = 0
```

<a id="sym-1614489"></a>

## boost::asio::detail::io_uring_descriptor_service::async_write_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 443 · function

```
void boost::asio::detail::io_uring_descriptor_service::async_write_some_at(implementation_type & impl,const null_buffers & buffers,Handler & handler,const IoExecutor & io_ex)
```

Возвращает результат async_write_some с аргументами impl, buffers, handler, io_ex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–447

```
446 Возвращает async_write_some(impl, buffers, handler, io_ex)
```

<a id="sym-1614490"></a>

## boost::asio::detail::io_uring_descriptor_service::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 451 · function

```
size_t boost::asio::detail::io_uring_descriptor_service::read_some(implementation_type & impl,const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 451–474

```
454 Операция — typedef buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs_type;
457 Объявляет — size_t n;
458 Если (bufs_type::is_single_buffer)
460   Записывает в n значение descriptor_ops::sync_read1(impl.descriptor_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), ec)
464 Иначе
466   Объявляет — bufs_type bufs(buffers);
468   Записывает в n значение descriptor_ops::sync_read(impl.descriptor_, impl.state_, bufs.buffers(), bufs.count(), bufs.all_empty(), ec)
472 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
473 Возвращает n
```

<a id="sym-1614491"></a>

## boost::asio::detail::io_uring_descriptor_service::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 477 · function

```
size_t boost::asio::detail::io_uring_descriptor_service::read_some(implementation_type & impl,const null_buffers &,boost::system::error_code & ec)
```

AST · строки 477–485

```
481 Вызывает descriptor_ops::poll_read(impl.descriptor_, impl.state_, ec)
483 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
484 Возвращает 0
```

<a id="sym-1614492"></a>

## boost::asio::detail::io_uring_descriptor_service::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 491 · function

```
void boost::asio::detail::io_uring_descriptor_service::async_read_some(implementation_type & impl,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 491–524

```
495 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
498 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
502 Операция — typedef io_uring_descriptor_read_op< MutableBufferSequence, Handler, IoExecutor> op;
504 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
506 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, impl.state_, buffers, handler, io_ex)
510 Если (slot.is_connected())
512   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::read_op)
517 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_read_some"))
520 Вызывает start_op(impl, io_uring_service::read_op, p.p, is_continuation, buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::all_empty(buffers))
523 Записывает в p.v значение p.p = 0
```

<a id="sym-1614493"></a>

## boost::asio::detail::io_uring_descriptor_service::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 528 · function

```
void boost::asio::detail::io_uring_descriptor_service::async_read_some(implementation_type & impl,const null_buffers &,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 528–557

```
531 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
534 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
538 Операция — typedef io_uring_null_buffers_op<Handler, IoExecutor> op;
539 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
541 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, POLLIN, handler, io_ex)
544 Если (slot.is_connected())
546   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::read_op)
551 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_read_some(null_buffers)"))
555 Вызывает start_op(impl, io_uring_service::read_op, p.p, is_continuation, false)
556 Записывает в p.v значение p.p = 0
```

<a id="sym-1614494"></a>

## boost::asio::detail::io_uring_descriptor_service::read_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 561 · function

```
size_t boost::asio::detail::io_uring_descriptor_service::read_some_at(implementation_type & impl,uint64_t offset,const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

AST · строки 561–580

```
564 Операция — typedef buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs_type;
567 Если (bufs_type::is_single_buffer)
569   Возвращает descriptor_ops::sync_read_at1(impl.descriptor_, impl.state_, offset, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), ec)
573 Иначе
575   Объявляет — bufs_type bufs(buffers);
577   Возвращает descriptor_ops::sync_read_at(impl.descriptor_, impl.state_, offset, bufs.buffers(), bufs.count(), bufs.all_empty(), ec)
```

<a id="sym-1614495"></a>

## boost::asio::detail::io_uring_descriptor_service::read_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 583 · function

```
size_t boost::asio::detail::io_uring_descriptor_service::read_some_at(implementation_type & impl,uint64_t,const null_buffers & buffers,boost::system::error_code & ec)
```

Возвращает результат read_some с аргументами impl, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–587

```
586 Возвращает read_some(impl, buffers, ec)
```

<a id="sym-1614496"></a>

## boost::asio::detail::io_uring_descriptor_service::async_read_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 593 · function

```
void boost::asio::detail::io_uring_descriptor_service::async_read_some_at(implementation_type & impl,uint64_t offset,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 593–626

```
597 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
600 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
604 Операция — typedef io_uring_descriptor_read_at_op< MutableBufferSequence, Handler, IoExecutor> op;
606 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
608 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, impl.state_, offset, buffers, handler, io_ex)
612 Если (slot.is_connected())
614   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::read_op)
619 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_read_some"))
622 Вызывает start_op(impl, io_uring_service::read_op, p.p, is_continuation, buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::all_empty(buffers))
625 Записывает в p.v значение p.p = 0
```

<a id="sym-1614497"></a>

## boost::asio::detail::io_uring_descriptor_service::async_read_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 630 · function

```
void boost::asio::detail::io_uring_descriptor_service::async_read_some_at(implementation_type & impl,uint64_t,const null_buffers & buffers,Handler & handler,const IoExecutor & io_ex)
```

Возвращает результат async_read_some с аргументами impl, buffers, handler, io_ex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–634

```
633 Возвращает async_read_some(impl, buffers, handler, io_ex)
```

<a id="sym-1614498"></a>

## boost::asio::detail::io_uring_descriptor_service::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 638 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_descriptor_service::start_op(implementation_type & impl,int op_type,io_uring_operation * op,bool is_continuation,bool noop)
```

Комментарий исходника

```
Start the asynchronous operation.
```

<a id="sym-1614499"></a>

## boost::asio::detail::io_uring_descriptor_service::io_uring_op_cancellation::io_uring_op_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 645 · function

```
boost::asio::detail::io_uring_descriptor_service::io_uring_op_cancellation::io_uring_op_cancellation(io_uring_service * s,io_uring_service::per_io_object_data * p,int o)
```

AST · строки 645–651

```
647 Инициализирует — : io_uring_service_(s), io_object_data_(p), op_type_(o)
650 Пустое тело функции.
```

<a id="sym-1614500"></a>

## boost::asio::detail::io_uring_descriptor_service::io_uring_op_cancellation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_service.hpp, строка 653 · function

```
void boost::asio::detail::io_uring_descriptor_service::io_uring_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 653–662

```
655 Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
660   Вызывает io_uring_service_->cancel_ops_by_key(*io_object_data_, op_type_, this)
```

<a id="sym-1614501"></a>

## boost::asio::detail::io_uring_descriptor_write_at_op_base::io_uring_descriptor_write_at_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_write_at_op.hpp, строка 40 · function

```
boost::asio::detail::io_uring_descriptor_write_at_op_base::io_uring_descriptor_write_at_op_base(const boost::system::error_code & success_ec,int descriptor,descriptor_ops::state_type state,uint64_t offset,const ConstBufferSequence & buffers,func_type complete_func)
```

AST · строки 40–53

```
44 Инициализирует — : io_uring_operation(success_ec, &io_uring_descriptor_write_at_op_base::do_prepare, &io_uring_descriptor_write_at_op_base::do_perform, complete_func), descriptor_(descriptor), state_(state), offset_(offset), buffers_(buffers), bufs_(buffers)
52 Пустое тело функции.
```

<a id="sym-1614502"></a>

## boost::asio::detail::io_uring_descriptor_write_at_op_base::do_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_write_at_op.hpp, строка 55 · function

```
void boost::asio::detail::io_uring_descriptor_write_at_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 55–76

```
57 Вызывает BOOST_ASIO_ASSUME(base != 0)
58 Объявляет — io_uring_descriptor_write_at_op_base* o( static_cast<io_uring_descriptor_write_at_op_base*>(base));
61 Если ((o->state_ & descriptor_ops::internal_non_blocking) != 0)
63   Вызывает ::io_uring_prep_poll_add(sqe, o->descriptor_, POLLOUT)
65 Иначе
65   Если (o->bufs_.is_single_buffer && o->bufs_.is_registered_buffer)
67     Вызывает ::io_uring_prep_write_fixed(sqe, o->descriptor_, o->bufs_.buffers()->iov_base, o->bufs_.buffers()->iov_len, o->offset_, o->bufs_.registered_id().native_handle())
71   Иначе
73     Вызывает ::io_uring_prep_writev(sqe, o->descriptor_, o->bufs_.buffers(), o->bufs_.count(), o->offset_)
```

<a id="sym-1614503"></a>

## boost::asio::detail::io_uring_descriptor_write_at_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_write_at_op.hpp, строка 78 · function

```
bool boost::asio::detail::io_uring_descriptor_write_at_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 78–108

```
80 Вызывает BOOST_ASIO_ASSUME(base != 0)
81 Объявляет — io_uring_descriptor_write_at_op_base* o( static_cast<io_uring_descriptor_write_at_op_base*>(base));
84 Если ((o->state_ & descriptor_ops::internal_non_blocking) != 0)
86   Если (o->bufs_.is_single_buffer)
88     Возвращает descriptor_ops::non_blocking_write_at1(o->descriptor_, o->offset_, o->bufs_.first(o->buffers_).data(), o->bufs_.first(o->buffers_).size(), o->ec_, o->bytes_transferred_)
93   Иначе
95     Возвращает descriptor_ops::non_blocking_write_at(o->descriptor_, o->offset_, o->bufs_.buffers(), o->bufs_.count(), o->ec_, o->bytes_transferred_)
101 Если (o->ec_ && o->ec_ == boost::asio::error::would_block)
103   Обновляет o->state_ операцией |= с descriptor_ops::internal_non_blocking
104   Возвращает false
107 Возвращает after_completion
```

<a id="sym-1614504"></a>

## boost::asio::detail::io_uring_descriptor_write_at_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_write_at_op.hpp, строка 124 · prototype

```
boost::asio::detail::io_uring_descriptor_write_at_op::BOOST_ASIO_DEFINE_HANDLER_PTR(io_uring_descriptor_write_at_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1614505"></a>

## boost::asio::detail::io_uring_descriptor_write_at_op::io_uring_descriptor_write_at_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_write_at_op.hpp, строка 126 · function

```
boost::asio::detail::io_uring_descriptor_write_at_op::io_uring_descriptor_write_at_op(const boost::system::error_code & success_ec,int descriptor,descriptor_ops::state_type state,uint64_t offset,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 126–136

```
130 Инициализирует — : io_uring_descriptor_write_at_op_base<ConstBufferSequence>( success_ec, descriptor, state, offset, buffers, &io_uring_descriptor_write_at_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
135 Пустое тело функции.
```

<a id="sym-1614506"></a>

## boost::asio::detail::io_uring_descriptor_write_at_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_write_at_op.hpp, строка 138 · function

```
void boost::asio::detail::io_uring_descriptor_write_at_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 138–176

```
143 Вызывает BOOST_ASIO_ASSUME(base != 0)
144 Объявляет — io_uring_descriptor_write_at_op* o (static_cast<io_uring_descriptor_write_at_op*>(base));
146 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
148 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
151 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
155 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
163 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
165 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
166 Вызывает p.reset()
169 Если (owner)
171   Объявляет — fenced_block b(fenced_block::half);
172   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
173   Вызывает w.complete(handler, handler.handler_)
174   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1614507"></a>

## boost::asio::detail::io_uring_descriptor_write_op_base::io_uring_descriptor_write_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_write_op.hpp, строка 40 · function

```
boost::asio::detail::io_uring_descriptor_write_op_base::io_uring_descriptor_write_op_base(const boost::system::error_code & success_ec,int descriptor,descriptor_ops::state_type state,const ConstBufferSequence & buffers,func_type complete_func)
```

AST · строки 40–51

```
43 Инициализирует — : io_uring_operation(success_ec, &io_uring_descriptor_write_op_base::do_prepare, &io_uring_descriptor_write_op_base::do_perform, complete_func), descriptor_(descriptor), state_(state), buffers_(buffers), bufs_(buffers)
50 Пустое тело функции.
```

<a id="sym-1614508"></a>

## boost::asio::detail::io_uring_descriptor_write_op_base::do_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_write_op.hpp, строка 53 · function

```
void boost::asio::detail::io_uring_descriptor_write_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 53–74

```
55 Вызывает BOOST_ASIO_ASSUME(base != 0)
56 Объявляет — io_uring_descriptor_write_op_base* o( static_cast<io_uring_descriptor_write_op_base*>(base));
59 Если ((o->state_ & descriptor_ops::internal_non_blocking) != 0)
61   Вызывает ::io_uring_prep_poll_add(sqe, o->descriptor_, POLLOUT)
63 Иначе
63   Если (o->bufs_.is_single_buffer && o->bufs_.is_registered_buffer)
65     Вызывает ::io_uring_prep_write_fixed(sqe, o->descriptor_, o->bufs_.buffers()->iov_base, o->bufs_.buffers()->iov_len, -1, o->bufs_.registered_id().native_handle())
69   Иначе
71     Вызывает ::io_uring_prep_writev(sqe, o->descriptor_, o->bufs_.buffers(), o->bufs_.count(), -1)
```

<a id="sym-1614509"></a>

## boost::asio::detail::io_uring_descriptor_write_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_write_op.hpp, строка 76 · function

```
bool boost::asio::detail::io_uring_descriptor_write_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 76–106

```
78 Вызывает BOOST_ASIO_ASSUME(base != 0)
79 Объявляет — io_uring_descriptor_write_op_base* o( static_cast<io_uring_descriptor_write_op_base*>(base));
82 Если ((o->state_ & descriptor_ops::internal_non_blocking) != 0)
84   Если (o->bufs_.is_single_buffer)
86     Возвращает descriptor_ops::non_blocking_write1( o->descriptor_, o->bufs_.first(o->buffers_).data(), o->bufs_.first(o->buffers_).size(), o->ec_, o->bytes_transferred_)
91   Иначе
93     Возвращает descriptor_ops::non_blocking_write( o->descriptor_, o->bufs_.buffers(), o->bufs_.count(), o->ec_, o->bytes_transferred_)
99 Если (o->ec_ && o->ec_ == boost::asio::error::would_block)
101   Обновляет o->state_ операцией |= с descriptor_ops::internal_non_blocking
102   Возвращает false
105 Возвращает after_completion
```

<a id="sym-1614510"></a>

## boost::asio::detail::io_uring_descriptor_write_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_write_op.hpp, строка 121 · prototype

```
boost::asio::detail::io_uring_descriptor_write_op::BOOST_ASIO_DEFINE_HANDLER_PTR(io_uring_descriptor_write_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1614511"></a>

## boost::asio::detail::io_uring_descriptor_write_op::io_uring_descriptor_write_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_write_op.hpp, строка 123 · function

```
boost::asio::detail::io_uring_descriptor_write_op::io_uring_descriptor_write_op(const boost::system::error_code & success_ec,int descriptor,descriptor_ops::state_type state,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 123–132

```
127 Инициализирует — : io_uring_descriptor_write_op_base<ConstBufferSequence>(success_ec, descriptor, state, buffers, &io_uring_descriptor_write_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
131 Пустое тело функции.
```

<a id="sym-1614512"></a>

## boost::asio::detail::io_uring_descriptor_write_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_descriptor_write_op.hpp, строка 134 · function

```
void boost::asio::detail::io_uring_descriptor_write_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 134–172

```
139 Вызывает BOOST_ASIO_ASSUME(base != 0)
140 Объявляет — io_uring_descriptor_write_op* o (static_cast<io_uring_descriptor_write_op*>(base));
142 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
144 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
147 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
151 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
159 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
161 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
162 Вызывает p.reset()
165 Если (owner)
167   Объявляет — fenced_block b(fenced_block::half);
168   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
169   Вызывает w.complete(handler, handler.handler_)
170   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1614513"></a>

## boost::asio::detail::io_uring_file_service::io_uring_file_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 57 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::io_uring_file_service::io_uring_file_service(execution_context & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614514"></a>

## boost::asio::detail::io_uring_file_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 60 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_file_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1614515"></a>

## boost::asio::detail::io_uring_file_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 63 · function

```
void boost::asio::detail::io_uring_file_service::construct(implementation_type & impl)
```

AST · строки 63–67

```
65 Вызывает descriptor_service_.construct(impl)
66 Записывает в impl.is_stream_ значение false
```

<a id="sym-1614516"></a>

## boost::asio::detail::io_uring_file_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 70 · function

```
void boost::asio::detail::io_uring_file_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

AST · строки 70–75

```
73 Вызывает descriptor_service_.move_construct(impl, other_impl)
74 Записывает в impl.is_stream_ значение other_impl.is_stream_
```

<a id="sym-1614517"></a>

## boost::asio::detail::io_uring_file_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 78 · function

```
void boost::asio::detail::io_uring_file_service::move_assign(implementation_type & impl,io_uring_file_service & other_service,implementation_type & other_impl)
```

AST · строки 78–85

```
82 Вызывает descriptor_service_.move_assign(impl, other_service.descriptor_service_, other_impl)
84 Записывает в impl.is_stream_ значение other_impl.is_stream_
```

<a id="sym-1614518"></a>

## boost::asio::detail::io_uring_file_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 88 · function

```
void boost::asio::detail::io_uring_file_service::destroy(implementation_type & impl)
```

Передаёт управление descriptor_service_.destroy с аргументами impl. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает descriptor_service_.destroy(impl)
```

<a id="sym-1614519"></a>

## boost::asio::detail::io_uring_file_service::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 94 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::io_uring_file_service::open(implementation_type & impl,const char * path,file_base::flags open_flags,boost::system::error_code & ec)
```

Комментарий исходника

```
Open the file using the specified path name.
```

<a id="sym-1614520"></a>

## boost::asio::detail::io_uring_file_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 99 · function

```
boost::system::error_code boost::asio::detail::io_uring_file_service::assign(implementation_type & impl,const native_handle_type & native_descriptor,boost::system::error_code & ec)
```

Возвращает результат descriptor_service_.assign с аргументами impl, native_descriptor, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–104

```
103 Возвращает descriptor_service_.assign(impl, native_descriptor, ec)
```

<a id="sym-1614521"></a>

## boost::asio::detail::io_uring_file_service::set_is_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 107 · function

```
void boost::asio::detail::io_uring_file_service::set_is_stream(implementation_type & impl,bool is_stream)
```

Выполняет присваивание impl.is_stream_ из is_stream. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–110

```
109 Записывает в impl.is_stream_ значение is_stream
```

<a id="sym-1614522"></a>

## boost::asio::detail::io_uring_file_service::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 113 · function

```
bool boost::asio::detail::io_uring_file_service::is_open(const implementation_type & impl) const
```

Возвращает результат descriptor_service_.is_open с аргументами impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает descriptor_service_.is_open(impl)
```

<a id="sym-1614523"></a>

## boost::asio::detail::io_uring_file_service::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 119 · function

```
boost::system::error_code boost::asio::detail::io_uring_file_service::close(implementation_type & impl,boost::system::error_code & ec)
```

Возвращает результат descriptor_service_.close с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–123

```
122 Возвращает descriptor_service_.close(impl, ec)
```

<a id="sym-1614524"></a>

## boost::asio::detail::io_uring_file_service::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 126 · function

```
native_handle_type boost::asio::detail::io_uring_file_service::native_handle(const implementation_type & impl) const
```

Возвращает результат descriptor_service_.native_handle с аргументами impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает descriptor_service_.native_handle(impl)
```

<a id="sym-1614525"></a>

## boost::asio::detail::io_uring_file_service::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 132 · function

```
native_handle_type boost::asio::detail::io_uring_file_service::release(implementation_type & impl,boost::system::error_code & ec)
```

Возвращает результат descriptor_service_.release с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–136

```
135 Возвращает descriptor_service_.release(impl, ec)
```

<a id="sym-1614526"></a>

## boost::asio::detail::io_uring_file_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 139 · function

```
boost::system::error_code boost::asio::detail::io_uring_file_service::cancel(implementation_type & impl,boost::system::error_code & ec)
```

Возвращает результат descriptor_service_.cancel с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–143

```
142 Возвращает descriptor_service_.cancel(impl, ec)
```

<a id="sym-1614527"></a>

## boost::asio::detail::io_uring_file_service::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 146 · prototype

```
BOOST_ASIO_DECL uint64_t boost::asio::detail::io_uring_file_service::size(const implementation_type & impl,boost::system::error_code & ec) const
```

Комментарий исходника

```
Get the size of the file.
```

<a id="sym-1614528"></a>

## boost::asio::detail::io_uring_file_service::resize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 150 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::io_uring_file_service::resize(implementation_type & impl,uint64_t n,boost::system::error_code & ec)
```

Комментарий исходника

```
Alter the size of the file.
```

<a id="sym-1614529"></a>

## boost::asio::detail::io_uring_file_service::sync_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 154 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::io_uring_file_service::sync_all(implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Synchronise the file to disk.
```

<a id="sym-1614530"></a>

## boost::asio::detail::io_uring_file_service::sync_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 158 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::io_uring_file_service::sync_data(implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Synchronise the file data to disk.
```

<a id="sym-1614531"></a>

## boost::asio::detail::io_uring_file_service::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 162 · prototype

```
BOOST_ASIO_DECL uint64_t boost::asio::detail::io_uring_file_service::seek(implementation_type & impl,int64_t offset,file_base::seek_basis whence,boost::system::error_code & ec)
```

Комментарий исходника

```
Seek to a position in the file.
```

<a id="sym-1614532"></a>

## boost::asio::detail::io_uring_file_service::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 167 · function

```
size_t boost::asio::detail::io_uring_file_service::write_some(implementation_type & impl,const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат descriptor_service_.write_some с аргументами impl, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–171

```
170 Возвращает descriptor_service_.write_some(impl, buffers, ec)
```

<a id="sym-1614533"></a>

## boost::asio::detail::io_uring_file_service::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 176 · function

```
void boost::asio::detail::io_uring_file_service::async_write_some(implementation_type & impl,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление descriptor_service_.async_write_some с аргументами impl, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 176–181

```
180 Вызывает descriptor_service_.async_write_some(impl, buffers, handler, io_ex)
```

<a id="sym-1614534"></a>

## boost::asio::detail::io_uring_file_service::write_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 186 · function

```
size_t boost::asio::detail::io_uring_file_service::write_some_at(implementation_type & impl,uint64_t offset,const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат descriptor_service_.write_some_at с аргументами impl, offset, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–190

```
189 Возвращает descriptor_service_.write_some_at(impl, offset, buffers, ec)
```

<a id="sym-1614535"></a>

## boost::asio::detail::io_uring_file_service::async_write_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 195 · function

```
void boost::asio::detail::io_uring_file_service::async_write_some_at(implementation_type & impl,uint64_t offset,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление descriptor_service_.async_write_some_at с аргументами  impl, offset, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 195–201

```
199 Вызывает descriptor_service_.async_write_some_at( impl, offset, buffers, handler, io_ex)
```

<a id="sym-1614536"></a>

## boost::asio::detail::io_uring_file_service::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 205 · function

```
size_t boost::asio::detail::io_uring_file_service::read_some(implementation_type & impl,const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат descriptor_service_.read_some с аргументами impl, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–209

```
208 Возвращает descriptor_service_.read_some(impl, buffers, ec)
```

<a id="sym-1614537"></a>

## boost::asio::detail::io_uring_file_service::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 215 · function

```
void boost::asio::detail::io_uring_file_service::async_read_some(implementation_type & impl,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление descriptor_service_.async_read_some с аргументами impl, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 215–220

```
219 Вызывает descriptor_service_.async_read_some(impl, buffers, handler, io_ex)
```

<a id="sym-1614538"></a>

## boost::asio::detail::io_uring_file_service::read_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 224 · function

```
size_t boost::asio::detail::io_uring_file_service::read_some_at(implementation_type & impl,uint64_t offset,const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат descriptor_service_.read_some_at с аргументами impl, offset, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–228

```
227 Возвращает descriptor_service_.read_some_at(impl, offset, buffers, ec)
```

<a id="sym-1614539"></a>

## boost::asio::detail::io_uring_file_service::async_read_some_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_file_service.hpp, строка 234 · function

```
void boost::asio::detail::io_uring_file_service::async_read_some_at(implementation_type & impl,uint64_t offset,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление descriptor_service_.async_read_some_at с аргументами  impl, offset, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 234–240

```
238 Вызывает descriptor_service_.async_read_some_at( impl, offset, buffers, handler, io_ex)
```

<a id="sym-1614540"></a>

## boost::asio::detail::io_uring_null_buffers_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_null_buffers_op.hpp, строка 36 · prototype

```
boost::asio::detail::io_uring_null_buffers_op::BOOST_ASIO_DEFINE_HANDLER_PTR(io_uring_null_buffers_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1614541"></a>

## boost::asio::detail::io_uring_null_buffers_op::io_uring_null_buffers_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_null_buffers_op.hpp, строка 38 · function

```
boost::asio::detail::io_uring_null_buffers_op::io_uring_null_buffers_op(const boost::system::error_code & success_ec,int descriptor,int poll_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 38–49

```
40 Инициализирует — : io_uring_operation(success_ec, &io_uring_null_buffers_op::do_prepare, &io_uring_null_buffers_op::do_perform, &io_uring_null_buffers_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex), descriptor_(descriptor), poll_flags_(poll_flags)
48 Пустое тело функции.
```

<a id="sym-1614542"></a>

## boost::asio::detail::io_uring_null_buffers_op::do_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_null_buffers_op.hpp, строка 51 · function

```
void boost::asio::detail::io_uring_null_buffers_op::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 51–57

```
53 Вызывает BOOST_ASIO_ASSUME(base != 0)
54 Объявляет — io_uring_null_buffers_op* o(static_cast<io_uring_null_buffers_op*>(base));
56 Вызывает ::io_uring_prep_poll_add(sqe, o->descriptor_, o->poll_flags_)
```

<a id="sym-1614543"></a>

## boost::asio::detail::io_uring_null_buffers_op::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_null_buffers_op.hpp, строка 59 · function

```
bool boost::asio::detail::io_uring_null_buffers_op::do_perform(io_uring_operation *,bool after_completion)
```

AST · строки 59–62

```
61 Возвращает after_completion
```

<a id="sym-1614544"></a>

## boost::asio::detail::io_uring_null_buffers_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_null_buffers_op.hpp, строка 64 · function

```
void boost::asio::detail::io_uring_null_buffers_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 64–101

```
69 Вызывает BOOST_ASIO_ASSUME(base != 0)
70 Объявляет — io_uring_null_buffers_op* o(static_cast<io_uring_null_buffers_op*>(base));
71 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
73 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
76 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
80 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
88 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
90 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
91 Вызывает p.reset()
94 Если (owner)
96   Объявляет — fenced_block b(fenced_block::half);
97   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
98   Вызывает w.complete(handler, handler.handler_)
99   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1614545"></a>

## boost::asio::detail::io_uring_operation::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_operation.hpp, строка 46 · function

```
void boost::asio::detail::io_uring_operation::prepare(::io_uring_sqe * sqe)
```

Возвращает результат prepare_func_ с аргументами this, sqe. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает prepare_func_(this, sqe)
```

<a id="sym-1614546"></a>

## boost::asio::detail::io_uring_operation::perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_operation.hpp, строка 52 · function

```
bool boost::asio::detail::io_uring_operation::perform(bool after_completion)
```

Возвращает результат perform_func_ с аргументами this, after_completion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает perform_func_(this, after_completion)
```

<a id="sym-1614547"></a>

## boost::asio::detail::io_uring_operation::io_uring_operation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_operation.hpp, строка 61 · function

```
boost::asio::detail::io_uring_operation::io_uring_operation(const boost::system::error_code & success_ec,prepare_func_type prepare_func,perform_func_type perform_func,func_type complete_func)
```

AST · строки 61–71

```
64 Инициализирует — : operation(complete_func), ec_(success_ec), bytes_transferred_(0), cancellation_key_(0), prepare_func_(prepare_func), perform_func_(perform_func)
70 Пустое тело функции.
```

<a id="sym-1614548"></a>

## boost::asio::detail::io_uring_service::io_queue::io_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 65 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::io_uring_service::io_queue::io_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614549"></a>

## boost::asio::detail::io_uring_service::io_queue::set_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 66 · function

```
void boost::asio::detail::io_uring_service::io_queue::set_result(int r)
```

AST · строки 66–66

```
66 Записывает в task_result_ значение static_cast<unsigned>(r)
```

<a id="sym-1614550"></a>

## boost::asio::detail::io_uring_service::io_queue::perform_io

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 67 · prototype

```
BOOST_ASIO_DECL operation * boost::asio::detail::io_uring_service::io_queue::perform_io(int result)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614551"></a>

## boost::asio::detail::io_uring_service::io_queue::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 68 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::io_queue::do_complete(void * owner,operation * base,const boost::system::error_code & ec,std::size_t bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614552"></a>

## boost::asio::detail::io_uring_service::io_object::io_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 86 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::io_uring_service::io_object::io_object(bool locking,int spin_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614553"></a>

## boost::asio::detail::io_uring_service::io_uring_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 93 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::io_uring_service::io_uring_service(boost::asio::execution_context & ctx)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1614554"></a>

## boost::asio::detail::io_uring_service::~io_uring_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 96 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::io_uring_service::~io_uring_service()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1614555"></a>

## boost::asio::detail::io_uring_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 99 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1614556"></a>

## boost::asio::detail::io_uring_service::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 102 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::notify_fork(boost::asio::execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Recreate internal state following a fork.
```

<a id="sym-1614557"></a>

## boost::asio::detail::io_uring_service::init_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 106 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::init_task()
```

Комментарий исходника

```
Initialise the task.
```

<a id="sym-1614558"></a>

## boost::asio::detail::io_uring_service::register_io_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 109 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::register_io_object(io_object * & io_obj)
```

Комментарий исходника

```
Register an I/O object with io_uring.
```

<a id="sym-1614559"></a>

## boost::asio::detail::io_uring_service::register_internal_io_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 112 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::register_internal_io_object(io_object * & io_obj,int op_type,io_uring_operation * op)
```

Комментарий исходника

```
Register an internal I/O object with io_uring.
```

<a id="sym-1614560"></a>

## boost::asio::detail::io_uring_service::register_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 116 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::register_buffers(const::iovec * v,unsigned n)
```

Комментарий исходника

```
Register buffers with io_uring.
```

<a id="sym-1614561"></a>

## boost::asio::detail::io_uring_service::unregister_buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 119 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::unregister_buffers()
```

Комментарий исходника

```
Unregister buffers from io_uring.
```

<a id="sym-1614562"></a>

## boost::asio::detail::io_uring_service::post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 122 · prototype

```
void boost::asio::detail::io_uring_service::post_immediate_completion(operation * op,bool is_continuation)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613807)

Комментарий исходника

```
Post an operation for immediate completion.
```

<a id="sym-1614563"></a>

## boost::asio::detail::io_uring_service::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 126 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::start_op(int op_type,per_io_object_data & io_obj,io_uring_operation * op,bool is_continuation)
```

Комментарий исходника

```
Start a new operation. The operation will be prepared and submitted to the
io_uring when it is at the head of its I/O operation queue.
```

<a id="sym-1614564"></a>

## boost::asio::detail::io_uring_service::cancel_ops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 132 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::cancel_ops(per_io_object_data & io_obj)
```

Комментарий исходника

```
Cancel all operations associated with the given I/O object. The handlers
associated with the I/O object will be invoked with the operation_aborted
error.
```

<a id="sym-1614565"></a>

## boost::asio::detail::io_uring_service::cancel_ops_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 137 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::cancel_ops_by_key(per_io_object_data & io_obj,int op_type,void * cancellation_key)
```

Комментарий исходника

```
Cancel all operations associated with the given I/O object and key. The
handlers associated with the object and key will be invoked with the
operation_aborted error.
```

<a id="sym-1614566"></a>

## boost::asio::detail::io_uring_service::deregister_io_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 143 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::deregister_io_object(per_io_object_data & io_obj)
```

Комментарий исходника

```
Cancel any operations that are running against the I/O object and remove
its registration from the service. The service resources associated with
the I/O object must be released by calling cleanup_io_object.
```

<a id="sym-1614567"></a>

## boost::asio::detail::io_uring_service::cleanup_io_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 147 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::cleanup_io_object(per_io_object_data & io_obj)
```

Комментарий исходника

```
Perform any post-deregistration cleanup tasks associated with the I/O
object.
```

<a id="sym-1614568"></a>

## boost::asio::detail::io_uring_service::add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 151 · prototype

```
void boost::asio::detail::io_uring_service::add_timer_queue(timer_queue<Time_Traits> & timer_queue)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613808)

Комментарий исходника

```
Add a new timer queue to the reactor.
```

<a id="sym-1614569"></a>

## boost::asio::detail::io_uring_service::remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 155 · prototype

```
void boost::asio::detail::io_uring_service::remove_timer_queue(timer_queue<Time_Traits> & timer_queue)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613809)

Комментарий исходника

```
Remove a timer queue from the reactor.
```

<a id="sym-1614570"></a>

## boost::asio::detail::io_uring_service::schedule_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 160 · prototype

```
void boost::asio::detail::io_uring_service::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613810)

Комментарий исходника

```
Schedule a new operation in the given timer queue to expire at the
specified absolute time.
```

<a id="sym-1614571"></a>

## boost::asio::detail::io_uring_service::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 167 · prototype

```
std::size_t boost::asio::detail::io_uring_service::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-1614.md#sym-1613811)

Комментарий исходника

```
Cancel the timer operations associated with the given token. Returns the
number of operations that have been posted or dispatched.
```

<a id="sym-1614572"></a>

## boost::asio::detail::io_uring_service::cancel_timer_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 173 · prototype

```
void boost::asio::detail::io_uring_service::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613812)

Комментарий исходника

```
Cancel the timer operations associated with the given key.
```

<a id="sym-1614573"></a>

## boost::asio::detail::io_uring_service::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 179 · prototype

```
void boost::asio::detail::io_uring_service::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613813)

Комментарий исходника

```
Move the timer operations associated with the given timer.
```

<a id="sym-1614574"></a>

## boost::asio::detail::io_uring_service::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 185 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::run(long usec,op_queue<operation> & ops)
```

Комментарий исходника

```
Wait on io_uring once until interrupted or events are ready to be
dispatched.
```

<a id="sym-1614575"></a>

## boost::asio::detail::io_uring_service::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 188 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::interrupt()
```

Комментарий исходника

```
Interrupt the io_uring wait.
```

<a id="sym-1614576"></a>

## boost::asio::detail::io_uring_service::init_ring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 204 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::init_ring()
```

Комментарий исходника

```
Initialise the ring.
```

<a id="sym-1614577"></a>

## boost::asio::detail::io_uring_service::register_with_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 207 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::register_with_reactor()
```

Комментарий исходника

```
Register the eventfd descriptor for readiness notifications.
```

<a id="sym-1614578"></a>

## boost::asio::detail::io_uring_service::allocate_io_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 210 · prototype

```
BOOST_ASIO_DECL io_object * boost::asio::detail::io_uring_service::allocate_io_object()
```

Комментарий исходника

```
Allocate a new I/O object.
```

<a id="sym-1614579"></a>

## boost::asio::detail::io_uring_service::free_io_object

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 213 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::free_io_object(io_object * s)
```

Комментарий исходника

```
Free an existing I/O object.
```

<a id="sym-1614580"></a>

## boost::asio::detail::io_uring_service::do_cancel_ops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 218 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::io_uring_service::do_cancel_ops(per_io_object_data & io_obj,op_queue<operation> & ops)
```

Комментарий исходника

```
Helper function to cancel all operations associated with the given I/O
object. This function must be called while the I/O object's mutex is held.
Returns true if there are operations for which cancellation is pending.
```

<a id="sym-1614581"></a>

## boost::asio::detail::io_uring_service::do_add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 222 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::do_add_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to add a new timer queue.
```

<a id="sym-1614582"></a>

## boost::asio::detail::io_uring_service::do_remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 225 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::do_remove_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to remove a timer queue.
```

<a id="sym-1614583"></a>

## boost::asio::detail::io_uring_service::update_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 228 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::update_timeout()
```

Комментарий исходника

```
Called to recalculate and update the timeout.
```

<a id="sym-1614584"></a>

## boost::asio::detail::io_uring_service::get_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 231 · prototype

```
BOOST_ASIO_DECL __kernel_timespec boost::asio::detail::io_uring_service::get_timeout() const
```

Комментарий исходника

```
Get the current timeout value.
```

<a id="sym-1614585"></a>

## boost::asio::detail::io_uring_service::get_sqe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 234 · prototype

```
BOOST_ASIO_DECL::io_uring_sqe * boost::asio::detail::io_uring_service::get_sqe()
```

Комментарий исходника

```
Get a new submission queue entry, flushing the queue if necessary.
```

<a id="sym-1614586"></a>

## boost::asio::detail::io_uring_service::submit_sqes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 237 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::submit_sqes()
```

Комментарий исходника

```
Submit pending submission queue entries.
```

<a id="sym-1614587"></a>

## boost::asio::detail::io_uring_service::post_submit_sqes_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 240 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::post_submit_sqes_op(mutex::scoped_lock & lock)
```

Комментарий исходника

```
Post an operation to submit the pending submission queue entries.
```

<a id="sym-1614588"></a>

## boost::asio::detail::io_uring_service::push_submit_sqes_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 243 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::push_submit_sqes_op(op_queue<operation> & ops)
```

Комментарий исходника

```
Push an operation to submit the pending submission queue entries.
```

<a id="sym-1614589"></a>

## boost::asio::detail::io_uring_service::submit_sqes_op::submit_sqes_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 252 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::io_uring_service::submit_sqes_op::submit_sqes_op(io_uring_service * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614590"></a>

## boost::asio::detail::io_uring_service::submit_sqes_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_service.hpp, строка 253 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_service::submit_sqes_op::do_complete(void * owner,operation * base,const boost::system::error_code & ec,std::size_t bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614591"></a>

## boost::asio::detail::io_uring_socket_accept_op_base::io_uring_socket_accept_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_accept_op.hpp, строка 41 · function

```
boost::asio::detail::io_uring_socket_accept_op_base::io_uring_socket_accept_op_base(const boost::system::error_code & success_ec,socket_type socket,socket_ops::state_type state,Socket & peer,const Protocol & protocol,typename Protocol::endpoint * peer_endpoint,func_type complete_func)
```

AST · строки 41–55

```
45 Инициализирует — : io_uring_operation(success_ec, &io_uring_socket_accept_op_base::do_prepare, &io_uring_socket_accept_op_base::do_perform, complete_func), socket_(socket), state_(state), peer_(peer), protocol_(protocol), peer_endpoint_(peer_endpoint), addrlen_(peer_endpoint ? peer_endpoint->capacity() : 0)
54 Пустое тело функции.
```

<a id="sym-1614592"></a>

## boost::asio::detail::io_uring_socket_accept_op_base::do_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_accept_op.hpp, строка 57 · function

```
void boost::asio::detail::io_uring_socket_accept_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 57–73

```
59 Вызывает BOOST_ASIO_ASSUME(base != 0)
60 Объявляет — io_uring_socket_accept_op_base* o( static_cast<io_uring_socket_accept_op_base*>(base));
63 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
65   Вызывает ::io_uring_prep_poll_add(sqe, o->socket_, POLLIN)
67 Иначе
69   Вызывает ::io_uring_prep_accept(sqe, o->socket_, o->peer_endpoint_ ? o->peer_endpoint_->data() : 0, o->peer_endpoint_ ? &o->addrlen_ : 0, 0)
```

<a id="sym-1614593"></a>

## boost::asio::detail::io_uring_socket_accept_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_accept_op.hpp, строка 75 · function

```
bool boost::asio::detail::io_uring_socket_accept_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 75–103

```
77 Вызывает BOOST_ASIO_ASSUME(base != 0)
78 Объявляет — io_uring_socket_accept_op_base* o( static_cast<io_uring_socket_accept_op_base*>(base));
81 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
83   Объявляет — socket_type new_socket = invalid_socket;
84   Объявляет — std::size_t addrlen = static_cast<std::size_t>(o->addrlen_);
85   Объявляет — bool result = socket_ops::non_blocking_accept(o->socket_, o->state_, o->peer_endpoint_ ? o->peer_endpoint_->data() : 0, o->peer_endpoint_ ? &addrlen : 0, o->ec_, new_socket);
88   Вызывает o->new_socket_.reset(new_socket)
89   Записывает в o->addrlen_ значение static_cast<socklen_t>(addrlen)
90   Возвращает result
93 Если (o->ec_ && o->ec_ == boost::asio::error::would_block)
95   Обновляет o->state_ операцией |= с socket_ops::internal_non_blocking
96   Возвращает false
99 Если (after_completion && !o->ec_)
100   Вызывает o->new_socket_.reset(static_cast<int>(o->bytes_transferred_))
102 Возвращает after_completion
```

<a id="sym-1614594"></a>

## boost::asio::detail::io_uring_socket_accept_op_base::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_accept_op.hpp, строка 105 · function

```
void boost::asio::detail::io_uring_socket_accept_op_base::do_assign()
```

AST · строки 105–115

```
107 Если (new_socket_.get() != invalid_socket)
109   Если (peer_endpoint_)
110     Вызывает peer_endpoint_->resize(addrlen_)
111   Вызывает peer_.assign(protocol_, new_socket_.get(), ec_)
112   Если (!ec_)
113     Вызывает new_socket_.release()
```

<a id="sym-1614595"></a>

## boost::asio::detail::io_uring_socket_accept_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_accept_op.hpp, строка 133 · prototype

```
boost::asio::detail::io_uring_socket_accept_op::BOOST_ASIO_DEFINE_HANDLER_PTR(io_uring_socket_accept_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1614596"></a>

## boost::asio::detail::io_uring_socket_accept_op::io_uring_socket_accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_accept_op.hpp, строка 135 · function

```
boost::asio::detail::io_uring_socket_accept_op::io_uring_socket_accept_op(const boost::system::error_code & success_ec,socket_type socket,socket_ops::state_type state,Socket & peer,const Protocol & protocol,typename Protocol::endpoint * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 135–145

```
139 Инициализирует — : io_uring_socket_accept_op_base<Socket, Protocol>( success_ec, socket, state, peer, protocol, peer_endpoint, &io_uring_socket_accept_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
144 Пустое тело функции.
```

<a id="sym-1614597"></a>

## boost::asio::detail::io_uring_socket_accept_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_accept_op.hpp, строка 147 · function

```
void boost::asio::detail::io_uring_socket_accept_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 147–188

```
152 Вызывает BOOST_ASIO_ASSUME(base != 0)
153 Объявляет — io_uring_socket_accept_op* o(static_cast<io_uring_socket_accept_op*>(base));
154 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
157 Если (owner)
158   Вызывает o->do_assign()
160 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
163 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
167 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
175 Объявляет — detail::binder1<Handler, boost::system::error_code> handler(o->handler_, o->ec_);
177 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
178 Вызывает p.reset()
181 Если (owner)
183   Объявляет — fenced_block b(fenced_block::half);
184   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
185   Вызывает w.complete(handler, handler.handler_)
186   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1614598"></a>

## boost::asio::detail::io_uring_socket_move_accept_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_accept_op.hpp, строка 204 · prototype

```
boost::asio::detail::io_uring_socket_move_accept_op::BOOST_ASIO_DEFINE_HANDLER_PTR(io_uring_socket_move_accept_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1614599"></a>

## boost::asio::detail::io_uring_socket_move_accept_op::io_uring_socket_move_accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_accept_op.hpp, строка 206 · function

```
boost::asio::detail::io_uring_socket_move_accept_op::io_uring_socket_move_accept_op(const boost::system::error_code & success_ec,const PeerIoExecutor & peer_io_ex,socket_type socket,socket_ops::state_type state,const Protocol & protocol,typename Protocol::endpoint * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 206–218

```
211 Инициализирует — : peer_socket_type(peer_io_ex), io_uring_socket_accept_op_base<peer_socket_type, Protocol>( success_ec, socket, state, *this, protocol, peer_endpoint, &io_uring_socket_move_accept_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
217 Пустое тело функции.
```

<a id="sym-1614600"></a>

## boost::asio::detail::io_uring_socket_move_accept_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_accept_op.hpp, строка 220 · function

```
void boost::asio::detail::io_uring_socket_move_accept_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 220–264

```
225 Вызывает BOOST_ASIO_ASSUME(base != 0)
226 Объявляет — io_uring_socket_move_accept_op* o( static_cast<io_uring_socket_move_accept_op*>(base));
228 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
231 Если (owner)
232   Вызывает o->do_assign()
234 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
237 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
241 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
249 Объявляет — detail::move_binder2<Handler, boost::system::error_code, peer_socket_type> handler(0, static_cast<Handler&&>(o->handler_), o->ec_, static_cast<peer_socket_type&&>(*o));
253 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
254 Вызывает p.reset()
257 Если (owner)
259   Объявляет — fenced_block b(fenced_block::half);
260   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, "..."))
261   Вызывает w.complete(handler, handler.handler_)
262   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1614601"></a>

## boost::asio::detail::io_uring_socket_connect_op_base::io_uring_socket_connect_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_connect_op.hpp, строка 40 · function

```
boost::asio::detail::io_uring_socket_connect_op_base::io_uring_socket_connect_op_base(const boost::system::error_code & success_ec,socket_type socket,const typename Protocol::endpoint & endpoint,func_type complete_func)
```

AST · строки 40–49

```
43 Инициализирует — : io_uring_operation(success_ec, &io_uring_socket_connect_op_base::do_prepare, &io_uring_socket_connect_op_base::do_perform, complete_func), socket_(socket), endpoint_(endpoint)
48 Пустое тело функции.
```

<a id="sym-1614602"></a>

## boost::asio::detail::io_uring_socket_connect_op_base::do_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_connect_op.hpp, строка 51 · function

```
void boost::asio::detail::io_uring_socket_connect_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 51–60

```
53 Вызывает BOOST_ASIO_ASSUME(base != 0)
54 Объявляет — io_uring_socket_connect_op_base* o( static_cast<io_uring_socket_connect_op_base*>(base));
57 Вызывает ::io_uring_prep_connect(sqe, o->socket_, static_cast<sockaddr*>(o->endpoint_.data()), static_cast<socklen_t>(o->endpoint_.size()))
```

<a id="sym-1614603"></a>

## boost::asio::detail::io_uring_socket_connect_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_connect_op.hpp, строка 62 · function

```
bool boost::asio::detail::io_uring_socket_connect_op_base::do_perform(io_uring_operation *,bool after_completion)
```

AST · строки 62–65

```
64 Возвращает after_completion
```

<a id="sym-1614604"></a>

## boost::asio::detail::io_uring_socket_connect_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_connect_op.hpp, строка 77 · prototype

```
boost::asio::detail::io_uring_socket_connect_op::BOOST_ASIO_DEFINE_HANDLER_PTR(io_uring_socket_connect_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1614605"></a>

## boost::asio::detail::io_uring_socket_connect_op::io_uring_socket_connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_connect_op.hpp, строка 79 · function

```
boost::asio::detail::io_uring_socket_connect_op::io_uring_socket_connect_op(const boost::system::error_code & success_ec,socket_type socket,const typename Protocol::endpoint & endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 79–87

```
82 Инициализирует — : io_uring_socket_connect_op_base<Protocol>(success_ec, socket, endpoint, &io_uring_socket_connect_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
86 Пустое тело функции.
```

<a id="sym-1614606"></a>

## boost::asio::detail::io_uring_socket_connect_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_connect_op.hpp, строка 89 · function

```
void boost::asio::detail::io_uring_socket_connect_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 89–127

```
94 Вызывает BOOST_ASIO_ASSUME(base != 0)
95 Объявляет — io_uring_socket_connect_op* o (static_cast<io_uring_socket_connect_op*>(base));
97 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
99 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
102 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
106 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
114 Объявляет — detail::binder1<Handler, boost::system::error_code> handler(o->handler_, o->ec_);
116 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
117 Вызывает p.reset()
120 Если (owner)
122   Объявляет — fenced_block b(fenced_block::half);
123   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
124   Вызывает w.complete(handler, handler.handler_)
125   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1614607"></a>

## boost::asio::detail::io_uring_socket_recv_op_base::io_uring_socket_recv_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recv_op.hpp, строка 40 · function

```
boost::asio::detail::io_uring_socket_recv_op_base::io_uring_socket_recv_op_base(const boost::system::error_code & success_ec,socket_type socket,socket_ops::state_type state,const MutableBufferSequence & buffers,socket_base::message_flags flags,func_type complete_func)
```

AST · строки 40–56

```
44 Инициализирует — : io_uring_operation(success_ec, &io_uring_socket_recv_op_base::do_prepare, &io_uring_socket_recv_op_base::do_perform, complete_func), socket_(socket), state_(state), buffers_(buffers), flags_(flags), bufs_(buffers), msghdr_()
54 Записывает в msghdr_.msg_iov значение bufs_.buffers()
55 Записывает в msghdr_.msg_iovlen значение static_cast<int>(bufs_.count())
```

<a id="sym-1614608"></a>

## boost::asio::detail::io_uring_socket_recv_op_base::do_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recv_op.hpp, строка 58 · function

```
void boost::asio::detail::io_uring_socket_recv_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 58–80

```
60 Вызывает BOOST_ASIO_ASSUME(base != 0)
61 Объявляет — io_uring_socket_recv_op_base* o( static_cast<io_uring_socket_recv_op_base*>(base));
64 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
66   Объявляет — bool except_op = (o->flags_ & socket_base::message_out_of_band) != 0;
67   Вызывает ::io_uring_prep_poll_add(sqe, o->socket_, except_op ? POLLPRI : POLLIN)
69 Иначе
69   Если (o->bufs_.is_single_buffer && o->bufs_.is_registered_buffer && o->flags_ == 0)
72     Вызывает ::io_uring_prep_read_fixed(sqe, o->socket_, o->bufs_.buffers()->iov_base, o->bufs_.buffers()->iov_len, -1, o->bufs_.registered_id().native_handle())
76   Иначе
78     Вызывает ::io_uring_prep_recvmsg(sqe, o->socket_, &o->msghdr_, o->flags_)
```

<a id="sym-1614609"></a>

## boost::asio::detail::io_uring_socket_recv_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recv_op.hpp, строка 82 · function

```
bool boost::asio::detail::io_uring_socket_recv_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 82–124

```
84 Вызывает BOOST_ASIO_ASSUME(base != 0)
85 Объявляет — io_uring_socket_recv_op_base* o( static_cast<io_uring_socket_recv_op_base*>(base));
88 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
90   Объявляет — bool except_op = (o->flags_ & socket_base::message_out_of_band) != 0;
91   Если (after_completion || !except_op)
93     Если (o->bufs_.is_single_buffer)
95       Возвращает socket_ops::non_blocking_recv1(o->socket_, o->bufs_.first(o->buffers_).data(), o->bufs_.first(o->buffers_).size(), o->flags_, (o->state_ & socket_ops::stream_oriented) != 0, o->ec_, o->bytes_transferred_)
101     Иначе
103       Возвращает socket_ops::non_blocking_recv(o->socket_, o->bufs_.buffers(), o->bufs_.count(), o->flags_, (o->state_ & socket_ops::stream_oriented) != 0, o->ec_, o->bytes_transferred_)
110 Иначе
110   Если (after_completion)
112     Если (!o->ec_ && o->bytes_transferred_ == 0)
113       Если ((o->state_ & socket_ops::stream_oriented) != 0)
114         Записывает в o->ec_ значение boost::asio::error::eof
117 Если (o->ec_ && o->ec_ == boost::asio::error::would_block)
119   Обновляет o->state_ операцией |= с socket_ops::internal_non_blocking
120   Возвращает false
123 Возвращает after_completion
```

<a id="sym-1614610"></a>

## boost::asio::detail::io_uring_socket_recv_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recv_op.hpp, строка 141 · prototype

```
boost::asio::detail::io_uring_socket_recv_op::BOOST_ASIO_DEFINE_HANDLER_PTR(io_uring_socket_recv_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1614611"></a>

## boost::asio::detail::io_uring_socket_recv_op::io_uring_socket_recv_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recv_op.hpp, строка 143 · function

```
boost::asio::detail::io_uring_socket_recv_op::io_uring_socket_recv_op(const boost::system::error_code & success_ec,int socket,socket_ops::state_type state,const MutableBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 143–152

```
147 Инициализирует — : io_uring_socket_recv_op_base<MutableBufferSequence>(success_ec, socket, state, buffers, flags, &io_uring_socket_recv_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
151 Пустое тело функции.
```

<a id="sym-1614612"></a>

## boost::asio::detail::io_uring_socket_recv_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recv_op.hpp, строка 154 · function

```
void boost::asio::detail::io_uring_socket_recv_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 154–192

```
159 Вызывает BOOST_ASIO_ASSUME(base != 0)
160 Объявляет — io_uring_socket_recv_op* o (static_cast<io_uring_socket_recv_op*>(base));
162 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
164 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
167 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
171 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
179 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
181 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
182 Вызывает p.reset()
185 Если (owner)
187   Объявляет — fenced_block b(fenced_block::half);
188   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
189   Вызывает w.complete(handler, handler.handler_)
190   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1614613"></a>

## boost::asio::detail::io_uring_socket_recvfrom_op_base::io_uring_socket_recvfrom_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recvfrom_op.hpp, строка 40 · function

```
boost::asio::detail::io_uring_socket_recvfrom_op_base::io_uring_socket_recvfrom_op_base(const boost::system::error_code & success_ec,socket_type socket,socket_ops::state_type state,const MutableBufferSequence & buffers,Endpoint & endpoint,socket_base::message_flags flags,func_type complete_func)
```

AST · строки 40–60

```
44 Инициализирует — : io_uring_operation(success_ec, &io_uring_socket_recvfrom_op_base::do_prepare, &io_uring_socket_recvfrom_op_base::do_perform, complete_func), socket_(socket), state_(state), buffers_(buffers), sender_endpoint_(endpoint), flags_(flags), bufs_(buffers), msghdr_()
55 Записывает в msghdr_.msg_iov значение bufs_.buffers()
56 Записывает в msghdr_.msg_iovlen значение static_cast<int>(bufs_.count())
57 Записывает в msghdr_.msg_name значение static_cast<sockaddr*>( static_cast<void*>(sender_endpoint_.data()))
59 Записывает в msghdr_.msg_namelen значение sender_endpoint_.capacity()
```

<a id="sym-1614614"></a>

## boost::asio::detail::io_uring_socket_recvfrom_op_base::do_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recvfrom_op.hpp, строка 62 · function

```
void boost::asio::detail::io_uring_socket_recvfrom_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 62–77

```
64 Вызывает BOOST_ASIO_ASSUME(base != 0)
65 Объявляет — io_uring_socket_recvfrom_op_base* o( static_cast<io_uring_socket_recvfrom_op_base*>(base));
68 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
70   Объявляет — bool except_op = (o->flags_ & socket_base::message_out_of_band) != 0;
71   Вызывает ::io_uring_prep_poll_add(sqe, o->socket_, except_op ? POLLPRI : POLLIN)
73 Иначе
75   Вызывает ::io_uring_prep_recvmsg(sqe, o->socket_, &o->msghdr_, o->flags_)
```

<a id="sym-1614615"></a>

## boost::asio::detail::io_uring_socket_recvfrom_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recvfrom_op.hpp, строка 79 · function

```
bool boost::asio::detail::io_uring_socket_recvfrom_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 79–121

```
81 Вызывает BOOST_ASIO_ASSUME(base != 0)
82 Объявляет — io_uring_socket_recvfrom_op_base* o( static_cast<io_uring_socket_recvfrom_op_base*>(base));
85 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
87   Объявляет — bool except_op = (o->flags_ & socket_base::message_out_of_band) != 0;
88   Если (after_completion || !except_op)
90     Объявляет — std::size_t addr_len = o->sender_endpoint_.capacity();
91     Объявляет — bool result;
92     Если (o->bufs_.is_single_buffer)
94       Записывает в result значение socket_ops::non_blocking_recvfrom1(o->socket_, o->bufs_.first(o->buffers_).data(), o->bufs_.first(o->buffers_).size(), o->flags_, o->sender_endpoint_.data(), &addr_len, o->ec_, o->bytes_transferred_)
100     Иначе
102       Записывает в result значение socket_ops::non_blocking_recvfrom(o->socket_, o->bufs_.buffers(), o->bufs_.count(), o->flags_, o->sender_endpoint_.data(), &addr_len, o->ec_, o->bytes_transferred_)
107     Если (result && !o->ec_)
108       Вызывает o->sender_endpoint_.resize(addr_len)
111 Иначе
111   Если (after_completion && !o->ec_)
112     Вызывает o->sender_endpoint_.resize(o->msghdr_.msg_namelen)
114 Если (o->ec_ && o->ec_ == boost::asio::error::would_block)
116   Обновляет o->state_ операцией |= с socket_ops::internal_non_blocking
117   Возвращает false
120 Возвращает after_completion
```

<a id="sym-1614616"></a>

## boost::asio::detail::io_uring_socket_recvfrom_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recvfrom_op.hpp, строка 140 · prototype

```
boost::asio::detail::io_uring_socket_recvfrom_op::BOOST_ASIO_DEFINE_HANDLER_PTR(io_uring_socket_recvfrom_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1614617"></a>

## boost::asio::detail::io_uring_socket_recvfrom_op::io_uring_socket_recvfrom_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recvfrom_op.hpp, строка 142 · function

```
boost::asio::detail::io_uring_socket_recvfrom_op::io_uring_socket_recvfrom_op(const boost::system::error_code & success_ec,int socket,socket_ops::state_type state,const MutableBufferSequence & buffers,Endpoint & endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 142–153

```
147 Инициализирует — : io_uring_socket_recvfrom_op_base<MutableBufferSequence, Endpoint>( success_ec, socket, state, buffers, endpoint, flags, &io_uring_socket_recvfrom_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
152 Пустое тело функции.
```

<a id="sym-1614618"></a>

## boost::asio::detail::io_uring_socket_recvfrom_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recvfrom_op.hpp, строка 155 · function

```
void boost::asio::detail::io_uring_socket_recvfrom_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 155–193

```
160 Вызывает BOOST_ASIO_ASSUME(base != 0)
161 Объявляет — io_uring_socket_recvfrom_op* o (static_cast<io_uring_socket_recvfrom_op*>(base));
163 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
165 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
168 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
172 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
180 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
182 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
183 Вызывает p.reset()
186 Если (owner)
188   Объявляет — fenced_block b(fenced_block::half);
189   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
190   Вызывает w.complete(handler, handler.handler_)
191   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1614619"></a>

## boost::asio::detail::io_uring_socket_recvmsg_op_base::io_uring_socket_recvmsg_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recvmsg_op.hpp, строка 40 · function

```
boost::asio::detail::io_uring_socket_recvmsg_op_base::io_uring_socket_recvmsg_op_base(const boost::system::error_code & success_ec,socket_type socket,socket_ops::state_type state,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,func_type complete_func)
```

AST · строки 40–57

```
44 Инициализирует — : io_uring_operation(success_ec, &io_uring_socket_recvmsg_op_base::do_prepare, &io_uring_socket_recvmsg_op_base::do_perform, complete_func), socket_(socket), state_(state), buffers_(buffers), in_flags_(in_flags), out_flags_(out_flags), bufs_(buffers), msghdr_()
55 Записывает в msghdr_.msg_iov значение bufs_.buffers()
56 Записывает в msghdr_.msg_iovlen значение static_cast<int>(bufs_.count())
```

<a id="sym-1614620"></a>

## boost::asio::detail::io_uring_socket_recvmsg_op_base::do_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recvmsg_op.hpp, строка 59 · function

```
void boost::asio::detail::io_uring_socket_recvmsg_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 59–74

```
61 Вызывает BOOST_ASIO_ASSUME(base != 0)
62 Объявляет — io_uring_socket_recvmsg_op_base* o( static_cast<io_uring_socket_recvmsg_op_base*>(base));
65 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
67   Объявляет — bool except_op = (o->in_flags_ & socket_base::message_out_of_band) != 0;
68   Вызывает ::io_uring_prep_poll_add(sqe, o->socket_, except_op ? POLLPRI : POLLIN)
70 Иначе
72   Вызывает ::io_uring_prep_recvmsg(sqe, o->socket_, &o->msghdr_, o->in_flags_)
```

<a id="sym-1614621"></a>

## boost::asio::detail::io_uring_socket_recvmsg_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recvmsg_op.hpp, строка 76 · function

```
bool boost::asio::detail::io_uring_socket_recvmsg_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 76–107

```
78 Вызывает BOOST_ASIO_ASSUME(base != 0)
79 Объявляет — io_uring_socket_recvmsg_op_base* o( static_cast<io_uring_socket_recvmsg_op_base*>(base));
82 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
84   Объявляет — bool except_op = (o->in_flags_ & socket_base::message_out_of_band) != 0;
85   Если (after_completion || !except_op)
87     Возвращает socket_ops::non_blocking_recvmsg(o->socket_, o->bufs_.buffers(), o->bufs_.count(), o->in_flags_, o->out_flags_, o->ec_, o->bytes_transferred_)
92 Иначе
92   Если (after_completion)
94     Если (!o->ec_)
95       Записывает в o->out_flags_ значение o->msghdr_.msg_flags
96     Иначе
97       Записывает в o->out_flags_ значение 0
100 Если (o->ec_ && o->ec_ == boost::asio::error::would_block)
102   Обновляет o->state_ операцией |= с socket_ops::internal_non_blocking
103   Возвращает false
106 Возвращает after_completion
```

<a id="sym-1614622"></a>

## boost::asio::detail::io_uring_socket_recvmsg_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recvmsg_op.hpp, строка 125 · prototype

```
boost::asio::detail::io_uring_socket_recvmsg_op::BOOST_ASIO_DEFINE_HANDLER_PTR(io_uring_socket_recvmsg_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1614623"></a>

## boost::asio::detail::io_uring_socket_recvmsg_op::io_uring_socket_recvmsg_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recvmsg_op.hpp, строка 127 · function

```
boost::asio::detail::io_uring_socket_recvmsg_op::io_uring_socket_recvmsg_op(const boost::system::error_code & success_ec,int socket,socket_ops::state_type state,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 127–139

```
133 Инициализирует — : io_uring_socket_recvmsg_op_base<MutableBufferSequence>(success_ec, socket, state, buffers, in_flags, out_flags, &io_uring_socket_recvmsg_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
138 Пустое тело функции.
```

<a id="sym-1614624"></a>

## boost::asio::detail::io_uring_socket_recvmsg_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_recvmsg_op.hpp, строка 141 · function

```
void boost::asio::detail::io_uring_socket_recvmsg_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 141–179

```
146 Вызывает BOOST_ASIO_ASSUME(base != 0)
147 Объявляет — io_uring_socket_recvmsg_op* o (static_cast<io_uring_socket_recvmsg_op*>(base));
149 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
151 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
154 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
158 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
166 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
168 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
169 Вызывает p.reset()
172 Если (owner)
174   Объявляет — fenced_block b(fenced_block::half);
175   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
176   Вызывает w.complete(handler, handler.handler_)
177   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1614625"></a>

## boost::asio::detail::io_uring_socket_send_op_base::io_uring_socket_send_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_send_op.hpp, строка 40 · function

```
boost::asio::detail::io_uring_socket_send_op_base::io_uring_socket_send_op_base(const boost::system::error_code & success_ec,socket_type socket,socket_ops::state_type state,const ConstBufferSequence & buffers,socket_base::message_flags flags,func_type complete_func)
```

AST · строки 40–56

```
44 Инициализирует — : io_uring_operation(success_ec, &io_uring_socket_send_op_base::do_prepare, &io_uring_socket_send_op_base::do_perform, complete_func), socket_(socket), state_(state), buffers_(buffers), flags_(flags), bufs_(buffers), msghdr_()
54 Записывает в msghdr_.msg_iov значение bufs_.buffers()
55 Записывает в msghdr_.msg_iovlen значение static_cast<int>(bufs_.count())
```

<a id="sym-1614626"></a>

## boost::asio::detail::io_uring_socket_send_op_base::do_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_send_op.hpp, строка 58 · function

```
void boost::asio::detail::io_uring_socket_send_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 58–79

```
60 Вызывает BOOST_ASIO_ASSUME(base != 0)
61 Объявляет — io_uring_socket_send_op_base* o( static_cast<io_uring_socket_send_op_base*>(base));
64 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
66   Вызывает ::io_uring_prep_poll_add(sqe, o->socket_, POLLOUT)
68 Иначе
68   Если (o->bufs_.is_single_buffer && o->bufs_.is_registered_buffer && o->flags_ == 0)
71     Вызывает ::io_uring_prep_write_fixed(sqe, o->socket_, o->bufs_.buffers()->iov_base, o->bufs_.buffers()->iov_len, -1, o->bufs_.registered_id().native_handle())
75   Иначе
77     Вызывает ::io_uring_prep_sendmsg(sqe, o->socket_, &o->msghdr_, o->flags_)
```

<a id="sym-1614627"></a>

## boost::asio::detail::io_uring_socket_send_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_send_op.hpp, строка 81 · function

```
bool boost::asio::detail::io_uring_socket_send_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 81–111

```
83 Вызывает BOOST_ASIO_ASSUME(base != 0)
84 Объявляет — io_uring_socket_send_op_base* o( static_cast<io_uring_socket_send_op_base*>(base));
87 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
89   Если (o->bufs_.is_single_buffer)
91     Возвращает socket_ops::non_blocking_send1(o->socket_, o->bufs_.first(o->buffers_).data(), o->bufs_.first(o->buffers_).size(), o->flags_, o->ec_, o->bytes_transferred_)
96   Иначе
98     Возвращает socket_ops::non_blocking_send(o->socket_, o->bufs_.buffers(), o->bufs_.count(), o->flags_, o->ec_, o->bytes_transferred_)
104 Если (o->ec_ && o->ec_ == boost::asio::error::would_block)
106   Обновляет o->state_ операцией |= с socket_ops::internal_non_blocking
107   Возвращает false
110 Возвращает after_completion
```

<a id="sym-1614628"></a>

## boost::asio::detail::io_uring_socket_send_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_send_op.hpp, строка 127 · prototype

```
boost::asio::detail::io_uring_socket_send_op::BOOST_ASIO_DEFINE_HANDLER_PTR(io_uring_socket_send_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1614629"></a>

## boost::asio::detail::io_uring_socket_send_op::io_uring_socket_send_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_send_op.hpp, строка 129 · function

```
boost::asio::detail::io_uring_socket_send_op::io_uring_socket_send_op(const boost::system::error_code & success_ec,int socket,socket_ops::state_type state,const ConstBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 129–138

```
133 Инициализирует — : io_uring_socket_send_op_base<ConstBufferSequence>(success_ec, socket, state, buffers, flags, &io_uring_socket_send_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
137 Пустое тело функции.
```

<a id="sym-1614630"></a>

## boost::asio::detail::io_uring_socket_send_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_send_op.hpp, строка 140 · function

```
void boost::asio::detail::io_uring_socket_send_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 140–178

```
145 Вызывает BOOST_ASIO_ASSUME(base != 0)
146 Объявляет — io_uring_socket_send_op* o (static_cast<io_uring_socket_send_op*>(base));
148 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
150 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
153 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
157 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
165 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
167 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
168 Вызывает p.reset()
171 Если (owner)
173   Объявляет — fenced_block b(fenced_block::half);
174   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
175   Вызывает w.complete(handler, handler.handler_)
176   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1614631"></a>

## boost::asio::detail::io_uring_socket_sendto_op_base::io_uring_socket_sendto_op_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_sendto_op.hpp, строка 40 · function

```
boost::asio::detail::io_uring_socket_sendto_op_base::io_uring_socket_sendto_op_base(const boost::system::error_code & success_ec,socket_type socket,socket_ops::state_type state,const ConstBufferSequence & buffers,const Endpoint & endpoint,socket_base::message_flags flags,func_type complete_func)
```

AST · строки 40–60

```
44 Инициализирует — : io_uring_operation(success_ec, &io_uring_socket_sendto_op_base::do_prepare, &io_uring_socket_sendto_op_base::do_perform, complete_func), socket_(socket), state_(state), buffers_(buffers), destination_(endpoint), flags_(flags), bufs_(buffers), msghdr_()
55 Записывает в msghdr_.msg_iov значение bufs_.buffers()
56 Записывает в msghdr_.msg_iovlen значение static_cast<int>(bufs_.count())
57 Записывает в msghdr_.msg_name значение static_cast<sockaddr*>( static_cast<void*>(destination_.data()))
59 Записывает в msghdr_.msg_namelen значение destination_.size()
```

<a id="sym-1614632"></a>

## boost::asio::detail::io_uring_socket_sendto_op_base::do_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_sendto_op.hpp, строка 62 · function

```
void boost::asio::detail::io_uring_socket_sendto_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 62–76

```
64 Вызывает BOOST_ASIO_ASSUME(base != 0)
65 Объявляет — io_uring_socket_sendto_op_base* o( static_cast<io_uring_socket_sendto_op_base*>(base));
68 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
70   Вызывает ::io_uring_prep_poll_add(sqe, o->socket_, POLLOUT)
72 Иначе
74   Вызывает ::io_uring_prep_sendmsg(sqe, o->socket_, &o->msghdr_, o->flags_)
```

<a id="sym-1614633"></a>

## boost::asio::detail::io_uring_socket_sendto_op_base::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_sendto_op.hpp, строка 78 · function

```
bool boost::asio::detail::io_uring_socket_sendto_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 78–110

```
80 Вызывает BOOST_ASIO_ASSUME(base != 0)
81 Объявляет — io_uring_socket_sendto_op_base* o( static_cast<io_uring_socket_sendto_op_base*>(base));
84 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
86   Если (o->bufs_.is_single_buffer)
88     Возвращает socket_ops::non_blocking_sendto1(o->socket_, o->bufs_.first(o->buffers_).data(), o->bufs_.first(o->buffers_).size(), o->flags_, o->destination_.data(), o->destination_.size(), o->ec_, o->bytes_transferred_)
94   Иначе
96     Возвращает socket_ops::non_blocking_sendto(o->socket_, o->bufs_.buffers(), o->bufs_.count(), o->flags_, o->destination_.data(), o->destination_.size(), o->ec_, o->bytes_transferred_)
103 Если (o->ec_ && o->ec_ == boost::asio::error::would_block)
105   Обновляет o->state_ операцией |= с socket_ops::internal_non_blocking
106   Возвращает false
109 Возвращает after_completion
```

<a id="sym-1614634"></a>

## boost::asio::detail::io_uring_socket_sendto_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_sendto_op.hpp, строка 128 · prototype

```
boost::asio::detail::io_uring_socket_sendto_op::BOOST_ASIO_DEFINE_HANDLER_PTR(io_uring_socket_sendto_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1614635"></a>

## boost::asio::detail::io_uring_socket_sendto_op::io_uring_socket_sendto_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_sendto_op.hpp, строка 130 · function

```
boost::asio::detail::io_uring_socket_sendto_op::io_uring_socket_sendto_op(const boost::system::error_code & success_ec,int socket,socket_ops::state_type state,const ConstBufferSequence & buffers,const Endpoint & endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 130–141

```
135 Инициализирует — : io_uring_socket_sendto_op_base<ConstBufferSequence, Endpoint>( success_ec, socket, state, buffers, endpoint, flags, &io_uring_socket_sendto_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
140 Пустое тело функции.
```

<a id="sym-1614636"></a>

## boost::asio::detail::io_uring_socket_sendto_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_sendto_op.hpp, строка 143 · function

```
void boost::asio::detail::io_uring_socket_sendto_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 143–181

```
148 Вызывает BOOST_ASIO_ASSUME(base != 0)
149 Объявляет — io_uring_socket_sendto_op* o (static_cast<io_uring_socket_sendto_op*>(base));
151 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
153 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
156 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
160 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
168 Объявляет — detail::binder2<Handler, boost::system::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
170 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
171 Вызывает p.reset()
174 Если (owner)
176   Объявляет — fenced_block b(fenced_block::half);
177   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
178   Вызывает w.complete(handler, handler.handler_)
179   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1614637"></a>

## boost::asio::detail::io_uring_socket_service::implementation_type::implementation_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 66 · function

```
boost::asio::detail::io_uring_socket_service::implementation_type::implementation_type()
```

AST · строки 66–69

```
67 Инициализирует — : protocol_(endpoint_type().protocol())
68 Пустое тело функции.
```

<a id="sym-1614638"></a>

## boost::asio::detail::io_uring_socket_service::io_uring_socket_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 76 · function

```
boost::asio::detail::io_uring_socket_service::io_uring_socket_service(execution_context & context)
```

AST · строки 76–81

```
77 Инициализирует — : execution_context_service_base< io_uring_socket_service<Protocol>>(context), io_uring_socket_service_base(context)
80 Пустое тело функции.
```

<a id="sym-1614639"></a>

## boost::asio::detail::io_uring_socket_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 84 · function

```
void boost::asio::detail::io_uring_socket_service::shutdown()
```

Передаёт управление this->base_shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает this->base_shutdown()
```

<a id="sym-1614640"></a>

## boost::asio::detail::io_uring_socket_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 90 · function

```
void boost::asio::detail::io_uring_socket_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

AST · строки 90–97

```
93 Вызывает this->base_move_construct(impl, other_impl)
95 Записывает в impl.protocol_ значение other_impl.protocol_
96 Записывает в other_impl.protocol_ значение endpoint_type().protocol()
```

<a id="sym-1614641"></a>

## boost::asio::detail::io_uring_socket_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 100 · function

```
void boost::asio::detail::io_uring_socket_service::move_assign(implementation_type & impl,io_uring_socket_service_base & other_service,implementation_type & other_impl)
```

AST · строки 100–108

```
104 Вызывает this->base_move_assign(impl, other_service, other_impl)
106 Записывает в impl.protocol_ значение other_impl.protocol_
107 Записывает в other_impl.protocol_ значение endpoint_type().protocol()
```

<a id="sym-1614642"></a>

## boost::asio::detail::io_uring_socket_service::converting_move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 112 · function

```
void boost::asio::detail::io_uring_socket_service::converting_move_construct(implementation_type & impl,io_uring_socket_service<Protocol1> &,typename io_uring_socket_service<Protocol1>::implementation_type & other_impl)
```

AST с фрагментами · строки 112–121

```
117 Вызывает this->base_move_construct(impl, other_impl)
119 Записывает в impl.protocol_ значение protocol_type(other_impl.protocol_)
120 Обновляет other_impl.protocol_ операцией = typename с Protocol1::endpoint().protocol()
```

<a id="sym-1614643"></a>

## boost::asio::detail::io_uring_socket_service::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 124 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service::open(implementation_type & impl,const protocol_type & protocol,boost::system::error_code & ec)
```

AST · строки 124–132

```
127 Если (!do_open(impl, protocol.family(), protocol.type(), protocol.protocol(), ec))
129   Записывает в impl.protocol_ значение protocol
130 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
131 Возвращает ec
```

<a id="sym-1614644"></a>

## boost::asio::detail::io_uring_socket_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 135 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service::assign(implementation_type & impl,const protocol_type & protocol,const native_handle_type & native_socket,boost::system::error_code & ec)
```

AST · строки 135–143

```
139 Если (!do_assign(impl, protocol.type(), native_socket, ec))
140   Записывает в impl.protocol_ значение protocol
141 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
142 Возвращает ec
```

<a id="sym-1614645"></a>

## boost::asio::detail::io_uring_socket_service::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 146 · function

```
native_handle_type boost::asio::detail::io_uring_socket_service::native_handle(implementation_type & impl)
```

AST · строки 146–149

```
148 Возвращает impl.socket_
```

<a id="sym-1614646"></a>

## boost::asio::detail::io_uring_socket_service::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 152 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service::bind(implementation_type & impl,const endpoint_type & endpoint,boost::system::error_code & ec)
```

AST · строки 152–158

```
155 Вызывает socket_ops::bind(impl.socket_, endpoint.data(), endpoint.size(), ec)
156 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
157 Возвращает ec
```

<a id="sym-1614647"></a>

## boost::asio::detail::io_uring_socket_service::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 162 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service::set_option(implementation_type & impl,const Option & option,boost::system::error_code & ec)
```

AST · строки 162–170

```
165 Вызывает socket_ops::setsockopt(impl.socket_, impl.state_, option.level(impl.protocol_), option.name(impl.protocol_), option.data(impl.protocol_), option.size(impl.protocol_), ec)
168 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
169 Возвращает ec
```

<a id="sym-1614648"></a>

## boost::asio::detail::io_uring_socket_service::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 174 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service::get_option(const implementation_type & impl,Option & option,boost::system::error_code & ec) const
```

AST · строки 174–185

```
177 Объявляет — std::size_t size = option.size(impl.protocol_);
178 Вызывает socket_ops::getsockopt(impl.socket_, impl.state_, option.level(impl.protocol_), option.name(impl.protocol_), option.data(impl.protocol_), &size, ec)
181 Если (!ec)
182   Вызывает option.resize(impl.protocol_, size)
183 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
184 Возвращает ec
```

<a id="sym-1614649"></a>

## boost::asio::detail::io_uring_socket_service::local_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 188 · function

```
endpoint_type boost::asio::detail::io_uring_socket_service::local_endpoint(const implementation_type & impl,boost::system::error_code & ec) const
```

AST · строки 188–200

```
191 Объявляет — endpoint_type endpoint;
192 Объявляет — std::size_t addr_len = endpoint.capacity();
193 Если (socket_ops::getsockname(impl.socket_, endpoint.data(), &addr_len, ec))
195   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
196   Возвращает endpoint_type()
198 Вызывает endpoint.resize(addr_len)
199 Возвращает endpoint
```

<a id="sym-1614650"></a>

## boost::asio::detail::io_uring_socket_service::remote_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 203 · function

```
endpoint_type boost::asio::detail::io_uring_socket_service::remote_endpoint(const implementation_type & impl,boost::system::error_code & ec) const
```

AST · строки 203–216

```
206 Объявляет — endpoint_type endpoint;
207 Объявляет — std::size_t addr_len = endpoint.capacity();
208 Если (socket_ops::getpeername(impl.socket_, endpoint.data(), &addr_len, false, ec))
211   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
212   Возвращает endpoint_type()
214 Вызывает endpoint.resize(addr_len)
215 Возвращает endpoint
```

<a id="sym-1614651"></a>

## boost::asio::detail::io_uring_socket_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 219 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service::shutdown(base_implementation_type & impl,socket_base::shutdown_type what,boost::system::error_code & ec)
```

AST · строки 219–225

```
222 Вызывает socket_ops::shutdown(impl.socket_, what, ec)
223 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
224 Возвращает ec
```

<a id="sym-1614652"></a>

## boost::asio::detail::io_uring_socket_service::send_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 230 · function

```
size_t boost::asio::detail::io_uring_socket_service::send_to(implementation_type & impl,const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST · строки 230–255

```
234 Операция — typedef buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence> bufs_type;
237 Объявляет — size_t n;
238 Если (bufs_type::is_single_buffer)
240   Записывает в n значение socket_ops::sync_sendto1(impl.socket_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), flags, destination.data(), destination.size(), ec)
245 Иначе
247   Объявляет — bufs_type bufs(buffers);
248   Записывает в n значение socket_ops::sync_sendto(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, destination.data(), destination.size(), ec)
253 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
254 Возвращает n
```

<a id="sym-1614653"></a>

## boost::asio::detail::io_uring_socket_service::send_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 258 · function

```
size_t boost::asio::detail::io_uring_socket_service::send_to(implementation_type & impl,const null_buffers &,const endpoint_type &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 258–266

```
263 Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
264 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
265 Возвращает 0
```

<a id="sym-1614654"></a>

## boost::asio::detail::io_uring_socket_service::async_send_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 271 · function

```
void boost::asio::detail::io_uring_socket_service::async_send_to(implementation_type & impl,const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 271–303

```
276 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
279 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
283 Операция — typedef io_uring_socket_sendto_op<ConstBufferSequence, endpoint_type, Handler, IoExecutor> op;
285 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
287 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, buffers, destination, flags, handler, io_ex)
291 Если (slot.is_connected())
293   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::write_op)
298 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_send_to"))
301 Вызывает start_op(impl, io_uring_service::write_op, p.p, is_continuation, false)
302 Записывает в p.v значение p.p = 0
```

<a id="sym-1614655"></a>

## boost::asio::detail::io_uring_socket_service::async_send_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 307 · function

```
void boost::asio::detail::io_uring_socket_service::async_send_to(implementation_type & impl,const null_buffers &,const endpoint_type &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 307–336

```
311 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
314 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
318 Операция — typedef io_uring_null_buffers_op<Handler, IoExecutor> op;
319 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
321 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, POLLOUT, handler, io_ex)
324 Если (slot.is_connected())
326   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::write_op)
331 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_send_to(null_buffers)"))
334 Вызывает start_op(impl, io_uring_service::write_op, p.p, is_continuation, false)
335 Записывает в p.v значение p.p = 0
```

<a id="sym-1614656"></a>

## boost::asio::detail::io_uring_socket_service::receive_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 341 · function

```
size_t boost::asio::detail::io_uring_socket_service::receive_from(implementation_type & impl,const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST · строки 341–369

```
346 Операция — typedef buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs_type;
349 Объявляет — std::size_t addr_len = sender_endpoint.capacity();
350 Объявляет — std::size_t n;
351 Если (bufs_type::is_single_buffer)
353   Записывает в n значение socket_ops::sync_recvfrom1(impl.socket_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), flags, sender_endpoint.data(), &addr_len, ec)
357 Иначе
359   Объявляет — bufs_type bufs(buffers);
360   Записывает в n значение socket_ops::sync_recvfrom(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, sender_endpoint.data(), &addr_len, ec)
364 Если (!ec)
365   Вызывает sender_endpoint.resize(addr_len)
367 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
368 Возвращает n
```

<a id="sym-1614657"></a>

## boost::asio::detail::io_uring_socket_service::receive_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 372 · function

```
size_t boost::asio::detail::io_uring_socket_service::receive_from(implementation_type & impl,const null_buffers &,endpoint_type & sender_endpoint,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 372–384

```
377 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
380 Записывает в sender_endpoint значение endpoint_type()
382 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
383 Возвращает 0
```

<a id="sym-1614658"></a>

## boost::asio::detail::io_uring_socket_service::async_receive_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 391 · function

```
void boost::asio::detail::io_uring_socket_service::async_receive_from(implementation_type & impl,const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 391–426

```
396 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
399 Объявляет — int op_type = (flags & socket_base::message_out_of_band) ? io_uring_service::except_op : io_uring_service::read_op;
402 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
406 Операция — typedef io_uring_socket_recvfrom_op<MutableBufferSequence, endpoint_type, Handler, IoExecutor> op;
408 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
410 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, buffers, sender_endpoint, flags, handler, io_ex)
414 Если (slot.is_connected())
416   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>( &io_uring_service_, &impl.io_object_data_, op_type)
421 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive_from"))
424 Вызывает start_op(impl, op_type, p.p, is_continuation, false)
425 Записывает в p.v значение p.p = 0
```

<a id="sym-1614659"></a>

## boost::asio::detail::io_uring_socket_service::async_receive_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 430 · function

```
void boost::asio::detail::io_uring_socket_service::async_receive_from(implementation_type & impl,const null_buffers &,endpoint_type & sender_endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 430–475

```
434 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
437 Объявляет — int op_type;
438 Объявляет — int poll_flags;
439 Если ((flags & socket_base::message_out_of_band) != 0)
441   Записывает в op_type значение io_uring_service::except_op
442   Записывает в poll_flags значение POLLPRI
444 Иначе
446   Записывает в op_type значение io_uring_service::read_op
447   Записывает в poll_flags значение POLLIN
450 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
454 Операция — typedef io_uring_null_buffers_op<Handler, IoExecutor> op;
455 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
457 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, poll_flags, handler, io_ex)
460 Если (slot.is_connected())
462   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>( &io_uring_service_, &impl.io_object_data_, op_type)
467 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive_from(null_buffers)"))
471 Записывает в sender_endpoint значение endpoint_type()
473 Вызывает start_op(impl, op_type, p.p, is_continuation, false)
474 Записывает в p.v значение p.p = 0
```

<a id="sym-1614660"></a>

## boost::asio::detail::io_uring_socket_service::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 479 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service::accept(implementation_type & impl,Socket & peer,endpoint_type * peer_endpoint,boost::system::error_code & ec)
```

AST · строки 479–507

```
483 Если (peer.is_open())
485   Записывает в ec значение boost::asio::error::already_open
486   Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
487   Возвращает ec
490 Объявляет — std::size_t addr_len = peer_endpoint ? peer_endpoint->capacity() : 0;
491 Объявляет — socket_holder new_socket(socket_ops::sync_accept(impl.socket_, impl.state_, peer_endpoint ? peer_endpoint->data() : 0, peer_endpoint ? &addr_len : 0, ec));
496 Если (new_socket.get() != invalid_socket)
498   Если (peer_endpoint)
499     Вызывает peer_endpoint->resize(addr_len)
500   Вызывает peer.assign(impl.protocol_, new_socket.get(), ec)
501   Если (!ec)
502     Вызывает new_socket.release()
505 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
506 Возвращает ec
```

<a id="sym-1614661"></a>

## boost::asio::detail::io_uring_socket_service::async_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 512 · function

```
void boost::asio::detail::io_uring_socket_service::async_accept(implementation_type & impl,Socket & peer,endpoint_type * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 512–541

```
515 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
518 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
522 Операция — typedef io_uring_socket_accept_op<Socket, Protocol, Handler, IoExecutor> op;
523 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
525 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, peer, impl.protocol_, peer_endpoint, handler, io_ex)
529 Если (slot.is_connected() && !peer.is_open())
531   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::read_op)
536 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_accept"))
539 Вызывает start_accept_op(impl, p.p, is_continuation, peer.is_open())
540 Записывает в p.v значение p.p = 0
```

<a id="sym-1614662"></a>

## boost::asio::detail::io_uring_socket_service::async_move_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 546 · function

```
void boost::asio::detail::io_uring_socket_service::async_move_accept(implementation_type & impl,const PeerIoExecutor & peer_io_ex,endpoint_type * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 546–577

```
550 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
553 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
557 Операция — typedef io_uring_socket_move_accept_op<Protocol, PeerIoExecutor, Handler, IoExecutor> op;
559 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
561 Записывает в p.p значение new (p.v) op(success_ec_, peer_io_ex, impl.socket_, impl.state_, impl.protocol_, peer_endpoint, handler, io_ex)
565 Если (slot.is_connected())
567   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::read_op)
572 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_accept"))
575 Вызывает start_accept_op(impl, p.p, is_continuation, false)
576 Записывает в p.v значение p.p = 0
```

<a id="sym-1614663"></a>

## boost::asio::detail::io_uring_socket_service::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 580 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service::connect(implementation_type & impl,const endpoint_type & peer_endpoint,boost::system::error_code & ec)
```

AST · строки 580–586

```
583 Вызывает socket_ops::sync_connect(impl.socket_, peer_endpoint.data(), peer_endpoint.size(), ec)
585 Возвращает ec
```

<a id="sym-1614664"></a>

## boost::asio::detail::io_uring_socket_service::async_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service.hpp, строка 590 · function

```
void boost::asio::detail::io_uring_socket_service::async_connect(implementation_type & impl,const endpoint_type & peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 590–620

```
594 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
597 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
601 Операция — typedef io_uring_socket_connect_op<Protocol, Handler, IoExecutor> op;
602 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
604 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, peer_endpoint, handler, io_ex)
608 Если (slot.is_connected())
610   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::write_op)
615 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_connect"))
618 Вызывает start_op(impl, io_uring_service::write_op, p.p, is_continuation, false)
619 Записывает в p.v значение p.p = 0
```

<a id="sym-1614665"></a>

## boost::asio::detail::io_uring_socket_service_base::io_uring_socket_service_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 66 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::io_uring_socket_service_base::io_uring_socket_service_base(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1614666"></a>

## boost::asio::detail::io_uring_socket_service_base::base_shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 69 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_socket_service_base::base_shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1614667"></a>

## boost::asio::detail::io_uring_socket_service_base::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 72 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_socket_service_base::construct(base_implementation_type & impl)
```

Комментарий исходника

```
Construct a new socket implementation.
```

<a id="sym-1614668"></a>

## boost::asio::detail::io_uring_socket_service_base::base_move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 75 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_socket_service_base::base_move_construct(base_implementation_type & impl,base_implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new socket implementation.
```

<a id="sym-1614669"></a>

## boost::asio::detail::io_uring_socket_service_base::base_move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 79 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_socket_service_base::base_move_assign(base_implementation_type & impl,io_uring_socket_service_base & other_service,base_implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another socket implementation.
```

<a id="sym-1614670"></a>

## boost::asio::detail::io_uring_socket_service_base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 84 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_socket_service_base::destroy(base_implementation_type & impl)
```

Комментарий исходника

```
Destroy a socket implementation.
```

<a id="sym-1614671"></a>

## boost::asio::detail::io_uring_socket_service_base::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 87 · function

```
bool boost::asio::detail::io_uring_socket_service_base::is_open(const base_implementation_type & impl) const
```

Результат определяет оператор != для левого операнда impl.socket_ и правого операнда invalid_socket.

AST · строки 87–90

```
89 Возвращает impl.socket_ != invalid_socket
```

<a id="sym-1614672"></a>

## boost::asio::detail::io_uring_socket_service_base::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 93 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::io_uring_socket_service_base::close(base_implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Destroy a socket implementation.
```

<a id="sym-1614673"></a>

## boost::asio::detail::io_uring_socket_service_base::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 97 · prototype

```
BOOST_ASIO_DECL socket_type boost::asio::detail::io_uring_socket_service_base::release(base_implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Release ownership of the socket.
```

<a id="sym-1614674"></a>

## boost::asio::detail::io_uring_socket_service_base::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 101 · function

```
native_handle_type boost::asio::detail::io_uring_socket_service_base::native_handle(base_implementation_type & impl)
```

AST · строки 101–104

```
103 Возвращает impl.socket_
```

<a id="sym-1614675"></a>

## boost::asio::detail::io_uring_socket_service_base::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 107 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::io_uring_socket_service_base::cancel(base_implementation_type & impl,boost::system::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the socket.
```

<a id="sym-1614676"></a>

## boost::asio::detail::io_uring_socket_service_base::at_mark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 111 · function

```
bool boost::asio::detail::io_uring_socket_service_base::at_mark(const base_implementation_type & impl,boost::system::error_code & ec) const
```

Возвращает результат socket_ops::sockatmark с аргументами impl.socket_, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–115

```
114 Возвращает socket_ops::sockatmark(impl.socket_, ec)
```

<a id="sym-1614677"></a>

## boost::asio::detail::io_uring_socket_service_base::available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 118 · function

```
std::size_t boost::asio::detail::io_uring_socket_service_base::available(const base_implementation_type & impl,boost::system::error_code & ec) const
```

Возвращает результат socket_ops::available с аргументами impl.socket_, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–122

```
121 Возвращает socket_ops::available(impl.socket_, ec)
```

<a id="sym-1614678"></a>

## boost::asio::detail::io_uring_socket_service_base::listen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 125 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service_base::listen(base_implementation_type & impl,int backlog,boost::system::error_code & ec)
```

AST · строки 125–130

```
128 Вызывает socket_ops::listen(impl.socket_, backlog, ec)
129 Возвращает ec
```

<a id="sym-1614679"></a>

## boost::asio::detail::io_uring_socket_service_base::io_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 134 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service_base::io_control(base_implementation_type & impl,IO_Control_Command & command,boost::system::error_code & ec)
```

AST · строки 134–140

```
137 Вызывает socket_ops::ioctl(impl.socket_, impl.state_, command.name(), static_cast<ioctl_arg_type*>(command.data()), ec)
139 Возвращает ec
```

<a id="sym-1614680"></a>

## boost::asio::detail::io_uring_socket_service_base::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 143 · function

```
bool boost::asio::detail::io_uring_socket_service_base::non_blocking(const base_implementation_type & impl) const
```

AST · строки 143–146

```
145 Возвращает (impl.state_ & socket_ops::user_set_non_blocking) != 0
```

<a id="sym-1614681"></a>

## boost::asio::detail::io_uring_socket_service_base::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 149 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service_base::non_blocking(base_implementation_type & impl,bool mode,boost::system::error_code & ec)
```

AST · строки 149–154

```
152 Вызывает socket_ops::set_user_non_blocking(impl.socket_, impl.state_, mode, ec)
153 Возвращает ec
```

<a id="sym-1614682"></a>

## boost::asio::detail::io_uring_socket_service_base::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 157 · function

```
bool boost::asio::detail::io_uring_socket_service_base::native_non_blocking(const base_implementation_type & impl) const
```

AST · строки 157–160

```
159 Возвращает (impl.state_ & socket_ops::internal_non_blocking) != 0
```

<a id="sym-1614683"></a>

## boost::asio::detail::io_uring_socket_service_base::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 163 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service_base::native_non_blocking(base_implementation_type & impl,bool mode,boost::system::error_code & ec)
```

AST · строки 163–168

```
166 Вызывает socket_ops::set_internal_non_blocking(impl.socket_, impl.state_, mode, ec)
167 Возвращает ec
```

<a id="sym-1614684"></a>

## boost::asio::detail::io_uring_socket_service_base::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 172 · function

```
boost::system::error_code boost::asio::detail::io_uring_socket_service_base::wait(base_implementation_type & impl,socket_base::wait_type w,boost::system::error_code & ec)
```

AST · строки 172–192

```
175 Выбор ветви — switch (w)
177   Ветка socket_base::wait_read
178     Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
179     Выходит из ближайшего цикла или switch — break;
180   Ветка socket_base::wait_write
181     Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
182     Выходит из ближайшего цикла или switch — break;
183   Ветка socket_base::wait_error
184     Вызывает socket_ops::poll_error(impl.socket_, impl.state_, -1, ec)
185     Выходит из ближайшего цикла или switch — break;
186   Ветка default
187     Записывает в ec значение boost::asio::error::invalid_argument
188     Выходит из ближайшего цикла или switch — break;
191 Возвращает ec
```

<a id="sym-1614685"></a>

## boost::asio::detail::io_uring_socket_service_base::async_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 197 · function

```
void boost::asio::detail::io_uring_socket_service_base::async_wait(base_implementation_type & impl,socket_base::wait_type w,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 197–248

```
200 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
203 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
206 Объявляет — int op_type;
207 Объявляет — int poll_flags;
208 Выбор ветви — switch (w)
210   Ветка socket_base::wait_read
211     Записывает в op_type значение io_uring_service::read_op
212     Записывает в poll_flags значение POLLIN
213     Выходит из ближайшего цикла или switch — break;
214   Ветка socket_base::wait_write
215     Записывает в op_type значение io_uring_service::write_op
216     Записывает в poll_flags значение POLLOUT
217     Выходит из ближайшего цикла или switch — break;
218   Ветка socket_base::wait_error
219     Записывает в op_type значение io_uring_service::except_op
220     Записывает в poll_flags значение POLLPRI | POLLERR | POLLHUP
221     Выходит из ближайшего цикла или switch — break;
222   Ветка default
223     Записывает в op_type значение -1
224     Записывает в poll_flags значение -1
225     Завершает вызов без значения
229 Операция — typedef io_uring_wait_op<Handler, IoExecutor> op;
230 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
232 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, poll_flags, handler, io_ex)
235 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_wait"))
239 Если (slot.is_connected())
241   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>( &io_uring_service_, &impl.io_object_data_, op_type)
246 Вызывает start_op(impl, op_type, p.p, is_continuation, op_type == -1)
247 Записывает в p.v значение p.p = 0
```

<a id="sym-1614686"></a>

## boost::asio::detail::io_uring_socket_service_base::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 252 · function

```
size_t boost::asio::detail::io_uring_socket_service_base::send(base_implementation_type & impl,const ConstBufferSequence & buffers,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST · строки 252–271

```
256 Операция — typedef buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence> bufs_type;
259 Если (bufs_type::is_single_buffer)
261   Возвращает socket_ops::sync_send1(impl.socket_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), flags, ec)
265 Иначе
267   Объявляет — bufs_type bufs(buffers);
268   Возвращает socket_ops::sync_send(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, bufs.all_empty(), ec)
```

<a id="sym-1614687"></a>

## boost::asio::detail::io_uring_socket_service_base::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 274 · function

```
size_t boost::asio::detail::io_uring_socket_service_base::send(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 274–281

```
278 Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
280 Возвращает 0
```

<a id="sym-1614688"></a>

## boost::asio::detail::io_uring_socket_service_base::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 286 · function

```
void boost::asio::detail::io_uring_socket_service_base::async_send(base_implementation_type & impl,const ConstBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 286–320

```
290 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
293 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
297 Операция — typedef io_uring_socket_send_op< ConstBufferSequence, Handler, IoExecutor> op;
299 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
301 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, buffers, flags, handler, io_ex)
305 Если (slot.is_connected())
307   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::write_op)
312 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_send"))
315 Вызывает start_op(impl, io_uring_service::write_op, p.p, is_continuation, ((impl.state_ & socket_ops::stream_oriented) && buffer_sequence_adapter<boost::asio::const_buffer, ConstBufferSequence>::all_empty(buffers)))
319 Записывает в p.v значение p.p = 0
```

<a id="sym-1614689"></a>

## boost::asio::detail::io_uring_socket_service_base::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 324 · function

```
void boost::asio::detail::io_uring_socket_service_base::async_send(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 324–352

```
327 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
330 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
334 Операция — typedef io_uring_null_buffers_op<Handler, IoExecutor> op;
335 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
337 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, POLLOUT, handler, io_ex)
340 Если (slot.is_connected())
342   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::write_op)
347 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_send(null_buffers)"))
350 Вызывает start_op(impl, io_uring_service::write_op, p.p, is_continuation, false)
351 Записывает в p.v значение p.p = 0
```

<a id="sym-1614690"></a>

## boost::asio::detail::io_uring_socket_service_base::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 356 · function

```
size_t boost::asio::detail::io_uring_socket_service_base::receive(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags flags,boost::system::error_code & ec)
```

AST · строки 356–375

```
360 Операция — typedef buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs_type;
363 Если (bufs_type::is_single_buffer)
365   Возвращает socket_ops::sync_recv1(impl.socket_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), flags, ec)
369 Иначе
371   Объявляет — bufs_type bufs(buffers);
372   Возвращает socket_ops::sync_recv(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, bufs.all_empty(), ec)
```

<a id="sym-1614691"></a>

## boost::asio::detail::io_uring_socket_service_base::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 378 · function

```
size_t boost::asio::detail::io_uring_socket_service_base::receive(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 378–385

```
382 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
384 Возвращает 0
```

<a id="sym-1614692"></a>

## boost::asio::detail::io_uring_socket_service_base::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 391 · function

```
void boost::asio::detail::io_uring_socket_service_base::async_receive(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 391–428

```
395 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
398 Объявляет — int op_type = (flags & socket_base::message_out_of_band) ? io_uring_service::except_op : io_uring_service::read_op;
401 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
405 Операция — typedef io_uring_socket_recv_op< MutableBufferSequence, Handler, IoExecutor> op;
407 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
409 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, buffers, flags, handler, io_ex)
413 Если (slot.is_connected())
415   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>( &io_uring_service_, &impl.io_object_data_, op_type)
420 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive"))
423 Вызывает start_op(impl, op_type, p.p, is_continuation, ((impl.state_ & socket_ops::stream_oriented) && buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence>::all_empty(buffers)))
427 Записывает в p.v значение p.p = 0
```

<a id="sym-1614693"></a>

## boost::asio::detail::io_uring_socket_service_base::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 432 · function

```
void boost::asio::detail::io_uring_socket_service_base::async_receive(base_implementation_type & impl,const null_buffers &,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 432–474

```
436 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
439 Объявляет — int op_type;
440 Объявляет — int poll_flags;
441 Если ((flags & socket_base::message_out_of_band) != 0)
443   Записывает в op_type значение io_uring_service::except_op
444   Записывает в poll_flags значение POLLPRI
446 Иначе
448   Записывает в op_type значение io_uring_service::read_op
449   Записывает в poll_flags значение POLLIN
452 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
456 Операция — typedef io_uring_null_buffers_op<Handler, IoExecutor> op;
457 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
459 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, poll_flags, handler, io_ex)
462 Если (slot.is_connected())
464   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>( &io_uring_service_, &impl.io_object_data_, op_type)
469 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive(null_buffers)"))
472 Вызывает start_op(impl, op_type, p.p, is_continuation, false)
473 Записывает в p.v значение p.p = 0
```

<a id="sym-1614694"></a>

## boost::asio::detail::io_uring_socket_service_base::receive_with_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 479 · function

```
size_t boost::asio::detail::io_uring_socket_service_base::receive_with_flags(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,boost::system::error_code & ec)
```

AST · строки 479–489

```
484 Объявляет — buffer_sequence_adapter<boost::asio::mutable_buffer, MutableBufferSequence> bufs(buffers);
487 Возвращает socket_ops::sync_recvmsg(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), in_flags, out_flags, ec)
```

<a id="sym-1614695"></a>

## boost::asio::detail::io_uring_socket_service_base::receive_with_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 492 · function

```
size_t boost::asio::detail::io_uring_socket_service_base::receive_with_flags(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,socket_base::message_flags & out_flags,boost::system::error_code & ec)
```

AST · строки 492–504

```
497 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
501 Записывает в out_flags значение 0
503 Возвращает 0
```

<a id="sym-1614696"></a>

## boost::asio::detail::io_uring_socket_service_base::async_receive_with_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 510 · function

```
void boost::asio::detail::io_uring_socket_service_base::async_receive_with_flags(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 510–545

```
515 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
518 Объявляет — int op_type = (in_flags & socket_base::message_out_of_band) ? io_uring_service::except_op : io_uring_service::read_op;
521 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
525 Операция — typedef io_uring_socket_recvmsg_op< MutableBufferSequence, Handler, IoExecutor> op;
527 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
529 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, buffers, in_flags, out_flags, handler, io_ex)
533 Если (slot.is_connected())
535   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>( &io_uring_service_, &impl.io_object_data_, op_type)
540 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive_with_flags"))
543 Вызывает start_op(impl, op_type, p.p, is_continuation, false)
544 Записывает в p.v значение p.p = 0
```

<a id="sym-1614697"></a>

## boost::asio::detail::io_uring_socket_service_base::async_receive_with_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 549 · function

```
void boost::asio::detail::io_uring_socket_service_base::async_receive_with_flags(base_implementation_type & impl,const null_buffers &,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 549–596

```
554 Объявляет — bool is_continuation = boost_asio_handler_cont_helpers::is_continuation(handler);
557 Объявляет — int op_type;
558 Объявляет — int poll_flags;
559 Если ((in_flags & socket_base::message_out_of_band) != 0)
561   Записывает в op_type значение io_uring_service::except_op
562   Записывает в poll_flags значение POLLPRI
564 Иначе
566   Записывает в op_type значение io_uring_service::read_op
567   Записывает в poll_flags значение POLLIN
570 Объявляет — associated_cancellation_slot_t<Handler> slot = boost::asio::get_associated_cancellation_slot(handler);
574 Операция — typedef io_uring_null_buffers_op<Handler, IoExecutor> op;
575 Объявляет — typename op::ptr p = { boost::asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
577 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, poll_flags, handler, io_ex)
580 Если (slot.is_connected())
582   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>( &io_uring_service_, &impl.io_object_data_, op_type)
587 Вызывает BOOST_ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive_with_flags(null_buffers)"))
592 Записывает в out_flags значение 0
594 Вызывает start_op(impl, op_type, p.p, is_continuation, false)
595 Записывает в p.v значение p.p = 0
```

<a id="sym-1614698"></a>

## boost::asio::detail::io_uring_socket_service_base::do_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 600 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::io_uring_socket_service_base::do_open(base_implementation_type & impl,int af,int type,int protocol,boost::system::error_code & ec)
```

Комментарий исходника

```
Open a new socket implementation.
```

<a id="sym-1614699"></a>

## boost::asio::detail::io_uring_socket_service_base::do_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 605 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::io_uring_socket_service_base::do_assign(base_implementation_type & impl,int type,const native_handle_type & native_socket,boost::system::error_code & ec)
```

Комментарий исходника

```
Assign a native socket to a socket implementation.
```

<a id="sym-1614700"></a>

## boost::asio::detail::io_uring_socket_service_base::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 610 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_socket_service_base::start_op(base_implementation_type & impl,int op_type,io_uring_operation * op,bool is_continuation,bool noop)
```

Комментарий исходника

```
Start the asynchronous read or write operation.
```

<a id="sym-1614701"></a>

## boost::asio::detail::io_uring_socket_service_base::start_accept_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 614 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::io_uring_socket_service_base::start_accept_op(base_implementation_type & impl,io_uring_operation * op,bool is_continuation,bool peer_is_open)
```

Комментарий исходника

```
Start the asynchronous accept operation.
```

<a id="sym-1614702"></a>

## boost::asio::detail::io_uring_socket_service_base::io_uring_op_cancellation::io_uring_op_cancellation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 621 · function

```
boost::asio::detail::io_uring_socket_service_base::io_uring_op_cancellation::io_uring_op_cancellation(io_uring_service * s,io_uring_service::per_io_object_data * p,int o)
```

AST · строки 621–627

```
623 Инициализирует — : io_uring_service_(s), io_object_data_(p), op_type_(o)
626 Пустое тело функции.
```

<a id="sym-1614703"></a>

## boost::asio::detail::io_uring_socket_service_base::io_uring_op_cancellation::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_socket_service_base.hpp, строка 629 · function

```
void boost::asio::detail::io_uring_socket_service_base::io_uring_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 629–638

```
631 Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
636   Вызывает io_uring_service_->cancel_ops_by_key(*io_object_data_, op_type_, this)
```

<a id="sym-1614704"></a>

## boost::asio::detail::io_uring_wait_op::BOOST_ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_wait_op.hpp, строка 36 · prototype

```
boost::asio::detail::io_uring_wait_op::BOOST_ASIO_DEFINE_HANDLER_PTR(io_uring_wait_op)
```

[Одноимённые определения макроса](macros.md#macro-47)

<a id="sym-1614705"></a>

## boost::asio::detail::io_uring_wait_op::io_uring_wait_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_wait_op.hpp, строка 38 · function

```
boost::asio::detail::io_uring_wait_op::io_uring_wait_op(const boost::system::error_code & success_ec,int descriptor,int poll_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 38–47

```
40 Инициализирует — : io_uring_operation(success_ec, &io_uring_wait_op::do_prepare, &io_uring_wait_op::do_perform, &io_uring_wait_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex), descriptor_(descriptor), poll_flags_(poll_flags)
46 Пустое тело функции.
```

<a id="sym-1614706"></a>

## boost::asio::detail::io_uring_wait_op::do_prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_wait_op.hpp, строка 49 · function

```
void boost::asio::detail::io_uring_wait_op::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 49–55

```
51 Вызывает BOOST_ASIO_ASSUME(base != 0)
52 Объявляет — io_uring_wait_op* o(static_cast<io_uring_wait_op*>(base));
54 Вызывает ::io_uring_prep_poll_add(sqe, o->descriptor_, o->poll_flags_)
```

<a id="sym-1614707"></a>

## boost::asio::detail::io_uring_wait_op::do_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_wait_op.hpp, строка 57 · function

```
bool boost::asio::detail::io_uring_wait_op::do_perform(io_uring_operation *,bool after_completion)
```

AST · строки 57–60

```
59 Возвращает after_completion
```

<a id="sym-1614708"></a>

## boost::asio::detail::io_uring_wait_op::do_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/io_uring_wait_op.hpp, строка 62 · function

```
void boost::asio::detail::io_uring_wait_op::do_complete(void * owner,operation * base,const boost::system::error_code &,std::size_t)
```

AST · строки 62–99

```
67 Вызывает BOOST_ASIO_ASSUME(base != 0)
68 Объявляет — io_uring_wait_op* o(static_cast<io_uring_wait_op*>(base));
69 Объявляет — ptr p = { boost::asio::detail::addressof(o->handler_), o, o };
71 Вызывает BOOST_ASIO_HANDLER_COMPLETION((*o))
74 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
78 Вызывает BOOST_ASIO_ERROR_LOCATION(o->ec_)
86 Объявляет — detail::binder1<Handler, boost::system::error_code> handler(o->handler_, o->ec_);
88 Записывает в p.h значение boost::asio::detail::addressof(handler.handler_)
89 Вызывает p.reset()
92 Если (owner)
94   Объявляет — fenced_block b(fenced_block::half);
95   Вызывает BOOST_ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
96   Вызывает w.complete(handler, handler.handler_)
97   Операция — BOOST_ASIO_HANDLER_INVOCATION_END
```

<a id="sym-1614709"></a>

## boost::asio::detail::buffer_sequence_memfns_base::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 35 · prototype

```
void boost::asio::detail::buffer_sequence_memfns_base::begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614710"></a>

## boost::asio::detail::buffer_sequence_memfns_base::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 36 · prototype

```
void boost::asio::detail::buffer_sequence_memfns_base::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614711"></a>

## boost::asio::detail::buffer_sequence_memfns_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 37 · prototype

```
void boost::asio::detail::buffer_sequence_memfns_base::size()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614712"></a>

## boost::asio::detail::buffer_sequence_memfns_base::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 38 · prototype

```
void boost::asio::detail::buffer_sequence_memfns_base::max_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614713"></a>

## boost::asio::detail::buffer_sequence_memfns_base::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 39 · prototype

```
void boost::asio::detail::buffer_sequence_memfns_base::capacity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614714"></a>

## boost::asio::detail::buffer_sequence_memfns_base::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 40 · prototype

```
void boost::asio::detail::buffer_sequence_memfns_base::data()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614715"></a>

## boost::asio::detail::buffer_sequence_memfns_base::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 41 · prototype

```
void boost::asio::detail::buffer_sequence_memfns_base::prepare()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614716"></a>

## boost::asio::detail::buffer_sequence_memfns_base::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 42 · prototype

```
void boost::asio::detail::buffer_sequence_memfns_base::commit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614717"></a>

## boost::asio::detail::buffer_sequence_memfns_base::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 43 · prototype

```
void boost::asio::detail::buffer_sequence_memfns_base::consume()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614718"></a>

## boost::asio::detail::buffer_sequence_memfns_base::grow

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 44 · prototype

```
void boost::asio::detail::buffer_sequence_memfns_base::grow()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614719"></a>

## boost::asio::detail::buffer_sequence_memfns_base::shrink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 45 · prototype

```
void boost::asio::detail::buffer_sequence_memfns_base::shrink()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614720"></a>

## boost::asio::detail::buffer_sequence_begin_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 60 · prototype

```
char boost::asio::detail::buffer_sequence_begin_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614721"></a>

## boost::asio::detail::buffer_sequence_begin_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 63 · prototype

```
char (&)[2] boost::asio::detail::buffer_sequence_begin_helper(T * t,enable_if_t<!is_same<decltype(boost::asio::buffer_sequence_begin (* t)) ,void>::value> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614722"></a>

## boost::asio::detail::buffer_sequence_end_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 69 · prototype

```
char boost::asio::detail::buffer_sequence_end_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614723"></a>

## boost::asio::detail::buffer_sequence_end_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 72 · prototype

```
char (&)[2] boost::asio::detail::buffer_sequence_end_helper(T * t,enable_if_t<!is_same<decltype(boost::asio::buffer_sequence_end (* t)) ,void>::value> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614724"></a>

## boost::asio::detail::size_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 78 · prototype

```
char (&)[2] boost::asio::detail::size_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614725"></a>

## boost::asio::detail::size_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 81 · prototype

```
char boost::asio::detail::size_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::size> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614726"></a>

## boost::asio::detail::max_size_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 87 · prototype

```
char (&)[2] boost::asio::detail::max_size_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614727"></a>

## boost::asio::detail::max_size_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 90 · prototype

```
char boost::asio::detail::max_size_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::max_size> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614728"></a>

## boost::asio::detail::capacity_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 96 · prototype

```
char (&)[2] boost::asio::detail::capacity_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614729"></a>

## boost::asio::detail::capacity_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 99 · prototype

```
char boost::asio::detail::capacity_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::capacity> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614730"></a>

## boost::asio::detail::data_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 105 · prototype

```
char (&)[2] boost::asio::detail::data_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614731"></a>

## boost::asio::detail::data_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 108 · prototype

```
char boost::asio::detail::data_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::data> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614732"></a>

## boost::asio::detail::prepare_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 114 · prototype

```
char (&)[2] boost::asio::detail::prepare_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614733"></a>

## boost::asio::detail::prepare_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 117 · prototype

```
char boost::asio::detail::prepare_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::prepare> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614734"></a>

## boost::asio::detail::commit_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 123 · prototype

```
char (&)[2] boost::asio::detail::commit_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614735"></a>

## boost::asio::detail::commit_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 126 · prototype

```
char boost::asio::detail::commit_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::commit> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614736"></a>

## boost::asio::detail::consume_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 132 · prototype

```
char (&)[2] boost::asio::detail::consume_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614737"></a>

## boost::asio::detail::consume_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 135 · prototype

```
char boost::asio::detail::consume_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::consume> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614738"></a>

## boost::asio::detail::grow_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 141 · prototype

```
char (&)[2] boost::asio::detail::grow_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614739"></a>

## boost::asio::detail::grow_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 144 · prototype

```
char boost::asio::detail::grow_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::grow> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614740"></a>

## boost::asio::detail::shrink_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 150 · prototype

```
char (&)[2] boost::asio::detail::shrink_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614741"></a>

## boost::asio::detail::shrink_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 153 · prototype

```
char boost::asio::detail::shrink_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::shrink> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614742"></a>

## boost::asio::detail::buffer_sequence_element_type_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 159 · prototype

```
char (&)[2] boost::asio::detail::buffer_sequence_element_type_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614743"></a>

## boost::asio::detail::buffer_sequence_element_type_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 162 · prototype

```
char boost::asio::detail::buffer_sequence_element_type_helper(T * t,enable_if_t<is_convertible<decltype(* boost::asio::buffer_sequence_begin (* t)) ,Buffer>::value> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614744"></a>

## boost::asio::detail::const_buffers_type_typedef_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 168 · prototype

```
char (&)[2] boost::asio::detail::const_buffers_type_typedef_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614745"></a>

## boost::asio::detail::const_buffers_type_typedef_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 171 · prototype

```
char boost::asio::detail::const_buffers_type_typedef_helper(typename T::const_buffers_type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614746"></a>

## boost::asio::detail::mutable_buffers_type_typedef_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 175 · prototype

```
char (&)[2] boost::asio::detail::mutable_buffers_type_typedef_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614747"></a>

## boost::asio::detail::mutable_buffers_type_typedef_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_buffer_sequence.hpp, строка 178 · prototype

```
char boost::asio::detail::mutable_buffers_type_typedef_helper(typename T::mutable_buffers_type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614748"></a>

## boost::asio::detail::executor_memfns_base::context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 29 · prototype

```
void boost::asio::detail::executor_memfns_base::context()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614749"></a>

## boost::asio::detail::executor_memfns_base::on_work_started

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 30 · prototype

```
void boost::asio::detail::executor_memfns_base::on_work_started()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614750"></a>

## boost::asio::detail::executor_memfns_base::on_work_finished

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 31 · prototype

```
void boost::asio::detail::executor_memfns_base::on_work_finished()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614751"></a>

## boost::asio::detail::executor_memfns_base::dispatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 32 · prototype

```
void boost::asio::detail::executor_memfns_base::dispatch()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614752"></a>

## boost::asio::detail::executor_memfns_base::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 33 · prototype

```
void boost::asio::detail::executor_memfns_base::post()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614753"></a>

## boost::asio::detail::executor_memfns_base::defer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 34 · prototype

```
void boost::asio::detail::executor_memfns_base::defer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1614754"></a>

## boost::asio::detail::context_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 49 · prototype

```
char (&)[2] boost::asio::detail::context_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614755"></a>

## boost::asio::detail::context_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 52 · prototype

```
char boost::asio::detail::context_memfn_helper(executor_memfns_check<void (executor_memfns_base::*)(),& executor_memfns_derived<T>::context> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614756"></a>

## boost::asio::detail::on_work_started_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 58 · prototype

```
char (&)[2] boost::asio::detail::on_work_started_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614757"></a>

## boost::asio::detail::on_work_started_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 61 · prototype

```
char boost::asio::detail::on_work_started_memfn_helper(executor_memfns_check<void (executor_memfns_base::*)(),& executor_memfns_derived<T>::on_work_started> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614758"></a>

## boost::asio::detail::on_work_finished_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 67 · prototype

```
char (&)[2] boost::asio::detail::on_work_finished_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614759"></a>

## boost::asio::detail::on_work_finished_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 70 · prototype

```
char boost::asio::detail::on_work_finished_memfn_helper(executor_memfns_check<void (executor_memfns_base::*)(),& executor_memfns_derived<T>::on_work_finished> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614760"></a>

## boost::asio::detail::dispatch_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 76 · prototype

```
char (&)[2] boost::asio::detail::dispatch_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614761"></a>

## boost::asio::detail::dispatch_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 79 · prototype

```
char boost::asio::detail::dispatch_memfn_helper(executor_memfns_check<void (executor_memfns_base::*)(),& executor_memfns_derived<T>::dispatch> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614762"></a>

## boost::asio::detail::post_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 85 · prototype

```
char (&)[2] boost::asio::detail::post_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614763"></a>

## boost::asio::detail::post_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 88 · prototype

```
char boost::asio::detail::post_memfn_helper(executor_memfns_check<void (executor_memfns_base::*)(),& executor_memfns_derived<T>::post> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614764"></a>

## boost::asio::detail::defer_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 94 · prototype

```
char (&)[2] boost::asio::detail::defer_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614765"></a>

## boost::asio::detail::defer_memfn_helper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/is_executor.hpp, строка 97 · prototype

```
char boost::asio::detail::defer_memfn_helper(executor_memfns_check<void (executor_memfns_base::*)(),& executor_memfns_derived<T>::defer> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614766"></a>

## boost::asio::detail::keyword_tss_ptr::keyword_tss_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/keyword_tss_ptr.hpp, строка 36 · function

```
boost::asio::detail::keyword_tss_ptr::keyword_tss_ptr()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1614767"></a>

## boost::asio::detail::keyword_tss_ptr::~keyword_tss_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/keyword_tss_ptr.hpp, строка 41 · function

```
boost::asio::detail::keyword_tss_ptr::~keyword_tss_ptr()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1614768"></a>

## boost::asio::detail::keyword_tss_ptr::operator T*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/keyword_tss_ptr.hpp, строка 46 · function

```
boost::asio::detail::keyword_tss_ptr::operator T*() const
```

Границы Ctags · строки 46–49

```
48 Возвращает value_
```

<a id="sym-1614769"></a>

## boost::asio::detail::keyword_tss_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/keyword_tss_ptr.hpp, строка 52 · function

```
void boost::asio::detail::keyword_tss_ptr::operator =(T * value)
```

Выполняет присваивание value_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в value_ значение value
```

<a id="sym-1614770"></a>

## boost::asio::detail::kqueue_reactor::descriptor_state::descriptor_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 69 · function

```
boost::asio::detail::kqueue_reactor::descriptor_state::descriptor_state(bool locking,int spin_count)
```

AST · строки 69–70

```
70 Инициализирует — : mutex_(locking, spin_count)
70 Пустое тело функции.
```

<a id="sym-1614771"></a>

## boost::asio::detail::kqueue_reactor::kqueue_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 89 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::kqueue_reactor::kqueue_reactor(boost::asio::execution_context & ctx)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1614772"></a>

## boost::asio::detail::kqueue_reactor::~kqueue_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 92 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::kqueue_reactor::~kqueue_reactor()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1614773"></a>

## boost::asio::detail::kqueue_reactor::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 95 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::kqueue_reactor::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1614774"></a>

## boost::asio::detail::kqueue_reactor::notify_fork

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 98 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::kqueue_reactor::notify_fork(boost::asio::execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Recreate internal descriptors following a fork.
```

<a id="sym-1614775"></a>

## boost::asio::detail::kqueue_reactor::init_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 102 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::kqueue_reactor::init_task()
```

Комментарий исходника

```
Initialise the task.
```

<a id="sym-1614776"></a>

## boost::asio::detail::kqueue_reactor::register_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 106 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::kqueue_reactor::register_descriptor(socket_type descriptor,per_descriptor_data & descriptor_data)
```

Комментарий исходника

```
Register a socket with the reactor. Returns 0 on success, system error
code on failure.
```

<a id="sym-1614777"></a>

## boost::asio::detail::kqueue_reactor::register_internal_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 111 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::kqueue_reactor::register_internal_descriptor(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op)
```

Комментарий исходника

```
Register a descriptor with an associated single operation. Returns 0 on
success, system error code on failure.
```

<a id="sym-1614778"></a>

## boost::asio::detail::kqueue_reactor::move_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 116 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::kqueue_reactor::move_descriptor(socket_type descriptor,per_descriptor_data & target_descriptor_data,per_descriptor_data & source_descriptor_data)
```

Комментарий исходника

```
Move descriptor registration from one descriptor_data object to another.
```

<a id="sym-1614779"></a>

## boost::asio::detail::kqueue_reactor::post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 121 · prototype

```
void boost::asio::detail::kqueue_reactor::post_immediate_completion(operation * op,bool is_continuation) const
```

[Разбор связанной реализации](symbols-1614.md#sym-1613867)

Комментарий исходника

```
Post a reactor operation for immediate completion.
```

<a id="sym-1614780"></a>

## boost::asio::detail::kqueue_reactor::call_post_immediate_completion

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 124 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::kqueue_reactor::call_post_immediate_completion(operation * op,bool is_continuation,const void * self)
```

Комментарий исходника

```
Post a reactor operation for immediate completion.
```

<a id="sym-1614781"></a>

## boost::asio::detail::kqueue_reactor::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 129 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::kqueue_reactor::start_op(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op,bool is_continuation,bool allow_speculative,void (* on_immediate)(operation *,bool,const void *),const void * immediate_arg)
```

Комментарий исходника

```
Start a new operation. The reactor operation will be performed when the
given descriptor is flagged as ready, or an error has occurred.
```

<a id="sym-1614782"></a>

## boost::asio::detail::kqueue_reactor::start_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 137 · function

```
void boost::asio::detail::kqueue_reactor::start_op(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op,bool is_continuation,bool allow_speculative)
```

Передаёт управление start_op с аргументами op_type, descriptor, descriptor_data, op, is_continuation, allow_speculative, &kqueue_reactor::call_post_immediate_completion, this. Сам вызов записан как отдельная инструкция.

AST · строки 137–144

```
141 Вызывает start_op(op_type, descriptor, descriptor_data, op, is_continuation, allow_speculative, &kqueue_reactor::call_post_immediate_completion, this)
```

<a id="sym-1614783"></a>

## boost::asio::detail::kqueue_reactor::cancel_ops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 149 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::kqueue_reactor::cancel_ops(socket_type descriptor,per_descriptor_data & descriptor_data)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor. The
handlers associated with the descriptor will be invoked with the
operation_aborted error.
```

<a id="sym-1614784"></a>

## boost::asio::detail::kqueue_reactor::cancel_ops_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 155 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::kqueue_reactor::cancel_ops_by_key(socket_type descriptor,per_descriptor_data & descriptor_data,int op_type,void * cancellation_key)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor and key. The
handlers associated with the descriptor will be invoked with the
operation_aborted error.
```

<a id="sym-1614785"></a>

## boost::asio::detail::kqueue_reactor::deregister_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 162 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::kqueue_reactor::deregister_descriptor(socket_type descriptor,per_descriptor_data & descriptor_data,bool closing)
```

Комментарий исходника

```
Cancel any operations that are running against the descriptor and remove
its registration from the reactor. The reactor resources associated with
the descriptor must be released by calling cleanup_descriptor_data.
```

<a id="sym-1614786"></a>

## boost::asio::detail::kqueue_reactor::deregister_internal_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 168 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::kqueue_reactor::deregister_internal_descriptor(socket_type descriptor,per_descriptor_data & descriptor_data)
```

Комментарий исходника

```
Remove the descriptor's registration from the reactor. The reactor
resources associated with the descriptor must be released by calling
cleanup_descriptor_data.
```

<a id="sym-1614787"></a>

## boost::asio::detail::kqueue_reactor::cleanup_descriptor_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 173 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::kqueue_reactor::cleanup_descriptor_data(per_descriptor_data & descriptor_data)
```

Комментарий исходника

```
Perform any post-deregistration cleanup tasks associated with the
descriptor data.
```

<a id="sym-1614788"></a>

## boost::asio::detail::kqueue_reactor::add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 178 · prototype

```
void boost::asio::detail::kqueue_reactor::add_timer_queue(timer_queue<Time_Traits> & queue)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613868)

Комментарий исходника

```
Add a new timer queue to the reactor.
```

<a id="sym-1614789"></a>

## boost::asio::detail::kqueue_reactor::remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 182 · prototype

```
void boost::asio::detail::kqueue_reactor::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613869)

Комментарий исходника

```
Remove a timer queue from the reactor.
```

<a id="sym-1614790"></a>

## boost::asio::detail::kqueue_reactor::schedule_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 187 · prototype

```
void boost::asio::detail::kqueue_reactor::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613870)

Комментарий исходника

```
Schedule a new operation in the given timer queue to expire at the
specified absolute time.
```

<a id="sym-1614791"></a>

## boost::asio::detail::kqueue_reactor::cancel_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 194 · prototype

```
std::size_t boost::asio::detail::kqueue_reactor::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-1614.md#sym-1613871)

Комментарий исходника

```
Cancel the timer operations associated with the given token. Returns the
number of operations that have been posted or dispatched.
```

<a id="sym-1614792"></a>

## boost::asio::detail::kqueue_reactor::cancel_timer_by_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 200 · prototype

```
void boost::asio::detail::kqueue_reactor::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613872)

Комментарий исходника

```
Cancel the timer operations associated with the given key.
```

<a id="sym-1614793"></a>

## boost::asio::detail::kqueue_reactor::move_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 206 · prototype

```
void boost::asio::detail::kqueue_reactor::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

[Разбор связанной реализации](symbols-1614.md#sym-1613873)

Комментарий исходника

```
Move the timer operations associated with the given timer.
```

<a id="sym-1614794"></a>

## boost::asio::detail::kqueue_reactor::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 211 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::kqueue_reactor::run(long usec,op_queue<operation> & ops)
```

Комментарий исходника

```
Run the kqueue loop.
```

<a id="sym-1614795"></a>

## boost::asio::detail::kqueue_reactor::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 214 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::kqueue_reactor::interrupt()
```

Комментарий исходника

```
Interrupt the kqueue loop.
```

<a id="sym-1614796"></a>

## boost::asio::detail::kqueue_reactor::do_kqueue_create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 219 · prototype

```
BOOST_ASIO_DECL int boost::asio::detail::kqueue_reactor::do_kqueue_create()
```

Комментарий исходника

```
Create the kqueue file descriptor. Throws an exception if the descriptor
cannot be created.
```

<a id="sym-1614797"></a>

## boost::asio::detail::kqueue_reactor::allocate_descriptor_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 222 · prototype

```
BOOST_ASIO_DECL descriptor_state * boost::asio::detail::kqueue_reactor::allocate_descriptor_state()
```

Комментарий исходника

```
Allocate a new descriptor state object.
```

<a id="sym-1614798"></a>

## boost::asio::detail::kqueue_reactor::free_descriptor_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 225 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::kqueue_reactor::free_descriptor_state(descriptor_state * s)
```

Комментарий исходника

```
Free an existing descriptor state object.
```

<a id="sym-1614799"></a>

## boost::asio::detail::kqueue_reactor::do_add_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 228 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::kqueue_reactor::do_add_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to add a new timer queue.
```

<a id="sym-1614800"></a>

## boost::asio::detail::kqueue_reactor::do_remove_timer_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 231 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::kqueue_reactor::do_remove_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to remove a timer queue.
```

<a id="sym-1614801"></a>

## boost::asio::detail::kqueue_reactor::get_timeout

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/kqueue_reactor.hpp, строка 234 · prototype

```
BOOST_ASIO_DECL timespec * boost::asio::detail::kqueue_reactor::get_timeout(long usec,timespec & ts)
```

Комментарий исходника

```
Get the timeout value for the kevent call.
```

<a id="sym-1614802"></a>

## boost::asio::detail::local_free_on_block_exit::local_free_on_block_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/local_free_on_block_exit.hpp, строка 37 · function

```
boost::asio::detail::local_free_on_block_exit::local_free_on_block_exit(void * p)
```

AST · строки 37–40

```
38 Инициализирует — : p_(p)
39 Пустое тело функции.
```

<a id="sym-1614803"></a>

## boost::asio::detail::local_free_on_block_exit::~local_free_on_block_exit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/local_free_on_block_exit.hpp, строка 43 · function

```
boost::asio::detail::local_free_on_block_exit::~local_free_on_block_exit()
```

AST · строки 43–46

```
45 Вызывает ::LocalFree(p_)
```

<a id="sym-1614804"></a>

## boost::asio::detail::to_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/memory.hpp, строка 46 · function

```
T * boost::asio::detail::to_address(T * p)
```

AST · строки 46–46

```
46 Возвращает p
```

<a id="sym-1614805"></a>

## boost::asio::detail::to_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/memory.hpp, строка 48 · function

```
const T * boost::asio::detail::to_address(const T * p)
```

AST · строки 48–48

```
48 Возвращает p
```

<a id="sym-1614806"></a>

## boost::asio::detail::to_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/memory.hpp, строка 50 · function

```
volatile T * boost::asio::detail::to_address(volatile T * p)
```

AST · строки 50–50

```
50 Возвращает p
```

<a id="sym-1614807"></a>

## boost::asio::detail::to_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/memory.hpp, строка 52 · function

```
const volatile T * boost::asio::detail::to_address(const volatile T * p)
```

AST · строки 52–52

```
52 Возвращает p
```

<a id="sym-1614808"></a>

## boost::asio::detail::align

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/memory.hpp, строка 55 · function

```
void * boost::asio::detail::align(std::size_t alignment,std::size_t size,void * & ptr,std::size_t & space)
```

Возвращает результат std::align с аргументами alignment, size, ptr, space. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–59

```
58 Возвращает std::align(alignment, size, ptr, space)
```

<a id="sym-1614809"></a>

## boost::asio::aligned_new

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/memory.hpp, строка 74 · function

```
void * boost::asio::aligned_new(std::size_t align,std::size_t size)
```

AST · строки 74–110

```
76 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_STD_ALIGNED_ALLOC)
77   Записывает в align значение (align < BOOST_ASIO_DEFAULT_ALIGN) ? BOOST_ASIO_DEFAULT_ALIGN : align
78   Записывает в size значение (size % align == 0) ? size : size + (align - size % align)
79   Объявляет — void* ptr = std::aligned_alloc(align, size);
80   Если (!ptr)
82     Объявляет — std::bad_alloc ex;
83     Вызывает boost::asio::detail::throw_exception(ex)
85   Возвращает ptr
86   Ветка препроцессора — #elif defined(BOOST_ASIO_HAS_BOOST_ALIGN)
87     Записывает в align значение (align < BOOST_ASIO_DEFAULT_ALIGN) ? BOOST_ASIO_DEFAULT_ALIGN : align
88     Записывает в size значение (size % align == 0) ? size : size + (align - size % align)
89     Объявляет — void* ptr = boost::alignment::aligned_alloc(align, size);
90     Если (!ptr)
92       Объявляет — std::bad_alloc ex;
93       Вызывает boost::asio::detail::throw_exception(ex)
95     Возвращает ptr
96     Ветка препроцессора — #elif defined(BOOST_ASIO_MSVC)
97       Записывает в align значение (align < BOOST_ASIO_DEFAULT_ALIGN) ? BOOST_ASIO_DEFAULT_ALIGN : align
98       Записывает в size значение (size % align == 0) ? size : size + (align - size % align)
99       Объявляет — void* ptr = _aligned_malloc(size, align);
100       Если (!ptr)
102         Объявляет — std::bad_alloc ex;
103         Вызывает boost::asio::detail::throw_exception(ex)
105       Возвращает ptr
106       Ветка препроцессора — #else // defined(BOOST_ASIO_MSVC)
107         Операция — (void)align
108         Возвращает ::operator new(size)
```

<a id="sym-1614810"></a>

## boost::asio::aligned_delete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/memory.hpp, строка 112 · function

```
void boost::asio::aligned_delete(void * ptr)
```

AST · строки 112–123

```
114 Ветка препроцессора — #if defined(BOOST_ASIO_HAS_STD_ALIGNED_ALLOC)
115   Вызывает std::free(ptr)
116   Ветка препроцессора — #elif defined(BOOST_ASIO_HAS_BOOST_ALIGN)
117     Вызывает boost::alignment::aligned_free(ptr)
118     Ветка препроцессора — #elif defined(BOOST_ASIO_MSVC)
119       Вызывает _aligned_free(ptr)
120       Ветка препроцессора — #else // defined(BOOST_ASIO_MSVC)
121         Вызывает ::operator delete(ptr)
```

<a id="sym-1614811"></a>

## boost::asio::detail::non_const_lvalue::non_const_lvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/non_const_lvalue.hpp, строка 30 · function

```
boost::asio::detail::non_const_lvalue::non_const_lvalue(T & t)
```

AST · строки 30–34

```
31 Инициализирует — : value(static_cast<conditional_t< is_same<T, decay_t<T>>::value, decay_t<T>&, T&&>>(t))
33 Пустое тело функции.
```

<a id="sym-1614812"></a>

## boost::asio::detail::noncopyable::noncopyable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/noncopyable.hpp, строка 29 · function

```
boost::asio::detail::noncopyable::noncopyable()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1614813"></a>

## boost::asio::detail::noncopyable::~noncopyable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/noncopyable.hpp, строка 30 · function

```
boost::asio::detail::noncopyable::~noncopyable()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-1614814"></a>

## boost::asio::detail::noncopyable::noncopyable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/noncopyable.hpp, строка 32 · prototype

```
boost::asio::detail::noncopyable::noncopyable(const noncopyable &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614815"></a>

## boost::asio::detail::noncopyable::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/noncopyable.hpp, строка 33 · prototype

```
const noncopyable & boost::asio::detail::noncopyable::operator =(const noncopyable &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614816"></a>

## boost::asio::detail::null_event::null_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_event.hpp, строка 32 · function

```
boost::asio::detail::null_event::null_event()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1614817"></a>

## boost::asio::detail::null_event::~null_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_event.hpp, строка 37 · function

```
boost::asio::detail::null_event::~null_event()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-1614818"></a>

## boost::asio::detail::null_event::signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_event.hpp, строка 43 · function

```
void boost::asio::detail::null_event::signal(Lock &)
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1614819"></a>

## boost::asio::detail::null_event::signal_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_event.hpp, строка 49 · function

```
void boost::asio::detail::null_event::signal_all(Lock &)
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-1614820"></a>

## boost::asio::detail::null_event::unlock_and_signal_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_event.hpp, строка 55 · function

```
void boost::asio::detail::null_event::unlock_and_signal_one(Lock &)
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-1614821"></a>

## boost::asio::detail::null_event::unlock_and_signal_one_for_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_event.hpp, строка 61 · function

```
void boost::asio::detail::null_event::unlock_and_signal_one_for_destruction(Lock &)
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-1614822"></a>

## boost::asio::detail::null_event::maybe_unlock_and_signal_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_event.hpp, строка 67 · function

```
bool boost::asio::detail::null_event::maybe_unlock_and_signal_one(Lock &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–70

```
69 Возвращает false
```

<a id="sym-1614823"></a>

## boost::asio::detail::null_event::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_event.hpp, строка 74 · function

```
void boost::asio::detail::null_event::clear(Lock &)
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-1614824"></a>

## boost::asio::detail::null_event::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_event.hpp, строка 80 · function

```
void boost::asio::detail::null_event::wait(Lock &)
```

Передаёт управление do_wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает do_wait()
```

<a id="sym-1614825"></a>

## boost::asio::detail::null_event::wait_for_usec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_event.hpp, строка 87 · function

```
bool boost::asio::detail::null_event::wait_for_usec(Lock &,long usec)
```

AST · строки 87–91

```
89 Вызывает do_wait_for_usec(usec)
90 Возвращает true
```

<a id="sym-1614826"></a>

## boost::asio::detail::null_event::do_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_event.hpp, строка 94 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::null_event::do_wait()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 82](symbols-1615.md#sym-1614824)

<a id="sym-1614827"></a>

## boost::asio::detail::null_event::do_wait_for_usec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_event.hpp, строка 95 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::null_event::do_wait_for_usec(long usec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 89](symbols-1615.md#sym-1614825)

<a id="sym-1614828"></a>

## boost::asio::detail::null_fenced_block::null_fenced_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_fenced_block.hpp, строка 33 · function

```
boost::asio::detail::null_fenced_block::null_fenced_block(half_or_full_t)
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-1614829"></a>

## boost::asio::detail::null_fenced_block::~null_fenced_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_fenced_block.hpp, строка 38 · function

```
boost::asio::detail::null_fenced_block::~null_fenced_block()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1614830"></a>

## boost::asio::detail::null_global_impl::null_global_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_global.hpp, строка 29 · function

```
boost::asio::detail::null_global_impl::null_global_impl()
```

AST · строки 29–32

```
30 Инициализирует — : ptr_(0)
31 Пустое тело функции.
```

<a id="sym-1614831"></a>

## boost::asio::detail::null_global_impl::~null_global_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_global.hpp, строка 35 · function

```
boost::asio::detail::null_global_impl::~null_global_impl()
```

AST · строки 35–38

```
37 Операция — delete ptr_
```

<a id="sym-1614832"></a>

## boost::asio::detail::null_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_global.hpp, строка 48 · function

```
T & boost::asio::detail::null_global()
```

Границы Ctags · строки 48–53

```
50 Если (null_global_impl<T>::instance_.ptr_ == 0)
51   Записывает в null_global_impl<T>::instance_.ptr_ значение new T
52 Возвращает *null_global_impl<T>::instance_.ptr_
```

<a id="sym-1614833"></a>

## boost::asio::detail::null_mutex::null_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_mutex.hpp, строка 36 · function

```
boost::asio::detail::null_mutex::null_mutex()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1614834"></a>

## boost::asio::detail::null_mutex::~null_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_mutex.hpp, строка 41 · function

```
boost::asio::detail::null_mutex::~null_mutex()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-1614835"></a>

## boost::asio::detail::null_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_mutex.hpp, строка 46 · function

```
bool boost::asio::detail::null_mutex::try_lock()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–49

```
48 Возвращает true
```

<a id="sym-1614836"></a>

## boost::asio::detail::null_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_mutex.hpp, строка 52 · function

```
void boost::asio::detail::null_mutex::lock()
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-1614837"></a>

## boost::asio::detail::null_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_mutex.hpp, строка 57 · function

```
void boost::asio::detail::null_mutex::unlock()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-1614838"></a>

## boost::asio::detail::null_reactor::null_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_reactor.hpp, строка 44 · function

```
boost::asio::detail::null_reactor::null_reactor(boost::asio::execution_context & ctx)
```

AST · строки 44–47

```
45 Инициализирует — : execution_context_service_base<null_reactor>(ctx)
46 Пустое тело функции.
```

<a id="sym-1614839"></a>

## boost::asio::detail::null_reactor::~null_reactor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_reactor.hpp, строка 50 · function

```
boost::asio::detail::null_reactor::~null_reactor()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-1614840"></a>

## boost::asio::detail::null_reactor::init_task

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_reactor.hpp, строка 55 · function

```
void boost::asio::detail::null_reactor::init_task()
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-1614841"></a>

## boost::asio::detail::null_reactor::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_reactor.hpp, строка 60 · function

```
void boost::asio::detail::null_reactor::shutdown()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1614842"></a>

## boost::asio::detail::null_reactor::run

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_reactor.hpp, строка 65 · function

```
void boost::asio::detail::null_reactor::run(long,op_queue<scheduler_operation> &)
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-1614843"></a>

## boost::asio::detail::null_reactor::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_reactor.hpp, строка 70 · function

```
void boost::asio::detail::null_reactor::interrupt()
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-1614844"></a>

## boost::asio::detail::null_signal_blocker::null_signal_blocker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_signal_blocker.hpp, строка 39 · function

```
boost::asio::detail::null_signal_blocker::null_signal_blocker()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-1614845"></a>

## boost::asio::detail::null_signal_blocker::~null_signal_blocker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_signal_blocker.hpp, строка 44 · function

```
boost::asio::detail::null_signal_blocker::~null_signal_blocker()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-1614846"></a>

## boost::asio::detail::null_signal_blocker::block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_signal_blocker.hpp, строка 49 · function

```
void boost::asio::detail::null_signal_blocker::block()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-1614847"></a>

## boost::asio::detail::null_signal_blocker::unblock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_signal_blocker.hpp, строка 54 · function

```
void boost::asio::detail::null_signal_blocker::unblock()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1614848"></a>

## boost::asio::detail::null_socket_service::null_socket_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 55 · function

```
boost::asio::detail::null_socket_service::null_socket_service(execution_context & context)
```

AST · строки 55–58

```
56 Инициализирует — : execution_context_service_base<null_socket_service<Protocol>>(context)
57 Пустое тело функции.
```

<a id="sym-1614849"></a>

## boost::asio::detail::null_socket_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 61 · function

```
void boost::asio::detail::null_socket_service::shutdown()
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-1614850"></a>

## boost::asio::detail::null_socket_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 66 · function

```
void boost::asio::detail::null_socket_service::construct(implementation_type &)
```

AST · строки 66–68

```
67 Пустое тело функции.
```

<a id="sym-1614851"></a>

## boost::asio::detail::null_socket_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 71 · function

```
void boost::asio::detail::null_socket_service::move_construct(implementation_type &,implementation_type &)
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-1614852"></a>

## boost::asio::detail::null_socket_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 76 · function

```
void boost::asio::detail::null_socket_service::move_assign(implementation_type &,null_socket_service &,implementation_type &)
```

AST · строки 76–79

```
78 Пустое тело функции.
```

<a id="sym-1614853"></a>

## boost::asio::detail::null_socket_service::converting_move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 83 · function

```
void boost::asio::detail::null_socket_service::converting_move_construct(implementation_type &,null_socket_service<Protocol1> &,typename null_socket_service<Protocol1>::implementation_type &)
```

AST · строки 83–87

```
86 Пустое тело функции.
```

<a id="sym-1614854"></a>

## boost::asio::detail::null_socket_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 90 · function

```
void boost::asio::detail::null_socket_service::destroy(implementation_type &)
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-1614855"></a>

## boost::asio::detail::null_socket_service::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 95 · function

```
boost::system::error_code boost::asio::detail::null_socket_service::open(implementation_type &,const protocol_type &,boost::system::error_code & ec)
```

AST · строки 95–100

```
98 Записывает в ec значение boost::asio::error::operation_not_supported
99 Возвращает ec
```

<a id="sym-1614856"></a>

## boost::asio::detail::null_socket_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 103 · function

```
boost::system::error_code boost::asio::detail::null_socket_service::assign(implementation_type &,const protocol_type &,const native_handle_type &,boost::system::error_code & ec)
```

AST · строки 103–108

```
106 Записывает в ec значение boost::asio::error::operation_not_supported
107 Возвращает ec
```

<a id="sym-1614857"></a>

## boost::asio::detail::null_socket_service::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 111 · function

```
bool boost::asio::detail::null_socket_service::is_open(const implementation_type &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–114

```
113 Возвращает false
```

<a id="sym-1614858"></a>

## boost::asio::detail::null_socket_service::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 117 · function

```
boost::system::error_code boost::asio::detail::null_socket_service::close(implementation_type &,boost::system::error_code & ec)
```

AST · строки 117–122

```
120 Записывает в ec значение boost::asio::error::operation_not_supported
121 Возвращает ec
```

<a id="sym-1614859"></a>

## boost::asio::detail::null_socket_service::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 125 · function

```
native_handle_type boost::asio::detail::null_socket_service::release(implementation_type &,boost::system::error_code & ec)
```

AST · строки 125–130

```
128 Записывает в ec значение boost::asio::error::operation_not_supported
129 Возвращает 0
```

<a id="sym-1614860"></a>

## boost::asio::detail::null_socket_service::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 133 · function

```
native_handle_type boost::asio::detail::null_socket_service::native_handle(implementation_type &)
```

AST · строки 133–136

```
135 Возвращает 0
```

<a id="sym-1614861"></a>

## boost::asio::detail::null_socket_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 139 · function

```
boost::system::error_code boost::asio::detail::null_socket_service::cancel(implementation_type &,boost::system::error_code & ec)
```

AST · строки 139–144

```
142 Записывает в ec значение boost::asio::error::operation_not_supported
143 Возвращает ec
```

<a id="sym-1614862"></a>

## boost::asio::detail::null_socket_service::at_mark

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 147 · function

```
bool boost::asio::detail::null_socket_service::at_mark(const implementation_type &,boost::system::error_code & ec) const
```

AST · строки 147–152

```
150 Записывает в ec значение boost::asio::error::operation_not_supported
151 Возвращает false
```

<a id="sym-1614863"></a>

## boost::asio::detail::null_socket_service::available

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 155 · function

```
std::size_t boost::asio::detail::null_socket_service::available(const implementation_type &,boost::system::error_code & ec) const
```

AST · строки 155–160

```
158 Записывает в ec значение boost::asio::error::operation_not_supported
159 Возвращает 0
```

<a id="sym-1614864"></a>

## boost::asio::detail::null_socket_service::listen

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 163 · function

```
boost::system::error_code boost::asio::detail::null_socket_service::listen(implementation_type &,int,boost::system::error_code & ec)
```

AST · строки 163–168

```
166 Записывает в ec значение boost::asio::error::operation_not_supported
167 Возвращает ec
```

<a id="sym-1614865"></a>

## boost::asio::detail::null_socket_service::io_control

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 172 · function

```
boost::system::error_code boost::asio::detail::null_socket_service::io_control(implementation_type &,IO_Control_Command &,boost::system::error_code & ec)
```

AST · строки 172–177

```
175 Записывает в ec значение boost::asio::error::operation_not_supported
176 Возвращает ec
```

<a id="sym-1614866"></a>

## boost::asio::detail::null_socket_service::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 180 · function

```
bool boost::asio::detail::null_socket_service::non_blocking(const implementation_type &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 180–183

```
182 Возвращает false
```

<a id="sym-1614867"></a>

## boost::asio::detail::null_socket_service::non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 186 · function

```
boost::system::error_code boost::asio::detail::null_socket_service::non_blocking(implementation_type &,bool,boost::system::error_code & ec)
```

AST · строки 186–191

```
189 Записывает в ec значение boost::asio::error::operation_not_supported
190 Возвращает ec
```

<a id="sym-1614868"></a>

## boost::asio::detail::null_socket_service::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 194 · function

```
bool boost::asio::detail::null_socket_service::native_non_blocking(const implementation_type &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 194–197

```
196 Возвращает false
```

<a id="sym-1614869"></a>

## boost::asio::detail::null_socket_service::native_non_blocking

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 200 · function

```
boost::system::error_code boost::asio::detail::null_socket_service::native_non_blocking(implementation_type &,bool,boost::system::error_code & ec)
```

AST · строки 200–205

```
203 Записывает в ec значение boost::asio::error::operation_not_supported
204 Возвращает ec
```

<a id="sym-1614870"></a>

## boost::asio::detail::null_socket_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 208 · function

```
boost::system::error_code boost::asio::detail::null_socket_service::shutdown(implementation_type &,socket_base::shutdown_type,boost::system::error_code & ec)
```

AST · строки 208–213

```
211 Записывает в ec значение boost::asio::error::operation_not_supported
212 Возвращает ec
```

<a id="sym-1614871"></a>

## boost::asio::detail::null_socket_service::bind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 216 · function

```
boost::system::error_code boost::asio::detail::null_socket_service::bind(implementation_type &,const endpoint_type &,boost::system::error_code & ec)
```

AST · строки 216–221

```
219 Записывает в ec значение boost::asio::error::operation_not_supported
220 Возвращает ec
```

<a id="sym-1614872"></a>

## boost::asio::detail::null_socket_service::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 225 · function

```
boost::system::error_code boost::asio::detail::null_socket_service::set_option(implementation_type &,const Option &,boost::system::error_code & ec)
```

AST · строки 225–230

```
228 Записывает в ec значение boost::asio::error::operation_not_supported
229 Возвращает ec
```

<a id="sym-1614873"></a>

## boost::asio::detail::null_socket_service::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 234 · function

```
boost::system::error_code boost::asio::detail::null_socket_service::get_option(const implementation_type &,Option &,boost::system::error_code & ec) const
```

AST · строки 234–239

```
237 Записывает в ec значение boost::asio::error::operation_not_supported
238 Возвращает ec
```

<a id="sym-1614874"></a>

## boost::asio::detail::null_socket_service::local_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 242 · function

```
endpoint_type boost::asio::detail::null_socket_service::local_endpoint(const implementation_type &,boost::system::error_code & ec) const
```

AST · строки 242–247

```
245 Записывает в ec значение boost::asio::error::operation_not_supported
246 Возвращает endpoint_type()
```

<a id="sym-1614875"></a>

## boost::asio::detail::null_socket_service::remote_endpoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 250 · function

```
endpoint_type boost::asio::detail::null_socket_service::remote_endpoint(const implementation_type &,boost::system::error_code & ec) const
```

AST · строки 250–255

```
253 Записывает в ec значение boost::asio::error::operation_not_supported
254 Возвращает endpoint_type()
```

<a id="sym-1614876"></a>

## boost::asio::detail::null_socket_service::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 259 · function

```
std::size_t boost::asio::detail::null_socket_service::send(implementation_type &,const ConstBufferSequence &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 259–264

```
262 Записывает в ec значение boost::asio::error::operation_not_supported
263 Возвращает 0
```

<a id="sym-1614877"></a>

## boost::asio::detail::null_socket_service::send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 267 · function

```
std::size_t boost::asio::detail::null_socket_service::send(implementation_type &,const null_buffers &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 267–272

```
270 Записывает в ec значение boost::asio::error::operation_not_supported
271 Возвращает 0
```

<a id="sym-1614878"></a>

## boost::asio::detail::null_socket_service::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 277 · function

```
void boost::asio::detail::null_socket_service::async_send(implementation_type &,const ConstBufferSequence &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 277–284

```
280 Объявляет — boost::system::error_code ec = boost::asio::error::operation_not_supported;
281 Объявляет — const std::size_t bytes_transferred = 0;
282 Вызывает boost::asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-1614879"></a>

## boost::asio::detail::null_socket_service::async_send

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 288 · function

```
void boost::asio::detail::null_socket_service::async_send(implementation_type &,const null_buffers &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 288–295

```
291 Объявляет — boost::system::error_code ec = boost::asio::error::operation_not_supported;
292 Объявляет — const std::size_t bytes_transferred = 0;
293 Вызывает boost::asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-1614880"></a>

## boost::asio::detail::null_socket_service::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 299 · function

```
std::size_t boost::asio::detail::null_socket_service::receive(implementation_type &,const MutableBufferSequence &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 299–304

```
302 Записывает в ec значение boost::asio::error::operation_not_supported
303 Возвращает 0
```

<a id="sym-1614881"></a>

## boost::asio::detail::null_socket_service::receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 307 · function

```
std::size_t boost::asio::detail::null_socket_service::receive(implementation_type &,const null_buffers &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 307–312

```
310 Записывает в ec значение boost::asio::error::operation_not_supported
311 Возвращает 0
```

<a id="sym-1614882"></a>

## boost::asio::detail::null_socket_service::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 318 · function

```
void boost::asio::detail::null_socket_service::async_receive(implementation_type &,const MutableBufferSequence &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 318–325

```
321 Объявляет — boost::system::error_code ec = boost::asio::error::operation_not_supported;
322 Объявляет — const std::size_t bytes_transferred = 0;
323 Вызывает boost::asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-1614883"></a>

## boost::asio::detail::null_socket_service::async_receive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 329 · function

```
void boost::asio::detail::null_socket_service::async_receive(implementation_type &,const null_buffers &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 329–336

```
332 Объявляет — boost::system::error_code ec = boost::asio::error::operation_not_supported;
333 Объявляет — const std::size_t bytes_transferred = 0;
334 Вызывает boost::asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-1614884"></a>

## boost::asio::detail::null_socket_service::receive_with_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 341 · function

```
std::size_t boost::asio::detail::null_socket_service::receive_with_flags(implementation_type &,const MutableBufferSequence &,socket_base::message_flags,socket_base::message_flags &,boost::system::error_code & ec)
```

AST · строки 341–347

```
345 Записывает в ec значение boost::asio::error::operation_not_supported
346 Возвращает 0
```

<a id="sym-1614885"></a>

## boost::asio::detail::null_socket_service::receive_with_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 350 · function

```
std::size_t boost::asio::detail::null_socket_service::receive_with_flags(implementation_type &,const null_buffers &,socket_base::message_flags,socket_base::message_flags &,boost::system::error_code & ec)
```

AST · строки 350–356

```
354 Записывает в ec значение boost::asio::error::operation_not_supported
355 Возвращает 0
```

<a id="sym-1614886"></a>

## boost::asio::detail::null_socket_service::async_receive_with_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 362 · function

```
void boost::asio::detail::null_socket_service::async_receive_with_flags(implementation_type &,const MutableBufferSequence &,socket_base::message_flags,socket_base::message_flags &,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 362–370

```
366 Объявляет — boost::system::error_code ec = boost::asio::error::operation_not_supported;
367 Объявляет — const std::size_t bytes_transferred = 0;
368 Вызывает boost::asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-1614887"></a>

## boost::asio::detail::null_socket_service::async_receive_with_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 374 · function

```
void boost::asio::detail::null_socket_service::async_receive_with_flags(implementation_type &,const null_buffers &,socket_base::message_flags,socket_base::message_flags &,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 374–382

```
378 Объявляет — boost::system::error_code ec = boost::asio::error::operation_not_supported;
379 Объявляет — const std::size_t bytes_transferred = 0;
380 Вызывает boost::asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-1614888"></a>

## boost::asio::detail::null_socket_service::send_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 387 · function

```
std::size_t boost::asio::detail::null_socket_service::send_to(implementation_type &,const ConstBufferSequence &,const endpoint_type &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 387–393

```
391 Записывает в ec значение boost::asio::error::operation_not_supported
392 Возвращает 0
```

<a id="sym-1614889"></a>

## boost::asio::detail::null_socket_service::send_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 396 · function

```
std::size_t boost::asio::detail::null_socket_service::send_to(implementation_type &,const null_buffers &,const endpoint_type &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 396–402

```
400 Записывает в ec значение boost::asio::error::operation_not_supported
401 Возвращает 0
```

<a id="sym-1614890"></a>

## boost::asio::detail::null_socket_service::async_send_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 407 · function

```
void boost::asio::detail::null_socket_service::async_send_to(implementation_type &,const ConstBufferSequence &,const endpoint_type &,socket_base::message_flags,Handler & handler)
```

AST · строки 407–415

```
411 Объявляет — boost::system::error_code ec = boost::asio::error::operation_not_supported;
412 Объявляет — const std::size_t bytes_transferred = 0;
413 Вызывает boost::asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-1614891"></a>

## boost::asio::detail::null_socket_service::async_send_to

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 419 · function

```
void boost::asio::detail::null_socket_service::async_send_to(implementation_type &,const null_buffers &,const endpoint_type &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 419–427

```
423 Объявляет — boost::system::error_code ec = boost::asio::error::operation_not_supported;
424 Объявляет — const std::size_t bytes_transferred = 0;
425 Вызывает boost::asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-1614892"></a>

## boost::asio::detail::null_socket_service::receive_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 432 · function

```
std::size_t boost::asio::detail::null_socket_service::receive_from(implementation_type &,const MutableBufferSequence &,endpoint_type &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 432–438

```
436 Записывает в ec значение boost::asio::error::operation_not_supported
437 Возвращает 0
```

<a id="sym-1614893"></a>

## boost::asio::detail::null_socket_service::receive_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 441 · function

```
std::size_t boost::asio::detail::null_socket_service::receive_from(implementation_type &,const null_buffers &,endpoint_type &,socket_base::message_flags,boost::system::error_code & ec)
```

AST · строки 441–447

```
445 Записывает в ec значение boost::asio::error::operation_not_supported
446 Возвращает 0
```

<a id="sym-1614894"></a>

## boost::asio::detail::null_socket_service::async_receive_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 454 · function

```
void boost::asio::detail::null_socket_service::async_receive_from(implementation_type &,const MutableBufferSequence &,endpoint_type &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 454–462

```
458 Объявляет — boost::system::error_code ec = boost::asio::error::operation_not_supported;
459 Объявляет — const std::size_t bytes_transferred = 0;
460 Вызывает boost::asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-1614895"></a>

## boost::asio::detail::null_socket_service::async_receive_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 466 · function

```
void boost::asio::detail::null_socket_service::async_receive_from(implementation_type &,const null_buffers &,endpoint_type &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 466–474

```
470 Объявляет — boost::system::error_code ec = boost::asio::error::operation_not_supported;
471 Объявляет — const std::size_t bytes_transferred = 0;
472 Вызывает boost::asio::post(io_ex, detail::bind_handler( handler, ec, bytes_transferred))
```

<a id="sym-1614896"></a>

## boost::asio::detail::null_socket_service::accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 478 · function

```
boost::system::error_code boost::asio::detail::null_socket_service::accept(implementation_type &,Socket &,endpoint_type *,boost::system::error_code & ec)
```

AST · строки 478–483

```
481 Записывает в ec значение boost::asio::error::operation_not_supported
482 Возвращает ec
```

<a id="sym-1614897"></a>

## boost::asio::detail::null_socket_service::async_accept

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 488 · function

```
void boost::asio::detail::null_socket_service::async_accept(implementation_type &,Socket &,endpoint_type *,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 488–493

```
491 Объявляет — boost::system::error_code ec = boost::asio::error::operation_not_supported;
492 Вызывает boost::asio::post(io_ex, detail::bind_handler(handler, ec))
```

<a id="sym-1614898"></a>

## boost::asio::detail::null_socket_service::connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 496 · function

```
boost::system::error_code boost::asio::detail::null_socket_service::connect(implementation_type &,const endpoint_type &,boost::system::error_code & ec)
```

AST · строки 496–501

```
499 Записывает в ec значение boost::asio::error::operation_not_supported
500 Возвращает ec
```

<a id="sym-1614899"></a>

## boost::asio::detail::null_socket_service::async_connect

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_socket_service.hpp, строка 505 · function

```
void boost::asio::detail::null_socket_service::async_connect(implementation_type &,const endpoint_type &,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 505–510

```
508 Объявляет — boost::system::error_code ec = boost::asio::error::operation_not_supported;
509 Вызывает boost::asio::post(io_ex, detail::bind_handler(handler, ec))
```

<a id="sym-1614900"></a>

## boost::asio::detail::null_static_mutex::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_static_mutex.hpp, строка 35 · function

```
void boost::asio::detail::null_static_mutex::init()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1614901"></a>

## boost::asio::detail::null_static_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_static_mutex.hpp, строка 40 · function

```
bool boost::asio::detail::null_static_mutex::try_lock()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–43

```
42 Возвращает true
```

<a id="sym-1614902"></a>

## boost::asio::detail::null_static_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_static_mutex.hpp, строка 46 · function

```
void boost::asio::detail::null_static_mutex::lock()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-1614903"></a>

## boost::asio::detail::null_static_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_static_mutex.hpp, строка 51 · function

```
void boost::asio::detail::null_static_mutex::unlock()
```

AST · строки 51–53

```
52 Пустое тело функции.
```

<a id="sym-1614904"></a>

## boost::asio::detail::null_thread::null_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_thread.hpp, строка 38 · function

```
boost::asio::detail::null_thread::null_thread(Function,unsigned int=0)
```

Передаёт управление boost::asio::detail::throw_error с аргументами  boost::asio::error::operation_not_supported, "thread". Сам вызов записан как отдельная инструкция.

AST · строки 38–42

```
40 Вызывает boost::asio::detail::throw_error( boost::asio::error::operation_not_supported, "thread")
```

<a id="sym-1614905"></a>

## boost::asio::detail::null_thread::~null_thread

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_thread.hpp, строка 45 · function

```
boost::asio::detail::null_thread::~null_thread()
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-1614906"></a>

## boost::asio::detail::null_thread::join

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_thread.hpp, строка 50 · function

```
void boost::asio::detail::null_thread::join()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-1614907"></a>

## boost::asio::detail::null_thread::hardware_concurrency

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_thread.hpp, строка 55 · function

```
std::size_t boost::asio::detail::null_thread::hardware_concurrency()
```

AST · строки 55–58

```
57 Возвращает 1
```

<a id="sym-1614908"></a>

## boost::asio::detail::null_tss_ptr::null_tss_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_tss_ptr.hpp, строка 36 · function

```
boost::asio::detail::null_tss_ptr::null_tss_ptr()
```

AST · строки 36–39

```
37 Инициализирует — : value_(0)
38 Пустое тело функции.
```

<a id="sym-1614909"></a>

## boost::asio::detail::null_tss_ptr::~null_tss_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_tss_ptr.hpp, строка 42 · function

```
boost::asio::detail::null_tss_ptr::~null_tss_ptr()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1614910"></a>

## boost::asio::detail::null_tss_ptr::operator T*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_tss_ptr.hpp, строка 47 · function

```
boost::asio::detail::null_tss_ptr::operator T*() const
```

Границы Ctags · строки 47–50

```
49 Возвращает value_
```

<a id="sym-1614911"></a>

## boost::asio::detail::null_tss_ptr::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/null_tss_ptr.hpp, строка 53 · function

```
void boost::asio::detail::null_tss_ptr::operator =(T * value)
```

Выполняет присваивание value_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в value_ значение value
```

<a id="sym-1614912"></a>

## boost::asio::detail::object_pool_access::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/object_pool.hpp, строка 34 · function

```
Object * boost::asio::detail::object_pool_access::create()
```

AST · строки 34–37

```
36 Возвращает new Object
```

<a id="sym-1614913"></a>

## boost::asio::detail::object_pool_access::create

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/object_pool.hpp, строка 40 · function

```
Object * boost::asio::detail::object_pool_access::create(Args...args)
```

AST · строки 40–43

```
42 Возвращает new Object(args...)
```

<a id="sym-1614914"></a>

## boost::asio::detail::object_pool_access::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/object_pool.hpp, строка 46 · function

```
void boost::asio::detail::object_pool_access::destroy(Object * o)
```

AST · строки 46–49

```
48 Операция — delete o
```

<a id="sym-1614915"></a>

## boost::asio::detail::object_pool_access::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/object_pool.hpp, строка 52 · function

```
Object * & boost::asio::detail::object_pool_access::next(Object * o)
```

Границы Ctags · строки 52–55

```
54 Возвращает o->next_
```

<a id="sym-1614916"></a>

## boost::asio::detail::object_pool_access::prev

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/object_pool.hpp, строка 58 · function

```
Object * & boost::asio::detail::object_pool_access::prev(Object * o)
```

Границы Ctags · строки 58–61

```
60 Возвращает o->prev_
```

<a id="sym-1614917"></a>

## boost::asio::detail::object_pool::object_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/object_pool.hpp, строка 71 · function

```
boost::asio::detail::object_pool::object_pool(unsigned int preallocated,Args...args)
```

AST · строки 71–83

```
72 Инициализирует — : live_list_(0), free_list_(0)
75 Цикл с условием — while (preallocated > 0)
77   Объявляет — Object* o = object_pool_access::create<Object>(args...);
78   Записывает в object_pool_access::next(o) значение free_list_
79   Вложенное определение — object_pool_access::prev(o) = 0;
80   Записывает в free_list_ значение o
81   Операция — --preallocated
```

<a id="sym-1614918"></a>

## boost::asio::detail::object_pool::~object_pool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/object_pool.hpp, строка 86 · function

```
boost::asio::detail::object_pool::~object_pool()
```

AST · строки 86–90

```
88 Вызывает destroy_list(live_list_)
89 Вызывает destroy_list(free_list_)
```

<a id="sym-1614919"></a>

## boost::asio::detail::object_pool::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/object_pool.hpp, строка 93 · function

```
Object * boost::asio::detail::object_pool::first()
```

AST · строки 93–96

```
95 Возвращает live_list_
```

<a id="sym-1614920"></a>

## boost::asio::detail::object_pool::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/object_pool.hpp, строка 100 · function

```
Object * boost::asio::detail::object_pool::alloc(Args...args)
```

AST · строки 100–115

```
102 Объявляет — Object* o = free_list_;
103 Если (o)
104   Записывает в free_list_ значение object_pool_access::next(free_list_)
105 Иначе
106   Записывает в o значение object_pool_access::create<Object>(args...)
108 Записывает в object_pool_access::next(o) значение live_list_
109 Вложенное определение — object_pool_access::prev(o) = 0;
110 Если (live_list_)
111   Записывает в object_pool_access::prev(live_list_) значение o
112 Записывает в live_list_ значение o
114 Возвращает o
```

<a id="sym-1614921"></a>

## boost::asio::detail::object_pool::free

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/object_pool.hpp, строка 118 · function

```
void boost::asio::detail::object_pool::free(Object * o)
```

AST · строки 118–138

```
120 Если (live_list_ == o)
121   Записывает в live_list_ значение object_pool_access::next(o)
123 Если (object_pool_access::prev(o))
125   Записывает в object_pool_access::next(object_pool_access::prev(o)) значение object_pool_access::next(o)
129 Если (object_pool_access::next(o))
131   Записывает в object_pool_access::prev(object_pool_access::next(o)) значение object_pool_access::prev(o)
135 Записывает в object_pool_access::next(o) значение free_list_
136 Вложенное определение — object_pool_access::prev(o) = 0;
137 Записывает в free_list_ значение o
```

<a id="sym-1614922"></a>

## boost::asio::detail::object_pool::destroy_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/object_pool.hpp, строка 142 · function

```
void boost::asio::detail::object_pool::destroy_list(Object * list)
```

AST · строки 142–150

```
144 Цикл с условием — while (list)
146   Объявляет — Object* o = list;
147   Записывает в list значение object_pool_access::next(o)
148   Вызывает object_pool_access::destroy(o)
```

<a id="sym-1614923"></a>

## boost::asio::detail::op_queue_access::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/op_queue.hpp, строка 33 · function

```
Operation * boost::asio::detail::op_queue_access::next(Operation * o)
```

AST · строки 33–36

```
35 Возвращает static_cast<Operation*>(o->next_)
```

<a id="sym-1614924"></a>

## boost::asio::detail::op_queue_access::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/op_queue.hpp, строка 39 · function

```
void boost::asio::detail::op_queue_access::next(Operation1 * & o1,Operation2 * o2)
```

Выполняет присваивание o1->next_ из o2. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в o1->next_ значение o2
```

<a id="sym-1614925"></a>

## boost::asio::detail::op_queue_access::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/op_queue.hpp, строка 45 · function

```
void boost::asio::detail::op_queue_access::destroy(Operation * o)
```

Передаёт управление o->destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает o->destroy()
```

<a id="sym-1614926"></a>

## boost::asio::detail::op_queue_access::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/op_queue.hpp, строка 51 · function

```
Operation * & boost::asio::detail::op_queue_access::front(op_queue<Operation> & q)
```

Границы Ctags · строки 51–54

```
53 Возвращает q.front_
```

<a id="sym-1614927"></a>

## boost::asio::detail::op_queue_access::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/op_queue.hpp, строка 57 · function

```
Operation * & boost::asio::detail::op_queue_access::back(op_queue<Operation> & q)
```

Границы Ctags · строки 57–60

```
59 Возвращает q.back_
```

<a id="sym-1614928"></a>

## boost::asio::detail::op_queue::op_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/op_queue.hpp, строка 69 · function

```
boost::asio::detail::op_queue::op_queue()
```

AST · строки 69–73

```
70 Инициализирует — : front_(0), back_(0)
72 Пустое тело функции.
```

<a id="sym-1614929"></a>

## boost::asio::detail::op_queue::~op_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/op_queue.hpp, строка 76 · function

```
boost::asio::detail::op_queue::~op_queue()
```

AST · строки 76–83

```
78 Цикл с условием — while (Operation* op = front_)
80   Вызывает pop()
81   Вызывает op_queue_access::destroy(op)
```

<a id="sym-1614930"></a>

## boost::asio::detail::op_queue::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/op_queue.hpp, строка 86 · function

```
Operation * boost::asio::detail::op_queue::front()
```

AST · строки 86–89

```
88 Возвращает front_
```

<a id="sym-1614931"></a>

## boost::asio::detail::op_queue::pop

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/op_queue.hpp, строка 92 · function

```
void boost::asio::detail::op_queue::pop()
```

AST · строки 92–102

```
94 Если (front_)
96   Объявляет — Operation* tmp = front_;
97   Записывает в front_ значение op_queue_access::next(front_)
98   Если (front_ == 0)
99     Записывает в back_ значение 0
100   Вызывает op_queue_access::next(tmp, static_cast<Operation*>(0))
```

<a id="sym-1614932"></a>

## boost::asio::detail::op_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/op_queue.hpp, строка 105 · function

```
void boost::asio::detail::op_queue::push(Operation * h)
```

AST · строки 105–117

```
107 Вызывает op_queue_access::next(h, static_cast<Operation*>(0))
108 Если (back_)
110   Вызывает op_queue_access::next(back_, h)
111   Записывает в back_ значение h
113 Иначе
115   Записывает в front_ значение back_ = h
```

<a id="sym-1614933"></a>

## boost::asio::detail::op_queue::push

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/op_queue.hpp, строка 122 · function

```
void boost::asio::detail::op_queue::push(op_queue<OtherOperation> & q)
```

AST · строки 122–134

```
124 Если (Operation* other_front = op_queue_access::front(q))
126   Если (back_)
127     Вызывает op_queue_access::next(back_, other_front)
128   Иначе
129     Записывает в front_ значение other_front
130   Записывает в back_ значение op_queue_access::back(q)
131   Вложенное определение — op_queue_access::front(q) = 0;
132   Вложенное определение — op_queue_access::back(q) = 0;
```

<a id="sym-1614934"></a>

## boost::asio::detail::op_queue::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/op_queue.hpp, строка 137 · function

```
bool boost::asio::detail::op_queue::empty() const
```

Результат определяет оператор == для левого операнда front_ и правого операнда 0.

AST · строки 137–140

```
139 Возвращает front_ == 0
```

<a id="sym-1614935"></a>

## boost::asio::detail::op_queue::is_enqueued

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/op_queue.hpp, строка 143 · function

```
bool boost::asio::detail::op_queue::is_enqueued(Operation * o) const
```

AST · строки 143–146

```
145 Возвращает op_queue_access::next(o) != 0 || back_ == o
```

<a id="sym-1614936"></a>

## boost::asio::detail::pipe_select_interrupter::pipe_select_interrupter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/pipe_select_interrupter.hpp, строка 36 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::pipe_select_interrupter::pipe_select_interrupter()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1614937"></a>

## boost::asio::detail::pipe_select_interrupter::~pipe_select_interrupter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/pipe_select_interrupter.hpp, строка 39 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::pipe_select_interrupter::~pipe_select_interrupter()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-1614938"></a>

## boost::asio::detail::pipe_select_interrupter::recreate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/pipe_select_interrupter.hpp, строка 42 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::pipe_select_interrupter::recreate()
```

Комментарий исходника

```
Recreate the interrupter's descriptors. Used after a fork.
```

<a id="sym-1614939"></a>

## boost::asio::detail::pipe_select_interrupter::interrupt

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/pipe_select_interrupter.hpp, строка 45 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::pipe_select_interrupter::interrupt()
```

Комментарий исходника

```
Interrupt the select call.
```

<a id="sym-1614940"></a>

## boost::asio::detail::pipe_select_interrupter::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/pipe_select_interrupter.hpp, строка 48 · prototype

```
BOOST_ASIO_DECL bool boost::asio::detail::pipe_select_interrupter::reset()
```

Комментарий исходника

```
Reset the select interrupter. Returns true if the reset was successful.
```

<a id="sym-1614941"></a>

## boost::asio::detail::pipe_select_interrupter::read_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/pipe_select_interrupter.hpp, строка 51 · function

```
int boost::asio::detail::pipe_select_interrupter::read_descriptor() const
```

AST · строки 51–54

```
53 Возвращает read_descriptor_
```

<a id="sym-1614942"></a>

## boost::asio::detail::pipe_select_interrupter::open_descriptors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/pipe_select_interrupter.hpp, строка 58 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::pipe_select_interrupter::open_descriptors()
```

Комментарий исходника

```
Open the descriptors. Throws on error.
```

<a id="sym-1614943"></a>

## boost::asio::detail::pipe_select_interrupter::close_descriptors

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/pipe_select_interrupter.hpp, строка 61 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::pipe_select_interrupter::close_descriptors()
```

Комментарий исходника

```
Close the descriptors.
```

<a id="sym-1614944"></a>

## boost::asio::detail::posix_event::posix_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_event.hpp, строка 38 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::posix_event::posix_event()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1614945"></a>

## boost::asio::detail::posix_event::~posix_event

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_event.hpp, строка 41 · function

```
boost::asio::detail::posix_event::~posix_event()
```

AST · строки 41–44

```
43 Вызывает ::pthread_cond_destroy(&cond_)
```

<a id="sym-1614946"></a>

## boost::asio::detail::posix_event::signal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_event.hpp, строка 48 · function

```
void boost::asio::detail::posix_event::signal(Lock & lock)
```

Передаёт управление this->signal_all с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает this->signal_all(lock)
```

<a id="sym-1614947"></a>

## boost::asio::detail::posix_event::signal_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_event.hpp, строка 55 · function

```
void boost::asio::detail::posix_event::signal_all(Lock & lock)
```

AST · строки 55–61

```
57 Вызывает BOOST_ASIO_ASSERT(lock.locked())
58 Операция — (void)lock
59 Обновляет state_ операцией |= с 1
60 Вызывает ::pthread_cond_broadcast(&cond_)
```

<a id="sym-1614948"></a>

## boost::asio::detail::posix_event::unlock_and_signal_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_event.hpp, строка 65 · function

```
void boost::asio::detail::posix_event::unlock_and_signal_one(Lock & lock)
```

AST · строки 65–73

```
67 Вызывает BOOST_ASIO_ASSERT(lock.locked())
68 Обновляет state_ операцией |= с 1
69 Объявляет — bool have_waiters = (state_ > 1);
70 Вызывает lock.unlock()
71 Если (have_waiters)
72   Вызывает ::pthread_cond_signal(&cond_)
```

<a id="sym-1614949"></a>

## boost::asio::detail::posix_event::unlock_and_signal_one_for_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_event.hpp, строка 77 · function

```
void boost::asio::detail::posix_event::unlock_and_signal_one_for_destruction(Lock & lock)
```

AST · строки 77–85

```
79 Вызывает BOOST_ASIO_ASSERT(lock.locked())
80 Обновляет state_ операцией |= с 1
81 Объявляет — bool have_waiters = (state_ > 1);
82 Если (have_waiters)
83   Вызывает ::pthread_cond_signal(&cond_)
84 Вызывает lock.unlock()
```

<a id="sym-1614950"></a>

## boost::asio::detail::posix_event::maybe_unlock_and_signal_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_event.hpp, строка 89 · function

```
bool boost::asio::detail::posix_event::maybe_unlock_and_signal_one(Lock & lock)
```

AST · строки 89–100

```
91 Вызывает BOOST_ASIO_ASSERT(lock.locked())
92 Обновляет state_ операцией |= с 1
93 Если (state_ > 1)
95   Вызывает lock.unlock()
96   Вызывает ::pthread_cond_signal(&cond_)
97   Возвращает true
99 Возвращает false
```

<a id="sym-1614951"></a>

## boost::asio::detail::posix_event::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_event.hpp, строка 104 · function

```
void boost::asio::detail::posix_event::clear(Lock & lock)
```

AST · строки 104–109

```
106 Вызывает BOOST_ASIO_ASSERT(lock.locked())
107 Операция — (void)lock
108 Обновляет state_ операцией &= с ~std::size_t(1)
```

<a id="sym-1614952"></a>

## boost::asio::detail::posix_event::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_event.hpp, строка 113 · function

```
void boost::asio::detail::posix_event::wait(Lock & lock)
```

AST · строки 113–122

```
115 Вызывает BOOST_ASIO_ASSERT(lock.locked())
116 Цикл с условием — while ((state_ & 1) == 0)
118   Обновляет state_ операцией += с 2
119   Вызывает ::pthread_cond_wait(&cond_, &lock.mutex().mutex_)
120   Обновляет state_ операцией -= с 2
```

<a id="sym-1614953"></a>

## boost::asio::detail::posix_event::wait_for_usec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_event.hpp, строка 126 · function

```
bool boost::asio::detail::posix_event::wait_for_usec(Lock & lock,long usec)
```

AST · строки 126–158

```
128 Вызывает BOOST_ASIO_ASSERT(lock.locked())
129 Если ((state_ & 1) == 0)
131   Обновляет state_ операцией += с 2
132   Объявляет — timespec ts;
133   Ветка препроцессора — #if (defined(__MACH__) && defined(__APPLE__)) \
136     Записывает в ts.tv_sec значение usec / 1000000
137     Записывает в ts.tv_nsec значение (usec % 1000000) * 1000
138     Вызывает ::pthread_cond_timedwait_relative_np( &cond_, &lock.mutex().mutex_, &ts)
140     Ветка препроцессора — #else // (defined(__MACH__) && defined(__APPLE__))
143       Если (::clock_gettime(CLOCK_MONOTONIC, &ts) == 0)
145         Обновляет ts.tv_sec операцией += с usec / 1000000
146         Обновляет ts.tv_nsec операцией += с (usec % 1000000) * 1000
147         Обновляет ts.tv_sec операцией += с ts.tv_nsec / 1000000000
148         Записывает в ts.tv_nsec значение ts.tv_nsec % 1000000000
149         Вызывает ::pthread_cond_timedwait(&cond_, &lock.mutex().mutex_, &ts)
155   Обновляет state_ операцией -= с 2
157 Возвращает (state_ & 1) != 0
```

<a id="sym-1614954"></a>

## boost::asio::detail::posix_fd_set_adapter::posix_fd_set_adapter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_fd_set_adapter.hpp, строка 39 · function

```
boost::asio::detail::posix_fd_set_adapter::posix_fd_set_adapter()
```

AST · строки 39–44

```
40 Инициализирует — : max_descriptor_(invalid_socket)
42 Объявляет — using namespace std;
43 Вызывает FD_ZERO(&fd_set_)
```

<a id="sym-1614955"></a>

## boost::asio::detail::posix_fd_set_adapter::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_fd_set_adapter.hpp, строка 46 · function

```
void boost::asio::detail::posix_fd_set_adapter::reset()
```

AST · строки 46–50

```
48 Объявляет — using namespace std;
49 Вызывает FD_ZERO(&fd_set_)
```

<a id="sym-1614956"></a>

## boost::asio::detail::posix_fd_set_adapter::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_fd_set_adapter.hpp, строка 52 · function

```
bool boost::asio::detail::posix_fd_set_adapter::set(socket_type descriptor)
```

AST · строки 52–62

```
54 Если (descriptor < (socket_type)FD_SETSIZE)
56   Если (max_descriptor_ == invalid_socket || descriptor > max_descriptor_)
57     Записывает в max_descriptor_ значение descriptor
58   Вызывает FD_SET(descriptor, &fd_set_)
59   Возвращает true
61 Возвращает false
```

<a id="sym-1614957"></a>

## boost::asio::detail::posix_fd_set_adapter::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_fd_set_adapter.hpp, строка 64 · function

```
void boost::asio::detail::posix_fd_set_adapter::set(reactor_op_queue<socket_type> & operations,op_queue<operation> & ops)
```

AST · строки 64–76

```
66 Объявляет — reactor_op_queue<socket_type>::iterator i = operations.begin();
67 Цикл с условием — while (i != operations.end())
69   Объявляет — reactor_op_queue<socket_type>::iterator op_iter = i++;
70   Если (!set(op_iter->first))
72     Объявляет — boost::system::error_code ec(error::fd_set_failure);
73     Вызывает operations.cancel_operations(op_iter, ops, ec)
```

<a id="sym-1614958"></a>

## boost::asio::detail::posix_fd_set_adapter::is_set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_fd_set_adapter.hpp, строка 78 · function

```
bool boost::asio::detail::posix_fd_set_adapter::is_set(socket_type descriptor) const
```

AST · строки 78–81

```
80 Возвращает FD_ISSET(descriptor, &fd_set_) != 0
```

<a id="sym-1614959"></a>

## boost::asio::detail::posix_fd_set_adapter::operator fd_set*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_fd_set_adapter.hpp, строка 83 · function

```
boost::asio::detail::posix_fd_set_adapter::operator fd_set*()
```

Применяет унарный оператор & к fd_set_ и возвращает результат.

Границы Ctags · строки 83–86

```
85 Возвращает &fd_set_
```

<a id="sym-1614960"></a>

## boost::asio::detail::posix_fd_set_adapter::max_descriptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_fd_set_adapter.hpp, строка 88 · function

```
socket_type boost::asio::detail::posix_fd_set_adapter::max_descriptor() const
```

AST · строки 88–91

```
90 Возвращает max_descriptor_
```

<a id="sym-1614961"></a>

## boost::asio::detail::posix_fd_set_adapter::perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_fd_set_adapter.hpp, строка 93 · function

```
void boost::asio::detail::posix_fd_set_adapter::perform(reactor_op_queue<socket_type> & operations,op_queue<operation> & ops) const
```

AST · строки 93–103

```
96 Объявляет — reactor_op_queue<socket_type>::iterator i = operations.begin();
97 Цикл с условием — while (i != operations.end())
99   Объявляет — reactor_op_queue<socket_type>::iterator op_iter = i++;
100   Если (is_set(op_iter->first))
101     Вызывает operations.perform_operations(op_iter, ops)
```

<a id="sym-1614962"></a>

## boost::asio::detail::posix_global_impl::do_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_global.hpp, строка 35 · function

```
void boost::asio::detail::posix_global_impl::do_init()
```

AST · строки 35–38

```
37 Записывает в instance_.static_ptr_ значение instance_.ptr_ = new T
```

<a id="sym-1614963"></a>

## boost::asio::detail::posix_global_impl::~posix_global_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_global.hpp, строка 41 · function

```
boost::asio::detail::posix_global_impl::~posix_global_impl()
```

AST · строки 41–44

```
43 Операция — delete static_ptr_
```

<a id="sym-1614964"></a>

## boost::asio::detail::posix_global

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_global.hpp, строка 62 · function

```
T & boost::asio::detail::posix_global()
```

Границы Ctags · строки 62–72

```
64 Объявляет — int result = ::pthread_once( &posix_global_impl<T>::init_once_, &posix_global_impl<T>::do_init);
68 Если (result != 0)
69   Вызывает std::terminate()
71 Возвращает *posix_global_impl<T>::instance_.ptr_
```

<a id="sym-1614965"></a>

## boost::asio::detail::posix_mutex::posix_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_mutex.hpp, строка 41 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::posix_mutex::posix_mutex()
```

Комментарий исходника

```
Constructor.
```

<a id="sym-1614966"></a>

## boost::asio::detail::posix_mutex::~posix_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_mutex.hpp, строка 44 · function

```
boost::asio::detail::posix_mutex::~posix_mutex()
```

AST · строки 44–47

```
46 Вызывает ::pthread_mutex_destroy(&mutex_)
```

<a id="sym-1614967"></a>

## boost::asio::detail::posix_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_mutex.hpp, строка 50 · function

```
bool boost::asio::detail::posix_mutex::try_lock()
```

AST · строки 50–53

```
52 Возвращает ::pthread_mutex_trylock(&mutex_) == 0
```

<a id="sym-1614968"></a>

## boost::asio::detail::posix_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_mutex.hpp, строка 56 · function

```
void boost::asio::detail::posix_mutex::lock()
```

AST · строки 56–59

```
58 Операция — (void)::pthread_mutex_lock(&mutex_)
```

<a id="sym-1614969"></a>

## boost::asio::detail::posix_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_mutex.hpp, строка 62 · function

```
void boost::asio::detail::posix_mutex::unlock()
```

AST · строки 62–65

```
64 Операция — (void)::pthread_mutex_unlock(&mutex_)
```

<a id="sym-1614970"></a>

## boost::asio::detail::posix_serial_port_service::posix_serial_port_service

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 59 · prototype

```
BOOST_ASIO_DECL boost::asio::detail::posix_serial_port_service::posix_serial_port_service(execution_context & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1614971"></a>

## boost::asio::detail::posix_serial_port_service::shutdown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 62 · prototype

```
BOOST_ASIO_DECL void boost::asio::detail::posix_serial_port_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-1614972"></a>

## boost::asio::detail::posix_serial_port_service::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 65 · function

```
void boost::asio::detail::posix_serial_port_service::construct(implementation_type & impl)
```

Передаёт управление descriptor_service_.construct с аргументами impl. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает descriptor_service_.construct(impl)
```

<a id="sym-1614973"></a>

## boost::asio::detail::posix_serial_port_service::move_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 71 · function

```
void boost::asio::detail::posix_serial_port_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

Передаёт управление descriptor_service_.move_construct с аргументами impl, other_impl. Сам вызов записан как отдельная инструкция.

AST · строки 71–75

```
74 Вызывает descriptor_service_.move_construct(impl, other_impl)
```

<a id="sym-1614974"></a>

## boost::asio::detail::posix_serial_port_service::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 78 · function

```
void boost::asio::detail::posix_serial_port_service::move_assign(implementation_type & impl,posix_serial_port_service & other_service,implementation_type & other_impl)
```

Передаёт управление descriptor_service_.move_assign с аргументами impl, other_service.descriptor_service_, other_impl. Сам вызов записан как отдельная инструкция.

AST · строки 78–84

```
82 Вызывает descriptor_service_.move_assign(impl, other_service.descriptor_service_, other_impl)
```

<a id="sym-1614975"></a>

## boost::asio::detail::posix_serial_port_service::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 87 · function

```
void boost::asio::detail::posix_serial_port_service::destroy(implementation_type & impl)
```

Передаёт управление descriptor_service_.destroy с аргументами impl. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает descriptor_service_.destroy(impl)
```

<a id="sym-1614976"></a>

## boost::asio::detail::posix_serial_port_service::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 93 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::posix_serial_port_service::open(implementation_type & impl,const std::string & device,boost::system::error_code & ec)
```

Комментарий исходника

```
Open the serial port using the specified device name.
```

<a id="sym-1614977"></a>

## boost::asio::detail::posix_serial_port_service::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 97 · function

```
boost::system::error_code boost::asio::detail::posix_serial_port_service::assign(implementation_type & impl,const native_handle_type & native_descriptor,boost::system::error_code & ec)
```

Возвращает результат descriptor_service_.assign с аргументами impl, native_descriptor, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–102

```
101 Возвращает descriptor_service_.assign(impl, native_descriptor, ec)
```

<a id="sym-1614978"></a>

## boost::asio::detail::posix_serial_port_service::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 105 · function

```
bool boost::asio::detail::posix_serial_port_service::is_open(const implementation_type & impl) const
```

Возвращает результат descriptor_service_.is_open с аргументами impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает descriptor_service_.is_open(impl)
```

<a id="sym-1614979"></a>

## boost::asio::detail::posix_serial_port_service::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 111 · function

```
boost::system::error_code boost::asio::detail::posix_serial_port_service::close(implementation_type & impl,boost::system::error_code & ec)
```

Возвращает результат descriptor_service_.close с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–115

```
114 Возвращает descriptor_service_.close(impl, ec)
```

<a id="sym-1614980"></a>

## boost::asio::detail::posix_serial_port_service::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 118 · function

```
native_handle_type boost::asio::detail::posix_serial_port_service::native_handle(implementation_type & impl)
```

Возвращает результат descriptor_service_.native_handle с аргументами impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает descriptor_service_.native_handle(impl)
```

<a id="sym-1614981"></a>

## boost::asio::detail::posix_serial_port_service::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 124 · function

```
boost::system::error_code boost::asio::detail::posix_serial_port_service::cancel(implementation_type & impl,boost::system::error_code & ec)
```

Возвращает результат descriptor_service_.cancel с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–128

```
127 Возвращает descriptor_service_.cancel(impl, ec)
```

<a id="sym-1614982"></a>

## boost::asio::detail::posix_serial_port_service::set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 132 · function

```
boost::system::error_code boost::asio::detail::posix_serial_port_service::set_option(implementation_type & impl,const SettableSerialPortOption & option,boost::system::error_code & ec)
```

Возвращает результат do_set_option с аргументами impl, &posix_serial_port_service::store_option<SettableSerialPortOption>, &option, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–138

```
135 Возвращает do_set_option(impl, &posix_serial_port_service::store_option<SettableSerialPortOption>, &option, ec)
```

<a id="sym-1614983"></a>

## boost::asio::detail::posix_serial_port_service::get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 142 · function

```
boost::system::error_code boost::asio::detail::posix_serial_port_service::get_option(const implementation_type & impl,GettableSerialPortOption & option,boost::system::error_code & ec) const
```

Возвращает результат do_get_option с аргументами impl, &posix_serial_port_service::load_option<GettableSerialPortOption>, &option, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–148

```
145 Возвращает do_get_option(impl, &posix_serial_port_service::load_option<GettableSerialPortOption>, &option, ec)
```

<a id="sym-1614984"></a>

## boost::asio::detail::posix_serial_port_service::send_break

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 151 · function

```
boost::system::error_code boost::asio::detail::posix_serial_port_service::send_break(implementation_type & impl,boost::system::error_code & ec)
```

AST · строки 151–158

```
154 Объявляет — int result = ::tcsendbreak(descriptor_service_.native_handle(impl), 0);
155 Вызывает descriptor_ops::get_last_error(ec, result < 0)
156 Вызывает BOOST_ASIO_ERROR_LOCATION(ec)
157 Возвращает ec
```

<a id="sym-1614985"></a>

## boost::asio::detail::posix_serial_port_service::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 162 · function

```
size_t boost::asio::detail::posix_serial_port_service::write_some(implementation_type & impl,const ConstBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат descriptor_service_.write_some с аргументами impl, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–166

```
165 Возвращает descriptor_service_.write_some(impl, buffers, ec)
```

<a id="sym-1614986"></a>

## boost::asio::detail::posix_serial_port_service::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 171 · function

```
void boost::asio::detail::posix_serial_port_service::async_write_some(implementation_type & impl,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление descriptor_service_.async_write_some с аргументами impl, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 171–176

```
175 Вызывает descriptor_service_.async_write_some(impl, buffers, handler, io_ex)
```

<a id="sym-1614987"></a>

## boost::asio::detail::posix_serial_port_service::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 180 · function

```
size_t boost::asio::detail::posix_serial_port_service::read_some(implementation_type & impl,const MutableBufferSequence & buffers,boost::system::error_code & ec)
```

Возвращает результат descriptor_service_.read_some с аргументами impl, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–184

```
183 Возвращает descriptor_service_.read_some(impl, buffers, ec)
```

<a id="sym-1614988"></a>

## boost::asio::detail::posix_serial_port_service::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 190 · function

```
void boost::asio::detail::posix_serial_port_service::async_read_some(implementation_type & impl,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление descriptor_service_.async_read_some с аргументами impl, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 190–195

```
194 Вызывает descriptor_service_.async_read_some(impl, buffers, handler, io_ex)
```

<a id="sym-1614989"></a>

## boost::asio::detail::posix_serial_port_service::store_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 204 · function

```
boost::system::error_code boost::asio::detail::posix_serial_port_service::store_option(const void * option,termios & storage,boost::system::error_code & ec)
```

AST · строки 204–209

```
207 Вызывает static_cast<const SettableSerialPortOption*>(option)->store(storage, ec)
208 Возвращает ec
```

<a id="sym-1614990"></a>

## boost::asio::detail::posix_serial_port_service::do_set_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 212 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::posix_serial_port_service::do_set_option(implementation_type & impl,store_function_type store,const void * option,boost::system::error_code & ec)
```

Комментарий исходника

```
Helper function to set a serial port option.
```

<a id="sym-1614991"></a>

## boost::asio::detail::posix_serial_port_service::load_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 222 · function

```
boost::system::error_code boost::asio::detail::posix_serial_port_service::load_option(void * option,const termios & storage,boost::system::error_code & ec)
```

AST · строки 222–227

```
225 Вызывает static_cast<GettableSerialPortOption*>(option)->load(storage, ec)
226 Возвращает ec
```

<a id="sym-1614992"></a>

## boost::asio::detail::posix_serial_port_service::do_get_option

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_serial_port_service.hpp, строка 230 · prototype

```
BOOST_ASIO_DECL boost::system::error_code boost::asio::detail::posix_serial_port_service::do_get_option(const implementation_type & impl,load_function_type load,void * option,boost::system::error_code & ec) const
```

Комментарий исходника

```
Helper function to get a serial port option.
```

<a id="sym-1614993"></a>

## boost::asio::detail::posix_signal_blocker::posix_signal_blocker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_signal_blocker.hpp, строка 38 · function

```
boost::asio::detail::posix_signal_blocker::posix_signal_blocker()
```

AST · строки 38–44

```
39 Инициализирует — : blocked_(false)
41 Объявляет — sigset_t new_mask;
42 Вызывает sigfillset(&new_mask)
43 Записывает в blocked_ значение (pthread_sigmask(SIG_BLOCK, &new_mask, &old_mask_) == 0)
```

<a id="sym-1614994"></a>

## boost::asio::detail::posix_signal_blocker::~posix_signal_blocker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_signal_blocker.hpp, строка 47 · function

```
boost::asio::detail::posix_signal_blocker::~posix_signal_blocker()
```

AST · строки 47–51

```
49 Если (blocked_)
50   Вызывает pthread_sigmask(SIG_SETMASK, &old_mask_, 0)
```

<a id="sym-1614995"></a>

## boost::asio::detail::posix_signal_blocker::block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_signal_blocker.hpp, строка 54 · function

```
void boost::asio::detail::posix_signal_blocker::block()
```

AST · строки 54–62

```
56 Если (!blocked_)
58   Объявляет — sigset_t new_mask;
59   Вызывает sigfillset(&new_mask)
60   Записывает в blocked_ значение (pthread_sigmask(SIG_BLOCK, &new_mask, &old_mask_) == 0)
```

<a id="sym-1614996"></a>

## boost::asio::detail::posix_signal_blocker::unblock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_signal_blocker.hpp, строка 65 · function

```
void boost::asio::detail::posix_signal_blocker::unblock()
```

AST · строки 65–69

```
67 Если (blocked_)
68   Записывает в blocked_ значение (pthread_sigmask(SIG_SETMASK, &old_mask_, 0) != 0)
```

<a id="sym-1614997"></a>

## boost::asio::detail::posix_static_mutex::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_static_mutex.hpp, строка 36 · function

```
void boost::asio::detail::posix_static_mutex::init()
```

AST · строки 36–39

```
37 Пустое тело функции.
```

<a id="sym-1614998"></a>

## boost::asio::detail::posix_static_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_static_mutex.hpp, строка 42 · function

```
void boost::asio::detail::posix_static_mutex::lock()
```

AST · строки 42–45

```
44 Операция — (void)::pthread_mutex_lock(&mutex_)
```

<a id="sym-1614999"></a>

## boost::asio::detail::posix_static_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_static_mutex.hpp, строка 48 · function

```
void boost::asio::detail::posix_static_mutex::unlock()
```

AST · строки 48–51

```
50 Операция — (void)::pthread_mutex_unlock(&mutex_)
```

<a id="sym-1615000"></a>

## boost::asio::detail::boost_asio_detail_posix_thread_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/asio/detail/posix_thread.hpp, строка 34 · prototype

```
BOOST_ASIO_DECL void * boost::asio::detail::boost_asio_detail_posix_thread_function(void * arg)
```

Реализация для этой записи пока не установлена.

