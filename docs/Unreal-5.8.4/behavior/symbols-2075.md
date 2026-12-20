# Записи 2074001–2075000

[По модулям](README.md) · [Предыдущий том](symbols-2074.md) · [Следующий том](symbols-2076.md)

<a id="sym-2074001"></a>

## asio::detail::io_uring_service::register_io_object

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 191 · function

```
void asio::detail::io_uring_service::register_io_object(io_uring_service::per_io_object_data & io_obj)
```

AST · строки 191–205

```
194 Записывает в io_obj значение allocate_io_object()
196 Объявляет — mutex::scoped_lock io_object_lock(io_obj->mutex_);
198 Записывает в io_obj->service_ значение this
199 Записывает в io_obj->shutdown_ значение false
200 Цикл — for (int i = 0; i < max_ops; ++i)
202   Записывает в io_obj->queues_[i].io_object_ значение io_obj
203   Записывает в io_obj->queues_[i].cancel_requested_ значение false
```

<a id="sym-2074002"></a>

## asio::detail::io_uring_service::register_internal_io_object

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 207 · function

```
void asio::detail::io_uring_service::register_internal_io_object(io_uring_service::per_io_object_data & io_obj,int op_type,io_uring_operation * op)
```

AST · строки 207–238

```
211 Записывает в io_obj значение allocate_io_object()
213 Объявляет — mutex::scoped_lock io_object_lock(io_obj->mutex_);
215 Записывает в io_obj->service_ значение this
216 Записывает в io_obj->shutdown_ значение false
217 Цикл — for (int i = 0; i < max_ops; ++i)
219   Записывает в io_obj->queues_[i].io_object_ значение io_obj
220   Записывает в io_obj->queues_[i].cancel_requested_ значение false
223 Вызывает io_obj->queues_[op_type].op_queue_.push(op)
224 Вызывает io_object_lock.unlock()
225 Объявляет — mutex::scoped_lock lock(mutex_);
226 Если (::io_uring_sqe* sqe = get_sqe())
228   Вызывает op->prepare(sqe)
229   Вызывает ::io_uring_sqe_set_data(sqe, &io_obj->queues_[op_type])
230   Вызывает post_submit_sqes_op(lock)
232 Иначе
234   Объявляет — asio::error_code ec(ENOBUFS, asio::error::get_system_category());
236   Вызывает asio::detail::throw_error(ec, "io_uring_get_sqe")
```

<a id="sym-2074003"></a>

## asio::detail::io_uring_service::register_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 240 · function

```
void asio::detail::io_uring_service::register_buffers(const::iovec * v,unsigned n)
```

AST · строки 240–249

```
242 Объявляет — int result = ::io_uring_register_buffers(&ring_, v, n);
243 Если (result < 0)
245   Объявляет — asio::error_code ec(-result, asio::error::get_system_category());
247   Вызывает asio::detail::throw_error(ec, "io_uring_register_buffers")
```

<a id="sym-2074004"></a>

## asio::detail::io_uring_service::unregister_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 251 · function

```
void asio::detail::io_uring_service::unregister_buffers()
```

AST · строки 251–254

```
253 Операция — (void)::io_uring_unregister_buffers(&ring_)
```

<a id="sym-2074005"></a>

## asio::detail::io_uring_service::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 256 · function

```
void asio::detail::io_uring_service::start_op(int op_type,io_uring_service::per_io_object_data & io_obj,io_uring_operation * op,bool is_continuation)
```

AST · строки 256–308

```
260 Если (!io_obj)
262   Записывает в op->ec_ значение asio::error::bad_descriptor
263   Вызывает post_immediate_completion(op, is_continuation)
264   Завершает вызов без значения
267 Объявляет — mutex::scoped_lock io_object_lock(io_obj->mutex_);
269 Если (io_obj->shutdown_)
271   Вызывает io_object_lock.unlock()
272   Вызывает post_immediate_completion(op, is_continuation)
273   Завершает вызов без значения
276 Если (io_obj->queues_[op_type].op_queue_.empty())
278   Если (op->perform(false))
280     Вызывает io_object_lock.unlock()
281     Вызывает scheduler_.post_immediate_completion(op, is_continuation)
283   Иначе
285     Вызывает io_obj->queues_[op_type].op_queue_.push(op)
286     Вызывает io_object_lock.unlock()
287     Объявляет — mutex::scoped_lock lock(mutex_);
288     Если (::io_uring_sqe* sqe = get_sqe())
290       Вызывает op->prepare(sqe)
291       Вызывает ::io_uring_sqe_set_data(sqe, &io_obj->queues_[op_type])
292       Вызывает scheduler_.work_started()
293       Вызывает post_submit_sqes_op(lock)
295     Иначе
297       Вызывает lock.unlock()
298       Вызывает io_obj->queues_[op_type].set_result(-ENOBUFS)
299       Вызывает post_immediate_completion(&io_obj->queues_[op_type], is_continuation)
303 Иначе
305   Вызывает io_obj->queues_[op_type].op_queue_.push(op)
306   Вызывает scheduler_.work_started()
```

<a id="sym-2074006"></a>

## asio::detail::io_uring_service::cancel_ops

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 310 · function

```
void asio::detail::io_uring_service::cancel_ops(io_uring_service::per_io_object_data & io_obj)
```

AST · строки 310–320

```
312 Если (!io_obj)
313   Завершает вызов без значения
315 Объявляет — mutex::scoped_lock io_object_lock(io_obj->mutex_);
316 Объявляет — op_queue<operation> ops;
317 Вызывает do_cancel_ops(io_obj, ops)
318 Вызывает io_object_lock.unlock()
319 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2074007"></a>

## asio::detail::io_uring_service::cancel_ops_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 322 · function

```
void asio::detail::io_uring_service::cancel_ops_by_key(io_uring_service::per_io_object_data & io_obj,int op_type,void * cancellation_key)
```

AST · строки 322–368

```
326 Если (!io_obj)
327   Завершает вызов без значения
329 Объявляет — mutex::scoped_lock io_object_lock(io_obj->mutex_);
331 Объявляет — bool first = true;
332 Объявляет — op_queue<operation> ops;
333 Объявляет — op_queue<io_uring_operation> other_ops;
334 Цикл с условием — while (io_uring_operation* op = io_obj->queues_[op_type].op_queue_.front())
336   Вызывает io_obj->queues_[op_type].op_queue_.pop()
337   Если (op->cancellation_key_ == cancellation_key)
339     Если (first)
341       Вызывает other_ops.push(op)
342       Если (!io_obj->queues_[op_type].cancel_requested_)
344         Записывает в io_obj->queues_[op_type].cancel_requested_ значение true
345         Объявляет — mutex::scoped_lock lock(mutex_);
346         Если (::io_uring_sqe* sqe = get_sqe())
348           Вызывает ::io_uring_prep_cancel(sqe, &io_obj->queues_[op_type], 0)
349           Вызывает submit_sqes()
353     Иначе
355       Записывает в op->ec_ значение asio::error::operation_aborted
356       Вызывает ops.push(op)
359   Иначе
360     Вызывает other_ops.push(op)
361   Записывает в first значение false
363 Вызывает io_obj->queues_[op_type].op_queue_.push(other_ops)
365 Вызывает io_object_lock.unlock()
367 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2074008"></a>

## asio::detail::io_uring_service::deregister_io_object

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 370 · function

```
void asio::detail::io_uring_service::deregister_io_object(io_uring_service::per_io_object_data & io_obj)
```

AST · строки 370–402

```
373 Если (!io_obj)
374   Завершает вызов без значения
376 Объявляет — mutex::scoped_lock io_object_lock(io_obj->mutex_);
377 Если (!io_obj->shutdown_)
379   Объявляет — op_queue<operation> ops;
380   Объявляет — bool pending_cancelled_ops = do_cancel_ops(io_obj, ops);
381   Записывает в io_obj->shutdown_ значение true
382   Вызывает io_object_lock.unlock()
383   Вызывает scheduler_.post_deferred_completions(ops)
384   Если (pending_cancelled_ops)
388     Записывает в io_obj значение 0
390   Иначе
396 Иначе
400   Записывает в io_obj значение 0
```

<a id="sym-2074009"></a>

## asio::detail::io_uring_service::cleanup_io_object

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 404 · function

```
void asio::detail::io_uring_service::cleanup_io_object(io_uring_service::per_io_object_data & io_obj)
```

AST · строки 404–412

```
407 Если (io_obj)
409   Вызывает free_io_object(io_obj)
410   Записывает в io_obj значение 0
```

<a id="sym-2074010"></a>

## asio::detail::io_uring_service::run

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 414 · function

```
void asio::detail::io_uring_service::run(long usec,op_queue<operation> & ops)
```

AST · строки 414–510

```
416 Объявляет — __kernel_timespec ts;
417 Объявляет — int local_ops = 0;
419 Если (usec > 0)
421   Записывает в ts.tv_sec значение usec / 1000000
422   Записывает в ts.tv_nsec значение (usec % 1000000) * 1000
423   Объявляет — mutex::scoped_lock lock(mutex_);
424   Если (::io_uring_sqe* sqe = get_sqe())
426     Операция — ++local_ops
427     Вызывает ::io_uring_prep_timeout(sqe, &ts, 0, 0)
428     Вызывает ::io_uring_sqe_set_data(sqe, &ts)
429     Вызывает submit_sqes()
433 Объявляет — ::io_uring_cqe* cqe = 0;
434 Объявляет — int result = (usec == 0) ? ::io_uring_peek_cqe(&ring_, &cqe) : ::io_uring_wait_cqe(&ring_, &cqe);
438 Если (local_ops > 0)
440   Если (result != 0 || ::io_uring_cqe_get_data(cqe) != &ts)
442     Объявляет — mutex::scoped_lock lock(mutex_);
443     Если (::io_uring_sqe* sqe = get_sqe())
445       Операция — ++local_ops
446       Вызывает ::io_uring_prep_timeout_remove(sqe, reinterpret_cast<__u64>(&ts), 0)
447       Вызывает ::io_uring_sqe_set_data(sqe, &ts)
448       Вызывает submit_sqes()
453 Объявляет — bool check_timers = false;
454 Объявляет — int count = 0;
455 Цикл с условием — while (result == 0 || local_ops > 0)
457   Если (result == 0)
459     Если (void* ptr = ::io_uring_cqe_get_data(cqe))
461       Если (ptr == this)
465       Иначе
465         Если (ptr == &timer_queues_)
467           Записывает в check_timers значение true
469         Иначе
469           Если (ptr == &timeout_)
471             Записывает в check_timers значение true
472             Записывает в timeout_.tv_sec значение 0
473             Записывает в timeout_.tv_nsec значение 0
475           Иначе
475             Если (ptr == &ts)
477               Операция — --local_ops
479             Иначе
481               Объявляет — io_queue* io_q = static_cast<io_queue*>(ptr);
482               Вызывает io_q->set_result(cqe->res)
483               Вызывает ops.push(io_q)
486     Вызывает ::io_uring_cqe_seen(&ring_, cqe)
487     Операция — ++count
489   Записывает в result значение (count < complete_batch_size || local_ops > 0) ? ::io_uring_peek_cqe(&ring_, &cqe) : -EAGAIN
493 Вызывает decrement(outstanding_work_, count)
495 Если (check_timers)
497   Объявляет — mutex::scoped_lock lock(mutex_);
498   Вызывает timer_queues_.get_ready_timers(ops)
499   Если (timeout_.tv_sec == 0 && timeout_.tv_nsec == 0)
501     Записывает в timeout_ значение get_timeout()
502     Если (::io_uring_sqe* sqe = get_sqe())
504       Вызывает ::io_uring_prep_timeout(sqe, &timeout_, 0, 0)
505       Вызывает ::io_uring_sqe_set_data(sqe, &timeout_)
506       Вызывает push_submit_sqes_op(ops)
```

<a id="sym-2074011"></a>

## asio::detail::io_uring_service::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 512 · function

```
void asio::detail::io_uring_service::interrupt()
```

AST · строки 512–521

```
514 Объявляет — mutex::scoped_lock lock(mutex_);
515 Если (::io_uring_sqe* sqe = get_sqe())
517   Вызывает ::io_uring_prep_nop(sqe)
518   Вызывает ::io_uring_sqe_set_data(sqe, this)
520 Вызывает submit_sqes()
```

<a id="sym-2074012"></a>

## asio::detail::io_uring_service::init_ring

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 523 · function

```
void asio::detail::io_uring_service::init_ring()
```

AST · строки 523–554

```
525 Объявляет — int result = ::io_uring_queue_init(ring_size, &ring_, 0);
526 Если (result < 0)
528   Записывает в ring_.ring_fd значение -1
529   Объявляет — asio::error_code ec(-result, asio::error::get_system_category());
531   Вызывает asio::detail::throw_error(ec, "io_uring_queue_init")
534 Ветка препроцессора — #if !defined(ASIO_HAS_IO_URING_AS_DEFAULT)
535   Записывает в event_fd_ значение ::eventfd(0, EFD_CLOEXEC | EFD_NONBLOCK)
536   Если (event_fd_ < 0)
538     Объявляет — asio::error_code ec(-result, asio::error::get_system_category());
540     Вызывает ::io_uring_queue_exit(&ring_)
541     Вызывает asio::detail::throw_error(ec, "eventfd")
544   Записывает в result значение ::io_uring_register_eventfd(&ring_, event_fd_)
545   Если (result < 0)
547     Вызывает ::close(event_fd_)
548     Вызывает ::io_uring_queue_exit(&ring_)
549     Объявляет — asio::error_code ec(-result, asio::error::get_system_category());
551     Вызывает asio::detail::throw_error(ec, "io_uring_queue_init")
```

<a id="sym-2074013"></a>

## asio::detail::io_uring_service::event_fd_read_op::event_fd_read_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 561 · function

```
asio::detail::io_uring_service::event_fd_read_op::event_fd_read_op(io_uring_service * s)
```

AST · строки 561–566

```
562 Инициализирует — : reactor_op(asio::error_code(), &event_fd_read_op::do_perform, event_fd_read_op::do_complete), service_(s)
565 Пустое тело функции.
```

<a id="sym-2074014"></a>

## asio::detail::io_uring_service::event_fd_read_op::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 568 · function

```
status asio::detail::io_uring_service::event_fd_read_op::do_perform(reactor_op * base)
```

AST · строки 568–589

```
570 Объявляет — event_fd_read_op* o(static_cast<event_fd_read_op*>(base));
572 Цикл — for (;;)
575   Объявляет — uint64_t counter(0);
576   Записывает в errno значение 0
577   Объявляет — int bytes_read = ::read(o->service_->event_fd_, &counter, sizeof(uint64_t));
579   Если (bytes_read < 0 && errno == EINTR)
580     Переходит к следующей итерации — continue;
581   Выходит из ближайшего цикла или switch — break;
584 Объявляет — op_queue<operation> ops;
585 Вызывает o->service_->run(0, ops)
586 Вызывает o->service_->scheduler_.post_deferred_completions(ops)
588 Возвращает not_done
```

<a id="sym-2074015"></a>

## asio::detail::io_uring_service::event_fd_read_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 591 · function

```
void asio::detail::io_uring_service::event_fd_read_op::do_complete(void *,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 591–597

```
595 Объявляет — event_fd_read_op* o(static_cast<event_fd_read_op*>(base));
596 Операция — delete o
```

<a id="sym-2074016"></a>

## asio::detail::io_uring_service::register_with_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 604 · function

```
void asio::detail::io_uring_service::register_with_reactor()
```

AST · строки 604–610

```
606 Ветка препроцессора — #if !defined(ASIO_HAS_IO_URING_AS_DEFAULT)
607   Вызывает reactor_.register_internal_descriptor(reactor::read_op, event_fd_, reactor_data_, new event_fd_read_op(this))
```

<a id="sym-2074017"></a>

## asio::detail::io_uring_service::allocate_io_object

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 612 · function

```
io_uring_service::io_object * asio::detail::io_uring_service::allocate_io_object()
```

AST · строки 612–618

```
614 Объявляет — mutex::scoped_lock registration_lock(registration_mutex_);
615 Возвращает registered_io_objects_.alloc( ASIO_CONCURRENCY_HINT_IS_LOCKING( REACTOR_IO, scheduler_.concurrency_hint()))
```

<a id="sym-2074018"></a>

## asio::detail::io_uring_service::free_io_object

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 620 · function

```
void asio::detail::io_uring_service::free_io_object(io_uring_service::io_object * io_obj)
```

AST · строки 620–624

```
622 Объявляет — mutex::scoped_lock registration_lock(registration_mutex_);
623 Вызывает registered_io_objects_.free(io_obj)
```

<a id="sym-2074019"></a>

## asio::detail::io_uring_service::do_cancel_ops

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 626 · function

```
bool asio::detail::io_uring_service::do_cancel_ops(per_io_object_data & io_obj,op_queue<operation> & ops)
```

AST · строки 626–664

```
629 Объявляет — bool cancel_op = false;
631 Цикл — for (int i = 0; i < max_ops; ++i)
633   Если (io_uring_operation* first_op = io_obj->queues_[i].op_queue_.front())
635     Записывает в cancel_op значение true
636     Вызывает io_obj->queues_[i].op_queue_.pop()
637     Цикл с условием — while (io_uring_operation* op = io_obj->queues_[i].op_queue_.front())
639       Записывает в op->ec_ значение asio::error::operation_aborted
640       Вызывает io_obj->queues_[i].op_queue_.pop()
641       Вызывает ops.push(op)
643     Вызывает io_obj->queues_[i].op_queue_.push(first_op)
647 Если (cancel_op)
649   Объявляет — mutex::scoped_lock lock(mutex_);
650   Цикл — for (int i = 0; i < max_ops; ++i)
652     Если (!io_obj->queues_[i].op_queue_.empty() && !io_obj->queues_[i].cancel_requested_)
655       Записывает в io_obj->queues_[i].cancel_requested_ значение true
656       Если (::io_uring_sqe* sqe = get_sqe())
657         Вызывает ::io_uring_prep_cancel(sqe, &io_obj->queues_[i], 0)
660   Вызывает submit_sqes()
663 Возвращает cancel_op
```

<a id="sym-2074020"></a>

## asio::detail::io_uring_service::do_add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 666 · function

```
void asio::detail::io_uring_service::do_add_timer_queue(timer_queue_base & queue)
```

AST · строки 666–670

```
668 Объявляет — mutex::scoped_lock lock(mutex_);
669 Вызывает timer_queues_.insert(&queue)
```

<a id="sym-2074021"></a>

## asio::detail::io_uring_service::do_remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 672 · function

```
void asio::detail::io_uring_service::do_remove_timer_queue(timer_queue_base & queue)
```

AST · строки 672–676

```
674 Объявляет — mutex::scoped_lock lock(mutex_);
675 Вызывает timer_queues_.erase(&queue)
```

<a id="sym-2074022"></a>

## asio::detail::io_uring_service::update_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 678 · function

```
void asio::detail::io_uring_service::update_timeout()
```

AST · строки 678–685

```
680 Если (::io_uring_sqe* sqe = get_sqe())
682   Вызывает ::io_uring_prep_timeout_remove(sqe, reinterpret_cast<__u64>(&timeout_), 0)
683   Вызывает ::io_uring_sqe_set_data(sqe, &timer_queues_)
```

<a id="sym-2074023"></a>

## asio::detail::io_uring_service::get_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 687 · function

```
__kernel_timespec asio::detail::io_uring_service::get_timeout() const
```

AST · строки 687–694

```
689 Объявляет — __kernel_timespec ts;
690 Объявляет — long usec = timer_queues_.wait_duration_usec(5 * 60 * 1000 * 1000);
691 Записывает в ts.tv_sec значение usec / 1000000
692 Записывает в ts.tv_nsec значение usec ? (usec % 1000000) * 1000 : 1
693 Возвращает ts
```

<a id="sym-2074024"></a>

## asio::detail::io_uring_service::get_sqe

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 696 · function

```
::io_uring_sqe * asio::detail::io_uring_service::get_sqe()
```

AST · строки 696–710

```
698 Объявляет — ::io_uring_sqe* sqe = ::io_uring_get_sqe(&ring_);
699 Если (!sqe)
701   Вызывает submit_sqes()
702   Записывает в sqe значение ::io_uring_get_sqe(&ring_)
704 Если (sqe)
706   Вызывает ::io_uring_sqe_set_data(sqe, 0)
707   Операция — ++pending_sqes_
709 Возвращает sqe
```

<a id="sym-2074025"></a>

## asio::detail::io_uring_service::submit_sqes

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 712 · function

```
void asio::detail::io_uring_service::submit_sqes()
```

AST · строки 712–723

```
714 Если (pending_sqes_ != 0)
716   Объявляет — int result = ::io_uring_submit(&ring_);
717   Если (result > 0)
719     Обновляет pending_sqes_ операцией -= с result
720     Вызывает increment(outstanding_work_, result)
```

<a id="sym-2074026"></a>

## asio::detail::io_uring_service::post_submit_sqes_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 725 · function

```
void asio::detail::io_uring_service::post_submit_sqes_op(mutex::scoped_lock & lock)
```

AST · строки 725–737

```
727 Если (pending_sqes_ >= submit_batch_size)
729   Вызывает submit_sqes()
731 Иначе
731   Если (pending_sqes_ != 0 && !pending_submit_sqes_op_)
733     Записывает в pending_submit_sqes_op_ значение true
734     Вызывает lock.unlock()
735     Вызывает scheduler_.post_immediate_completion(&submit_sqes_op_, false)
```

<a id="sym-2074027"></a>

## asio::detail::io_uring_service::push_submit_sqes_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 739 · function

```
void asio::detail::io_uring_service::push_submit_sqes_op(op_queue<operation> & ops)
```

AST · строки 739–747

```
741 Если (pending_sqes_ != 0 && !pending_submit_sqes_op_)
743   Записывает в pending_submit_sqes_op_ значение true
744   Вызывает ops.push(&submit_sqes_op_)
745   Вызывает scheduler_.compensating_work_started()
```

<a id="sym-2074028"></a>

## asio::detail::io_uring_service::submit_sqes_op::submit_sqes_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 749 · function

```
asio::detail::io_uring_service::submit_sqes_op::submit_sqes_op(io_uring_service * s)
```

Границы Ctags · строки 749–753

```
752 Пустое тело функции.
```

<a id="sym-2074029"></a>

## asio::detail::io_uring_service::submit_sqes_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 755 · function

```
void asio::detail::io_uring_service::submit_sqes_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

Границы Ctags · строки 755–768

```
758 Если (owner)
760   Объявляет — submit_sqes_op* o = static_cast<submit_sqes_op*>(base);
761   Объявляет — mutex::scoped_lock lock(o->service_->mutex_);
762   Вызывает o->service_->submit_sqes()
763   Если (o->service_->pending_sqes_ != 0)
764     Вызывает o->service_->scheduler_.post_immediate_completion(o, true)
765   Иначе
766     Записывает в o->service_->pending_submit_sqes_op_ значение false
```

<a id="sym-2074030"></a>

## asio::detail::io_uring_service::io_queue::io_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 770 · function

```
asio::detail::io_uring_service::io_queue::io_queue()
```

Границы Ctags · строки 770–773

```
772 Пустое тело функции.
```

<a id="sym-2074031"></a>

## asio::detail::io_uring_service::perform_io_cleanup_on_block_exit::perform_io_cleanup_on_block_exit

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 777 · function

```
asio::detail::io_uring_service::perform_io_cleanup_on_block_exit::perform_io_cleanup_on_block_exit(io_uring_service * s)
```

AST · строки 777–780

```
778 Инициализирует — : service_(s), io_object_to_free_(0), first_op_(0)
779 Пустое тело функции.
```

<a id="sym-2074032"></a>

## asio::detail::io_uring_service::perform_io_cleanup_on_block_exit::~perform_io_cleanup_on_block_exit

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 782 · function

```
asio::detail::io_uring_service::perform_io_cleanup_on_block_exit::~perform_io_cleanup_on_block_exit()
```

AST · строки 782–807

```
784 Если (io_object_to_free_)
786   Объявляет — mutex::scoped_lock lock(service_->mutex_);
787   Вызывает service_->free_io_object(io_object_to_free_)
790 Если (first_op_)
793   Если (!ops_.empty())
794     Вызывает service_->scheduler_.post_deferred_completions(ops_)
800 Иначе
805   Вызывает service_->scheduler_.compensating_work_started()
```

<a id="sym-2074033"></a>

## asio::detail::io_uring_service::io_queue::perform_io

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 815 · function

```
operation * asio::detail::io_uring_service::io_queue::perform_io(int result)
```

Границы Ctags · строки 815–886

```
817 Объявляет — perform_io_cleanup_on_block_exit io_cleanup(io_object_->service_);
818 Объявляет — mutex::scoped_lock io_object_lock(io_object_->mutex_);
820 Если (result != -ECANCELED || cancel_requested_)
822   Если (io_uring_operation* op = op_queue_.front())
824     Если (result < 0)
826       Вызывает op->ec_.assign(-result, asio::error::get_system_category())
827       Записывает в op->bytes_transferred_ значение 0
829     Иначе
831       Вызывает op->ec_.assign(0, op->ec_.category())
832       Записывает в op->bytes_transferred_ значение static_cast<std::size_t>(result)
836   Цикл с условием — while (io_uring_operation* op = op_queue_.front())
838     Если (op->perform(io_cleanup.ops_.empty()))
840       Вызывает op_queue_.pop()
841       Вызывает io_cleanup.ops_.push(op)
843     Иначе
844       Выходит из ближайшего цикла или switch — break;
848 Записывает в cancel_requested_ значение false
850 Если (!op_queue_.empty())
852   Объявляет — io_uring_service* service = io_object_->service_;
853   Объявляет — mutex::scoped_lock lock(service->mutex_);
854   Если (::io_uring_sqe* sqe = service->get_sqe())
856     Вызывает op_queue_.front()->prepare(sqe)
857     Вызывает ::io_uring_sqe_set_data(sqe, this)
858     Вызывает service->post_submit_sqes_op(lock)
860   Иначе
862     Вызывает lock.unlock()
863     Цикл с условием — while (io_uring_operation* op = op_queue_.front())
865       Записывает в op->ec_ значение asio::error::no_buffer_space
866       Вызывает op_queue_.pop()
867       Вызывает io_cleanup.ops_.push(op)
873 Если (io_object_->shutdown_)
875   Записывает в io_cleanup.io_object_to_free_ значение io_object_
876   Цикл — for (int i = 0; i < max_ops; ++i)
877     Если (!io_object_->queues_[i].op_queue_.empty())
878       Записывает в io_cleanup.io_object_to_free_ значение 0
883 Записывает в io_cleanup.first_op_ значение io_cleanup.ops_.front()
884 Вызывает io_cleanup.ops_.pop()
885 Возвращает io_cleanup.first_op_
```

<a id="sym-2074034"></a>

## asio::detail::io_uring_service::io_queue::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 888 · function

```
void asio::detail::io_uring_service::io_queue::do_complete(void * owner,operation * base,const asio::error_code & ec,std::size_t bytes_transferred)
```

Границы Ctags · строки 888–900

```
891 Если (owner)
893   Объявляет — io_queue* io_q = static_cast<io_queue*>(base);
894   Объявляет — int result = static_cast<int>(bytes_transferred);
895   Если (operation* op = io_q->perform_io(result))
897     Вызывает op->complete(owner, ec, 0)
```

<a id="sym-2074035"></a>

## asio::detail::io_uring_service::io_object::io_object

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_service.ipp, строка 902 · function

```
asio::detail::io_uring_service::io_object::io_object(bool locking)
```

Границы Ctags · строки 902–905

```
904 Пустое тело функции.
```

<a id="sym-2074036"></a>

## asio::detail::io_uring_socket_service_base::io_uring_socket_service_base

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_socket_service_base.ipp, строка 29 · function

```
asio::detail::io_uring_socket_service_base::io_uring_socket_service_base(execution_context & context)
```

AST · строки 29–34

```
31 Инициализирует — : io_uring_service_(asio::use_service<io_uring_service>(context))
33 Вызывает io_uring_service_.init_task()
```

<a id="sym-2074037"></a>

## asio::detail::io_uring_socket_service_base::base_shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_socket_service_base.ipp, строка 36 · function

```
void asio::detail::io_uring_socket_service_base::base_shutdown()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-2074038"></a>

## asio::detail::io_uring_socket_service_base::construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_socket_service_base.ipp, строка 40 · function

```
void asio::detail::io_uring_socket_service_base::construct(io_uring_socket_service_base::base_implementation_type & impl)
```

AST · строки 40–46

```
43 Записывает в impl.socket_ значение invalid_socket
44 Записывает в impl.state_ значение 0
45 Записывает в impl.io_object_data_ значение 0
```

<a id="sym-2074039"></a>

## asio::detail::io_uring_socket_service_base::base_move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_socket_service_base.ipp, строка 48 · function

```
void asio::detail::io_uring_socket_service_base::base_move_construct(io_uring_socket_service_base::base_implementation_type & impl,io_uring_socket_service_base::base_implementation_type & other_impl)
```

AST · строки 48–61

```
53 Записывает в impl.socket_ значение other_impl.socket_
54 Записывает в other_impl.socket_ значение invalid_socket
56 Записывает в impl.state_ значение other_impl.state_
57 Записывает в other_impl.state_ значение 0
59 Записывает в impl.io_object_data_ значение other_impl.io_object_data_
60 Записывает в other_impl.io_object_data_ значение 0
```

<a id="sym-2074040"></a>

## asio::detail::io_uring_socket_service_base::base_move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_socket_service_base.ipp, строка 63 · function

```
void asio::detail::io_uring_socket_service_base::base_move_assign(io_uring_socket_service_base::base_implementation_type & impl,io_uring_socket_service_base &,io_uring_socket_service_base::base_implementation_type & other_impl)
```

AST · строки 63–78

```
68 Вызывает destroy(impl)
70 Записывает в impl.socket_ значение other_impl.socket_
71 Записывает в other_impl.socket_ значение invalid_socket
73 Записывает в impl.state_ значение other_impl.state_
74 Записывает в other_impl.state_ значение 0
76 Записывает в impl.io_object_data_ значение other_impl.io_object_data_
77 Записывает в other_impl.io_object_data_ значение 0
```

<a id="sym-2074041"></a>

## asio::detail::io_uring_socket_service_base::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_socket_service_base.ipp, строка 80 · function

```
void asio::detail::io_uring_socket_service_base::destroy(io_uring_socket_service_base::base_implementation_type & impl)
```

AST · строки 80–93

```
83 Если (impl.socket_ != invalid_socket)
85   Вызывает ASIO_HANDLER_OPERATION((io_uring_service_.context(), "socket", &impl, impl.socket_, "close"))
88   Вызывает io_uring_service_.deregister_io_object(impl.io_object_data_)
89   Объявляет — asio::error_code ignored_ec;
90   Вызывает socket_ops::close(impl.socket_, impl.state_, true, ignored_ec)
91   Вызывает io_uring_service_.cleanup_io_object(impl.io_object_data_)
```

<a id="sym-2074042"></a>

## asio::detail::io_uring_socket_service_base::close

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_socket_service_base.ipp, строка 95 · function

```
asio::error_code asio::detail::io_uring_socket_service_base::close(io_uring_socket_service_base::base_implementation_type & impl,asio::error_code & ec)
```

AST · строки 95–121

```
99 Если (is_open(impl))
101   Вызывает ASIO_HANDLER_OPERATION((io_uring_service_.context(), "socket", &impl, impl.socket_, "close"))
104   Вызывает io_uring_service_.deregister_io_object(impl.io_object_data_)
105   Вызывает socket_ops::close(impl.socket_, impl.state_, false, ec)
106   Вызывает io_uring_service_.cleanup_io_object(impl.io_object_data_)
108 Иначе
110   Записывает в ec значение success_ec_
118 Вызывает construct(impl)
120 Возвращает ec
```

<a id="sym-2074043"></a>

## asio::detail::io_uring_socket_service_base::release

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_socket_service_base.ipp, строка 123 · function

```
socket_type asio::detail::io_uring_socket_service_base::release(io_uring_socket_service_base::base_implementation_type & impl,asio::error_code & ec)
```

AST · строки 123–142

```
127 Если (!is_open(impl))
129   Записывает в ec значение asio::error::bad_descriptor
130   Возвращает invalid_socket
133 Вызывает ASIO_HANDLER_OPERATION((io_uring_service_.context(), "socket", &impl, impl.socket_, "release"))
136 Вызывает io_uring_service_.deregister_io_object(impl.io_object_data_)
137 Вызывает io_uring_service_.cleanup_io_object(impl.io_object_data_)
138 Объявляет — socket_type sock = impl.socket_;
139 Вызывает construct(impl)
140 Записывает в ec значение success_ec_
141 Возвращает sock
```

<a id="sym-2074044"></a>

## asio::detail::io_uring_socket_service_base::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_socket_service_base.ipp, строка 144 · function

```
asio::error_code asio::detail::io_uring_socket_service_base::cancel(io_uring_socket_service_base::base_implementation_type & impl,asio::error_code & ec)
```

AST · строки 144–160

```
148 Если (!is_open(impl))
150   Записывает в ec значение asio::error::bad_descriptor
151   Возвращает ec
154 Вызывает ASIO_HANDLER_OPERATION((io_uring_service_.context(), "socket", &impl, impl.socket_, "cancel"))
157 Вызывает io_uring_service_.cancel_ops(impl.io_object_data_)
158 Записывает в ec значение success_ec_
159 Возвращает ec
```

<a id="sym-2074045"></a>

## asio::detail::io_uring_socket_service_base::do_open

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_socket_service_base.ipp, строка 162 · function

```
asio::error_code asio::detail::io_uring_socket_service_base::do_open(io_uring_socket_service_base::base_implementation_type & impl,int af,int type,int protocol,asio::error_code & ec)
```

AST · строки 162–187

```
166 Если (is_open(impl))
168   Записывает в ec значение asio::error::already_open
169   Возвращает ec
172 Объявляет — socket_holder sock(socket_ops::socket(af, type, protocol, ec));
173 Если (sock.get() == invalid_socket)
174   Возвращает ec
176 Вызывает io_uring_service_.register_io_object(impl.io_object_data_)
178 Записывает в impl.socket_ значение sock.release()
179 Выбор ветви — switch (type)
181   Ветка SOCK_STREAM
181     Записывает в impl.state_ значение socket_ops::stream_oriented
181     Выходит из ближайшего цикла или switch — break;
182   Ветка SOCK_DGRAM
182     Записывает в impl.state_ значение socket_ops::datagram_oriented
182     Выходит из ближайшего цикла или switch — break;
183   Ветка default
183     Записывает в impl.state_ значение 0
183     Выходит из ближайшего цикла или switch — break;
185 Записывает в ec значение success_ec_
186 Возвращает ec
```

<a id="sym-2074046"></a>

## asio::detail::io_uring_socket_service_base::do_assign

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_socket_service_base.ipp, строка 189 · function

```
asio::error_code asio::detail::io_uring_socket_service_base::do_assign(io_uring_socket_service_base::base_implementation_type & impl,int type,const io_uring_socket_service_base::native_handle_type & native_socket,asio::error_code & ec)
```

AST · строки 189–212

```
194 Если (is_open(impl))
196   Записывает в ec значение asio::error::already_open
197   Возвращает ec
200 Вызывает io_uring_service_.register_io_object(impl.io_object_data_)
202 Записывает в impl.socket_ значение native_socket
203 Выбор ветви — switch (type)
205   Ветка SOCK_STREAM
205     Записывает в impl.state_ значение socket_ops::stream_oriented
205     Выходит из ближайшего цикла или switch — break;
206   Ветка SOCK_DGRAM
206     Записывает в impl.state_ значение socket_ops::datagram_oriented
206     Выходит из ближайшего цикла или switch — break;
207   Ветка default
207     Записывает в impl.state_ значение 0
207     Выходит из ближайшего цикла или switch — break;
209 Обновляет impl.state_ операцией |= с socket_ops::possible_dup
210 Записывает в ec значение success_ec_
211 Возвращает ec
```

<a id="sym-2074047"></a>

## asio::detail::io_uring_socket_service_base::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_socket_service_base.ipp, строка 214 · function

```
void asio::detail::io_uring_socket_service_base::start_op(io_uring_socket_service_base::base_implementation_type & impl,int op_type,io_uring_operation * op,bool is_continuation,bool noop)
```

AST · строки 214–227

```
218 Если (!noop)
220   Вызывает io_uring_service_.start_op(op_type, impl.io_object_data_, op, is_continuation)
223 Иначе
225   Вызывает io_uring_service_.post_immediate_completion(op, is_continuation)
```

<a id="sym-2074048"></a>

## asio::detail::io_uring_socket_service_base::start_accept_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/io_uring_socket_service_base.ipp, строка 229 · function

```
void asio::detail::io_uring_socket_service_base::start_accept_op(io_uring_socket_service_base::base_implementation_type & impl,io_uring_operation * op,bool is_continuation,bool peer_is_open)
```

AST · строки 229–240

```
233 Если (!peer_is_open)
234   Вызывает start_op(impl, io_uring_service::read_op, op, is_continuation, false)
235 Иначе
237   Записывает в op->ec_ значение asio::error::already_open
238   Вызывает io_uring_service_.post_immediate_completion(op, is_continuation)
```

<a id="sym-2074049"></a>

## asio::detail::kqueue_reactor::post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.hpp, строка 30 · function

```
void asio::detail::kqueue_reactor::post_immediate_completion(operation * op,bool is_continuation) const
```

Передаёт управление scheduler_.post_immediate_completion с аргументами op, is_continuation. Сам вызов записан как отдельная инструкция.

AST · строки 30–34

```
33 Вызывает scheduler_.post_immediate_completion(op, is_continuation)
```

<a id="sym-2074050"></a>

## asio::detail::kqueue_reactor::add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.hpp, строка 37 · function

```
void asio::detail::kqueue_reactor::add_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_add_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает do_add_timer_queue(queue)
```

<a id="sym-2074051"></a>

## asio::detail::kqueue_reactor::remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.hpp, строка 44 · function

```
void asio::detail::kqueue_reactor::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_remove_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает do_remove_timer_queue(queue)
```

<a id="sym-2074052"></a>

## asio::detail::kqueue_reactor::schedule_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.hpp, строка 50 · function

```
void asio::detail::kqueue_reactor::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

AST · строки 50–66

```
54 Объявляет — mutex::scoped_lock lock(mutex_);
56 Если (shutdown_)
58   Вызывает scheduler_.post_immediate_completion(op, false)
59   Завершает вызов без значения
62 Объявляет — bool earliest = queue.enqueue_timer(time, timer, op);
63 Вызывает scheduler_.work_started()
64 Если (earliest)
65   Вызывает interrupt()
```

<a id="sym-2074053"></a>

## asio::detail::kqueue_reactor::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.hpp, строка 69 · function

```
std::size_t asio::detail::kqueue_reactor::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled)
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

<a id="sym-2074054"></a>

## asio::detail::kqueue_reactor::cancel_timer_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.hpp, строка 82 · function

```
void asio::detail::kqueue_reactor::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

AST · строки 82–91

```
86 Объявляет — mutex::scoped_lock lock(mutex_);
87 Объявляет — op_queue<operation> ops;
88 Вызывает queue.cancel_timer_by_key(timer, ops, cancellation_key)
89 Вызывает lock.unlock()
90 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2074055"></a>

## asio::detail::kqueue_reactor::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.hpp, строка 94 · function

```
void asio::detail::kqueue_reactor::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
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

<a id="sym-2074056"></a>

## asio::detail::kqueue_reactor::kqueue_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 46 · function

```
asio::detail::kqueue_reactor::kqueue_reactor(asio::execution_context & ctx)
```

AST · строки 46–65

```
47 Инициализирует — : execution_context_service_base<kqueue_reactor>(ctx), scheduler_(use_service<scheduler>(ctx)), mutex_(ASIO_CONCURRENCY_HINT_IS_LOCKING( REACTOR_REGISTRATION, scheduler_.concurrency_hint())), kqueue_fd_(do_kqueue_create()), interrupter_(), shutdown_(false), registered_descriptors_mutex_(mutex_.enabled())
56 Объявляет — struct kevent events[1];
57 Вызывает ASIO_KQUEUE_EV_SET(&events[0], interrupter_.read_descriptor(), EVFILT_READ, EV_ADD, 0, 0, &interrupter_)
59 Если (::kevent(kqueue_fd_, events, 1, 0, 0, 0) == -1)
61   Объявляет — asio::error_code error(errno, asio::error::get_system_category());
63   Вызывает asio::detail::throw_error(error)
```

<a id="sym-2074057"></a>

## asio::detail::kqueue_reactor::~kqueue_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 67 · function

```
asio::detail::kqueue_reactor::~kqueue_reactor()
```

Передаёт управление close с аргументами kqueue_fd_. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает close(kqueue_fd_)
```

<a id="sym-2074058"></a>

## asio::detail::kqueue_reactor::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 72 · function

```
void asio::detail::kqueue_reactor::shutdown()
```

AST · строки 72–91

```
74 Объявляет — mutex::scoped_lock lock(mutex_);
75 Записывает в shutdown_ значение true
76 Вызывает lock.unlock()
78 Объявляет — op_queue<operation> ops;
80 Цикл с условием — while (descriptor_state* state = registered_descriptors_.first())
82   Цикл — for (int i = 0; i < max_ops; ++i)
83     Вызывает ops.push(state->op_queue_[i])
84   Записывает в state->shutdown_ значение true
85   Вызывает registered_descriptors_.free(state)
88 Вызывает timer_queues_.get_all_timers(ops)
90 Вызывает scheduler_.abandon_operations(ops)
```

<a id="sym-2074059"></a>

## asio::detail::kqueue_reactor::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 93 · function

```
void asio::detail::kqueue_reactor::notify_fork(asio::execution_context::fork_event fork_ev)
```

AST · строки 93–134

```
96 Если (fork_ev == asio::execution_context::fork_child)
99   Записывает в kqueue_fd_ значение -1
100   Записывает в kqueue_fd_ значение do_kqueue_create()
102   Вызывает interrupter_.recreate()
104   Объявляет — struct kevent events[2];
105   Вызывает ASIO_KQUEUE_EV_SET(&events[0], interrupter_.read_descriptor(), EVFILT_READ, EV_ADD, 0, 0, &interrupter_)
107   Если (::kevent(kqueue_fd_, events, 1, 0, 0, 0) == -1)
109     Объявляет — asio::error_code ec(errno, asio::error::get_system_category());
111     Вызывает asio::detail::throw_error(ec, "kqueue interrupter registration")
115   Объявляет — mutex::scoped_lock descriptors_lock(registered_descriptors_mutex_);
116   Цикл — for (descriptor_state* state = registered_descriptors_.first(); state != 0; state = state->next_)
119     Если (state->num_kevents_ > 0)
121       Вызывает ASIO_KQUEUE_EV_SET(&events[0], state->descriptor_, EVFILT_READ, EV_ADD | EV_CLEAR, 0, 0, state)
123       Вызывает ASIO_KQUEUE_EV_SET(&events[1], state->descriptor_, EVFILT_WRITE, EV_ADD | EV_CLEAR, 0, 0, state)
125       Если (::kevent(kqueue_fd_, events, state->num_kevents_, 0, 0, 0) == -1)
127         Объявляет — asio::error_code ec(errno, asio::error::get_system_category());
129         Вызывает asio::detail::throw_error(ec, "kqueue re-registration")
```

<a id="sym-2074060"></a>

## asio::detail::kqueue_reactor::init_task

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 136 · function

```
void asio::detail::kqueue_reactor::init_task()
```

Передаёт управление scheduler_.init_task без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает scheduler_.init_task()
```

<a id="sym-2074061"></a>

## asio::detail::kqueue_reactor::register_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 141 · function

```
int asio::detail::kqueue_reactor::register_descriptor(socket_type descriptor,kqueue_reactor::per_descriptor_data & descriptor_data)
```

AST · строки 141–157

```
144 Записывает в descriptor_data значение allocate_descriptor_state()
146 Вызывает ASIO_HANDLER_REACTOR_REGISTRATION(( context(), static_cast<uintmax_t>(descriptor), reinterpret_cast<uintmax_t>(descriptor_data)))
150 Объявляет — mutex::scoped_lock lock(descriptor_data->mutex_);
152 Записывает в descriptor_data->descriptor_ значение descriptor
153 Записывает в descriptor_data->num_kevents_ значение 0
154 Записывает в descriptor_data->shutdown_ значение false
156 Возвращает 0
```

<a id="sym-2074062"></a>

## asio::detail::kqueue_reactor::register_internal_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 159 · function

```
int asio::detail::kqueue_reactor::register_internal_descriptor(int op_type,socket_type descriptor,kqueue_reactor::per_descriptor_data & descriptor_data,reactor_op * op)
```

AST · строки 159–183

```
163 Записывает в descriptor_data значение allocate_descriptor_state()
165 Вызывает ASIO_HANDLER_REACTOR_REGISTRATION(( context(), static_cast<uintmax_t>(descriptor), reinterpret_cast<uintmax_t>(descriptor_data)))
169 Объявляет — mutex::scoped_lock lock(descriptor_data->mutex_);
171 Записывает в descriptor_data->descriptor_ значение descriptor
172 Записывает в descriptor_data->num_kevents_ значение 1
173 Записывает в descriptor_data->shutdown_ значение false
174 Вызывает descriptor_data->op_queue_[op_type].push(op)
176 Объявляет — struct kevent events[1];
177 Вызывает ASIO_KQUEUE_EV_SET(&events[0], descriptor, EVFILT_READ, EV_ADD | EV_CLEAR, 0, 0, descriptor_data)
179 Если (::kevent(kqueue_fd_, events, 1, 0, 0, 0) == -1)
180   Возвращает errno
182 Возвращает 0
```

<a id="sym-2074063"></a>

## asio::detail::kqueue_reactor::move_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 185 · function

```
void asio::detail::kqueue_reactor::move_descriptor(socket_type,kqueue_reactor::per_descriptor_data & target_descriptor_data,kqueue_reactor::per_descriptor_data & source_descriptor_data)
```

AST · строки 185–191

```
189 Записывает в target_descriptor_data значение source_descriptor_data
190 Записывает в source_descriptor_data значение 0
```

<a id="sym-2074064"></a>

## asio::detail::kqueue_reactor::call_post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 193 · function

```
void asio::detail::kqueue_reactor::call_post_immediate_completion(operation * op,bool is_continuation,const void * self)
```

AST · строки 193–198

```
196 Вызывает static_cast<const kqueue_reactor*>(self)->post_immediate_completion( op, is_continuation)
```

<a id="sym-2074065"></a>

## asio::detail::kqueue_reactor::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 200 · function

```
void asio::detail::kqueue_reactor::start_op(int op_type,socket_type descriptor,kqueue_reactor::per_descriptor_data & descriptor_data,reactor_op * op,bool is_continuation,bool allow_speculative,void (* on_immediate)(operation *,bool,const void *),const void * immediate_arg)
```

AST · строки 200–272

```
206 Если (!descriptor_data)
208   Записывает в op->ec_ значение asio::error::bad_descriptor
209   Вызывает on_immediate(op, is_continuation, immediate_arg)
210   Завершает вызов без значения
213 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
215 Если (descriptor_data->shutdown_)
217   Вызывает on_immediate(op, is_continuation, immediate_arg)
218   Завершает вызов без значения
221 Если (descriptor_data->op_queue_[op_type].empty())
223   Объявляет — static const int num_kevents[max_ops] = { 1, 2, 1 };
225   Если (allow_speculative && (op_type != read_op || descriptor_data->op_queue_[except_op].empty()))
229     Если (op->perform())
231       Вызывает descriptor_lock.unlock()
232       Вызывает on_immediate(op, is_continuation, immediate_arg)
233       Завершает вызов без значения
236     Если (descriptor_data->num_kevents_ < num_kevents[op_type])
238       Объявляет — struct kevent events[2];
239       Вызывает ASIO_KQUEUE_EV_SET(&events[0], descriptor, EVFILT_READ, EV_ADD | EV_CLEAR, 0, 0, descriptor_data)
241       Вызывает ASIO_KQUEUE_EV_SET(&events[1], descriptor, EVFILT_WRITE, EV_ADD | EV_CLEAR, 0, 0, descriptor_data)
243       Если (::kevent(kqueue_fd_, events, num_kevents[op_type], 0, 0, 0) != -1)
245         Записывает в descriptor_data->num_kevents_ значение num_kevents[op_type]
247       Иначе
249         Записывает в op->ec_ значение asio::error_code(errno, asio::error::get_system_category())
251         Вызывает on_immediate(op, is_continuation, immediate_arg)
252         Завершает вызов без значения
256   Иначе
258     Если (descriptor_data->num_kevents_ < num_kevents[op_type])
259       Записывает в descriptor_data->num_kevents_ значение num_kevents[op_type]
261     Объявляет — struct kevent events[2];
262     Вызывает ASIO_KQUEUE_EV_SET(&events[0], descriptor, EVFILT_READ, EV_ADD | EV_CLEAR, 0, 0, descriptor_data)
264     Вызывает ASIO_KQUEUE_EV_SET(&events[1], descriptor, EVFILT_WRITE, EV_ADD | EV_CLEAR, 0, 0, descriptor_data)
266     Вызывает ::kevent(kqueue_fd_, events, descriptor_data->num_kevents_, 0, 0, 0)
270 Вызывает descriptor_data->op_queue_[op_type].push(op)
271 Вызывает scheduler_.work_started()
```

<a id="sym-2074066"></a>

## asio::detail::kqueue_reactor::cancel_ops

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 274 · function

```
void asio::detail::kqueue_reactor::cancel_ops(socket_type,kqueue_reactor::per_descriptor_data & descriptor_data)
```

AST · строки 274–296

```
277 Если (!descriptor_data)
278   Завершает вызов без значения
280 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
282 Объявляет — op_queue<operation> ops;
283 Цикл — for (int i = 0; i < max_ops; ++i)
285   Цикл с условием — while (reactor_op* op = descriptor_data->op_queue_[i].front())
287     Записывает в op->ec_ значение asio::error::operation_aborted
288     Вызывает descriptor_data->op_queue_[i].pop()
289     Вызывает ops.push(op)
293 Вызывает descriptor_lock.unlock()
295 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2074067"></a>

## asio::detail::kqueue_reactor::cancel_ops_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 298 · function

```
void asio::detail::kqueue_reactor::cancel_ops_by_key(socket_type,kqueue_reactor::per_descriptor_data & descriptor_data,int op_type,void * cancellation_key)
```

AST · строки 298–325

```
302 Если (!descriptor_data)
303   Завершает вызов без значения
305 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
307 Объявляет — op_queue<operation> ops;
308 Объявляет — op_queue<reactor_op> other_ops;
309 Цикл с условием — while (reactor_op* op = descriptor_data->op_queue_[op_type].front())
311   Вызывает descriptor_data->op_queue_[op_type].pop()
312   Если (op->cancellation_key_ == cancellation_key)
314     Записывает в op->ec_ значение asio::error::operation_aborted
315     Вызывает ops.push(op)
317   Иначе
318     Вызывает other_ops.push(op)
320 Вызывает descriptor_data->op_queue_[op_type].push(other_ops)
322 Вызывает descriptor_lock.unlock()
324 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2074068"></a>

## asio::detail::kqueue_reactor::deregister_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 327 · function

```
void asio::detail::kqueue_reactor::deregister_descriptor(socket_type descriptor,kqueue_reactor::per_descriptor_data & descriptor_data,bool closing)
```

AST · строки 327–383

```
330 Если (!descriptor_data)
331   Завершает вызов без значения
333 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
335 Если (!descriptor_data->shutdown_)
337   Если (closing)
342   Иначе
344     Объявляет — struct kevent events[2];
345     Вызывает ASIO_KQUEUE_EV_SET(&events[0], descriptor, EVFILT_READ, EV_DELETE, 0, 0, 0)
347     Вызывает ASIO_KQUEUE_EV_SET(&events[1], descriptor, EVFILT_WRITE, EV_DELETE, 0, 0, 0)
349     Вызывает ::kevent(kqueue_fd_, events, descriptor_data->num_kevents_, 0, 0, 0)
352   Объявляет — op_queue<operation> ops;
353   Цикл — for (int i = 0; i < max_ops; ++i)
355     Цикл с условием — while (reactor_op* op = descriptor_data->op_queue_[i].front())
357       Записывает в op->ec_ значение asio::error::operation_aborted
358       Вызывает descriptor_data->op_queue_[i].pop()
359       Вызывает ops.push(op)
363   Записывает в descriptor_data->descriptor_ значение -1
364   Записывает в descriptor_data->shutdown_ значение true
366   Вызывает descriptor_lock.unlock()
368   Вызывает ASIO_HANDLER_REACTOR_DEREGISTRATION(( context(), static_cast<uintmax_t>(descriptor), reinterpret_cast<uintmax_t>(descriptor_data)))
372   Вызывает scheduler_.post_deferred_completions(ops)
377 Иначе
381   Записывает в descriptor_data значение 0
```

<a id="sym-2074069"></a>

## asio::detail::kqueue_reactor::deregister_internal_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 385 · function

```
void asio::detail::kqueue_reactor::deregister_internal_descriptor(socket_type descriptor,kqueue_reactor::per_descriptor_data & descriptor_data)
```

AST · строки 385–424

```
388 Если (!descriptor_data)
389   Завершает вызов без значения
391 Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
393 Если (!descriptor_data->shutdown_)
395   Объявляет — struct kevent events[2];
396   Вызывает ASIO_KQUEUE_EV_SET(&events[0], descriptor, EVFILT_READ, EV_DELETE, 0, 0, 0)
398   Вызывает ASIO_KQUEUE_EV_SET(&events[1], descriptor, EVFILT_WRITE, EV_DELETE, 0, 0, 0)
400   Вызывает ::kevent(kqueue_fd_, events, descriptor_data->num_kevents_, 0, 0, 0)
402   Объявляет — op_queue<operation> ops;
403   Цикл — for (int i = 0; i < max_ops; ++i)
404     Вызывает ops.push(descriptor_data->op_queue_[i])
406   Записывает в descriptor_data->descriptor_ значение -1
407   Записывает в descriptor_data->shutdown_ значение true
409   Вызывает descriptor_lock.unlock()
411   Вызывает ASIO_HANDLER_REACTOR_DEREGISTRATION(( context(), static_cast<uintmax_t>(descriptor), reinterpret_cast<uintmax_t>(descriptor_data)))
418 Иначе
422   Записывает в descriptor_data значение 0
```

<a id="sym-2074070"></a>

## asio::detail::kqueue_reactor::cleanup_descriptor_data

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 426 · function

```
void asio::detail::kqueue_reactor::cleanup_descriptor_data(per_descriptor_data & descriptor_data)
```

AST · строки 426–434

```
429 Если (descriptor_data)
431   Вызывает free_descriptor_state(descriptor_data)
432   Записывает в descriptor_data значение 0
```

<a id="sym-2074071"></a>

## asio::detail::kqueue_reactor::run

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 436 · function

```
void asio::detail::kqueue_reactor::run(long usec,op_queue<operation> & ops)
```

AST с фрагментами · строки 436–543

```
438 Объявляет — mutex::scoped_lock lock(mutex_);
441 Объявляет — timespec timeout_buf = { 0, 0 };
442 Объявляет — timespec* timeout = usec ? get_timeout(usec, timeout_buf) : &timeout_buf;
444 Вызывает lock.unlock()
447 Объявляет — struct kevent events[128];
448 Объявляет — int num_events = kevent(kqueue_fd_, 0, 0, events, 128, timeout);
450 Ветка препроцессора — #if defined(ASIO_ENABLE_HANDLER_TRACKING)
452   Цикл — for (int i = 0; i < num_events; ++i)
454     Объявляет — void* ptr = reinterpret_cast<void*>(events[i].udata);
455     Если (ptr != &interrupter_)
457       Объявляет — unsigned event_mask = 0;
458       Выбор ветви — switch (events[i].filter)
460         Ветка EVFILT_READ
461           Обновляет event_mask операцией |= с ASIO_HANDLER_REACTOR_READ_EVENT
462           Выходит из ближайшего цикла или switch — break;
463         Ветка EVFILT_WRITE
464           Обновляет event_mask операцией |= с ASIO_HANDLER_REACTOR_WRITE_EVENT
465           Выходит из ближайшего цикла или switch — break;
467       Если ((events[i].flags & (EV_ERROR | EV_OOBAND)) != 0)
468         Обновляет event_mask операцией |= с ASIO_HANDLER_REACTOR_ERROR_EVENT
469       Вызывает ASIO_HANDLER_REACTOR_EVENTS((context(), reinterpret_cast<uintmax_t>(ptr), event_mask))
476 Цикл — for (int i = 0; i < num_events; ++i)
478   Объявляет — void* ptr = reinterpret_cast<void*>(events[i].udata);
479   Если (ptr == &interrupter_)
481     Вызывает interrupter_.reset()
483   Иначе
485     Объявляет — descriptor_state* descriptor_data = static_cast<descriptor_state*>(ptr);
486     Объявляет — mutex::scoped_lock descriptor_lock(descriptor_data->mutex_);
488     Если (events[i].filter == EVFILT_WRITE && descriptor_data->num_kevents_ == 2 && descriptor_data->op_queue_[write_op].empty())
496       Объявляет — struct kevent delete_events[1];
497       Вызывает ASIO_KQUEUE_EV_SET(&delete_events[0], descriptor_data->descriptor_, EVFILT_WRITE, EV_DELETE, 0, 0, 0)
499       Вызывает ::kevent(kqueue_fd_, delete_events, 1, 0, 0, 0)
500       Записывает в descriptor_data->num_kevents_ значение 1
505     Ветка препроцессора — #if defined(__NetBSD__)
506       Фрагмент с неоднозначным синтаксисом — static const unsigned int filter[max_ops] =
507       Ветка препроцессора — #else
508         Объявляет — static const int filter[max_ops] = #endif { EVFILT_READ, EVFILT_WRITE, EVFILT_READ };
511         Цикл — for (int j = max_ops - 1; j >= 0; --j)
513           Если (events[i].filter == filter[j])
515             Если (j != except_op || events[i].flags & EV_OOBAND)
517               Цикл с условием — while (reactor_op* op = descriptor_data->op_queue_[j].front())
519                 Если (events[i].flags & EV_ERROR)
521                   Записывает в op->ec_ значение asio::error_code( static_cast<int>(events[i].data), asio::error::get_system_category())
524                   Вызывает descriptor_data->op_queue_[j].pop()
525                   Вызывает ops.push(op)
527                 Если (op->perform())
529                   Вызывает descriptor_data->op_queue_[j].pop()
530                   Вызывает ops.push(op)
532                 Иначе
533                   Выходит из ближайшего цикла или switch — break;
541 Вызывает lock.lock()
542 Вызывает timer_queues_.get_ready_timers(ops)
```

<a id="sym-2074072"></a>

## asio::detail::kqueue_reactor::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 545 · function

```
void asio::detail::kqueue_reactor::interrupt()
```

Передаёт управление interrupter_.interrupt без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 545–548

```
547 Вызывает interrupter_.interrupt()
```

<a id="sym-2074073"></a>

## asio::detail::kqueue_reactor::do_kqueue_create

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 550 · function

```
int asio::detail::kqueue_reactor::do_kqueue_create()
```

AST · строки 550–560

```
552 Объявляет — int fd = ::kqueue();
553 Если (fd == -1)
555   Объявляет — asio::error_code ec(errno, asio::error::get_system_category());
557   Вызывает asio::detail::throw_error(ec, "kqueue")
559 Возвращает fd
```

<a id="sym-2074074"></a>

## asio::detail::kqueue_reactor::allocate_descriptor_state

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 562 · function

```
kqueue_reactor::descriptor_state * asio::detail::kqueue_reactor::allocate_descriptor_state()
```

AST · строки 562–567

```
564 Объявляет — mutex::scoped_lock descriptors_lock(registered_descriptors_mutex_);
565 Возвращает registered_descriptors_.alloc(ASIO_CONCURRENCY_HINT_IS_LOCKING( REACTOR_IO, scheduler_.concurrency_hint()))
```

<a id="sym-2074075"></a>

## asio::detail::kqueue_reactor::free_descriptor_state

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 569 · function

```
void asio::detail::kqueue_reactor::free_descriptor_state(kqueue_reactor::descriptor_state * s)
```

AST · строки 569–573

```
571 Объявляет — mutex::scoped_lock descriptors_lock(registered_descriptors_mutex_);
572 Вызывает registered_descriptors_.free(s)
```

<a id="sym-2074076"></a>

## asio::detail::kqueue_reactor::do_add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 575 · function

```
void asio::detail::kqueue_reactor::do_add_timer_queue(timer_queue_base & queue)
```

AST · строки 575–579

```
577 Объявляет — mutex::scoped_lock lock(mutex_);
578 Вызывает timer_queues_.insert(&queue)
```

<a id="sym-2074077"></a>

## asio::detail::kqueue_reactor::do_remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 581 · function

```
void asio::detail::kqueue_reactor::do_remove_timer_queue(timer_queue_base & queue)
```

AST · строки 581–585

```
583 Объявляет — mutex::scoped_lock lock(mutex_);
584 Вызывает timer_queues_.erase(&queue)
```

<a id="sym-2074078"></a>

## asio::detail::kqueue_reactor::get_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/impl/kqueue_reactor.ipp, строка 587 · function

```
timespec * asio::detail::kqueue_reactor::get_timeout(long usec,timespec & ts)
```

AST · строки 587–597

```
591 Объявляет — const long max_usec = 5 * 60 * 1000 * 1000;
592 Записывает в usec значение timer_queues_.wait_duration_usec( (usec < 0 || max_usec < usec) ? max_usec : usec)
594 Записывает в ts.tv_sec значение usec / 1000000
595 Записывает в ts.tv_nsec значение (usec % 1000000) * 1000
596 Возвращает &ts
```

<a id="sym-2074079"></a>

## asio::detail::null_event::do_wait

Source/ThirdParty/asio/1.30.2/asio/detail/impl/null_event.ipp, строка 39 · function

```
void asio::detail::null_event::do_wait()
```

AST · строки 39–48

```
41 Ветка препроцессора — #if defined(ASIO_WINDOWS_RUNTIME)
42   Вызывает std::this_thread::sleep_until((std::chrono::steady_clock::time_point::max)())
43   Ветка препроцессора — #elif defined(ASIO_WINDOWS) || defined(__CYGWIN__)
44     Вызывает ::Sleep(INFINITE)
45     Ветка препроцессора — #else
46       Вызывает ::pause()
```

<a id="sym-2074080"></a>

## asio::detail::null_event::do_wait_for_usec

Source/ThirdParty/asio/1.30.2/asio/detail/impl/null_event.ipp, строка 50 · function

```
void asio::detail::null_event::do_wait_for_usec(long usec)
```

AST · строки 50–67

```
52 Ветка препроцессора — #if defined(ASIO_WINDOWS_RUNTIME)
53   Вызывает std::this_thread::sleep_for(std::chrono::microseconds(usec))
54   Ветка препроцессора — #elif defined(ASIO_WINDOWS) || defined(__CYGWIN__)
55     Вызывает ::Sleep(usec / 1000)
56     Ветка препроцессора — #elif defined(__hpux) && defined(__SELECT)
57       Объявляет — timespec ts;
58       Записывает в ts.tv_sec значение usec / 1000000
59       Записывает в ts.tv_nsec значение (usec % 1000000) * 1000
60       Вызывает ::pselect(0, 0, 0, 0, &ts, 0)
61       Ветка препроцессора — #else
62         Объявляет — timeval tv;
63         Записывает в tv.tv_sec значение usec / 1000000
64         Записывает в tv.tv_usec значение usec % 1000000
65         Вызывает ::select(0, 0, 0, 0, &tv)
```

<a id="sym-2074081"></a>

## asio::detail::pipe_select_interrupter::pipe_select_interrupter

Source/ThirdParty/asio/1.30.2/asio/detail/impl/pipe_select_interrupter.ipp, строка 40 · function

```
asio::detail::pipe_select_interrupter::pipe_select_interrupter()
```

Передаёт управление open_descriptors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает open_descriptors()
```

<a id="sym-2074082"></a>

## asio::detail::pipe_select_interrupter::open_descriptors

Source/ThirdParty/asio/1.30.2/asio/detail/impl/pipe_select_interrupter.ipp, строка 45 · function

```
void asio::detail::pipe_select_interrupter::open_descriptors()
```

AST · строки 45–66

```
47 Объявляет — int pipe_fds[2];
48 Если (pipe(pipe_fds) == 0)
50   Записывает в read_descriptor_ значение pipe_fds[0]
51   Вызывает ::fcntl(read_descriptor_, F_SETFL, O_NONBLOCK)
52   Записывает в write_descriptor_ значение pipe_fds[1]
53   Вызывает ::fcntl(write_descriptor_, F_SETFL, O_NONBLOCK)
55   Ветка препроцессора — #if defined(FD_CLOEXEC)
56     Вызывает ::fcntl(read_descriptor_, F_SETFD, FD_CLOEXEC)
57     Вызывает ::fcntl(write_descriptor_, F_SETFD, FD_CLOEXEC)
60 Иначе
62   Объявляет — asio::error_code ec(errno, asio::error::get_system_category());
64   Вызывает asio::detail::throw_error(ec, "pipe_select_interrupter")
```

<a id="sym-2074083"></a>

## asio::detail::pipe_select_interrupter::~pipe_select_interrupter

Source/ThirdParty/asio/1.30.2/asio/detail/impl/pipe_select_interrupter.ipp, строка 68 · function

```
asio::detail::pipe_select_interrupter::~pipe_select_interrupter()
```

Передаёт управление close_descriptors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает close_descriptors()
```

<a id="sym-2074084"></a>

## asio::detail::pipe_select_interrupter::close_descriptors

Source/ThirdParty/asio/1.30.2/asio/detail/impl/pipe_select_interrupter.ipp, строка 73 · function

```
void asio::detail::pipe_select_interrupter::close_descriptors()
```

AST · строки 73–79

```
75 Если (read_descriptor_ != -1)
76   Вызывает ::close(read_descriptor_)
77 Если (write_descriptor_ != -1)
78   Вызывает ::close(write_descriptor_)
```

<a id="sym-2074085"></a>

## asio::detail::pipe_select_interrupter::recreate

Source/ThirdParty/asio/1.30.2/asio/detail/impl/pipe_select_interrupter.ipp, строка 81 · function

```
void asio::detail::pipe_select_interrupter::recreate()
```

AST · строки 81–89

```
83 Вызывает close_descriptors()
85 Записывает в write_descriptor_ значение -1
86 Записывает в read_descriptor_ значение -1
88 Вызывает open_descriptors()
```

<a id="sym-2074086"></a>

## asio::detail::pipe_select_interrupter::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/impl/pipe_select_interrupter.ipp, строка 91 · function

```
void asio::detail::pipe_select_interrupter::interrupt()
```

AST · строки 91–96

```
93 Объявляет — char byte = 0;
94 Объявляет — signed_size_type result = ::write(write_descriptor_, &byte, 1);
95 Операция — (void)result
```

<a id="sym-2074087"></a>

## asio::detail::pipe_select_interrupter::reset

Source/ThirdParty/asio/1.30.2/asio/detail/impl/pipe_select_interrupter.ipp, строка 98 · function

```
bool asio::detail::pipe_select_interrupter::reset()
```

AST · строки 98–116

```
100 Цикл — for (;;)
102   Объявляет — char data[1024];
103   Объявляет — signed_size_type bytes_read = ::read(read_descriptor_, data, sizeof(data));
104   Если (bytes_read == sizeof(data))
105     Переходит к следующей итерации — continue;
106   Если (bytes_read > 0)
107     Возвращает true
108   Если (bytes_read == 0)
109     Возвращает false
110   Если (errno == EINTR)
111     Переходит к следующей итерации — continue;
112   Если (errno == EWOULDBLOCK || errno == EAGAIN)
113     Возвращает true
114   Возвращает false
```

<a id="sym-2074088"></a>

## asio::detail::posix_event::posix_event

Source/ThirdParty/asio/1.30.2/asio/detail/impl/posix_event.ipp, строка 31 · function

```
asio::detail::posix_event::posix_event()
```

AST · строки 31–54

```
32 Инициализирует — : state_(0)
34 Ветка препроцессора — #if (defined(__MACH__) && defined(__APPLE__)) \
36   Объявляет — int error = ::pthread_cond_init(&cond_, 0);
37   Ветка препроцессора — #else // (defined(__MACH__) && defined(__APPLE__))
39     Объявляет — ::pthread_condattr_t attr;
40     Объявляет — int error = ::pthread_condattr_init(&attr);
41     Если (error == 0)
43       Записывает в error значение ::pthread_condattr_setclock(&attr, CLOCK_MONOTONIC)
44       Если (error == 0)
45         Записывает в error значение ::pthread_cond_init(&cond_, &attr)
46       Вызывает ::pthread_condattr_destroy(&attr)
51 Объявляет — asio::error_code ec(error, asio::error::get_system_category());
53 Вызывает asio::detail::throw_error(ec, "event")
```

<a id="sym-2074089"></a>

## asio::detail::posix_mutex::posix_mutex

Source/ThirdParty/asio/1.30.2/asio/detail/impl/posix_mutex.ipp, строка 31 · function

```
asio::detail::posix_mutex::posix_mutex()
```

AST · строки 31–37

```
33 Объявляет — int error = ::pthread_mutex_init(&mutex_, 0);
34 Объявляет — asio::error_code ec(error, asio::error::get_system_category());
36 Вызывает asio::detail::throw_error(ec, "mutex")
```

<a id="sym-2074090"></a>

## asio::detail::posix_serial_port_service::posix_serial_port_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/posix_serial_port_service.ipp, строка 32 · function

```
asio::detail::posix_serial_port_service::posix_serial_port_service(execution_context & context)
```

AST · строки 32–37

```
34 Инициализирует — : execution_context_service_base<posix_serial_port_service>(context), descriptor_service_(context)
36 Пустое тело функции.
```

<a id="sym-2074091"></a>

## asio::detail::posix_serial_port_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/posix_serial_port_service.ipp, строка 39 · function

```
void asio::detail::posix_serial_port_service::shutdown()
```

Передаёт управление descriptor_service_.shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает descriptor_service_.shutdown()
```

<a id="sym-2074092"></a>

## asio::detail::posix_serial_port_service::open

Source/ThirdParty/asio/1.30.2/asio/detail/impl/posix_serial_port_service.ipp, строка 44 · function

```
asio::error_code asio::detail::posix_serial_port_service::open(posix_serial_port_service::implementation_type & impl,const std::string & device,asio::error_code & ec)
```

AST · строки 44–113

```
48 Если (is_open(impl))
50   Записывает в ec значение asio::error::already_open
51   Вызывает ASIO_ERROR_LOCATION(ec)
52   Возвращает ec
55 Объявляет — descriptor_ops::state_type state = 0;
56 Объявляет — int fd = descriptor_ops::open(device.c_str(), O_RDWR | O_NONBLOCK | O_NOCTTY, ec);
58 Если (fd < 0)
60   Вызывает ASIO_ERROR_LOCATION(ec)
61   Возвращает ec
64 Объявляет — int s = descriptor_ops::fcntl(fd, F_GETFL, ec);
65 Если (s >= 0)
66   Записывает в s значение descriptor_ops::fcntl(fd, F_SETFL, s | O_NONBLOCK, ec)
67 Если (s < 0)
69   Объявляет — asio::error_code ignored_ec;
70   Вызывает descriptor_ops::close(fd, state, ignored_ec)
71   Вызывает ASIO_ERROR_LOCATION(ec)
72   Возвращает ec
76 Объявляет — termios ios;
77 Записывает в s значение ::tcgetattr(fd, &ios)
78 Вызывает descriptor_ops::get_last_error(ec, s < 0)
79 Если (s >= 0)
81   Ветка препроцессора — #if defined(_BSD_SOURCE) || defined(_DEFAULT_SOURCE)
82     Вызывает ::cfmakeraw(&ios)
83     Ветка препроцессора — #else
84       Обновляет ios.c_iflag операцией &= с ~(IGNBRK | BRKINT | PARMRK | ISTRIP | INLCR | IGNCR | ICRNL | IXON)
86       Обновляет ios.c_oflag операцией &= с ~OPOST
87       Обновляет ios.c_lflag операцией &= с ~(ECHO | ECHONL | ICANON | ISIG | IEXTEN)
88       Обновляет ios.c_cflag операцией &= с ~(CSIZE | PARENB)
89       Обновляет ios.c_cflag операцией |= с CS8
91   Обновляет ios.c_iflag операцией |= с IGNPAR
92   Обновляет ios.c_cflag операцией |= с CREAD | CLOCAL
93   Записывает в s значение ::tcsetattr(fd, TCSANOW, &ios)
94   Вызывает descriptor_ops::get_last_error(ec, s < 0)
96 Если (s < 0)
98   Объявляет — asio::error_code ignored_ec;
99   Вызывает descriptor_ops::close(fd, state, ignored_ec)
100   Вызывает ASIO_ERROR_LOCATION(ec)
101   Возвращает ec
105 Если (descriptor_service_.assign(impl, fd, ec))
107   Объявляет — asio::error_code ignored_ec;
108   Вызывает descriptor_ops::close(fd, state, ignored_ec)
111 Вызывает ASIO_ERROR_LOCATION(ec)
112 Возвращает ec
```

<a id="sym-2074093"></a>

## asio::detail::posix_serial_port_service::do_set_option

Source/ThirdParty/asio/1.30.2/asio/detail/impl/posix_serial_port_service.ipp, строка 115 · function

```
asio::error_code asio::detail::posix_serial_port_service::do_set_option(posix_serial_port_service::implementation_type & impl,posix_serial_port_service::store_function_type store,const void * option,asio::error_code & ec)
```

AST · строки 115–139

```
120 Объявляет — termios ios;
121 Объявляет — int s = ::tcgetattr(descriptor_service_.native_handle(impl), &ios);
122 Вызывает descriptor_ops::get_last_error(ec, s < 0)
123 Если (s < 0)
125   Вызывает ASIO_ERROR_LOCATION(ec)
126   Возвращает ec
129 Если (store(option, ios, ec))
131   Вызывает ASIO_ERROR_LOCATION(ec)
132   Возвращает ec
135 Записывает в s значение ::tcsetattr(descriptor_service_.native_handle(impl), TCSANOW, &ios)
136 Вызывает descriptor_ops::get_last_error(ec, s < 0)
137 Вызывает ASIO_ERROR_LOCATION(ec)
138 Возвращает ec
```

<a id="sym-2074094"></a>

## asio::detail::posix_serial_port_service::do_get_option

Source/ThirdParty/asio/1.30.2/asio/detail/impl/posix_serial_port_service.ipp, строка 141 · function

```
asio::error_code asio::detail::posix_serial_port_service::do_get_option(const posix_serial_port_service::implementation_type & impl,posix_serial_port_service::load_function_type load,void * option,asio::error_code & ec) const
```

AST · строки 141–158

```
146 Объявляет — termios ios;
147 Объявляет — int s = ::tcgetattr(descriptor_service_.native_handle(impl), &ios);
148 Вызывает descriptor_ops::get_last_error(ec, s < 0)
149 Если (s < 0)
151   Вызывает ASIO_ERROR_LOCATION(ec)
152   Возвращает ec
155 Вызывает load(option, ios, ec)
156 Вызывает ASIO_ERROR_LOCATION(ec)
157 Возвращает ec
```

<a id="sym-2074095"></a>

## asio::detail::posix_thread::~posix_thread

Source/ThirdParty/asio/1.30.2/asio/detail/impl/posix_thread.ipp, строка 31 · function

```
asio::detail::posix_thread::~posix_thread()
```

AST · строки 31–35

```
33 Если (!joined_)
34   Вызывает ::pthread_detach(thread_)
```

<a id="sym-2074096"></a>

## asio::detail::posix_thread::join

Source/ThirdParty/asio/1.30.2/asio/detail/impl/posix_thread.ipp, строка 37 · function

```
void asio::detail::posix_thread::join()
```

AST · строки 37–44

```
39 Если (!joined_)
41   Вызывает ::pthread_join(thread_, 0)
42   Записывает в joined_ значение true
```

<a id="sym-2074097"></a>

## asio::detail::posix_thread::hardware_concurrency

Source/ThirdParty/asio/1.30.2/asio/detail/impl/posix_thread.ipp, строка 46 · function

```
std::size_t asio::detail::posix_thread::hardware_concurrency()
```

AST · строки 46–54

```
48 Ветка препроцессора — #if defined(_SC_NPROCESSORS_ONLN)
49   Объявляет — long result = sysconf(_SC_NPROCESSORS_ONLN);
50   Если (result > 0)
51     Возвращает result
53 Возвращает 0
```

<a id="sym-2074098"></a>

## asio::detail::posix_thread::start_thread

Source/ThirdParty/asio/1.30.2/asio/detail/impl/posix_thread.ipp, строка 56 · function

```
void asio::detail::posix_thread::start_thread(func_base * arg)
```

AST · строки 56–67

```
58 Объявляет — int error = ::pthread_create(&thread_, 0, asio_detail_posix_thread_function, arg);
60 Если (error != 0)
62   Операция — delete arg
63   Объявляет — asio::error_code ec(error, asio::error::get_system_category());
65   Вызывает asio::detail::throw_error(ec, "thread")
```

<a id="sym-2074099"></a>

## asio::detail::asio_detail_posix_thread_function

Source/ThirdParty/asio/1.30.2/asio/detail/impl/posix_thread.ipp, строка 69 · function

```
void * asio::detail::asio_detail_posix_thread_function(void * arg)
```

AST · строки 69–75

```
71 Объявляет — posix_thread::auto_func_base_ptr func = { static_cast<posix_thread::func_base*>(arg) };
73 Вызывает func.ptr->run()
74 Возвращает 0
```

<a id="sym-2074100"></a>

## asio::detail::posix_tss_ptr_create

Source/ThirdParty/asio/1.30.2/asio/detail/impl/posix_tss_ptr.ipp, строка 31 · function

```
void asio::detail::posix_tss_ptr_create(pthread_key_t & key)
```

AST · строки 31–37

```
33 Объявляет — int error = ::pthread_key_create(&key, 0);
34 Объявляет — asio::error_code ec(error, asio::error::get_system_category());
36 Вызывает asio::detail::throw_error(ec, "tss")
```

<a id="sym-2074101"></a>

## asio::detail::reactive_descriptor_service::reactive_descriptor_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_descriptor_service.ipp, строка 33 · function

```
asio::detail::reactive_descriptor_service::reactive_descriptor_service(execution_context & context)
```

AST · строки 33–39

```
35 Инициализирует — : execution_context_service_base<reactive_descriptor_service>(context), reactor_(asio::use_service<reactor>(context))
38 Вызывает reactor_.init_task()
```

<a id="sym-2074102"></a>

## asio::detail::reactive_descriptor_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_descriptor_service.ipp, строка 41 · function

```
void asio::detail::reactive_descriptor_service::shutdown()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-2074103"></a>

## asio::detail::reactive_descriptor_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_descriptor_service.ipp, строка 45 · function

```
void asio::detail::reactive_descriptor_service::construct(reactive_descriptor_service::implementation_type & impl)
```

AST · строки 45–51

```
48 Записывает в impl.descriptor_ значение -1
49 Записывает в impl.state_ значение 0
50 Записывает в impl.reactor_data_ значение reactor::per_descriptor_data()
```

<a id="sym-2074104"></a>

## asio::detail::reactive_descriptor_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_descriptor_service.ipp, строка 53 · function

```
void asio::detail::reactive_descriptor_service::move_construct(reactive_descriptor_service::implementation_type & impl,reactive_descriptor_service::implementation_type & other_impl)
```

AST · строки 53–66

```
58 Записывает в impl.descriptor_ значение other_impl.descriptor_
59 Записывает в other_impl.descriptor_ значение -1
61 Записывает в impl.state_ значение other_impl.state_
62 Записывает в other_impl.state_ значение 0
64 Вызывает reactor_.move_descriptor(impl.descriptor_, impl.reactor_data_, other_impl.reactor_data_)
```

<a id="sym-2074105"></a>

## asio::detail::reactive_descriptor_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_descriptor_service.ipp, строка 68 · function

```
void asio::detail::reactive_descriptor_service::move_assign(reactive_descriptor_service::implementation_type & impl,reactive_descriptor_service & other_service,reactive_descriptor_service::implementation_type & other_impl)
```

AST · строки 68–83

```
73 Вызывает destroy(impl)
75 Записывает в impl.descriptor_ значение other_impl.descriptor_
76 Записывает в other_impl.descriptor_ значение -1
78 Записывает в impl.state_ значение other_impl.state_
79 Записывает в other_impl.state_ значение 0
81 Вызывает other_service.reactor_.move_descriptor(impl.descriptor_, impl.reactor_data_, other_impl.reactor_data_)
```

<a id="sym-2074106"></a>

## asio::detail::reactive_descriptor_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_descriptor_service.ipp, строка 85 · function

```
void asio::detail::reactive_descriptor_service::destroy(reactive_descriptor_service::implementation_type & impl)
```

AST · строки 85–101

```
88 Если (is_open(impl))
90   Вызывает ASIO_HANDLER_OPERATION((reactor_.context(), "descriptor", &impl, impl.descriptor_, "close"))
93   Вызывает reactor_.deregister_descriptor(impl.descriptor_, impl.reactor_data_, (impl.state_ & descriptor_ops::possible_dup) == 0)
96   Объявляет — asio::error_code ignored_ec;
97   Вызывает descriptor_ops::close(impl.descriptor_, impl.state_, ignored_ec)
99   Вызывает reactor_.cleanup_descriptor_data(impl.reactor_data_)
```

<a id="sym-2074107"></a>

## asio::detail::reactive_descriptor_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_descriptor_service.ipp, строка 103 · function

```
asio::error_code asio::detail::reactive_descriptor_service::assign(reactive_descriptor_service::implementation_type & impl,const native_handle_type & native_descriptor,asio::error_code & ec)
```

AST · строки 103–127

```
107 Если (is_open(impl))
109   Записывает в ec значение asio::error::already_open
110   Вызывает ASIO_ERROR_LOCATION(ec)
111   Возвращает ec
114 Если (int err = reactor_.register_descriptor( native_descriptor, impl.reactor_data_))
117   Записывает в ec значение asio::error_code(err, asio::error::get_system_category())
119   Вызывает ASIO_ERROR_LOCATION(ec)
120   Возвращает ec
123 Записывает в impl.descriptor_ значение native_descriptor
124 Записывает в impl.state_ значение descriptor_ops::possible_dup
125 Записывает в ec значение asio::error_code()
126 Возвращает ec
```

<a id="sym-2074108"></a>

## asio::detail::reactive_descriptor_service::close

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_descriptor_service.ipp, строка 129 · function

```
asio::error_code asio::detail::reactive_descriptor_service::close(reactive_descriptor_service::implementation_type & impl,asio::error_code & ec)
```

AST · строки 129–160

```
133 Если (is_open(impl))
135   Вызывает ASIO_HANDLER_OPERATION((reactor_.context(), "descriptor", &impl, impl.descriptor_, "close"))
138   Вызывает reactor_.deregister_descriptor(impl.descriptor_, impl.reactor_data_, (impl.state_ & descriptor_ops::possible_dup) == 0)
141   Вызывает descriptor_ops::close(impl.descriptor_, impl.state_, ec)
143   Вызывает reactor_.cleanup_descriptor_data(impl.reactor_data_)
145 Иначе
147   Записывает в ec значение asio::error_code()
156 Вызывает construct(impl)
158 Вызывает ASIO_ERROR_LOCATION(ec)
159 Возвращает ec
```

<a id="sym-2074109"></a>

## asio::detail::reactive_descriptor_service::release

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_descriptor_service.ipp, строка 163 · function

```
reactive_descriptor_service::native_handle_type asio::detail::reactive_descriptor_service::release(reactive_descriptor_service::implementation_type & impl)
```

AST · строки 163–179

```
166 Объявляет — native_handle_type descriptor = impl.descriptor_;
168 Если (is_open(impl))
170   Вызывает ASIO_HANDLER_OPERATION((reactor_.context(), "descriptor", &impl, impl.descriptor_, "release"))
173   Вызывает reactor_.deregister_descriptor(impl.descriptor_, impl.reactor_data_, false)
174   Вызывает reactor_.cleanup_descriptor_data(impl.reactor_data_)
175   Вызывает construct(impl)
178 Возвращает descriptor
```

<a id="sym-2074110"></a>

## asio::detail::reactive_descriptor_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_descriptor_service.ipp, строка 181 · function

```
asio::error_code asio::detail::reactive_descriptor_service::cancel(reactive_descriptor_service::implementation_type & impl,asio::error_code & ec)
```

AST · строки 181–198

```
185 Если (!is_open(impl))
187   Записывает в ec значение asio::error::bad_descriptor
188   Вызывает ASIO_ERROR_LOCATION(ec)
189   Возвращает ec
192 Вызывает ASIO_HANDLER_OPERATION((reactor_.context(), "descriptor", &impl, impl.descriptor_, "cancel"))
195 Вызывает reactor_.cancel_ops(impl.descriptor_, impl.reactor_data_)
196 Записывает в ec значение asio::error_code()
197 Возвращает ec
```

<a id="sym-2074111"></a>

## asio::detail::reactive_descriptor_service::do_start_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_descriptor_service.ipp, строка 200 · function

```
void asio::detail::reactive_descriptor_service::do_start_op(implementation_type & impl,int op_type,reactor_op * op,bool is_continuation,bool is_non_blocking,bool noop,void (* on_immediate)(operation * op,bool,const void *),const void * immediate_arg)
```

AST · строки 200–218

```
205 Если (!noop)
207   Если ((impl.state_ & descriptor_ops::non_blocking) || descriptor_ops::set_internal_non_blocking( impl.descriptor_, impl.state_, true, op->ec_))
211     Вызывает reactor_.start_op(op_type, impl.descriptor_, impl.reactor_data_, op, is_continuation, is_non_blocking, on_immediate, immediate_arg)
213     Завершает вызов без значения
217 Вызывает on_immediate(op, is_continuation, immediate_arg)
```

<a id="sym-2074112"></a>

## asio::detail::reactive_socket_service_base::reactive_socket_service_base

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_socket_service_base.ipp, строка 31 · function

```
asio::detail::reactive_socket_service_base::reactive_socket_service_base(execution_context & context)
```

AST · строки 31–36

```
33 Инициализирует — : reactor_(use_service<reactor>(context))
35 Вызывает reactor_.init_task()
```

<a id="sym-2074113"></a>

## asio::detail::reactive_socket_service_base::base_shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_socket_service_base.ipp, строка 38 · function

```
void asio::detail::reactive_socket_service_base::base_shutdown()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-2074114"></a>

## asio::detail::reactive_socket_service_base::construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_socket_service_base.ipp, строка 42 · function

```
void asio::detail::reactive_socket_service_base::construct(reactive_socket_service_base::base_implementation_type & impl)
```

AST · строки 42–48

```
45 Записывает в impl.socket_ значение invalid_socket
46 Записывает в impl.state_ значение 0
47 Записывает в impl.reactor_data_ значение reactor::per_descriptor_data()
```

<a id="sym-2074115"></a>

## asio::detail::reactive_socket_service_base::base_move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_socket_service_base.ipp, строка 50 · function

```
void asio::detail::reactive_socket_service_base::base_move_construct(reactive_socket_service_base::base_implementation_type & impl,reactive_socket_service_base::base_implementation_type & other_impl)
```

AST · строки 50–63

```
55 Записывает в impl.socket_ значение other_impl.socket_
56 Записывает в other_impl.socket_ значение invalid_socket
58 Записывает в impl.state_ значение other_impl.state_
59 Записывает в other_impl.state_ значение 0
61 Вызывает reactor_.move_descriptor(impl.socket_, impl.reactor_data_, other_impl.reactor_data_)
```

<a id="sym-2074116"></a>

## asio::detail::reactive_socket_service_base::base_move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_socket_service_base.ipp, строка 65 · function

```
void asio::detail::reactive_socket_service_base::base_move_assign(reactive_socket_service_base::base_implementation_type & impl,reactive_socket_service_base & other_service,reactive_socket_service_base::base_implementation_type & other_impl)
```

AST · строки 65–80

```
70 Вызывает destroy(impl)
72 Записывает в impl.socket_ значение other_impl.socket_
73 Записывает в other_impl.socket_ значение invalid_socket
75 Записывает в impl.state_ значение other_impl.state_
76 Записывает в other_impl.state_ значение 0
78 Вызывает other_service.reactor_.move_descriptor(impl.socket_, impl.reactor_data_, other_impl.reactor_data_)
```

<a id="sym-2074117"></a>

## asio::detail::reactive_socket_service_base::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_socket_service_base.ipp, строка 82 · function

```
void asio::detail::reactive_socket_service_base::destroy(reactive_socket_service_base::base_implementation_type & impl)
```

AST · строки 82–98

```
85 Если (impl.socket_ != invalid_socket)
87   Вызывает ASIO_HANDLER_OPERATION((reactor_.context(), "socket", &impl, impl.socket_, "close"))
90   Вызывает reactor_.deregister_descriptor(impl.socket_, impl.reactor_data_, (impl.state_ & socket_ops::possible_dup) == 0)
93   Объявляет — asio::error_code ignored_ec;
94   Вызывает socket_ops::close(impl.socket_, impl.state_, true, ignored_ec)
96   Вызывает reactor_.cleanup_descriptor_data(impl.reactor_data_)
```

<a id="sym-2074118"></a>

## asio::detail::reactive_socket_service_base::close

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_socket_service_base.ipp, строка 100 · function

```
asio::error_code asio::detail::reactive_socket_service_base::close(reactive_socket_service_base::base_implementation_type & impl,asio::error_code & ec)
```

AST · строки 100–132

```
104 Если (is_open(impl))
106   Вызывает ASIO_HANDLER_OPERATION((reactor_.context(), "socket", &impl, impl.socket_, "close"))
109   Вызывает reactor_.deregister_descriptor(impl.socket_, impl.reactor_data_, (impl.state_ & socket_ops::possible_dup) == 0)
112   Вызывает socket_ops::close(impl.socket_, impl.state_, false, ec)
114   Вызывает reactor_.cleanup_descriptor_data(impl.reactor_data_)
116 Иначе
118   Записывает в ec значение asio::error_code()
129 Вызывает construct(impl)
131 Возвращает ec
```

<a id="sym-2074119"></a>

## asio::detail::reactive_socket_service_base::release

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_socket_service_base.ipp, строка 134 · function

```
socket_type asio::detail::reactive_socket_service_base::release(reactive_socket_service_base::base_implementation_type & impl,asio::error_code & ec)
```

AST · строки 134–153

```
138 Если (!is_open(impl))
140   Записывает в ec значение asio::error::bad_descriptor
141   Возвращает invalid_socket
144 Вызывает ASIO_HANDLER_OPERATION((reactor_.context(), "socket", &impl, impl.socket_, "release"))
147 Вызывает reactor_.deregister_descriptor(impl.socket_, impl.reactor_data_, false)
148 Вызывает reactor_.cleanup_descriptor_data(impl.reactor_data_)
149 Объявляет — socket_type sock = impl.socket_;
150 Вызывает construct(impl)
151 Записывает в ec значение asio::error_code()
152 Возвращает sock
```

<a id="sym-2074120"></a>

## asio::detail::reactive_socket_service_base::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_socket_service_base.ipp, строка 155 · function

```
asio::error_code asio::detail::reactive_socket_service_base::cancel(reactive_socket_service_base::base_implementation_type & impl,asio::error_code & ec)
```

AST · строки 155–171

```
159 Если (!is_open(impl))
161   Записывает в ec значение asio::error::bad_descriptor
162   Возвращает ec
165 Вызывает ASIO_HANDLER_OPERATION((reactor_.context(), "socket", &impl, impl.socket_, "cancel"))
168 Вызывает reactor_.cancel_ops(impl.socket_, impl.reactor_data_)
169 Записывает в ec значение asio::error_code()
170 Возвращает ec
```

<a id="sym-2074121"></a>

## asio::detail::reactive_socket_service_base::do_open

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_socket_service_base.ipp, строка 173 · function

```
asio::error_code asio::detail::reactive_socket_service_base::do_open(reactive_socket_service_base::base_implementation_type & impl,int af,int type,int protocol,asio::error_code & ec)
```

AST · строки 173–203

```
177 Если (is_open(impl))
179   Записывает в ec значение asio::error::already_open
180   Возвращает ec
183 Объявляет — socket_holder sock(socket_ops::socket(af, type, protocol, ec));
184 Если (sock.get() == invalid_socket)
185   Возвращает ec
187 Если (int err = reactor_.register_descriptor(sock.get(), impl.reactor_data_))
189   Записывает в ec значение asio::error_code(err, asio::error::get_system_category())
191   Возвращает ec
194 Записывает в impl.socket_ значение sock.release()
195 Выбор ветви — switch (type)
197   Ветка SOCK_STREAM
197     Записывает в impl.state_ значение socket_ops::stream_oriented
197     Выходит из ближайшего цикла или switch — break;
198   Ветка SOCK_DGRAM
198     Записывает в impl.state_ значение socket_ops::datagram_oriented
198     Выходит из ближайшего цикла или switch — break;
199   Ветка default
199     Записывает в impl.state_ значение 0
199     Выходит из ближайшего цикла или switch — break;
201 Записывает в ec значение asio::error_code()
202 Возвращает ec
```

<a id="sym-2074122"></a>

## asio::detail::reactive_socket_service_base::do_assign

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_socket_service_base.ipp, строка 205 · function

```
asio::error_code asio::detail::reactive_socket_service_base::do_assign(reactive_socket_service_base::base_implementation_type & impl,int type,const reactive_socket_service_base::native_handle_type & native_socket,asio::error_code & ec)
```

AST · строки 205–234

```
210 Если (is_open(impl))
212   Записывает в ec значение asio::error::already_open
213   Возвращает ec
216 Если (int err = reactor_.register_descriptor( native_socket, impl.reactor_data_))
219   Записывает в ec значение asio::error_code(err, asio::error::get_system_category())
221   Возвращает ec
224 Записывает в impl.socket_ значение native_socket
225 Выбор ветви — switch (type)
227   Ветка SOCK_STREAM
227     Записывает в impl.state_ значение socket_ops::stream_oriented
227     Выходит из ближайшего цикла или switch — break;
228   Ветка SOCK_DGRAM
228     Записывает в impl.state_ значение socket_ops::datagram_oriented
228     Выходит из ближайшего цикла или switch — break;
229   Ветка default
229     Записывает в impl.state_ значение 0
229     Выходит из ближайшего цикла или switch — break;
231 Обновляет impl.state_ операцией |= с socket_ops::possible_dup
232 Записывает в ec значение asio::error_code()
233 Возвращает ec
```

<a id="sym-2074123"></a>

## asio::detail::reactive_socket_service_base::do_start_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_socket_service_base.ipp, строка 236 · function

```
void asio::detail::reactive_socket_service_base::do_start_op(reactive_socket_service_base::base_implementation_type & impl,int op_type,reactor_op * op,bool is_continuation,bool is_non_blocking,bool noop,void (* on_immediate)(operation * op,bool,const void *),const void * immediate_arg)
```

AST · строки 236–255

```
242 Если (!noop)
244   Если ((impl.state_ & socket_ops::non_blocking) || socket_ops::set_internal_non_blocking( impl.socket_, impl.state_, true, op->ec_))
248     Вызывает reactor_.start_op(op_type, impl.socket_, impl.reactor_data_, op, is_continuation, is_non_blocking, on_immediate, immediate_arg)
250     Завершает вызов без значения
254 Вызывает on_immediate(op, is_continuation, immediate_arg)
```

<a id="sym-2074124"></a>

## asio::detail::reactive_socket_service_base::do_start_accept_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_socket_service_base.ipp, строка 257 · function

```
void asio::detail::reactive_socket_service_base::do_start_accept_op(reactive_socket_service_base::base_implementation_type & impl,reactor_op * op,bool is_continuation,bool peer_is_open,void (* on_immediate)(operation * op,bool,const void *),const void * immediate_arg)
```

AST · строки 257–273

```
263 Если (!peer_is_open)
265   Вызывает do_start_op(impl, reactor::read_op, op, is_continuation, true, false, on_immediate, immediate_arg)
268 Иначе
270   Записывает в op->ec_ значение asio::error::already_open
271   Вызывает on_immediate(op, is_continuation, immediate_arg)
```

<a id="sym-2074125"></a>

## asio::detail::reactive_socket_service_base::do_start_connect_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/reactive_socket_service_base.ipp, строка 275 · function

```
void asio::detail::reactive_socket_service_base::do_start_connect_op(reactive_socket_service_base::base_implementation_type & impl,reactor_op * op,bool is_continuation,const void * addr,size_t addrlen,void (* on_immediate)(operation * op,bool,const void *),const void * immediate_arg)
```

AST · строки 275–299

```
281 Если ((impl.state_ & socket_ops::non_blocking) || socket_ops::set_internal_non_blocking( impl.socket_, impl.state_, true, op->ec_))
285   Если (socket_ops::connect(impl.socket_, addr, addrlen, op->ec_) != 0)
287     Если (op->ec_ == asio::error::in_progress || op->ec_ == asio::error::would_block)
290       Записывает в op->ec_ значение asio::error_code()
291       Вызывает reactor_.start_op(reactor::connect_op, impl.socket_, impl.reactor_data_, op, is_continuation, false, on_immediate, immediate_arg)
293       Завершает вызов без значения
298 Вызывает on_immediate(op, is_continuation, immediate_arg)
```

<a id="sym-2074126"></a>

## asio::detail::resolver_service_base::work_scheduler_runner::work_scheduler_runner

Source/ThirdParty/asio/1.30.2/asio/detail/impl/resolver_service_base.ipp, строка 29 · function

```
asio::detail::resolver_service_base::work_scheduler_runner::work_scheduler_runner(scheduler_impl & work_scheduler)
```

AST · строки 29–32

```
30 Инициализирует — : work_scheduler_(work_scheduler)
31 Пустое тело функции.
```

<a id="sym-2074127"></a>

## asio::detail::resolver_service_base::work_scheduler_runner::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/impl/resolver_service_base.ipp, строка 34 · function

```
void asio::detail::resolver_service_base::work_scheduler_runner::operator ()()
```

AST · строки 34–38

```
36 Объявляет — asio::error_code ec;
37 Вызывает work_scheduler_.run(ec)
```

<a id="sym-2074128"></a>

## asio::detail::resolver_service_base::resolver_service_base

Source/ThirdParty/asio/1.30.2/asio/detail/impl/resolver_service_base.ipp, строка 44 · function

```
asio::detail::resolver_service_base::resolver_service_base(execution_context & context)
```

AST · строки 44–50

```
45 Инициализирует — : scheduler_(asio::use_service<scheduler_impl>(context)), work_scheduler_(new scheduler_impl(context, -1, false)), work_thread_(0)
49 Вызывает work_scheduler_->work_started()
```

<a id="sym-2074129"></a>

## asio::detail::resolver_service_base::~resolver_service_base

Source/ThirdParty/asio/1.30.2/asio/detail/impl/resolver_service_base.ipp, строка 52 · function

```
asio::detail::resolver_service_base::~resolver_service_base()
```

Передаёт управление base_shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает base_shutdown()
```

<a id="sym-2074130"></a>

## asio::detail::resolver_service_base::base_shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/resolver_service_base.ipp, строка 57 · function

```
void asio::detail::resolver_service_base::base_shutdown()
```

AST · строки 57–70

```
59 Если (work_scheduler_.get())
61   Вызывает work_scheduler_->work_finished()
62   Вызывает work_scheduler_->stop()
63   Если (work_thread_.get())
65     Вызывает work_thread_->join()
66     Вызывает work_thread_.reset()
68   Вызывает work_scheduler_.reset()
```

<a id="sym-2074131"></a>

## asio::detail::resolver_service_base::base_notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/impl/resolver_service_base.ipp, строка 72 · function

```
void asio::detail::resolver_service_base::base_notify_fork(execution_context::fork_event fork_ev)
```

AST · строки 72–88

```
75 Если (work_thread_.get())
77   Если (fork_ev == execution_context::fork_prepare)
79     Вызывает work_scheduler_->stop()
80     Вызывает work_thread_->join()
81     Вызывает work_thread_.reset()
84 Иначе
84   Если (fork_ev != execution_context::fork_prepare)
86     Вызывает work_scheduler_->restart()
```

<a id="sym-2074132"></a>

## asio::detail::resolver_service_base::construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/resolver_service_base.ipp, строка 90 · function

```
void asio::detail::resolver_service_base::construct(resolver_service_base::implementation_type & impl)
```

AST · строки 90–94

```
93 Вызывает impl.reset(static_cast<void*>(0), socket_ops::noop_deleter())
```

<a id="sym-2074133"></a>

## asio::detail::resolver_service_base::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/impl/resolver_service_base.ipp, строка 96 · function

```
void asio::detail::resolver_service_base::destroy(resolver_service_base::implementation_type & impl)
```

AST · строки 96–103

```
99 Вызывает ASIO_HANDLER_OPERATION((scheduler_.context(), "resolver", &impl, 0, "cancel"))
102 Вызывает impl.reset()
```

<a id="sym-2074134"></a>

## asio::detail::resolver_service_base::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/resolver_service_base.ipp, строка 105 · function

```
void asio::detail::resolver_service_base::move_construct(implementation_type & impl,implementation_type & other_impl)
```

AST · строки 105–109

```
108 Записывает в impl значение static_cast<implementation_type&&>(other_impl)
```

<a id="sym-2074135"></a>

## asio::detail::resolver_service_base::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/impl/resolver_service_base.ipp, строка 111 · function

```
void asio::detail::resolver_service_base::move_assign(implementation_type & impl,resolver_service_base &,implementation_type & other_impl)
```

AST · строки 111–116

```
114 Вызывает destroy(impl)
115 Записывает в impl значение static_cast<implementation_type&&>(other_impl)
```

<a id="sym-2074136"></a>

## asio::detail::resolver_service_base::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/impl/resolver_service_base.ipp, строка 118 · function

```
void asio::detail::resolver_service_base::cancel(resolver_service_base::implementation_type & impl)
```

AST · строки 118–125

```
121 Вызывает ASIO_HANDLER_OPERATION((scheduler_.context(), "resolver", &impl, 0, "cancel"))
124 Вызывает impl.reset(static_cast<void*>(0), socket_ops::noop_deleter())
```

<a id="sym-2074137"></a>

## asio::detail::resolver_service_base::start_resolve_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/resolver_service_base.ipp, строка 127 · function

```
void asio::detail::resolver_service_base::start_resolve_op(resolve_op * op)
```

AST · строки 127–141

```
129 Если (ASIO_CONCURRENCY_HINT_IS_LOCKING(SCHEDULER, scheduler_.concurrency_hint()))
132   Вызывает start_work_thread()
133   Вызывает scheduler_.work_started()
134   Вызывает work_scheduler_->post_immediate_completion(op, false)
136 Иначе
138   Записывает в op->ec_ значение asio::error::operation_not_supported
139   Вызывает scheduler_.post_immediate_completion(op, false)
```

<a id="sym-2074138"></a>

## asio::detail::resolver_service_base::start_work_thread

Source/ThirdParty/asio/1.30.2/asio/detail/impl/resolver_service_base.ipp, строка 143 · function

```
void asio::detail::resolver_service_base::start_work_thread()
```

AST · строки 143–151

```
145 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
146 Если (!work_thread_.get())
148   Вызывает work_thread_.reset(new asio::detail::thread( work_scheduler_runner(*work_scheduler_)))
```

<a id="sym-2074139"></a>

## asio::detail::scheduler::thread_function::thread_function

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 41 · function

```
asio::detail::scheduler::thread_function::thread_function(scheduler * s)
```

AST · строки 41–44

```
42 Инициализирует — : this_(s)
43 Пустое тело функции.
```

<a id="sym-2074140"></a>

## asio::detail::scheduler::thread_function::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 46 · function

```
void asio::detail::scheduler::thread_function::operator ()()
```

AST · строки 46–50

```
48 Объявляет — asio::error_code ec;
49 Вызывает this_->run(ec)
```

<a id="sym-2074141"></a>

## asio::detail::scheduler::task_cleanup::~task_cleanup

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 58 · function

```
asio::detail::scheduler::task_cleanup::~task_cleanup()
```

AST · строки 58–74

```
60 Если (this_thread_->private_outstanding_work > 0)
62   Вызывает asio::detail::increment( scheduler_->outstanding_work_, this_thread_->private_outstanding_work)
66 Записывает в this_thread_->private_outstanding_work значение 0
70 Вызывает lock_->lock()
71 Записывает в scheduler_->task_interrupted_ значение true
72 Вызывает scheduler_->op_queue_.push(this_thread_->private_op_queue)
73 Вызывает scheduler_->op_queue_.push(&scheduler_->task_operation_)
```

<a id="sym-2074142"></a>

## asio::detail::scheduler::work_cleanup::~work_cleanup

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 83 · function

```
asio::detail::scheduler::work_cleanup::~work_cleanup()
```

AST · строки 83–104

```
85 Если (this_thread_->private_outstanding_work > 1)
87   Вызывает asio::detail::increment( scheduler_->outstanding_work_, this_thread_->private_outstanding_work - 1)
91 Иначе
91   Если (this_thread_->private_outstanding_work < 1)
93     Вызывает scheduler_->work_finished()
95 Записывает в this_thread_->private_outstanding_work значение 0
97 Ветка препроцессора — #if defined(ASIO_HAS_THREADS)
98   Если (!this_thread_->private_op_queue.empty())
100     Вызывает lock_->lock()
101     Вызывает scheduler_->op_queue_.push(this_thread_->private_op_queue)
```

<a id="sym-2074143"></a>

## asio::detail::scheduler::scheduler

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 111 · function

```
asio::detail::scheduler::scheduler(asio::execution_context & ctx,int concurrency_hint,bool own_thread,get_task_func_type get_task)
```

AST · строки 111–138

```
113 Инициализирует — : asio::detail::execution_context_service_base<scheduler>(ctx), one_thread_(concurrency_hint == 1 || !ASIO_CONCURRENCY_HINT_IS_LOCKING( SCHEDULER, concurrency_hint) || !ASIO_CONCURRENCY_HINT_IS_LOCKING( REACTOR_IO, concurrency_hint)), mutex_(ASIO_CONCURRENCY_HINT_IS_LOCKING( SCHEDULER, concurrency_hint)), task_(0), get_task_(get_task), task_interrupted_(true), outstanding_work_(0), stopped_(false), shutdown_(false), concurrency_hint_(concurrency_hint), thread_(0)
130 Операция — ASIO_HANDLER_TRACKING_INIT
132 Если (own_thread)
134   Операция — ++outstanding_work_
135   Объявляет — asio::detail::signal_blocker sb;
136   Записывает в thread_ значение new asio::detail::thread(thread_function(this))
```

<a id="sym-2074144"></a>

## asio::detail::scheduler::~scheduler

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 140 · function

```
asio::detail::scheduler::~scheduler()
```

AST · строки 140–151

```
142 Если (thread_)
144   Объявляет — mutex::scoped_lock lock(mutex_);
145   Записывает в shutdown_ значение true
146   Вызывает stop_all_threads(lock)
147   Вызывает lock.unlock()
148   Вызывает thread_->join()
149   Операция — delete thread_
```

<a id="sym-2074145"></a>

## asio::detail::scheduler::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 153 · function

```
void asio::detail::scheduler::shutdown()
```

AST · строки 153–180

```
155 Объявляет — mutex::scoped_lock lock(mutex_);
156 Записывает в shutdown_ значение true
157 Если (thread_)
158   Вызывает stop_all_threads(lock)
159 Вызывает lock.unlock()
162 Если (thread_)
164   Вызывает thread_->join()
165   Операция — delete thread_
166   Записывает в thread_ значение 0
170 Цикл с условием — while (!op_queue_.empty())
172   Объявляет — operation* o = op_queue_.front();
173   Вызывает op_queue_.pop()
174   Если (o != &task_operation_)
175     Вызывает o->destroy()
179 Записывает в task_ значение 0
```

<a id="sym-2074146"></a>

## asio::detail::scheduler::init_task

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 182 · function

```
void asio::detail::scheduler::init_task()
```

AST · строки 182–191

```
184 Объявляет — mutex::scoped_lock lock(mutex_);
185 Если (!shutdown_ && !task_)
187   Записывает в task_ значение get_task_(this->context())
188   Вызывает op_queue_.push(&task_operation_)
189   Вызывает wake_one_thread_and_unlock(lock)
```

<a id="sym-2074147"></a>

## asio::detail::scheduler::run

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 193 · function

```
std::size_t asio::detail::scheduler::run(asio::error_code & ec)
```

AST · строки 193–213

```
195 Записывает в ec значение asio::error_code()
196 Если (outstanding_work_ == 0)
198   Вызывает stop()
199   Возвращает 0
202 Объявляет — thread_info this_thread;
203 Записывает в this_thread.private_outstanding_work значение 0
204 Объявляет — thread_call_stack::context ctx(this, this_thread);
206 Объявляет — mutex::scoped_lock lock(mutex_);
208 Объявляет — std::size_t n = 0;
209 Цикл — for (; do_run_one(lock, this_thread, ec); lock.lock())
210   Если (n != (std::numeric_limits<std::size_t>::max)())
211     Операция — ++n
212 Возвращает n
```

<a id="sym-2074148"></a>

## asio::detail::scheduler::run_one

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 215 · function

```
std::size_t asio::detail::scheduler::run_one(asio::error_code & ec)
```

AST · строки 215–231

```
217 Записывает в ec значение asio::error_code()
218 Если (outstanding_work_ == 0)
220   Вызывает stop()
221   Возвращает 0
224 Объявляет — thread_info this_thread;
225 Записывает в this_thread.private_outstanding_work значение 0
226 Объявляет — thread_call_stack::context ctx(this, this_thread);
228 Объявляет — mutex::scoped_lock lock(mutex_);
230 Возвращает do_run_one(lock, this_thread, ec)
```

<a id="sym-2074149"></a>

## asio::detail::scheduler::wait_one

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 233 · function

```
std::size_t asio::detail::scheduler::wait_one(long usec,asio::error_code & ec)
```

AST · строки 233–249

```
235 Записывает в ec значение asio::error_code()
236 Если (outstanding_work_ == 0)
238   Вызывает stop()
239   Возвращает 0
242 Объявляет — thread_info this_thread;
243 Записывает в this_thread.private_outstanding_work значение 0
244 Объявляет — thread_call_stack::context ctx(this, this_thread);
246 Объявляет — mutex::scoped_lock lock(mutex_);
248 Возвращает do_wait_one(lock, this_thread, usec, ec)
```

<a id="sym-2074150"></a>

## asio::detail::scheduler::poll

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 251 · function

```
std::size_t asio::detail::scheduler::poll(asio::error_code & ec)
```

AST · строки 251–280

```
253 Записывает в ec значение asio::error_code()
254 Если (outstanding_work_ == 0)
256   Вызывает stop()
257   Возвращает 0
260 Объявляет — thread_info this_thread;
261 Записывает в this_thread.private_outstanding_work значение 0
262 Объявляет — thread_call_stack::context ctx(this, this_thread);
264 Объявляет — mutex::scoped_lock lock(mutex_);
266 Ветка препроцессора — #if defined(ASIO_HAS_THREADS)
270   Если (one_thread_)
271     Если (thread_info* outer_info = static_cast<thread_info*>(ctx.next_by_key()))
272       Вызывает op_queue_.push(outer_info->private_op_queue)
275 Объявляет — std::size_t n = 0;
276 Цикл — for (; do_poll_one(lock, this_thread, ec); lock.lock())
277   Если (n != (std::numeric_limits<std::size_t>::max)())
278     Операция — ++n
279 Возвращает n
```

<a id="sym-2074151"></a>

## asio::detail::scheduler::poll_one

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 282 · function

```
std::size_t asio::detail::scheduler::poll_one(asio::error_code & ec)
```

AST · строки 282–307

```
284 Записывает в ec значение asio::error_code()
285 Если (outstanding_work_ == 0)
287   Вызывает stop()
288   Возвращает 0
291 Объявляет — thread_info this_thread;
292 Записывает в this_thread.private_outstanding_work значение 0
293 Объявляет — thread_call_stack::context ctx(this, this_thread);
295 Объявляет — mutex::scoped_lock lock(mutex_);
297 Ветка препроцессора — #if defined(ASIO_HAS_THREADS)
301   Если (one_thread_)
302     Если (thread_info* outer_info = static_cast<thread_info*>(ctx.next_by_key()))
303       Вызывает op_queue_.push(outer_info->private_op_queue)
306 Возвращает do_poll_one(lock, this_thread, ec)
```

<a id="sym-2074152"></a>

## asio::detail::scheduler::stop

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 309 · function

```
void asio::detail::scheduler::stop()
```

AST · строки 309–313

```
311 Объявляет — mutex::scoped_lock lock(mutex_);
312 Вызывает stop_all_threads(lock)
```

<a id="sym-2074153"></a>

## asio::detail::scheduler::stopped

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 315 · function

```
bool asio::detail::scheduler::stopped() const
```

AST · строки 315–319

```
317 Объявляет — mutex::scoped_lock lock(mutex_);
318 Возвращает stopped_
```

<a id="sym-2074154"></a>

## asio::detail::scheduler::restart

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 321 · function

```
void asio::detail::scheduler::restart()
```

AST · строки 321–325

```
323 Объявляет — mutex::scoped_lock lock(mutex_);
324 Записывает в stopped_ значение false
```

<a id="sym-2074155"></a>

## asio::detail::scheduler::compensating_work_started

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 327 · function

```
void asio::detail::scheduler::compensating_work_started()
```

AST · строки 327–332

```
329 Объявляет — thread_info_base* this_thread = thread_call_stack::contains(this);
330 Вызывает ASIO_ASSUME(this_thread != 0)
331 Операция — ++static_cast<thread_info*>(this_thread)->private_outstanding_work
```

<a id="sym-2074156"></a>

## asio::detail::scheduler::can_dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 334 · function

```
bool asio::detail::scheduler::can_dispatch()
```

AST · строки 334–337

```
336 Возвращает thread_call_stack::contains(this) != 0
```

<a id="sym-2074157"></a>

## asio::detail::scheduler::capture_current_exception

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 339 · function

```
void asio::detail::scheduler::capture_current_exception()
```

AST · строки 339–343

```
341 Если (thread_info_base* this_thread = thread_call_stack::contains(this))
342   Вызывает this_thread->capture_current_exception()
```

<a id="sym-2074158"></a>

## asio::detail::scheduler::post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 345 · function

```
void asio::detail::scheduler::post_immediate_completion(scheduler::operation * op,bool is_continuation)
```

AST · строки 345–366

```
348 Ветка препроцессора — #if defined(ASIO_HAS_THREADS)
349   Если (one_thread_ || is_continuation)
351     Если (thread_info_base* this_thread = thread_call_stack::contains(this))
353       Операция — ++static_cast<thread_info*>(this_thread)->private_outstanding_work
354       Вызывает static_cast<thread_info*>(this_thread)->private_op_queue.push(op)
355       Завершает вызов без значения
358   Ветка препроцессора — #else // defined(ASIO_HAS_THREADS)
359     Операция — (void)is_continuation
362 Вызывает work_started()
363 Объявляет — mutex::scoped_lock lock(mutex_);
364 Вызывает op_queue_.push(op)
365 Вызывает wake_one_thread_and_unlock(lock)
```

<a id="sym-2074159"></a>

## asio::detail::scheduler::post_immediate_completions

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 368 · function

```
void asio::detail::scheduler::post_immediate_completions(std::size_t n,op_queue<scheduler::operation> & ops,bool is_continuation)
```

AST · строки 368–390

```
371 Ветка препроцессора — #if defined(ASIO_HAS_THREADS)
372   Если (one_thread_ || is_continuation)
374     Если (thread_info_base* this_thread = thread_call_stack::contains(this))
376       Обновляет static_cast<thread_info*>(this_thread)->private_outstanding_work операцией += с static_cast<long>(n)
378       Вызывает static_cast<thread_info*>(this_thread)->private_op_queue.push(ops)
379       Завершает вызов без значения
382   Ветка препроцессора — #else // defined(ASIO_HAS_THREADS)
383     Операция — (void)is_continuation
386 Вызывает increment(outstanding_work_, static_cast<long>(n))
387 Объявляет — mutex::scoped_lock lock(mutex_);
388 Вызывает op_queue_.push(ops)
389 Вызывает wake_one_thread_and_unlock(lock)
```

<a id="sym-2074160"></a>

## asio::detail::scheduler::post_deferred_completion

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 392 · function

```
void asio::detail::scheduler::post_deferred_completion(scheduler::operation * op)
```

AST · строки 392–408

```
394 Ветка препроцессора — #if defined(ASIO_HAS_THREADS)
395   Если (one_thread_)
397     Если (thread_info_base* this_thread = thread_call_stack::contains(this))
399       Вызывает static_cast<thread_info*>(this_thread)->private_op_queue.push(op)
400       Завершает вызов без значения
405 Объявляет — mutex::scoped_lock lock(mutex_);
406 Вызывает op_queue_.push(op)
407 Вызывает wake_one_thread_and_unlock(lock)
```

<a id="sym-2074161"></a>

## asio::detail::scheduler::post_deferred_completions

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 410 · function

```
void asio::detail::scheduler::post_deferred_completions(op_queue<scheduler::operation> & ops)
```

AST · строки 410–430

```
413 Если (!ops.empty())
415   Ветка препроцессора — #if defined(ASIO_HAS_THREADS)
416     Если (one_thread_)
418       Если (thread_info_base* this_thread = thread_call_stack::contains(this))
420         Вызывает static_cast<thread_info*>(this_thread)->private_op_queue.push(ops)
421         Завершает вызов без значения
426   Объявляет — mutex::scoped_lock lock(mutex_);
427   Вызывает op_queue_.push(ops)
428   Вызывает wake_one_thread_and_unlock(lock)
```

<a id="sym-2074162"></a>

## asio::detail::scheduler::do_dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 432 · function

```
void asio::detail::scheduler::do_dispatch(scheduler::operation * op)
```

AST · строки 432–439

```
435 Вызывает work_started()
436 Объявляет — mutex::scoped_lock lock(mutex_);
437 Вызывает op_queue_.push(op)
438 Вызывает wake_one_thread_and_unlock(lock)
```

<a id="sym-2074163"></a>

## asio::detail::scheduler::abandon_operations

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 441 · function

```
void asio::detail::scheduler::abandon_operations(op_queue<scheduler::operation> & ops)
```

AST · строки 441–446

```
444 Объявляет — op_queue<scheduler::operation> ops2;
445 Вызывает ops2.push(ops)
```

<a id="sym-2074164"></a>

## asio::detail::scheduler::do_run_one

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 448 · function

```
std::size_t asio::detail::scheduler::do_run_one(mutex::scoped_lock & lock,scheduler::thread_info & this_thread,const asio::error_code & ec)
```

AST · строки 448–506

```
452 Цикл с условием — while (!stopped_)
454   Если (!op_queue_.empty())
457     Объявляет — operation* o = op_queue_.front();
458     Вызывает op_queue_.pop()
459     Объявляет — bool more_handlers = (!op_queue_.empty());
461     Если (o == &task_operation_)
463       Записывает в task_interrupted_ значение more_handlers
465       Если (more_handlers && !one_thread_)
466         Вызывает wakeup_event_.unlock_and_signal_one(lock)
467       Иначе
468         Вызывает lock.unlock()
470       Объявляет — task_cleanup on_exit = { this, &lock, &this_thread };
471       Операция — (void)on_exit
476       Вызывает task_->run(more_handlers ? 0 : -1, this_thread.private_op_queue)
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
500     Вызывает wakeup_event_.clear(lock)
501     Вызывает wakeup_event_.wait(lock)
505 Возвращает 0
```

<a id="sym-2074165"></a>

## asio::detail::scheduler::do_wait_one

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 508 · function

```
std::size_t asio::detail::scheduler::do_wait_one(mutex::scoped_lock & lock,scheduler::thread_info & this_thread,long usec,const asio::error_code & ec)
```

AST · строки 508–577

```
512 Если (stopped_)
513   Возвращает 0
515 Объявляет — operation* o = op_queue_.front();
516 Если (o == 0)
518   Вызывает wakeup_event_.clear(lock)
519   Вызывает wakeup_event_.wait_for_usec(lock, usec)
520   Записывает в usec значение 0
521   Записывает в o значение op_queue_.front()
524 Если (o == &task_operation_)
526   Вызывает op_queue_.pop()
527   Объявляет — bool more_handlers = (!op_queue_.empty());
529   Записывает в task_interrupted_ значение more_handlers
531   Если (more_handlers && !one_thread_)
532     Вызывает wakeup_event_.unlock_and_signal_one(lock)
533   Иначе
534     Вызывает lock.unlock()
537   Объявляет — task_cleanup on_exit = { this, &lock, &this_thread };
538   Операция — (void)on_exit
543   Вызывает task_->run(more_handlers ? 0 : usec, this_thread.private_op_queue)
546   Записывает в o значение op_queue_.front()
547   Если (o == &task_operation_)
549     Если (!one_thread_)
550       Вызывает wakeup_event_.maybe_unlock_and_signal_one(lock)
551     Возвращает 0
555 Если (o == 0)
556   Возвращает 0
558 Вызывает op_queue_.pop()
559 Объявляет — bool more_handlers = (!op_queue_.empty());
561 Объявляет — std::size_t task_result = o->task_result_;
563 Если (more_handlers && !one_thread_)
564   Вызывает wake_one_thread_and_unlock(lock)
565 Иначе
566   Вызывает lock.unlock()
569 Объявляет — work_cleanup on_exit = { this, &lock, &this_thread };
570 Операция — (void)on_exit
573 Вызывает o->complete(this, ec, task_result)
574 Вызывает this_thread.rethrow_pending_exception()
576 Возвращает 1
```

<a id="sym-2074166"></a>

## asio::detail::scheduler::do_poll_one

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 579 · function

```
std::size_t asio::detail::scheduler::do_poll_one(mutex::scoped_lock & lock,scheduler::thread_info & this_thread,const asio::error_code & ec)
```

AST · строки 579–632

```
583 Если (stopped_)
584   Возвращает 0
586 Объявляет — operation* o = op_queue_.front();
587 Если (o == &task_operation_)
589   Вызывает op_queue_.pop()
590   Вызывает lock.unlock()
593   Объявляет — task_cleanup c = { this, &lock, &this_thread };
594   Операция — (void)c
599   Вызывает task_->run(0, this_thread.private_op_queue)
602   Записывает в o значение op_queue_.front()
603   Если (o == &task_operation_)
605     Вызывает wakeup_event_.maybe_unlock_and_signal_one(lock)
606     Возвращает 0
610 Если (o == 0)
611   Возвращает 0
613 Вызывает op_queue_.pop()
614 Объявляет — bool more_handlers = (!op_queue_.empty());
616 Объявляет — std::size_t task_result = o->task_result_;
618 Если (more_handlers && !one_thread_)
619   Вызывает wake_one_thread_and_unlock(lock)
620 Иначе
621   Вызывает lock.unlock()
624 Объявляет — work_cleanup on_exit = { this, &lock, &this_thread };
625 Операция — (void)on_exit
628 Вызывает o->complete(this, ec, task_result)
629 Вызывает this_thread.rethrow_pending_exception()
631 Возвращает 1
```

<a id="sym-2074167"></a>

## asio::detail::scheduler::stop_all_threads

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 634 · function

```
void asio::detail::scheduler::stop_all_threads(mutex::scoped_lock & lock)
```

AST · строки 634–645

```
637 Записывает в stopped_ значение true
638 Вызывает wakeup_event_.signal_all(lock)
640 Если (!task_interrupted_ && task_)
642   Записывает в task_interrupted_ значение true
643   Вызывает task_->interrupt()
```

<a id="sym-2074168"></a>

## asio::detail::scheduler::wake_one_thread_and_unlock

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 647 · function

```
void asio::detail::scheduler::wake_one_thread_and_unlock(mutex::scoped_lock & lock)
```

AST · строки 647–659

```
650 Если (!wakeup_event_.maybe_unlock_and_signal_one(lock))
652   Если (!task_interrupted_ && task_)
654     Записывает в task_interrupted_ значение true
655     Вызывает task_->interrupt()
657   Вызывает lock.unlock()
```

<a id="sym-2074169"></a>

## asio::detail::scheduler::get_default_task

Source/ThirdParty/asio/1.30.2/asio/detail/impl/scheduler.ipp, строка 661 · function

```
scheduler_task * asio::detail::scheduler::get_default_task(asio::execution_context & ctx)
```

AST · строки 661–668

```
663 Ветка препроцессора — #if defined(ASIO_HAS_IO_URING_AS_DEFAULT)
664   Возвращает &use_service<io_uring_service>(ctx)
665   Ветка препроцессора — #else // defined(ASIO_HAS_IO_URING_AS_DEFAULT)
666     Возвращает &use_service<reactor>(ctx)
```

<a id="sym-2074170"></a>

## asio::detail::select_reactor::post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.hpp, строка 37 · function

```
void asio::detail::select_reactor::post_immediate_completion(operation * op,bool is_continuation) const
```

Передаёт управление scheduler_.post_immediate_completion с аргументами op, is_continuation. Сам вызов записан как отдельная инструкция.

AST · строки 37–41

```
40 Вызывает scheduler_.post_immediate_completion(op, is_continuation)
```

<a id="sym-2074171"></a>

## asio::detail::select_reactor::add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.hpp, строка 44 · function

```
void asio::detail::select_reactor::add_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_add_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает do_add_timer_queue(queue)
```

<a id="sym-2074172"></a>

## asio::detail::select_reactor::remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.hpp, строка 51 · function

```
void asio::detail::select_reactor::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_remove_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает do_remove_timer_queue(queue)
```

<a id="sym-2074173"></a>

## asio::detail::select_reactor::schedule_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.hpp, строка 57 · function

```
void asio::detail::select_reactor::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

AST · строки 57–73

```
61 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
63 Если (shutdown_)
65   Вызывает scheduler_.post_immediate_completion(op, false)
66   Завершает вызов без значения
69 Объявляет — bool earliest = queue.enqueue_timer(time, timer, op);
70 Вызывает scheduler_.work_started()
71 Если (earliest)
72   Вызывает interrupter_.interrupt()
```

<a id="sym-2074174"></a>

## asio::detail::select_reactor::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.hpp, строка 76 · function

```
std::size_t asio::detail::select_reactor::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled)
```

AST · строки 76–86

```
80 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
81 Объявляет — op_queue<operation> ops;
82 Объявляет — std::size_t n = queue.cancel_timer(timer, ops, max_cancelled);
83 Вызывает lock.unlock()
84 Вызывает scheduler_.post_deferred_completions(ops)
85 Возвращает n
```

<a id="sym-2074175"></a>

## asio::detail::select_reactor::cancel_timer_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.hpp, строка 89 · function

```
void asio::detail::select_reactor::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

AST · строки 89–98

```
93 Объявляет — mutex::scoped_lock lock(mutex_);
94 Объявляет — op_queue<operation> ops;
95 Вызывает queue.cancel_timer_by_key(timer, ops, cancellation_key)
96 Вызывает lock.unlock()
97 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2074176"></a>

## asio::detail::select_reactor::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.hpp, строка 101 · function

```
void asio::detail::select_reactor::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

AST · строки 101–111

```
105 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
106 Объявляет — op_queue<operation> ops;
107 Вызывает queue.cancel_timer(target, ops)
108 Вызывает queue.move_timer(target, source)
109 Вызывает lock.unlock()
110 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2074177"></a>

## asio::detail::select_reactor::thread_function::thread_function

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 46 · function

```
asio::detail::select_reactor::thread_function::thread_function(select_reactor * r)
```

AST · строки 46–49

```
47 Инициализирует — : this_(r)
48 Пустое тело функции.
```

<a id="sym-2074178"></a>

## asio::detail::select_reactor::thread_function::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 51 · function

```
void asio::detail::select_reactor::thread_function::operator ()()
```

Передаёт управление this_->run_thread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает this_->run_thread()
```

<a id="sym-2074179"></a>

## asio::detail::select_reactor::select_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 61 · function

```
asio::detail::select_reactor::select_reactor(asio::execution_context & ctx)
```

AST · строки 61–77

```
62 Инициализирует — : execution_context_service_base<select_reactor>(ctx), scheduler_(use_service<scheduler_type>(ctx)), mutex_(), interrupter_(), #if defined(ASIO_HAS_IOCP) stop_thread_(false), thread_(0), restart_reactor_(this), #endif // defined(ASIO_HAS_IOCP) shutdown_(false)
73 Ветка препроцессора — #if defined(ASIO_HAS_IOCP)
74   Объявляет — asio::detail::signal_blocker sb;
75   Записывает в thread_ значение new asio::detail::thread(thread_function(this))
```

<a id="sym-2074180"></a>

## asio::detail::select_reactor::~select_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 79 · function

```
asio::detail::select_reactor::~select_reactor()
```

Передаёт управление shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–82

```
81 Вызывает shutdown()
```

<a id="sym-2074181"></a>

## asio::detail::select_reactor::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 84 · function

```
void asio::detail::select_reactor::shutdown()
```

AST · строки 84–112

```
86 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
87 Записывает в shutdown_ значение true
88 Ветка препроцессора — #if defined(ASIO_HAS_IOCP)
89   Записывает в stop_thread_ значение true
90   Если (thread_)
91     Вызывает interrupter_.interrupt()
93 Вызывает lock.unlock()
95 Ветка препроцессора — #if defined(ASIO_HAS_IOCP)
96   Если (thread_)
98     Вызывает thread_->join()
99     Операция — delete thread_
100     Записывает в thread_ значение 0
104 Объявляет — op_queue<operation> ops;
106 Цикл — for (int i = 0; i < max_ops; ++i)
107   Вызывает op_queue_[i].get_all_operations(ops)
109 Вызывает timer_queues_.get_all_timers(ops)
111 Вызывает scheduler_.abandon_operations(ops)
```

<a id="sym-2074182"></a>

## asio::detail::select_reactor::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 114 · function

```
void asio::detail::select_reactor::notify_fork(asio::execution_context::fork_event fork_ev)
```

AST · строки 114–123

```
117 Ветка препроцессора — #if defined(ASIO_HAS_IOCP)
118   Операция — (void)fork_ev
119   Ветка препроцессора — #else // defined(ASIO_HAS_IOCP)
120     Если (fork_ev == asio::execution_context::fork_child)
121       Вызывает interrupter_.recreate()
```

<a id="sym-2074183"></a>

## asio::detail::select_reactor::init_task

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 125 · function

```
void asio::detail::select_reactor::init_task()
```

Передаёт управление scheduler_.init_task без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает scheduler_.init_task()
```

<a id="sym-2074184"></a>

## asio::detail::select_reactor::register_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 130 · function

```
int asio::detail::select_reactor::register_descriptor(socket_type,select_reactor::per_descriptor_data &)
```

AST · строки 130–134

```
133 Возвращает 0
```

<a id="sym-2074185"></a>

## asio::detail::select_reactor::register_internal_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 136 · function

```
int asio::detail::select_reactor::register_internal_descriptor(int op_type,socket_type descriptor,select_reactor::per_descriptor_data &,reactor_op * op)
```

AST · строки 136–146

```
140 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
142 Вызывает op_queue_[op_type].enqueue_operation(descriptor, op)
143 Вызывает interrupter_.interrupt()
145 Возвращает 0
```

<a id="sym-2074186"></a>

## asio::detail::select_reactor::move_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 148 · function

```
void asio::detail::select_reactor::move_descriptor(socket_type,select_reactor::per_descriptor_data &,select_reactor::per_descriptor_data &)
```

AST · строки 148–152

```
151 Пустое тело функции.
```

<a id="sym-2074187"></a>

## asio::detail::select_reactor::call_post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 154 · function

```
void asio::detail::select_reactor::call_post_immediate_completion(operation * op,bool is_continuation,const void * self)
```

AST · строки 154–159

```
157 Вызывает static_cast<const select_reactor*>(self)->post_immediate_completion( op, is_continuation)
```

<a id="sym-2074188"></a>

## asio::detail::select_reactor::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 161 · function

```
void asio::detail::select_reactor::start_op(int op_type,socket_type descriptor,select_reactor::per_descriptor_data &,reactor_op * op,bool is_continuation,bool,void (* on_immediate)(operation *,bool,const void *),const void * immediate_arg)
```

AST · строки 161–178

```
166 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
168 Если (shutdown_)
170   Вызывает on_immediate(op, is_continuation, immediate_arg)
171   Завершает вызов без значения
174 Объявляет — bool first = op_queue_[op_type].enqueue_operation(descriptor, op);
175 Вызывает scheduler_.work_started()
176 Если (first)
177   Вызывает interrupter_.interrupt()
```

<a id="sym-2074189"></a>

## asio::detail::select_reactor::cancel_ops

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 180 · function

```
void asio::detail::select_reactor::cancel_ops(socket_type descriptor,select_reactor::per_descriptor_data &)
```

AST · строки 180–185

```
183 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
184 Вызывает cancel_ops_unlocked(descriptor, asio::error::operation_aborted)
```

<a id="sym-2074190"></a>

## asio::detail::select_reactor::cancel_ops_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 187 · function

```
void asio::detail::select_reactor::cancel_ops_by_key(socket_type descriptor,select_reactor::per_descriptor_data &,int op_type,void * cancellation_key)
```

AST · строки 187–198

```
191 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
192 Объявляет — op_queue<operation> ops;
193 Объявляет — bool need_interrupt = op_queue_[op_type].cancel_operations_by_key( descriptor, ops, cancellation_key, asio::error::operation_aborted);
195 Вызывает scheduler_.post_deferred_completions(ops)
196 Если (need_interrupt)
197   Вызывает interrupter_.interrupt()
```

<a id="sym-2074191"></a>

## asio::detail::select_reactor::deregister_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 200 · function

```
void asio::detail::select_reactor::deregister_descriptor(socket_type descriptor,select_reactor::per_descriptor_data &,bool)
```

AST · строки 200–205

```
203 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
204 Вызывает cancel_ops_unlocked(descriptor, asio::error::operation_aborted)
```

<a id="sym-2074192"></a>

## asio::detail::select_reactor::deregister_internal_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 207 · function

```
void asio::detail::select_reactor::deregister_internal_descriptor(socket_type descriptor,select_reactor::per_descriptor_data &)
```

AST · строки 207–214

```
210 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
211 Объявляет — op_queue<operation> ops;
212 Цикл — for (int i = 0; i < max_ops; ++i)
213   Вызывает op_queue_[i].cancel_operations(descriptor, ops)
```

<a id="sym-2074193"></a>

## asio::detail::select_reactor::cleanup_descriptor_data

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 216 · function

```
void asio::detail::select_reactor::cleanup_descriptor_data(select_reactor::per_descriptor_data &)
```

AST · строки 216–219

```
218 Пустое тело функции.
```

<a id="sym-2074194"></a>

## asio::detail::select_reactor::run

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 221 · function

```
void asio::detail::select_reactor::run(long usec,op_queue<operation> & ops)
```

AST · строки 221–305

```
223 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
225 Ветка препроцессора — #if defined(ASIO_HAS_IOCP)
227   Если (stop_thread_)
228     Завершает вызов без значения
232 Цикл — for (int i = 0; i < max_select_ops; ++i)
233   Вызывает fd_sets_[i].reset()
234 Вызывает fd_sets_[read_op].set(interrupter_.read_descriptor())
235 Объявляет — socket_type max_fd = 0;
236 Объявляет — bool have_work_to_do = !timer_queues_.all_empty();
237 Цикл — for (int i = 0; i < max_select_ops; ++i)
239   Записывает в have_work_to_do значение have_work_to_do || !op_queue_[i].empty()
240   Вызывает fd_sets_[i].set(op_queue_[i], ops)
241   Если (fd_sets_[i].max_descriptor() > max_fd)
242     Записывает в max_fd значение fd_sets_[i].max_descriptor()
245 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
247   Записывает в have_work_to_do значение have_work_to_do || !op_queue_[connect_op].empty()
248   Вызывает fd_sets_[write_op].set(op_queue_[connect_op], ops)
249   Если (fd_sets_[write_op].max_descriptor() > max_fd)
250     Записывает в max_fd значение fd_sets_[write_op].max_descriptor()
251   Вызывает fd_sets_[except_op].set(op_queue_[connect_op], ops)
252   Если (fd_sets_[except_op].max_descriptor() > max_fd)
253     Записывает в max_fd значение fd_sets_[except_op].max_descriptor()
258 Если (!usec && !have_work_to_do)
259   Завершает вызов без значения
262 Объявляет — timeval tv_buf = { 0, 0 };
263 Объявляет — timeval* tv = usec ? get_timeout(usec, tv_buf) : &tv_buf;
265 Вызывает lock.unlock()
268 Объявляет — asio::error_code ec;
269 Объявляет — int retval = socket_ops::select(static_cast<int>(max_fd + 1), fd_sets_[read_op], fd_sets_[write_op], fd_sets_[except_op], tv, ec);
273 Если (retval > 0 && fd_sets_[read_op].is_set(interrupter_.read_descriptor()))
275   Если (!interrupter_.reset())
277     Вызывает lock.lock()
278     Ветка препроцессора — #if defined(ASIO_HAS_IOCP)
279       Записывает в stop_thread_ значение true
280       Вызывает scheduler_.post_immediate_completion(&restart_reactor_, false)
281       Ветка препроцессора — #else // defined(ASIO_HAS_IOCP)
282         Вызывает interrupter_.recreate()
285   Операция — --retval
288 Вызывает lock.lock()
291 Если (retval > 0)
293   Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
295     Вызывает fd_sets_[except_op].perform(op_queue_[connect_op], ops)
296     Вызывает fd_sets_[write_op].perform(op_queue_[connect_op], ops)
301   Цикл — for (int i = max_select_ops - 1; i >= 0; --i)
302     Вызывает fd_sets_[i].perform(op_queue_[i], ops)
304 Вызывает timer_queues_.get_ready_timers(ops)
```

<a id="sym-2074195"></a>

## asio::detail::select_reactor::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 307 · function

```
void asio::detail::select_reactor::interrupt()
```

Передаёт управление interrupter_.interrupt без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 307–310

```
309 Вызывает interrupter_.interrupt()
```

<a id="sym-2074196"></a>

## asio::detail::select_reactor::run_thread

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 313 · function

```
void asio::detail::select_reactor::run_thread()
```

AST · строки 313–324

```
315 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
316 Цикл с условием — while (!stop_thread_)
318   Вызывает lock.unlock()
319   Объявляет — op_queue<operation> ops;
320   Вызывает run(-1, ops)
321   Вызывает scheduler_.post_deferred_completions(ops)
322   Вызывает lock.lock()
```

<a id="sym-2074197"></a>

## asio::detail::select_reactor::restart_reactor::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 326 · function

```
void asio::detail::select_reactor::restart_reactor::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

Границы Ctags · строки 326–349

```
329 Если (owner)
331   Объявляет — select_reactor* reactor = static_cast<restart_reactor*>(base)->reactor_;
333   Если (reactor->thread_)
335     Вызывает reactor->thread_->join()
336     Операция — delete reactor->thread_
337     Записывает в reactor->thread_ значение 0
340   Объявляет — asio::detail::mutex::scoped_lock lock(reactor->mutex_);
341   Вызывает reactor->interrupter_.recreate()
342   Записывает в reactor->stop_thread_ значение false
343   Вызывает lock.unlock()
345   Объявляет — asio::detail::signal_blocker sb;
346   Записывает в reactor->thread_ значение new asio::detail::thread(thread_function(reactor))
```

<a id="sym-2074198"></a>

## asio::detail::select_reactor::do_add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 352 · function

```
void asio::detail::select_reactor::do_add_timer_queue(timer_queue_base & queue)
```

AST · строки 352–356

```
354 Объявляет — mutex::scoped_lock lock(mutex_);
355 Вызывает timer_queues_.insert(&queue)
```

<a id="sym-2074199"></a>

## asio::detail::select_reactor::do_remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 358 · function

```
void asio::detail::select_reactor::do_remove_timer_queue(timer_queue_base & queue)
```

AST · строки 358–362

```
360 Объявляет — mutex::scoped_lock lock(mutex_);
361 Вызывает timer_queues_.erase(&queue)
```

<a id="sym-2074200"></a>

## asio::detail::select_reactor::get_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 364 · function

```
timeval * asio::detail::select_reactor::get_timeout(long usec,timeval & tv)
```

AST · строки 364–374

```
368 Объявляет — const long max_usec = 5 * 60 * 1000 * 1000;
369 Записывает в usec значение timer_queues_.wait_duration_usec( (usec < 0 || max_usec < usec) ? max_usec : usec)
371 Записывает в tv.tv_sec значение usec / 1000000
372 Записывает в tv.tv_usec значение usec % 1000000
373 Возвращает &tv
```

<a id="sym-2074201"></a>

## asio::detail::select_reactor::cancel_ops_unlocked

Source/ThirdParty/asio/1.30.2/asio/detail/impl/select_reactor.ipp, строка 376 · function

```
void asio::detail::select_reactor::cancel_ops_unlocked(socket_type descriptor,const asio::error_code & ec)
```

AST · строки 376–387

```
379 Объявляет — bool need_interrupt = false;
380 Объявляет — op_queue<operation> ops;
381 Цикл — for (int i = 0; i < max_ops; ++i)
382   Записывает в need_interrupt значение op_queue_[i].cancel_operations( descriptor, ops, ec) || need_interrupt
384 Вызывает scheduler_.post_deferred_completions(ops)
385 Если (need_interrupt)
386   Вызывает interrupter_.interrupt()
```

<a id="sym-2074202"></a>

## asio::detail::service_registry::use_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.hpp, строка 24 · function

```
Service & asio::detail::service_registry::use_service()
```

Границы Ctags · строки 24–30

```
26 Объявляет — execution_context::service::key key;
27 Вызывает init_key<Service>(key, 0)
28 Объявляет — factory_type factory = &service_registry::create<Service, execution_context>;
29 Возвращает *static_cast<Service*>(do_use_service(key, factory, &owner_))
```

<a id="sym-2074203"></a>

## asio::detail::service_registry::use_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.hpp, строка 33 · function

```
Service & asio::detail::service_registry::use_service(io_context & owner)
```

Границы Ctags · строки 33–39

```
35 Объявляет — execution_context::service::key key;
36 Вызывает init_key<Service>(key, 0)
37 Объявляет — factory_type factory = &service_registry::create<Service, io_context>;
38 Возвращает *static_cast<Service*>(do_use_service(key, factory, &owner))
```

<a id="sym-2074204"></a>

## asio::detail::service_registry::add_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.hpp, строка 42 · function

```
void asio::detail::service_registry::add_service(Service * new_service)
```

AST · строки 42–47

```
44 Объявляет — execution_context::service::key key;
45 Вызывает init_key<Service>(key, 0)
46 Возвращает do_add_service(key, new_service)
```

<a id="sym-2074205"></a>

## asio::detail::service_registry::has_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.hpp, строка 50 · function

```
bool asio::detail::service_registry::has_service() const
```

AST · строки 50–55

```
52 Объявляет — execution_context::service::key key;
53 Вызывает init_key<Service>(key, 0)
54 Возвращает do_has_service(key)
```

<a id="sym-2074206"></a>

## asio::detail::service_registry::init_key

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.hpp, строка 58 · function

```
void asio::detail::service_registry::init_key(execution_context::service::key & key,...)
```

Передаёт управление init_key_from_id с аргументами key, Service::id. Сам вызов записан как отдельная инструкция.

AST · строки 58–62

```
61 Вызывает init_key_from_id(key, Service::id)
```

<a id="sym-2074207"></a>

## asio::detail::service_registry::init_key

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.hpp, строка 66 · function

```
void asio::detail::service_registry::init_key(execution_context::service::key & key,enable_if_t<is_base_of<typename Service::key_type,Service>::value> *)
```

AST · строки 66–71

```
69 Записывает в key.type_info_ значение &typeid(typeid_wrapper<Service>)
70 Записывает в key.id_ значение 0
```

<a id="sym-2074208"></a>

## asio::detail::service_registry::init_key_from_id

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.hpp, строка 74 · function

```
void asio::detail::service_registry::init_key_from_id(execution_context::service::key & key,const service_id<Service> &)
```

AST · строки 74–79

```
77 Записывает в key.type_info_ значение &typeid(typeid_wrapper<Service>)
78 Записывает в key.id_ значение 0
```

<a id="sym-2074209"></a>

## asio::detail::service_registry::create

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.hpp, строка 83 · function

```
execution_context::service * asio::detail::service_registry::create(void * owner)
```

AST · строки 83–86

```
85 Возвращает new Service(*static_cast<Owner*>(owner))
```

<a id="sym-2074210"></a>

## asio::detail::service_registry::service_registry

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.ipp, строка 28 · function

```
asio::detail::service_registry::service_registry(execution_context & owner)
```

AST · строки 28–32

```
29 Инициализирует — : owner_(owner), first_service_(0)
31 Пустое тело функции.
```

<a id="sym-2074211"></a>

## asio::detail::service_registry::~service_registry

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.ipp, строка 34 · function

```
asio::detail::service_registry::~service_registry()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-2074212"></a>

## asio::detail::service_registry::shutdown_services

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.ipp, строка 38 · function

```
void asio::detail::service_registry::shutdown_services()
```

AST · строки 38–46

```
40 Объявляет — execution_context::service* service = first_service_;
41 Цикл с условием — while (service)
43   Вызывает service->shutdown()
44   Записывает в service значение service->next_
```

<a id="sym-2074213"></a>

## asio::detail::service_registry::destroy_services

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.ipp, строка 48 · function

```
void asio::detail::service_registry::destroy_services()
```

AST · строки 48–56

```
50 Цикл с условием — while (first_service_)
52   Объявляет — execution_context::service* next_service = first_service_->next_;
53   Вызывает destroy(first_service_)
54   Записывает в first_service_ значение next_service
```

<a id="sym-2074214"></a>

## asio::detail::service_registry::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.ipp, строка 58 · function

```
void asio::detail::service_registry::notify_fork(execution_context::fork_event fork_ev)
```

AST · строки 58–85

```
63 Объявляет — std::vector<execution_context::service*> services;
65 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
66 Объявляет — execution_context::service* service = first_service_;
67 Цикл с условием — while (service)
69   Вызывает services.push_back(service)
70   Записывает в service значение service->next_
78 Объявляет — std::size_t num_services = services.size();
79 Если (fork_ev == execution_context::fork_prepare)
80   Цикл — for (std::size_t i = 0; i < num_services; ++i)
81     Вызывает services[i]->notify_fork(fork_ev)
82 Иначе
83   Цикл — for (std::size_t i = num_services; i > 0; --i)
84     Вызывает services[i - 1]->notify_fork(fork_ev)
```

<a id="sym-2074215"></a>

## asio::detail::service_registry::init_key_from_id

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.ipp, строка 87 · function

```
void asio::detail::service_registry::init_key_from_id(execution_context::service::key & key,const execution_context::id & id)
```

AST · строки 87–92

```
90 Записывает в key.type_info_ значение 0
91 Записывает в key.id_ значение &id
```

<a id="sym-2074216"></a>

## asio::detail::service_registry::keys_match

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.ipp, строка 94 · function

```
bool asio::detail::service_registry::keys_match(const execution_context::service::key & key1,const execution_context::service::key & key2)
```

AST · строки 94–105

```
98 Если (key1.id_ && key2.id_)
99   Если (key1.id_ == key2.id_)
100     Возвращает true
101 Если (key1.type_info_ && key2.type_info_)
102   Если (*key1.type_info_ == *key2.type_info_)
103     Возвращает true
104 Возвращает false
```

<a id="sym-2074217"></a>

## asio::detail::service_registry::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.ipp, строка 107 · function

```
void asio::detail::service_registry::destroy(execution_context::service * service)
```

AST · строки 107–110

```
109 Операция — delete service
```

<a id="sym-2074218"></a>

## asio::detail::service_registry::do_use_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.ipp, строка 112 · function

```
execution_context::service * asio::detail::service_registry::do_use_service(const execution_context::service::key & key,factory_type factory,void * owner)
```

AST · строки 112–150

```
116 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
119 Объявляет — execution_context::service* service = first_service_;
120 Цикл с условием — while (service)
122   Если (keys_match(service->key_, key))
123     Возвращает service
124   Записывает в service значение service->next_
130 Вызывает lock.unlock()
131 Объявляет — auto_service_ptr new_service = { factory(owner) };
132 Записывает в new_service.ptr_->key_ значение key
133 Вызывает lock.lock()
137 Записывает в service значение first_service_
138 Цикл с условием — while (service)
140   Если (keys_match(service->key_, key))
141     Возвращает service
142   Записывает в service значение service->next_
146 Записывает в new_service.ptr_->next_ значение first_service_
147 Записывает в first_service_ значение new_service.ptr_
148 Записывает в new_service.ptr_ значение 0
149 Возвращает first_service_
```

<a id="sym-2074219"></a>

## asio::detail::service_registry::do_add_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.ipp, строка 152 · function

```
void asio::detail::service_registry::do_add_service(const execution_context::service::key & key,execution_context::service * new_service)
```

AST · строки 152–174

```
156 Если (&owner_ != &new_service->context())
157   Вызывает asio::detail::throw_exception(invalid_service_owner())
159 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
162 Объявляет — execution_context::service* service = first_service_;
163 Цикл с условием — while (service)
165   Если (keys_match(service->key_, key))
166     Вызывает asio::detail::throw_exception(service_already_exists())
167   Записывает в service значение service->next_
171 Записывает в new_service->key_ значение key
172 Записывает в new_service->next_ значение first_service_
173 Записывает в first_service_ значение new_service
```

<a id="sym-2074220"></a>

## asio::detail::service_registry::do_has_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/service_registry.ipp, строка 176 · function

```
bool asio::detail::service_registry::do_has_service(const execution_context::service::key & key) const
```

AST · строки 176–190

```
179 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
181 Объявляет — execution_context::service* service = first_service_;
182 Цикл с условием — while (service)
184   Если (keys_match(service->key_, key))
185     Возвращает true
186   Записывает в service значение service->next_
189 Возвращает false
```

<a id="sym-2074221"></a>

## asio::detail::get_signal_state

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 62 · function

```
signal_state * asio::detail::get_signal_state()
```

AST · строки 62–68

```
64 Объявляет — static signal_state state = { ASIO_STATIC_MUTEX_INIT, -1, -1, false, 0, { 0 }, { signal_set_base::flags_t() } };
67 Возвращает &state
```

<a id="sym-2074222"></a>

## asio::detail::asio_signal_handler

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 70 · function

```
void asio::detail::asio_signal_handler(int signal_number)
```

AST · строки 70–92

```
72 Ветка препроцессора — #if defined(ASIO_WINDOWS) \
75   Вызывает signal_set_service::deliver_signal(signal_number)
76   Ветка препроцессора — #else // defined(ASIO_WINDOWS)
79     Объявляет — int saved_errno = errno;
80     Объявляет — signal_state* state = get_signal_state();
81     Объявляет — signed_size_type result = ::write(state->write_descriptor_, &signal_number, sizeof(signal_number));
83     Операция — (void)result
84     Записывает в errno значение saved_errno
89 Ветка препроцессора — #if defined(ASIO_HAS_SIGNAL) && !defined(ASIO_HAS_SIGACTION)
90   Вызывает ::signal(signal_number, asio_signal_handler)
```

<a id="sym-2074223"></a>

## asio::detail::signal_set_service::pipe_read_op::pipe_read_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 106 · function

```
asio::detail::signal_set_service::pipe_read_op::pipe_read_op()
```

AST · строки 106–110

```
107 Инициализирует — : io_uring_operation(asio::error_code(), &pipe_read_op::do_prepare, &pipe_read_op::do_perform, pipe_read_op::do_complete)
109 Пустое тело функции.
```

<a id="sym-2074224"></a>

## asio::detail::signal_set_service::pipe_read_op::do_prepare

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 112 · function

```
void asio::detail::signal_set_service::pipe_read_op::do_prepare(io_uring_operation *,::io_uring_sqe * sqe)
```

AST · строки 112–118

```
114 Объявляет — signal_state* state = get_signal_state();
116 Объявляет — int fd = state->read_descriptor_;
117 Вызывает ::io_uring_prep_poll_add(sqe, fd, POLLIN)
```

<a id="sym-2074225"></a>

## asio::detail::signal_set_service::pipe_read_op::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 120 · function

```
bool asio::detail::signal_set_service::pipe_read_op::do_perform(io_uring_operation *,bool)
```

AST · строки 120–131

```
122 Объявляет — signal_state* state = get_signal_state();
124 Объявляет — int fd = state->read_descriptor_;
125 Объявляет — int signal_number = 0;
126 Цикл с условием — while (::read(fd, &signal_number, sizeof(int)) == sizeof(int))
127   Если (signal_number >= 0 && signal_number < max_signal_number)
128     Вызывает signal_set_service::deliver_signal(signal_number)
130 Возвращает false
```

<a id="sym-2074226"></a>

## asio::detail::signal_set_service::pipe_read_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 153 · function

```
void asio::detail::signal_set_service::pipe_read_op::do_complete(void *,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 153–159

```
157 Объявляет — pipe_read_op* o(static_cast<pipe_read_op*>(base));
158 Операция — delete o
```

<a id="sym-2074227"></a>

## asio::detail::signal_set_service::signal_set_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 165 · function

```
asio::detail::signal_set_service::signal_set_service(execution_context & context)
```

AST · строки 165–200

```
166 Инициализирует — : execution_context_service_base<signal_set_service>(context), scheduler_(asio::use_service<scheduler_impl>(context)), #if !defined(ASIO_WINDOWS) \ && !defined(ASIO_WINDOWS_RUNTIME) \ && !defined(__CYGWIN__) # if defined(ASIO_HAS_IO_URING_AS_DEFAULT) io_uring_service_(asio::use_service<io_uring_service>(context)), # else // defined(ASIO_HAS_IO_URING_AS_DEFAULT) reactor_(asio::use_service<reactor>(context)), # endif // defined(ASIO_HAS_IO_URING_AS_DEFAULT) #endif // !defined(ASIO_WINDOWS) // && !defined(ASIO_WINDOWS_RUNTIME) // && !defined(__CYGWIN__) next_(0), prev_(0)
182 Вызывает get_signal_state()->mutex_.init()
184 Ветка препроцессора — #if !defined(ASIO_WINDOWS) \
187   Ветка препроцессора — # if defined(ASIO_HAS_IO_URING_AS_DEFAULT)
188     Вызывает io_uring_service_.init_task()
189     Ветка препроцессора — # else // defined(ASIO_HAS_IO_URING_AS_DEFAULT)
190       Вызывает reactor_.init_task()
196 Цикл — for (int i = 0; i < max_signal_number; ++i)
197   Записывает в registrations_[i] значение 0
199 Вызывает add_service(this)
```

<a id="sym-2074228"></a>

## asio::detail::signal_set_service::~signal_set_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 202 · function

```
asio::detail::signal_set_service::~signal_set_service()
```

Передаёт управление remove_service с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает remove_service(this)
```

<a id="sym-2074229"></a>

## asio::detail::signal_set_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 207 · function

```
void asio::detail::signal_set_service::shutdown()
```

AST · строки 207–224

```
209 Вызывает remove_service(this)
211 Объявляет — op_queue<operation> ops;
213 Цикл — for (int i = 0; i < max_signal_number; ++i)
215   Объявляет — registration* reg = registrations_[i];
216   Цикл с условием — while (reg)
218     Вызывает ops.push(*reg->queue_)
219     Записывает в reg значение reg->next_in_table_
223 Вызывает scheduler_.abandon_operations(ops)
```

<a id="sym-2074230"></a>

## asio::detail::signal_set_service::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 226 · function

```
void asio::detail::signal_set_service::notify_fork(execution_context::fork_event fork_ev)
```

AST · строки 226–296

```
228 Ветка препроцессора — #if !defined(ASIO_WINDOWS) \
231   Объявляет — signal_state* state = get_signal_state();
232   Объявляет — static_mutex::scoped_lock lock(state->mutex_);
234   Выбор ветви — switch (fork_ev)
236     Ветка execution_context::fork_prepare
238       Объявляет — int read_descriptor = state->read_descriptor_;
239       Записывает в state->fork_prepared_ значение true
240       Вызывает lock.unlock()
241       Ветка препроцессора — # if defined(ASIO_HAS_IO_URING_AS_DEFAULT)
242         Операция — (void)read_descriptor
243         Вызывает io_uring_service_.deregister_io_object(io_object_data_)
244         Вызывает io_uring_service_.cleanup_io_object(io_object_data_)
245         Ветка препроцессора — # else // defined(ASIO_HAS_IO_URING_AS_DEFAULT)
246           Вызывает reactor_.deregister_internal_descriptor(read_descriptor, reactor_data_)
247           Вызывает reactor_.cleanup_descriptor_data(reactor_data_)
250       Выходит из ближайшего цикла или switch — break;
251     Ветка execution_context::fork_parent
252       Если (state->fork_prepared_)
254         Объявляет — int read_descriptor = state->read_descriptor_;
255         Записывает в state->fork_prepared_ значение false
256         Вызывает lock.unlock()
257         Ветка препроцессора — # if defined(ASIO_HAS_IO_URING_AS_DEFAULT)
258           Операция — (void)read_descriptor
259           Вызывает io_uring_service_.register_internal_io_object(io_object_data_, io_uring_service::read_op, new pipe_read_op)
261           Ветка препроцессора — # else // defined(ASIO_HAS_IO_URING_AS_DEFAULT)
262             Вызывает reactor_.register_internal_descriptor(reactor::read_op, read_descriptor, reactor_data_, new pipe_read_op)
266       Выходит из ближайшего цикла или switch — break;
267     Ветка execution_context::fork_child
268       Если (state->fork_prepared_)
270         Объявляет — asio::detail::signal_blocker blocker;
271         Вызывает close_descriptors()
272         Вызывает open_descriptors()
273         Объявляет — int read_descriptor = state->read_descriptor_;
274         Записывает в state->fork_prepared_ значение false
275         Вызывает lock.unlock()
276         Ветка препроцессора — # if defined(ASIO_HAS_IO_URING_AS_DEFAULT)
277           Операция — (void)read_descriptor
278           Вызывает io_uring_service_.register_internal_io_object(io_object_data_, io_uring_service::read_op, new pipe_read_op)
280           Ветка препроцессора — # else // defined(ASIO_HAS_IO_URING_AS_DEFAULT)
281             Вызывает reactor_.register_internal_descriptor(reactor::read_op, read_descriptor, reactor_data_, new pipe_read_op)
285       Выходит из ближайшего цикла или switch — break;
286     Ветка default
287       Выходит из ближайшего цикла или switch — break;
289   Ветка препроцессора — #else // !defined(ASIO_WINDOWS)
292     Операция — (void)fork_ev
```

<a id="sym-2074231"></a>

## asio::detail::signal_set_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 298 · function

```
void asio::detail::signal_set_service::construct(signal_set_service::implementation_type & impl)
```

Выполняет присваивание impl.signals_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 298–302

```
301 Записывает в impl.signals_ значение 0
```

<a id="sym-2074232"></a>

## asio::detail::signal_set_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 304 · function

```
void asio::detail::signal_set_service::destroy(signal_set_service::implementation_type & impl)
```

AST · строки 304–310

```
307 Объявляет — asio::error_code ignored_ec;
308 Вызывает clear(impl, ignored_ec)
309 Вызывает cancel(impl, ignored_ec)
```

<a id="sym-2074233"></a>

## asio::detail::signal_set_service::add

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 312 · function

```
asio::error_code asio::detail::signal_set_service::add(signal_set_service::implementation_type & impl,int signal_number,signal_set_base::flags_t f,asio::error_code & ec)
```

AST с фрагментами · строки 312–427

```
317 Если (signal_number < 0 || signal_number >= max_signal_number)
319   Записывает в ec значение asio::error::invalid_argument
320   Возвращает ec
324 Ветка препроцессора — #if !defined(ASIO_HAS_SIGACTION)
325   Если (f != signal_set_base::flags::dont_care)
327     Записывает в ec значение asio::error::operation_not_supported
328     Возвращает ec
332 Объявляет — signal_state* state = get_signal_state();
333 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
336 Объявляет — registration** insertion_point = &impl.signals_;
337 Объявляет — registration* next = impl.signals_;
338 Цикл с условием — while (next && next->signal_number_ < signal_number)
340   Записывает в insertion_point значение &next->next_in_set_
341   Записывает в next значение next->next_in_set_
345 Если (next == 0 || next->signal_number_ != signal_number)
347   Объявляет — registration* new_registration = new registration;
349   Ветка препроцессора — #if defined(ASIO_HAS_SIGNAL) || defined(ASIO_HAS_SIGACTION)
351     Если (state->registration_count_[signal_number] == 0)
353       Ветка препроцессора — # if defined(ASIO_HAS_SIGACTION)
354         Объявляет — using namespace std;
355         Объявляет — struct sigaction sa;
356         Вызывает memset(&sa, 0, sizeof(sa))
357         Записывает в sa.sa_handler значение asio_signal_handler
358         Вызывает sigfillset(&sa.sa_mask)
359         Если (f != signal_set_base::flags::dont_care)
360           Записывает в sa.sa_flags значение static_cast<int>(f)
361         Если (::sigaction(signal_number, &sa, 0) == -1)
363           Если (::signal(signal_number, asio_signal_handler) == SIG_ERR)
363             Операция — 
366       Ветка препроцессора — # if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
367         Записывает в ec значение asio::error::invalid_argument
368         Ветка препроцессора — # else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
369           Записывает в ec значение asio::error_code(errno, asio::error::get_system_category())
372       Операция — delete new_registration
373       Возвращает ec
375       Ветка препроцессора — # if defined(ASIO_HAS_SIGACTION)
376         Записывает в state->flags_[signal_number] значение f
379     Ветка препроцессора — # if defined(ASIO_HAS_SIGACTION)
381       Объявляет — else if (f != signal_set_base::flags::dont_care)
383       Если (f != state->flags_[signal_number])
385         Объявляет — using namespace std;
386         Если (state->flags_[signal_number] != signal_set_base::flags::dont_care)
388           Записывает в ec значение asio::error::invalid_argument
389           Операция — delete new_registration
390           Возвращает ec
392         Объявляет — struct sigaction sa;
393         Вызывает memset(&sa, 0, sizeof(sa))
394         Записывает в sa.sa_handler значение asio_signal_handler
395         Вызывает sigfillset(&sa.sa_mask)
396         Записывает в sa.sa_flags значение static_cast<int>(f)
397         Если (::sigaction(signal_number, &sa, 0) == -1)
399           Записывает в ec значение asio::error_code(errno, asio::error::get_system_category())
401           Операция — delete new_registration
402           Возвращает ec
404         Записывает в state->flags_[signal_number] значение f
411   Записывает в new_registration->signal_number_ значение signal_number
412   Записывает в new_registration->queue_ значение &impl.queue_
413   Записывает в new_registration->next_in_set_ значение next
414   Записывает в *insertion_point значение new_registration
417   Записывает в new_registration->next_in_table_ значение registrations_[signal_number]
418   Если (registrations_[signal_number])
419     Записывает в registrations_[signal_number]->prev_in_table_ значение new_registration
420   Записывает в registrations_[signal_number] значение new_registration
422   Операция — ++state->registration_count_[signal_number]
425 Записывает в ec значение asio::error_code()
426 Возвращает ec
```

<a id="sym-2074234"></a>

## asio::detail::signal_set_service::remove

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 429 · function

```
asio::error_code asio::detail::signal_set_service::remove(signal_set_service::implementation_type & impl,int signal_number,asio::error_code & ec)
```

AST с фрагментами · строки 429–500

```
434 Если (signal_number < 0 || signal_number >= max_signal_number)
436   Записывает в ec значение asio::error::invalid_argument
437   Возвращает ec
440 Объявляет — signal_state* state = get_signal_state();
441 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
444 Объявляет — registration** deletion_point = &impl.signals_;
445 Объявляет — registration* reg = impl.signals_;
446 Цикл с условием — while (reg && reg->signal_number_ < signal_number)
448   Записывает в deletion_point значение &reg->next_in_set_
449   Записывает в reg значение reg->next_in_set_
452 Если (reg != 0 && reg->signal_number_ == signal_number)
454   Ветка препроцессора — #if defined(ASIO_HAS_SIGNAL) || defined(ASIO_HAS_SIGACTION)
456     Если (state->registration_count_[signal_number] == 1)
458       Ветка препроцессора — # if defined(ASIO_HAS_SIGACTION)
459         Объявляет — using namespace std;
460         Объявляет — struct sigaction sa;
461         Вызывает memset(&sa, 0, sizeof(sa))
462         Записывает в sa.sa_handler значение SIG_DFL
463         Если (::sigaction(signal_number, &sa, 0) == -1)
465           Если (::signal(signal_number, SIG_DFL) == SIG_ERR)
465             Операция — 
468       Ветка препроцессора — # if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
469         Записывает в ec значение asio::error::invalid_argument
470         Ветка препроцессора — # else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
471           Записывает в ec значение asio::error_code(errno, asio::error::get_system_category())
474       Возвращает ec
476       Ветка препроцессора — # if defined(ASIO_HAS_SIGACTION)
477         Записывает в state->flags_[signal_number] значение signal_set_base::flags_t()
483   Записывает в *deletion_point значение reg->next_in_set_
486   Если (registrations_[signal_number] == reg)
487     Записывает в registrations_[signal_number] значение reg->next_in_table_
488   Если (reg->prev_in_table_)
489     Записывает в reg->prev_in_table_->next_in_table_ значение reg->next_in_table_
490   Если (reg->next_in_table_)
491     Записывает в reg->next_in_table_->prev_in_table_ значение reg->prev_in_table_
493   Операция — --state->registration_count_[signal_number]
495   Операция — delete reg
498 Записывает в ec значение asio::error_code()
499 Возвращает ec
```

<a id="sym-2074235"></a>

## asio::detail::signal_set_service::clear

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 502 · function

```
asio::error_code asio::detail::signal_set_service::clear(signal_set_service::implementation_type & impl,asio::error_code & ec)
```

AST с фрагментами · строки 502–555

```
506 Объявляет — signal_state* state = get_signal_state();
507 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
509 Цикл с условием — while (registration* reg = impl.signals_)
511   Ветка препроцессора — #if defined(ASIO_HAS_SIGNAL) || defined(ASIO_HAS_SIGACTION)
513     Если (state->registration_count_[reg->signal_number_] == 1)
515       Ветка препроцессора — # if defined(ASIO_HAS_SIGACTION)
516         Объявляет — using namespace std;
517         Объявляет — struct sigaction sa;
518         Вызывает memset(&sa, 0, sizeof(sa))
519         Записывает в sa.sa_handler значение SIG_DFL
520         Если (::sigaction(reg->signal_number_, &sa, 0) == -1)
522           Если (::signal(reg->signal_number_, SIG_DFL) == SIG_ERR)
522             Операция — 
525       Ветка препроцессора — # if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
526         Записывает в ec значение asio::error::invalid_argument
527         Ветка препроцессора — # else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
528           Записывает в ec значение asio::error_code(errno, asio::error::get_system_category())
531       Возвращает ec
533       Ветка препроцессора — # if defined(ASIO_HAS_SIGACTION)
534         Записывает в state->flags_[reg->signal_number_] значение signal_set_base::flags_t()
540   Если (registrations_[reg->signal_number_] == reg)
541     Записывает в registrations_[reg->signal_number_] значение reg->next_in_table_
542   Если (reg->prev_in_table_)
543     Записывает в reg->prev_in_table_->next_in_table_ значение reg->next_in_table_
544   Если (reg->next_in_table_)
545     Записывает в reg->next_in_table_->prev_in_table_ значение reg->prev_in_table_
547   Операция — --state->registration_count_[reg->signal_number_]
549   Записывает в impl.signals_ значение reg->next_in_set_
550   Операция — delete reg
553 Записывает в ec значение asio::error_code()
554 Возвращает ec
```

<a id="sym-2074236"></a>

## asio::detail::signal_set_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 557 · function

```
asio::error_code asio::detail::signal_set_service::cancel(signal_set_service::implementation_type & impl,asio::error_code & ec)
```

AST · строки 557–581

```
561 Вызывает ASIO_HANDLER_OPERATION((scheduler_.context(), "signal_set", &impl, 0, "cancel"))
564 Объявляет — op_queue<operation> ops;
566 Объявляет — signal_state* state = get_signal_state();
567 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
569 Цикл с условием — while (signal_op* op = impl.queue_.front())
571   Записывает в op->ec_ значение asio::error::operation_aborted
572   Вызывает impl.queue_.pop()
573   Вызывает ops.push(op)
577 Вызывает scheduler_.post_deferred_completions(ops)
579 Записывает в ec значение asio::error_code()
580 Возвращает ec
```

<a id="sym-2074237"></a>

## asio::detail::signal_set_service::cancel_ops_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 583 · function

```
void asio::detail::signal_set_service::cancel_ops_by_key(signal_set_service::implementation_type & impl,void * cancellation_key)
```

AST · строки 583–608

```
586 Объявляет — op_queue<operation> ops;
588 Объявляет — op_queue<signal_op> other_ops;
589 Объявляет — signal_state* state = get_signal_state();
590 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
592 Цикл с условием — while (signal_op* op = impl.queue_.front())
594   Вызывает impl.queue_.pop()
595   Если (op->cancellation_key_ == cancellation_key)
597     Записывает в op->ec_ значение asio::error::operation_aborted
598     Вызывает ops.push(op)
600   Иначе
601     Вызывает other_ops.push(op)
604 Вызывает impl.queue_.push(other_ops)
607 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2074238"></a>

## asio::detail::signal_set_service::deliver_signal

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 610 · function

```
void asio::detail::signal_set_service::deliver_signal(int signal_number)
```

AST · строки 610–644

```
612 Объявляет — signal_state* state = get_signal_state();
613 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
615 Объявляет — signal_set_service* service = state->service_list_;
616 Цикл с условием — while (service)
618   Объявляет — op_queue<operation> ops;
620   Объявляет — registration* reg = service->registrations_[signal_number];
621   Цикл с условием — while (reg)
623     Если (reg->queue_->empty())
625       Операция — ++reg->undelivered_
627     Иначе
629       Цикл с условием — while (signal_op* op = reg->queue_->front())
631         Записывает в op->signal_number_ значение signal_number
632         Вызывает reg->queue_->pop()
633         Вызывает ops.push(op)
637     Записывает в reg значение reg->next_in_table_
640   Вызывает service->scheduler_.post_deferred_completions(ops)
642   Записывает в service значение service->next_
```

<a id="sym-2074239"></a>

## asio::detail::signal_set_service::add_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 646 · function

```
void asio::detail::signal_set_service::add_service(signal_set_service * service)
```

AST · строки 646–697

```
648 Объявляет — signal_state* state = get_signal_state();
649 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
651 Ветка препроцессора — #if !defined(ASIO_WINDOWS) && !defined(__CYGWIN__)
653   Если (state->service_list_ == 0)
654     Вызывает open_descriptors()
659 Если (state->service_list_ != 0)
661   Если (!ASIO_CONCURRENCY_HINT_IS_LOCKING(SCHEDULER, service->scheduler_.concurrency_hint()) || !ASIO_CONCURRENCY_HINT_IS_LOCKING(SCHEDULER, state->service_list_->scheduler_.concurrency_hint()))
666     Объявляет — std::logic_error ex( "Thread-unsafe execution context objects require " "exclusive access to signal handling.");
669     Вызывает asio::detail::throw_exception(ex)
674 Записывает в service->next_ значение state->service_list_
675 Записывает в service->prev_ значение 0
676 Если (state->service_list_)
677   Записывает в state->service_list_->prev_ значение service
678 Записывает в state->service_list_ значение service
680 Ветка препроцессора — #if !defined(ASIO_WINDOWS) \
684   Объявляет — int read_descriptor = state->read_descriptor_;
685   Вызывает lock.unlock()
686   Ветка препроцессора — # if defined(ASIO_HAS_IO_URING_AS_DEFAULT)
687     Операция — (void)read_descriptor
688     Вызывает service->io_uring_service_.register_internal_io_object( service->io_object_data_, io_uring_service::read_op, new pipe_read_op)
690     Ветка препроцессора — # else // defined(ASIO_HAS_IO_URING_AS_DEFAULT)
691       Вызывает service->reactor_.register_internal_descriptor(reactor::read_op, read_descriptor, service->reactor_data_, new pipe_read_op)
```

<a id="sym-2074240"></a>

## asio::detail::signal_set_service::remove_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 699 · function

```
void asio::detail::signal_set_service::remove_service(signal_set_service * service)
```

AST · строки 699–743

```
701 Объявляет — signal_state* state = get_signal_state();
702 Объявляет — static_mutex::scoped_lock lock(state->mutex_);
704 Если (service->next_ || service->prev_ || state->service_list_ == service)
706   Ветка препроцессора — #if !defined(ASIO_WINDOWS) \
710     Объявляет — int read_descriptor = state->read_descriptor_;
711     Вызывает lock.unlock()
712     Ветка препроцессора — # if defined(ASIO_HAS_IO_URING_AS_DEFAULT)
713       Операция — (void)read_descriptor
714       Вызывает service->io_uring_service_.deregister_io_object(service->io_object_data_)
715       Вызывает service->io_uring_service_.cleanup_io_object(service->io_object_data_)
716       Вызывает lock.lock()
717       Ветка препроцессора — # else // defined(ASIO_HAS_IO_URING_AS_DEFAULT)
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
737   Ветка препроцессора — #if !defined(ASIO_WINDOWS) && !defined(__CYGWIN__)
739     Если (state->service_list_ == 0)
740       Вызывает close_descriptors()
```

<a id="sym-2074241"></a>

## asio::detail::signal_set_service::open_descriptors

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 745 · function

```
void asio::detail::signal_set_service::open_descriptors()
```

AST · строки 745–775

```
747 Ветка препроцессора — #if !defined(ASIO_WINDOWS) \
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
768     Объявляет — asio::error_code ec(errno, asio::error::get_system_category());
770     Вызывает asio::detail::throw_error(ec, "signal_set_service pipe")
```

<a id="sym-2074242"></a>

## asio::detail::signal_set_service::close_descriptors

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 777 · function

```
void asio::detail::signal_set_service::close_descriptors()
```

AST · строки 777–794

```
779 Ветка препроцессора — #if !defined(ASIO_WINDOWS) \
782   Объявляет — signal_state* state = get_signal_state();
784   Если (state->read_descriptor_ != -1)
785     Вызывает ::close(state->read_descriptor_)
786   Записывает в state->read_descriptor_ значение -1
788   Если (state->write_descriptor_ != -1)
789     Вызывает ::close(state->write_descriptor_)
790   Записывает в state->write_descriptor_ значение -1
```

<a id="sym-2074243"></a>

## asio::detail::signal_set_service::start_wait_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/signal_set_service.ipp, строка 796 · function

```
void asio::detail::signal_set_service::start_wait_op(signal_set_service::implementation_type & impl,signal_op * op)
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

<a id="sym-2074244"></a>

## asio::detail::socket_ops::if_indextoname

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 59 · prototype

```
char * asio::detail::socket_ops::if_indextoname(unsigned int,char *)
```

Комментарий исходника

```
HP-UX doesn't declare these functions extern "C", so they are declared again
here to avoid linker errors about undefined symbols.
```

<a id="sym-2074245"></a>

## asio::detail::socket_ops::if_nametoindex

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 60 · prototype

```
unsigned int asio::detail::socket_ops::if_nametoindex(const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074246"></a>

## asio::detail::socket_ops::clear_last_error

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 65 · function

```
void asio::detail::socket_ops::clear_last_error()
```

AST · строки 65–72

```
67 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
68   Вызывает WSASetLastError(0)
69   Ветка препроцессора — #else
70     Записывает в errno значение 0
```

<a id="sym-2074247"></a>

## asio::detail::socket_ops::get_last_error

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 76 · function

```
void asio::detail::socket_ops::get_last_error(asio::error_code & ec,bool is_error_condition)
```

AST · строки 76–93

```
79 Если (!is_error_condition)
81   Вызывает asio::error::clear(ec)
83 Иначе
85   Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
86     Записывает в ec значение asio::error_code(WSAGetLastError(), asio::error::get_system_category())
88     Ветка препроцессора — #else
89       Записывает в ec значение asio::error_code(errno, asio::error::get_system_category())
```

<a id="sym-2074248"></a>

## asio::detail::socket_ops::call_accept

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 96 · function

```
socket_type asio::detail::socket_ops::call_accept(SockLenType msghdr::*,socket_type s,void * addr,std::size_t * addrlen)
```

AST · строки 96–106

```
99 Объявляет — SockLenType tmp_addrlen = addrlen ? (SockLenType)*addrlen : 0;
100 Объявляет — socket_type result = ::accept(s, static_cast<socket_addr_type*>(addr), addrlen ? &tmp_addrlen : 0);
103 Если (addrlen)
104   Записывает в *addrlen значение (std::size_t)tmp_addrlen
105 Возвращает result
```

<a id="sym-2074249"></a>

## asio::detail::socket_ops::accept

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 108 · function

```
socket_type asio::detail::socket_ops::accept(socket_type s,void * addr,std::size_t * addrlen,asio::error_code & ec)
```

AST · строки 108–136

```
111 Если (s == invalid_socket)
113   Записывает в ec значение asio::error::bad_descriptor
114   Возвращает invalid_socket
117 Объявляет — socket_type new_s = call_accept(&msghdr::msg_namelen, s, addr, addrlen);
118 Вызывает get_last_error(ec, new_s == invalid_socket)
119 Если (new_s == invalid_socket)
120   Возвращает new_s
122 Ветка препроцессора — #if defined(__MACH__) && defined(__APPLE__) || defined(__FreeBSD__)
123   Объявляет — int optval = 1;
124   Объявляет — int result = ::setsockopt(new_s, SOL_SOCKET, SO_NOSIGPIPE, &optval, sizeof(optval));
126   Вызывает get_last_error(ec, result != 0)
127   Если (result != 0)
129     Вызывает ::close(new_s)
130     Возвращает invalid_socket
134 Вызывает asio::error::clear(ec)
135 Возвращает new_s
```

<a id="sym-2074250"></a>

## asio::detail::socket_ops::sync_accept

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 138 · function

```
socket_type asio::detail::socket_ops::sync_accept(socket_type s,state_type state,void * addr,std::size_t * addrlen,asio::error_code & ec)
```

AST с фрагментами · строки 138–180

```
142 Цикл — for (;;)
145   Объявляет — socket_type new_socket = socket_ops::accept(s, addr, addrlen, ec);
148   Если (new_socket != invalid_socket)
149     Возвращает new_socket
152   Если (ec == asio::error::would_block || ec == asio::error::try_again)
155     Если (state & user_set_non_blocking)
156       Возвращает invalid_socket
159   Иначе
159     Если (ec == asio::error::connection_aborted)
161       Если (state & enable_connection_aborted)
162         Возвращает invalid_socket
165   Ветка препроцессора — #if defined(EPROTO)
166     Объявляет — else if (ec.value() == EPROTO)
168     Если (state & enable_connection_aborted)
169       Возвращает invalid_socket
173   Объявляет — else return invalid_socket;
177   Если (socket_ops::poll_read(s, 0, -1, ec) < 0)
178     Возвращает invalid_socket
```

<a id="sym-2074251"></a>

## asio::detail::socket_ops::complete_iocp_accept

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 184 · function

```
void asio::detail::socket_ops::complete_iocp_accept(socket_type s,void * output_buffer,DWORD address_length,void * addr,std::size_t * addrlen,socket_type new_socket,asio::error_code & ec)
```

AST · строки 184–224

```
189 Если (ec.value() == ERROR_NETNAME_DELETED)
190   Записывает в ec значение asio::error::connection_aborted
192 Если (!ec)
195   Если (addr && addrlen)
197     Объявляет — LPSOCKADDR local_addr = 0;
198     Объявляет — int local_addr_length = 0;
199     Объявляет — LPSOCKADDR remote_addr = 0;
200     Объявляет — int remote_addr_length = 0;
201     Вызывает GetAcceptExSockaddrs(output_buffer, 0, address_length, address_length, &local_addr, &local_addr_length, &remote_addr, &remote_addr_length)
204     Если (static_cast<std::size_t>(remote_addr_length) > *addrlen)
206       Записывает в ec значение asio::error::invalid_argument
208     Иначе
210       Объявляет — using namespace std;
211       Вызывает memcpy(addr, remote_addr, remote_addr_length)
212       Записывает в *addrlen значение static_cast<std::size_t>(remote_addr_length)
218   Объявляет — SOCKET update_ctx_param = s;
219   Объявляет — socket_ops::state_type state = 0;
220   Вызывает socket_ops::setsockopt(new_socket, state, SOL_SOCKET, SO_UPDATE_ACCEPT_CONTEXT, &update_ctx_param, sizeof(SOCKET), ec)
```

<a id="sym-2074252"></a>

## asio::detail::socket_ops::non_blocking_accept

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 228 · function

```
bool asio::detail::socket_ops::non_blocking_accept(socket_type s,state_type state,void * addr,std::size_t * addrlen,asio::error_code & ec,socket_type & new_socket)
```

AST с фрагментами · строки 228–270

```
232 Цикл — for (;;)
235   Записывает в new_socket значение socket_ops::accept(s, addr, addrlen, ec)
238   Если (new_socket != invalid_socket)
239     Возвращает true
242   Если (ec == asio::error::interrupted)
243     Переходит к следующей итерации — continue;
246   Если (ec == asio::error::would_block || ec == asio::error::try_again)
251   Иначе
251     Если (ec == asio::error::connection_aborted)
253       Если (state & enable_connection_aborted)
254         Возвращает true
257   Ветка препроцессора — #if defined(EPROTO)
258     Объявляет — else if (ec.value() == EPROTO)
260     Если (state & enable_connection_aborted)
261       Возвращает true
265   Объявляет — else return true;
268   Возвращает false
```

<a id="sym-2074253"></a>

## asio::detail::socket_ops::call_bind

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 275 · function

```
int asio::detail::socket_ops::call_bind(SockLenType msghdr::*,socket_type s,const void * addr,std::size_t addrlen)
```

AST · строки 275–280

```
278 Возвращает ::bind(s, static_cast<const socket_addr_type*>(addr), (SockLenType)addrlen)
```

<a id="sym-2074254"></a>

## asio::detail::socket_ops::bind

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 282 · function

```
int asio::detail::socket_ops::bind(socket_type s,const void * addr,std::size_t addrlen,asio::error_code & ec)
```

AST · строки 282–294

```
285 Если (s == invalid_socket)
287   Записывает в ec значение asio::error::bad_descriptor
288   Возвращает socket_error_retval
291 Объявляет — int result = call_bind(&msghdr::msg_namelen, s, addr, addrlen);
292 Вызывает get_last_error(ec, result != 0)
293 Возвращает result
```

<a id="sym-2074255"></a>

## asio::detail::socket_ops::close

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 296 · function

```
int asio::detail::socket_ops::close(socket_type s,state_type & state,bool destruction,asio::error_code & ec)
```

AST с фрагментами · строки 296–375

```
299 Объявляет — int result = 0;
300 Если (s != invalid_socket)
305   Если (destruction && (state & user_set_linger))
307     Объявляет — ::linger opt;
308     Записывает в opt.l_onoff значение 0
309     Записывает в opt.l_linger значение 0
310     Объявляет — asio::error_code ignored_ec;
311     Вызывает socket_ops::setsockopt(s, state, SOL_SOCKET, SO_LINGER, &opt, sizeof(opt), ignored_ec)
315   Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
316     Записывает в result значение ::closesocket(s)
317     Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
318       Записывает в result значение ::close(s)
320   Вызывает get_last_error(ec, result != 0)
322   Если (result != 0 && (ec == asio::error::would_block || ec == asio::error::try_again))
332     Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
333       Объявляет — ioctl_arg_type arg = 0;
334       Вызывает ::ioctlsocket(s, FIONBIO, &arg)
335       Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
336         Ветка препроцессора — # if defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
337           Объявляет — int flags = ::fcntl(s, F_GETFL, 0);
338           Если (flags >= 0)
339             Вызывает ::fcntl(s, F_SETFL, flags & ~O_NONBLOCK)
340           Ветка препроцессора — # else // defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
341             Объявляет — ioctl_arg_type arg = 0;
342             Ветка препроцессора — # if defined(ENOTTY) || defined(ENOTCAPABLE)
343               Записывает в result значение ::ioctl(s, FIONBIO, &arg)
344               Вызывает get_last_error(ec, result < 0)
345               Фрагмент с неоднозначным синтаксисом — if (false
346               Ветка препроцессора — # if defined(ENOTTY)
347                 Операция — || ec.value() == ENOTTY
349               Ветка препроцессора — # if defined(ENOTCAPABLE)
350                 Операция — || ec.value() == ENOTCAPABLE # endif // defined(ENOTCAPABLE) ) { int flags = ::fcntl(s, F_GETFL, 0)
355                 Если (flags >= 0)
356                   Вызывает ::fcntl(s, F_SETFL, flags & ~O_NONBLOCK)
357                 Фрагмент с неоднозначным синтаксисом — }
358                 Ветка препроцессора — # else // defined(ENOTTY) || defined(ENOTCAPABLE)
359                   Вызывает ::ioctl(s, FIONBIO, &arg)
363         Обновляет state операцией &= с ~non_blocking
365         Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
366           Записывает в result значение ::closesocket(s)
367           Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
368             Записывает в result значение ::close(s)
370         Вызывает get_last_error(ec, result != 0)
374 Возвращает result
```

<a id="sym-2074256"></a>

## asio::detail::socket_ops::set_user_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 377 · function

```
bool asio::detail::socket_ops::set_user_non_blocking(socket_type s,state_type & state,bool value,asio::error_code & ec)
```

AST с фрагментами · строки 377–440

```
380 Если (s == invalid_socket)
382   Записывает в ec значение asio::error::bad_descriptor
383   Возвращает false
386 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
387   Объявляет — ioctl_arg_type arg = (value ? 1 : 0);
388   Объявляет — int result = ::ioctlsocket(s, FIONBIO, &arg);
389   Вызывает get_last_error(ec, result < 0)
390   Ветка препроцессора — #elif defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
391     Объявляет — int result = ::fcntl(s, F_GETFL, 0);
392     Вызывает get_last_error(ec, result < 0)
393     Если (result >= 0)
395       Объявляет — int flag = (value ? (result | O_NONBLOCK) : (result & ~O_NONBLOCK));
396       Записывает в result значение ::fcntl(s, F_SETFL, flag)
397       Вызывает get_last_error(ec, result < 0)
399     Ветка препроцессора — #else // defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
400       Объявляет — ioctl_arg_type arg = (value ? 1 : 0);
401       Объявляет — int result = ::ioctl(s, FIONBIO, &arg);
402       Вызывает get_last_error(ec, result < 0)
403       Ветка препроцессора — # if defined(ENOTTY) || defined(ENOTCAPABLE)
404         Фрагмент с неоднозначным синтаксисом — if (false
405         Ветка препроцессора — # if defined(ENOTTY)
406           Операция — || ec.value() == ENOTTY
408         Ветка препроцессора — # if defined(ENOTCAPABLE)
409           Операция — || ec.value() == ENOTCAPABLE # endif // defined(ENOTCAPABLE) ) { result = ::fcntl(s, F_GETFL, 0)
414           Вызывает get_last_error(ec, result < 0)
415           Если (result >= 0)
417             Объявляет — int flag = (value ? (result | O_NONBLOCK) : (result & ~O_NONBLOCK));
418             Записывает в result значение ::fcntl(s, F_SETFL, flag)
419             Вызывает get_last_error(ec, result < 0)
421           Фрагмент с неоднозначным синтаксисом — }
425       Если (result >= 0)
427         Если (value)
428           Обновляет state операцией |= с user_set_non_blocking
429         Иначе
434           Обновляет state операцией &= с ~(user_set_non_blocking | internal_non_blocking)
436         Возвращает true
439       Возвращает false
```

<a id="sym-2074257"></a>

## asio::detail::socket_ops::set_internal_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 442 · function

```
bool asio::detail::socket_ops::set_internal_non_blocking(socket_type s,state_type & state,bool value,asio::error_code & ec)
```

AST с фрагментами · строки 442–509

```
445 Если (s == invalid_socket)
447   Записывает в ec значение asio::error::bad_descriptor
448   Возвращает false
451 Если (!value && (state & user_set_non_blocking))
456   Записывает в ec значение asio::error::invalid_argument
457   Возвращает false
460 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
461   Объявляет — ioctl_arg_type arg = (value ? 1 : 0);
462   Объявляет — int result = ::ioctlsocket(s, FIONBIO, &arg);
463   Вызывает get_last_error(ec, result < 0)
464   Ветка препроцессора — #elif defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
465     Объявляет — int result = ::fcntl(s, F_GETFL, 0);
466     Вызывает get_last_error(ec, result < 0)
467     Если (result >= 0)
469       Объявляет — int flag = (value ? (result | O_NONBLOCK) : (result & ~O_NONBLOCK));
470       Записывает в result значение ::fcntl(s, F_SETFL, flag)
471       Вызывает get_last_error(ec, result < 0)
473     Ветка препроцессора — #else // defined(__SYMBIAN32__) || defined(__EMSCRIPTEN__)
474       Объявляет — ioctl_arg_type arg = (value ? 1 : 0);
475       Объявляет — int result = ::ioctl(s, FIONBIO, &arg);
476       Вызывает get_last_error(ec, result < 0)
477       Ветка препроцессора — # if defined(ENOTTY) || defined(ENOTCAPABLE)
478         Фрагмент с неоднозначным синтаксисом — if (false
479         Ветка препроцессора — # if defined(ENOTTY)
480           Операция — || ec.value() == ENOTTY
482         Ветка препроцессора — # if defined(ENOTCAPABLE)
483           Операция — || ec.value() == ENOTCAPABLE # endif // defined(ENOTCAPABLE) ) { result = ::fcntl(s, F_GETFL, 0)
488           Вызывает get_last_error(ec, result < 0)
489           Если (result >= 0)
491             Объявляет — int flag = (value ? (result | O_NONBLOCK) : (result & ~O_NONBLOCK));
492             Записывает в result значение ::fcntl(s, F_SETFL, flag)
493             Вызывает get_last_error(ec, result < 0)
495           Фрагмент с неоднозначным синтаксисом — }
499       Если (result >= 0)
501         Если (value)
502           Обновляет state операцией |= с internal_non_blocking
503         Иначе
504           Обновляет state операцией &= с ~internal_non_blocking
505         Возвращает true
508       Возвращает false
```

<a id="sym-2074258"></a>

## asio::detail::socket_ops::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 511 · function

```
int asio::detail::socket_ops::shutdown(socket_type s,int what,asio::error_code & ec)
```

AST · строки 511–522

```
513 Если (s == invalid_socket)
515   Записывает в ec значение asio::error::bad_descriptor
516   Возвращает socket_error_retval
519 Объявляет — int result = ::shutdown(s, what);
520 Вызывает get_last_error(ec, result != 0)
521 Возвращает result
```

<a id="sym-2074259"></a>

## asio::detail::socket_ops::call_connect

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 525 · function

```
int asio::detail::socket_ops::call_connect(SockLenType msghdr::*,socket_type s,const void * addr,std::size_t addrlen)
```

AST · строки 525–530

```
528 Возвращает ::connect(s, static_cast<const socket_addr_type*>(addr), (SockLenType)addrlen)
```

<a id="sym-2074260"></a>

## asio::detail::socket_ops::connect

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 532 · function

```
int asio::detail::socket_ops::connect(socket_type s,const void * addr,std::size_t addrlen,asio::error_code & ec)
```

AST · строки 532–553

```
535 Если (s == invalid_socket)
537   Записывает в ec значение asio::error::bad_descriptor
538   Возвращает socket_error_retval
541 Объявляет — int result = call_connect(&msghdr::msg_namelen, s, addr, addrlen);
542 Вызывает get_last_error(ec, result != 0)
543 Ветка препроцессора — #if defined(__linux__)
544   Если (result != 0 && ec == asio::error::try_again)
546     Если (static_cast<const socket_addr_type*>(addr)->sa_family == AF_UNIX)
547       Записывает в ec значение asio::error::in_progress
548     Иначе
549       Записывает в ec значение asio::error::no_buffer_space
552 Возвращает result
```

<a id="sym-2074261"></a>

## asio::detail::socket_ops::sync_connect

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 555 · function

```
void asio::detail::socket_ops::sync_connect(socket_type s,const void * addr,std::size_t addrlen,asio::error_code & ec)
```

AST · строки 555–581

```
559 Вызывает socket_ops::connect(s, addr, addrlen, ec)
560 Если (ec != asio::error::in_progress && ec != asio::error::would_block)
564   Завершает вызов без значения
568 Если (socket_ops::poll_connect(s, -1, ec) < 0)
569   Завершает вызов без значения
572 Объявляет — int connect_error = 0;
573 Объявляет — size_t connect_error_len = sizeof(connect_error);
574 Если (socket_ops::getsockopt(s, 0, SOL_SOCKET, SO_ERROR, &connect_error, &connect_error_len, ec) == socket_error_retval)
576   Завершает вызов без значения
579 Записывает в ec значение asio::error_code(connect_error, asio::error::get_system_category())
```

<a id="sym-2074262"></a>

## asio::detail::socket_ops::complete_iocp_connect

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 585 · function

```
void asio::detail::socket_ops::complete_iocp_connect(socket_type s,asio::error_code & ec)
```

AST · строки 585–615

```
588 Выбор ветви — switch (ec.value())
590   Ветка ERROR_CONNECTION_REFUSED
591     Записывает в ec значение asio::error::connection_refused
592     Выходит из ближайшего цикла или switch — break;
593   Ветка ERROR_NETWORK_UNREACHABLE
594     Записывает в ec значение asio::error::network_unreachable
595     Выходит из ближайшего цикла или switch — break;
596   Ветка ERROR_HOST_UNREACHABLE
597     Записывает в ec значение asio::error::host_unreachable
598     Выходит из ближайшего цикла или switch — break;
599   Ветка ERROR_SEM_TIMEOUT
600     Записывает в ec значение asio::error::timed_out
601     Выходит из ближайшего цикла или switch — break;
602   Ветка default
603     Выходит из ближайшего цикла или switch — break;
606 Если (!ec)
610   Объявляет — socket_ops::state_type state = 0;
611   Объявляет — const int so_update_connect_context = 0x7010;
612   Вызывает socket_ops::setsockopt(s, state, SOL_SOCKET, so_update_connect_context, 0, 0, ec)
```

<a id="sym-2074263"></a>

## asio::detail::socket_ops::non_blocking_connect

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 619 · function

```
bool asio::detail::socket_ops::non_blocking_connect(socket_type s,asio::error_code & ec)
```

AST · строки 619–669

```
623 Ветка препроцессора — #if defined(ASIO_WINDOWS) \
626   Объявляет — fd_set write_fds;
627   Вызывает FD_ZERO(&write_fds)
628   Вызывает FD_SET(s, &write_fds)
629   Объявляет — fd_set except_fds;
630   Вызывает FD_ZERO(&except_fds)
631   Вызывает FD_SET(s, &except_fds)
632   Объявляет — timeval zero_timeout;
633   Записывает в zero_timeout.tv_sec значение 0
634   Записывает в zero_timeout.tv_usec значение 0
635   Объявляет — int ready = ::select(s + 1, 0, &write_fds, &except_fds, &zero_timeout);
636   Ветка препроцессора — #else // defined(ASIO_WINDOWS)
639     Объявляет — pollfd fds;
640     Записывает в fds.fd значение s
641     Записывает в fds.events значение POLLOUT
642     Записывает в fds.revents значение 0
643     Объявляет — int ready = ::poll(&fds, 1, 0);
647 Если (ready == 0)
650   Возвращает false
654 Объявляет — int connect_error = 0;
655 Объявляет — size_t connect_error_len = sizeof(connect_error);
656 Если (socket_ops::getsockopt(s, 0, SOL_SOCKET, SO_ERROR, &connect_error, &connect_error_len, ec) == 0)
659   Если (connect_error)
661     Записывает в ec значение asio::error_code(connect_error, asio::error::get_system_category())
664   Иначе
665     Вызывает asio::error::clear(ec)
668 Возвращает true
```

<a id="sym-2074264"></a>

## asio::detail::socket_ops::socketpair

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 671 · function

```
int asio::detail::socket_ops::socketpair(int af,int type,int protocol,socket_type sv[2],asio::error_code & ec)
```

AST · строки 671–686

```
674 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
675   Операция — (void)(af)
676   Операция — (void)(type)
677   Операция — (void)(protocol)
678   Операция — (void)(sv)
679   Записывает в ec значение asio::error::operation_not_supported
680   Возвращает socket_error_retval
681   Ветка препроцессора — #else
682     Объявляет — int result = ::socketpair(af, type, protocol, sv);
683     Вызывает get_last_error(ec, result != 0)
684     Возвращает result
```

<a id="sym-2074265"></a>

## asio::detail::socket_ops::sockatmark

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 688 · function

```
bool asio::detail::socket_ops::sockatmark(socket_type s,asio::error_code & ec)
```

AST · строки 688–714

```
690 Если (s == invalid_socket)
692   Записывает в ec значение asio::error::bad_descriptor
693   Возвращает false
696 Ветка препроцессора — #if defined(SIOCATMARK)
697   Объявляет — ioctl_arg_type value = 0;
698   Ветка препроцессора — # if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
699     Объявляет — int result = ::ioctlsocket(s, SIOCATMARK, &value);
700     Ветка препроцессора — # else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
701       Объявляет — int result = ::ioctl(s, SIOCATMARK, &value);
703   Вызывает get_last_error(ec, result < 0)
704   Ветка препроцессора — # if defined(ENOTTY)
705     Если (ec.value() == ENOTTY)
706       Записывает в ec значение asio::error::not_socket
708   Ветка препроцессора — #else // defined(SIOCATMARK)
709     Объявляет — int value = ::sockatmark(s);
710     Вызывает get_last_error(ec, value < 0)
713 Возвращает ec ? false : value != 0
```

<a id="sym-2074266"></a>

## asio::detail::socket_ops::available

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 716 · function

```
size_t asio::detail::socket_ops::available(socket_type s,asio::error_code & ec)
```

AST · строки 716–737

```
718 Если (s == invalid_socket)
720   Записывает в ec значение asio::error::bad_descriptor
721   Возвращает 0
724 Объявляет — ioctl_arg_type value = 0;
725 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
726   Объявляет — int result = ::ioctlsocket(s, FIONREAD, &value);
727   Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
728     Объявляет — int result = ::ioctl(s, FIONREAD, &value);
730 Вызывает get_last_error(ec, result < 0)
731 Ветка препроцессора — #if defined(ENOTTY)
732   Если (ec.value() == ENOTTY)
733     Записывает в ec значение asio::error::not_socket
736 Возвращает ec ? static_cast<size_t>(0) : static_cast<size_t>(value)
```

<a id="sym-2074267"></a>

## asio::detail::socket_ops::listen

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 739 · function

```
int asio::detail::socket_ops::listen(socket_type s,int backlog,asio::error_code & ec)
```

AST · строки 739–750

```
741 Если (s == invalid_socket)
743   Записывает в ec значение asio::error::bad_descriptor
744   Возвращает socket_error_retval
747 Объявляет — int result = ::listen(s, backlog);
748 Вызывает get_last_error(ec, result != 0)
749 Возвращает result
```

<a id="sym-2074268"></a>

## asio::detail::socket_ops::init_buf_iov_base

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 752 · function

```
void asio::detail::socket_ops::init_buf_iov_base(void * & base,void * addr)
```

Выполняет присваивание base из addr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 752–755

```
754 Записывает в base значение addr
```

<a id="sym-2074269"></a>

## asio::detail::socket_ops::init_buf_iov_base

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 758 · function

```
void asio::detail::socket_ops::init_buf_iov_base(T & base,void * addr)
```

AST · строки 758–761

```
760 Записывает в base значение static_cast<T>(addr)
```

<a id="sym-2074270"></a>

## asio::detail::socket_ops::init_buf

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 769 · function

```
void asio::detail::socket_ops::init_buf(buf & b,void * data,size_t size)
```

AST · строки 769–778

```
771 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
772   Записывает в b.buf значение static_cast<char*>(data)
773   Записывает в b.len значение static_cast<u_long>(size)
774   Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
775     Вызывает init_buf_iov_base(b.iov_base, data)
776     Записывает в b.iov_len значение size
```

<a id="sym-2074271"></a>

## asio::detail::socket_ops::init_buf

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 780 · function

```
void asio::detail::socket_ops::init_buf(buf & b,const void * data,size_t size)
```

AST · строки 780–789

```
782 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
783   Записывает в b.buf значение static_cast<char*>(const_cast<void*>(data))
784   Записывает в b.len значение static_cast<u_long>(size)
785   Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
786     Вызывает init_buf_iov_base(b.iov_base, const_cast<void*>(data))
787     Записывает в b.iov_len значение size
```

<a id="sym-2074272"></a>

## asio::detail::socket_ops::init_msghdr_msg_name

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 791 · function

```
void asio::detail::socket_ops::init_msghdr_msg_name(void * & name,void * addr)
```

AST · строки 791–794

```
793 Записывает в name значение static_cast<socket_addr_type*>(addr)
```

<a id="sym-2074273"></a>

## asio::detail::socket_ops::init_msghdr_msg_name

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 796 · function

```
void asio::detail::socket_ops::init_msghdr_msg_name(void * & name,const socket_addr_type * addr)
```

AST · строки 796–799

```
798 Записывает в name значение const_cast<socket_addr_type*>(addr)
```

<a id="sym-2074274"></a>

## asio::detail::socket_ops::init_msghdr_msg_name

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 802 · function

```
void asio::detail::socket_ops::init_msghdr_msg_name(T & name,void * addr)
```

AST · строки 802–805

```
804 Записывает в name значение static_cast<T>(addr)
```

<a id="sym-2074275"></a>

## asio::detail::socket_ops::init_msghdr_msg_name

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 808 · function

```
void asio::detail::socket_ops::init_msghdr_msg_name(T & name,const void * addr)
```

AST · строки 808–811

```
810 Записывает в name значение static_cast<T>(const_cast<void*>(addr))
```

<a id="sym-2074276"></a>

## asio::detail::socket_ops::recv

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 813 · function

```
signed_size_type asio::detail::socket_ops::recv(socket_type s,buf * bufs,size_t count,int flags,asio::error_code & ec)
```

AST · строки 813–842

```
816 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
818   Объявляет — DWORD recv_buf_count = static_cast<DWORD>(count);
819   Объявляет — DWORD bytes_transferred = 0;
820   Объявляет — DWORD recv_flags = flags;
821   Объявляет — int result = ::WSARecv(s, bufs, recv_buf_count, &bytes_transferred, &recv_flags, 0, 0);
823   Вызывает get_last_error(ec, true)
824   Если (ec.value() == ERROR_NETNAME_DELETED)
825     Записывает в ec значение asio::error::connection_reset
826   Иначе
826     Если (ec.value() == ERROR_PORT_UNREACHABLE)
827       Записывает в ec значение asio::error::connection_refused
828     Иначе
828       Если (ec.value() == WSAEMSGSIZE || ec.value() == ERROR_MORE_DATA)
829         Записывает в result значение 0
830   Если (result != 0)
831     Возвращает socket_error_retval
832   Вызывает asio::error::clear(ec)
833   Возвращает bytes_transferred
834   Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
835     Объявляет — msghdr msg = msghdr();
836     Записывает в msg.msg_iov значение bufs
837     Записывает в msg.msg_iovlen значение static_cast<int>(count)
838     Объявляет — signed_size_type result = ::recvmsg(s, &msg, flags);
839     Вызывает get_last_error(ec, result < 0)
840     Возвращает result
```

<a id="sym-2074277"></a>

## asio::detail::socket_ops::recv1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 844 · function

```
signed_size_type asio::detail::socket_ops::recv1(socket_type s,void * data,size_t size,int flags,asio::error_code & ec)
```

AST · строки 844–872

```
847 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
849   Объявляет — WSABUF buf;
850   Записывает в buf.buf значение const_cast<char*>(static_cast<const char*>(data))
851   Записывает в buf.len значение static_cast<ULONG>(size)
852   Объявляет — DWORD bytes_transferred = 0;
853   Объявляет — DWORD recv_flags = flags;
854   Объявляет — int result = ::WSARecv(s, &buf, 1, &bytes_transferred, &recv_flags, 0, 0);
856   Вызывает get_last_error(ec, true)
857   Если (ec.value() == ERROR_NETNAME_DELETED)
858     Записывает в ec значение asio::error::connection_reset
859   Иначе
859     Если (ec.value() == ERROR_PORT_UNREACHABLE)
860       Записывает в ec значение asio::error::connection_refused
861     Иначе
861       Если (ec.value() == WSAEMSGSIZE || ec.value() == ERROR_MORE_DATA)
862         Записывает в result значение 0
863   Если (result != 0)
864     Возвращает socket_error_retval
865   Вызывает asio::error::clear(ec)
866   Возвращает bytes_transferred
867   Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
868     Объявляет — signed_size_type result = ::recv(s, static_cast<char*>(data), size, flags);
869     Вызывает get_last_error(ec, result < 0)
870     Возвращает result
```

<a id="sym-2074278"></a>

## asio::detail::socket_ops::sync_recv

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 874 · function

```
size_t asio::detail::socket_ops::sync_recv(socket_type s,state_type state,buf * bufs,size_t count,int flags,bool all_empty,asio::error_code & ec)
```

AST · строки 874–917

```
877 Если (s == invalid_socket)
879   Записывает в ec значение asio::error::bad_descriptor
880   Возвращает 0
884 Если (all_empty && (state & stream_oriented))
886   Вызывает asio::error::clear(ec)
887   Возвращает 0
891 Цикл — for (;;)
894   Объявляет — signed_size_type bytes = socket_ops::recv(s, bufs, count, flags, ec);
897   Если ((state & stream_oriented) && bytes == 0)
899     Записывает в ec значение asio::error::eof
900     Возвращает 0
904   Если (bytes >= 0)
905     Возвращает bytes
908   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
911     Возвращает 0
914   Если (socket_ops::poll_read(s, 0, -1, ec) < 0)
915     Возвращает 0
```

<a id="sym-2074279"></a>

## asio::detail::socket_ops::sync_recv1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 919 · function

```
size_t asio::detail::socket_ops::sync_recv1(socket_type s,state_type state,void * data,size_t size,int flags,asio::error_code & ec)
```

AST · строки 919–962

```
922 Если (s == invalid_socket)
924   Записывает в ec значение asio::error::bad_descriptor
925   Возвращает 0
929 Если (size == 0 && (state & stream_oriented))
931   Вызывает asio::error::clear(ec)
932   Возвращает 0
936 Цикл — for (;;)
939   Объявляет — signed_size_type bytes = socket_ops::recv1(s, data, size, flags, ec);
942   Если ((state & stream_oriented) && bytes == 0)
944     Записывает в ec значение asio::error::eof
945     Возвращает 0
949   Если (bytes >= 0)
950     Возвращает bytes
953   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
956     Возвращает 0
959   Если (socket_ops::poll_read(s, 0, -1, ec) < 0)
960     Возвращает 0
```

<a id="sym-2074280"></a>

## asio::detail::socket_ops::complete_iocp_recv

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 966 · function

```
void asio::detail::socket_ops::complete_iocp_recv(state_type state,const weak_cancel_token_type & cancel_token,bool all_empty,asio::error_code & ec,size_t bytes_transferred)
```

AST · строки 966–994

```
971 Если (ec.value() == ERROR_NETNAME_DELETED)
973   Если (cancel_token.expired())
974     Записывает в ec значение asio::error::operation_aborted
975   Иначе
976     Записывает в ec значение asio::error::connection_reset
978 Иначе
978   Если (ec.value() == ERROR_PORT_UNREACHABLE)
980     Записывает в ec значение asio::error::connection_refused
982   Иначе
982     Если (ec.value() == WSAEMSGSIZE || ec.value() == ERROR_MORE_DATA)
984       Вызывает asio::error::clear(ec)
988     Иначе
988       Если (!ec && bytes_transferred == 0 && (state & stream_oriented) != 0 && !all_empty)
992         Записывает в ec значение asio::error::eof
```

<a id="sym-2074281"></a>

## asio::detail::socket_ops::non_blocking_recv

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 998 · function

```
bool asio::detail::socket_ops::non_blocking_recv(socket_type s,buf * bufs,size_t count,int flags,bool is_stream,asio::error_code & ec,size_t & bytes_transferred)
```

AST · строки 998–1034

```
1002 Цикл — for (;;)
1005   Объявляет — signed_size_type bytes = socket_ops::recv(s, bufs, count, flags, ec);
1008   Если (is_stream && bytes == 0)
1010     Записывает в ec значение asio::error::eof
1011     Возвращает true
1015   Если (bytes >= 0)
1017     Записывает в bytes_transferred значение bytes
1018     Возвращает true
1022   Если (ec == asio::error::interrupted)
1023     Переходит к следующей итерации — continue;
1026   Если (ec == asio::error::would_block || ec == asio::error::try_again)
1028     Возвращает false
1031   Записывает в bytes_transferred значение 0
1032   Возвращает true
```

<a id="sym-2074282"></a>

## asio::detail::socket_ops::non_blocking_recv1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1036 · function

```
bool asio::detail::socket_ops::non_blocking_recv1(socket_type s,void * data,size_t size,int flags,bool is_stream,asio::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1036–1072

```
1040 Цикл — for (;;)
1043   Объявляет — signed_size_type bytes = socket_ops::recv1(s, data, size, flags, ec);
1046   Если (is_stream && bytes == 0)
1048     Записывает в ec значение asio::error::eof
1049     Возвращает true
1053   Если (bytes >= 0)
1055     Записывает в bytes_transferred значение bytes
1056     Возвращает true
1060   Если (ec == asio::error::interrupted)
1061     Переходит к следующей итерации — continue;
1064   Если (ec == asio::error::would_block || ec == asio::error::try_again)
1066     Возвращает false
1069   Записывает в bytes_transferred значение 0
1070   Возвращает true
```

<a id="sym-2074283"></a>

## asio::detail::socket_ops::recvfrom

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1076 · function

```
signed_size_type asio::detail::socket_ops::recvfrom(socket_type s,buf * bufs,size_t count,int flags,void * addr,std::size_t * addrlen,asio::error_code & ec)
```

AST · строки 1076–1110

```
1079 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
1081   Объявляет — DWORD recv_buf_count = static_cast<DWORD>(count);
1082   Объявляет — DWORD bytes_transferred = 0;
1083   Объявляет — DWORD recv_flags = flags;
1084   Объявляет — int tmp_addrlen = (int)*addrlen;
1085   Объявляет — int result = ::WSARecvFrom(s, bufs, recv_buf_count, &bytes_transferred, &recv_flags, static_cast<socket_addr_type*>(addr), &tmp_addrlen, 0, 0);
1087   Вызывает get_last_error(ec, true)
1088   Записывает в *addrlen значение (std::size_t)tmp_addrlen
1089   Если (ec.value() == ERROR_NETNAME_DELETED)
1090     Записывает в ec значение asio::error::connection_reset
1091   Иначе
1091     Если (ec.value() == ERROR_PORT_UNREACHABLE)
1092       Записывает в ec значение asio::error::connection_refused
1093     Иначе
1093       Если (ec.value() == WSAEMSGSIZE || ec.value() == ERROR_MORE_DATA)
1094         Записывает в result значение 0
1095   Если (result != 0)
1096     Возвращает socket_error_retval
1097   Вызывает asio::error::clear(ec)
1098   Возвращает bytes_transferred
1099   Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
1100     Объявляет — msghdr msg = msghdr();
1101     Вызывает init_msghdr_msg_name(msg.msg_name, addr)
1102     Записывает в msg.msg_namelen значение static_cast<int>(*addrlen)
1103     Записывает в msg.msg_iov значение bufs
1104     Записывает в msg.msg_iovlen значение static_cast<int>(count)
1105     Объявляет — signed_size_type result = ::recvmsg(s, &msg, flags);
1106     Вызывает get_last_error(ec, result < 0)
1107     Записывает в *addrlen значение msg.msg_namelen
1108     Возвращает result
```

<a id="sym-2074284"></a>

## asio::detail::socket_ops::call_recvfrom

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1113 · function

```
signed_size_type asio::detail::socket_ops::call_recvfrom(SockLenType msghdr::*,socket_type s,void * data,size_t size,int flags,void * addr,std::size_t * addrlen)
```

AST · строки 1113–1122

```
1116 Объявляет — SockLenType tmp_addrlen = addrlen ? (SockLenType)*addrlen : 0;
1117 Объявляет — signed_size_type result = ::recvfrom(s, static_cast<char*>(data), size, flags, static_cast<socket_addr_type*>(addr), addrlen ? &tmp_addrlen : 0);
1119 Если (addrlen)
1120   Записывает в *addrlen значение (std::size_t)tmp_addrlen
1121 Возвращает result
```

<a id="sym-2074285"></a>

## asio::detail::socket_ops::recvfrom1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1124 · function

```
signed_size_type asio::detail::socket_ops::recvfrom1(socket_type s,void * data,size_t size,int flags,void * addr,std::size_t * addrlen,asio::error_code & ec)
```

AST · строки 1124–1155

```
1127 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
1129   Объявляет — WSABUF buf;
1130   Записывает в buf.buf значение static_cast<char*>(data)
1131   Записывает в buf.len значение static_cast<ULONG>(size)
1132   Объявляет — DWORD bytes_transferred = 0;
1133   Объявляет — DWORD recv_flags = flags;
1134   Объявляет — int tmp_addrlen = (int)*addrlen;
1135   Объявляет — int result = ::WSARecvFrom(s, &buf, 1, &bytes_transferred, &recv_flags, static_cast<socket_addr_type*>(addr), &tmp_addrlen, 0, 0);
1137   Вызывает get_last_error(ec, true)
1138   Записывает в *addrlen значение (std::size_t)tmp_addrlen
1139   Если (ec.value() == ERROR_NETNAME_DELETED)
1140     Записывает в ec значение asio::error::connection_reset
1141   Иначе
1141     Если (ec.value() == ERROR_PORT_UNREACHABLE)
1142       Записывает в ec значение asio::error::connection_refused
1143     Иначе
1143       Если (ec.value() == WSAEMSGSIZE || ec.value() == ERROR_MORE_DATA)
1144         Записывает в result значение 0
1145   Если (result != 0)
1146     Возвращает socket_error_retval
1147   Вызывает asio::error::clear(ec)
1148   Возвращает bytes_transferred
1149   Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
1150     Объявляет — signed_size_type result = call_recvfrom(&msghdr::msg_namelen, s, data, size, flags, addr, addrlen);
1152     Вызывает get_last_error(ec, result < 0)
1153     Возвращает result
```

<a id="sym-2074286"></a>

## asio::detail::socket_ops::sync_recvfrom

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1157 · function

```
size_t asio::detail::socket_ops::sync_recvfrom(socket_type s,state_type state,buf * bufs,size_t count,int flags,void * addr,std::size_t * addrlen,asio::error_code & ec)
```

AST · строки 1157–1187

```
1160 Если (s == invalid_socket)
1162   Записывает в ec значение asio::error::bad_descriptor
1163   Возвращает 0
1167 Цикл — for (;;)
1170   Объявляет — signed_size_type bytes = socket_ops::recvfrom( s, bufs, count, flags, addr, addrlen, ec);
1174   Если (bytes >= 0)
1175     Возвращает bytes
1178   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
1181     Возвращает 0
1184   Если (socket_ops::poll_read(s, 0, -1, ec) < 0)
1185     Возвращает 0
```

<a id="sym-2074287"></a>

## asio::detail::socket_ops::sync_recvfrom1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1189 · function

```
size_t asio::detail::socket_ops::sync_recvfrom1(socket_type s,state_type state,void * data,size_t size,int flags,void * addr,std::size_t * addrlen,asio::error_code & ec)
```

AST · строки 1189–1219

```
1192 Если (s == invalid_socket)
1194   Записывает в ec значение asio::error::bad_descriptor
1195   Возвращает 0
1199 Цикл — for (;;)
1202   Объявляет — signed_size_type bytes = socket_ops::recvfrom1( s, data, size, flags, addr, addrlen, ec);
1206   Если (bytes >= 0)
1207     Возвращает bytes
1210   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
1213     Возвращает 0
1216   Если (socket_ops::poll_read(s, 0, -1, ec) < 0)
1217     Возвращает 0
```

<a id="sym-2074288"></a>

## asio::detail::socket_ops::complete_iocp_recvfrom

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1223 · function

```
void asio::detail::socket_ops::complete_iocp_recvfrom(const weak_cancel_token_type & cancel_token,asio::error_code & ec)
```

AST · строки 1223–1243

```
1228 Если (ec.value() == ERROR_NETNAME_DELETED)
1230   Если (cancel_token.expired())
1231     Записывает в ec значение asio::error::operation_aborted
1232   Иначе
1233     Записывает в ec значение asio::error::connection_reset
1235 Иначе
1235   Если (ec.value() == ERROR_PORT_UNREACHABLE)
1237     Записывает в ec значение asio::error::connection_refused
1239   Иначе
1239     Если (ec.value() == WSAEMSGSIZE || ec.value() == ERROR_MORE_DATA)
1241       Вызывает asio::error::clear(ec)
```

<a id="sym-2074289"></a>

## asio::detail::socket_ops::non_blocking_recvfrom

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1247 · function

```
bool asio::detail::socket_ops::non_blocking_recvfrom(socket_type s,buf * bufs,size_t count,int flags,void * addr,std::size_t * addrlen,asio::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1247–1277

```
1251 Цикл — for (;;)
1254   Объявляет — signed_size_type bytes = socket_ops::recvfrom( s, bufs, count, flags, addr, addrlen, ec);
1258   Если (bytes >= 0)
1260     Записывает в bytes_transferred значение bytes
1261     Возвращает true
1265   Если (ec == asio::error::interrupted)
1266     Переходит к следующей итерации — continue;
1269   Если (ec == asio::error::would_block || ec == asio::error::try_again)
1271     Возвращает false
1274   Записывает в bytes_transferred значение 0
1275   Возвращает true
```

<a id="sym-2074290"></a>

## asio::detail::socket_ops::non_blocking_recvfrom1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1279 · function

```
bool asio::detail::socket_ops::non_blocking_recvfrom1(socket_type s,void * data,size_t size,int flags,void * addr,std::size_t * addrlen,asio::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1279–1309

```
1283 Цикл — for (;;)
1286   Объявляет — signed_size_type bytes = socket_ops::recvfrom1( s, data, size, flags, addr, addrlen, ec);
1290   Если (bytes >= 0)
1292     Записывает в bytes_transferred значение bytes
1293     Возвращает true
1297   Если (ec == asio::error::interrupted)
1298     Переходит к следующей итерации — continue;
1301   Если (ec == asio::error::would_block || ec == asio::error::try_again)
1303     Возвращает false
1306   Записывает в bytes_transferred значение 0
1307   Возвращает true
```

<a id="sym-2074291"></a>

## asio::detail::socket_ops::recvmsg

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1313 · function

```
signed_size_type asio::detail::socket_ops::recvmsg(socket_type s,buf * bufs,size_t count,int in_flags,int & out_flags,asio::error_code & ec)
```

AST · строки 1313–1331

```
1316 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
1317   Записывает в out_flags значение 0
1318   Возвращает socket_ops::recv(s, bufs, count, in_flags, ec)
1319   Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
1320     Объявляет — msghdr msg = msghdr();
1321     Записывает в msg.msg_iov значение bufs
1322     Записывает в msg.msg_iovlen значение static_cast<int>(count)
1323     Объявляет — signed_size_type result = ::recvmsg(s, &msg, in_flags);
1324     Вызывает get_last_error(ec, result < 0)
1325     Если (result >= 0)
1326       Записывает в out_flags значение msg.msg_flags
1327     Иначе
1328       Записывает в out_flags значение 0
1329     Возвращает result
```

<a id="sym-2074292"></a>

## asio::detail::socket_ops::sync_recvmsg

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1333 · function

```
size_t asio::detail::socket_ops::sync_recvmsg(socket_type s,state_type state,buf * bufs,size_t count,int in_flags,int & out_flags,asio::error_code & ec)
```

AST · строки 1333–1364

```
1337 Если (s == invalid_socket)
1339   Записывает в ec значение asio::error::bad_descriptor
1340   Возвращает 0
1344 Цикл — for (;;)
1347   Объявляет — signed_size_type bytes = socket_ops::recvmsg( s, bufs, count, in_flags, out_flags, ec);
1351   Если (bytes >= 0)
1352     Возвращает bytes
1355   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
1358     Возвращает 0
1361   Если (socket_ops::poll_read(s, 0, -1, ec) < 0)
1362     Возвращает 0
```

<a id="sym-2074293"></a>

## asio::detail::socket_ops::complete_iocp_recvmsg

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1368 · function

```
void asio::detail::socket_ops::complete_iocp_recvmsg(const weak_cancel_token_type & cancel_token,asio::error_code & ec)
```

AST · строки 1368–1388

```
1373 Если (ec.value() == ERROR_NETNAME_DELETED)
1375   Если (cancel_token.expired())
1376     Записывает в ec значение asio::error::operation_aborted
1377   Иначе
1378     Записывает в ec значение asio::error::connection_reset
1380 Иначе
1380   Если (ec.value() == ERROR_PORT_UNREACHABLE)
1382     Записывает в ec значение asio::error::connection_refused
1384   Иначе
1384     Если (ec.value() == WSAEMSGSIZE || ec.value() == ERROR_MORE_DATA)
1386       Вызывает asio::error::clear(ec)
```

<a id="sym-2074294"></a>

## asio::detail::socket_ops::non_blocking_recvmsg

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1392 · function

```
bool asio::detail::socket_ops::non_blocking_recvmsg(socket_type s,buf * bufs,size_t count,int in_flags,int & out_flags,asio::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1392–1422

```
1396 Цикл — for (;;)
1399   Объявляет — signed_size_type bytes = socket_ops::recvmsg( s, bufs, count, in_flags, out_flags, ec);
1403   Если (bytes >= 0)
1405     Записывает в bytes_transferred значение bytes
1406     Возвращает true
1410   Если (ec == asio::error::interrupted)
1411     Переходит к следующей итерации — continue;
1414   Если (ec == asio::error::would_block || ec == asio::error::try_again)
1416     Возвращает false
1419   Записывает в bytes_transferred значение 0
1420   Возвращает true
```

<a id="sym-2074295"></a>

## asio::detail::socket_ops::send

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1426 · function

```
signed_size_type asio::detail::socket_ops::send(socket_type s,const buf * bufs,size_t count,int flags,asio::error_code & ec)
```

AST · строки 1426–1456

```
1429 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
1431   Объявляет — DWORD send_buf_count = static_cast<DWORD>(count);
1432   Объявляет — DWORD bytes_transferred = 0;
1433   Объявляет — DWORD send_flags = flags;
1434   Объявляет — int result = ::WSASend(s, const_cast<buf*>(bufs), send_buf_count, &bytes_transferred, send_flags, 0, 0);
1436   Вызывает get_last_error(ec, true)
1437   Если (ec.value() == ERROR_NETNAME_DELETED)
1438     Записывает в ec значение asio::error::connection_reset
1439   Иначе
1439     Если (ec.value() == ERROR_PORT_UNREACHABLE)
1440       Записывает в ec значение asio::error::connection_refused
1441   Если (result != 0)
1442     Возвращает socket_error_retval
1443   Вызывает asio::error::clear(ec)
1444   Возвращает bytes_transferred
1445   Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
1446     Объявляет — msghdr msg = msghdr();
1447     Записывает в msg.msg_iov значение const_cast<buf*>(bufs)
1448     Записывает в msg.msg_iovlen значение static_cast<int>(count)
1449     Ветка препроцессора — #if defined(ASIO_HAS_MSG_NOSIGNAL)
1450       Обновляет flags операцией |= с MSG_NOSIGNAL
1452     Объявляет — signed_size_type result = ::sendmsg(s, &msg, flags);
1453     Вызывает get_last_error(ec, result < 0)
1454     Возвращает result
```

<a id="sym-2074296"></a>

## asio::detail::socket_ops::send1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1458 · function

```
signed_size_type asio::detail::socket_ops::send1(socket_type s,const void * data,size_t size,int flags,asio::error_code & ec)
```

AST · строки 1458–1488

```
1461 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
1463   Объявляет — WSABUF buf;
1464   Записывает в buf.buf значение const_cast<char*>(static_cast<const char*>(data))
1465   Записывает в buf.len значение static_cast<ULONG>(size)
1466   Объявляет — DWORD bytes_transferred = 0;
1467   Объявляет — DWORD send_flags = flags;
1468   Объявляет — int result = ::WSASend(s, &buf, 1, &bytes_transferred, send_flags, 0, 0);
1470   Вызывает get_last_error(ec, true)
1471   Если (ec.value() == ERROR_NETNAME_DELETED)
1472     Записывает в ec значение asio::error::connection_reset
1473   Иначе
1473     Если (ec.value() == ERROR_PORT_UNREACHABLE)
1474       Записывает в ec значение asio::error::connection_refused
1475   Если (result != 0)
1476     Возвращает socket_error_retval
1477   Вызывает asio::error::clear(ec)
1478   Возвращает bytes_transferred
1479   Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
1480     Ветка препроцессора — #if defined(ASIO_HAS_MSG_NOSIGNAL)
1481       Обновляет flags операцией |= с MSG_NOSIGNAL
1483     Объявляет — signed_size_type result = ::send(s, static_cast<const char*>(data), size, flags);
1485     Вызывает get_last_error(ec, result < 0)
1486     Возвращает result
```

<a id="sym-2074297"></a>

## asio::detail::socket_ops::sync_send

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1490 · function

```
size_t asio::detail::socket_ops::sync_send(socket_type s,state_type state,const buf * bufs,size_t count,int flags,bool all_empty,asio::error_code & ec)
```

AST · строки 1490–1526

```
1493 Если (s == invalid_socket)
1495   Записывает в ec значение asio::error::bad_descriptor
1496   Возвращает 0
1500 Если (all_empty && (state & stream_oriented))
1502   Вызывает asio::error::clear(ec)
1503   Возвращает 0
1507 Цикл — for (;;)
1510   Объявляет — signed_size_type bytes = socket_ops::send(s, bufs, count, flags, ec);
1513   Если (bytes >= 0)
1514     Возвращает bytes
1517   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
1520     Возвращает 0
1523   Если (socket_ops::poll_write(s, 0, -1, ec) < 0)
1524     Возвращает 0
```

<a id="sym-2074298"></a>

## asio::detail::socket_ops::sync_send1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1528 · function

```
size_t asio::detail::socket_ops::sync_send1(socket_type s,state_type state,const void * data,size_t size,int flags,asio::error_code & ec)
```

AST · строки 1528–1564

```
1531 Если (s == invalid_socket)
1533   Записывает в ec значение asio::error::bad_descriptor
1534   Возвращает 0
1538 Если (size == 0 && (state & stream_oriented))
1540   Вызывает asio::error::clear(ec)
1541   Возвращает 0
1545 Цикл — for (;;)
1548   Объявляет — signed_size_type bytes = socket_ops::send1(s, data, size, flags, ec);
1551   Если (bytes >= 0)
1552     Возвращает bytes
1555   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
1558     Возвращает 0
1561   Если (socket_ops::poll_write(s, 0, -1, ec) < 0)
1562     Возвращает 0
```

<a id="sym-2074299"></a>

## asio::detail::socket_ops::complete_iocp_send

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1568 · function

```
void asio::detail::socket_ops::complete_iocp_send(const weak_cancel_token_type & cancel_token,asio::error_code & ec)
```

AST · строки 1568–1584

```
1573 Если (ec.value() == ERROR_NETNAME_DELETED)
1575   Если (cancel_token.expired())
1576     Записывает в ec значение asio::error::operation_aborted
1577   Иначе
1578     Записывает в ec значение asio::error::connection_reset
1580 Иначе
1580   Если (ec.value() == ERROR_PORT_UNREACHABLE)
1582     Записывает в ec значение asio::error::connection_refused
```

<a id="sym-2074300"></a>

## asio::detail::socket_ops::non_blocking_send

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1588 · function

```
bool asio::detail::socket_ops::non_blocking_send(socket_type s,const buf * bufs,size_t count,int flags,asio::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1588–1617

```
1592 Цикл — for (;;)
1595   Объявляет — signed_size_type bytes = socket_ops::send(s, bufs, count, flags, ec);
1598   Если (bytes >= 0)
1600     Записывает в bytes_transferred значение bytes
1601     Возвращает true
1605   Если (ec == asio::error::interrupted)
1606     Переходит к следующей итерации — continue;
1609   Если (ec == asio::error::would_block || ec == asio::error::try_again)
1611     Возвращает false
1614   Записывает в bytes_transferred значение 0
1615   Возвращает true
```

<a id="sym-2074301"></a>

## asio::detail::socket_ops::non_blocking_send1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1619 · function

```
bool asio::detail::socket_ops::non_blocking_send1(socket_type s,const void * data,size_t size,int flags,asio::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1619–1648

```
1623 Цикл — for (;;)
1626   Объявляет — signed_size_type bytes = socket_ops::send1(s, data, size, flags, ec);
1629   Если (bytes >= 0)
1631     Записывает в bytes_transferred значение bytes
1632     Возвращает true
1636   Если (ec == asio::error::interrupted)
1637     Переходит к следующей итерации — continue;
1640   Если (ec == asio::error::would_block || ec == asio::error::try_again)
1642     Возвращает false
1645   Записывает в bytes_transferred значение 0
1646   Возвращает true
```

<a id="sym-2074302"></a>

## asio::detail::socket_ops::sendto

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1652 · function

```
signed_size_type asio::detail::socket_ops::sendto(socket_type s,const buf * bufs,size_t count,int flags,const void * addr,std::size_t addrlen,asio::error_code & ec)
```

AST · строки 1652–1686

```
1656 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
1658   Объявляет — DWORD send_buf_count = static_cast<DWORD>(count);
1659   Объявляет — DWORD bytes_transferred = 0;
1660   Объявляет — int result = ::WSASendTo(s, const_cast<buf*>(bufs), send_buf_count, &bytes_transferred, flags, static_cast<const socket_addr_type*>(addr), static_cast<int>(addrlen), 0, 0);
1664   Вызывает get_last_error(ec, true)
1665   Если (ec.value() == ERROR_NETNAME_DELETED)
1666     Записывает в ec значение asio::error::connection_reset
1667   Иначе
1667     Если (ec.value() == ERROR_PORT_UNREACHABLE)
1668       Записывает в ec значение asio::error::connection_refused
1669   Если (result != 0)
1670     Возвращает socket_error_retval
1671   Вызывает asio::error::clear(ec)
1672   Возвращает bytes_transferred
1673   Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
1674     Объявляет — msghdr msg = msghdr();
1675     Вызывает init_msghdr_msg_name(msg.msg_name, addr)
1676     Записывает в msg.msg_namelen значение static_cast<int>(addrlen)
1677     Записывает в msg.msg_iov значение const_cast<buf*>(bufs)
1678     Записывает в msg.msg_iovlen значение static_cast<int>(count)
1679     Ветка препроцессора — #if defined(ASIO_HAS_MSG_NOSIGNAL)
1680       Обновляет flags операцией |= с MSG_NOSIGNAL
1682     Объявляет — signed_size_type result = ::sendmsg(s, &msg, flags);
1683     Вызывает get_last_error(ec, result < 0)
1684     Возвращает result
```

<a id="sym-2074303"></a>

## asio::detail::socket_ops::call_sendto

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1689 · function

```
signed_size_type asio::detail::socket_ops::call_sendto(SockLenType msghdr::*,socket_type s,const void * data,size_t size,int flags,const void * addr,std::size_t addrlen)
```

AST · строки 1689–1695

```
1693 Возвращает ::sendto(s, static_cast<char*>(const_cast<void*>(data)), size, flags, static_cast<const socket_addr_type*>(addr), (SockLenType)addrlen)
```

<a id="sym-2074304"></a>

## asio::detail::socket_ops::sendto1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1697 · function

```
signed_size_type asio::detail::socket_ops::sendto1(socket_type s,const void * data,size_t size,int flags,const void * addr,std::size_t addrlen,asio::error_code & ec)
```

AST · строки 1697–1728

```
1701 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
1703   Объявляет — WSABUF buf;
1704   Записывает в buf.buf значение const_cast<char*>(static_cast<const char*>(data))
1705   Записывает в buf.len значение static_cast<ULONG>(size)
1706   Объявляет — DWORD bytes_transferred = 0;
1707   Объявляет — int result = ::WSASendTo(s, &buf, 1, &bytes_transferred, flags, static_cast<const socket_addr_type*>(addr), static_cast<int>(addrlen), 0, 0);
1710   Вызывает get_last_error(ec, true)
1711   Если (ec.value() == ERROR_NETNAME_DELETED)
1712     Записывает в ec значение asio::error::connection_reset
1713   Иначе
1713     Если (ec.value() == ERROR_PORT_UNREACHABLE)
1714       Записывает в ec значение asio::error::connection_refused
1715   Если (result != 0)
1716     Возвращает socket_error_retval
1717   Вызывает asio::error::clear(ec)
1718   Возвращает bytes_transferred
1719   Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
1720     Ветка препроцессора — #if defined(ASIO_HAS_MSG_NOSIGNAL)
1721       Обновляет flags операцией |= с MSG_NOSIGNAL
1723     Объявляет — signed_size_type result = call_sendto(&msghdr::msg_namelen, s, data, size, flags, addr, addrlen);
1725     Вызывает get_last_error(ec, result < 0)
1726     Возвращает result
```

<a id="sym-2074305"></a>

## asio::detail::socket_ops::sync_sendto

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1730 · function

```
size_t asio::detail::socket_ops::sync_sendto(socket_type s,state_type state,const buf * bufs,size_t count,int flags,const void * addr,std::size_t addrlen,asio::error_code & ec)
```

AST · строки 1730–1761

```
1734 Если (s == invalid_socket)
1736   Записывает в ec значение asio::error::bad_descriptor
1737   Возвращает 0
1741 Цикл — for (;;)
1744   Объявляет — signed_size_type bytes = socket_ops::sendto( s, bufs, count, flags, addr, addrlen, ec);
1748   Если (bytes >= 0)
1749     Возвращает bytes
1752   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
1755     Возвращает 0
1758   Если (socket_ops::poll_write(s, 0, -1, ec) < 0)
1759     Возвращает 0
```

<a id="sym-2074306"></a>

## asio::detail::socket_ops::sync_sendto1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1763 · function

```
size_t asio::detail::socket_ops::sync_sendto1(socket_type s,state_type state,const void * data,size_t size,int flags,const void * addr,std::size_t addrlen,asio::error_code & ec)
```

AST · строки 1763–1794

```
1767 Если (s == invalid_socket)
1769   Записывает в ec значение asio::error::bad_descriptor
1770   Возвращает 0
1774 Цикл — for (;;)
1777   Объявляет — signed_size_type bytes = socket_ops::sendto1( s, data, size, flags, addr, addrlen, ec);
1781   Если (bytes >= 0)
1782     Возвращает bytes
1785   Если ((state & user_set_non_blocking) || (ec != asio::error::would_block && ec != asio::error::try_again))
1788     Возвращает 0
1791   Если (socket_ops::poll_write(s, 0, -1, ec) < 0)
1792     Возвращает 0
```

<a id="sym-2074307"></a>

## asio::detail::socket_ops::non_blocking_sendto

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1798 · function

```
bool asio::detail::socket_ops::non_blocking_sendto(socket_type s,const buf * bufs,size_t count,int flags,const void * addr,std::size_t addrlen,asio::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1798–1829

```
1803 Цикл — for (;;)
1806   Объявляет — signed_size_type bytes = socket_ops::sendto( s, bufs, count, flags, addr, addrlen, ec);
1810   Если (bytes >= 0)
1812     Записывает в bytes_transferred значение bytes
1813     Возвращает true
1817   Если (ec == asio::error::interrupted)
1818     Переходит к следующей итерации — continue;
1821   Если (ec == asio::error::would_block || ec == asio::error::try_again)
1823     Возвращает false
1826   Записывает в bytes_transferred значение 0
1827   Возвращает true
```

<a id="sym-2074308"></a>

## asio::detail::socket_ops::non_blocking_sendto1

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1831 · function

```
bool asio::detail::socket_ops::non_blocking_sendto1(socket_type s,const void * data,size_t size,int flags,const void * addr,std::size_t addrlen,asio::error_code & ec,size_t & bytes_transferred)
```

AST · строки 1831–1862

```
1836 Цикл — for (;;)
1839   Объявляет — signed_size_type bytes = socket_ops::sendto1( s, data, size, flags, addr, addrlen, ec);
1843   Если (bytes >= 0)
1845     Записывает в bytes_transferred значение bytes
1846     Возвращает true
1850   Если (ec == asio::error::interrupted)
1851     Переходит к следующей итерации — continue;
1854   Если (ec == asio::error::would_block || ec == asio::error::try_again)
1856     Возвращает false
1859   Записывает в bytes_transferred значение 0
1860   Возвращает true
```

<a id="sym-2074309"></a>

## asio::detail::socket_ops::socket

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1866 · function

```
socket_type asio::detail::socket_ops::socket(int af,int type,int protocol,asio::error_code & ec)
```

AST · строки 1866–1908

```
1869 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
1870   Объявляет — socket_type s = ::WSASocketW(af, type, protocol, 0, 0, WSA_FLAG_OVERLAPPED);
1871   Вызывает get_last_error(ec, s == invalid_socket)
1872   Если (s == invalid_socket)
1873     Возвращает s
1875   Если (af == ASIO_OS_DEF(AF_INET6))
1880     Объявляет — DWORD optval = 0;
1881     Вызывает ::setsockopt(s, IPPROTO_IPV6, IPV6_V6ONLY, reinterpret_cast<const char*>(&optval), sizeof(optval))
1885   Возвращает s
1886   Ветка препроцессора — #elif defined(__MACH__) && defined(__APPLE__) || defined(__FreeBSD__)
1887     Объявляет — socket_type s = ::socket(af, type, protocol);
1888     Вызывает get_last_error(ec, s == invalid_socket)
1889     Если (s == invalid_socket)
1890       Возвращает s
1892     Объявляет — int optval = 1;
1893     Объявляет — int result = ::setsockopt(s, SOL_SOCKET, SO_NOSIGPIPE, &optval, sizeof(optval));
1895     Вызывает get_last_error(ec, result != 0)
1896     Если (result != 0)
1898       Вызывает ::close(s)
1899       Возвращает invalid_socket
1902     Возвращает s
1903     Ветка препроцессора — #else
1904       Объявляет — int s = ::socket(af, type, protocol);
1905       Вызывает get_last_error(ec, s < 0)
1906       Возвращает s
```

<a id="sym-2074310"></a>

## asio::detail::socket_ops::call_setsockopt

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1911 · function

```
int asio::detail::socket_ops::call_setsockopt(SockLenType msghdr::*,socket_type s,int level,int optname,const void * optval,std::size_t optlen)
```

AST · строки 1911–1917

```
1915 Возвращает ::setsockopt(s, level, optname, (const char*)optval, (SockLenType)optlen)
```

<a id="sym-2074311"></a>

## asio::detail::socket_ops::setsockopt

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1919 · function

```
int asio::detail::socket_ops::setsockopt(socket_type s,state_type & state,int level,int optname,const void * optval,std::size_t optlen,asio::error_code & ec)
```

AST с фрагментами · строки 1919–1994

```
1922 Если (s == invalid_socket)
1924   Записывает в ec значение asio::error::bad_descriptor
1925   Возвращает socket_error_retval
1928 Если (level == custom_socket_option_level && optname == always_fail_option)
1930   Записывает в ec значение asio::error::invalid_argument
1931   Возвращает socket_error_retval
1934 Если (level == custom_socket_option_level && optname == enable_connection_aborted_option)
1937   Если (optlen != sizeof(int))
1939     Записывает в ec значение asio::error::invalid_argument
1940     Возвращает socket_error_retval
1943   Если (*static_cast<const int*>(optval))
1944     Обновляет state операцией |= с enable_connection_aborted
1945   Иначе
1946     Обновляет state операцией &= с ~enable_connection_aborted
1947   Вызывает asio::error::clear(ec)
1948   Возвращает 0
1951 Если (level == SOL_SOCKET && optname == SO_LINGER)
1952   Обновляет state операцией |= с user_set_linger
1954 Ветка препроцессора — #if defined(__BORLANDC__)
1958   Если (HMODULE winsock_module = ::GetModuleHandleA("ws2_32"))
1960     Операция — typedef int (WSAAPI *sso_t)(SOCKET, int, int, const char*, int);
1961     Если (sso_t sso = (sso_t)::GetProcAddress(winsock_module, "setsockopt"))
1963       Объявляет — int result = sso(s, level, optname, reinterpret_cast<const char*>(optval), static_cast<int>(optlen));
1966       Вызывает get_last_error(ec, result != 0)
1967       Возвращает result
1970   Записывает в ec значение asio::error::fault
1971   Возвращает socket_error_retval
1972   Ветка препроцессора — #else // defined(__BORLANDC__)
1973     Объявляет — int result = call_setsockopt(&msghdr::msg_namelen, s, level, optname, optval, optlen);
1975     Вызывает get_last_error(ec, result != 0)
1976     Если (result == 0)
1978       Ветка препроцессора — #if defined(__MACH__) && defined(__APPLE__) \
1983         Если ((state & datagram_oriented) && level == SOL_SOCKET && optname == SO_REUSEADDR)
1986           Вызывает call_setsockopt(&msghdr::msg_namelen, s, SOL_SOCKET, SO_REUSEPORT, optval, optlen)
1992     Возвращает result
```

<a id="sym-2074312"></a>

## asio::detail::socket_ops::call_getsockopt

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 1997 · function

```
int asio::detail::socket_ops::call_getsockopt(SockLenType msghdr::*,socket_type s,int level,int optname,void * optval,std::size_t * optlen)
```

AST · строки 1997–2005

```
2001 Объявляет — SockLenType tmp_optlen = (SockLenType)*optlen;
2002 Объявляет — int result = ::getsockopt(s, level, optname, (char*)optval, &tmp_optlen);
2003 Записывает в *optlen значение (std::size_t)tmp_optlen
2004 Возвращает result
```

<a id="sym-2074313"></a>

## asio::detail::socket_ops::getsockopt

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2007 · function

```
int asio::detail::socket_ops::getsockopt(socket_type s,state_type state,int level,int optname,void * optval,size_t * optlen,asio::error_code & ec)
```

AST с фрагментами · строки 2007–2100

```
2010 Если (s == invalid_socket)
2012   Записывает в ec значение asio::error::bad_descriptor
2013   Возвращает socket_error_retval
2016 Если (level == custom_socket_option_level && optname == always_fail_option)
2018   Записывает в ec значение asio::error::invalid_argument
2019   Возвращает socket_error_retval
2022 Если (level == custom_socket_option_level && optname == enable_connection_aborted_option)
2025   Если (*optlen != sizeof(int))
2027     Записывает в ec значение asio::error::invalid_argument
2028     Возвращает socket_error_retval
2031   Записывает в *static_cast<int*>(optval) значение (state & enable_connection_aborted) ? 1 : 0
2032   Вызывает asio::error::clear(ec)
2033   Возвращает 0
2036 Ветка препроцессора — #if defined(__BORLANDC__)
2040   Если (HMODULE winsock_module = ::GetModuleHandleA("ws2_32"))
2042     Операция — typedef int (WSAAPI *gso_t)(SOCKET, int, int, char*, int*);
2043     Если (gso_t gso = (gso_t)::GetProcAddress(winsock_module, "getsockopt"))
2045       Объявляет — int tmp_optlen = static_cast<int>(*optlen);
2046       Объявляет — int result = gso(s, level, optname, reinterpret_cast<char*>(optval), &tmp_optlen);
2048       Вызывает get_last_error(ec, result != 0)
2049       Записывает в *optlen значение static_cast<size_t>(tmp_optlen)
2050       Если (result != 0 && level == IPPROTO_IPV6 && optname == IPV6_V6ONLY && ec.value() == WSAENOPROTOOPT && *optlen == sizeof(DWORD))
2058         Записывает в *static_cast<DWORD*>(optval) значение 1
2059         Вызывает asio::error::clear(ec)
2061       Возвращает result
2064   Записывает в ec значение asio::error::fault
2065   Возвращает socket_error_retval
2066   Ветка препроцессора — #elif defined(ASIO_WINDOWS) || defined(__CYGWIN__)
2067     Объявляет — int result = call_getsockopt(&msghdr::msg_namelen, s, level, optname, optval, optlen);
2069     Вызывает get_last_error(ec, result != 0)
2070     Если (result != 0 && level == IPPROTO_IPV6 && optname == IPV6_V6ONLY && ec.value() == WSAENOPROTOOPT && *optlen == sizeof(DWORD))
2078       Записывает в *static_cast<DWORD*>(optval) значение 1
2079       Вызывает asio::error::clear(ec)
2081     Возвращает result
2082     Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
2083       Объявляет — int result = call_getsockopt(&msghdr::msg_namelen, s, level, optname, optval, optlen);
2085       Вызывает get_last_error(ec, result != 0)
2086       Ветка препроцессора — #if defined(__linux__)
2087         Если (result == 0 && level == SOL_SOCKET && *optlen == sizeof(int) && (optname == SO_SNDBUF || optname == SO_RCVBUF))
2095           Обновляет *static_cast<int*>(optval) операцией /= с 2
2098       Возвращает result
```

<a id="sym-2074314"></a>

## asio::detail::socket_ops::call_getpeername

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2103 · function

```
int asio::detail::socket_ops::call_getpeername(SockLenType msghdr::*,socket_type s,void * addr,std::size_t * addrlen)
```

AST · строки 2103–2111

```
2106 Объявляет — SockLenType tmp_addrlen = (SockLenType)*addrlen;
2107 Объявляет — int result = ::getpeername(s, static_cast<socket_addr_type*>(addr), &tmp_addrlen);
2109 Записывает в *addrlen значение (std::size_t)tmp_addrlen
2110 Возвращает result
```

<a id="sym-2074315"></a>

## asio::detail::socket_ops::getpeername

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2113 · function

```
int asio::detail::socket_ops::getpeername(socket_type s,void * addr,std::size_t * addrlen,bool cached,asio::error_code & ec)
```

AST · строки 2113–2153

```
2116 Если (s == invalid_socket)
2118   Записывает в ec значение asio::error::bad_descriptor
2119   Возвращает socket_error_retval
2122 Ветка препроцессора — #if defined(ASIO_WINDOWS) && !defined(ASIO_WINDOWS_APP) \
2124   Если (cached)
2127     Объявляет — DWORD connect_time = 0;
2128     Объявляет — size_t connect_time_len = sizeof(connect_time);
2129     Если (socket_ops::getsockopt(s, 0, SOL_SOCKET, SO_CONNECT_TIME, &connect_time, &connect_time_len, ec) == socket_error_retval)
2132       Возвращает socket_error_retval
2134     Если (connect_time == 0xFFFFFFFF)
2136       Записывает в ec значение asio::error::not_connected
2137       Возвращает socket_error_retval
2141     Вызывает asio::error::clear(ec)
2142     Возвращает 0
2144   Ветка препроцессора — #else // defined(ASIO_WINDOWS) && !defined(ASIO_WINDOWS_APP)
2146     Операция — (void)cached
2150 Объявляет — int result = call_getpeername(&msghdr::msg_namelen, s, addr, addrlen);
2151 Вызывает get_last_error(ec, result != 0)
2152 Возвращает result
```

<a id="sym-2074316"></a>

## asio::detail::socket_ops::call_getsockname

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2156 · function

```
int asio::detail::socket_ops::call_getsockname(SockLenType msghdr::*,socket_type s,void * addr,std::size_t * addrlen)
```

AST · строки 2156–2164

```
2159 Объявляет — SockLenType tmp_addrlen = (SockLenType)*addrlen;
2160 Объявляет — int result = ::getsockname(s, static_cast<socket_addr_type*>(addr), &tmp_addrlen);
2162 Записывает в *addrlen значение (std::size_t)tmp_addrlen
2163 Возвращает result
```

<a id="sym-2074317"></a>

## asio::detail::socket_ops::getsockname

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2166 · function

```
int asio::detail::socket_ops::getsockname(socket_type s,void * addr,std::size_t * addrlen,asio::error_code & ec)
```

AST · строки 2166–2178

```
2169 Если (s == invalid_socket)
2171   Записывает в ec значение asio::error::bad_descriptor
2172   Возвращает socket_error_retval
2175 Объявляет — int result = call_getsockname(&msghdr::msg_namelen, s, addr, addrlen);
2176 Вызывает get_last_error(ec, result != 0)
2177 Возвращает result
```

<a id="sym-2074318"></a>

## asio::detail::socket_ops::ioctl

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2180 · function

```
int asio::detail::socket_ops::ioctl(socket_type s,state_type & state,int cmd,ioctl_arg_type * arg,asio::error_code & ec)
```

AST · строки 2180–2222

```
2183 Если (s == invalid_socket)
2185   Записывает в ec значение asio::error::bad_descriptor
2186   Возвращает socket_error_retval
2189 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
2190   Объявляет — int result = ::ioctlsocket(s, cmd, arg);
2191   Ветка препроцессора — #elif defined(__MACH__) && defined(__APPLE__) \
2193     Объявляет — int result = ::ioctl(s, static_cast<unsigned int>(cmd), arg);
2194     Ветка препроцессора — #else
2195       Объявляет — int result = ::ioctl(s, cmd, arg);
2197 Вызывает get_last_error(ec, result < 0)
2198 Если (result >= 0)
2205   Если (cmd == static_cast<int>(FIONBIO))
2207     Если (*arg)
2209       Обновляет state операцией |= с user_set_non_blocking
2211     Иначе
2216       Обновляет state операцией &= с ~(user_set_non_blocking | internal_non_blocking)
2221 Возвращает result
```

<a id="sym-2074319"></a>

## asio::detail::socket_ops::select

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2224 · function

```
int asio::detail::socket_ops::select(int nfds,fd_set * readfds,fd_set * writefds,fd_set * exceptfds,timeval * timeout,asio::error_code & ec)
```

AST · строки 2224–2263

```
2227 Ветка препроцессора — #if defined(__EMSCRIPTEN__)
2228   Записывает в exceptfds значение 0
2230 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
2231   Если (!readfds && !writefds && !exceptfds && timeout)
2233     Объявляет — DWORD milliseconds = timeout->tv_sec * 1000 + timeout->tv_usec / 1000;
2234     Если (milliseconds == 0)
2235       Записывает в milliseconds значение 1
2236     Вызывает ::Sleep(milliseconds)
2237     Вызывает asio::error::clear(ec)
2238     Возвращает 0
2247   Если (timeout && timeout->tv_sec == 0 && timeout->tv_usec > 0 && timeout->tv_usec < 1000)
2249     Записывает в timeout->tv_usec значение 1000
2252 Ветка препроцессора — #if defined(__hpux) && defined(__SELECT)
2253   Объявляет — timespec ts;
2254   Записывает в ts.tv_sec значение timeout ? timeout->tv_sec : 0
2255   Записывает в ts.tv_nsec значение timeout ? timeout->tv_usec * 1000 : 0
2256   Объявляет — int result = ::pselect(nfds, readfds, writefds, exceptfds, timeout ? &ts : 0, 0);
2258   Ветка препроцессора — #else
2259     Объявляет — int result = ::select(nfds, readfds, writefds, exceptfds, timeout);
2261 Вызывает get_last_error(ec, result < 0)
2262 Возвращает result
```

<a id="sym-2074320"></a>

## asio::detail::socket_ops::poll_read

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2265 · function

```
int asio::detail::socket_ops::poll_read(socket_type s,state_type state,int msec,asio::error_code & ec)
```

AST · строки 2265–2315

```
2268 Если (s == invalid_socket)
2270   Записывает в ec значение asio::error::bad_descriptor
2271   Возвращает socket_error_retval
2274 Ветка препроцессора — #if defined(ASIO_WINDOWS) \
2277   Объявляет — fd_set fds;
2278   Вызывает FD_ZERO(&fds)
2279   Вызывает FD_SET(s, &fds)
2280   Объявляет — timeval timeout_obj;
2281   Объявляет — timeval* timeout;
2282   Если (state & user_set_non_blocking)
2284     Записывает в timeout_obj.tv_sec значение 0
2285     Записывает в timeout_obj.tv_usec значение 0
2286     Записывает в timeout значение &timeout_obj
2288   Иначе
2288     Если (msec >= 0)
2290       Записывает в timeout_obj.tv_sec значение msec / 1000
2291       Записывает в timeout_obj.tv_usec значение (msec % 1000) * 1000
2292       Записывает в timeout значение &timeout_obj
2294     Иначе
2295       Записывает в timeout значение 0
2296   Объявляет — int result = ::select(s + 1, &fds, 0, 0, timeout);
2297   Вызывает get_last_error(ec, result < 0)
2298   Ветка препроцессора — #else // defined(ASIO_WINDOWS)
2301     Объявляет — pollfd fds;
2302     Записывает в fds.fd значение s
2303     Записывает в fds.events значение POLLIN
2304     Записывает в fds.revents значение 0
2305     Объявляет — int timeout = (state & user_set_non_blocking) ? 0 : msec;
2306     Объявляет — int result = ::poll(&fds, 1, timeout);
2307     Вызывает get_last_error(ec, result < 0)
2311 Если (result == 0)
2312   Если (state & user_set_non_blocking)
2313     Записывает в ec значение asio::error::would_block
2314 Возвращает result
```

<a id="sym-2074321"></a>

## asio::detail::socket_ops::poll_write

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2317 · function

```
int asio::detail::socket_ops::poll_write(socket_type s,state_type state,int msec,asio::error_code & ec)
```

AST · строки 2317–2367

```
2320 Если (s == invalid_socket)
2322   Записывает в ec значение asio::error::bad_descriptor
2323   Возвращает socket_error_retval
2326 Ветка препроцессора — #if defined(ASIO_WINDOWS) \
2329   Объявляет — fd_set fds;
2330   Вызывает FD_ZERO(&fds)
2331   Вызывает FD_SET(s, &fds)
2332   Объявляет — timeval timeout_obj;
2333   Объявляет — timeval* timeout;
2334   Если (state & user_set_non_blocking)
2336     Записывает в timeout_obj.tv_sec значение 0
2337     Записывает в timeout_obj.tv_usec значение 0
2338     Записывает в timeout значение &timeout_obj
2340   Иначе
2340     Если (msec >= 0)
2342       Записывает в timeout_obj.tv_sec значение msec / 1000
2343       Записывает в timeout_obj.tv_usec значение (msec % 1000) * 1000
2344       Записывает в timeout значение &timeout_obj
2346     Иначе
2347       Записывает в timeout значение 0
2348   Объявляет — int result = ::select(s + 1, 0, &fds, 0, timeout);
2349   Вызывает get_last_error(ec, result < 0)
2350   Ветка препроцессора — #else // defined(ASIO_WINDOWS)
2353     Объявляет — pollfd fds;
2354     Записывает в fds.fd значение s
2355     Записывает в fds.events значение POLLOUT
2356     Записывает в fds.revents значение 0
2357     Объявляет — int timeout = (state & user_set_non_blocking) ? 0 : msec;
2358     Объявляет — int result = ::poll(&fds, 1, timeout);
2359     Вызывает get_last_error(ec, result < 0)
2363 Если (result == 0)
2364   Если (state & user_set_non_blocking)
2365     Записывает в ec значение asio::error::would_block
2366 Возвращает result
```

<a id="sym-2074322"></a>

## asio::detail::socket_ops::poll_error

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2369 · function

```
int asio::detail::socket_ops::poll_error(socket_type s,state_type state,int msec,asio::error_code & ec)
```

AST · строки 2369–2419

```
2372 Если (s == invalid_socket)
2374   Записывает в ec значение asio::error::bad_descriptor
2375   Возвращает socket_error_retval
2378 Ветка препроцессора — #if defined(ASIO_WINDOWS) \
2381   Объявляет — fd_set fds;
2382   Вызывает FD_ZERO(&fds)
2383   Вызывает FD_SET(s, &fds)
2384   Объявляет — timeval timeout_obj;
2385   Объявляет — timeval* timeout;
2386   Если (state & user_set_non_blocking)
2388     Записывает в timeout_obj.tv_sec значение 0
2389     Записывает в timeout_obj.tv_usec значение 0
2390     Записывает в timeout значение &timeout_obj
2392   Иначе
2392     Если (msec >= 0)
2394       Записывает в timeout_obj.tv_sec значение msec / 1000
2395       Записывает в timeout_obj.tv_usec значение (msec % 1000) * 1000
2396       Записывает в timeout значение &timeout_obj
2398     Иначе
2399       Записывает в timeout значение 0
2400   Объявляет — int result = ::select(s + 1, 0, 0, &fds, timeout);
2401   Вызывает get_last_error(ec, result < 0)
2402   Ветка препроцессора — #else // defined(ASIO_WINDOWS)
2405     Объявляет — pollfd fds;
2406     Записывает в fds.fd значение s
2407     Записывает в fds.events значение POLLPRI | POLLERR | POLLHUP
2408     Записывает в fds.revents значение 0
2409     Объявляет — int timeout = (state & user_set_non_blocking) ? 0 : msec;
2410     Объявляет — int result = ::poll(&fds, 1, timeout);
2411     Вызывает get_last_error(ec, result < 0)
2415 Если (result == 0)
2416   Если (state & user_set_non_blocking)
2417     Записывает в ec значение asio::error::would_block
2418 Возвращает result
```

<a id="sym-2074323"></a>

## asio::detail::socket_ops::poll_connect

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2421 · function

```
int asio::detail::socket_ops::poll_connect(socket_type s,int msec,asio::error_code & ec)
```

AST · строки 2421–2464

```
2423 Если (s == invalid_socket)
2425   Записывает в ec значение asio::error::bad_descriptor
2426   Возвращает socket_error_retval
2429 Ветка препроцессора — #if defined(ASIO_WINDOWS) \
2432   Объявляет — fd_set write_fds;
2433   Вызывает FD_ZERO(&write_fds)
2434   Вызывает FD_SET(s, &write_fds)
2435   Объявляет — fd_set except_fds;
2436   Вызывает FD_ZERO(&except_fds)
2437   Вызывает FD_SET(s, &except_fds)
2438   Объявляет — timeval timeout_obj;
2439   Объявляет — timeval* timeout;
2440   Если (msec >= 0)
2442     Записывает в timeout_obj.tv_sec значение msec / 1000
2443     Записывает в timeout_obj.tv_usec значение (msec % 1000) * 1000
2444     Записывает в timeout значение &timeout_obj
2446   Иначе
2447     Записывает в timeout значение 0
2448   Объявляет — int result = ::select(s + 1, 0, &write_fds, &except_fds, timeout);
2449   Вызывает get_last_error(ec, result < 0)
2450   Возвращает result
2451   Ветка препроцессора — #else // defined(ASIO_WINDOWS)
2454     Объявляет — pollfd fds;
2455     Записывает в fds.fd значение s
2456     Записывает в fds.events значение POLLOUT
2457     Записывает в fds.revents значение 0
2458     Объявляет — int result = ::poll(&fds, 1, msec);
2459     Вызывает get_last_error(ec, result < 0)
2460     Возвращает result
```

<a id="sym-2074324"></a>

## asio::detail::socket_ops::inet_ntop

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2468 · function

```
const char * asio::detail::socket_ops::inet_ntop(int af,const void * src,char * dest,size_t length,unsigned long scope_id,asio::error_code & ec)
```

AST с фрагментами · строки 2468–2589

```
2471 Вызывает clear_last_error()
2472 Ветка препроцессора — #if defined(ASIO_WINDOWS_RUNTIME)
2473   Объявляет — using namespace std;
2474   Объявляет — const unsigned char* bytes = static_cast<const unsigned char*>(src);
2475   Если (af == ASIO_OS_DEF(AF_INET))
2477     Вызывает sprintf_s(dest, length, "%u.%u.%u.%u", bytes[0], bytes[1], bytes[2], bytes[3])
2479     Возвращает dest
2481   Иначе
2481     Если (af == ASIO_OS_DEF(AF_INET6))
2483       Объявляет — size_t n = 0, b = 0, z = 0;
2484       Цикл с условием — while (n < length && b < 16)
2486         Если (bytes[b] == 0 && bytes[b + 1] == 0 && z == 0)
2488           Тело цикла — do
2488             Обновляет b операцией += с 2
2488           Условие продолжения — (b < 16 && bytes[b] == 0 && bytes[b + 1] == 0)
2489           Операция — n += sprintf_s(dest + n, length - n, ":%s", b < 16 ? "" : ":"), ++z
2491         Иначе
2493           Обновляет n операцией += с sprintf_s(dest + n, length - n, "%s%x", b ? ":" : "", (static_cast<u_long_type>(bytes[b]) << 8) | bytes[b + 1])
2495           Обновляет b операцией += с 2
2498       Если (scope_id)
2499         Обновляет n операцией += с sprintf_s(dest + n, length - n, "%%%lu", scope_id)
2500       Возвращает dest
2502     Иначе
2504       Записывает в ec значение asio::error::address_family_not_supported
2505       Возвращает 0
2507   Ветка препроцессора — #elif defined(ASIO_WINDOWS) || defined(__CYGWIN__)
2508     Объявляет — using namespace std;
2510     Если (af != ASIO_OS_DEF(AF_INET) && af != ASIO_OS_DEF(AF_INET6))
2512       Записывает в ec значение asio::error::address_family_not_supported
2513       Возвращает 0
2516     Объявляет — union { socket_addr_type base; sockaddr_storage_type storage; sockaddr_in4_type v4; sockaddr_in6_type v6; } address;
2523     Объявляет — DWORD address_length;
2524     Если (af == ASIO_OS_DEF(AF_INET))
2526       Записывает в address_length значение sizeof(sockaddr_in4_type)
2527       Записывает в address.v4.sin_family значение ASIO_OS_DEF(AF_INET)
2528       Записывает в address.v4.sin_port значение 0
2529       Вызывает memcpy(&address.v4.sin_addr, src, sizeof(in4_addr_type))
2531     Иначе
2533       Записывает в address_length значение sizeof(sockaddr_in6_type)
2534       Записывает в address.v6.sin6_family значение ASIO_OS_DEF(AF_INET6)
2535       Записывает в address.v6.sin6_port значение 0
2536       Записывает в address.v6.sin6_flowinfo значение 0
2537       Записывает в address.v6.sin6_scope_id значение scope_id
2538       Вызывает memcpy(&address.v6.sin6_addr, src, sizeof(in6_addr_type))
2541     Объявляет — DWORD string_length = static_cast<DWORD>(length);
2542     Ветка препроцессора — #if defined(BOOST_NO_ANSI_APIS) || (defined(_MSC_VER) && (_MSC_VER >= 1800))
2543       Объявляет — LPWSTR string_buffer = (LPWSTR)_alloca(length * sizeof(WCHAR));
2544       Объявляет — int result = ::WSAAddressToStringW(&address.base, address_length, 0, string_buffer, &string_length);
2546       Вызывает get_last_error(ec, true)
2547       Вызывает ::WideCharToMultiByte(CP_ACP, 0, string_buffer, -1, dest, static_cast<int>(length), 0, 0)
2549       Ветка препроцессора — #else
2550         Объявляет — int result = ::WSAAddressToStringA(&address.base, address_length, 0, dest, &string_length);
2552         Вызывает get_last_error(ec, true)
2556     Если (result != socket_error_retval)
2557       Вызывает asio::error::clear(ec)
2560     Иначе
2560       Если (result == socket_error_retval && !ec)
2561         Записывает в ec значение asio::error::invalid_argument
2563     Возвращает result == socket_error_retval ? 0 : dest
2564     Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
2565       Объявляет — const char* result = ::inet_ntop(af, src, dest, static_cast<int>(length));
2566       Вызывает get_last_error(ec, true)
2567       Если (result == 0 && !ec)
2568         Записывает в ec значение asio::error::invalid_argument
2569       Если (result != 0 && af == ASIO_OS_DEF(AF_INET6) && scope_id != 0)
2571         Объявляет — using namespace std;
2572         Объявляет — char if_name[(IF_NAMESIZE > 21 ? IF_NAMESIZE : 21) + 1] = "%";
2573         Объявляет — const in6_addr_type* ipv6_address = static_cast<const in6_addr_type*>(src);
2574         Объявляет — bool is_link_local = ((ipv6_address->s6_addr[0] == 0xfe) && ((ipv6_address->s6_addr[1] & 0xc0) == 0x80));
2576         Объявляет — bool is_multicast_link_local = ((ipv6_address->s6_addr[0] == 0xff) && ((ipv6_address->s6_addr[1] & 0x0f) == 0x02));
2578         Если ((!is_link_local && !is_multicast_link_local) || if_indextoname(static_cast<unsigned>(scope_id), if_name + 1) == 0)
2579           Операция — 
2580         Ветка препроцессора — #if defined(ASIO_HAS_SNPRINTF)
2581           Вызывает snprintf(if_name + 1, sizeof(if_name) - 1, "%lu", scope_id)
2582           Ветка препроцессора — #else // defined(ASIO_HAS_SNPRINTF)
2583             Вызывает sprintf(if_name + 1, "%lu", scope_id)
2585         Вызывает strcat(dest, if_name)
2587       Возвращает result
```

<a id="sym-2074325"></a>

## asio::detail::socket_ops::inet_pton

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2591 · function

```
int asio::detail::socket_ops::inet_pton(int af,const char * src,void * dest,unsigned long * scope_id,asio::error_code & ec)
```

AST · строки 2591–2845

```
2594 Вызывает clear_last_error()
2595 Ветка препроцессора — #if defined(ASIO_WINDOWS_RUNTIME)
2596   Объявляет — using namespace std;
2597   Объявляет — unsigned char* bytes = static_cast<unsigned char*>(dest);
2598   Если (af == ASIO_OS_DEF(AF_INET))
2600     Объявляет — unsigned int b0, b1, b2, b3;
2601     Если (sscanf_s(src, "%u.%u.%u.%u", &b0, &b1, &b2, &b3) != 4)
2603       Записывает в ec значение asio::error::invalid_argument
2604       Возвращает -1
2606     Если (b0 > 255 || b1 > 255 || b2 > 255 || b3 > 255)
2608       Записывает в ec значение asio::error::invalid_argument
2609       Возвращает -1
2611     Записывает в bytes[0] значение static_cast<unsigned char>(b0)
2612     Записывает в bytes[1] значение static_cast<unsigned char>(b1)
2613     Записывает в bytes[2] значение static_cast<unsigned char>(b2)
2614     Записывает в bytes[3] значение static_cast<unsigned char>(b3)
2615     Вызывает asio::error::clear(ec)
2616     Возвращает 1
2618   Иначе
2618     Если (af == ASIO_OS_DEF(AF_INET6))
2620       Объявляет — unsigned char* bytes = static_cast<unsigned char*>(dest);
2621       Вызывает std::memset(bytes, 0, 16)
2622       Объявляет — unsigned char back_bytes[16] = { 0 };
2623       Объявляет — int num_front_bytes = 0, num_back_bytes = 0;
2624       Объявляет — const char* p = src;
2626       Объявляет — enum { fword, fcolon, bword, scope, done } state = fword;
2627       Объявляет — unsigned long current_word = 0;
2628       Цикл с условием — while (state != done)
2630         Если (current_word > 0xFFFF)
2632           Записывает в ec значение asio::error::invalid_argument
2633           Возвращает -1
2636         Выбор ветви — switch (state)
2638           Ветка fword
2639             Если (*p >= '0' && *p <= '9')
2640               Записывает в current_word значение current_word * 16 + *p++ - '0'
2641             Иначе
2641               Если (*p >= 'a' && *p <= 'f')
2642                 Записывает в current_word значение current_word * 16 + *p++ - 'a' + 10
2643               Иначе
2643                 Если (*p >= 'A' && *p <= 'F')
2644                   Записывает в current_word значение current_word * 16 + *p++ - 'A' + 10
2645                 Иначе
2647                   Если (num_front_bytes == 16)
2649                     Записывает в ec значение asio::error::invalid_argument
2650                     Возвращает -1
2653                   Записывает в bytes[num_front_bytes++] значение (current_word >> 8) & 0xFF
2654                   Записывает в bytes[num_front_bytes++] значение current_word & 0xFF
2655                   Записывает в current_word значение 0
2657                   Если (*p == ':')
2658                     Операция — state = fcolon, ++p
2659                   Иначе
2659                     Если (*p == '%')
2660                       Операция — state = scope, ++p
2661                     Иначе
2661                       Если (*p == 0)
2662                         Записывает в state значение done
2663                       Иначе
2665                         Записывает в ec значение asio::error::invalid_argument
2666                         Возвращает -1
2669             Выходит из ближайшего цикла или switch — break;
2671           Ветка fcolon
2672             Если (*p == ':')
2673               Операция — state = bword, ++p
2674             Иначе
2675               Записывает в state значение fword
2676             Выходит из ближайшего цикла или switch — break;
2678           Ветка bword
2679             Если (*p >= '0' && *p <= '9')
2680               Записывает в current_word значение current_word * 16 + *p++ - '0'
2681             Иначе
2681               Если (*p >= 'a' && *p <= 'f')
2682                 Записывает в current_word значение current_word * 16 + *p++ - 'a' + 10
2683               Иначе
2683                 Если (*p >= 'A' && *p <= 'F')
2684                   Записывает в current_word значение current_word * 16 + *p++ - 'A' + 10
2685                 Иначе
2687                   Если (num_front_bytes + num_back_bytes == 16)
2689                     Записывает в ec значение asio::error::invalid_argument
2690                     Возвращает -1
2693                   Записывает в back_bytes[num_back_bytes++] значение (current_word >> 8) & 0xFF
2694                   Записывает в back_bytes[num_back_bytes++] значение current_word & 0xFF
2695                   Записывает в current_word значение 0
2697                   Если (*p == ':')
2698                     Операция — state = bword, ++p
2699                   Иначе
2699                     Если (*p == '%')
2700                       Операция — state = scope, ++p
2701                     Иначе
2701                       Если (*p == 0)
2702                         Записывает в state значение done
2703                       Иначе
2705                         Записывает в ec значение asio::error::invalid_argument
2706                         Возвращает -1
2709             Выходит из ближайшего цикла или switch — break;
2711           Ветка scope
2712             Если (*p >= '0' && *p <= '9')
2713               Записывает в current_word значение current_word * 10 + *p++ - '0'
2714             Иначе
2714               Если (*p == 0)
2715                 Операция — *scope_id = current_word, state = done
2716               Иначе
2718                 Записывает в ec значение asio::error::invalid_argument
2719                 Возвращает -1
2721             Выходит из ближайшего цикла или switch — break;
2723           Ветка default
2724             Выходит из ближайшего цикла или switch — break;
2728       Цикл — for (int i = 0; i < num_back_bytes; ++i)
2729         Записывает в bytes[16 - num_back_bytes + i] значение back_bytes[i]
2731       Вызывает asio::error::clear(ec)
2732       Возвращает 1
2734     Иначе
2736       Записывает в ec значение asio::error::address_family_not_supported
2737       Возвращает -1
2739   Ветка препроцессора — #elif defined(ASIO_WINDOWS) || defined(__CYGWIN__)
2740     Объявляет — using namespace std;
2742     Если (af != ASIO_OS_DEF(AF_INET) && af != ASIO_OS_DEF(AF_INET6))
2744       Записывает в ec значение asio::error::address_family_not_supported
2745       Возвращает -1
2748     Объявляет — union { socket_addr_type base; sockaddr_storage_type storage; sockaddr_in4_type v4; sockaddr_in6_type v6; } address;
2755     Объявляет — int address_length = sizeof(sockaddr_storage_type);
2756     Ветка препроцессора — #if defined(BOOST_NO_ANSI_APIS) || (defined(_MSC_VER) && (_MSC_VER >= 1800))
2757       Объявляет — int num_wide_chars = static_cast<int>(strlen(src)) + 1;
2758       Объявляет — LPWSTR wide_buffer = (LPWSTR)_alloca(num_wide_chars * sizeof(WCHAR));
2759       Вызывает ::MultiByteToWideChar(CP_ACP, 0, src, -1, wide_buffer, num_wide_chars)
2760       Объявляет — int result = ::WSAStringToAddressW(wide_buffer, af, 0, &address.base, &address_length);
2762       Вызывает get_last_error(ec, true)
2763       Ветка препроцессора — #else
2764         Объявляет — int result = ::WSAStringToAddressA(const_cast<char*>(src), af, 0, &address.base, &address_length);
2766         Вызывает get_last_error(ec, true)
2769     Если (af == ASIO_OS_DEF(AF_INET))
2771       Если (result != socket_error_retval)
2773         Вызывает memcpy(dest, &address.v4.sin_addr, sizeof(in4_addr_type))
2774         Вызывает asio::error::clear(ec)
2776       Иначе
2776         Если (strcmp(src, "255.255.255.255") == 0)
2778           Записывает в static_cast<in4_addr_type*>(dest)->s_addr значение INADDR_NONE
2779           Вызывает asio::error::clear(ec)
2782     Иначе
2784       Если (result != socket_error_retval)
2786         Вызывает memcpy(dest, &address.v6.sin6_addr, sizeof(in6_addr_type))
2787         Если (scope_id)
2788           Записывает в *scope_id значение address.v6.sin6_scope_id
2789         Вызывает asio::error::clear(ec)
2794     Если (result == socket_error_retval && !ec)
2795       Записывает в ec значение asio::error::invalid_argument
2797     Если (result != socket_error_retval)
2798       Вызывает asio::error::clear(ec)
2800     Возвращает result == socket_error_retval ? -1 : 1
2801     Ветка препроцессора — #else // defined(ASIO_WINDOWS) || defined(__CYGWIN__)
2802       Объявляет — using namespace std;
2806       Объявляет — const bool is_v6 = (af == ASIO_OS_DEF(AF_INET6));
2807       Объявляет — const char* if_name = is_v6 ? strchr(src, '%') : 0;
2808       Объявляет — char src_buf[max_addr_v6_str_len + 1];
2809       Объявляет — const char* src_ptr = src;
2810       Если (if_name != 0)
2812         Если (if_name - src > max_addr_v6_str_len)
2814           Записывает в ec значение asio::error::invalid_argument
2815           Возвращает 0
2817         Вызывает memcpy(src_buf, src, if_name - src)
2818         Записывает в src_buf[if_name - src] значение 0
2819         Записывает в src_ptr значение src_buf
2822       Объявляет — int result = ::inet_pton(af, src_ptr, dest);
2823       Вызывает get_last_error(ec, true)
2824       Если (result <= 0 && !ec)
2825         Записывает в ec значение asio::error::invalid_argument
2826       Если (result > 0 && is_v6 && scope_id)
2828         Объявляет — using namespace std;
2829         Записывает в *scope_id значение 0
2830         Если (if_name != 0)
2832           Объявляет — in6_addr_type* ipv6_address = static_cast<in6_addr_type*>(dest);
2833           Объявляет — bool is_link_local = ((ipv6_address->s6_addr[0] == 0xfe) && ((ipv6_address->s6_addr[1] & 0xc0) == 0x80));
2835           Объявляет — bool is_multicast_link_local = ((ipv6_address->s6_addr[0] == 0xff) && ((ipv6_address->s6_addr[1] & 0x0f) == 0x02));
2837           Если (is_link_local || is_multicast_link_local)
2838             Записывает в *scope_id значение if_nametoindex(if_name + 1)
2839           Если (*scope_id == 0)
2840             Записывает в *scope_id значение atoi(if_name + 1)
2843       Возвращает result
```

<a id="sym-2074326"></a>

## asio::detail::socket_ops::gethostname

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2847 · function

```
int asio::detail::socket_ops::gethostname(char * name,int namelen,asio::error_code & ec)
```

AST с фрагментами · строки 2847–2883

```
2849 Ветка препроцессора — #if defined(ASIO_WINDOWS_RUNTIME)
2850   Защищённый блок — try
2852     Объявляет — using namespace Windows::Foundation::Collections;
2853     Объявляет — using namespace Windows::Networking;
2854     Объявляет — using namespace Windows::Networking::Connectivity;
2855     Операция — IVectorView<HostName^>^ hostnames = NetworkInformation::GetHostNames()
2856     Цикл — for (unsigned i = 0; i < hostnames->Size; ++i)
2858       Операция — HostName^ hostname = hostnames->GetAt(i)
2859       Если (hostname->Type == HostNameType::DomainName)
2861         Объявляет — std::wstring_convert<std::codecvt_utf8<wchar_t>> converter;
2862         Объявляет — std::string raw_name = converter.to_bytes(hostname->RawName->Data());
2863         Если (namelen > 0 && raw_name.size() < static_cast<std::size_t>(namelen))
2865           Вызывает strcpy_s(name, namelen, raw_name.c_str())
2866           Возвращает 0
2870     Возвращает -1
2872     Обработчик исключения — catch (Platform::Exception^ e)
2874       Записывает в ec значение asio::error_code(e->HResult, asio::system_category())
2876       Возвращает -1
2878   Ветка препроцессора — #else // defined(ASIO_WINDOWS_RUNTIME)
2879     Объявляет — int result = ::gethostname(name, namelen);
2880     Вызывает get_last_error(ec, result != 0)
2881     Возвращает result
```

<a id="sym-2074327"></a>

## asio::detail::socket_ops::translate_netdb_error

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2892 · function

```
asio::error_code asio::detail::socket_ops::translate_netdb_error(int error)
```

AST · строки 2892–2910

```
2894 Выбор ветви — switch (error)
2896   Ветка 0
2897     Возвращает asio::error_code()
2898   Ветка HOST_NOT_FOUND
2899     Возвращает asio::error::host_not_found
2900   Ветка TRY_AGAIN
2901     Возвращает asio::error::host_not_found_try_again
2902   Ветка NO_RECOVERY
2903     Возвращает asio::error::no_recovery
2904   Ветка NO_DATA
2905     Возвращает asio::error::no_data
2906   Ветка default
2907     Вызывает ASIO_ASSERT(false)
2908     Возвращает asio::error::invalid_argument
```

<a id="sym-2074328"></a>

## asio::detail::socket_ops::gethostbyaddr

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2912 · function

```
hostent * asio::detail::socket_ops::gethostbyaddr(const char * addr,int length,int af,hostent * result,char * buffer,int buflength,asio::error_code & ec)
```

AST · строки 2912–2955

```
2915 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
2916   Операция — (void)(buffer)
2917   Операция — (void)(buflength)
2918   Объявляет — hostent* retval = ::gethostbyaddr(addr, length, af);
2919   Вызывает get_last_error(ec, !retval)
2920   Если (!retval)
2921     Возвращает 0
2922   Записывает в *result значение *retval
2923   Возвращает retval
2924   Ветка препроцессора — #elif defined(__sun) || defined(__QNX__)
2925     Объявляет — int error = 0;
2926     Объявляет — hostent* retval = ::gethostbyaddr_r(addr, length, af, result, buffer, buflength, &error);
2928     Вызывает get_last_error(ec, !retval)
2929     Если (error)
2930       Записывает в ec значение translate_netdb_error(error)
2931     Возвращает retval
2932     Ветка препроцессора — #elif defined(__MACH__) && defined(__APPLE__)
2933       Операция — (void)(buffer)
2934       Операция — (void)(buflength)
2935       Объявляет — int error = 0;
2936       Объявляет — hostent* retval = ::getipnodebyaddr(addr, length, af, &error);
2937       Вызывает get_last_error(ec, !retval)
2938       Если (error)
2939         Записывает в ec значение translate_netdb_error(error)
2940       Если (!retval)
2941         Возвращает 0
2942       Записывает в *result значение *retval
2943       Возвращает retval
2944       Ветка препроцессора — #else
2945         Объявляет — hostent* retval = 0;
2946         Объявляет — int error = 0;
2947         Вызывает clear_last_error()
2948         Вызывает ::gethostbyaddr_r(addr, length, af, result, buffer, buflength, &retval, &error)
2950         Вызывает get_last_error(ec, true)
2951         Если (error)
2952           Записывает в ec значение translate_netdb_error(error)
2953         Возвращает retval
```

<a id="sym-2074329"></a>

## asio::detail::socket_ops::gethostbyname

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 2957 · function

```
hostent * asio::detail::socket_ops::gethostbyname(const char * name,int af,struct hostent * result,char * buffer,int buflength,int ai_flags,asio::error_code & ec)
```

AST · строки 2957–3016

```
2960 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
2961   Операция — (void)(buffer)
2962   Операция — (void)(buflength)
2963   Операция — (void)(ai_flags)
2964   Если (af != ASIO_OS_DEF(AF_INET))
2966     Записывает в ec значение asio::error::address_family_not_supported
2967     Возвращает 0
2969   Объявляет — hostent* retval = ::gethostbyname(name);
2970   Вызывает get_last_error(ec, !retval)
2971   Если (!retval)
2972     Возвращает 0
2973   Записывает в *result значение *retval
2974   Возвращает result
2975   Ветка препроцессора — #elif defined(__sun) || defined(__QNX__)
2976     Операция — (void)(ai_flags)
2977     Если (af != ASIO_OS_DEF(AF_INET))
2979       Записывает в ec значение asio::error::address_family_not_supported
2980       Возвращает 0
2982     Объявляет — int error = 0;
2983     Объявляет — hostent* retval = ::gethostbyname_r(name, result, buffer, buflength, &error);
2984     Вызывает get_last_error(ec, !retval)
2985     Если (error)
2986       Записывает в ec значение translate_netdb_error(error)
2987     Возвращает retval
2988     Ветка препроцессора — #elif defined(__MACH__) && defined(__APPLE__)
2989       Операция — (void)(buffer)
2990       Операция — (void)(buflength)
2991       Объявляет — int error = 0;
2992       Объявляет — hostent* retval = ::getipnodebyname(name, af, ai_flags, &error);
2993       Вызывает get_last_error(ec, !retval)
2994       Если (error)
2995         Записывает в ec значение translate_netdb_error(error)
2996       Если (!retval)
2997         Возвращает 0
2998       Записывает в *result значение *retval
2999       Возвращает retval
3000       Ветка препроцессора — #else
3001         Операция — (void)(ai_flags)
3002         Если (af != ASIO_OS_DEF(AF_INET))
3004           Записывает в ec значение asio::error::address_family_not_supported
3005           Возвращает 0
3007         Объявляет — hostent* retval = 0;
3008         Объявляет — int error = 0;
3009         Вызывает clear_last_error()
3010         Вызывает ::gethostbyname_r(name, result, buffer, buflength, &retval, &error)
3011         Вызывает get_last_error(ec, true)
3012         Если (error)
3013           Записывает в ec значение translate_netdb_error(error)
3014         Возвращает retval
```

<a id="sym-2074330"></a>

## asio::detail::socket_ops::freehostent

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3018 · function

```
void asio::detail::socket_ops::freehostent(hostent * h)
```

AST · строки 3018–3026

```
3020 Ветка препроцессора — #if defined(__MACH__) && defined(__APPLE__)
3021   Если (h)
3022     Вызывает ::freehostent(h)
3023   Ветка препроцессора — #else
3024     Операция — (void)(h)
```

<a id="sym-2074331"></a>

## asio::detail::socket_ops::gai_nsearch

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3037 · function

```
int asio::detail::socket_ops::gai_nsearch(const char * host,const addrinfo_type * hints,gai_search (& search)[2])
```

AST · строки 3037–3126

```
3040 Объявляет — int search_count = 0;
3041 Если (host == 0 || host[0] == '\0')
3043   Если (hints->ai_flags & AI_PASSIVE)
3046     Выбор ветви — switch (hints->ai_family)
3048       Ветка ASIO_OS_DEF(AF_INET)
3049         Записывает в search[search_count].host значение "0.0.0.0"
3050         Записывает в search[search_count].family значение ASIO_OS_DEF(AF_INET)
3051         Операция — ++search_count
3052         Выходит из ближайшего цикла или switch — break;
3053       Ветка ASIO_OS_DEF(AF_INET6)
3054         Записывает в search[search_count].host значение "0::0"
3055         Записывает в search[search_count].family значение ASIO_OS_DEF(AF_INET6)
3056         Операция — ++search_count
3057         Выходит из ближайшего цикла или switch — break;
3058       Ветка ASIO_OS_DEF(AF_UNSPEC)
3059         Записывает в search[search_count].host значение "0::0"
3060         Записывает в search[search_count].family значение ASIO_OS_DEF(AF_INET6)
3061         Операция — ++search_count
3062         Записывает в search[search_count].host значение "0.0.0.0"
3063         Записывает в search[search_count].family значение ASIO_OS_DEF(AF_INET)
3064         Операция — ++search_count
3065         Выходит из ближайшего цикла или switch — break;
3066       Ветка default
3067         Выходит из ближайшего цикла или switch — break;
3070   Иначе
3073     Выбор ветви — switch (hints->ai_family)
3075       Ветка ASIO_OS_DEF(AF_INET)
3076         Записывает в search[search_count].host значение "localhost"
3077         Записывает в search[search_count].family значение ASIO_OS_DEF(AF_INET)
3078         Операция — ++search_count
3079         Выходит из ближайшего цикла или switch — break;
3080       Ветка ASIO_OS_DEF(AF_INET6)
3081         Записывает в search[search_count].host значение "localhost"
3082         Записывает в search[search_count].family значение ASIO_OS_DEF(AF_INET6)
3083         Операция — ++search_count
3084         Выходит из ближайшего цикла или switch — break;
3085       Ветка ASIO_OS_DEF(AF_UNSPEC)
3086         Записывает в search[search_count].host значение "localhost"
3087         Записывает в search[search_count].family значение ASIO_OS_DEF(AF_INET6)
3088         Операция — ++search_count
3089         Записывает в search[search_count].host значение "localhost"
3090         Записывает в search[search_count].family значение ASIO_OS_DEF(AF_INET)
3091         Операция — ++search_count
3092         Выходит из ближайшего цикла или switch — break;
3093       Ветка default
3094         Выходит из ближайшего цикла или switch — break;
3098 Иначе
3101   Выбор ветви — switch (hints->ai_family)
3103     Ветка ASIO_OS_DEF(AF_INET)
3104       Записывает в search[search_count].host значение host
3105       Записывает в search[search_count].family значение ASIO_OS_DEF(AF_INET)
3106       Операция — ++search_count
3107       Выходит из ближайшего цикла или switch — break;
3108     Ветка ASIO_OS_DEF(AF_INET6)
3109       Записывает в search[search_count].host значение host
3110       Записывает в search[search_count].family значение ASIO_OS_DEF(AF_INET6)
3111       Операция — ++search_count
3112       Выходит из ближайшего цикла или switch — break;
3113     Ветка ASIO_OS_DEF(AF_UNSPEC)
3114       Записывает в search[search_count].host значение host
3115       Записывает в search[search_count].family значение ASIO_OS_DEF(AF_INET6)
3116       Операция — ++search_count
3117       Записывает в search[search_count].host значение host
3118       Записывает в search[search_count].family значение ASIO_OS_DEF(AF_INET)
3119       Операция — ++search_count
3120       Выходит из ближайшего цикла или switch — break;
3121     Ветка default
3122       Выходит из ближайшего цикла или switch — break;
3125 Возвращает search_count
```

<a id="sym-2074332"></a>

## asio::detail::socket_ops::gai_alloc

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3129 · function

```
T * asio::detail::socket_ops::gai_alloc(std::size_t size=sizeof (T))
```

AST · строки 3129–3136

```
3131 Объявляет — using namespace std;
3132 Объявляет — T* p = static_cast<T*>(::operator new(size, std::nothrow));
3133 Если (p)
3134   Вызывает memset(p, 0, size)
3135 Возвращает p
```

<a id="sym-2074333"></a>

## asio::detail::socket_ops::gai_free

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3138 · function

```
void asio::detail::socket_ops::gai_free(void * p)
```

AST · строки 3138–3141

```
3140 Вызывает ::operator delete(p)
```

<a id="sym-2074334"></a>

## asio::detail::socket_ops::gai_strcpy

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3143 · function

```
void asio::detail::socket_ops::gai_strcpy(char * target,const char * source,std::size_t max_size)
```

AST · строки 3143–3153

```
3145 Объявляет — using namespace std;
3146 Ветка препроцессора — #if defined(ASIO_HAS_SECURE_RTL)
3147   Вызывает strcpy_s(target, max_size, source)
3148   Ветка препроцессора — #else // defined(ASIO_HAS_SECURE_RTL)
3149     Записывает в *target значение 0
3150     Если (max_size > 0)
3151       Вызывает strncat(target, source, max_size - 1)
```

<a id="sym-2074335"></a>

## asio::detail::socket_ops::gai_aistruct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3157 · function

```
int asio::detail::socket_ops::gai_aistruct(addrinfo_type *** next,const addrinfo_type * hints,const void * addr,int family)
```

AST · строки 3157–3206

```
3160 Объявляет — using namespace std;
3162 Объявляет — addrinfo_type* ai = gai_alloc<addrinfo_type>();
3163 Если (ai == 0)
3164   Возвращает EAI_MEMORY
3166 Записывает в ai->ai_next значение 0
3167 Записывает в **next значение ai
3168 Записывает в *next значение &ai->ai_next
3170 Записывает в ai->ai_canonname значение 0
3171 Записывает в ai->ai_socktype значение hints->ai_socktype
3172 Если (ai->ai_socktype == 0)
3173   Обновляет ai->ai_flags операцией |= с gai_clone_flag
3174 Записывает в ai->ai_protocol значение hints->ai_protocol
3175 Записывает в ai->ai_family значение family
3177 Выбор ветви — switch (ai->ai_family)
3179   Ветка ASIO_OS_DEF(AF_INET)
3181     Объявляет — sockaddr_in4_type* sinptr = gai_alloc<sockaddr_in4_type>();
3182     Если (sinptr == 0)
3183       Возвращает EAI_MEMORY
3184     Записывает в sinptr->sin_family значение ASIO_OS_DEF(AF_INET)
3185     Вызывает memcpy(&sinptr->sin_addr, addr, sizeof(in4_addr_type))
3186     Записывает в ai->ai_addr значение reinterpret_cast<sockaddr*>(sinptr)
3187     Записывает в ai->ai_addrlen значение sizeof(sockaddr_in4_type)
3188     Выходит из ближайшего цикла или switch — break;
3190   Ветка ASIO_OS_DEF(AF_INET6)
3192     Объявляет — sockaddr_in6_type* sin6ptr = gai_alloc<sockaddr_in6_type>();
3193     Если (sin6ptr == 0)
3194       Возвращает EAI_MEMORY
3195     Записывает в sin6ptr->sin6_family значение ASIO_OS_DEF(AF_INET6)
3196     Вызывает memcpy(&sin6ptr->sin6_addr, addr, sizeof(in6_addr_type))
3197     Записывает в ai->ai_addr значение reinterpret_cast<sockaddr*>(sin6ptr)
3198     Записывает в ai->ai_addrlen значение sizeof(sockaddr_in6_type)
3199     Выходит из ближайшего цикла или switch — break;
3201   Ветка default
3202     Выходит из ближайшего цикла или switch — break;
3205 Возвращает 0
```

<a id="sym-2074336"></a>

## asio::detail::socket_ops::gai_clone

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3208 · function

```
addrinfo_type * asio::detail::socket_ops::gai_clone(addrinfo_type * ai)
```

AST · строки 3208–3229

```
3210 Объявляет — using namespace std;
3212 Объявляет — addrinfo_type* new_ai = gai_alloc<addrinfo_type>();
3213 Если (new_ai == 0)
3214   Возвращает new_ai
3216 Записывает в new_ai->ai_next значение ai->ai_next
3217 Записывает в ai->ai_next значение new_ai
3219 Записывает в new_ai->ai_flags значение 0
3220 Записывает в new_ai->ai_family значение ai->ai_family
3221 Записывает в new_ai->ai_socktype значение ai->ai_socktype
3222 Записывает в new_ai->ai_protocol значение ai->ai_protocol
3223 Записывает в new_ai->ai_canonname значение 0
3224 Записывает в new_ai->ai_addrlen значение ai->ai_addrlen
3225 Записывает в new_ai->ai_addr значение gai_alloc<sockaddr>(ai->ai_addrlen)
3226 Вызывает memcpy(new_ai->ai_addr, ai->ai_addr, ai->ai_addrlen)
3228 Возвращает new_ai
```

<a id="sym-2074337"></a>

## asio::detail::socket_ops::gai_port

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3231 · function

```
int asio::detail::socket_ops::gai_port(addrinfo_type * aihead,int port,int socktype)
```

AST · строки 3231–3279

```
3233 Объявляет — int num_found = 0;
3235 Цикл — for (addrinfo_type* ai = aihead; ai; ai = ai->ai_next)
3237   Если (ai->ai_flags & gai_clone_flag)
3239     Если (ai->ai_socktype != 0)
3241       Записывает в ai значение gai_clone(ai)
3242       Если (ai == 0)
3243         Возвращает -1
3247   Иначе
3247     Если (ai->ai_socktype != socktype)
3250       Переходит к следующей итерации — continue;
3253   Записывает в ai->ai_socktype значение socktype
3255   Выбор ветви — switch (ai->ai_family)
3257     Ветка ASIO_OS_DEF(AF_INET)
3259       Объявляет — sockaddr_in4_type* sinptr = reinterpret_cast<sockaddr_in4_type*>(ai->ai_addr);
3261       Записывает в sinptr->sin_port значение port
3262       Операция — ++num_found
3263       Выходит из ближайшего цикла или switch — break;
3265     Ветка ASIO_OS_DEF(AF_INET6)
3267       Объявляет — sockaddr_in6_type* sin6ptr = reinterpret_cast<sockaddr_in6_type*>(ai->ai_addr);
3269       Записывает в sin6ptr->sin6_port значение port
3270       Операция — ++num_found
3271       Выходит из ближайшего цикла или switch — break;
3273     Ветка default
3274       Выходит из ближайшего цикла или switch — break;
3278 Возвращает num_found
```

<a id="sym-2074338"></a>

## asio::detail::socket_ops::gai_serv

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3281 · function

```
int asio::detail::socket_ops::gai_serv(addrinfo_type * aihead,const addrinfo_type * hints,const char * serv)
```

AST с фрагментами · строки 3281–3358

```
3284 Объявляет — using namespace std;
3286 Объявляет — int num_found = 0;
3288 Фрагмент с неоднозначным синтаксисом — if (
3289 Ветка препроцессора — #if defined(AI_NUMERICSERV)
3290   Фрагмент с неоднозначным синтаксисом — (hints->ai_flags & AI_NUMERICSERV) || #endif isdigit(static_cast<unsigned char>(serv[0])))
3294   Объявляет — int port = htons(atoi(serv));
3295   Если (hints->ai_socktype)
3298     Объявляет — int rc = gai_port(aihead, port, hints->ai_socktype);
3299     Если (rc < 0)
3300       Возвращает EAI_MEMORY
3301     Обновляет num_found операцией += с rc
3303   Иначе
3306     Объявляет — int rc = gai_port(aihead, port, SOCK_STREAM);
3307     Если (rc < 0)
3308       Возвращает EAI_MEMORY
3309     Обновляет num_found операцией += с rc
3310     Записывает в rc значение gai_port(aihead, port, SOCK_DGRAM)
3311     Если (rc < 0)
3312       Возвращает EAI_MEMORY
3313     Обновляет num_found операцией += с rc
3316   Операция — else { // Try service name with TCP first, then UDP. if (hints->ai_socktype == 0 || hints->ai_socktype == SOCK_STREAM) { servent* sptr = getservbyname(serv, "tcp"); if (sptr != 0) { int rc = gai_port(aihead, sptr->s_port, SOCK_STREAM); if (rc < 0) return EAI_MEMORY; num_found += rc; } } if (hints->ai_socktype == 0 || hints->ai_socktype == SOCK_DGRAM) { servent* sptr = getservbyname(serv, "udp"); if (sptr != 0) { int rc = gai_port(aihead, sptr->s_port, SOCK_DGRAM); if (rc < 0) return EAI_MEMORY; num_found += rc; } } }
3343   Если (num_found == 0)
3345     Если (hints->ai_socktype == 0)
3348       Возвращает EAI_NONAME
3350     Иначе
3353       Возвращает EAI_SERVICE
3357   Возвращает 0
```

<a id="sym-2074339"></a>

## asio::detail::socket_ops::gai_echeck

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3360 · function

```
int asio::detail::socket_ops::gai_echeck(const char * host,const char * service,int flags,int family,int socktype,int protocol)
```

AST · строки 3360–3387

```
3363 Операция — (void)(flags)
3364 Операция — (void)(protocol)
3367 Если (host == 0 || host[0] == '\0')
3368   Если (service == 0 || service[0] == '\0')
3369     Возвращает EAI_NONAME
3372 Выбор ветви — switch (family)
3374   Ветка ASIO_OS_DEF(AF_UNSPEC)
3375     Выходит из ближайшего цикла или switch — break;
3376   Ветка ASIO_OS_DEF(AF_INET)
3377   Ветка ASIO_OS_DEF(AF_INET6)
3378     Если (service != 0 && service[0] != '\0')
3379       Если (socktype != 0 && socktype != SOCK_STREAM && socktype != SOCK_DGRAM)
3380         Возвращает EAI_SOCKTYPE
3381     Выходит из ближайшего цикла или switch — break;
3382   Ветка default
3383     Возвращает EAI_FAMILY
3386 Возвращает 0
```

<a id="sym-2074340"></a>

## asio::detail::socket_ops::freeaddrinfo_emulation

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3389 · function

```
void asio::detail::socket_ops::freeaddrinfo_emulation(addrinfo_type * aihead)
```

AST · строки 3389–3400

```
3391 Объявляет — addrinfo_type* ai = aihead;
3392 Цикл с условием — while (ai)
3394   Вызывает gai_free(ai->ai_addr)
3395   Вызывает gai_free(ai->ai_canonname)
3396   Объявляет — addrinfo_type* ainext = ai->ai_next;
3397   Вызывает gai_free(ai)
3398   Записывает в ai значение ainext
```

<a id="sym-2074341"></a>

## asio::detail::socket_ops::getaddrinfo_emulation

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3402 · function

```
int asio::detail::socket_ops::getaddrinfo_emulation(const char * host,const char * service,const addrinfo_type * hintsp,addrinfo_type ** result)
```

AST · строки 3402–3601

```
3406 Объявляет — addrinfo_type* aihead = 0;
3407 Объявляет — addrinfo_type** ainext = &aihead;
3408 Объявляет — char* canon = 0;
3411 Объявляет — addrinfo_type hints = addrinfo_type();
3412 Записывает в hints.ai_family значение ASIO_OS_DEF(AF_UNSPEC)
3413 Если (hintsp)
3414   Записывает в hints значение *hintsp
3418 Ветка препроцессора — #if defined(AI_V4MAPPED)
3419   Если (hints.ai_family != ASIO_OS_DEF(AF_INET6))
3420     Обновляет hints.ai_flags операцией &= с ~AI_V4MAPPED
3422 Ветка препроцессора — #if defined(AI_ALL)
3423   Если (hints.ai_family != ASIO_OS_DEF(AF_INET6))
3424     Обновляет hints.ai_flags операцией &= с ~AI_ALL
3428 Объявляет — int rc = gai_echeck(host, service, hints.ai_flags, hints.ai_family, hints.ai_socktype, hints.ai_protocol);
3430 Если (rc != 0)
3432   Вызывает freeaddrinfo_emulation(aihead)
3433   Возвращает rc
3436 Объявляет — gai_search search[2];
3437 Объявляет — int search_count = gai_nsearch(host, &hints, search);
3438 Цикл — for (gai_search* sptr = search; sptr < search + search_count; ++sptr)
3441   Объявляет — in4_addr_type inaddr;
3442   Объявляет — asio::error_code ec;
3443   Если (socket_ops::inet_pton(ASIO_OS_DEF(AF_INET), sptr->host, &inaddr, 0, ec) == 1)
3446     Если (hints.ai_family != ASIO_OS_DEF(AF_UNSPEC) && hints.ai_family != ASIO_OS_DEF(AF_INET))
3449       Вызывает freeaddrinfo_emulation(aihead)
3450       Вызывает gai_free(canon)
3451       Возвращает EAI_FAMILY
3453     Если (sptr->family == ASIO_OS_DEF(AF_INET))
3455       Записывает в rc значение gai_aistruct(&ainext, &hints, &inaddr, ASIO_OS_DEF(AF_INET))
3456       Если (rc != 0)
3458         Вызывает freeaddrinfo_emulation(aihead)
3459         Вызывает gai_free(canon)
3460         Возвращает rc
3463     Переходит к следующей итерации — continue;
3467   Объявляет — in6_addr_type in6addr;
3468   Если (socket_ops::inet_pton(ASIO_OS_DEF(AF_INET6), sptr->host, &in6addr, 0, ec) == 1)
3471     Если (hints.ai_family != ASIO_OS_DEF(AF_UNSPEC) && hints.ai_family != ASIO_OS_DEF(AF_INET6))
3474       Вызывает freeaddrinfo_emulation(aihead)
3475       Вызывает gai_free(canon)
3476       Возвращает EAI_FAMILY
3478     Если (sptr->family == ASIO_OS_DEF(AF_INET6))
3480       Записывает в rc значение gai_aistruct(&ainext, &hints, &in6addr, ASIO_OS_DEF(AF_INET6))
3482       Если (rc != 0)
3484         Вызывает freeaddrinfo_emulation(aihead)
3485         Вызывает gai_free(canon)
3486         Возвращает rc
3489     Переходит к следующей итерации — continue;
3493   Объявляет — hostent hent;
3494   Объявляет — char hbuf[8192] = "";
3495   Объявляет — hostent* hptr = socket_ops::gethostbyname(sptr->host, sptr->family, &hent, hbuf, sizeof(hbuf), hints.ai_flags, ec);
3497   Если (hptr == 0)
3499     Если (search_count == 2)
3502       Переходит к следующей итерации — continue;
3504     Вызывает freeaddrinfo_emulation(aihead)
3505     Вызывает gai_free(canon)
3506     Если (ec == asio::error::host_not_found)
3507       Возвращает EAI_NONAME
3508     Если (ec == asio::error::host_not_found_try_again)
3509       Возвращает EAI_AGAIN
3510     Если (ec == asio::error::no_recovery)
3511       Возвращает EAI_FAIL
3512     Если (ec == asio::error::no_data)
3513       Возвращает EAI_NONAME
3514     Возвращает EAI_NONAME
3518   Если (hints.ai_family != ASIO_OS_DEF(AF_UNSPEC) && hints.ai_family != hptr->h_addrtype)
3521     Вызывает freeaddrinfo_emulation(aihead)
3522     Вызывает gai_free(canon)
3523     Вызывает socket_ops::freehostent(hptr)
3524     Возвращает EAI_FAMILY
3528   Если (host != 0 && host[0] != '\0' && hptr->h_name && hptr->h_name[0] && (hints.ai_flags & AI_CANONNAME) && canon == 0)
3531     Объявляет — std::size_t canon_len = strlen(hptr->h_name) + 1;
3532     Записывает в canon значение gai_alloc<char>(canon_len)
3533     Если (canon == 0)
3535       Вызывает freeaddrinfo_emulation(aihead)
3536       Вызывает socket_ops::freehostent(hptr)
3537       Возвращает EAI_MEMORY
3539     Вызывает gai_strcpy(canon, hptr->h_name, canon_len)
3543   Цикл — for (char** ap = hptr->h_addr_list; *ap; ++ap)
3545     Записывает в rc значение gai_aistruct(&ainext, &hints, *ap, hptr->h_addrtype)
3546     Если (rc != 0)
3548       Вызывает freeaddrinfo_emulation(aihead)
3549       Вызывает gai_free(canon)
3550       Вызывает socket_ops::freehostent(hptr)
3551       Возвращает EAI_FAMILY
3555   Вызывает socket_ops::freehostent(hptr)
3559 Если (aihead == 0)
3561   Вызывает gai_free(canon)
3562   Возвращает EAI_NONAME
3566 Если (host != 0 && host[0] != '\0' && (hints.ai_flags & AI_CANONNAME))
3568   Если (canon)
3570     Записывает в aihead->ai_canonname значение canon
3571     Записывает в canon значение 0
3573   Иначе
3575     Объявляет — std::size_t canonname_len = strlen(search[0].host) + 1;
3576     Записывает в aihead->ai_canonname значение gai_alloc<char>(canonname_len)
3577     Если (aihead->ai_canonname == 0)
3579       Вызывает freeaddrinfo_emulation(aihead)
3580       Возвращает EAI_MEMORY
3582     Вызывает gai_strcpy(aihead->ai_canonname, search[0].host, canonname_len)
3585 Вызывает gai_free(canon)
3588 Если (service != 0 && service[0] != '\0')
3590   Записывает в rc значение gai_serv(aihead, &hints, service)
3591   Если (rc != 0)
3593     Вызывает freeaddrinfo_emulation(aihead)
3594     Возвращает rc
3599 Записывает в *result значение aihead
3600 Возвращает 0
```

<a id="sym-2074342"></a>

## asio::detail::socket_ops::getnameinfo_emulation

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3603 · function

```
asio::error_code asio::detail::socket_ops::getnameinfo_emulation(const socket_addr_type * sa,std::size_t salen,char * host,std::size_t hostlen,char * serv,std::size_t servlen,int flags,asio::error_code & ec)
```

AST · строки 3603–3733

```
3608 Объявляет — using namespace std;
3610 Объявляет — const char* addr;
3611 Объявляет — size_t addr_len;
3612 Объявляет — unsigned short port;
3613 Выбор ветви — switch (sa->sa_family)
3615   Ветка ASIO_OS_DEF(AF_INET)
3616     Если (salen != sizeof(sockaddr_in4_type))
3618       Возвращает ec = asio::error::invalid_argument
3620     Записывает в addr значение reinterpret_cast<const char*>( &reinterpret_cast<const sockaddr_in4_type*>(sa)->sin_addr)
3622     Записывает в addr_len значение sizeof(in4_addr_type)
3623     Записывает в port значение reinterpret_cast<const sockaddr_in4_type*>(sa)->sin_port
3624     Выходит из ближайшего цикла или switch — break;
3625   Ветка ASIO_OS_DEF(AF_INET6)
3626     Если (salen != sizeof(sockaddr_in6_type))
3628       Возвращает ec = asio::error::invalid_argument
3630     Записывает в addr значение reinterpret_cast<const char*>( &reinterpret_cast<const sockaddr_in6_type*>(sa)->sin6_addr)
3632     Записывает в addr_len значение sizeof(in6_addr_type)
3633     Записывает в port значение reinterpret_cast<const sockaddr_in6_type*>(sa)->sin6_port
3634     Выходит из ближайшего цикла или switch — break;
3635   Ветка default
3636     Возвращает ec = asio::error::address_family_not_supported
3639 Если (host && hostlen > 0)
3641   Если (flags & NI_NUMERICHOST)
3643     Если (socket_ops::inet_ntop(sa->sa_family, addr, host, hostlen, 0, ec) == 0)
3645       Возвращает ec
3648   Иначе
3650     Объявляет — hostent hent;
3651     Объявляет — char hbuf[8192] = "";
3652     Объявляет — hostent* hptr = socket_ops::gethostbyaddr(addr, static_cast<int>(addr_len), sa->sa_family, &hent, hbuf, sizeof(hbuf), ec);
3655     Если (hptr && hptr->h_name && hptr->h_name[0] != '\0')
3657       Если (flags & NI_NOFQDN)
3659         Объявляет — char* dot = strchr(hptr->h_name, '.');
3660         Если (dot)
3662           Записывает в *dot значение 0
3665       Вызывает gai_strcpy(host, hptr->h_name, hostlen)
3666       Вызывает socket_ops::freehostent(hptr)
3668     Иначе
3670       Вызывает socket_ops::freehostent(hptr)
3671       Если (flags & NI_NAMEREQD)
3673         Возвращает ec = asio::error::host_not_found
3675       Если (socket_ops::inet_ntop(sa->sa_family, addr, host, hostlen, 0, ec) == 0)
3678         Возвращает ec
3684 Если (serv && servlen > 0)
3686   Если (flags & NI_NUMERICSERV)
3688     Если (servlen < 6)
3690       Возвращает ec = asio::error::no_buffer_space
3692     Ветка препроцессора — #if defined(ASIO_HAS_SNPRINTF)
3693       Вызывает snprintf(serv, servlen, "%u", ntohs(port))
3694       Ветка препроцессора — #elif defined(ASIO_HAS_SECURE_RTL)
3695         Вызывает sprintf_s(serv, servlen, "%u", ntohs(port))
3696         Ветка препроцессора — #else // defined(ASIO_HAS_SECURE_RTL)
3697           Вызывает sprintf(serv, "%u", ntohs(port))
3700   Иначе
3702     Ветка препроцессора — #if defined(ASIO_HAS_PTHREADS)
3703       Объявляет — static ::pthread_mutex_t mutex = PTHREAD_MUTEX_INITIALIZER;
3704       Вызывает ::pthread_mutex_lock(&mutex)
3706     Объявляет — servent* sptr = ::getservbyport(port, (flags & NI_DGRAM) ? "udp" : 0);
3707     Если (sptr && sptr->s_name && sptr->s_name[0] != '\0')
3709       Вызывает gai_strcpy(serv, sptr->s_name, servlen)
3711     Иначе
3713       Если (servlen < 6)
3715         Возвращает ec = asio::error::no_buffer_space
3717       Ветка препроцессора — #if defined(ASIO_HAS_SNPRINTF)
3718         Вызывает snprintf(serv, servlen, "%u", ntohs(port))
3719         Ветка препроцессора — #elif defined(ASIO_HAS_SECURE_RTL)
3720           Вызывает sprintf_s(serv, servlen, "%u", ntohs(port))
3721           Ветка препроцессора — #else // defined(ASIO_HAS_SECURE_RTL)
3722             Вызывает sprintf(serv, "%u", ntohs(port))
3725     Ветка препроцессора — #if defined(ASIO_HAS_PTHREADS)
3726       Вызывает ::pthread_mutex_unlock(&mutex)
3731 Вызывает asio::error::clear(ec)
3732 Возвращает ec
```

<a id="sym-2074343"></a>

## asio::detail::socket_ops::translate_addrinfo_error

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3737 · function

```
asio::error_code asio::detail::socket_ops::translate_addrinfo_error(int error)
```

AST · строки 3737–3774

```
3739 Выбор ветви — switch (error)
3741   Ветка 0
3742     Возвращает asio::error_code()
3743   Ветка EAI_AGAIN
3744     Возвращает asio::error::host_not_found_try_again
3745   Ветка EAI_BADFLAGS
3746     Возвращает asio::error::invalid_argument
3747   Ветка EAI_FAIL
3748     Возвращает asio::error::no_recovery
3749   Ветка EAI_FAMILY
3750     Возвращает asio::error::address_family_not_supported
3751   Ветка EAI_MEMORY
3752     Возвращает asio::error::no_memory
3753   Ветка EAI_NONAME
3754   Ветка препроцессора — #if defined(EAI_ADDRFAMILY)
3755     Ветка EAI_ADDRFAMILY
3757   Ветка препроцессора — #if defined(EAI_NODATA) && (EAI_NODATA != EAI_NONAME)
3758     Ветка EAI_NODATA
3760   Возвращает asio::error::host_not_found
3761   Ветка EAI_SERVICE
3762     Возвращает asio::error::service_not_found
3763   Ветка EAI_SOCKTYPE
3764     Возвращает asio::error::socket_type_not_supported
3765   Ветка default
3766   Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
3767     Возвращает asio::error_code( WSAGetLastError(), asio::error::get_system_category())
3769     Ветка препроцессора — #else
3770       Возвращает asio::error_code( errno, asio::error::get_system_category())
```

<a id="sym-2074344"></a>

## asio::detail::socket_ops::getaddrinfo

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3776 · function

```
asio::error_code asio::detail::socket_ops::getaddrinfo(const char * host,const char * service,const addrinfo_type & hints,addrinfo_type ** result,asio::error_code & ec)
```

AST с фрагментами · строки 3776–3841

```
3780 Записывает в host значение (host && *host) ? host : 0
3781 Записывает в service значение (service && *service) ? service : 0
3782 Вызывает clear_last_error()
3783 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
3784   Ветка препроцессора — # if defined(ASIO_HAS_GETADDRINFO)
3786     Объявляет — int error = ::getaddrinfo(host, service, &hints, result);
3787     Возвращает ec = translate_addrinfo_error(error)
3788     Ветка препроцессора — # else
3790       Операция — typedef int (WSAAPI *gai_t)(const char*, const char*, const addrinfo_type*, addrinfo_type**);
3792       Если (HMODULE winsock_module = ::GetModuleHandleA("ws2_32"))
3794         Если (gai_t gai = (gai_t)::GetProcAddress(winsock_module, "getaddrinfo"))
3796           Объявляет — int error = gai(host, service, &hints, result);
3797           Возвращает ec = translate_addrinfo_error(error)
3800       Объявляет — int error = getaddrinfo_emulation(host, service, &hints, result);
3801       Возвращает ec = translate_addrinfo_error(error)
3803   Ветка препроцессора — #elif !defined(ASIO_HAS_GETADDRINFO)
3804     Объявляет — int error = getaddrinfo_emulation(host, service, &hints, result);
3805     Возвращает ec = translate_addrinfo_error(error)
3806     Ветка препроцессора — #else
3807       Объявляет — int error = ::getaddrinfo(host, service, &hints, result);
3808       Ветка препроцессора — #if defined(__MACH__) && defined(__APPLE__)
3809         Объявляет — using namespace std;
3810         Если (error == 0 && service && isdigit(static_cast<unsigned char>(service[0])))
3812           Объявляет — u_short_type port = host_to_network_short(atoi(service));
3813           Цикл — for (addrinfo_type* ai = *result; ai; ai = ai->ai_next)
3815             Выбор ветви — switch (ai->ai_family)
3817               Ветка ASIO_OS_DEF(AF_INET)
3819                 Объявляет — sockaddr_in4_type* sinptr = reinterpret_cast<sockaddr_in4_type*>(ai->ai_addr);
3821                 Если (sinptr->sin_port == 0)
3822                   Записывает в sinptr->sin_port значение port
3823                 Выходит из ближайшего цикла или switch — break;
3825               Ветка ASIO_OS_DEF(AF_INET6)
3827                 Объявляет — sockaddr_in6_type* sin6ptr = reinterpret_cast<sockaddr_in6_type*>(ai->ai_addr);
3829                 Если (sin6ptr->sin6_port == 0)
3830                   Записывает в sin6ptr->sin6_port значение port
3831                 Выходит из ближайшего цикла или switch — break;
3833               Ветка default
3834                 Выходит из ближайшего цикла или switch — break;
3839       Возвращает ec = translate_addrinfo_error(error)
```

<a id="sym-2074345"></a>

## asio::detail::socket_ops::background_getaddrinfo

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3843 · function

```
asio::error_code asio::detail::socket_ops::background_getaddrinfo(const weak_cancel_token_type & cancel_token,const char * host,const char * service,const addrinfo_type & hints,addrinfo_type ** result,asio::error_code & ec)
```

AST · строки 3843–3853

```
3848 Если (cancel_token.expired())
3849   Записывает в ec значение asio::error::operation_aborted
3850 Иначе
3851   Вызывает socket_ops::getaddrinfo(host, service, hints, result, ec)
3852 Возвращает ec
```

<a id="sym-2074346"></a>

## asio::detail::socket_ops::freeaddrinfo

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3855 · function

```
void asio::detail::socket_ops::freeaddrinfo(addrinfo_type * ai)
```

AST с фрагментами · строки 3855–3879

```
3857 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
3858   Ветка препроцессора — # if defined(ASIO_HAS_GETADDRINFO)
3860     Вызывает ::freeaddrinfo(ai)
3861     Ветка препроцессора — # else
3863       Операция — typedef int (WSAAPI *fai_t)(addrinfo_type*);
3864       Если (HMODULE winsock_module = ::GetModuleHandleA("ws2_32"))
3866         Если (fai_t fai = (fai_t)::GetProcAddress(winsock_module, "freeaddrinfo"))
3868           Вызывает fai(ai)
3869           Завершает вызов без значения
3872       Вызывает freeaddrinfo_emulation(ai)
3874   Ветка препроцессора — #elif !defined(ASIO_HAS_GETADDRINFO)
3875     Вызывает freeaddrinfo_emulation(ai)
3876     Ветка препроцессора — #else
3877       Вызывает ::freeaddrinfo(ai)
```

<a id="sym-2074347"></a>

## asio::detail::socket_ops::getnameinfo

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3881 · function

```
asio::error_code asio::detail::socket_ops::getnameinfo(const void * addr,std::size_t addrlen,char * host,std::size_t hostlen,char * serv,std::size_t servlen,int flags,asio::error_code & ec)
```

AST с фрагментами · строки 3881–3926

```
3885 Ветка препроцессора — #if defined(ASIO_WINDOWS) || defined(__CYGWIN__)
3886   Ветка препроцессора — # if defined(ASIO_HAS_GETADDRINFO)
3888     Вызывает clear_last_error()
3889     Объявляет — int error = ::getnameinfo(static_cast<const socket_addr_type*>(addr), static_cast<socklen_t>(addrlen), host, static_cast<DWORD>(hostlen), serv, static_cast<DWORD>(servlen), flags);
3892     Возвращает ec = translate_addrinfo_error(error)
3893     Ветка препроцессора — # else
3895       Операция — typedef int (WSAAPI *gni_t)(const socket_addr_type*, int, char*, DWORD, char*, DWORD, int);
3897       Если (HMODULE winsock_module = ::GetModuleHandleA("ws2_32"))
3899         Если (gni_t gni = (gni_t)::GetProcAddress(winsock_module, "getnameinfo"))
3901           Вызывает clear_last_error()
3902           Объявляет — int error = gni(static_cast<const socket_addr_type*>(addr), static_cast<int>(addrlen), host, static_cast<DWORD>(hostlen), serv, static_cast<DWORD>(servlen), flags);
3905           Возвращает ec = translate_addrinfo_error(error)
3908       Вызывает clear_last_error()
3909       Возвращает getnameinfo_emulation(static_cast<const socket_addr_type*>(addr), addrlen, host, hostlen, serv, servlen, flags, ec)
3912   Ветка препроцессора — #elif !defined(ASIO_HAS_GETADDRINFO)
3913     Объявляет — using namespace std;
3914     Объявляет — sockaddr_storage_type tmp_addr;
3915     Вызывает memcpy(&tmp_addr, addr, addrlen)
3916     Записывает в addr значение &tmp_addr
3917     Вызывает clear_last_error()
3918     Возвращает getnameinfo_emulation(static_cast<const socket_addr_type*>(addr), addrlen, host, hostlen, serv, servlen, flags, ec)
3920     Ветка препроцессора — #else
3921       Вызывает clear_last_error()
3922       Объявляет — int error = ::getnameinfo(static_cast<const socket_addr_type*>(addr), addrlen, host, hostlen, serv, servlen, flags);
3924       Возвращает ec = translate_addrinfo_error(error)
```

<a id="sym-2074348"></a>

## asio::detail::socket_ops::sync_getnameinfo

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3928 · function

```
asio::error_code asio::detail::socket_ops::sync_getnameinfo(const void * addr,std::size_t addrlen,char * host,std::size_t hostlen,char * serv,std::size_t servlen,int sock_type,asio::error_code & ec)
```

AST · строки 3928–3944

```
3934 Объявляет — int flags = (sock_type == SOCK_DGRAM) ? NI_DGRAM : 0;
3935 Вызывает socket_ops::getnameinfo(addr, addrlen, host, hostlen, serv, servlen, flags, ec)
3937 Если (ec)
3939   Вызывает socket_ops::getnameinfo(addr, addrlen, host, hostlen, serv, servlen, flags | NI_NUMERICSERV, ec)
3943 Возвращает ec
```

<a id="sym-2074349"></a>

## asio::detail::socket_ops::background_getnameinfo

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3946 · function

```
asio::error_code asio::detail::socket_ops::background_getnameinfo(const weak_cancel_token_type & cancel_token,const void * addr,std::size_t addrlen,char * host,std::size_t hostlen,char * serv,std::size_t servlen,int sock_type,asio::error_code & ec)
```

AST · строки 3946–3971

```
3952 Если (cancel_token.expired())
3954   Записывает в ec значение asio::error::operation_aborted
3956 Иначе
3960   Объявляет — int flags = (sock_type == SOCK_DGRAM) ? NI_DGRAM : 0;
3961   Вызывает socket_ops::getnameinfo(addr, addrlen, host, hostlen, serv, servlen, flags, ec)
3963   Если (ec)
3965     Вызывает socket_ops::getnameinfo(addr, addrlen, host, hostlen, serv, servlen, flags | NI_NUMERICSERV, ec)
3970 Возвращает ec
```

<a id="sym-2074350"></a>

## asio::detail::socket_ops::network_to_host_long

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3975 · function

```
u_long_type asio::detail::socket_ops::network_to_host_long(u_long_type value)
```

AST · строки 3975–3987

```
3977 Ветка препроцессора — #if defined(ASIO_WINDOWS_RUNTIME)
3978   Объявляет — unsigned char* value_p = reinterpret_cast<unsigned char*>(&value);
3979   Объявляет — u_long_type result = (static_cast<u_long_type>(value_p[0]) << 24) | (static_cast<u_long_type>(value_p[1]) << 16) | (static_cast<u_long_type>(value_p[2]) << 8) | static_cast<u_long_type>(value_p[3]);
3983   Возвращает result
3984   Ветка препроцессора — #else // defined(ASIO_WINDOWS_RUNTIME)
3985     Возвращает ntohl(value)
```

<a id="sym-2074351"></a>

## asio::detail::socket_ops::host_to_network_long

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 3989 · function

```
u_long_type asio::detail::socket_ops::host_to_network_long(u_long_type value)
```

AST · строки 3989–4002

```
3991 Ветка препроцессора — #if defined(ASIO_WINDOWS_RUNTIME)
3992   Объявляет — u_long_type result;
3993   Объявляет — unsigned char* result_p = reinterpret_cast<unsigned char*>(&result);
3994   Записывает в result_p[0] значение static_cast<unsigned char>((value >> 24) & 0xFF)
3995   Записывает в result_p[1] значение static_cast<unsigned char>((value >> 16) & 0xFF)
3996   Записывает в result_p[2] значение static_cast<unsigned char>((value >> 8) & 0xFF)
3997   Записывает в result_p[3] значение static_cast<unsigned char>(value & 0xFF)
3998   Возвращает result
3999   Ветка препроцессора — #else // defined(ASIO_WINDOWS_RUNTIME)
4000     Возвращает htonl(value)
```

<a id="sym-2074352"></a>

## asio::detail::socket_ops::network_to_host_short

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 4004 · function

```
u_short_type asio::detail::socket_ops::network_to_host_short(u_short_type value)
```

AST · строки 4004–4014

```
4006 Ветка препроцессора — #if defined(ASIO_WINDOWS_RUNTIME)
4007   Объявляет — unsigned char* value_p = reinterpret_cast<unsigned char*>(&value);
4008   Объявляет — u_short_type result = (static_cast<u_short_type>(value_p[0]) << 8) | static_cast<u_short_type>(value_p[1]);
4010   Возвращает result
4011   Ветка препроцессора — #else // defined(ASIO_WINDOWS_RUNTIME)
4012     Возвращает ntohs(value)
```

<a id="sym-2074353"></a>

## asio::detail::socket_ops::host_to_network_short

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_ops.ipp, строка 4016 · function

```
u_short_type asio::detail::socket_ops::host_to_network_short(u_short_type value)
```

AST · строки 4016–4027

```
4018 Ветка препроцессора — #if defined(ASIO_WINDOWS_RUNTIME)
4019   Объявляет — u_short_type result;
4020   Объявляет — unsigned char* result_p = reinterpret_cast<unsigned char*>(&result);
4021   Записывает в result_p[0] значение static_cast<unsigned char>((value >> 8) & 0xFF)
4022   Записывает в result_p[1] значение static_cast<unsigned char>(value & 0xFF)
4023   Возвращает result
4024   Ветка препроцессора — #else // defined(ASIO_WINDOWS_RUNTIME)
4025     Возвращает htons(value)
```

<a id="sym-2074354"></a>

## asio::detail::socket_select_interrupter::socket_select_interrupter

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_select_interrupter.ipp, строка 38 · function

```
asio::detail::socket_select_interrupter::socket_select_interrupter()
```

Передаёт управление open_descriptors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает open_descriptors()
```

<a id="sym-2074355"></a>

## asio::detail::socket_select_interrupter::open_descriptors

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_select_interrupter.ipp, строка 43 · function

```
void asio::detail::socket_select_interrupter::open_descriptors()
```

AST · строки 43–116

```
45 Объявляет — asio::error_code ec;
46 Объявляет — socket_holder acceptor(socket_ops::socket( AF_INET, SOCK_STREAM, IPPROTO_TCP, ec));
48 Если (acceptor.get() == invalid_socket)
49   Вызывает asio::detail::throw_error(ec, "socket_select_interrupter")
51 Объявляет — int opt = 1;
52 Объявляет — socket_ops::state_type acceptor_state = 0;
53 Вызывает socket_ops::setsockopt(acceptor.get(), acceptor_state, SOL_SOCKET, SO_REUSEADDR, &opt, sizeof(opt), ec)
56 Объявляет — using namespace std;
57 Объявляет — sockaddr_in4_type addr;
58 Объявляет — std::size_t addr_len = sizeof(addr);
59 Вызывает memset(&addr, 0, sizeof(addr))
60 Записывает в addr.sin_family значение AF_INET
61 Записывает в addr.sin_addr.s_addr значение socket_ops::host_to_network_long(INADDR_LOOPBACK)
62 Записывает в addr.sin_port значение 0
63 Если (socket_ops::bind(acceptor.get(), &addr, addr_len, ec) == socket_error_retval)
65   Вызывает asio::detail::throw_error(ec, "socket_select_interrupter")
67 Если (socket_ops::getsockname(acceptor.get(), &addr, &addr_len, ec) == socket_error_retval)
69   Вызывает asio::detail::throw_error(ec, "socket_select_interrupter")
74 Если (addr.sin_addr.s_addr == socket_ops::host_to_network_long(INADDR_ANY))
75   Записывает в addr.sin_addr.s_addr значение socket_ops::host_to_network_long(INADDR_LOOPBACK)
77 Если (socket_ops::listen(acceptor.get(), SOMAXCONN, ec) == socket_error_retval)
79   Вызывает asio::detail::throw_error(ec, "socket_select_interrupter")
81 Объявляет — socket_holder client(socket_ops::socket( AF_INET, SOCK_STREAM, IPPROTO_TCP, ec));
83 Если (client.get() == invalid_socket)
84   Вызывает asio::detail::throw_error(ec, "socket_select_interrupter")
86 Если (socket_ops::connect(client.get(), &addr, addr_len, ec) == socket_error_retval)
88   Вызывает asio::detail::throw_error(ec, "socket_select_interrupter")
90 Объявляет — socket_holder server(socket_ops::accept(acceptor.get(), 0, 0, ec));
91 Если (server.get() == invalid_socket)
92   Вызывает asio::detail::throw_error(ec, "socket_select_interrupter")
94 Объявляет — ioctl_arg_type non_blocking = 1;
95 Объявляет — socket_ops::state_type client_state = 0;
96 Если (socket_ops::ioctl(client.get(), client_state, FIONBIO, &non_blocking, ec))
98   Вызывает asio::detail::throw_error(ec, "socket_select_interrupter")
100 Записывает в opt значение 1
101 Вызывает socket_ops::setsockopt(client.get(), client_state, IPPROTO_TCP, TCP_NODELAY, &opt, sizeof(opt), ec)
104 Записывает в non_blocking значение 1
105 Объявляет — socket_ops::state_type server_state = 0;
106 Если (socket_ops::ioctl(server.get(), server_state, FIONBIO, &non_blocking, ec))
108   Вызывает asio::detail::throw_error(ec, "socket_select_interrupter")
110 Записывает в opt значение 1
111 Вызывает socket_ops::setsockopt(server.get(), server_state, IPPROTO_TCP, TCP_NODELAY, &opt, sizeof(opt), ec)
114 Записывает в read_descriptor_ значение server.release()
115 Записывает в write_descriptor_ значение client.release()
```

<a id="sym-2074356"></a>

## asio::detail::socket_select_interrupter::~socket_select_interrupter

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_select_interrupter.ipp, строка 118 · function

```
asio::detail::socket_select_interrupter::~socket_select_interrupter()
```

Передаёт управление close_descriptors без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает close_descriptors()
```

<a id="sym-2074357"></a>

## asio::detail::socket_select_interrupter::close_descriptors

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_select_interrupter.ipp, строка 123 · function

```
void asio::detail::socket_select_interrupter::close_descriptors()
```

AST · строки 123–131

```
125 Объявляет — asio::error_code ec;
126 Объявляет — socket_ops::state_type state = socket_ops::internal_non_blocking;
127 Если (read_descriptor_ != invalid_socket)
128   Вызывает socket_ops::close(read_descriptor_, state, true, ec)
129 Если (write_descriptor_ != invalid_socket)
130   Вызывает socket_ops::close(write_descriptor_, state, true, ec)
```

<a id="sym-2074358"></a>

## asio::detail::socket_select_interrupter::recreate

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_select_interrupter.ipp, строка 133 · function

```
void asio::detail::socket_select_interrupter::recreate()
```

AST · строки 133–141

```
135 Вызывает close_descriptors()
137 Записывает в write_descriptor_ значение invalid_socket
138 Записывает в read_descriptor_ значение invalid_socket
140 Вызывает open_descriptors()
```

<a id="sym-2074359"></a>

## asio::detail::socket_select_interrupter::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_select_interrupter.ipp, строка 143 · function

```
void asio::detail::socket_select_interrupter::interrupt()
```

AST · строки 143–150

```
145 Объявляет — char byte = 0;
146 Объявляет — socket_ops::buf b;
147 Вызывает socket_ops::init_buf(b, &byte, 1)
148 Объявляет — asio::error_code ec;
149 Вызывает socket_ops::send(write_descriptor_, &b, 1, 0, ec)
```

<a id="sym-2074360"></a>

## asio::detail::socket_select_interrupter::reset

Source/ThirdParty/asio/1.30.2/asio/detail/impl/socket_select_interrupter.ipp, строка 152 · function

```
bool asio::detail::socket_select_interrupter::reset()
```

AST · строки 152–172

```
154 Объявляет — char data[1024];
155 Объявляет — socket_ops::buf b;
156 Вызывает socket_ops::init_buf(b, data, sizeof(data))
157 Объявляет — asio::error_code ec;
158 Цикл — for (;;)
160   Объявляет — int bytes_read = socket_ops::recv(read_descriptor_, &b, 1, 0, ec);
161   Если (bytes_read == sizeof(data))
162     Переходит к следующей итерации — continue;
163   Если (bytes_read > 0)
164     Возвращает true
165   Если (bytes_read == 0)
166     Возвращает false
167   Если (ec == asio::error::would_block || ec == asio::error::try_again)
169     Возвращает true
170   Возвращает false
```

<a id="sym-2074361"></a>

## asio::detail::strand_executor_service::allocator_binder::allocator_binder

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 36 · function

```
asio::detail::strand_executor_service::allocator_binder::allocator_binder(F && f,const Allocator & a)
```

AST · строки 36–40

```
37 Инициализирует — : f_(static_cast<F&&>(f)), allocator_(a)
39 Пустое тело функции.
```

<a id="sym-2074362"></a>

## asio::detail::strand_executor_service::allocator_binder::allocator_binder

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 42 · function

```
asio::detail::strand_executor_service::allocator_binder::allocator_binder(const allocator_binder & other)
```

AST · строки 42–46

```
43 Инициализирует — : f_(other.f_), allocator_(other.allocator_)
45 Пустое тело функции.
```

<a id="sym-2074363"></a>

## asio::detail::strand_executor_service::allocator_binder::allocator_binder

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 48 · function

```
asio::detail::strand_executor_service::allocator_binder::allocator_binder(allocator_binder && other)
```

AST · строки 48–52

```
49 Инициализирует — : f_(static_cast<F&&>(other.f_)), allocator_(static_cast<allocator_type&&>(other.allocator_))
51 Пустое тело функции.
```

<a id="sym-2074364"></a>

## asio::detail::strand_executor_service::allocator_binder::get_allocator

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 54 · function

```
allocator_type asio::detail::strand_executor_service::allocator_binder::get_allocator() const
```

AST · строки 54–57

```
56 Возвращает allocator_
```

<a id="sym-2074365"></a>

## asio::detail::strand_executor_service::allocator_binder::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 59 · function

```
void asio::detail::strand_executor_service::allocator_binder::operator ()()
```

Передаёт управление f_ без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает f_()
```

<a id="sym-2074366"></a>

## asio::detail::strand_executor_service::invoker::invoker

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 76 · function

```
asio::detail::strand_executor_service::invoker::invoker(const implementation_type & impl,Executor & ex)
```

AST · строки 76–80

```
77 Инициализирует — : impl_(impl), executor_(asio::prefer(ex, execution::outstanding_work.tracked))
79 Пустое тело функции.
```

<a id="sym-2074367"></a>

## asio::detail::strand_executor_service::invoker::invoker

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 82 · function

```
asio::detail::strand_executor_service::invoker::invoker(const invoker & other)
```

AST · строки 82–86

```
83 Инициализирует — : impl_(other.impl_), executor_(other.executor_)
85 Пустое тело функции.
```

<a id="sym-2074368"></a>

## asio::detail::strand_executor_service::invoker::invoker

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 88 · function

```
asio::detail::strand_executor_service::invoker::invoker(invoker && other)
```

AST · строки 88–92

```
89 Инициализирует — : impl_(static_cast<implementation_type&&>(other.impl_)), executor_(static_cast<executor_type&&>(other.executor_))
91 Пустое тело функции.
```

<a id="sym-2074369"></a>

## asio::detail::strand_executor_service::invoker::on_invoker_exit::~on_invoker_exit

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 98 · function

```
asio::detail::strand_executor_service::invoker::on_invoker_exit::~on_invoker_exit()
```

AST · строки 98–111

```
100 Если (push_waiting_to_ready(this_->impl_))
102   Объявляет — recycling_allocator<void> allocator;
103   Объявляет — executor_type ex = this_->executor_;
104   Вызывает asio::prefer( asio::require( static_cast<executor_type&&>(ex), execution::blocking.never), execution::allocator(allocator) ).execute(static_cast<invoker&&>(*this_))
```

<a id="sym-2074370"></a>

## asio::detail::strand_executor_service::invoker::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 114 · function

```
void asio::detail::strand_executor_service::invoker::operator ()()
```

AST · строки 114–121

```
117 Объявляет — on_invoker_exit on_exit = { this };
118 Операция — (void)on_exit
120 Вызывает run_ready_handlers(impl_)
```

<a id="sym-2074371"></a>

## asio::detail::strand_executor_service::invoker::invoker

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 144 · function

```
asio::detail::strand_executor_service::invoker::invoker(const implementation_type & impl,Executor & ex)
```

AST · строки 144–148

```
145 Инициализирует — : impl_(impl), work_(ex)
147 Пустое тело функции.
```

<a id="sym-2074372"></a>

## asio::detail::strand_executor_service::invoker::invoker

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 150 · function

```
asio::detail::strand_executor_service::invoker::invoker(const invoker & other)
```

AST · строки 150–154

```
151 Инициализирует — : impl_(other.impl_), work_(other.work_)
153 Пустое тело функции.
```

<a id="sym-2074373"></a>

## asio::detail::strand_executor_service::invoker::invoker

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 156 · function

```
asio::detail::strand_executor_service::invoker::invoker(invoker && other)
```

AST · строки 156–160

```
157 Инициализирует — : impl_(static_cast<implementation_type&&>(other.impl_)), work_(static_cast<executor_work_guard<Executor>&&>(other.work_))
159 Пустое тело функции.
```

<a id="sym-2074374"></a>

## asio::detail::strand_executor_service::invoker::on_invoker_exit::~on_invoker_exit

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 166 · function

```
asio::detail::strand_executor_service::invoker::on_invoker_exit::~on_invoker_exit()
```

AST · строки 166–174

```
168 Если (push_waiting_to_ready(this_->impl_))
170   Объявляет — Executor ex(this_->work_.get_executor());
171   Объявляет — recycling_allocator<void> allocator;
172   Вызывает ex.post(static_cast<invoker&&>(*this_), allocator)
```

<a id="sym-2074375"></a>

## asio::detail::strand_executor_service::invoker::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 177 · function

```
void asio::detail::strand_executor_service::invoker::operator ()()
```

AST · строки 177–184

```
180 Объявляет — on_invoker_exit on_exit = { this };
181 Операция — (void)on_exit
183 Вызывает run_ready_handlers(impl_)
```

<a id="sym-2074376"></a>

## asio::detail::strand_executor_service::execute

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 194 · function

```
void asio::detail::strand_executor_service::execute(const implementation_type & impl,Executor & ex,Function && function,enable_if_t<can_query<Executor,execution::allocator_t<void>>::value> *)
```

AST · строки 194–203

```
200 Возвращает strand_executor_service::do_execute(impl, ex, static_cast<Function&&>(function), asio::query(ex, execution::allocator))
```

<a id="sym-2074377"></a>

## asio::detail::strand_executor_service::execute

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 206 · function

```
void asio::detail::strand_executor_service::execute(const implementation_type & impl,Executor & ex,Function && function,enable_if_t<!can_query<Executor,execution::allocator_t<void>>::value> *)
```

AST · строки 206–215

```
212 Возвращает strand_executor_service::do_execute(impl, ex, static_cast<Function&&>(function), std::allocator<void>())
```

<a id="sym-2074378"></a>

## asio::detail::strand_executor_service::do_execute

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 218 · function

```
void asio::detail::strand_executor_service::do_execute(const implementation_type & impl,Executor & ex,Function && function,const Allocator & a)
```

AST · строки 218–251

```
221 Операция — typedef decay_t<Function> function_type;
225 Если (asio::query(ex, execution::blocking) != execution::blocking.never && running_in_this_thread(impl))
229   Объявляет — function_type tmp(static_cast<Function&&>(function));
231   Объявляет — fenced_block b(fenced_block::full);
232   Вызывает static_cast<function_type&&>(tmp)()
233   Завершает вызов без значения
237 Операция — typedef executor_op<function_type, Allocator> op;
238 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
239 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(function), a)
241 Вызывает ASIO_HANDLER_CREATION((impl->service_->context(), *p.p, "strand_executor", impl.get(), 0, "execute"))
245 Объявляет — bool first = enqueue(impl, p.p);
246 Записывает в p.v значение p.p = 0
247 Если (first)
249   Вызывает ex.execute(invoker<Executor>(impl, ex))
```

<a id="sym-2074379"></a>

## asio::detail::strand_executor_service::dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 254 · function

```
void asio::detail::strand_executor_service::dispatch(const implementation_type & impl,Executor & ex,Function && function,const Allocator & a)
```

AST · строки 254–287

```
257 Операция — typedef decay_t<Function> function_type;
260 Если (running_in_this_thread(impl))
263   Объявляет — function_type tmp(static_cast<Function&&>(function));
265   Объявляет — fenced_block b(fenced_block::full);
266   Вызывает static_cast<function_type&&>(tmp)()
267   Завершает вызов без значения
271 Операция — typedef executor_op<function_type, Allocator> op;
272 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
273 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(function), a)
275 Вызывает ASIO_HANDLER_CREATION((impl->service_->context(), *p.p, "strand_executor", impl.get(), 0, "dispatch"))
279 Объявляет — bool first = enqueue(impl, p.p);
280 Записывает в p.v значение p.p = 0
281 Если (first)
283   Вызывает asio::dispatch(ex, allocator_binder<invoker<Executor>, Allocator>( invoker<Executor>(impl, ex), a))
```

<a id="sym-2074380"></a>

## asio::detail::strand_executor_service::post

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 291 · function

```
void asio::detail::strand_executor_service::post(const implementation_type & impl,Executor & ex,Function && function,const Allocator & a)
```

AST · строки 291–313

```
294 Операция — typedef decay_t<Function> function_type;
297 Операция — typedef executor_op<function_type, Allocator> op;
298 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
299 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(function), a)
301 Вызывает ASIO_HANDLER_CREATION((impl->service_->context(), *p.p, "strand_executor", impl.get(), 0, "post"))
305 Объявляет — bool first = enqueue(impl, p.p);
306 Записывает в p.v значение p.p = 0
307 Если (first)
309   Вызывает asio::post(ex, allocator_binder<invoker<Executor>, Allocator>( invoker<Executor>(impl, ex), a))
```

<a id="sym-2074381"></a>

## asio::detail::strand_executor_service::defer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.hpp, строка 317 · function

```
void asio::detail::strand_executor_service::defer(const implementation_type & impl,Executor & ex,Function && function,const Allocator & a)
```

AST · строки 317–339

```
320 Операция — typedef decay_t<Function> function_type;
323 Операция — typedef executor_op<function_type, Allocator> op;
324 Объявляет — typename op::ptr p = { detail::addressof(a), op::ptr::allocate(a), 0 };
325 Записывает в p.p значение new (p.v) op(static_cast<Function&&>(function), a)
327 Вызывает ASIO_HANDLER_CREATION((impl->service_->context(), *p.p, "strand_executor", impl.get(), 0, "defer"))
331 Объявляет — bool first = enqueue(impl, p.p);
332 Записывает в p.v значение p.p = 0
333 Если (first)
335   Вызывает asio::defer(ex, allocator_binder<invoker<Executor>, Allocator>( invoker<Executor>(impl, ex), a))
```

<a id="sym-2074382"></a>

## asio::detail::strand_executor_service::strand_executor_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.ipp, строка 26 · function

```
asio::detail::strand_executor_service::strand_executor_service(execution_context & ctx)
```

AST · строки 26–32

```
27 Инициализирует — : execution_context_service_base<strand_executor_service>(ctx), mutex_(), salt_(0), impl_list_(0)
31 Пустое тело функции.
```

<a id="sym-2074383"></a>

## asio::detail::strand_executor_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.ipp, строка 34 · function

```
void asio::detail::strand_executor_service::shutdown()
```

AST · строки 34–50

```
36 Объявляет — op_queue<scheduler_operation> ops;
38 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
40 Объявляет — strand_impl* impl = impl_list_;
41 Цикл с условием — while (impl)
43   Вызывает impl->mutex_->lock()
44   Записывает в impl->shutdown_ значение true
45   Вызывает ops.push(impl->waiting_queue_)
46   Вызывает ops.push(impl->ready_queue_)
47   Вызывает impl->mutex_->unlock()
48   Записывает в impl значение impl->next_
```

<a id="sym-2074384"></a>

## asio::detail::strand_executor_service::create_implementation

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.ipp, строка 53 · function

```
strand_executor_service::implementation_type asio::detail::strand_executor_service::create_implementation()
```

AST · строки 53–80

```
55 Объявляет — implementation_type new_impl(new strand_impl);
56 Записывает в new_impl->locked_ значение false
57 Записывает в new_impl->shutdown_ значение false
59 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
62 Объявляет — std::size_t salt = salt_++;
63 Объявляет — std::size_t mutex_index = reinterpret_cast<std::size_t>(new_impl.get());
64 Обновляет mutex_index операцией += с (reinterpret_cast<std::size_t>(new_impl.get()) >> 3)
65 Обновляет mutex_index операцией ^= с salt + 0x9e3779b9 + (mutex_index << 6) + (mutex_index >> 2)
66 Записывает в mutex_index значение mutex_index % num_mutexes
67 Если (!mutexes_[mutex_index].get())
68   Вызывает mutexes_[mutex_index].reset(new mutex)
69 Записывает в new_impl->mutex_ значение mutexes_[mutex_index].get()
72 Записывает в new_impl->next_ значение impl_list_
73 Записывает в new_impl->prev_ значение 0
74 Если (impl_list_)
75   Записывает в impl_list_->prev_ значение new_impl.get()
76 Записывает в impl_list_ значение new_impl.get()
77 Записывает в new_impl->service_ значение this
79 Возвращает new_impl
```

<a id="sym-2074385"></a>

## asio::detail::strand_executor_service::strand_impl::~strand_impl

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.ipp, строка 82 · function

```
asio::detail::strand_executor_service::strand_impl::~strand_impl()
```

Границы Ctags · строки 82–93

```
84 Объявляет — asio::detail::mutex::scoped_lock lock(service_->mutex_);
87 Если (service_->impl_list_ == this)
88   Записывает в service_->impl_list_ значение next_
89 Если (prev_)
90   Записывает в prev_->next_ значение next_
91 Если (next_)
92   Записывает в next_->prev_ значение prev_
```

<a id="sym-2074386"></a>

## asio::detail::strand_executor_service::enqueue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.ipp, строка 95 · function

```
bool asio::detail::strand_executor_service::enqueue(const implementation_type & impl,scheduler_operation * op)
```

AST · строки 95–121

```
98 Вызывает impl->mutex_->lock()
99 Если (impl->shutdown_)
101   Вызывает impl->mutex_->unlock()
102   Вызывает op->destroy()
103   Возвращает false
105 Иначе
105   Если (impl->locked_)
108     Вызывает impl->waiting_queue_.push(op)
109     Вызывает impl->mutex_->unlock()
110     Возвращает false
112   Иначе
116     Записывает в impl->locked_ значение true
117     Вызывает impl->mutex_->unlock()
118     Вызывает impl->ready_queue_.push(op)
119     Возвращает true
```

<a id="sym-2074387"></a>

## asio::detail::strand_executor_service::running_in_this_thread

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.ipp, строка 123 · function

```
bool asio::detail::strand_executor_service::running_in_this_thread(const implementation_type & impl)
```

AST · строки 123–127

```
126 Возвращает !!call_stack<strand_impl>::contains(impl.get())
```

<a id="sym-2074388"></a>

## asio::detail::strand_executor_service::push_waiting_to_ready

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.ipp, строка 129 · function

```
bool asio::detail::strand_executor_service::push_waiting_to_ready(implementation_type & impl)
```

AST · строки 129–136

```
131 Вызывает impl->mutex_->lock()
132 Вызывает impl->ready_queue_.push(impl->waiting_queue_)
133 Объявляет — bool more_handlers = impl->locked_ = !impl->ready_queue_.empty();
134 Вызывает impl->mutex_->unlock()
135 Возвращает more_handlers
```

<a id="sym-2074389"></a>

## asio::detail::strand_executor_service::run_ready_handlers

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_executor_service.ipp, строка 138 · function

```
void asio::detail::strand_executor_service::run_ready_handlers(implementation_type & impl)
```

AST · строки 138–151

```
141 Объявляет — call_stack<strand_impl>::context ctx(impl.get());
145 Объявляет — asio::error_code ec;
146 Цикл с условием — while (scheduler_operation* o = impl->ready_queue_.front())
148   Вызывает impl->ready_queue_.pop()
149   Вызывает o->complete(impl.get(), ec, 0)
```

<a id="sym-2074390"></a>

## asio::detail::strand_service::strand_impl::strand_impl

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_service.hpp, строка 28 · function

```
asio::detail::strand_service::strand_impl::strand_impl()
```

Границы Ctags · строки 28–32

```
31 Пустое тело функции.
```

<a id="sym-2074391"></a>

## asio::detail::strand_service::dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_service.hpp, строка 35 · function

```
void asio::detail::strand_service::dispatch(strand_service::implementation_type & impl,Handler & handler)
```

AST · строки 35–58

```
39 Если (running_in_this_thread(impl))
41   Объявляет — fenced_block b(fenced_block::full);
42   Вызывает static_cast<Handler&&>(handler)()
43   Завершает вызов без значения
47 Операция — typedef completion_handler<Handler, io_context::executor_type> op;
48 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
50 Записывает в p.p значение new (p.v) op(handler, io_context_.get_executor())
52 Вызывает ASIO_HANDLER_CREATION((this->context(), *p.p, "strand", impl, 0, "dispatch"))
55 Объявляет — operation* o = p.p;
56 Записывает в p.v значение p.p = 0
57 Вызывает do_dispatch(impl, o)
```

<a id="sym-2074392"></a>

## asio::detail::strand_service::post

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_service.hpp, строка 62 · function

```
void asio::detail::strand_service::post(strand_service::implementation_type & impl,Handler & handler)
```

AST · строки 62–79

```
65 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
69 Операция — typedef completion_handler<Handler, io_context::executor_type> op;
70 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
72 Записывает в p.p значение new (p.v) op(handler, io_context_.get_executor())
74 Вызывает ASIO_HANDLER_CREATION((this->context(), *p.p, "strand", impl, 0, "post"))
77 Вызывает do_post(impl, p.p, is_continuation)
78 Записывает в p.v значение p.p = 0
```

<a id="sym-2074393"></a>

## asio::detail::strand_service::on_do_complete_exit::~on_do_complete_exit

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_service.ipp, строка 32 · function

```
asio::detail::strand_service::on_do_complete_exit::~on_do_complete_exit()
```

AST · строки 32–41

```
34 Вызывает impl_->mutex_.lock()
35 Вызывает impl_->ready_queue_.push(impl_->waiting_queue_)
36 Объявляет — bool more_handlers = impl_->locked_ = !impl_->ready_queue_.empty();
37 Вызывает impl_->mutex_.unlock()
39 Если (more_handlers)
40   Вызывает owner_->post_immediate_completion(impl_, true)
```

<a id="sym-2074394"></a>

## asio::detail::strand_service::strand_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_service.ipp, строка 44 · function

```
asio::detail::strand_service::strand_service(asio::io_context & io_context)
```

AST · строки 44–51

```
45 Инициализирует — : asio::detail::service_base<strand_service>(io_context), io_context_(io_context), io_context_impl_(asio::use_service<io_context_impl>(io_context)), mutex_(), salt_(0)
50 Пустое тело функции.
```

<a id="sym-2074395"></a>

## asio::detail::strand_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_service.ipp, строка 53 · function

```
void asio::detail::strand_service::shutdown()
```

AST · строки 53–67

```
55 Объявляет — op_queue<operation> ops;
57 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
59 Цикл — for (std::size_t i = 0; i < num_implementations; ++i)
61   Если (strand_impl* impl = implementations_[i].get())
63     Вызывает ops.push(impl->waiting_queue_)
64     Вызывает ops.push(impl->ready_queue_)
```

<a id="sym-2074396"></a>

## asio::detail::strand_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_service.ipp, строка 69 · function

```
void asio::detail::strand_service::construct(strand_service::implementation_type & impl)
```

AST · строки 69–86

```
71 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
73 Объявляет — std::size_t salt = salt_++;
74 Ветка препроцессора — #if defined(ASIO_ENABLE_SEQUENTIAL_STRAND_ALLOCATION)
75   Объявляет — std::size_t index = salt;
76   Ветка препроцессора — #else // defined(ASIO_ENABLE_SEQUENTIAL_STRAND_ALLOCATION)
77     Объявляет — std::size_t index = reinterpret_cast<std::size_t>(&impl);
78     Обновляет index операцией += с (reinterpret_cast<std::size_t>(&impl) >> 3)
79     Обновляет index операцией ^= с salt + 0x9e3779b9 + (index << 6) + (index >> 2)
81 Записывает в index значение index % num_implementations
83 Если (!implementations_[index].get())
84   Вызывает implementations_[index].reset(new strand_impl)
85 Записывает в impl значение implementations_[index].get()
```

<a id="sym-2074397"></a>

## asio::detail::strand_service::running_in_this_thread

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_service.ipp, строка 88 · function

```
bool asio::detail::strand_service::running_in_this_thread(const implementation_type & impl) const
```

AST · строки 88–92

```
91 Возвращает call_stack<strand_impl>::contains(impl) != 0
```

<a id="sym-2074398"></a>

## asio::detail::strand_service::on_dispatch_exit::~on_dispatch_exit

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_service.ipp, строка 99 · function

```
asio::detail::strand_service::on_dispatch_exit::~on_dispatch_exit()
```

AST · строки 99–108

```
101 Вызывает impl_->mutex_.lock()
102 Вызывает impl_->ready_queue_.push(impl_->waiting_queue_)
103 Объявляет — bool more_handlers = impl_->locked_ = !impl_->ready_queue_.empty();
104 Вызывает impl_->mutex_.unlock()
106 Если (more_handlers)
107   Вызывает io_context_impl_->post_immediate_completion(impl_, false)
```

<a id="sym-2074399"></a>

## asio::detail::strand_service::do_dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_service.ipp, строка 111 · function

```
void asio::detail::strand_service::do_dispatch(implementation_type & impl,operation * op)
```

AST · строки 111–149

```
115 Объявляет — bool can_dispatch = io_context_impl_.can_dispatch();
116 Вызывает impl->mutex_.lock()
117 Если (can_dispatch && !impl->locked_)
120   Записывает в impl->locked_ значение true
121   Вызывает impl->mutex_.unlock()
124   Объявляет — call_stack<strand_impl>::context ctx(impl);
127   Объявляет — on_dispatch_exit on_exit = { &io_context_impl_, impl };
128   Операция — (void)on_exit
130   Вызывает op->complete(&io_context_impl_, asio::error_code(), 0)
131   Завершает вызов без значения
134 Если (impl->locked_)
137   Вызывает impl->waiting_queue_.push(op)
138   Вызывает impl->mutex_.unlock()
140 Иначе
144   Записывает в impl->locked_ значение true
145   Вызывает impl->mutex_.unlock()
146   Вызывает impl->ready_queue_.push(op)
147   Вызывает io_context_impl_.post_immediate_completion(impl, false)
```

<a id="sym-2074400"></a>

## asio::detail::strand_service::do_post

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_service.ipp, строка 151 · function

```
void asio::detail::strand_service::do_post(implementation_type & impl,operation * op,bool is_continuation)
```

AST · строки 151–170

```
154 Вызывает impl->mutex_.lock()
155 Если (impl->locked_)
158   Вызывает impl->waiting_queue_.push(op)
159   Вызывает impl->mutex_.unlock()
161 Иначе
165   Записывает в impl->locked_ значение true
166   Вызывает impl->mutex_.unlock()
167   Вызывает impl->ready_queue_.push(op)
168   Вызывает io_context_impl_.post_immediate_completion(impl, is_continuation)
```

<a id="sym-2074401"></a>

## asio::detail::strand_service::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/impl/strand_service.ipp, строка 172 · function

```
void asio::detail::strand_service::do_complete(void * owner,operation * base,const asio::error_code & ec,std::size_t)
```

AST · строки 172–195

```
175 Если (owner)
177   Объявляет — strand_impl* impl = static_cast<strand_impl*>(base);
180   Объявляет — call_stack<strand_impl>::context ctx(impl);
183   Объявляет — on_do_complete_exit on_exit;
184   Записывает в on_exit.owner_ значение static_cast<io_context_impl*>(owner)
185   Записывает в on_exit.impl_ значение impl
189   Цикл с условием — while (operation* o = impl->ready_queue_.front())
191     Вызывает impl->ready_queue_.pop()
192     Вызывает o->complete(owner, ec, 0)
```

<a id="sym-2074402"></a>

## asio::detail::thread_context::top_of_thread_call_stack

Source/ThirdParty/asio/1.30.2/asio/detail/impl/thread_context.ipp, строка 25 · function

```
thread_info_base * asio::detail::thread_context::top_of_thread_call_stack()
```

Возвращает результат thread_call_stack::top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает thread_call_stack::top()
```

<a id="sym-2074403"></a>

## asio::detail::do_throw_error

Source/ThirdParty/asio/1.30.2/asio/detail/impl/throw_error.ipp, строка 27 · function

```
void asio::detail::do_throw_error(const asio::error_code & err ASIO_SOURCE_LOCATION_PARAM)
```

AST с фрагментами · строки 27–33

```
31 Объявляет — asio::system_error e(err);
32 Фрагмент с неоднозначным синтаксисом — asio::detail::throw_exception(e ASIO_SOURCE_LOCATION_ARG)
32 Операция — ;
```

<a id="sym-2074404"></a>

## asio::detail::do_throw_error

Source/ThirdParty/asio/1.30.2/asio/detail/impl/throw_error.ipp, строка 35 · function

```
void asio::detail::do_throw_error(const asio::error_code & err,const char * location ASIO_SOURCE_LOCATION_PARAM)
```

AST с фрагментами · строки 35–42

```
40 Объявляет — asio::system_error e(err, location);
41 Фрагмент с неоднозначным синтаксисом — asio::detail::throw_exception(e ASIO_SOURCE_LOCATION_ARG)
41 Операция — ;
```

<a id="sym-2074405"></a>

## asio::detail::timer_queue::posix_time::ptime::timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_ptime.ipp, строка 29 · function

```
asio::detail::timer_queue::posix_time::ptime::timer_queue()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-2074406"></a>

## asio::detail::timer_queue::posix_time::ptime::~timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_ptime.ipp, строка 33 · function

```
asio::detail::timer_queue::posix_time::ptime::~timer_queue()
```

AST · строки 33–35

```
34 Пустое тело функции.
```

<a id="sym-2074407"></a>

## asio::detail::timer_queue::posix_time::ptime::enqueue_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_ptime.ipp, строка 37 · function

```
bool asio::detail::timer_queue::posix_time::ptime::enqueue_timer(const time_type & time,per_timer_data & timer,wait_op * op)
```

Возвращает результат impl_.enqueue_timer с аргументами time, timer, op. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–41

```
40 Возвращает impl_.enqueue_timer(time, timer, op)
```

<a id="sym-2074408"></a>

## asio::detail::timer_queue::posix_time::ptime::empty

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_ptime.ipp, строка 43 · function

```
bool asio::detail::timer_queue::posix_time::ptime::empty() const
```

Возвращает результат impl_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает impl_.empty()
```

<a id="sym-2074409"></a>

## asio::detail::timer_queue::posix_time::ptime::wait_duration_msec

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_ptime.ipp, строка 48 · function

```
long asio::detail::timer_queue::posix_time::ptime::wait_duration_msec(long max_duration) const
```

Возвращает результат impl_.wait_duration_msec с аргументами max_duration. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–52

```
51 Возвращает impl_.wait_duration_msec(max_duration)
```

<a id="sym-2074410"></a>

## asio::detail::timer_queue::posix_time::ptime::wait_duration_usec

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_ptime.ipp, строка 54 · function

```
long asio::detail::timer_queue::posix_time::ptime::wait_duration_usec(long max_duration) const
```

Возвращает результат impl_.wait_duration_usec с аргументами max_duration. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–58

```
57 Возвращает impl_.wait_duration_usec(max_duration)
```

<a id="sym-2074411"></a>

## asio::detail::timer_queue::posix_time::ptime::get_ready_timers

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_ptime.ipp, строка 60 · function

```
void asio::detail::timer_queue::posix_time::ptime::get_ready_timers(op_queue<operation> & ops)
```

Передаёт управление impl_.get_ready_timers с аргументами ops. Сам вызов записан как отдельная инструкция.

AST · строки 60–64

```
63 Вызывает impl_.get_ready_timers(ops)
```

<a id="sym-2074412"></a>

## asio::detail::timer_queue::posix_time::ptime::get_all_timers

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_ptime.ipp, строка 66 · function

```
void asio::detail::timer_queue::posix_time::ptime::get_all_timers(op_queue<operation> & ops)
```

Передаёт управление impl_.get_all_timers с аргументами ops. Сам вызов записан как отдельная инструкция.

AST · строки 66–70

```
69 Вызывает impl_.get_all_timers(ops)
```

<a id="sym-2074413"></a>

## asio::detail::timer_queue::posix_time::ptime::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_ptime.ipp, строка 72 · function

```
std::size_t asio::detail::timer_queue::posix_time::ptime::cancel_timer(per_timer_data & timer,op_queue<operation> & ops,std::size_t max_cancelled)
```

Возвращает результат impl_.cancel_timer с аргументами timer, ops, max_cancelled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–76

```
75 Возвращает impl_.cancel_timer(timer, ops, max_cancelled)
```

<a id="sym-2074414"></a>

## asio::detail::timer_queue::posix_time::ptime::cancel_timer_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_ptime.ipp, строка 78 · function

```
void asio::detail::timer_queue::posix_time::ptime::cancel_timer_by_key(per_timer_data * timer,op_queue<operation> & ops,void * cancellation_key)
```

Передаёт управление impl_.cancel_timer_by_key с аргументами timer, ops, cancellation_key. Сам вызов записан как отдельная инструкция.

AST · строки 78–82

```
81 Вызывает impl_.cancel_timer_by_key(timer, ops, cancellation_key)
```

<a id="sym-2074415"></a>

## asio::detail::timer_queue::posix_time::ptime::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_ptime.ipp, строка 84 · function

```
void asio::detail::timer_queue::posix_time::ptime::move_timer(per_timer_data & target,per_timer_data & source)
```

Передаёт управление impl_.move_timer с аргументами target, source. Сам вызов записан как отдельная инструкция.

AST · строки 84–88

```
87 Вызывает impl_.move_timer(target, source)
```

<a id="sym-2074416"></a>

## asio::detail::timer_queue_set::timer_queue_set

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_set.ipp, строка 26 · function

```
asio::detail::timer_queue_set::timer_queue_set()
```

AST · строки 26–29

```
27 Инициализирует — : first_(0)
28 Пустое тело функции.
```

<a id="sym-2074417"></a>

## asio::detail::timer_queue_set::insert

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_set.ipp, строка 31 · function

```
void asio::detail::timer_queue_set::insert(timer_queue_base * q)
```

AST · строки 31–35

```
33 Записывает в q->next_ значение first_
34 Записывает в first_ значение q
```

<a id="sym-2074418"></a>

## asio::detail::timer_queue_set::erase

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_set.ipp, строка 37 · function

```
void asio::detail::timer_queue_set::erase(timer_queue_base * q)
```

AST · строки 37–58

```
39 Если (first_)
41   Если (q == first_)
43     Записывает в first_ значение q->next_
44     Записывает в q->next_ значение 0
45     Завершает вызов без значения
48   Цикл — for (timer_queue_base* p = first_; p->next_; p = p->next_)
50     Если (p->next_ == q)
52       Записывает в p->next_ значение q->next_
53       Записывает в q->next_ значение 0
54       Завершает вызов без значения
```

<a id="sym-2074419"></a>

## asio::detail::timer_queue_set::all_empty

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_set.ipp, строка 60 · function

```
bool asio::detail::timer_queue_set::all_empty() const
```

AST · строки 60–66

```
62 Цикл — for (timer_queue_base* p = first_; p; p = p->next_)
63   Если (!p->empty())
64     Возвращает false
65 Возвращает true
```

<a id="sym-2074420"></a>

## asio::detail::timer_queue_set::wait_duration_msec

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_set.ipp, строка 68 · function

```
long asio::detail::timer_queue_set::wait_duration_msec(long max_duration) const
```

AST · строки 68–74

```
70 Объявляет — long min_duration = max_duration;
71 Цикл — for (timer_queue_base* p = first_; p; p = p->next_)
72   Записывает в min_duration значение p->wait_duration_msec(min_duration)
73 Возвращает min_duration
```

<a id="sym-2074421"></a>

## asio::detail::timer_queue_set::wait_duration_usec

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_set.ipp, строка 76 · function

```
long asio::detail::timer_queue_set::wait_duration_usec(long max_duration) const
```

AST · строки 76–82

```
78 Объявляет — long min_duration = max_duration;
79 Цикл — for (timer_queue_base* p = first_; p; p = p->next_)
80   Записывает в min_duration значение p->wait_duration_usec(min_duration)
81 Возвращает min_duration
```

<a id="sym-2074422"></a>

## asio::detail::timer_queue_set::get_ready_timers

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_set.ipp, строка 84 · function

```
void asio::detail::timer_queue_set::get_ready_timers(op_queue<operation> & ops)
```

AST · строки 84–88

```
86 Цикл — for (timer_queue_base* p = first_; p; p = p->next_)
87   Вызывает p->get_ready_timers(ops)
```

<a id="sym-2074423"></a>

## asio::detail::timer_queue_set::get_all_timers

Source/ThirdParty/asio/1.30.2/asio/detail/impl/timer_queue_set.ipp, строка 90 · function

```
void asio::detail::timer_queue_set::get_all_timers(op_queue<operation> & ops)
```

AST · строки 90–94

```
92 Цикл — for (timer_queue_base* p = first_; p; p = p->next_)
93   Вызывает p->get_all_timers(ops)
```

<a id="sym-2074424"></a>

## asio::detail::win_event::win_event

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_event.ipp, строка 31 · function

```
asio::detail::win_event::win_event()
```

AST · строки 31–61

```
32 Инициализирует — : state_(0)
34 Ветка препроцессора — #if defined(ASIO_WINDOWS_APP)
35   Записывает в events_[0] значение ::CreateEventExW(0, 0, CREATE_EVENT_MANUAL_RESET, EVENT_ALL_ACCESS)
37   Ветка препроцессора — #else // defined(ASIO_WINDOWS_APP)
38     Записывает в events_[0] значение ::CreateEventW(0, true, false, 0)
40 Если (!events_[0])
42   Объявляет — DWORD last_error = ::GetLastError();
43   Объявляет — asio::error_code ec(last_error, asio::error::get_system_category());
45   Вызывает asio::detail::throw_error(ec, "event")
48 Ветка препроцессора — #if defined(ASIO_WINDOWS_APP)
49   Записывает в events_[1] значение ::CreateEventExW(0, 0, 0, EVENT_ALL_ACCESS)
50   Ветка препроцессора — #else // defined(ASIO_WINDOWS_APP)
51     Записывает в events_[1] значение ::CreateEventW(0, false, false, 0)
53 Если (!events_[1])
55   Объявляет — DWORD last_error = ::GetLastError();
56   Вызывает ::CloseHandle(events_[0])
57   Объявляет — asio::error_code ec(last_error, asio::error::get_system_category());
59   Вызывает asio::detail::throw_error(ec, "event")
```

<a id="sym-2074425"></a>

## asio::detail::win_event::~win_event

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_event.ipp, строка 63 · function

```
asio::detail::win_event::~win_event()
```

AST · строки 63–67

```
65 Вызывает ::CloseHandle(events_[0])
66 Вызывает ::CloseHandle(events_[1])
```

<a id="sym-2074426"></a>

## asio::detail::win_iocp_file_service::win_iocp_file_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_file_service.ipp, строка 32 · function

```
asio::detail::win_iocp_file_service::win_iocp_file_service(execution_context & context)
```

AST · строки 32–44

```
34 Инициализирует — : execution_context_service_base<win_iocp_file_service>(context), handle_service_(context), nt_flush_buffers_file_ex_(0)
38 Если (FARPROC nt_flush_buffers_file_ex_ptr = ::GetProcAddress( ::GetModuleHandleA("NTDLL"), "NtFlushBuffersFileEx"))
41   Записывает в nt_flush_buffers_file_ex_ значение reinterpret_cast<nt_flush_buffers_file_ex_fn>( reinterpret_cast<void*>(nt_flush_buffers_file_ex_ptr))
```

<a id="sym-2074427"></a>

## asio::detail::win_iocp_file_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_file_service.ipp, строка 46 · function

```
void asio::detail::win_iocp_file_service::shutdown()
```

Передаёт управление handle_service_.shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает handle_service_.shutdown()
```

<a id="sym-2074428"></a>

## asio::detail::win_iocp_file_service::open

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_file_service.ipp, строка 51 · function

```
asio::error_code asio::detail::win_iocp_file_service::open(win_iocp_file_service::implementation_type & impl,const char * path,file_base::flags open_flags,asio::error_code & ec)
```

AST · строки 51–141

```
56 Если (is_open(impl))
58   Записывает в ec значение asio::error::already_open
59   Вызывает ASIO_ERROR_LOCATION(ec)
60   Возвращает ec
63 Объявляет — DWORD access = 0;
64 Если ((open_flags & file_base::read_only) != 0)
65   Записывает в access значение GENERIC_READ
66 Иначе
66   Если ((open_flags & file_base::write_only) != 0)
67     Записывает в access значение GENERIC_WRITE
68   Иначе
68     Если ((open_flags & file_base::read_write) != 0)
69       Записывает в access значение GENERIC_READ | GENERIC_WRITE
71 Объявляет — DWORD share = FILE_SHARE_READ | FILE_SHARE_WRITE;
73 Объявляет — DWORD disposition = 0;
74 Если ((open_flags & file_base::create) != 0)
76   Если ((open_flags & file_base::exclusive) != 0)
77     Записывает в disposition значение CREATE_NEW
78   Иначе
79     Записывает в disposition значение OPEN_ALWAYS
81 Иначе
83   Если ((open_flags & file_base::truncate) != 0)
84     Записывает в disposition значение TRUNCATE_EXISTING
85   Иначе
86     Записывает в disposition значение OPEN_EXISTING
89 Объявляет — DWORD flags = FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OVERLAPPED;
90 Если (impl.is_stream_)
91   Обновляет flags операцией |= с FILE_FLAG_SEQUENTIAL_SCAN
92 Иначе
93   Обновляет flags операцией |= с FILE_FLAG_RANDOM_ACCESS
94 Если ((open_flags & file_base::sync_all_on_write) != 0)
95   Обновляет flags операцией |= с FILE_FLAG_WRITE_THROUGH
97 Объявляет — HANDLE handle = ::CreateFileA(path, access, share, 0, disposition, flags, 0);
98 Если (handle != INVALID_HANDLE_VALUE)
100   Если (disposition == OPEN_ALWAYS)
102     Если ((open_flags & file_base::truncate) != 0)
104       Если (!::SetEndOfFile(handle))
106         Объявляет — DWORD last_error = ::GetLastError();
107         Вызывает ::CloseHandle(handle)
108         Вызывает ec.assign(last_error, asio::error::get_system_category())
109         Вызывает ASIO_ERROR_LOCATION(ec)
110         Возвращает ec
113     Иначе
113       Если ((open_flags & file_base::append) != 0)
115         Если (::SetFilePointer(handle, 0, 0, FILE_END) == INVALID_SET_FILE_POINTER)
118           Объявляет — DWORD last_error = ::GetLastError();
119           Вызывает ::CloseHandle(handle)
120           Вызывает ec.assign(last_error, asio::error::get_system_category())
121           Вызывает ASIO_ERROR_LOCATION(ec)
122           Возвращает ec
127   Вызывает handle_service_.assign(impl, handle, ec)
128   Если (ec)
129     Вызывает ::CloseHandle(handle)
130   Записывает в impl.offset_ значение 0
131   Вызывает ASIO_ERROR_LOCATION(ec)
132   Возвращает ec
134 Иначе
136   Объявляет — DWORD last_error = ::GetLastError();
137   Вызывает ec.assign(last_error, asio::error::get_system_category())
138   Вызывает ASIO_ERROR_LOCATION(ec)
139   Возвращает ec
```

<a id="sym-2074429"></a>

## asio::detail::win_iocp_file_service::size

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_file_service.ipp, строка 143 · function

```
uint64_t asio::detail::win_iocp_file_service::size(const win_iocp_file_service::implementation_type & impl,asio::error_code & ec) const
```

AST · строки 143–160

```
147 Объявляет — LARGE_INTEGER result;
148 Если (::GetFileSizeEx(native_handle(impl), &result))
150   Вызывает asio::error::clear(ec)
151   Возвращает static_cast<uint64_t>(result.QuadPart)
153 Иначе
155   Объявляет — DWORD last_error = ::GetLastError();
156   Вызывает ec.assign(last_error, asio::error::get_system_category())
157   Вызывает ASIO_ERROR_LOCATION(ec)
158   Возвращает 0
```

<a id="sym-2074430"></a>

## asio::detail::win_iocp_file_service::resize

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_file_service.ipp, строка 162 · function

```
asio::error_code asio::detail::win_iocp_file_service::resize(win_iocp_file_service::implementation_type & impl,uint64_t n,asio::error_code & ec)
```

AST · строки 162–194

```
166 Объявляет — LARGE_INTEGER distance;
167 Записывает в distance.QuadPart значение n
168 Если (::SetFilePointerEx(native_handle(impl), distance, 0, FILE_BEGIN))
170   Объявляет — BOOL result = ::SetEndOfFile(native_handle(impl));
171   Объявляет — DWORD last_error = ::GetLastError();
173   Записывает в distance.QuadPart значение static_cast<LONGLONG>(impl.offset_)
174   Если (!::SetFilePointerEx(native_handle(impl), distance, 0, FILE_BEGIN))
176     Записывает в result значение FALSE
177     Записывает в last_error значение ::GetLastError()
180   Если (result)
181     Вызывает asio::error::clear(ec)
182   Иначе
183     Вызывает ec.assign(last_error, asio::error::get_system_category())
184   Вызывает ASIO_ERROR_LOCATION(ec)
185   Возвращает ec
187 Иначе
189   Объявляет — DWORD last_error = ::GetLastError();
190   Вызывает ec.assign(last_error, asio::error::get_system_category())
191   Вызывает ASIO_ERROR_LOCATION(ec)
192   Возвращает ec
```

<a id="sym-2074431"></a>

## asio::detail::win_iocp_file_service::sync_all

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_file_service.ipp, строка 196 · function

```
asio::error_code asio::detail::win_iocp_file_service::sync_all(win_iocp_file_service::implementation_type & impl,asio::error_code & ec)
```

AST · строки 196–213

```
200 Объявляет — BOOL result = ::FlushFileBuffers(native_handle(impl));
201 Если (result)
203   Вызывает asio::error::clear(ec)
204   Возвращает ec
206 Иначе
208   Объявляет — DWORD last_error = ::GetLastError();
209   Вызывает ec.assign(last_error, asio::error::get_system_category())
210   Вызывает ASIO_ERROR_LOCATION(ec)
211   Возвращает ec
```

<a id="sym-2074432"></a>

## asio::detail::win_iocp_file_service::sync_data

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_file_service.ipp, строка 215 · function

```
asio::error_code asio::detail::win_iocp_file_service::sync_data(win_iocp_file_service::implementation_type & impl,asio::error_code & ec)
```

AST · строки 215–230

```
219 Если (nt_flush_buffers_file_ex_)
221   Объявляет — io_status_block status = {};
222   Если (!nt_flush_buffers_file_ex_(native_handle(impl), flush_flags_file_data_sync_only, 0, 0, &status))
225     Вызывает asio::error::clear(ec)
226     Возвращает ec
229 Возвращает sync_all(impl, ec)
```

<a id="sym-2074433"></a>

## asio::detail::win_iocp_file_service::seek

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_file_service.ipp, строка 232 · function

```
uint64_t asio::detail::win_iocp_file_service::seek(win_iocp_file_service::implementation_type & impl,int64_t offset,file_base::seek_basis whence,asio::error_code & ec)
```

AST · строки 232–270

```
236 Объявляет — DWORD method;
237 Выбор ветви — switch (whence)
239   Ветка file_base::seek_set
240     Записывает в method значение FILE_BEGIN
241     Выходит из ближайшего цикла или switch — break;
242   Ветка file_base::seek_cur
243     Записывает в method значение FILE_BEGIN
244     Записывает в offset значение static_cast<int64_t>(impl.offset_) + offset
245     Выходит из ближайшего цикла или switch — break;
246   Ветка file_base::seek_end
247     Записывает в method значение FILE_END
248     Выходит из ближайшего цикла или switch — break;
249   Ветка default
250     Записывает в ec значение asio::error::invalid_argument
251     Вызывает ASIO_ERROR_LOCATION(ec)
252     Возвращает 0
255 Объявляет — LARGE_INTEGER distance, new_offset;
256 Записывает в distance.QuadPart значение offset
257 Если (::SetFilePointerEx(native_handle(impl), distance, &new_offset, method))
259   Записывает в impl.offset_ значение new_offset.QuadPart
260   Вызывает asio::error::clear(ec)
261   Возвращает impl.offset_
263 Иначе
265   Объявляет — DWORD last_error = ::GetLastError();
266   Вызывает ec.assign(last_error, asio::error::get_system_category())
267   Вызывает ASIO_ERROR_LOCATION(ec)
268   Возвращает 0
```

<a id="sym-2074434"></a>

## asio::detail::win_iocp_handle_service::overlapped_wrapper::overlapped_wrapper

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 34 · function

```
asio::detail::win_iocp_handle_service::overlapped_wrapper::overlapped_wrapper(asio::error_code & ec)
```

AST · строки 34–57

```
36 Записывает в Internal значение 0
37 Записывает в InternalHigh значение 0
38 Записывает в Offset значение 0
39 Записывает в OffsetHigh значение 0
42 Записывает в hEvent значение ::CreateEventW(0, TRUE, FALSE, 0)
43 Если (hEvent)
48   Объявляет — DWORD_PTR tmp = reinterpret_cast<DWORD_PTR>(hEvent);
49   Записывает в hEvent значение reinterpret_cast<HANDLE>(tmp | 1)
51 Иначе
53   Объявляет — DWORD last_error = ::GetLastError();
54   Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
```

<a id="sym-2074435"></a>

## asio::detail::win_iocp_handle_service::overlapped_wrapper::~overlapped_wrapper

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 59 · function

```
asio::detail::win_iocp_handle_service::overlapped_wrapper::~overlapped_wrapper()
```

AST · строки 59–65

```
61 Если (hEvent)
63   Вызывает ::CloseHandle(hEvent)
```

<a id="sym-2074436"></a>

## asio::detail::win_iocp_handle_service::win_iocp_handle_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 68 · function

```
asio::detail::win_iocp_handle_service::win_iocp_handle_service(execution_context & context)
```

AST · строки 68–75

```
69 Инициализирует — : execution_context_service_base<win_iocp_handle_service>(context), iocp_service_(asio::use_service<win_iocp_io_context>(context)), nt_set_info_(0), mutex_(), impl_list_(0)
74 Пустое тело функции.
```

<a id="sym-2074437"></a>

## asio::detail::win_iocp_handle_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 77 · function

```
void asio::detail::win_iocp_handle_service::shutdown()
```

AST · строки 77–87

```
80 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
81 Объявляет — implementation_type* impl = impl_list_;
82 Цикл с условием — while (impl)
84   Вызывает close_for_destruction(*impl)
85   Записывает в impl значение impl->next_
```

<a id="sym-2074438"></a>

## asio::detail::win_iocp_handle_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 89 · function

```
void asio::detail::win_iocp_handle_service::construct(win_iocp_handle_service::implementation_type & impl)
```

AST · строки 89–102

```
92 Записывает в impl.handle_ значение INVALID_HANDLE_VALUE
93 Записывает в impl.safe_cancellation_thread_id_ значение 0
96 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
97 Записывает в impl.next_ значение impl_list_
98 Записывает в impl.prev_ значение 0
99 Если (impl_list_)
100   Записывает в impl_list_->prev_ значение &impl
101 Записывает в impl_list_ значение &impl
```

<a id="sym-2074439"></a>

## asio::detail::win_iocp_handle_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 104 · function

```
void asio::detail::win_iocp_handle_service::move_construct(win_iocp_handle_service::implementation_type & impl,win_iocp_handle_service::implementation_type & other_impl)
```

AST · строки 104–121

```
108 Записывает в impl.handle_ значение other_impl.handle_
109 Записывает в other_impl.handle_ значение INVALID_HANDLE_VALUE
111 Записывает в impl.safe_cancellation_thread_id_ значение other_impl.safe_cancellation_thread_id_
112 Записывает в other_impl.safe_cancellation_thread_id_ значение 0
115 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
116 Записывает в impl.next_ значение impl_list_
117 Записывает в impl.prev_ значение 0
118 Если (impl_list_)
119   Записывает в impl_list_->prev_ значение &impl
120 Записывает в impl_list_ значение &impl
```

<a id="sym-2074440"></a>

## asio::detail::win_iocp_handle_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 123 · function

```
void asio::detail::win_iocp_handle_service::move_assign(win_iocp_handle_service::implementation_type & impl,win_iocp_handle_service & other_service,win_iocp_handle_service::implementation_type & other_impl)
```

AST · строки 123–160

```
128 Вызывает close_for_destruction(impl)
130 Если (this != &other_service)
133   Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
134   Если (impl_list_ == &impl)
135     Записывает в impl_list_ значение impl.next_
136   Если (impl.prev_)
137     Записывает в impl.prev_->next_ значение impl.next_
138   Если (impl.next_)
139     Записывает в impl.next_->prev_ значение impl.prev_
140   Записывает в impl.next_ значение 0
141   Записывает в impl.prev_ значение 0
144 Записывает в impl.handle_ значение other_impl.handle_
145 Записывает в other_impl.handle_ значение INVALID_HANDLE_VALUE
147 Записывает в impl.safe_cancellation_thread_id_ значение other_impl.safe_cancellation_thread_id_
148 Записывает в other_impl.safe_cancellation_thread_id_ значение 0
150 Если (this != &other_service)
153   Объявляет — asio::detail::mutex::scoped_lock lock(other_service.mutex_);
154   Записывает в impl.next_ значение other_service.impl_list_
155   Записывает в impl.prev_ значение 0
156   Если (other_service.impl_list_)
157     Записывает в other_service.impl_list_->prev_ значение &impl
158   Записывает в other_service.impl_list_ значение &impl
```

<a id="sym-2074441"></a>

## asio::detail::win_iocp_handle_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 162 · function

```
void asio::detail::win_iocp_handle_service::destroy(win_iocp_handle_service::implementation_type & impl)
```

AST · строки 162–177

```
165 Вызывает close_for_destruction(impl)
168 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
169 Если (impl_list_ == &impl)
170   Записывает в impl_list_ значение impl.next_
171 Если (impl.prev_)
172   Записывает в impl.prev_->next_ значение impl.next_
173 Если (impl.next_)
174   Записывает в impl.next_->prev_ значение impl.prev_
175 Записывает в impl.next_ значение 0
176 Записывает в impl.prev_ значение 0
```

<a id="sym-2074442"></a>

## asio::detail::win_iocp_handle_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 179 · function

```
asio::error_code asio::detail::win_iocp_handle_service::assign(win_iocp_handle_service::implementation_type & impl,const native_handle_type & handle,asio::error_code & ec)
```

AST · строки 179–199

```
183 Если (is_open(impl))
185   Записывает в ec значение asio::error::already_open
186   Вызывает ASIO_ERROR_LOCATION(ec)
187   Возвращает ec
190 Если (iocp_service_.register_handle(handle, ec))
192   Вызывает ASIO_ERROR_LOCATION(ec)
193   Возвращает ec
196 Записывает в impl.handle_ значение handle
197 Записывает в ec значение asio::error_code()
198 Возвращает ec
```

<a id="sym-2074443"></a>

## asio::detail::win_iocp_handle_service::close

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 201 · function

```
asio::error_code asio::detail::win_iocp_handle_service::close(win_iocp_handle_service::implementation_type & impl,asio::error_code & ec)
```

AST · строки 201–231

```
205 Если (is_open(impl))
207   Вызывает ASIO_HANDLER_OPERATION((iocp_service_.context(), "handle", &impl, reinterpret_cast<uintmax_t>(impl.handle_), "close"))
210   Если (!::CloseHandle(impl.handle_))
212     Объявляет — DWORD last_error = ::GetLastError();
213     Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
216   Иначе
218     Записывает в ec значение asio::error_code()
221   Записывает в impl.handle_ значение INVALID_HANDLE_VALUE
222   Записывает в impl.safe_cancellation_thread_id_ значение 0
224 Иначе
226   Записывает в ec значение asio::error_code()
229 Вызывает ASIO_ERROR_LOCATION(ec)
230 Возвращает ec
```

<a id="sym-2074444"></a>

## asio::detail::win_iocp_handle_service::release

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 233 · function

```
win_iocp_handle_service::native_handle_type asio::detail::win_iocp_handle_service::release(win_iocp_handle_service::implementation_type & impl,asio::error_code & ec)
```

AST · строки 233–268

```
237 Если (!is_open(impl))
238   Возвращает INVALID_HANDLE_VALUE
240 Вызывает cancel(impl, ec)
241 Если (ec)
243   Вызывает ASIO_ERROR_LOCATION(ec)
244   Возвращает INVALID_HANDLE_VALUE
247 Объявляет — nt_set_info_fn fn = get_nt_set_info();
248 Если (fn == 0)
250   Записывает в ec значение asio::error::operation_not_supported
251   Вызывает ASIO_ERROR_LOCATION(ec)
252   Возвращает INVALID_HANDLE_VALUE
255 Объявляет — ULONG_PTR iosb[2] = { 0, 0 };
256 Объявляет — void* info[2] = { 0, 0 };
257 Если (fn(impl.handle_, iosb, &info, sizeof(info), 61 /* FileReplaceCompletionInformation */))
260   Записывает в ec значение asio::error::operation_not_supported
261   Вызывает ASIO_ERROR_LOCATION(ec)
262   Возвращает INVALID_HANDLE_VALUE
265 Объявляет — native_handle_type tmp = impl.handle_;
266 Записывает в impl.handle_ значение INVALID_HANDLE_VALUE
267 Возвращает tmp
```

<a id="sym-2074445"></a>

## asio::detail::win_iocp_handle_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 270 · function

```
asio::error_code asio::detail::win_iocp_handle_service::cancel(win_iocp_handle_service::implementation_type & impl,asio::error_code & ec)
```

AST с фрагментами · строки 270–341

```
274 Если (!is_open(impl))
276   Записывает в ec значение asio::error::bad_descriptor
277   Вызывает ASIO_ERROR_LOCATION(ec)
278   Возвращает ec
281 Вызывает ASIO_HANDLER_OPERATION((iocp_service_.context(), "handle", &impl, reinterpret_cast<uintmax_t>(impl.handle_), "cancel"))
284 Если (FARPROC cancel_io_ex_ptr = ::GetProcAddress( ::GetModuleHandleA("KERNEL32"), "CancelIoEx"))
288   Операция — typedef BOOL (WINAPI* cancel_io_ex_t)(HANDLE, LPOVERLAPPED);
289   Объявляет — cancel_io_ex_t cancel_io_ex = reinterpret_cast<cancel_io_ex_t>( reinterpret_cast<void*>(cancel_io_ex_ptr));
291   Если (!cancel_io_ex(impl.handle_, 0))
293     Объявляет — DWORD last_error = ::GetLastError();
294     Если (last_error == ERROR_NOT_FOUND)
299       Записывает в ec значение asio::error_code()
301     Иначе
303       Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
307   Иначе
309     Записывает в ec значение asio::error_code()
312 Иначе
312   Если (impl.safe_cancellation_thread_id_ == 0)
315     Записывает в ec значение asio::error_code()
317   Иначе
317     Если (impl.safe_cancellation_thread_id_ == ::GetCurrentThreadId())
321       Если (!::CancelIo(impl.handle_))
323         Объявляет — DWORD last_error = ::GetLastError();
324         Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
327       Иначе
329         Записывает в ec значение asio::error_code()
332     Иначе
336       Записывает в ec значение asio::error::operation_not_supported
339 Вызывает ASIO_ERROR_LOCATION(ec)
340 Возвращает ec
```

<a id="sym-2074446"></a>

## asio::detail::win_iocp_handle_service::do_write

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 343 · function

```
size_t asio::detail::win_iocp_handle_service::do_write(win_iocp_handle_service::implementation_type & impl,uint64_t offset,const asio::const_buffer & buffer,asio::error_code & ec)
```

AST · строки 343–400

```
347 Если (!is_open(impl))
349   Записывает в ec значение asio::error::bad_descriptor
350   Вызывает ASIO_ERROR_LOCATION(ec)
351   Возвращает 0
355 Если (buffer.size() == 0)
357   Записывает в ec значение asio::error_code()
358   Возвращает 0
361 Объявляет — overlapped_wrapper overlapped(ec);
362 Если (ec)
364   Вызывает ASIO_ERROR_LOCATION(ec)
365   Возвращает 0
369 Записывает в overlapped.Offset значение offset & 0xFFFFFFFF
370 Записывает в overlapped.OffsetHigh значение (offset >> 32) & 0xFFFFFFFF
371 Объявляет — BOOL ok = ::WriteFile(impl.handle_, buffer.data(), static_cast<DWORD>(buffer.size()), 0, &overlapped);
373 Если (!ok)
375   Объявляет — DWORD last_error = ::GetLastError();
376   Если (last_error != ERROR_IO_PENDING)
378     Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
380     Вызывает ASIO_ERROR_LOCATION(ec)
381     Возвращает 0
386 Объявляет — DWORD bytes_transferred = 0;
387 Записывает в ok значение ::GetOverlappedResult(impl.handle_, &overlapped, &bytes_transferred, TRUE)
389 Если (!ok)
391   Объявляет — DWORD last_error = ::GetLastError();
392   Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
394   Вызывает ASIO_ERROR_LOCATION(ec)
395   Возвращает 0
398 Записывает в ec значение asio::error_code()
399 Возвращает bytes_transferred
```

<a id="sym-2074447"></a>

## asio::detail::win_iocp_handle_service::start_write_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 402 · function

```
void asio::detail::win_iocp_handle_service::start_write_op(win_iocp_handle_service::implementation_type & impl,uint64_t offset,const asio::const_buffer & buffer,operation * op)
```

AST · строки 402–437

```
406 Вызывает update_cancellation_thread_id(impl)
407 Вызывает iocp_service_.work_started()
409 Если (!is_open(impl))
411   Вызывает iocp_service_.on_completion(op, asio::error::bad_descriptor)
413 Иначе
413   Если (buffer.size() == 0)
416     Вызывает iocp_service_.on_completion(op)
418   Иначе
420     Объявляет — DWORD bytes_transferred = 0;
421     Записывает в op->Offset значение offset & 0xFFFFFFFF
422     Записывает в op->OffsetHigh значение (offset >> 32) & 0xFFFFFFFF
423     Объявляет — BOOL ok = ::WriteFile(impl.handle_, buffer.data(), static_cast<DWORD>(buffer.size()), &bytes_transferred, op);
426     Объявляет — DWORD last_error = ::GetLastError();
427     Если (!ok && last_error != ERROR_IO_PENDING && last_error != ERROR_MORE_DATA)
430       Вызывает iocp_service_.on_completion(op, last_error, bytes_transferred)
432     Иначе
434       Вызывает iocp_service_.on_pending(op)
```

<a id="sym-2074448"></a>

## asio::detail::win_iocp_handle_service::do_read

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 439 · function

```
size_t asio::detail::win_iocp_handle_service::do_read(win_iocp_handle_service::implementation_type & impl,uint64_t offset,const asio::mutable_buffer & buffer,asio::error_code & ec)
```

AST · строки 439–510

```
443 Если (!is_open(impl))
445   Записывает в ec значение asio::error::bad_descriptor
446   Вызывает ASIO_ERROR_LOCATION(ec)
447   Возвращает 0
451 Если (buffer.size() == 0)
453   Записывает в ec значение asio::error_code()
454   Возвращает 0
457 Объявляет — overlapped_wrapper overlapped(ec);
458 Если (ec)
460   Вызывает ASIO_ERROR_LOCATION(ec)
461   Возвращает 0
465 Записывает в overlapped.Offset значение offset & 0xFFFFFFFF
466 Записывает в overlapped.OffsetHigh значение (offset >> 32) & 0xFFFFFFFF
467 Объявляет — BOOL ok = ::ReadFile(impl.handle_, buffer.data(), static_cast<DWORD>(buffer.size()), 0, &overlapped);
469 Если (!ok)
471   Объявляет — DWORD last_error = ::GetLastError();
472   Если (last_error != ERROR_IO_PENDING && last_error != ERROR_MORE_DATA)
474     Если (last_error == ERROR_HANDLE_EOF)
476       Записывает в ec значение asio::error::eof
478     Иначе
480       Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
483     Вызывает ASIO_ERROR_LOCATION(ec)
484     Возвращает 0
489 Объявляет — DWORD bytes_transferred = 0;
490 Записывает в ok значение ::GetOverlappedResult(impl.handle_, &overlapped, &bytes_transferred, TRUE)
492 Если (!ok)
494   Объявляет — DWORD last_error = ::GetLastError();
495   Если (last_error == ERROR_HANDLE_EOF)
497     Записывает в ec значение asio::error::eof
499   Иначе
501     Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
504   Вызывает ASIO_ERROR_LOCATION(ec)
505   Возвращает (last_error == ERROR_MORE_DATA) ? bytes_transferred : 0
508 Записывает в ec значение asio::error_code()
509 Возвращает bytes_transferred
```

<a id="sym-2074449"></a>

## asio::detail::win_iocp_handle_service::start_read_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 512 · function

```
void asio::detail::win_iocp_handle_service::start_read_op(win_iocp_handle_service::implementation_type & impl,uint64_t offset,const asio::mutable_buffer & buffer,operation * op)
```

AST · строки 512–547

```
516 Вызывает update_cancellation_thread_id(impl)
517 Вызывает iocp_service_.work_started()
519 Если (!is_open(impl))
521   Вызывает iocp_service_.on_completion(op, asio::error::bad_descriptor)
523 Иначе
523   Если (buffer.size() == 0)
526     Вызывает iocp_service_.on_completion(op)
528   Иначе
530     Объявляет — DWORD bytes_transferred = 0;
531     Записывает в op->Offset значение offset & 0xFFFFFFFF
532     Записывает в op->OffsetHigh значение (offset >> 32) & 0xFFFFFFFF
533     Объявляет — BOOL ok = ::ReadFile(impl.handle_, buffer.data(), static_cast<DWORD>(buffer.size()), &bytes_transferred, op);
536     Объявляет — DWORD last_error = ::GetLastError();
537     Если (!ok && last_error != ERROR_IO_PENDING && last_error != ERROR_MORE_DATA)
540       Вызывает iocp_service_.on_completion(op, last_error, bytes_transferred)
542     Иначе
544       Вызывает iocp_service_.on_pending(op)
```

<a id="sym-2074450"></a>

## asio::detail::win_iocp_handle_service::update_cancellation_thread_id

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 549 · function

```
void asio::detail::win_iocp_handle_service::update_cancellation_thread_id(win_iocp_handle_service::implementation_type & impl)
```

AST · строки 549–556

```
552 Если (impl.safe_cancellation_thread_id_ == 0)
553   Записывает в impl.safe_cancellation_thread_id_ значение ::GetCurrentThreadId()
554 Иначе
554   Если (impl.safe_cancellation_thread_id_ != ::GetCurrentThreadId())
555     Записывает в impl.safe_cancellation_thread_id_ значение ~DWORD(0)
```

<a id="sym-2074451"></a>

## asio::detail::win_iocp_handle_service::close_for_destruction

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 558 · function

```
void asio::detail::win_iocp_handle_service::close_for_destruction(implementation_type & impl)
```

AST · строки 558–569

```
560 Если (is_open(impl))
562   Вызывает ASIO_HANDLER_OPERATION((iocp_service_.context(), "handle", &impl, reinterpret_cast<uintmax_t>(impl.handle_), "close"))
565   Вызывает ::CloseHandle(impl.handle_)
566   Записывает в impl.handle_ значение INVALID_HANDLE_VALUE
567   Записывает в impl.safe_cancellation_thread_id_ значение 0
```

<a id="sym-2074452"></a>

## asio::detail::win_iocp_handle_service::get_nt_set_info

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 572 · function

```
win_iocp_handle_service::nt_set_info_fn asio::detail::win_iocp_handle_service::get_nt_set_info()
```

AST · строки 572–587

```
574 Объявляет — void* ptr = interlocked_compare_exchange_pointer(&nt_set_info_, 0, 0);
575 Если (!ptr)
577   Если (HMODULE h = ::GetModuleHandleA("NTDLL.DLL"))
578     Записывает в ptr значение reinterpret_cast<void*>(GetProcAddress(h, "NtSetInformationFile"))
583   Вызывает interlocked_exchange_pointer(&nt_set_info_, ptr ? ptr : this)
586 Возвращает reinterpret_cast<nt_set_info_fn>(ptr == this ? 0 : ptr)
```

<a id="sym-2074453"></a>

## asio::detail::win_iocp_handle_service::interlocked_compare_exchange_pointer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 589 · function

```
void * asio::detail::win_iocp_handle_service::interlocked_compare_exchange_pointer(void ** dest,void * exch,void * cmp)
```

AST · строки 589–599

```
592 Ветка препроцессора — #if defined(_M_IX86)
593   Возвращает reinterpret_cast<void*>(InterlockedCompareExchange( reinterpret_cast<PLONG>(dest), reinterpret_cast<LONG>(exch), reinterpret_cast<LONG>(cmp)))
596   Ветка препроцессора — #else
597     Возвращает InterlockedCompareExchangePointer(dest, exch, cmp)
```

<a id="sym-2074454"></a>

## asio::detail::win_iocp_handle_service::interlocked_exchange_pointer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_handle_service.ipp, строка 601 · function

```
void * asio::detail::win_iocp_handle_service::interlocked_exchange_pointer(void ** dest,void * val)
```

AST · строки 601–610

```
604 Ветка препроцессора — #if defined(_M_IX86)
605   Возвращает reinterpret_cast<void*>(InterlockedExchange( reinterpret_cast<PLONG>(dest), reinterpret_cast<LONG>(val)))
607   Ветка препроцессора — #else
608     Возвращает InterlockedExchangePointer(dest, val)
```

<a id="sym-2074455"></a>

## asio::detail::win_iocp_io_context::add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.hpp, строка 33 · function

```
void asio::detail::win_iocp_io_context::add_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_add_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 33–37

```
36 Вызывает do_add_timer_queue(queue)
```

<a id="sym-2074456"></a>

## asio::detail::win_iocp_io_context::remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.hpp, строка 40 · function

```
void asio::detail::win_iocp_io_context::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_remove_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 40–44

```
43 Вызывает do_remove_timer_queue(queue)
```

<a id="sym-2074457"></a>

## asio::detail::win_iocp_io_context::schedule_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.hpp, строка 47 · function

```
void asio::detail::win_iocp_io_context::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

AST · строки 47–64

```
52 Если (::InterlockedExchangeAdd(&shutdown_, 0) != 0)
54   Вызывает post_immediate_completion(op, false)
55   Завершает вызов без значения
58 Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
60 Объявляет — bool earliest = queue.enqueue_timer(time, timer, op);
61 Вызывает work_started()
62 Если (earliest)
63   Вызывает update_timeout()
```

<a id="sym-2074458"></a>

## asio::detail::win_iocp_io_context::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.hpp, строка 67 · function

```
std::size_t asio::detail::win_iocp_io_context::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled)
```

AST · строки 67–81

```
72 Если (::InterlockedExchangeAdd(&shutdown_, 0) != 0)
73   Возвращает 0
75 Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
76 Объявляет — op_queue<win_iocp_operation> ops;
77 Объявляет — std::size_t n = queue.cancel_timer(timer, ops, max_cancelled);
78 Вызывает lock.unlock()
79 Вызывает post_deferred_completions(ops)
80 Возвращает n
```

<a id="sym-2074459"></a>

## asio::detail::win_iocp_io_context::cancel_timer_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.hpp, строка 84 · function

```
void asio::detail::win_iocp_io_context::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

AST · строки 84–97

```
89 Если (::InterlockedExchangeAdd(&shutdown_, 0) != 0)
90   Завершает вызов без значения
92 Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
93 Объявляет — op_queue<win_iocp_operation> ops;
94 Вызывает queue.cancel_timer_by_key(timer, ops, cancellation_key)
95 Вызывает lock.unlock()
96 Вызывает post_deferred_completions(ops)
```

<a id="sym-2074460"></a>

## asio::detail::win_iocp_io_context::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.hpp, строка 100 · function

```
void asio::detail::win_iocp_io_context::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & to,typename timer_queue<Time_Traits>::per_timer_data & from)
```

AST · строки 100–110

```
104 Объявляет — asio::detail::mutex::scoped_lock lock(dispatch_mutex_);
105 Объявляет — op_queue<operation> ops;
106 Вызывает queue.cancel_timer(to, ops)
107 Вызывает queue.move_timer(to, from)
108 Вызывает lock.unlock()
109 Вызывает post_deferred_completions(ops)
```

<a id="sym-2074461"></a>

## asio::detail::win_iocp_io_context::thread_function::thread_function

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 37 · function

```
asio::detail::win_iocp_io_context::thread_function::thread_function(win_iocp_io_context * s)
```

AST · строки 37–40

```
38 Инициализирует — : this_(s)
39 Пустое тело функции.
```

<a id="sym-2074462"></a>

## asio::detail::win_iocp_io_context::thread_function::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 42 · function

```
void asio::detail::win_iocp_io_context::thread_function::operator ()()
```

AST · строки 42–46

```
44 Объявляет — asio::error_code ec;
45 Вызывает this_->run(ec)
```

<a id="sym-2074463"></a>

## asio::detail::win_iocp_io_context::work_finished_on_block_exit::~work_finished_on_block_exit

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 53 · function

```
asio::detail::win_iocp_io_context::work_finished_on_block_exit::~work_finished_on_block_exit()
```

Передаёт управление io_context_->work_finished без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает io_context_->work_finished()
```

<a id="sym-2074464"></a>

## asio::detail::win_iocp_io_context::timer_thread_function::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 63 · function

```
void asio::detail::win_iocp_io_context::timer_thread_function::operator ()()
```

AST · строки 63–75

```
65 Цикл с условием — while (::InterlockedExchangeAdd(&io_context_->shutdown_, 0) == 0)
67   Если (::WaitForSingleObject(io_context_->waitable_timer_.handle, INFINITE) == WAIT_OBJECT_0)
70     Вызывает ::InterlockedExchange(&io_context_->dispatch_required_, 1)
71     Вызывает ::PostQueuedCompletionStatus(io_context_->iocp_.handle, 0, wake_for_dispatch, 0)
```

<a id="sym-2074465"></a>

## asio::detail::win_iocp_io_context::win_iocp_io_context

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 80 · function

```
asio::detail::win_iocp_io_context::win_iocp_io_context(asio::execution_context & ctx,int concurrency_hint,bool own_thread)
```

AST · строки 80–109

```
82 Инициализирует — : execution_context_service_base<win_iocp_io_context>(ctx), iocp_(), outstanding_work_(0), stopped_(0), stop_event_posted_(0), shutdown_(0), gqcs_timeout_(get_gqcs_timeout()), dispatch_required_(0), concurrency_hint_(concurrency_hint)
92 Операция — ASIO_HANDLER_TRACKING_INIT
94 Записывает в iocp_.handle значение ::CreateIoCompletionPort(INVALID_HANDLE_VALUE, 0, 0, static_cast<DWORD>(concurrency_hint >= 0 ? concurrency_hint : DWORD(~0)))
96 Если (!iocp_.handle)
98   Объявляет — DWORD last_error = ::GetLastError();
99   Объявляет — asio::error_code ec(last_error, asio::error::get_system_category());
101   Вызывает asio::detail::throw_error(ec, "iocp")
104 Если (own_thread)
106   Вызывает ::InterlockedIncrement(&outstanding_work_)
107   Вызывает thread_.reset(new asio::detail::thread(thread_function(this)))
```

<a id="sym-2074466"></a>

## asio::detail::win_iocp_io_context::~win_iocp_io_context

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 111 · function

```
asio::detail::win_iocp_io_context::~win_iocp_io_context()
```

AST · строки 111–119

```
113 Если (thread_.get())
115   Вызывает stop()
116   Вызывает thread_->join()
117   Вызывает thread_.reset()
```

<a id="sym-2074467"></a>

## asio::detail::win_iocp_io_context::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 121 · function

```
void asio::detail::win_iocp_io_context::shutdown()
```

AST · строки 121–174

```
123 Вызывает ::InterlockedExchange(&shutdown_, 1)
125 Если (timer_thread_.get())
127   Объявляет — LARGE_INTEGER timeout;
128   Записывает в timeout.QuadPart значение 1
129   Вызывает ::SetWaitableTimer(waitable_timer_.handle, &timeout, 1, 0, 0, FALSE)
132 Если (thread_.get())
134   Вызывает stop()
135   Вызывает thread_->join()
136   Вызывает thread_.reset()
137   Вызывает ::InterlockedDecrement(&outstanding_work_)
140 Цикл с условием — while (::InterlockedExchangeAdd(&outstanding_work_, 0) > 0)
142   Объявляет — op_queue<win_iocp_operation> ops;
143   Вызывает timer_queues_.get_all_timers(ops)
144   Вызывает ops.push(completed_ops_)
145   Если (!ops.empty())
147     Цикл с условием — while (win_iocp_operation* op = ops.front())
149       Вызывает ops.pop()
150       Вызывает ::InterlockedDecrement(&outstanding_work_)
151       Вызывает op->destroy()
154   Иначе
156     Объявляет — DWORD bytes_transferred = 0;
157     Объявляет — dword_ptr_t completion_key = 0;
158     Объявляет — LPOVERLAPPED overlapped = 0;
159     Вызывает ::GetQueuedCompletionStatus(iocp_.handle, &bytes_transferred, &completion_key, &overlapped, gqcs_timeout_)
161     Если (overlapped)
163       Вызывает ::InterlockedDecrement(&outstanding_work_)
164       Вызывает static_cast<win_iocp_operation*>(overlapped)->destroy()
169 Если (timer_thread_.get())
171   Вызывает timer_thread_->join()
172   Вызывает timer_thread_.reset()
```

<a id="sym-2074468"></a>

## asio::detail::win_iocp_io_context::register_handle

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 176 · function

```
asio::error_code asio::detail::win_iocp_io_context::register_handle(HANDLE handle,asio::error_code & ec)
```

AST · строки 176–190

```
179 Если (::CreateIoCompletionPort(handle, iocp_.handle, 0, 0) == 0)
181   Объявляет — DWORD last_error = ::GetLastError();
182   Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
185 Иначе
187   Записывает в ec значение asio::error_code()
189 Возвращает ec
```

<a id="sym-2074469"></a>

## asio::detail::win_iocp_io_context::run

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 192 · function

```
size_t asio::detail::win_iocp_io_context::run(asio::error_code & ec)
```

AST · строки 192–209

```
194 Если (::InterlockedExchangeAdd(&outstanding_work_, 0) == 0)
196   Вызывает stop()
197   Записывает в ec значение asio::error_code()
198   Возвращает 0
201 Объявляет — win_iocp_thread_info this_thread;
202 Объявляет — thread_call_stack::context ctx(this, this_thread);
204 Объявляет — size_t n = 0;
205 Цикл с условием — while (do_one(INFINITE, this_thread, ec))
206   Если (n != (std::numeric_limits<size_t>::max)())
207     Операция — ++n
208 Возвращает n
```

<a id="sym-2074470"></a>

## asio::detail::win_iocp_io_context::run_one

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 211 · function

```
size_t asio::detail::win_iocp_io_context::run_one(asio::error_code & ec)
```

AST · строки 211–224

```
213 Если (::InterlockedExchangeAdd(&outstanding_work_, 0) == 0)
215   Вызывает stop()
216   Записывает в ec значение asio::error_code()
217   Возвращает 0
220 Объявляет — win_iocp_thread_info this_thread;
221 Объявляет — thread_call_stack::context ctx(this, this_thread);
223 Возвращает do_one(INFINITE, this_thread, ec)
```

<a id="sym-2074471"></a>

## asio::detail::win_iocp_io_context::wait_one

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 226 · function

```
size_t asio::detail::win_iocp_io_context::wait_one(long usec,asio::error_code & ec)
```

AST · строки 226–239

```
228 Если (::InterlockedExchangeAdd(&outstanding_work_, 0) == 0)
230   Вызывает stop()
231   Записывает в ec значение asio::error_code()
232   Возвращает 0
235 Объявляет — win_iocp_thread_info this_thread;
236 Объявляет — thread_call_stack::context ctx(this, this_thread);
238 Возвращает do_one(usec < 0 ? INFINITE : ((usec - 1) / 1000 + 1), this_thread, ec)
```

<a id="sym-2074472"></a>

## asio::detail::win_iocp_io_context::poll

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 241 · function

```
size_t asio::detail::win_iocp_io_context::poll(asio::error_code & ec)
```

AST · строки 241–258

```
243 Если (::InterlockedExchangeAdd(&outstanding_work_, 0) == 0)
245   Вызывает stop()
246   Записывает в ec значение asio::error_code()
247   Возвращает 0
250 Объявляет — win_iocp_thread_info this_thread;
251 Объявляет — thread_call_stack::context ctx(this, this_thread);
253 Объявляет — size_t n = 0;
254 Цикл с условием — while (do_one(0, this_thread, ec))
255   Если (n != (std::numeric_limits<size_t>::max)())
256     Операция — ++n
257 Возвращает n
```

<a id="sym-2074473"></a>

## asio::detail::win_iocp_io_context::poll_one

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 260 · function

```
size_t asio::detail::win_iocp_io_context::poll_one(asio::error_code & ec)
```

AST · строки 260–273

```
262 Если (::InterlockedExchangeAdd(&outstanding_work_, 0) == 0)
264   Вызывает stop()
265   Записывает в ec значение asio::error_code()
266   Возвращает 0
269 Объявляет — win_iocp_thread_info this_thread;
270 Объявляет — thread_call_stack::context ctx(this, this_thread);
272 Возвращает do_one(0, this_thread, ec)
```

<a id="sym-2074474"></a>

## asio::detail::win_iocp_io_context::stop

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 275 · function

```
void asio::detail::win_iocp_io_context::stop()
```

AST · строки 275–290

```
277 Если (::InterlockedExchange(&stopped_, 1) == 0)
279   Если (::InterlockedExchange(&stop_event_posted_, 1) == 0)
281     Если (!::PostQueuedCompletionStatus(iocp_.handle, 0, 0, 0))
283       Объявляет — DWORD last_error = ::GetLastError();
284       Объявляет — asio::error_code ec(last_error, asio::error::get_system_category());
286       Вызывает asio::detail::throw_error(ec, "pqcs")
```

<a id="sym-2074475"></a>

## asio::detail::win_iocp_io_context::can_dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 292 · function

```
bool asio::detail::win_iocp_io_context::can_dispatch()
```

AST · строки 292–295

```
294 Возвращает thread_call_stack::contains(this) != 0
```

<a id="sym-2074476"></a>

## asio::detail::win_iocp_io_context::capture_current_exception

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 297 · function

```
void asio::detail::win_iocp_io_context::capture_current_exception()
```

AST · строки 297–301

```
299 Если (thread_info_base* this_thread = thread_call_stack::contains(this))
300   Вызывает this_thread->capture_current_exception()
```

<a id="sym-2074477"></a>

## asio::detail::win_iocp_io_context::post_deferred_completion

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 303 · function

```
void asio::detail::win_iocp_io_context::post_deferred_completion(win_iocp_operation * op)
```

AST · строки 303–316

```
306 Записывает в op->ready_ значение 1
309 Если (!::PostQueuedCompletionStatus(iocp_.handle, 0, 0, op))
312   Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
313   Вызывает completed_ops_.push(op)
314   Вызывает ::InterlockedExchange(&dispatch_required_, 1)
```

<a id="sym-2074478"></a>

## asio::detail::win_iocp_io_context::post_deferred_completions

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 318 · function

```
void asio::detail::win_iocp_io_context::post_deferred_completions(op_queue<win_iocp_operation> & ops)
```

AST · строки 318–338

```
321 Цикл с условием — while (win_iocp_operation* op = ops.front())
323   Вызывает ops.pop()
326   Записывает в op->ready_ значение 1
329   Если (!::PostQueuedCompletionStatus(iocp_.handle, 0, 0, op))
332     Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
333     Вызывает completed_ops_.push(op)
334     Вызывает completed_ops_.push(ops)
335     Вызывает ::InterlockedExchange(&dispatch_required_, 1)
```

<a id="sym-2074479"></a>

## asio::detail::win_iocp_io_context::abandon_operations

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 340 · function

```
void asio::detail::win_iocp_io_context::abandon_operations(op_queue<win_iocp_operation> & ops)
```

AST · строки 340–349

```
343 Цикл с условием — while (win_iocp_operation* op = ops.front())
345   Вызывает ops.pop()
346   Вызывает ::InterlockedDecrement(&outstanding_work_)
347   Вызывает op->destroy()
```

<a id="sym-2074480"></a>

## asio::detail::win_iocp_io_context::on_pending

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 351 · function

```
void asio::detail::win_iocp_io_context::on_pending(win_iocp_operation * op)
```

AST · строки 351–365

```
353 Если (::InterlockedCompareExchange(&op->ready_, 1, 0) == 1)
356   Если (!::PostQueuedCompletionStatus(iocp_.handle, 0, overlapped_contains_result, op))
360     Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
361     Вызывает completed_ops_.push(op)
362     Вызывает ::InterlockedExchange(&dispatch_required_, 1)
```

<a id="sym-2074481"></a>

## asio::detail::win_iocp_io_context::on_completion

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 367 · function

```
void asio::detail::win_iocp_io_context::on_completion(win_iocp_operation * op,DWORD last_error,DWORD bytes_transferred)
```

AST · строки 367–388

```
371 Записывает в op->ready_ значение 1
374 Записывает в op->Internal значение reinterpret_cast<ulong_ptr_t>( &asio::error::get_system_category())
376 Записывает в op->Offset значение last_error
377 Записывает в op->OffsetHigh значение bytes_transferred
380 Если (!::PostQueuedCompletionStatus(iocp_.handle, 0, overlapped_contains_result, op))
384   Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
385   Вызывает completed_ops_.push(op)
386   Вызывает ::InterlockedExchange(&dispatch_required_, 1)
```

<a id="sym-2074482"></a>

## asio::detail::win_iocp_io_context::on_completion

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 390 · function

```
void asio::detail::win_iocp_io_context::on_completion(win_iocp_operation * op,const asio::error_code & ec,DWORD bytes_transferred)
```

AST · строки 390–410

```
394 Записывает в op->ready_ значение 1
397 Записывает в op->Internal значение reinterpret_cast<ulong_ptr_t>(&ec.category())
398 Записывает в op->Offset значение ec.value()
399 Записывает в op->OffsetHigh значение bytes_transferred
402 Если (!::PostQueuedCompletionStatus(iocp_.handle, 0, overlapped_contains_result, op))
406   Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
407   Вызывает completed_ops_.push(op)
408   Вызывает ::InterlockedExchange(&dispatch_required_, 1)
```

<a id="sym-2074483"></a>

## asio::detail::win_iocp_io_context::do_one

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 412 · function

```
size_t asio::detail::win_iocp_io_context::do_one(DWORD msec,win_iocp_thread_info & this_thread,asio::error_code & ec)
```

AST · строки 412–528

```
415 Цикл — for (;;)
418   Если (::InterlockedCompareExchange(&dispatch_required_, 0, 1) == 1)
420     Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
423     Объявляет — op_queue<win_iocp_operation> ops;
424     Вызывает ops.push(completed_ops_)
425     Вызывает timer_queues_.get_ready_timers(ops)
426     Вызывает post_deferred_completions(ops)
427     Вызывает update_timeout()
431   Объявляет — DWORD bytes_transferred = 0;
432   Объявляет — dword_ptr_t completion_key = 0;
433   Объявляет — LPOVERLAPPED overlapped = 0;
434   Вызывает ::SetLastError(0)
435   Объявляет — BOOL ok = ::GetQueuedCompletionStatus(iocp_.handle, &bytes_transferred, &completion_key, &overlapped, msec < gqcs_timeout_ ? msec : gqcs_timeout_);
438   Объявляет — DWORD last_error = ::GetLastError();
440   Если (overlapped)
442     Объявляет — win_iocp_operation* op = static_cast<win_iocp_operation*>(overlapped);
443     Объявляет — asio::error_code result_ec(last_error, asio::error::get_system_category());
448     Если (completion_key == overlapped_contains_result)
450       Записывает в result_ec значение asio::error_code(static_cast<int>(op->Offset), *reinterpret_cast<asio::error_category*>(op->Internal))
452       Записывает в bytes_transferred значение op->OffsetHigh
457     Иначе
459       Записывает в op->Internal значение reinterpret_cast<ulong_ptr_t>(&result_ec.category())
460       Записывает в op->Offset значение result_ec.value()
461       Записывает в op->OffsetHigh значение bytes_transferred
468     Если (::InterlockedCompareExchange(&op->ready_, 1, 0) == 1)
471       Объявляет — work_finished_on_block_exit on_exit = { this };
472       Операция — (void)on_exit
474       Вызывает op->complete(this, result_ec, bytes_transferred)
475       Вызывает this_thread.rethrow_pending_exception()
476       Записывает в ec значение asio::error_code()
477       Возвращает 1
480   Иначе
480     Если (!ok)
482       Если (last_error != WAIT_TIMEOUT)
484         Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
486         Возвращает 0
491       Если (msec == INFINITE)
492         Переходит к следующей итерации — continue;
494       Записывает в ec значение asio::error_code()
495       Возвращает 0
497     Иначе
497       Если (completion_key == wake_for_dispatch)
502       Иначе
505         Вызывает ::InterlockedExchange(&stop_event_posted_, 0)
509         Если (::InterlockedExchangeAdd(&stopped_, 0) != 0)
512           Если (::InterlockedExchange(&stop_event_posted_, 1) == 0)
514             Если (!::PostQueuedCompletionStatus(iocp_.handle, 0, 0, 0))
516               Записывает в last_error значение ::GetLastError()
517               Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
519               Возвращает 0
523           Записывает в ec значение asio::error_code()
524           Возвращает 0
```

<a id="sym-2074484"></a>

## asio::detail::win_iocp_io_context::get_gqcs_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 530 · function

```
DWORD asio::detail::win_iocp_io_context::get_gqcs_timeout()
```

AST · строки 530–548

```
532 Ветка препроцессора — #if !defined(_WIN32_WINNT) || (_WIN32_WINNT < 0x0600)
533   Объявляет — OSVERSIONINFOEX osvi;
534   Вызывает ZeroMemory(&osvi, sizeof(osvi))
535   Записывает в osvi.dwOSVersionInfoSize значение sizeof(osvi)
536   Записывает в osvi.dwMajorVersion значение 6ul
538   Объявляет — const uint64_t condition_mask = ::VerSetConditionMask( 0, VER_MAJORVERSION, VER_GREATER_EQUAL);
541   Если (!!::VerifyVersionInfo(&osvi, VER_MAJORVERSION, condition_mask))
542     Возвращает INFINITE
544   Возвращает default_gqcs_timeout
545   Ветка препроцессора — #else // !defined(_WIN32_WINNT) || (_WIN32_WINNT < 0x0600)
546     Возвращает INFINITE
```

<a id="sym-2074485"></a>

## asio::detail::win_iocp_io_context::do_add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 550 · function

```
void asio::detail::win_iocp_io_context::do_add_timer_queue(timer_queue_base & queue)
```

AST · строки 550–579

```
552 Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
554 Вызывает timer_queues_.insert(&queue)
556 Если (!waitable_timer_.handle)
558   Записывает в waitable_timer_.handle значение ::CreateWaitableTimer(0, FALSE, 0)
559   Если (waitable_timer_.handle == 0)
561     Объявляет — DWORD last_error = ::GetLastError();
562     Объявляет — asio::error_code ec(last_error, asio::error::get_system_category());
564     Вызывает asio::detail::throw_error(ec, "timer")
567   Объявляет — LARGE_INTEGER timeout;
568   Записывает в timeout.QuadPart значение -max_timeout_usec
569   Обновляет timeout.QuadPart операцией *= с 10
570   Вызывает ::SetWaitableTimer(waitable_timer_.handle, &timeout, max_timeout_msec, 0, 0, FALSE)
574 Если (!timer_thread_.get())
576   Объявляет — timer_thread_function thread_function = { this };
577   Вызывает timer_thread_.reset(new thread(thread_function, 65536))
```

<a id="sym-2074486"></a>

## asio::detail::win_iocp_io_context::do_remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 581 · function

```
void asio::detail::win_iocp_io_context::do_remove_timer_queue(timer_queue_base & queue)
```

AST · строки 581–586

```
583 Объявляет — mutex::scoped_lock lock(dispatch_mutex_);
585 Вызывает timer_queues_.erase(&queue)
```

<a id="sym-2074487"></a>

## asio::detail::win_iocp_io_context::update_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_io_context.ipp, строка 588 · function

```
void asio::detail::win_iocp_io_context::update_timeout()
```

AST · строки 588–605

```
590 Если (timer_thread_.get())
595   Объявляет — long timeout_usec = timer_queues_.wait_duration_usec(max_timeout_usec);
596   Если (timeout_usec < max_timeout_usec)
598     Объявляет — LARGE_INTEGER timeout;
599     Записывает в timeout.QuadPart значение -timeout_usec
600     Обновляет timeout.QuadPart операцией *= с 10
601     Вызывает ::SetWaitableTimer(waitable_timer_.handle, &timeout, max_timeout_msec, 0, 0, FALSE)
```

<a id="sym-2074488"></a>

## asio::detail::win_iocp_serial_port_service::win_iocp_serial_port_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_serial_port_service.ipp, строка 31 · function

```
asio::detail::win_iocp_serial_port_service::win_iocp_serial_port_service(execution_context & context)
```

AST · строки 31–36

```
33 Инициализирует — : execution_context_service_base<win_iocp_serial_port_service>(context), handle_service_(context)
35 Пустое тело функции.
```

<a id="sym-2074489"></a>

## asio::detail::win_iocp_serial_port_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_serial_port_service.ipp, строка 38 · function

```
void asio::detail::win_iocp_serial_port_service::shutdown()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-2074490"></a>

## asio::detail::win_iocp_serial_port_service::open

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_serial_port_service.ipp, строка 42 · function

```
asio::error_code asio::detail::win_iocp_serial_port_service::open(win_iocp_serial_port_service::implementation_type & impl,const std::string & device,asio::error_code & ec)
```

AST · строки 42–134

```
46 Если (is_open(impl))
48   Записывает в ec значение asio::error::already_open
49   Вызывает ASIO_ERROR_LOCATION(ec)
50   Возвращает ec
54 Объявляет — std::string name = (device[0] == '\\') ? device : "\\\\.\\" + device;
57 Объявляет — ::HANDLE handle = ::CreateFileA(name.c_str(), GENERIC_READ | GENERIC_WRITE, 0, 0, OPEN_EXISTING, FILE_FLAG_OVERLAPPED, 0);
60 Если (handle == INVALID_HANDLE_VALUE)
62   Объявляет — DWORD last_error = ::GetLastError();
63   Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
65   Вызывает ASIO_ERROR_LOCATION(ec)
66   Возвращает ec
70 Объявляет — using namespace std;
71 Объявляет — ::DCB dcb;
72 Вызывает memset(&dcb, 0, sizeof(DCB))
73 Записывает в dcb.DCBlength значение sizeof(DCB)
74 Если (!::GetCommState(handle, &dcb))
76   Объявляет — DWORD last_error = ::GetLastError();
77   Вызывает ::CloseHandle(handle)
78   Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
80   Вызывает ASIO_ERROR_LOCATION(ec)
81   Возвращает ec
86 Записывает в dcb.fBinary значение TRUE
87 Записывает в dcb.fNull значение FALSE
88 Записывает в dcb.fAbortOnError значение FALSE
89 Записывает в dcb.BaudRate значение CBR_9600
90 Записывает в dcb.ByteSize значение 8
91 Записывает в dcb.fOutxCtsFlow значение FALSE
92 Записывает в dcb.fOutxDsrFlow значение FALSE
93 Записывает в dcb.fDtrControl значение DTR_CONTROL_DISABLE
94 Записывает в dcb.fDsrSensitivity значение FALSE
95 Записывает в dcb.fOutX значение FALSE
96 Записывает в dcb.fInX значение FALSE
97 Записывает в dcb.fRtsControl значение RTS_CONTROL_DISABLE
98 Записывает в dcb.fParity значение FALSE
99 Записывает в dcb.Parity значение NOPARITY
100 Записывает в dcb.StopBits значение ONESTOPBIT
101 Если (!::SetCommState(handle, &dcb))
103   Объявляет — DWORD last_error = ::GetLastError();
104   Вызывает ::CloseHandle(handle)
105   Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
107   Вызывает ASIO_ERROR_LOCATION(ec)
108   Возвращает ec
114 Объявляет — ::COMMTIMEOUTS timeouts;
115 Записывает в timeouts.ReadIntervalTimeout значение 1
116 Записывает в timeouts.ReadTotalTimeoutMultiplier значение 0
117 Записывает в timeouts.ReadTotalTimeoutConstant значение 0
118 Записывает в timeouts.WriteTotalTimeoutMultiplier значение 0
119 Записывает в timeouts.WriteTotalTimeoutConstant значение 0
120 Если (!::SetCommTimeouts(handle, &timeouts))
122   Объявляет — DWORD last_error = ::GetLastError();
123   Вызывает ::CloseHandle(handle)
124   Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
126   Вызывает ASIO_ERROR_LOCATION(ec)
127   Возвращает ec
131 Если (handle_service_.assign(impl, handle, ec))
132   Вызывает ::CloseHandle(handle)
133 Возвращает ec
```

<a id="sym-2074491"></a>

## asio::detail::win_iocp_serial_port_service::do_set_option

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_serial_port_service.ipp, строка 136 · function

```
asio::error_code asio::detail::win_iocp_serial_port_service::do_set_option(win_iocp_serial_port_service::implementation_type & impl,win_iocp_serial_port_service::store_function_type store,const void * option,asio::error_code & ec)
```

AST · строки 136–169

```
141 Объявляет — using namespace std;
143 Объявляет — ::DCB dcb;
144 Вызывает memset(&dcb, 0, sizeof(DCB))
145 Записывает в dcb.DCBlength значение sizeof(DCB)
146 Если (!::GetCommState(handle_service_.native_handle(impl), &dcb))
148   Объявляет — DWORD last_error = ::GetLastError();
149   Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
151   Вызывает ASIO_ERROR_LOCATION(ec)
152   Возвращает ec
155 Если (store(option, dcb, ec))
156   Возвращает ec
158 Если (!::SetCommState(handle_service_.native_handle(impl), &dcb))
160   Объявляет — DWORD last_error = ::GetLastError();
161   Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
163   Вызывает ASIO_ERROR_LOCATION(ec)
164   Возвращает ec
167 Записывает в ec значение asio::error_code()
168 Возвращает ec
```

<a id="sym-2074492"></a>

## asio::detail::win_iocp_serial_port_service::do_get_option

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_serial_port_service.ipp, строка 171 · function

```
asio::error_code asio::detail::win_iocp_serial_port_service::do_get_option(const win_iocp_serial_port_service::implementation_type & impl,win_iocp_serial_port_service::load_function_type load,void * option,asio::error_code & ec) const
```

AST · строки 171–191

```
176 Объявляет — using namespace std;
178 Объявляет — ::DCB dcb;
179 Вызывает memset(&dcb, 0, sizeof(DCB))
180 Записывает в dcb.DCBlength значение sizeof(DCB)
181 Если (!::GetCommState(handle_service_.native_handle(impl), &dcb))
183   Объявляет — DWORD last_error = ::GetLastError();
184   Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
186   Вызывает ASIO_ERROR_LOCATION(ec)
187   Возвращает ec
190 Возвращает load(option, dcb, ec)
```

<a id="sym-2074493"></a>

## asio::detail::win_iocp_socket_service_base::win_iocp_socket_service_base

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 29 · function

```
asio::detail::win_iocp_socket_service_base::win_iocp_socket_service_base(execution_context & context)
```

AST · строки 29–39

```
31 Инициализирует — : context_(context), iocp_service_(use_service<win_iocp_io_context>(context)), reactor_(0), connect_ex_(0), nt_set_info_(0), mutex_(), impl_list_(0)
38 Пустое тело функции.
```

<a id="sym-2074494"></a>

## asio::detail::win_iocp_socket_service_base::base_shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 41 · function

```
void asio::detail::win_iocp_socket_service_base::base_shutdown()
```

AST · строки 41–51

```
44 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
45 Объявляет — base_implementation_type* impl = impl_list_;
46 Цикл с условием — while (impl)
48   Вызывает close_for_destruction(*impl)
49   Записывает в impl значение impl->next_
```

<a id="sym-2074495"></a>

## asio::detail::win_iocp_socket_service_base::construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 53 · function

```
void asio::detail::win_iocp_socket_service_base::construct(win_iocp_socket_service_base::base_implementation_type & impl)
```

AST · строки 53–70

```
56 Записывает в impl.socket_ значение invalid_socket
57 Записывает в impl.state_ значение 0
58 Вызывает impl.cancel_token_.reset()
59 Ветка препроцессора — #if defined(ASIO_ENABLE_CANCELIO)
60   Записывает в impl.safe_cancellation_thread_id_ значение 0
64 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
65 Записывает в impl.next_ значение impl_list_
66 Записывает в impl.prev_ значение 0
67 Если (impl_list_)
68   Записывает в impl_list_->prev_ значение &impl
69 Записывает в impl_list_ значение &impl
```

<a id="sym-2074496"></a>

## asio::detail::win_iocp_socket_service_base::base_move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 72 · function

```
void asio::detail::win_iocp_socket_service_base::base_move_construct(win_iocp_socket_service_base::base_implementation_type & impl,win_iocp_socket_service_base::base_implementation_type & other_impl)
```

AST · строки 72–98

```
77 Записывает в impl.socket_ значение other_impl.socket_
78 Записывает в other_impl.socket_ значение invalid_socket
80 Записывает в impl.state_ значение other_impl.state_
81 Записывает в other_impl.state_ значение 0
83 Записывает в impl.cancel_token_ значение other_impl.cancel_token_
84 Вызывает other_impl.cancel_token_.reset()
86 Ветка препроцессора — #if defined(ASIO_ENABLE_CANCELIO)
87   Записывает в impl.safe_cancellation_thread_id_ значение other_impl.safe_cancellation_thread_id_
88   Записывает в other_impl.safe_cancellation_thread_id_ значение 0
92 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
93 Записывает в impl.next_ значение impl_list_
94 Записывает в impl.prev_ значение 0
95 Если (impl_list_)
96   Записывает в impl_list_->prev_ значение &impl
97 Записывает в impl_list_ значение &impl
```

<a id="sym-2074497"></a>

## asio::detail::win_iocp_socket_service_base::base_move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 100 · function

```
void asio::detail::win_iocp_socket_service_base::base_move_assign(win_iocp_socket_service_base::base_implementation_type & impl,win_iocp_socket_service_base & other_service,win_iocp_socket_service_base::base_implementation_type & other_impl)
```

AST · строки 100–145

```
105 Вызывает close_for_destruction(impl)
107 Если (this != &other_service)
110   Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
111   Если (impl_list_ == &impl)
112     Записывает в impl_list_ значение impl.next_
113   Если (impl.prev_)
114     Записывает в impl.prev_->next_ значение impl.next_
115   Если (impl.next_)
116     Записывает в impl.next_->prev_ значение impl.prev_
117   Записывает в impl.next_ значение 0
118   Записывает в impl.prev_ значение 0
121 Записывает в impl.socket_ значение other_impl.socket_
122 Записывает в other_impl.socket_ значение invalid_socket
124 Записывает в impl.state_ значение other_impl.state_
125 Записывает в other_impl.state_ значение 0
127 Записывает в impl.cancel_token_ значение other_impl.cancel_token_
128 Вызывает other_impl.cancel_token_.reset()
130 Ветка препроцессора — #if defined(ASIO_ENABLE_CANCELIO)
131   Записывает в impl.safe_cancellation_thread_id_ значение other_impl.safe_cancellation_thread_id_
132   Записывает в other_impl.safe_cancellation_thread_id_ значение 0
135 Если (this != &other_service)
138   Объявляет — asio::detail::mutex::scoped_lock lock(other_service.mutex_);
139   Записывает в impl.next_ значение other_service.impl_list_
140   Записывает в impl.prev_ значение 0
141   Если (other_service.impl_list_)
142     Записывает в other_service.impl_list_->prev_ значение &impl
143   Записывает в other_service.impl_list_ значение &impl
```

<a id="sym-2074498"></a>

## asio::detail::win_iocp_socket_service_base::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 147 · function

```
void asio::detail::win_iocp_socket_service_base::destroy(win_iocp_socket_service_base::base_implementation_type & impl)
```

AST · строки 147–162

```
150 Вызывает close_for_destruction(impl)
153 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
154 Если (impl_list_ == &impl)
155   Записывает в impl_list_ значение impl.next_
156 Если (impl.prev_)
157   Записывает в impl.prev_->next_ значение impl.next_
158 Если (impl.next_)
159   Записывает в impl.next_->prev_ значение impl.prev_
160 Записывает в impl.next_ значение 0
161 Записывает в impl.prev_ значение 0
```

<a id="sym-2074499"></a>

## asio::detail::win_iocp_socket_service_base::close

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 164 · function

```
asio::error_code asio::detail::win_iocp_socket_service_base::close(win_iocp_socket_service_base::base_implementation_type & impl,asio::error_code & ec)
```

AST · строки 164–200

```
168 Если (is_open(impl))
170   Вызывает ASIO_HANDLER_OPERATION((iocp_service_.context(), "socket", &impl, impl.socket_, "close"))
176   Объявляет — select_reactor* r = static_cast<select_reactor*>( interlocked_compare_exchange_pointer( reinterpret_cast<void**>(&reactor_), 0, 0));
179   Если (r)
180     Вызывает r->deregister_descriptor(impl.socket_, impl.reactor_data_, true)
182   Вызывает socket_ops::close(impl.socket_, impl.state_, false, ec)
184   Если (r)
185     Вызывает r->cleanup_descriptor_data(impl.reactor_data_)
187 Иначе
189   Записывает в ec значение asio::error_code()
192 Записывает в impl.socket_ значение invalid_socket
193 Записывает в impl.state_ значение 0
194 Вызывает impl.cancel_token_.reset()
195 Ветка препроцессора — #if defined(ASIO_ENABLE_CANCELIO)
196   Записывает в impl.safe_cancellation_thread_id_ значение 0
199 Возвращает ec
```

<a id="sym-2074500"></a>

## asio::detail::win_iocp_socket_service_base::release

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 202 · function

```
socket_type asio::detail::win_iocp_socket_service_base::release(win_iocp_socket_service_base::base_implementation_type & impl,asio::error_code & ec)
```

AST · строки 202–233

```
206 Если (!is_open(impl))
207   Возвращает invalid_socket
209 Вызывает cancel(impl, ec)
210 Если (ec)
211   Возвращает invalid_socket
213 Объявляет — nt_set_info_fn fn = get_nt_set_info();
214 Если (fn == 0)
216   Записывает в ec значение asio::error::operation_not_supported
217   Возвращает invalid_socket
220 Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(impl.socket_);
221 Объявляет — ULONG_PTR iosb[2] = { 0, 0 };
222 Объявляет — void* info[2] = { 0, 0 };
223 Если (fn(sock_as_handle, iosb, &info, sizeof(info), 61 /* FileReplaceCompletionInformation */))
226   Записывает в ec значение asio::error::operation_not_supported
227   Возвращает invalid_socket
230 Объявляет — socket_type tmp = impl.socket_;
231 Записывает в impl.socket_ значение invalid_socket
232 Возвращает tmp
```

<a id="sym-2074501"></a>

## asio::detail::win_iocp_socket_service_base::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 235 · function

```
asio::error_code asio::detail::win_iocp_socket_service_base::cancel(win_iocp_socket_service_base::base_implementation_type & impl,asio::error_code & ec)
```

AST с фрагментами · строки 235–326

```
239 Если (!is_open(impl))
241   Записывает в ec значение asio::error::bad_descriptor
242   Возвращает ec
245 Вызывает ASIO_HANDLER_OPERATION((iocp_service_.context(), "socket", &impl, impl.socket_, "cancel"))
248 Если (FARPROC cancel_io_ex_ptr = ::GetProcAddress( ::GetModuleHandleA("KERNEL32"), "CancelIoEx"))
252   Операция — typedef BOOL (WINAPI* cancel_io_ex_t)(HANDLE, LPOVERLAPPED);
253   Объявляет — cancel_io_ex_t cancel_io_ex = reinterpret_cast<cancel_io_ex_t>( reinterpret_cast<void*>(cancel_io_ex_ptr));
255   Объявляет — socket_type sock = impl.socket_;
256   Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(sock);
257   Если (!cancel_io_ex(sock_as_handle, 0))
259     Объявляет — DWORD last_error = ::GetLastError();
260     Если (last_error == ERROR_NOT_FOUND)
265       Записывает в ec значение asio::error_code()
267     Иначе
269       Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
273   Иначе
275     Записывает в ec значение asio::error_code()
278 Ветка препроцессора — #if defined(ASIO_ENABLE_CANCELIO)
279   Объявляет — else if (impl.safe_cancellation_thread_id_ == 0)
282   Записывает в ec значение asio::error_code()
284   Объявляет — else if (impl.safe_cancellation_thread_id_ == ::GetCurrentThreadId())
288   Объявляет — socket_type sock = impl.socket_;
289   Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(sock);
290   Если (!::CancelIo(sock_as_handle))
292     Объявляет — DWORD last_error = ::GetLastError();
293     Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
296   Иначе
298     Записывает в ec значение asio::error_code()
301   Операция — else { // Asynchronous operations have been started from more than one thread, // so cancellation is not safe. ec = asio::error::operation_not_supported; }
307   Ветка препроцессора — #else // defined(ASIO_ENABLE_CANCELIO)
308     Операция — else { // Cancellation is not supported as CancelIo may not be used. ec = asio::error::operation_not_supported; }
316 Если (!ec)
318   Объявляет — select_reactor* r = static_cast<select_reactor*>( interlocked_compare_exchange_pointer( reinterpret_cast<void**>(&reactor_), 0, 0));
321   Если (r)
322     Вызывает r->cancel_ops(impl.socket_, impl.reactor_data_)
325 Возвращает ec
```

<a id="sym-2074502"></a>

## asio::detail::win_iocp_socket_service_base::do_open

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 328 · function

```
asio::error_code asio::detail::win_iocp_socket_service_base::do_open(win_iocp_socket_service_base::base_implementation_type & impl,int family,int type,int protocol,asio::error_code & ec)
```

AST · строки 328–356

```
332 Если (is_open(impl))
334   Записывает в ec значение asio::error::already_open
335   Возвращает ec
338 Объявляет — socket_holder sock(socket_ops::socket(family, type, protocol, ec));
339 Если (sock.get() == invalid_socket)
340   Возвращает ec
342 Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(sock.get());
343 Если (iocp_service_.register_handle(sock_as_handle, ec))
344   Возвращает ec
346 Записывает в impl.socket_ значение sock.release()
347 Выбор ветви — switch (type)
349   Ветка SOCK_STREAM
349     Записывает в impl.state_ значение socket_ops::stream_oriented
349     Выходит из ближайшего цикла или switch — break;
350   Ветка SOCK_DGRAM
350     Записывает в impl.state_ значение socket_ops::datagram_oriented
350     Выходит из ближайшего цикла или switch — break;
351   Ветка default
351     Записывает в impl.state_ значение 0
351     Выходит из ближайшего цикла или switch — break;
353 Вызывает impl.cancel_token_.reset(static_cast<void*>(0), socket_ops::noop_deleter())
354 Записывает в ec значение asio::error_code()
355 Возвращает ec
```

<a id="sym-2074503"></a>

## asio::detail::win_iocp_socket_service_base::do_assign

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 358 · function

```
asio::error_code asio::detail::win_iocp_socket_service_base::do_assign(win_iocp_socket_service_base::base_implementation_type & impl,int type,socket_type native_socket,asio::error_code & ec)
```

AST · строки 358–382

```
362 Если (is_open(impl))
364   Записывает в ec значение asio::error::already_open
365   Возвращает ec
368 Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(native_socket);
369 Если (iocp_service_.register_handle(sock_as_handle, ec))
370   Возвращает ec
372 Записывает в impl.socket_ значение native_socket
373 Выбор ветви — switch (type)
375   Ветка SOCK_STREAM
375     Записывает в impl.state_ значение socket_ops::stream_oriented
375     Выходит из ближайшего цикла или switch — break;
376   Ветка SOCK_DGRAM
376     Записывает в impl.state_ значение socket_ops::datagram_oriented
376     Выходит из ближайшего цикла или switch — break;
377   Ветка default
377     Записывает в impl.state_ значение 0
377     Выходит из ближайшего цикла или switch — break;
379 Вызывает impl.cancel_token_.reset(static_cast<void*>(0), socket_ops::noop_deleter())
380 Записывает в ec значение asio::error_code()
381 Возвращает ec
```

<a id="sym-2074504"></a>

## asio::detail::win_iocp_socket_service_base::start_send_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 384 · function

```
void asio::detail::win_iocp_socket_service_base::start_send_op(win_iocp_socket_service_base::base_implementation_type & impl,WSABUF * buffers,std::size_t buffer_count,socket_base::message_flags flags,bool noop,operation * op)
```

AST · строки 384–409

```
389 Вызывает update_cancellation_thread_id(impl)
390 Вызывает iocp_service_.work_started()
392 Если (noop)
393   Вызывает iocp_service_.on_completion(op)
394 Иначе
394   Если (!is_open(impl))
395     Вызывает iocp_service_.on_completion(op, asio::error::bad_descriptor)
396   Иначе
398     Объявляет — DWORD bytes_transferred = 0;
399     Объявляет — int result = ::WSASend(impl.socket_, buffers, static_cast<DWORD>(buffer_count), &bytes_transferred, flags, op, 0);
401     Объявляет — DWORD last_error = ::WSAGetLastError();
402     Если (last_error == ERROR_PORT_UNREACHABLE)
403       Записывает в last_error значение WSAECONNREFUSED
404     Если (result != 0 && last_error != WSA_IO_PENDING)
405       Вызывает iocp_service_.on_completion(op, last_error, bytes_transferred)
406     Иначе
407       Вызывает iocp_service_.on_pending(op)
```

<a id="sym-2074505"></a>

## asio::detail::win_iocp_socket_service_base::start_send_to_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 411 · function

```
void asio::detail::win_iocp_socket_service_base::start_send_to_op(win_iocp_socket_service_base::base_implementation_type & impl,WSABUF * buffers,std::size_t buffer_count,const void * addr,int addrlen,socket_base::message_flags flags,operation * op)
```

AST · строки 411–435

```
416 Вызывает update_cancellation_thread_id(impl)
417 Вызывает iocp_service_.work_started()
419 Если (!is_open(impl))
420   Вызывает iocp_service_.on_completion(op, asio::error::bad_descriptor)
421 Иначе
423   Объявляет — DWORD bytes_transferred = 0;
424   Объявляет — int result = ::WSASendTo(impl.socket_, buffers, static_cast<DWORD>(buffer_count), &bytes_transferred, flags, static_cast<const socket_addr_type*>(addr), addrlen, op, 0);
427   Объявляет — DWORD last_error = ::WSAGetLastError();
428   Если (last_error == ERROR_PORT_UNREACHABLE)
429     Записывает в last_error значение WSAECONNREFUSED
430   Если (result != 0 && last_error != WSA_IO_PENDING)
431     Вызывает iocp_service_.on_completion(op, last_error, bytes_transferred)
432   Иначе
433     Вызывает iocp_service_.on_pending(op)
```

<a id="sym-2074506"></a>

## asio::detail::win_iocp_socket_service_base::start_receive_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 437 · function

```
void asio::detail::win_iocp_socket_service_base::start_receive_op(win_iocp_socket_service_base::base_implementation_type & impl,WSABUF * buffers,std::size_t buffer_count,socket_base::message_flags flags,bool noop,operation * op)
```

AST · строки 437–466

```
442 Вызывает update_cancellation_thread_id(impl)
443 Вызывает iocp_service_.work_started()
445 Если (noop)
446   Вызывает iocp_service_.on_completion(op)
447 Иначе
447   Если (!is_open(impl))
448     Вызывает iocp_service_.on_completion(op, asio::error::bad_descriptor)
449   Иначе
451     Объявляет — DWORD bytes_transferred = 0;
452     Объявляет — DWORD recv_flags = flags;
453     Объявляет — int result = ::WSARecv(impl.socket_, buffers, static_cast<DWORD>(buffer_count), &bytes_transferred, &recv_flags, op, 0);
456     Объявляет — DWORD last_error = ::WSAGetLastError();
457     Если (last_error == ERROR_NETNAME_DELETED)
458       Записывает в last_error значение WSAECONNRESET
459     Иначе
459       Если (last_error == ERROR_PORT_UNREACHABLE)
460         Записывает в last_error значение WSAECONNREFUSED
461     Если (result != 0 && last_error != WSA_IO_PENDING)
462       Вызывает iocp_service_.on_completion(op, last_error, bytes_transferred)
463     Иначе
464       Вызывает iocp_service_.on_pending(op)
```

<a id="sym-2074507"></a>

## asio::detail::win_iocp_socket_service_base::start_null_buffers_receive_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 468 · function

```
int asio::detail::win_iocp_socket_service_base::start_null_buffers_receive_op(win_iocp_socket_service_base::base_implementation_type & impl,socket_base::message_flags flags,reactor_op * op,operation * iocp_op)
```

AST · строки 468–487

```
472 Если ((impl.state_ & socket_ops::stream_oriented) != 0)
476   Объявляет — ::WSABUF buf = { 0, 0 };
477   Вызывает start_receive_op(impl, &buf, 1, flags, false, iocp_op)
478   Возвращает -1
480 Иначе
482   Объявляет — int op_type = (flags & socket_base::message_out_of_band) ? select_reactor::except_op : select_reactor::read_op;
484   Вызывает start_reactor_op(impl, op_type, op)
485   Возвращает op_type
```

<a id="sym-2074508"></a>

## asio::detail::win_iocp_socket_service_base::start_receive_from_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 489 · function

```
void asio::detail::win_iocp_socket_service_base::start_receive_from_op(win_iocp_socket_service_base::base_implementation_type & impl,WSABUF * buffers,std::size_t buffer_count,void * addr,socket_base::message_flags flags,int * addrlen,operation * op)
```

AST · строки 489–514

```
494 Вызывает update_cancellation_thread_id(impl)
495 Вызывает iocp_service_.work_started()
497 Если (!is_open(impl))
498   Вызывает iocp_service_.on_completion(op, asio::error::bad_descriptor)
499 Иначе
501   Объявляет — DWORD bytes_transferred = 0;
502   Объявляет — DWORD recv_flags = flags;
503   Объявляет — int result = ::WSARecvFrom(impl.socket_, buffers, static_cast<DWORD>(buffer_count), &bytes_transferred, &recv_flags, static_cast<socket_addr_type*>(addr), addrlen, op, 0);
506   Объявляет — DWORD last_error = ::WSAGetLastError();
507   Если (last_error == ERROR_PORT_UNREACHABLE)
508     Записывает в last_error значение WSAECONNREFUSED
509   Если (result != 0 && last_error != WSA_IO_PENDING)
510     Вызывает iocp_service_.on_completion(op, last_error, bytes_transferred)
511   Иначе
512     Вызывает iocp_service_.on_pending(op)
```

<a id="sym-2074509"></a>

## asio::detail::win_iocp_socket_service_base::start_accept_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 516 · function

```
void asio::detail::win_iocp_socket_service_base::start_accept_op(win_iocp_socket_service_base::base_implementation_type & impl,bool peer_is_open,socket_holder & new_socket,int family,int type,int protocol,void * output_buffer,DWORD address_length,operation * op)
```

AST · строки 516–546

```
521 Вызывает update_cancellation_thread_id(impl)
522 Вызывает iocp_service_.work_started()
524 Если (!is_open(impl))
525   Вызывает iocp_service_.on_completion(op, asio::error::bad_descriptor)
526 Иначе
526   Если (peer_is_open)
527     Вызывает iocp_service_.on_completion(op, asio::error::already_open)
528   Иначе
530     Объявляет — asio::error_code ec;
531     Вызывает new_socket.reset(socket_ops::socket(family, type, protocol, ec))
532     Если (new_socket.get() == invalid_socket)
533       Вызывает iocp_service_.on_completion(op, ec)
534     Иначе
536       Объявляет — DWORD bytes_read = 0;
537       Объявляет — BOOL result = ::AcceptEx(impl.socket_, new_socket.get(), output_buffer, 0, address_length, address_length, &bytes_read, op);
539       Объявляет — DWORD last_error = ::WSAGetLastError();
540       Если (!result && last_error != WSA_IO_PENDING)
541         Вызывает iocp_service_.on_completion(op, last_error)
542       Иначе
543         Вызывает iocp_service_.on_pending(op)
```

<a id="sym-2074510"></a>

## asio::detail::win_iocp_socket_service_base::restart_accept_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 548 · function

```
void asio::detail::win_iocp_socket_service_base::restart_accept_op(socket_type s,socket_holder & new_socket,int family,int type,int protocol,void * output_buffer,DWORD address_length,long * cancel_requested,operation * op)
```

AST · строки 548–588

```
553 Вызывает new_socket.reset()
554 Вызывает iocp_service_.work_started()
557 Если (cancel_requested)
558   Если (::InterlockedExchangeAdd(cancel_requested, 0) == 1)
559     Вызывает iocp_service_.on_completion(op, asio::error::operation_aborted)
561 Объявляет — asio::error_code ec;
562 Вызывает new_socket.reset(socket_ops::socket(family, type, protocol, ec))
563 Если (new_socket.get() == invalid_socket)
564   Вызывает iocp_service_.on_completion(op, ec)
565 Иначе
567   Объявляет — DWORD bytes_read = 0;
568   Объявляет — BOOL result = ::AcceptEx(s, new_socket.get(), output_buffer, 0, address_length, address_length, &bytes_read, op);
570   Объявляет — DWORD last_error = ::WSAGetLastError();
571   Если (!result && last_error != WSA_IO_PENDING)
572     Вызывает iocp_service_.on_completion(op, last_error)
573   Иначе
575     Ветка препроцессора — #if defined(_WIN32_WINNT) && (_WIN32_WINNT >= 0x0600)
576       Если (cancel_requested)
578         Если (::InterlockedExchangeAdd(cancel_requested, 0) == 1)
580           Объявляет — HANDLE sock_as_handle = reinterpret_cast<HANDLE>(s);
581           Вызывает ::CancelIoEx(sock_as_handle, op)
585     Вызывает iocp_service_.on_pending(op)
```

<a id="sym-2074511"></a>

## asio::detail::win_iocp_socket_service_base::start_reactor_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 590 · function

```
void asio::detail::win_iocp_socket_service_base::start_reactor_op(win_iocp_socket_service_base::base_implementation_type & impl,int op_type,reactor_op * op)
```

AST · строки 590–606

```
594 Объявляет — select_reactor& r = get_reactor();
595 Вызывает update_cancellation_thread_id(impl)
597 Если (is_open(impl))
599   Вызывает r.start_op(op_type, impl.socket_, impl.reactor_data_, op, false, false)
600   Завершает вызов без значения
602 Иначе
603   Записывает в op->ec_ значение asio::error::bad_descriptor
605 Вызывает iocp_service_.post_immediate_completion(op, false)
```

<a id="sym-2074512"></a>

## asio::detail::win_iocp_socket_service_base::start_connect_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 608 · function

```
int asio::detail::win_iocp_socket_service_base::start_connect_op(win_iocp_socket_service_base::base_implementation_type & impl,int family,int type,const void * addr,std::size_t addrlen,win_iocp_socket_connect_op_base * op,operation * iocp_op)
```

AST · строки 608–678

```
614 Если (family == ASIO_OS_DEF(AF_INET) || family == ASIO_OS_DEF(AF_INET6))
617   Если (connect_ex_fn connect_ex = get_connect_ex(impl, type))
619     Объявляет — union address_union { socket_addr_type base; sockaddr_in4_type v4; sockaddr_in6_type v6; } a;
626     Объявляет — using namespace std;
627     Вызывает memset(&a, 0, sizeof(a))
628     Записывает в a.base.sa_family значение family
630     Вызывает socket_ops::bind(impl.socket_, &a.base, family == ASIO_OS_DEF(AF_INET) ? sizeof(a.v4) : sizeof(a.v6), op->ec_)
633     Если (op->ec_ && op->ec_ != asio::error::invalid_argument)
635       Вызывает iocp_service_.post_immediate_completion(op, false)
636       Возвращает -1
639     Записывает в op->connect_ex_ значение true
640     Вызывает update_cancellation_thread_id(impl)
641     Вызывает iocp_service_.work_started()
643     Объявляет — BOOL result = connect_ex(impl.socket_, static_cast<const socket_addr_type*>(addr), static_cast<int>(addrlen), 0, 0, 0, iocp_op);
646     Объявляет — DWORD last_error = ::WSAGetLastError();
647     Если (!result && last_error != WSA_IO_PENDING)
648       Вызывает iocp_service_.on_completion(iocp_op, last_error)
649     Иначе
650       Вызывает iocp_service_.on_pending(iocp_op)
651     Возвращает -1
656 Объявляет — select_reactor& r = get_reactor();
657 Вызывает update_cancellation_thread_id(impl)
659 Если ((impl.state_ & socket_ops::non_blocking) != 0 || socket_ops::set_internal_non_blocking( impl.socket_, impl.state_, true, op->ec_))
663   Если (socket_ops::connect(impl.socket_, addr, addrlen, op->ec_) != 0)
665     Если (op->ec_ == asio::error::in_progress || op->ec_ == asio::error::would_block)
668       Записывает в op->ec_ значение asio::error_code()
669       Вызывает r.start_op(select_reactor::connect_op, impl.socket_, impl.reactor_data_, op, false, false)
671       Возвращает select_reactor::connect_op
676 Вызывает r.post_immediate_completion(op, false)
677 Возвращает -1
```

<a id="sym-2074513"></a>

## asio::detail::win_iocp_socket_service_base::close_for_destruction

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 680 · function

```
void asio::detail::win_iocp_socket_service_base::close_for_destruction(win_iocp_socket_service_base::base_implementation_type & impl)
```

AST · строки 680–710

```
683 Если (is_open(impl))
685   Вызывает ASIO_HANDLER_OPERATION((iocp_service_.context(), "socket", &impl, impl.socket_, "close"))
691   Объявляет — select_reactor* r = static_cast<select_reactor*>( interlocked_compare_exchange_pointer( reinterpret_cast<void**>(&reactor_), 0, 0));
694   Если (r)
695     Вызывает r->deregister_descriptor(impl.socket_, impl.reactor_data_, true)
697   Объявляет — asio::error_code ignored_ec;
698   Вызывает socket_ops::close(impl.socket_, impl.state_, true, ignored_ec)
700   Если (r)
701     Вызывает r->cleanup_descriptor_data(impl.reactor_data_)
704 Записывает в impl.socket_ значение invalid_socket
705 Записывает в impl.state_ значение 0
706 Вызывает impl.cancel_token_.reset()
707 Ветка препроцессора — #if defined(ASIO_ENABLE_CANCELIO)
708   Записывает в impl.safe_cancellation_thread_id_ значение 0
```

<a id="sym-2074514"></a>

## asio::detail::win_iocp_socket_service_base::update_cancellation_thread_id

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 712 · function

```
void asio::detail::win_iocp_socket_service_base::update_cancellation_thread_id(win_iocp_socket_service_base::base_implementation_type & impl)
```

AST · строки 712–723

```
715 Ветка препроцессора — #if defined(ASIO_ENABLE_CANCELIO)
716   Если (impl.safe_cancellation_thread_id_ == 0)
717     Записывает в impl.safe_cancellation_thread_id_ значение ::GetCurrentThreadId()
718   Иначе
718     Если (impl.safe_cancellation_thread_id_ != ::GetCurrentThreadId())
719       Записывает в impl.safe_cancellation_thread_id_ значение ~DWORD(0)
720   Ветка препроцессора — #else // defined(ASIO_ENABLE_CANCELIO)
721     Операция — (void)impl
```

<a id="sym-2074515"></a>

## asio::detail::win_iocp_socket_service_base::get_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 725 · function

```
select_reactor & asio::detail::win_iocp_socket_service_base::get_reactor()
```

Границы Ctags · строки 725–736

```
727 Объявляет — select_reactor* r = static_cast<select_reactor*>( interlocked_compare_exchange_pointer( reinterpret_cast<void**>(&reactor_), 0, 0));
730 Если (!r)
732   Записывает в r значение &(use_service<select_reactor>(context_))
733   Вызывает interlocked_exchange_pointer(reinterpret_cast<void**>(&reactor_), r)
735 Возвращает *r
```

<a id="sym-2074516"></a>

## asio::detail::win_iocp_socket_service_base::get_connect_ex

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 739 · function

```
win_iocp_socket_service_base::connect_ex_fn asio::detail::win_iocp_socket_service_base::get_connect_ex(win_iocp_socket_service_base::base_implementation_type & impl,int type)
```

AST · строки 739–771

```
742 Ветка препроцессора — #if defined(ASIO_DISABLE_CONNECTEX)
743   Операция — (void)impl
744   Операция — (void)type
745   Возвращает 0
746   Ветка препроцессора — #else // defined(ASIO_DISABLE_CONNECTEX)
747     Если (type != ASIO_OS_DEF(SOCK_STREAM) && type != ASIO_OS_DEF(SOCK_SEQPACKET))
749       Возвращает 0
751     Объявляет — void* ptr = interlocked_compare_exchange_pointer(&connect_ex_, 0, 0);
752     Если (!ptr)
754       Объявляет — GUID guid = { 0x25a207b9, 0xddf3, 0x4660, { 0x8e, 0xe9, 0x76, 0xe5, 0x8c, 0x74, 0x06, 0x3e } };
757       Объявляет — DWORD bytes = 0;
758       Если (::WSAIoctl(impl.socket_, SIO_GET_EXTENSION_FUNCTION_POINTER, &guid, sizeof(guid), &ptr, sizeof(ptr), &bytes, 0, 0) != 0)
763         Записывает в ptr значение this
766       Вызывает interlocked_exchange_pointer(&connect_ex_, ptr)
769     Возвращает reinterpret_cast<connect_ex_fn>(ptr == this ? 0 : ptr)
```

<a id="sym-2074517"></a>

## asio::detail::win_iocp_socket_service_base::get_nt_set_info

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 774 · function

```
win_iocp_socket_service_base::nt_set_info_fn asio::detail::win_iocp_socket_service_base::get_nt_set_info()
```

AST · строки 774–789

```
776 Объявляет — void* ptr = interlocked_compare_exchange_pointer(&nt_set_info_, 0, 0);
777 Если (!ptr)
779   Если (HMODULE h = ::GetModuleHandleA("NTDLL.DLL"))
780     Записывает в ptr значение reinterpret_cast<void*>(GetProcAddress(h, "NtSetInformationFile"))
785   Вызывает interlocked_exchange_pointer(&nt_set_info_, ptr ? ptr : this)
788 Возвращает reinterpret_cast<nt_set_info_fn>(ptr == this ? 0 : ptr)
```

<a id="sym-2074518"></a>

## asio::detail::win_iocp_socket_service_base::interlocked_compare_exchange_pointer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 791 · function

```
void * asio::detail::win_iocp_socket_service_base::interlocked_compare_exchange_pointer(void ** dest,void * exch,void * cmp)
```

AST · строки 791–801

```
794 Ветка препроцессора — #if defined(_M_IX86)
795   Возвращает reinterpret_cast<void*>(InterlockedCompareExchange( reinterpret_cast<PLONG>(dest), reinterpret_cast<LONG>(exch), reinterpret_cast<LONG>(cmp)))
798   Ветка препроцессора — #else
799     Возвращает InterlockedCompareExchangePointer(dest, exch, cmp)
```

<a id="sym-2074519"></a>

## asio::detail::win_iocp_socket_service_base::interlocked_exchange_pointer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_iocp_socket_service_base.ipp, строка 803 · function

```
void * asio::detail::win_iocp_socket_service_base::interlocked_exchange_pointer(void ** dest,void * val)
```

AST · строки 803–812

```
806 Ветка препроцессора — #if defined(_M_IX86)
807   Возвращает reinterpret_cast<void*>(InterlockedExchange( reinterpret_cast<PLONG>(dest), reinterpret_cast<LONG>(val)))
809   Ветка препроцессора — #else
810     Возвращает InterlockedExchangePointer(dest, val)
```

<a id="sym-2074520"></a>

## asio::detail::win_mutex::win_mutex

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_mutex.ipp, строка 31 · function

```
asio::detail::win_mutex::win_mutex()
```

AST · строки 31–37

```
33 Объявляет — int error = do_init();
34 Объявляет — asio::error_code ec(error, asio::error::get_system_category());
36 Вызывает asio::detail::throw_error(ec, "mutex")
```

<a id="sym-2074521"></a>

## asio::detail::win_mutex::do_init

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_mutex.ipp, строка 39 · function

```
int asio::detail::win_mutex::do_init()
```

AST · строки 39–75

```
41 Ветка препроцессора — #if defined(__MINGW32__)
44   Ветка препроцессора — # if defined(UNDER_CE)
45     Вызывает ::InitializeCriticalSection(&crit_section_)
46     Ветка препроцессора — # elif defined(ASIO_WINDOWS_APP)
47       Если (!::InitializeCriticalSectionEx(&crit_section_, 0, 0))
48         Возвращает ::GetLastError()
49       Ветка препроцессора — # else
50         Если (!::InitializeCriticalSectionAndSpinCount(&crit_section_, 0x80000000))
51           Возвращает ::GetLastError()
53   Возвращает 0
54   Ветка препроцессора — #else
55     Операция — __try { # if defined(UNDER_CE) ::InitializeCriticalSection(&crit_section_); # elif defined(ASIO_WINDOWS_APP) if (!::InitializeCriticalSectionEx(&crit_section_, 0, 0)) return ::GetLastError(); # else if (!::InitializeCriticalSectionAndSpinCount(&crit_section_, 0x80000000)) return ::GetLastError(); # endif } __except(GetExceptionCode() == STATUS_NO_MEMORY ? EXCEPTION_EXECUTE_HANDLER : EXCEPTION_CONTINUE_SEARCH) { return ERROR_OUTOFMEMORY; }
73     Возвращает 0
```

<a id="sym-2074522"></a>

## asio::detail::win_object_handle_service::win_object_handle_service

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_object_handle_service.ipp, строка 30 · function

```
asio::detail::win_object_handle_service::win_object_handle_service(execution_context & context)
```

AST · строки 30–37

```
31 Инициализирует — : execution_context_service_base<win_object_handle_service>(context), scheduler_(asio::use_service<scheduler_impl>(context)), mutex_(), impl_list_(0), shutdown_(false)
36 Пустое тело функции.
```

<a id="sym-2074523"></a>

## asio::detail::win_object_handle_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_object_handle_service.ipp, строка 39 · function

```
void asio::detail::win_object_handle_service::shutdown()
```

AST · строки 39–55

```
41 Объявляет — mutex::scoped_lock lock(mutex_);
46 Записывает в shutdown_ значение true
48 Объявляет — op_queue<operation> ops;
49 Цикл — for (implementation_type* impl = impl_list_; impl; impl = impl->next_)
50   Вызывает ops.push(impl->op_queue_)
52 Вызывает lock.unlock()
54 Вызывает scheduler_.abandon_operations(ops)
```

<a id="sym-2074524"></a>

## asio::detail::win_object_handle_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_object_handle_service.ipp, строка 57 · function

```
void asio::detail::win_object_handle_service::construct(win_object_handle_service::implementation_type & impl)
```

AST · строки 57–74

```
60 Записывает в impl.handle_ значение INVALID_HANDLE_VALUE
61 Записывает в impl.wait_handle_ значение INVALID_HANDLE_VALUE
62 Записывает в impl.owner_ значение this
65 Объявляет — mutex::scoped_lock lock(mutex_);
66 Если (!shutdown_)
68   Записывает в impl.next_ значение impl_list_
69   Записывает в impl.prev_ значение 0
70   Если (impl_list_)
71     Записывает в impl_list_->prev_ значение &impl
72   Записывает в impl_list_ значение &impl
```

<a id="sym-2074525"></a>

## asio::detail::win_object_handle_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_object_handle_service.ipp, строка 76 · function

```
void asio::detail::win_object_handle_service::move_construct(win_object_handle_service::implementation_type & impl,win_object_handle_service::implementation_type & other_impl)
```

AST · строки 76–109

```
80 Объявляет — mutex::scoped_lock lock(mutex_);
83 Если (!shutdown_)
85   Записывает в impl.next_ значение impl_list_
86   Записывает в impl.prev_ значение 0
87   Если (impl_list_)
88     Записывает в impl_list_->prev_ значение &impl
89   Записывает в impl_list_ значение &impl
92 Записывает в impl.handle_ значение other_impl.handle_
93 Записывает в other_impl.handle_ значение INVALID_HANDLE_VALUE
94 Записывает в impl.wait_handle_ значение other_impl.wait_handle_
95 Записывает в other_impl.wait_handle_ значение INVALID_HANDLE_VALUE
96 Вызывает impl.op_queue_.push(other_impl.op_queue_)
97 Записывает в impl.owner_ значение this
102 Вызывает lock.unlock()
104 Если (impl.wait_handle_ != INVALID_HANDLE_VALUE)
105   Вызывает ::UnregisterWaitEx(impl.wait_handle_, INVALID_HANDLE_VALUE)
107 Если (!impl.op_queue_.empty())
108   Вызывает register_wait_callback(impl, lock)
```

<a id="sym-2074526"></a>

## asio::detail::win_object_handle_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_object_handle_service.ipp, строка 111 · function

```
void asio::detail::win_object_handle_service::move_assign(win_object_handle_service::implementation_type & impl,win_object_handle_service & other_service,win_object_handle_service::implementation_type & other_impl)
```

AST · строки 111–161

```
116 Объявляет — asio::error_code ignored_ec;
117 Вызывает close(impl, ignored_ec)
119 Объявляет — mutex::scoped_lock lock(mutex_);
121 Если (this != &other_service)
124   Если (impl_list_ == &impl)
125     Записывает в impl_list_ значение impl.next_
126   Если (impl.prev_)
127     Записывает в impl.prev_->next_ значение impl.next_
128   Если (impl.next_)
129     Записывает в impl.next_->prev_ значение impl.prev_
130   Записывает в impl.next_ значение 0
131   Записывает в impl.prev_ значение 0
134 Записывает в impl.handle_ значение other_impl.handle_
135 Записывает в other_impl.handle_ значение INVALID_HANDLE_VALUE
136 Записывает в impl.wait_handle_ значение other_impl.wait_handle_
137 Записывает в other_impl.wait_handle_ значение INVALID_HANDLE_VALUE
138 Вызывает impl.op_queue_.push(other_impl.op_queue_)
139 Записывает в impl.owner_ значение this
141 Если (this != &other_service)
144   Записывает в impl.next_ значение other_service.impl_list_
145   Записывает в impl.prev_ значение 0
146   Если (other_service.impl_list_)
147     Записывает в other_service.impl_list_->prev_ значение &impl
148   Записывает в other_service.impl_list_ значение &impl
154 Вызывает lock.unlock()
156 Если (impl.wait_handle_ != INVALID_HANDLE_VALUE)
157   Вызывает ::UnregisterWaitEx(impl.wait_handle_, INVALID_HANDLE_VALUE)
159 Если (!impl.op_queue_.empty())
160   Вызывает register_wait_callback(impl, lock)
```

<a id="sym-2074527"></a>

## asio::detail::win_object_handle_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_object_handle_service.ipp, строка 163 · function

```
void asio::detail::win_object_handle_service::destroy(win_object_handle_service::implementation_type & impl)
```

AST · строки 163–207

```
166 Объявляет — mutex::scoped_lock lock(mutex_);
169 Если (impl_list_ == &impl)
170   Записывает в impl_list_ значение impl.next_
171 Если (impl.prev_)
172   Записывает в impl.prev_->next_ значение impl.next_
173 Если (impl.next_)
174   Записывает в impl.next_->prev_ значение impl.prev_
175 Записывает в impl.next_ значение 0
176 Записывает в impl.prev_ значение 0
178 Если (is_open(impl))
180   Вызывает ASIO_HANDLER_OPERATION((scheduler_.context(), "object_handle", &impl, reinterpret_cast<uintmax_t>(impl.wait_handle_), "close"))
183   Объявляет — HANDLE wait_handle = impl.wait_handle_;
184   Записывает в impl.wait_handle_ значение INVALID_HANDLE_VALUE
186   Объявляет — op_queue<operation> ops;
187   Цикл с условием — while (wait_op* op = impl.op_queue_.front())
189     Записывает в op->ec_ значение asio::error::operation_aborted
190     Вызывает impl.op_queue_.pop()
191     Вызывает ops.push(op)
197   Вызывает lock.unlock()
199   Если (wait_handle != INVALID_HANDLE_VALUE)
200     Вызывает ::UnregisterWaitEx(wait_handle, INVALID_HANDLE_VALUE)
202   Вызывает ::CloseHandle(impl.handle_)
203   Записывает в impl.handle_ значение INVALID_HANDLE_VALUE
205   Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2074528"></a>

## asio::detail::win_object_handle_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_object_handle_service.ipp, строка 209 · function

```
asio::error_code asio::detail::win_object_handle_service::assign(win_object_handle_service::implementation_type & impl,const native_handle_type & handle,asio::error_code & ec)
```

AST · строки 209–223

```
213 Если (is_open(impl))
215   Записывает в ec значение asio::error::already_open
216   Вызывает ASIO_ERROR_LOCATION(ec)
217   Возвращает ec
220 Записывает в impl.handle_ значение handle
221 Записывает в ec значение asio::error_code()
222 Возвращает ec
```

<a id="sym-2074529"></a>

## asio::detail::win_object_handle_service::close

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_object_handle_service.ipp, строка 225 · function

```
asio::error_code asio::detail::win_object_handle_service::close(win_object_handle_service::implementation_type & impl,asio::error_code & ec)
```

AST · строки 225–276

```
229 Если (is_open(impl))
231   Вызывает ASIO_HANDLER_OPERATION((scheduler_.context(), "object_handle", &impl, reinterpret_cast<uintmax_t>(impl.wait_handle_), "close"))
234   Объявляет — mutex::scoped_lock lock(mutex_);
236   Объявляет — HANDLE wait_handle = impl.wait_handle_;
237   Записывает в impl.wait_handle_ значение INVALID_HANDLE_VALUE
239   Объявляет — op_queue<operation> completed_ops;
240   Цикл с условием — while (wait_op* op = impl.op_queue_.front())
242     Вызывает impl.op_queue_.pop()
243     Записывает в op->ec_ значение asio::error::operation_aborted
244     Вызывает completed_ops.push(op)
250   Вызывает lock.unlock()
252   Если (wait_handle != INVALID_HANDLE_VALUE)
253     Вызывает ::UnregisterWaitEx(wait_handle, INVALID_HANDLE_VALUE)
255   Если (::CloseHandle(impl.handle_))
257     Записывает в impl.handle_ значение INVALID_HANDLE_VALUE
258     Записывает в ec значение asio::error_code()
260   Иначе
262     Объявляет — DWORD last_error = ::GetLastError();
263     Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
267   Вызывает scheduler_.post_deferred_completions(completed_ops)
269 Иначе
271   Записывает в ec значение asio::error_code()
274 Вызывает ASIO_ERROR_LOCATION(ec)
275 Возвращает ec
```

<a id="sym-2074530"></a>

## asio::detail::win_object_handle_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_object_handle_service.ipp, строка 278 · function

```
asio::error_code asio::detail::win_object_handle_service::cancel(win_object_handle_service::implementation_type & impl,asio::error_code & ec)
```

AST · строки 278–319

```
282 Если (is_open(impl))
284   Вызывает ASIO_HANDLER_OPERATION((scheduler_.context(), "object_handle", &impl, reinterpret_cast<uintmax_t>(impl.wait_handle_), "cancel"))
287   Объявляет — mutex::scoped_lock lock(mutex_);
289   Объявляет — HANDLE wait_handle = impl.wait_handle_;
290   Записывает в impl.wait_handle_ значение INVALID_HANDLE_VALUE
292   Объявляет — op_queue<operation> completed_ops;
293   Цикл с условием — while (wait_op* op = impl.op_queue_.front())
295     Записывает в op->ec_ значение asio::error::operation_aborted
296     Вызывает impl.op_queue_.pop()
297     Вызывает completed_ops.push(op)
303   Вызывает lock.unlock()
305   Если (wait_handle != INVALID_HANDLE_VALUE)
306     Вызывает ::UnregisterWaitEx(wait_handle, INVALID_HANDLE_VALUE)
308   Записывает в ec значение asio::error_code()
310   Вызывает scheduler_.post_deferred_completions(completed_ops)
312 Иначе
314   Записывает в ec значение asio::error::bad_descriptor
317 Вызывает ASIO_ERROR_LOCATION(ec)
318 Возвращает ec
```

<a id="sym-2074531"></a>

## asio::detail::win_object_handle_service::wait

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_object_handle_service.ipp, строка 321 · function

```
void asio::detail::win_object_handle_service::wait(win_object_handle_service::implementation_type & impl,asio::error_code & ec)
```

AST · строки 321–341

```
325 Выбор ветви — switch (::WaitForSingleObject(impl.handle_, INFINITE))
327   Ветка WAIT_FAILED
329     Объявляет — DWORD last_error = ::GetLastError();
330     Записывает в ec значение asio::error_code(last_error, asio::error::get_system_category())
332     Вызывает ASIO_ERROR_LOCATION(ec)
333     Выходит из ближайшего цикла или switch — break;
335   Ветка WAIT_OBJECT_0
336   Ветка WAIT_ABANDONED
337   Ветка default
338     Записывает в ec значение asio::error_code()
339     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2074532"></a>

## asio::detail::win_object_handle_service::start_wait_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_object_handle_service.ipp, строка 343 · function

```
void asio::detail::win_object_handle_service::start_wait_op(win_object_handle_service::implementation_type & impl,wait_op * op)
```

AST · строки 343–372

```
346 Вызывает scheduler_.work_started()
348 Если (is_open(impl))
350   Объявляет — mutex::scoped_lock lock(mutex_);
352   Если (!shutdown_)
354     Вызывает impl.op_queue_.push(op)
358     Если (impl.op_queue_.front() == op)
359       Вызывает register_wait_callback(impl, lock)
361   Иначе
363     Вызывает lock.unlock()
364     Вызывает scheduler_.post_deferred_completion(op)
367 Иначе
369   Записывает в op->ec_ значение asio::error::bad_descriptor
370   Вызывает scheduler_.post_deferred_completion(op)
```

<a id="sym-2074533"></a>

## asio::detail::win_object_handle_service::register_wait_callback

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_object_handle_service.ipp, строка 374 · function

```
void asio::detail::win_object_handle_service::register_wait_callback(win_object_handle_service::implementation_type & impl,mutex::scoped_lock & lock)
```

AST · строки 374–399

```
378 Вызывает lock.lock()
380 Если (!RegisterWaitForSingleObject(&impl.wait_handle_, impl.handle_, &win_object_handle_service::wait_callback, &impl, INFINITE, WT_EXECUTEONLYONCE))
384   Объявляет — DWORD last_error = ::GetLastError();
385   Объявляет — asio::error_code ec(last_error, asio::error::get_system_category());
388   Объявляет — op_queue<operation> completed_ops;
389   Цикл с условием — while (wait_op* op = impl.op_queue_.front())
391     Записывает в op->ec_ значение ec
392     Вызывает impl.op_queue_.pop()
393     Вызывает completed_ops.push(op)
396   Вызывает lock.unlock()
397   Вызывает scheduler_.post_deferred_completions(completed_ops)
```

<a id="sym-2074534"></a>

## asio::detail::win_object_handle_service::wait_callback

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_object_handle_service.ipp, строка 401 · function

```
void asio::detail::win_object_handle_service::wait_callback(PVOID param,BOOLEAN)
```

AST · строки 401–443

```
403 Объявляет — implementation_type* impl = static_cast<implementation_type*>(param);
404 Объявляет — mutex::scoped_lock lock(impl->owner_->mutex_);
406 Если (impl->wait_handle_ != INVALID_HANDLE_VALUE)
408   Вызывает ::UnregisterWaitEx(impl->wait_handle_, NULL)
409   Записывает в impl->wait_handle_ значение INVALID_HANDLE_VALUE
412 Если (wait_op* op = impl->op_queue_.front())
414   Объявляет — op_queue<operation> completed_ops;
416   Записывает в op->ec_ значение asio::error_code()
417   Вызывает impl->op_queue_.pop()
418   Вызывает completed_ops.push(op)
420   Если (!impl->op_queue_.empty())
422     Если (!RegisterWaitForSingleObject(&impl->wait_handle_, impl->handle_, &win_object_handle_service::wait_callback, param, INFINITE, WT_EXECUTEONLYONCE))
426       Объявляет — DWORD last_error = ::GetLastError();
427       Объявляет — asio::error_code ec(last_error, asio::error::get_system_category());
430       Цикл с условием — while ((op = impl->op_queue_.front()) != 0)
432         Записывает в op->ec_ значение ec
433         Вызывает impl->op_queue_.pop()
434         Вызывает completed_ops.push(op)
439   Объявляет — scheduler_impl& sched = impl->owner_->scheduler_;
440   Вызывает lock.unlock()
441   Вызывает sched.post_deferred_completions(completed_ops)
```

<a id="sym-2074535"></a>

## asio::detail::win_static_mutex::init

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_static_mutex.ipp, строка 32 · function

```
void asio::detail::win_static_mutex::init()
```

AST · строки 32–38

```
34 Объявляет — int error = do_init();
35 Объявляет — asio::error_code ec(error, asio::error::get_system_category());
37 Вызывает asio::detail::throw_error(ec, "static_mutex")
```

<a id="sym-2074536"></a>

## asio::detail::win_static_mutex::do_init

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_static_mutex.ipp, строка 40 · function

```
int asio::detail::win_static_mutex::do_init()
```

AST с фрагментами · строки 40–127

```
42 Объявляет — using namespace std;
43 Объявляет — wchar_t mutex_name[128];
44 Ветка препроцессора — #if defined(ASIO_HAS_SECURE_RTL)
45   Вызывает swprintf_s( #else // defined(ASIO_HAS_SECURE_RTL) _snwprintf( #endif // defined(ASIO_HAS_SECURE_RTL) mutex_name, 128, L"asio-58CCDC44-6264-4842-90C2-F3C545CB8AA7-%u-%p", static_cast<unsigned int>(::GetCurrentProcessId()), this)
52   Ветка препроцессора — #if defined(ASIO_WINDOWS_APP)
53     Объявляет — HANDLE mutex = ::CreateMutexExW(0, mutex_name, CREATE_MUTEX_INITIAL_OWNER, 0);
54     Ветка препроцессора — #else // defined(ASIO_WINDOWS_APP)
55       Объявляет — HANDLE mutex = ::CreateMutexW(0, TRUE, mutex_name);
57   Объявляет — DWORD last_error = ::GetLastError();
58   Если (mutex == 0)
59     Возвращает ::GetLastError()
61   Если (last_error == ERROR_ALREADY_EXISTS)
63     Ветка препроцессора — #if defined(ASIO_WINDOWS_APP)
64       Вызывает ::WaitForSingleObjectEx(mutex, INFINITE, false)
65       Ветка препроцессора — #else // defined(ASIO_WINDOWS_APP)
66         Вызывает ::WaitForSingleObject(mutex, INFINITE)
70   Если (initialised_)
72     Вызывает ::ReleaseMutex(mutex)
73     Вызывает ::CloseHandle(mutex)
74     Возвращает 0
77   Ветка препроцессора — #if defined(__MINGW32__)
80     Ветка препроцессора — # if defined(UNDER_CE)
81       Вызывает ::InitializeCriticalSection(&crit_section_)
82       Ветка препроцессора — # else
83         Если (!::InitializeCriticalSectionAndSpinCount(&crit_section_, 0x80000000))
85           Записывает в last_error значение ::GetLastError()
86           Вызывает ::ReleaseMutex(mutex)
87           Вызывает ::CloseHandle(mutex)
88           Возвращает last_error
91     Ветка препроцессора — #else
92       Операция — __try { # if defined(UNDER_CE) ::InitializeCriticalSection(&crit_section_); # elif defined(ASIO_WINDOWS_APP) if (!::InitializeCriticalSectionEx(&crit_section_, 0, 0)) { last_error = ::GetLastError(); ::ReleaseMutex(mutex); ::CloseHandle(mutex); return last_error; } # else if (!::InitializeCriticalSectionAndSpinCount(&crit_section_, 0x80000000)) { last_error = ::GetLastError(); ::ReleaseMutex(mutex); ::CloseHandle(mutex); return last_error; } # endif } __except(GetExceptionCode() == STATUS_NO_MEMORY ? EXCEPTION_EXECUTE_HANDLER : EXCEPTION_CONTINUE_SEARCH) { ::ReleaseMutex(mutex); ::CloseHandle(mutex); return ERROR_OUTOFMEMORY; }
123   Записывает в initialised_ значение true
124   Вызывает ::ReleaseMutex(mutex)
125   Вызывает ::CloseHandle(mutex)
126   Возвращает 0
```

<a id="sym-2074537"></a>

## asio::detail::win_thread::~win_thread

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_thread.ipp, строка 34 · function

```
asio::detail::win_thread::~win_thread()
```

AST · строки 34–40

```
36 Вызывает ::CloseHandle(thread_)
```

<a id="sym-2074538"></a>

## asio::detail::win_thread::join

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_thread.ipp, строка 42 · function

```
void asio::detail::win_thread::join()
```

AST · строки 42–56

```
44 Объявляет — HANDLE handles[2] = { exit_event_, thread_ };
45 Вызывает ::WaitForMultipleObjects(2, handles, FALSE, INFINITE)
46 Вызывает ::CloseHandle(exit_event_)
47 Если (terminate_threads())
49   Вызывает ::TerminateThread(thread_, 0)
51 Иначе
53   Вызывает ::QueueUserAPC(apc_function, thread_, 0)
54   Вызывает ::WaitForSingleObject(thread_, INFINITE)
```

<a id="sym-2074539"></a>

## asio::detail::win_thread::hardware_concurrency

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_thread.ipp, строка 58 · function

```
std::size_t asio::detail::win_thread::hardware_concurrency()
```

AST · строки 58–63

```
60 Объявляет — SYSTEM_INFO system_info;
61 Вызывает ::GetSystemInfo(&system_info)
62 Возвращает system_info.dwNumberOfProcessors
```

<a id="sym-2074540"></a>

## asio::detail::win_thread::start_thread

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_thread.ipp, строка 65 · function

```
void asio::detail::win_thread::start_thread(func_base * arg,unsigned int stack_size)
```

AST · строки 65–109

```
67 Объявляет — ::HANDLE entry_event = 0;
68 Записывает в arg->entry_event_ значение entry_event = ::CreateEventW(0, true, false, 0)
69 Если (!entry_event)
71   Объявляет — DWORD last_error = ::GetLastError();
72   Операция — delete arg
73   Объявляет — asio::error_code ec(last_error, asio::error::get_system_category());
75   Вызывает asio::detail::throw_error(ec, "thread.entry_event")
78 Записывает в arg->exit_event_ значение exit_event_ = ::CreateEventW(0, true, false, 0)
79 Если (!exit_event_)
81   Объявляет — DWORD last_error = ::GetLastError();
82   Операция — delete arg
83   Объявляет — asio::error_code ec(last_error, asio::error::get_system_category());
85   Вызывает asio::detail::throw_error(ec, "thread.exit_event")
88 Объявляет — unsigned int thread_id = 0;
89 Записывает в thread_ значение reinterpret_cast<HANDLE>(::_beginthreadex(0, stack_size, win_thread_function, arg, 0, &thread_id))
91 Если (!thread_)
93   Объявляет — DWORD last_error = ::GetLastError();
94   Операция — delete arg
95   Если (entry_event)
96     Вызывает ::CloseHandle(entry_event)
97   Если (exit_event_)
98     Вызывает ::CloseHandle(exit_event_)
99   Объявляет — asio::error_code ec(last_error, asio::error::get_system_category());
101   Вызывает asio::detail::throw_error(ec, "thread")
104 Если (entry_event)
106   Вызывает ::WaitForSingleObject(entry_event, INFINITE)
107   Вызывает ::CloseHandle(entry_event)
```

<a id="sym-2074541"></a>

## asio::detail::win_thread_function

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_thread.ipp, строка 111 · function

```
unsigned int __stdcall asio::detail::win_thread_function(void * arg)
```

AST · строки 111–133

```
113 Объявляет — win_thread::auto_func_base_ptr func = { static_cast<win_thread::func_base*>(arg) };
116 Вызывает ::SetEvent(func.ptr->entry_event_)
118 Вызывает func.ptr->run()
126 Объявляет — HANDLE exit_event = func.ptr->exit_event_;
127 Операция — delete func.ptr
128 Записывает в func.ptr значение 0
129 Вызывает ::SetEvent(exit_event)
130 Вызывает ::SleepEx(INFINITE, TRUE)
132 Возвращает 0
```

<a id="sym-2074542"></a>

## asio::detail::apc_function

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_thread.ipp, строка 136 · function

```
void __stdcall asio::detail::apc_function(ULONG)
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-2074543"></a>

## asio::detail::apc_function

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_thread.ipp, строка 138 · function

```
void __stdcall asio::detail::apc_function(ULONG_PTR)
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-2074544"></a>

## asio::detail::win_tss_ptr_create

Source/ThirdParty/asio/1.30.2/asio/detail/impl/win_tss_ptr.ipp, строка 31 · function

```
DWORD asio::detail::win_tss_ptr_create()
```

AST · строки 31–48

```
33 Ветка препроцессора — #if defined(UNDER_CE)
34   Объявляет — const DWORD out_of_indexes = 0xFFFFFFFF;
35   Ветка препроцессора — #else
36     Объявляет — const DWORD out_of_indexes = TLS_OUT_OF_INDEXES;
39 Объявляет — DWORD tss_key = ::TlsAlloc();
40 Если (tss_key == out_of_indexes)
42   Объявляет — DWORD last_error = ::GetLastError();
43   Объявляет — asio::error_code ec(last_error, asio::error::get_system_category());
45   Вызывает asio::detail::throw_error(ec, "tss")
47 Возвращает tss_key
```

<a id="sym-2074545"></a>

## asio::detail::winrt_ssocket_service_base::winrt_ssocket_service_base

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 32 · function

```
asio::detail::winrt_ssocket_service_base::winrt_ssocket_service_base(execution_context & context)
```

AST · строки 32–39

```
34 Инициализирует — : scheduler_(use_service<scheduler_impl>(context)), async_manager_(use_service<winrt_async_manager>(context)), mutex_(), impl_list_(0)
38 Пустое тело функции.
```

<a id="sym-2074546"></a>

## asio::detail::winrt_ssocket_service_base::base_shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 41 · function

```
void asio::detail::winrt_ssocket_service_base::base_shutdown()
```

AST · строки 41–52

```
44 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
45 Объявляет — base_implementation_type* impl = impl_list_;
46 Цикл с условием — while (impl)
48   Объявляет — asio::error_code ignored_ec;
49   Вызывает close(*impl, ignored_ec)
50   Записывает в impl значение impl->next_
```

<a id="sym-2074547"></a>

## asio::detail::winrt_ssocket_service_base::construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 54 · function

```
void asio::detail::winrt_ssocket_service_base::construct(winrt_ssocket_service_base::base_implementation_type & impl)
```

AST · строки 54–64

```
58 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
59 Записывает в impl.next_ значение impl_list_
60 Записывает в impl.prev_ значение 0
61 Если (impl_list_)
62   Записывает в impl_list_->prev_ значение &impl
63 Записывает в impl_list_ значение &impl
```

<a id="sym-2074548"></a>

## asio::detail::winrt_ssocket_service_base::base_move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 66 · function

```
void asio::detail::winrt_ssocket_service_base::base_move_construct(winrt_ssocket_service_base::base_implementation_type & impl,winrt_ssocket_service_base::base_implementation_type & other_impl)
```

AST · строки 66–81

```
71 Записывает в impl.socket_ значение other_impl.socket_
72 Записывает в other_impl.socket_ значение nullptr
75 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
76 Записывает в impl.next_ значение impl_list_
77 Записывает в impl.prev_ значение 0
78 Если (impl_list_)
79   Записывает в impl_list_->prev_ значение &impl
80 Записывает в impl_list_ значение &impl
```

<a id="sym-2074549"></a>

## asio::detail::winrt_ssocket_service_base::base_move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 83 · function

```
void asio::detail::winrt_ssocket_service_base::base_move_assign(winrt_ssocket_service_base::base_implementation_type & impl,winrt_ssocket_service_base & other_service,winrt_ssocket_service_base::base_implementation_type & other_impl)
```

AST · строки 83–118

```
88 Объявляет — asio::error_code ignored_ec;
89 Вызывает close(impl, ignored_ec)
91 Если (this != &other_service)
94   Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
95   Если (impl_list_ == &impl)
96     Записывает в impl_list_ значение impl.next_
97   Если (impl.prev_)
98     Записывает в impl.prev_->next_ значение impl.next_
99   Если (impl.next_)
100     Записывает в impl.next_->prev_ значение impl.prev_
101   Записывает в impl.next_ значение 0
102   Записывает в impl.prev_ значение 0
105 Записывает в impl.socket_ значение other_impl.socket_
106 Записывает в other_impl.socket_ значение nullptr
108 Если (this != &other_service)
111   Объявляет — asio::detail::mutex::scoped_lock lock(other_service.mutex_);
112   Записывает в impl.next_ значение other_service.impl_list_
113   Записывает в impl.prev_ значение 0
114   Если (other_service.impl_list_)
115     Записывает в other_service.impl_list_->prev_ значение &impl
116   Записывает в other_service.impl_list_ значение &impl
```

<a id="sym-2074550"></a>

## asio::detail::winrt_ssocket_service_base::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 120 · function

```
void asio::detail::winrt_ssocket_service_base::destroy(winrt_ssocket_service_base::base_implementation_type & impl)
```

AST · строки 120–136

```
123 Объявляет — asio::error_code ignored_ec;
124 Вызывает close(impl, ignored_ec)
127 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
128 Если (impl_list_ == &impl)
129   Записывает в impl_list_ значение impl.next_
130 Если (impl.prev_)
131   Записывает в impl.prev_->next_ значение impl.next_
132 Если (impl.next_)
133   Записывает в impl.next_->prev_ значение impl.prev_
134 Записывает в impl.next_ значение 0
135 Записывает в impl.prev_ значение 0
```

<a id="sym-2074551"></a>

## asio::detail::winrt_ssocket_service_base::close

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 138 · function

```
asio::error_code asio::detail::winrt_ssocket_service_base::close(winrt_ssocket_service_base::base_implementation_type & impl,asio::error_code & ec)
```

AST · строки 138–146

```
142 Операция — delete impl.socket_
143 Записывает в impl.socket_ значение nullptr
144 Записывает в ec значение asio::error_code()
145 Возвращает ec
```

<a id="sym-2074552"></a>

## asio::detail::winrt_ssocket_service_base::release

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 149 · function

```
winrt_ssocket_service_base::native_handle_type asio::detail::winrt_ssocket_service_base::release(winrt_ssocket_service_base::base_implementation_type & impl,asio::error_code & ec)
```

AST · строки 149–163

```
153 Если (!is_open(impl))
154   Возвращает nullptr
156 Вызывает cancel(impl, ec)
157 Если (ec)
158   Возвращает nullptr
160 Объявляет — native_handle_type tmp = impl.socket_;
161 Записывает в impl.socket_ значение nullptr
162 Возвращает tmp
```

<a id="sym-2074553"></a>

## asio::detail::winrt_ssocket_service_base::do_get_endpoint

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 165 · function

```
std::size_t asio::detail::winrt_ssocket_service_base::do_get_endpoint(const base_implementation_type & impl,bool local,void * addr,std::size_t addr_len,asio::error_code & ec) const
```

AST с фрагментами · строки 165–228

```
169 Если (!is_open(impl))
171   Записывает в ec значение asio::error::bad_descriptor
172   Возвращает addr_len
175 Защищённый блок — try
177   Объявляет — std::string addr_string = winrt_utils::string(local ? impl.socket_->Information->LocalAddress->CanonicalName : impl.socket_->Information->RemoteAddress->CanonicalName);
180   Объявляет — unsigned short port = winrt_utils::integer(local ? impl.socket_->Information->LocalPort : impl.socket_->Information->RemotePort);
183   Объявляет — unsigned long scope = 0;
185   Выбор ветви — switch (static_cast<const socket_addr_type*>(addr)->sa_family)
187     Ветка ASIO_OS_DEF(AF_INET)
188       Если (addr_len < sizeof(sockaddr_in4_type))
190         Записывает в ec значение asio::error::invalid_argument
191         Возвращает addr_len
193       Иначе
195         Вызывает socket_ops::inet_pton(ASIO_OS_DEF(AF_INET), addr_string.c_str(), &reinterpret_cast<sockaddr_in4_type*>(addr)->sin_addr, &scope, ec)
197         Записывает в reinterpret_cast<sockaddr_in4_type*>(addr)->sin_port значение socket_ops::host_to_network_short(port)
199         Записывает в ec значение asio::error_code()
200         Возвращает sizeof(sockaddr_in4_type)
202     Ветка ASIO_OS_DEF(AF_INET6)
203       Если (addr_len < sizeof(sockaddr_in6_type))
205         Записывает в ec значение asio::error::invalid_argument
206         Возвращает addr_len
208       Иначе
210         Вызывает socket_ops::inet_pton(ASIO_OS_DEF(AF_INET6), addr_string.c_str(), &reinterpret_cast<sockaddr_in6_type*>(addr)->sin6_addr, &scope, ec)
212         Записывает в reinterpret_cast<sockaddr_in6_type*>(addr)->sin6_port значение socket_ops::host_to_network_short(port)
214         Записывает в ec значение asio::error_code()
215         Возвращает sizeof(sockaddr_in6_type)
217     Ветка default
218       Записывает в ec значение asio::error::address_family_not_supported
219       Возвращает addr_len
222   Обработчик исключения — catch (Platform::Exception^ e)
224     Записывает в ec значение asio::error_code(e->HResult, asio::system_category())
226     Возвращает addr_len
```

<a id="sym-2074554"></a>

## asio::detail::winrt_ssocket_service_base::do_set_option

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 230 · function

```
asio::error_code asio::detail::winrt_ssocket_service_base::do_set_option(winrt_ssocket_service_base::base_implementation_type & impl,int level,int optname,const void * optval,std::size_t optlen,asio::error_code & ec)
```

AST с фрагментами · строки 230–285

```
235 Если (!is_open(impl))
237   Записывает в ec значение asio::error::bad_descriptor
238   Возвращает ec
241 Защищённый блок — try
243   Если (level == ASIO_OS_DEF(SOL_SOCKET) && optname == ASIO_OS_DEF(SO_KEEPALIVE))
246     Если (optlen == sizeof(int))
248       Объявляет — int value = 0;
249       Вызывает std::memcpy(&value, optval, optlen)
250       Записывает в impl.socket_->Control->KeepAlive значение !!value
251       Записывает в ec значение asio::error_code()
253     Иначе
255       Записывает в ec значение asio::error::invalid_argument
258   Иначе
258     Если (level == ASIO_OS_DEF(IPPROTO_TCP) && optname == ASIO_OS_DEF(TCP_NODELAY))
261       Если (optlen == sizeof(int))
263         Объявляет — int value = 0;
264         Вызывает std::memcpy(&value, optval, optlen)
265         Записывает в impl.socket_->Control->NoDelay значение !!value
266         Записывает в ec значение asio::error_code()
268       Иначе
270         Записывает в ec значение asio::error::invalid_argument
273     Иначе
275       Записывает в ec значение asio::error::invalid_argument
278   Обработчик исключения — catch (Platform::Exception^ e)
280     Записывает в ec значение asio::error_code(e->HResult, asio::system_category())
284 Возвращает ec
```

<a id="sym-2074555"></a>

## asio::detail::winrt_ssocket_service_base::do_get_option

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 287 · function

```
void asio::detail::winrt_ssocket_service_base::do_get_option(const winrt_ssocket_service_base::base_implementation_type & impl,int level,int optname,void * optval,std::size_t * optlen,asio::error_code & ec) const
```

AST с фрагментами · строки 287–340

```
292 Если (!is_open(impl))
294   Записывает в ec значение asio::error::bad_descriptor
295   Завершает вызов без значения
298 Защищённый блок — try
300   Если (level == ASIO_OS_DEF(SOL_SOCKET) && optname == ASIO_OS_DEF(SO_KEEPALIVE))
303     Если (*optlen >= sizeof(int))
305       Объявляет — int value = impl.socket_->Control->KeepAlive ? 1 : 0;
306       Вызывает std::memcpy(optval, &value, sizeof(int))
307       Записывает в *optlen значение sizeof(int)
308       Записывает в ec значение asio::error_code()
310     Иначе
312       Записывает в ec значение asio::error::invalid_argument
315   Иначе
315     Если (level == ASIO_OS_DEF(IPPROTO_TCP) && optname == ASIO_OS_DEF(TCP_NODELAY))
318       Если (*optlen >= sizeof(int))
320         Объявляет — int value = impl.socket_->Control->NoDelay ? 1 : 0;
321         Вызывает std::memcpy(optval, &value, sizeof(int))
322         Записывает в *optlen значение sizeof(int)
323         Записывает в ec значение asio::error_code()
325       Иначе
327         Записывает в ec значение asio::error::invalid_argument
330     Иначе
332       Записывает в ec значение asio::error::invalid_argument
335   Обработчик исключения — catch (Platform::Exception^ e)
337     Записывает в ec значение asio::error_code(e->HResult, asio::system_category())
```

<a id="sym-2074556"></a>

## asio::detail::winrt_ssocket_service_base::do_connect

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 342 · function

```
asio::error_code asio::detail::winrt_ssocket_service_base::do_connect(winrt_ssocket_service_base::base_implementation_type & impl,const void * addr,asio::error_code & ec)
```

AST с фрагментами · строки 342–389

```
346 Если (!is_open(impl))
348   Записывает в ec значение asio::error::bad_descriptor
349   Возвращает ec
352 Объявляет — char addr_string[max_addr_v6_str_len];
353 Объявляет — unsigned short port;
354 Выбор ветви — switch (static_cast<const socket_addr_type*>(addr)->sa_family)
356   Ветка ASIO_OS_DEF(AF_INET)
357     Вызывает socket_ops::inet_ntop(ASIO_OS_DEF(AF_INET), &reinterpret_cast<const sockaddr_in4_type*>(addr)->sin_addr, addr_string, sizeof(addr_string), 0, ec)
360     Записывает в port значение socket_ops::network_to_host_short( reinterpret_cast<const sockaddr_in4_type*>(addr)->sin_port)
362     Выходит из ближайшего цикла или switch — break;
363   Ветка ASIO_OS_DEF(AF_INET6)
364     Вызывает socket_ops::inet_ntop(ASIO_OS_DEF(AF_INET6), &reinterpret_cast<const sockaddr_in6_type*>(addr)->sin6_addr, addr_string, sizeof(addr_string), 0, ec)
367     Записывает в port значение socket_ops::network_to_host_short( reinterpret_cast<const sockaddr_in6_type*>(addr)->sin6_port)
369     Выходит из ближайшего цикла или switch — break;
370   Ветка default
371     Записывает в ec значение asio::error::address_family_not_supported
372     Возвращает ec
375 Если (!ec)
375   Защищённый блок — try
377     Вызывает async_manager_.sync(impl.socket_->ConnectAsync( ref new Windows::Networking::HostName( winrt_utils::string(addr_string)), winrt_utils::string(port)), ec)
382     Обработчик исключения — catch (Platform::Exception^ e)
384       Записывает в ec значение asio::error_code(e->HResult, asio::system_category())
388 Возвращает ec
```

<a id="sym-2074557"></a>

## asio::detail::winrt_ssocket_service_base::start_connect_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 391 · function

```
void asio::detail::winrt_ssocket_service_base::start_connect_op(winrt_ssocket_service_base::base_implementation_type & impl,const void * addr,winrt_async_op<void> * op,bool is_continuation)
```

AST с фрагментами · строки 391–444

```
395 Если (!is_open(impl))
397   Записывает в op->ec_ значение asio::error::bad_descriptor
398   Вызывает scheduler_.post_immediate_completion(op, is_continuation)
399   Завершает вызов без значения
402 Объявляет — char addr_string[max_addr_v6_str_len];
403 Объявляет — unsigned short port = 0;
404 Выбор ветви — switch (static_cast<const socket_addr_type*>(addr)->sa_family)
406   Ветка ASIO_OS_DEF(AF_INET)
407     Вызывает socket_ops::inet_ntop(ASIO_OS_DEF(AF_INET), &reinterpret_cast<const sockaddr_in4_type*>(addr)->sin_addr, addr_string, sizeof(addr_string), 0, op->ec_)
410     Записывает в port значение socket_ops::network_to_host_short( reinterpret_cast<const sockaddr_in4_type*>(addr)->sin_port)
412     Выходит из ближайшего цикла или switch — break;
413   Ветка ASIO_OS_DEF(AF_INET6)
414     Вызывает socket_ops::inet_ntop(ASIO_OS_DEF(AF_INET6), &reinterpret_cast<const sockaddr_in6_type*>(addr)->sin6_addr, addr_string, sizeof(addr_string), 0, op->ec_)
417     Записывает в port значение socket_ops::network_to_host_short( reinterpret_cast<const sockaddr_in6_type*>(addr)->sin6_port)
419     Выходит из ближайшего цикла или switch — break;
420   Ветка default
421     Записывает в op->ec_ значение asio::error::address_family_not_supported
422     Выходит из ближайшего цикла или switch — break;
425 Если (op->ec_)
427   Вызывает scheduler_.post_immediate_completion(op, is_continuation)
428   Завершает вызов без значения
431 Защищённый блок — try
433   Вызывает async_manager_.async(impl.socket_->ConnectAsync( ref new Windows::Networking::HostName( winrt_utils::string(addr_string)), winrt_utils::string(port)), op)
438   Обработчик исключения — catch (Platform::Exception^ e)
440     Записывает в op->ec_ значение asio::error_code( e->HResult, asio::system_category())
442     Вызывает scheduler_.post_immediate_completion(op, is_continuation)
```

<a id="sym-2074558"></a>

## asio::detail::winrt_ssocket_service_base::do_send

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 446 · function

```
std::size_t asio::detail::winrt_ssocket_service_base::do_send(winrt_ssocket_service_base::base_implementation_type & impl,const asio::const_buffer & data,socket_base::message_flags flags,asio::error_code & ec)
```

AST с фрагментами · строки 446–483

```
451 Если (flags)
453   Записывает в ec значение asio::error::operation_not_supported
454   Возвращает 0
457 Если (!is_open(impl))
459   Записывает в ec значение asio::error::bad_descriptor
460   Возвращает 0
463 Защищённый блок — try
465   Объявляет — buffer_sequence_adapter<asio::const_buffer, asio::const_buffer> bufs(asio::buffer(data));
468   Если (bufs.all_empty())
470     Записывает в ec значение asio::error_code()
471     Возвращает 0
474   Возвращает async_manager_.sync( impl.socket_->OutputStream->WriteAsync(bufs.buffers()[0]), ec)
477   Обработчик исключения — catch (Platform::Exception^ e)
479     Записывает в ec значение asio::error_code(e->HResult, asio::system_category())
481     Возвращает 0
```

<a id="sym-2074559"></a>

## asio::detail::winrt_ssocket_service_base::start_send_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 485 · function

```
void asio::detail::winrt_ssocket_service_base::start_send_op(winrt_ssocket_service_base::base_implementation_type & impl,const asio::const_buffer & data,socket_base::message_flags flags,winrt_async_op<unsigned int> * op,bool is_continuation)
```

AST с фрагментами · строки 485–524

```
490 Если (flags)
492   Записывает в op->ec_ значение asio::error::operation_not_supported
493   Вызывает scheduler_.post_immediate_completion(op, is_continuation)
494   Завершает вызов без значения
497 Если (!is_open(impl))
499   Записывает в op->ec_ значение asio::error::bad_descriptor
500   Вызывает scheduler_.post_immediate_completion(op, is_continuation)
501   Завершает вызов без значения
504 Защищённый блок — try
506   Объявляет — buffer_sequence_adapter<asio::const_buffer, asio::const_buffer> bufs(asio::buffer(data));
509   Если (bufs.all_empty())
511     Вызывает scheduler_.post_immediate_completion(op, is_continuation)
512     Завершает вызов без значения
515   Вызывает async_manager_.async( impl.socket_->OutputStream->WriteAsync(bufs.buffers()[0]), op)
518   Обработчик исключения — catch (Platform::Exception^ e)
520     Записывает в op->ec_ значение asio::error_code(e->HResult, asio::system_category())
522     Вызывает scheduler_.post_immediate_completion(op, is_continuation)
```

<a id="sym-2074560"></a>

## asio::detail::winrt_ssocket_service_base::do_receive

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 526 · function

```
std::size_t asio::detail::winrt_ssocket_service_base::do_receive(winrt_ssocket_service_base::base_implementation_type & impl,const asio::mutable_buffer & data,socket_base::message_flags flags,asio::error_code & ec)
```

AST с фрагментами · строки 526–573

```
531 Если (flags)
533   Записывает в ec значение asio::error::operation_not_supported
534   Возвращает 0
537 Если (!is_open(impl))
539   Записывает в ec значение asio::error::bad_descriptor
540   Возвращает 0
543 Защищённый блок — try
545   Объявляет — buffer_sequence_adapter<asio::mutable_buffer, asio::mutable_buffer> bufs(asio::buffer(data));
548   Если (bufs.all_empty())
550     Записывает в ec значение asio::error_code()
551     Возвращает 0
554   Вызывает async_manager_.sync( impl.socket_->InputStream->ReadAsync( bufs.buffers()[0], bufs.buffers()[0]->Capacity, Windows::Storage::Streams::InputStreamOptions::Partial), ec)
559   Объявляет — std::size_t bytes_transferred = bufs.buffers()[0]->Length;
560   Если (bytes_transferred == 0 && !ec)
562     Записывает в ec значение asio::error::eof
565   Возвращает bytes_transferred
567   Обработчик исключения — catch (Platform::Exception^ e)
569     Записывает в ec значение asio::error_code(e->HResult, asio::system_category())
571     Возвращает 0
```

<a id="sym-2074561"></a>

## asio::detail::winrt_ssocket_service_base::start_receive_op

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_ssocket_service_base.ipp, строка 575 · function

```
void asio::detail::winrt_ssocket_service_base::start_receive_op(winrt_ssocket_service_base::base_implementation_type & impl,const asio::mutable_buffer & data,socket_base::message_flags flags,winrt_async_op<Windows::Storage::Streams::IBuffer^> * op,bool is_continuation)
```

AST с фрагментами · строки 575–617

```
581 Если (flags)
583   Записывает в op->ec_ значение asio::error::operation_not_supported
584   Вызывает scheduler_.post_immediate_completion(op, is_continuation)
585   Завершает вызов без значения
588 Если (!is_open(impl))
590   Записывает в op->ec_ значение asio::error::bad_descriptor
591   Вызывает scheduler_.post_immediate_completion(op, is_continuation)
592   Завершает вызов без значения
595 Защищённый блок — try
597   Объявляет — buffer_sequence_adapter<asio::mutable_buffer, asio::mutable_buffer> bufs(asio::buffer(data));
600   Если (bufs.all_empty())
602     Вызывает scheduler_.post_immediate_completion(op, is_continuation)
603     Завершает вызов без значения
606   Вызывает async_manager_.async( impl.socket_->InputStream->ReadAsync( bufs.buffers()[0], bufs.buffers()[0]->Capacity, Windows::Storage::Streams::InputStreamOptions::Partial), op)
611   Обработчик исключения — catch (Platform::Exception^ e)
613     Записывает в op->ec_ значение asio::error_code(e->HResult, asio::system_category())
615     Вызывает scheduler_.post_immediate_completion(op, is_continuation)
```

<a id="sym-2074562"></a>

## asio::detail::winrt_timer_scheduler::add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_timer_scheduler.hpp, строка 28 · function

```
void asio::detail::winrt_timer_scheduler::add_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_add_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает do_add_timer_queue(queue)
```

<a id="sym-2074563"></a>

## asio::detail::winrt_timer_scheduler::remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_timer_scheduler.hpp, строка 35 · function

```
void asio::detail::winrt_timer_scheduler::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

Передаёт управление do_remove_timer_queue с аргументами queue. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает do_remove_timer_queue(queue)
```

<a id="sym-2074564"></a>

## asio::detail::winrt_timer_scheduler::schedule_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_timer_scheduler.hpp, строка 41 · function

```
void asio::detail::winrt_timer_scheduler::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

AST · строки 41–57

```
45 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
47 Если (shutdown_)
49   Вызывает scheduler_.post_immediate_completion(op, false)
50   Завершает вызов без значения
53 Объявляет — bool earliest = queue.enqueue_timer(time, timer, op);
54 Вызывает scheduler_.work_started()
55 Если (earliest)
56   Вызывает event_.signal(lock)
```

<a id="sym-2074565"></a>

## asio::detail::winrt_timer_scheduler::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_timer_scheduler.hpp, строка 60 · function

```
std::size_t asio::detail::winrt_timer_scheduler::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled)
```

AST · строки 60–70

```
64 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
65 Объявляет — op_queue<operation> ops;
66 Объявляет — std::size_t n = queue.cancel_timer(timer, ops, max_cancelled);
67 Вызывает lock.unlock()
68 Вызывает scheduler_.post_deferred_completions(ops)
69 Возвращает n
```

<a id="sym-2074566"></a>

## asio::detail::winrt_timer_scheduler::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_timer_scheduler.hpp, строка 73 · function

```
void asio::detail::winrt_timer_scheduler::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & to,typename timer_queue<Time_Traits>::per_timer_data & from)
```

AST · строки 73–83

```
77 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
78 Объявляет — op_queue<operation> ops;
79 Вызывает queue.cancel_timer(to, ops)
80 Вызывает queue.move_timer(to, from)
81 Вызывает lock.unlock()
82 Вызывает scheduler_.post_deferred_completions(ops)
```

<a id="sym-2074567"></a>

## asio::detail::winrt_timer_scheduler::winrt_timer_scheduler

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_timer_scheduler.ipp, строка 30 · function

```
asio::detail::winrt_timer_scheduler::winrt_timer_scheduler(execution_context & context)
```

AST · строки 30–42

```
31 Инициализирует — : execution_context_service_base<winrt_timer_scheduler>(context), scheduler_(use_service<scheduler_impl>(context)), mutex_(), event_(), timer_queues_(), thread_(0), stop_thread_(false), shutdown_(false)
40 Записывает в thread_ значение new asio::detail::thread( bind_handler(&winrt_timer_scheduler::call_run_thread, this))
```

<a id="sym-2074568"></a>

## asio::detail::winrt_timer_scheduler::~winrt_timer_scheduler

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_timer_scheduler.ipp, строка 44 · function

```
asio::detail::winrt_timer_scheduler::~winrt_timer_scheduler()
```

Передаёт управление shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает shutdown()
```

<a id="sym-2074569"></a>

## asio::detail::winrt_timer_scheduler::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_timer_scheduler.ipp, строка 49 · function

```
void asio::detail::winrt_timer_scheduler::shutdown()
```

AST · строки 49–67

```
51 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
52 Записывает в shutdown_ значение true
53 Записывает в stop_thread_ значение true
54 Вызывает event_.signal(lock)
55 Вызывает lock.unlock()
57 Если (thread_)
59   Вызывает thread_->join()
60   Операция — delete thread_
61   Записывает в thread_ значение 0
64 Объявляет — op_queue<operation> ops;
65 Вызывает timer_queues_.get_all_timers(ops)
66 Вызывает scheduler_.abandon_operations(ops)
```

<a id="sym-2074570"></a>

## asio::detail::winrt_timer_scheduler::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_timer_scheduler.ipp, строка 69 · function

```
void asio::detail::winrt_timer_scheduler::notify_fork(execution_context::fork_event)
```

AST · строки 69–71

```
70 Пустое тело функции.
```

<a id="sym-2074571"></a>

## asio::detail::winrt_timer_scheduler::init_task

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_timer_scheduler.ipp, строка 73 · function

```
void asio::detail::winrt_timer_scheduler::init_task()
```

AST · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-2074572"></a>

## asio::detail::winrt_timer_scheduler::run_thread

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_timer_scheduler.ipp, строка 77 · function

```
void asio::detail::winrt_timer_scheduler::run_thread()
```

AST · строки 77–95

```
79 Объявляет — asio::detail::mutex::scoped_lock lock(mutex_);
80 Цикл с условием — while (!stop_thread_)
82   Объявляет — const long max_wait_duration = 5 * 60 * 1000000;
83   Объявляет — long wait_duration = timer_queues_.wait_duration_usec(max_wait_duration);
84   Вызывает event_.wait_for_usec(lock, wait_duration)
85   Вызывает event_.clear(lock)
86   Объявляет — op_queue<operation> ops;
87   Вызывает timer_queues_.get_ready_timers(ops)
88   Если (!ops.empty())
90     Вызывает lock.unlock()
91     Вызывает scheduler_.post_deferred_completions(ops)
92     Вызывает lock.lock()
```

<a id="sym-2074573"></a>

## asio::detail::winrt_timer_scheduler::call_run_thread

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_timer_scheduler.ipp, строка 97 · function

```
void asio::detail::winrt_timer_scheduler::call_run_thread(winrt_timer_scheduler * scheduler)
```

Передаёт управление scheduler->run_thread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает scheduler->run_thread()
```

<a id="sym-2074574"></a>

## asio::detail::winrt_timer_scheduler::do_add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_timer_scheduler.ipp, строка 102 · function

```
void asio::detail::winrt_timer_scheduler::do_add_timer_queue(timer_queue_base & queue)
```

AST · строки 102–106

```
104 Объявляет — mutex::scoped_lock lock(mutex_);
105 Вызывает timer_queues_.insert(&queue)
```

<a id="sym-2074575"></a>

## asio::detail::winrt_timer_scheduler::do_remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winrt_timer_scheduler.ipp, строка 108 · function

```
void asio::detail::winrt_timer_scheduler::do_remove_timer_queue(timer_queue_base & queue)
```

AST · строки 108–112

```
110 Объявляет — mutex::scoped_lock lock(mutex_);
111 Вызывает timer_queues_.erase(&queue)
```

<a id="sym-2074576"></a>

## asio::detail::winsock_init_base::startup

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winsock_init.ipp, строка 32 · function

```
void asio::detail::winsock_init_base::startup(data & d,unsigned char major,unsigned char minor)
```

AST · строки 32–41

```
35 Если (::InterlockedIncrement(&d.init_count_) == 1)
37   Объявляет — WSADATA wsa_data;
38   Объявляет — long result = ::WSAStartup(MAKEWORD(major, minor), &wsa_data);
39   Вызывает ::InterlockedExchange(&d.result_, result)
```

<a id="sym-2074577"></a>

## asio::detail::winsock_init_base::manual_startup

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winsock_init.ipp, строка 43 · function

```
void asio::detail::winsock_init_base::manual_startup(data & d)
```

AST · строки 43–49

```
45 Если (::InterlockedIncrement(&d.init_count_) == 1)
47   Вызывает ::InterlockedExchange(&d.result_, 0)
```

<a id="sym-2074578"></a>

## asio::detail::winsock_init_base::cleanup

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winsock_init.ipp, строка 51 · function

```
void asio::detail::winsock_init_base::cleanup(data & d)
```

AST · строки 51–57

```
53 Если (::InterlockedDecrement(&d.init_count_) == 0)
55   Вызывает ::WSACleanup()
```

<a id="sym-2074579"></a>

## asio::detail::winsock_init_base::manual_cleanup

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winsock_init.ipp, строка 59 · function

```
void asio::detail::winsock_init_base::manual_cleanup(data & d)
```

AST · строки 59–62

```
61 Вызывает ::InterlockedDecrement(&d.init_count_)
```

<a id="sym-2074580"></a>

## asio::detail::winsock_init_base::throw_on_error

Source/ThirdParty/asio/1.30.2/asio/detail/impl/winsock_init.ipp, строка 64 · function

```
void asio::detail::winsock_init_base::throw_on_error(data & d)
```

AST · строки 64–73

```
66 Объявляет — long result = ::InterlockedExchangeAdd(&d.result_, 0);
67 Если (result != 0)
69   Объявляет — asio::error_code ec(result, asio::error::get_system_category());
71   Вызывает asio::detail::throw_error(ec, "winsock")
```

<a id="sym-2074581"></a>

## asio::detail::initiate_defer::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_defer.hpp, строка 37 · function

```
void asio::detail::initiate_defer::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<associated_executor_t<decay_t<CompletionHandler>>>::value> * =0) const
```

AST · строки 37–57

```
44 Объявляет — associated_executor_t<decay_t<CompletionHandler>> ex( (get_associated_executor)(handler));
47 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
50 Вызывает asio::prefer( asio::require(ex, execution::blocking.never), execution::relationship.continuation, execution::allocator(alloc) ).execute( asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)))
```

<a id="sym-2074582"></a>

## asio::detail::initiate_defer::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_defer.hpp, строка 60 · function

```
void asio::detail::initiate_defer::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<associated_executor_t<decay_t<CompletionHandler>>>::value> * =0) const
```

AST · строки 60–75

```
67 Объявляет — associated_executor_t<decay_t<CompletionHandler>> ex( (get_associated_executor)(handler));
70 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
73 Вызывает ex.defer(asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)), alloc)
```

<a id="sym-2074583"></a>

## asio::detail::initiate_defer_with_executor::initiate_defer_with_executor

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_defer.hpp, строка 84 · function

```
asio::detail::initiate_defer_with_executor::initiate_defer_with_executor(const Executor & ex)
```

AST · строки 84–87

```
85 Инициализирует — : ex_(ex)
86 Пустое тело функции.
```

<a id="sym-2074584"></a>

## asio::detail::initiate_defer_with_executor::get_executor

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_defer.hpp, строка 89 · function

```
executor_type asio::detail::initiate_defer_with_executor::get_executor() const
```

AST · строки 89–92

```
91 Возвращает ex_
```

<a id="sym-2074585"></a>

## asio::detail::initiate_defer_with_executor::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_defer.hpp, строка 95 · function

```
void asio::detail::initiate_defer_with_executor::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<!detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 95–118

```
108 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
111 Вызывает asio::prefer( asio::require(ex_, execution::blocking.never), execution::relationship.continuation, execution::allocator(alloc) ).execute( asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)))
```

<a id="sym-2074586"></a>

## asio::detail::initiate_defer_with_executor::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_defer.hpp, строка 121 · function

```
void asio::detail::initiate_defer_with_executor::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 121–149

```
134 Операция — typedef decay_t<CompletionHandler> handler_t;
136 Операция — typedef associated_executor_t<handler_t, Executor> handler_ex_t;
137 Объявляет — handler_ex_t handler_ex((get_associated_executor)(handler, ex_));
139 Объявляет — associated_allocator_t<handler_t> alloc( (get_associated_allocator)(handler));
142 Вызывает asio::prefer( asio::require(ex_, execution::blocking.never), execution::relationship.continuation, execution::allocator(alloc) ).execute( detail::work_dispatcher<handler_t, handler_ex_t>( static_cast<CompletionHandler&&>(handler), handler_ex))
```

<a id="sym-2074587"></a>

## asio::detail::initiate_defer_with_executor::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_defer.hpp, строка 152 · function

```
void asio::detail::initiate_defer_with_executor::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<!detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 152–170

```
165 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
168 Вызывает ex_.defer(asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)), alloc)
```

<a id="sym-2074588"></a>

## asio::detail::initiate_defer_with_executor::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_defer.hpp, строка 173 · function

```
void asio::detail::initiate_defer_with_executor::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 173–196

```
186 Операция — typedef decay_t<CompletionHandler> handler_t;
188 Операция — typedef associated_executor_t<handler_t, Executor> handler_ex_t;
189 Объявляет — handler_ex_t handler_ex((get_associated_executor)(handler, ex_));
191 Объявляет — associated_allocator_t<handler_t> alloc( (get_associated_allocator)(handler));
194 Вызывает ex_.defer(detail::work_dispatcher<handler_t, handler_ex_t>( static_cast<CompletionHandler&&>(handler), handler_ex), alloc)
```

<a id="sym-2074589"></a>

## asio::detail::initiate_dispatch::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_dispatch.hpp, строка 35 · function

```
void asio::detail::initiate_dispatch::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<associated_executor_t<decay_t<CompletionHandler>>>::value> * =0) const
```

AST · строки 35–51

```
42 Объявляет — associated_executor_t<decay_t<CompletionHandler>> ex( (get_associated_executor)(handler));
45 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
48 Вызывает asio::prefer(ex, execution::allocator(alloc)).execute( asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)))
```

<a id="sym-2074590"></a>

## asio::detail::initiate_dispatch::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_dispatch.hpp, строка 54 · function

```
void asio::detail::initiate_dispatch::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<associated_executor_t<decay_t<CompletionHandler>>>::value> * =0) const
```

AST · строки 54–69

```
61 Объявляет — associated_executor_t<decay_t<CompletionHandler>> ex( (get_associated_executor)(handler));
64 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
67 Вызывает ex.dispatch(asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)), alloc)
```

<a id="sym-2074591"></a>

## asio::detail::initiate_dispatch_with_executor::initiate_dispatch_with_executor

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_dispatch.hpp, строка 78 · function

```
asio::detail::initiate_dispatch_with_executor::initiate_dispatch_with_executor(const Executor & ex)
```

AST · строки 78–81

```
79 Инициализирует — : ex_(ex)
80 Пустое тело функции.
```

<a id="sym-2074592"></a>

## asio::detail::initiate_dispatch_with_executor::get_executor

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_dispatch.hpp, строка 83 · function

```
executor_type asio::detail::initiate_dispatch_with_executor::get_executor() const
```

AST · строки 83–86

```
85 Возвращает ex_
```

<a id="sym-2074593"></a>

## asio::detail::initiate_dispatch_with_executor::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_dispatch.hpp, строка 89 · function

```
void asio::detail::initiate_dispatch_with_executor::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<!detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 89–108

```
102 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
105 Вызывает asio::prefer(ex_, execution::allocator(alloc)).execute( asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)))
```

<a id="sym-2074594"></a>

## asio::detail::initiate_dispatch_with_executor::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_dispatch.hpp, строка 111 · function

```
void asio::detail::initiate_dispatch_with_executor::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 111–135

```
124 Операция — typedef decay_t<CompletionHandler> handler_t;
126 Операция — typedef associated_executor_t<handler_t, Executor> handler_ex_t;
127 Объявляет — handler_ex_t handler_ex((get_associated_executor)(handler, ex_));
129 Объявляет — associated_allocator_t<handler_t> alloc( (get_associated_allocator)(handler));
132 Вызывает asio::prefer(ex_, execution::allocator(alloc)).execute( detail::work_dispatcher<handler_t, handler_ex_t>( static_cast<CompletionHandler&&>(handler), handler_ex))
```

<a id="sym-2074595"></a>

## asio::detail::initiate_dispatch_with_executor::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_dispatch.hpp, строка 138 · function

```
void asio::detail::initiate_dispatch_with_executor::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<!detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 138–156

```
151 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
154 Вызывает ex_.dispatch(asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)), alloc)
```

<a id="sym-2074596"></a>

## asio::detail::initiate_dispatch_with_executor::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_dispatch.hpp, строка 159 · function

```
void asio::detail::initiate_dispatch_with_executor::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 159–182

```
172 Операция — typedef decay_t<CompletionHandler> handler_t;
174 Операция — typedef associated_executor_t<handler_t, Executor> handler_ex_t;
175 Объявляет — handler_ex_t handler_ex((get_associated_executor)(handler, ex_));
177 Объявляет — associated_allocator_t<handler_t> alloc( (get_associated_allocator)(handler));
180 Вызывает ex_.dispatch(detail::work_dispatcher<handler_t, handler_ex_t>( static_cast<CompletionHandler&&>(handler), handler_ex), alloc)
```

<a id="sym-2074597"></a>

## asio::detail::initiate_post::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_post.hpp, строка 37 · function

```
void asio::detail::initiate_post::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<associated_executor_t<decay_t<CompletionHandler>>>::value> * =0) const
```

AST · строки 37–57

```
44 Объявляет — associated_executor_t<decay_t<CompletionHandler>> ex( (get_associated_executor)(handler));
47 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
50 Вызывает asio::prefer( asio::require(ex, execution::blocking.never), execution::relationship.fork, execution::allocator(alloc) ).execute( asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)))
```

<a id="sym-2074598"></a>

## asio::detail::initiate_post::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_post.hpp, строка 60 · function

```
void asio::detail::initiate_post::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<associated_executor_t<decay_t<CompletionHandler>>>::value> * =0) const
```

AST · строки 60–75

```
67 Объявляет — associated_executor_t<decay_t<CompletionHandler>> ex( (get_associated_executor)(handler));
70 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
73 Вызывает ex.post(asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)), alloc)
```

<a id="sym-2074599"></a>

## asio::detail::initiate_post_with_executor::initiate_post_with_executor

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_post.hpp, строка 84 · function

```
asio::detail::initiate_post_with_executor::initiate_post_with_executor(const Executor & ex)
```

AST · строки 84–87

```
85 Инициализирует — : ex_(ex)
86 Пустое тело функции.
```

<a id="sym-2074600"></a>

## asio::detail::initiate_post_with_executor::get_executor

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_post.hpp, строка 89 · function

```
executor_type asio::detail::initiate_post_with_executor::get_executor() const
```

AST · строки 89–92

```
91 Возвращает ex_
```

<a id="sym-2074601"></a>

## asio::detail::initiate_post_with_executor::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_post.hpp, строка 95 · function

```
void asio::detail::initiate_post_with_executor::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<!detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 95–118

```
108 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
111 Вызывает asio::prefer( asio::require(ex_, execution::blocking.never), execution::relationship.fork, execution::allocator(alloc) ).execute( asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)))
```

<a id="sym-2074602"></a>

## asio::detail::initiate_post_with_executor::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_post.hpp, строка 121 · function

```
void asio::detail::initiate_post_with_executor::operator ()(CompletionHandler && handler,enable_if_t<execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 121–149

```
134 Операция — typedef decay_t<CompletionHandler> handler_t;
136 Операция — typedef associated_executor_t<handler_t, Executor> handler_ex_t;
137 Объявляет — handler_ex_t handler_ex((get_associated_executor)(handler, ex_));
139 Объявляет — associated_allocator_t<handler_t> alloc( (get_associated_allocator)(handler));
142 Вызывает asio::prefer( asio::require(ex_, execution::blocking.never), execution::relationship.fork, execution::allocator(alloc) ).execute( detail::work_dispatcher<handler_t, handler_ex_t>( static_cast<CompletionHandler&&>(handler), handler_ex))
```

<a id="sym-2074603"></a>

## asio::detail::initiate_post_with_executor::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_post.hpp, строка 152 · function

```
void asio::detail::initiate_post_with_executor::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<!detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 152–170

```
165 Объявляет — associated_allocator_t<decay_t<CompletionHandler>> alloc( (get_associated_allocator)(handler));
168 Вызывает ex_.post(asio::detail::bind_handler( static_cast<CompletionHandler&&>(handler)), alloc)
```

<a id="sym-2074604"></a>

## asio::detail::initiate_post_with_executor::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/initiate_post.hpp, строка 173 · function

```
void asio::detail::initiate_post_with_executor::operator ()(CompletionHandler && handler,enable_if_t<!execution::is_executor<conditional_t<true,executor_type,CompletionHandler>>::value> * =0,enable_if_t<detail::is_work_dispatcher_required<decay_t<CompletionHandler>,Executor>::value> * =0) const
```

AST · строки 173–196

```
186 Операция — typedef decay_t<CompletionHandler> handler_t;
188 Операция — typedef associated_executor_t<handler_t, Executor> handler_ex_t;
189 Объявляет — handler_ex_t handler_ex((get_associated_executor)(handler, ex_));
191 Объявляет — associated_allocator_t<handler_t> alloc( (get_associated_allocator)(handler));
194 Вызывает ex_.post(detail::work_dispatcher<handler_t, handler_ex_t>( static_cast<CompletionHandler&&>(handler), handler_ex), alloc)
```

<a id="sym-2074605"></a>

## asio::detail::io_control::bytes_readable::bytes_readable

Source/ThirdParty/asio/1.30.2/asio/detail/io_control.hpp, строка 33 · function

```
asio::detail::io_control::bytes_readable::bytes_readable()
```

AST · строки 33–36

```
34 Инициализирует — : value_(0)
35 Пустое тело функции.
```

<a id="sym-2074606"></a>

## asio::detail::io_control::bytes_readable::bytes_readable

Source/ThirdParty/asio/1.30.2/asio/detail/io_control.hpp, строка 39 · function

```
asio::detail::io_control::bytes_readable::bytes_readable(std::size_t value)
```

AST · строки 39–42

```
40 Инициализирует — : value_(static_cast<detail::ioctl_arg_type>(value))
41 Пустое тело функции.
```

<a id="sym-2074607"></a>

## asio::detail::io_control::bytes_readable::name

Source/ThirdParty/asio/1.30.2/asio/detail/io_control.hpp, строка 45 · function

```
int asio::detail::io_control::bytes_readable::name() const
```

AST · строки 45–48

```
47 Возвращает static_cast<int>(ASIO_OS_DEF(FIONREAD))
```

<a id="sym-2074608"></a>

## asio::detail::io_control::bytes_readable::set

Source/ThirdParty/asio/1.30.2/asio/detail/io_control.hpp, строка 51 · function

```
void asio::detail::io_control::bytes_readable::set(std::size_t value)
```

AST · строки 51–54

```
53 Записывает в value_ значение static_cast<detail::ioctl_arg_type>(value)
```

<a id="sym-2074609"></a>

## asio::detail::io_control::bytes_readable::get

Source/ThirdParty/asio/1.30.2/asio/detail/io_control.hpp, строка 57 · function

```
std::size_t asio::detail::io_control::bytes_readable::get() const
```

AST · строки 57–60

```
59 Возвращает static_cast<std::size_t>(value_)
```

<a id="sym-2074610"></a>

## asio::detail::io_control::bytes_readable::data

Source/ThirdParty/asio/1.30.2/asio/detail/io_control.hpp, строка 63 · function

```
detail::ioctl_arg_type * asio::detail::io_control::bytes_readable::data()
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 63–66

```
65 Возвращает &value_
```

<a id="sym-2074611"></a>

## asio::detail::io_control::bytes_readable::data

Source/ThirdParty/asio/1.30.2/asio/detail/io_control.hpp, строка 69 · function

```
const detail::ioctl_arg_type * asio::detail::io_control::bytes_readable::data() const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 69–72

```
71 Возвращает &value_
```

<a id="sym-2074612"></a>

## asio::detail::io_object_impl::io_object_impl

Source/ThirdParty/asio/1.30.2/asio/detail/io_object_impl.hpp, строка 46 · function

```
asio::detail::io_object_impl::io_object_impl(int,const executor_type & ex)
```

AST · строки 46–52

```
47 Инициализирует — : service_(&asio::use_service<IoObjectService>( io_object_impl::get_context(ex))), executor_(ex)
51 Вызывает service_->construct(implementation_)
```

<a id="sym-2074613"></a>

## asio::detail::io_object_impl::io_object_impl

Source/ThirdParty/asio/1.30.2/asio/detail/io_object_impl.hpp, строка 56 · function

```
asio::detail::io_object_impl::io_object_impl(int,int,ExecutionContext & context)
```

AST · строки 56–61

```
57 Инициализирует — : service_(&asio::use_service<IoObjectService>(context)), executor_(context.get_executor())
60 Вызывает service_->construct(implementation_)
```

<a id="sym-2074614"></a>

## asio::detail::io_object_impl::io_object_impl

Source/ThirdParty/asio/1.30.2/asio/detail/io_object_impl.hpp, строка 64 · function

```
asio::detail::io_object_impl::io_object_impl(io_object_impl && other)
```

AST · строки 64–69

```
65 Инициализирует — : service_(&other.get_service()), executor_(other.get_executor())
68 Вызывает service_->move_construct(implementation_, other.implementation_)
```

<a id="sym-2074615"></a>

## asio::detail::io_object_impl::io_object_impl

Source/ThirdParty/asio/1.30.2/asio/detail/io_object_impl.hpp, строка 73 · function

```
asio::detail::io_object_impl::io_object_impl(io_object_impl<IoObjectService,Executor1> && other)
```

AST · строки 73–78

```
74 Инициализирует — : service_(&other.get_service()), executor_(other.get_executor())
77 Вызывает service_->move_construct(implementation_, other.get_implementation())
```

<a id="sym-2074616"></a>

## asio::detail::io_object_impl::io_object_impl

Source/ThirdParty/asio/1.30.2/asio/detail/io_object_impl.hpp, строка 82 · function

```
asio::detail::io_object_impl::io_object_impl(io_object_impl<IoObjectService1,Executor1> && other)
```

AST · строки 82–89

```
83 Инициализирует — : service_(&asio::use_service<IoObjectService>( io_object_impl::get_context(other.get_executor()))), executor_(other.get_executor())
87 Вызывает service_->converting_move_construct(implementation_, other.get_service(), other.get_implementation())
```

<a id="sym-2074617"></a>

## asio::detail::io_object_impl::~io_object_impl

Source/ThirdParty/asio/1.30.2/asio/detail/io_object_impl.hpp, строка 92 · function

```
asio::detail::io_object_impl::~io_object_impl()
```

Передаёт управление service_->destroy с аргументами implementation_. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает service_->destroy(implementation_)
```

<a id="sym-2074618"></a>

## asio::detail::io_object_impl::operator =

Source/ThirdParty/asio/1.30.2/asio/detail/io_object_impl.hpp, строка 98 · function

```
io_object_impl & asio::detail::io_object_impl::operator =(io_object_impl && other)
```

Границы Ctags · строки 98–109

```
100 Если (this != &other)
102   Вызывает service_->move_assign(implementation_, *other.service_, other.implementation_)
104   Вызывает executor_.~executor_type()
105   Операция — new (&executor_) executor_type(other.executor_)
106   Записывает в service_ значение other.service_
108 Возвращает *this
```

<a id="sym-2074619"></a>

## asio::detail::io_object_impl::get_executor

Source/ThirdParty/asio/1.30.2/asio/detail/io_object_impl.hpp, строка 112 · function

```
const executor_type & asio::detail::io_object_impl::get_executor()
```

Границы Ctags · строки 112–115

```
114 Возвращает executor_
```

<a id="sym-2074620"></a>

## asio::detail::io_object_impl::get_service

Source/ThirdParty/asio/1.30.2/asio/detail/io_object_impl.hpp, строка 118 · function

```
service_type & asio::detail::io_object_impl::get_service()
```

Границы Ctags · строки 118–121

```
120 Возвращает *service_
```

<a id="sym-2074621"></a>

## asio::detail::io_object_impl::get_service

Source/ThirdParty/asio/1.30.2/asio/detail/io_object_impl.hpp, строка 124 · function

```
const service_type & asio::detail::io_object_impl::get_service() const
```

Границы Ctags · строки 124–127

```
126 Возвращает *service_
```

<a id="sym-2074622"></a>

## asio::detail::io_object_impl::get_implementation

Source/ThirdParty/asio/1.30.2/asio/detail/io_object_impl.hpp, строка 130 · function

```
implementation_type & asio::detail::io_object_impl::get_implementation()
```

Границы Ctags · строки 130–133

```
132 Возвращает implementation_
```

<a id="sym-2074623"></a>

## asio::detail::io_object_impl::get_implementation

Source/ThirdParty/asio/1.30.2/asio/detail/io_object_impl.hpp, строка 136 · function

```
const implementation_type & asio::detail::io_object_impl::get_implementation() const
```

Границы Ctags · строки 136–139

```
138 Возвращает implementation_
```

<a id="sym-2074624"></a>

## asio::detail::io_object_impl::get_context

Source/ThirdParty/asio/1.30.2/asio/detail/io_object_impl.hpp, строка 144 · function

```
execution_context & asio::detail::io_object_impl::get_context(const T & t,enable_if_t<execution::is_executor<T>::value> * =0)
```

Возвращает результат asio::query с аргументами t, execution::context. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 144–148

```
147 Возвращает asio::query(t, execution::context)
```

<a id="sym-2074625"></a>

## asio::detail::io_object_impl::get_context

Source/ThirdParty/asio/1.30.2/asio/detail/io_object_impl.hpp, строка 152 · function

```
execution_context & asio::detail::io_object_impl::get_context(const T & t,enable_if_t<!execution::is_executor<T>::value> * =0)
```

Возвращает результат t.context без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 152–156

```
155 Возвращает t.context()
```

<a id="sym-2074626"></a>

## asio::detail::io_object_impl::io_object_impl

Source/ThirdParty/asio/1.30.2/asio/detail/io_object_impl.hpp, строка 159 · prototype

```
asio::detail::io_object_impl::io_object_impl(const io_object_impl &)
```

Комментарий исходника

```
Disallow copying and copy assignment.
```

<a id="sym-2074627"></a>

## asio::detail::io_object_impl::operator =

Source/ThirdParty/asio/1.30.2/asio/detail/io_object_impl.hpp, строка 160 · prototype

```
io_object_impl & asio::detail::io_object_impl::operator =(const io_object_impl &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074628"></a>

## asio::detail::io_uring_descriptor_read_at_op_base::io_uring_descriptor_read_at_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_read_at_op.hpp, строка 40 · function

```
asio::detail::io_uring_descriptor_read_at_op_base::io_uring_descriptor_read_at_op_base(const asio::error_code & success_ec,int descriptor,descriptor_ops::state_type state,uint64_t offset,const MutableBufferSequence & buffers,func_type complete_func)
```

AST · строки 40–53

```
44 Инициализирует — : io_uring_operation(success_ec, &io_uring_descriptor_read_at_op_base::do_prepare, &io_uring_descriptor_read_at_op_base::do_perform, complete_func), descriptor_(descriptor), state_(state), offset_(offset), buffers_(buffers), bufs_(buffers)
52 Пустое тело функции.
```

<a id="sym-2074629"></a>

## asio::detail::io_uring_descriptor_read_at_op_base::do_prepare

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_read_at_op.hpp, строка 55 · function

```
void asio::detail::io_uring_descriptor_read_at_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 55–76

```
57 Вызывает ASIO_ASSUME(base != 0)
58 Объявляет — io_uring_descriptor_read_at_op_base* o( static_cast<io_uring_descriptor_read_at_op_base*>(base));
61 Если ((o->state_ & descriptor_ops::internal_non_blocking) != 0)
63   Вызывает ::io_uring_prep_poll_add(sqe, o->descriptor_, POLLIN)
65 Иначе
65   Если (o->bufs_.is_single_buffer && o->bufs_.is_registered_buffer)
67     Вызывает ::io_uring_prep_read_fixed(sqe, o->descriptor_, o->bufs_.buffers()->iov_base, o->bufs_.buffers()->iov_len, o->offset_, o->bufs_.registered_id().native_handle())
71   Иначе
73     Вызывает ::io_uring_prep_readv(sqe, o->descriptor_, o->bufs_.buffers(), o->bufs_.count(), o->offset_)
```

<a id="sym-2074630"></a>

## asio::detail::io_uring_descriptor_read_at_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_read_at_op.hpp, строка 78 · function

```
bool asio::detail::io_uring_descriptor_read_at_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 78–113

```
80 Вызывает ASIO_ASSUME(base != 0)
81 Объявляет — io_uring_descriptor_read_at_op_base* o( static_cast<io_uring_descriptor_read_at_op_base*>(base));
84 Если ((o->state_ & descriptor_ops::internal_non_blocking) != 0)
86   Если (o->bufs_.is_single_buffer)
88     Возвращает descriptor_ops::non_blocking_read_at1(o->descriptor_, o->offset_, o->bufs_.first(o->buffers_).data(), o->bufs_.first(o->buffers_).size(), o->ec_, o->bytes_transferred_)
93   Иначе
95     Возвращает descriptor_ops::non_blocking_read_at(o->descriptor_, o->offset_, o->bufs_.buffers(), o->bufs_.count(), o->ec_, o->bytes_transferred_)
100 Иначе
100   Если (after_completion)
102     Если (!o->ec_ && o->bytes_transferred_ == 0)
103       Записывает в o->ec_ значение asio::error::eof
106 Если (o->ec_ && o->ec_ == asio::error::would_block)
108   Обновляет o->state_ операцией |= с descriptor_ops::internal_non_blocking
109   Возвращает false
112 Возвращает after_completion
```

<a id="sym-2074631"></a>

## asio::detail::io_uring_descriptor_read_at_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_read_at_op.hpp, строка 129 · prototype

```
asio::detail::io_uring_descriptor_read_at_op::ASIO_DEFINE_HANDLER_PTR(io_uring_descriptor_read_at_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2074632"></a>

## asio::detail::io_uring_descriptor_read_at_op::io_uring_descriptor_read_at_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_read_at_op.hpp, строка 131 · function

```
asio::detail::io_uring_descriptor_read_at_op::io_uring_descriptor_read_at_op(const asio::error_code & success_ec,int descriptor,descriptor_ops::state_type state,uint64_t offset,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 131–141

```
135 Инициализирует — : io_uring_descriptor_read_at_op_base<MutableBufferSequence>( success_ec, descriptor, state, offset, buffers, &io_uring_descriptor_read_at_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
140 Пустое тело функции.
```

<a id="sym-2074633"></a>

## asio::detail::io_uring_descriptor_read_at_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_read_at_op.hpp, строка 143 · function

```
void asio::detail::io_uring_descriptor_read_at_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 143–181

```
148 Вызывает ASIO_ASSUME(base != 0)
149 Объявляет — io_uring_descriptor_read_at_op* o (static_cast<io_uring_descriptor_read_at_op*>(base));
151 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
153 Вызывает ASIO_HANDLER_COMPLETION((*o))
156 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
160 Вызывает ASIO_ERROR_LOCATION(o->ec_)
168 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
170 Записывает в p.h значение asio::detail::addressof(handler.handler_)
171 Вызывает p.reset()
174 Если (owner)
176   Объявляет — fenced_block b(fenced_block::half);
177   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
178   Вызывает w.complete(handler, handler.handler_)
179   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2074634"></a>

## asio::detail::io_uring_descriptor_read_op_base::io_uring_descriptor_read_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_read_op.hpp, строка 39 · function

```
asio::detail::io_uring_descriptor_read_op_base::io_uring_descriptor_read_op_base(const asio::error_code & success_ec,int descriptor,descriptor_ops::state_type state,const MutableBufferSequence & buffers,func_type complete_func)
```

AST · строки 39–50

```
42 Инициализирует — : io_uring_operation(success_ec, &io_uring_descriptor_read_op_base::do_prepare, &io_uring_descriptor_read_op_base::do_perform, complete_func), descriptor_(descriptor), state_(state), buffers_(buffers), bufs_(buffers)
49 Пустое тело функции.
```

<a id="sym-2074635"></a>

## asio::detail::io_uring_descriptor_read_op_base::do_prepare

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_read_op.hpp, строка 52 · function

```
void asio::detail::io_uring_descriptor_read_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 52–73

```
54 Вызывает ASIO_ASSUME(base != 0)
55 Объявляет — io_uring_descriptor_read_op_base* o( static_cast<io_uring_descriptor_read_op_base*>(base));
58 Если ((o->state_ & descriptor_ops::internal_non_blocking) != 0)
60   Вызывает ::io_uring_prep_poll_add(sqe, o->descriptor_, POLLIN)
62 Иначе
62   Если (o->bufs_.is_single_buffer && o->bufs_.is_registered_buffer)
64     Вызывает ::io_uring_prep_read_fixed(sqe, o->descriptor_, o->bufs_.buffers()->iov_base, o->bufs_.buffers()->iov_len, 0, o->bufs_.registered_id().native_handle())
68   Иначе
70     Вызывает ::io_uring_prep_readv(sqe, o->descriptor_, o->bufs_.buffers(), o->bufs_.count(), -1)
```

<a id="sym-2074636"></a>

## asio::detail::io_uring_descriptor_read_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_read_op.hpp, строка 75 · function

```
bool asio::detail::io_uring_descriptor_read_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 75–110

```
77 Вызывает ASIO_ASSUME(base != 0)
78 Объявляет — io_uring_descriptor_read_op_base* o( static_cast<io_uring_descriptor_read_op_base*>(base));
81 Если ((o->state_ & descriptor_ops::internal_non_blocking) != 0)
83   Если (o->bufs_.is_single_buffer)
85     Возвращает descriptor_ops::non_blocking_read1( o->descriptor_, o->bufs_.first(o->buffers_).data(), o->bufs_.first(o->buffers_).size(), o->ec_, o->bytes_transferred_)
90   Иначе
92     Возвращает descriptor_ops::non_blocking_read( o->descriptor_, o->bufs_.buffers(), o->bufs_.count(), o->ec_, o->bytes_transferred_)
97 Иначе
97   Если (after_completion)
99     Если (!o->ec_ && o->bytes_transferred_ == 0)
100       Записывает в o->ec_ значение asio::error::eof
103 Если (o->ec_ && o->ec_ == asio::error::would_block)
105   Обновляет o->state_ операцией |= с descriptor_ops::internal_non_blocking
106   Возвращает false
109 Возвращает after_completion
```

<a id="sym-2074637"></a>

## asio::detail::io_uring_descriptor_read_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_read_op.hpp, строка 125 · prototype

```
asio::detail::io_uring_descriptor_read_op::ASIO_DEFINE_HANDLER_PTR(io_uring_descriptor_read_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2074638"></a>

## asio::detail::io_uring_descriptor_read_op::io_uring_descriptor_read_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_read_op.hpp, строка 127 · function

```
asio::detail::io_uring_descriptor_read_op::io_uring_descriptor_read_op(const asio::error_code & success_ec,int descriptor,descriptor_ops::state_type state,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 127–136

```
131 Инициализирует — : io_uring_descriptor_read_op_base<MutableBufferSequence>(success_ec, descriptor, state, buffers, &io_uring_descriptor_read_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
135 Пустое тело функции.
```

<a id="sym-2074639"></a>

## asio::detail::io_uring_descriptor_read_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_read_op.hpp, строка 138 · function

```
void asio::detail::io_uring_descriptor_read_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 138–176

```
143 Вызывает ASIO_ASSUME(base != 0)
144 Объявляет — io_uring_descriptor_read_op* o (static_cast<io_uring_descriptor_read_op*>(base));
146 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
148 Вызывает ASIO_HANDLER_COMPLETION((*o))
151 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
155 Вызывает ASIO_ERROR_LOCATION(o->ec_)
163 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
165 Записывает в p.h значение asio::detail::addressof(handler.handler_)
166 Вызывает p.reset()
169 Если (owner)
171   Объявляет — fenced_block b(fenced_block::half);
172   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
173   Вызывает w.complete(handler, handler.handler_)
174   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2074640"></a>

## asio::detail::io_uring_descriptor_service::implementation_type::implementation_type

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 57 · function

```
asio::detail::io_uring_descriptor_service::implementation_type::implementation_type()
```

AST · строки 57–61

```
58 Инициализирует — : descriptor_(-1), state_(0)
60 Пустое тело функции.
```

<a id="sym-2074641"></a>

## asio::detail::io_uring_descriptor_service::io_uring_descriptor_service

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 78 · prototype

```
ASIO_DECL asio::detail::io_uring_descriptor_service::io_uring_descriptor_service(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2074642"></a>

## asio::detail::io_uring_descriptor_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 81 · prototype

```
ASIO_DECL void asio::detail::io_uring_descriptor_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2074643"></a>

## asio::detail::io_uring_descriptor_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 84 · prototype

```
ASIO_DECL void asio::detail::io_uring_descriptor_service::construct(implementation_type & impl)
```

Комментарий исходника

```
Construct a new descriptor implementation.
```

<a id="sym-2074644"></a>

## asio::detail::io_uring_descriptor_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 87 · prototype

```
ASIO_DECL void asio::detail::io_uring_descriptor_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new descriptor implementation.
```

<a id="sym-2074645"></a>

## asio::detail::io_uring_descriptor_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 91 · prototype

```
ASIO_DECL void asio::detail::io_uring_descriptor_service::move_assign(implementation_type & impl,io_uring_descriptor_service & other_service,implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another descriptor implementation.
```

<a id="sym-2074646"></a>

## asio::detail::io_uring_descriptor_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 96 · prototype

```
ASIO_DECL void asio::detail::io_uring_descriptor_service::destroy(implementation_type & impl)
```

Комментарий исходника

```
Destroy a descriptor implementation.
```

<a id="sym-2074647"></a>

## asio::detail::io_uring_descriptor_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 99 · prototype

```
ASIO_DECL asio::error_code asio::detail::io_uring_descriptor_service::assign(implementation_type & impl,const native_handle_type & native_descriptor,asio::error_code & ec)
```

Комментарий исходника

```
Assign a native descriptor to a descriptor implementation.
```

<a id="sym-2074648"></a>

## asio::detail::io_uring_descriptor_service::is_open

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 104 · function

```
bool asio::detail::io_uring_descriptor_service::is_open(const implementation_type & impl) const
```

Результат определяет оператор != для левого операнда impl.descriptor_ и правого операнда -1.

AST · строки 104–107

```
106 Возвращает impl.descriptor_ != -1
```

<a id="sym-2074649"></a>

## asio::detail::io_uring_descriptor_service::close

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 110 · prototype

```
ASIO_DECL asio::error_code asio::detail::io_uring_descriptor_service::close(implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Destroy a descriptor implementation.
```

<a id="sym-2074650"></a>

## asio::detail::io_uring_descriptor_service::native_handle

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 114 · function

```
native_handle_type asio::detail::io_uring_descriptor_service::native_handle(const implementation_type & impl) const
```

AST · строки 114–117

```
116 Возвращает impl.descriptor_
```

<a id="sym-2074651"></a>

## asio::detail::io_uring_descriptor_service::release

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 120 · prototype

```
ASIO_DECL native_handle_type asio::detail::io_uring_descriptor_service::release(implementation_type & impl)
```

Комментарий исходника

```
Release ownership of the native descriptor representation.
```

<a id="sym-2074652"></a>

## asio::detail::io_uring_descriptor_service::release

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 123 · function

```
native_handle_type asio::detail::io_uring_descriptor_service::release(implementation_type & impl,asio::error_code & ec)
```

AST · строки 123–128

```
126 Записывает в ec значение success_ec_
127 Возвращает release(impl)
```

<a id="sym-2074653"></a>

## asio::detail::io_uring_descriptor_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 131 · prototype

```
ASIO_DECL asio::error_code asio::detail::io_uring_descriptor_service::cancel(implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the descriptor.
```

<a id="sym-2074654"></a>

## asio::detail::io_uring_descriptor_service::io_control

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 136 · function

```
asio::error_code asio::detail::io_uring_descriptor_service::io_control(implementation_type & impl,IO_Control_Command & command,asio::error_code & ec)
```

AST · строки 136–143

```
139 Вызывает descriptor_ops::ioctl(impl.descriptor_, impl.state_, command.name(), static_cast<ioctl_arg_type*>(command.data()), ec)
141 Вызывает ASIO_ERROR_LOCATION(ec)
142 Возвращает ec
```

<a id="sym-2074655"></a>

## asio::detail::io_uring_descriptor_service::non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 146 · function

```
bool asio::detail::io_uring_descriptor_service::non_blocking(const implementation_type & impl) const
```

AST · строки 146–149

```
148 Возвращает (impl.state_ & descriptor_ops::user_set_non_blocking) != 0
```

<a id="sym-2074656"></a>

## asio::detail::io_uring_descriptor_service::non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 152 · function

```
asio::error_code asio::detail::io_uring_descriptor_service::non_blocking(implementation_type & impl,bool mode,asio::error_code & ec)
```

AST · строки 152–159

```
155 Вызывает descriptor_ops::set_user_non_blocking( impl.descriptor_, impl.state_, mode, ec)
157 Вызывает ASIO_ERROR_LOCATION(ec)
158 Возвращает ec
```

<a id="sym-2074657"></a>

## asio::detail::io_uring_descriptor_service::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 162 · function

```
bool asio::detail::io_uring_descriptor_service::native_non_blocking(const implementation_type & impl) const
```

AST · строки 162–165

```
164 Возвращает (impl.state_ & descriptor_ops::internal_non_blocking) != 0
```

<a id="sym-2074658"></a>

## asio::detail::io_uring_descriptor_service::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 168 · function

```
asio::error_code asio::detail::io_uring_descriptor_service::native_non_blocking(implementation_type & impl,bool mode,asio::error_code & ec)
```

AST · строки 168–175

```
171 Вызывает descriptor_ops::set_internal_non_blocking( impl.descriptor_, impl.state_, mode, ec)
173 Вызывает ASIO_ERROR_LOCATION(ec)
174 Возвращает ec
```

<a id="sym-2074659"></a>

## asio::detail::io_uring_descriptor_service::wait

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 179 · function

```
asio::error_code asio::detail::io_uring_descriptor_service::wait(implementation_type & impl,posix::descriptor_base::wait_type w,asio::error_code & ec)
```

AST · строки 179–200

```
182 Выбор ветви — switch (w)
184   Ветка posix::descriptor_base::wait_read
185     Вызывает descriptor_ops::poll_read(impl.descriptor_, impl.state_, ec)
186     Выходит из ближайшего цикла или switch — break;
187   Ветка posix::descriptor_base::wait_write
188     Вызывает descriptor_ops::poll_write(impl.descriptor_, impl.state_, ec)
189     Выходит из ближайшего цикла или switch — break;
190   Ветка posix::descriptor_base::wait_error
191     Вызывает descriptor_ops::poll_error(impl.descriptor_, impl.state_, ec)
192     Выходит из ближайшего цикла или switch — break;
193   Ветка default
194     Записывает в ec значение asio::error::invalid_argument
195     Выходит из ближайшего цикла или switch — break;
198 Вызывает ASIO_ERROR_LOCATION(ec)
199 Возвращает ec
```

<a id="sym-2074660"></a>

## asio::detail::io_uring_descriptor_service::async_wait

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 205 · function

```
void asio::detail::io_uring_descriptor_service::async_wait(implementation_type & impl,posix::descriptor_base::wait_type w,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 205–257

```
209 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
212 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
215 Объявляет — int op_type;
216 Объявляет — int poll_flags;
217 Выбор ветви — switch (w)
219   Ветка posix::descriptor_base::wait_read
220     Записывает в op_type значение io_uring_service::read_op
221     Записывает в poll_flags значение POLLIN
222     Выходит из ближайшего цикла или switch — break;
223   Ветка posix::descriptor_base::wait_write
224     Записывает в op_type значение io_uring_service::write_op
225     Записывает в poll_flags значение POLLOUT
226     Выходит из ближайшего цикла или switch — break;
227   Ветка posix::descriptor_base::wait_error
228     Записывает в op_type значение io_uring_service::except_op
229     Записывает в poll_flags значение POLLPRI | POLLERR | POLLHUP
230     Выходит из ближайшего цикла или switch — break;
231   Ветка default
232     Записывает в op_type значение -1
233     Записывает в poll_flags значение -1
234     Завершает вызов без значения
238 Операция — typedef io_uring_wait_op<Handler, IoExecutor> op;
239 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
241 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, poll_flags, handler, io_ex)
245 Если (slot.is_connected() && op_type != -1)
247   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>( &io_uring_service_, &impl.io_object_data_, op_type)
252 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_wait"))
255 Вызывает start_op(impl, op_type, p.p, is_continuation, op_type == -1)
256 Записывает в p.v значение p.p = 0
```

<a id="sym-2074661"></a>

## asio::detail::io_uring_descriptor_service::write_some

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 261 · function

```
size_t asio::detail::io_uring_descriptor_service::write_some(implementation_type & impl,const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 261–284

```
264 Операция — typedef buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence> bufs_type;
267 Объявляет — size_t n;
268 Если (bufs_type::is_single_buffer)
270   Записывает в n значение descriptor_ops::sync_write1(impl.descriptor_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), ec)
274 Иначе
276   Объявляет — bufs_type bufs(buffers);
278   Записывает в n значение descriptor_ops::sync_write(impl.descriptor_, impl.state_, bufs.buffers(), bufs.count(), bufs.all_empty(), ec)
282 Вызывает ASIO_ERROR_LOCATION(ec)
283 Возвращает n
```

<a id="sym-2074662"></a>

## asio::detail::io_uring_descriptor_service::write_some

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 287 · function

```
size_t asio::detail::io_uring_descriptor_service::write_some(implementation_type & impl,const null_buffers &,asio::error_code & ec)
```

AST · строки 287–295

```
291 Вызывает descriptor_ops::poll_write(impl.descriptor_, impl.state_, ec)
293 Вызывает ASIO_ERROR_LOCATION(ec)
294 Возвращает 0
```

<a id="sym-2074663"></a>

## asio::detail::io_uring_descriptor_service::async_write_some

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 300 · function

```
void asio::detail::io_uring_descriptor_service::async_write_some(implementation_type & impl,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 300–333

```
304 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
307 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
311 Операция — typedef io_uring_descriptor_write_op< ConstBufferSequence, Handler, IoExecutor> op;
313 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
315 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, impl.state_, buffers, handler, io_ex)
319 Если (slot.is_connected())
321   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::write_op)
326 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_write_some"))
329 Вызывает start_op(impl, io_uring_service::write_op, p.p, is_continuation, buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence>::all_empty(buffers))
332 Записывает в p.v значение p.p = 0
```

<a id="sym-2074664"></a>

## asio::detail::io_uring_descriptor_service::async_write_some

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 337 · function

```
void asio::detail::io_uring_descriptor_service::async_write_some(implementation_type & impl,const null_buffers &,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 337–366

```
340 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
343 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
347 Операция — typedef io_uring_null_buffers_op<Handler, IoExecutor> op;
348 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
350 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, POLLOUT, handler, io_ex)
353 Если (slot.is_connected())
355   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::write_op)
360 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_write_some(null_buffers)"))
364 Вызывает start_op(impl, io_uring_service::write_op, p.p, is_continuation, false)
365 Записывает в p.v значение p.p = 0
```

<a id="sym-2074665"></a>

## asio::detail::io_uring_descriptor_service::write_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 370 · function

```
size_t asio::detail::io_uring_descriptor_service::write_some_at(implementation_type & impl,uint64_t offset,const ConstBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 370–393

```
373 Операция — typedef buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence> bufs_type;
376 Объявляет — size_t n;
377 Если (bufs_type::is_single_buffer)
379   Записывает в n значение descriptor_ops::sync_write_at1(impl.descriptor_, impl.state_, offset, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), ec)
383 Иначе
385   Объявляет — bufs_type bufs(buffers);
387   Записывает в n значение descriptor_ops::sync_write_at(impl.descriptor_, impl.state_, offset, bufs.buffers(), bufs.count(), bufs.all_empty(), ec)
391 Вызывает ASIO_ERROR_LOCATION(ec)
392 Возвращает n
```

<a id="sym-2074666"></a>

## asio::detail::io_uring_descriptor_service::write_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 396 · function

```
size_t asio::detail::io_uring_descriptor_service::write_some_at(implementation_type & impl,uint64_t,const null_buffers & buffers,asio::error_code & ec)
```

Возвращает результат write_some с аргументами impl, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–400

```
399 Возвращает write_some(impl, buffers, ec)
```

<a id="sym-2074667"></a>

## asio::detail::io_uring_descriptor_service::async_write_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 405 · function

```
void asio::detail::io_uring_descriptor_service::async_write_some_at(implementation_type & impl,uint64_t offset,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 405–438

```
409 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
412 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
416 Операция — typedef io_uring_descriptor_write_at_op< ConstBufferSequence, Handler, IoExecutor> op;
418 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
420 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, impl.state_, offset, buffers, handler, io_ex)
424 Если (slot.is_connected())
426   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::write_op)
431 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_write_some"))
434 Вызывает start_op(impl, io_uring_service::write_op, p.p, is_continuation, buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence>::all_empty(buffers))
437 Записывает в p.v значение p.p = 0
```

<a id="sym-2074668"></a>

## asio::detail::io_uring_descriptor_service::async_write_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 442 · function

```
void asio::detail::io_uring_descriptor_service::async_write_some_at(implementation_type & impl,const null_buffers & buffers,Handler & handler,const IoExecutor & io_ex)
```

Возвращает результат async_write_some с аргументами impl, buffers, handler, io_ex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–446

```
445 Возвращает async_write_some(impl, buffers, handler, io_ex)
```

<a id="sym-2074669"></a>

## asio::detail::io_uring_descriptor_service::read_some

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 450 · function

```
size_t asio::detail::io_uring_descriptor_service::read_some(implementation_type & impl,const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 450–473

```
453 Операция — typedef buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs_type;
456 Объявляет — size_t n;
457 Если (bufs_type::is_single_buffer)
459   Записывает в n значение descriptor_ops::sync_read1(impl.descriptor_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), ec)
463 Иначе
465   Объявляет — bufs_type bufs(buffers);
467   Записывает в n значение descriptor_ops::sync_read(impl.descriptor_, impl.state_, bufs.buffers(), bufs.count(), bufs.all_empty(), ec)
471 Вызывает ASIO_ERROR_LOCATION(ec)
472 Возвращает n
```

<a id="sym-2074670"></a>

## asio::detail::io_uring_descriptor_service::read_some

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 476 · function

```
size_t asio::detail::io_uring_descriptor_service::read_some(implementation_type & impl,const null_buffers &,asio::error_code & ec)
```

AST · строки 476–484

```
480 Вызывает descriptor_ops::poll_read(impl.descriptor_, impl.state_, ec)
482 Вызывает ASIO_ERROR_LOCATION(ec)
483 Возвращает 0
```

<a id="sym-2074671"></a>

## asio::detail::io_uring_descriptor_service::async_read_some

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 490 · function

```
void asio::detail::io_uring_descriptor_service::async_read_some(implementation_type & impl,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 490–523

```
494 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
497 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
501 Операция — typedef io_uring_descriptor_read_op< MutableBufferSequence, Handler, IoExecutor> op;
503 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
505 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, impl.state_, buffers, handler, io_ex)
509 Если (slot.is_connected())
511   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::read_op)
516 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_read_some"))
519 Вызывает start_op(impl, io_uring_service::read_op, p.p, is_continuation, buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::all_empty(buffers))
522 Записывает в p.v значение p.p = 0
```

<a id="sym-2074672"></a>

## asio::detail::io_uring_descriptor_service::async_read_some

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 527 · function

```
void asio::detail::io_uring_descriptor_service::async_read_some(implementation_type & impl,const null_buffers &,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 527–556

```
530 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
533 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
537 Операция — typedef io_uring_null_buffers_op<Handler, IoExecutor> op;
538 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
540 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, POLLIN, handler, io_ex)
543 Если (slot.is_connected())
545   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::read_op)
550 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_read_some(null_buffers)"))
554 Вызывает start_op(impl, io_uring_service::read_op, p.p, is_continuation, false)
555 Записывает в p.v значение p.p = 0
```

<a id="sym-2074673"></a>

## asio::detail::io_uring_descriptor_service::read_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 560 · function

```
size_t asio::detail::io_uring_descriptor_service::read_some_at(implementation_type & impl,uint64_t offset,const MutableBufferSequence & buffers,asio::error_code & ec)
```

AST · строки 560–579

```
563 Операция — typedef buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs_type;
566 Если (bufs_type::is_single_buffer)
568   Возвращает descriptor_ops::sync_read_at1(impl.descriptor_, impl.state_, offset, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), ec)
572 Иначе
574   Объявляет — bufs_type bufs(buffers);
576   Возвращает descriptor_ops::sync_read_at(impl.descriptor_, impl.state_, offset, bufs.buffers(), bufs.count(), bufs.all_empty(), ec)
```

<a id="sym-2074674"></a>

## asio::detail::io_uring_descriptor_service::read_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 582 · function

```
size_t asio::detail::io_uring_descriptor_service::read_some_at(implementation_type & impl,uint64_t,const null_buffers & buffers,asio::error_code & ec)
```

Возвращает результат read_some с аргументами impl, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–586

```
585 Возвращает read_some(impl, buffers, ec)
```

<a id="sym-2074675"></a>

## asio::detail::io_uring_descriptor_service::async_read_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 592 · function

```
void asio::detail::io_uring_descriptor_service::async_read_some_at(implementation_type & impl,uint64_t offset,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 592–625

```
596 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
599 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
603 Операция — typedef io_uring_descriptor_read_at_op< MutableBufferSequence, Handler, IoExecutor> op;
605 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
607 Записывает в p.p значение new (p.v) op(success_ec_, impl.descriptor_, impl.state_, offset, buffers, handler, io_ex)
611 Если (slot.is_connected())
613   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::read_op)
618 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "descriptor", &impl, impl.descriptor_, "async_read_some"))
621 Вызывает start_op(impl, io_uring_service::read_op, p.p, is_continuation, buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::all_empty(buffers))
624 Записывает в p.v значение p.p = 0
```

<a id="sym-2074676"></a>

## asio::detail::io_uring_descriptor_service::async_read_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 629 · function

```
void asio::detail::io_uring_descriptor_service::async_read_some_at(implementation_type & impl,uint64_t,const null_buffers & buffers,Handler & handler,const IoExecutor & io_ex)
```

Возвращает результат async_read_some с аргументами impl, buffers, handler, io_ex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–633

```
632 Возвращает async_read_some(impl, buffers, handler, io_ex)
```

<a id="sym-2074677"></a>

## asio::detail::io_uring_descriptor_service::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 637 · prototype

```
ASIO_DECL void asio::detail::io_uring_descriptor_service::start_op(implementation_type & impl,int op_type,io_uring_operation * op,bool is_continuation,bool noop)
```

Комментарий исходника

```
Start the asynchronous operation.
```

<a id="sym-2074678"></a>

## asio::detail::io_uring_descriptor_service::io_uring_op_cancellation::io_uring_op_cancellation

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 644 · function

```
asio::detail::io_uring_descriptor_service::io_uring_op_cancellation::io_uring_op_cancellation(io_uring_service * s,io_uring_service::per_io_object_data * p,int o)
```

AST · строки 644–650

```
646 Инициализирует — : io_uring_service_(s), io_object_data_(p), op_type_(o)
649 Пустое тело функции.
```

<a id="sym-2074679"></a>

## asio::detail::io_uring_descriptor_service::io_uring_op_cancellation::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_service.hpp, строка 652 · function

```
void asio::detail::io_uring_descriptor_service::io_uring_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 652–661

```
654 Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
659   Вызывает io_uring_service_->cancel_ops_by_key(*io_object_data_, op_type_, this)
```

<a id="sym-2074680"></a>

## asio::detail::io_uring_descriptor_write_at_op_base::io_uring_descriptor_write_at_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_write_at_op.hpp, строка 39 · function

```
asio::detail::io_uring_descriptor_write_at_op_base::io_uring_descriptor_write_at_op_base(const asio::error_code & success_ec,int descriptor,descriptor_ops::state_type state,uint64_t offset,const ConstBufferSequence & buffers,func_type complete_func)
```

AST · строки 39–52

```
43 Инициализирует — : io_uring_operation(success_ec, &io_uring_descriptor_write_at_op_base::do_prepare, &io_uring_descriptor_write_at_op_base::do_perform, complete_func), descriptor_(descriptor), state_(state), offset_(offset), buffers_(buffers), bufs_(buffers)
51 Пустое тело функции.
```

<a id="sym-2074681"></a>

## asio::detail::io_uring_descriptor_write_at_op_base::do_prepare

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_write_at_op.hpp, строка 54 · function

```
void asio::detail::io_uring_descriptor_write_at_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 54–75

```
56 Вызывает ASIO_ASSUME(base != 0)
57 Объявляет — io_uring_descriptor_write_at_op_base* o( static_cast<io_uring_descriptor_write_at_op_base*>(base));
60 Если ((o->state_ & descriptor_ops::internal_non_blocking) != 0)
62   Вызывает ::io_uring_prep_poll_add(sqe, o->descriptor_, POLLOUT)
64 Иначе
64   Если (o->bufs_.is_single_buffer && o->bufs_.is_registered_buffer)
66     Вызывает ::io_uring_prep_write_fixed(sqe, o->descriptor_, o->bufs_.buffers()->iov_base, o->bufs_.buffers()->iov_len, o->offset_, o->bufs_.registered_id().native_handle())
70   Иначе
72     Вызывает ::io_uring_prep_writev(sqe, o->descriptor_, o->bufs_.buffers(), o->bufs_.count(), o->offset_)
```

<a id="sym-2074682"></a>

## asio::detail::io_uring_descriptor_write_at_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_write_at_op.hpp, строка 77 · function

```
bool asio::detail::io_uring_descriptor_write_at_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 77–107

```
79 Вызывает ASIO_ASSUME(base != 0)
80 Объявляет — io_uring_descriptor_write_at_op_base* o( static_cast<io_uring_descriptor_write_at_op_base*>(base));
83 Если ((o->state_ & descriptor_ops::internal_non_blocking) != 0)
85   Если (o->bufs_.is_single_buffer)
87     Возвращает descriptor_ops::non_blocking_write_at1(o->descriptor_, o->offset_, o->bufs_.first(o->buffers_).data(), o->bufs_.first(o->buffers_).size(), o->ec_, o->bytes_transferred_)
92   Иначе
94     Возвращает descriptor_ops::non_blocking_write_at(o->descriptor_, o->offset_, o->bufs_.buffers(), o->bufs_.count(), o->ec_, o->bytes_transferred_)
100 Если (o->ec_ && o->ec_ == asio::error::would_block)
102   Обновляет o->state_ операцией |= с descriptor_ops::internal_non_blocking
103   Возвращает false
106 Возвращает after_completion
```

<a id="sym-2074683"></a>

## asio::detail::io_uring_descriptor_write_at_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_write_at_op.hpp, строка 123 · prototype

```
asio::detail::io_uring_descriptor_write_at_op::ASIO_DEFINE_HANDLER_PTR(io_uring_descriptor_write_at_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2074684"></a>

## asio::detail::io_uring_descriptor_write_at_op::io_uring_descriptor_write_at_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_write_at_op.hpp, строка 125 · function

```
asio::detail::io_uring_descriptor_write_at_op::io_uring_descriptor_write_at_op(const asio::error_code & success_ec,int descriptor,descriptor_ops::state_type state,uint64_t offset,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 125–135

```
129 Инициализирует — : io_uring_descriptor_write_at_op_base<ConstBufferSequence>( success_ec, descriptor, state, offset, buffers, &io_uring_descriptor_write_at_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
134 Пустое тело функции.
```

<a id="sym-2074685"></a>

## asio::detail::io_uring_descriptor_write_at_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_write_at_op.hpp, строка 137 · function

```
void asio::detail::io_uring_descriptor_write_at_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 137–175

```
142 Вызывает ASIO_ASSUME(base != 0)
143 Объявляет — io_uring_descriptor_write_at_op* o (static_cast<io_uring_descriptor_write_at_op*>(base));
145 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
147 Вызывает ASIO_HANDLER_COMPLETION((*o))
150 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
154 Вызывает ASIO_ERROR_LOCATION(o->ec_)
162 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
164 Записывает в p.h значение asio::detail::addressof(handler.handler_)
165 Вызывает p.reset()
168 Если (owner)
170   Объявляет — fenced_block b(fenced_block::half);
171   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
172   Вызывает w.complete(handler, handler.handler_)
173   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2074686"></a>

## asio::detail::io_uring_descriptor_write_op_base::io_uring_descriptor_write_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_write_op.hpp, строка 39 · function

```
asio::detail::io_uring_descriptor_write_op_base::io_uring_descriptor_write_op_base(const asio::error_code & success_ec,int descriptor,descriptor_ops::state_type state,const ConstBufferSequence & buffers,func_type complete_func)
```

AST · строки 39–50

```
42 Инициализирует — : io_uring_operation(success_ec, &io_uring_descriptor_write_op_base::do_prepare, &io_uring_descriptor_write_op_base::do_perform, complete_func), descriptor_(descriptor), state_(state), buffers_(buffers), bufs_(buffers)
49 Пустое тело функции.
```

<a id="sym-2074687"></a>

## asio::detail::io_uring_descriptor_write_op_base::do_prepare

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_write_op.hpp, строка 52 · function

```
void asio::detail::io_uring_descriptor_write_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 52–73

```
54 Вызывает ASIO_ASSUME(base != 0)
55 Объявляет — io_uring_descriptor_write_op_base* o( static_cast<io_uring_descriptor_write_op_base*>(base));
58 Если ((o->state_ & descriptor_ops::internal_non_blocking) != 0)
60   Вызывает ::io_uring_prep_poll_add(sqe, o->descriptor_, POLLOUT)
62 Иначе
62   Если (o->bufs_.is_single_buffer && o->bufs_.is_registered_buffer)
64     Вызывает ::io_uring_prep_write_fixed(sqe, o->descriptor_, o->bufs_.buffers()->iov_base, o->bufs_.buffers()->iov_len, 0, o->bufs_.registered_id().native_handle())
68   Иначе
70     Вызывает ::io_uring_prep_writev(sqe, o->descriptor_, o->bufs_.buffers(), o->bufs_.count(), -1)
```

<a id="sym-2074688"></a>

## asio::detail::io_uring_descriptor_write_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_write_op.hpp, строка 75 · function

```
bool asio::detail::io_uring_descriptor_write_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 75–105

```
77 Вызывает ASIO_ASSUME(base != 0)
78 Объявляет — io_uring_descriptor_write_op_base* o( static_cast<io_uring_descriptor_write_op_base*>(base));
81 Если ((o->state_ & descriptor_ops::internal_non_blocking) != 0)
83   Если (o->bufs_.is_single_buffer)
85     Возвращает descriptor_ops::non_blocking_write1( o->descriptor_, o->bufs_.first(o->buffers_).data(), o->bufs_.first(o->buffers_).size(), o->ec_, o->bytes_transferred_)
90   Иначе
92     Возвращает descriptor_ops::non_blocking_write( o->descriptor_, o->bufs_.buffers(), o->bufs_.count(), o->ec_, o->bytes_transferred_)
98 Если (o->ec_ && o->ec_ == asio::error::would_block)
100   Обновляет o->state_ операцией |= с descriptor_ops::internal_non_blocking
101   Возвращает false
104 Возвращает after_completion
```

<a id="sym-2074689"></a>

## asio::detail::io_uring_descriptor_write_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_write_op.hpp, строка 120 · prototype

```
asio::detail::io_uring_descriptor_write_op::ASIO_DEFINE_HANDLER_PTR(io_uring_descriptor_write_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2074690"></a>

## asio::detail::io_uring_descriptor_write_op::io_uring_descriptor_write_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_write_op.hpp, строка 122 · function

```
asio::detail::io_uring_descriptor_write_op::io_uring_descriptor_write_op(const asio::error_code & success_ec,int descriptor,descriptor_ops::state_type state,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 122–131

```
126 Инициализирует — : io_uring_descriptor_write_op_base<ConstBufferSequence>(success_ec, descriptor, state, buffers, &io_uring_descriptor_write_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
130 Пустое тело функции.
```

<a id="sym-2074691"></a>

## asio::detail::io_uring_descriptor_write_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_descriptor_write_op.hpp, строка 133 · function

```
void asio::detail::io_uring_descriptor_write_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 133–171

```
138 Вызывает ASIO_ASSUME(base != 0)
139 Объявляет — io_uring_descriptor_write_op* o (static_cast<io_uring_descriptor_write_op*>(base));
141 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
143 Вызывает ASIO_HANDLER_COMPLETION((*o))
146 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
150 Вызывает ASIO_ERROR_LOCATION(o->ec_)
158 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
160 Записывает в p.h значение asio::detail::addressof(handler.handler_)
161 Вызывает p.reset()
164 Если (owner)
166   Объявляет — fenced_block b(fenced_block::half);
167   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
168   Вызывает w.complete(handler, handler.handler_)
169   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2074692"></a>

## asio::detail::io_uring_file_service::io_uring_file_service

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 56 · prototype

```
ASIO_DECL asio::detail::io_uring_file_service::io_uring_file_service(execution_context & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074693"></a>

## asio::detail::io_uring_file_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 59 · prototype

```
ASIO_DECL void asio::detail::io_uring_file_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2074694"></a>

## asio::detail::io_uring_file_service::construct

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 62 · function

```
void asio::detail::io_uring_file_service::construct(implementation_type & impl)
```

AST · строки 62–66

```
64 Вызывает descriptor_service_.construct(impl)
65 Записывает в impl.is_stream_ значение false
```

<a id="sym-2074695"></a>

## asio::detail::io_uring_file_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 69 · function

```
void asio::detail::io_uring_file_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

AST · строки 69–74

```
72 Вызывает descriptor_service_.move_construct(impl, other_impl)
73 Записывает в impl.is_stream_ значение other_impl.is_stream_
```

<a id="sym-2074696"></a>

## asio::detail::io_uring_file_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 77 · function

```
void asio::detail::io_uring_file_service::move_assign(implementation_type & impl,io_uring_file_service & other_service,implementation_type & other_impl)
```

AST · строки 77–84

```
81 Вызывает descriptor_service_.move_assign(impl, other_service.descriptor_service_, other_impl)
83 Записывает в impl.is_stream_ значение other_impl.is_stream_
```

<a id="sym-2074697"></a>

## asio::detail::io_uring_file_service::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 87 · function

```
void asio::detail::io_uring_file_service::destroy(implementation_type & impl)
```

Передаёт управление descriptor_service_.destroy с аргументами impl. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает descriptor_service_.destroy(impl)
```

<a id="sym-2074698"></a>

## asio::detail::io_uring_file_service::open

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 93 · prototype

```
ASIO_DECL asio::error_code asio::detail::io_uring_file_service::open(implementation_type & impl,const char * path,file_base::flags open_flags,asio::error_code & ec)
```

Комментарий исходника

```
Open the file using the specified path name.
```

<a id="sym-2074699"></a>

## asio::detail::io_uring_file_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 98 · function

```
asio::error_code asio::detail::io_uring_file_service::assign(implementation_type & impl,const native_handle_type & native_descriptor,asio::error_code & ec)
```

Возвращает результат descriptor_service_.assign с аргументами impl, native_descriptor, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–103

```
102 Возвращает descriptor_service_.assign(impl, native_descriptor, ec)
```

<a id="sym-2074700"></a>

## asio::detail::io_uring_file_service::set_is_stream

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 106 · function

```
void asio::detail::io_uring_file_service::set_is_stream(implementation_type & impl,bool is_stream)
```

Выполняет присваивание impl.is_stream_ из is_stream. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–109

```
108 Записывает в impl.is_stream_ значение is_stream
```

<a id="sym-2074701"></a>

## asio::detail::io_uring_file_service::is_open

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 112 · function

```
bool asio::detail::io_uring_file_service::is_open(const implementation_type & impl) const
```

Возвращает результат descriptor_service_.is_open с аргументами impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает descriptor_service_.is_open(impl)
```

<a id="sym-2074702"></a>

## asio::detail::io_uring_file_service::close

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 118 · function

```
asio::error_code asio::detail::io_uring_file_service::close(implementation_type & impl,asio::error_code & ec)
```

Возвращает результат descriptor_service_.close с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–122

```
121 Возвращает descriptor_service_.close(impl, ec)
```

<a id="sym-2074703"></a>

## asio::detail::io_uring_file_service::native_handle

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 125 · function

```
native_handle_type asio::detail::io_uring_file_service::native_handle(const implementation_type & impl) const
```

Возвращает результат descriptor_service_.native_handle с аргументами impl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает descriptor_service_.native_handle(impl)
```

<a id="sym-2074704"></a>

## asio::detail::io_uring_file_service::release

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 131 · function

```
native_handle_type asio::detail::io_uring_file_service::release(implementation_type & impl,asio::error_code & ec)
```

Возвращает результат descriptor_service_.release с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–135

```
134 Возвращает descriptor_service_.release(impl, ec)
```

<a id="sym-2074705"></a>

## asio::detail::io_uring_file_service::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 138 · function

```
asio::error_code asio::detail::io_uring_file_service::cancel(implementation_type & impl,asio::error_code & ec)
```

Возвращает результат descriptor_service_.cancel с аргументами impl, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–142

```
141 Возвращает descriptor_service_.cancel(impl, ec)
```

<a id="sym-2074706"></a>

## asio::detail::io_uring_file_service::size

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 145 · prototype

```
ASIO_DECL uint64_t asio::detail::io_uring_file_service::size(const implementation_type & impl,asio::error_code & ec) const
```

Комментарий исходника

```
Get the size of the file.
```

<a id="sym-2074707"></a>

## asio::detail::io_uring_file_service::resize

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 149 · prototype

```
ASIO_DECL asio::error_code asio::detail::io_uring_file_service::resize(implementation_type & impl,uint64_t n,asio::error_code & ec)
```

Комментарий исходника

```
Alter the size of the file.
```

<a id="sym-2074708"></a>

## asio::detail::io_uring_file_service::sync_all

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 153 · prototype

```
ASIO_DECL asio::error_code asio::detail::io_uring_file_service::sync_all(implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Synchronise the file to disk.
```

<a id="sym-2074709"></a>

## asio::detail::io_uring_file_service::sync_data

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 157 · prototype

```
ASIO_DECL asio::error_code asio::detail::io_uring_file_service::sync_data(implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Synchronise the file data to disk.
```

<a id="sym-2074710"></a>

## asio::detail::io_uring_file_service::seek

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 161 · prototype

```
ASIO_DECL uint64_t asio::detail::io_uring_file_service::seek(implementation_type & impl,int64_t offset,file_base::seek_basis whence,asio::error_code & ec)
```

Комментарий исходника

```
Seek to a position in the file.
```

<a id="sym-2074711"></a>

## asio::detail::io_uring_file_service::write_some

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 166 · function

```
size_t asio::detail::io_uring_file_service::write_some(implementation_type & impl,const ConstBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат descriptor_service_.write_some с аргументами impl, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–170

```
169 Возвращает descriptor_service_.write_some(impl, buffers, ec)
```

<a id="sym-2074712"></a>

## asio::detail::io_uring_file_service::async_write_some

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 175 · function

```
void asio::detail::io_uring_file_service::async_write_some(implementation_type & impl,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление descriptor_service_.async_write_some с аргументами impl, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 175–180

```
179 Вызывает descriptor_service_.async_write_some(impl, buffers, handler, io_ex)
```

<a id="sym-2074713"></a>

## asio::detail::io_uring_file_service::write_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 185 · function

```
size_t asio::detail::io_uring_file_service::write_some_at(implementation_type & impl,uint64_t offset,const ConstBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат descriptor_service_.write_some_at с аргументами impl, offset, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–189

```
188 Возвращает descriptor_service_.write_some_at(impl, offset, buffers, ec)
```

<a id="sym-2074714"></a>

## asio::detail::io_uring_file_service::async_write_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 194 · function

```
void asio::detail::io_uring_file_service::async_write_some_at(implementation_type & impl,uint64_t offset,const ConstBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление descriptor_service_.async_write_some_at с аргументами  impl, offset, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 194–200

```
198 Вызывает descriptor_service_.async_write_some_at( impl, offset, buffers, handler, io_ex)
```

<a id="sym-2074715"></a>

## asio::detail::io_uring_file_service::read_some

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 204 · function

```
size_t asio::detail::io_uring_file_service::read_some(implementation_type & impl,const MutableBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат descriptor_service_.read_some с аргументами impl, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–208

```
207 Возвращает descriptor_service_.read_some(impl, buffers, ec)
```

<a id="sym-2074716"></a>

## asio::detail::io_uring_file_service::async_read_some

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 214 · function

```
void asio::detail::io_uring_file_service::async_read_some(implementation_type & impl,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление descriptor_service_.async_read_some с аргументами impl, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 214–219

```
218 Вызывает descriptor_service_.async_read_some(impl, buffers, handler, io_ex)
```

<a id="sym-2074717"></a>

## asio::detail::io_uring_file_service::read_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 223 · function

```
size_t asio::detail::io_uring_file_service::read_some_at(implementation_type & impl,uint64_t offset,const MutableBufferSequence & buffers,asio::error_code & ec)
```

Возвращает результат descriptor_service_.read_some_at с аргументами impl, offset, buffers, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–227

```
226 Возвращает descriptor_service_.read_some_at(impl, offset, buffers, ec)
```

<a id="sym-2074718"></a>

## asio::detail::io_uring_file_service::async_read_some_at

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_file_service.hpp, строка 233 · function

```
void asio::detail::io_uring_file_service::async_read_some_at(implementation_type & impl,uint64_t offset,const MutableBufferSequence & buffers,Handler & handler,const IoExecutor & io_ex)
```

Передаёт управление descriptor_service_.async_read_some_at с аргументами  impl, offset, buffers, handler, io_ex. Сам вызов записан как отдельная инструкция.

AST · строки 233–239

```
237 Вызывает descriptor_service_.async_read_some_at( impl, offset, buffers, handler, io_ex)
```

<a id="sym-2074719"></a>

## asio::detail::io_uring_null_buffers_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_null_buffers_op.hpp, строка 35 · prototype

```
asio::detail::io_uring_null_buffers_op::ASIO_DEFINE_HANDLER_PTR(io_uring_null_buffers_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2074720"></a>

## asio::detail::io_uring_null_buffers_op::io_uring_null_buffers_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_null_buffers_op.hpp, строка 37 · function

```
asio::detail::io_uring_null_buffers_op::io_uring_null_buffers_op(const asio::error_code & success_ec,int descriptor,int poll_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 37–48

```
39 Инициализирует — : io_uring_operation(success_ec, &io_uring_null_buffers_op::do_prepare, &io_uring_null_buffers_op::do_perform, &io_uring_null_buffers_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex), descriptor_(descriptor), poll_flags_(poll_flags)
47 Пустое тело функции.
```

<a id="sym-2074721"></a>

## asio::detail::io_uring_null_buffers_op::do_prepare

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_null_buffers_op.hpp, строка 50 · function

```
void asio::detail::io_uring_null_buffers_op::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 50–56

```
52 Вызывает ASIO_ASSUME(base != 0)
53 Объявляет — io_uring_null_buffers_op* o(static_cast<io_uring_null_buffers_op*>(base));
55 Вызывает ::io_uring_prep_poll_add(sqe, o->descriptor_, o->poll_flags_)
```

<a id="sym-2074722"></a>

## asio::detail::io_uring_null_buffers_op::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_null_buffers_op.hpp, строка 58 · function

```
bool asio::detail::io_uring_null_buffers_op::do_perform(io_uring_operation *,bool after_completion)
```

AST · строки 58–61

```
60 Возвращает after_completion
```

<a id="sym-2074723"></a>

## asio::detail::io_uring_null_buffers_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_null_buffers_op.hpp, строка 63 · function

```
void asio::detail::io_uring_null_buffers_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 63–100

```
68 Вызывает ASIO_ASSUME(base != 0)
69 Объявляет — io_uring_null_buffers_op* o(static_cast<io_uring_null_buffers_op*>(base));
70 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
72 Вызывает ASIO_HANDLER_COMPLETION((*o))
75 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
79 Вызывает ASIO_ERROR_LOCATION(o->ec_)
87 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
89 Записывает в p.h значение asio::detail::addressof(handler.handler_)
90 Вызывает p.reset()
93 Если (owner)
95   Объявляет — fenced_block b(fenced_block::half);
96   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
97   Вызывает w.complete(handler, handler.handler_)
98   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2074724"></a>

## asio::detail::io_uring_operation::prepare

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_operation.hpp, строка 45 · function

```
void asio::detail::io_uring_operation::prepare(::io_uring_sqe * sqe)
```

Возвращает результат prepare_func_ с аргументами this, sqe. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает prepare_func_(this, sqe)
```

<a id="sym-2074725"></a>

## asio::detail::io_uring_operation::perform

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_operation.hpp, строка 51 · function

```
bool asio::detail::io_uring_operation::perform(bool after_completion)
```

Возвращает результат perform_func_ с аргументами this, after_completion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает perform_func_(this, after_completion)
```

<a id="sym-2074726"></a>

## asio::detail::io_uring_operation::io_uring_operation

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_operation.hpp, строка 60 · function

```
asio::detail::io_uring_operation::io_uring_operation(const asio::error_code & success_ec,prepare_func_type prepare_func,perform_func_type perform_func,func_type complete_func)
```

AST · строки 60–70

```
63 Инициализирует — : operation(complete_func), ec_(success_ec), bytes_transferred_(0), cancellation_key_(0), prepare_func_(prepare_func), perform_func_(perform_func)
69 Пустое тело функции.
```

<a id="sym-2074727"></a>

## asio::detail::io_uring_service::io_queue::io_queue

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 64 · prototype

```
ASIO_DECL asio::detail::io_uring_service::io_queue::io_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074728"></a>

## asio::detail::io_uring_service::io_queue::set_result

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 65 · function

```
void asio::detail::io_uring_service::io_queue::set_result(int r)
```

AST · строки 65–65

```
65 Записывает в task_result_ значение static_cast<unsigned>(r)
```

<a id="sym-2074729"></a>

## asio::detail::io_uring_service::io_queue::perform_io

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 66 · prototype

```
ASIO_DECL operation * asio::detail::io_uring_service::io_queue::perform_io(int result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074730"></a>

## asio::detail::io_uring_service::io_queue::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 67 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::io_queue::do_complete(void * owner,operation * base,const asio::error_code & ec,std::size_t bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074731"></a>

## asio::detail::io_uring_service::io_object::io_object

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 85 · prototype

```
ASIO_DECL asio::detail::io_uring_service::io_object::io_object(bool locking)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074732"></a>

## asio::detail::io_uring_service::io_uring_service

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 92 · prototype

```
ASIO_DECL asio::detail::io_uring_service::io_uring_service(asio::execution_context & ctx)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2074733"></a>

## asio::detail::io_uring_service::~io_uring_service

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 95 · prototype

```
ASIO_DECL asio::detail::io_uring_service::~io_uring_service()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2074734"></a>

## asio::detail::io_uring_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 98 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2074735"></a>

## asio::detail::io_uring_service::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 101 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::notify_fork(asio::execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Recreate internal state following a fork.
```

<a id="sym-2074736"></a>

## asio::detail::io_uring_service::init_task

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 105 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::init_task()
```

Комментарий исходника

```
Initialise the task.
```

<a id="sym-2074737"></a>

## asio::detail::io_uring_service::register_io_object

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 108 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::register_io_object(io_object * & io_obj)
```

Комментарий исходника

```
Register an I/O object with io_uring.
```

<a id="sym-2074738"></a>

## asio::detail::io_uring_service::register_internal_io_object

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 111 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::register_internal_io_object(io_object * & io_obj,int op_type,io_uring_operation * op)
```

Комментарий исходника

```
Register an internal I/O object with io_uring.
```

<a id="sym-2074739"></a>

## asio::detail::io_uring_service::register_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 115 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::register_buffers(const::iovec * v,unsigned n)
```

Комментарий исходника

```
Register buffers with io_uring.
```

<a id="sym-2074740"></a>

## asio::detail::io_uring_service::unregister_buffers

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 118 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::unregister_buffers()
```

Комментарий исходника

```
Unregister buffers from io_uring.
```

<a id="sym-2074741"></a>

## asio::detail::io_uring_service::post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 121 · prototype

```
void asio::detail::io_uring_service::post_immediate_completion(operation * op,bool is_continuation)
```

[Разбор связанной реализации](symbols-2074.md#sym-2073989)

Комментарий исходника

```
Post an operation for immediate completion.
```

<a id="sym-2074742"></a>

## asio::detail::io_uring_service::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 125 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::start_op(int op_type,per_io_object_data & io_obj,io_uring_operation * op,bool is_continuation)
```

Комментарий исходника

```
Start a new operation. The operation will be prepared and submitted to the
io_uring when it is at the head of its I/O operation queue.
```

<a id="sym-2074743"></a>

## asio::detail::io_uring_service::cancel_ops

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 131 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::cancel_ops(per_io_object_data & io_obj)
```

Комментарий исходника

```
Cancel all operations associated with the given I/O object. The handlers
associated with the I/O object will be invoked with the operation_aborted
error.
```

<a id="sym-2074744"></a>

## asio::detail::io_uring_service::cancel_ops_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 136 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::cancel_ops_by_key(per_io_object_data & io_obj,int op_type,void * cancellation_key)
```

Комментарий исходника

```
Cancel all operations associated with the given I/O object and key. The
handlers associated with the object and key will be invoked with the
operation_aborted error.
```

<a id="sym-2074745"></a>

## asio::detail::io_uring_service::deregister_io_object

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 142 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::deregister_io_object(per_io_object_data & io_obj)
```

Комментарий исходника

```
Cancel any operations that are running against the I/O object and remove
its registration from the service. The service resources associated with
the I/O object must be released by calling cleanup_io_object.
```

<a id="sym-2074746"></a>

## asio::detail::io_uring_service::cleanup_io_object

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 146 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::cleanup_io_object(per_io_object_data & io_obj)
```

Комментарий исходника

```
Perform any post-deregistration cleanup tasks associated with the I/O
object.
```

<a id="sym-2074747"></a>

## asio::detail::io_uring_service::add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 150 · prototype

```
void asio::detail::io_uring_service::add_timer_queue(timer_queue<Time_Traits> & timer_queue)
```

[Разбор связанной реализации](symbols-2074.md#sym-2073990)

Комментарий исходника

```
Add a new timer queue to the reactor.
```

<a id="sym-2074748"></a>

## asio::detail::io_uring_service::remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 154 · prototype

```
void asio::detail::io_uring_service::remove_timer_queue(timer_queue<Time_Traits> & timer_queue)
```

[Разбор связанной реализации](symbols-2074.md#sym-2073991)

Комментарий исходника

```
Remove a timer queue from the reactor.
```

<a id="sym-2074749"></a>

## asio::detail::io_uring_service::schedule_timer

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 159 · prototype

```
void asio::detail::io_uring_service::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

[Разбор связанной реализации](symbols-2074.md#sym-2073992)

Комментарий исходника

```
Schedule a new operation in the given timer queue to expire at the
specified absolute time.
```

<a id="sym-2074750"></a>

## asio::detail::io_uring_service::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 166 · prototype

```
std::size_t asio::detail::io_uring_service::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-2074.md#sym-2073993)

Комментарий исходника

```
Cancel the timer operations associated with the given token. Returns the
number of operations that have been posted or dispatched.
```

<a id="sym-2074751"></a>

## asio::detail::io_uring_service::cancel_timer_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 172 · prototype

```
void asio::detail::io_uring_service::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

[Разбор связанной реализации](symbols-2074.md#sym-2073994)

Комментарий исходника

```
Cancel the timer operations associated with the given key.
```

<a id="sym-2074752"></a>

## asio::detail::io_uring_service::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 178 · prototype

```
void asio::detail::io_uring_service::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

[Разбор связанной реализации](symbols-2074.md#sym-2073995)

Комментарий исходника

```
Move the timer operations associated with the given timer.
```

<a id="sym-2074753"></a>

## asio::detail::io_uring_service::run

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 184 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::run(long usec,op_queue<operation> & ops)
```

Комментарий исходника

```
Wait on io_uring once until interrupted or events are ready to be
dispatched.
```

<a id="sym-2074754"></a>

## asio::detail::io_uring_service::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 187 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::interrupt()
```

Комментарий исходника

```
Interrupt the io_uring wait.
```

<a id="sym-2074755"></a>

## asio::detail::io_uring_service::init_ring

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 203 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::init_ring()
```

Комментарий исходника

```
Initialise the ring.
```

<a id="sym-2074756"></a>

## asio::detail::io_uring_service::register_with_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 206 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::register_with_reactor()
```

Комментарий исходника

```
Register the eventfd descriptor for readiness notifications.
```

<a id="sym-2074757"></a>

## asio::detail::io_uring_service::allocate_io_object

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 209 · prototype

```
ASIO_DECL io_object * asio::detail::io_uring_service::allocate_io_object()
```

Комментарий исходника

```
Allocate a new I/O object.
```

<a id="sym-2074758"></a>

## asio::detail::io_uring_service::free_io_object

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 212 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::free_io_object(io_object * s)
```

Комментарий исходника

```
Free an existing I/O object.
```

<a id="sym-2074759"></a>

## asio::detail::io_uring_service::do_cancel_ops

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 217 · prototype

```
ASIO_DECL bool asio::detail::io_uring_service::do_cancel_ops(per_io_object_data & io_obj,op_queue<operation> & ops)
```

Комментарий исходника

```
Helper function to cancel all operations associated with the given I/O
object. This function must be called while the I/O object's mutex is held.
Returns true if there are operations for which cancellation is pending.
```

<a id="sym-2074760"></a>

## asio::detail::io_uring_service::do_add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 221 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::do_add_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to add a new timer queue.
```

<a id="sym-2074761"></a>

## asio::detail::io_uring_service::do_remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 224 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::do_remove_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to remove a timer queue.
```

<a id="sym-2074762"></a>

## asio::detail::io_uring_service::update_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 227 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::update_timeout()
```

Комментарий исходника

```
Called to recalculate and update the timeout.
```

<a id="sym-2074763"></a>

## asio::detail::io_uring_service::get_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 230 · prototype

```
ASIO_DECL __kernel_timespec asio::detail::io_uring_service::get_timeout() const
```

Комментарий исходника

```
Get the current timeout value.
```

<a id="sym-2074764"></a>

## asio::detail::io_uring_service::get_sqe

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 233 · prototype

```
ASIO_DECL::io_uring_sqe * asio::detail::io_uring_service::get_sqe()
```

Комментарий исходника

```
Get a new submission queue entry, flushing the queue if necessary.
```

<a id="sym-2074765"></a>

## asio::detail::io_uring_service::submit_sqes

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 236 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::submit_sqes()
```

Комментарий исходника

```
Submit pending submission queue entries.
```

<a id="sym-2074766"></a>

## asio::detail::io_uring_service::post_submit_sqes_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 239 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::post_submit_sqes_op(mutex::scoped_lock & lock)
```

Комментарий исходника

```
Post an operation to submit the pending submission queue entries.
```

<a id="sym-2074767"></a>

## asio::detail::io_uring_service::push_submit_sqes_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 242 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::push_submit_sqes_op(op_queue<operation> & ops)
```

Комментарий исходника

```
Push an operation to submit the pending submission queue entries.
```

<a id="sym-2074768"></a>

## asio::detail::io_uring_service::submit_sqes_op::submit_sqes_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 251 · prototype

```
ASIO_DECL asio::detail::io_uring_service::submit_sqes_op::submit_sqes_op(io_uring_service * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074769"></a>

## asio::detail::io_uring_service::submit_sqes_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_service.hpp, строка 252 · prototype

```
ASIO_DECL void asio::detail::io_uring_service::submit_sqes_op::do_complete(void * owner,operation * base,const asio::error_code & ec,std::size_t bytes_transferred)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074770"></a>

## asio::detail::io_uring_socket_accept_op_base::io_uring_socket_accept_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_accept_op.hpp, строка 40 · function

```
asio::detail::io_uring_socket_accept_op_base::io_uring_socket_accept_op_base(const asio::error_code & success_ec,socket_type socket,socket_ops::state_type state,Socket & peer,const Protocol & protocol,typename Protocol::endpoint * peer_endpoint,func_type complete_func)
```

AST · строки 40–54

```
44 Инициализирует — : io_uring_operation(success_ec, &io_uring_socket_accept_op_base::do_prepare, &io_uring_socket_accept_op_base::do_perform, complete_func), socket_(socket), state_(state), peer_(peer), protocol_(protocol), peer_endpoint_(peer_endpoint), addrlen_(peer_endpoint ? peer_endpoint->capacity() : 0)
53 Пустое тело функции.
```

<a id="sym-2074771"></a>

## asio::detail::io_uring_socket_accept_op_base::do_prepare

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_accept_op.hpp, строка 56 · function

```
void asio::detail::io_uring_socket_accept_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 56–72

```
58 Вызывает ASIO_ASSUME(base != 0)
59 Объявляет — io_uring_socket_accept_op_base* o( static_cast<io_uring_socket_accept_op_base*>(base));
62 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
64   Вызывает ::io_uring_prep_poll_add(sqe, o->socket_, POLLIN)
66 Иначе
68   Вызывает ::io_uring_prep_accept(sqe, o->socket_, o->peer_endpoint_ ? o->peer_endpoint_->data() : 0, o->peer_endpoint_ ? &o->addrlen_ : 0, 0)
```

<a id="sym-2074772"></a>

## asio::detail::io_uring_socket_accept_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_accept_op.hpp, строка 74 · function

```
bool asio::detail::io_uring_socket_accept_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 74–102

```
76 Вызывает ASIO_ASSUME(base != 0)
77 Объявляет — io_uring_socket_accept_op_base* o( static_cast<io_uring_socket_accept_op_base*>(base));
80 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
82   Объявляет — socket_type new_socket = invalid_socket;
83   Объявляет — std::size_t addrlen = static_cast<std::size_t>(o->addrlen_);
84   Объявляет — bool result = socket_ops::non_blocking_accept(o->socket_, o->state_, o->peer_endpoint_ ? o->peer_endpoint_->data() : 0, o->peer_endpoint_ ? &addrlen : 0, o->ec_, new_socket);
87   Вызывает o->new_socket_.reset(new_socket)
88   Записывает в o->addrlen_ значение static_cast<socklen_t>(addrlen)
89   Возвращает result
92 Если (o->ec_ && o->ec_ == asio::error::would_block)
94   Обновляет o->state_ операцией |= с socket_ops::internal_non_blocking
95   Возвращает false
98 Если (after_completion && !o->ec_)
99   Вызывает o->new_socket_.reset(static_cast<int>(o->bytes_transferred_))
101 Возвращает after_completion
```

<a id="sym-2074773"></a>

## asio::detail::io_uring_socket_accept_op_base::do_assign

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_accept_op.hpp, строка 104 · function

```
void asio::detail::io_uring_socket_accept_op_base::do_assign()
```

AST · строки 104–114

```
106 Если (new_socket_.get() != invalid_socket)
108   Если (peer_endpoint_)
109     Вызывает peer_endpoint_->resize(addrlen_)
110   Вызывает peer_.assign(protocol_, new_socket_.get(), ec_)
111   Если (!ec_)
112     Вызывает new_socket_.release()
```

<a id="sym-2074774"></a>

## asio::detail::io_uring_socket_accept_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_accept_op.hpp, строка 132 · prototype

```
asio::detail::io_uring_socket_accept_op::ASIO_DEFINE_HANDLER_PTR(io_uring_socket_accept_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2074775"></a>

## asio::detail::io_uring_socket_accept_op::io_uring_socket_accept_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_accept_op.hpp, строка 134 · function

```
asio::detail::io_uring_socket_accept_op::io_uring_socket_accept_op(const asio::error_code & success_ec,socket_type socket,socket_ops::state_type state,Socket & peer,const Protocol & protocol,typename Protocol::endpoint * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 134–144

```
138 Инициализирует — : io_uring_socket_accept_op_base<Socket, Protocol>( success_ec, socket, state, peer, protocol, peer_endpoint, &io_uring_socket_accept_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
143 Пустое тело функции.
```

<a id="sym-2074776"></a>

## asio::detail::io_uring_socket_accept_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_accept_op.hpp, строка 146 · function

```
void asio::detail::io_uring_socket_accept_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 146–187

```
151 Вызывает ASIO_ASSUME(base != 0)
152 Объявляет — io_uring_socket_accept_op* o(static_cast<io_uring_socket_accept_op*>(base));
153 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
156 Если (owner)
157   Вызывает o->do_assign()
159 Вызывает ASIO_HANDLER_COMPLETION((*o))
162 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
166 Вызывает ASIO_ERROR_LOCATION(o->ec_)
174 Объявляет — detail::binder1<Handler, asio::error_code> handler(o->handler_, o->ec_);
176 Записывает в p.h значение asio::detail::addressof(handler.handler_)
177 Вызывает p.reset()
180 Если (owner)
182   Объявляет — fenced_block b(fenced_block::half);
183   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
184   Вызывает w.complete(handler, handler.handler_)
185   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2074777"></a>

## asio::detail::io_uring_socket_move_accept_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_accept_op.hpp, строка 203 · prototype

```
asio::detail::io_uring_socket_move_accept_op::ASIO_DEFINE_HANDLER_PTR(io_uring_socket_move_accept_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2074778"></a>

## asio::detail::io_uring_socket_move_accept_op::io_uring_socket_move_accept_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_accept_op.hpp, строка 205 · function

```
asio::detail::io_uring_socket_move_accept_op::io_uring_socket_move_accept_op(const asio::error_code & success_ec,const PeerIoExecutor & peer_io_ex,socket_type socket,socket_ops::state_type state,const Protocol & protocol,typename Protocol::endpoint * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 205–217

```
210 Инициализирует — : peer_socket_type(peer_io_ex), io_uring_socket_accept_op_base<peer_socket_type, Protocol>( success_ec, socket, state, *this, protocol, peer_endpoint, &io_uring_socket_move_accept_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
216 Пустое тело функции.
```

<a id="sym-2074779"></a>

## asio::detail::io_uring_socket_move_accept_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_accept_op.hpp, строка 219 · function

```
void asio::detail::io_uring_socket_move_accept_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 219–263

```
224 Вызывает ASIO_ASSUME(base != 0)
225 Объявляет — io_uring_socket_move_accept_op* o( static_cast<io_uring_socket_move_accept_op*>(base));
227 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
230 Если (owner)
231   Вызывает o->do_assign()
233 Вызывает ASIO_HANDLER_COMPLETION((*o))
236 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
240 Вызывает ASIO_ERROR_LOCATION(o->ec_)
248 Объявляет — detail::move_binder2<Handler, asio::error_code, peer_socket_type> handler(0, static_cast<Handler&&>(o->handler_), o->ec_, static_cast<peer_socket_type&&>(*o));
252 Записывает в p.h значение asio::detail::addressof(handler.handler_)
253 Вызывает p.reset()
256 Если (owner)
258   Объявляет — fenced_block b(fenced_block::half);
259   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, "..."))
260   Вызывает w.complete(handler, handler.handler_)
261   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2074780"></a>

## asio::detail::io_uring_socket_connect_op_base::io_uring_socket_connect_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_connect_op.hpp, строка 39 · function

```
asio::detail::io_uring_socket_connect_op_base::io_uring_socket_connect_op_base(const asio::error_code & success_ec,socket_type socket,const typename Protocol::endpoint & endpoint,func_type complete_func)
```

AST · строки 39–48

```
42 Инициализирует — : io_uring_operation(success_ec, &io_uring_socket_connect_op_base::do_prepare, &io_uring_socket_connect_op_base::do_perform, complete_func), socket_(socket), endpoint_(endpoint)
47 Пустое тело функции.
```

<a id="sym-2074781"></a>

## asio::detail::io_uring_socket_connect_op_base::do_prepare

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_connect_op.hpp, строка 50 · function

```
void asio::detail::io_uring_socket_connect_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 50–59

```
52 Вызывает ASIO_ASSUME(base != 0)
53 Объявляет — io_uring_socket_connect_op_base* o( static_cast<io_uring_socket_connect_op_base*>(base));
56 Вызывает ::io_uring_prep_connect(sqe, o->socket_, static_cast<sockaddr*>(o->endpoint_.data()), static_cast<socklen_t>(o->endpoint_.size()))
```

<a id="sym-2074782"></a>

## asio::detail::io_uring_socket_connect_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_connect_op.hpp, строка 61 · function

```
bool asio::detail::io_uring_socket_connect_op_base::do_perform(io_uring_operation *,bool after_completion)
```

AST · строки 61–64

```
63 Возвращает after_completion
```

<a id="sym-2074783"></a>

## asio::detail::io_uring_socket_connect_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_connect_op.hpp, строка 76 · prototype

```
asio::detail::io_uring_socket_connect_op::ASIO_DEFINE_HANDLER_PTR(io_uring_socket_connect_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2074784"></a>

## asio::detail::io_uring_socket_connect_op::io_uring_socket_connect_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_connect_op.hpp, строка 78 · function

```
asio::detail::io_uring_socket_connect_op::io_uring_socket_connect_op(const asio::error_code & success_ec,socket_type socket,const typename Protocol::endpoint & endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 78–86

```
81 Инициализирует — : io_uring_socket_connect_op_base<Protocol>(success_ec, socket, endpoint, &io_uring_socket_connect_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
85 Пустое тело функции.
```

<a id="sym-2074785"></a>

## asio::detail::io_uring_socket_connect_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_connect_op.hpp, строка 88 · function

```
void asio::detail::io_uring_socket_connect_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 88–126

```
93 Вызывает ASIO_ASSUME(base != 0)
94 Объявляет — io_uring_socket_connect_op* o (static_cast<io_uring_socket_connect_op*>(base));
96 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
98 Вызывает ASIO_HANDLER_COMPLETION((*o))
101 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
105 Вызывает ASIO_ERROR_LOCATION(o->ec_)
113 Объявляет — detail::binder1<Handler, asio::error_code> handler(o->handler_, o->ec_);
115 Записывает в p.h значение asio::detail::addressof(handler.handler_)
116 Вызывает p.reset()
119 Если (owner)
121   Объявляет — fenced_block b(fenced_block::half);
122   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_))
123   Вызывает w.complete(handler, handler.handler_)
124   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2074786"></a>

## asio::detail::io_uring_socket_recv_op_base::io_uring_socket_recv_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recv_op.hpp, строка 39 · function

```
asio::detail::io_uring_socket_recv_op_base::io_uring_socket_recv_op_base(const asio::error_code & success_ec,socket_type socket,socket_ops::state_type state,const MutableBufferSequence & buffers,socket_base::message_flags flags,func_type complete_func)
```

AST · строки 39–55

```
43 Инициализирует — : io_uring_operation(success_ec, &io_uring_socket_recv_op_base::do_prepare, &io_uring_socket_recv_op_base::do_perform, complete_func), socket_(socket), state_(state), buffers_(buffers), flags_(flags), bufs_(buffers), msghdr_()
53 Записывает в msghdr_.msg_iov значение bufs_.buffers()
54 Записывает в msghdr_.msg_iovlen значение static_cast<int>(bufs_.count())
```

<a id="sym-2074787"></a>

## asio::detail::io_uring_socket_recv_op_base::do_prepare

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recv_op.hpp, строка 57 · function

```
void asio::detail::io_uring_socket_recv_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 57–79

```
59 Вызывает ASIO_ASSUME(base != 0)
60 Объявляет — io_uring_socket_recv_op_base* o( static_cast<io_uring_socket_recv_op_base*>(base));
63 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
65   Объявляет — bool except_op = (o->flags_ & socket_base::message_out_of_band) != 0;
66   Вызывает ::io_uring_prep_poll_add(sqe, o->socket_, except_op ? POLLPRI : POLLIN)
68 Иначе
68   Если (o->bufs_.is_single_buffer && o->bufs_.is_registered_buffer && o->flags_ == 0)
71     Вызывает ::io_uring_prep_read_fixed(sqe, o->socket_, o->bufs_.buffers()->iov_base, o->bufs_.buffers()->iov_len, 0, o->bufs_.registered_id().native_handle())
75   Иначе
77     Вызывает ::io_uring_prep_recvmsg(sqe, o->socket_, &o->msghdr_, o->flags_)
```

<a id="sym-2074788"></a>

## asio::detail::io_uring_socket_recv_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recv_op.hpp, строка 81 · function

```
bool asio::detail::io_uring_socket_recv_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 81–123

```
83 Вызывает ASIO_ASSUME(base != 0)
84 Объявляет — io_uring_socket_recv_op_base* o( static_cast<io_uring_socket_recv_op_base*>(base));
87 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
89   Объявляет — bool except_op = (o->flags_ & socket_base::message_out_of_band) != 0;
90   Если (after_completion || !except_op)
92     Если (o->bufs_.is_single_buffer)
94       Возвращает socket_ops::non_blocking_recv1(o->socket_, o->bufs_.first(o->buffers_).data(), o->bufs_.first(o->buffers_).size(), o->flags_, (o->state_ & socket_ops::stream_oriented) != 0, o->ec_, o->bytes_transferred_)
100     Иначе
102       Возвращает socket_ops::non_blocking_recv(o->socket_, o->bufs_.buffers(), o->bufs_.count(), o->flags_, (o->state_ & socket_ops::stream_oriented) != 0, o->ec_, o->bytes_transferred_)
109 Иначе
109   Если (after_completion)
111     Если (!o->ec_ && o->bytes_transferred_ == 0)
112       Если ((o->state_ & socket_ops::stream_oriented) != 0)
113         Записывает в o->ec_ значение asio::error::eof
116 Если (o->ec_ && o->ec_ == asio::error::would_block)
118   Обновляет o->state_ операцией |= с socket_ops::internal_non_blocking
119   Возвращает false
122 Возвращает after_completion
```

<a id="sym-2074789"></a>

## asio::detail::io_uring_socket_recv_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recv_op.hpp, строка 140 · prototype

```
asio::detail::io_uring_socket_recv_op::ASIO_DEFINE_HANDLER_PTR(io_uring_socket_recv_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2074790"></a>

## asio::detail::io_uring_socket_recv_op::io_uring_socket_recv_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recv_op.hpp, строка 142 · function

```
asio::detail::io_uring_socket_recv_op::io_uring_socket_recv_op(const asio::error_code & success_ec,int socket,socket_ops::state_type state,const MutableBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 142–151

```
146 Инициализирует — : io_uring_socket_recv_op_base<MutableBufferSequence>(success_ec, socket, state, buffers, flags, &io_uring_socket_recv_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
150 Пустое тело функции.
```

<a id="sym-2074791"></a>

## asio::detail::io_uring_socket_recv_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recv_op.hpp, строка 153 · function

```
void asio::detail::io_uring_socket_recv_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 153–191

```
158 Вызывает ASIO_ASSUME(base != 0)
159 Объявляет — io_uring_socket_recv_op* o (static_cast<io_uring_socket_recv_op*>(base));
161 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
163 Вызывает ASIO_HANDLER_COMPLETION((*o))
166 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
170 Вызывает ASIO_ERROR_LOCATION(o->ec_)
178 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
180 Записывает в p.h значение asio::detail::addressof(handler.handler_)
181 Вызывает p.reset()
184 Если (owner)
186   Объявляет — fenced_block b(fenced_block::half);
187   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
188   Вызывает w.complete(handler, handler.handler_)
189   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2074792"></a>

## asio::detail::io_uring_socket_recvfrom_op_base::io_uring_socket_recvfrom_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recvfrom_op.hpp, строка 39 · function

```
asio::detail::io_uring_socket_recvfrom_op_base::io_uring_socket_recvfrom_op_base(const asio::error_code & success_ec,socket_type socket,socket_ops::state_type state,const MutableBufferSequence & buffers,Endpoint & endpoint,socket_base::message_flags flags,func_type complete_func)
```

AST · строки 39–59

```
43 Инициализирует — : io_uring_operation(success_ec, &io_uring_socket_recvfrom_op_base::do_prepare, &io_uring_socket_recvfrom_op_base::do_perform, complete_func), socket_(socket), state_(state), buffers_(buffers), sender_endpoint_(endpoint), flags_(flags), bufs_(buffers), msghdr_()
54 Записывает в msghdr_.msg_iov значение bufs_.buffers()
55 Записывает в msghdr_.msg_iovlen значение static_cast<int>(bufs_.count())
56 Записывает в msghdr_.msg_name значение static_cast<sockaddr*>( static_cast<void*>(sender_endpoint_.data()))
58 Записывает в msghdr_.msg_namelen значение sender_endpoint_.capacity()
```

<a id="sym-2074793"></a>

## asio::detail::io_uring_socket_recvfrom_op_base::do_prepare

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recvfrom_op.hpp, строка 61 · function

```
void asio::detail::io_uring_socket_recvfrom_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 61–76

```
63 Вызывает ASIO_ASSUME(base != 0)
64 Объявляет — io_uring_socket_recvfrom_op_base* o( static_cast<io_uring_socket_recvfrom_op_base*>(base));
67 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
69   Объявляет — bool except_op = (o->flags_ & socket_base::message_out_of_band) != 0;
70   Вызывает ::io_uring_prep_poll_add(sqe, o->socket_, except_op ? POLLPRI : POLLIN)
72 Иначе
74   Вызывает ::io_uring_prep_recvmsg(sqe, o->socket_, &o->msghdr_, o->flags_)
```

<a id="sym-2074794"></a>

## asio::detail::io_uring_socket_recvfrom_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recvfrom_op.hpp, строка 78 · function

```
bool asio::detail::io_uring_socket_recvfrom_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 78–120

```
80 Вызывает ASIO_ASSUME(base != 0)
81 Объявляет — io_uring_socket_recvfrom_op_base* o( static_cast<io_uring_socket_recvfrom_op_base*>(base));
84 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
86   Объявляет — bool except_op = (o->flags_ & socket_base::message_out_of_band) != 0;
87   Если (after_completion || !except_op)
89     Объявляет — std::size_t addr_len = o->sender_endpoint_.capacity();
90     Объявляет — bool result;
91     Если (o->bufs_.is_single_buffer)
93       Записывает в result значение socket_ops::non_blocking_recvfrom1(o->socket_, o->bufs_.first(o->buffers_).data(), o->bufs_.first(o->buffers_).size(), o->flags_, o->sender_endpoint_.data(), &addr_len, o->ec_, o->bytes_transferred_)
99     Иначе
101       Записывает в result значение socket_ops::non_blocking_recvfrom(o->socket_, o->bufs_.buffers(), o->bufs_.count(), o->flags_, o->sender_endpoint_.data(), &addr_len, o->ec_, o->bytes_transferred_)
106     Если (result && !o->ec_)
107       Вызывает o->sender_endpoint_.resize(addr_len)
110 Иначе
110   Если (after_completion && !o->ec_)
111     Вызывает o->sender_endpoint_.resize(o->msghdr_.msg_namelen)
113 Если (o->ec_ && o->ec_ == asio::error::would_block)
115   Обновляет o->state_ операцией |= с socket_ops::internal_non_blocking
116   Возвращает false
119 Возвращает after_completion
```

<a id="sym-2074795"></a>

## asio::detail::io_uring_socket_recvfrom_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recvfrom_op.hpp, строка 139 · prototype

```
asio::detail::io_uring_socket_recvfrom_op::ASIO_DEFINE_HANDLER_PTR(io_uring_socket_recvfrom_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2074796"></a>

## asio::detail::io_uring_socket_recvfrom_op::io_uring_socket_recvfrom_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recvfrom_op.hpp, строка 141 · function

```
asio::detail::io_uring_socket_recvfrom_op::io_uring_socket_recvfrom_op(const asio::error_code & success_ec,int socket,socket_ops::state_type state,const MutableBufferSequence & buffers,Endpoint & endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 141–152

```
146 Инициализирует — : io_uring_socket_recvfrom_op_base<MutableBufferSequence, Endpoint>( success_ec, socket, state, buffers, endpoint, flags, &io_uring_socket_recvfrom_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
151 Пустое тело функции.
```

<a id="sym-2074797"></a>

## asio::detail::io_uring_socket_recvfrom_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recvfrom_op.hpp, строка 154 · function

```
void asio::detail::io_uring_socket_recvfrom_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 154–192

```
159 Вызывает ASIO_ASSUME(base != 0)
160 Объявляет — io_uring_socket_recvfrom_op* o (static_cast<io_uring_socket_recvfrom_op*>(base));
162 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
164 Вызывает ASIO_HANDLER_COMPLETION((*o))
167 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
171 Вызывает ASIO_ERROR_LOCATION(o->ec_)
179 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
181 Записывает в p.h значение asio::detail::addressof(handler.handler_)
182 Вызывает p.reset()
185 Если (owner)
187   Объявляет — fenced_block b(fenced_block::half);
188   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
189   Вызывает w.complete(handler, handler.handler_)
190   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2074798"></a>

## asio::detail::io_uring_socket_recvmsg_op_base::io_uring_socket_recvmsg_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recvmsg_op.hpp, строка 39 · function

```
asio::detail::io_uring_socket_recvmsg_op_base::io_uring_socket_recvmsg_op_base(const asio::error_code & success_ec,socket_type socket,socket_ops::state_type state,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,func_type complete_func)
```

AST · строки 39–56

```
43 Инициализирует — : io_uring_operation(success_ec, &io_uring_socket_recvmsg_op_base::do_prepare, &io_uring_socket_recvmsg_op_base::do_perform, complete_func), socket_(socket), state_(state), buffers_(buffers), in_flags_(in_flags), out_flags_(out_flags), bufs_(buffers), msghdr_()
54 Записывает в msghdr_.msg_iov значение bufs_.buffers()
55 Записывает в msghdr_.msg_iovlen значение static_cast<int>(bufs_.count())
```

<a id="sym-2074799"></a>

## asio::detail::io_uring_socket_recvmsg_op_base::do_prepare

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recvmsg_op.hpp, строка 58 · function

```
void asio::detail::io_uring_socket_recvmsg_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 58–73

```
60 Вызывает ASIO_ASSUME(base != 0)
61 Объявляет — io_uring_socket_recvmsg_op_base* o( static_cast<io_uring_socket_recvmsg_op_base*>(base));
64 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
66   Объявляет — bool except_op = (o->in_flags_ & socket_base::message_out_of_band) != 0;
67   Вызывает ::io_uring_prep_poll_add(sqe, o->socket_, except_op ? POLLPRI : POLLIN)
69 Иначе
71   Вызывает ::io_uring_prep_recvmsg(sqe, o->socket_, &o->msghdr_, o->in_flags_)
```

<a id="sym-2074800"></a>

## asio::detail::io_uring_socket_recvmsg_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recvmsg_op.hpp, строка 75 · function

```
bool asio::detail::io_uring_socket_recvmsg_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 75–106

```
77 Вызывает ASIO_ASSUME(base != 0)
78 Объявляет — io_uring_socket_recvmsg_op_base* o( static_cast<io_uring_socket_recvmsg_op_base*>(base));
81 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
83   Объявляет — bool except_op = (o->in_flags_ & socket_base::message_out_of_band) != 0;
84   Если (after_completion || !except_op)
86     Возвращает socket_ops::non_blocking_recvmsg(o->socket_, o->bufs_.buffers(), o->bufs_.count(), o->in_flags_, o->out_flags_, o->ec_, o->bytes_transferred_)
91 Иначе
91   Если (after_completion)
93     Если (!o->ec_)
94       Записывает в o->out_flags_ значение o->msghdr_.msg_flags
95     Иначе
96       Записывает в o->out_flags_ значение 0
99 Если (o->ec_ && o->ec_ == asio::error::would_block)
101   Обновляет o->state_ операцией |= с socket_ops::internal_non_blocking
102   Возвращает false
105 Возвращает after_completion
```

<a id="sym-2074801"></a>

## asio::detail::io_uring_socket_recvmsg_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recvmsg_op.hpp, строка 124 · prototype

```
asio::detail::io_uring_socket_recvmsg_op::ASIO_DEFINE_HANDLER_PTR(io_uring_socket_recvmsg_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2074802"></a>

## asio::detail::io_uring_socket_recvmsg_op::io_uring_socket_recvmsg_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recvmsg_op.hpp, строка 126 · function

```
asio::detail::io_uring_socket_recvmsg_op::io_uring_socket_recvmsg_op(const asio::error_code & success_ec,int socket,socket_ops::state_type state,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 126–138

```
132 Инициализирует — : io_uring_socket_recvmsg_op_base<MutableBufferSequence>(success_ec, socket, state, buffers, in_flags, out_flags, &io_uring_socket_recvmsg_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
137 Пустое тело функции.
```

<a id="sym-2074803"></a>

## asio::detail::io_uring_socket_recvmsg_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_recvmsg_op.hpp, строка 140 · function

```
void asio::detail::io_uring_socket_recvmsg_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 140–178

```
145 Вызывает ASIO_ASSUME(base != 0)
146 Объявляет — io_uring_socket_recvmsg_op* o (static_cast<io_uring_socket_recvmsg_op*>(base));
148 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
150 Вызывает ASIO_HANDLER_COMPLETION((*o))
153 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
157 Вызывает ASIO_ERROR_LOCATION(o->ec_)
165 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
167 Записывает в p.h значение asio::detail::addressof(handler.handler_)
168 Вызывает p.reset()
171 Если (owner)
173   Объявляет — fenced_block b(fenced_block::half);
174   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
175   Вызывает w.complete(handler, handler.handler_)
176   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2074804"></a>

## asio::detail::io_uring_socket_send_op_base::io_uring_socket_send_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_send_op.hpp, строка 39 · function

```
asio::detail::io_uring_socket_send_op_base::io_uring_socket_send_op_base(const asio::error_code & success_ec,socket_type socket,socket_ops::state_type state,const ConstBufferSequence & buffers,socket_base::message_flags flags,func_type complete_func)
```

AST · строки 39–55

```
43 Инициализирует — : io_uring_operation(success_ec, &io_uring_socket_send_op_base::do_prepare, &io_uring_socket_send_op_base::do_perform, complete_func), socket_(socket), state_(state), buffers_(buffers), flags_(flags), bufs_(buffers), msghdr_()
53 Записывает в msghdr_.msg_iov значение bufs_.buffers()
54 Записывает в msghdr_.msg_iovlen значение static_cast<int>(bufs_.count())
```

<a id="sym-2074805"></a>

## asio::detail::io_uring_socket_send_op_base::do_prepare

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_send_op.hpp, строка 57 · function

```
void asio::detail::io_uring_socket_send_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 57–78

```
59 Вызывает ASIO_ASSUME(base != 0)
60 Объявляет — io_uring_socket_send_op_base* o( static_cast<io_uring_socket_send_op_base*>(base));
63 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
65   Вызывает ::io_uring_prep_poll_add(sqe, o->socket_, POLLOUT)
67 Иначе
67   Если (o->bufs_.is_single_buffer && o->bufs_.is_registered_buffer && o->flags_ == 0)
70     Вызывает ::io_uring_prep_write_fixed(sqe, o->socket_, o->bufs_.buffers()->iov_base, o->bufs_.buffers()->iov_len, 0, o->bufs_.registered_id().native_handle())
74   Иначе
76     Вызывает ::io_uring_prep_sendmsg(sqe, o->socket_, &o->msghdr_, o->flags_)
```

<a id="sym-2074806"></a>

## asio::detail::io_uring_socket_send_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_send_op.hpp, строка 80 · function

```
bool asio::detail::io_uring_socket_send_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 80–110

```
82 Вызывает ASIO_ASSUME(base != 0)
83 Объявляет — io_uring_socket_send_op_base* o( static_cast<io_uring_socket_send_op_base*>(base));
86 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
88   Если (o->bufs_.is_single_buffer)
90     Возвращает socket_ops::non_blocking_send1(o->socket_, o->bufs_.first(o->buffers_).data(), o->bufs_.first(o->buffers_).size(), o->flags_, o->ec_, o->bytes_transferred_)
95   Иначе
97     Возвращает socket_ops::non_blocking_send(o->socket_, o->bufs_.buffers(), o->bufs_.count(), o->flags_, o->ec_, o->bytes_transferred_)
103 Если (o->ec_ && o->ec_ == asio::error::would_block)
105   Обновляет o->state_ операцией |= с socket_ops::internal_non_blocking
106   Возвращает false
109 Возвращает after_completion
```

<a id="sym-2074807"></a>

## asio::detail::io_uring_socket_send_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_send_op.hpp, строка 126 · prototype

```
asio::detail::io_uring_socket_send_op::ASIO_DEFINE_HANDLER_PTR(io_uring_socket_send_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2074808"></a>

## asio::detail::io_uring_socket_send_op::io_uring_socket_send_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_send_op.hpp, строка 128 · function

```
asio::detail::io_uring_socket_send_op::io_uring_socket_send_op(const asio::error_code & success_ec,int socket,socket_ops::state_type state,const ConstBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 128–137

```
132 Инициализирует — : io_uring_socket_send_op_base<ConstBufferSequence>(success_ec, socket, state, buffers, flags, &io_uring_socket_send_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
136 Пустое тело функции.
```

<a id="sym-2074809"></a>

## asio::detail::io_uring_socket_send_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_send_op.hpp, строка 139 · function

```
void asio::detail::io_uring_socket_send_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 139–177

```
144 Вызывает ASIO_ASSUME(base != 0)
145 Объявляет — io_uring_socket_send_op* o (static_cast<io_uring_socket_send_op*>(base));
147 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
149 Вызывает ASIO_HANDLER_COMPLETION((*o))
152 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
156 Вызывает ASIO_ERROR_LOCATION(o->ec_)
164 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
166 Записывает в p.h значение asio::detail::addressof(handler.handler_)
167 Вызывает p.reset()
170 Если (owner)
172   Объявляет — fenced_block b(fenced_block::half);
173   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
174   Вызывает w.complete(handler, handler.handler_)
175   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2074810"></a>

## asio::detail::io_uring_socket_sendto_op_base::io_uring_socket_sendto_op_base

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_sendto_op.hpp, строка 39 · function

```
asio::detail::io_uring_socket_sendto_op_base::io_uring_socket_sendto_op_base(const asio::error_code & success_ec,socket_type socket,socket_ops::state_type state,const ConstBufferSequence & buffers,const Endpoint & endpoint,socket_base::message_flags flags,func_type complete_func)
```

AST · строки 39–59

```
43 Инициализирует — : io_uring_operation(success_ec, &io_uring_socket_sendto_op_base::do_prepare, &io_uring_socket_sendto_op_base::do_perform, complete_func), socket_(socket), state_(state), buffers_(buffers), destination_(endpoint), flags_(flags), bufs_(buffers), msghdr_()
54 Записывает в msghdr_.msg_iov значение bufs_.buffers()
55 Записывает в msghdr_.msg_iovlen значение static_cast<int>(bufs_.count())
56 Записывает в msghdr_.msg_name значение static_cast<sockaddr*>( static_cast<void*>(destination_.data()))
58 Записывает в msghdr_.msg_namelen значение destination_.size()
```

<a id="sym-2074811"></a>

## asio::detail::io_uring_socket_sendto_op_base::do_prepare

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_sendto_op.hpp, строка 61 · function

```
void asio::detail::io_uring_socket_sendto_op_base::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 61–75

```
63 Вызывает ASIO_ASSUME(base != 0)
64 Объявляет — io_uring_socket_sendto_op_base* o( static_cast<io_uring_socket_sendto_op_base*>(base));
67 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
69   Вызывает ::io_uring_prep_poll_add(sqe, o->socket_, POLLOUT)
71 Иначе
73   Вызывает ::io_uring_prep_sendmsg(sqe, o->socket_, &o->msghdr_, o->flags_)
```

<a id="sym-2074812"></a>

## asio::detail::io_uring_socket_sendto_op_base::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_sendto_op.hpp, строка 77 · function

```
bool asio::detail::io_uring_socket_sendto_op_base::do_perform(io_uring_operation * base,bool after_completion)
```

AST · строки 77–109

```
79 Вызывает ASIO_ASSUME(base != 0)
80 Объявляет — io_uring_socket_sendto_op_base* o( static_cast<io_uring_socket_sendto_op_base*>(base));
83 Если ((o->state_ & socket_ops::internal_non_blocking) != 0)
85   Если (o->bufs_.is_single_buffer)
87     Возвращает socket_ops::non_blocking_sendto1(o->socket_, o->bufs_.first(o->buffers_).data(), o->bufs_.first(o->buffers_).size(), o->flags_, o->destination_.data(), o->destination_.size(), o->ec_, o->bytes_transferred_)
93   Иначе
95     Возвращает socket_ops::non_blocking_sendto(o->socket_, o->bufs_.buffers(), o->bufs_.count(), o->flags_, o->destination_.data(), o->destination_.size(), o->ec_, o->bytes_transferred_)
102 Если (o->ec_ && o->ec_ == asio::error::would_block)
104   Обновляет o->state_ операцией |= с socket_ops::internal_non_blocking
105   Возвращает false
108 Возвращает after_completion
```

<a id="sym-2074813"></a>

## asio::detail::io_uring_socket_sendto_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_sendto_op.hpp, строка 127 · prototype

```
asio::detail::io_uring_socket_sendto_op::ASIO_DEFINE_HANDLER_PTR(io_uring_socket_sendto_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2074814"></a>

## asio::detail::io_uring_socket_sendto_op::io_uring_socket_sendto_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_sendto_op.hpp, строка 129 · function

```
asio::detail::io_uring_socket_sendto_op::io_uring_socket_sendto_op(const asio::error_code & success_ec,int socket,socket_ops::state_type state,const ConstBufferSequence & buffers,const Endpoint & endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 129–140

```
134 Инициализирует — : io_uring_socket_sendto_op_base<ConstBufferSequence, Endpoint>( success_ec, socket, state, buffers, endpoint, flags, &io_uring_socket_sendto_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex)
139 Пустое тело функции.
```

<a id="sym-2074815"></a>

## asio::detail::io_uring_socket_sendto_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_sendto_op.hpp, строка 142 · function

```
void asio::detail::io_uring_socket_sendto_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 142–180

```
147 Вызывает ASIO_ASSUME(base != 0)
148 Объявляет — io_uring_socket_sendto_op* o (static_cast<io_uring_socket_sendto_op*>(base));
150 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
152 Вызывает ASIO_HANDLER_COMPLETION((*o))
155 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
159 Вызывает ASIO_ERROR_LOCATION(o->ec_)
167 Объявляет — detail::binder2<Handler, asio::error_code, std::size_t> handler(o->handler_, o->ec_, o->bytes_transferred_);
169 Записывает в p.h значение asio::detail::addressof(handler.handler_)
170 Вызывает p.reset()
173 Если (owner)
175   Объявляет — fenced_block b(fenced_block::half);
176   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
177   Вызывает w.complete(handler, handler.handler_)
178   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2074816"></a>

## asio::detail::io_uring_socket_service::implementation_type::implementation_type

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 65 · function

```
asio::detail::io_uring_socket_service::implementation_type::implementation_type()
```

AST · строки 65–68

```
66 Инициализирует — : protocol_(endpoint_type().protocol())
67 Пустое тело функции.
```

<a id="sym-2074817"></a>

## asio::detail::io_uring_socket_service::io_uring_socket_service

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 75 · function

```
asio::detail::io_uring_socket_service::io_uring_socket_service(execution_context & context)
```

AST · строки 75–80

```
76 Инициализирует — : execution_context_service_base< io_uring_socket_service<Protocol>>(context), io_uring_socket_service_base(context)
79 Пустое тело функции.
```

<a id="sym-2074818"></a>

## asio::detail::io_uring_socket_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 83 · function

```
void asio::detail::io_uring_socket_service::shutdown()
```

Передаёт управление this->base_shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает this->base_shutdown()
```

<a id="sym-2074819"></a>

## asio::detail::io_uring_socket_service::move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 89 · function

```
void asio::detail::io_uring_socket_service::move_construct(implementation_type & impl,implementation_type & other_impl)
```

AST · строки 89–96

```
92 Вызывает this->base_move_construct(impl, other_impl)
94 Записывает в impl.protocol_ значение other_impl.protocol_
95 Записывает в other_impl.protocol_ значение endpoint_type().protocol()
```

<a id="sym-2074820"></a>

## asio::detail::io_uring_socket_service::move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 99 · function

```
void asio::detail::io_uring_socket_service::move_assign(implementation_type & impl,io_uring_socket_service_base & other_service,implementation_type & other_impl)
```

AST · строки 99–107

```
103 Вызывает this->base_move_assign(impl, other_service, other_impl)
105 Записывает в impl.protocol_ значение other_impl.protocol_
106 Записывает в other_impl.protocol_ значение endpoint_type().protocol()
```

<a id="sym-2074821"></a>

## asio::detail::io_uring_socket_service::converting_move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 111 · function

```
void asio::detail::io_uring_socket_service::converting_move_construct(implementation_type & impl,io_uring_socket_service<Protocol1> &,typename io_uring_socket_service<Protocol1>::implementation_type & other_impl)
```

AST с фрагментами · строки 111–120

```
116 Вызывает this->base_move_construct(impl, other_impl)
118 Записывает в impl.protocol_ значение protocol_type(other_impl.protocol_)
119 Обновляет other_impl.protocol_ операцией = typename с Protocol1::endpoint().protocol()
```

<a id="sym-2074822"></a>

## asio::detail::io_uring_socket_service::open

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 123 · function

```
asio::error_code asio::detail::io_uring_socket_service::open(implementation_type & impl,const protocol_type & protocol,asio::error_code & ec)
```

AST · строки 123–131

```
126 Если (!do_open(impl, protocol.family(), protocol.type(), protocol.protocol(), ec))
128   Записывает в impl.protocol_ значение protocol
129 Вызывает ASIO_ERROR_LOCATION(ec)
130 Возвращает ec
```

<a id="sym-2074823"></a>

## asio::detail::io_uring_socket_service::assign

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 134 · function

```
asio::error_code asio::detail::io_uring_socket_service::assign(implementation_type & impl,const protocol_type & protocol,const native_handle_type & native_socket,asio::error_code & ec)
```

AST · строки 134–142

```
138 Если (!do_assign(impl, protocol.type(), native_socket, ec))
139   Записывает в impl.protocol_ значение protocol
140 Вызывает ASIO_ERROR_LOCATION(ec)
141 Возвращает ec
```

<a id="sym-2074824"></a>

## asio::detail::io_uring_socket_service::native_handle

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 145 · function

```
native_handle_type asio::detail::io_uring_socket_service::native_handle(implementation_type & impl)
```

AST · строки 145–148

```
147 Возвращает impl.socket_
```

<a id="sym-2074825"></a>

## asio::detail::io_uring_socket_service::bind

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 151 · function

```
asio::error_code asio::detail::io_uring_socket_service::bind(implementation_type & impl,const endpoint_type & endpoint,asio::error_code & ec)
```

AST · строки 151–157

```
154 Вызывает socket_ops::bind(impl.socket_, endpoint.data(), endpoint.size(), ec)
155 Вызывает ASIO_ERROR_LOCATION(ec)
156 Возвращает ec
```

<a id="sym-2074826"></a>

## asio::detail::io_uring_socket_service::set_option

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 161 · function

```
asio::error_code asio::detail::io_uring_socket_service::set_option(implementation_type & impl,const Option & option,asio::error_code & ec)
```

AST · строки 161–169

```
164 Вызывает socket_ops::setsockopt(impl.socket_, impl.state_, option.level(impl.protocol_), option.name(impl.protocol_), option.data(impl.protocol_), option.size(impl.protocol_), ec)
167 Вызывает ASIO_ERROR_LOCATION(ec)
168 Возвращает ec
```

<a id="sym-2074827"></a>

## asio::detail::io_uring_socket_service::get_option

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 173 · function

```
asio::error_code asio::detail::io_uring_socket_service::get_option(const implementation_type & impl,Option & option,asio::error_code & ec) const
```

AST · строки 173–184

```
176 Объявляет — std::size_t size = option.size(impl.protocol_);
177 Вызывает socket_ops::getsockopt(impl.socket_, impl.state_, option.level(impl.protocol_), option.name(impl.protocol_), option.data(impl.protocol_), &size, ec)
180 Если (!ec)
181   Вызывает option.resize(impl.protocol_, size)
182 Вызывает ASIO_ERROR_LOCATION(ec)
183 Возвращает ec
```

<a id="sym-2074828"></a>

## asio::detail::io_uring_socket_service::local_endpoint

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 187 · function

```
endpoint_type asio::detail::io_uring_socket_service::local_endpoint(const implementation_type & impl,asio::error_code & ec) const
```

AST · строки 187–199

```
190 Объявляет — endpoint_type endpoint;
191 Объявляет — std::size_t addr_len = endpoint.capacity();
192 Если (socket_ops::getsockname(impl.socket_, endpoint.data(), &addr_len, ec))
194   Вызывает ASIO_ERROR_LOCATION(ec)
195   Возвращает endpoint_type()
197 Вызывает endpoint.resize(addr_len)
198 Возвращает endpoint
```

<a id="sym-2074829"></a>

## asio::detail::io_uring_socket_service::remote_endpoint

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 202 · function

```
endpoint_type asio::detail::io_uring_socket_service::remote_endpoint(const implementation_type & impl,asio::error_code & ec) const
```

AST · строки 202–215

```
205 Объявляет — endpoint_type endpoint;
206 Объявляет — std::size_t addr_len = endpoint.capacity();
207 Если (socket_ops::getpeername(impl.socket_, endpoint.data(), &addr_len, false, ec))
210   Вызывает ASIO_ERROR_LOCATION(ec)
211   Возвращает endpoint_type()
213 Вызывает endpoint.resize(addr_len)
214 Возвращает endpoint
```

<a id="sym-2074830"></a>

## asio::detail::io_uring_socket_service::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 218 · function

```
asio::error_code asio::detail::io_uring_socket_service::shutdown(base_implementation_type & impl,socket_base::shutdown_type what,asio::error_code & ec)
```

AST · строки 218–224

```
221 Вызывает socket_ops::shutdown(impl.socket_, what, ec)
222 Вызывает ASIO_ERROR_LOCATION(ec)
223 Возвращает ec
```

<a id="sym-2074831"></a>

## asio::detail::io_uring_socket_service::send_to

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 229 · function

```
size_t asio::detail::io_uring_socket_service::send_to(implementation_type & impl,const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 229–254

```
233 Операция — typedef buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence> bufs_type;
236 Объявляет — size_t n;
237 Если (bufs_type::is_single_buffer)
239   Записывает в n значение socket_ops::sync_sendto1(impl.socket_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), flags, destination.data(), destination.size(), ec)
244 Иначе
246   Объявляет — bufs_type bufs(buffers);
247   Записывает в n значение socket_ops::sync_sendto(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, destination.data(), destination.size(), ec)
252 Вызывает ASIO_ERROR_LOCATION(ec)
253 Возвращает n
```

<a id="sym-2074832"></a>

## asio::detail::io_uring_socket_service::send_to

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 257 · function

```
size_t asio::detail::io_uring_socket_service::send_to(implementation_type & impl,const null_buffers &,const endpoint_type &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 257–265

```
262 Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
263 Вызывает ASIO_ERROR_LOCATION(ec)
264 Возвращает 0
```

<a id="sym-2074833"></a>

## asio::detail::io_uring_socket_service::async_send_to

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 270 · function

```
void asio::detail::io_uring_socket_service::async_send_to(implementation_type & impl,const ConstBufferSequence & buffers,const endpoint_type & destination,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 270–302

```
275 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
278 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
282 Операция — typedef io_uring_socket_sendto_op<ConstBufferSequence, endpoint_type, Handler, IoExecutor> op;
284 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
286 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, buffers, destination, flags, handler, io_ex)
290 Если (slot.is_connected())
292   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::write_op)
297 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_send_to"))
300 Вызывает start_op(impl, io_uring_service::write_op, p.p, is_continuation, false)
301 Записывает в p.v значение p.p = 0
```

<a id="sym-2074834"></a>

## asio::detail::io_uring_socket_service::async_send_to

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 306 · function

```
void asio::detail::io_uring_socket_service::async_send_to(implementation_type & impl,const null_buffers &,const endpoint_type &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 306–335

```
310 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
313 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
317 Операция — typedef io_uring_null_buffers_op<Handler, IoExecutor> op;
318 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
320 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, POLLOUT, handler, io_ex)
323 Если (slot.is_connected())
325   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::write_op)
330 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_send_to(null_buffers)"))
333 Вызывает start_op(impl, io_uring_service::write_op, p.p, is_continuation, false)
334 Записывает в p.v значение p.p = 0
```

<a id="sym-2074835"></a>

## asio::detail::io_uring_socket_service::receive_from

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 340 · function

```
size_t asio::detail::io_uring_socket_service::receive_from(implementation_type & impl,const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 340–368

```
345 Операция — typedef buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs_type;
348 Объявляет — std::size_t addr_len = sender_endpoint.capacity();
349 Объявляет — std::size_t n;
350 Если (bufs_type::is_single_buffer)
352   Записывает в n значение socket_ops::sync_recvfrom1(impl.socket_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), flags, sender_endpoint.data(), &addr_len, ec)
356 Иначе
358   Объявляет — bufs_type bufs(buffers);
359   Записывает в n значение socket_ops::sync_recvfrom(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, sender_endpoint.data(), &addr_len, ec)
363 Если (!ec)
364   Вызывает sender_endpoint.resize(addr_len)
366 Вызывает ASIO_ERROR_LOCATION(ec)
367 Возвращает n
```

<a id="sym-2074836"></a>

## asio::detail::io_uring_socket_service::receive_from

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 371 · function

```
size_t asio::detail::io_uring_socket_service::receive_from(implementation_type & impl,const null_buffers &,endpoint_type & sender_endpoint,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 371–383

```
376 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
379 Записывает в sender_endpoint значение endpoint_type()
381 Вызывает ASIO_ERROR_LOCATION(ec)
382 Возвращает 0
```

<a id="sym-2074837"></a>

## asio::detail::io_uring_socket_service::async_receive_from

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 390 · function

```
void asio::detail::io_uring_socket_service::async_receive_from(implementation_type & impl,const MutableBufferSequence & buffers,endpoint_type & sender_endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 390–425

```
395 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
398 Объявляет — int op_type = (flags & socket_base::message_out_of_band) ? io_uring_service::except_op : io_uring_service::read_op;
401 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
405 Операция — typedef io_uring_socket_recvfrom_op<MutableBufferSequence, endpoint_type, Handler, IoExecutor> op;
407 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
409 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, buffers, sender_endpoint, flags, handler, io_ex)
413 Если (slot.is_connected())
415   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>( &io_uring_service_, &impl.io_object_data_, op_type)
420 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive_from"))
423 Вызывает start_op(impl, op_type, p.p, is_continuation, false)
424 Записывает в p.v значение p.p = 0
```

<a id="sym-2074838"></a>

## asio::detail::io_uring_socket_service::async_receive_from

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 429 · function

```
void asio::detail::io_uring_socket_service::async_receive_from(implementation_type & impl,const null_buffers &,endpoint_type & sender_endpoint,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 429–474

```
433 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
436 Объявляет — int op_type;
437 Объявляет — int poll_flags;
438 Если ((flags & socket_base::message_out_of_band) != 0)
440   Записывает в op_type значение io_uring_service::except_op
441   Записывает в poll_flags значение POLLPRI
443 Иначе
445   Записывает в op_type значение io_uring_service::read_op
446   Записывает в poll_flags значение POLLIN
449 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
453 Операция — typedef io_uring_null_buffers_op<Handler, IoExecutor> op;
454 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
456 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, poll_flags, handler, io_ex)
459 Если (slot.is_connected())
461   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>( &io_uring_service_, &impl.io_object_data_, op_type)
466 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive_from(null_buffers)"))
470 Записывает в sender_endpoint значение endpoint_type()
472 Вызывает start_op(impl, op_type, p.p, is_continuation, false)
473 Записывает в p.v значение p.p = 0
```

<a id="sym-2074839"></a>

## asio::detail::io_uring_socket_service::accept

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 478 · function

```
asio::error_code asio::detail::io_uring_socket_service::accept(implementation_type & impl,Socket & peer,endpoint_type * peer_endpoint,asio::error_code & ec)
```

AST · строки 478–506

```
482 Если (peer.is_open())
484   Записывает в ec значение asio::error::already_open
485   Вызывает ASIO_ERROR_LOCATION(ec)
486   Возвращает ec
489 Объявляет — std::size_t addr_len = peer_endpoint ? peer_endpoint->capacity() : 0;
490 Объявляет — socket_holder new_socket(socket_ops::sync_accept(impl.socket_, impl.state_, peer_endpoint ? peer_endpoint->data() : 0, peer_endpoint ? &addr_len : 0, ec));
495 Если (new_socket.get() != invalid_socket)
497   Если (peer_endpoint)
498     Вызывает peer_endpoint->resize(addr_len)
499   Вызывает peer.assign(impl.protocol_, new_socket.get(), ec)
500   Если (!ec)
501     Вызывает new_socket.release()
504 Вызывает ASIO_ERROR_LOCATION(ec)
505 Возвращает ec
```

<a id="sym-2074840"></a>

## asio::detail::io_uring_socket_service::async_accept

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 511 · function

```
void asio::detail::io_uring_socket_service::async_accept(implementation_type & impl,Socket & peer,endpoint_type * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 511–540

```
514 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
517 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
521 Операция — typedef io_uring_socket_accept_op<Socket, Protocol, Handler, IoExecutor> op;
522 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
524 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, peer, impl.protocol_, peer_endpoint, handler, io_ex)
528 Если (slot.is_connected() && !peer.is_open())
530   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::read_op)
535 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_accept"))
538 Вызывает start_accept_op(impl, p.p, is_continuation, peer.is_open())
539 Записывает в p.v значение p.p = 0
```

<a id="sym-2074841"></a>

## asio::detail::io_uring_socket_service::async_move_accept

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 545 · function

```
void asio::detail::io_uring_socket_service::async_move_accept(implementation_type & impl,const PeerIoExecutor & peer_io_ex,endpoint_type * peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 545–576

```
549 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
552 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
556 Операция — typedef io_uring_socket_move_accept_op<Protocol, PeerIoExecutor, Handler, IoExecutor> op;
558 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
560 Записывает в p.p значение new (p.v) op(success_ec_, peer_io_ex, impl.socket_, impl.state_, impl.protocol_, peer_endpoint, handler, io_ex)
564 Если (slot.is_connected())
566   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::read_op)
571 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_accept"))
574 Вызывает start_accept_op(impl, p.p, is_continuation, false)
575 Записывает в p.v значение p.p = 0
```

<a id="sym-2074842"></a>

## asio::detail::io_uring_socket_service::connect

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 579 · function

```
asio::error_code asio::detail::io_uring_socket_service::connect(implementation_type & impl,const endpoint_type & peer_endpoint,asio::error_code & ec)
```

AST · строки 579–585

```
582 Вызывает socket_ops::sync_connect(impl.socket_, peer_endpoint.data(), peer_endpoint.size(), ec)
584 Возвращает ec
```

<a id="sym-2074843"></a>

## asio::detail::io_uring_socket_service::async_connect

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service.hpp, строка 589 · function

```
void asio::detail::io_uring_socket_service::async_connect(implementation_type & impl,const endpoint_type & peer_endpoint,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 589–619

```
593 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
596 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
600 Операция — typedef io_uring_socket_connect_op<Protocol, Handler, IoExecutor> op;
601 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
603 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, peer_endpoint, handler, io_ex)
607 Если (slot.is_connected())
609   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::write_op)
614 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_connect"))
617 Вызывает start_op(impl, io_uring_service::write_op, p.p, is_continuation, false)
618 Записывает в p.v значение p.p = 0
```

<a id="sym-2074844"></a>

## asio::detail::io_uring_socket_service_base::io_uring_socket_service_base

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 65 · prototype

```
ASIO_DECL asio::detail::io_uring_socket_service_base::io_uring_socket_service_base(execution_context & context)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2074845"></a>

## asio::detail::io_uring_socket_service_base::base_shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 68 · prototype

```
ASIO_DECL void asio::detail::io_uring_socket_service_base::base_shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2074846"></a>

## asio::detail::io_uring_socket_service_base::construct

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 71 · prototype

```
ASIO_DECL void asio::detail::io_uring_socket_service_base::construct(base_implementation_type & impl)
```

Комментарий исходника

```
Construct a new socket implementation.
```

<a id="sym-2074847"></a>

## asio::detail::io_uring_socket_service_base::base_move_construct

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 74 · prototype

```
ASIO_DECL void asio::detail::io_uring_socket_service_base::base_move_construct(base_implementation_type & impl,base_implementation_type & other_impl)
```

Комментарий исходника

```
Move-construct a new socket implementation.
```

<a id="sym-2074848"></a>

## asio::detail::io_uring_socket_service_base::base_move_assign

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 78 · prototype

```
ASIO_DECL void asio::detail::io_uring_socket_service_base::base_move_assign(base_implementation_type & impl,io_uring_socket_service_base & other_service,base_implementation_type & other_impl)
```

Комментарий исходника

```
Move-assign from another socket implementation.
```

<a id="sym-2074849"></a>

## asio::detail::io_uring_socket_service_base::destroy

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 83 · prototype

```
ASIO_DECL void asio::detail::io_uring_socket_service_base::destroy(base_implementation_type & impl)
```

Комментарий исходника

```
Destroy a socket implementation.
```

<a id="sym-2074850"></a>

## asio::detail::io_uring_socket_service_base::is_open

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 86 · function

```
bool asio::detail::io_uring_socket_service_base::is_open(const base_implementation_type & impl) const
```

Результат определяет оператор != для левого операнда impl.socket_ и правого операнда invalid_socket.

AST · строки 86–89

```
88 Возвращает impl.socket_ != invalid_socket
```

<a id="sym-2074851"></a>

## asio::detail::io_uring_socket_service_base::close

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 92 · prototype

```
ASIO_DECL asio::error_code asio::detail::io_uring_socket_service_base::close(base_implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Destroy a socket implementation.
```

<a id="sym-2074852"></a>

## asio::detail::io_uring_socket_service_base::release

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 96 · prototype

```
ASIO_DECL socket_type asio::detail::io_uring_socket_service_base::release(base_implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Release ownership of the socket.
```

<a id="sym-2074853"></a>

## asio::detail::io_uring_socket_service_base::native_handle

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 100 · function

```
native_handle_type asio::detail::io_uring_socket_service_base::native_handle(base_implementation_type & impl)
```

AST · строки 100–103

```
102 Возвращает impl.socket_
```

<a id="sym-2074854"></a>

## asio::detail::io_uring_socket_service_base::cancel

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 106 · prototype

```
ASIO_DECL asio::error_code asio::detail::io_uring_socket_service_base::cancel(base_implementation_type & impl,asio::error_code & ec)
```

Комментарий исходника

```
Cancel all operations associated with the socket.
```

<a id="sym-2074855"></a>

## asio::detail::io_uring_socket_service_base::at_mark

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 110 · function

```
bool asio::detail::io_uring_socket_service_base::at_mark(const base_implementation_type & impl,asio::error_code & ec) const
```

Возвращает результат socket_ops::sockatmark с аргументами impl.socket_, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–114

```
113 Возвращает socket_ops::sockatmark(impl.socket_, ec)
```

<a id="sym-2074856"></a>

## asio::detail::io_uring_socket_service_base::available

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 117 · function

```
std::size_t asio::detail::io_uring_socket_service_base::available(const base_implementation_type & impl,asio::error_code & ec) const
```

Возвращает результат socket_ops::available с аргументами impl.socket_, ec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–121

```
120 Возвращает socket_ops::available(impl.socket_, ec)
```

<a id="sym-2074857"></a>

## asio::detail::io_uring_socket_service_base::listen

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 124 · function

```
asio::error_code asio::detail::io_uring_socket_service_base::listen(base_implementation_type & impl,int backlog,asio::error_code & ec)
```

AST · строки 124–129

```
127 Вызывает socket_ops::listen(impl.socket_, backlog, ec)
128 Возвращает ec
```

<a id="sym-2074858"></a>

## asio::detail::io_uring_socket_service_base::io_control

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 133 · function

```
asio::error_code asio::detail::io_uring_socket_service_base::io_control(base_implementation_type & impl,IO_Control_Command & command,asio::error_code & ec)
```

AST · строки 133–139

```
136 Вызывает socket_ops::ioctl(impl.socket_, impl.state_, command.name(), static_cast<ioctl_arg_type*>(command.data()), ec)
138 Возвращает ec
```

<a id="sym-2074859"></a>

## asio::detail::io_uring_socket_service_base::non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 142 · function

```
bool asio::detail::io_uring_socket_service_base::non_blocking(const base_implementation_type & impl) const
```

AST · строки 142–145

```
144 Возвращает (impl.state_ & socket_ops::user_set_non_blocking) != 0
```

<a id="sym-2074860"></a>

## asio::detail::io_uring_socket_service_base::non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 148 · function

```
asio::error_code asio::detail::io_uring_socket_service_base::non_blocking(base_implementation_type & impl,bool mode,asio::error_code & ec)
```

AST · строки 148–153

```
151 Вызывает socket_ops::set_user_non_blocking(impl.socket_, impl.state_, mode, ec)
152 Возвращает ec
```

<a id="sym-2074861"></a>

## asio::detail::io_uring_socket_service_base::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 156 · function

```
bool asio::detail::io_uring_socket_service_base::native_non_blocking(const base_implementation_type & impl) const
```

AST · строки 156–159

```
158 Возвращает (impl.state_ & socket_ops::internal_non_blocking) != 0
```

<a id="sym-2074862"></a>

## asio::detail::io_uring_socket_service_base::native_non_blocking

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 162 · function

```
asio::error_code asio::detail::io_uring_socket_service_base::native_non_blocking(base_implementation_type & impl,bool mode,asio::error_code & ec)
```

AST · строки 162–167

```
165 Вызывает socket_ops::set_internal_non_blocking(impl.socket_, impl.state_, mode, ec)
166 Возвращает ec
```

<a id="sym-2074863"></a>

## asio::detail::io_uring_socket_service_base::wait

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 171 · function

```
asio::error_code asio::detail::io_uring_socket_service_base::wait(base_implementation_type & impl,socket_base::wait_type w,asio::error_code & ec)
```

AST · строки 171–191

```
174 Выбор ветви — switch (w)
176   Ветка socket_base::wait_read
177     Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
178     Выходит из ближайшего цикла или switch — break;
179   Ветка socket_base::wait_write
180     Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
181     Выходит из ближайшего цикла или switch — break;
182   Ветка socket_base::wait_error
183     Вызывает socket_ops::poll_error(impl.socket_, impl.state_, -1, ec)
184     Выходит из ближайшего цикла или switch — break;
185   Ветка default
186     Записывает в ec значение asio::error::invalid_argument
187     Выходит из ближайшего цикла или switch — break;
190 Возвращает ec
```

<a id="sym-2074864"></a>

## asio::detail::io_uring_socket_service_base::async_wait

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 196 · function

```
void asio::detail::io_uring_socket_service_base::async_wait(base_implementation_type & impl,socket_base::wait_type w,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 196–247

```
199 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
202 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
205 Объявляет — int op_type;
206 Объявляет — int poll_flags;
207 Выбор ветви — switch (w)
209   Ветка socket_base::wait_read
210     Записывает в op_type значение io_uring_service::read_op
211     Записывает в poll_flags значение POLLIN
212     Выходит из ближайшего цикла или switch — break;
213   Ветка socket_base::wait_write
214     Записывает в op_type значение io_uring_service::write_op
215     Записывает в poll_flags значение POLLOUT
216     Выходит из ближайшего цикла или switch — break;
217   Ветка socket_base::wait_error
218     Записывает в op_type значение io_uring_service::except_op
219     Записывает в poll_flags значение POLLPRI | POLLERR | POLLHUP
220     Выходит из ближайшего цикла или switch — break;
221   Ветка default
222     Записывает в op_type значение -1
223     Записывает в poll_flags значение -1
224     Завершает вызов без значения
228 Операция — typedef io_uring_wait_op<Handler, IoExecutor> op;
229 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
231 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, poll_flags, handler, io_ex)
234 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_wait"))
238 Если (slot.is_connected())
240   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>( &io_uring_service_, &impl.io_object_data_, op_type)
245 Вызывает start_op(impl, op_type, p.p, is_continuation, op_type == -1)
246 Записывает в p.v значение p.p = 0
```

<a id="sym-2074865"></a>

## asio::detail::io_uring_socket_service_base::send

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 251 · function

```
size_t asio::detail::io_uring_socket_service_base::send(base_implementation_type & impl,const ConstBufferSequence & buffers,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 251–270

```
255 Операция — typedef buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence> bufs_type;
258 Если (bufs_type::is_single_buffer)
260   Возвращает socket_ops::sync_send1(impl.socket_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), flags, ec)
264 Иначе
266   Объявляет — bufs_type bufs(buffers);
267   Возвращает socket_ops::sync_send(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, bufs.all_empty(), ec)
```

<a id="sym-2074866"></a>

## asio::detail::io_uring_socket_service_base::send

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 273 · function

```
size_t asio::detail::io_uring_socket_service_base::send(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 273–280

```
277 Вызывает socket_ops::poll_write(impl.socket_, impl.state_, -1, ec)
279 Возвращает 0
```

<a id="sym-2074867"></a>

## asio::detail::io_uring_socket_service_base::async_send

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 285 · function

```
void asio::detail::io_uring_socket_service_base::async_send(base_implementation_type & impl,const ConstBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 285–319

```
289 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
292 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
296 Операция — typedef io_uring_socket_send_op< ConstBufferSequence, Handler, IoExecutor> op;
298 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
300 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, buffers, flags, handler, io_ex)
304 Если (slot.is_connected())
306   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::write_op)
311 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_send"))
314 Вызывает start_op(impl, io_uring_service::write_op, p.p, is_continuation, ((impl.state_ & socket_ops::stream_oriented) && buffer_sequence_adapter<asio::const_buffer, ConstBufferSequence>::all_empty(buffers)))
318 Записывает в p.v значение p.p = 0
```

<a id="sym-2074868"></a>

## asio::detail::io_uring_socket_service_base::async_send

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 323 · function

```
void asio::detail::io_uring_socket_service_base::async_send(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 323–351

```
326 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
329 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
333 Операция — typedef io_uring_null_buffers_op<Handler, IoExecutor> op;
334 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
336 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, POLLOUT, handler, io_ex)
339 Если (slot.is_connected())
341   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>(&io_uring_service_, &impl.io_object_data_, io_uring_service::write_op)
346 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_send(null_buffers)"))
349 Вызывает start_op(impl, io_uring_service::write_op, p.p, is_continuation, false)
350 Записывает в p.v значение p.p = 0
```

<a id="sym-2074869"></a>

## asio::detail::io_uring_socket_service_base::receive

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 355 · function

```
size_t asio::detail::io_uring_socket_service_base::receive(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags flags,asio::error_code & ec)
```

AST · строки 355–374

```
359 Операция — typedef buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs_type;
362 Если (bufs_type::is_single_buffer)
364   Возвращает socket_ops::sync_recv1(impl.socket_, impl.state_, bufs_type::first(buffers).data(), bufs_type::first(buffers).size(), flags, ec)
368 Иначе
370   Объявляет — bufs_type bufs(buffers);
371   Возвращает socket_ops::sync_recv(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), flags, bufs.all_empty(), ec)
```

<a id="sym-2074870"></a>

## asio::detail::io_uring_socket_service_base::receive

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 377 · function

```
size_t asio::detail::io_uring_socket_service_base::receive(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,asio::error_code & ec)
```

AST · строки 377–384

```
381 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
383 Возвращает 0
```

<a id="sym-2074871"></a>

## asio::detail::io_uring_socket_service_base::async_receive

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 390 · function

```
void asio::detail::io_uring_socket_service_base::async_receive(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 390–427

```
394 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
397 Объявляет — int op_type = (flags & socket_base::message_out_of_band) ? io_uring_service::except_op : io_uring_service::read_op;
400 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
404 Операция — typedef io_uring_socket_recv_op< MutableBufferSequence, Handler, IoExecutor> op;
406 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
408 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, buffers, flags, handler, io_ex)
412 Если (slot.is_connected())
414   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>( &io_uring_service_, &impl.io_object_data_, op_type)
419 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive"))
422 Вызывает start_op(impl, op_type, p.p, is_continuation, ((impl.state_ & socket_ops::stream_oriented) && buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence>::all_empty(buffers)))
426 Записывает в p.v значение p.p = 0
```

<a id="sym-2074872"></a>

## asio::detail::io_uring_socket_service_base::async_receive

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 431 · function

```
void asio::detail::io_uring_socket_service_base::async_receive(base_implementation_type & impl,const null_buffers &,socket_base::message_flags flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 431–473

```
435 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
438 Объявляет — int op_type;
439 Объявляет — int poll_flags;
440 Если ((flags & socket_base::message_out_of_band) != 0)
442   Записывает в op_type значение io_uring_service::except_op
443   Записывает в poll_flags значение POLLPRI
445 Иначе
447   Записывает в op_type значение io_uring_service::read_op
448   Записывает в poll_flags значение POLLIN
451 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
455 Операция — typedef io_uring_null_buffers_op<Handler, IoExecutor> op;
456 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
458 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, poll_flags, handler, io_ex)
461 Если (slot.is_connected())
463   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>( &io_uring_service_, &impl.io_object_data_, op_type)
468 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive(null_buffers)"))
471 Вызывает start_op(impl, op_type, p.p, is_continuation, false)
472 Записывает в p.v значение p.p = 0
```

<a id="sym-2074873"></a>

## asio::detail::io_uring_socket_service_base::receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 478 · function

```
size_t asio::detail::io_uring_socket_service_base::receive_with_flags(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,asio::error_code & ec)
```

AST · строки 478–488

```
483 Объявляет — buffer_sequence_adapter<asio::mutable_buffer, MutableBufferSequence> bufs(buffers);
486 Возвращает socket_ops::sync_recvmsg(impl.socket_, impl.state_, bufs.buffers(), bufs.count(), in_flags, out_flags, ec)
```

<a id="sym-2074874"></a>

## asio::detail::io_uring_socket_service_base::receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 491 · function

```
size_t asio::detail::io_uring_socket_service_base::receive_with_flags(base_implementation_type & impl,const null_buffers &,socket_base::message_flags,socket_base::message_flags & out_flags,asio::error_code & ec)
```

AST · строки 491–503

```
496 Вызывает socket_ops::poll_read(impl.socket_, impl.state_, -1, ec)
500 Записывает в out_flags значение 0
502 Возвращает 0
```

<a id="sym-2074875"></a>

## asio::detail::io_uring_socket_service_base::async_receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 509 · function

```
void asio::detail::io_uring_socket_service_base::async_receive_with_flags(base_implementation_type & impl,const MutableBufferSequence & buffers,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 509–544

```
514 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
517 Объявляет — int op_type = (in_flags & socket_base::message_out_of_band) ? io_uring_service::except_op : io_uring_service::read_op;
520 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
524 Операция — typedef io_uring_socket_recvmsg_op< MutableBufferSequence, Handler, IoExecutor> op;
526 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
528 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, impl.state_, buffers, in_flags, out_flags, handler, io_ex)
532 Если (slot.is_connected())
534   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>( &io_uring_service_, &impl.io_object_data_, op_type)
539 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive_with_flags"))
542 Вызывает start_op(impl, op_type, p.p, is_continuation, false)
543 Записывает в p.v значение p.p = 0
```

<a id="sym-2074876"></a>

## asio::detail::io_uring_socket_service_base::async_receive_with_flags

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 548 · function

```
void asio::detail::io_uring_socket_service_base::async_receive_with_flags(base_implementation_type & impl,const null_buffers &,socket_base::message_flags in_flags,socket_base::message_flags & out_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 548–595

```
553 Объявляет — bool is_continuation = asio_handler_cont_helpers::is_continuation(handler);
556 Объявляет — int op_type;
557 Объявляет — int poll_flags;
558 Если ((in_flags & socket_base::message_out_of_band) != 0)
560   Записывает в op_type значение io_uring_service::except_op
561   Записывает в poll_flags значение POLLPRI
563 Иначе
565   Записывает в op_type значение io_uring_service::read_op
566   Записывает в poll_flags значение POLLIN
569 Объявляет — associated_cancellation_slot_t<Handler> slot = asio::get_associated_cancellation_slot(handler);
573 Операция — typedef io_uring_null_buffers_op<Handler, IoExecutor> op;
574 Объявляет — typename op::ptr p = { asio::detail::addressof(handler), op::ptr::allocate(handler), 0 };
576 Записывает в p.p значение new (p.v) op(success_ec_, impl.socket_, poll_flags, handler, io_ex)
579 Если (slot.is_connected())
581   Записывает в p.p->cancellation_key_ значение &slot.template emplace<io_uring_op_cancellation>( &io_uring_service_, &impl.io_object_data_, op_type)
586 Вызывает ASIO_HANDLER_CREATION((io_uring_service_.context(), *p.p, "socket", &impl, impl.socket_, "async_receive_with_flags(null_buffers)"))
591 Записывает в out_flags значение 0
593 Вызывает start_op(impl, op_type, p.p, is_continuation, false)
594 Записывает в p.v значение p.p = 0
```

<a id="sym-2074877"></a>

## asio::detail::io_uring_socket_service_base::do_open

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 599 · prototype

```
ASIO_DECL asio::error_code asio::detail::io_uring_socket_service_base::do_open(base_implementation_type & impl,int af,int type,int protocol,asio::error_code & ec)
```

Комментарий исходника

```
Open a new socket implementation.
```

<a id="sym-2074878"></a>

## asio::detail::io_uring_socket_service_base::do_assign

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 604 · prototype

```
ASIO_DECL asio::error_code asio::detail::io_uring_socket_service_base::do_assign(base_implementation_type & impl,int type,const native_handle_type & native_socket,asio::error_code & ec)
```

Комментарий исходника

```
Assign a native socket to a socket implementation.
```

<a id="sym-2074879"></a>

## asio::detail::io_uring_socket_service_base::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 609 · prototype

```
ASIO_DECL void asio::detail::io_uring_socket_service_base::start_op(base_implementation_type & impl,int op_type,io_uring_operation * op,bool is_continuation,bool noop)
```

Комментарий исходника

```
Start the asynchronous read or write operation.
```

<a id="sym-2074880"></a>

## asio::detail::io_uring_socket_service_base::start_accept_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 613 · prototype

```
ASIO_DECL void asio::detail::io_uring_socket_service_base::start_accept_op(base_implementation_type & impl,io_uring_operation * op,bool is_continuation,bool peer_is_open)
```

Комментарий исходника

```
Start the asynchronous accept operation.
```

<a id="sym-2074881"></a>

## asio::detail::io_uring_socket_service_base::io_uring_op_cancellation::io_uring_op_cancellation

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 620 · function

```
asio::detail::io_uring_socket_service_base::io_uring_op_cancellation::io_uring_op_cancellation(io_uring_service * s,io_uring_service::per_io_object_data * p,int o)
```

AST · строки 620–626

```
622 Инициализирует — : io_uring_service_(s), io_object_data_(p), op_type_(o)
625 Пустое тело функции.
```

<a id="sym-2074882"></a>

## asio::detail::io_uring_socket_service_base::io_uring_op_cancellation::operator ()

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_socket_service_base.hpp, строка 628 · function

```
void asio::detail::io_uring_socket_service_base::io_uring_op_cancellation::operator ()(cancellation_type_t type)
```

AST · строки 628–637

```
630 Если (!!(type & (cancellation_type::terminal | cancellation_type::partial | cancellation_type::total)))
635   Вызывает io_uring_service_->cancel_ops_by_key(*io_object_data_, op_type_, this)
```

<a id="sym-2074883"></a>

## asio::detail::io_uring_wait_op::ASIO_DEFINE_HANDLER_PTR

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_wait_op.hpp, строка 35 · prototype

```
asio::detail::io_uring_wait_op::ASIO_DEFINE_HANDLER_PTR(io_uring_wait_op)
```

[Одноимённые определения макроса](macros.md#macro-29)

<a id="sym-2074884"></a>

## asio::detail::io_uring_wait_op::io_uring_wait_op

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_wait_op.hpp, строка 37 · function

```
asio::detail::io_uring_wait_op::io_uring_wait_op(const asio::error_code & success_ec,int descriptor,int poll_flags,Handler & handler,const IoExecutor & io_ex)
```

AST · строки 37–46

```
39 Инициализирует — : io_uring_operation(success_ec, &io_uring_wait_op::do_prepare, &io_uring_wait_op::do_perform, &io_uring_wait_op::do_complete), handler_(static_cast<Handler&&>(handler)), work_(handler_, io_ex), descriptor_(descriptor), poll_flags_(poll_flags)
45 Пустое тело функции.
```

<a id="sym-2074885"></a>

## asio::detail::io_uring_wait_op::do_prepare

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_wait_op.hpp, строка 48 · function

```
void asio::detail::io_uring_wait_op::do_prepare(io_uring_operation * base,::io_uring_sqe * sqe)
```

AST · строки 48–54

```
50 Вызывает ASIO_ASSUME(base != 0)
51 Объявляет — io_uring_wait_op* o(static_cast<io_uring_wait_op*>(base));
53 Вызывает ::io_uring_prep_poll_add(sqe, o->descriptor_, o->poll_flags_)
```

<a id="sym-2074886"></a>

## asio::detail::io_uring_wait_op::do_perform

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_wait_op.hpp, строка 56 · function

```
bool asio::detail::io_uring_wait_op::do_perform(io_uring_operation *,bool after_completion)
```

AST · строки 56–59

```
58 Возвращает after_completion
```

<a id="sym-2074887"></a>

## asio::detail::io_uring_wait_op::do_complete

Source/ThirdParty/asio/1.30.2/asio/detail/io_uring_wait_op.hpp, строка 61 · function

```
void asio::detail::io_uring_wait_op::do_complete(void * owner,operation * base,const asio::error_code &,std::size_t)
```

AST · строки 61–98

```
66 Вызывает ASIO_ASSUME(base != 0)
67 Объявляет — io_uring_wait_op* o(static_cast<io_uring_wait_op*>(base));
68 Объявляет — ptr p = { asio::detail::addressof(o->handler_), o, o };
70 Вызывает ASIO_HANDLER_COMPLETION((*o))
73 Объявляет — handler_work<Handler, IoExecutor> w( static_cast<handler_work<Handler, IoExecutor>&&>( o->work_));
77 Вызывает ASIO_ERROR_LOCATION(o->ec_)
85 Объявляет — detail::binder1<Handler, asio::error_code> handler(o->handler_, o->ec_);
87 Записывает в p.h значение asio::detail::addressof(handler.handler_)
88 Вызывает p.reset()
91 Если (owner)
93   Объявляет — fenced_block b(fenced_block::half);
94   Вызывает ASIO_HANDLER_INVOCATION_BEGIN((handler.arg1_, handler.arg2_))
95   Вызывает w.complete(handler, handler.handler_)
96   Операция — ASIO_HANDLER_INVOCATION_END
```

<a id="sym-2074888"></a>

## asio::detail::buffer_sequence_memfns_base::begin

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 34 · prototype

```
void asio::detail::buffer_sequence_memfns_base::begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074889"></a>

## asio::detail::buffer_sequence_memfns_base::end

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 35 · prototype

```
void asio::detail::buffer_sequence_memfns_base::end()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074890"></a>

## asio::detail::buffer_sequence_memfns_base::size

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 36 · prototype

```
void asio::detail::buffer_sequence_memfns_base::size()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074891"></a>

## asio::detail::buffer_sequence_memfns_base::max_size

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 37 · prototype

```
void asio::detail::buffer_sequence_memfns_base::max_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074892"></a>

## asio::detail::buffer_sequence_memfns_base::capacity

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 38 · prototype

```
void asio::detail::buffer_sequence_memfns_base::capacity()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074893"></a>

## asio::detail::buffer_sequence_memfns_base::data

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 39 · prototype

```
void asio::detail::buffer_sequence_memfns_base::data()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074894"></a>

## asio::detail::buffer_sequence_memfns_base::prepare

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 40 · prototype

```
void asio::detail::buffer_sequence_memfns_base::prepare()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074895"></a>

## asio::detail::buffer_sequence_memfns_base::commit

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 41 · prototype

```
void asio::detail::buffer_sequence_memfns_base::commit()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074896"></a>

## asio::detail::buffer_sequence_memfns_base::consume

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 42 · prototype

```
void asio::detail::buffer_sequence_memfns_base::consume()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074897"></a>

## asio::detail::buffer_sequence_memfns_base::grow

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 43 · prototype

```
void asio::detail::buffer_sequence_memfns_base::grow()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074898"></a>

## asio::detail::buffer_sequence_memfns_base::shrink

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 44 · prototype

```
void asio::detail::buffer_sequence_memfns_base::shrink()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074899"></a>

## asio::detail::buffer_sequence_begin_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 59 · prototype

```
char asio::detail::buffer_sequence_begin_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074900"></a>

## asio::detail::buffer_sequence_begin_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 62 · prototype

```
char (&)[2] asio::detail::buffer_sequence_begin_helper(T * t,enable_if_t<!is_same<decltype(asio::buffer_sequence_begin (* t)) ,void>::value> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074901"></a>

## asio::detail::buffer_sequence_end_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 68 · prototype

```
char asio::detail::buffer_sequence_end_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074902"></a>

## asio::detail::buffer_sequence_end_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 71 · prototype

```
char (&)[2] asio::detail::buffer_sequence_end_helper(T * t,enable_if_t<!is_same<decltype(asio::buffer_sequence_end (* t)) ,void>::value> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074903"></a>

## asio::detail::size_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 77 · prototype

```
char (&)[2] asio::detail::size_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074904"></a>

## asio::detail::size_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 80 · prototype

```
char asio::detail::size_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::size> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074905"></a>

## asio::detail::max_size_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 86 · prototype

```
char (&)[2] asio::detail::max_size_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074906"></a>

## asio::detail::max_size_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 89 · prototype

```
char asio::detail::max_size_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::max_size> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074907"></a>

## asio::detail::capacity_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 95 · prototype

```
char (&)[2] asio::detail::capacity_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074908"></a>

## asio::detail::capacity_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 98 · prototype

```
char asio::detail::capacity_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::capacity> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074909"></a>

## asio::detail::data_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 104 · prototype

```
char (&)[2] asio::detail::data_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074910"></a>

## asio::detail::data_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 107 · prototype

```
char asio::detail::data_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::data> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074911"></a>

## asio::detail::prepare_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 113 · prototype

```
char (&)[2] asio::detail::prepare_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074912"></a>

## asio::detail::prepare_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 116 · prototype

```
char asio::detail::prepare_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::prepare> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074913"></a>

## asio::detail::commit_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 122 · prototype

```
char (&)[2] asio::detail::commit_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074914"></a>

## asio::detail::commit_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 125 · prototype

```
char asio::detail::commit_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::commit> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074915"></a>

## asio::detail::consume_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 131 · prototype

```
char (&)[2] asio::detail::consume_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074916"></a>

## asio::detail::consume_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 134 · prototype

```
char asio::detail::consume_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::consume> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074917"></a>

## asio::detail::grow_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 140 · prototype

```
char (&)[2] asio::detail::grow_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074918"></a>

## asio::detail::grow_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 143 · prototype

```
char asio::detail::grow_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::grow> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074919"></a>

## asio::detail::shrink_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 149 · prototype

```
char (&)[2] asio::detail::shrink_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074920"></a>

## asio::detail::shrink_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 152 · prototype

```
char asio::detail::shrink_memfn_helper(buffer_sequence_memfns_check<void (buffer_sequence_memfns_base::*)(),& buffer_sequence_memfns_derived<T>::shrink> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074921"></a>

## asio::detail::buffer_sequence_element_type_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 158 · prototype

```
char (&)[2] asio::detail::buffer_sequence_element_type_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074922"></a>

## asio::detail::buffer_sequence_element_type_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 161 · prototype

```
char asio::detail::buffer_sequence_element_type_helper(T * t,enable_if_t<is_convertible<decltype(* asio::buffer_sequence_begin (* t)) ,Buffer>::value> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074923"></a>

## asio::detail::const_buffers_type_typedef_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 167 · prototype

```
char (&)[2] asio::detail::const_buffers_type_typedef_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074924"></a>

## asio::detail::const_buffers_type_typedef_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 170 · prototype

```
char asio::detail::const_buffers_type_typedef_helper(typename T::const_buffers_type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074925"></a>

## asio::detail::mutable_buffers_type_typedef_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 174 · prototype

```
char (&)[2] asio::detail::mutable_buffers_type_typedef_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074926"></a>

## asio::detail::mutable_buffers_type_typedef_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_buffer_sequence.hpp, строка 177 · prototype

```
char asio::detail::mutable_buffers_type_typedef_helper(typename T::mutable_buffers_type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074927"></a>

## asio::detail::executor_memfns_base::context

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 28 · prototype

```
void asio::detail::executor_memfns_base::context()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074928"></a>

## asio::detail::executor_memfns_base::on_work_started

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 29 · prototype

```
void asio::detail::executor_memfns_base::on_work_started()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074929"></a>

## asio::detail::executor_memfns_base::on_work_finished

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 30 · prototype

```
void asio::detail::executor_memfns_base::on_work_finished()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074930"></a>

## asio::detail::executor_memfns_base::dispatch

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 31 · prototype

```
void asio::detail::executor_memfns_base::dispatch()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074931"></a>

## asio::detail::executor_memfns_base::post

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 32 · prototype

```
void asio::detail::executor_memfns_base::post()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074932"></a>

## asio::detail::executor_memfns_base::defer

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 33 · prototype

```
void asio::detail::executor_memfns_base::defer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2074933"></a>

## asio::detail::context_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 48 · prototype

```
char (&)[2] asio::detail::context_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074934"></a>

## asio::detail::context_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 51 · prototype

```
char asio::detail::context_memfn_helper(executor_memfns_check<void (executor_memfns_base::*)(),& executor_memfns_derived<T>::context> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074935"></a>

## asio::detail::on_work_started_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 57 · prototype

```
char (&)[2] asio::detail::on_work_started_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074936"></a>

## asio::detail::on_work_started_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 60 · prototype

```
char asio::detail::on_work_started_memfn_helper(executor_memfns_check<void (executor_memfns_base::*)(),& executor_memfns_derived<T>::on_work_started> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074937"></a>

## asio::detail::on_work_finished_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 66 · prototype

```
char (&)[2] asio::detail::on_work_finished_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074938"></a>

## asio::detail::on_work_finished_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 69 · prototype

```
char asio::detail::on_work_finished_memfn_helper(executor_memfns_check<void (executor_memfns_base::*)(),& executor_memfns_derived<T>::on_work_finished> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074939"></a>

## asio::detail::dispatch_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 75 · prototype

```
char (&)[2] asio::detail::dispatch_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074940"></a>

## asio::detail::dispatch_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 78 · prototype

```
char asio::detail::dispatch_memfn_helper(executor_memfns_check<void (executor_memfns_base::*)(),& executor_memfns_derived<T>::dispatch> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074941"></a>

## asio::detail::post_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 84 · prototype

```
char (&)[2] asio::detail::post_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074942"></a>

## asio::detail::post_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 87 · prototype

```
char asio::detail::post_memfn_helper(executor_memfns_check<void (executor_memfns_base::*)(),& executor_memfns_derived<T>::post> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074943"></a>

## asio::detail::defer_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 93 · prototype

```
char (&)[2] asio::detail::defer_memfn_helper(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074944"></a>

## asio::detail::defer_memfn_helper

Source/ThirdParty/asio/1.30.2/asio/detail/is_executor.hpp, строка 96 · prototype

```
char asio::detail::defer_memfn_helper(executor_memfns_check<void (executor_memfns_base::*)(),& executor_memfns_derived<T>::defer> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074945"></a>

## asio::detail::keyword_tss_ptr::keyword_tss_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/keyword_tss_ptr.hpp, строка 35 · function

```
asio::detail::keyword_tss_ptr::keyword_tss_ptr()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-2074946"></a>

## asio::detail::keyword_tss_ptr::~keyword_tss_ptr

Source/ThirdParty/asio/1.30.2/asio/detail/keyword_tss_ptr.hpp, строка 40 · function

```
asio::detail::keyword_tss_ptr::~keyword_tss_ptr()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-2074947"></a>

## asio::detail::keyword_tss_ptr::operator T*

Source/ThirdParty/asio/1.30.2/asio/detail/keyword_tss_ptr.hpp, строка 45 · function

```
asio::detail::keyword_tss_ptr::operator T*() const
```

Границы Ctags · строки 45–48

```
47 Возвращает value_
```

<a id="sym-2074948"></a>

## asio::detail::keyword_tss_ptr::operator =

Source/ThirdParty/asio/1.30.2/asio/detail/keyword_tss_ptr.hpp, строка 51 · function

```
void asio::detail::keyword_tss_ptr::operator =(T * value)
```

Выполняет присваивание value_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в value_ значение value
```

<a id="sym-2074949"></a>

## asio::detail::kqueue_reactor::descriptor_state::descriptor_state

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 68 · function

```
asio::detail::kqueue_reactor::descriptor_state::descriptor_state(bool locking)
```

AST · строки 68–68

```
68 Инициализирует — : mutex_(locking)
68 Пустое тело функции.
```

<a id="sym-2074950"></a>

## asio::detail::kqueue_reactor::kqueue_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 87 · prototype

```
ASIO_DECL asio::detail::kqueue_reactor::kqueue_reactor(asio::execution_context & ctx)
```

Комментарий исходника

```
Constructor.
```

<a id="sym-2074951"></a>

## asio::detail::kqueue_reactor::~kqueue_reactor

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 90 · prototype

```
ASIO_DECL asio::detail::kqueue_reactor::~kqueue_reactor()
```

Комментарий исходника

```
Destructor.
```

<a id="sym-2074952"></a>

## asio::detail::kqueue_reactor::shutdown

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 93 · prototype

```
ASIO_DECL void asio::detail::kqueue_reactor::shutdown()
```

Комментарий исходника

```
Destroy all user-defined handler objects owned by the service.
```

<a id="sym-2074953"></a>

## asio::detail::kqueue_reactor::notify_fork

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 96 · prototype

```
ASIO_DECL void asio::detail::kqueue_reactor::notify_fork(asio::execution_context::fork_event fork_ev)
```

Комментарий исходника

```
Recreate internal descriptors following a fork.
```

<a id="sym-2074954"></a>

## asio::detail::kqueue_reactor::init_task

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 100 · prototype

```
ASIO_DECL void asio::detail::kqueue_reactor::init_task()
```

Комментарий исходника

```
Initialise the task.
```

<a id="sym-2074955"></a>

## asio::detail::kqueue_reactor::register_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 104 · prototype

```
ASIO_DECL int asio::detail::kqueue_reactor::register_descriptor(socket_type descriptor,per_descriptor_data & descriptor_data)
```

Комментарий исходника

```
Register a socket with the reactor. Returns 0 on success, system error
code on failure.
```

<a id="sym-2074956"></a>

## asio::detail::kqueue_reactor::register_internal_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 109 · prototype

```
ASIO_DECL int asio::detail::kqueue_reactor::register_internal_descriptor(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op)
```

Комментарий исходника

```
Register a descriptor with an associated single operation. Returns 0 on
success, system error code on failure.
```

<a id="sym-2074957"></a>

## asio::detail::kqueue_reactor::move_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 114 · prototype

```
ASIO_DECL void asio::detail::kqueue_reactor::move_descriptor(socket_type descriptor,per_descriptor_data & target_descriptor_data,per_descriptor_data & source_descriptor_data)
```

Комментарий исходника

```
Move descriptor registration from one descriptor_data object to another.
```

<a id="sym-2074958"></a>

## asio::detail::kqueue_reactor::post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 119 · prototype

```
void asio::detail::kqueue_reactor::post_immediate_completion(operation * op,bool is_continuation) const
```

[Разбор связанной реализации](symbols-2075.md#sym-2074049)

Комментарий исходника

```
Post a reactor operation for immediate completion.
```

<a id="sym-2074959"></a>

## asio::detail::kqueue_reactor::call_post_immediate_completion

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 122 · prototype

```
ASIO_DECL void asio::detail::kqueue_reactor::call_post_immediate_completion(operation * op,bool is_continuation,const void * self)
```

Комментарий исходника

```
Post a reactor operation for immediate completion.
```

<a id="sym-2074960"></a>

## asio::detail::kqueue_reactor::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 127 · prototype

```
ASIO_DECL void asio::detail::kqueue_reactor::start_op(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op,bool is_continuation,bool allow_speculative,void (* on_immediate)(operation *,bool,const void *),const void * immediate_arg)
```

Комментарий исходника

```
Start a new operation. The reactor operation will be performed when the
given descriptor is flagged as ready, or an error has occurred.
```

<a id="sym-2074961"></a>

## asio::detail::kqueue_reactor::start_op

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 135 · function

```
void asio::detail::kqueue_reactor::start_op(int op_type,socket_type descriptor,per_descriptor_data & descriptor_data,reactor_op * op,bool is_continuation,bool allow_speculative)
```

Передаёт управление start_op с аргументами op_type, descriptor, descriptor_data, op, is_continuation, allow_speculative, &kqueue_reactor::call_post_immediate_completion, this. Сам вызов записан как отдельная инструкция.

AST · строки 135–142

```
139 Вызывает start_op(op_type, descriptor, descriptor_data, op, is_continuation, allow_speculative, &kqueue_reactor::call_post_immediate_completion, this)
```

<a id="sym-2074962"></a>

## asio::detail::kqueue_reactor::cancel_ops

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 147 · prototype

```
ASIO_DECL void asio::detail::kqueue_reactor::cancel_ops(socket_type descriptor,per_descriptor_data & descriptor_data)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor. The
handlers associated with the descriptor will be invoked with the
operation_aborted error.
```

<a id="sym-2074963"></a>

## asio::detail::kqueue_reactor::cancel_ops_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 153 · prototype

```
ASIO_DECL void asio::detail::kqueue_reactor::cancel_ops_by_key(socket_type descriptor,per_descriptor_data & descriptor_data,int op_type,void * cancellation_key)
```

Комментарий исходника

```
Cancel all operations associated with the given descriptor and key. The
handlers associated with the descriptor will be invoked with the
operation_aborted error.
```

<a id="sym-2074964"></a>

## asio::detail::kqueue_reactor::deregister_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 160 · prototype

```
ASIO_DECL void asio::detail::kqueue_reactor::deregister_descriptor(socket_type descriptor,per_descriptor_data & descriptor_data,bool closing)
```

Комментарий исходника

```
Cancel any operations that are running against the descriptor and remove
its registration from the reactor. The reactor resources associated with
the descriptor must be released by calling cleanup_descriptor_data.
```

<a id="sym-2074965"></a>

## asio::detail::kqueue_reactor::deregister_internal_descriptor

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 166 · prototype

```
ASIO_DECL void asio::detail::kqueue_reactor::deregister_internal_descriptor(socket_type descriptor,per_descriptor_data & descriptor_data)
```

Комментарий исходника

```
Remove the descriptor's registration from the reactor. The reactor
resources associated with the descriptor must be released by calling
cleanup_descriptor_data.
```

<a id="sym-2074966"></a>

## asio::detail::kqueue_reactor::cleanup_descriptor_data

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 171 · prototype

```
ASIO_DECL void asio::detail::kqueue_reactor::cleanup_descriptor_data(per_descriptor_data & descriptor_data)
```

Комментарий исходника

```
Perform any post-deregistration cleanup tasks associated with the
descriptor data.
```

<a id="sym-2074967"></a>

## asio::detail::kqueue_reactor::add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 176 · prototype

```
void asio::detail::kqueue_reactor::add_timer_queue(timer_queue<Time_Traits> & queue)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074050)

Комментарий исходника

```
Add a new timer queue to the reactor.
```

<a id="sym-2074968"></a>

## asio::detail::kqueue_reactor::remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 180 · prototype

```
void asio::detail::kqueue_reactor::remove_timer_queue(timer_queue<Time_Traits> & queue)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074051)

Комментарий исходника

```
Remove a timer queue from the reactor.
```

<a id="sym-2074969"></a>

## asio::detail::kqueue_reactor::schedule_timer

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 185 · prototype

```
void asio::detail::kqueue_reactor::schedule_timer(timer_queue<Time_Traits> & queue,const typename Time_Traits::time_type & time,typename timer_queue<Time_Traits>::per_timer_data & timer,wait_op * op)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074052)

Комментарий исходника

```
Schedule a new operation in the given timer queue to expire at the
specified absolute time.
```

<a id="sym-2074970"></a>

## asio::detail::kqueue_reactor::cancel_timer

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 192 · prototype

```
std::size_t asio::detail::kqueue_reactor::cancel_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & timer,std::size_t max_cancelled=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-2075.md#sym-2074053)

Комментарий исходника

```
Cancel the timer operations associated with the given token. Returns the
number of operations that have been posted or dispatched.
```

<a id="sym-2074971"></a>

## asio::detail::kqueue_reactor::cancel_timer_by_key

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 198 · prototype

```
void asio::detail::kqueue_reactor::cancel_timer_by_key(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data * timer,void * cancellation_key)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074054)

Комментарий исходника

```
Cancel the timer operations associated with the given key.
```

<a id="sym-2074972"></a>

## asio::detail::kqueue_reactor::move_timer

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 204 · prototype

```
void asio::detail::kqueue_reactor::move_timer(timer_queue<Time_Traits> & queue,typename timer_queue<Time_Traits>::per_timer_data & target,typename timer_queue<Time_Traits>::per_timer_data & source)
```

[Разбор связанной реализации](symbols-2075.md#sym-2074055)

Комментарий исходника

```
Move the timer operations associated with the given timer.
```

<a id="sym-2074973"></a>

## asio::detail::kqueue_reactor::run

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 209 · prototype

```
ASIO_DECL void asio::detail::kqueue_reactor::run(long usec,op_queue<operation> & ops)
```

Комментарий исходника

```
Run the kqueue loop.
```

<a id="sym-2074974"></a>

## asio::detail::kqueue_reactor::interrupt

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 212 · prototype

```
ASIO_DECL void asio::detail::kqueue_reactor::interrupt()
```

Комментарий исходника

```
Interrupt the kqueue loop.
```

<a id="sym-2074975"></a>

## asio::detail::kqueue_reactor::do_kqueue_create

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 217 · prototype

```
ASIO_DECL int asio::detail::kqueue_reactor::do_kqueue_create()
```

Комментарий исходника

```
Create the kqueue file descriptor. Throws an exception if the descriptor
cannot be created.
```

<a id="sym-2074976"></a>

## asio::detail::kqueue_reactor::allocate_descriptor_state

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 220 · prototype

```
ASIO_DECL descriptor_state * asio::detail::kqueue_reactor::allocate_descriptor_state()
```

Комментарий исходника

```
Allocate a new descriptor state object.
```

<a id="sym-2074977"></a>

## asio::detail::kqueue_reactor::free_descriptor_state

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 223 · prototype

```
ASIO_DECL void asio::detail::kqueue_reactor::free_descriptor_state(descriptor_state * s)
```

Комментарий исходника

```
Free an existing descriptor state object.
```

<a id="sym-2074978"></a>

## asio::detail::kqueue_reactor::do_add_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 226 · prototype

```
ASIO_DECL void asio::detail::kqueue_reactor::do_add_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to add a new timer queue.
```

<a id="sym-2074979"></a>

## asio::detail::kqueue_reactor::do_remove_timer_queue

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 229 · prototype

```
ASIO_DECL void asio::detail::kqueue_reactor::do_remove_timer_queue(timer_queue_base & queue)
```

Комментарий исходника

```
Helper function to remove a timer queue.
```

<a id="sym-2074980"></a>

## asio::detail::kqueue_reactor::get_timeout

Source/ThirdParty/asio/1.30.2/asio/detail/kqueue_reactor.hpp, строка 232 · prototype

```
ASIO_DECL timespec * asio::detail::kqueue_reactor::get_timeout(long usec,timespec & ts)
```

Комментарий исходника

```
Get the timeout value for the kevent call.
```

<a id="sym-2074981"></a>

## asio::detail::local_free_on_block_exit::local_free_on_block_exit

Source/ThirdParty/asio/1.30.2/asio/detail/local_free_on_block_exit.hpp, строка 36 · function

```
asio::detail::local_free_on_block_exit::local_free_on_block_exit(void * p)
```

AST · строки 36–39

```
37 Инициализирует — : p_(p)
38 Пустое тело функции.
```

<a id="sym-2074982"></a>

## asio::detail::local_free_on_block_exit::~local_free_on_block_exit

Source/ThirdParty/asio/1.30.2/asio/detail/local_free_on_block_exit.hpp, строка 42 · function

```
asio::detail::local_free_on_block_exit::~local_free_on_block_exit()
```

AST · строки 42–45

```
44 Вызывает ::LocalFree(p_)
```

<a id="sym-2074983"></a>

## asio::detail::to_address

Source/ThirdParty/asio/1.30.2/asio/detail/memory.hpp, строка 45 · function

```
T * asio::detail::to_address(T * p)
```

AST · строки 45–45

```
45 Возвращает p
```

<a id="sym-2074984"></a>

## asio::detail::to_address

Source/ThirdParty/asio/1.30.2/asio/detail/memory.hpp, строка 47 · function

```
const T * asio::detail::to_address(const T * p)
```

AST · строки 47–47

```
47 Возвращает p
```

<a id="sym-2074985"></a>

## asio::detail::to_address

Source/ThirdParty/asio/1.30.2/asio/detail/memory.hpp, строка 49 · function

```
volatile T * asio::detail::to_address(volatile T * p)
```

AST · строки 49–49

```
49 Возвращает p
```

<a id="sym-2074986"></a>

## asio::detail::to_address

Source/ThirdParty/asio/1.30.2/asio/detail/memory.hpp, строка 51 · function

```
const volatile T * asio::detail::to_address(const volatile T * p)
```

AST · строки 51–51

```
51 Возвращает p
```

<a id="sym-2074987"></a>

## asio::detail::align

Source/ThirdParty/asio/1.30.2/asio/detail/memory.hpp, строка 54 · function

```
void * asio::detail::align(std::size_t alignment,std::size_t size,void * & ptr,std::size_t & space)
```

Возвращает результат std::align с аргументами alignment, size, ptr, space. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–58

```
57 Возвращает std::align(alignment, size, ptr, space)
```

<a id="sym-2074988"></a>

## asio::aligned_new

Source/ThirdParty/asio/1.30.2/asio/detail/memory.hpp, строка 73 · function

```
void * asio::aligned_new(std::size_t align,std::size_t size)
```

AST · строки 73–109

```
75 Ветка препроцессора — #if defined(ASIO_HAS_STD_ALIGNED_ALLOC)
76   Записывает в align значение (align < ASIO_DEFAULT_ALIGN) ? ASIO_DEFAULT_ALIGN : align
77   Записывает в size значение (size % align == 0) ? size : size + (align - size % align)
78   Объявляет — void* ptr = std::aligned_alloc(align, size);
79   Если (!ptr)
81     Объявляет — std::bad_alloc ex;
82     Вызывает asio::detail::throw_exception(ex)
84   Возвращает ptr
85   Ветка препроцессора — #elif defined(ASIO_HAS_BOOST_ALIGN)
86     Записывает в align значение (align < ASIO_DEFAULT_ALIGN) ? ASIO_DEFAULT_ALIGN : align
87     Записывает в size значение (size % align == 0) ? size : size + (align - size % align)
88     Объявляет — void* ptr = boost::alignment::aligned_alloc(align, size);
89     Если (!ptr)
91       Объявляет — std::bad_alloc ex;
92       Вызывает asio::detail::throw_exception(ex)
94     Возвращает ptr
95     Ветка препроцессора — #elif defined(ASIO_MSVC)
96       Записывает в align значение (align < ASIO_DEFAULT_ALIGN) ? ASIO_DEFAULT_ALIGN : align
97       Записывает в size значение (size % align == 0) ? size : size + (align - size % align)
98       Объявляет — void* ptr = _aligned_malloc(size, align);
99       Если (!ptr)
101         Объявляет — std::bad_alloc ex;
102         Вызывает asio::detail::throw_exception(ex)
104       Возвращает ptr
105       Ветка препроцессора — #else // defined(ASIO_MSVC)
106         Операция — (void)align
107         Возвращает ::operator new(size)
```

<a id="sym-2074989"></a>

## asio::aligned_delete

Source/ThirdParty/asio/1.30.2/asio/detail/memory.hpp, строка 111 · function

```
void asio::aligned_delete(void * ptr)
```

AST · строки 111–122

```
113 Ветка препроцессора — #if defined(ASIO_HAS_STD_ALIGNED_ALLOC)
114   Вызывает std::free(ptr)
115   Ветка препроцессора — #elif defined(ASIO_HAS_BOOST_ALIGN)
116     Вызывает boost::alignment::aligned_free(ptr)
117     Ветка препроцессора — #elif defined(ASIO_MSVC)
118       Вызывает _aligned_free(ptr)
119       Ветка препроцессора — #else // defined(ASIO_MSVC)
120         Вызывает ::operator delete(ptr)
```

<a id="sym-2074990"></a>

## asio::detail::non_const_lvalue::non_const_lvalue

Source/ThirdParty/asio/1.30.2/asio/detail/non_const_lvalue.hpp, строка 29 · function

```
asio::detail::non_const_lvalue::non_const_lvalue(T & t)
```

AST · строки 29–33

```
30 Инициализирует — : value(static_cast<conditional_t< is_same<T, decay_t<T>>::value, decay_t<T>&, T&&>>(t))
32 Пустое тело функции.
```

<a id="sym-2074991"></a>

## asio::detail::noncopyable::noncopyable

Source/ThirdParty/asio/1.30.2/asio/detail/noncopyable.hpp, строка 28 · function

```
asio::detail::noncopyable::noncopyable()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-2074992"></a>

## asio::detail::noncopyable::~noncopyable

Source/ThirdParty/asio/1.30.2/asio/detail/noncopyable.hpp, строка 29 · function

```
asio::detail::noncopyable::~noncopyable()
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-2074993"></a>

## asio::detail::noncopyable::noncopyable

Source/ThirdParty/asio/1.30.2/asio/detail/noncopyable.hpp, строка 31 · prototype

```
asio::detail::noncopyable::noncopyable(const noncopyable &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074994"></a>

## asio::detail::noncopyable::operator =

Source/ThirdParty/asio/1.30.2/asio/detail/noncopyable.hpp, строка 32 · prototype

```
const noncopyable & asio::detail::noncopyable::operator =(const noncopyable &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2074995"></a>

## asio::detail::null_event::null_event

Source/ThirdParty/asio/1.30.2/asio/detail/null_event.hpp, строка 31 · function

```
asio::detail::null_event::null_event()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-2074996"></a>

## asio::detail::null_event::~null_event

Source/ThirdParty/asio/1.30.2/asio/detail/null_event.hpp, строка 36 · function

```
asio::detail::null_event::~null_event()
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-2074997"></a>

## asio::detail::null_event::signal

Source/ThirdParty/asio/1.30.2/asio/detail/null_event.hpp, строка 42 · function

```
void asio::detail::null_event::signal(Lock &)
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-2074998"></a>

## asio::detail::null_event::signal_all

Source/ThirdParty/asio/1.30.2/asio/detail/null_event.hpp, строка 48 · function

```
void asio::detail::null_event::signal_all(Lock &)
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-2074999"></a>

## asio::detail::null_event::unlock_and_signal_one

Source/ThirdParty/asio/1.30.2/asio/detail/null_event.hpp, строка 54 · function

```
void asio::detail::null_event::unlock_and_signal_one(Lock &)
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-2075000"></a>

## asio::detail::null_event::unlock_and_signal_one_for_destruction

Source/ThirdParty/asio/1.30.2/asio/detail/null_event.hpp, строка 60 · function

```
void asio::detail::null_event::unlock_and_signal_one_for_destruction(Lock &)
```

AST · строки 60–62

```
61 Пустое тело функции.
```

