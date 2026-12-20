# Записи 1672001–1673000

[По модулям](README.md) · [Предыдущий том](symbols-1672.md) · [Следующий том](symbols-1674.md)

<a id="sym-1672001"></a>

## boost::interprocess::interprocess_upgradable_mutex::unlock_upgradable_and_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 253 · prototype

```
void boost::interprocess::interprocess_upgradable_mutex::unlock_upgradable_and_lock_sharable()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672029)

Комментарий исходника

```
!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The thread atomically releases upgradable ownership and acquires
!   sharable ownership. This operation is non-blocking.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672002"></a>

## boost::interprocess::interprocess_upgradable_mutex::unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 262 · prototype

```
void boost::interprocess::interprocess_upgradable_mutex::unlock_upgradable_and_lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672030)

Комментарий исходника

```
!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The thread atomically releases upgradable ownership and acquires
!   exclusive ownership. This operation will block until all threads with
!   sharable ownership release their sharable lock.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672003"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 270 · prototype

```
bool boost::interprocess::interprocess_upgradable_mutex::try_unlock_upgradable_and_lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672031)

Комментарий исходника

```
!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The thread atomically releases upgradable ownership and tries to
!   acquire exclusive ownership. This operation will fail if there are threads
!   with sharable ownership, but it will maintain upgradable ownership.
!Returns: If acquires exclusive ownership, returns true. Otherwise returns false.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672004"></a>

## boost::interprocess::interprocess_upgradable_mutex::timed_unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 280 · prototype

```
bool boost::interprocess::interprocess_upgradable_mutex::timed_unlock_upgradable_and_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672032)

Комментарий исходника

```

!Same as `timed_lock`, but this function is modeled after the
!standard library interface.
template<class TimePoint> bool try_lock_until(const TimePoint &abs_time)
{  return this->timed_lock(abs_time);  }

!Same as `timed_lock`, but this function is modeled after the
!standard library interface.
template<class Duration>  bool try_lock_for(const Duration &dur)
{  return this->timed_lock(ipcdetail::duration_to_ustime(dur)); }


!Precondition: The thread must have exclusive ownership of the mutex.
!Effects: The calling thread releases the exclusive ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
void unlock();

Sharable locking

!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to obtain sharable ownership of the mutex,
!   and if another thread has exclusive ownership of the mutex,
!   waits until it can obtain the ownership.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
void lock_sharable();

!Same as `lock_sharable` but with a std-compatible interface
!
void lock_shared()
{  this->lock_sharable();  }

!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire sharable ownership of the mutex
!   without waiting. If no other thread has exclusive ownership
!   of the mutex this succeeds.
!Returns: If it can acquire sharable ownership immediately returns true. If it
!   has to wait, returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
bool try_lock_sharable();

!Same as `try_lock_sharable` but with a std-compatible interface
!
bool try_lock_shared()
{  return this->try_lock_sharable();  }

!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire sharable ownership of the mutex
!   waiting if necessary until no other thread has exclusive
!   ownership of the mutex or abs_time is reached.
!Returns: If acquires sharable ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
template<class TimePoint>
bool timed_lock_sharable(const TimePoint &abs_time);

!Same as `timed_lock_sharable`, but this function is modeled after the
!standard library interface.
template<class TimePoint> bool try_lock_shared_until(const TimePoint &abs_time)
{  return this->timed_lock_sharable(abs_time);  }

!Same as `timed_lock_sharable`, but this function is modeled after the
!standard library interface.
template<class Duration>  bool try_lock_shared_for(const Duration &dur)
{  return this->timed_lock_sharable(ipcdetail::duration_to_ustime(dur)); }

!Precondition: The thread must have sharable ownership of the mutex.
!Effects: The calling thread releases the sharable ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
void unlock_sharable();

!Same as `unlock_sharable` but with a std-compatible interface
!
void unlock_shared()
{  this->unlock_sharable();  }

Upgradable locking

!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to obtain upgradable ownership of the mutex,
!   and if another thread has exclusive or upgradable ownership of the mutex,
!   waits until it can obtain the ownership.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
void lock_upgradable();

!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire upgradable ownership of the mutex
!   without waiting. If no other thread has exclusive or upgradable ownership
!   of the mutex this succeeds.
!Returns: If it can acquire upgradable ownership immediately returns true.
!   If it has to wait, returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
bool try_lock_upgradable();

!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire upgradable ownership of the mutex
!   waiting if necessary until no other thread has exclusive or upgradable
!   ownership of the mutex or abs_time is reached.
!Returns: If acquires upgradable ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
template<class TimePoint>
bool timed_lock_upgradable(const TimePoint &abs_time);

!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The calling thread releases the upgradable ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
void unlock_upgradable();

Demotions

!Precondition: The thread must have exclusive ownership of the mutex.
!Effects: The thread atomically releases exclusive ownership and acquires
!   upgradable ownership. This operation is non-blocking.
!Throws: An exception derived from interprocess_exception on error.
void unlock_and_lock_upgradable();

!Precondition: The thread must have exclusive ownership of the mutex.
!Effects: The thread atomically releases exclusive ownership and acquires
!   sharable ownership. This operation is non-blocking.
!Throws: An exception derived from interprocess_exception on error.
void unlock_and_lock_sharable();

!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The thread atomically releases upgradable ownership and acquires
!   sharable ownership. This operation is non-blocking.
!Throws: An exception derived from interprocess_exception on error.
void unlock_upgradable_and_lock_sharable();

Promotions

!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The thread atomically releases upgradable ownership and acquires
!   exclusive ownership. This operation will block until all threads with
!   sharable ownership release their sharable lock.
!Throws: An exception derived from interprocess_exception on error.
void unlock_upgradable_and_lock();

!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The thread atomically releases upgradable ownership and tries to
!   acquire exclusive ownership. This operation will fail if there are threads
!   with sharable ownership, but it will maintain upgradable ownership.
!Returns: If acquires exclusive ownership, returns true. Otherwise returns false.
!Throws: An exception derived from interprocess_exception on error.
bool try_unlock_upgradable_and_lock();

!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The thread atomically releases upgradable ownership and tries to acquire
!   exclusive ownership, waiting if necessary until abs_time. This operation will
!   fail if there are threads with sharable ownership or timeout reaches, but it
!   will maintain upgradable ownership.
!Returns: If acquires exclusive ownership, returns true. Otherwise returns false.
!Throws: An exception derived from interprocess_exception on error. */
```

<a id="sym-1672005"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_unlock_sharable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 288 · prototype

```
bool boost::interprocess::interprocess_upgradable_mutex::try_unlock_sharable_and_lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672033)

Комментарий исходника

```
!Precondition: The thread must have sharable ownership of the mutex.
!Effects: The thread atomically releases sharable ownership and tries to acquire
!   exclusive ownership. This operation will fail if there are threads with sharable
!   or upgradable ownership, but it will maintain sharable ownership.
!Returns: If acquires exclusive ownership, returns true. Otherwise returns false.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672006"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_unlock_sharable_and_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 296 · prototype

```
bool boost::interprocess::interprocess_upgradable_mutex::try_unlock_sharable_and_lock_upgradable()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672034)

Комментарий исходника

```
!Precondition: The thread must have sharable ownership of the mutex.
!Effects: The thread atomically releases sharable ownership and tries to acquire
!   upgradable ownership. This operation will fail if there are threads with sharable
!   or upgradable ownership, but it will maintain sharable ownership.
!Returns: If acquires upgradable ownership, returns true. Otherwise returns false.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672007"></a>

## boost::interprocess::interprocess_upgradable_mutex::exclusive_rollback::exclusive_rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 319 · function

```
boost::interprocess::interprocess_upgradable_mutex::exclusive_rollback::exclusive_rollback(control_word_t & ctrl,interprocess_condition & first_gate)
```

AST · строки 319–322

```
321 Инициализирует — : mp_ctrl(&ctrl), m_first_gate(first_gate)
322 Пустое тело функции.
```

<a id="sym-1672008"></a>

## boost::interprocess::interprocess_upgradable_mutex::exclusive_rollback::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 324 · function

```
void boost::interprocess::interprocess_upgradable_mutex::exclusive_rollback::release()
```

Выполняет присваивание mp_ctrl из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 324–325

```
325 Записывает в mp_ctrl значение 0
```

<a id="sym-1672009"></a>

## boost::interprocess::interprocess_upgradable_mutex::exclusive_rollback::~exclusive_rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 327 · function

```
boost::interprocess::interprocess_upgradable_mutex::exclusive_rollback::~exclusive_rollback()
```

AST · строки 327–333

```
329 Если (mp_ctrl)
330   Записывает в mp_ctrl->exclusive_in значение 0
331   Вызывает m_first_gate.notify_all()
```

<a id="sym-1672010"></a>

## boost::interprocess::interprocess_upgradable_mutex::upgradable_to_exclusive_rollback::upgradable_to_exclusive_rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 340 · function

```
boost::interprocess::interprocess_upgradable_mutex::upgradable_to_exclusive_rollback::upgradable_to_exclusive_rollback(control_word_t & ctrl)
```

AST · строки 340–342

```
341 Инициализирует — : mp_ctrl(&ctrl)
342 Пустое тело функции.
```

<a id="sym-1672011"></a>

## boost::interprocess::interprocess_upgradable_mutex::upgradable_to_exclusive_rollback::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 344 · function

```
void boost::interprocess::interprocess_upgradable_mutex::upgradable_to_exclusive_rollback::release()
```

Выполняет присваивание mp_ctrl из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 344–345

```
345 Записывает в mp_ctrl значение 0
```

<a id="sym-1672012"></a>

## boost::interprocess::interprocess_upgradable_mutex::upgradable_to_exclusive_rollback::~upgradable_to_exclusive_rollback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 347 · function

```
boost::interprocess::interprocess_upgradable_mutex::upgradable_to_exclusive_rollback::~upgradable_to_exclusive_rollback()
```

AST · строки 347–356

```
349 Если (mp_ctrl)
351   Записывает в mp_ctrl->upgradable_in значение 1
352   Операция — ++mp_ctrl->num_upr_shar
354   Записывает в mp_ctrl->exclusive_in значение 0
```

<a id="sym-1672013"></a>

## boost::interprocess::interprocess_upgradable_mutex::interprocess_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 375 · function

```
boost::interprocess::interprocess_upgradable_mutex::interprocess_upgradable_mutex()
```

AST · строки 375–380

```
377 Записывает в this->m_ctrl.exclusive_in значение 0
378 Записывает в this->m_ctrl.upgradable_in значение 0
379 Записывает в this->m_ctrl.num_upr_shar значение 0
```

<a id="sym-1672014"></a>

## boost::interprocess::interprocess_upgradable_mutex::~interprocess_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 382 · function

```
boost::interprocess::interprocess_upgradable_mutex::~interprocess_upgradable_mutex()
```

AST · строки 382–383

```
383 Пустое тело функции.
```

<a id="sym-1672015"></a>

## boost::interprocess::interprocess_upgradable_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 385 · function

```
void boost::interprocess::interprocess_upgradable_mutex::lock()
```

AST · строки 385–406

```
387 Объявляет — scoped_lock_t lck(m_mut);
391 Цикл с условием — while (this->m_ctrl.exclusive_in || this->m_ctrl.upgradable_in)
392   Вызывает this->m_first_gate.wait(lck)
396 Записывает в this->m_ctrl.exclusive_in значение 1
399 Объявляет — exclusive_rollback rollback(this->m_ctrl, this->m_first_gate);
402 Цикл с условием — while (this->m_ctrl.num_upr_shar)
403   Вызывает this->m_second_gate.wait(lck)
405 Вызывает rollback.release()
```

<a id="sym-1672016"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 408 · function

```
bool boost::interprocess::interprocess_upgradable_mutex::try_lock()
```

AST · строки 408–421

```
410 Объявляет — scoped_lock_t lck(m_mut, try_to_lock);
414 Если (!lck.owns() || this->m_ctrl.exclusive_in || this->m_ctrl.num_upr_shar)
417   Возвращает false
419 Записывает в this->m_ctrl.exclusive_in значение 1
420 Возвращает true
```

<a id="sym-1672017"></a>

## boost::interprocess::interprocess_upgradable_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 424 · function

```
bool boost::interprocess::interprocess_upgradable_mutex::timed_lock(const TimePoint & abs_time)
```

AST · строки 424–459

```
428 Объявляет — scoped_lock_t lck(m_mut, abs_time);
429 Если (!lck.owns())
429   Возвращает false
433 Цикл с условием — while (this->m_ctrl.exclusive_in || this->m_ctrl.upgradable_in)
434   Если (!this->m_first_gate.timed_wait(lck, abs_time))
435     Если (this->m_ctrl.exclusive_in || this->m_ctrl.upgradable_in)
436       Возвращает false
438     Выходит из ближайшего цикла или switch — break;
443 Записывает в this->m_ctrl.exclusive_in значение 1
446 Объявляет — exclusive_rollback rollback(this->m_ctrl, this->m_first_gate);
449 Цикл с условием — while (this->m_ctrl.num_upr_shar)
450   Если (!this->m_second_gate.timed_wait(lck, abs_time))
451     Если (this->m_ctrl.num_upr_shar)
452       Возвращает false
454     Выходит из ближайшего цикла или switch — break;
457 Вызывает rollback.release()
458 Возвращает true
```

<a id="sym-1672018"></a>

## boost::interprocess::interprocess_upgradable_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 461 · function

```
void boost::interprocess::interprocess_upgradable_mutex::unlock()
```

AST · строки 461–466

```
463 Объявляет — scoped_lock_t lck(m_mut);
464 Записывает в this->m_ctrl.exclusive_in значение 0
465 Вызывает this->m_first_gate.notify_all()
```

<a id="sym-1672019"></a>

## boost::interprocess::interprocess_upgradable_mutex::lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 470 · function

```
void boost::interprocess::interprocess_upgradable_mutex::lock_upgradable()
```

AST · строки 470–486

```
472 Объявляет — scoped_lock_t lck(m_mut);
477 Цикл с условием — while(this->m_ctrl.exclusive_in || this->m_ctrl.upgradable_in || this->m_ctrl.num_upr_shar == constants::max_readers)
479   Вызывает this->m_first_gate.wait(lck)
484 Записывает в this->m_ctrl.upgradable_in значение 1
485 Операция — ++this->m_ctrl.num_upr_shar
```

<a id="sym-1672020"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 488 · function

```
bool boost::interprocess::interprocess_upgradable_mutex::try_lock_upgradable()
```

AST · строки 488–507

```
490 Объявляет — scoped_lock_t lck(m_mut, try_to_lock);
495 Если (!lck.owns() || this->m_ctrl.exclusive_in || this->m_ctrl.upgradable_in || this->m_ctrl.num_upr_shar == constants::max_readers)
499   Возвращает false
504 Записывает в this->m_ctrl.upgradable_in значение 1
505 Операция — ++this->m_ctrl.num_upr_shar
506 Возвращает true
```

<a id="sym-1672021"></a>

## boost::interprocess::interprocess_upgradable_mutex::timed_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 510 · function

```
bool boost::interprocess::interprocess_upgradable_mutex::timed_lock_upgradable(const TimePoint & abs_time)
```

AST · строки 510–538

```
514 Объявляет — scoped_lock_t lck(m_mut, abs_time);
515 Если (!lck.owns())
515   Возвращает false
520 Цикл с условием — while(this->m_ctrl.exclusive_in || this->m_ctrl.upgradable_in || this->m_ctrl.num_upr_shar == constants::max_readers)
523   Если (!this->m_first_gate.timed_wait(lck, abs_time))
524     Если ((this->m_ctrl.exclusive_in || this->m_ctrl.upgradable_in || this->m_ctrl.num_upr_shar == constants::max_readers))
527       Возвращает false
529     Выходит из ближайшего цикла или switch — break;
535 Записывает в this->m_ctrl.upgradable_in значение 1
536 Операция — ++this->m_ctrl.num_upr_shar
537 Возвращает true
```

<a id="sym-1672022"></a>

## boost::interprocess::interprocess_upgradable_mutex::unlock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 540 · function

```
void boost::interprocess::interprocess_upgradable_mutex::unlock_upgradable()
```

AST · строки 540–548

```
542 Объявляет — scoped_lock_t lck(m_mut);
545 Записывает в this->m_ctrl.upgradable_in значение 0
546 Операция — --this->m_ctrl.num_upr_shar
547 Вызывает this->m_first_gate.notify_all()
```

<a id="sym-1672023"></a>

## boost::interprocess::interprocess_upgradable_mutex::lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 552 · function

```
void boost::interprocess::interprocess_upgradable_mutex::lock_sharable()
```

AST · строки 552–566

```
554 Объявляет — scoped_lock_t lck(m_mut);
559 Цикл с условием — while(this->m_ctrl.exclusive_in || this->m_ctrl.num_upr_shar == constants::max_readers)
561   Вызывает this->m_first_gate.wait(lck)
565 Операция — ++this->m_ctrl.num_upr_shar
```

<a id="sym-1672024"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 568 · function

```
bool boost::interprocess::interprocess_upgradable_mutex::try_lock_sharable()
```

AST · строки 568–584

```
570 Объявляет — scoped_lock_t lck(m_mut, try_to_lock);
575 Если (!lck.owns() || this->m_ctrl.exclusive_in || this->m_ctrl.num_upr_shar == constants::max_readers)
578   Возвращает false
582 Операция — ++this->m_ctrl.num_upr_shar
583 Возвращает true
```

<a id="sym-1672025"></a>

## boost::interprocess::interprocess_upgradable_mutex::timed_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 587 · function

```
bool boost::interprocess::interprocess_upgradable_mutex::timed_lock_sharable(const TimePoint & abs_time)
```

AST · строки 587–611

```
591 Объявляет — scoped_lock_t lck(m_mut, abs_time);
592 Если (!lck.owns())
592   Возвращает false
597 Цикл с условием — while (this->m_ctrl.exclusive_in || this->m_ctrl.num_upr_shar == constants::max_readers)
599   Если (!this->m_first_gate.timed_wait(lck, abs_time))
600     Если (this->m_ctrl.exclusive_in || this->m_ctrl.num_upr_shar == constants::max_readers)
602       Возвращает false
604     Выходит из ближайшего цикла или switch — break;
609 Операция — ++this->m_ctrl.num_upr_shar
610 Возвращает true
```

<a id="sym-1672026"></a>

## boost::interprocess::interprocess_upgradable_mutex::unlock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 613 · function

```
void boost::interprocess::interprocess_upgradable_mutex::unlock_sharable()
```

AST · строки 613–626

```
615 Объявляет — scoped_lock_t lck(m_mut);
617 Операция — --this->m_ctrl.num_upr_shar
618 Если (this->m_ctrl.num_upr_shar == 0)
619   Вызывает this->m_second_gate.notify_one()
623 Иначе
623   Если (this->m_ctrl.num_upr_shar == (constants::max_readers-1))
624     Вызывает this->m_first_gate.notify_all()
```

<a id="sym-1672027"></a>

## boost::interprocess::interprocess_upgradable_mutex::unlock_and_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 630 · function

```
void boost::interprocess::interprocess_upgradable_mutex::unlock_and_lock_upgradable()
```

AST · строки 630–641

```
632 Объявляет — scoped_lock_t lck(m_mut);
634 Записывает в this->m_ctrl.exclusive_in значение 0
636 Записывает в this->m_ctrl.upgradable_in значение 1
638 Записывает в this->m_ctrl.num_upr_shar значение 1
640 Вызывает m_first_gate.notify_all()
```

<a id="sym-1672028"></a>

## boost::interprocess::interprocess_upgradable_mutex::unlock_and_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 643 · function

```
void boost::interprocess::interprocess_upgradable_mutex::unlock_and_lock_sharable()
```

AST · строки 643–652

```
645 Объявляет — scoped_lock_t lck(m_mut);
647 Записывает в this->m_ctrl.exclusive_in значение 0
649 Записывает в this->m_ctrl.num_upr_shar значение 1
651 Вызывает m_first_gate.notify_all()
```

<a id="sym-1672029"></a>

## boost::interprocess::interprocess_upgradable_mutex::unlock_upgradable_and_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 654 · function

```
void boost::interprocess::interprocess_upgradable_mutex::unlock_upgradable_and_lock_sharable()
```

AST · строки 654–661

```
656 Объявляет — scoped_lock_t lck(m_mut);
658 Записывает в this->m_ctrl.upgradable_in значение 0
660 Вызывает m_first_gate.notify_all()
```

<a id="sym-1672030"></a>

## boost::interprocess::interprocess_upgradable_mutex::unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 665 · function

```
void boost::interprocess::interprocess_upgradable_mutex::unlock_upgradable_and_lock()
```

AST · строки 665–682

```
667 Объявляет — scoped_lock_t lck(m_mut);
670 Записывает в this->m_ctrl.upgradable_in значение 0
671 Операция — --this->m_ctrl.num_upr_shar
673 Записывает в this->m_ctrl.exclusive_in значение 1
676 Объявляет — upgradable_to_exclusive_rollback rollback(m_ctrl);
678 Цикл с условием — while (this->m_ctrl.num_upr_shar)
679   Вызывает this->m_second_gate.wait(lck)
681 Вызывает rollback.release()
```

<a id="sym-1672031"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 684 · function

```
bool boost::interprocess::interprocess_upgradable_mutex::try_unlock_upgradable_and_lock()
```

AST · строки 684–697

```
686 Объявляет — scoped_lock_t lck(m_mut, try_to_lock);
688 Если (!lck.owns() || this->m_ctrl.num_upr_shar != 1)
690   Возвращает false
693 Записывает в this->m_ctrl.upgradable_in значение 0
694 Операция — --this->m_ctrl.num_upr_shar
695 Записывает в this->m_ctrl.exclusive_in значение 1
696 Возвращает true
```

<a id="sym-1672032"></a>

## boost::interprocess::interprocess_upgradable_mutex::timed_unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 700 · function

```
bool boost::interprocess::interprocess_upgradable_mutex::timed_unlock_upgradable_and_lock(const TimePoint & abs_time)
```

AST · строки 700–727

```
704 Объявляет — scoped_lock_t lck(m_mut, abs_time);
705 Если (!lck.owns())
705   Возвращает false
709 Записывает в this->m_ctrl.upgradable_in значение 0
710 Операция — --this->m_ctrl.num_upr_shar
712 Записывает в this->m_ctrl.exclusive_in значение 1
715 Объявляет — upgradable_to_exclusive_rollback rollback(m_ctrl);
717 Цикл с условием — while (this->m_ctrl.num_upr_shar)
718   Если (!this->m_second_gate.timed_wait(lck, abs_time))
719     Если (this->m_ctrl.num_upr_shar)
720       Возвращает false
722     Выходит из ближайшего цикла или switch — break;
725 Вызывает rollback.release()
726 Возвращает true
```

<a id="sym-1672033"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_unlock_sharable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 729 · function

```
bool boost::interprocess::interprocess_upgradable_mutex::try_unlock_sharable_and_lock()
```

AST · строки 729–744

```
731 Объявляет — scoped_lock_t lck(m_mut, try_to_lock);
735 Если (!lck.owns() || this->m_ctrl.exclusive_in || this->m_ctrl.upgradable_in || this->m_ctrl.num_upr_shar != 1)
739   Возвращает false
741 Записывает в this->m_ctrl.exclusive_in значение 1
742 Записывает в this->m_ctrl.num_upr_shar значение 0
743 Возвращает true
```

<a id="sym-1672034"></a>

## boost::interprocess::interprocess_upgradable_mutex::try_unlock_sharable_and_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/interprocess_upgradable_mutex.hpp, строка 746 · function

```
bool boost::interprocess::interprocess_upgradable_mutex::try_unlock_sharable_and_lock_upgradable()
```

AST · строки 746–761

```
748 Объявляет — scoped_lock_t lck(m_mut, try_to_lock);
752 Если (!lck.owns() || this->m_ctrl.exclusive_in || this->m_ctrl.upgradable_in)
755   Возвращает false
759 Записывает в this->m_ctrl.upgradable_in значение 1
760 Возвращает true
```

<a id="sym-1672035"></a>

## boost::interprocess::named_condition::named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 56 · prototype

```
boost::interprocess::named_condition::named_condition()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672036"></a>

## boost::interprocess::named_condition::named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 57 · prototype

```
boost::interprocess::named_condition::named_condition(const named_condition &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672037"></a>

## boost::interprocess::named_condition::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 58 · prototype

```
named_condition & boost::interprocess::named_condition::operator =(const named_condition &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672038"></a>

## boost::interprocess::named_condition::named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 64 · prototype

```
boost::interprocess::named_condition::named_condition(create_only_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672059)

Комментарий исходника

```
!Creates a global condition with a name.
!If the condition can't be created throws interprocess_exception
```

<a id="sym-1672039"></a>

## boost::interprocess::named_condition::named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 72 · prototype

```
boost::interprocess::named_condition::named_condition(open_or_create_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672060)

Комментарий исходника

```
!Opens or creates a global condition with a name.
!If the condition is created, this call is equivalent to
!named_condition(create_only_t, ... )
!If the condition is already created, this call is equivalent
!named_condition(open_only_t, ... )
!Does not throw
```

<a id="sym-1672040"></a>

## boost::interprocess::named_condition::named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 77 · prototype

```
boost::interprocess::named_condition::named_condition(open_only_t,const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672061)

Комментарий исходника

```
!Opens a global condition with a name if that condition is previously
!created. If it is not previously created this function throws
!interprocess_exception.
```

<a id="sym-1672041"></a>

## boost::interprocess::named_condition::named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 89 · prototype

```
boost::interprocess::named_condition::named_condition(create_only_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672062)

Комментарий исходника

```
!Creates a global condition with a name.
!If the condition can't be created throws interprocess_exception
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672042"></a>

## boost::interprocess::named_condition::named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 100 · prototype

```
boost::interprocess::named_condition::named_condition(open_or_create_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672063)

Комментарий исходника

```
!Opens or creates a global condition with a name.
!If the condition is created, this call is equivalent to
!named_condition(create_only_t, ... )
!If the condition is already created, this call is equivalent
!named_condition(open_only_t, ... )
!Does not throw
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672043"></a>

## boost::interprocess::named_condition::named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 108 · prototype

```
boost::interprocess::named_condition::named_condition(open_only_t,const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672064)

Комментарий исходника

```
!Opens a global condition with a name if that condition is previously
!created. If it is not previously created this function throws
!interprocess_exception.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672044"></a>

## boost::interprocess::named_condition::~named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 118 · prototype

```
boost::interprocess::named_condition::~named_condition()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672058)

Комментарий исходника

```
!Destroys *this and indicates that the calling process is finished using
!the resource. The destructor function will deallocate
!any system resources allocated by the system for use by this process for
!this resource. The resource can still be opened again calling
!the open constructor overload. To erase the resource from the system
!use remove().
```

<a id="sym-1672045"></a>

## boost::interprocess::named_condition::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 122 · prototype

```
void boost::interprocess::named_condition::notify_one()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672065)

Комментарий исходника

```


(C) Copyright Ion Gaztanaga 2005-2012. Distributed under the Boost
Software License, Version 1.0. (See accompanying file
LICENSE_1_0.txt or copy at http://www.boost.org/LICENSE_1_0.txt)

See http://www.boost.org/libs/interprocess for documentation.



#ifndef BOOST_INTERPROCESS_NAMED_CONDITION_HPP
#define BOOST_INTERPROCESS_NAMED_CONDITION_HPP

#ifndef BOOST_CONFIG_HPP
#  include <boost/config.hpp>
#endif
#
#if defined(BOOST_HAS_PRAGMA_ONCE)
#  pragma once
#endif

#include <boost/interprocess/detail/config_begin.hpp>
#include <boost/interprocess/detail/workaround.hpp>

#include <boost/interprocess/sync/cv_status.hpp>
#include <boost/interprocess/creation_tags.hpp>
#include <boost/interprocess/exceptions.hpp>
#include <boost/interprocess/timed_utils.hpp>
#include <boost/interprocess/detail/interprocess_tester.hpp>
#include <boost/interprocess/permissions.hpp>
#include <boost/interprocess/sync/detail/locks.hpp>
#if !defined(BOOST_INTERPROCESS_FORCE_GENERIC_EMULATION) && defined (BOOST_INTERPROCESS_WINDOWS)
#include <boost/interprocess/sync/windows/named_condition.hpp>
#define BOOST_INTERPROCESS_NAMED_CONDITION_USE_WINAPI
#else
#include <boost/interprocess/sync/shm/named_condition.hpp>
#endif

!\file
!Describes a named condition class for inter-process synchronization

namespace boost {
namespace interprocess {

#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
namespace ipcdetail{ class interprocess_tester; }
#endif   //#ifndef BOOST_INTERPROCESS_DOXYGEN_INVOKED

! A global condition variable that can be created by name.
! This condition variable is designed to work with named_mutex and
! can't be placed in shared memory or memory mapped files.
class named_condition
{
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
Non-copyable
named_condition();
named_condition(const named_condition &);
named_condition &operator=(const named_condition &);
#endif   //#ifndef BOOST_INTERPROCESS_DOXYGEN_INVOKED
public:

!Creates a global condition with a name.
!If the condition can't be created throws interprocess_exception
named_condition(create_only_t, const char *name, const permissions &perm = permissions());

!Opens or creates a global condition with a name.
!If the condition is created, this call is equivalent to
!named_condition(create_only_t, ... )
!If the condition is already created, this call is equivalent
!named_condition(open_only_t, ... )
!Does not throw
named_condition(open_or_create_t, const char *name, const permissions &perm = permissions());

!Opens a global condition with a name if that condition is previously
!created. If it is not previously created this function throws
!interprocess_exception.
named_condition(open_only_t, const char *name);

!Opens a global condition with a name if that condition is previously
!created. If it is not previously created this function throws
!interprocess_exception.

#if defined(BOOST_INTERPROCESS_WCHAR_NAMED_RESOURCES) || defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
!Creates a global condition with a name.
!If the condition can't be created throws interprocess_exception
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
named_condition(create_only_t, const wchar_t *name, const permissions &perm = permissions());

!Opens or creates a global condition with a name.
!If the condition is created, this call is equivalent to
!named_condition(create_only_t, ... )
!If the condition is already created, this call is equivalent
!named_condition(open_only_t, ... )
!Does not throw
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
named_condition(open_or_create_t, const wchar_t *name, const permissions &perm = permissions());

!Opens a global condition with a name if that condition is previously
!created. If it is not previously created this function throws
!interprocess_exception.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
named_condition(open_only_t, const wchar_t *name);

#endif //#if defined(BOOST_INTERPROCESS_WCHAR_NAMED_RESOURCES) || defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)

!Destroys *this and indicates that the calling process is finished using
!the resource. The destructor function will deallocate
!any system resources allocated by the system for use by this process for
!this resource. The resource can still be opened again calling
!the open constructor overload. To erase the resource from the system
!use remove().
~named_condition();

!If there is a thread waiting on *this, change that
!thread's state to ready. Otherwise there is no effect.*/
```

<a id="sym-1672046"></a>

## boost::interprocess::named_condition::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 126 · prototype

```
void boost::interprocess::named_condition::notify_all()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672066)

Комментарий исходника

```
!Change the state of all threads waiting on *this to ready.
!If there are no waiting threads, notify_all() has no effect.
```

<a id="sym-1672047"></a>

## boost::interprocess::named_condition::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 132 · prototype

```
void boost::interprocess::named_condition::wait(L & lock)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672067)

Комментарий исходника

```
!Releases the lock on the named_mutex object associated with lock, blocks
!the current thread of execution until readied by a call to
!this->notify_one() or this->notify_all(), and then reacquires the lock.
```

<a id="sym-1672048"></a>

## boost::interprocess::named_condition::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 137 · prototype

```
void boost::interprocess::named_condition::wait(L & lock,Pr pred)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672068)

Комментарий исходника

```
!The same as:
!while (!pred()) wait(lock)
```

<a id="sym-1672049"></a>

## boost::interprocess::named_condition::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 145 · prototype

```
bool boost::interprocess::named_condition::timed_wait(L & lock,const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672069)

Комментарий исходника

```
!Releases the lock on the named_mutex object associated with lock, blocks
!the current thread of execution until readied by a call to
!this->notify_one() or this->notify_all(), or until time abs_time is reached,
!and then reacquires the lock.
!Returns: false if time abs_time is reached, otherwise true.
```

<a id="sym-1672050"></a>

## boost::interprocess::named_condition::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 151 · prototype

```
bool boost::interprocess::named_condition::timed_wait(L & lock,const TimePoint & abs_time,Pr pred)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672070)

Комментарий исходника

```
!The same as:   while (!pred()) {
!                  if (!timed_wait(lock, abs_time)) return pred();
!               } return true;
```

<a id="sym-1672051"></a>

## boost::interprocess::named_condition::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 156 · function

```
cv_status boost::interprocess::named_condition::wait_until(L & lock,const TimePoint & abs_time)
```

AST · строки 156–157

```
157 Возвращает this->timed_wait(lock, abs_time) ? cv_status::no_timeout : cv_status::timeout
```

<a id="sym-1672052"></a>

## boost::interprocess::named_condition::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 162 · function

```
bool boost::interprocess::named_condition::wait_until(L & lock,const TimePoint & abs_time,Pr pred)
```

Возвращает результат this->timed_wait с аргументами lock, abs_time, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–163

```
163 Возвращает this->timed_wait(lock, abs_time, pred)
```

<a id="sym-1672053"></a>

## boost::interprocess::named_condition::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 168 · function

```
cv_status boost::interprocess::named_condition::wait_for(L & lock,const Duration & dur)
```

AST · строки 168–169

```
169 Возвращает this->wait_until(lock, ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1672054"></a>

## boost::interprocess::named_condition::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 174 · function

```
bool boost::interprocess::named_condition::wait_for(L & lock,const Duration & dur,Pr pred)
```

AST · строки 174–175

```
175 Возвращает this->wait_until(lock, ipcdetail::duration_to_ustime(dur), pred)
```

<a id="sym-1672055"></a>

## boost::interprocess::named_condition::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 179 · prototype

```
bool boost::interprocess::named_condition::remove(const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672071)

Комментарий исходника

```
!Erases a named condition from the system.
!Returns false on error. Never throws.
```

<a id="sym-1672056"></a>

## boost::interprocess::named_condition::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 188 · prototype

```
bool boost::interprocess::named_condition::remove(const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672072)

Комментарий исходника

```
!Erases a named condition from the system.
!Returns false on error. Never throws.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672057"></a>

## boost::interprocess::named_condition::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 202 · function

```
void boost::interprocess::named_condition::dont_close_on_destruction()
```

Передаёт управление ipcdetail::interprocess_tester::dont_close_on_destruction с аргументами m_cond. Сам вызов записан как отдельная инструкция.

AST · строки 202–203

```
203 Вызывает ipcdetail::interprocess_tester::dont_close_on_destruction(m_cond)
```

<a id="sym-1672058"></a>

## boost::interprocess::named_condition::~named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 209 · function

```
boost::interprocess::named_condition::~named_condition()
```

AST · строки 209–210

```
210 Пустое тело функции.
```

<a id="sym-1672059"></a>

## boost::interprocess::named_condition::named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 212 · function

```
boost::interprocess::named_condition::named_condition(create_only_t,const char * name,const permissions & perm)
```

AST · строки 212–214

```
213 Инициализирует — : m_cond(create_only_t(), name, perm)
214 Пустое тело функции.
```

<a id="sym-1672060"></a>

## boost::interprocess::named_condition::named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 216 · function

```
boost::interprocess::named_condition::named_condition(open_or_create_t,const char * name,const permissions & perm)
```

AST · строки 216–218

```
217 Инициализирует — : m_cond(open_or_create_t(), name, perm)
218 Пустое тело функции.
```

<a id="sym-1672061"></a>

## boost::interprocess::named_condition::named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 220 · function

```
boost::interprocess::named_condition::named_condition(open_only_t,const char * name)
```

AST · строки 220–222

```
221 Инициализирует — : m_cond(open_only_t(), name)
222 Пустое тело функции.
```

<a id="sym-1672062"></a>

## boost::interprocess::named_condition::named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 226 · function

```
boost::interprocess::named_condition::named_condition(create_only_t,const wchar_t * name,const permissions & perm)
```

AST · строки 226–228

```
227 Инициализирует — : m_cond(create_only_t(), name, perm)
228 Пустое тело функции.
```

<a id="sym-1672063"></a>

## boost::interprocess::named_condition::named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 230 · function

```
boost::interprocess::named_condition::named_condition(open_or_create_t,const wchar_t * name,const permissions & perm)
```

AST · строки 230–232

```
231 Инициализирует — : m_cond(open_or_create_t(), name, perm)
232 Пустое тело функции.
```

<a id="sym-1672064"></a>

## boost::interprocess::named_condition::named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 234 · function

```
boost::interprocess::named_condition::named_condition(open_only_t,const wchar_t * name)
```

AST · строки 234–236

```
235 Инициализирует — : m_cond(open_only_t(), name)
236 Пустое тело функции.
```

<a id="sym-1672065"></a>

## boost::interprocess::named_condition::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 241 · function

```
void boost::interprocess::named_condition::notify_one()
```

Передаёт управление m_cond.notify_one без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 241–242

```
242 Вызывает m_cond.notify_one()
```

<a id="sym-1672066"></a>

## boost::interprocess::named_condition::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 244 · function

```
void boost::interprocess::named_condition::notify_all()
```

Передаёт управление m_cond.notify_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 244–245

```
245 Вызывает m_cond.notify_all()
```

<a id="sym-1672067"></a>

## boost::interprocess::named_condition::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 248 · function

```
void boost::interprocess::named_condition::wait(L & lock)
```

AST · строки 248–252

```
250 Объявляет — ipcdetail::internal_mutex_lock<L> internal_lock(lock);
251 Вызывает m_cond.wait(internal_lock)
```

<a id="sym-1672068"></a>

## boost::interprocess::named_condition::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 255 · function

```
void boost::interprocess::named_condition::wait(L & lock,Pr pred)
```

AST · строки 255–259

```
257 Объявляет — ipcdetail::internal_mutex_lock<L> internal_lock(lock);
258 Вызывает m_cond.wait(internal_lock, pred)
```

<a id="sym-1672069"></a>

## boost::interprocess::named_condition::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 262 · function

```
bool boost::interprocess::named_condition::timed_wait(L & lock,const TimePoint & abs_time)
```

AST · строки 262–267

```
265 Объявляет — ipcdetail::internal_mutex_lock<L> internal_lock(lock);
266 Возвращает m_cond.timed_wait(internal_lock, abs_time)
```

<a id="sym-1672070"></a>

## boost::interprocess::named_condition::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 270 · function

```
bool boost::interprocess::named_condition::timed_wait(L & lock,const TimePoint & abs_time,Pr pred)
```

AST · строки 270–275

```
273 Объявляет — ipcdetail::internal_mutex_lock<L> internal_lock(lock);
274 Возвращает m_cond.timed_wait(internal_lock, abs_time, pred)
```

<a id="sym-1672071"></a>

## boost::interprocess::named_condition::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 277 · function

```
bool boost::interprocess::named_condition::remove(const char * name)
```

Возвращает результат condition_type::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает condition_type::remove(name)
```

<a id="sym-1672072"></a>

## boost::interprocess::named_condition::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition.hpp, строка 284 · function

```
bool boost::interprocess::named_condition::remove(const wchar_t * name)
```

Возвращает результат condition_type::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает condition_type::remove(name)
```

<a id="sym-1672073"></a>

## boost::interprocess::named_condition_any::named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 56 · prototype

```
boost::interprocess::named_condition_any::named_condition_any()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672074"></a>

## boost::interprocess::named_condition_any::named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 57 · prototype

```
boost::interprocess::named_condition_any::named_condition_any(const named_condition_any &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672075"></a>

## boost::interprocess::named_condition_any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 58 · prototype

```
named_condition_any & boost::interprocess::named_condition_any::operator =(const named_condition_any &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672076"></a>

## boost::interprocess::named_condition_any::named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 64 · function

```
boost::interprocess::named_condition_any::named_condition_any(create_only_t,const char * name,const permissions & perm=permissions ())
```

AST · строки 64–66

```
65 Инициализирует — : m_cond(create_only_t(), name, perm)
66 Пустое тело функции.
```

<a id="sym-1672077"></a>

## boost::interprocess::named_condition_any::named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 74 · function

```
boost::interprocess::named_condition_any::named_condition_any(open_or_create_t,const char * name,const permissions & perm=permissions ())
```

AST · строки 74–76

```
75 Инициализирует — : m_cond(open_or_create_t(), name, perm)
76 Пустое тело функции.
```

<a id="sym-1672078"></a>

## boost::interprocess::named_condition_any::named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 81 · function

```
boost::interprocess::named_condition_any::named_condition_any(open_only_t,const char * name)
```

AST · строки 81–83

```
82 Инициализирует — : m_cond(open_only_t(), name)
83 Пустое тело функции.
```

<a id="sym-1672079"></a>

## boost::interprocess::named_condition_any::named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 92 · function

```
boost::interprocess::named_condition_any::named_condition_any(create_only_t,const wchar_t * name,const permissions & perm=permissions ())
```

AST · строки 92–94

```
93 Инициализирует — : m_cond(create_only_t(), name, perm)
94 Пустое тело функции.
```

<a id="sym-1672080"></a>

## boost::interprocess::named_condition_any::named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 105 · function

```
boost::interprocess::named_condition_any::named_condition_any(open_or_create_t,const wchar_t * name,const permissions & perm=permissions ())
```

AST · строки 105–107

```
106 Инициализирует — : m_cond(open_or_create_t(), name, perm)
107 Пустое тело функции.
```

<a id="sym-1672081"></a>

## boost::interprocess::named_condition_any::named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 115 · function

```
boost::interprocess::named_condition_any::named_condition_any(open_only_t,const wchar_t * name)
```

AST · строки 115–117

```
116 Инициализирует — : m_cond(open_only_t(), name)
117 Пустое тело функции.
```

<a id="sym-1672082"></a>

## boost::interprocess::named_condition_any::~named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 127 · function

```
boost::interprocess::named_condition_any::~named_condition_any()
```

AST · строки 127–128

```
128 Пустое тело функции.
```

<a id="sym-1672083"></a>

## boost::interprocess::named_condition_any::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 132 · function

```
void boost::interprocess::named_condition_any::notify_one()
```

Передаёт управление m_cond.notify_one без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–133

```
133 Вызывает m_cond.notify_one()
```

<a id="sym-1672084"></a>

## boost::interprocess::named_condition_any::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 137 · function

```
void boost::interprocess::named_condition_any::notify_all()
```

Передаёт управление m_cond.notify_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 137–138

```
138 Вызывает m_cond.notify_all()
```

<a id="sym-1672085"></a>

## boost::interprocess::named_condition_any::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 144 · function

```
void boost::interprocess::named_condition_any::wait(L & lock)
```

Возвращает результат m_cond.wait с аргументами lock. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–145

```
145 Возвращает m_cond.wait(lock)
```

<a id="sym-1672086"></a>

## boost::interprocess::named_condition_any::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 150 · function

```
void boost::interprocess::named_condition_any::wait(L & lock,Pr pred)
```

Возвращает результат m_cond.wait с аргументами lock, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–151

```
151 Возвращает m_cond.wait(lock, pred)
```

<a id="sym-1672087"></a>

## boost::interprocess::named_condition_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 159 · function

```
bool boost::interprocess::named_condition_any::timed_wait(L & lock,const TimePoint & abs_time)
```

Возвращает результат m_cond.timed_wait с аргументами lock, abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–160

```
160 Возвращает m_cond.timed_wait(lock, abs_time)
```

<a id="sym-1672088"></a>

## boost::interprocess::named_condition_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 166 · function

```
bool boost::interprocess::named_condition_any::timed_wait(L & lock,const TimePoint & abs_time,Pr pred)
```

Возвращает результат m_cond.timed_wait с аргументами lock, abs_time, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–167

```
167 Возвращает m_cond.timed_wait(lock, abs_time, pred)
```

<a id="sym-1672089"></a>

## boost::interprocess::named_condition_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 172 · function

```
cv_status boost::interprocess::named_condition_any::wait_until(L & lock,const TimePoint & abs_time)
```

AST · строки 172–173

```
173 Возвращает this->timed_wait(lock, abs_time) ? cv_status::no_timeout : cv_status::timeout
```

<a id="sym-1672090"></a>

## boost::interprocess::named_condition_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 178 · function

```
bool boost::interprocess::named_condition_any::wait_until(L & lock,const TimePoint & abs_time,Pr pred)
```

Возвращает результат this->timed_wait с аргументами lock, abs_time, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–179

```
179 Возвращает this->timed_wait(lock, abs_time, pred)
```

<a id="sym-1672091"></a>

## boost::interprocess::named_condition_any::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 184 · function

```
cv_status boost::interprocess::named_condition_any::wait_for(L & lock,const Duration & dur)
```

AST · строки 184–185

```
185 Возвращает this->wait_until(lock, ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1672092"></a>

## boost::interprocess::named_condition_any::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 190 · function

```
bool boost::interprocess::named_condition_any::wait_for(L & lock,const Duration & dur,Pr pred)
```

AST · строки 190–191

```
191 Возвращает this->wait_until(lock, ipcdetail::duration_to_ustime(dur), pred)
```

<a id="sym-1672093"></a>

## boost::interprocess::named_condition_any::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 195 · function

```
bool boost::interprocess::named_condition_any::remove(const char * name)
```

Возвращает результат condition_any_type::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–196

```
196 Возвращает condition_any_type::remove(name)
```

<a id="sym-1672094"></a>

## boost::interprocess::named_condition_any::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 205 · function

```
bool boost::interprocess::named_condition_any::remove(const wchar_t * name)
```

Возвращает результат condition_any_type::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–206

```
206 Возвращает condition_any_type::remove(name)
```

<a id="sym-1672095"></a>

## boost::interprocess::named_condition_any::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_condition_any.hpp, строка 220 · function

```
void boost::interprocess::named_condition_any::dont_close_on_destruction()
```

Передаёт управление ipcdetail::interprocess_tester::dont_close_on_destruction с аргументами m_cond. Сам вызов записан как отдельная инструкция.

AST · строки 220–221

```
221 Вызывает ipcdetail::interprocess_tester::dont_close_on_destruction(m_cond)
```

<a id="sym-1672096"></a>

## boost::interprocess::named_mutex::named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 56 · prototype

```
boost::interprocess::named_mutex::named_mutex()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672097"></a>

## boost::interprocess::named_mutex::named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 57 · prototype

```
boost::interprocess::named_mutex::named_mutex(const named_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672098"></a>

## boost::interprocess::named_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 58 · prototype

```
named_mutex & boost::interprocess::named_mutex::operator =(const named_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672099"></a>

## boost::interprocess::named_mutex::named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 65 · prototype

```
boost::interprocess::named_mutex::named_mutex(create_only_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672116)

Комментарий исходника

```
!Creates a global mutex with a name.
!Throws interprocess_exception on error.
```

<a id="sym-1672100"></a>

## boost::interprocess::named_mutex::named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 73 · prototype

```
boost::interprocess::named_mutex::named_mutex(open_or_create_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672117)

Комментарий исходника

```
!Opens or creates a global mutex with a name.
!If the mutex is created, this call is equivalent to
!named_mutex(create_only_t, ... )
!If the mutex is already created, this call is equivalent
!named_mutex(open_only_t, ... )
!Does not throw
```

<a id="sym-1672101"></a>

## boost::interprocess::named_mutex::named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 78 · prototype

```
boost::interprocess::named_mutex::named_mutex(open_only_t,const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672118)

Комментарий исходника

```
!Opens a global mutex with a name if that mutex is previously
!created. If it is not previously created this function throws
!interprocess_exception.
```

<a id="sym-1672102"></a>

## boost::interprocess::named_mutex::named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 87 · prototype

```
boost::interprocess::named_mutex::named_mutex(create_only_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672119)

Комментарий исходника

```
!Creates a global mutex with a name.
!Throws interprocess_exception on error.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672103"></a>

## boost::interprocess::named_mutex::named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 98 · prototype

```
boost::interprocess::named_mutex::named_mutex(open_or_create_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672120)

Комментарий исходника

```
!Opens or creates a global mutex with a name.
!If the mutex is created, this call is equivalent to
!named_mutex(create_only_t, ... )
!If the mutex is already created, this call is equivalent
!named_mutex(open_only_t, ... )
!Does not throw
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672104"></a>

## boost::interprocess::named_mutex::named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 106 · prototype

```
boost::interprocess::named_mutex::named_mutex(open_only_t,const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672121)

Комментарий исходника

```
!Opens a global mutex with a name if that mutex is previously
!created. If it is not previously created this function throws
!interprocess_exception.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672105"></a>

## boost::interprocess::named_mutex::~named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 116 · prototype

```
boost::interprocess::named_mutex::~named_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672123)

Комментарий исходника

```
!Destroys *this and indicates that the calling process is finished using
!the resource. The destructor function will deallocate
!any system resources allocated by the system for use by this process for
!this resource. The resource can still be opened again calling
!the open constructor overload. To erase the resource from the system
!use remove().
```

<a id="sym-1672106"></a>

## boost::interprocess::named_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 120 · prototype

```
void boost::interprocess::named_mutex::unlock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672125)

Комментарий исходника

```
!Unlocks a previously locked
!mutex.
```

<a id="sym-1672107"></a>

## boost::interprocess::named_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 130 · prototype

```
void boost::interprocess::named_mutex::lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672124)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Locks the mutex, sleeps when the mutex is already locked.
!Throws interprocess_exception if a severe error is found
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1672108"></a>

## boost::interprocess::named_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 141 · prototype

```
bool boost::interprocess::named_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672126)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Tries to lock the mutex, returns false when the mutex
!is already locked, returns true when success.
!Throws interprocess_exception if a severe error is found
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1672109"></a>

## boost::interprocess::named_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 153 · prototype

```
bool boost::interprocess::named_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672127)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Tries to lock the the mutex until time abs_time,
!Returns false when timeout expires, returns true when locks.
!Throws interprocess_exception if a severe error is found
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1672110"></a>

## boost::interprocess::named_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 157 · function

```
bool boost::interprocess::named_mutex::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–158

```
158 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1672111"></a>

## boost::interprocess::named_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 162 · function

```
bool boost::interprocess::named_mutex::try_lock_for(const Duration & dur)
```

AST · строки 162–163

```
163 Возвращает this->timed_lock(ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1672112"></a>

## boost::interprocess::named_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 167 · prototype

```
bool boost::interprocess::named_mutex::remove(const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672128)

Комментарий исходника

```
!Erases a named mutex from the system.
!Returns false on error. Never throws.
```

<a id="sym-1672113"></a>

## boost::interprocess::named_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 176 · prototype

```
bool boost::interprocess::named_mutex::remove(const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672129)

Комментарий исходника

```
!Erases a named mutex from the system.
!Returns false on error. Never throws.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672114"></a>

## boost::interprocess::named_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 183 · prototype

```
void boost::interprocess::named_mutex::dont_close_on_destruction()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672122)

<a id="sym-1672115"></a>

## boost::interprocess::named_mutex::internal_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 193 · function

```
internal_mutex_type & boost::interprocess::named_mutex::internal_mutex()
```

Границы Ctags · строки 193–194

```
194 Возвращает m_mut
```

<a id="sym-1672116"></a>

## boost::interprocess::named_mutex::named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 203 · function

```
boost::interprocess::named_mutex::named_mutex(create_only_t,const char * name,const permissions & perm)
```

AST · строки 203–205

```
204 Инициализирует — : m_mut(create_only_t(), name, perm)
205 Пустое тело функции.
```

<a id="sym-1672117"></a>

## boost::interprocess::named_mutex::named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 207 · function

```
boost::interprocess::named_mutex::named_mutex(open_or_create_t,const char * name,const permissions & perm)
```

AST · строки 207–209

```
208 Инициализирует — : m_mut(open_or_create_t(), name, perm)
209 Пустое тело функции.
```

<a id="sym-1672118"></a>

## boost::interprocess::named_mutex::named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 211 · function

```
boost::interprocess::named_mutex::named_mutex(open_only_t,const char * name)
```

AST · строки 211–213

```
212 Инициализирует — : m_mut(open_only_t(), name)
213 Пустое тело функции.
```

<a id="sym-1672119"></a>

## boost::interprocess::named_mutex::named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 217 · function

```
boost::interprocess::named_mutex::named_mutex(create_only_t,const wchar_t * name,const permissions & perm)
```

AST · строки 217–219

```
218 Инициализирует — : m_mut(create_only_t(), name, perm)
219 Пустое тело функции.
```

<a id="sym-1672120"></a>

## boost::interprocess::named_mutex::named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 221 · function

```
boost::interprocess::named_mutex::named_mutex(open_or_create_t,const wchar_t * name,const permissions & perm)
```

AST · строки 221–223

```
222 Инициализирует — : m_mut(open_or_create_t(), name, perm)
223 Пустое тело функции.
```

<a id="sym-1672121"></a>

## boost::interprocess::named_mutex::named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 225 · function

```
boost::interprocess::named_mutex::named_mutex(open_only_t,const wchar_t * name)
```

AST · строки 225–227

```
226 Инициализирует — : m_mut(open_only_t(), name)
227 Пустое тело функции.
```

<a id="sym-1672122"></a>

## boost::interprocess::named_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 231 · function

```
void boost::interprocess::named_mutex::dont_close_on_destruction()
```

Передаёт управление ipcdetail::interprocess_tester::dont_close_on_destruction с аргументами m_mut. Сам вызов записан как отдельная инструкция.

AST · строки 231–232

```
232 Вызывает ipcdetail::interprocess_tester::dont_close_on_destruction(m_mut)
```

<a id="sym-1672123"></a>

## boost::interprocess::named_mutex::~named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 234 · function

```
boost::interprocess::named_mutex::~named_mutex()
```

AST · строки 234–235

```
235 Пустое тело функции.
```

<a id="sym-1672124"></a>

## boost::interprocess::named_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 237 · function

```
void boost::interprocess::named_mutex::lock()
```

Передаёт управление m_mut.lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 237–238

```
238 Вызывает m_mut.lock()
```

<a id="sym-1672125"></a>

## boost::interprocess::named_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 240 · function

```
void boost::interprocess::named_mutex::unlock()
```

Передаёт управление m_mut.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 240–241

```
241 Вызывает m_mut.unlock()
```

<a id="sym-1672126"></a>

## boost::interprocess::named_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 243 · function

```
bool boost::interprocess::named_mutex::try_lock()
```

Возвращает результат m_mut.try_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–244

```
244 Возвращает m_mut.try_lock()
```

<a id="sym-1672127"></a>

## boost::interprocess::named_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 247 · function

```
bool boost::interprocess::named_mutex::timed_lock(const TimePoint & abs_time)
```

Возвращает результат m_mut.timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–248

```
248 Возвращает m_mut.timed_lock(abs_time)
```

<a id="sym-1672128"></a>

## boost::interprocess::named_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 250 · function

```
bool boost::interprocess::named_mutex::remove(const char * name)
```

Возвращает результат internal_mutex_type::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–251

```
251 Возвращает internal_mutex_type::remove(name)
```

<a id="sym-1672129"></a>

## boost::interprocess::named_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_mutex.hpp, строка 255 · function

```
bool boost::interprocess::named_mutex::remove(const wchar_t * name)
```

Возвращает результат internal_mutex_type::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–256

```
256 Возвращает internal_mutex_type::remove(name)
```

<a id="sym-1672130"></a>

## boost::interprocess::named_recursive_mutex::named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 52 · prototype

```
boost::interprocess::named_recursive_mutex::named_recursive_mutex()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672131"></a>

## boost::interprocess::named_recursive_mutex::named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 53 · prototype

```
boost::interprocess::named_recursive_mutex::named_recursive_mutex(const named_recursive_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672132"></a>

## boost::interprocess::named_recursive_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 54 · prototype

```
named_recursive_mutex & boost::interprocess::named_recursive_mutex::operator =(const named_recursive_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672133"></a>

## boost::interprocess::named_recursive_mutex::named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 60 · prototype

```
boost::interprocess::named_recursive_mutex::named_recursive_mutex(create_only_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672151)

Комментарий исходника

```
!Creates a global recursive_mutex with a name.
!If the recursive_mutex can't be created throws interprocess_exception
```

<a id="sym-1672134"></a>

## boost::interprocess::named_recursive_mutex::named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 68 · prototype

```
boost::interprocess::named_recursive_mutex::named_recursive_mutex(open_or_create_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672152)

Комментарий исходника

```
!Opens or creates a global recursive_mutex with a name.
!If the recursive_mutex is created, this call is equivalent to
!named_recursive_mutex(create_only_t, ... )
!If the recursive_mutex is already created, this call is equivalent
!named_recursive_mutex(open_only_t, ... )
!Does not throw
```

<a id="sym-1672135"></a>

## boost::interprocess::named_recursive_mutex::named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 73 · prototype

```
boost::interprocess::named_recursive_mutex::named_recursive_mutex(open_only_t,const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672153)

Комментарий исходника

```
!Opens a global recursive_mutex with a name if that recursive_mutex is previously
!created. If it is not previously created this function throws
!interprocess_exception.
```

<a id="sym-1672136"></a>

## boost::interprocess::named_recursive_mutex::named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 82 · prototype

```
boost::interprocess::named_recursive_mutex::named_recursive_mutex(create_only_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672154)

Комментарий исходника

```
!Creates a global recursive_mutex with a name.
!If the recursive_mutex can't be created throws interprocess_exception
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672137"></a>

## boost::interprocess::named_recursive_mutex::named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 93 · prototype

```
boost::interprocess::named_recursive_mutex::named_recursive_mutex(open_or_create_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672155)

Комментарий исходника

```
!Opens or creates a global recursive_mutex with a name.
!If the recursive_mutex is created, this call is equivalent to
!named_recursive_mutex(create_only_t, ... )
!If the recursive_mutex is already created, this call is equivalent
!named_recursive_mutex(open_only_t, ... )
!Does not throw
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672138"></a>

## boost::interprocess::named_recursive_mutex::named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 101 · prototype

```
boost::interprocess::named_recursive_mutex::named_recursive_mutex(open_only_t,const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672156)

Комментарий исходника

```
!Opens a global recursive_mutex with a name if that recursive_mutex is previously
!created. If it is not previously created this function throws
!interprocess_exception.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672139"></a>

## boost::interprocess::named_recursive_mutex::~named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 111 · prototype

```
boost::interprocess::named_recursive_mutex::~named_recursive_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672149)

Комментарий исходника

```
!Destroys *this and indicates that the calling process is finished using
!the resource. The destructor function will deallocate
!any system resources allocated by the system for use by this process for
!this resource. The resource can still be opened again calling
!the open constructor overload. To erase the resource from the system
!use remove().
```

<a id="sym-1672140"></a>

## boost::interprocess::named_recursive_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 115 · prototype

```
void boost::interprocess::named_recursive_mutex::unlock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672158)

Комментарий исходника

```
!Unlocks a previously locked
!named_recursive_mutex.
```

<a id="sym-1672141"></a>

## boost::interprocess::named_recursive_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 122 · prototype

```
void boost::interprocess::named_recursive_mutex::lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672157)

Комментарий исходника

```
!Locks named_recursive_mutex, sleeps when named_recursive_mutex is already locked.
!Throws interprocess_exception if a severe error is found.
!
!Note: A program shall not deadlock if the thread that has ownership calls
!   this function.
```

<a id="sym-1672142"></a>

## boost::interprocess::named_recursive_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 130 · prototype

```
bool boost::interprocess::named_recursive_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672159)

Комментарий исходника

```
!Tries to lock the named_recursive_mutex, returns false when named_recursive_mutex
!is already locked, returns true when success.
!Throws interprocess_exception if a severe error is found.
!
!Note: A program shall not deadlock if the thread that has ownership calls
!   this function.
```

<a id="sym-1672143"></a>

## boost::interprocess::named_recursive_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 139 · prototype

```
bool boost::interprocess::named_recursive_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672160)

Комментарий исходника

```
!Tries to lock the named_recursive_mutex until time abs_time,
!Returns false when timeout expires, returns true when locks.
!Throws interprocess_exception if a severe error is found
!
!Note: A program shall not deadlock if the thread that has ownership calls
!   this function.
```

<a id="sym-1672144"></a>

## boost::interprocess::named_recursive_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 143 · function

```
bool boost::interprocess::named_recursive_mutex::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–144

```
144 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1672145"></a>

## boost::interprocess::named_recursive_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 148 · function

```
bool boost::interprocess::named_recursive_mutex::try_lock_for(const Duration & dur)
```

AST · строки 148–149

```
149 Возвращает this->timed_lock(ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1672146"></a>

## boost::interprocess::named_recursive_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 153 · prototype

```
bool boost::interprocess::named_recursive_mutex::remove(const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672161)

Комментарий исходника

```
!Erases a named recursive mutex
!from the system
```

<a id="sym-1672147"></a>

## boost::interprocess::named_recursive_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 161 · prototype

```
bool boost::interprocess::named_recursive_mutex::remove(const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672162)

Комментарий исходника

```
!Erases a named recursive mutex
!from the system
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672148"></a>

## boost::interprocess::named_recursive_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 167 · prototype

```
void boost::interprocess::named_recursive_mutex::dont_close_on_destruction()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672150)

<a id="sym-1672149"></a>

## boost::interprocess::named_recursive_mutex::~named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 181 · function

```
boost::interprocess::named_recursive_mutex::~named_recursive_mutex()
```

AST · строки 181–182

```
182 Пустое тело функции.
```

<a id="sym-1672150"></a>

## boost::interprocess::named_recursive_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 184 · function

```
void boost::interprocess::named_recursive_mutex::dont_close_on_destruction()
```

Передаёт управление ipcdetail::interprocess_tester::dont_close_on_destruction с аргументами m_mut. Сам вызов записан как отдельная инструкция.

AST · строки 184–185

```
185 Вызывает ipcdetail::interprocess_tester::dont_close_on_destruction(m_mut)
```

<a id="sym-1672151"></a>

## boost::interprocess::named_recursive_mutex::named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 187 · function

```
boost::interprocess::named_recursive_mutex::named_recursive_mutex(create_only_t,const char * name,const permissions & perm)
```

AST · строки 187–189

```
188 Инициализирует — : m_mut (create_only, name, perm)
189 Пустое тело функции.
```

<a id="sym-1672152"></a>

## boost::interprocess::named_recursive_mutex::named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 191 · function

```
boost::interprocess::named_recursive_mutex::named_recursive_mutex(open_or_create_t,const char * name,const permissions & perm)
```

AST · строки 191–193

```
192 Инициализирует — : m_mut (open_or_create, name, perm)
193 Пустое тело функции.
```

<a id="sym-1672153"></a>

## boost::interprocess::named_recursive_mutex::named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 195 · function

```
boost::interprocess::named_recursive_mutex::named_recursive_mutex(open_only_t,const char * name)
```

AST · строки 195–197

```
196 Инициализирует — : m_mut (open_only, name)
197 Пустое тело функции.
```

<a id="sym-1672154"></a>

## boost::interprocess::named_recursive_mutex::named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 201 · function

```
boost::interprocess::named_recursive_mutex::named_recursive_mutex(create_only_t,const wchar_t * name,const permissions & perm)
```

AST · строки 201–203

```
202 Инициализирует — : m_mut (create_only, name, perm)
203 Пустое тело функции.
```

<a id="sym-1672155"></a>

## boost::interprocess::named_recursive_mutex::named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 205 · function

```
boost::interprocess::named_recursive_mutex::named_recursive_mutex(open_or_create_t,const wchar_t * name,const permissions & perm)
```

AST · строки 205–207

```
206 Инициализирует — : m_mut (open_or_create, name, perm)
207 Пустое тело функции.
```

<a id="sym-1672156"></a>

## boost::interprocess::named_recursive_mutex::named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 209 · function

```
boost::interprocess::named_recursive_mutex::named_recursive_mutex(open_only_t,const wchar_t * name)
```

AST · строки 209–211

```
210 Инициализирует — : m_mut (open_only, name)
211 Пустое тело функции.
```

<a id="sym-1672157"></a>

## boost::interprocess::named_recursive_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 215 · function

```
void boost::interprocess::named_recursive_mutex::lock()
```

Передаёт управление m_mut.lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 215–216

```
216 Вызывает m_mut.lock()
```

<a id="sym-1672158"></a>

## boost::interprocess::named_recursive_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 218 · function

```
void boost::interprocess::named_recursive_mutex::unlock()
```

Передаёт управление m_mut.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 218–219

```
219 Вызывает m_mut.unlock()
```

<a id="sym-1672159"></a>

## boost::interprocess::named_recursive_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 221 · function

```
bool boost::interprocess::named_recursive_mutex::try_lock()
```

Возвращает результат m_mut.try_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–222

```
222 Возвращает m_mut.try_lock()
```

<a id="sym-1672160"></a>

## boost::interprocess::named_recursive_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 225 · function

```
bool boost::interprocess::named_recursive_mutex::timed_lock(const TimePoint & abs_time)
```

Возвращает результат m_mut.timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–226

```
226 Возвращает m_mut.timed_lock(abs_time)
```

<a id="sym-1672161"></a>

## boost::interprocess::named_recursive_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 228 · function

```
bool boost::interprocess::named_recursive_mutex::remove(const char * name)
```

Возвращает результат impl_t::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–229

```
229 Возвращает impl_t::remove(name)
```

<a id="sym-1672162"></a>

## boost::interprocess::named_recursive_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_recursive_mutex.hpp, строка 233 · function

```
bool boost::interprocess::named_recursive_mutex::remove(const wchar_t * name)
```

Возвращает результат impl_t::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–234

```
234 Возвращает impl_t::remove(name)
```

<a id="sym-1672163"></a>

## boost::interprocess::named_semaphore::named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 53 · prototype

```
boost::interprocess::named_semaphore::named_semaphore()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672164"></a>

## boost::interprocess::named_semaphore::named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 54 · prototype

```
boost::interprocess::named_semaphore::named_semaphore(const named_semaphore &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672165"></a>

## boost::interprocess::named_semaphore::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 55 · prototype

```
named_semaphore & boost::interprocess::named_semaphore::operator =(const named_semaphore &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672166"></a>

## boost::interprocess::named_semaphore::named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 61 · prototype

```
boost::interprocess::named_semaphore::named_semaphore(create_only_t,const char * name,unsigned int initialCount,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672180)

Комментарий исходника

```
!Creates a global semaphore with a name, and an initial count.
!If the semaphore can't be created throws interprocess_exception
```

<a id="sym-1672167"></a>

## boost::interprocess::named_semaphore::named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 69 · prototype

```
boost::interprocess::named_semaphore::named_semaphore(open_or_create_t,const char * name,unsigned int initialCount,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672181)

Комментарий исходника

```
!Opens or creates a global semaphore with a name, and an initial count.
!If the semaphore is created, this call is equivalent to
!named_semaphore(create_only_t, ...)
!If the semaphore is already created, this call is equivalent to
!named_semaphore(open_only_t, ... )
!and initialCount is ignored.
```

<a id="sym-1672168"></a>

## boost::interprocess::named_semaphore::named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 74 · prototype

```
boost::interprocess::named_semaphore::named_semaphore(open_only_t,const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672182)

Комментарий исходника

```
!Opens a global semaphore with a name if that semaphore is previously.
!created. If it is not previously created this function throws
!interprocess_exception.
```

<a id="sym-1672169"></a>

## boost::interprocess::named_semaphore::named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 83 · prototype

```
boost::interprocess::named_semaphore::named_semaphore(create_only_t,const wchar_t * name,unsigned int initialCount,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672183)

Комментарий исходника

```
!Creates a global semaphore with a name, and an initial count.
!If the semaphore can't be created throws interprocess_exception
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672170"></a>

## boost::interprocess::named_semaphore::named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 94 · prototype

```
boost::interprocess::named_semaphore::named_semaphore(open_or_create_t,const wchar_t * name,unsigned int initialCount,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672184)

Комментарий исходника

```
!Opens or creates a global semaphore with a name, and an initial count.
!If the semaphore is created, this call is equivalent to
!named_semaphore(create_only_t, ...)
!If the semaphore is already created, this call is equivalent to
!named_semaphore(open_only_t, ... )
!and initialCount is ignored.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672171"></a>

## boost::interprocess::named_semaphore::named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 102 · prototype

```
boost::interprocess::named_semaphore::named_semaphore(open_only_t,const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672185)

Комментарий исходника

```
!Opens a global semaphore with a name if that semaphore is previously.
!created. If it is not previously created this function throws
!interprocess_exception.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672172"></a>

## boost::interprocess::named_semaphore::~named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 112 · prototype

```
boost::interprocess::named_semaphore::~named_semaphore()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672186)

Комментарий исходника

```
!Destroys *this and indicates that the calling process is finished using
!the resource. The destructor function will deallocate
!any system resources allocated by the system for use by this process for
!this resource. The resource can still be opened again calling
!the open constructor overload. To erase the resource from the system
!use remove().
```

<a id="sym-1672173"></a>

## boost::interprocess::named_semaphore::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 117 · prototype

```
void boost::interprocess::named_semaphore::post()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672189)

Комментарий исходника

```
!Increments the semaphore count. If there are processes/threads blocked waiting
!for the semaphore, then one of these processes will return successfully from
!its wait function. If there is an error an interprocess_exception exception is thrown.
```

<a id="sym-1672174"></a>

## boost::interprocess::named_semaphore::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 122 · prototype

```
void boost::interprocess::named_semaphore::wait()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672188)

Комментарий исходника

```
!Decrements the semaphore. If the semaphore value is not greater than zero,
!then the calling process/thread blocks until it can decrement the counter.
!If there is an error an interprocess_exception exception is thrown.
```

<a id="sym-1672175"></a>

## boost::interprocess::named_semaphore::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 127 · prototype

```
bool boost::interprocess::named_semaphore::try_wait()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672190)

Комментарий исходника

```
!Decrements the semaphore if the semaphore's value is greater than zero
!and returns true. If the value is not greater than zero returns false.
!If there is an error an interprocess_exception exception is thrown.
```

<a id="sym-1672176"></a>

## boost::interprocess::named_semaphore::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 135 · prototype

```
bool boost::interprocess::named_semaphore::timed_wait(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672191)

Комментарий исходника

```
!Decrements the semaphore if the semaphore's value is greater
!than zero and returns true. Otherwise, waits for the semaphore
!to the posted or the timeout expires. If the timeout expires, the
!function returns false. If the semaphore is posted the function
!returns true. If there is an error throws sem_exception
```

<a id="sym-1672177"></a>

## boost::interprocess::named_semaphore::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 139 · prototype

```
bool boost::interprocess::named_semaphore::remove(const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672192)

Комментарий исходника

```
!Erases a named semaphore from the system.
!Returns false on error. Never throws.
```

<a id="sym-1672178"></a>

## boost::interprocess::named_semaphore::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 148 · prototype

```
bool boost::interprocess::named_semaphore::remove(const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672193)

Комментарий исходника

```
!Erases a named semaphore from the system.
!Returns false on error. Never throws.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672179"></a>

## boost::interprocess::named_semaphore::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 155 · prototype

```
void boost::interprocess::named_semaphore::dont_close_on_destruction()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672187)

<a id="sym-1672180"></a>

## boost::interprocess::named_semaphore::named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 170 · function

```
boost::interprocess::named_semaphore::named_semaphore(create_only_t,const char * name,unsigned int initialCount,const permissions & perm)
```

AST · строки 170–173

```
172 Инициализирует — : m_sem(create_only, name, initialCount, perm)
173 Пустое тело функции.
```

<a id="sym-1672181"></a>

## boost::interprocess::named_semaphore::named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 175 · function

```
boost::interprocess::named_semaphore::named_semaphore(open_or_create_t,const char * name,unsigned int initialCount,const permissions & perm)
```

AST · строки 175–178

```
177 Инициализирует — : m_sem(open_or_create, name, initialCount, perm)
178 Пустое тело функции.
```

<a id="sym-1672182"></a>

## boost::interprocess::named_semaphore::named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 180 · function

```
boost::interprocess::named_semaphore::named_semaphore(open_only_t,const char * name)
```

AST · строки 180–182

```
181 Инициализирует — : m_sem(open_only, name)
182 Пустое тело функции.
```

<a id="sym-1672183"></a>

## boost::interprocess::named_semaphore::named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 186 · function

```
boost::interprocess::named_semaphore::named_semaphore(create_only_t,const wchar_t * name,unsigned int initialCount,const permissions & perm)
```

AST · строки 186–189

```
188 Инициализирует — : m_sem(create_only, name, initialCount, perm)
189 Пустое тело функции.
```

<a id="sym-1672184"></a>

## boost::interprocess::named_semaphore::named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 191 · function

```
boost::interprocess::named_semaphore::named_semaphore(open_or_create_t,const wchar_t * name,unsigned int initialCount,const permissions & perm)
```

AST · строки 191–194

```
193 Инициализирует — : m_sem(open_or_create, name, initialCount, perm)
194 Пустое тело функции.
```

<a id="sym-1672185"></a>

## boost::interprocess::named_semaphore::named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 196 · function

```
boost::interprocess::named_semaphore::named_semaphore(open_only_t,const wchar_t * name)
```

AST · строки 196–198

```
197 Инициализирует — : m_sem(open_only, name)
198 Пустое тело функции.
```

<a id="sym-1672186"></a>

## boost::interprocess::named_semaphore::~named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 202 · function

```
boost::interprocess::named_semaphore::~named_semaphore()
```

AST · строки 202–203

```
203 Пустое тело функции.
```

<a id="sym-1672187"></a>

## boost::interprocess::named_semaphore::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 205 · function

```
void boost::interprocess::named_semaphore::dont_close_on_destruction()
```

Передаёт управление ipcdetail::interprocess_tester::dont_close_on_destruction с аргументами m_sem. Сам вызов записан как отдельная инструкция.

AST · строки 205–206

```
206 Вызывает ipcdetail::interprocess_tester::dont_close_on_destruction(m_sem)
```

<a id="sym-1672188"></a>

## boost::interprocess::named_semaphore::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 208 · function

```
void boost::interprocess::named_semaphore::wait()
```

Передаёт управление m_sem.wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 208–209

```
209 Вызывает m_sem.wait()
```

<a id="sym-1672189"></a>

## boost::interprocess::named_semaphore::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 211 · function

```
void boost::interprocess::named_semaphore::post()
```

Передаёт управление m_sem.post без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 211–212

```
212 Вызывает m_sem.post()
```

<a id="sym-1672190"></a>

## boost::interprocess::named_semaphore::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 214 · function

```
bool boost::interprocess::named_semaphore::try_wait()
```

Возвращает результат m_sem.try_wait без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–215

```
215 Возвращает m_sem.try_wait()
```

<a id="sym-1672191"></a>

## boost::interprocess::named_semaphore::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 218 · function

```
bool boost::interprocess::named_semaphore::timed_wait(const TimePoint & abs_time)
```

Возвращает результат m_sem.timed_wait с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–219

```
219 Возвращает m_sem.timed_wait(abs_time)
```

<a id="sym-1672192"></a>

## boost::interprocess::named_semaphore::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 221 · function

```
bool boost::interprocess::named_semaphore::remove(const char * name)
```

Возвращает результат impl_t::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–222

```
222 Возвращает impl_t::remove(name)
```

<a id="sym-1672193"></a>

## boost::interprocess::named_semaphore::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_semaphore.hpp, строка 226 · function

```
bool boost::interprocess::named_semaphore::remove(const wchar_t * name)
```

Возвращает результат impl_t::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–227

```
227 Возвращает impl_t::remove(name)
```

<a id="sym-1672194"></a>

## boost::interprocess::named_sharable_mutex::named_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 52 · prototype

```
boost::interprocess::named_sharable_mutex::named_sharable_mutex()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672195"></a>

## boost::interprocess::named_sharable_mutex::named_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 53 · prototype

```
boost::interprocess::named_sharable_mutex::named_sharable_mutex(const named_sharable_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672196"></a>

## boost::interprocess::named_sharable_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 54 · prototype

```
named_sharable_mutex & boost::interprocess::named_sharable_mutex::operator =(const named_sharable_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672197"></a>

## boost::interprocess::named_sharable_mutex::named_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 60 · prototype

```
boost::interprocess::named_sharable_mutex::named_sharable_mutex(create_only_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672224)

Комментарий исходника

```
!Creates a global sharable mutex with a name.
!If the sharable mutex can't be created throws interprocess_exception
```

<a id="sym-1672198"></a>

## boost::interprocess::named_sharable_mutex::named_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 67 · prototype

```
boost::interprocess::named_sharable_mutex::named_sharable_mutex(open_or_create_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672225)

Комментарий исходника

```
!Opens or creates a global sharable mutex with a name.
!If the sharable mutex is created, this call is equivalent to
!named_sharable_mutex(create_only_t, ...)
!If the sharable mutex is already created, this call is equivalent to
!named_sharable_mutex(open_only_t, ... ).
```

<a id="sym-1672199"></a>

## boost::interprocess::named_sharable_mutex::named_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 73 · prototype

```
boost::interprocess::named_sharable_mutex::named_sharable_mutex(open_only_t,const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672226)

Комментарий исходника

```
!Opens a global sharable mutex with a name if that sharable mutex
!is previously.
!created. If it is not previously created this function throws
!interprocess_exception.
```

<a id="sym-1672200"></a>

## boost::interprocess::named_sharable_mutex::named_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 82 · prototype

```
boost::interprocess::named_sharable_mutex::named_sharable_mutex(create_only_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672227)

Комментарий исходника

```
!Creates a global sharable mutex with a name.
!If the sharable mutex can't be created throws interprocess_exception
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672201"></a>

## boost::interprocess::named_sharable_mutex::named_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 92 · prototype

```
boost::interprocess::named_sharable_mutex::named_sharable_mutex(open_or_create_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672228)

Комментарий исходника

```
!Opens or creates a global sharable mutex with a name.
!If the sharable mutex is created, this call is equivalent to
!named_sharable_mutex(create_only_t, ...)
!If the sharable mutex is already created, this call is equivalent to
!named_sharable_mutex(open_only_t, ... ).
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672202"></a>

## boost::interprocess::named_sharable_mutex::named_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 101 · prototype

```
boost::interprocess::named_sharable_mutex::named_sharable_mutex(open_only_t,const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672229)

Комментарий исходника

```
!Opens a global sharable mutex with a name if that sharable mutex
!is previously.
!created. If it is not previously created this function throws
!interprocess_exception.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672203"></a>

## boost::interprocess::named_sharable_mutex::~named_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 111 · prototype

```
boost::interprocess::named_sharable_mutex::~named_sharable_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672223)

Комментарий исходника

```
!Destroys *this and indicates that the calling process is finished using
!the resource. The destructor function will deallocate
!any system resources allocated by the system for use by this process for
!this resource. The resource can still be opened again calling
!the open constructor overload. To erase the resource from the system
!use remove().
```

<a id="sym-1672204"></a>

## boost::interprocess::named_sharable_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 125 · prototype

```
void boost::interprocess::named_sharable_mutex::lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672231)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to obtain exclusive ownership of the mutex,
!   and if another thread has exclusive or sharable ownership of
!   the mutex, it waits until it can obtain the ownership.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1672205"></a>

## boost::interprocess::named_sharable_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 139 · prototype

```
bool boost::interprocess::named_sharable_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672233)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire exclusive ownership of the mutex
!   without waiting. If no other thread has exclusive or sharable
!   ownership of the mutex this succeeds.
!Returns: If it can acquire exclusive ownership immediately returns true.
!   If it has to wait, returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1672206"></a>

## boost::interprocess::named_sharable_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 153 · prototype

```
bool boost::interprocess::named_sharable_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672234)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire exclusive ownership of the mutex
!   waiting if necessary until no other thread has exclusive, or sharable
!   ownership of the mutex or abs_time is reached.
!Returns: If acquires exclusive ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown.
```

<a id="sym-1672207"></a>

## boost::interprocess::named_sharable_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 157 · function

```
bool boost::interprocess::named_sharable_mutex::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–158

```
158 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1672208"></a>

## boost::interprocess::named_sharable_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 162 · function

```
bool boost::interprocess::named_sharable_mutex::try_lock_for(const Duration & dur)
```

AST · строки 162–163

```
163 Возвращает this->timed_lock(ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1672209"></a>

## boost::interprocess::named_sharable_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 168 · prototype

```
void boost::interprocess::named_sharable_mutex::unlock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672232)

Комментарий исходника

```
!Precondition: The thread must have exclusive ownership of the mutex.
!Effects: The calling thread releases the exclusive ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672210"></a>

## boost::interprocess::named_sharable_mutex::lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 182 · prototype

```
void boost::interprocess::named_sharable_mutex::lock_sharable()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672235)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to obtain sharable ownership of the mutex,
!   and if another thread has exclusive ownership of the mutex,
!   waits until it can obtain the ownership.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown
```

<a id="sym-1672211"></a>

## boost::interprocess::named_sharable_mutex::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 186 · function

```
void boost::interprocess::named_sharable_mutex::lock_shared()
```

Передаёт управление this->lock_sharable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 186–187

```
187 Вызывает this->lock_sharable()
```

<a id="sym-1672212"></a>

## boost::interprocess::named_sharable_mutex::try_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 201 · prototype

```
bool boost::interprocess::named_sharable_mutex::try_lock_sharable()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672237)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire sharable ownership of the mutex
!   without waiting. If no other thread has exclusive ownership
!   of the mutex this succeeds.
!Returns: If it can acquire sharable ownership immediately returns true. If it
!   has to wait, returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown
```

<a id="sym-1672213"></a>

## boost::interprocess::named_sharable_mutex::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 205 · function

```
bool boost::interprocess::named_sharable_mutex::try_lock_shared()
```

Возвращает результат this->try_lock_sharable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–206

```
206 Возвращает this->try_lock_sharable()
```

<a id="sym-1672214"></a>

## boost::interprocess::named_sharable_mutex::timed_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 220 · prototype

```
bool boost::interprocess::named_sharable_mutex::timed_lock_sharable(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672238)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire sharable ownership of the mutex
!   waiting if necessary until no other thread has exclusive
!   ownership of the mutex or abs_time is reached.
!Returns: If acquires sharable ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown
```

<a id="sym-1672215"></a>

## boost::interprocess::named_sharable_mutex::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 224 · function

```
bool boost::interprocess::named_sharable_mutex::try_lock_shared_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock_sharable с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–225

```
225 Возвращает this->timed_lock_sharable(abs_time)
```

<a id="sym-1672216"></a>

## boost::interprocess::named_sharable_mutex::try_lock_shared_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 229 · function

```
bool boost::interprocess::named_sharable_mutex::try_lock_shared_for(const Duration & dur)
```

AST · строки 229–230

```
230 Возвращает this->timed_lock_sharable(ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1672217"></a>

## boost::interprocess::named_sharable_mutex::unlock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 235 · prototype

```
void boost::interprocess::named_sharable_mutex::unlock_sharable()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672236)

Комментарий исходника

```
!Precondition: The thread must have sharable ownership of the mutex.
!Effects: The calling thread releases the sharable ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672218"></a>

## boost::interprocess::named_sharable_mutex::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 239 · function

```
void boost::interprocess::named_sharable_mutex::unlock_shared()
```

Передаёт управление this->unlock_sharable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 239–240

```
240 Вызывает this->unlock_sharable()
```

<a id="sym-1672219"></a>

## boost::interprocess::named_sharable_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 244 · prototype

```
bool boost::interprocess::named_sharable_mutex::remove(const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672239)

Комментарий исходника

```
!Erases a named sharable mutex from the system.
!Returns false on error. Never throws.
```

<a id="sym-1672220"></a>

## boost::interprocess::named_sharable_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 250 · prototype

```
bool boost::interprocess::named_sharable_mutex::remove(const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672240)

Комментарий исходника

```
!Erases a named sharable mutex from the system.
!Returns false on error. Never throws.
```

<a id="sym-1672221"></a>

## boost::interprocess::named_sharable_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 257 · prototype

```
void boost::interprocess::named_sharable_mutex::dont_close_on_destruction()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672230)

<a id="sym-1672222"></a>

## boost::interprocess::named_sharable_mutex::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 259 · function

```
interprocess_sharable_mutex * boost::interprocess::named_sharable_mutex::mutex() const
```

AST · строки 259–260

```
260 Возвращает static_cast<interprocess_sharable_mutex*>(m_shmem.get_user_address())
```

<a id="sym-1672223"></a>

## boost::interprocess::named_sharable_mutex::~named_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 270 · function

```
boost::interprocess::named_sharable_mutex::~named_sharable_mutex()
```

AST · строки 270–271

```
271 Пустое тело функции.
```

<a id="sym-1672224"></a>

## boost::interprocess::named_sharable_mutex::named_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 273 · function

```
boost::interprocess::named_sharable_mutex::named_sharable_mutex(create_only_t,const char * name,const permissions & perm)
```

AST · строки 273–283

```
275 Инициализирует — : m_shmem (create_only ,name ,sizeof(interprocess_sharable_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(ipcdetail::DoCreate) ,perm)
283 Пустое тело функции.
```

<a id="sym-1672225"></a>

## boost::interprocess::named_sharable_mutex::named_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 285 · function

```
boost::interprocess::named_sharable_mutex::named_sharable_mutex(open_or_create_t,const char * name,const permissions & perm)
```

AST · строки 285–295

```
287 Инициализирует — : m_shmem (open_or_create ,name ,sizeof(interprocess_sharable_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(ipcdetail::DoOpenOrCreate) ,perm)
295 Пустое тело функции.
```

<a id="sym-1672226"></a>

## boost::interprocess::named_sharable_mutex::named_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 297 · function

```
boost::interprocess::named_sharable_mutex::named_sharable_mutex(open_only_t,const char * name)
```

AST · строки 297–304

```
299 Инициализирует — : m_shmem (open_only ,name ,read_write ,0 ,construct_func_t(ipcdetail::DoOpen))
304 Пустое тело функции.
```

<a id="sym-1672227"></a>

## boost::interprocess::named_sharable_mutex::named_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 308 · function

```
boost::interprocess::named_sharable_mutex::named_sharable_mutex(create_only_t,const wchar_t * name,const permissions & perm)
```

AST · строки 308–318

```
310 Инициализирует — : m_shmem (create_only ,name ,sizeof(interprocess_sharable_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(ipcdetail::DoCreate) ,perm)
318 Пустое тело функции.
```

<a id="sym-1672228"></a>

## boost::interprocess::named_sharable_mutex::named_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 320 · function

```
boost::interprocess::named_sharable_mutex::named_sharable_mutex(open_or_create_t,const wchar_t * name,const permissions & perm)
```

AST · строки 320–330

```
322 Инициализирует — : m_shmem (open_or_create ,name ,sizeof(interprocess_sharable_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(ipcdetail::DoOpenOrCreate) ,perm)
330 Пустое тело функции.
```

<a id="sym-1672229"></a>

## boost::interprocess::named_sharable_mutex::named_sharable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 332 · function

```
boost::interprocess::named_sharable_mutex::named_sharable_mutex(open_only_t,const wchar_t * name)
```

AST · строки 332–339

```
334 Инициализирует — : m_shmem (open_only ,name ,read_write ,0 ,construct_func_t(ipcdetail::DoOpen))
339 Пустое тело функции.
```

<a id="sym-1672230"></a>

## boost::interprocess::named_sharable_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 343 · function

```
void boost::interprocess::named_sharable_mutex::dont_close_on_destruction()
```

Передаёт управление ipcdetail::interprocess_tester::dont_close_on_destruction с аргументами m_shmem. Сам вызов записан как отдельная инструкция.

AST · строки 343–344

```
344 Вызывает ipcdetail::interprocess_tester::dont_close_on_destruction(m_shmem)
```

<a id="sym-1672231"></a>

## boost::interprocess::named_sharable_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 346 · function

```
void boost::interprocess::named_sharable_mutex::lock()
```

AST · строки 346–347

```
347 Вызывает this->mutex()->lock()
```

<a id="sym-1672232"></a>

## boost::interprocess::named_sharable_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 349 · function

```
void boost::interprocess::named_sharable_mutex::unlock()
```

AST · строки 349–350

```
350 Вызывает this->mutex()->unlock()
```

<a id="sym-1672233"></a>

## boost::interprocess::named_sharable_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 352 · function

```
bool boost::interprocess::named_sharable_mutex::try_lock()
```

AST · строки 352–353

```
353 Возвращает this->mutex()->try_lock()
```

<a id="sym-1672234"></a>

## boost::interprocess::named_sharable_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 356 · function

```
bool boost::interprocess::named_sharable_mutex::timed_lock(const TimePoint & abs_time)
```

AST · строки 356–358

```
358 Возвращает this->mutex()->timed_lock(abs_time)
```

<a id="sym-1672235"></a>

## boost::interprocess::named_sharable_mutex::lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 360 · function

```
void boost::interprocess::named_sharable_mutex::lock_sharable()
```

AST · строки 360–361

```
361 Вызывает this->mutex()->lock_sharable()
```

<a id="sym-1672236"></a>

## boost::interprocess::named_sharable_mutex::unlock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 363 · function

```
void boost::interprocess::named_sharable_mutex::unlock_sharable()
```

AST · строки 363–364

```
364 Вызывает this->mutex()->unlock_sharable()
```

<a id="sym-1672237"></a>

## boost::interprocess::named_sharable_mutex::try_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 366 · function

```
bool boost::interprocess::named_sharable_mutex::try_lock_sharable()
```

AST · строки 366–367

```
367 Возвращает this->mutex()->try_lock_sharable()
```

<a id="sym-1672238"></a>

## boost::interprocess::named_sharable_mutex::timed_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 370 · function

```
bool boost::interprocess::named_sharable_mutex::timed_lock_sharable(const TimePoint & abs_time)
```

AST · строки 370–372

```
372 Возвращает this->mutex()->timed_lock_sharable(abs_time)
```

<a id="sym-1672239"></a>

## boost::interprocess::named_sharable_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 374 · function

```
bool boost::interprocess::named_sharable_mutex::remove(const char * name)
```

Возвращает результат shared_memory_object::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 374–375

```
375 Возвращает shared_memory_object::remove(name)
```

<a id="sym-1672240"></a>

## boost::interprocess::named_sharable_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_sharable_mutex.hpp, строка 379 · function

```
bool boost::interprocess::named_sharable_mutex::remove(const wchar_t * name)
```

Возвращает результат shared_memory_object::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–380

```
380 Возвращает shared_memory_object::remove(name)
```

<a id="sym-1672241"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 52 · prototype

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672242"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 53 · prototype

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(const named_upgradable_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672243"></a>

## boost::interprocess::named_upgradable_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 54 · prototype

```
named_upgradable_mutex & boost::interprocess::named_upgradable_mutex::operator =(const named_upgradable_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672244"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 61 · prototype

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(create_only_t,const char * name,const permissions & perm=permissions ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672283) · [вариант 2](symbols-1673.md#sym-1672720)

Комментарий исходника

```
!Creates a global upgradable mutex with a name.
!If the upgradable mutex can't be created throws interprocess_exception
```

<a id="sym-1672245"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 68 · prototype

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(open_or_create_t,const char * name,const permissions & perm=permissions ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672284) · [вариант 2](symbols-1673.md#sym-1672721)

Комментарий исходника

```
!Opens or creates a global upgradable mutex with a name.
!If the upgradable mutex is created, this call is equivalent to
!named_upgradable_mutex(create_only_t, ...)
!If the upgradable mutex is already created, this call is equivalent to
!named_upgradable_mutex(open_only_t, ... ).
```

<a id="sym-1672246"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 74 · prototype

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(open_only_t,const char * name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672285) · [вариант 2](symbols-1673.md#sym-1672722)

Комментарий исходника

```
!Opens a global upgradable mutex with a name if that upgradable mutex
!is previously.
!created. If it is not previously created this function throws
!interprocess_exception.
```

<a id="sym-1672247"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 83 · prototype

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(create_only_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672286)

Комментарий исходника

```
!Creates a global upgradable mutex with a name.
!If the upgradable mutex can't be created throws interprocess_exception
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672248"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 93 · prototype

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(open_or_create_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672287)

Комментарий исходника

```
!Opens or creates a global upgradable mutex with a name.
!If the upgradable mutex is created, this call is equivalent to
!named_upgradable_mutex(create_only_t, ...)
!If the upgradable mutex is already created, this call is equivalent to
!named_upgradable_mutex(open_only_t, ... ).
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672249"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 102 · prototype

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(open_only_t,const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672288)

Комментарий исходника

```
!Opens a global upgradable mutex with a name if that upgradable mutex
!is previously.
!created. If it is not previously created this function throws
!interprocess_exception.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672250"></a>

## boost::interprocess::named_upgradable_mutex::~named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 112 · prototype

```
boost::interprocess::named_upgradable_mutex::~named_upgradable_mutex()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672282) · [вариант 2](symbols-1673.md#sym-1672719)

Комментарий исходника

```
!Destroys *this and indicates that the calling process is finished using
!the resource. The destructor function will deallocate
!any system resources allocated by the system for use by this process for
!this resource. The resource can still be opened again calling
!the open constructor overload. To erase the resource from the system
!use remove().
```

<a id="sym-1672251"></a>

## boost::interprocess::named_upgradable_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 126 · prototype

```
void boost::interprocess::named_upgradable_mutex::lock()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672290) · [вариант 2](symbols-1673.md#sym-1672724)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to obtain exclusive ownership of the mutex,
!   and if another thread has exclusive, sharable or upgradable ownership of
!   the mutex, it waits until it can obtain the ownership.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown
```

<a id="sym-1672252"></a>

## boost::interprocess::named_upgradable_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 140 · prototype

```
bool boost::interprocess::named_upgradable_mutex::try_lock()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672292) · [вариант 2](symbols-1673.md#sym-1672726)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire exclusive ownership of the mutex
!   without waiting. If no other thread has exclusive, sharable or upgradable
!   ownership of the mutex this succeeds.
!Returns: If it can acquire exclusive ownership immediately returns true.
!   If it has to wait, returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown
```

<a id="sym-1672253"></a>

## boost::interprocess::named_upgradable_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 154 · prototype

```
bool boost::interprocess::named_upgradable_mutex::timed_lock(const TimePoint & abs_time)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672293) · [вариант 2](symbols-1673.md#sym-1672727)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire exclusive ownership of the mutex
!   waiting if necessary until no other thread has exclusive, sharable or
!   upgradable ownership of the mutex or abs_time is reached.
!Returns: If acquires exclusive ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown
```

<a id="sym-1672254"></a>

## boost::interprocess::named_upgradable_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 158 · function

```
bool boost::interprocess::named_upgradable_mutex::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–159

```
159 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1672255"></a>

## boost::interprocess::named_upgradable_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 163 · function

```
bool boost::interprocess::named_upgradable_mutex::try_lock_for(const Duration & dur)
```

AST · строки 163–164

```
164 Возвращает this->timed_lock(ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1672256"></a>

## boost::interprocess::named_upgradable_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 169 · prototype

```
void boost::interprocess::named_upgradable_mutex::unlock()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672291) · [вариант 2](symbols-1673.md#sym-1672725)

Комментарий исходника

```
!Precondition: The thread must have exclusive ownership of the mutex.
!Effects: The calling thread releases the exclusive ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672257"></a>

## boost::interprocess::named_upgradable_mutex::lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 183 · prototype

```
void boost::interprocess::named_upgradable_mutex::lock_sharable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672298) · [вариант 2](symbols-1673.md#sym-1672732)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to obtain sharable ownership of the mutex,
!   and if another thread has exclusive ownership of the mutex,
!   waits until it can obtain the ownership.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown
```

<a id="sym-1672258"></a>

## boost::interprocess::named_upgradable_mutex::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 187 · function

```
void boost::interprocess::named_upgradable_mutex::lock_shared()
```

Передаёт управление this->lock_sharable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–188

```
188 Вызывает this->lock_sharable()
```

<a id="sym-1672259"></a>

## boost::interprocess::named_upgradable_mutex::try_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 202 · prototype

```
bool boost::interprocess::named_upgradable_mutex::try_lock_sharable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672300) · [вариант 2](symbols-1673.md#sym-1672734)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire sharable ownership of the mutex
!   without waiting. If no other thread has exclusive ownership
!   of the mutex this succeeds.
!Returns: If it can acquire sharable ownership immediately returns true. If it
!   has to wait, returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown
```

<a id="sym-1672260"></a>

## boost::interprocess::named_upgradable_mutex::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 206 · function

```
bool boost::interprocess::named_upgradable_mutex::try_lock_shared()
```

Возвращает результат this->try_lock_sharable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–207

```
207 Возвращает this->try_lock_sharable()
```

<a id="sym-1672261"></a>

## boost::interprocess::named_upgradable_mutex::timed_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 221 · prototype

```
bool boost::interprocess::named_upgradable_mutex::timed_lock_sharable(const TimePoint & abs_time)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672301) · [вариант 2](symbols-1673.md#sym-1672735)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire sharable ownership of the mutex
!   waiting if necessary until no other thread has exclusive
!   ownership of the mutex or abs_time is reached.
!Returns: If acquires sharable ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown
```

<a id="sym-1672262"></a>

## boost::interprocess::named_upgradable_mutex::try_lock_shared_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 225 · function

```
bool boost::interprocess::named_upgradable_mutex::try_lock_shared_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock_sharable с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–226

```
226 Возвращает this->timed_lock_sharable(abs_time)
```

<a id="sym-1672263"></a>

## boost::interprocess::named_upgradable_mutex::try_lock_shared_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 230 · function

```
bool boost::interprocess::named_upgradable_mutex::try_lock_shared_for(const Duration & dur)
```

AST · строки 230–231

```
231 Возвращает this->timed_lock_sharable(ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1672264"></a>

## boost::interprocess::named_upgradable_mutex::unlock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 236 · prototype

```
void boost::interprocess::named_upgradable_mutex::unlock_sharable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672299) · [вариант 2](symbols-1673.md#sym-1672733)

Комментарий исходника

```
!Precondition: The thread must have sharable ownership of the mutex.
!Effects: The calling thread releases the sharable ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672265"></a>

## boost::interprocess::named_upgradable_mutex::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 240 · function

```
void boost::interprocess::named_upgradable_mutex::unlock_shared()
```

Передаёт управление this->unlock_sharable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 240–241

```
241 Вызывает this->unlock_sharable()
```

<a id="sym-1672266"></a>

## boost::interprocess::named_upgradable_mutex::lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 255 · prototype

```
void boost::interprocess::named_upgradable_mutex::lock_upgradable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672294) · [вариант 2](symbols-1673.md#sym-1672728)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to obtain upgradable ownership of the mutex,
!   and if another thread has exclusive or upgradable ownership of the mutex,
!   waits until it can obtain the ownership.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown
```

<a id="sym-1672267"></a>

## boost::interprocess::named_upgradable_mutex::try_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 269 · prototype

```
bool boost::interprocess::named_upgradable_mutex::try_lock_upgradable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672296) · [вариант 2](symbols-1673.md#sym-1672730)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire upgradable ownership of the mutex
!   without waiting. If no other thread has exclusive or upgradable ownership
!   of the mutex this succeeds.
!Returns: If it can acquire upgradable ownership immediately returns true.
!   If it has to wait, returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown
```

<a id="sym-1672268"></a>

## boost::interprocess::named_upgradable_mutex::timed_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 283 · prototype

```
bool boost::interprocess::named_upgradable_mutex::timed_lock_upgradable(const TimePoint & abs_time)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672297) · [вариант 2](symbols-1673.md#sym-1672731)

Комментарий исходника

```
!Requires: The calling thread does not own the mutex.
!
!Effects: The calling thread tries to acquire upgradable ownership of the mutex
!   waiting if necessary until no other thread has exclusive or upgradable
!   ownership of the mutex or abs_time is reached.
!Returns: If acquires upgradable ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
!
!Note: A program may deadlock if the thread that has ownership calls
!   this function. If the implementation can detect the deadlock,
!   an exception could be thrown
```

<a id="sym-1672269"></a>

## boost::interprocess::named_upgradable_mutex::unlock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 288 · prototype

```
void boost::interprocess::named_upgradable_mutex::unlock_upgradable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672295) · [вариант 2](symbols-1673.md#sym-1672729)

Комментарий исходника

```
!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The calling thread releases the upgradable ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672270"></a>

## boost::interprocess::named_upgradable_mutex::unlock_and_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 296 · prototype

```
void boost::interprocess::named_upgradable_mutex::unlock_and_lock_upgradable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672302) · [вариант 2](symbols-1673.md#sym-1672736)

Комментарий исходника

```
!Precondition: The thread must have exclusive ownership of the mutex.
!Effects: The thread atomically releases exclusive ownership and acquires
!   upgradable ownership. This operation is non-blocking.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672271"></a>

## boost::interprocess::named_upgradable_mutex::unlock_and_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 302 · prototype

```
void boost::interprocess::named_upgradable_mutex::unlock_and_lock_sharable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672303) · [вариант 2](symbols-1673.md#sym-1672737)

Комментарий исходника

```
!Precondition: The thread must have exclusive ownership of the mutex.
!Effects: The thread atomically releases exclusive ownership and acquires
!   sharable ownership. This operation is non-blocking.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672272"></a>

## boost::interprocess::named_upgradable_mutex::unlock_upgradable_and_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 308 · prototype

```
void boost::interprocess::named_upgradable_mutex::unlock_upgradable_and_lock_sharable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672304) · [вариант 2](symbols-1673.md#sym-1672738)

Комментарий исходника

```
!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The thread atomically releases upgradable ownership and acquires
!   sharable ownership. This operation is non-blocking.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672273"></a>

## boost::interprocess::named_upgradable_mutex::unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 317 · prototype

```
void boost::interprocess::named_upgradable_mutex::unlock_upgradable_and_lock()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672305) · [вариант 2](symbols-1673.md#sym-1672739)

Комментарий исходника

```
!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The thread atomically releases upgradable ownership and acquires
!   exclusive ownership. This operation will block until all threads with
!   sharable ownership release it.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672274"></a>

## boost::interprocess::named_upgradable_mutex::try_unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 325 · prototype

```
bool boost::interprocess::named_upgradable_mutex::try_unlock_upgradable_and_lock()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672306) · [вариант 2](symbols-1673.md#sym-1672740)

Комментарий исходника

```
!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The thread atomically releases upgradable ownership and tries to
!   acquire exclusive ownership. This operation will fail if there are threads
!   with sharable ownership, but it will maintain upgradable ownership.
!Returns: If acquires exclusive ownership, returns true. Otherwise returns false.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672275"></a>

## boost::interprocess::named_upgradable_mutex::timed_unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 335 · prototype

```
bool boost::interprocess::named_upgradable_mutex::timed_unlock_upgradable_and_lock(const TimePoint & abs_time)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672307) · [вариант 2](symbols-1673.md#sym-1672741)

Комментарий исходника

```
!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The thread atomically releases upgradable ownership and tries to acquire
!   exclusive ownership, waiting if necessary until abs_time. This operation will
!   fail if there are threads with sharable ownership or timeout reaches, but it
!   will maintain upgradable ownership.
!Returns: If acquires exclusive ownership, returns true. Otherwise returns false.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672276"></a>

## boost::interprocess::named_upgradable_mutex::try_unlock_sharable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 343 · prototype

```
bool boost::interprocess::named_upgradable_mutex::try_unlock_sharable_and_lock()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672308) · [вариант 2](symbols-1673.md#sym-1672742)

Комментарий исходника

```
!Precondition: The thread must have sharable ownership of the mutex.
!Effects: The thread atomically releases sharable ownership and tries to acquire
!   exclusive ownership. This operation will fail if there are threads with sharable
!   or upgradable ownership, but it will maintain sharable ownership.
!Returns: If acquires exclusive ownership, returns true. Otherwise returns false.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672277"></a>

## boost::interprocess::named_upgradable_mutex::try_unlock_sharable_and_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 351 · prototype

```
bool boost::interprocess::named_upgradable_mutex::try_unlock_sharable_and_lock_upgradable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672309) · [вариант 2](symbols-1673.md#sym-1672743)

Комментарий исходника

```
!Precondition: The thread must have sharable ownership of the mutex.
!Effects: The thread atomically releases sharable ownership and tries to acquire
!   upgradable ownership. This operation will fail if there are threads with sharable
!   or upgradable ownership, but it will maintain sharable ownership.
!Returns: If acquires upgradable ownership, returns true. Otherwise returns false.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672278"></a>

## boost::interprocess::named_upgradable_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 355 · prototype

```
bool boost::interprocess::named_upgradable_mutex::remove(const char * name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672310) · [вариант 2](symbols-1673.md#sym-1672744)

Комментарий исходника

```
!Erases a named upgradable mutex from the system.
!Returns false on error. Never throws.
```

<a id="sym-1672279"></a>

## boost::interprocess::named_upgradable_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 363 · prototype

```
bool boost::interprocess::named_upgradable_mutex::remove(const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672311)

Комментарий исходника

```
!Erases a named upgradable mutex from the system.
!Returns false on error. Never throws.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672280"></a>

## boost::interprocess::named_upgradable_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 369 · prototype

```
void boost::interprocess::named_upgradable_mutex::dont_close_on_destruction()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672289) · [вариант 2](symbols-1673.md#sym-1672723)

<a id="sym-1672281"></a>

## boost::interprocess::named_upgradable_mutex::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 371 · function

```
interprocess_upgradable_mutex * boost::interprocess::named_upgradable_mutex::mutex() const
```

AST · строки 371–372

```
372 Возвращает static_cast<interprocess_upgradable_mutex*>(m_shmem.get_user_address())
```

<a id="sym-1672282"></a>

## boost::interprocess::named_upgradable_mutex::~named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 382 · function

```
boost::interprocess::named_upgradable_mutex::~named_upgradable_mutex()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 382–383

```
383 Пустое тело функции.
```

<a id="sym-1672283"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 385 · function

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(create_only_t,const char * name,const permissions & perm)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 385–395

```
387 Инициализирует — : m_shmem (create_only ,name ,sizeof(interprocess_upgradable_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(ipcdetail::DoCreate) ,perm)
395 Пустое тело функции.
```

<a id="sym-1672284"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 397 · function

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(open_or_create_t,const char * name,const permissions & perm)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 397–407

```
399 Инициализирует — : m_shmem (open_or_create ,name ,sizeof(interprocess_upgradable_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(ipcdetail::DoOpenOrCreate) ,perm)
407 Пустое тело функции.
```

<a id="sym-1672285"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 409 · function

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(open_only_t,const char * name)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 409–416

```
411 Инициализирует — : m_shmem (open_only ,name ,read_write ,0 ,construct_func_t(ipcdetail::DoOpen))
416 Пустое тело функции.
```

<a id="sym-1672286"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 420 · function

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(create_only_t,const wchar_t * name,const permissions & perm)
```

AST · строки 420–430

```
422 Инициализирует — : m_shmem (create_only ,name ,sizeof(interprocess_upgradable_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(ipcdetail::DoCreate) ,perm)
430 Пустое тело функции.
```

<a id="sym-1672287"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 432 · function

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(open_or_create_t,const wchar_t * name,const permissions & perm)
```

AST · строки 432–442

```
434 Инициализирует — : m_shmem (open_or_create ,name ,sizeof(interprocess_upgradable_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(ipcdetail::DoOpenOrCreate) ,perm)
442 Пустое тело функции.
```

<a id="sym-1672288"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 444 · function

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(open_only_t,const wchar_t * name)
```

AST · строки 444–451

```
446 Инициализирует — : m_shmem (open_only ,name ,read_write ,0 ,construct_func_t(ipcdetail::DoOpen))
451 Пустое тело функции.
```

<a id="sym-1672289"></a>

## boost::interprocess::named_upgradable_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 455 · function

```
void boost::interprocess::named_upgradable_mutex::dont_close_on_destruction()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

Передаёт управление ipcdetail::interprocess_tester::dont_close_on_destruction с аргументами m_shmem. Сам вызов записан как отдельная инструкция.

AST · строки 455–456

```
456 Вызывает ipcdetail::interprocess_tester::dont_close_on_destruction(m_shmem)
```

<a id="sym-1672290"></a>

## boost::interprocess::named_upgradable_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 458 · function

```
void boost::interprocess::named_upgradable_mutex::lock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 458–459

```
459 Вызывает this->mutex()->lock()
```

<a id="sym-1672291"></a>

## boost::interprocess::named_upgradable_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 461 · function

```
void boost::interprocess::named_upgradable_mutex::unlock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 461–462

```
462 Вызывает this->mutex()->unlock()
```

<a id="sym-1672292"></a>

## boost::interprocess::named_upgradable_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 464 · function

```
bool boost::interprocess::named_upgradable_mutex::try_lock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 464–465

```
465 Возвращает this->mutex()->try_lock()
```

<a id="sym-1672293"></a>

## boost::interprocess::named_upgradable_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 468 · function

```
bool boost::interprocess::named_upgradable_mutex::timed_lock(const TimePoint & abs_time)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 468–469

```
469 Возвращает this->mutex()->timed_lock(abs_time)
```

<a id="sym-1672294"></a>

## boost::interprocess::named_upgradable_mutex::lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 471 · function

```
void boost::interprocess::named_upgradable_mutex::lock_upgradable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 471–472

```
472 Вызывает this->mutex()->lock_upgradable()
```

<a id="sym-1672295"></a>

## boost::interprocess::named_upgradable_mutex::unlock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 474 · function

```
void boost::interprocess::named_upgradable_mutex::unlock_upgradable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 474–475

```
475 Вызывает this->mutex()->unlock_upgradable()
```

<a id="sym-1672296"></a>

## boost::interprocess::named_upgradable_mutex::try_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 477 · function

```
bool boost::interprocess::named_upgradable_mutex::try_lock_upgradable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 477–478

```
478 Возвращает this->mutex()->try_lock_upgradable()
```

<a id="sym-1672297"></a>

## boost::interprocess::named_upgradable_mutex::timed_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 481 · function

```
bool boost::interprocess::named_upgradable_mutex::timed_lock_upgradable(const TimePoint & abs_time)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 481–482

```
482 Возвращает this->mutex()->timed_lock_upgradable(abs_time)
```

<a id="sym-1672298"></a>

## boost::interprocess::named_upgradable_mutex::lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 484 · function

```
void boost::interprocess::named_upgradable_mutex::lock_sharable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 484–485

```
485 Вызывает this->mutex()->lock_sharable()
```

<a id="sym-1672299"></a>

## boost::interprocess::named_upgradable_mutex::unlock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 487 · function

```
void boost::interprocess::named_upgradable_mutex::unlock_sharable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 487–488

```
488 Вызывает this->mutex()->unlock_sharable()
```

<a id="sym-1672300"></a>

## boost::interprocess::named_upgradable_mutex::try_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 490 · function

```
bool boost::interprocess::named_upgradable_mutex::try_lock_sharable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 490–491

```
491 Возвращает this->mutex()->try_lock_sharable()
```

<a id="sym-1672301"></a>

## boost::interprocess::named_upgradable_mutex::timed_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 494 · function

```
bool boost::interprocess::named_upgradable_mutex::timed_lock_sharable(const TimePoint & abs_time)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 494–495

```
495 Возвращает this->mutex()->timed_lock_sharable(abs_time)
```

<a id="sym-1672302"></a>

## boost::interprocess::named_upgradable_mutex::unlock_and_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 497 · function

```
void boost::interprocess::named_upgradable_mutex::unlock_and_lock_upgradable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 497–498

```
498 Вызывает this->mutex()->unlock_and_lock_upgradable()
```

<a id="sym-1672303"></a>

## boost::interprocess::named_upgradable_mutex::unlock_and_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 500 · function

```
void boost::interprocess::named_upgradable_mutex::unlock_and_lock_sharable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 500–501

```
501 Вызывает this->mutex()->unlock_and_lock_sharable()
```

<a id="sym-1672304"></a>

## boost::interprocess::named_upgradable_mutex::unlock_upgradable_and_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 503 · function

```
void boost::interprocess::named_upgradable_mutex::unlock_upgradable_and_lock_sharable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 503–504

```
504 Вызывает this->mutex()->unlock_upgradable_and_lock_sharable()
```

<a id="sym-1672305"></a>

## boost::interprocess::named_upgradable_mutex::unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 506 · function

```
void boost::interprocess::named_upgradable_mutex::unlock_upgradable_and_lock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 506–507

```
507 Вызывает this->mutex()->unlock_upgradable_and_lock()
```

<a id="sym-1672306"></a>

## boost::interprocess::named_upgradable_mutex::try_unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 509 · function

```
bool boost::interprocess::named_upgradable_mutex::try_unlock_upgradable_and_lock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 509–510

```
510 Возвращает this->mutex()->try_unlock_upgradable_and_lock()
```

<a id="sym-1672307"></a>

## boost::interprocess::named_upgradable_mutex::timed_unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 513 · function

```
bool boost::interprocess::named_upgradable_mutex::timed_unlock_upgradable_and_lock(const TimePoint & abs_time)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 513–514

```
514 Возвращает this->mutex()->timed_unlock_upgradable_and_lock(abs_time)
```

<a id="sym-1672308"></a>

## boost::interprocess::named_upgradable_mutex::try_unlock_sharable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 516 · function

```
bool boost::interprocess::named_upgradable_mutex::try_unlock_sharable_and_lock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 516–517

```
517 Возвращает this->mutex()->try_unlock_sharable_and_lock()
```

<a id="sym-1672309"></a>

## boost::interprocess::named_upgradable_mutex::try_unlock_sharable_and_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 519 · function

```
bool boost::interprocess::named_upgradable_mutex::try_unlock_sharable_and_lock_upgradable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 519–520

```
520 Возвращает this->mutex()->try_unlock_sharable_and_lock_upgradable()
```

<a id="sym-1672310"></a>

## boost::interprocess::named_upgradable_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 522 · function

```
bool boost::interprocess::named_upgradable_mutex::remove(const char * name)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_named_upgradable_mutex_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

Возвращает результат shared_memory_object::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–523

```
523 Возвращает shared_memory_object::remove(name)
```

<a id="sym-1672311"></a>

## boost::interprocess::named_upgradable_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/named_upgradable_mutex.hpp, строка 527 · function

```
bool boost::interprocess::named_upgradable_mutex::remove(const wchar_t * name)
```

Возвращает результат shared_memory_object::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–528

```
528 Возвращает shared_memory_object::remove(name)
```

<a id="sym-1672312"></a>

## boost::interprocess::null_mutex::null_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 37 · prototype

```
boost::interprocess::null_mutex::null_mutex(const null_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672313"></a>

## boost::interprocess::null_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 38 · prototype

```
null_mutex & boost::interprocess::null_mutex::operator =(const null_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672314"></a>

## boost::interprocess::null_mutex::null_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 44 · function

```
boost::interprocess::null_mutex::null_mutex()
```

Границы Ctags · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1672315"></a>

## boost::interprocess::null_mutex::~null_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 48 · function

```
boost::interprocess::null_mutex::~null_mutex()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1672316"></a>

## boost::interprocess::null_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 51 · function

```
void boost::interprocess::null_mutex::lock()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1672317"></a>

## boost::interprocess::null_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 55 · function

```
bool boost::interprocess::null_mutex::try_lock()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–56

```
56 Возвращает true
```

<a id="sym-1672318"></a>

## boost::interprocess::null_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 61 · function

```
bool boost::interprocess::null_mutex::timed_lock(const TimePoint &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–62

```
62 Возвращает true
```

<a id="sym-1672319"></a>

## boost::interprocess::null_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 67 · function

```
bool boost::interprocess::null_mutex::try_lock_until(const TimePoint &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–68

```
68 Возвращает true
```

<a id="sym-1672320"></a>

## boost::interprocess::null_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 73 · function

```
bool boost::interprocess::null_mutex::try_lock_for(const Duration &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–74

```
74 Возвращает true
```

<a id="sym-1672321"></a>

## boost::interprocess::null_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 78 · function

```
void boost::interprocess::null_mutex::unlock()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-1672322"></a>

## boost::interprocess::null_mutex::lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 82 · function

```
void boost::interprocess::null_mutex::lock_sharable()
```

AST · строки 82–82

```
82 Пустое тело функции.
```

<a id="sym-1672323"></a>

## boost::interprocess::null_mutex::lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 86 · function

```
void boost::interprocess::null_mutex::lock_shared()
```

Передаёт управление this->lock_sharable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–87

```
87 Вызывает this->lock_sharable()
```

<a id="sym-1672324"></a>

## boost::interprocess::null_mutex::try_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 91 · function

```
bool boost::interprocess::null_mutex::try_lock_sharable()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–92

```
92 Возвращает true
```

<a id="sym-1672325"></a>

## boost::interprocess::null_mutex::try_lock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 96 · function

```
bool boost::interprocess::null_mutex::try_lock_shared()
```

Возвращает результат this->try_lock_sharable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–97

```
97 Возвращает this->try_lock_sharable()
```

<a id="sym-1672326"></a>

## boost::interprocess::null_mutex::timed_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 102 · function

```
bool boost::interprocess::null_mutex::timed_lock_sharable(const TimePoint &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–103

```
103 Возвращает true
```

<a id="sym-1672327"></a>

## boost::interprocess::null_mutex::unlock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 107 · function

```
void boost::interprocess::null_mutex::unlock_sharable()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1672328"></a>

## boost::interprocess::null_mutex::unlock_shared

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 111 · function

```
void boost::interprocess::null_mutex::unlock_shared()
```

Передаёт управление this->unlock_sharable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–112

```
112 Вызывает this->unlock_sharable()
```

<a id="sym-1672329"></a>

## boost::interprocess::null_mutex::lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 116 · function

```
void boost::interprocess::null_mutex::lock_upgradable()
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1672330"></a>

## boost::interprocess::null_mutex::try_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 120 · function

```
bool boost::interprocess::null_mutex::try_lock_upgradable()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 120–121

```
121 Возвращает true
```

<a id="sym-1672331"></a>

## boost::interprocess::null_mutex::timed_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 126 · function

```
bool boost::interprocess::null_mutex::timed_lock_upgradable(const TimePoint &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–127

```
127 Возвращает true
```

<a id="sym-1672332"></a>

## boost::interprocess::null_mutex::unlock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 131 · function

```
void boost::interprocess::null_mutex::unlock_upgradable()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1672333"></a>

## boost::interprocess::null_mutex::unlock_and_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 135 · function

```
void boost::interprocess::null_mutex::unlock_and_lock_upgradable()
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-1672334"></a>

## boost::interprocess::null_mutex::unlock_and_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 139 · function

```
void boost::interprocess::null_mutex::unlock_and_lock_sharable()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-1672335"></a>

## boost::interprocess::null_mutex::unlock_upgradable_and_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 143 · function

```
void boost::interprocess::null_mutex::unlock_upgradable_and_lock_sharable()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1672336"></a>

## boost::interprocess::null_mutex::unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 149 · function

```
void boost::interprocess::null_mutex::unlock_upgradable_and_lock()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1672337"></a>

## boost::interprocess::null_mutex::try_unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 153 · function

```
bool boost::interprocess::null_mutex::try_unlock_upgradable_and_lock()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 153–154

```
154 Возвращает true
```

<a id="sym-1672338"></a>

## boost::interprocess::null_mutex::timed_unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 159 · function

```
bool boost::interprocess::null_mutex::timed_unlock_upgradable_and_lock(const TimePoint &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–160

```
160 Возвращает true
```

<a id="sym-1672339"></a>

## boost::interprocess::null_mutex::try_unlock_sharable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 164 · function

```
bool boost::interprocess::null_mutex::try_unlock_sharable_and_lock()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 164–165

```
165 Возвращает true
```

<a id="sym-1672340"></a>

## boost::interprocess::null_mutex::try_unlock_sharable_and_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/null_mutex.hpp, строка 169 · function

```
bool boost::interprocess::null_mutex::try_unlock_sharable_and_lock_upgradable()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 169–170

```
170 Возвращает true
```

<a id="sym-1672341"></a>

## boost::interprocess::ipcdetail::posix_condition::posix_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 41 · prototype

```
boost::interprocess::ipcdetail::posix_condition::posix_condition(const posix_condition &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672342"></a>

## boost::interprocess::ipcdetail::posix_condition::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 42 · prototype

```
posix_condition & boost::interprocess::ipcdetail::posix_condition::operator =(const posix_condition &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672343"></a>

## boost::interprocess::ipcdetail::posix_condition::posix_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 46 · prototype

```
boost::interprocess::ipcdetail::posix_condition::posix_condition()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672357)

Комментарий исходника

```
!Constructs a posix_condition. On error throws interprocess_exception.
```

<a id="sym-1672344"></a>

## boost::interprocess::ipcdetail::posix_condition::~posix_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 50 · prototype

```
boost::interprocess::ipcdetail::posix_condition::~posix_condition()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672358)

Комментарий исходника

```
!Destroys *this
!liberating system resources.
```

<a id="sym-1672345"></a>

## boost::interprocess::ipcdetail::posix_condition::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 54 · prototype

```
void boost::interprocess::ipcdetail::posix_condition::notify_one()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672359)

Комментарий исходника

```
!If there is a thread waiting on *this, change that
!thread's state to ready. Otherwise there is no effect.
```

<a id="sym-1672346"></a>

## boost::interprocess::ipcdetail::posix_condition::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 58 · prototype

```
void boost::interprocess::ipcdetail::posix_condition::notify_all()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672360)

Комментарий исходника

```
!Change the state of all threads waiting on *this to ready.
!If there are no waiting threads, notify_all() has no effect.
```

<a id="sym-1672347"></a>

## boost::interprocess::ipcdetail::posix_condition::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 64 · function

```
void boost::interprocess::ipcdetail::posix_condition::wait(L & lock)
```

AST · строки 64–69

```
66 Если (!lock)
67   Выбрасывает исключение — throw lock_exception();
68 Вызывает this->do_wait(*lock.mutex())
```

<a id="sym-1672348"></a>

## boost::interprocess::ipcdetail::posix_condition::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 74 · function

```
void boost::interprocess::ipcdetail::posix_condition::wait(L & lock,Pr pred)
```

AST · строки 74–81

```
76 Если (!lock)
77   Выбрасывает исключение — throw lock_exception();
79 Цикл с условием — while (!pred())
80   Вызывает this->do_wait(*lock.mutex())
```

<a id="sym-1672349"></a>

## boost::interprocess::ipcdetail::posix_condition::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 89 · function

```
bool boost::interprocess::ipcdetail::posix_condition::timed_wait(L & lock,const TimePoint & abs_time)
```

AST · строки 89–99

```
91 Если (!lock)
92   Выбрасывает исключение — throw lock_exception();
94 Если (ipcdetail::is_pos_infinity(abs_time))
95   Вызывает this->wait(lock)
96   Возвращает true
98 Возвращает this->do_timed_wait(abs_time, *lock.mutex())
```

<a id="sym-1672350"></a>

## boost::interprocess::ipcdetail::posix_condition::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 105 · function

```
bool boost::interprocess::ipcdetail::posix_condition::timed_wait(L & lock,const TimePoint & abs_time,Pr pred)
```

AST · строки 105–119

```
107 Если (!lock)
108   Выбрасывает исключение — throw lock_exception();
110 Если (ipcdetail::is_pos_infinity(abs_time))
111   Вызывает this->wait(lock, pred)
112   Возвращает true
114 Цикл с условием — while (!pred())
115   Если (!this->do_timed_wait(abs_time, *lock.mutex()))
116     Возвращает pred()
118 Возвращает true
```

<a id="sym-1672351"></a>

## boost::interprocess::ipcdetail::posix_condition::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 124 · function

```
cv_status boost::interprocess::ipcdetail::posix_condition::wait_until(L & lock,const TimePoint & abs_time)
```

AST · строки 124–125

```
125 Возвращает this->timed_wait(lock, abs_time) ? cv_status::no_timeout : cv_status::timeout
```

<a id="sym-1672352"></a>

## boost::interprocess::ipcdetail::posix_condition::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 130 · function

```
bool boost::interprocess::ipcdetail::posix_condition::wait_until(L & lock,const TimePoint & abs_time,Pr pred)
```

Возвращает результат this->timed_wait с аргументами lock, abs_time, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–131

```
131 Возвращает this->timed_wait(lock, abs_time, pred)
```

<a id="sym-1672353"></a>

## boost::interprocess::ipcdetail::posix_condition::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 134 · function

```
cv_status boost::interprocess::ipcdetail::posix_condition::wait_for(L & lock,const Duration & dur)
```

AST · строки 134–135

```
135 Возвращает this->wait_until(lock, duration_to_ustime(dur)) ? cv_status::no_timeout : cv_status::timeout
```

<a id="sym-1672354"></a>

## boost::interprocess::ipcdetail::posix_condition::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 138 · function

```
bool boost::interprocess::ipcdetail::posix_condition::wait_for(L & lock,const Duration & dur,Pr pred)
```

AST · строки 138–139

```
139 Возвращает this->wait_until(lock, duration_to_ustime(dur), pred)
```

<a id="sym-1672355"></a>

## boost::interprocess::ipcdetail::posix_condition::do_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 141 · prototype

```
void boost::interprocess::ipcdetail::posix_condition::do_wait(posix_mutex & mut)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672361)

<a id="sym-1672356"></a>

## boost::interprocess::ipcdetail::posix_condition::do_timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 144 · prototype

```
bool boost::interprocess::ipcdetail::posix_condition::do_timed_wait(const TimePoint & abs_time,posix_mutex & mut)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672362)

<a id="sym-1672357"></a>

## boost::interprocess::ipcdetail::posix_condition::posix_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 150 · function

```
boost::interprocess::ipcdetail::posix_condition::posix_condition()
```

AST · строки 150–168

```
152 Объявляет — int res;
153 Объявляет — pthread_condattr_t cond_attr;
154 Записывает в res значение pthread_condattr_init(&cond_attr)
155 Если (res != 0)
156   Выбрасывает исключение — throw interprocess_exception("pthread_condattr_init failed");
158 Записывает в res значение pthread_condattr_setpshared(&cond_attr, PTHREAD_PROCESS_SHARED)
159 Если (res != 0)
160   Вызывает pthread_condattr_destroy(&cond_attr)
161   Выбрасывает исключение — throw interprocess_exception(res);
163 Записывает в res значение pthread_cond_init(&m_condition, &cond_attr)
164 Вызывает pthread_condattr_destroy(&cond_attr)
165 Если (res != 0)
166   Выбрасывает исключение — throw interprocess_exception(res);
```

<a id="sym-1672358"></a>

## boost::interprocess::ipcdetail::posix_condition::~posix_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 170 · function

```
boost::interprocess::ipcdetail::posix_condition::~posix_condition()
```

AST · строки 170–175

```
172 Объявляет — int res = 0;
173 Записывает в res значение pthread_cond_destroy(&m_condition)
174 Вызывает BOOST_ASSERT(res == 0)
174 Операция — (void)res
```

<a id="sym-1672359"></a>

## boost::interprocess::ipcdetail::posix_condition::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 177 · function

```
void boost::interprocess::ipcdetail::posix_condition::notify_one()
```

AST · строки 177–182

```
179 Объявляет — int res = 0;
180 Записывает в res значение pthread_cond_signal(&m_condition)
181 Вызывает BOOST_ASSERT(res == 0)
181 Операция — (void)res
```

<a id="sym-1672360"></a>

## boost::interprocess::ipcdetail::posix_condition::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 184 · function

```
void boost::interprocess::ipcdetail::posix_condition::notify_all()
```

AST · строки 184–189

```
186 Объявляет — int res = 0;
187 Записывает в res значение pthread_cond_broadcast(&m_condition)
188 Вызывает BOOST_ASSERT(res == 0)
188 Операция — (void)res
```

<a id="sym-1672361"></a>

## boost::interprocess::ipcdetail::posix_condition::do_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 191 · function

```
void boost::interprocess::ipcdetail::posix_condition::do_wait(posix_mutex & mut)
```

AST · строки 191–197

```
193 Объявляет — pthread_mutex_t* pmutex = &mut.m_mut;
194 Объявляет — int res = 0;
195 Записывает в res значение pthread_cond_wait(&m_condition, pmutex)
196 Вызывает BOOST_ASSERT(res == 0)
196 Операция — (void)res
```

<a id="sym-1672362"></a>

## boost::interprocess::ipcdetail::posix_condition::do_timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/condition.hpp, строка 200 · function

```
bool boost::interprocess::ipcdetail::posix_condition::do_timed_wait(const TimePoint & abs_time,posix_mutex & mut)
```

AST · строки 200–210

```
203 Объявляет — timespec ts = timepoint_to_timespec(abs_time);
204 Объявляет — pthread_mutex_t* pmutex = &mut.m_mut;
205 Объявляет — int res = 0;
206 Записывает в res значение pthread_cond_timedwait(&m_condition, pmutex, &ts)
207 Вызывает BOOST_ASSERT(res == 0 || res == ETIMEDOUT)
209 Возвращает res != ETIMEDOUT
```

<a id="sym-1672363"></a>

## boost::interprocess::ipcdetail::posix_mutex::posix_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/mutex.hpp, строка 64 · prototype

```
boost::interprocess::ipcdetail::posix_mutex::posix_mutex(const posix_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672364"></a>

## boost::interprocess::ipcdetail::posix_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/mutex.hpp, строка 65 · prototype

```
posix_mutex & boost::interprocess::ipcdetail::posix_mutex::operator =(const posix_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672365"></a>

## boost::interprocess::ipcdetail::posix_mutex::posix_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/mutex.hpp, строка 68 · prototype

```
boost::interprocess::ipcdetail::posix_mutex::posix_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672373)

<a id="sym-1672366"></a>

## boost::interprocess::ipcdetail::posix_mutex::~posix_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/mutex.hpp, строка 69 · prototype

```
boost::interprocess::ipcdetail::posix_mutex::~posix_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672374)

<a id="sym-1672367"></a>

## boost::interprocess::ipcdetail::posix_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/mutex.hpp, строка 71 · prototype

```
void boost::interprocess::ipcdetail::posix_mutex::lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672375)

<a id="sym-1672368"></a>

## boost::interprocess::ipcdetail::posix_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/mutex.hpp, строка 72 · prototype

```
bool boost::interprocess::ipcdetail::posix_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672376)

<a id="sym-1672369"></a>

## boost::interprocess::ipcdetail::posix_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/mutex.hpp, строка 73 · prototype

```
bool boost::interprocess::ipcdetail::posix_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672377)

<a id="sym-1672370"></a>

## boost::interprocess::ipcdetail::posix_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/mutex.hpp, строка 75 · function

```
bool boost::interprocess::ipcdetail::posix_mutex::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–76

```
76 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1672371"></a>

## boost::interprocess::ipcdetail::posix_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/mutex.hpp, строка 78 · function

```
bool boost::interprocess::ipcdetail::posix_mutex::try_lock_for(const Duration & dur)
```

AST · строки 78–79

```
79 Возвращает this->timed_lock(duration_to_ustime(dur))
```

<a id="sym-1672372"></a>

## boost::interprocess::ipcdetail::posix_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/mutex.hpp, строка 81 · prototype

```
void boost::interprocess::ipcdetail::posix_mutex::unlock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672378)

<a id="sym-1672373"></a>

## boost::interprocess::ipcdetail::posix_mutex::posix_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/mutex.hpp, строка 89 · function

```
boost::interprocess::ipcdetail::posix_mutex::posix_mutex()
```

AST · строки 89–94

```
91 Объявляет — mutexattr_wrapper mut_attr;
92 Объявляет — mutex_initializer mut(m_mut, mut_attr);
93 Вызывает mut.release()
```

<a id="sym-1672374"></a>

## boost::interprocess::ipcdetail::posix_mutex::~posix_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/mutex.hpp, строка 96 · function

```
boost::interprocess::ipcdetail::posix_mutex::~posix_mutex()
```

AST · строки 96–100

```
98 Объявляет — int res = pthread_mutex_destroy(&m_mut);
99 Вызывает BOOST_ASSERT(res == 0)
99 Операция — (void)res
```

<a id="sym-1672375"></a>

## boost::interprocess::ipcdetail::posix_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/mutex.hpp, строка 102 · function

```
void boost::interprocess::ipcdetail::posix_mutex::lock()
```

AST · строки 102–119

```
104 Объявляет — int res = pthread_mutex_lock(&m_mut);
105 Ветка препроцессора — #ifdef BOOST_INTERPROCESS_POSIX_ROBUST_MUTEXES
106   Если (res == EOWNERDEAD)
111     Вызывает pthread_mutex_unlock(&m_mut)
112     Выбрасывает исключение — throw lock_exception(not_recoverable);
114   Иначе
114     Если (res == ENOTRECOVERABLE)
115       Выбрасывает исключение — throw lock_exception(not_recoverable);
117 Если (res != 0)
118   Выбрасывает исключение — throw lock_exception();
```

<a id="sym-1672376"></a>

## boost::interprocess::ipcdetail::posix_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/mutex.hpp, строка 121 · function

```
bool boost::interprocess::ipcdetail::posix_mutex::try_lock()
```

AST · строки 121–139

```
123 Объявляет — int res = pthread_mutex_trylock(&m_mut);
124 Ветка препроцессора — #ifdef BOOST_INTERPROCESS_POSIX_ROBUST_MUTEXES
125   Если (res == EOWNERDEAD)
130     Вызывает pthread_mutex_unlock(&m_mut)
131     Выбрасывает исключение — throw lock_exception(not_recoverable);
133   Иначе
133     Если (res == ENOTRECOVERABLE)
134       Выбрасывает исключение — throw lock_exception(not_recoverable);
136 Если (!(res == 0 || res == EBUSY))
137   Выбрасывает исключение — throw lock_exception();
138 Возвращает res == 0
```

<a id="sym-1672377"></a>

## boost::interprocess::ipcdetail::posix_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/mutex.hpp, строка 142 · function

```
bool boost::interprocess::ipcdetail::posix_mutex::timed_lock(const TimePoint & abs_time)
```

AST · строки 142–173

```
144 Ветка препроцессора — #ifdef BOOST_INTERPROCESS_POSIX_TIMEOUTS
146   Если (ipcdetail::is_pos_infinity(abs_time))
147     Вызывает this->lock()
148     Возвращает true
150   Объявляет — timespec ts = timepoint_to_timespec(abs_time);
151   Объявляет — int res = pthread_mutex_timedlock(&m_mut, &ts);
152   Ветка препроцессора — #ifdef BOOST_INTERPROCESS_POSIX_ROBUST_MUTEXES
153     Если (res == EOWNERDEAD)
158       Вызывает pthread_mutex_unlock(&m_mut)
159       Выбрасывает исключение — throw lock_exception(not_recoverable);
161     Иначе
161       Если (res == ENOTRECOVERABLE)
162         Выбрасывает исключение — throw lock_exception(not_recoverable);
164   Если (res != 0 && res != ETIMEDOUT)
165     Выбрасывает исключение — throw lock_exception();
166   Возвращает res == 0
168   Ветка препроцессора — #else //BOOST_INTERPROCESS_POSIX_TIMEOUTS
170     Возвращает ipcdetail::try_based_timed_lock(*this, abs_time)
```

<a id="sym-1672378"></a>

## boost::interprocess::ipcdetail::posix_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/mutex.hpp, строка 175 · function

```
void boost::interprocess::ipcdetail::posix_mutex::unlock()
```

AST · строки 175–180

```
177 Объявляет — int res = pthread_mutex_unlock(&m_mut);
178 Операция — (void)res
179 Вызывает BOOST_ASSERT(res == 0)
```

<a id="sym-1672379"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::posix_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 41 · prototype

```
boost::interprocess::ipcdetail::posix_named_mutex::posix_named_mutex()
```

Реализация для этой записи пока не установлена.

<a id="sym-1672380"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::posix_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 42 · prototype

```
boost::interprocess::ipcdetail::posix_named_mutex::posix_named_mutex(const posix_named_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672381"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 43 · prototype

```
posix_named_mutex & boost::interprocess::ipcdetail::posix_named_mutex::operator =(const posix_named_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672382"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::posix_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 48 · prototype

```
boost::interprocess::ipcdetail::posix_named_mutex::posix_named_mutex(create_only_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672394)

<a id="sym-1672383"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::posix_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 50 · prototype

```
boost::interprocess::ipcdetail::posix_named_mutex::posix_named_mutex(open_or_create_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672395)

<a id="sym-1672384"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::posix_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 52 · prototype

```
boost::interprocess::ipcdetail::posix_named_mutex::posix_named_mutex(open_only_t,const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672396)

<a id="sym-1672385"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::~posix_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 54 · prototype

```
boost::interprocess::ipcdetail::posix_named_mutex::~posix_named_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672398)

<a id="sym-1672386"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 56 · prototype

```
void boost::interprocess::ipcdetail::posix_named_mutex::unlock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672400)

<a id="sym-1672387"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 57 · prototype

```
void boost::interprocess::ipcdetail::posix_named_mutex::lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672399)

<a id="sym-1672388"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 58 · prototype

```
bool boost::interprocess::ipcdetail::posix_named_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672401)

<a id="sym-1672389"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 61 · prototype

```
bool boost::interprocess::ipcdetail::posix_named_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672402)

<a id="sym-1672390"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 64 · function

```
bool boost::interprocess::ipcdetail::posix_named_mutex::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–65

```
65 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1672391"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 68 · function

```
bool boost::interprocess::ipcdetail::posix_named_mutex::try_lock_for(const Duration & dur)
```

AST · строки 68–69

```
69 Возвращает this->timed_lock(duration_to_ustime(dur))
```

<a id="sym-1672392"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 71 · prototype

```
bool boost::interprocess::ipcdetail::posix_named_mutex::remove(const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672403)

<a id="sym-1672393"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 76 · prototype

```
void boost::interprocess::ipcdetail::posix_named_mutex::dont_close_on_destruction()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672397)

<a id="sym-1672394"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::posix_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 84 · function

```
boost::interprocess::ipcdetail::posix_named_mutex::posix_named_mutex(create_only_t,const char * name,const permissions & perm)
```

AST · строки 84–86

```
85 Инициализирует — : m_sem(create_only, name, 1, perm)
86 Пустое тело функции.
```

<a id="sym-1672395"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::posix_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 88 · function

```
boost::interprocess::ipcdetail::posix_named_mutex::posix_named_mutex(open_or_create_t,const char * name,const permissions & perm)
```

AST · строки 88–90

```
89 Инициализирует — : m_sem(open_or_create, name, 1, perm)
90 Пустое тело функции.
```

<a id="sym-1672396"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::posix_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 92 · function

```
boost::interprocess::ipcdetail::posix_named_mutex::posix_named_mutex(open_only_t,const char * name)
```

AST · строки 92–94

```
93 Инициализирует — : m_sem(open_only, name)
94 Пустое тело функции.
```

<a id="sym-1672397"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 96 · function

```
void boost::interprocess::ipcdetail::posix_named_mutex::dont_close_on_destruction()
```

Передаёт управление interprocess_tester::dont_close_on_destruction с аргументами m_sem. Сам вызов записан как отдельная инструкция.

AST · строки 96–97

```
97 Вызывает interprocess_tester::dont_close_on_destruction(m_sem)
```

<a id="sym-1672398"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::~posix_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 99 · function

```
boost::interprocess::ipcdetail::posix_named_mutex::~posix_named_mutex()
```

AST · строки 99–100

```
100 Пустое тело функции.
```

<a id="sym-1672399"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 102 · function

```
void boost::interprocess::ipcdetail::posix_named_mutex::lock()
```

Передаёт управление m_sem.wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 102–103

```
103 Вызывает m_sem.wait()
```

<a id="sym-1672400"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 105 · function

```
void boost::interprocess::ipcdetail::posix_named_mutex::unlock()
```

Передаёт управление m_sem.post без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–106

```
106 Вызывает m_sem.post()
```

<a id="sym-1672401"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 108 · function

```
bool boost::interprocess::ipcdetail::posix_named_mutex::try_lock()
```

Возвращает результат m_sem.try_wait без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–109

```
109 Возвращает m_sem.try_wait()
```

<a id="sym-1672402"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 112 · function

```
bool boost::interprocess::ipcdetail::posix_named_mutex::timed_lock(const TimePoint & abs_time)
```

Возвращает результат m_sem.timed_wait с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–113

```
113 Возвращает m_sem.timed_wait(abs_time)
```

<a id="sym-1672403"></a>

## boost::interprocess::ipcdetail::posix_named_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_mutex.hpp, строка 115 · function

```
bool boost::interprocess::ipcdetail::posix_named_mutex::remove(const char * name)
```

Возвращает результат posix_named_semaphore::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–116

```
116 Возвращает posix_named_semaphore::remove(name)
```

<a id="sym-1672404"></a>

## boost::interprocess::ipcdetail::posix_named_semaphore::posix_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_semaphore.hpp, строка 38 · prototype

```
boost::interprocess::ipcdetail::posix_named_semaphore::posix_named_semaphore()
```

Реализация для этой записи пока не установлена.

<a id="sym-1672405"></a>

## boost::interprocess::ipcdetail::posix_named_semaphore::posix_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_semaphore.hpp, строка 39 · prototype

```
boost::interprocess::ipcdetail::posix_named_semaphore::posix_named_semaphore(const posix_named_semaphore &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672406"></a>

## boost::interprocess::ipcdetail::posix_named_semaphore::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_semaphore.hpp, строка 40 · prototype

```
posix_named_semaphore & boost::interprocess::ipcdetail::posix_named_semaphore::operator =(const posix_named_semaphore &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672407"></a>

## boost::interprocess::ipcdetail::posix_named_semaphore::posix_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_semaphore.hpp, строка 43 · function

```
boost::interprocess::ipcdetail::posix_named_semaphore::posix_named_semaphore(create_only_t,const char * name,unsigned int initialCount,const permissions & perm=permissions ())
```

Передаёт управление semaphore_open с аргументами mp_sem, DoCreate, name, initialCount, perm. Сам вызов записан как отдельная инструкция.

AST · строки 43–45

```
45 Вызывает semaphore_open(mp_sem, DoCreate, name, initialCount, perm)
```

<a id="sym-1672408"></a>

## boost::interprocess::ipcdetail::posix_named_semaphore::posix_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_semaphore.hpp, строка 47 · function

```
boost::interprocess::ipcdetail::posix_named_semaphore::posix_named_semaphore(open_or_create_t,const char * name,unsigned int initialCount,const permissions & perm=permissions ())
```

Передаёт управление semaphore_open с аргументами mp_sem, DoOpenOrCreate, name, initialCount, perm. Сам вызов записан как отдельная инструкция.

AST · строки 47–48

```
48 Вызывает semaphore_open(mp_sem, DoOpenOrCreate, name, initialCount, perm)
```

<a id="sym-1672409"></a>

## boost::interprocess::ipcdetail::posix_named_semaphore::posix_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_semaphore.hpp, строка 50 · function

```
boost::interprocess::ipcdetail::posix_named_semaphore::posix_named_semaphore(open_only_t,const char * name)
```

Передаёт управление semaphore_open с аргументами mp_sem, DoOpen, name. Сам вызов записан как отдельная инструкция.

AST · строки 50–51

```
51 Вызывает semaphore_open(mp_sem, DoOpen, name)
```

<a id="sym-1672410"></a>

## boost::interprocess::ipcdetail::posix_named_semaphore::~posix_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_semaphore.hpp, строка 53 · function

```
boost::interprocess::ipcdetail::posix_named_semaphore::~posix_named_semaphore()
```

AST · строки 53–57

```
55 Если (mp_sem != BOOST_INTERPROCESS_POSIX_SEM_FAILED)
56   Вызывает semaphore_close(mp_sem)
```

<a id="sym-1672411"></a>

## boost::interprocess::ipcdetail::posix_named_semaphore::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_semaphore.hpp, строка 59 · function

```
void boost::interprocess::ipcdetail::posix_named_semaphore::post()
```

Передаёт управление semaphore_post с аргументами mp_sem. Сам вызов записан как отдельная инструкция.

AST · строки 59–60

```
60 Вызывает semaphore_post(mp_sem)
```

<a id="sym-1672412"></a>

## boost::interprocess::ipcdetail::posix_named_semaphore::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_semaphore.hpp, строка 62 · function

```
void boost::interprocess::ipcdetail::posix_named_semaphore::wait()
```

Передаёт управление semaphore_wait с аргументами mp_sem. Сам вызов записан как отдельная инструкция.

AST · строки 62–63

```
63 Вызывает semaphore_wait(mp_sem)
```

<a id="sym-1672413"></a>

## boost::interprocess::ipcdetail::posix_named_semaphore::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_semaphore.hpp, строка 65 · function

```
bool boost::interprocess::ipcdetail::posix_named_semaphore::try_wait()
```

Возвращает результат semaphore_try_wait с аргументами mp_sem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–66

```
66 Возвращает semaphore_try_wait(mp_sem)
```

<a id="sym-1672414"></a>

## boost::interprocess::ipcdetail::posix_named_semaphore::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_semaphore.hpp, строка 69 · function

```
bool boost::interprocess::ipcdetail::posix_named_semaphore::timed_wait(const TimePoint & abs_time)
```

Возвращает результат semaphore_timed_wait с аргументами mp_sem, abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–70

```
70 Возвращает semaphore_timed_wait(mp_sem, abs_time)
```

<a id="sym-1672415"></a>

## boost::interprocess::ipcdetail::posix_named_semaphore::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_semaphore.hpp, строка 72 · function

```
bool boost::interprocess::ipcdetail::posix_named_semaphore::remove(const char * name)
```

Возвращает результат semaphore_unlink с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–73

```
73 Возвращает semaphore_unlink(name)
```

<a id="sym-1672416"></a>

## boost::interprocess::ipcdetail::posix_named_semaphore::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/named_semaphore.hpp, строка 77 · function

```
void boost::interprocess::ipcdetail::posix_named_semaphore::dont_close_on_destruction()
```

Выполняет присваивание mp_sem из BOOST_INTERPROCESS_POSIX_SEM_FAILED. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–78

```
78 Записывает в mp_sem значение BOOST_INTERPROCESS_POSIX_SEM_FAILED
```

<a id="sym-1672417"></a>

## boost::interprocess::ipcdetail::mutexattr_wrapper::mutexattr_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 39 · function

```
boost::interprocess::ipcdetail::mutexattr_wrapper::mutexattr_wrapper(bool recursive=false)
```

AST с фрагментами · строки 39–50

```
41 Если (pthread_mutexattr_init(&m_attr)!=0 || pthread_mutexattr_setpshared(&m_attr, PTHREAD_PROCESS_SHARED)!= 0 || (recursive && pthread_mutexattr_settype(&m_attr, PTHREAD_MUTEX_RECURSIVE) != 0 ) #ifdef BOOST_INTERPROCESS_POSIX_ROBUST_MUTEXES || pthread_mutexattr_setrobust(&m_attr, PTHREAD_MUTEX_ROBUST) != 0 #endif )
49   Выбрасывает исключение — throw interprocess_exception("pthread_mutexattr_xxxx failed");
```

<a id="sym-1672418"></a>

## boost::interprocess::ipcdetail::mutexattr_wrapper::~mutexattr_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 53 · function

```
boost::interprocess::ipcdetail::mutexattr_wrapper::~mutexattr_wrapper()
```

Передаёт управление pthread_mutexattr_destroy с аргументами &m_attr. Сам вызов записан как отдельная инструкция.

AST · строки 53–53

```
53 Вызывает pthread_mutexattr_destroy(&m_attr)
```

<a id="sym-1672419"></a>

## boost::interprocess::ipcdetail::mutexattr_wrapper::operator pthread_mutexattr_t&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 56 · function

```
boost::interprocess::ipcdetail::mutexattr_wrapper::operator pthread_mutexattr_t&()
```

Границы Ctags · строки 56–56

```
56 Возвращает m_attr
```

<a id="sym-1672420"></a>

## boost::interprocess::ipcdetail::condattr_wrapper::condattr_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 65 · function

```
boost::interprocess::ipcdetail::condattr_wrapper::condattr_wrapper()
```

AST · строки 65–70

```
67 Если (pthread_condattr_init(&m_attr)!=0 || pthread_condattr_setpshared(&m_attr, PTHREAD_PROCESS_SHARED)!= 0)
69   Выбрасывает исключение — throw interprocess_exception("pthread_condattr_xxxx failed");
```

<a id="sym-1672421"></a>

## boost::interprocess::ipcdetail::condattr_wrapper::~condattr_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 73 · function

```
boost::interprocess::ipcdetail::condattr_wrapper::~condattr_wrapper()
```

Передаёт управление pthread_condattr_destroy с аргументами &m_attr. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает pthread_condattr_destroy(&m_attr)
```

<a id="sym-1672422"></a>

## boost::interprocess::ipcdetail::condattr_wrapper::operator pthread_condattr_t&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 76 · function

```
boost::interprocess::ipcdetail::condattr_wrapper::operator pthread_condattr_t&()
```

Границы Ctags · строки 76–76

```
76 Возвращает m_attr
```

<a id="sym-1672423"></a>

## boost::interprocess::ipcdetail::mutex_initializer::mutex_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 86 · function

```
boost::interprocess::ipcdetail::mutex_initializer::mutex_initializer(pthread_mutex_t & mut,pthread_mutexattr_t & mut_attr)
```

AST · строки 86–91

```
87 Инициализирует — : mp_mut(&mut)
89 Если (pthread_mutex_init(mp_mut, &mut_attr) != 0)
90   Выбрасывает исключение — throw interprocess_exception("pthread_mutex_init failed");
```

<a id="sym-1672424"></a>

## boost::interprocess::ipcdetail::mutex_initializer::~mutex_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 93 · function

```
boost::interprocess::ipcdetail::mutex_initializer::~mutex_initializer()
```

AST · строки 93–93

```
93 Если (mp_mut)
93   Вызывает pthread_mutex_destroy(mp_mut)
```

<a id="sym-1672425"></a>

## boost::interprocess::ipcdetail::mutex_initializer::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 95 · function

```
void boost::interprocess::ipcdetail::mutex_initializer::release()
```

Выполняет присваивание mp_mut из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–95

```
95 Записывает в mp_mut значение 0
```

<a id="sym-1672426"></a>

## boost::interprocess::ipcdetail::condition_initializer::condition_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 105 · function

```
boost::interprocess::ipcdetail::condition_initializer::condition_initializer(pthread_cond_t & cond,pthread_condattr_t & cond_attr)
```

AST · строки 105–110

```
106 Инициализирует — : mp_cond(&cond)
108 Если (pthread_cond_init(mp_cond, &cond_attr)!= 0)
109   Выбрасывает исключение — throw interprocess_exception("pthread_cond_init failed");
```

<a id="sym-1672427"></a>

## boost::interprocess::ipcdetail::condition_initializer::~condition_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 112 · function

```
boost::interprocess::ipcdetail::condition_initializer::~condition_initializer()
```

AST · строки 112–112

```
112 Если (mp_cond)
112   Вызывает pthread_cond_destroy(mp_cond)
```

<a id="sym-1672428"></a>

## boost::interprocess::ipcdetail::condition_initializer::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 114 · function

```
void boost::interprocess::ipcdetail::condition_initializer::release()
```

Выполняет присваивание mp_cond из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–114

```
114 Записывает в mp_cond значение 0
```

<a id="sym-1672429"></a>

## boost::interprocess::ipcdetail::barrierattr_wrapper::barrierattr_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 128 · function

```
boost::interprocess::ipcdetail::barrierattr_wrapper::barrierattr_wrapper()
```

AST · строки 128–133

```
130 Если (pthread_barrierattr_init(&m_attr)!=0 || pthread_barrierattr_setpshared(&m_attr, PTHREAD_PROCESS_SHARED)!= 0)
132   Выбрасывает исключение — throw interprocess_exception("pthread_barrierattr_xxx failed");
```

<a id="sym-1672430"></a>

## boost::interprocess::ipcdetail::barrierattr_wrapper::~barrierattr_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 136 · function

```
boost::interprocess::ipcdetail::barrierattr_wrapper::~barrierattr_wrapper()
```

Передаёт управление pthread_barrierattr_destroy с аргументами &m_attr. Сам вызов записан как отдельная инструкция.

AST · строки 136–136

```
136 Вызывает pthread_barrierattr_destroy(&m_attr)
```

<a id="sym-1672431"></a>

## boost::interprocess::ipcdetail::barrierattr_wrapper::operator pthread_barrierattr_t&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 139 · function

```
boost::interprocess::ipcdetail::barrierattr_wrapper::operator pthread_barrierattr_t&()
```

Границы Ctags · строки 139–139

```
139 Возвращает m_attr
```

<a id="sym-1672432"></a>

## boost::interprocess::ipcdetail::barrier_initializer::barrier_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 149 · function

```
boost::interprocess::ipcdetail::barrier_initializer::barrier_initializer(pthread_barrier_t & mut,pthread_barrierattr_t & mut_attr,unsigned int count)
```

AST · строки 149–156

```
152 Инициализирует — : mp_barrier(&mut)
154 Если (pthread_barrier_init(mp_barrier, &mut_attr, count) != 0)
155   Выбрасывает исключение — throw interprocess_exception("pthread_barrier_init failed");
```

<a id="sym-1672433"></a>

## boost::interprocess::ipcdetail::barrier_initializer::~barrier_initializer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 158 · function

```
boost::interprocess::ipcdetail::barrier_initializer::~barrier_initializer()
```

AST · строки 158–158

```
158 Если (mp_barrier)
158   Вызывает pthread_barrier_destroy(mp_barrier)
```

<a id="sym-1672434"></a>

## boost::interprocess::ipcdetail::barrier_initializer::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/pthread_helpers.hpp, строка 160 · function

```
void boost::interprocess::ipcdetail::barrier_initializer::release()
```

Выполняет присваивание mp_barrier из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–160

```
160 Записывает в mp_barrier значение 0
```

<a id="sym-1672435"></a>

## boost::interprocess::ipcdetail::posix_recursive_mutex::posix_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/recursive_mutex.hpp, строка 59 · prototype

```
boost::interprocess::ipcdetail::posix_recursive_mutex::posix_recursive_mutex(const posix_recursive_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672436"></a>

## boost::interprocess::ipcdetail::posix_recursive_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/recursive_mutex.hpp, строка 60 · prototype

```
posix_recursive_mutex & boost::interprocess::ipcdetail::posix_recursive_mutex::operator =(const posix_recursive_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672437"></a>

## boost::interprocess::ipcdetail::posix_recursive_mutex::posix_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/recursive_mutex.hpp, строка 63 · prototype

```
boost::interprocess::ipcdetail::posix_recursive_mutex::posix_recursive_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672443)

<a id="sym-1672438"></a>

## boost::interprocess::ipcdetail::posix_recursive_mutex::~posix_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/recursive_mutex.hpp, строка 64 · prototype

```
boost::interprocess::ipcdetail::posix_recursive_mutex::~posix_recursive_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672444)

<a id="sym-1672439"></a>

## boost::interprocess::ipcdetail::posix_recursive_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/recursive_mutex.hpp, строка 66 · prototype

```
void boost::interprocess::ipcdetail::posix_recursive_mutex::lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672445)

<a id="sym-1672440"></a>

## boost::interprocess::ipcdetail::posix_recursive_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/recursive_mutex.hpp, строка 67 · prototype

```
bool boost::interprocess::ipcdetail::posix_recursive_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672446)

<a id="sym-1672441"></a>

## boost::interprocess::ipcdetail::posix_recursive_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/recursive_mutex.hpp, строка 68 · prototype

```
bool boost::interprocess::ipcdetail::posix_recursive_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672447)

<a id="sym-1672442"></a>

## boost::interprocess::ipcdetail::posix_recursive_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/recursive_mutex.hpp, строка 69 · prototype

```
void boost::interprocess::ipcdetail::posix_recursive_mutex::unlock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672448)

<a id="sym-1672443"></a>

## boost::interprocess::ipcdetail::posix_recursive_mutex::posix_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/recursive_mutex.hpp, строка 75 · function

```
boost::interprocess::ipcdetail::posix_recursive_mutex::posix_recursive_mutex()
```

AST · строки 75–80

```
77 Объявляет — mutexattr_wrapper mut_attr(true);
78 Объявляет — mutex_initializer mut(m_mut, mut_attr);
79 Вызывает mut.release()
```

<a id="sym-1672444"></a>

## boost::interprocess::ipcdetail::posix_recursive_mutex::~posix_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/recursive_mutex.hpp, строка 82 · function

```
boost::interprocess::ipcdetail::posix_recursive_mutex::~posix_recursive_mutex()
```

AST · строки 82–86

```
84 Объявляет — int res = pthread_mutex_destroy(&m_mut);
85 Вызывает BOOST_ASSERT(res == 0)
85 Операция — (void)res
```

<a id="sym-1672445"></a>

## boost::interprocess::ipcdetail::posix_recursive_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/recursive_mutex.hpp, строка 88 · function

```
void boost::interprocess::ipcdetail::posix_recursive_mutex::lock()
```

AST · строки 88–105

```
90 Объявляет — int res = pthread_mutex_lock(&m_mut);
91 Ветка препроцессора — #ifdef BOOST_INTERPROCESS_POSIX_ROBUST_MUTEXES
92   Если (res == EOWNERDEAD)
97     Вызывает pthread_mutex_unlock(&m_mut)
98     Выбрасывает исключение — throw lock_exception(not_recoverable);
100   Иначе
100     Если (res == ENOTRECOVERABLE)
101       Выбрасывает исключение — throw lock_exception(not_recoverable);
103 Если (res != 0)
104   Выбрасывает исключение — throw lock_exception();
```

<a id="sym-1672446"></a>

## boost::interprocess::ipcdetail::posix_recursive_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/recursive_mutex.hpp, строка 107 · function

```
bool boost::interprocess::ipcdetail::posix_recursive_mutex::try_lock()
```

AST · строки 107–125

```
109 Объявляет — int res = pthread_mutex_trylock(&m_mut);
110 Ветка препроцессора — #ifdef BOOST_INTERPROCESS_POSIX_ROBUST_MUTEXES
111   Если (res == EOWNERDEAD)
116     Вызывает pthread_mutex_unlock(&m_mut)
117     Выбрасывает исключение — throw lock_exception(not_recoverable);
119   Иначе
119     Если (res == ENOTRECOVERABLE)
120       Выбрасывает исключение — throw lock_exception(not_recoverable);
122 Если (!(res == 0 || res == EBUSY))
123   Выбрасывает исключение — throw lock_exception();
124 Возвращает (res == 0)
```

<a id="sym-1672447"></a>

## boost::interprocess::ipcdetail::posix_recursive_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/recursive_mutex.hpp, строка 128 · function

```
bool boost::interprocess::ipcdetail::posix_recursive_mutex::timed_lock(const TimePoint & abs_time)
```

AST · строки 128–160

```
130 Ветка препроцессора — #ifdef BOOST_INTERPROCESS_POSIX_TIMEOUTS
132   Если (ipcdetail::is_pos_infinity(abs_time))
133     Вызывает this->lock()
134     Возвращает true
137   Объявляет — timespec ts = timepoint_to_timespec(abs_time);
138   Объявляет — int res = pthread_mutex_timedlock(&m_mut, &ts);
139   Ветка препроцессора — #ifdef BOOST_INTERPROCESS_POSIX_ROBUST_MUTEXES
140     Если (res == EOWNERDEAD)
145       Вызывает pthread_mutex_unlock(&m_mut)
146       Выбрасывает исключение — throw lock_exception(not_recoverable);
148     Иначе
148       Если (res == ENOTRECOVERABLE)
149         Выбрасывает исключение — throw lock_exception(not_recoverable);
151   Если (res != 0 && res != ETIMEDOUT)
152     Выбрасывает исключение — throw lock_exception();
153   Возвращает res == 0
155   Ветка препроцессора — #else //BOOST_INTERPROCESS_POSIX_TIMEOUTS
157     Возвращает ipcdetail::try_based_timed_lock(*this, abs_time)
```

<a id="sym-1672448"></a>

## boost::interprocess::ipcdetail::posix_recursive_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/recursive_mutex.hpp, строка 162 · function

```
void boost::interprocess::ipcdetail::posix_recursive_mutex::unlock()
```

AST · строки 162–167

```
164 Объявляет — int res = 0;
165 Записывает в res значение pthread_mutex_unlock(&m_mut)
166 Вызывает BOOST_ASSERT(res == 0)
166 Операция — (void)res
```

<a id="sym-1672449"></a>

## boost::interprocess::ipcdetail::posix_semaphore::posix_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore.hpp, строка 33 · prototype

```
boost::interprocess::ipcdetail::posix_semaphore::posix_semaphore()
```

Реализация для этой записи пока не установлена.

<a id="sym-1672450"></a>

## boost::interprocess::ipcdetail::posix_semaphore::posix_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore.hpp, строка 34 · prototype

```
boost::interprocess::ipcdetail::posix_semaphore::posix_semaphore(const posix_semaphore &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672451"></a>

## boost::interprocess::ipcdetail::posix_semaphore::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore.hpp, строка 35 · prototype

```
posix_semaphore & boost::interprocess::ipcdetail::posix_semaphore::operator =(const posix_semaphore &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672452"></a>

## boost::interprocess::ipcdetail::posix_semaphore::posix_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore.hpp, строка 38 · function

```
boost::interprocess::ipcdetail::posix_semaphore::posix_semaphore(unsigned int initialCount)
```

Передаёт управление semaphore_init с аргументами &m_sem, initialCount. Сам вызов записан как отдельная инструкция.

AST · строки 38–39

```
39 Вызывает semaphore_init(&m_sem, initialCount)
```

<a id="sym-1672453"></a>

## boost::interprocess::ipcdetail::posix_semaphore::~posix_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore.hpp, строка 41 · function

```
boost::interprocess::ipcdetail::posix_semaphore::~posix_semaphore()
```

Передаёт управление semaphore_destroy с аргументами &m_sem. Сам вызов записан как отдельная инструкция.

AST · строки 41–42

```
42 Вызывает semaphore_destroy(&m_sem)
```

<a id="sym-1672454"></a>

## boost::interprocess::ipcdetail::posix_semaphore::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore.hpp, строка 44 · function

```
void boost::interprocess::ipcdetail::posix_semaphore::post()
```

Передаёт управление semaphore_post с аргументами &m_sem. Сам вызов записан как отдельная инструкция.

AST · строки 44–45

```
45 Вызывает semaphore_post(&m_sem)
```

<a id="sym-1672455"></a>

## boost::interprocess::ipcdetail::posix_semaphore::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore.hpp, строка 47 · function

```
void boost::interprocess::ipcdetail::posix_semaphore::wait()
```

Передаёт управление semaphore_wait с аргументами &m_sem. Сам вызов записан как отдельная инструкция.

AST · строки 47–48

```
48 Вызывает semaphore_wait(&m_sem)
```

<a id="sym-1672456"></a>

## boost::interprocess::ipcdetail::posix_semaphore::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore.hpp, строка 50 · function

```
bool boost::interprocess::ipcdetail::posix_semaphore::try_wait()
```

Возвращает результат semaphore_try_wait с аргументами &m_sem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–51

```
51 Возвращает semaphore_try_wait(&m_sem)
```

<a id="sym-1672457"></a>

## boost::interprocess::ipcdetail::posix_semaphore::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore.hpp, строка 54 · function

```
bool boost::interprocess::ipcdetail::posix_semaphore::timed_wait(const TimePoint & abs_time)
```

Возвращает результат semaphore_timed_wait с аргументами &m_sem, abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–55

```
55 Возвращает semaphore_timed_wait(&m_sem, abs_time)
```

<a id="sym-1672458"></a>

## boost::interprocess::ipcdetail::semaphore_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore_wrapper.hpp, строка 56 · function

```
bool boost::interprocess::ipcdetail::semaphore_open(sem_t * & handle,create_enum_t type,const char * origname,unsigned int count=0,const permissions & perm=permissions ())
```

AST с фрагментами · строки 56–117

```
60 Объявляет — std::string name;
61 Ветка препроцессора — #ifndef BOOST_INTERPROCESS_FILESYSTEM_BASED_POSIX_SEMAPHORES
62   Вызывает add_leading_slash(origname, name)
63   Ветка препроцессора — #else
64     Вызывает create_shared_dir_cleaning_old_and_get_filepath(origname, name)
68 Объявляет — int oflag = 0;
69 Выбор ветви — switch(type)
70   Ветка DoOpen
73     Записывает в handle значение BOOST_INTERPROCESS_EINTR_RETRY(sem_t*, BOOST_INTERPROCESS_POSIX_SEM_FAILED, ::sem_open(name.c_str(), oflag))
75     Выходит из ближайшего цикла или switch — break;
76   Ветка DoOpenOrCreate
77   Ветка DoCreate
79     Цикл с условием — while(1)
80       Записывает в oflag значение (O_CREAT | O_EXCL)
81       Записывает в handle значение BOOST_INTERPROCESS_EINTR_RETRY ( sem_t*, BOOST_INTERPROCESS_POSIX_SEM_FAILED , ::sem_open(name.c_str(), oflag, perm.get_permissions(), count))
84       Если (handle != BOOST_INTERPROCESS_POSIX_SEM_FAILED)
87         Выходит из ближайшего цикла или switch — break;
89       Иначе
89         Если (errno == EEXIST && type == DoOpenOrCreate)
90           Записывает в oflag значение 0
91           Если ( (handle = BOOST_INTERPROCESS_EINTR_RETRY (sem_t*, BOOST_INTERPROCESS_POSIX_SEM_FAILED, ::sem_open(name.c_str(), oflag))) != BOOST_INTERPROCESS_POSIX_SEM_FAILED || (errno != ENOENT) )
95             Выходит из ближайшего цикла или switch — break;
98         Иначе
99           Выходит из ближайшего цикла или switch — break;
103     Выходит из ближайшего цикла или switch — break;
104   Ветка default
106     Объявляет — error_info err(other_error);
107     Выбрасывает исключение — throw interprocess_exception(err);
112 Если (handle == BOOST_INTERPROCESS_POSIX_SEM_FAILED)
113   Выбрасывает исключение — throw interprocess_exception(error_info(errno));
116 Возвращает true
```

<a id="sym-1672459"></a>

## boost::interprocess::ipcdetail::semaphore_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore_wrapper.hpp, строка 119 · function

```
void boost::interprocess::ipcdetail::semaphore_close(sem_t * handle)
```

AST · строки 119–129

```
121 Объявляет — int ret = sem_close(handle);
122 Ветка препроцессора — #ifdef __CYGWIN__
124   Если (ret == -1 && errno == EINVAL)
125     Записывает в ret значение 0
127 Вызывает BOOST_ASSERT(ret == 0)
128 Операция — (void)ret
```

<a id="sym-1672460"></a>

## boost::interprocess::ipcdetail::semaphore_unlink

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore_wrapper.hpp, строка 131 · function

```
bool boost::interprocess::ipcdetail::semaphore_unlink(const char * semname)
```

AST с фрагментами · строки 131–145

```
133 Фрагмент с неоднозначным синтаксисом — BOOST_INTERPROCESS_TRY{ std::string sem_str;
135 Ветка препроцессора — #ifndef BOOST_INTERPROCESS_FILESYSTEM_BASED_POSIX_SEMAPHORES
136   Вызывает add_leading_slash(semname, sem_str)
137   Ветка препроцессора — #else
138     Вызывает shared_filepath(semname, sem_str)
140 Возвращает 0 == sem_unlink(sem_str.c_str())
```

<a id="sym-1672461"></a>

## boost::interprocess::ipcdetail::semaphore_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore_wrapper.hpp, строка 151 · function

```
void boost::interprocess::ipcdetail::semaphore_init(sem_t * handle,unsigned int initialCount)
```

AST · строки 151–161

```
153 Объявляет — int ret = sem_init(handle, 1, initialCount);
157 Если (ret == -1)
158   Объявляет — error_info err = system_error_code();
159   Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1672462"></a>

## boost::interprocess::ipcdetail::semaphore_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore_wrapper.hpp, строка 163 · function

```
void boost::interprocess::ipcdetail::semaphore_destroy(sem_t * handle)
```

AST · строки 163–169

```
165 Объявляет — int ret = sem_destroy(handle);
166 Если (ret != 0)
167   Вызывает BOOST_ASSERT(0)
```

<a id="sym-1672463"></a>

## boost::interprocess::ipcdetail::semaphore_post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore_wrapper.hpp, строка 173 · function

```
void boost::interprocess::ipcdetail::semaphore_post(sem_t * handle)
```

AST · строки 173–180

```
175 Объявляет — int ret = sem_post(handle);
176 Если (ret != 0)
177   Объявляет — error_info err = system_error_code();
178   Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1672464"></a>

## boost::interprocess::ipcdetail::semaphore_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore_wrapper.hpp, строка 182 · function

```
void boost::interprocess::ipcdetail::semaphore_wait(sem_t * handle)
```

AST с фрагментами · строки 182–189

```
184 Объявляет — int ret = BOOST_INTERPROCESS_EINTR_RETRY(int, -1, sem_wait(handle));
185 Если (ret != 0)
186   Объявляет — error_info err = system_error_code();
187   Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1672465"></a>

## boost::interprocess::ipcdetail::semaphore_try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore_wrapper.hpp, строка 191 · function

```
bool boost::interprocess::ipcdetail::semaphore_try_wait(sem_t * handle)
```

AST с фрагментами · строки 191–201

```
193 Объявляет — int res = BOOST_INTERPROCESS_EINTR_RETRY(int, -1, sem_trywait(handle));
194 Если (res == 0)
195   Возвращает true
196 Если (system_error_code() == EAGAIN)
197   Возвращает false
199 Объявляет — error_info err = system_error_code();
200 Выбрасывает исключение — throw interprocess_exception(err);
```

<a id="sym-1672466"></a>

## boost::interprocess::ipcdetail::semaphore_wrapper_try_wrapper::semaphore_wrapper_try_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore_wrapper.hpp, строка 207 · function

```
boost::interprocess::ipcdetail::semaphore_wrapper_try_wrapper::semaphore_wrapper_try_wrapper(sem_t * handle)
```

AST · строки 207–209

```
208 Инициализирует — : m_handle(handle)
209 Пустое тело функции.
```

<a id="sym-1672467"></a>

## boost::interprocess::ipcdetail::semaphore_wrapper_try_wrapper::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore_wrapper.hpp, строка 211 · function

```
void boost::interprocess::ipcdetail::semaphore_wrapper_try_wrapper::wait()
```

Передаёт управление semaphore_wait с аргументами m_handle. Сам вызов записан как отдельная инструкция.

AST · строки 211–212

```
212 Вызывает semaphore_wait(m_handle)
```

<a id="sym-1672468"></a>

## boost::interprocess::ipcdetail::semaphore_wrapper_try_wrapper::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore_wrapper.hpp, строка 214 · function

```
bool boost::interprocess::ipcdetail::semaphore_wrapper_try_wrapper::try_wait()
```

Возвращает результат semaphore_try_wait с аргументами m_handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–215

```
215 Возвращает semaphore_try_wait(m_handle)
```

<a id="sym-1672469"></a>

## boost::interprocess::ipcdetail::semaphore_timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/semaphore_wrapper.hpp, строка 224 · function

```
bool boost::interprocess::ipcdetail::semaphore_timed_wait(sem_t * handle,const TimePoint & abs_time)
```

AST с фрагментами · строки 224–256

```
226 Ветка препроцессора — #ifdef BOOST_INTERPROCESS_POSIX_TIMEOUTS
228   Если (ipcdetail::is_pos_infinity(abs_time))
229     Вызывает semaphore_wait(handle)
230     Возвращает true
233   Объявляет — timespec tspec = timepoint_to_timespec(abs_time);
234   Цикл — for (;;)
235     Объявляет — int res = BOOST_INTERPROCESS_EINTR_RETRY(int, -1, sem_timedwait(handle, &tspec));
236     Если (res == 0)
237       Возвращает true
238     Если (res > 0)
240       Записывает в errno значение res
242     Если (system_error_code() == ETIMEDOUT)
243       Возвращает false
245     Объявляет — error_info err = system_error_code();
246     Выбрасывает исключение — throw interprocess_exception(err);
248   Возвращает false
249   Ветка препроцессора — #else //#ifdef BOOST_INTERPROCESS_POSIX_TIMEOUTS
251     Объявляет — semaphore_wrapper_try_wrapper swtw(handle);
252     Объявляет — ipcdetail::lock_to_wait<semaphore_wrapper_try_wrapper> lw(swtw);
253     Возвращает ipcdetail::try_based_timed_lock(lw, abs_time)
```

<a id="sym-1672470"></a>

## boost::interprocess::ipcdetail::timepoint_to_timespec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/timepoint_to_timespec.hpp, строка 33 · function

```
timespec boost::interprocess::ipcdetail::timepoint_to_timespec(const TimePoint & tm,typename enable_if_ptime<TimePoint>::type * =0)
```

AST · строки 33–48

```
36 Операция — typedef typename TimePoint::date_type date_type;
37 Операция — typedef typename TimePoint::time_duration_type time_duration_type;
39 Объявляет — const TimePoint epoch(date_type(1970,1,1));
42 Объявляет — time_duration_type duration = (tm <= epoch) ? time_duration_type(epoch - epoch) : time_duration_type(tm - epoch);
44 Объявляет — timespec ts;
45 Записывает в ts.tv_sec значение static_cast<time_t>(duration.total_seconds())
46 Записывает в ts.tv_nsec значение static_cast<long>(duration.total_nanoseconds() % 1000000000)
47 Возвращает ts
```

<a id="sym-1672471"></a>

## boost::interprocess::ipcdetail::timepoint_to_timespec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/timepoint_to_timespec.hpp, строка 50 · function

```
timespec boost::interprocess::ipcdetail::timepoint_to_timespec(const ustime & tm)
```

AST · строки 50–57

```
52 Объявляет — timespec ts;
53 Объявляет — const boost::uint64_t micros = tm.get_microsecs();
54 Записывает в ts.tv_sec значение static_cast<time_t>(micros /1000000u)
55 Записывает в ts.tv_nsec значение static_cast<long>((micros%1000000u)*1000u)
56 Возвращает ts
```

<a id="sym-1672472"></a>

## boost::interprocess::ipcdetail::timepoint_to_timespec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/posix/timepoint_to_timespec.hpp, строка 60 · function

```
timespec boost::interprocess::ipcdetail::timepoint_to_timespec(const TimePoint & tm,typename enable_if_time_point<TimePoint>::type * =0)
```

AST с фрагментами · строки 60–83

```
63 Операция — typedef typename TimePoint::duration duration_t;
64 Объявляет — duration_t d(tm.time_since_epoch());
66 Объявляет — timespec ts;
67 Объявляет — const typename duration_t::rep cnt = d.count();
69 Вызывает BOOST_IF_CONSTEXPR(duration_t::period::num == 1 && duration_t::period::den == 1000000000)
72 Записывает в ts.tv_sec значение static_cast<time_t>(cnt /duration_t::period::den)
73 Записывает в ts.tv_nsec значение static_cast<long>(cnt%duration_t::period::den)
75 Операция — else { const double factor = double(duration_t::period::num)/double(duration_t::period::den)
78 Объявляет — const double res = double(cnt)*factor;
79 Записывает в ts.tv_sec значение static_cast<time_t>(res)
80 Записывает в ts.tv_nsec значение static_cast<long>(1000000000.0*(res - double(ts.tv_sec)))
```

<a id="sym-1672473"></a>

## boost::interprocess::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 69 · function

```
boost::interprocess::scoped_lock::scoped_lock()
```

Границы Ctags · строки 69–71

```
71 Пустое тело функции.
```

<a id="sym-1672474"></a>

## boost::interprocess::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 78 · function

```
boost::interprocess::scoped_lock::scoped_lock(mutex_type & m)
```

AST · строки 78–80

```
79 Инициализирует — : mp_mutex(&m), m_locked(false)
80 Вызывает mp_mutex->lock()
80 Записывает в m_locked значение true
```

<a id="sym-1672475"></a>

## boost::interprocess::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 85 · function

```
boost::interprocess::scoped_lock::scoped_lock(mutex_type & m,defer_lock_type)
```

AST · строки 85–87

```
86 Инициализирует — : mp_mutex(&m), m_locked(false)
87 Пустое тело функции.
```

<a id="sym-1672476"></a>

## boost::interprocess::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 92 · function

```
boost::interprocess::scoped_lock::scoped_lock(mutex_type & m,accept_ownership_type)
```

AST · строки 92–94

```
93 Инициализирует — : mp_mutex(&m), m_locked(true)
94 Пустое тело функции.
```

<a id="sym-1672477"></a>

## boost::interprocess::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 104 · function

```
boost::interprocess::scoped_lock::scoped_lock(mutex_type & m,try_to_lock_type)
```

AST · строки 104–106

```
105 Инициализирует — : mp_mutex(&m), m_locked(mp_mutex->try_lock())
106 Пустое тело функции.
```

<a id="sym-1672478"></a>

## boost::interprocess::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 117 · function

```
boost::interprocess::scoped_lock::scoped_lock(mutex_type & m,const TimePoint & abs_time)
```

AST · строки 117–119

```
118 Инициализирует — : mp_mutex(&m), m_locked(mp_mutex->timed_lock(abs_time))
119 Пустое тело функции.
```

<a id="sym-1672479"></a>

## boost::interprocess::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 131 · function

```
boost::interprocess::scoped_lock::scoped_lock(BOOST_RV_REF (scoped_lock)scop)
```

Границы Ctags · строки 131–133

```
133 Записывает в mp_mutex значение scop.release()
```

<a id="sym-1672480"></a>

## boost::interprocess::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 148 · function

```
boost::interprocess::scoped_lock::scoped_lock(BOOST_RV_REF (upgradable_lock<T>)upgr,typename ipcdetail::enable_if<ipcdetail::is_same<T,Mutex>>::type * =0)
```

AST · строки 148–158

```
150 Инициализирует — : mp_mutex(0), m_locked(false)
152 Объявляет — upgradable_lock<mutex_type> &u_lock = upgr;
153 Если (u_lock.owns())
154   Вызывает u_lock.mutex()->unlock_upgradable_and_lock()
155   Записывает в m_locked значение true
157 Записывает в mp_mutex значение u_lock.release()
```

<a id="sym-1672481"></a>

## boost::interprocess::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 176 · function

```
boost::interprocess::scoped_lock::scoped_lock(BOOST_RV_REF (upgradable_lock<T>)upgr,try_to_lock_type,typename ipcdetail::enable_if<ipcdetail::is_same<T,Mutex>>::type * =0)
```

Границы Ctags · строки 176–189

```
180 Объявляет — upgradable_lock<mutex_type> &u_lock = upgr;
181 Если (u_lock.owns())
182   Если ((m_locked = u_lock.mutex()->try_unlock_upgradable_and_lock()) == true)
183     Записывает в mp_mutex значение u_lock.release()
186 Иначе
187   Вызывает u_lock.release()
```

<a id="sym-1672482"></a>

## boost::interprocess::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 206 · function

```
boost::interprocess::scoped_lock::scoped_lock(BOOST_RV_REF (upgradable_lock<T>)upgr,const TimePoint & abs_time,typename ipcdetail::enable_if<ipcdetail::is_same<T,Mutex>>::type * =0)
```

Границы Ctags · строки 206–219

```
210 Объявляет — upgradable_lock<mutex_type> &u_lock = upgr;
211 Если (u_lock.owns())
212   Если ((m_locked = u_lock.mutex()->timed_unlock_upgradable_and_lock(abs_time)) == true)
213     Записывает в mp_mutex значение u_lock.release()
216 Иначе
217   Вызывает u_lock.release()
```

<a id="sym-1672483"></a>

## boost::interprocess::scoped_lock::scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 237 · function

```
boost::interprocess::scoped_lock::scoped_lock(BOOST_RV_REF (sharable_lock<T>)shar,try_to_lock_type,typename ipcdetail::enable_if<ipcdetail::is_same<T,Mutex>>::type * =0)
```

Границы Ctags · строки 237–250

```
241 Объявляет — sharable_lock<mutex_type> &s_lock = shar;
242 Если (s_lock.owns())
243   Если ((m_locked = s_lock.mutex()->try_unlock_sharable_and_lock()) == true)
244     Записывает в mp_mutex значение s_lock.release()
247 Иначе
248   Вызывает s_lock.release()
```

<a id="sym-1672484"></a>

## boost::interprocess::scoped_lock::~scoped_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 254 · function

```
boost::interprocess::scoped_lock::~scoped_lock()
```

AST с фрагментами · строки 254–258

```
256 Операция — BOOST_INTERPROCESS_TRY{ if(m_locked && mp_mutex) mp_mutex->unlock()
```

<a id="sym-1672485"></a>

## boost::interprocess::scoped_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 266 · function

```
scoped_lock & boost::interprocess::scoped_lock::operator =(BOOST_RV_REF (scoped_lock)scop)
```

Границы Ctags · строки 266–273

```
268 Если (this->owns())
269   Вызывает this->unlock()
270 Записывает в m_locked значение scop.owns()
271 Записывает в mp_mutex значение scop.release()
272 Возвращает *this
```

<a id="sym-1672486"></a>

## boost::interprocess::scoped_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 280 · function

```
void boost::interprocess::scoped_lock::lock()
```

AST · строки 280–286

```
282 Если (!mp_mutex || m_locked)
283   Выбрасывает исключение — throw lock_exception();
284 Вызывает mp_mutex->lock()
285 Записывает в m_locked значение true
```

<a id="sym-1672487"></a>

## boost::interprocess::scoped_lock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 295 · function

```
bool boost::interprocess::scoped_lock::try_lock()
```

AST · строки 295–301

```
297 Если (!mp_mutex || m_locked)
298   Выбрасывает исключение — throw lock_exception();
299 Записывает в m_locked значение mp_mutex->try_lock()
300 Возвращает m_locked
```

<a id="sym-1672488"></a>

## boost::interprocess::scoped_lock::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 311 · function

```
bool boost::interprocess::scoped_lock::timed_lock(const TimePoint & abs_time)
```

AST · строки 311–317

```
313 Если (!mp_mutex || m_locked)
314   Выбрасывает исключение — throw lock_exception();
315 Записывает в m_locked значение mp_mutex->timed_lock(abs_time)
316 Возвращает m_locked
```

<a id="sym-1672489"></a>

## boost::interprocess::scoped_lock::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 327 · function

```
bool boost::interprocess::scoped_lock::try_lock_until(const TimePoint & abs_time)
```

AST · строки 327–333

```
329 Если (!mp_mutex || m_locked)
330   Выбрасывает исключение — throw lock_exception();
331 Записывает в m_locked значение mp_mutex->try_lock_until(abs_time)
332 Возвращает m_locked
```

<a id="sym-1672490"></a>

## boost::interprocess::scoped_lock::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 343 · function

```
bool boost::interprocess::scoped_lock::try_lock_for(const Duration & dur)
```

AST · строки 343–349

```
345 Если (!mp_mutex || m_locked)
346   Выбрасывает исключение — throw lock_exception();
347 Записывает в m_locked значение mp_mutex->try_lock_for(dur)
348 Возвращает m_locked
```

<a id="sym-1672491"></a>

## boost::interprocess::scoped_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 356 · function

```
void boost::interprocess::scoped_lock::unlock()
```

AST · строки 356–362

```
358 Если (!mp_mutex || !m_locked)
359   Выбрасывает исключение — throw lock_exception();
360 Вызывает mp_mutex->unlock()
361 Записывает в m_locked значение false
```

<a id="sym-1672492"></a>

## boost::interprocess::scoped_lock::owns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 366 · function

```
bool boost::interprocess::scoped_lock::owns() const
```

Границы Ctags · строки 366–367

```
367 Возвращает m_locked && mp_mutex
```

<a id="sym-1672493"></a>

## boost::interprocess::scoped_lock::operator unspecified_bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 371 · function

```
boost::interprocess::scoped_lock::operator unspecified_bool_type() const
```

Границы Ctags · строки 371–372

```
372 Возвращает m_locked? &this_type::m_locked : 0
```

<a id="sym-1672494"></a>

## boost::interprocess::scoped_lock::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 376 · function

```
mutex_type * boost::interprocess::scoped_lock::mutex() const
```

Границы Ctags · строки 376–377

```
377 Возвращает mp_mutex
```

<a id="sym-1672495"></a>

## boost::interprocess::scoped_lock::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 382 · function

```
mutex_type * boost::interprocess::scoped_lock::release()
```

Границы Ctags · строки 382–388

```
384 Объявляет — mutex_type *mut = mp_mutex;
385 Записывает в mp_mutex значение 0
386 Записывает в m_locked значение false
387 Возвращает mut
```

<a id="sym-1672496"></a>

## boost::interprocess::scoped_lock::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/scoped_lock.hpp, строка 392 · function

```
void boost::interprocess::scoped_lock::swap(scoped_lock<mutex_type> & other)
```

AST · строки 392–396

```
394 Вызывает (simple_swap)(mp_mutex, other.mp_mutex)
395 Вызывает (simple_swap)(m_locked, other.m_locked)
```

<a id="sym-1672497"></a>

## boost::interprocess::sharable_lock::sharable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 61 · prototype

```
boost::interprocess::sharable_lock::sharable_lock(scoped_lock<mutex_type> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672498"></a>

## boost::interprocess::sharable_lock::sharable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 69 · function

```
boost::interprocess::sharable_lock::sharable_lock()
```

Границы Ctags · строки 69–71

```
71 Пустое тело функции.
```

<a id="sym-1672499"></a>

## boost::interprocess::sharable_lock::sharable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 81 · function

```
boost::interprocess::sharable_lock::sharable_lock(mutex_type & m)
```

AST · строки 81–83

```
82 Инициализирует — : mp_mutex(&m), m_locked(false)
83 Вызывает mp_mutex->lock_sharable()
83 Записывает в m_locked значение true
```

<a id="sym-1672500"></a>

## boost::interprocess::sharable_lock::sharable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 88 · function

```
boost::interprocess::sharable_lock::sharable_lock(mutex_type & m,defer_lock_type)
```

AST · строки 88–90

```
89 Инициализирует — : mp_mutex(&m), m_locked(false)
90 Пустое тело функции.
```

<a id="sym-1672501"></a>

## boost::interprocess::sharable_lock::sharable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 95 · function

```
boost::interprocess::sharable_lock::sharable_lock(mutex_type & m,accept_ownership_type)
```

AST · строки 95–97

```
96 Инициализирует — : mp_mutex(&m), m_locked(true)
97 Пустое тело функции.
```

<a id="sym-1672502"></a>

## boost::interprocess::sharable_lock::sharable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 107 · function

```
boost::interprocess::sharable_lock::sharable_lock(mutex_type & m,try_to_lock_type)
```

AST · строки 107–109

```
108 Инициализирует — : mp_mutex(&m), m_locked(false)
109 Записывает в m_locked значение mp_mutex->try_lock_sharable()
```

<a id="sym-1672503"></a>

## boost::interprocess::sharable_lock::sharable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 120 · function

```
boost::interprocess::sharable_lock::sharable_lock(mutex_type & m,const TimePoint & abs_time)
```

AST · строки 120–122

```
121 Инициализирует — : mp_mutex(&m), m_locked(false)
122 Записывает в m_locked значение mp_mutex->timed_lock_sharable(abs_time)
```

<a id="sym-1672504"></a>

## boost::interprocess::sharable_lock::sharable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 132 · function

```
boost::interprocess::sharable_lock::sharable_lock(BOOST_RV_REF (sharable_lock<mutex_type>)upgr)
```

Границы Ctags · строки 132–134

```
134 Записывает в mp_mutex значение upgr.release()
```

<a id="sym-1672505"></a>

## boost::interprocess::sharable_lock::sharable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 146 · function

```
boost::interprocess::sharable_lock::sharable_lock(BOOST_RV_REF (upgradable_lock<T>)upgr,typename ipcdetail::enable_if<ipcdetail::is_same<T,SharableMutex>>::type * =0)
```

Границы Ctags · строки 146–156

```
150 Объявляет — upgradable_lock<mutex_type> &u_lock = upgr;
151 Если (u_lock.owns())
152   Вызывает u_lock.mutex()->unlock_upgradable_and_lock_sharable()
153   Записывает в m_locked значение true
155 Записывает в mp_mutex значение u_lock.release()
```

<a id="sym-1672506"></a>

## boost::interprocess::sharable_lock::sharable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 169 · function

```
boost::interprocess::sharable_lock::sharable_lock(BOOST_RV_REF (scoped_lock<T>)scop,typename ipcdetail::enable_if<ipcdetail::is_same<T,SharableMutex>>::type * =0)
```

Границы Ctags · строки 169–179

```
173 Объявляет — scoped_lock<mutex_type> &e_lock = scop;
174 Если (e_lock.owns())
175   Вызывает e_lock.mutex()->unlock_and_lock_sharable()
176   Записывает в m_locked значение true
178 Записывает в mp_mutex значение e_lock.release()
```

<a id="sym-1672507"></a>

## boost::interprocess::sharable_lock::~sharable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 183 · function

```
boost::interprocess::sharable_lock::~sharable_lock()
```

AST с фрагментами · строки 183–189

```
185 Операция — BOOST_INTERPROCESS_TRY{ if(m_locked && mp_mutex) mp_mutex->unlock_sharable()
```

<a id="sym-1672508"></a>

## boost::interprocess::sharable_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 196 · function

```
sharable_lock & boost::interprocess::sharable_lock::operator =(BOOST_RV_REF (sharable_lock<mutex_type>)upgr)
```

Границы Ctags · строки 196–203

```
198 Если (this->owns())
199   Вызывает this->unlock()
200 Записывает в m_locked значение upgr.owns()
201 Записывает в mp_mutex значение upgr.release()
202 Возвращает *this
```

<a id="sym-1672509"></a>

## boost::interprocess::sharable_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 210 · function

```
void boost::interprocess::sharable_lock::lock()
```

AST · строки 210–216

```
212 Если (!mp_mutex || m_locked)
213   Выбрасывает исключение — throw lock_exception();
214 Вызывает mp_mutex->lock_sharable()
215 Записывает в m_locked значение true
```

<a id="sym-1672510"></a>

## boost::interprocess::sharable_lock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 226 · function

```
bool boost::interprocess::sharable_lock::try_lock()
```

AST · строки 226–232

```
228 Если (!mp_mutex || m_locked)
229   Выбрасывает исключение — throw lock_exception();
230 Записывает в m_locked значение mp_mutex->try_lock_sharable()
231 Возвращает m_locked
```

<a id="sym-1672511"></a>

## boost::interprocess::sharable_lock::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 244 · function

```
bool boost::interprocess::sharable_lock::timed_lock(const TimePoint & abs_time)
```

AST · строки 244–250

```
246 Если (!mp_mutex || m_locked)
247   Выбрасывает исключение — throw lock_exception();
248 Записывает в m_locked значение mp_mutex->timed_lock_sharable(abs_time)
249 Возвращает m_locked
```

<a id="sym-1672512"></a>

## boost::interprocess::sharable_lock::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 264 · function

```
bool boost::interprocess::sharable_lock::try_lock_until(const TimePoint & abs_time)
```

AST · строки 264–270

```
266 Если (!mp_mutex || m_locked)
267   Выбрасывает исключение — throw lock_exception();
268 Записывает в m_locked значение mp_mutex->try_lock_shared_until(abs_time)
269 Возвращает m_locked
```

<a id="sym-1672513"></a>

## boost::interprocess::sharable_lock::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 284 · function

```
bool boost::interprocess::sharable_lock::try_lock_for(const Duration & dur)
```

AST · строки 284–290

```
286 Если (!mp_mutex || m_locked)
287   Выбрасывает исключение — throw lock_exception();
288 Записывает в m_locked значение mp_mutex->try_lock_shared_for(dur)
289 Возвращает m_locked
```

<a id="sym-1672514"></a>

## boost::interprocess::sharable_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 297 · function

```
void boost::interprocess::sharable_lock::unlock()
```

AST · строки 297–303

```
299 Если (!mp_mutex || !m_locked)
300   Выбрасывает исключение — throw lock_exception();
301 Вызывает mp_mutex->unlock_sharable()
302 Записывает в m_locked значение false
```

<a id="sym-1672515"></a>

## boost::interprocess::sharable_lock::owns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 307 · function

```
bool boost::interprocess::sharable_lock::owns() const
```

Границы Ctags · строки 307–308

```
308 Возвращает m_locked && mp_mutex
```

<a id="sym-1672516"></a>

## boost::interprocess::sharable_lock::operator unspecified_bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 312 · function

```
boost::interprocess::sharable_lock::operator unspecified_bool_type() const
```

Границы Ctags · строки 312–313

```
313 Возвращает m_locked? &this_type::m_locked : 0
```

<a id="sym-1672517"></a>

## boost::interprocess::sharable_lock::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 317 · function

```
mutex_type * boost::interprocess::sharable_lock::mutex() const
```

Границы Ctags · строки 317–318

```
318 Возвращает mp_mutex
```

<a id="sym-1672518"></a>

## boost::interprocess::sharable_lock::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 323 · function

```
mutex_type * boost::interprocess::sharable_lock::release()
```

Границы Ctags · строки 323–329

```
325 Объявляет — mutex_type *mut = mp_mutex;
326 Записывает в mp_mutex значение 0
327 Записывает в m_locked значение false
328 Возвращает mut
```

<a id="sym-1672519"></a>

## boost::interprocess::sharable_lock::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/sharable_lock.hpp, строка 333 · function

```
void boost::interprocess::sharable_lock::swap(sharable_lock<mutex_type> & other)
```

AST · строки 333–337

```
335 Вызывает (simple_swap)(mp_mutex, other.mp_mutex)
336 Вызывает (simple_swap)(m_locked, other.m_locked)
```

<a id="sym-1672520"></a>

## boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 63 · prototype

```
boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672521"></a>

## boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 64 · prototype

```
boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition(const shm_named_condition &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672522"></a>

## boost::interprocess::ipcdetail::shm_named_condition::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 65 · prototype

```
shm_named_condition & boost::interprocess::ipcdetail::shm_named_condition::operator =(const shm_named_condition &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672523"></a>

## boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 70 · prototype

```
boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition(create_only_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672547)

Комментарий исходника

```
!Creates a global condition with a name.
!If the condition can't be created throws interprocess_exception
```

<a id="sym-1672524"></a>

## boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 78 · prototype

```
boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition(open_or_create_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672548)

Комментарий исходника

```
!Opens or creates a global condition with a name.
!If the condition is created, this call is equivalent to
!shm_named_condition(create_only_t, ... )
!If the condition is already created, this call is equivalent
!shm_named_condition(open_only_t, ... )
!Does not throw
```

<a id="sym-1672525"></a>

## boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 83 · prototype

```
boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition(open_only_t,const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672549)

Комментарий исходника

```
!Opens a global condition with a name if that condition is previously
!created. If it is not previously created this function throws
!interprocess_exception.
```

<a id="sym-1672526"></a>

## boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 92 · prototype

```
boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition(create_only_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672550)

Комментарий исходника

```
!Creates a global condition with a name.
!If the condition can't be created throws interprocess_exception
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672527"></a>

## boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 103 · prototype

```
boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition(open_or_create_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672551)

Комментарий исходника

```
!Opens or creates a global condition with a name.
!If the condition is created, this call is equivalent to
!shm_named_condition(create_only_t, ... )
!If the condition is already created, this call is equivalent
!shm_named_condition(open_only_t, ... )
!Does not throw
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672528"></a>

## boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 111 · prototype

```
boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition(open_only_t,const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672552)

Комментарий исходника

```
!Opens a global condition with a name if that condition is previously
!created. If it is not previously created this function throws
!interprocess_exception.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672529"></a>

## boost::interprocess::ipcdetail::shm_named_condition::~shm_named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 121 · prototype

```
boost::interprocess::ipcdetail::shm_named_condition::~shm_named_condition()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672546)

Комментарий исходника

```
!Destroys *this and indicates that the calling process is finished using
!the resource. The destructor function will deallocate
!any system resources allocated by the system for use by this process for
!this resource. The resource can still be opened again calling
!the open constructor overload. To erase the resource from the system
!use remove().
```

<a id="sym-1672530"></a>

## boost::interprocess::ipcdetail::shm_named_condition::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 125 · prototype

```
void boost::interprocess::ipcdetail::shm_named_condition::notify_one()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672554)

Комментарий исходника

```


(C) Copyright Ion Gaztanaga 2005-2012. Distributed under the Boost
Software License, Version 1.0. (See accompanying file
LICENSE_1_0.txt or copy at http://www.boost.org/LICENSE_1_0.txt)

See http://www.boost.org/libs/interprocess for documentation.



#ifndef BOOST_INTERPROCESS_SHM_NAMED_CONDITION_HPP
#define BOOST_INTERPROCESS_SHM_NAMED_CONDITION_HPP

#ifndef BOOST_CONFIG_HPP
#  include <boost/config.hpp>
#endif
#
#if defined(BOOST_HAS_PRAGMA_ONCE)
#  pragma once
#endif

#include <boost/interprocess/detail/config_begin.hpp>
#include <boost/interprocess/detail/workaround.hpp>

#include <boost/interprocess/sync/cv_status.hpp>
#include <boost/interprocess/detail/type_traits.hpp>
#include <boost/interprocess/creation_tags.hpp>
#include <boost/interprocess/exceptions.hpp>
#include <boost/interprocess/shared_memory_object.hpp>
#include <boost/interprocess/sync/interprocess_condition.hpp>
#include <boost/interprocess/detail/managed_open_or_create_impl.hpp>
#include <boost/interprocess/sync/shm/named_creation_functor.hpp>
#include <boost/interprocess/sync/named_mutex.hpp>
#include <boost/interprocess/permissions.hpp>
#include <boost/interprocess/timed_utils.hpp>
#if defined (BOOST_INTERPROCESS_NAMED_MUTEX_USES_POSIX_SEMAPHORES)
#include <boost/interprocess/sync/interprocess_mutex.hpp>
#include <boost/interprocess/sync/scoped_lock.hpp>
#include <boost/interprocess/sync/detail/condition_any_algorithm.hpp>
#else
#include <boost/interprocess/sync/detail/locks.hpp>
#endif


!\file
!Describes process-shared variables interprocess_condition class

namespace boost {
namespace interprocess {
namespace ipcdetail {

#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
class interprocess_tester;
#endif   //#ifndef BOOST_INTERPROCESS_DOXYGEN_INVOKED

! A global condition variable that can be created by name.
! This condition variable is designed to work with named_mutex and
! can't be placed in shared memory or memory mapped files.
class shm_named_condition
{
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
Non-copyable
shm_named_condition();
shm_named_condition(const shm_named_condition &);
shm_named_condition &operator=(const shm_named_condition &);
#endif   //#ifndef BOOST_INTERPROCESS_DOXYGEN_INVOKED
public:
!Creates a global condition with a name.
!If the condition can't be created throws interprocess_exception
shm_named_condition(create_only_t, const char *name, const permissions &perm = permissions());

!Opens or creates a global condition with a name.
!If the condition is created, this call is equivalent to
!shm_named_condition(create_only_t, ... )
!If the condition is already created, this call is equivalent
!shm_named_condition(open_only_t, ... )
!Does not throw
shm_named_condition(open_or_create_t, const char *name, const permissions &perm = permissions());

!Opens a global condition with a name if that condition is previously
!created. If it is not previously created this function throws
!interprocess_exception.
shm_named_condition(open_only_t, const char *name);

#if defined(BOOST_INTERPROCESS_WCHAR_NAMED_RESOURCES) || defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)

!Creates a global condition with a name.
!If the condition can't be created throws interprocess_exception
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
shm_named_condition(create_only_t, const wchar_t *name, const permissions &perm = permissions());

!Opens or creates a global condition with a name.
!If the condition is created, this call is equivalent to
!shm_named_condition(create_only_t, ... )
!If the condition is already created, this call is equivalent
!shm_named_condition(open_only_t, ... )
!Does not throw
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
shm_named_condition(open_or_create_t, const wchar_t *name, const permissions &perm = permissions());

!Opens a global condition with a name if that condition is previously
!created. If it is not previously created this function throws
!interprocess_exception.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
shm_named_condition(open_only_t, const wchar_t *name);

#endif //defined(BOOST_INTERPROCESS_WCHAR_NAMED_RESOURCES) || defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)

!Destroys *this and indicates that the calling process is finished using
!the resource. The destructor function will deallocate
!any system resources allocated by the system for use by this process for
!this resource. The resource can still be opened again calling
!the open constructor overload. To erase the resource from the system
!use remove().
~shm_named_condition();

!If there is a thread waiting on *this, change that
!thread's state to ready. Otherwise there is no effect.*/
```

<a id="sym-1672531"></a>

## boost::interprocess::ipcdetail::shm_named_condition::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 129 · prototype

```
void boost::interprocess::ipcdetail::shm_named_condition::notify_all()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672555)

Комментарий исходника

```
!Change the state of all threads waiting on *this to ready.
!If there are no waiting threads, notify_all() has no effect.
```

<a id="sym-1672532"></a>

## boost::interprocess::ipcdetail::shm_named_condition::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 135 · prototype

```
void boost::interprocess::ipcdetail::shm_named_condition::wait(L & lock)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672556)

Комментарий исходника

```
!Releases the lock on the named_mutex object associated with lock, blocks
!the current thread of execution until readied by a call to
!this->notify_one() or this->notify_all(), and then reacquires the lock.
```

<a id="sym-1672533"></a>

## boost::interprocess::ipcdetail::shm_named_condition::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 140 · prototype

```
void boost::interprocess::ipcdetail::shm_named_condition::wait(L & lock,Pr pred)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672557)

Комментарий исходника

```
!The same as:
!while (!pred()) wait(lock)
```

<a id="sym-1672534"></a>

## boost::interprocess::ipcdetail::shm_named_condition::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 148 · prototype

```
bool boost::interprocess::ipcdetail::shm_named_condition::timed_wait(L & lock,const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672558)

Комментарий исходника

```
!Releases the lock on the named_mutex object associated with lock, blocks
!the current thread of execution until readied by a call to
!this->notify_one() or this->notify_all(), or until time abs_time is reached,
!and then reacquires the lock.
!Returns: false if time abs_time is reached, otherwise true.
```

<a id="sym-1672535"></a>

## boost::interprocess::ipcdetail::shm_named_condition::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 154 · prototype

```
bool boost::interprocess::ipcdetail::shm_named_condition::timed_wait(L & lock,const TimePoint & abs_time,Pr pred)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672559)

Комментарий исходника

```
!The same as:   while (!pred()) {
!                  if (!timed_wait(lock, abs_time)) return pred();
!               } return true;
```

<a id="sym-1672536"></a>

## boost::interprocess::ipcdetail::shm_named_condition::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 159 · function

```
cv_status boost::interprocess::ipcdetail::shm_named_condition::wait_until(L & lock,const TimePoint & abs_time)
```

AST · строки 159–160

```
160 Возвращает this->timed_wait(lock, abs_time) ? cv_status::no_timeout : cv_status::timeout
```

<a id="sym-1672537"></a>

## boost::interprocess::ipcdetail::shm_named_condition::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 165 · function

```
bool boost::interprocess::ipcdetail::shm_named_condition::wait_until(L & lock,const TimePoint & abs_time,Pr pred)
```

Возвращает результат this->timed_wait с аргументами lock, abs_time, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–166

```
166 Возвращает this->timed_wait(lock, abs_time, pred)
```

<a id="sym-1672538"></a>

## boost::interprocess::ipcdetail::shm_named_condition::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 171 · function

```
cv_status boost::interprocess::ipcdetail::shm_named_condition::wait_for(L & lock,const Duration & dur)
```

AST · строки 171–172

```
172 Возвращает this->wait_until(lock, ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1672539"></a>

## boost::interprocess::ipcdetail::shm_named_condition::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 177 · function

```
bool boost::interprocess::ipcdetail::shm_named_condition::wait_for(L & lock,const Duration & dur,Pr pred)
```

AST · строки 177–178

```
178 Возвращает this->wait_until(lock, ipcdetail::duration_to_ustime(dur), pred)
```

<a id="sym-1672540"></a>

## boost::interprocess::ipcdetail::shm_named_condition::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 182 · prototype

```
bool boost::interprocess::ipcdetail::shm_named_condition::remove(const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672560)

Комментарий исходника

```
!Erases a named condition from the system.
!Returns false on error. Never throws.
```

<a id="sym-1672541"></a>

## boost::interprocess::ipcdetail::shm_named_condition::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 191 · prototype

```
bool boost::interprocess::ipcdetail::shm_named_condition::remove(const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672561)

Комментарий исходника

```
!Erases a named condition from the system.
!Returns false on error. Never throws.
!
!Note: This function is only available on operating systems with
!      native wchar_t APIs (e.g. Windows).
```

<a id="sym-1672542"></a>

## boost::interprocess::ipcdetail::shm_named_condition::internal_condition_members::get_condvar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 205 · function

```
condvar_type & boost::interprocess::ipcdetail::shm_named_condition::internal_condition_members::get_condvar()
```

Границы Ctags · строки 205–205

```
205 Возвращает m_cond
```

<a id="sym-1672543"></a>

## boost::interprocess::ipcdetail::shm_named_condition::internal_condition_members::get_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 206 · function

```
mutex_type & boost::interprocess::ipcdetail::shm_named_condition::internal_condition_members::get_mutex()
```

Границы Ctags · строки 206–206

```
206 Возвращает m_mtx
```

<a id="sym-1672544"></a>

## boost::interprocess::ipcdetail::shm_named_condition::internal_cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 218 · function

```
internal_condition & boost::interprocess::ipcdetail::shm_named_condition::internal_cond()
```

Границы Ctags · строки 218–219

```
219 Возвращает *static_cast<internal_condition*>(m_shmem.get_user_address())
```

<a id="sym-1672545"></a>

## boost::interprocess::ipcdetail::shm_named_condition::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 222 · prototype

```
void boost::interprocess::ipcdetail::shm_named_condition::dont_close_on_destruction()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672553)

<a id="sym-1672546"></a>

## boost::interprocess::ipcdetail::shm_named_condition::~shm_named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 234 · function

```
boost::interprocess::ipcdetail::shm_named_condition::~shm_named_condition()
```

AST · строки 234–235

```
235 Пустое тело функции.
```

<a id="sym-1672547"></a>

## boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 237 · function

```
boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition(create_only_t,const char * name,const permissions & perm)
```

AST · строки 237–246

```
238 Инициализирует — : m_shmem (create_only ,name ,sizeof(internal_condition) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(DoCreate) ,perm)
246 Пустое тело функции.
```

<a id="sym-1672548"></a>

## boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 248 · function

```
boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition(open_or_create_t,const char * name,const permissions & perm)
```

AST · строки 248–257

```
249 Инициализирует — : m_shmem (open_or_create ,name ,sizeof(internal_condition) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(DoOpenOrCreate) ,perm)
257 Пустое тело функции.
```

<a id="sym-1672549"></a>

## boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 259 · function

```
boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition(open_only_t,const char * name)
```

AST · строки 259–265

```
260 Инициализирует — : m_shmem (open_only ,name ,read_write ,0 ,construct_func_t(DoOpen))
265 Пустое тело функции.
```

<a id="sym-1672550"></a>

## boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 269 · function

```
boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition(create_only_t,const wchar_t * name,const permissions & perm)
```

AST · строки 269–278

```
270 Инициализирует — : m_shmem (create_only ,name ,sizeof(internal_condition) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(DoCreate) ,perm)
278 Пустое тело функции.
```

<a id="sym-1672551"></a>

## boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 280 · function

```
boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition(open_or_create_t,const wchar_t * name,const permissions & perm)
```

AST · строки 280–289

```
281 Инициализирует — : m_shmem (open_or_create ,name ,sizeof(internal_condition) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(DoOpenOrCreate) ,perm)
289 Пустое тело функции.
```

<a id="sym-1672552"></a>

## boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 291 · function

```
boost::interprocess::ipcdetail::shm_named_condition::shm_named_condition(open_only_t,const wchar_t * name)
```

AST · строки 291–297

```
292 Инициализирует — : m_shmem (open_only ,name ,read_write ,0 ,construct_func_t(DoOpen))
297 Пустое тело функции.
```

<a id="sym-1672553"></a>

## boost::interprocess::ipcdetail::shm_named_condition::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 301 · function

```
void boost::interprocess::ipcdetail::shm_named_condition::dont_close_on_destruction()
```

Передаёт управление interprocess_tester::dont_close_on_destruction с аргументами m_shmem. Сам вызов записан как отдельная инструкция.

AST · строки 301–302

```
302 Вызывает interprocess_tester::dont_close_on_destruction(m_shmem)
```

<a id="sym-1672554"></a>

## boost::interprocess::ipcdetail::shm_named_condition::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 304 · function

```
void boost::interprocess::ipcdetail::shm_named_condition::notify_one()
```

AST · строки 304–305

```
305 Вызывает this->internal_cond().notify_one()
```

<a id="sym-1672555"></a>

## boost::interprocess::ipcdetail::shm_named_condition::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 307 · function

```
void boost::interprocess::ipcdetail::shm_named_condition::notify_all()
```

AST · строки 307–308

```
308 Вызывает this->internal_cond().notify_all()
```

<a id="sym-1672556"></a>

## boost::interprocess::ipcdetail::shm_named_condition::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 311 · function

```
void boost::interprocess::ipcdetail::shm_named_condition::wait(L & lock)
```

AST · строки 311–312

```
312 Вызывает this->internal_cond().wait(lock)
```

<a id="sym-1672557"></a>

## boost::interprocess::ipcdetail::shm_named_condition::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 315 · function

```
void boost::interprocess::ipcdetail::shm_named_condition::wait(L & lock,Pr pred)
```

AST · строки 315–316

```
316 Вызывает this->internal_cond().wait(lock, pred)
```

<a id="sym-1672558"></a>

## boost::interprocess::ipcdetail::shm_named_condition::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 319 · function

```
bool boost::interprocess::ipcdetail::shm_named_condition::timed_wait(L & lock,const TimePoint & abs_time)
```

AST · строки 319–321

```
321 Возвращает this->internal_cond().timed_wait(lock, abs_time)
```

<a id="sym-1672559"></a>

## boost::interprocess::ipcdetail::shm_named_condition::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 324 · function

```
bool boost::interprocess::ipcdetail::shm_named_condition::timed_wait(L & lock,const TimePoint & abs_time,Pr pred)
```

AST · строки 324–326

```
326 Возвращает this->internal_cond().timed_wait(lock, abs_time, pred)
```

<a id="sym-1672560"></a>

## boost::interprocess::ipcdetail::shm_named_condition::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 328 · function

```
bool boost::interprocess::ipcdetail::shm_named_condition::remove(const char * name)
```

Возвращает результат shared_memory_object::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–329

```
329 Возвращает shared_memory_object::remove(name)
```

<a id="sym-1672561"></a>

## boost::interprocess::ipcdetail::shm_named_condition::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition.hpp, строка 333 · function

```
bool boost::interprocess::ipcdetail::shm_named_condition::remove(const wchar_t * name)
```

Возвращает результат shared_memory_object::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–334

```
334 Возвращает shared_memory_object::remove(name)
```

<a id="sym-1672562"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::shm_named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 58 · prototype

```
boost::interprocess::ipcdetail::shm_named_condition_any::shm_named_condition_any()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672563"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::shm_named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 59 · prototype

```
boost::interprocess::ipcdetail::shm_named_condition_any::shm_named_condition_any(const shm_named_condition_any &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672564"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 60 · prototype

```
shm_named_condition_any & boost::interprocess::ipcdetail::shm_named_condition_any::operator =(const shm_named_condition_any &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672565"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::shm_named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 66 · function

```
boost::interprocess::ipcdetail::shm_named_condition_any::shm_named_condition_any(create_only_t,const CharT * name,const permissions & perm=permissions ())
```

AST · строки 66–75

```
67 Инициализирует — : m_shmem (create_only_t() ,name ,sizeof(internal_condition) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(DoCreate) ,perm)
75 Пустое тело функции.
```

<a id="sym-1672566"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::shm_named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 84 · function

```
boost::interprocess::ipcdetail::shm_named_condition_any::shm_named_condition_any(open_or_create_t,const CharT * name,const permissions & perm=permissions ())
```

AST · строки 84–93

```
85 Инициализирует — : m_shmem (open_or_create_t() ,name ,sizeof(internal_condition) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(DoOpenOrCreate) ,perm)
93 Пустое тело функции.
```

<a id="sym-1672567"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::shm_named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 99 · function

```
boost::interprocess::ipcdetail::shm_named_condition_any::shm_named_condition_any(open_only_t,const CharT * name)
```

AST · строки 99–105

```
100 Инициализирует — : m_shmem (open_only_t() ,name ,read_write ,0 ,construct_func_t(DoOpen))
105 Пустое тело функции.
```

<a id="sym-1672568"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::~shm_named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 113 · function

```
boost::interprocess::ipcdetail::shm_named_condition_any::~shm_named_condition_any()
```

AST · строки 113–114

```
114 Пустое тело функции.
```

<a id="sym-1672569"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 118 · function

```
void boost::interprocess::ipcdetail::shm_named_condition_any::notify_one()
```

AST · строки 118–119

```
119 Вызывает this->internal_cond().notify_one()
```

<a id="sym-1672570"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 123 · function

```
void boost::interprocess::ipcdetail::shm_named_condition_any::notify_all()
```

AST · строки 123–124

```
124 Вызывает this->internal_cond().notify_all()
```

<a id="sym-1672571"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 130 · function

```
void boost::interprocess::ipcdetail::shm_named_condition_any::wait(L & lock)
```

AST · строки 130–131

```
131 Вызывает this->internal_cond().wait(lock)
```

<a id="sym-1672572"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 136 · function

```
void boost::interprocess::ipcdetail::shm_named_condition_any::wait(L & lock,Pr pred)
```

AST · строки 136–137

```
137 Вызывает this->internal_cond().wait(lock, pred)
```

<a id="sym-1672573"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 145 · function

```
bool boost::interprocess::ipcdetail::shm_named_condition_any::timed_wait(L & lock,const TimePoint & abs_time)
```

AST · строки 145–146

```
146 Возвращает this->internal_cond().timed_wait(lock, abs_time)
```

<a id="sym-1672574"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 152 · function

```
bool boost::interprocess::ipcdetail::shm_named_condition_any::timed_wait(L & lock,const TimePoint & abs_time,Pr pred)
```

AST · строки 152–153

```
153 Возвращает this->internal_cond().timed_wait(lock, abs_time, pred)
```

<a id="sym-1672575"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 158 · function

```
cv_status boost::interprocess::ipcdetail::shm_named_condition_any::wait_until(L & lock,const TimePoint & abs_time)
```

AST · строки 158–159

```
159 Возвращает this->timed_wait(lock, abs_time) ? cv_status::no_timeout : cv_status::timeout
```

<a id="sym-1672576"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 164 · function

```
bool boost::interprocess::ipcdetail::shm_named_condition_any::wait_until(L & lock,const TimePoint & abs_time,Pr pred)
```

Возвращает результат this->timed_wait с аргументами lock, abs_time, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–165

```
165 Возвращает this->timed_wait(lock, abs_time, pred)
```

<a id="sym-1672577"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 170 · function

```
cv_status boost::interprocess::ipcdetail::shm_named_condition_any::wait_for(L & lock,const Duration & dur)
```

AST · строки 170–171

```
171 Возвращает this->wait_until(lock, ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1672578"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 176 · function

```
bool boost::interprocess::ipcdetail::shm_named_condition_any::wait_for(L & lock,const Duration & dur,Pr pred)
```

AST · строки 176–177

```
177 Возвращает this->wait_until(lock, ipcdetail::duration_to_ustime(dur), pred)
```

<a id="sym-1672579"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 182 · function

```
bool boost::interprocess::ipcdetail::shm_named_condition_any::remove(const CharT * name)
```

Возвращает результат shared_memory_object::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–183

```
183 Возвращает shared_memory_object::remove(name)
```

<a id="sym-1672580"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::internal_condition_members::get_condvar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 194 · function

```
condvar_type & boost::interprocess::ipcdetail::shm_named_condition_any::internal_condition_members::get_condvar()
```

Границы Ctags · строки 194–194

```
194 Возвращает m_cond
```

<a id="sym-1672581"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::internal_condition_members::get_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 195 · function

```
mutex_type & boost::interprocess::ipcdetail::shm_named_condition_any::internal_condition_members::get_mutex()
```

Границы Ctags · строки 195–195

```
195 Возвращает m_mtx
```

<a id="sym-1672582"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::internal_cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 204 · function

```
internal_condition & boost::interprocess::ipcdetail::shm_named_condition_any::internal_cond()
```

Границы Ctags · строки 204–205

```
205 Возвращает *static_cast<internal_condition*>(m_shmem.get_user_address())
```

<a id="sym-1672583"></a>

## boost::interprocess::ipcdetail::shm_named_condition_any::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_condition_any.hpp, строка 208 · function

```
void boost::interprocess::ipcdetail::shm_named_condition_any::dont_close_on_destruction()
```

Передаёт управление interprocess_tester::dont_close_on_destruction с аргументами m_shmem. Сам вызов записан как отдельная инструкция.

AST · строки 208–209

```
209 Вызывает interprocess_tester::dont_close_on_destruction(m_shmem)
```

<a id="sym-1672584"></a>

## boost::interprocess::ipcdetail::named_creation_functor::named_creation_functor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_creation_functor.hpp, строка 38 · function

```
boost::interprocess::ipcdetail::named_creation_functor::named_creation_functor(create_enum_t type,Arg arg=Arg ())
```

AST · строки 38–39

```
39 Инициализирует — : m_creation_type(type), m_arg(arg)
39 Пустое тело функции.
```

<a id="sym-1672585"></a>

## boost::interprocess::ipcdetail::named_creation_functor::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_creation_functor.hpp, строка 42 · function

```
void boost::interprocess::ipcdetail::named_creation_functor::construct(void * address,typename enable_if_c<is_same<ArgType,no_arg_t>::value>::type * =0) const
```

AST · строки 42–43

```
43 Операция — ::new(address, boost_container_new_t())T
```

<a id="sym-1672586"></a>

## boost::interprocess::ipcdetail::named_creation_functor::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_creation_functor.hpp, строка 46 · function

```
void boost::interprocess::ipcdetail::named_creation_functor::construct(void * address,typename enable_if_c<!is_same<ArgType,no_arg_t>::value>::type * =0) const
```

AST · строки 46–47

```
47 Операция — ::new(address, boost_container_new_t())T(m_arg)
```

<a id="sym-1672587"></a>

## boost::interprocess::ipcdetail::named_creation_functor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_creation_functor.hpp, строка 49 · function

```
bool boost::interprocess::ipcdetail::named_creation_functor::operator ()(void * address,std::size_t,bool created) const
```

AST · строки 49–67

```
51 Выбор ветви — switch(m_creation_type)
52   Ветка DoOpen
53     Возвращает true
54     Выходит из ближайшего цикла или switch — break;
55   Ветка DoCreate
56   Ветка DoOpenOrCreate
57     Если (created)
58       Вызывает construct<Arg>(address)
60     Возвращает true
61     Выходит из ближайшего цикла или switch — break;
63   Ветка default
64     Возвращает false
65     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1672588"></a>

## boost::interprocess::ipcdetail::named_creation_functor::get_min_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_creation_functor.hpp, строка 69 · function

```
std::size_t boost::interprocess::ipcdetail::named_creation_functor::get_min_size()
```

Возвращает результат sizeof с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–70

```
70 Возвращает sizeof(T)
```

<a id="sym-1672589"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 52 · prototype

```
boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672590"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 53 · prototype

```
boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex(const shm_named_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672591"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 54 · prototype

```
shm_named_mutex & boost::interprocess::ipcdetail::shm_named_mutex::operator =(const shm_named_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672592"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 61 · prototype

```
boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex(create_only_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672611)

Комментарий исходника

```
!Creates a global interprocess_mutex with a name.
!Throws interprocess_exception on error.
```

<a id="sym-1672593"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 69 · prototype

```
boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex(open_or_create_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672612)

Комментарий исходника

```
!Opens or creates a global mutex with a name.
!If the mutex is created, this call is equivalent to
!shm_named_mutex(create_only_t, ... )
!If the mutex is already created, this call is equivalent
!shm_named_mutex(open_only_t, ... )
!Does not throw
```

<a id="sym-1672594"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 74 · prototype

```
boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex(open_only_t,const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672613)

Комментарий исходника

```
!Opens a global mutex with a name if that mutex is previously
!created. If it is not previously created this function throws
!interprocess_exception.
```

<a id="sym-1672595"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 80 · prototype

```
boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex(create_only_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672614)

Комментарий исходника

```
!Creates a global interprocess_mutex with a name.
!Throws interprocess_exception on error.
```

<a id="sym-1672596"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 88 · prototype

```
boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex(open_or_create_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672615)

Комментарий исходника

```
!Opens or creates a global mutex with a name.
!If the mutex is created, this call is equivalent to
!shm_named_mutex(create_only_t, ... )
!If the mutex is already created, this call is equivalent
!shm_named_mutex(open_only_t, ... )
!Does not throw
```

<a id="sym-1672597"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 93 · prototype

```
boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex(open_only_t,const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672616)

Комментарий исходника

```
!Opens a global mutex with a name if that mutex is previously
!created. If it is not previously created this function throws
!interprocess_exception.
```

<a id="sym-1672598"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::~shm_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 103 · prototype

```
boost::interprocess::ipcdetail::shm_named_mutex::~shm_named_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672610)

Комментарий исходника

```
!Destroys *this and indicates that the calling process is finished using
!the resource. The destructor function will deallocate
!any system resources allocated by the system for use by this process for
!this resource. The resource can still be opened again calling
!the open constructor overload. To erase the resource from the system
!use remove().
```

<a id="sym-1672599"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 107 · prototype

```
void boost::interprocess::ipcdetail::shm_named_mutex::unlock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672618)

Комментарий исходника

```
!Unlocks a previously locked
!interprocess_mutex.
```

<a id="sym-1672600"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 111 · prototype

```
void boost::interprocess::ipcdetail::shm_named_mutex::lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672617)

Комментарий исходника

```
!Locks interprocess_mutex, sleeps when interprocess_mutex is already locked.
!Throws interprocess_exception if a severe error is found
```

<a id="sym-1672601"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 116 · prototype

```
bool boost::interprocess::ipcdetail::shm_named_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672619)

Комментарий исходника

```
!Tries to lock the interprocess_mutex, returns false when interprocess_mutex
!is already locked, returns true when success.
!Throws interprocess_exception if a severe error is found
```

<a id="sym-1672602"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 122 · prototype

```
bool boost::interprocess::ipcdetail::shm_named_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672620)

Комментарий исходника

```
!Tries to lock the interprocess_mutex until time abs_time,
!Returns false when timeout expires, returns true when locks.
!Throws interprocess_exception if a severe error is found
```

<a id="sym-1672603"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 124 · function

```
bool boost::interprocess::ipcdetail::shm_named_mutex::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–125

```
125 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1672604"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 127 · function

```
bool boost::interprocess::ipcdetail::shm_named_mutex::try_lock_for(const Duration & dur)
```

AST · строки 127–128

```
128 Возвращает this->timed_lock(duration_to_ustime(dur))
```

<a id="sym-1672605"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 132 · prototype

```
bool boost::interprocess::ipcdetail::shm_named_mutex::remove(const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672621)

Комментарий исходника

```
!Erases a named mutex from the system.
!Returns false on error. Never throws.
```

<a id="sym-1672606"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 138 · prototype

```
bool boost::interprocess::ipcdetail::shm_named_mutex::remove(const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672622)

Комментарий исходника

```
!Erases a named mutex from the system.
!Returns false on error. Never throws.
```

<a id="sym-1672607"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::internal_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 144 · function

```
interprocess_mutex & boost::interprocess::ipcdetail::shm_named_mutex::internal_mutex()
```

Границы Ctags · строки 144–145

```
145 Возвращает *static_cast<interprocess_mutex*>(m_shmem.get_user_address())
```

<a id="sym-1672608"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 149 · prototype

```
void boost::interprocess::ipcdetail::shm_named_mutex::dont_close_on_destruction()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672609)

<a id="sym-1672609"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 158 · function

```
void boost::interprocess::ipcdetail::shm_named_mutex::dont_close_on_destruction()
```

Передаёт управление ipcdetail::interprocess_tester::dont_close_on_destruction с аргументами m_shmem. Сам вызов записан как отдельная инструкция.

AST · строки 158–159

```
159 Вызывает ipcdetail::interprocess_tester::dont_close_on_destruction(m_shmem)
```

<a id="sym-1672610"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::~shm_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 161 · function

```
boost::interprocess::ipcdetail::shm_named_mutex::~shm_named_mutex()
```

AST · строки 161–162

```
162 Пустое тело функции.
```

<a id="sym-1672611"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 164 · function

```
boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex(create_only_t,const char * name,const permissions & perm)
```

AST · строки 164–173

```
165 Инициализирует — : m_shmem (create_only_t() ,name ,sizeof(interprocess_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(ipcdetail::DoCreate) ,perm)
173 Пустое тело функции.
```

<a id="sym-1672612"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 175 · function

```
boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex(open_or_create_t,const char * name,const permissions & perm)
```

AST · строки 175–184

```
176 Инициализирует — : m_shmem (open_or_create_t() ,name ,sizeof(interprocess_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(ipcdetail::DoOpenOrCreate) ,perm)
184 Пустое тело функции.
```

<a id="sym-1672613"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 186 · function

```
boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex(open_only_t,const char * name)
```

AST · строки 186–192

```
187 Инициализирует — : m_shmem (open_only_t() ,name ,read_write ,0 ,construct_func_t(ipcdetail::DoOpen))
192 Пустое тело функции.
```

<a id="sym-1672614"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 196 · function

```
boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex(create_only_t,const wchar_t * name,const permissions & perm)
```

AST · строки 196–205

```
197 Инициализирует — : m_shmem (create_only_t() ,name ,sizeof(interprocess_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(ipcdetail::DoCreate) ,perm)
205 Пустое тело функции.
```

<a id="sym-1672615"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 207 · function

```
boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex(open_or_create_t,const wchar_t * name,const permissions & perm)
```

AST · строки 207–216

```
208 Инициализирует — : m_shmem (open_or_create_t() ,name ,sizeof(interprocess_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(ipcdetail::DoOpenOrCreate) ,perm)
216 Пустое тело функции.
```

<a id="sym-1672616"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 218 · function

```
boost::interprocess::ipcdetail::shm_named_mutex::shm_named_mutex(open_only_t,const wchar_t * name)
```

AST · строки 218–224

```
219 Инициализирует — : m_shmem (open_only_t() ,name ,read_write ,0 ,construct_func_t(ipcdetail::DoOpen))
224 Пустое тело функции.
```

<a id="sym-1672617"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 228 · function

```
void boost::interprocess::ipcdetail::shm_named_mutex::lock()
```

AST · строки 228–229

```
229 Вызывает this->internal_mutex().lock()
```

<a id="sym-1672618"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 231 · function

```
void boost::interprocess::ipcdetail::shm_named_mutex::unlock()
```

AST · строки 231–232

```
232 Вызывает this->internal_mutex().unlock()
```

<a id="sym-1672619"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 234 · function

```
bool boost::interprocess::ipcdetail::shm_named_mutex::try_lock()
```

AST · строки 234–235

```
235 Возвращает this->internal_mutex().try_lock()
```

<a id="sym-1672620"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 238 · function

```
bool boost::interprocess::ipcdetail::shm_named_mutex::timed_lock(const TimePoint & abs_time)
```

AST · строки 238–239

```
239 Возвращает this->internal_mutex().timed_lock(abs_time)
```

<a id="sym-1672621"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 241 · function

```
bool boost::interprocess::ipcdetail::shm_named_mutex::remove(const char * name)
```

Возвращает результат shared_memory_object::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–242

```
242 Возвращает shared_memory_object::remove(name)
```

<a id="sym-1672622"></a>

## boost::interprocess::ipcdetail::shm_named_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_mutex.hpp, строка 246 · function

```
bool boost::interprocess::ipcdetail::shm_named_mutex::remove(const wchar_t * name)
```

Возвращает результат shared_memory_object::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–247

```
247 Возвращает shared_memory_object::remove(name)
```

<a id="sym-1672623"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 48 · prototype

```
boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672624"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 49 · prototype

```
boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex(const shm_named_recursive_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672625"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 50 · prototype

```
shm_named_recursive_mutex & boost::interprocess::ipcdetail::shm_named_recursive_mutex::operator =(const shm_named_recursive_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672626"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 56 · prototype

```
boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex(create_only_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672645)

Комментарий исходника

```
!Creates a global recursive_mutex with a name.
!If the recursive_mutex can't be created throws interprocess_exception
```

<a id="sym-1672627"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 64 · prototype

```
boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex(open_or_create_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672646)

Комментарий исходника

```
!Opens or creates a global recursive_mutex with a name.
!If the recursive_mutex is created, this call is equivalent to
!shm_named_recursive_mutex(create_only_t, ... )
!If the recursive_mutex is already created, this call is equivalent
!shm_named_recursive_mutex(open_only_t, ... )
!Does not throw
```

<a id="sym-1672628"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 69 · prototype

```
boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex(open_only_t,const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672647)

Комментарий исходника

```
!Opens a global recursive_mutex with a name if that recursive_mutex is previously
!created. If it is not previously created this function throws
!interprocess_exception.
```

<a id="sym-1672629"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 75 · prototype

```
boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex(create_only_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672648)

Комментарий исходника

```
!Creates a global recursive_mutex with a name.
!If the recursive_mutex can't be created throws interprocess_exception
```

<a id="sym-1672630"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 83 · prototype

```
boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex(open_or_create_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672649)

Комментарий исходника

```
!Opens or creates a global recursive_mutex with a name.
!If the recursive_mutex is created, this call is equivalent to
!shm_named_recursive_mutex(create_only_t, ... )
!If the recursive_mutex is already created, this call is equivalent
!shm_named_recursive_mutex(open_only_t, ... )
!Does not throw
```

<a id="sym-1672631"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 88 · prototype

```
boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex(open_only_t,const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672650)

Комментарий исходника

```
!Opens a global recursive_mutex with a name if that recursive_mutex is previously
!created. If it is not previously created this function throws
!interprocess_exception.
```

<a id="sym-1672632"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::~shm_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 98 · prototype

```
boost::interprocess::ipcdetail::shm_named_recursive_mutex::~shm_named_recursive_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672643)

Комментарий исходника

```
!Destroys *this and indicates that the calling process is finished using
!the resource. The destructor function will deallocate
!any system resources allocated by the system for use by this process for
!this resource. The resource can still be opened again calling
!the open constructor overload. To erase the resource from the system
!use remove().
```

<a id="sym-1672633"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 102 · prototype

```
void boost::interprocess::ipcdetail::shm_named_recursive_mutex::unlock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672652)

Комментарий исходника

```
!Unlocks a previously locked
!shm_named_recursive_mutex.
```

<a id="sym-1672634"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 106 · prototype

```
void boost::interprocess::ipcdetail::shm_named_recursive_mutex::lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672651)

Комментарий исходника

```
!Locks shm_named_recursive_mutex, sleeps when shm_named_recursive_mutex is already locked.
!Throws interprocess_exception if a severe error is found.
```

<a id="sym-1672635"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 111 · prototype

```
bool boost::interprocess::ipcdetail::shm_named_recursive_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672653)

Комментарий исходника

```
!Tries to lock the shm_named_recursive_mutex, returns false when shm_named_recursive_mutex
!is already locked, returns true when success.
!Throws interprocess_exception if a severe error is found.
```

<a id="sym-1672636"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 117 · prototype

```
bool boost::interprocess::ipcdetail::shm_named_recursive_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672654)

Комментарий исходника

```
!Tries to lock the shm_named_recursive_mutex until time abs_time,
!Returns false when timeout expires, returns true when locks.
!Throws interprocess_exception if a severe error is found
```

<a id="sym-1672637"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 119 · function

```
bool boost::interprocess::ipcdetail::shm_named_recursive_mutex::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–120

```
120 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1672638"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 122 · function

```
bool boost::interprocess::ipcdetail::shm_named_recursive_mutex::try_lock_for(const Duration & dur)
```

AST · строки 122–123

```
123 Возвращает this->timed_lock(duration_to_ustime(dur))
```

<a id="sym-1672639"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 127 · prototype

```
bool boost::interprocess::ipcdetail::shm_named_recursive_mutex::remove(const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672655)

Комментарий исходника

```
!Erases a named recursive mutex
!from the system
```

<a id="sym-1672640"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 133 · prototype

```
bool boost::interprocess::ipcdetail::shm_named_recursive_mutex::remove(const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672656)

Комментарий исходника

```
!Erases a named recursive mutex
!from the system
```

<a id="sym-1672641"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 140 · prototype

```
void boost::interprocess::ipcdetail::shm_named_recursive_mutex::dont_close_on_destruction()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672644)

<a id="sym-1672642"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 142 · function

```
interprocess_recursive_mutex * boost::interprocess::ipcdetail::shm_named_recursive_mutex::mutex() const
```

AST · строки 142–143

```
143 Возвращает static_cast<interprocess_recursive_mutex*>(m_shmem.get_user_address())
```

<a id="sym-1672643"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::~shm_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 150 · function

```
boost::interprocess::ipcdetail::shm_named_recursive_mutex::~shm_named_recursive_mutex()
```

AST · строки 150–151

```
151 Пустое тело функции.
```

<a id="sym-1672644"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 153 · function

```
void boost::interprocess::ipcdetail::shm_named_recursive_mutex::dont_close_on_destruction()
```

Передаёт управление interprocess_tester::dont_close_on_destruction с аргументами m_shmem. Сам вызов записан как отдельная инструкция.

AST · строки 153–154

```
154 Вызывает interprocess_tester::dont_close_on_destruction(m_shmem)
```

<a id="sym-1672645"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 156 · function

```
boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex(create_only_t,const char * name,const permissions & perm)
```

AST · строки 156–165

```
157 Инициализирует — : m_shmem (create_only_t() ,name ,sizeof(interprocess_recursive_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(DoCreate) ,perm)
165 Пустое тело функции.
```

<a id="sym-1672646"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 167 · function

```
boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex(open_or_create_t,const char * name,const permissions & perm)
```

AST · строки 167–176

```
168 Инициализирует — : m_shmem (open_or_create_t() ,name ,sizeof(interprocess_recursive_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(DoOpenOrCreate) ,perm)
176 Пустое тело функции.
```

<a id="sym-1672647"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 178 · function

```
boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex(open_only_t,const char * name)
```

AST · строки 178–184

```
179 Инициализирует — : m_shmem (open_only_t() ,name ,read_write ,0 ,construct_func_t(DoOpen))
184 Пустое тело функции.
```

<a id="sym-1672648"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 188 · function

```
boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex(create_only_t,const wchar_t * name,const permissions & perm)
```

AST · строки 188–197

```
189 Инициализирует — : m_shmem (create_only_t() ,name ,sizeof(interprocess_recursive_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(DoCreate) ,perm)
197 Пустое тело функции.
```

<a id="sym-1672649"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 199 · function

```
boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex(open_or_create_t,const wchar_t * name,const permissions & perm)
```

AST · строки 199–208

```
200 Инициализирует — : m_shmem (open_or_create_t() ,name ,sizeof(interprocess_recursive_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(DoOpenOrCreate) ,perm)
208 Пустое тело функции.
```

<a id="sym-1672650"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 210 · function

```
boost::interprocess::ipcdetail::shm_named_recursive_mutex::shm_named_recursive_mutex(open_only_t,const wchar_t * name)
```

AST · строки 210–216

```
211 Инициализирует — : m_shmem (open_only_t() ,name ,read_write ,0 ,construct_func_t(DoOpen))
216 Пустое тело функции.
```

<a id="sym-1672651"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 220 · function

```
void boost::interprocess::ipcdetail::shm_named_recursive_mutex::lock()
```

AST · строки 220–221

```
221 Вызывает this->mutex()->lock()
```

<a id="sym-1672652"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 223 · function

```
void boost::interprocess::ipcdetail::shm_named_recursive_mutex::unlock()
```

AST · строки 223–224

```
224 Вызывает this->mutex()->unlock()
```

<a id="sym-1672653"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 226 · function

```
bool boost::interprocess::ipcdetail::shm_named_recursive_mutex::try_lock()
```

AST · строки 226–227

```
227 Возвращает this->mutex()->try_lock()
```

<a id="sym-1672654"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 230 · function

```
bool boost::interprocess::ipcdetail::shm_named_recursive_mutex::timed_lock(const TimePoint & abs_time)
```

AST · строки 230–231

```
231 Возвращает this->mutex()->timed_lock(abs_time)
```

<a id="sym-1672655"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 233 · function

```
bool boost::interprocess::ipcdetail::shm_named_recursive_mutex::remove(const char * name)
```

Возвращает результат shared_memory_object::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–234

```
234 Возвращает shared_memory_object::remove(name)
```

<a id="sym-1672656"></a>

## boost::interprocess::ipcdetail::shm_named_recursive_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_recursive_mutex.hpp, строка 238 · function

```
bool boost::interprocess::ipcdetail::shm_named_recursive_mutex::remove(const wchar_t * name)
```

Возвращает результат shared_memory_object::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–239

```
239 Возвращает shared_memory_object::remove(name)
```

<a id="sym-1672657"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 42 · prototype

```
boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672658"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 43 · prototype

```
boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore(const shm_named_semaphore &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672659"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 44 · prototype

```
shm_named_semaphore & boost::interprocess::ipcdetail::shm_named_semaphore::operator =(const shm_named_semaphore &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672660"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 48 · prototype

```
boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore(create_only_t,const char * name,unsigned int initialCount,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672677)

<a id="sym-1672661"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 50 · prototype

```
boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore(open_or_create_t,const char * name,unsigned int initialCount,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672678)

<a id="sym-1672662"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 52 · prototype

```
boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore(open_only_t,const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672679)

<a id="sym-1672663"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 56 · prototype

```
boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore(create_only_t,const wchar_t * name,unsigned int initialCount,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672680)

<a id="sym-1672664"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 58 · prototype

```
boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore(open_or_create_t,const wchar_t * name,unsigned int initialCount,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672681)

<a id="sym-1672665"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 60 · prototype

```
boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore(open_only_t,const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672682)

<a id="sym-1672666"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::~shm_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 64 · prototype

```
boost::interprocess::ipcdetail::shm_named_semaphore::~shm_named_semaphore()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672675)

<a id="sym-1672667"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 66 · prototype

```
void boost::interprocess::ipcdetail::shm_named_semaphore::post()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672683)

<a id="sym-1672668"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 67 · prototype

```
void boost::interprocess::ipcdetail::shm_named_semaphore::wait()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672684)

<a id="sym-1672669"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 68 · prototype

```
bool boost::interprocess::ipcdetail::shm_named_semaphore::try_wait()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672685)

<a id="sym-1672670"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 69 · prototype

```
bool boost::interprocess::ipcdetail::shm_named_semaphore::timed_wait(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672686)

<a id="sym-1672671"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 71 · prototype

```
bool boost::interprocess::ipcdetail::shm_named_semaphore::remove(const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672687)

<a id="sym-1672672"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 75 · prototype

```
bool boost::interprocess::ipcdetail::shm_named_semaphore::remove(const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672688)

<a id="sym-1672673"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 82 · prototype

```
void boost::interprocess::ipcdetail::shm_named_semaphore::dont_close_on_destruction()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672676)

<a id="sym-1672674"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 84 · function

```
interprocess_semaphore * boost::interprocess::ipcdetail::shm_named_semaphore::semaphore() const
```

AST · строки 84–85

```
85 Возвращает static_cast<interprocess_semaphore*>(m_shmem.get_user_address())
```

<a id="sym-1672675"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::~shm_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 93 · function

```
boost::interprocess::ipcdetail::shm_named_semaphore::~shm_named_semaphore()
```

AST · строки 93–94

```
94 Пустое тело функции.
```

<a id="sym-1672676"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 96 · function

```
void boost::interprocess::ipcdetail::shm_named_semaphore::dont_close_on_destruction()
```

Передаёт управление interprocess_tester::dont_close_on_destruction с аргументами m_shmem. Сам вызов записан как отдельная инструкция.

AST · строки 96–97

```
97 Вызывает interprocess_tester::dont_close_on_destruction(m_shmem)
```

<a id="sym-1672677"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 99 · function

```
boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore(create_only_t,const char * name,unsigned int initialCount,const permissions & perm)
```

AST · строки 99–109

```
101 Инициализирует — : m_shmem (create_only ,name ,sizeof(interprocess_semaphore) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(DoCreate, initialCount) ,perm)
109 Пустое тело функции.
```

<a id="sym-1672678"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 111 · function

```
boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore(open_or_create_t,const char * name,unsigned int initialCount,const permissions & perm)
```

AST · строки 111–121

```
113 Инициализирует — : m_shmem (open_or_create ,name ,sizeof(interprocess_semaphore) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(DoOpenOrCreate, initialCount) ,perm)
121 Пустое тело функции.
```

<a id="sym-1672679"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 123 · function

```
boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore(open_only_t,const char * name)
```

AST · строки 123–130

```
125 Инициализирует — : m_shmem (open_only ,name ,read_write ,0 ,construct_func_t(DoOpen, 0))
130 Пустое тело функции.
```

<a id="sym-1672680"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 134 · function

```
boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore(create_only_t,const wchar_t * name,unsigned int initialCount,const permissions & perm)
```

AST · строки 134–144

```
136 Инициализирует — : m_shmem (create_only ,name ,sizeof(interprocess_semaphore) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(DoCreate, initialCount) ,perm)
144 Пустое тело функции.
```

<a id="sym-1672681"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 146 · function

```
boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore(open_or_create_t,const wchar_t * name,unsigned int initialCount,const permissions & perm)
```

AST · строки 146–156

```
148 Инициализирует — : m_shmem (open_or_create ,name ,sizeof(interprocess_semaphore) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(DoOpenOrCreate, initialCount) ,perm)
156 Пустое тело функции.
```

<a id="sym-1672682"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 158 · function

```
boost::interprocess::ipcdetail::shm_named_semaphore::shm_named_semaphore(open_only_t,const wchar_t * name)
```

AST · строки 158–165

```
160 Инициализирует — : m_shmem (open_only ,name ,read_write ,0 ,construct_func_t(DoOpen, 0))
165 Пустое тело функции.
```

<a id="sym-1672683"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 169 · function

```
void boost::interprocess::ipcdetail::shm_named_semaphore::post()
```

AST · строки 169–170

```
170 Вызывает semaphore()->post()
```

<a id="sym-1672684"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 172 · function

```
void boost::interprocess::ipcdetail::shm_named_semaphore::wait()
```

AST · строки 172–173

```
173 Вызывает semaphore()->wait()
```

<a id="sym-1672685"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 175 · function

```
bool boost::interprocess::ipcdetail::shm_named_semaphore::try_wait()
```

AST · строки 175–176

```
176 Возвращает semaphore()->try_wait()
```

<a id="sym-1672686"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 179 · function

```
bool boost::interprocess::ipcdetail::shm_named_semaphore::timed_wait(const TimePoint & abs_time)
```

AST · строки 179–180

```
180 Возвращает semaphore()->timed_wait(abs_time)
```

<a id="sym-1672687"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 182 · function

```
bool boost::interprocess::ipcdetail::shm_named_semaphore::remove(const char * name)
```

Возвращает результат shared_memory_object::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–183

```
183 Возвращает shared_memory_object::remove(name)
```

<a id="sym-1672688"></a>

## boost::interprocess::ipcdetail::shm_named_semaphore::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_semaphore.hpp, строка 187 · function

```
bool boost::interprocess::ipcdetail::shm_named_semaphore::remove(const wchar_t * name)
```

Возвращает результат shared_memory_object::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–188

```
188 Возвращает shared_memory_object::remove(name)
```

<a id="sym-1672689"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 51 · prototype

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672690"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 52 · prototype

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(const named_upgradable_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672691"></a>

## boost::interprocess::named_upgradable_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 53 · prototype

```
named_upgradable_mutex & boost::interprocess::named_upgradable_mutex::operator =(const named_upgradable_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672692"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 60 · prototype

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(create_only_t,const char * name,const permissions & perm=permissions ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672283) · [вариант 2](symbols-1673.md#sym-1672720)

Комментарий исходника

```
!Creates a global upgradable mutex with a name.
!If the upgradable mutex can't be created throws interprocess_exception
```

<a id="sym-1672693"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 67 · prototype

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(open_or_create_t,const char * name,const permissions & perm=permissions ())
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672284) · [вариант 2](symbols-1673.md#sym-1672721)

Комментарий исходника

```
!Opens or creates a global upgradable mutex with a name, and an initial count.
!If the upgradable mutex is created, this call is equivalent to
!named_upgradable_mutex(create_only_t, ...)
!If the upgradable mutex is already created, this call is equivalent to
!named_upgradable_mutex(open_only_t, ... ).
```

<a id="sym-1672694"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 73 · prototype

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(open_only_t,const char * name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672285) · [вариант 2](symbols-1673.md#sym-1672722)

Комментарий исходника

```
!Opens a global upgradable mutex with a name if that upgradable mutex
!is previously.
!created. If it is not previously created this function throws
!interprocess_exception.
```

<a id="sym-1672695"></a>

## boost::interprocess::named_upgradable_mutex::~named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 81 · prototype

```
boost::interprocess::named_upgradable_mutex::~named_upgradable_mutex()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672282) · [вариант 2](symbols-1673.md#sym-1672719)

Комментарий исходника

```
!Destroys *this and indicates that the calling process is finished using
!the resource. The destructor function will deallocate
!any system resources allocated by the system for use by this process for
!this resource. The resource can still be opened again calling
!the open constructor overload. To erase the resource from the system
!use remove().
```

<a id="sym-1672696"></a>

## boost::interprocess::named_upgradable_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 89 · prototype

```
void boost::interprocess::named_upgradable_mutex::lock()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672290) · [вариант 2](symbols-1673.md#sym-1672724)

Комментарий исходника

```
!Effects: The calling thread tries to obtain exclusive ownership of the mutex,
!   and if another thread has exclusive, sharable or upgradable ownership of
!   the mutex, it waits until it can obtain the ownership.
!Throws: interprocess_exception on error.
```

<a id="sym-1672697"></a>

## boost::interprocess::named_upgradable_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 97 · prototype

```
bool boost::interprocess::named_upgradable_mutex::try_lock()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672292) · [вариант 2](symbols-1673.md#sym-1672726)

Комментарий исходника

```
!Effects: The calling thread tries to acquire exclusive ownership of the mutex
!   without waiting. If no other thread has exclusive, sharable or upgradable
!   ownership of the mutex this succeeds.
!Returns: If it can acquire exclusive ownership immediately returns true.
!   If it has to wait, returns false.
!Throws: interprocess_exception on error.
```

<a id="sym-1672698"></a>

## boost::interprocess::named_upgradable_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 105 · prototype

```
bool boost::interprocess::named_upgradable_mutex::timed_lock(const TimePoint & abs_time)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672293) · [вариант 2](symbols-1673.md#sym-1672727)

Комментарий исходника

```
!Effects: The calling thread tries to acquire exclusive ownership of the mutex
!   waiting if necessary until no other thread has exclusive, sharable or
!   upgradable ownership of the mutex or abs_time is reached.
!Returns: If acquires exclusive ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
```

<a id="sym-1672699"></a>

## boost::interprocess::named_upgradable_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 110 · prototype

```
void boost::interprocess::named_upgradable_mutex::unlock()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672291) · [вариант 2](symbols-1673.md#sym-1672725)

Комментарий исходника

```
!Precondition: The thread must have exclusive ownership of the mutex.
!Effects: The calling thread releases the exclusive ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672700"></a>

## boost::interprocess::named_upgradable_mutex::lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 118 · prototype

```
void boost::interprocess::named_upgradable_mutex::lock_sharable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672298) · [вариант 2](symbols-1673.md#sym-1672732)

Комментарий исходника

```
!Effects: The calling thread tries to obtain sharable ownership of the mutex,
!   and if another thread has exclusive ownership of the mutex,
!   waits until it can obtain the ownership.
!Throws: interprocess_exception on error.
```

<a id="sym-1672701"></a>

## boost::interprocess::named_upgradable_mutex::try_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 126 · prototype

```
bool boost::interprocess::named_upgradable_mutex::try_lock_sharable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672300) · [вариант 2](symbols-1673.md#sym-1672734)

Комментарий исходника

```
!Effects: The calling thread tries to acquire sharable ownership of the mutex
!   without waiting. If no other thread has exclusive ownership
!   of the mutex this succeeds.
!Returns: If it can acquire sharable ownership immediately returns true. If it
!   has to wait, returns false.
!Throws: interprocess_exception on error.
```

<a id="sym-1672702"></a>

## boost::interprocess::named_upgradable_mutex::timed_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 134 · prototype

```
bool boost::interprocess::named_upgradable_mutex::timed_lock_sharable(const TimePoint & abs_time)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672301) · [вариант 2](symbols-1673.md#sym-1672735)

Комментарий исходника

```
!Effects: The calling thread tries to acquire sharable ownership of the mutex
!   waiting if necessary until no other thread has exclusive
!   ownership of the mutex or abs_time is reached.
!Returns: If acquires sharable ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
```

<a id="sym-1672703"></a>

## boost::interprocess::named_upgradable_mutex::unlock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 139 · prototype

```
void boost::interprocess::named_upgradable_mutex::unlock_sharable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672299) · [вариант 2](symbols-1673.md#sym-1672733)

Комментарий исходника

```
!Precondition: The thread must have sharable ownership of the mutex.
!Effects: The calling thread releases the sharable ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672704"></a>

## boost::interprocess::named_upgradable_mutex::lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 147 · prototype

```
void boost::interprocess::named_upgradable_mutex::lock_upgradable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672294) · [вариант 2](symbols-1673.md#sym-1672728)

Комментарий исходника

```
!Effects: The calling thread tries to obtain upgradable ownership of the mutex,
!   and if another thread has exclusive or upgradable ownership of the mutex,
!   waits until it can obtain the ownership.
!Throws: interprocess_exception on error.
```

<a id="sym-1672705"></a>

## boost::interprocess::named_upgradable_mutex::try_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 155 · prototype

```
bool boost::interprocess::named_upgradable_mutex::try_lock_upgradable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672296) · [вариант 2](symbols-1673.md#sym-1672730)

Комментарий исходника

```
!Effects: The calling thread tries to acquire upgradable ownership of the mutex
!   without waiting. If no other thread has exclusive or upgradable ownership
!   of the mutex this succeeds.
!Returns: If it can acquire upgradable ownership immediately returns true.
!   If it has to wait, returns false.
!Throws: interprocess_exception on error.
```

<a id="sym-1672706"></a>

## boost::interprocess::named_upgradable_mutex::timed_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 163 · prototype

```
bool boost::interprocess::named_upgradable_mutex::timed_lock_upgradable(const TimePoint & abs_time)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672297) · [вариант 2](symbols-1673.md#sym-1672731)

Комментарий исходника

```
!Effects: The calling thread tries to acquire upgradable ownership of the mutex
!   waiting if necessary until no other thread has exclusive or upgradable
!   ownership of the mutex or abs_time is reached.
!Returns: If acquires upgradable ownership, returns true. Otherwise returns false.
!Throws: interprocess_exception on error.
```

<a id="sym-1672707"></a>

## boost::interprocess::named_upgradable_mutex::unlock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 168 · prototype

```
void boost::interprocess::named_upgradable_mutex::unlock_upgradable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672295) · [вариант 2](symbols-1673.md#sym-1672729)

Комментарий исходника

```
!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The calling thread releases the upgradable ownership of the mutex.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672708"></a>

## boost::interprocess::named_upgradable_mutex::unlock_and_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 176 · prototype

```
void boost::interprocess::named_upgradable_mutex::unlock_and_lock_upgradable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672302) · [вариант 2](symbols-1673.md#sym-1672736)

Комментарий исходника

```
!Precondition: The thread must have exclusive ownership of the mutex.
!Effects: The thread atomically releases exclusive ownership and acquires
!   upgradable ownership. This operation is non-blocking.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672709"></a>

## boost::interprocess::named_upgradable_mutex::unlock_and_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 182 · prototype

```
void boost::interprocess::named_upgradable_mutex::unlock_and_lock_sharable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672303) · [вариант 2](symbols-1673.md#sym-1672737)

Комментарий исходника

```
!Precondition: The thread must have exclusive ownership of the mutex.
!Effects: The thread atomically releases exclusive ownership and acquires
!   sharable ownership. This operation is non-blocking.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672710"></a>

## boost::interprocess::named_upgradable_mutex::unlock_upgradable_and_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 188 · prototype

```
void boost::interprocess::named_upgradable_mutex::unlock_upgradable_and_lock_sharable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672304) · [вариант 2](symbols-1673.md#sym-1672738)

Комментарий исходника

```
!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The thread atomically releases upgradable ownership and acquires
!   sharable ownership. This operation is non-blocking.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672711"></a>

## boost::interprocess::named_upgradable_mutex::unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 197 · prototype

```
void boost::interprocess::named_upgradable_mutex::unlock_upgradable_and_lock()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672305) · [вариант 2](symbols-1673.md#sym-1672739)

Комментарий исходника

```
!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The thread atomically releases upgradable ownership and acquires
!   exclusive ownership. This operation will block until all threads with
!   sharable ownership release it.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672712"></a>

## boost::interprocess::named_upgradable_mutex::try_unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 205 · prototype

```
bool boost::interprocess::named_upgradable_mutex::try_unlock_upgradable_and_lock()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672306) · [вариант 2](symbols-1673.md#sym-1672740)

Комментарий исходника

```
!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The thread atomically releases upgradable ownership and tries to
!   acquire exclusive ownership. This operation will fail if there are threads
!   with sharable ownership, but it will maintain upgradable ownership.
!Returns: If acquires exclusive ownership, returns true. Otherwise returns false.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672713"></a>

## boost::interprocess::named_upgradable_mutex::timed_unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 215 · prototype

```
bool boost::interprocess::named_upgradable_mutex::timed_unlock_upgradable_and_lock(const TimePoint & abs_time)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672307) · [вариант 2](symbols-1673.md#sym-1672741)

Комментарий исходника

```
!Precondition: The thread must have upgradable ownership of the mutex.
!Effects: The thread atomically releases upgradable ownership and tries to acquire
!   exclusive ownership, waiting if necessary until abs_time. This operation will
!   fail if there are threads with sharable ownership or timeout reaches, but it
!   will maintain upgradable ownership.
!Returns: If acquires exclusive ownership, returns true. Otherwise returns false.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672714"></a>

## boost::interprocess::named_upgradable_mutex::try_unlock_sharable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 223 · prototype

```
bool boost::interprocess::named_upgradable_mutex::try_unlock_sharable_and_lock()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672308) · [вариант 2](symbols-1673.md#sym-1672742)

Комментарий исходника

```
!Precondition: The thread must have sharable ownership of the mutex.
!Effects: The thread atomically releases sharable ownership and tries to acquire
!   exclusive ownership. This operation will fail if there are threads with sharable
!   or upgradable ownership, but it will maintain sharable ownership.
!Returns: If acquires exclusive ownership, returns true. Otherwise returns false.
!Throws: An exception derived from interprocess_exception on error.
```

<a id="sym-1672715"></a>

## boost::interprocess::named_upgradable_mutex::try_unlock_sharable_and_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 225 · prototype

```
bool boost::interprocess::named_upgradable_mutex::try_unlock_sharable_and_lock_upgradable()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672309) · [вариант 2](symbols-1673.md#sym-1672743)

<a id="sym-1672716"></a>

## boost::interprocess::named_upgradable_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 229 · prototype

```
bool boost::interprocess::named_upgradable_mutex::remove(const char * name)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672310) · [вариант 2](symbols-1673.md#sym-1672744)

Комментарий исходника

```
!Erases a named upgradable mutex from the system.
!Returns false on error. Never throws.
```

<a id="sym-1672717"></a>

## boost::interprocess::named_upgradable_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 234 · prototype

```
void boost::interprocess::named_upgradable_mutex::dont_close_on_destruction()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1673.md#sym-1672289) · [вариант 2](symbols-1673.md#sym-1672723)

<a id="sym-1672718"></a>

## boost::interprocess::named_upgradable_mutex::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 236 · function

```
interprocess_upgradable_mutex * boost::interprocess::named_upgradable_mutex::mutex() const
```

AST · строки 236–237

```
237 Возвращает static_cast<interprocess_upgradable_mutex*>(m_shmem.get_user_address())
```

<a id="sym-1672719"></a>

## boost::interprocess::named_upgradable_mutex::~named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 247 · function

```
boost::interprocess::named_upgradable_mutex::~named_upgradable_mutex()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 247–248

```
248 Пустое тело функции.
```

<a id="sym-1672720"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 250 · function

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(create_only_t,const char * name,const permissions & perm)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 250–260

```
252 Инициализирует — : m_shmem (create_only_t() ,name ,sizeof(interprocess_upgradable_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(ipcdetail::DoCreate) ,perm)
260 Пустое тело функции.
```

<a id="sym-1672721"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 262 · function

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(open_or_create_t,const char * name,const permissions & perm)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 262–272

```
264 Инициализирует — : m_shmem (open_or_create_t() ,name ,sizeof(interprocess_upgradable_mutex) + open_create_impl_t::ManagedOpenOrCreateUserOffset ,read_write ,0 ,construct_func_t(ipcdetail::DoOpenOrCreate) ,perm)
272 Пустое тело функции.
```

<a id="sym-1672722"></a>

## boost::interprocess::named_upgradable_mutex::named_upgradable_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 274 · function

```
boost::interprocess::named_upgradable_mutex::named_upgradable_mutex(open_only_t,const char * name)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 274–281

```
276 Инициализирует — : m_shmem (open_only_t() ,name ,read_write ,0 ,construct_func_t(ipcdetail::DoOpen))
281 Пустое тело функции.
```

<a id="sym-1672723"></a>

## boost::interprocess::named_upgradable_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 283 · function

```
void boost::interprocess::named_upgradable_mutex::dont_close_on_destruction()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

Передаёт управление ipcdetail::interprocess_tester::dont_close_on_destruction с аргументами m_shmem. Сам вызов записан как отдельная инструкция.

AST · строки 283–284

```
284 Вызывает ipcdetail::interprocess_tester::dont_close_on_destruction(m_shmem)
```

<a id="sym-1672724"></a>

## boost::interprocess::named_upgradable_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 286 · function

```
void boost::interprocess::named_upgradable_mutex::lock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 286–287

```
287 Вызывает this->mutex()->lock()
```

<a id="sym-1672725"></a>

## boost::interprocess::named_upgradable_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 289 · function

```
void boost::interprocess::named_upgradable_mutex::unlock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 289–290

```
290 Вызывает this->mutex()->unlock()
```

<a id="sym-1672726"></a>

## boost::interprocess::named_upgradable_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 292 · function

```
bool boost::interprocess::named_upgradable_mutex::try_lock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 292–293

```
293 Возвращает this->mutex()->try_lock()
```

<a id="sym-1672727"></a>

## boost::interprocess::named_upgradable_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 296 · function

```
bool boost::interprocess::named_upgradable_mutex::timed_lock(const TimePoint & abs_time)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 296–297

```
297 Возвращает this->mutex()->timed_lock(abs_time)
```

<a id="sym-1672728"></a>

## boost::interprocess::named_upgradable_mutex::lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 299 · function

```
void boost::interprocess::named_upgradable_mutex::lock_upgradable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 299–300

```
300 Вызывает this->mutex()->lock_upgradable()
```

<a id="sym-1672729"></a>

## boost::interprocess::named_upgradable_mutex::unlock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 302 · function

```
void boost::interprocess::named_upgradable_mutex::unlock_upgradable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 302–303

```
303 Вызывает this->mutex()->unlock_upgradable()
```

<a id="sym-1672730"></a>

## boost::interprocess::named_upgradable_mutex::try_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 305 · function

```
bool boost::interprocess::named_upgradable_mutex::try_lock_upgradable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 305–306

```
306 Возвращает this->mutex()->try_lock_upgradable()
```

<a id="sym-1672731"></a>

## boost::interprocess::named_upgradable_mutex::timed_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 309 · function

```
bool boost::interprocess::named_upgradable_mutex::timed_lock_upgradable(const TimePoint & abs_time)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 309–310

```
310 Возвращает this->mutex()->timed_lock_upgradable(abs_time)
```

<a id="sym-1672732"></a>

## boost::interprocess::named_upgradable_mutex::lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 312 · function

```
void boost::interprocess::named_upgradable_mutex::lock_sharable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 312–313

```
313 Вызывает this->mutex()->lock_sharable()
```

<a id="sym-1672733"></a>

## boost::interprocess::named_upgradable_mutex::unlock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 315 · function

```
void boost::interprocess::named_upgradable_mutex::unlock_sharable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 315–316

```
316 Вызывает this->mutex()->unlock_sharable()
```

<a id="sym-1672734"></a>

## boost::interprocess::named_upgradable_mutex::try_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 318 · function

```
bool boost::interprocess::named_upgradable_mutex::try_lock_sharable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 318–319

```
319 Возвращает this->mutex()->try_lock_sharable()
```

<a id="sym-1672735"></a>

## boost::interprocess::named_upgradable_mutex::timed_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 322 · function

```
bool boost::interprocess::named_upgradable_mutex::timed_lock_sharable(const TimePoint & abs_time)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 322–323

```
323 Возвращает this->mutex()->timed_lock_sharable(abs_time)
```

<a id="sym-1672736"></a>

## boost::interprocess::named_upgradable_mutex::unlock_and_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 325 · function

```
void boost::interprocess::named_upgradable_mutex::unlock_and_lock_upgradable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 325–326

```
326 Вызывает this->mutex()->unlock_and_lock_upgradable()
```

<a id="sym-1672737"></a>

## boost::interprocess::named_upgradable_mutex::unlock_and_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 328 · function

```
void boost::interprocess::named_upgradable_mutex::unlock_and_lock_sharable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 328–329

```
329 Вызывает this->mutex()->unlock_and_lock_sharable()
```

<a id="sym-1672738"></a>

## boost::interprocess::named_upgradable_mutex::unlock_upgradable_and_lock_sharable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 331 · function

```
void boost::interprocess::named_upgradable_mutex::unlock_upgradable_and_lock_sharable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 331–332

```
332 Вызывает this->mutex()->unlock_upgradable_and_lock_sharable()
```

<a id="sym-1672739"></a>

## boost::interprocess::named_upgradable_mutex::unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 334 · function

```
void boost::interprocess::named_upgradable_mutex::unlock_upgradable_and_lock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 334–335

```
335 Вызывает this->mutex()->unlock_upgradable_and_lock()
```

<a id="sym-1672740"></a>

## boost::interprocess::named_upgradable_mutex::try_unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 337 · function

```
bool boost::interprocess::named_upgradable_mutex::try_unlock_upgradable_and_lock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 337–338

```
338 Возвращает this->mutex()->try_unlock_upgradable_and_lock()
```

<a id="sym-1672741"></a>

## boost::interprocess::named_upgradable_mutex::timed_unlock_upgradable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 341 · function

```
bool boost::interprocess::named_upgradable_mutex::timed_unlock_upgradable_and_lock(const TimePoint & abs_time)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 341–342

```
342 Возвращает this->mutex()->timed_unlock_upgradable_and_lock(abs_time)
```

<a id="sym-1672742"></a>

## boost::interprocess::named_upgradable_mutex::try_unlock_sharable_and_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 344 · function

```
bool boost::interprocess::named_upgradable_mutex::try_unlock_sharable_and_lock()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 344–345

```
345 Возвращает this->mutex()->try_unlock_sharable_and_lock()
```

<a id="sym-1672743"></a>

## boost::interprocess::named_upgradable_mutex::try_unlock_sharable_and_lock_upgradable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 347 · function

```
bool boost::interprocess::named_upgradable_mutex::try_unlock_sharable_and_lock_upgradable()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

AST · строки 347–348

```
348 Возвращает this->mutex()->try_unlock_sharable_and_lock_upgradable()
```

<a id="sym-1672744"></a>

## boost::interprocess::named_upgradable_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/shm/named_upgradable_mutex.hpp, строка 350 · function

```
bool boost::interprocess::named_upgradable_mutex::remove(const char * name)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_INTERPROCESS_NAMED_UPGRADABLE_MUTEX_HPP
#if !defined(BOOST_INTERPROCESS_DOXYGEN_INVOKED)
```

Возвращает результат shared_memory_object::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–351

```
351 Возвращает shared_memory_object::remove(name)
```

<a id="sym-1672745"></a>

## boost::interprocess::ipcdetail::spin_condition::spin_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 42 · prototype

```
boost::interprocess::ipcdetail::spin_condition::spin_condition(const spin_condition &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672746"></a>

## boost::interprocess::ipcdetail::spin_condition::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 43 · prototype

```
spin_condition & boost::interprocess::ipcdetail::spin_condition::operator =(const spin_condition &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672747"></a>

## boost::interprocess::ipcdetail::spin_condition::spin_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 46 · function

```
boost::interprocess::ipcdetail::spin_condition::spin_condition()
```

AST · строки 46–53

```
51 Записывает в m_command значение SLEEP
52 Записывает в m_num_waiters значение 0
```

<a id="sym-1672748"></a>

## boost::interprocess::ipcdetail::spin_condition::~spin_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 55 · function

```
boost::interprocess::ipcdetail::spin_condition::~spin_condition()
```

Передаёт управление this->notify_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 55–60

```
59 Вызывает this->notify_all()
```

<a id="sym-1672749"></a>

## boost::interprocess::ipcdetail::spin_condition::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 62 · function

```
void boost::interprocess::ipcdetail::spin_condition::notify_one()
```

Передаёт управление this->notify с аргументами NOTIFY_ONE. Сам вызов записан как отдельная инструкция.

AST · строки 62–63

```
63 Вызывает this->notify(NOTIFY_ONE)
```

<a id="sym-1672750"></a>

## boost::interprocess::ipcdetail::spin_condition::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 65 · function

```
void boost::interprocess::ipcdetail::spin_condition::notify_all()
```

Передаёт управление this->notify с аргументами NOTIFY_ALL. Сам вызов записан как отдельная инструкция.

AST · строки 65–66

```
66 Вызывает this->notify(NOTIFY_ALL)
```

<a id="sym-1672751"></a>

## boost::interprocess::ipcdetail::spin_condition::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 69 · function

```
void boost::interprocess::ipcdetail::spin_condition::wait(L & lock)
```

AST · строки 69–74

```
71 Если (!lock)
72   Выбрасывает исключение — throw lock_exception();
73 Операция — this->do_timed_wait_impl<false>(ustime(0u), *lock.mutex())
```

<a id="sym-1672752"></a>

## boost::interprocess::ipcdetail::spin_condition::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 77 · function

```
void boost::interprocess::ipcdetail::spin_condition::wait(L & lock,Pr pred)
```

AST · строки 77–84

```
79 Если (!lock)
80   Выбрасывает исключение — throw lock_exception();
82 Цикл с условием — while (!pred())
83   Операция — this->do_timed_wait_impl<false>(ustime(0u), *lock.mutex())
```

<a id="sym-1672753"></a>

## boost::interprocess::ipcdetail::spin_condition::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 87 · function

```
bool boost::interprocess::ipcdetail::spin_condition::timed_wait(L & lock,const TimePoint & abs_time)
```

AST · строки 87–97

```
89 Если (!lock)
90   Выбрасывает исключение — throw lock_exception();
92 Если (is_pos_infinity(abs_time))
93   Вызывает this->wait(lock)
94   Возвращает true
96 Возвращает this->do_timed_wait_impl<true>(abs_time, *lock.mutex())
```

<a id="sym-1672754"></a>

## boost::interprocess::ipcdetail::spin_condition::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 100 · function

```
bool boost::interprocess::ipcdetail::spin_condition::timed_wait(L & lock,const TimePoint & abs_time,Pr pred)
```

AST · строки 100–114

```
102 Если (!lock)
103   Выбрасывает исключение — throw lock_exception();
105 Если (is_pos_infinity(abs_time))
106   Вызывает this->wait(lock, pred)
107   Возвращает true
109 Цикл с условием — while (!pred())
110   Если (!this->do_timed_wait_impl<true>(abs_time, *lock.mutex()))
111     Возвращает pred()
113 Возвращает true
```

<a id="sym-1672755"></a>

## boost::interprocess::ipcdetail::spin_condition::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 117 · function

```
cv_status boost::interprocess::ipcdetail::spin_condition::wait_until(L & lock,const TimePoint & abs_time)
```

AST · строки 117–118

```
118 Возвращает this->timed_wait(lock, abs_time) ? cv_status::no_timeout : cv_status::timeout
```

<a id="sym-1672756"></a>

## boost::interprocess::ipcdetail::spin_condition::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 121 · function

```
bool boost::interprocess::ipcdetail::spin_condition::wait_until(L & lock,const TimePoint & abs_time,Pr pred)
```

Возвращает результат this->timed_wait с аргументами lock, abs_time, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–122

```
122 Возвращает this->timed_wait(lock, abs_time, pred)
```

<a id="sym-1672757"></a>

## boost::interprocess::ipcdetail::spin_condition::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 125 · function

```
cv_status boost::interprocess::ipcdetail::spin_condition::wait_for(L & lock,const Duration & dur)
```

AST · строки 125–126

```
126 Возвращает this->wait_until(lock, duration_to_ustime(dur))
```

<a id="sym-1672758"></a>

## boost::interprocess::ipcdetail::spin_condition::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 129 · function

```
bool boost::interprocess::ipcdetail::spin_condition::wait_for(L & lock,const Duration & dur,Pr pred)
```

AST · строки 129–130

```
130 Возвращает this->wait_until(lock, duration_to_ustime(dur), pred)
```

<a id="sym-1672759"></a>

## boost::interprocess::ipcdetail::spin_condition::do_timed_wait_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 135 · function

```
bool boost::interprocess::ipcdetail::spin_condition::do_timed_wait_impl(const TimePoint & abs_time,InterprocessMutex & mut)
```

AST · строки 135–240

```
137 Операция — typedef boost::interprocess::scoped_lock<spin_mutex> InternalLock;
142 Объявляет — InternalLock lock;
143 Вызывает get_lock(bool_<TimeoutEnabled>(), m_enter_mut, lock, abs_time)
145 Если (!lock)
146   Возвращает false
151 Вызывает atomic_inc32(const_cast<boost::uint32_t*>(&m_num_waiters))
154 Вызывает mut.unlock()
158 Объявляет — bool timed_out = false, unlock_enter_mut= false;
162 Цикл с условием — while(1)
165   Объявляет — spin_wait swait;
166   Цикл с условием — while(atomic_read32(&m_command) == SLEEP)
167     Вызывает swait.yield()
170     Если (TimeoutEnabled)
171       Операция — typedef typename microsec_clock<TimePoint>::time_point time_point;
172       Объявляет — time_point now = get_now<TimePoint>(bool_<TimeoutEnabled>());
174       Если (now >= abs_time)
177         Записывает в timed_out значение m_enter_mut.try_lock()
181         Если (!timed_out)
183           Переходит к следующей итерации — continue;
188         Выходит из ближайшего цикла или switch — break;
194   Если (TimeoutEnabled && timed_out)
196     Вызывает atomic_dec32(const_cast<boost::uint32_t*>(&m_num_waiters))
197     Записывает в unlock_enter_mut значение true
198     Выходит из ближайшего цикла или switch — break;
200   Иначе
201     Объявляет — boost::uint32_t result = atomic_cas32 (const_cast<boost::uint32_t*>(&m_command), SLEEP, NOTIFY_ONE);
203     Если (result == SLEEP)
206       Переходит к следующей итерации — continue;
208     Иначе
208       Если (result == NOTIFY_ONE)
213         Записывает в unlock_enter_mut значение true
214         Вызывает atomic_dec32(const_cast<boost::uint32_t*>(&m_num_waiters))
215         Выходит из ближайшего цикла или switch — break;
217       Иначе
220         Записывает в unlock_enter_mut значение 1 == atomic_dec32(const_cast<boost::uint32_t*>(&m_num_waiters))
223         Если (unlock_enter_mut)
224           Вызывает atomic_cas32(const_cast<boost::uint32_t*>(&m_command), SLEEP, NOTIFY_ALL)
226         Выходит из ближайшего цикла или switch — break;
233 Если (unlock_enter_mut)
234   Вызывает m_enter_mut.unlock()
238 Вызывает mut.lock()
239 Возвращает !timed_out
```

<a id="sym-1672760"></a>

## boost::interprocess::ipcdetail::spin_condition::get_now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 243 · function

```
microsec_clock<TimePoint>::time_point boost::interprocess::ipcdetail::spin_condition::get_now(bool_<true>)
```

AST · строки 243–244

```
244 Возвращает microsec_clock<TimePoint>::universal_time()
```

<a id="sym-1672761"></a>

## boost::interprocess::ipcdetail::spin_condition::get_now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 247 · function

```
microsec_clock<TimePoint>::time_point boost::interprocess::ipcdetail::spin_condition::get_now(bool_<false>)
```

AST с фрагментами · строки 247–248

```
248 Возвращает typename microsec_clock<TimePoint>::time_point()
```

<a id="sym-1672762"></a>

## boost::interprocess::ipcdetail::spin_condition::get_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 251 · function

```
void boost::interprocess::ipcdetail::spin_condition::get_lock(bool_<true>,Mutex & m,Lock & lck,const TimePoint & abs_time)
```

AST · строки 251–255

```
253 Объявляет — Lock dummy(m, abs_time);
254 Записывает в lck значение boost::move(dummy)
```

<a id="sym-1672763"></a>

## boost::interprocess::ipcdetail::spin_condition::get_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 258 · function

```
void boost::interprocess::ipcdetail::spin_condition::get_lock(bool_<false>,Mutex & m,Lock & lck,const TimePoint &)
```

AST · строки 258–262

```
260 Объявляет — Lock dummy(m);
261 Записывает в lck значение boost::move(dummy)
```

<a id="sym-1672764"></a>

## boost::interprocess::ipcdetail::spin_condition::notify

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/condition.hpp, строка 264 · function

```
void boost::interprocess::ipcdetail::spin_condition::notify(boost::uint32_t command)
```

AST · строки 264–285

```
271 Вызывает m_enter_mut.lock()
274 Если (!atomic_read32(&m_num_waiters))
275   Вызывает m_enter_mut.unlock()
276   Завершает вызов без значения
280 Объявляет — spin_wait swait;
281 Цикл с условием — while(SLEEP != atomic_cas32(const_cast<boost::uint32_t*>(&m_command), command, SLEEP))
282   Вызывает swait.yield()
```

<a id="sym-1672765"></a>

## boost::interprocess::barrier::barrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/interprocess_barrier.hpp, строка 25 · function

```
boost::interprocess::barrier::barrier(unsigned int count)
```

AST · строки 25–30

```
26 Инициализирует — : m_threshold(count), m_count(count), m_generation(0)
28 Если (count == 0)
29   Выбрасывает исключение — throw std::invalid_argument("count cannot be zero.");
```

<a id="sym-1672766"></a>

## boost::interprocess::barrier::~barrier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/interprocess_barrier.hpp, строка 32 · function

```
boost::interprocess::barrier::~barrier()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-1672767"></a>

## boost::interprocess::barrier::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/interprocess_barrier.hpp, строка 34 · function

```
bool boost::interprocess::barrier::wait()
```

AST · строки 34–50

```
36 Объявляет — scoped_lock<interprocess_mutex> lock(m_mutex);
37 Объявляет — unsigned int gen = m_generation;
39 Если (--m_count == 0)
40   Операция — m_generation++
41   Записывает в m_count значение m_threshold
42   Вызывает m_cond.notify_all()
43   Возвращает true
46 Цикл с условием — while (gen == m_generation)
47   Вызывает m_cond.wait(lock)
49 Возвращает false
```

<a id="sym-1672768"></a>

## boost::interprocess::ipcdetail::spin_mutex::spin_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 37 · prototype

```
boost::interprocess::ipcdetail::spin_mutex::spin_mutex(const spin_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672769"></a>

## boost::interprocess::ipcdetail::spin_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 38 · prototype

```
spin_mutex & boost::interprocess::ipcdetail::spin_mutex::operator =(const spin_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672770"></a>

## boost::interprocess::ipcdetail::spin_mutex::spin_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 41 · prototype

```
boost::interprocess::ipcdetail::spin_mutex::spin_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672782)

<a id="sym-1672771"></a>

## boost::interprocess::ipcdetail::spin_mutex::~spin_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 42 · prototype

```
boost::interprocess::ipcdetail::spin_mutex::~spin_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672783)

<a id="sym-1672772"></a>

## boost::interprocess::ipcdetail::spin_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 44 · prototype

```
void boost::interprocess::ipcdetail::spin_mutex::lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1672773"></a>

## boost::interprocess::ipcdetail::spin_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 45 · prototype

```
bool boost::interprocess::ipcdetail::spin_mutex::try_lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1672774"></a>

## boost::interprocess::ipcdetail::spin_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 47 · prototype

```
bool boost::interprocess::ipcdetail::spin_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672786)

<a id="sym-1672775"></a>

## boost::interprocess::ipcdetail::spin_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 49 · function

```
bool boost::interprocess::ipcdetail::spin_mutex::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–50

```
50 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1672776"></a>

## boost::interprocess::ipcdetail::spin_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 52 · function

```
bool boost::interprocess::ipcdetail::spin_mutex::try_lock_for(const Duration & dur)
```

AST · строки 52–53

```
53 Возвращает this->timed_lock(duration_to_ustime(dur))
```

<a id="sym-1672777"></a>

## boost::interprocess::ipcdetail::spin_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 55 · prototype

```
void boost::interprocess::ipcdetail::spin_mutex::unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1672778"></a>

## boost::interprocess::ipcdetail::spin_mutex::take_ownership

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 56 · function

```
void boost::interprocess::ipcdetail::spin_mutex::take_ownership()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1672779"></a>

## boost::interprocess::ipcdetail::spin_mutex::common_lock_wrapper::common_lock_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 62 · function

```
boost::interprocess::ipcdetail::spin_mutex::common_lock_wrapper::common_lock_wrapper(spin_mutex & sp)
```

AST · строки 62–64

```
63 Инициализирует — : m_sp(sp)
64 Пустое тело функции.
```

<a id="sym-1672780"></a>

## boost::interprocess::ipcdetail::spin_mutex::common_lock_wrapper::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 66 · function

```
void boost::interprocess::ipcdetail::spin_mutex::common_lock_wrapper::lock()
```

Передаёт управление ipcdetail::try_based_lock с аргументами m_sp. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает ipcdetail::try_based_lock(m_sp)
```

<a id="sym-1672781"></a>

## boost::interprocess::ipcdetail::spin_mutex::common_lock_wrapper::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 72 · function

```
bool boost::interprocess::ipcdetail::spin_mutex::common_lock_wrapper::timed_lock(const TimePoint & abs_time)
```

Возвращает результат m_sp.timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–73

```
73 Возвращает m_sp.timed_lock(abs_time)
```

<a id="sym-1672782"></a>

## boost::interprocess::ipcdetail::spin_mutex::spin_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 79 · function

```
boost::interprocess::ipcdetail::spin_mutex::spin_mutex()
```

AST · строки 79–85

```
80 Инициализирует — : m_s(0)
81 Пустое тело функции.
```

<a id="sym-1672783"></a>

## boost::interprocess::ipcdetail::spin_mutex::~spin_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 87 · function

```
boost::interprocess::ipcdetail::spin_mutex::~spin_mutex()
```

AST · строки 87–90

```
88 Пустое тело функции.
```

<a id="sym-1672784"></a>

## boost::interprocess::ipcdetail::spin_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 92 · function

```
void boost::interprocess::ipcdetail::spin_mutex::lock(void)
```

AST · строки 92–96

```
94 Объявляет — common_lock_wrapper clw(*this);
95 Вызывает ipcdetail::timeout_when_locking_aware_lock(clw)
```

<a id="sym-1672785"></a>

## boost::interprocess::ipcdetail::spin_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 98 · function

```
bool boost::interprocess::ipcdetail::spin_mutex::try_lock(void)
```

AST · строки 98–102

```
100 Объявляет — boost::uint32_t prev_s = ipcdetail::atomic_cas32(const_cast<boost::uint32_t*>(&m_s), 1, 0);
101 Возвращает m_s == 1 && prev_s == 0
```

<a id="sym-1672786"></a>

## boost::interprocess::ipcdetail::spin_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 105 · function

```
bool boost::interprocess::ipcdetail::spin_mutex::timed_lock(const TimePoint & abs_time)
```

Возвращает результат ipcdetail::try_based_timed_lock с аргументами *this, abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–106

```
106 Возвращает ipcdetail::try_based_timed_lock(*this, abs_time)
```

<a id="sym-1672787"></a>

## boost::interprocess::ipcdetail::spin_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/mutex.hpp, строка 108 · function

```
void boost::interprocess::ipcdetail::spin_mutex::unlock(void)
```

AST · строки 108–109

```
109 Вызывает ipcdetail::atomic_cas32(const_cast<boost::uint32_t*>(&m_s), 0, 1)
```

<a id="sym-1672788"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::spin_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 56 · prototype

```
boost::interprocess::ipcdetail::spin_recursive_mutex::spin_recursive_mutex(const spin_recursive_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672789"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 57 · prototype

```
spin_recursive_mutex & boost::interprocess::ipcdetail::spin_recursive_mutex::operator =(const spin_recursive_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672790"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::spin_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 60 · prototype

```
boost::interprocess::ipcdetail::spin_recursive_mutex::spin_recursive_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672799)

<a id="sym-1672791"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::~spin_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 61 · prototype

```
boost::interprocess::ipcdetail::spin_recursive_mutex::~spin_recursive_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672800)

<a id="sym-1672792"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 63 · prototype

```
void boost::interprocess::ipcdetail::spin_recursive_mutex::lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672801)

<a id="sym-1672793"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 64 · prototype

```
bool boost::interprocess::ipcdetail::spin_recursive_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672802)

<a id="sym-1672794"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 66 · prototype

```
bool boost::interprocess::ipcdetail::spin_recursive_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672803)

<a id="sym-1672795"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 68 · function

```
bool boost::interprocess::ipcdetail::spin_recursive_mutex::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–69

```
69 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1672796"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 71 · function

```
bool boost::interprocess::ipcdetail::spin_recursive_mutex::try_lock_for(const Duration & dur)
```

AST · строки 71–72

```
72 Возвращает this->timed_lock(duration_to_ustime(dur))
```

<a id="sym-1672797"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 74 · prototype

```
void boost::interprocess::ipcdetail::spin_recursive_mutex::unlock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672804)

<a id="sym-1672798"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::take_ownership

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 75 · prototype

```
void boost::interprocess::ipcdetail::spin_recursive_mutex::take_ownership()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672805)

<a id="sym-1672799"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::spin_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 83 · function

```
boost::interprocess::ipcdetail::spin_recursive_mutex::spin_recursive_mutex()
```

AST · строки 83–84

```
84 Инициализирует — : m_nLockCount(0), m_nOwner(ipcdetail::get_invalid_systemwide_thread_id())
84 Пустое тело функции.
```

<a id="sym-1672800"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::~spin_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 86 · function

```
boost::interprocess::ipcdetail::spin_recursive_mutex::~spin_recursive_mutex()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1672801"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 88 · function

```
void boost::interprocess::ipcdetail::spin_recursive_mutex::lock()
```

AST · строки 88–106

```
90 Операция — typedef ipcdetail::OS_systemwide_thread_id_t handle_t;
91 Объявляет — const handle_t thr_id(ipcdetail::get_current_systemwide_thread_id());
92 Объявляет — handle_t old_id;
93 Вызывает ipcdetail::systemwide_thread_id_copy(m_nOwner, old_id)
94 Если (ipcdetail::equal_systemwide_thread_id(thr_id , old_id))
95   Если ((unsigned int)(m_nLockCount+1) == 0)
97     Выбрасывает исключение — throw interprocess_exception("boost::interprocess::spin_recursive_mutex recursive lock overflow");
99   Операция — ++m_nLockCount
101 Иначе
102   Вызывает m_mutex.lock()
103   Вызывает ipcdetail::systemwide_thread_id_copy(thr_id, m_nOwner)
104   Записывает в m_nLockCount значение 1
```

<a id="sym-1672802"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 108 · function

```
bool boost::interprocess::ipcdetail::spin_recursive_mutex::try_lock()
```

AST · строки 108–128

```
110 Операция — typedef ipcdetail::OS_systemwide_thread_id_t handle_t;
111 Объявляет — handle_t thr_id(ipcdetail::get_current_systemwide_thread_id());
112 Объявляет — handle_t old_id;
113 Вызывает ipcdetail::systemwide_thread_id_copy(m_nOwner, old_id)
114 Если (ipcdetail::equal_systemwide_thread_id(thr_id , old_id))
115   Если ((unsigned int)(m_nLockCount+1) == 0)
117     Выбрасывает исключение — throw interprocess_exception("boost::interprocess::spin_recursive_mutex recursive lock overflow");
119   Операция — ++m_nLockCount
120   Возвращает true
122 Если (m_mutex.try_lock())
123   Вызывает ipcdetail::systemwide_thread_id_copy(thr_id, m_nOwner)
124   Записывает в m_nLockCount значение 1
125   Возвращает true
127 Возвращает false
```

<a id="sym-1672803"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 131 · function

```
bool boost::interprocess::ipcdetail::spin_recursive_mutex::timed_lock(const TimePoint & abs_time)
```

AST · строки 131–152

```
133 Операция — typedef ipcdetail::OS_systemwide_thread_id_t handle_t;
134 Объявляет — const handle_t thr_id(ipcdetail::get_current_systemwide_thread_id());
135 Объявляет — handle_t old_id;
136 Вызывает ipcdetail::systemwide_thread_id_copy(m_nOwner, old_id)
137 Если (ipcdetail::equal_systemwide_thread_id(thr_id , old_id))
138   Если ((unsigned int)(m_nLockCount+1) == 0)
140     Выбрасывает исключение — throw interprocess_exception("boost::interprocess::spin_recursive_mutex recursive lock overflow");
142   Операция — ++m_nLockCount
143   Возвращает true
146 Если (m_mutex.timed_lock(abs_time))
147   Вызывает ipcdetail::systemwide_thread_id_copy(thr_id, m_nOwner)
148   Записывает в m_nLockCount значение 1
149   Возвращает true
151 Возвращает false
```

<a id="sym-1672804"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 154 · function

```
void boost::interprocess::ipcdetail::spin_recursive_mutex::unlock()
```

AST · строки 154–169

```
156 Операция — typedef ipcdetail::OS_systemwide_thread_id_t handle_t;
157 Объявляет — handle_t old_id;
158 Вызывает ipcdetail::systemwide_thread_id_copy(m_nOwner, old_id)
159 Объявляет — const handle_t thr_id(ipcdetail::get_current_systemwide_thread_id());
160 Операция — (void)old_id
161 Операция — (void)thr_id
162 Вызывает BOOST_ASSERT(ipcdetail::equal_systemwide_thread_id(thr_id, old_id))
163 Операция — --m_nLockCount
164 Если (!m_nLockCount)
165   Объявляет — const handle_t new_id(ipcdetail::get_invalid_systemwide_thread_id());
166   Вызывает ipcdetail::systemwide_thread_id_copy(new_id, m_nOwner)
167   Вызывает m_mutex.unlock()
```

<a id="sym-1672805"></a>

## boost::interprocess::ipcdetail::spin_recursive_mutex::take_ownership

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/recursive_mutex.hpp, строка 171 · function

```
void boost::interprocess::ipcdetail::spin_recursive_mutex::take_ownership()
```

AST · строки 171–177

```
173 Операция — typedef ipcdetail::OS_systemwide_thread_id_t handle_t;
174 Записывает в this->m_nLockCount значение 1
175 Объявляет — const handle_t thr_id(ipcdetail::get_current_systemwide_thread_id());
176 Вызывает ipcdetail::systemwide_thread_id_copy(thr_id, m_nOwner)
```

<a id="sym-1672806"></a>

## boost::interprocess::ipcdetail::spin_semaphore::spin_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/semaphore.hpp, строка 36 · prototype

```
boost::interprocess::ipcdetail::spin_semaphore::spin_semaphore(const spin_semaphore &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672807"></a>

## boost::interprocess::ipcdetail::spin_semaphore::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/semaphore.hpp, строка 37 · prototype

```
spin_semaphore & boost::interprocess::ipcdetail::spin_semaphore::operator =(const spin_semaphore &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672808"></a>

## boost::interprocess::ipcdetail::spin_semaphore::spin_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/semaphore.hpp, строка 40 · prototype

```
boost::interprocess::ipcdetail::spin_semaphore::spin_semaphore(unsigned int initialCount)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672815)

<a id="sym-1672809"></a>

## boost::interprocess::ipcdetail::spin_semaphore::~spin_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/semaphore.hpp, строка 41 · prototype

```
boost::interprocess::ipcdetail::spin_semaphore::~spin_semaphore()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672814)

<a id="sym-1672810"></a>

## boost::interprocess::ipcdetail::spin_semaphore::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/semaphore.hpp, строка 43 · prototype

```
void boost::interprocess::ipcdetail::spin_semaphore::post()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672816)

<a id="sym-1672811"></a>

## boost::interprocess::ipcdetail::spin_semaphore::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/semaphore.hpp, строка 44 · prototype

```
void boost::interprocess::ipcdetail::spin_semaphore::wait()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672817)

<a id="sym-1672812"></a>

## boost::interprocess::ipcdetail::spin_semaphore::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/semaphore.hpp, строка 45 · prototype

```
bool boost::interprocess::ipcdetail::spin_semaphore::try_wait()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672818)

<a id="sym-1672813"></a>

## boost::interprocess::ipcdetail::spin_semaphore::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/semaphore.hpp, строка 46 · prototype

```
bool boost::interprocess::ipcdetail::spin_semaphore::timed_wait(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672819)

<a id="sym-1672814"></a>

## boost::interprocess::ipcdetail::spin_semaphore::~spin_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/semaphore.hpp, строка 54 · function

```
boost::interprocess::ipcdetail::spin_semaphore::~spin_semaphore()
```

AST · строки 54–55

```
55 Пустое тело функции.
```

<a id="sym-1672815"></a>

## boost::interprocess::ipcdetail::spin_semaphore::spin_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/semaphore.hpp, строка 57 · function

```
boost::interprocess::ipcdetail::spin_semaphore::spin_semaphore(unsigned int initialCount)
```

AST · строки 57–58

```
58 Вызывает ipcdetail::atomic_write32(&this->m_count, boost::uint32_t(initialCount))
```

<a id="sym-1672816"></a>

## boost::interprocess::ipcdetail::spin_semaphore::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/semaphore.hpp, строка 60 · function

```
void boost::interprocess::ipcdetail::spin_semaphore::post()
```

Передаёт управление ipcdetail::atomic_inc32 с аргументами &m_count. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает ipcdetail::atomic_inc32(&m_count)
```

<a id="sym-1672817"></a>

## boost::interprocess::ipcdetail::spin_semaphore::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/semaphore.hpp, строка 65 · function

```
void boost::interprocess::ipcdetail::spin_semaphore::wait()
```

AST · строки 65–69

```
67 Объявляет — ipcdetail::lock_to_wait<spin_semaphore> lw(*this);
68 Возвращает ipcdetail::try_based_lock(lw)
```

<a id="sym-1672818"></a>

## boost::interprocess::ipcdetail::spin_semaphore::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/semaphore.hpp, строка 71 · function

```
bool boost::interprocess::ipcdetail::spin_semaphore::try_wait()
```

AST · строки 71–74

```
73 Возвращает ipcdetail::atomic_add_unless32(&m_count, boost::uint32_t(-1), boost::uint32_t(0))
```

<a id="sym-1672819"></a>

## boost::interprocess::ipcdetail::spin_semaphore::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/semaphore.hpp, строка 77 · function

```
bool boost::interprocess::ipcdetail::spin_semaphore::timed_wait(const TimePoint & abs_time)
```

AST · строки 77–81

```
79 Объявляет — ipcdetail::lock_to_wait<spin_semaphore> lw(*this);
80 Возвращает ipcdetail::try_based_timed_lock(lw, abs_time)
```

<a id="sym-1672820"></a>

## _mm_pause

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/wait.hpp, строка 38 · prototype

```
void _mm_pause(void)
```

[Одноимённые определения макроса](macros.md#macro-2261)

<a id="sym-1672821"></a>

## __yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/wait.hpp, строка 43 · prototype

```
void __yield(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672822"></a>

## boost::interprocess::ipcdetail::num_core_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/wait.hpp, строка 79 · function

```
unsigned int boost::interprocess::ipcdetail::num_core_holder::get()
```

AST · строки 79–87

```
81 Если (!num_cores)
82   Возвращает ipcdetail::get_num_cores()
84 Иначе
85   Возвращает num_cores
```

<a id="sym-1672823"></a>

## boost::interprocess::spin_wait::spin_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/wait.hpp, строка 103 · function

```
boost::interprocess::spin_wait::spin_wait()
```

AST · строки 103–105

```
104 Инициализирует — : m_count_start(), m_ul_yield_only_counts(), m_k()
105 Пустое тело функции.
```

<a id="sym-1672824"></a>

## boost::interprocess::spin_wait::~spin_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/wait.hpp, строка 108 · function

```
boost::interprocess::spin_wait::~spin_wait()
```

AST · строки 108–114

```
110 Если (m_k)
111   Операция — std::cout << "final m_k: " << m_k << " system tick(us): " << ipcdetail::get_system_tick_us() << std::endl
```

<a id="sym-1672825"></a>

## boost::interprocess::spin_wait::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/wait.hpp, строка 117 · function

```
unsigned int boost::interprocess::spin_wait::count() const
```

AST · строки 117–118

```
118 Возвращает m_k
```

<a id="sym-1672826"></a>

## boost::interprocess::spin_wait::yield

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/wait.hpp, строка 120 · function

```
void boost::interprocess::spin_wait::yield()
```

AST с фрагментами · строки 120–150

```
123 Если ( !m_k)
124   Вызывает this->init_limits()
127 Если ( m_k < (nop_pause_limit >> 2) )
131 Ветка препроцессора — #if defined(BOOST_INTERPROCESS_SMT_PAUSE)
132   Объявляет — else if( m_k < nop_pause_limit )
133   Операция — BOOST_INTERPROCESS_SMT_PAUSE
137 Операция — else{ //Lazy initialization of tick information if(m_k == nop_pause_limit){ this->init_tick_info(); } else if( this->yield_or_sleep() ){ ipcdetail::thread_yield(); } else{ ipcdetail::thread_sleep_tick(); } } ++
```

<a id="sym-1672827"></a>

## boost::interprocess::spin_wait::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/wait.hpp, строка 152 · function

```
void boost::interprocess::spin_wait::reset()
```

Выполняет присваивание m_k из 0u. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–155

```
154 Записывает в m_k значение 0u
```

<a id="sym-1672828"></a>

## boost::interprocess::spin_wait::init_limits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/wait.hpp, строка 159 · function

```
void boost::interprocess::spin_wait::init_limits()
```

AST · строки 159–163

```
161 Объявляет — unsigned int num_cores = ipcdetail::num_core_holder<0>::get();
162 Записывает в m_k значение num_cores > 1u ? 0u : nop_pause_limit
```

<a id="sym-1672829"></a>

## boost::interprocess::spin_wait::init_tick_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/wait.hpp, строка 165 · function

```
void boost::interprocess::spin_wait::init_tick_info()
```

AST · строки 165–169

```
167 Записывает в m_ul_yield_only_counts значение ipcdetail::get_system_tick_in_highres_counts()
168 Записывает в m_count_start значение ipcdetail::get_current_system_highres_count()
```

<a id="sym-1672830"></a>

## boost::interprocess::spin_wait::yield_or_sleep

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/spin/wait.hpp, строка 172 · function

```
bool boost::interprocess::spin_wait::yield_or_sleep()
```

AST · строки 172–194

```
174 Если (!m_ul_yield_only_counts)
175   Возвращает (m_k & 1u) != 0
177 Иначе
178   Объявляет — const ipcdetail::OS_highres_count_t now = ipcdetail::get_current_system_highres_count();
179   Объявляет — const ipcdetail::OS_highres_count_t elapsed = ipcdetail::system_highres_count_subtract(now, m_count_start);
180   Если (!ipcdetail::system_highres_count_less_ul(elapsed, m_ul_yield_only_counts))
181     Ветка препроцессора — #ifdef BOOST_INTERPROCESS_SPIN_WAIT_DEBUG
182       Операция — std::cout << "elapsed!\n" << "  m_ul_yield_only_counts: " << m_ul_yield_only_counts << " system tick(us): " << ipcdetail::get_system_tick_us() << '\n' << "  m_k: " << m_k << " elapsed counts: "
186       Операция — ipcdetail::ostream_highres_count(std::cout, elapsed) << std::endl
189     Записывает в m_ul_yield_only_counts значение 0ul
190     Возвращает false
193 Возвращает true
```

<a id="sym-1672831"></a>

## boost::interprocess::upgradable_lock::upgradable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 61 · prototype

```
boost::interprocess::upgradable_lock::upgradable_lock(scoped_lock<mutex_type> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672832"></a>

## boost::interprocess::upgradable_lock::upgradable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 69 · function

```
boost::interprocess::upgradable_lock::upgradable_lock()
```

Границы Ctags · строки 69–71

```
71 Пустое тело функции.
```

<a id="sym-1672833"></a>

## boost::interprocess::upgradable_lock::upgradable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 73 · function

```
boost::interprocess::upgradable_lock::upgradable_lock(mutex_type & m)
```

AST · строки 73–75

```
74 Инициализирует — : mp_mutex(&m), m_locked(false)
75 Вызывает mp_mutex->lock_upgradable()
75 Записывает в m_locked значение true
```

<a id="sym-1672834"></a>

## boost::interprocess::upgradable_lock::upgradable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 80 · function

```
boost::interprocess::upgradable_lock::upgradable_lock(mutex_type & m,defer_lock_type)
```

AST · строки 80–82

```
81 Инициализирует — : mp_mutex(&m), m_locked(false)
82 Пустое тело функции.
```

<a id="sym-1672835"></a>

## boost::interprocess::upgradable_lock::upgradable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 87 · function

```
boost::interprocess::upgradable_lock::upgradable_lock(mutex_type & m,accept_ownership_type)
```

AST · строки 87–89

```
88 Инициализирует — : mp_mutex(&m), m_locked(true)
89 Пустое тело функции.
```

<a id="sym-1672836"></a>

## boost::interprocess::upgradable_lock::upgradable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 99 · function

```
boost::interprocess::upgradable_lock::upgradable_lock(mutex_type & m,try_to_lock_type)
```

AST · строки 99–101

```
100 Инициализирует — : mp_mutex(&m), m_locked(false)
101 Записывает в m_locked значение mp_mutex->try_lock_upgradable()
```

<a id="sym-1672837"></a>

## boost::interprocess::upgradable_lock::upgradable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 112 · function

```
boost::interprocess::upgradable_lock::upgradable_lock(mutex_type & m,const TimePoint & abs_time)
```

AST · строки 112–114

```
113 Инициализирует — : mp_mutex(&m), m_locked(false)
114 Записывает в m_locked значение mp_mutex->timed_lock_upgradable(abs_time)
```

<a id="sym-1672838"></a>

## boost::interprocess::upgradable_lock::upgradable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 126 · function

```
boost::interprocess::upgradable_lock::upgradable_lock(BOOST_RV_REF (upgradable_lock<mutex_type>)upgr)
```

Границы Ctags · строки 126–128

```
128 Записывает в mp_mutex значение upgr.release()
```

<a id="sym-1672839"></a>

## boost::interprocess::upgradable_lock::upgradable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 140 · function

```
boost::interprocess::upgradable_lock::upgradable_lock(BOOST_RV_REF (scoped_lock<T>)scop,typename ipcdetail::enable_if<ipcdetail::is_same<T,UpgradableMutex>>::type * =0)
```

Границы Ctags · строки 140–150

```
144 Объявляет — scoped_lock<mutex_type> &u_lock = scop;
145 Если (u_lock.owns())
146   Вызывает u_lock.mutex()->unlock_and_lock_upgradable()
147   Записывает в m_locked значение true
149 Записывает в mp_mutex значение u_lock.release()
```

<a id="sym-1672840"></a>

## boost::interprocess::upgradable_lock::upgradable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 168 · function

```
boost::interprocess::upgradable_lock::upgradable_lock(BOOST_RV_REF (sharable_lock<T>)shar,try_to_lock_type,typename ipcdetail::enable_if<ipcdetail::is_same<T,UpgradableMutex>>::type * =0)
```

Границы Ctags · строки 168–181

```
172 Объявляет — sharable_lock<mutex_type> &s_lock = shar;
173 Если (s_lock.owns())
174   Если ((m_locked = s_lock.mutex()->try_unlock_sharable_and_lock_upgradable()) == true)
175     Записывает в mp_mutex значение s_lock.release()
178 Иначе
179   Вызывает s_lock.release()
```

<a id="sym-1672841"></a>

## boost::interprocess::upgradable_lock::~upgradable_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 185 · function

```
boost::interprocess::upgradable_lock::~upgradable_lock()
```

AST с фрагментами · строки 185–191

```
187 Операция — BOOST_INTERPROCESS_TRY{ if(m_locked && mp_mutex) mp_mutex->unlock_upgradable()
```

<a id="sym-1672842"></a>

## boost::interprocess::upgradable_lock::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 199 · function

```
upgradable_lock & boost::interprocess::upgradable_lock::operator =(BOOST_RV_REF (upgradable_lock)upgr)
```

Границы Ctags · строки 199–206

```
201 Если (this->owns())
202   Вызывает this->unlock()
203 Записывает в m_locked значение upgr.owns()
204 Записывает в mp_mutex значение upgr.release()
205 Возвращает *this
```

<a id="sym-1672843"></a>

## boost::interprocess::upgradable_lock::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 213 · function

```
void boost::interprocess::upgradable_lock::lock()
```

AST · строки 213–219

```
215 Если (!mp_mutex || m_locked)
216   Выбрасывает исключение — throw lock_exception();
217 Вызывает mp_mutex->lock_upgradable()
218 Записывает в m_locked значение true
```

<a id="sym-1672844"></a>

## boost::interprocess::upgradable_lock::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 229 · function

```
bool boost::interprocess::upgradable_lock::try_lock()
```

AST · строки 229–235

```
231 Если (!mp_mutex || m_locked)
232   Выбрасывает исключение — throw lock_exception();
233 Записывает в m_locked значение mp_mutex->try_lock_upgradable()
234 Возвращает m_locked
```

<a id="sym-1672845"></a>

## boost::interprocess::upgradable_lock::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 247 · function

```
bool boost::interprocess::upgradable_lock::timed_lock(const TimePoint & abs_time)
```

AST · строки 247–253

```
249 Если (!mp_mutex || m_locked)
250   Выбрасывает исключение — throw lock_exception();
251 Записывает в m_locked значение mp_mutex->timed_lock_upgradable(abs_time)
252 Возвращает m_locked
```

<a id="sym-1672846"></a>

## boost::interprocess::upgradable_lock::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 260 · function

```
void boost::interprocess::upgradable_lock::unlock()
```

AST · строки 260–266

```
262 Если (!mp_mutex || !m_locked)
263   Выбрасывает исключение — throw lock_exception();
264 Вызывает mp_mutex->unlock_upgradable()
265 Записывает в m_locked значение false
```

<a id="sym-1672847"></a>

## boost::interprocess::upgradable_lock::owns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 270 · function

```
bool boost::interprocess::upgradable_lock::owns() const
```

Границы Ctags · строки 270–271

```
271 Возвращает m_locked && mp_mutex
```

<a id="sym-1672848"></a>

## boost::interprocess::upgradable_lock::operator unspecified_bool_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 275 · function

```
boost::interprocess::upgradable_lock::operator unspecified_bool_type() const
```

Границы Ctags · строки 275–276

```
276 Возвращает m_locked? &this_type::m_locked : 0
```

<a id="sym-1672849"></a>

## boost::interprocess::upgradable_lock::mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 280 · function

```
mutex_type * boost::interprocess::upgradable_lock::mutex() const
```

Границы Ctags · строки 280–281

```
281 Возвращает mp_mutex
```

<a id="sym-1672850"></a>

## boost::interprocess::upgradable_lock::release

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 286 · function

```
mutex_type * boost::interprocess::upgradable_lock::release()
```

Границы Ctags · строки 286–292

```
288 Объявляет — mutex_type *mut = mp_mutex;
289 Записывает в mp_mutex значение 0
290 Записывает в m_locked значение false
291 Возвращает mut
```

<a id="sym-1672851"></a>

## boost::interprocess::upgradable_lock::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/upgradable_lock.hpp, строка 296 · function

```
void boost::interprocess::upgradable_lock::swap(upgradable_lock<mutex_type> & other)
```

AST · строки 296–300

```
298 Вызывает (simple_swap)(mp_mutex, other.mp_mutex)
299 Вызывает (simple_swap)(m_locked, other.m_locked)
```

<a id="sym-1672852"></a>

## boost::interprocess::ipcdetail::winapi_condition::winapi_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 41 · prototype

```
boost::interprocess::ipcdetail::winapi_condition::winapi_condition(const winapi_condition &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672853"></a>

## boost::interprocess::ipcdetail::winapi_condition::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 42 · prototype

```
winapi_condition & boost::interprocess::ipcdetail::winapi_condition::operator =(const winapi_condition &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672854"></a>

## boost::interprocess::ipcdetail::winapi_condition::winapi_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 45 · function

```
boost::interprocess::ipcdetail::winapi_condition::winapi_condition()
```

AST · строки 45–47

```
46 Инициализирует — : m_condition_data()
47 Пустое тело функции.
```

<a id="sym-1672855"></a>

## boost::interprocess::ipcdetail::winapi_condition::~winapi_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 49 · function

```
boost::interprocess::ipcdetail::winapi_condition::~winapi_condition()
```

Передаёт управление this->notify_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–54

```
53 Вызывает this->notify_all()
```

<a id="sym-1672856"></a>

## boost::interprocess::ipcdetail::winapi_condition::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 56 · function

```
void boost::interprocess::ipcdetail::winapi_condition::notify_one()
```

Передаёт управление m_condition_data.notify_one без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–57

```
57 Вызывает m_condition_data.notify_one()
```

<a id="sym-1672857"></a>

## boost::interprocess::ipcdetail::winapi_condition::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 59 · function

```
void boost::interprocess::ipcdetail::winapi_condition::notify_all()
```

Передаёт управление m_condition_data.notify_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–60

```
60 Вызывает m_condition_data.notify_all()
```

<a id="sym-1672858"></a>

## boost::interprocess::ipcdetail::winapi_condition::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 63 · function

```
void boost::interprocess::ipcdetail::winapi_condition::wait(L & lock)
```

Передаёт управление m_condition_data.wait с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 63–64

```
64 Вызывает m_condition_data.wait(lock)
```

<a id="sym-1672859"></a>

## boost::interprocess::ipcdetail::winapi_condition::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 67 · function

```
void boost::interprocess::ipcdetail::winapi_condition::wait(L & lock,Pr pred)
```

Передаёт управление m_condition_data.wait с аргументами lock, pred. Сам вызов записан как отдельная инструкция.

AST · строки 67–68

```
68 Вызывает m_condition_data.wait(lock, pred)
```

<a id="sym-1672860"></a>

## boost::interprocess::ipcdetail::winapi_condition::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 72 · function

```
bool boost::interprocess::ipcdetail::winapi_condition::timed_wait(L & lock,const TimePoint & abs_time)
```

Возвращает результат m_condition_data.timed_wait с аргументами lock, abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–73

```
73 Возвращает m_condition_data.timed_wait(lock, abs_time)
```

<a id="sym-1672861"></a>

## boost::interprocess::ipcdetail::winapi_condition::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 76 · function

```
bool boost::interprocess::ipcdetail::winapi_condition::timed_wait(L & lock,const TimePoint & abs_time,Pr pred)
```

Возвращает результат m_condition_data.timed_wait с аргументами lock, abs_time, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–77

```
77 Возвращает m_condition_data.timed_wait(lock, abs_time, pred)
```

<a id="sym-1672862"></a>

## boost::interprocess::ipcdetail::winapi_condition::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 80 · function

```
cv_status boost::interprocess::ipcdetail::winapi_condition::wait_until(L & lock,const TimePoint & abs_time)
```

AST · строки 80–81

```
81 Возвращает this->timed_wait(lock, abs_time) ? cv_status::no_timeout : cv_status::timeout
```

<a id="sym-1672863"></a>

## boost::interprocess::ipcdetail::winapi_condition::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 84 · function

```
bool boost::interprocess::ipcdetail::winapi_condition::wait_until(L & lock,const TimePoint & abs_time,Pr pred)
```

Возвращает результат this->timed_wait с аргументами lock, abs_time, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–85

```
85 Возвращает this->timed_wait(lock, abs_time, pred)
```

<a id="sym-1672864"></a>

## boost::interprocess::ipcdetail::winapi_condition::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 88 · function

```
cv_status boost::interprocess::ipcdetail::winapi_condition::wait_for(L & lock,const Duration & dur)
```

AST · строки 88–89

```
89 Возвращает this->wait_until(lock, duration_to_ustime(dur))
```

<a id="sym-1672865"></a>

## boost::interprocess::ipcdetail::winapi_condition::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 92 · function

```
bool boost::interprocess::ipcdetail::winapi_condition::wait_for(L & lock,const Duration & dur,Pr pred)
```

AST · строки 92–93

```
93 Возвращает this->wait_until(lock, duration_to_ustime(dur), pred)
```

<a id="sym-1672866"></a>

## boost::interprocess::ipcdetail::winapi_condition::condition_data::condition_data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 103 · function

```
boost::interprocess::ipcdetail::winapi_condition::condition_data::condition_data()
```

AST · строки 103–110

```
104 Инициализирует — : m_nwaiters_blocked(0) , m_nwaiters_gone(0) , m_nwaiters_to_unblock(0) , m_sem_block_queue(0) , m_sem_block_lock(1) , m_mtx_unblock_lock()
110 Пустое тело функции.
```

<a id="sym-1672867"></a>

## boost::interprocess::ipcdetail::winapi_condition::condition_data::get_nwaiters_blocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 112 · function

```
integer_type & boost::interprocess::ipcdetail::winapi_condition::condition_data::get_nwaiters_blocked()
```

Границы Ctags · строки 112–113

```
113 Возвращает m_nwaiters_blocked
```

<a id="sym-1672868"></a>

## boost::interprocess::ipcdetail::winapi_condition::condition_data::get_nwaiters_gone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 115 · function

```
integer_type & boost::interprocess::ipcdetail::winapi_condition::condition_data::get_nwaiters_gone()
```

Границы Ctags · строки 115–116

```
116 Возвращает m_nwaiters_gone
```

<a id="sym-1672869"></a>

## boost::interprocess::ipcdetail::winapi_condition::condition_data::get_nwaiters_to_unblock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 118 · function

```
integer_type & boost::interprocess::ipcdetail::winapi_condition::condition_data::get_nwaiters_to_unblock()
```

Границы Ctags · строки 118–119

```
119 Возвращает m_nwaiters_to_unblock
```

<a id="sym-1672870"></a>

## boost::interprocess::ipcdetail::winapi_condition::condition_data::get_sem_block_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 121 · function

```
semaphore_type & boost::interprocess::ipcdetail::winapi_condition::condition_data::get_sem_block_queue()
```

Границы Ctags · строки 121–122

```
122 Возвращает m_sem_block_queue
```

<a id="sym-1672871"></a>

## boost::interprocess::ipcdetail::winapi_condition::condition_data::get_sem_block_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 124 · function

```
semaphore_type & boost::interprocess::ipcdetail::winapi_condition::condition_data::get_sem_block_lock()
```

Границы Ctags · строки 124–125

```
125 Возвращает m_sem_block_lock
```

<a id="sym-1672872"></a>

## boost::interprocess::ipcdetail::winapi_condition::condition_data::get_mtx_unblock_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/condition.hpp, строка 127 · function

```
mutex_type & boost::interprocess::ipcdetail::winapi_condition::condition_data::get_mtx_unblock_lock()
```

Границы Ctags · строки 127–128

```
128 Возвращает m_mtx_unblock_lock
```

<a id="sym-1672873"></a>

## boost::interprocess::ipcdetail::winapi_mutex::winapi_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 38 · prototype

```
boost::interprocess::ipcdetail::winapi_mutex::winapi_mutex(const winapi_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672874"></a>

## boost::interprocess::ipcdetail::winapi_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 39 · prototype

```
winapi_mutex & boost::interprocess::ipcdetail::winapi_mutex::operator =(const winapi_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672875"></a>

## boost::interprocess::ipcdetail::winapi_mutex::winapi_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 42 · prototype

```
boost::interprocess::ipcdetail::winapi_mutex::winapi_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672884)

<a id="sym-1672876"></a>

## boost::interprocess::ipcdetail::winapi_mutex::~winapi_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 43 · prototype

```
boost::interprocess::ipcdetail::winapi_mutex::~winapi_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672885)

<a id="sym-1672877"></a>

## boost::interprocess::ipcdetail::winapi_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 45 · prototype

```
void boost::interprocess::ipcdetail::winapi_mutex::lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1672878"></a>

## boost::interprocess::ipcdetail::winapi_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 46 · prototype

```
bool boost::interprocess::ipcdetail::winapi_mutex::try_lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1672879"></a>

## boost::interprocess::ipcdetail::winapi_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 47 · prototype

```
bool boost::interprocess::ipcdetail::winapi_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672888)

<a id="sym-1672880"></a>

## boost::interprocess::ipcdetail::winapi_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 49 · function

```
bool boost::interprocess::ipcdetail::winapi_mutex::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–50

```
50 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1672881"></a>

## boost::interprocess::ipcdetail::winapi_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 52 · function

```
bool boost::interprocess::ipcdetail::winapi_mutex::try_lock_for(const Duration & dur)
```

AST · строки 52–53

```
53 Возвращает this->timed_lock(duration_to_ustime(dur))
```

<a id="sym-1672882"></a>

## boost::interprocess::ipcdetail::winapi_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 55 · prototype

```
void boost::interprocess::ipcdetail::winapi_mutex::unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1672883"></a>

## boost::interprocess::ipcdetail::winapi_mutex::take_ownership

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 56 · function

```
void boost::interprocess::ipcdetail::winapi_mutex::take_ownership()
```

Границы Ctags · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1672884"></a>

## boost::interprocess::ipcdetail::winapi_mutex::winapi_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 62 · function

```
boost::interprocess::ipcdetail::winapi_mutex::winapi_mutex()
```

AST · строки 62–74

```
63 Инициализирует — : id_()
65 Объявляет — sync_handles &handles = windows_intermodule_singleton<sync_handles>::get();
68 Объявляет — bool open_or_created;
69 Операция — (void)handles.obtain_mutex(this->id_, this, &open_or_created)
71 Вызывает BOOST_ASSERT(open_or_created)
72 Вызывает BOOST_ASSERT(open_or_created && winapi::get_last_error() != winapi::error_already_exists)
73 Операция — (void)open_or_created
```

<a id="sym-1672885"></a>

## boost::interprocess::ipcdetail::winapi_mutex::~winapi_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 76 · function

```
boost::interprocess::ipcdetail::winapi_mutex::~winapi_mutex()
```

AST · строки 76–81

```
78 Объявляет — sync_handles &handles = windows_intermodule_singleton<sync_handles>::get();
80 Вызывает handles.destroy_handle(this->id_, this)
```

<a id="sym-1672886"></a>

## boost::interprocess::ipcdetail::winapi_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 83 · function

```
void boost::interprocess::ipcdetail::winapi_mutex::lock(void)
```

AST · строки 83–90

```
85 Объявляет — sync_handles &handles = windows_intermodule_singleton<sync_handles>::get();
88 Объявляет — winapi_mutex_functions mut(handles.obtain_mutex(this->id_, this));
89 Вызывает mut.lock()
```

<a id="sym-1672887"></a>

## boost::interprocess::ipcdetail::winapi_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 92 · function

```
bool boost::interprocess::ipcdetail::winapi_mutex::try_lock(void)
```

AST · строки 92–99

```
94 Объявляет — sync_handles &handles = windows_intermodule_singleton<sync_handles>::get();
97 Объявляет — winapi_mutex_functions mut(handles.obtain_mutex(this->id_, this));
98 Возвращает mut.try_lock()
```

<a id="sym-1672888"></a>

## boost::interprocess::ipcdetail::winapi_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 102 · function

```
bool boost::interprocess::ipcdetail::winapi_mutex::timed_lock(const TimePoint & abs_time)
```

AST · строки 102–109

```
104 Объявляет — sync_handles &handles = windows_intermodule_singleton<sync_handles>::get();
107 Объявляет — winapi_mutex_functions mut(handles.obtain_mutex(this->id_, this));
108 Возвращает mut.timed_lock(abs_time)
```

<a id="sym-1672889"></a>

## boost::interprocess::ipcdetail::winapi_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/mutex.hpp, строка 111 · function

```
void boost::interprocess::ipcdetail::winapi_mutex::unlock(void)
```

AST · строки 111–118

```
113 Объявляет — sync_handles &handles = windows_intermodule_singleton<sync_handles>::get();
116 Объявляет — winapi_mutex_functions mut(handles.obtain_mutex(this->id_, this));
117 Возвращает mut.unlock()
```

<a id="sym-1672890"></a>

## boost::interprocess::ipcdetail::named_cond_callbacks_str::ipc_cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 44 · function

```
const char * boost::interprocess::ipcdetail::named_cond_callbacks_str::ipc_cond()
```

AST · строки 44–45

```
45 Возвращает "Global\\bipc.cond."
```

<a id="sym-1672891"></a>

## boost::interprocess::ipcdetail::named_cond_callbacks_str::bq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 47 · function

```
const char * boost::interprocess::ipcdetail::named_cond_callbacks_str::bq()
```

AST · строки 47–48

```
48 Возвращает "_bq"
```

<a id="sym-1672892"></a>

## boost::interprocess::ipcdetail::named_cond_callbacks_str::bl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 50 · function

```
const char * boost::interprocess::ipcdetail::named_cond_callbacks_str::bl()
```

AST · строки 50–51

```
51 Возвращает "_bl"
```

<a id="sym-1672893"></a>

## boost::interprocess::ipcdetail::named_cond_callbacks_str::ul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 53 · function

```
const char * boost::interprocess::ipcdetail::named_cond_callbacks_str::ul()
```

AST · строки 53–54

```
54 Возвращает "_ul"
```

<a id="sym-1672894"></a>

## boost::interprocess::ipcdetail::named_cond_callbacks_str::ipc_cond

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 60 · function

```
const wchar_t * boost::interprocess::ipcdetail::named_cond_callbacks_str::ipc_cond()
```

AST · строки 60–61

```
61 Возвращает L"Global\\bipc.cond."
```

<a id="sym-1672895"></a>

## boost::interprocess::ipcdetail::named_cond_callbacks_str::bq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 63 · function

```
const wchar_t * boost::interprocess::ipcdetail::named_cond_callbacks_str::bq()
```

AST · строки 63–64

```
64 Возвращает L"_bq"
```

<a id="sym-1672896"></a>

## boost::interprocess::ipcdetail::named_cond_callbacks_str::bl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 66 · function

```
const wchar_t * boost::interprocess::ipcdetail::named_cond_callbacks_str::bl()
```

AST · строки 66–67

```
67 Возвращает L"_bl"
```

<a id="sym-1672897"></a>

## boost::interprocess::ipcdetail::named_cond_callbacks_str::ul

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 69 · function

```
const wchar_t * boost::interprocess::ipcdetail::named_cond_callbacks_str::ul()
```

AST · строки 69–70

```
70 Возвращает L"_ul"
```

<a id="sym-1672898"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::winapi_named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 78 · prototype

```
boost::interprocess::ipcdetail::winapi_named_condition_any::winapi_named_condition_any()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672899"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::winapi_named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 79 · prototype

```
boost::interprocess::ipcdetail::winapi_named_condition_any::winapi_named_condition_any(const winapi_named_condition_any &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672900"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 80 · prototype

```
winapi_named_condition_any & boost::interprocess::ipcdetail::winapi_named_condition_any::operator =(const winapi_named_condition_any &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672901"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::winapi_named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 84 · function

```
boost::interprocess::ipcdetail::winapi_named_condition_any::winapi_named_condition_any(create_only_t,const char * name,const permissions & perm=permissions ())
```

AST · строки 84–90

```
86 Инициализирует — : m_condition_data()
88 Объявляет — named_cond_callbacks callbacks(m_condition_data.get_members());
89 Вызывает m_named_sync.open_or_create(DoCreate, name, perm, callbacks)
```

<a id="sym-1672902"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::winapi_named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 92 · function

```
boost::interprocess::ipcdetail::winapi_named_condition_any::winapi_named_condition_any(open_or_create_t,const char * name,const permissions & perm=permissions ())
```

AST · строки 92–98

```
94 Инициализирует — : m_condition_data()
96 Объявляет — named_cond_callbacks callbacks(m_condition_data.get_members());
97 Вызывает m_named_sync.open_or_create(DoOpenOrCreate, name, perm, callbacks)
```

<a id="sym-1672903"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::winapi_named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 100 · function

```
boost::interprocess::ipcdetail::winapi_named_condition_any::winapi_named_condition_any(open_only_t,const char * name)
```

AST · строки 100–105

```
101 Инициализирует — : m_condition_data()
103 Объявляет — named_cond_callbacks callbacks(m_condition_data.get_members());
104 Вызывает m_named_sync.open_or_create(DoOpen, name, permissions(), callbacks)
```

<a id="sym-1672904"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::winapi_named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 109 · function

```
boost::interprocess::ipcdetail::winapi_named_condition_any::winapi_named_condition_any(create_only_t,const wchar_t * name,const permissions & perm=permissions ())
```

AST · строки 109–115

```
111 Инициализирует — : m_condition_data()
113 Объявляет — named_cond_callbacks callbacks(m_condition_data.get_members());
114 Вызывает m_named_sync.open_or_create(DoCreate, name, perm, callbacks)
```

<a id="sym-1672905"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::winapi_named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 117 · function

```
boost::interprocess::ipcdetail::winapi_named_condition_any::winapi_named_condition_any(open_or_create_t,const wchar_t * name,const permissions & perm=permissions ())
```

AST · строки 117–123

```
119 Инициализирует — : m_condition_data()
121 Объявляет — named_cond_callbacks callbacks(m_condition_data.get_members());
122 Вызывает m_named_sync.open_or_create(DoOpenOrCreate, name, perm, callbacks)
```

<a id="sym-1672906"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::winapi_named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 125 · function

```
boost::interprocess::ipcdetail::winapi_named_condition_any::winapi_named_condition_any(open_only_t,const wchar_t * name)
```

AST · строки 125–130

```
126 Инициализирует — : m_condition_data()
128 Объявляет — named_cond_callbacks callbacks(m_condition_data.get_members());
129 Вызывает m_named_sync.open_or_create(DoOpen, name, permissions(), callbacks)
```

<a id="sym-1672907"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::~winapi_named_condition_any

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 134 · function

```
boost::interprocess::ipcdetail::winapi_named_condition_any::~winapi_named_condition_any()
```

AST · строки 134–138

```
136 Объявляет — named_cond_callbacks callbacks(m_condition_data.get_members());
137 Вызывает m_named_sync.close(callbacks)
```

<a id="sym-1672908"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::notify_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 140 · function

```
void boost::interprocess::ipcdetail::winapi_named_condition_any::notify_one()
```

Передаёт управление m_condition_data.notify_one без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–141

```
141 Вызывает m_condition_data.notify_one()
```

<a id="sym-1672909"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::notify_all

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 143 · function

```
void boost::interprocess::ipcdetail::winapi_named_condition_any::notify_all()
```

Передаёт управление m_condition_data.notify_all без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–144

```
144 Вызывает m_condition_data.notify_all()
```

<a id="sym-1672910"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 147 · function

```
bool boost::interprocess::ipcdetail::winapi_named_condition_any::timed_wait(L & lock,const TimePoint & abs_time)
```

Возвращает результат m_condition_data.timed_wait с аргументами lock, abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–148

```
148 Возвращает m_condition_data.timed_wait(lock, abs_time)
```

<a id="sym-1672911"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::timed_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 151 · function

```
bool boost::interprocess::ipcdetail::winapi_named_condition_any::timed_wait(L & lock,const TimePoint & abs_time,Pr pred)
```

Возвращает результат m_condition_data.timed_wait с аргументами lock, abs_time, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–152

```
152 Возвращает m_condition_data.timed_wait(lock, abs_time, pred)
```

<a id="sym-1672912"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 155 · function

```
void boost::interprocess::ipcdetail::winapi_named_condition_any::wait(L & lock)
```

Передаёт управление m_condition_data.wait с аргументами lock. Сам вызов записан как отдельная инструкция.

AST · строки 155–156

```
156 Вызывает m_condition_data.wait(lock)
```

<a id="sym-1672913"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 159 · function

```
void boost::interprocess::ipcdetail::winapi_named_condition_any::wait(L & lock,Pr pred)
```

Передаёт управление m_condition_data.wait с аргументами lock, pred. Сам вызов записан как отдельная инструкция.

AST · строки 159–160

```
160 Вызывает m_condition_data.wait(lock, pred)
```

<a id="sym-1672914"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 163 · function

```
cv_status boost::interprocess::ipcdetail::winapi_named_condition_any::wait_until(L & lock,const TimePoint & abs_time)
```

AST · строки 163–164

```
164 Возвращает this->timed_wait(lock, abs_time) ? cv_status::no_timeout : cv_status::timeout
```

<a id="sym-1672915"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::wait_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 167 · function

```
bool boost::interprocess::ipcdetail::winapi_named_condition_any::wait_until(L & lock,const TimePoint & abs_time,Pr pred)
```

Возвращает результат this->timed_wait с аргументами lock, abs_time, pred. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–168

```
168 Возвращает this->timed_wait(lock, abs_time, pred)
```

<a id="sym-1672916"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 171 · function

```
cv_status boost::interprocess::ipcdetail::winapi_named_condition_any::wait_for(L & lock,const Duration & dur)
```

AST · строки 171–172

```
172 Возвращает this->wait_until(lock, ipcdetail::duration_to_ustime(dur))
```

<a id="sym-1672917"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::wait_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 175 · function

```
bool boost::interprocess::ipcdetail::winapi_named_condition_any::wait_for(L & lock,const Duration & dur,Pr pred)
```

AST · строки 175–176

```
176 Возвращает this->wait_until(lock, ipcdetail::duration_to_ustime(dur), pred)
```

<a id="sym-1672918"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 178 · function

```
bool boost::interprocess::ipcdetail::winapi_named_condition_any::remove(const char * name)
```

Возвращает результат windows_named_sync::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–179

```
179 Возвращает windows_named_sync::remove(name)
```

<a id="sym-1672919"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 181 · function

```
bool boost::interprocess::ipcdetail::winapi_named_condition_any::remove(const wchar_t * name)
```

Возвращает результат windows_named_sync::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–182

```
182 Возвращает windows_named_sync::remove(name)
```

<a id="sym-1672920"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 187 · function

```
void boost::interprocess::ipcdetail::winapi_named_condition_any::dont_close_on_destruction()
```

AST · строки 187–188

```
188 Пустое тело функции.
```

<a id="sym-1672921"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::condition_data::get_nwaiters_blocked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 198 · function

```
integer_type & boost::interprocess::ipcdetail::winapi_named_condition_any::condition_data::get_nwaiters_blocked()
```

Границы Ctags · строки 198–199

```
199 Возвращает m_nwaiters_blocked
```

<a id="sym-1672922"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::condition_data::get_nwaiters_gone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 201 · function

```
integer_type & boost::interprocess::ipcdetail::winapi_named_condition_any::condition_data::get_nwaiters_gone()
```

Границы Ctags · строки 201–202

```
202 Возвращает m_nwaiters_gone
```

<a id="sym-1672923"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::condition_data::get_nwaiters_to_unblock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 204 · function

```
integer_type & boost::interprocess::ipcdetail::winapi_named_condition_any::condition_data::get_nwaiters_to_unblock()
```

Границы Ctags · строки 204–205

```
205 Возвращает m_nwaiters_to_unblock
```

<a id="sym-1672924"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::condition_data::get_sem_block_queue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 207 · function

```
semaphore_type & boost::interprocess::ipcdetail::winapi_named_condition_any::condition_data::get_sem_block_queue()
```

Границы Ctags · строки 207–208

```
208 Возвращает m_sem_block_queue
```

<a id="sym-1672925"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::condition_data::get_sem_block_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 210 · function

```
semaphore_type & boost::interprocess::ipcdetail::winapi_named_condition_any::condition_data::get_sem_block_lock()
```

Границы Ctags · строки 210–211

```
211 Возвращает m_sem_block_lock
```

<a id="sym-1672926"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::condition_data::get_mtx_unblock_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 213 · function

```
mutex_type & boost::interprocess::ipcdetail::winapi_named_condition_any::condition_data::get_mtx_unblock_lock()
```

Границы Ctags · строки 213–214

```
214 Возвращает m_mtx_unblock_lock
```

<a id="sym-1672927"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::named_cond_callbacks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 231 · function

```
boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::named_cond_callbacks(condition_data & cond_data)
```

AST · строки 231–233

```
232 Инициализирует — : m_condition_data(cond_data)
233 Пустое тело функции.
```

<a id="sym-1672928"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::get_data_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 235 · function

```
std::size_t boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::get_data_size() const
```

Возвращает результат sizeof с аргументами sem_counts. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–236

```
236 Возвращает sizeof(sem_counts)
```

<a id="sym-1672929"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::buffer_with_final_data_to_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 238 · function

```
const void * boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::buffer_with_final_data_to_file()
```

AST · строки 238–243

```
240 Записывает в sem_counts[0] значение m_condition_data.m_sem_block_queue.value()
241 Записывает в sem_counts[1] значение m_condition_data.m_sem_block_lock.value()
242 Возвращает &sem_counts
```

<a id="sym-1672930"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::buffer_with_init_data_to_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 245 · function

```
const void * boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::buffer_with_init_data_to_file()
```

AST · строки 245–250

```
247 Записывает в sem_counts[0] значение 0
248 Записывает в sem_counts[1] значение 1
249 Возвращает &sem_counts
```

<a id="sym-1672931"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::buffer_to_store_init_data_from_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 252 · function

```
void * boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::buffer_to_store_init_data_from_file()
```

Применяет унарный оператор & к sem_counts и возвращает результат.

AST · строки 252–253

```
253 Возвращает &sem_counts
```

<a id="sym-1672932"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 255 · function

```
bool boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::open(create_enum_t op,const char * id_name)
```

Возвращает результат this->open_impl с аргументами op, id_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–256

```
256 Возвращает this->open_impl(op, id_name)
```

<a id="sym-1672933"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 258 · function

```
bool boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::open(create_enum_t op,const wchar_t * id_name)
```

Возвращает результат this->open_impl с аргументами op, id_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–259

```
259 Возвращает this->open_impl(op, id_name)
```

<a id="sym-1672934"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 261 · function

```
void boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::close()
```

Границы Ctags · строки 261–269

```
263 Вызывает m_condition_data.m_sem_block_queue.close()
264 Вызывает m_condition_data.m_sem_block_lock.close()
265 Вызывает m_condition_data.m_mtx_unblock_lock.close()
266 Записывает в m_condition_data.m_nwaiters_blocked значение 0
267 Записывает в m_condition_data.m_nwaiters_gone значение 0
268 Записывает в m_condition_data.m_nwaiters_to_unblock значение 0
```

<a id="sym-1672935"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::~named_cond_callbacks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 271 · function

```
boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::~named_cond_callbacks()
```

AST · строки 271–272

```
272 Пустое тело функции.
```

<a id="sym-1672936"></a>

## boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::open_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_condition_any.hpp, строка 277 · function

```
bool boost::interprocess::ipcdetail::winapi_named_condition_any::named_cond_callbacks::open_impl(create_enum_t,const CharT * id_name)
```

AST · строки 277–321

```
279 Операция — typedef named_cond_callbacks_str<CharT> str_t;
280 Записывает в m_condition_data.m_nwaiters_blocked значение 0
281 Записывает в m_condition_data.m_nwaiters_gone значение 0
282 Записывает в m_condition_data.m_nwaiters_to_unblock значение 0
287 Объявляет — permissions perm;
288 Вызывает perm.set_unrestricted()
289 Объявляет — std::basic_string<CharT> aux_str = str_t::ipc_cond();
290 Обновляет aux_str операцией += с id_name
291 Объявляет — std::size_t pos = aux_str.size();
294 Обновляет aux_str операцией += с str_t::bq()
295 Объявляет — winapi_semaphore_wrapper sem_block_queue;
296 Объявляет — bool created;
297 Если (!sem_block_queue.open_or_create (aux_str.c_str(), static_cast<long>(sem_counts[0]), winapi_semaphore_wrapper::MaxCount, perm, created))
299   Возвращает false
300 Вызывает aux_str.erase(pos)
303 Обновляет aux_str операцией += с str_t::bl()
304 Объявляет — winapi_semaphore_wrapper sem_block_lock;
305 Если (!sem_block_lock.open_or_create (aux_str.c_str(), static_cast<long>(sem_counts[1]), winapi_semaphore_wrapper::MaxCount, perm, created))
307   Возвращает false
308 Вызывает aux_str.erase(pos)
311 Обновляет aux_str операцией += с str_t::ul()
312 Объявляет — winapi_mutex_wrapper mtx_unblock_lock;
313 Если (!mtx_unblock_lock.open_or_create(aux_str.c_str(), perm))
314   Возвращает false
317 Вызывает m_condition_data.m_sem_block_queue.swap(sem_block_queue)
318 Вызывает m_condition_data.m_sem_block_lock.swap(sem_block_lock)
319 Вызывает m_condition_data.m_mtx_unblock_lock.swap(mtx_unblock_lock)
320 Возвращает true
```

<a id="sym-1672937"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 45 · prototype

```
boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672938"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 46 · prototype

```
boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex(const winapi_named_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672939"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 47 · prototype

```
winapi_named_mutex & boost::interprocess::ipcdetail::winapi_named_mutex::operator =(const winapi_named_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672940"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 51 · prototype

```
boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex(create_only_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672967)

<a id="sym-1672941"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 53 · prototype

```
boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex(open_or_create_t,const char * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672968)

<a id="sym-1672942"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 55 · prototype

```
boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex(open_only_t,const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672969)

<a id="sym-1672943"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 57 · prototype

```
boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex(create_only_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672970)

<a id="sym-1672944"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 59 · prototype

```
boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex(open_or_create_t,const wchar_t * name,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1673.md#sym-1672971)

<a id="sym-1672945"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 61 · prototype

```
boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex(open_only_t,const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672972)

<a id="sym-1672946"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::~winapi_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 63 · prototype

```
boost::interprocess::ipcdetail::winapi_named_mutex::~winapi_named_mutex()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672965)

<a id="sym-1672947"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 65 · prototype

```
void boost::interprocess::ipcdetail::winapi_named_mutex::unlock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672973)

<a id="sym-1672948"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 66 · prototype

```
void boost::interprocess::ipcdetail::winapi_named_mutex::lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672974)

<a id="sym-1672949"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 67 · prototype

```
bool boost::interprocess::ipcdetail::winapi_named_mutex::try_lock()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672975)

<a id="sym-1672950"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 68 · prototype

```
bool boost::interprocess::ipcdetail::winapi_named_mutex::timed_lock(const TimePoint & abs_time)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672976)

<a id="sym-1672951"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::try_lock_until

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 70 · function

```
bool boost::interprocess::ipcdetail::winapi_named_mutex::try_lock_until(const TimePoint & abs_time)
```

Возвращает результат this->timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–71

```
71 Возвращает this->timed_lock(abs_time)
```

<a id="sym-1672952"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::try_lock_for

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 73 · function

```
bool boost::interprocess::ipcdetail::winapi_named_mutex::try_lock_for(const Duration & dur)
```

AST · строки 73–74

```
74 Возвращает this->timed_lock(duration_to_ustime(dur))
```

<a id="sym-1672953"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 76 · prototype

```
bool boost::interprocess::ipcdetail::winapi_named_mutex::remove(const char * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672977)

<a id="sym-1672954"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 78 · prototype

```
bool boost::interprocess::ipcdetail::winapi_named_mutex::remove(const wchar_t * name)
```

[Разбор связанной реализации](symbols-1673.md#sym-1672978)

<a id="sym-1672955"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 83 · prototype

```
void boost::interprocess::ipcdetail::winapi_named_mutex::dont_close_on_destruction()
```

[Разбор связанной реализации](symbols-1673.md#sym-1672966)

<a id="sym-1672956"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::named_mut_callbacks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 90 · function

```
boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::named_mut_callbacks(winapi_mutex_wrapper & mtx_wrapper)
```

AST · строки 90–92

```
91 Инициализирует — : m_mtx_wrapper(mtx_wrapper)
92 Пустое тело функции.
```

<a id="sym-1672957"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::get_data_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 94 · function

```
std::size_t boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::get_data_size() const
```

AST · строки 94–95

```
95 Возвращает 0u
```

<a id="sym-1672958"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::buffer_with_init_data_to_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 97 · function

```
const void * boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::buffer_with_init_data_to_file()
```

AST · строки 97–98

```
98 Возвращает 0
```

<a id="sym-1672959"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::buffer_with_final_data_to_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 100 · function

```
const void * boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::buffer_with_final_data_to_file()
```

AST · строки 100–101

```
101 Возвращает 0
```

<a id="sym-1672960"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::buffer_to_store_init_data_from_file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 103 · function

```
void * boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::buffer_to_store_init_data_from_file()
```

AST · строки 103–104

```
104 Возвращает 0
```

<a id="sym-1672961"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 106 · function

```
bool boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::open(create_enum_t,const char * id_name)
```

AST · строки 106–114

```
108 Объявляет — std::string aux_str = "Global\\bipc.mut.";
109 Обновляет aux_str операцией += с id_name
111 Объявляет — permissions mut_perm;
112 Вызывает mut_perm.set_unrestricted()
113 Возвращает m_mtx_wrapper.open_or_create(aux_str.c_str(), mut_perm)
```

<a id="sym-1672962"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 116 · function

```
bool boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::open(create_enum_t,const wchar_t * id_name)
```

AST · строки 116–124

```
118 Объявляет — std::wstring aux_str = L"Global\\bipc.mut.";
119 Обновляет aux_str операцией += с id_name
121 Объявляет — permissions mut_perm;
122 Вызывает mut_perm.set_unrestricted()
123 Возвращает m_mtx_wrapper.open_or_create(aux_str.c_str(), mut_perm)
```

<a id="sym-1672963"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 126 · function

```
void boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::close()
```

Передаёт управление m_mtx_wrapper.close без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 126–129

```
128 Вызывает m_mtx_wrapper.close()
```

<a id="sym-1672964"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::~named_mut_callbacks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 131 · function

```
boost::interprocess::ipcdetail::winapi_named_mutex::named_mut_callbacks::~named_mut_callbacks()
```

AST · строки 131–132

```
132 Пустое тело функции.
```

<a id="sym-1672965"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::~winapi_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 140 · function

```
boost::interprocess::ipcdetail::winapi_named_mutex::~winapi_named_mutex()
```

AST · строки 140–144

```
142 Объявляет — named_mut_callbacks callbacks(m_mtx_wrapper);
143 Вызывает m_named_sync.close(callbacks)
```

<a id="sym-1672966"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::dont_close_on_destruction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 146 · function

```
void boost::interprocess::ipcdetail::winapi_named_mutex::dont_close_on_destruction()
```

AST · строки 146–147

```
147 Пустое тело функции.
```

<a id="sym-1672967"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 149 · function

```
boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex(create_only_t,const char * name,const permissions & perm)
```

AST · строки 149–155

```
151 Инициализирует — : m_mtx_wrapper()
153 Объявляет — named_mut_callbacks callbacks(m_mtx_wrapper);
154 Вызывает m_named_sync.open_or_create(DoCreate, name, perm, callbacks)
```

<a id="sym-1672968"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 157 · function

```
boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex(open_or_create_t,const char * name,const permissions & perm)
```

AST · строки 157–163

```
159 Инициализирует — : m_mtx_wrapper()
161 Объявляет — named_mut_callbacks callbacks(m_mtx_wrapper);
162 Вызывает m_named_sync.open_or_create(DoOpenOrCreate, name, perm, callbacks)
```

<a id="sym-1672969"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 165 · function

```
boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex(open_only_t,const char * name)
```

AST · строки 165–170

```
166 Инициализирует — : m_mtx_wrapper()
168 Объявляет — named_mut_callbacks callbacks(m_mtx_wrapper);
169 Вызывает m_named_sync.open_or_create(DoOpen, name, permissions(), callbacks)
```

<a id="sym-1672970"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 172 · function

```
boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex(create_only_t,const wchar_t * name,const permissions & perm)
```

AST · строки 172–178

```
174 Инициализирует — : m_mtx_wrapper()
176 Объявляет — named_mut_callbacks callbacks(m_mtx_wrapper);
177 Вызывает m_named_sync.open_or_create(DoCreate, name, perm, callbacks)
```

<a id="sym-1672971"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 180 · function

```
boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex(open_or_create_t,const wchar_t * name,const permissions & perm)
```

AST · строки 180–186

```
182 Инициализирует — : m_mtx_wrapper()
184 Объявляет — named_mut_callbacks callbacks(m_mtx_wrapper);
185 Вызывает m_named_sync.open_or_create(DoOpenOrCreate, name, perm, callbacks)
```

<a id="sym-1672972"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 188 · function

```
boost::interprocess::ipcdetail::winapi_named_mutex::winapi_named_mutex(open_only_t,const wchar_t * name)
```

AST · строки 188–193

```
189 Инициализирует — : m_mtx_wrapper()
191 Объявляет — named_mut_callbacks callbacks(m_mtx_wrapper);
192 Вызывает m_named_sync.open_or_create(DoOpen, name, permissions(), callbacks)
```

<a id="sym-1672973"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 195 · function

```
void boost::interprocess::ipcdetail::winapi_named_mutex::unlock()
```

Передаёт управление m_mtx_wrapper.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает m_mtx_wrapper.unlock()
```

<a id="sym-1672974"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 200 · function

```
void boost::interprocess::ipcdetail::winapi_named_mutex::lock()
```

Передаёт управление m_mtx_wrapper.lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает m_mtx_wrapper.lock()
```

<a id="sym-1672975"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::try_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 205 · function

```
bool boost::interprocess::ipcdetail::winapi_named_mutex::try_lock()
```

Возвращает результат m_mtx_wrapper.try_lock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает m_mtx_wrapper.try_lock()
```

<a id="sym-1672976"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::timed_lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 211 · function

```
bool boost::interprocess::ipcdetail::winapi_named_mutex::timed_lock(const TimePoint & abs_time)
```

Возвращает результат m_mtx_wrapper.timed_lock с аргументами abs_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–214

```
213 Возвращает m_mtx_wrapper.timed_lock(abs_time)
```

<a id="sym-1672977"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 216 · function

```
bool boost::interprocess::ipcdetail::winapi_named_mutex::remove(const char * name)
```

Возвращает результат windows_named_sync::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает windows_named_sync::remove(name)
```

<a id="sym-1672978"></a>

## boost::interprocess::ipcdetail::winapi_named_mutex::remove

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_mutex.hpp, строка 221 · function

```
bool boost::interprocess::ipcdetail::winapi_named_mutex::remove(const wchar_t * name)
```

Возвращает результат windows_named_sync::remove с аргументами name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает windows_named_sync::remove(name)
```

<a id="sym-1672979"></a>

## boost::interprocess::ipcdetail::winapi_named_recursive_mutex::winapi_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_recursive_mutex.hpp, строка 37 · prototype

```
boost::interprocess::ipcdetail::winapi_named_recursive_mutex::winapi_named_recursive_mutex()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672980"></a>

## boost::interprocess::ipcdetail::winapi_named_recursive_mutex::winapi_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_recursive_mutex.hpp, строка 38 · prototype

```
boost::interprocess::ipcdetail::winapi_named_recursive_mutex::winapi_named_recursive_mutex(const winapi_named_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672981"></a>

## boost::interprocess::ipcdetail::winapi_named_recursive_mutex::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_recursive_mutex.hpp, строка 39 · prototype

```
winapi_named_recursive_mutex & boost::interprocess::ipcdetail::winapi_named_recursive_mutex::operator =(const winapi_named_mutex &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672982"></a>

## boost::interprocess::ipcdetail::winapi_named_recursive_mutex::winapi_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_recursive_mutex.hpp, строка 43 · function

```
boost::interprocess::ipcdetail::winapi_named_recursive_mutex::winapi_named_recursive_mutex(create_only_t,const char * name,const permissions & perm=permissions ())
```

AST · строки 43–45

```
44 Инициализирует — : winapi_named_mutex(create_only_t(), name, perm)
45 Пустое тело функции.
```

<a id="sym-1672983"></a>

## boost::interprocess::ipcdetail::winapi_named_recursive_mutex::winapi_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_recursive_mutex.hpp, строка 47 · function

```
boost::interprocess::ipcdetail::winapi_named_recursive_mutex::winapi_named_recursive_mutex(open_or_create_t,const char * name,const permissions & perm=permissions ())
```

AST · строки 47–49

```
48 Инициализирует — : winapi_named_mutex(open_or_create_t(), name, perm)
49 Пустое тело функции.
```

<a id="sym-1672984"></a>

## boost::interprocess::ipcdetail::winapi_named_recursive_mutex::winapi_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_recursive_mutex.hpp, строка 51 · function

```
boost::interprocess::ipcdetail::winapi_named_recursive_mutex::winapi_named_recursive_mutex(open_only_t,const char * name)
```

AST · строки 51–53

```
52 Инициализирует — : winapi_named_mutex(open_only_t(), name)
53 Пустое тело функции.
```

<a id="sym-1672985"></a>

## boost::interprocess::ipcdetail::winapi_named_recursive_mutex::winapi_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_recursive_mutex.hpp, строка 55 · function

```
boost::interprocess::ipcdetail::winapi_named_recursive_mutex::winapi_named_recursive_mutex(create_only_t,const wchar_t * name,const permissions & perm=permissions ())
```

AST · строки 55–57

```
56 Инициализирует — : winapi_named_mutex(create_only_t(), name, perm)
57 Пустое тело функции.
```

<a id="sym-1672986"></a>

## boost::interprocess::ipcdetail::winapi_named_recursive_mutex::winapi_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_recursive_mutex.hpp, строка 59 · function

```
boost::interprocess::ipcdetail::winapi_named_recursive_mutex::winapi_named_recursive_mutex(open_or_create_t,const wchar_t * name,const permissions & perm=permissions ())
```

AST · строки 59–61

```
60 Инициализирует — : winapi_named_mutex(open_or_create_t(), name, perm)
61 Пустое тело функции.
```

<a id="sym-1672987"></a>

## boost::interprocess::ipcdetail::winapi_named_recursive_mutex::winapi_named_recursive_mutex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_recursive_mutex.hpp, строка 63 · function

```
boost::interprocess::ipcdetail::winapi_named_recursive_mutex::winapi_named_recursive_mutex(open_only_t,const wchar_t * name)
```

AST · строки 63–65

```
64 Инициализирует — : winapi_named_mutex(open_only_t(), name)
65 Пустое тело функции.
```

<a id="sym-1672988"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 41 · prototype

```
boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore()
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1672989"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 42 · prototype

```
boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore(const winapi_named_semaphore &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672990"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 43 · prototype

```
winapi_named_semaphore & boost::interprocess::ipcdetail::winapi_named_semaphore::operator =(const winapi_named_semaphore &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1672991"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 47 · prototype

```
boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore(create_only_t,const char * name,unsigned int initialCount,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1674.md#sym-1673016)

<a id="sym-1672992"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 49 · prototype

```
boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore(open_or_create_t,const char * name,unsigned int initialCount,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1674.md#sym-1673017)

<a id="sym-1672993"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 51 · prototype

```
boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore(open_only_t,const char * name)
```

[Разбор связанной реализации](symbols-1674.md#sym-1673018)

<a id="sym-1672994"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 53 · prototype

```
boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore(create_only_t,const wchar_t * name,unsigned int initialCount,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1674.md#sym-1673019)

<a id="sym-1672995"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 55 · prototype

```
boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore(open_or_create_t,const wchar_t * name,unsigned int initialCount,const permissions & perm=permissions ())
```

[Разбор связанной реализации](symbols-1674.md#sym-1673020)

<a id="sym-1672996"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 57 · prototype

```
boost::interprocess::ipcdetail::winapi_named_semaphore::winapi_named_semaphore(open_only_t,const wchar_t * name)
```

[Разбор связанной реализации](symbols-1674.md#sym-1673021)

<a id="sym-1672997"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::~winapi_named_semaphore

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 59 · prototype

```
boost::interprocess::ipcdetail::winapi_named_semaphore::~winapi_named_semaphore()
```

[Разбор связанной реализации](symbols-1674.md#sym-1673014)

<a id="sym-1672998"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::post

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 61 · prototype

```
void boost::interprocess::ipcdetail::winapi_named_semaphore::post()
```

[Разбор связанной реализации](symbols-1674.md#sym-1673022)

<a id="sym-1672999"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 62 · prototype

```
void boost::interprocess::ipcdetail::winapi_named_semaphore::wait()
```

[Разбор связанной реализации](symbols-1674.md#sym-1673023)

<a id="sym-1673000"></a>

## boost::interprocess::ipcdetail::winapi_named_semaphore::try_wait

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/interprocess/sync/windows/named_semaphore.hpp, строка 63 · prototype

```
bool boost::interprocess::ipcdetail::winapi_named_semaphore::try_wait()
```

[Разбор связанной реализации](symbols-1674.md#sym-1673024)

