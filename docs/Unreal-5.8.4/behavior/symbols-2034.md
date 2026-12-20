# Записи 2033001–2034000

[По модулям](README.md) · [Предыдущий том](symbols-2033.md) · [Следующий том](symbols-2035.md)

<a id="sym-2033001"></a>

## absl::MutexLock::MutexLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 546 · prototype

```
absl::MutexLock::MutexLock(MutexLock &&)
```

Явное объявление · строки 546–546

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033002"></a>

## absl::MutexLock::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 547 · prototype

```
MutexLock & absl::MutexLock::operator =(const MutexLock &)
```

Явное объявление · строки 547–547

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033003"></a>

## absl::MutexLock::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 548 · prototype

```
MutexLock & absl::MutexLock::operator =(MutexLock &&)
```

Явное объявление · строки 548–548

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033004"></a>

## absl::MutexLock::ABSL_UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 550 · function

```
~MutexLock () absl::MutexLock::ABSL_UNLOCK_FUNCTION()
```

Передаёт управление this->mu_->Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 550–550

```
550 Вызывает this->mu_->Unlock()
```

<a id="sym-2033005"></a>

## absl::ReaderMutexLock::ABSL_SHARED_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 562 · function

```
Mutex * mu absl::ReaderMutexLock::ABSL_SHARED_LOCK_FUNCTION(mu)
```

AST · строки 562–564

```
562 Инициализирует — : mu_(mu)
563 Вызывает mu->ReaderLock()
```

<a id="sym-2033006"></a>

## absl::ReaderMutexLock::ReaderMutexLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 566 · function

```
absl::ReaderMutexLock::ReaderMutexLock(Mutex * mu,const Condition & cond)
```

Передаёт управление mu->ReaderLockWhen с аргументами cond. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 566–570

```
569 Вызывает mu->ReaderLockWhen(cond)
```

<a id="sym-2033007"></a>

## absl::ReaderMutexLock::ReaderMutexLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 572 · prototype

```
absl::ReaderMutexLock::ReaderMutexLock(const ReaderMutexLock &)
```

Явное объявление · строки 572–572

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033008"></a>

## absl::ReaderMutexLock::ReaderMutexLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 573 · prototype

```
absl::ReaderMutexLock::ReaderMutexLock(ReaderMutexLock &&)
```

Явное объявление · строки 573–573

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033009"></a>

## absl::ReaderMutexLock::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 574 · prototype

```
ReaderMutexLock & absl::ReaderMutexLock::operator =(const ReaderMutexLock &)
```

Явное объявление · строки 574–574

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033010"></a>

## absl::ReaderMutexLock::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 575 · prototype

```
ReaderMutexLock & absl::ReaderMutexLock::operator =(ReaderMutexLock &&)
```

Явное объявление · строки 575–575

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033011"></a>

## absl::ReaderMutexLock::ABSL_UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 577 · function

```
~ReaderMutexLock () absl::ReaderMutexLock::ABSL_UNLOCK_FUNCTION()
```

Передаёт управление this->mu_->ReaderUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 577–577

```
577 Вызывает this->mu_->ReaderUnlock()
```

<a id="sym-2033012"></a>

## absl::WriterMutexLock::ABSL_EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 589 · function

```
Mutex * mu absl::WriterMutexLock::ABSL_EXCLUSIVE_LOCK_FUNCTION(mu)
```

AST · строки 589–592

```
590 Инициализирует — : mu_(mu)
591 Вызывает mu->WriterLock()
```

<a id="sym-2033013"></a>

## absl::WriterMutexLock::WriterMutexLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 594 · function

```
absl::WriterMutexLock::WriterMutexLock(Mutex * mu,const Condition & cond)
```

Передаёт управление mu->WriterLockWhen с аргументами cond. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 594–598

```
597 Вызывает mu->WriterLockWhen(cond)
```

<a id="sym-2033014"></a>

## absl::WriterMutexLock::WriterMutexLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 600 · prototype

```
absl::WriterMutexLock::WriterMutexLock(const WriterMutexLock &)
```

Явное объявление · строки 600–600

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033015"></a>

## absl::WriterMutexLock::WriterMutexLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 601 · prototype

```
absl::WriterMutexLock::WriterMutexLock(WriterMutexLock &&)
```

Явное объявление · строки 601–601

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033016"></a>

## absl::WriterMutexLock::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 602 · prototype

```
WriterMutexLock & absl::WriterMutexLock::operator =(const WriterMutexLock &)
```

Явное объявление · строки 602–602

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033017"></a>

## absl::WriterMutexLock::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 603 · prototype

```
WriterMutexLock & absl::WriterMutexLock::operator =(WriterMutexLock &&)
```

Явное объявление · строки 603–603

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033018"></a>

## absl::WriterMutexLock::ABSL_UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 605 · function

```
~WriterMutexLock () absl::WriterMutexLock::ABSL_UNLOCK_FUNCTION()
```

Передаёт управление this->mu_->WriterUnlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 605–605

```
605 Вызывает this->mu_->WriterUnlock()
```

<a id="sym-2033019"></a>

## absl::Condition::Condition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 666 · prototype

```
absl::Condition::Condition(bool (* func)(void *),void * arg)
```

Комментарий исходника

```
A Condition that returns the result of "(*func)(arg)"
```

<a id="sym-2033020"></a>

## absl::Condition::Condition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 678 · prototype

```
absl::Condition::Condition(bool (* func)(T *),T * arg)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033064)

Комментарий исходника

```
Templated version for people who are averse to casts.

To use a lambda, prepend it with unary plus, which converts the lambda
into a function pointer:
Condition(+[](T* t) { return ...; }, arg).

Note: lambdas in this case must contain no bound variables.

See class comment for performance advice.
```

<a id="sym-2033021"></a>

## absl::Condition::Condition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 689 · prototype

```
absl::Condition::Condition(T * object,bool (absl::internal::identity<T>::type::* method)())
```

[Разбор связанной реализации](symbols-2034.md#sym-2033065)

Комментарий исходника

```
Templated version for invoking a method that returns a `bool`.

`Condition(object, &Class::Method)` constructs a `Condition` that evaluates
`object->Method()`.

Implementation Note: `absl::internal::identity` is used to allow methods to
come from base classes. A simpler signature like
`Condition(T*, bool (T::*)())` does not suffice.
```

<a id="sym-2033022"></a>

## absl::Condition::Condition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 693 · prototype

```
absl::Condition::Condition(const T * object,bool (absl::internal::identity<T>::type::* method)()const)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033066)

Комментарий исходника

```
Same as above, for const members
```

<a id="sym-2033023"></a>

## absl::Condition::Condition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 697 · prototype

```
absl::Condition::Condition(const bool * cond)
```

Комментарий исходника

```
A Condition that returns the value of `*cond`
```

<a id="sym-2033024"></a>

## absl::Condition::Condition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 726 · function

```
absl::Condition::Condition(const T * obj)
```

AST · строки 726–727

```
727 Инициализирует — : Condition(obj, static_cast<bool (T::*)() const>(&T::operator()))
727 Пустое тело функции.
```

<a id="sym-2033025"></a>

## absl::Condition::Eval

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 733 · prototype

```
bool absl::Condition::Eval() const
```

Комментарий исходника

```
Evaluates the condition.
```

<a id="sym-2033026"></a>

## absl::Condition::GuaranteedEqual

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 742 · prototype

```
bool absl::Condition::GuaranteedEqual(const Condition * a,const Condition * b)
```

Комментарий исходника

```
Returns `true` if the two conditions are guaranteed to return the same
value if evaluated at the same time, `false` if the evaluation *may* return
different results.

Two `Condition` values are guaranteed equal if both their `func` and `arg`
components are the same. A null pointer is equivalent to a `true`
condition.
```

<a id="sym-2033027"></a>

## absl::Condition::Condition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 755 · prototype

```
absl::Condition::Condition()
```

Реализация для этой записи пока не установлена.

<a id="sym-2033028"></a>

## absl::Condition::CallVoidPtrFunction

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 758 · prototype

```
bool absl::Condition::CallVoidPtrFunction(const Condition *)
```

Комментарий исходника

```
Various functions eval_ can point to:
```

<a id="sym-2033029"></a>

## absl::Condition::CastAndCallFunction

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 759 · prototype

```
bool absl::Condition::CastAndCallFunction(const Condition * c)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033063)

<a id="sym-2033030"></a>

## absl::Condition::CastAndCallMethod

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 760 · prototype

```
bool absl::Condition::CastAndCallMethod(const Condition * c)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033062)

<a id="sym-2033031"></a>

## absl::CondVar::CondVar

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 802 · prototype

```
absl::CondVar::CondVar()
```

[Разбор связанной реализации](symbols-2034.md#sym-2033061)

Комментарий исходника

```
A `CondVar` allocated on the heap or on the stack can use the this
constructor.
```

<a id="sym-2033032"></a>

## absl::CondVar::~CondVar

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 803 · prototype

```
absl::CondVar::~CondVar()
```

Реализация для этой записи пока не установлена.

<a id="sym-2033033"></a>

## absl::CondVar::Wait

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 812 · prototype

```
void absl::CondVar::Wait(Mutex * mu)
```

Комментарий исходника

```
CondVar::Wait()

Atomically releases a `Mutex` and blocks on this condition variable.
Waits until awakened by a call to `Signal()` or `SignalAll()` (or a
spurious wakeup), then reacquires the `Mutex` and returns.

Requires and ensures that the current thread holds the `Mutex`.
```

<a id="sym-2033034"></a>

## absl::CondVar::WaitWithTimeout

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 827 · prototype

```
bool absl::CondVar::WaitWithTimeout(Mutex * mu,absl::Duration timeout)
```

Комментарий исходника

```
CondVar::WaitWithTimeout()

Atomically releases a `Mutex` and blocks on this condition variable.
Waits until awakened by a call to `Signal()` or `SignalAll()` (or a
spurious wakeup), or until the timeout has expired, then reacquires
the `Mutex` and returns.

Returns true if the timeout has expired without this `CondVar`
being signalled in any manner. If both the timeout has expired
and this `CondVar` has been signalled, the implementation is free
to return `true` or `false`.

Requires and ensures that the current thread holds the `Mutex`.
```

<a id="sym-2033035"></a>

## absl::CondVar::WaitWithDeadline

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 844 · prototype

```
bool absl::CondVar::WaitWithDeadline(Mutex * mu,absl::Time deadline)
```

Комментарий исходника

```
CondVar::WaitWithDeadline()

Atomically releases a `Mutex` and blocks on this condition variable.
Waits until awakened by a call to `Signal()` or `SignalAll()` (or a
spurious wakeup), or until the deadline has passed, then reacquires
the `Mutex` and returns.

Deadlines in the past are equivalent to an immediate deadline.

Returns true if the deadline has passed without this `CondVar`
being signalled in any manner. If both the deadline has passed
and this `CondVar` has been signalled, the implementation is free
to return `true` or `false`.

Requires and ensures that the current thread holds the `Mutex`.
```

<a id="sym-2033036"></a>

## absl::CondVar::Signal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 849 · prototype

```
void absl::CondVar::Signal()
```

Комментарий исходника

```
CondVar::Signal()

Signal this `CondVar`; wake at least one waiter if one exists.
```

<a id="sym-2033037"></a>

## absl::CondVar::SignalAll

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 854 · prototype

```
void absl::CondVar::SignalAll()
```

Комментарий исходника

```
CondVar::SignalAll()

Signal this `CondVar`; wake all waiters.
```

<a id="sym-2033038"></a>

## absl::CondVar::EnableDebugLog

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 861 · prototype

```
void absl::CondVar::EnableDebugLog(const char * name)
```

Комментарий исходника

```
CondVar::EnableDebugLog()

Causes all subsequent uses of this `CondVar` to be logged via
`ABSL_RAW_LOG(INFO)`. Log entries are tagged with `name` if `name != 0`.
Note: this method substantially reduces `CondVar` performance.
```

<a id="sym-2033039"></a>

## absl::CondVar::WaitCommon

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 864 · prototype

```
bool absl::CondVar::WaitCommon(Mutex * mutex,synchronization_internal::KernelTimeout t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033040"></a>

## absl::CondVar::Remove

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 865 · prototype

```
void absl::CondVar::Remove(base_internal::PerThreadSynch * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033041"></a>

## absl::CondVar::Wakeup

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 866 · prototype

```
void absl::CondVar::Wakeup(base_internal::PerThreadSynch * w)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033042"></a>

## absl::CondVar::CondVar

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 868 · prototype

```
absl::CondVar::CondVar(const CondVar &)
```

Явное объявление · строки 868–868

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033043"></a>

## absl::CondVar::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 869 · prototype

```
CondVar & absl::CondVar::operator =(const CondVar &)
```

Явное объявление · строки 869–869

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033044"></a>

## absl::MutexLockMaybe::ABSL_EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 883 · function

```
Mutex * mu absl::MutexLockMaybe::ABSL_EXCLUSIVE_LOCK_FUNCTION(mu)
```

AST · строки 883–888

```
884 Инициализирует — : mu_(mu)
885 Если (this->mu_ != nullptr)
886   Вызывает this->mu_->Lock()
```

<a id="sym-2033045"></a>

## absl::MutexLockMaybe::MutexLockMaybe

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 890 · function

```
absl::MutexLockMaybe::MutexLockMaybe(Mutex * mu,const Condition & cond)
```

Границы Ctags · строки 890–896

```
893 Если (this->mu_ != nullptr)
894   Вызывает this->mu_->LockWhen(cond)
```

<a id="sym-2033046"></a>

## absl::MutexLockMaybe::ABSL_UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 898 · function

```
~MutexLockMaybe () absl::MutexLockMaybe::ABSL_UNLOCK_FUNCTION()
```

AST · строки 898–900

```
899 Если (this->mu_ != nullptr)
899   Вызывает this->mu_->Unlock()
```

<a id="sym-2033047"></a>

## absl::MutexLockMaybe::MutexLockMaybe

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 904 · prototype

```
absl::MutexLockMaybe::MutexLockMaybe(const MutexLockMaybe &)
```

Явное объявление · строки 904–904

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033048"></a>

## absl::MutexLockMaybe::MutexLockMaybe

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 905 · prototype

```
absl::MutexLockMaybe::MutexLockMaybe(MutexLockMaybe &&)
```

Явное объявление · строки 905–905

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033049"></a>

## absl::MutexLockMaybe::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 906 · prototype

```
MutexLockMaybe & absl::MutexLockMaybe::operator =(const MutexLockMaybe &)
```

Явное объявление · строки 906–906

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033050"></a>

## absl::MutexLockMaybe::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 907 · prototype

```
MutexLockMaybe & absl::MutexLockMaybe::operator =(MutexLockMaybe &&)
```

Явное объявление · строки 907–907

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033051"></a>

## absl::ReleasableMutexLock::ABSL_EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 916 · function

```
Mutex * mu absl::ReleasableMutexLock::ABSL_EXCLUSIVE_LOCK_FUNCTION(mu)
```

AST · строки 916–919

```
917 Инициализирует — : mu_(mu)
918 Вызывает this->mu_->Lock()
```

<a id="sym-2033052"></a>

## absl::ReleasableMutexLock::ReleasableMutexLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 921 · function

```
absl::ReleasableMutexLock::ReleasableMutexLock(Mutex * mu,const Condition & cond)
```

Передаёт управление this->mu_->LockWhen с аргументами cond. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 921–925

```
924 Вызывает this->mu_->LockWhen(cond)
```

<a id="sym-2033053"></a>

## absl::ReleasableMutexLock::ABSL_UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 927 · function

```
~ReleasableMutexLock () absl::ReleasableMutexLock::ABSL_UNLOCK_FUNCTION()
```

AST · строки 927–929

```
928 Если (this->mu_ != nullptr)
928   Вызывает this->mu_->Unlock()
```

<a id="sym-2033054"></a>

## absl::ReleasableMutexLock::Release

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 931 · prototype

```
void absl::ReleasableMutexLock::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-2033055"></a>

## absl::ReleasableMutexLock::ReleasableMutexLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 935 · prototype

```
absl::ReleasableMutexLock::ReleasableMutexLock(const ReleasableMutexLock &)
```

Явное объявление · строки 935–935

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033056"></a>

## absl::ReleasableMutexLock::ReleasableMutexLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 936 · prototype

```
absl::ReleasableMutexLock::ReleasableMutexLock(ReleasableMutexLock &&)
```

Явное объявление · строки 936–936

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033057"></a>

## absl::ReleasableMutexLock::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 937 · prototype

```
ReleasableMutexLock & absl::ReleasableMutexLock::operator =(const ReleasableMutexLock &)
```

Явное объявление · строки 937–937

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033058"></a>

## absl::ReleasableMutexLock::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 938 · prototype

```
ReleasableMutexLock & absl::ReleasableMutexLock::operator =(ReleasableMutexLock &&)
```

Явное объявление · строки 938–938

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033059"></a>

## absl::Mutex::Mutex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 941 · function

```
absl::Mutex::Mutex()
```

AST · строки 941–943

```
941 Инициализирует — : mu_(0)
942 Вызывает ABSL_TSAN_MUTEX_CREATE(this, __tsan_mutex_not_static)
```

<a id="sym-2033060"></a>

## absl::Mutex::Mutex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 945 · function

```
absl::Mutex::Mutex(absl::ConstInitType)
```

AST · строки 945–945

```
945 Инициализирует — : mu_(0)
945 Пустое тело функции.
```

<a id="sym-2033061"></a>

## absl::CondVar::CondVar

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 947 · function

```
absl::CondVar::CondVar()
```

AST · строки 947–947

```
947 Инициализирует — : cv_(0)
947 Пустое тело функции.
```

<a id="sym-2033062"></a>

## absl::Condition::CastAndCallMethod

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 951 · function

```
bool absl::Condition::CastAndCallMethod(const Condition * c)
```

AST с фрагментами · строки 951–956

```
952 Операция — typedef bool (T::*MemberType)();
953 Объявляет — MemberType rm = reinterpret_cast<MemberType>(c->method_);
954 Объявляет — T *x = static_cast<T *>(c->arg_);
955 Возвращает (x->*rm)()
```

<a id="sym-2033063"></a>

## absl::Condition::CastAndCallFunction

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 960 · function

```
bool absl::Condition::CastAndCallFunction(const Condition * c)
```

AST · строки 960–965

```
961 Операция — typedef bool (*FuncType)(T *);
962 Объявляет — FuncType fn = reinterpret_cast<FuncType>(c->function_);
963 Объявляет — T *x = static_cast<T *>(c->arg_);
964 Возвращает (*fn)(x)
```

<a id="sym-2033064"></a>

## absl::Condition::Condition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 968 · function

```
absl::Condition::Condition(bool (* func)(T *),T * arg)
```

AST · строки 968–972

```
969 Инициализирует — : eval_(&CastAndCallFunction<T>), function_(reinterpret_cast<InternalFunctionType>(func)), method_(nullptr), arg_(const_cast<void *>(static_cast<const void *>(arg)))
972 Пустое тело функции.
```

<a id="sym-2033065"></a>

## absl::Condition::Condition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 975 · function

```
absl::Condition::Condition(T * object,bool (absl::internal::identity<T>::type::* method)())
```

AST · строки 975–980

```
977 Инициализирует — : eval_(&CastAndCallMethod<T>), function_(nullptr), method_(reinterpret_cast<InternalMethodType>(method)), arg_(object)
980 Пустое тело функции.
```

<a id="sym-2033066"></a>

## absl::Condition::Condition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 983 · function

```
absl::Condition::Condition(const T * object,bool (absl::internal::identity<T>::type::* method)()const)
```

AST · строки 983–989

```
986 Инициализирует — : eval_(&CastAndCallMethod<T>), function_(nullptr), method_(reinterpret_cast<InternalMethodType>(method)), arg_(reinterpret_cast<void *>(const_cast<T *>(object)))
989 Пустое тело функции.
```

<a id="sym-2033067"></a>

## absl::RegisterMutexProfiler

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 1002 · prototype

```
void absl::RegisterMutexProfiler(void (* fn)(int64_t wait_cycles))
```

Комментарий исходника

```
Register hooks for profiling support.

The function pointer registered here will be called whenever a mutex is
contended.  The callback is given the cycles for which waiting happened (as
measured by //absl/base/internal/cycleclock.h, and which may not
be real "cycle" counts.)

Calls to this function do not race or block, but there is no ordering
guaranteed between calls to this function and call to the provided hook.
In particular, the previously registered hook may still be called for some
time after this function returns.
```

<a id="sym-2033068"></a>

## absl::RegisterMutexTracer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 1015 · prototype

```
void absl::RegisterMutexTracer(void (* fn)(const char * msg,const void * obj,int64_t wait_cycles))
```

Комментарий исходника

```
Register a hook for Mutex tracing.

The function pointer registered here will be called whenever a mutex is
contended.  The callback is given an opaque handle to the contended mutex,
an event name, and the number of wait cycles (as measured by
//absl/base/internal/cycleclock.h, and which may not be real
"cycle" counts.)

The only event name currently sent is "slow release".

This has the same memory ordering concerns as RegisterMutexProfiler() above.
```

<a id="sym-2033069"></a>

## absl::RegisterCondVarTracer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 1032 · prototype

```
void absl::RegisterCondVarTracer(void (* fn)(const char * msg,const void * cv))
```

Комментарий исходника

```
Register a hook for CondVar tracing.

The function pointer registered here will be called here on various CondVar
events.  The callback is given an opaque handle to the CondVar object and
a string identifying the event.  This is thread-safe, but only a single
tracer can be registered.

Events that can be sent are "Wait", "Unwait", "Signal wakeup", and
"SignalAll wakeup".

This has the same memory ordering concerns as RegisterMutexProfiler() above.
```

<a id="sym-2033070"></a>

## absl::RegisterSymbolizer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 1048 · prototype

```
ABSL_DEPRECATED ("absl::RegisterSymbolizer() is deprecated and will be removed ""on or after 2023-05-01")void absl::RegisterSymbolizer(bool (* fn)(const void * pc,char * out,int out_size))
```

Реализация для этой записи пока не установлена.

<a id="sym-2033071"></a>

## absl::EnableMutexInvariantDebugging

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 1055 · prototype

```
void absl::EnableMutexInvariantDebugging(bool enabled)
```

Комментарий исходника

```
EnableMutexInvariantDebugging()

Enable or disable global support for Mutex invariant debugging.  If enabled,
then invariant predicates can be registered per-Mutex for debug checking.
See Mutex::EnableInvariantDebugging().
```

<a id="sym-2033072"></a>

## absl::SetMutexDeadlockDetectionMode

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 1075 · prototype

```
void absl::SetMutexDeadlockDetectionMode(OnDeadlockCycle mode)
```

Комментарий исходника

```
SetMutexDeadlockDetectionMode()

Enable or disable global support for detection of potential deadlocks
due to Mutex lock ordering inversions.  When set to 'kIgnore', tracking of
lock ordering is disabled.  Otherwise, in debug builds, a lock ordering graph
will be maintained internally, and detected cycles will be reported in
the manner chosen here.
```

<a id="sym-2033073"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 1087 · prototype

```
void ABSL_INTERNAL_C_SYMBOL(AbslInternalMutexYield)
```

[Одноимённые определения макроса](macros.md#macro-9)

<a id="sym-2033074"></a>

## absl::Notification::Notification

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/notification.h, строка 68 · function

```
absl::Notification::Notification()
```

AST · строки 68–68

```
68 Инициализирует — : notified_yet_(false)
68 Пустое тело функции.
```

<a id="sym-2033075"></a>

## absl::Notification::Notification

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/notification.h, строка 69 · function

```
absl::Notification::Notification(bool prenotify)
```

AST · строки 69–69

```
69 Инициализирует — : notified_yet_(prenotify)
69 Пустое тело функции.
```

<a id="sym-2033076"></a>

## absl::Notification::Notification

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/notification.h, строка 70 · prototype

```
absl::Notification::Notification(const Notification &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033077"></a>

## absl::Notification::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/notification.h, строка 71 · prototype

```
Notification & absl::Notification::operator =(const Notification &)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033078"></a>

## absl::Notification::~Notification

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/notification.h, строка 72 · prototype

```
absl::Notification::~Notification()
```

Реализация для этой записи пока не установлена.

<a id="sym-2033079"></a>

## absl::Notification::HasBeenNotified

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/notification.h, строка 77 · function

```
ABSL_MUST_USE_RESULT bool absl::Notification::HasBeenNotified() const
```

Возвращает результат HasBeenNotifiedInternal с аргументами &this->notified_yet_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–79

```
78 Возвращает HasBeenNotifiedInternal(&this->notified_yet_)
```

<a id="sym-2033080"></a>

## absl::Notification::WaitForNotification

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/notification.h, строка 86 · prototype

```
void absl::Notification::WaitForNotification() const
```

Комментарий исходника

```
Notification::WaitForNotification()

Blocks the calling thread until the notification's "notified" state is
`true`. Note that if `Notify()` has been previously called on this
notification, this function will immediately return.
```

<a id="sym-2033081"></a>

## absl::Notification::WaitForNotificationWithTimeout

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/notification.h, строка 93 · prototype

```
bool absl::Notification::WaitForNotificationWithTimeout(absl::Duration timeout) const
```

Комментарий исходника

```
Notification::WaitForNotificationWithTimeout()

Blocks until either the notification's "notified" state is `true` (which
may occur immediately) or the timeout has elapsed, returning the value of
its "notified" state in either case.
```

<a id="sym-2033082"></a>

## absl::Notification::WaitForNotificationWithDeadline

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/notification.h, строка 100 · prototype

```
bool absl::Notification::WaitForNotificationWithDeadline(absl::Time deadline) const
```

Комментарий исходника

```
Notification::WaitForNotificationWithDeadline()

Blocks until either the notification's "notified" state is `true` (which
may occur immediately) or the deadline has expired, returning the value of
its "notified" state in either case.
```

<a id="sym-2033083"></a>

## absl::Notification::Notify

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/notification.h, строка 108 · prototype

```
void absl::Notification::Notify()
```

Комментарий исходника

```
Notification::Notify()

Sets the "notified" state of this notification to `true` and wakes waiting
threads. Note: do not call `Notify()` multiple times on the same
`Notification`; calling `Notify()` more than once on the same notification
results in undefined behavior.
```

<a id="sym-2033084"></a>

## absl::Notification::HasBeenNotifiedInternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/notification.h, строка 111 · function

```
bool absl::Notification::HasBeenNotifiedInternal(const std::atomic<bool> * notified_yet)
```

Возвращает результат notified_yet->load с аргументами std::memory_order_acquire. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает notified_yet->load(std::memory_order_acquire)
```

<a id="sym-2033085"></a>

## absl::GetWeekday

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 383 · function

```
Weekday absl::GetWeekday(CivilSecond cs)
```

Возвращает результат time_internal::cctz::get_weekday с аргументами cs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–385

```
384 Возвращает time_internal::cctz::get_weekday(cs)
```

<a id="sym-2033086"></a>

## absl::NextWeekday

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 417 · function

```
CivilDay absl::NextWeekday(CivilDay cd,Weekday wd)
```

AST · строки 417–419

```
418 Возвращает CivilDay(time_internal::cctz::next_weekday(cd, wd))
```

<a id="sym-2033087"></a>

## absl::PrevWeekday

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 420 · function

```
CivilDay absl::PrevWeekday(CivilDay cd,Weekday wd)
```

AST · строки 420–422

```
421 Возвращает CivilDay(time_internal::cctz::prev_weekday(cd, wd))
```

<a id="sym-2033088"></a>

## absl::GetYearDay

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 435 · function

```
int absl::GetYearDay(CivilSecond cs)
```

Возвращает результат time_internal::cctz::get_yearday с аргументами cs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–437

```
436 Возвращает time_internal::cctz::get_yearday(cs)
```

<a id="sym-2033089"></a>

## absl::FormatCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 458 · prototype

```
std::string absl::FormatCivilTime(CivilSecond c)
```

Комментарий исходника

```
FormatCivilTime()

Formats the given civil-time value into a string value of the following
format:

Type        | Format
---------------------------------
CivilSecond | YYYY-MM-DDTHH:MM:SS
CivilMinute | YYYY-MM-DDTHH:MM
CivilHour   | YYYY-MM-DDTHH
CivilDay    | YYYY-MM-DD
CivilMonth  | YYYY-MM
CivilYear   | YYYY

Example:

absl::CivilDay d = absl::CivilDay(1969, 7, 20);
std::string day_string = absl::FormatCivilTime(d);  // "1969-07-20"
```

<a id="sym-2033090"></a>

## absl::FormatCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 459 · prototype

```
std::string absl::FormatCivilTime(CivilMinute c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033091"></a>

## absl::FormatCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 460 · prototype

```
std::string absl::FormatCivilTime(CivilHour c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033092"></a>

## absl::FormatCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 461 · prototype

```
std::string absl::FormatCivilTime(CivilDay c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033093"></a>

## absl::FormatCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 462 · prototype

```
std::string absl::FormatCivilTime(CivilMonth c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033094"></a>

## absl::FormatCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 463 · prototype

```
std::string absl::FormatCivilTime(CivilYear c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033095"></a>

## absl::ParseCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 489 · prototype

```
bool absl::ParseCivilTime(absl::string_view s,CivilSecond * c)
```

Комментарий исходника

```
absl::ParseCivilTime()

Parses a civil-time value from the specified `absl::string_view` into the
passed output parameter. Returns `true` upon successful parsing.

The expected form of the input string is as follows:

Type        | Format
---------------------------------
CivilSecond | YYYY-MM-DDTHH:MM:SS
CivilMinute | YYYY-MM-DDTHH:MM
CivilHour   | YYYY-MM-DDTHH
CivilDay    | YYYY-MM-DD
CivilMonth  | YYYY-MM
CivilYear   | YYYY

Example:

absl::CivilDay d;
bool ok = absl::ParseCivilTime("2018-01-02", &d); // OK

Note that parsing will fail if the string's format does not match the
expected type exactly. `ParseLenientCivilTime()` below is more lenient.
```

<a id="sym-2033096"></a>

## absl::ParseCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 490 · prototype

```
bool absl::ParseCivilTime(absl::string_view s,CivilMinute * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033097"></a>

## absl::ParseCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 491 · prototype

```
bool absl::ParseCivilTime(absl::string_view s,CivilHour * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033098"></a>

## absl::ParseCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 492 · prototype

```
bool absl::ParseCivilTime(absl::string_view s,CivilDay * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033099"></a>

## absl::ParseCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 493 · prototype

```
bool absl::ParseCivilTime(absl::string_view s,CivilMonth * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033100"></a>

## absl::ParseCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 494 · prototype

```
bool absl::ParseCivilTime(absl::string_view s,CivilYear * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033101"></a>

## absl::ParseLenientCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 509 · prototype

```
bool absl::ParseLenientCivilTime(absl::string_view s,CivilSecond * c)
```

Комментарий исходника

```
ParseLenientCivilTime()

Parses any of the formats accepted by `absl::ParseCivilTime()`, but is more
lenient if the format of the string does not exactly match the associated
type.

Example:

absl::CivilDay d;
bool ok = absl::ParseLenientCivilTime("1969-07-20", &d); // OK
ok = absl::ParseLenientCivilTime("1969-07-20T10", &d);   // OK: T10 floored
ok = absl::ParseLenientCivilTime("1969-07", &d);   // OK: day defaults to 1
```

<a id="sym-2033102"></a>

## absl::ParseLenientCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 510 · prototype

```
bool absl::ParseLenientCivilTime(absl::string_view s,CivilMinute * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033103"></a>

## absl::ParseLenientCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 511 · prototype

```
bool absl::ParseLenientCivilTime(absl::string_view s,CivilHour * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033104"></a>

## absl::ParseLenientCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 512 · prototype

```
bool absl::ParseLenientCivilTime(absl::string_view s,CivilDay * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033105"></a>

## absl::ParseLenientCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 513 · prototype

```
bool absl::ParseLenientCivilTime(absl::string_view s,CivilMonth * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033106"></a>

## absl::ParseLenientCivilTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 514 · prototype

```
bool absl::ParseLenientCivilTime(absl::string_view s,CivilYear * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033107"></a>

## absl::time_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 528 · prototype

```
std::ostream & absl::time_internal::operator <<(std::ostream & os,CivilYear y)
```

Комментарий исходника

```
Streaming Operators

Each civil-time type may be sent to an output stream using operator<<().
The result matches the string produced by `FormatCivilTime()`.

Example:

absl::CivilDay d = absl::CivilDay(1969, 7, 20);
std::cout << "Date is: " << d << "\n";
```

<a id="sym-2033108"></a>

## absl::time_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 529 · prototype

```
std::ostream & absl::time_internal::operator <<(std::ostream & os,CivilMonth m)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033109"></a>

## absl::time_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 530 · prototype

```
std::ostream & absl::time_internal::operator <<(std::ostream & os,CivilDay d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033110"></a>

## absl::time_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 531 · prototype

```
std::ostream & absl::time_internal::operator <<(std::ostream & os,CivilHour h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033111"></a>

## absl::time_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 532 · prototype

```
std::ostream & absl::time_internal::operator <<(std::ostream & os,CivilMinute m)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033112"></a>

## absl::time_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 533 · prototype

```
std::ostream & absl::time_internal::operator <<(std::ostream & os,CivilSecond s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033113"></a>

## absl::time_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 540 · prototype

```
bool absl::time_internal::AbslParseFlag(absl::string_view s,CivilSecond * c,std::string * error)
```

Комментарий исходника

```
AbslParseFlag()

Parses the command-line flag string representation `s` into a civil-time
value. Flags must be specified in a format that is valid for
`absl::ParseLenientCivilTime()`.
```

<a id="sym-2033114"></a>

## absl::time_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 541 · prototype

```
bool absl::time_internal::AbslParseFlag(absl::string_view s,CivilMinute * c,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033115"></a>

## absl::time_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 542 · prototype

```
bool absl::time_internal::AbslParseFlag(absl::string_view s,CivilHour * c,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033116"></a>

## absl::time_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 543 · prototype

```
bool absl::time_internal::AbslParseFlag(absl::string_view s,CivilDay * c,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033117"></a>

## absl::time_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 544 · prototype

```
bool absl::time_internal::AbslParseFlag(absl::string_view s,CivilMonth * c,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033118"></a>

## absl::time_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 545 · prototype

```
bool absl::time_internal::AbslParseFlag(absl::string_view s,CivilYear * c,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033119"></a>

## absl::time_internal::AbslUnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 551 · prototype

```
std::string absl::time_internal::AbslUnparseFlag(CivilSecond c)
```

Комментарий исходника

```
AbslUnparseFlag()

Unparses a civil-time value into a command-line string representation using
the format specified by `absl::ParseCivilTime()`.
```

<a id="sym-2033120"></a>

## absl::time_internal::AbslUnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 552 · prototype

```
std::string absl::time_internal::AbslUnparseFlag(CivilMinute c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033121"></a>

## absl::time_internal::AbslUnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 553 · prototype

```
std::string absl::time_internal::AbslUnparseFlag(CivilHour c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033122"></a>

## absl::time_internal::AbslUnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 554 · prototype

```
std::string absl::time_internal::AbslUnparseFlag(CivilDay c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033123"></a>

## absl::time_internal::AbslUnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 555 · prototype

```
std::string absl::time_internal::AbslUnparseFlag(CivilMonth c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033124"></a>

## absl::time_internal::AbslUnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/civil_time.h, строка 556 · prototype

```
std::string absl::time_internal::AbslUnparseFlag(CivilYear c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033125"></a>

## absl::Now

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/clock.h, строка 34 · prototype

```
ABSL_NAMESPACE_BEGIN absl::Time absl::Now()
```

Комментарий исходника

```
Now()

Returns the current time, expressed as an `absl::Time` absolute time value.
```

<a id="sym-2033126"></a>

## absl::GetCurrentTimeNanos

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/clock.h, строка 42 · prototype

```
int64_t absl::GetCurrentTimeNanos()
```

Комментарий исходника

```
GetCurrentTimeNanos()

Returns the current time, expressed as a count of nanoseconds since the Unix
Epoch (https://en.wikipedia.org/wiki/Unix_time). Prefer `absl::Now()` instead
for all but the most performance-sensitive cases (i.e. when you are calling
this function hundreds of thousands of times per second).
```

<a id="sym-2033127"></a>

## absl::SleepFor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/clock.h, строка 51 · prototype

```
void absl::SleepFor(absl::Duration duration)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033129)

Комментарий исходника

```
SleepFor()

Sleeps for the specified duration, expressed as an `absl::Duration`.

Notes:
* Signal interruptions will not reduce the sleep duration.
* Returns immediately when passed a nonpositive duration.
```

<a id="sym-2033128"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/clock.h, строка 67 · prototype

```
void ABSL_INTERNAL_C_SYMBOL(AbslInternalSleepFor)
```

[Одноимённые определения макроса](macros.md#macro-9)

<a id="sym-2033129"></a>

## absl::SleepFor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/clock.h, строка 70 · function

```
void absl::SleepFor(absl::Duration duration)
```

AST · строки 70–72

```
71 Вызывает ABSL_INTERNAL_C_SYMBOL(AbslInternalSleepFor)(duration)
```

<a id="sym-2033130"></a>

## absl::time_internal::cctz::detail::fields::fields

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 59 · function

```
CONSTEXPR_M absl::time_internal::cctz::detail::fields::fields(year_t year,month_t month,day_t day,hour_t hour,minute_t minute,second_t second)
```

Границы Ctags · строки 59–61

```
61 Пустое тело функции.
```

<a id="sym-2033131"></a>

## absl::time_internal::cctz::detail::impl::is_leap_year

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 83 · function

```
CONSTEXPR_F bool absl::time_internal::cctz::detail::impl::is_leap_year(year_t y)
```

AST · строки 83–85

```
84 Возвращает y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
```

<a id="sym-2033132"></a>

## absl::time_internal::cctz::detail::impl::year_index

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 86 · function

```
CONSTEXPR_F int absl::time_internal::cctz::detail::impl::year_index(year_t y,month_t m)
```

AST · строки 86–89

```
87 Объявляет — const int yi = static_cast<int>((y + (m > 2)) % 400);
88 Возвращает yi < 0 ? yi + 400 : yi
```

<a id="sym-2033133"></a>

## absl::time_internal::cctz::detail::impl::days_per_century

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 90 · function

```
CONSTEXPR_F int absl::time_internal::cctz::detail::impl::days_per_century(int yi)
```

AST · строки 90–92

```
91 Возвращает 36524 + (yi == 0 || yi > 300)
```

<a id="sym-2033134"></a>

## absl::time_internal::cctz::detail::impl::days_per_4years

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 93 · function

```
CONSTEXPR_F int absl::time_internal::cctz::detail::impl::days_per_4years(int yi)
```

AST · строки 93–95

```
94 Возвращает 1460 + (yi == 0 || yi > 300 || (yi - 1) % 100 < 96)
```

<a id="sym-2033135"></a>

## absl::time_internal::cctz::detail::impl::days_per_year

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 96 · function

```
CONSTEXPR_F int absl::time_internal::cctz::detail::impl::days_per_year(year_t y,month_t m)
```

AST · строки 96–98

```
97 Возвращает is_leap_year(y + (m > 2)) ? 366 : 365
```

<a id="sym-2033136"></a>

## absl::time_internal::cctz::detail::impl::days_per_month

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 99 · function

```
CONSTEXPR_F int absl::time_internal::cctz::detail::impl::days_per_month(year_t y,month_t m)
```

AST с фрагментами · строки 99–104

```
100 Объявляет — CONSTEXPR_D int k_days_per_month[1 + 12] = { -1, 31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31 // non leap year };
103 Возвращает k_days_per_month[m] + (m == 2 && is_leap_year(y))
```

<a id="sym-2033137"></a>

## absl::time_internal::cctz::detail::impl::n_day

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 106 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::impl::n_day(year_t y,month_t m,diff_t d,diff_t cd,hour_t hh,minute_t mm,second_t ss)
```

AST · строки 106–171

```
108 Объявляет — year_t ey = y % 400;
109 Объявляет — const year_t oey = ey;
110 Обновляет ey операцией += с (cd / 146097) * 400
111 Обновляет cd операцией %= с 146097
112 Если (cd < 0)
113   Обновляет ey операцией -= с 400
114   Обновляет cd операцией += с 146097
116 Обновляет ey операцией += с (d / 146097) * 400
117 Записывает в d значение d % 146097 + cd
118 Если (d > 0)
119   Если (d > 146097)
120     Обновляет ey операцией += с 400
121     Обновляет d операцией -= с 146097
123 Иначе
124   Если (d > -365)
127     Обновляет ey операцией -= с 1
128     Обновляет d операцией += с days_per_year(ey, m)
129   Иначе
130     Обновляет ey операцией -= с 400
131     Обновляет d операцией += с 146097
134 Если (d > 365)
135   Объявляет — int yi = year_index(ey, m);
136   Цикл — for (;;)
137     Объявляет — int n = days_per_century(yi);
138     Если (d <= n)
138       Выходит из ближайшего цикла или switch — break;
139     Обновляет d операцией -= с n
140     Обновляет ey операцией += с 100
141     Обновляет yi операцией += с 100
142     Если (yi >= 400)
142       Обновляет yi операцией -= с 400
144   Цикл — for (;;)
145     Объявляет — int n = days_per_4years(yi);
146     Если (d <= n)
146       Выходит из ближайшего цикла или switch — break;
147     Обновляет d операцией -= с n
148     Обновляет ey операцией += с 4
149     Обновляет yi операцией += с 4
150     Если (yi >= 400)
150       Обновляет yi операцией -= с 400
152   Цикл — for (;;)
153     Объявляет — int n = days_per_year(ey, m);
154     Если (d <= n)
154       Выходит из ближайшего цикла или switch — break;
155     Обновляет d операцией -= с n
156     Операция — ++ey
159 Если (d > 28)
160   Цикл — for (;;)
161     Объявляет — int n = days_per_month(ey, m);
162     Если (d <= n)
162       Выходит из ближайшего цикла или switch — break;
163     Обновляет d операцией -= с n
164     Если (++m > 12)
165       Операция — ++ey
166       Записывает в m значение 1
170 Возвращает fields(y + (ey - oey), m, static_cast<day_t>(d), hh, mm, ss)
```

<a id="sym-2033138"></a>

## absl::time_internal::cctz::detail::impl::n_mon

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 172 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::impl::n_mon(year_t y,diff_t m,diff_t d,diff_t cd,hour_t hh,minute_t mm,second_t ss)
```

AST · строки 172–183

```
174 Если (m != 12)
175   Обновляет y операцией += с m / 12
176   Обновляет m операцией %= с 12
177   Если (m <= 0)
178     Обновляет y операцией -= с 1
179     Обновляет m операцией += с 12
182 Возвращает n_day(y, static_cast<month_t>(m), d, cd, hh, mm, ss)
```

<a id="sym-2033139"></a>

## absl::time_internal::cctz::detail::impl::n_hour

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 184 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::impl::n_hour(year_t y,diff_t m,diff_t d,diff_t cd,diff_t hh,minute_t mm,second_t ss)
```

AST · строки 184–193

```
186 Обновляет cd операцией += с hh / 24
187 Обновляет hh операцией %= с 24
188 Если (hh < 0)
189   Обновляет cd операцией -= с 1
190   Обновляет hh операцией += с 24
192 Возвращает n_mon(y, m, d, cd, static_cast<hour_t>(hh), mm, ss)
```

<a id="sym-2033140"></a>

## absl::time_internal::cctz::detail::impl::n_min

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 194 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::impl::n_min(year_t y,diff_t m,diff_t d,diff_t hh,diff_t ch,diff_t mm,second_t ss)
```

AST · строки 194–204

```
196 Обновляет ch операцией += с mm / 60
197 Обновляет mm операцией %= с 60
198 Если (mm < 0)
199   Обновляет ch операцией -= с 1
200   Обновляет mm операцией += с 60
202 Возвращает n_hour(y, m, d, hh / 24 + ch / 24, hh % 24 + ch % 24, static_cast<minute_t>(mm), ss)
```

<a id="sym-2033141"></a>

## absl::time_internal::cctz::detail::impl::n_sec

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 205 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::impl::n_sec(year_t y,diff_t m,diff_t d,diff_t hh,diff_t mm,diff_t ss)
```

AST · строки 205–233

```
208 Если (0 <= ss && ss < 60)
209   Объявляет — const second_t nss = static_cast<second_t>(ss);
210   Если (0 <= mm && mm < 60)
211     Объявляет — const minute_t nmm = static_cast<minute_t>(mm);
212     Если (0 <= hh && hh < 24)
213       Объявляет — const hour_t nhh = static_cast<hour_t>(hh);
214       Если (1 <= d && d <= 28 && 1 <= m && m <= 12)
215         Объявляет — const day_t nd = static_cast<day_t>(d);
216         Объявляет — const month_t nm = static_cast<month_t>(m);
217         Возвращает fields(y, nm, nd, nhh, nmm, nss)
219       Возвращает n_mon(y, m, d, 0, nhh, nmm, nss)
221     Возвращает n_hour(y, m, d, hh / 24, hh % 24, nmm, nss)
223   Возвращает n_min(y, m, d, hh, mm / 60, mm % 60, nss)
225 Объявляет — diff_t cm = ss / 60;
226 Обновляет ss операцией %= с 60
227 Если (ss < 0)
228   Обновляет cm операцией -= с 1
229   Обновляет ss операцией += с 60
231 Возвращает n_min(y, m, d, hh, mm / 60 + cm / 60, mm % 60 + cm % 60, static_cast<second_t>(ss))
```

<a id="sym-2033142"></a>

## absl::time_internal::cctz::detail::step

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 240 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::step(second_tag,fields f,diff_t n)
```

Возвращает результат impl::n_sec с аргументами f.y, f.m, f.d, f.hh, f.mm + n / 60, f.ss + n % 60. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–242

```
241 Возвращает impl::n_sec(f.y, f.m, f.d, f.hh, f.mm + n / 60, f.ss + n % 60)
```

<a id="sym-2033143"></a>

## absl::time_internal::cctz::detail::step

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 243 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::step(minute_tag,fields f,diff_t n)
```

Возвращает результат impl::n_min с аргументами f.y, f.m, f.d, f.hh + n / 60, 0, f.mm + n % 60, f.ss. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–245

```
244 Возвращает impl::n_min(f.y, f.m, f.d, f.hh + n / 60, 0, f.mm + n % 60, f.ss)
```

<a id="sym-2033144"></a>

## absl::time_internal::cctz::detail::step

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 246 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::step(hour_tag,fields f,diff_t n)
```

Возвращает результат impl::n_hour с аргументами f.y, f.m, f.d + n / 24, 0, f.hh + n % 24, f.mm, f.ss. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–248

```
247 Возвращает impl::n_hour(f.y, f.m, f.d + n / 24, 0, f.hh + n % 24, f.mm, f.ss)
```

<a id="sym-2033145"></a>

## absl::time_internal::cctz::detail::step

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 249 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::step(day_tag,fields f,diff_t n)
```

Возвращает результат impl::n_day с аргументами f.y, f.m, f.d, n, f.hh, f.mm, f.ss. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–251

```
250 Возвращает impl::n_day(f.y, f.m, f.d, n, f.hh, f.mm, f.ss)
```

<a id="sym-2033146"></a>

## absl::time_internal::cctz::detail::step

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 252 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::step(month_tag,fields f,diff_t n)
```

Возвращает результат impl::n_mon с аргументами f.y + n / 12, f.m + n % 12, f.d, 0, f.hh, f.mm, f.ss. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–254

```
253 Возвращает impl::n_mon(f.y + n / 12, f.m + n % 12, f.d, 0, f.hh, f.mm, f.ss)
```

<a id="sym-2033147"></a>

## absl::time_internal::cctz::detail::step

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 255 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::step(year_tag,fields f,diff_t n)
```

Возвращает результат fields с аргументами f.y + n, f.m, f.d, f.hh, f.mm, f.ss. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–257

```
256 Возвращает fields(f.y + n, f.m, f.d, f.hh, f.mm, f.ss)
```

<a id="sym-2033148"></a>

## absl::time_internal::cctz::detail::impl::scale_add

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 264 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::impl::scale_add(diff_t v,diff_t f,diff_t a)
```

AST · строки 264–266

```
265 Возвращает (v < 0) ? ((v + 1) * f + a) - f : ((v - 1) * f + a) + f
```

<a id="sym-2033149"></a>

## absl::time_internal::cctz::detail::impl::ymd_ord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 270 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::impl::ymd_ord(year_t y,month_t m,day_t d)
```

AST · строки 270–277

```
271 Объявляет — const diff_t eyear = (m <= 2) ? y - 1 : y;
272 Объявляет — const diff_t era = (eyear >= 0 ? eyear : eyear - 399) / 400;
273 Объявляет — const diff_t yoe = eyear - era * 400;
274 Объявляет — const diff_t doy = (153 * (m + (m > 2 ? -3 : 9)) + 2) / 5 + d - 1;
275 Объявляет — const diff_t doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
276 Возвращает era * 146097 + doe - 719468
```

<a id="sym-2033150"></a>

## absl::time_internal::cctz::detail::impl::day_difference

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 284 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::impl::day_difference(year_t y1,month_t m1,day_t d1,year_t y2,month_t m2,day_t d2)
```

AST · строки 284–298

```
286 Объявляет — const diff_t a_c4_off = y1 % 400;
287 Объявляет — const diff_t b_c4_off = y2 % 400;
288 Объявляет — diff_t c4_diff = (y1 - a_c4_off) - (y2 - b_c4_off);
289 Объявляет — diff_t delta = ymd_ord(a_c4_off, m1, d1) - ymd_ord(b_c4_off, m2, d2);
290 Если (c4_diff > 0 && delta < 0)
291   Обновляет delta операцией += с 2 * 146097
292   Обновляет c4_diff операцией -= с 2 * 400
293 Иначе
293   Если (c4_diff < 0 && delta > 0)
294     Обновляет delta операцией -= с 2 * 146097
295     Обновляет c4_diff операцией += с 2 * 400
297 Возвращает (c4_diff / 400 * 146097) + delta
```

<a id="sym-2033151"></a>

## absl::time_internal::cctz::detail::difference

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 303 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::difference(year_tag,fields f1,fields f2)
```

AST · строки 303–305

```
304 Возвращает f1.y - f2.y
```

<a id="sym-2033152"></a>

## absl::time_internal::cctz::detail::difference

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 306 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::difference(month_tag,fields f1,fields f2)
```

AST · строки 306–308

```
307 Возвращает impl::scale_add(difference(year_tag{}, f1, f2), 12, (f1.m - f2.m))
```

<a id="sym-2033153"></a>

## absl::time_internal::cctz::detail::difference

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 309 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::difference(day_tag,fields f1,fields f2)
```

Возвращает результат impl::day_difference с аргументами f1.y, f1.m, f1.d, f2.y, f2.m, f2.d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–311

```
310 Возвращает impl::day_difference(f1.y, f1.m, f1.d, f2.y, f2.m, f2.d)
```

<a id="sym-2033154"></a>

## absl::time_internal::cctz::detail::difference

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 312 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::difference(hour_tag,fields f1,fields f2)
```

AST · строки 312–314

```
313 Возвращает impl::scale_add(difference(day_tag{}, f1, f2), 24, (f1.hh - f2.hh))
```

<a id="sym-2033155"></a>

## absl::time_internal::cctz::detail::difference

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 315 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::difference(minute_tag,fields f1,fields f2)
```

AST · строки 315–317

```
316 Возвращает impl::scale_add(difference(hour_tag{}, f1, f2), 60, (f1.mm - f2.mm))
```

<a id="sym-2033156"></a>

## absl::time_internal::cctz::detail::difference

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 318 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::difference(second_tag,fields f1,fields f2)
```

AST · строки 318–320

```
319 Возвращает impl::scale_add(difference(minute_tag{}, f1, f2), 60, f1.ss - f2.ss)
```

<a id="sym-2033157"></a>

## absl::time_internal::cctz::detail::align

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 325 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::align(second_tag,fields f)
```

AST · строки 325–325

```
325 Возвращает f
```

<a id="sym-2033158"></a>

## absl::time_internal::cctz::detail::align

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 326 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::align(minute_tag,fields f)
```

AST · строки 326–328

```
327 Возвращает fields{f.y, f.m, f.d, f.hh, f.mm, 0}
```

<a id="sym-2033159"></a>

## absl::time_internal::cctz::detail::align

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 329 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::align(hour_tag,fields f)
```

AST · строки 329–331

```
330 Возвращает fields{f.y, f.m, f.d, f.hh, 0, 0}
```

<a id="sym-2033160"></a>

## absl::time_internal::cctz::detail::align

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 332 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::align(day_tag,fields f)
```

AST · строки 332–334

```
333 Возвращает fields{f.y, f.m, f.d, 0, 0, 0}
```

<a id="sym-2033161"></a>

## absl::time_internal::cctz::detail::align

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 335 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::align(month_tag,fields f)
```

AST · строки 335–337

```
336 Возвращает fields{f.y, f.m, 1, 0, 0, 0}
```

<a id="sym-2033162"></a>

## absl::time_internal::cctz::detail::align

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 338 · function

```
CONSTEXPR_F fields absl::time_internal::cctz::detail::align(year_tag,fields f)
```

AST · строки 338–340

```
339 Возвращает fields{f.y, 1, 1, 0, 0, 0}
```

<a id="sym-2033163"></a>

## absl::time_internal::cctz::detail::impl::AbslHashValueImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 347 · function

```
H absl::time_internal::cctz::detail::impl::AbslHashValueImpl(second_tag,H h,fields f)
```

AST · строки 347–349

```
348 Возвращает H::combine(std::move(h), f.y, f.m, f.d, f.hh, f.mm, f.ss)
```

<a id="sym-2033164"></a>

## absl::time_internal::cctz::detail::impl::AbslHashValueImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 351 · function

```
H absl::time_internal::cctz::detail::impl::AbslHashValueImpl(minute_tag,H h,fields f)
```

AST · строки 351–353

```
352 Возвращает H::combine(std::move(h), f.y, f.m, f.d, f.hh, f.mm)
```

<a id="sym-2033165"></a>

## absl::time_internal::cctz::detail::impl::AbslHashValueImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 355 · function

```
H absl::time_internal::cctz::detail::impl::AbslHashValueImpl(hour_tag,H h,fields f)
```

AST · строки 355–357

```
356 Возвращает H::combine(std::move(h), f.y, f.m, f.d, f.hh)
```

<a id="sym-2033166"></a>

## absl::time_internal::cctz::detail::impl::AbslHashValueImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 359 · function

```
H absl::time_internal::cctz::detail::impl::AbslHashValueImpl(day_tag,H h,fields f)
```

AST · строки 359–361

```
360 Возвращает H::combine(std::move(h), f.y, f.m, f.d)
```

<a id="sym-2033167"></a>

## absl::time_internal::cctz::detail::impl::AbslHashValueImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 363 · function

```
H absl::time_internal::cctz::detail::impl::AbslHashValueImpl(month_tag,H h,fields f)
```

AST · строки 363–365

```
364 Возвращает H::combine(std::move(h), f.y, f.m)
```

<a id="sym-2033168"></a>

## absl::time_internal::cctz::detail::impl::AbslHashValueImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 367 · function

```
H absl::time_internal::cctz::detail::impl::AbslHashValueImpl(year_tag,H h,fields f)
```

AST · строки 367–369

```
368 Возвращает H::combine(std::move(h), f.y)
```

<a id="sym-2033169"></a>

## absl::time_internal::cctz::detail::civil_time::civil_time

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 378 · function

```
CONSTEXPR_M absl::time_internal::cctz::detail::civil_time::civil_time(year_t y,diff_t m=1,diff_t d=1,diff_t hh=0,diff_t mm=0,diff_t ss=0)
```

AST · строки 378–381

```
381 Инициализирует — : civil_time(impl::n_sec(y, m, d, hh, mm, ss))
381 Пустое тело функции.
```

<a id="sym-2033170"></a>

## absl::time_internal::cctz::detail::civil_time::civil_time

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 383 · function

```
CONSTEXPR_M absl::time_internal::cctz::detail::civil_time::civil_time()
```

Границы Ctags · строки 383–383

```
383 Пустое тело функции.
```

<a id="sym-2033171"></a>

## absl::time_internal::cctz::detail::civil_time::civil_time

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 384 · prototype

```
absl::time_internal::cctz::detail::civil_time::civil_time(const civil_time &)
```

Явное объявление · строки 384–384

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033172"></a>

## absl::time_internal::cctz::detail::civil_time::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 385 · prototype

```
civil_time & absl::time_internal::cctz::detail::civil_time::operator =(const civil_time &)
```

Явное объявление · строки 385–385

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033173"></a>

## absl::time_internal::cctz::detail::civil_time::civil_time

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 395 · function

```
CONSTEXPR_M absl::time_internal::cctz::detail::civil_time::civil_time(const civil_time<U> & ct,preserves_data<T,U> * =nullptr)
```

Границы Ctags · строки 395–397

```
397 Пустое тело функции.
```

<a id="sym-2033174"></a>

## absl::time_internal::cctz::detail::civil_time::civil_time

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 399 · function

```
CONSTEXPR_M absl::time_internal::cctz::detail::civil_time::civil_time(const civil_time<U> & ct,preserves_data<U,T> * =nullptr)
```

AST · строки 399–401

```
401 Инициализирует — : civil_time(ct.f_)
401 Пустое тело функции.
```

<a id="sym-2033175"></a>

## absl::time_internal::cctz::detail::civil_time::civil_time

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 404 · function

```
CONSTEXPR_F absl::time_internal::cctz::detail::civil_time::civil_time(max)
```

AST · строки 404–407

```
405 Объявляет — const auto max_year = (std::numeric_limits<std::int_least64_t>::max)();
406 Возвращает civil_time(max_year, 12, 31, 23, 59, 59)
```

<a id="sym-2033176"></a>

## absl::time_internal::cctz::detail::civil_time::civil_time

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 408 · function

```
CONSTEXPR_F absl::time_internal::cctz::detail::civil_time::civil_time(min)
```

AST · строки 408–411

```
409 Объявляет — const auto min_year = (std::numeric_limits<std::int_least64_t>::min)();
410 Возвращает civil_time(min_year, 1, 1, 0, 0, 0)
```

<a id="sym-2033177"></a>

## absl::time_internal::cctz::detail::civil_time::year

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 414 · function

```
CONSTEXPR_M year_t absl::time_internal::cctz::detail::civil_time::year() const
```

AST · строки 414–414

```
414 Возвращает f_.y
```

<a id="sym-2033178"></a>

## absl::time_internal::cctz::detail::civil_time::month

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 415 · function

```
CONSTEXPR_M int absl::time_internal::cctz::detail::civil_time::month() const
```

AST · строки 415–415

```
415 Возвращает f_.m
```

<a id="sym-2033179"></a>

## absl::time_internal::cctz::detail::civil_time::day

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 416 · function

```
CONSTEXPR_M int absl::time_internal::cctz::detail::civil_time::day() const
```

AST · строки 416–416

```
416 Возвращает f_.d
```

<a id="sym-2033180"></a>

## absl::time_internal::cctz::detail::civil_time::hour

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 417 · function

```
CONSTEXPR_M int absl::time_internal::cctz::detail::civil_time::hour() const
```

AST · строки 417–417

```
417 Возвращает f_.hh
```

<a id="sym-2033181"></a>

## absl::time_internal::cctz::detail::civil_time::minute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 418 · function

```
CONSTEXPR_M int absl::time_internal::cctz::detail::civil_time::minute() const
```

AST · строки 418–418

```
418 Возвращает f_.mm
```

<a id="sym-2033182"></a>

## absl::time_internal::cctz::detail::civil_time::second

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 419 · function

```
CONSTEXPR_M int absl::time_internal::cctz::detail::civil_time::second() const
```

AST · строки 419–419

```
419 Возвращает f_.ss
```

<a id="sym-2033183"></a>

## absl::time_internal::cctz::detail::civil_time::operator +=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 422 · function

```
CONSTEXPR_M civil_time & absl::time_internal::cctz::detail::civil_time::operator +=(diff_t n)
```

Границы Ctags · строки 422–424

```
423 Возвращает *this = *this + n
```

<a id="sym-2033184"></a>

## absl::time_internal::cctz::detail::civil_time::operator -=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 425 · function

```
CONSTEXPR_M civil_time & absl::time_internal::cctz::detail::civil_time::operator -=(diff_t n)
```

Границы Ctags · строки 425–427

```
426 Возвращает *this = *this - n
```

<a id="sym-2033185"></a>

## absl::time_internal::cctz::detail::civil_time::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 428 · function

```
CONSTEXPR_M civil_time & absl::time_internal::cctz::detail::civil_time::operator ++()
```

Границы Ctags · строки 428–428

```
428 Возвращает *this += 1
```

<a id="sym-2033186"></a>

## absl::time_internal::cctz::detail::civil_time::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 429 · function

```
CONSTEXPR_M civil_time absl::time_internal::cctz::detail::civil_time::operator ++(int)
```

AST · строки 429–433

```
430 Объявляет — const civil_time a = *this;
431 Операция — ++*this
432 Возвращает a
```

<a id="sym-2033187"></a>

## absl::time_internal::cctz::detail::civil_time::operator --

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 434 · function

```
CONSTEXPR_M civil_time & absl::time_internal::cctz::detail::civil_time::operator --()
```

Границы Ctags · строки 434–434

```
434 Возвращает *this -= 1
```

<a id="sym-2033188"></a>

## absl::time_internal::cctz::detail::civil_time::operator --

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 435 · function

```
CONSTEXPR_M civil_time absl::time_internal::cctz::detail::civil_time::operator --(int)
```

AST · строки 435–439

```
436 Объявляет — const civil_time a = *this;
437 Операция — --*this
438 Возвращает a
```

<a id="sym-2033189"></a>

## absl::time_internal::cctz::detail::operator +

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 442 · function

```
CONSTEXPR_F civil_time absl::time_internal::cctz::detail::operator +(civil_time a,diff_t n)
```

AST · строки 442–444

```
443 Возвращает civil_time(step(T{}, a.f_, n))
```

<a id="sym-2033190"></a>

## absl::time_internal::cctz::detail::operator +

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 445 · function

```
CONSTEXPR_F civil_time absl::time_internal::cctz::detail::operator +(diff_t n,civil_time a)
```

AST · строки 445–447

```
446 Возвращает a + n
```

<a id="sym-2033191"></a>

## absl::time_internal::cctz::detail::operator -

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 448 · function

```
CONSTEXPR_F civil_time absl::time_internal::cctz::detail::operator -(civil_time a,diff_t n)
```

AST · строки 448–452

```
449 Возвращает n != (std::numeric_limits<diff_t>::min)() ? civil_time(step(T{}, a.f_, -n)) : civil_time(step(T{}, step(T{}, a.f_, -(n + 1)), 1))
```

<a id="sym-2033192"></a>

## absl::time_internal::cctz::detail::operator -

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 453 · function

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::operator -(civil_time lhs,civil_time rhs)
```

Возвращает результат difference с аргументами T{}, lhs.f_, rhs.f_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 453–455

```
454 Возвращает difference(T{}, lhs.f_, rhs.f_)
```

<a id="sym-2033193"></a>

## absl::time_internal::cctz::detail::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 458 · function

```
H absl::time_internal::cctz::detail::AbslHashValue(H h,civil_time a)
```

AST · строки 458–460

```
459 Возвращает impl::AbslHashValueImpl(T{}, std::move(h), a.f_)
```

<a id="sym-2033194"></a>

## absl::time_internal::cctz::detail::civil_time::civil_time

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 469 · function

```
CONSTEXPR_M absl::time_internal::cctz::detail::civil_time::civil_time(fields f)
```

AST · строки 469–469

```
469 Инициализирует — : f_(align(T{}, f))
469 Пустое тело функции.
```

<a id="sym-2033195"></a>

## absl::time_internal::cctz::detail::operator -

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 477 · prototype

```
CONSTEXPR_F diff_t absl::time_internal::cctz::detail::operator -(civil_time<T>,civil_time<U>)
```

Явное объявление · строки 477–477

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033196"></a>

## absl::time_internal::cctz::detail::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 491 · function

```
CONSTEXPR_F bool absl::time_internal::cctz::detail::operator <(const civil_time<T1> & lhs,const civil_time<T2> & rhs)
```

AST · строки 491–504

```
493 Возвращает ( lhs.year() < rhs.year() || (lhs.year() == rhs.year() && (lhs.month() < rhs.month() || (lhs.month() == rhs.month() && (lhs.day() < rhs.day() || (lhs.day() == rhs.day() && (lhs.hour() < rhs.hour() || (lhs.hour() == rhs.hour() && (lhs.minute() < rhs.minute() || (lhs.minute() == rhs.minute() && (lhs.second() < rhs.second())))))))))))
```

<a id="sym-2033197"></a>

## absl::time_internal::cctz::detail::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 506 · function

```
CONSTEXPR_F bool absl::time_internal::cctz::detail::operator <=(const civil_time<T1> & lhs,const civil_time<T2> & rhs)
```

AST · строки 506–509

```
508 Возвращает !(rhs < lhs)
```

<a id="sym-2033198"></a>

## absl::time_internal::cctz::detail::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 511 · function

```
CONSTEXPR_F bool absl::time_internal::cctz::detail::operator >=(const civil_time<T1> & lhs,const civil_time<T2> & rhs)
```

AST · строки 511–514

```
513 Возвращает !(lhs < rhs)
```

<a id="sym-2033199"></a>

## absl::time_internal::cctz::detail::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 516 · function

```
CONSTEXPR_F bool absl::time_internal::cctz::detail::operator >(const civil_time<T1> & lhs,const civil_time<T2> & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 516–519

```
518 Возвращает rhs < lhs
```

<a id="sym-2033200"></a>

## absl::time_internal::cctz::detail::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 521 · function

```
CONSTEXPR_F bool absl::time_internal::cctz::detail::operator ==(const civil_time<T1> & lhs,const civil_time<T2> & rhs)
```

AST · строки 521–526

```
523 Возвращает lhs.year() == rhs.year() && lhs.month() == rhs.month() && lhs.day() == rhs.day() && lhs.hour() == rhs.hour() && lhs.minute() == rhs.minute() && lhs.second() == rhs.second()
```

<a id="sym-2033201"></a>

## absl::time_internal::cctz::detail::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 528 · function

```
CONSTEXPR_F bool absl::time_internal::cctz::detail::operator !=(const civil_time<T1> & lhs,const civil_time<T2> & rhs)
```

AST · строки 528–531

```
530 Возвращает !(lhs == rhs)
```

<a id="sym-2033202"></a>

## absl::time_internal::cctz::detail::get_weekday

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 545 · function

```
CONSTEXPR_F weekday absl::time_internal::cctz::detail::get_weekday(const civil_second & cs)
```

AST с фрагментами · строки 545–560

```
546 Объявляет — CONSTEXPR_D weekday k_weekday_by_mon_off[13] = { weekday::monday, weekday::tuesday, weekday::wednesday, weekday::thursday, weekday::friday, weekday::saturday, weekday::sunday, weekday::monday, weekday::tuesday, weekday::wednesday, weekday::thursday, weekday::friday, weekday::saturday, };
553 Объявляет — CONSTEXPR_D int k_weekday_offsets[1 + 12] = { -1, 0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4, };
556 Объявляет — year_t wd = 2400 + (cs.year() % 400) - (cs.month() < 3);
557 Обновляет wd операцией += с wd / 4 - wd / 100 + wd / 400
558 Обновляет wd операцией += с k_weekday_offsets[cs.month()] + cs.day()
559 Возвращает k_weekday_by_mon_off[wd % 7 + 6]
```

<a id="sym-2033203"></a>

## absl::time_internal::cctz::detail::next_weekday

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 564 · function

```
CONSTEXPR_F civil_day absl::time_internal::cctz::detail::next_weekday(civil_day cd,weekday wd)
```

AST с фрагментами · строки 564–582

```
565 Объявляет — CONSTEXPR_D weekday k_weekdays_forw[14] = { weekday::monday, weekday::tuesday, weekday::wednesday, weekday::thursday, weekday::friday, weekday::saturday, weekday::sunday, weekday::monday, weekday::tuesday, weekday::wednesday, weekday::thursday, weekday::friday, weekday::saturday, weekday::sunday, };
572 Объявляет — weekday base = get_weekday(cd);
573 Цикл — for (int i = 0;; ++i)
574   Если (base == k_weekdays_forw[i])
575     Цикл — for (int j = i + 1;; ++j)
576       Если (wd == k_weekdays_forw[j])
577         Возвращает cd + (j - i)
```

<a id="sym-2033204"></a>

## absl::time_internal::cctz::detail::prev_weekday

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 584 · function

```
CONSTEXPR_F civil_day absl::time_internal::cctz::detail::prev_weekday(civil_day cd,weekday wd)
```

AST с фрагментами · строки 584–602

```
585 Объявляет — CONSTEXPR_D weekday k_weekdays_back[14] = { weekday::sunday, weekday::saturday, weekday::friday, weekday::thursday, weekday::wednesday, weekday::tuesday, weekday::monday, weekday::sunday, weekday::saturday, weekday::friday, weekday::thursday, weekday::wednesday, weekday::tuesday, weekday::monday, };
592 Объявляет — weekday base = get_weekday(cd);
593 Цикл — for (int i = 0;; ++i)
594   Если (base == k_weekdays_back[i])
595     Цикл — for (int j = i + 1;; ++j)
596       Если (wd == k_weekdays_back[j])
597         Возвращает cd - (j - i)
```

<a id="sym-2033205"></a>

## absl::time_internal::cctz::detail::get_yearday

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 604 · function

```
CONSTEXPR_F int absl::time_internal::cctz::detail::get_yearday(const civil_second & cs)
```

AST с фрагментами · строки 604–610

```
605 Объявляет — CONSTEXPR_D int k_month_offsets[1 + 12] = { -1, 0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334, };
608 Объявляет — const int feb29 = (cs.month() > 2 && impl::is_leap_year(cs.year()));
609 Возвращает k_month_offsets[cs.month()] + feb29 + cs.day()
```

<a id="sym-2033206"></a>

## absl::time_internal::cctz::detail::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 614 · prototype

```
std::ostream & absl::time_internal::cctz::detail::operator <<(std::ostream & os,const civil_year & y)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033207"></a>

## absl::time_internal::cctz::detail::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 615 · prototype

```
std::ostream & absl::time_internal::cctz::detail::operator <<(std::ostream & os,const civil_month & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033208"></a>

## absl::time_internal::cctz::detail::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 616 · prototype

```
std::ostream & absl::time_internal::cctz::detail::operator <<(std::ostream & os,const civil_day & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033209"></a>

## absl::time_internal::cctz::detail::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 617 · prototype

```
std::ostream & absl::time_internal::cctz::detail::operator <<(std::ostream & os,const civil_hour & h)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033210"></a>

## absl::time_internal::cctz::detail::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 618 · prototype

```
std::ostream & absl::time_internal::cctz::detail::operator <<(std::ostream & os,const civil_minute & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033211"></a>

## absl::time_internal::cctz::detail::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 619 · prototype

```
std::ostream & absl::time_internal::cctz::detail::operator <<(std::ostream & os,const civil_second & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033212"></a>

## absl::time_internal::cctz::detail::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/civil_time_detail.h, строка 620 · prototype

```
std::ostream & absl::time_internal::cctz::detail::operator <<(std::ostream & os,weekday wd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033213"></a>

## absl::time_internal::cctz::detail::split_seconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 45 · prototype

```
std::pair<time_point<seconds>,D> absl::time_internal::cctz::detail::split_seconds(const time_point<D> & tp)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033247)

<a id="sym-2033214"></a>

## absl::time_internal::cctz::detail::split_seconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 46 · prototype

```
std::pair<time_point<seconds>,seconds> absl::time_internal::cctz::detail::split_seconds(const time_point<seconds> & tp)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033248)

<a id="sym-2033215"></a>

## absl::time_internal::cctz::time_zone::time_zone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 70 · function

```
absl::time_internal::cctz::time_zone::time_zone()
```

AST · строки 70–70

```
70 Инициализирует — : time_zone(nullptr)
70 Пустое тело функции.
```

<a id="sym-2033216"></a>

## absl::time_internal::cctz::time_zone::time_zone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 71 · prototype

```
absl::time_internal::cctz::time_zone::time_zone(const time_zone &)
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033217"></a>

## absl::time_internal::cctz::time_zone::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 72 · prototype

```
time_zone & absl::time_internal::cctz::time_zone::operator =(const time_zone &)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033218"></a>

## absl::time_internal::cctz::time_zone::name

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 74 · prototype

```
std::string absl::time_internal::cctz::time_zone::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033219"></a>

## absl::time_internal::cctz::time_zone::lookup

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 95 · prototype

```
absolute_lookup absl::time_internal::cctz::time_zone::lookup(const time_point<seconds> & tp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033220"></a>

## absl::time_internal::cctz::time_zone::lookup

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 97 · function

```
absolute_lookup absl::time_internal::cctz::time_zone::lookup(const time_point<D> & tp) const
```

AST · строки 97–99

```
98 Возвращает lookup(detail::split_seconds(tp).first)
```

<a id="sym-2033221"></a>

## absl::time_internal::cctz::time_zone::lookup

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 152 · prototype

```
civil_lookup absl::time_internal::cctz::time_zone::lookup(const civil_second & cs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033222"></a>

## absl::time_internal::cctz::time_zone::next_transition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 186 · prototype

```
bool absl::time_internal::cctz::time_zone::next_transition(const time_point<seconds> & tp,civil_transition * trans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033223"></a>

## absl::time_internal::cctz::time_zone::next_transition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 189 · function

```
bool absl::time_internal::cctz::time_zone::next_transition(const time_point<D> & tp,civil_transition * trans) const
```

AST · строки 189–191

```
190 Возвращает next_transition(detail::split_seconds(tp).first, trans)
```

<a id="sym-2033224"></a>

## absl::time_internal::cctz::time_zone::prev_transition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 192 · prototype

```
bool absl::time_internal::cctz::time_zone::prev_transition(const time_point<seconds> & tp,civil_transition * trans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033225"></a>

## absl::time_internal::cctz::time_zone::prev_transition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 195 · function

```
bool absl::time_internal::cctz::time_zone::prev_transition(const time_point<D> & tp,civil_transition * trans) const
```

AST · строки 195–197

```
196 Возвращает prev_transition(detail::split_seconds(tp).first, trans)
```

<a id="sym-2033226"></a>

## absl::time_internal::cctz::time_zone::version

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 206 · prototype

```
std::string absl::time_internal::cctz::time_zone::version() const
```

Комментарий исходника

```
version() and description() provide additional information about the
time zone. The content of each of the returned strings is unspecified,
however, when the IANA Time Zone Database is the underlying data source
the version() string will be in the familar form (e.g, "2018e") or
empty when unavailable.

Note: These functions are for informational or testing purposes only.
```

<a id="sym-2033227"></a>

## absl::time_internal::cctz::time_zone::description

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 207 · prototype

```
std::string absl::time_internal::cctz::time_zone::description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033228"></a>

## absl::time_internal::cctz::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 210 · function

```
bool absl::time_internal::cctz::operator ==(time_zone lhs,time_zone rhs)
```

AST · строки 210–212

```
211 Возвращает &lhs.effective_impl() == &rhs.effective_impl()
```

<a id="sym-2033229"></a>

## absl::time_internal::cctz::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 213 · function

```
bool absl::time_internal::cctz::operator !=(time_zone lhs,time_zone rhs)
```

AST · строки 213–213

```
213 Возвращает !(lhs == rhs)
```

<a id="sym-2033230"></a>

## absl::time_internal::cctz::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 216 · function

```
H absl::time_internal::cctz::AbslHashValue(H h,time_zone tz)
```

AST · строки 216–218

```
217 Возвращает H::combine(std::move(h), &tz.effective_impl())
```

<a id="sym-2033231"></a>

## absl::time_internal::cctz::time_zone::time_zone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 223 · function

```
absl::time_internal::cctz::time_zone::time_zone(const Impl * impl)
```

AST · строки 223–223

```
223 Инициализирует — : impl_(impl)
223 Пустое тело функции.
```

<a id="sym-2033232"></a>

## absl::time_internal::cctz::time_zone::effective_impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 224 · prototype

```
const Impl & absl::time_internal::cctz::time_zone::effective_impl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033233"></a>

## absl::time_internal::cctz::load_time_zone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 231 · prototype

```
bool absl::time_internal::cctz::load_time_zone(const std::string & name,time_zone * tz)
```

Комментарий исходника

```
Loads the named time zone. May perform I/O on the initial load.
If the name is invalid, or some other kind of error occurs, returns
false and "*tz" is set to the UTC time zone.
```

<a id="sym-2033234"></a>

## absl::time_internal::cctz::utc_time_zone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 234 · prototype

```
time_zone absl::time_internal::cctz::utc_time_zone()
```

Комментарий исходника

```
Returns a time_zone representing UTC. Cannot fail.
```

<a id="sym-2033235"></a>

## absl::time_internal::cctz::fixed_time_zone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 239 · prototype

```
time_zone absl::time_internal::cctz::fixed_time_zone(const seconds & offset)
```

Комментарий исходника

```
Returns a time zone that is a fixed offset (seconds east) from UTC.
Note: If the absolute value of the offset is greater than 24 hours
you'll get UTC (i.e., zero offset) instead.
```

<a id="sym-2033236"></a>

## absl::time_internal::cctz::local_time_zone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 243 · prototype

```
time_zone absl::time_internal::cctz::local_time_zone()
```

Комментарий исходника

```
Returns a time zone representing the local time zone. Falls back to UTC.
Note: local_time_zone.name() may only be something like "localtime".
```

<a id="sym-2033237"></a>

## absl::time_internal::cctz::convert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 250 · function

```
civil_second absl::time_internal::cctz::convert(const time_point<D> & tp,const time_zone & tz)
```

AST · строки 250–252

```
251 Возвращает tz.lookup(tp).cs
```

<a id="sym-2033238"></a>

## absl::time_internal::cctz::convert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 259 · function

```
time_point<seconds> absl::time_internal::cctz::convert(const civil_second & cs,const time_zone & tz)
```

AST · строки 259–264

```
261 Объявляет — const time_zone::civil_lookup cl = tz.lookup(cs);
262 Если (cl.kind == time_zone::civil_lookup::SKIPPED)
262   Возвращает cl.trans
263 Возвращает cl.pre
```

<a id="sym-2033239"></a>

## absl::time_internal::cctz::detail::format

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 268 · prototype

```
std::string absl::time_internal::cctz::detail::format(const std::string &,const time_point<seconds> &,const femtoseconds &,const time_zone &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033240"></a>

## absl::time_internal::cctz::detail::parse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 270 · prototype

```
bool absl::time_internal::cctz::detail::parse(const std::string &,const std::string &,const time_zone &,time_point<seconds> *,femtoseconds *,std::string * err=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033241"></a>

## absl::time_internal::cctz::detail::join_seconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 273 · prototype

```
bool absl::time_internal::cctz::detail::join_seconds(const time_point<seconds> & sec,const femtoseconds & fs,time_point<std::chrono::duration<Rep,std::ratio<1,Denom>>> * tpp)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033249)

<a id="sym-2033242"></a>

## absl::time_internal::cctz::detail::join_seconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 277 · prototype

```
bool absl::time_internal::cctz::detail::join_seconds(const time_point<seconds> & sec,const femtoseconds & fs,time_point<std::chrono::duration<Rep,std::ratio<Num,1>>> * tpp)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033250)

<a id="sym-2033243"></a>

## absl::time_internal::cctz::detail::join_seconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 281 · prototype

```
bool absl::time_internal::cctz::detail::join_seconds(const time_point<seconds> & sec,const femtoseconds & fs,time_point<std::chrono::duration<Rep,std::ratio<1,1>>> * tpp)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033251)

<a id="sym-2033244"></a>

## absl::time_internal::cctz::detail::join_seconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 284 · prototype

```
bool absl::time_internal::cctz::detail::join_seconds(const time_point<seconds> & sec,const femtoseconds &,time_point<seconds> * tpp)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033252)

<a id="sym-2033245"></a>

## absl::time_internal::cctz::format

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 318 · function

```
std::string absl::time_internal::cctz::format(const std::string & fmt,const time_point<D> & tp,const time_zone & tz)
```

AST · строки 318–323

```
320 Объявляет — const auto p = detail::split_seconds(tp);
321 Объявляет — const auto n = std::chrono::duration_cast<detail::femtoseconds>(p.second);
322 Возвращает detail::format(fmt, p.first, n, tz)
```

<a id="sym-2033246"></a>

## absl::time_internal::cctz::parse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 372 · function

```
bool absl::time_internal::cctz::parse(const std::string & fmt,const std::string & input,const time_zone & tz,time_point<D> * tpp)
```

AST · строки 372–378

```
374 Объявляет — time_point<seconds> sec;
375 Объявляет — detail::femtoseconds fs;
376 Возвращает detail::parse(fmt, input, tz, &sec, &fs) && detail::join_seconds(sec, fs, tpp)
```

<a id="sym-2033247"></a>

## absl::time_internal::cctz::detail::split_seconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 388 · function

```
std::pair<time_point<seconds>,D> absl::time_internal::cctz::detail::split_seconds(const time_point<D> & tp)
```

AST · строки 388–396

```
389 Объявляет — auto sec = std::chrono::time_point_cast<seconds>(tp);
390 Объявляет — auto sub = tp - sec;
391 Если (sub.count() < 0)
392   Обновляет sec операцией -= с seconds(1)
393   Обновляет sub операцией += с seconds(1)
395 Возвращает {sec, std::chrono::duration_cast<D>(sub)}
```

<a id="sym-2033248"></a>

## absl::time_internal::cctz::detail::split_seconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 398 · function

```
std::pair<time_point<seconds>,seconds> absl::time_internal::cctz::detail::split_seconds(const time_point<seconds> & tp)
```

AST · строки 398–401

```
400 Возвращает {tp, seconds::zero()}
```

<a id="sym-2033249"></a>

## absl::time_internal::cctz::detail::join_seconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 407 · function

```
bool absl::time_internal::cctz::detail::join_seconds(const time_point<seconds> & sec,const femtoseconds & fs,time_point<std::chrono::duration<Rep,std::ratio<1,Denom>>> * tpp)
```

AST · строки 407–415

```
410 Операция — using D = std::chrono::duration<Rep, std::ratio<1, Denom>>;
412 Записывает в *tpp значение std::chrono::time_point_cast<D>(sec)
413 Обновляет *tpp операцией += с std::chrono::duration_cast<D>(fs)
414 Возвращает true
```

<a id="sym-2033250"></a>

## absl::time_internal::cctz::detail::join_seconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 418 · function

```
bool absl::time_internal::cctz::detail::join_seconds(const time_point<seconds> & sec,const femtoseconds &,time_point<std::chrono::duration<Rep,std::ratio<Num,1>>> * tpp)
```

AST · строки 418–433

```
421 Операция — using D = std::chrono::duration<Rep, std::ratio<Num, 1>>;
422 Объявляет — auto count = sec.time_since_epoch().count();
423 Если (count >= 0 || count % Num == 0)
424   Обновляет count операцией /= с Num
425 Иначе
426   Обновляет count операцией /= с Num
427   Обновляет count операцией -= с 1
429 Если (count > (std::numeric_limits<Rep>::max)())
429   Возвращает false
430 Если (count < (std::numeric_limits<Rep>::min)())
430   Возвращает false
431 Записывает в *tpp значение time_point<D>() + D{static_cast<Rep>(count)}
432 Возвращает true
```

<a id="sym-2033251"></a>

## absl::time_internal::cctz::detail::join_seconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 436 · function

```
bool absl::time_internal::cctz::detail::join_seconds(const time_point<seconds> & sec,const femtoseconds &,time_point<std::chrono::duration<Rep,std::ratio<1,1>>> * tpp)
```

AST · строки 436–445

```
439 Операция — using D = std::chrono::duration<Rep, std::ratio<1, 1>>;
440 Объявляет — auto count = sec.time_since_epoch().count();
441 Если (count > (std::numeric_limits<Rep>::max)())
441   Возвращает false
442 Если (count < (std::numeric_limits<Rep>::min)())
442   Возвращает false
443 Записывает в *tpp значение time_point<D>() + D{static_cast<Rep>(count)}
444 Возвращает true
```

<a id="sym-2033252"></a>

## absl::time_internal::cctz::detail::join_seconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/time_zone.h, строка 447 · function

```
bool absl::time_internal::cctz::detail::join_seconds(const time_point<seconds> & sec,const femtoseconds &,time_point<seconds> * tpp)
```

AST · строки 447–451

```
449 Записывает в *tpp значение sec
450 Возвращает true
```

<a id="sym-2033253"></a>

## absl::time_internal::cctz::ZoneInfoSource::~ZoneInfoSource

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/zone_info_source.h, строка 33 · prototype

```
absl::time_internal::cctz::ZoneInfoSource::~ZoneInfoSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2033254"></a>

## absl::time_internal::cctz::ZoneInfoSource::Read

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/zone_info_source.h, строка 35 · prototype

```
std::size_t absl::time_internal::cctz::ZoneInfoSource::Read(void * ptr,std::size_t size)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2033255"></a>

## absl::time_internal::cctz::ZoneInfoSource::Skip

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/zone_info_source.h, строка 36 · prototype

```
int absl::time_internal::cctz::ZoneInfoSource::Skip(std::size_t offset)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2033256"></a>

## absl::time_internal::cctz::ZoneInfoSource::Version

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/include/cctz/zone_info_source.h, строка 41 · prototype

```
std::string absl::time_internal::cctz::ZoneInfoSource::Version() const
```

Комментарий исходника

```
Until the zoneinfo data supports versioning information, we provide
a way for a ZoneInfoSource to indicate it out-of-band.  The default
implementation returns an empty string.
```

<a id="sym-2033257"></a>

## absl::time_internal::cctz::FixedOffsetFromName

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_fixed.h, строка 43 · prototype

```
bool absl::time_internal::cctz::FixedOffsetFromName(const std::string & name,seconds * offset)
```

Комментарий исходника

```
Helper functions for dealing with the names and abbreviations
of time zones that are a fixed offset (seconds east) from UTC.
FixedOffsetFromName() extracts the offset from a valid fixed-offset
name, while FixedOffsetToName() and FixedOffsetToAbbr() generate
the canonical zone name and abbreviation respectively for the given
offset.

A fixed-offset name looks like "Fixed/UTC<+-><hours>:<mins>:<secs>".
Its abbreviation is of the form "UTC(<+->H?H(MM(SS)?)?)?" where the
optional pieces are omitted when their values are zero.  (Note that
the sign is the opposite of that used in a POSIX TZ specification.)

Note: FixedOffsetFromName() fails on syntax errors or when the parsed
offset exceeds 24 hours.  FixedOffsetToName() and FixedOffsetToAbbr()
both produce "UTC" when the argument offset exceeds 24 hours.
```

<a id="sym-2033258"></a>

## absl::time_internal::cctz::FixedOffsetToName

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_fixed.h, строка 44 · prototype

```
std::string absl::time_internal::cctz::FixedOffsetToName(const seconds & offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033259"></a>

## absl::time_internal::cctz::FixedOffsetToAbbr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_fixed.h, строка 45 · prototype

```
std::string absl::time_internal::cctz::FixedOffsetToAbbr(const seconds & offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033260"></a>

## absl::time_internal::cctz::TimeZoneIf::Load

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_if.h, строка 37 · prototype

```
std::unique_ptr<TimeZoneIf> absl::time_internal::cctz::TimeZoneIf::Load(const std::string & name)
```

Комментарий исходника

```
A factory function for TimeZoneIf implementations.
```

<a id="sym-2033261"></a>

## absl::time_internal::cctz::TimeZoneIf::~TimeZoneIf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_if.h, строка 39 · prototype

```
absl::time_internal::cctz::TimeZoneIf::~TimeZoneIf()
```

Реализация для этой записи пока не установлена.

<a id="sym-2033262"></a>

## absl::time_internal::cctz::TimeZoneIf::BreakTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_if.h, строка 41 · prototype

```
time_zone::absolute_lookup absl::time_internal::cctz::TimeZoneIf::BreakTime(const time_point<seconds> & tp) const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2033263"></a>

## absl::time_internal::cctz::TimeZoneIf::MakeTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_if.h, строка 43 · prototype

```
time_zone::civil_lookup absl::time_internal::cctz::TimeZoneIf::MakeTime(const civil_second & cs) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2033264"></a>

## absl::time_internal::cctz::TimeZoneIf::NextTransition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_if.h, строка 45 · prototype

```
bool absl::time_internal::cctz::TimeZoneIf::NextTransition(const time_point<seconds> & tp,time_zone::civil_transition * trans) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2033265"></a>

## absl::time_internal::cctz::TimeZoneIf::PrevTransition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_if.h, строка 47 · prototype

```
bool absl::time_internal::cctz::TimeZoneIf::PrevTransition(const time_point<seconds> & tp,time_zone::civil_transition * trans) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2033266"></a>

## absl::time_internal::cctz::TimeZoneIf::Version

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_if.h, строка 50 · prototype

```
std::string absl::time_internal::cctz::TimeZoneIf::Version() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2033267"></a>

## absl::time_internal::cctz::TimeZoneIf::Description

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_if.h, строка 51 · prototype

```
std::string absl::time_internal::cctz::TimeZoneIf::Description() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2033268"></a>

## absl::time_internal::cctz::TimeZoneIf::TimeZoneIf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_if.h, строка 54 · function

```
absl::time_internal::cctz::TimeZoneIf::TimeZoneIf()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-2033269"></a>

## absl::time_internal::cctz::ToUnixSeconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_if.h, строка 61 · function

```
std::int_fast64_t absl::time_internal::cctz::ToUnixSeconds(const time_point<seconds> & tp)
```

AST · строки 61–65

```
62 Возвращает (tp - std::chrono::time_point_cast<seconds>( std::chrono::system_clock::from_time_t(0))) .count()
```

<a id="sym-2033270"></a>

## absl::time_internal::cctz::FromUnixSeconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_if.h, строка 66 · function

```
time_point<seconds> absl::time_internal::cctz::FromUnixSeconds(std::int_fast64_t t)
```

AST · строки 66–70

```
67 Возвращает std::chrono::time_point_cast<seconds>( std::chrono::system_clock::from_time_t(0)) + seconds(t)
```

<a id="sym-2033271"></a>

## absl::time_internal::cctz::time_zone::Impl::UTC

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_impl.h, строка 36 · prototype

```
time_zone absl::time_internal::cctz::time_zone::Impl::UTC()
```

Комментарий исходника

```
The UTC time zone. Also used for other time zones that fail to load.
```

<a id="sym-2033272"></a>

## absl::time_internal::cctz::time_zone::Impl::LoadTimeZone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_impl.h, строка 40 · prototype

```
bool absl::time_internal::cctz::time_zone::Impl::LoadTimeZone(const std::string & name,time_zone * tz)
```

Комментарий исходника

```
Load a named time zone. Returns false if the name is invalid, or if
some other kind of error occurs. Note that loading "UTC" never fails.
```

<a id="sym-2033273"></a>

## absl::time_internal::cctz::time_zone::Impl::ClearTimeZoneMapTestOnly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_impl.h, строка 44 · prototype

```
void absl::time_internal::cctz::time_zone::Impl::ClearTimeZoneMapTestOnly()
```

Комментарий исходника

```
Clears the map of cached time zones.  Primarily for use in benchmarks
that gauge the performance of loading/parsing the time-zone data.
```

<a id="sym-2033274"></a>

## absl::time_internal::cctz::time_zone::Impl::Name

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_impl.h, строка 47 · function

```
const std::string & absl::time_internal::cctz::time_zone::Impl::Name() const
```

Границы Ctags · строки 47–50

```
49 Возвращает name_
```

<a id="sym-2033275"></a>

## absl::time_internal::cctz::time_zone::Impl::BreakTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_impl.h, строка 53 · function

```
time_zone::absolute_lookup absl::time_internal::cctz::time_zone::Impl::BreakTime(const time_point<seconds> & tp) const
```

Возвращает результат zone_->BreakTime с аргументами tp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–55

```
54 Возвращает zone_->BreakTime(tp)
```

<a id="sym-2033276"></a>

## absl::time_internal::cctz::time_zone::Impl::MakeTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_impl.h, строка 60 · function

```
time_zone::civil_lookup absl::time_internal::cctz::time_zone::Impl::MakeTime(const civil_second & cs) const
```

Возвращает результат zone_->MakeTime с аргументами cs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–62

```
61 Возвращает zone_->MakeTime(cs)
```

<a id="sym-2033277"></a>

## absl::time_internal::cctz::time_zone::Impl::NextTransition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_impl.h, строка 65 · function

```
bool absl::time_internal::cctz::time_zone::Impl::NextTransition(const time_point<seconds> & tp,time_zone::civil_transition * trans) const
```

Возвращает результат zone_->NextTransition с аргументами tp, trans. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает zone_->NextTransition(tp, trans)
```

<a id="sym-2033278"></a>

## absl::time_internal::cctz::time_zone::Impl::PrevTransition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_impl.h, строка 69 · function

```
bool absl::time_internal::cctz::time_zone::Impl::PrevTransition(const time_point<seconds> & tp,time_zone::civil_transition * trans) const
```

Возвращает результат zone_->PrevTransition с аргументами tp, trans. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает zone_->PrevTransition(tp, trans)
```

<a id="sym-2033279"></a>

## absl::time_internal::cctz::time_zone::Impl::Version

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_impl.h, строка 75 · function

```
std::string absl::time_internal::cctz::time_zone::Impl::Version() const
```

Возвращает результат zone_->Version без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает zone_->Version()
```

<a id="sym-2033280"></a>

## absl::time_internal::cctz::time_zone::Impl::Description

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_impl.h, строка 78 · function

```
std::string absl::time_internal::cctz::time_zone::Impl::Description() const
```

Возвращает результат zone_->Description без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает zone_->Description()
```

<a id="sym-2033281"></a>

## absl::time_internal::cctz::time_zone::Impl::Impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_impl.h, строка 81 · prototype

```
absl::time_internal::cctz::time_zone::Impl::Impl(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033282"></a>

## absl::time_internal::cctz::time_zone::Impl::UTCImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_impl.h, строка 82 · prototype

```
const Impl * absl::time_internal::cctz::time_zone::Impl::UTCImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-2033283"></a>

## absl::time_internal::cctz::Transition::ByUnixTime::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 44 · function

```
bool absl::time_internal::cctz::Transition::ByUnixTime::operator ()(const Transition & lhs,const Transition & rhs) const
```

Результат определяет оператор < для левого операнда lhs.unix_time и правого операнда rhs.unix_time.

AST · строки 44–46

```
45 Возвращает lhs.unix_time < rhs.unix_time
```

<a id="sym-2033284"></a>

## absl::time_internal::cctz::Transition::ByCivilTime::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 49 · function

```
bool absl::time_internal::cctz::Transition::ByCivilTime::operator ()(const Transition & lhs,const Transition & rhs) const
```

Результат определяет оператор < для левого операнда lhs.civil_sec и правого операнда rhs.civil_sec.

AST · строки 49–51

```
50 Возвращает lhs.civil_sec < rhs.civil_sec
```

<a id="sym-2033285"></a>

## absl::time_internal::cctz::TimeZoneInfo::TimeZoneInfo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 67 · prototype

```
absl::time_internal::cctz::TimeZoneInfo::TimeZoneInfo()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033286"></a>

## absl::time_internal::cctz::TimeZoneInfo::TimeZoneInfo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 68 · prototype

```
absl::time_internal::cctz::TimeZoneInfo::TimeZoneInfo(const TimeZoneInfo &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033287"></a>

## absl::time_internal::cctz::TimeZoneInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 69 · prototype

```
TimeZoneInfo & absl::time_internal::cctz::TimeZoneInfo::operator =(const TimeZoneInfo &)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033288"></a>

## absl::time_internal::cctz::TimeZoneInfo::Load

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 72 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::Load(const std::string & name)
```

Комментарий исходника

```
Loads the zoneinfo for the given name, returning true if successful.
```

<a id="sym-2033289"></a>

## absl::time_internal::cctz::TimeZoneInfo::BreakTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 75 · prototype

```
time_zone::absolute_lookup absl::time_internal::cctz::TimeZoneInfo::BreakTime(const time_point<seconds> & tp) const
```

Комментарий исходника

```
TimeZoneIf implementations.
```

<a id="sym-2033290"></a>

## absl::time_internal::cctz::TimeZoneInfo::MakeTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 77 · prototype

```
time_zone::civil_lookup absl::time_internal::cctz::TimeZoneInfo::MakeTime(const civil_second & cs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033291"></a>

## absl::time_internal::cctz::TimeZoneInfo::NextTransition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 78 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::NextTransition(const time_point<seconds> & tp,time_zone::civil_transition * trans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033292"></a>

## absl::time_internal::cctz::TimeZoneInfo::PrevTransition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 80 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::PrevTransition(const time_point<seconds> & tp,time_zone::civil_transition * trans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033293"></a>

## absl::time_internal::cctz::TimeZoneInfo::Version

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 82 · prototype

```
std::string absl::time_internal::cctz::TimeZoneInfo::Version() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033294"></a>

## absl::time_internal::cctz::TimeZoneInfo::Description

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 83 · prototype

```
std::string absl::time_internal::cctz::TimeZoneInfo::Description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033295"></a>

## absl::time_internal::cctz::TimeZoneInfo::Header::Build

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 94 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::Header::Build(const tzhead & tzh)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033296"></a>

## absl::time_internal::cctz::TimeZoneInfo::Header::DataLength

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 95 · prototype

```
std::size_t absl::time_internal::cctz::TimeZoneInfo::Header::DataLength(std::size_t time_len) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033297"></a>

## absl::time_internal::cctz::TimeZoneInfo::GetTransitionType

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 98 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::GetTransitionType(std::int_fast32_t utc_offset,bool is_dst,const std::string & abbr,std::uint_least8_t * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033298"></a>

## absl::time_internal::cctz::TimeZoneInfo::EquivTransitions

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 100 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::EquivTransitions(std::uint_fast8_t tt1_index,std::uint_fast8_t tt2_index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033299"></a>

## absl::time_internal::cctz::TimeZoneInfo::ExtendTransitions

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 102 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::ExtendTransitions()
```

Реализация для этой записи пока не установлена.

<a id="sym-2033300"></a>

## absl::time_internal::cctz::TimeZoneInfo::ResetToBuiltinUTC

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 104 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::ResetToBuiltinUTC(const seconds & offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033301"></a>

## absl::time_internal::cctz::TimeZoneInfo::Load

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 105 · prototype

```
bool absl::time_internal::cctz::TimeZoneInfo::Load(ZoneInfoSource * zip)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033302"></a>

## absl::time_internal::cctz::TimeZoneInfo::LocalTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 108 · prototype

```
time_zone::absolute_lookup absl::time_internal::cctz::TimeZoneInfo::LocalTime(std::int_fast64_t unix_time,const TransitionType & tt) const
```

Комментарий исходника

```
Helpers for BreakTime() and MakeTime().
```

<a id="sym-2033303"></a>

## absl::time_internal::cctz::TimeZoneInfo::LocalTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 110 · prototype

```
time_zone::absolute_lookup absl::time_internal::cctz::TimeZoneInfo::LocalTime(std::int_fast64_t unix_time,const Transition & tr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033304"></a>

## absl::time_internal::cctz::TimeZoneInfo::TimeLocal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_info.h, строка 112 · prototype

```
time_zone::civil_lookup absl::time_internal::cctz::TimeZoneInfo::TimeLocal(const civil_second & cs,year_t c4_shift) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033305"></a>

## absl::time_internal::cctz::TimeZoneLibC::TimeZoneLibC

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_libc.h, строка 33 · prototype

```
absl::time_internal::cctz::TimeZoneLibC::TimeZoneLibC(const std::string & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033306"></a>

## absl::time_internal::cctz::TimeZoneLibC::BreakTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_libc.h, строка 36 · prototype

```
time_zone::absolute_lookup absl::time_internal::cctz::TimeZoneLibC::BreakTime(const time_point<seconds> & tp) const
```

Комментарий исходника

```
TimeZoneIf implementations.
```

<a id="sym-2033307"></a>

## absl::time_internal::cctz::TimeZoneLibC::MakeTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_libc.h, строка 38 · prototype

```
time_zone::civil_lookup absl::time_internal::cctz::TimeZoneLibC::MakeTime(const civil_second & cs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033308"></a>

## absl::time_internal::cctz::TimeZoneLibC::NextTransition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_libc.h, строка 39 · prototype

```
bool absl::time_internal::cctz::TimeZoneLibC::NextTransition(const time_point<seconds> & tp,time_zone::civil_transition * trans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033309"></a>

## absl::time_internal::cctz::TimeZoneLibC::PrevTransition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_libc.h, строка 41 · prototype

```
bool absl::time_internal::cctz::TimeZoneLibC::PrevTransition(const time_point<seconds> & tp,time_zone::civil_transition * trans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033310"></a>

## absl::time_internal::cctz::TimeZoneLibC::Version

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_libc.h, строка 43 · prototype

```
std::string absl::time_internal::cctz::TimeZoneLibC::Version() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033311"></a>

## absl::time_internal::cctz::TimeZoneLibC::Description

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_libc.h, строка 44 · prototype

```
std::string absl::time_internal::cctz::TimeZoneLibC::Description() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033312"></a>

## absl::time_internal::cctz::ParsePosixSpec

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/cctz/src/time_zone_posix.h, строка 125 · prototype

```
bool absl::time_internal::cctz::ParsePosixSpec(const std::string & spec,PosixTimeZone * res)
```

Комментарий исходника

```
Breaks down a POSIX time-zone specification into its constituent pieces,
filling in any missing values (DST offset, or start/end transition times)
with the standard-defined defaults. Returns false if the specification
could not be parsed (although some fields of *res may have been altered).
```

<a id="sym-2033313"></a>

## absl::time_internal::LoadTimeZone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/internal/test_util.h, строка 27 · prototype

```
absl::TimeZone absl::time_internal::LoadTimeZone(const std::string & name)
```

Комментарий исходника

```
Loads the named timezone, but dies on any failure.
```

<a id="sym-2033314"></a>

## absl::time_internal::IDivDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 99 · prototype

```
int64_t absl::time_internal::IDivDuration(bool satq,Duration num,Duration den,Duration * rem)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033315"></a>

## absl::time_internal::FromUnixDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 100 · prototype

```
Time absl::time_internal::FromUnixDuration(Duration d)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033501)

<a id="sym-2033316"></a>

## absl::time_internal::ToUnixDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 101 · prototype

```
Duration absl::time_internal::ToUnixDuration(Time t)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033502)

<a id="sym-2033317"></a>

## absl::time_internal::GetRepHi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 102 · prototype

```
int64_t absl::time_internal::GetRepHi(Duration d)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033496)

<a id="sym-2033318"></a>

## absl::time_internal::GetRepLo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 103 · prototype

```
uint32_t absl::time_internal::GetRepLo(Duration d)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033497)

<a id="sym-2033319"></a>

## absl::time_internal::MakeDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 104 · prototype

```
Duration absl::time_internal::MakeDuration(int64_t hi,uint32_t lo)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033492)

<a id="sym-2033320"></a>

## absl::time_internal::MakeDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 105 · prototype

```
Duration absl::time_internal::MakeDuration(int64_t hi,int64_t lo)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033493)

<a id="sym-2033321"></a>

## absl::time_internal::MakePosDoubleDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 106 · prototype

```
Duration absl::time_internal::MakePosDoubleDuration(double n)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033494)

<a id="sym-2033322"></a>

## absl::time_internal::FromInt64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 110 · prototype

```
Duration absl::time_internal::FromInt64(int64_t v,std::ratio<1,N>)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033503)

<a id="sym-2033323"></a>

## absl::time_internal::FromInt64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 111 · prototype

```
Duration absl::time_internal::FromInt64(int64_t v,std::ratio<60>)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033504)

<a id="sym-2033324"></a>

## absl::time_internal::FromInt64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 112 · prototype

```
Duration absl::time_internal::FromInt64(int64_t v,std::ratio<3600>)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033505)

<a id="sym-2033325"></a>

## absl::Duration::Duration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 162 · function

```
absl::Duration::Duration()
```

AST · строки 162–162

```
162 Инициализирует — : rep_hi_(0), rep_lo_(0)
162 Пустое тело функции.
```

<a id="sym-2033326"></a>

## absl::Duration::Duration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 167 · function

```
absl::Duration::Duration(const Duration & d)
```

AST · строки 167–168

```
168 Инициализирует — : rep_hi_(d.rep_hi_), rep_lo_(d.rep_lo_)
168 Пустое тело функции.
```

<a id="sym-2033327"></a>

## absl::Duration::Duration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 170 · prototype

```
absl::Duration::Duration(const Duration & d)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033326)

<a id="sym-2033328"></a>

## absl::Duration::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 172 · prototype

```
Duration & absl::Duration::operator =(const Duration & d)
```

Явное объявление · строки 172–172

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033329"></a>

## absl::Duration::operator +=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 175 · prototype

```
Duration & absl::Duration::operator +=(Duration d)
```

Комментарий исходника

```
Compound assignment operators.
```

<a id="sym-2033330"></a>

## absl::Duration::operator -=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 176 · prototype

```
Duration & absl::Duration::operator -=(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033331"></a>

## absl::Duration::operator *=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 177 · prototype

```
Duration & absl::Duration::operator *=(int64_t r)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033332"></a>

## absl::Duration::operator *=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 178 · prototype

```
Duration & absl::Duration::operator *=(double r)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033333"></a>

## absl::Duration::operator /=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 179 · prototype

```
Duration & absl::Duration::operator /=(int64_t r)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033334"></a>

## absl::Duration::operator /=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 180 · prototype

```
Duration & absl::Duration::operator /=(double r)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033335"></a>

## absl::Duration::operator %=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 181 · prototype

```
Duration & absl::Duration::operator %=(Duration rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033336"></a>

## absl::Duration::operator *=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 186 · function

```
Duration & absl::Duration::operator *=(T r)
```

Границы Ctags · строки 186–189

```
187 Объявляет — int64_t x = r;
188 Возвращает *this *= x
```

<a id="sym-2033337"></a>

## absl::Duration::operator /=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 192 · function

```
Duration & absl::Duration::operator /=(T r)
```

Границы Ctags · строки 192–195

```
193 Объявляет — int64_t x = r;
194 Возвращает *this /= x
```

<a id="sym-2033338"></a>

## absl::Duration::operator *=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 198 · function

```
Duration & absl::Duration::operator *=(T r)
```

Границы Ctags · строки 198–201

```
199 Объявляет — double x = r;
200 Возвращает *this *= x
```

<a id="sym-2033339"></a>

## absl::Duration::operator /=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 204 · function

```
Duration & absl::Duration::operator /=(T r)
```

Границы Ctags · строки 204–207

```
205 Объявляет — double x = r;
206 Возвращает *this /= x
```

<a id="sym-2033340"></a>

## absl::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 210 · function

```
H absl::AbslHashValue(H h,Duration d)
```

AST · строки 210–212

```
211 Возвращает H::combine(std::move(h), d.rep_hi_, d.rep_lo_)
```

<a id="sym-2033341"></a>

## absl::Duration::Duration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 219 · function

```
absl::Duration::Duration(int64_t hi,uint32_t lo)
```

AST · строки 219–219

```
219 Инициализирует — : rep_hi_(hi), rep_lo_(lo)
219 Пустое тело функции.
```

<a id="sym-2033342"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 225 · prototype

```
bool absl::operator <(Duration lhs,Duration rhs)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033517)

Комментарий исходника

```
Relational Operators
```

<a id="sym-2033343"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 226 · function

```
bool absl::operator >(Duration lhs,Duration rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 226–226

```
226 Возвращает rhs < lhs
```

<a id="sym-2033344"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 227 · function

```
bool absl::operator >=(Duration lhs,Duration rhs)
```

AST · строки 227–227

```
227 Возвращает !(lhs < rhs)
```

<a id="sym-2033345"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 228 · function

```
bool absl::operator <=(Duration lhs,Duration rhs)
```

AST · строки 228–228

```
228 Возвращает !(rhs < lhs)
```

<a id="sym-2033346"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 229 · prototype

```
bool absl::operator ==(Duration lhs,Duration rhs)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033518)

<a id="sym-2033347"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 230 · function

```
bool absl::operator !=(Duration lhs,Duration rhs)
```

AST · строки 230–230

```
230 Возвращает !(lhs == rhs)
```

<a id="sym-2033348"></a>

## absl::operator -

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 233 · prototype

```
Duration absl::operator -(Duration d)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033519)

Комментарий исходника

```
Additive Operators
```

<a id="sym-2033349"></a>

## absl::operator +

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 234 · function

```
Duration absl::operator +(Duration lhs,Duration rhs)
```

AST · строки 234–234

```
234 Возвращает lhs += rhs
```

<a id="sym-2033350"></a>

## absl::operator -

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 235 · function

```
Duration absl::operator -(Duration lhs,Duration rhs)
```

AST · строки 235–235

```
235 Возвращает lhs -= rhs
```

<a id="sym-2033351"></a>

## absl::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 240 · function

```
Duration absl::operator *(Duration lhs,T rhs)
```

AST · строки 240–242

```
241 Возвращает lhs *= rhs
```

<a id="sym-2033352"></a>

## absl::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 244 · function

```
Duration absl::operator *(T lhs,Duration rhs)
```

AST · строки 244–246

```
245 Возвращает rhs *= lhs
```

<a id="sym-2033353"></a>

## absl::operator /

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 248 · function

```
Duration absl::operator /(Duration lhs,T rhs)
```

AST · строки 248–250

```
249 Возвращает lhs /= rhs
```

<a id="sym-2033354"></a>

## absl::operator /

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 251 · function

```
int64_t absl::operator /(Duration lhs,Duration rhs)
```

Возвращает результат time_internal::IDivDuration с аргументами true, lhs, rhs, &lhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
252 Возвращает time_internal::IDivDuration(true, lhs, rhs, &lhs)
```

<a id="sym-2033355"></a>

## absl::operator %

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 255 · function

```
Duration absl::operator %(Duration lhs,Duration rhs)
```

AST · строки 255–255

```
255 Возвращает lhs %= rhs
```

<a id="sym-2033356"></a>

## absl::IDivDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 285 · function

```
int64_t absl::IDivDuration(Duration num,Duration den,Duration * rem)
```

Возвращает результат time_internal::IDivDuration с аргументами true, num, den, rem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
286 Возвращает time_internal::IDivDuration(true, num, den, rem)
```

<a id="sym-2033357"></a>

## absl::FDivDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 302 · prototype

```
double absl::FDivDuration(Duration num,Duration den)
```

Комментарий исходника

```
FDivDuration()

Divides a `Duration` numerator into a fractional number of units of a
`Duration` denominator.

See also the notes on `InfiniteDuration()` below regarding the behavior of
division involving zero and infinite durations.

Example:

double d = absl::FDivDuration(absl::Milliseconds(1500), absl::Seconds(1));
// d == 1.5
```

<a id="sym-2033358"></a>

## absl::ZeroDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 308 · function

```
Duration absl::ZeroDuration()
```

Возвращает результат Duration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–308

```
308 Возвращает Duration()
```

<a id="sym-2033359"></a>

## absl::AbsDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 313 · function

```
Duration absl::AbsDuration(Duration d)
```

AST · строки 313–315

```
314 Возвращает (d < ZeroDuration()) ? -d : d
```

<a id="sym-2033360"></a>

## absl::Trunc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 325 · prototype

```
Duration absl::Trunc(Duration d,Duration unit)
```

Комментарий исходника

```
Trunc()

Truncates a duration (toward zero) to a multiple of a non-zero unit.

Example:

absl::Duration d = absl::Nanoseconds(123456789);
absl::Duration a = absl::Trunc(d, absl::Microseconds(1));  // 123456us
```

<a id="sym-2033361"></a>

## absl::Floor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 336 · prototype

```
Duration absl::Floor(Duration d,Duration unit)
```

Комментарий исходника

```
Floor()

Floors a duration using the passed duration unit to its largest value not
greater than the duration.

Example:

absl::Duration d = absl::Nanoseconds(123456789);
absl::Duration b = absl::Floor(d, absl::Microseconds(1));  // 123456us
```

<a id="sym-2033362"></a>

## absl::Ceil

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 347 · prototype

```
Duration absl::Ceil(Duration d,Duration unit)
```

Комментарий исходника

```
Ceil()

Returns the ceiling of a duration using the passed duration unit to its
smallest value not less than the duration.

Example:

absl::Duration d = absl::Nanoseconds(123456789);
absl::Duration c = absl::Ceil(d, absl::Microseconds(1));   // 123457us
```

<a id="sym-2033363"></a>

## absl::InfiniteDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 383 · prototype

```
Duration absl::InfiniteDuration()
```

[Разбор связанной реализации](symbols-2034.md#sym-2033520)

Комментарий исходника

```
InfiniteDuration()

Returns an infinite `Duration`.  To get a `Duration` representing negative
infinity, use `-InfiniteDuration()`.

Duration arithmetic overflows to +/- infinity and saturates. In general,
arithmetic with `Duration` infinities is similar to IEEE 754 infinities
except where IEEE 754 NaN would be involved, in which case +/-
`InfiniteDuration()` is used in place of a "nan" Duration.

Examples:

constexpr absl::Duration inf = absl::InfiniteDuration();
const absl::Duration d = ... any finite duration ...

inf == inf + inf
inf == inf + d
inf == inf - inf
-inf == d - inf

inf == d * 1e100
inf == inf / 2
0 == d / inf
INT64_MAX == inf / d

d < inf
-inf < d

// Division by zero returns infinity, or INT64_MIN/MAX where appropriate.
inf == d / 0
INT64_MAX == d / absl::ZeroDuration()

The examples involving the `/` operator above also apply to `IDivDuration()`
and `FDivDuration()`.
```

<a id="sym-2033364"></a>

## absl::Nanoseconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 407 · function

```
Duration absl::Nanoseconds(T n)
```

Возвращает результат time_internal::FromInt64 с аргументами n, std::nano{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–409

```
408 Возвращает time_internal::FromInt64(n, std::nano{})
```

<a id="sym-2033365"></a>

## absl::Microseconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 411 · function

```
Duration absl::Microseconds(T n)
```

Возвращает результат time_internal::FromInt64 с аргументами n, std::micro{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–413

```
412 Возвращает time_internal::FromInt64(n, std::micro{})
```

<a id="sym-2033366"></a>

## absl::Milliseconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 415 · function

```
Duration absl::Milliseconds(T n)
```

Возвращает результат time_internal::FromInt64 с аргументами n, std::milli{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–417

```
416 Возвращает time_internal::FromInt64(n, std::milli{})
```

<a id="sym-2033367"></a>

## absl::Seconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 419 · function

```
Duration absl::Seconds(T n)
```

Возвращает результат time_internal::FromInt64 с аргументами n, std::ratio<1>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–421

```
420 Возвращает time_internal::FromInt64(n, std::ratio<1>{})
```

<a id="sym-2033368"></a>

## absl::Minutes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 423 · function

```
Duration absl::Minutes(T n)
```

Возвращает результат time_internal::FromInt64 с аргументами n, std::ratio<60>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–425

```
424 Возвращает time_internal::FromInt64(n, std::ratio<60>{})
```

<a id="sym-2033369"></a>

## absl::Hours

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 427 · function

```
Duration absl::Hours(T n)
```

Возвращает результат time_internal::FromInt64 с аргументами n, std::ratio<3600>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–429

```
428 Возвращает time_internal::FromInt64(n, std::ratio<3600>{})
```

<a id="sym-2033370"></a>

## absl::Nanoseconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 441 · function

```
Duration absl::Nanoseconds(T n)
```

AST · строки 441–443

```
442 Возвращает n * Nanoseconds(1)
```

<a id="sym-2033371"></a>

## absl::Microseconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 445 · function

```
Duration absl::Microseconds(T n)
```

AST · строки 445–447

```
446 Возвращает n * Microseconds(1)
```

<a id="sym-2033372"></a>

## absl::Milliseconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 449 · function

```
Duration absl::Milliseconds(T n)
```

AST · строки 449–451

```
450 Возвращает n * Milliseconds(1)
```

<a id="sym-2033373"></a>

## absl::Seconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 453 · function

```
Duration absl::Seconds(T n)
```

AST · строки 453–465

```
454 Если (n >= 0)
455   Если (n >= static_cast<T>((std::numeric_limits<int64_t>::max)()))
456     Возвращает InfiniteDuration()
458   Возвращает time_internal::MakePosDoubleDuration(n)
459 Иначе
460   Если (std::isnan(n))
461     Возвращает std::signbit(n) ? -InfiniteDuration() : InfiniteDuration()
462   Если (n <= (std::numeric_limits<int64_t>::min)())
462     Возвращает -InfiniteDuration()
463   Возвращает -time_internal::MakePosDoubleDuration(-n)
```

<a id="sym-2033374"></a>

## absl::Minutes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 467 · function

```
Duration absl::Minutes(T n)
```

AST · строки 467–469

```
468 Возвращает n * Minutes(1)
```

<a id="sym-2033375"></a>

## absl::Hours

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 471 · function

```
Duration absl::Hours(T n)
```

AST · строки 471–473

```
472 Возвращает n * Hours(1)
```

<a id="sym-2033376"></a>

## absl::ToInt64Nanoseconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 491 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION int64_t absl::ToInt64Nanoseconds(Duration d)
```

Комментарий исходника

```
ToInt64Nanoseconds()
ToInt64Microseconds()
ToInt64Milliseconds()
ToInt64Seconds()
ToInt64Minutes()
ToInt64Hours()

Helper functions that convert a Duration to an integral count of the
indicated unit. These return the same results as the `IDivDuration()`
function, though they usually do so more efficiently; see the
documentation of `IDivDuration()` for details about overflow, etc.

Example:

absl::Duration d = absl::Milliseconds(1500);
int64_t isec = absl::ToInt64Seconds(d);  // isec == 1
```

<a id="sym-2033377"></a>

## absl::ToInt64Microseconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 492 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION int64_t absl::ToInt64Microseconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033378"></a>

## absl::ToInt64Milliseconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 493 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION int64_t absl::ToInt64Milliseconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033379"></a>

## absl::ToInt64Seconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 494 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION int64_t absl::ToInt64Seconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033380"></a>

## absl::ToInt64Minutes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 495 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION int64_t absl::ToInt64Minutes(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033381"></a>

## absl::ToInt64Hours

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 496 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION int64_t absl::ToInt64Hours(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033382"></a>

## absl::ToDoubleNanoseconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 513 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION double absl::ToDoubleNanoseconds(Duration d)
```

Комментарий исходника

```
ToDoubleNanoseconds()
ToDoubleMicroseconds()
ToDoubleMilliseconds()
ToDoubleSeconds()
ToDoubleMinutes()
ToDoubleHours()

Helper functions that convert a Duration to a floating point count of the
indicated unit. These functions are shorthand for the `FDivDuration()`
function above; see its documentation for details about overflow, etc.

Example:

absl::Duration d = absl::Milliseconds(1500);
double dsec = absl::ToDoubleSeconds(d);  // dsec == 1.5
```

<a id="sym-2033383"></a>

## absl::ToDoubleMicroseconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 514 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION double absl::ToDoubleMicroseconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033384"></a>

## absl::ToDoubleMilliseconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 515 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION double absl::ToDoubleMilliseconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033385"></a>

## absl::ToDoubleSeconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 516 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION double absl::ToDoubleSeconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033386"></a>

## absl::ToDoubleMinutes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 517 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION double absl::ToDoubleMinutes(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033387"></a>

## absl::ToDoubleHours

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 518 · prototype

```
ABSL_ATTRIBUTE_PURE_FUNCTION double absl::ToDoubleHours(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033388"></a>

## absl::FromChrono

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 528 · prototype

```
Duration absl::FromChrono(const std::chrono::nanoseconds & d)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033521)

Комментарий исходника

```
FromChrono()

Converts any of the pre-defined std::chrono durations to an absl::Duration.

Example:

std::chrono::milliseconds ms(123);
absl::Duration d = absl::FromChrono(ms);
```

<a id="sym-2033389"></a>

## absl::FromChrono

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 529 · prototype

```
Duration absl::FromChrono(const std::chrono::microseconds & d)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033522)

<a id="sym-2033390"></a>

## absl::FromChrono

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 530 · prototype

```
Duration absl::FromChrono(const std::chrono::milliseconds & d)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033523)

<a id="sym-2033391"></a>

## absl::FromChrono

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 531 · prototype

```
Duration absl::FromChrono(const std::chrono::seconds & d)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033524)

<a id="sym-2033392"></a>

## absl::FromChrono

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 532 · prototype

```
Duration absl::FromChrono(const std::chrono::minutes & d)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033525)

<a id="sym-2033393"></a>

## absl::FromChrono

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 533 · prototype

```
Duration absl::FromChrono(const std::chrono::hours & d)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033526)

<a id="sym-2033394"></a>

## absl::ToChronoNanoseconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 553 · prototype

```
std::chrono::nanoseconds absl::ToChronoNanoseconds(Duration d)
```

Комментарий исходника

```
ToChronoNanoseconds()
ToChronoMicroseconds()
ToChronoMilliseconds()
ToChronoSeconds()
ToChronoMinutes()
ToChronoHours()

Converts an absl::Duration to any of the pre-defined std::chrono durations.
If overflow would occur, the returned value will saturate at the min/max
chrono duration value instead.

Example:

absl::Duration d = absl::Microseconds(123);
auto x = absl::ToChronoMicroseconds(d);
auto y = absl::ToChronoNanoseconds(d);  // x == y
auto z = absl::ToChronoSeconds(absl::InfiniteDuration());
// z == std::chrono::seconds::max()
```

<a id="sym-2033395"></a>

## absl::ToChronoMicroseconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 554 · prototype

```
std::chrono::microseconds absl::ToChronoMicroseconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033396"></a>

## absl::ToChronoMilliseconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 555 · prototype

```
std::chrono::milliseconds absl::ToChronoMilliseconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033397"></a>

## absl::ToChronoSeconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 556 · prototype

```
std::chrono::seconds absl::ToChronoSeconds(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033398"></a>

## absl::ToChronoMinutes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 557 · prototype

```
std::chrono::minutes absl::ToChronoMinutes(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033399"></a>

## absl::ToChronoHours

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 558 · prototype

```
std::chrono::hours absl::ToChronoHours(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033400"></a>

## absl::FormatDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 564 · prototype

```
std::string absl::FormatDuration(Duration d)
```

Комментарий исходника

```
FormatDuration()

Returns a string representing the duration in the form "72h3m0.5s".
Returns "inf" or "-inf" for +/- `InfiniteDuration()`.
```

<a id="sym-2033401"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 567 · function

```
std::ostream & absl::operator <<(std::ostream & os,Duration d)
```

Границы Ctags · строки 567–569

```
568 Возвращает os << FormatDuration(d)
```

<a id="sym-2033402"></a>

## absl::ParseDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 578 · prototype

```
bool absl::ParseDuration(absl::string_view dur_string,Duration * d)
```

Комментарий исходника

```
ParseDuration()

Parses a duration string consisting of a possibly signed sequence of
decimal numbers, each with an optional fractional part and a unit
suffix.  The valid suffixes are "ns", "us" "ms", "s", "m", and "h".
Simple examples include "300ms", "-1.5h", and "2h45m".  Parses "0" as
`ZeroDuration()`. Parses "inf" and "-inf" as +/- `InfiniteDuration()`.
```

<a id="sym-2033403"></a>

## absl::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 585 · prototype

```
bool absl::AbslParseFlag(absl::string_view text,Duration * dst,std::string * error)
```

Комментарий исходника

```
AbslParseFlag()

Parses a command-line flag string representation `text` into a Duration
value. Duration flags must be specified in a format that is valid input for
`absl::ParseDuration()`.
```

<a id="sym-2033404"></a>

## absl::AbslUnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 592 · prototype

```
std::string absl::AbslUnparseFlag(Duration d)
```

Комментарий исходника

```
AbslUnparseFlag()

Unparses a Duration value into a command-line string representation using
the format specified by `absl::ParseDuration()`.
```

<a id="sym-2033405"></a>

## absl::ParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 595 · prototype

```
ABSL_DEPRECATED ("Use AbslParseFlag() instead.")bool absl::ParseFlag(const std::string & text,Duration * dst,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033406"></a>

## absl::UnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 597 · prototype

```
absl::UnparseFlag(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033407"></a>

## absl::Time::Time

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 655 · prototype

```
absl::Time::Time()
```

Явное объявление · строки 655–655

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033408"></a>

## absl::Time::Time

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 658 · prototype

```
absl::Time::Time(const Time & t)
```

Явное объявление · строки 658–658

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033409"></a>

## absl::Time::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 659 · prototype

```
Time & absl::Time::operator =(const Time & t)
```

Явное объявление · строки 659–659

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033410"></a>

## absl::Time::operator +=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 662 · function

```
Time & absl::Time::operator +=(Duration d)
```

Границы Ctags · строки 662–665

```
663 Обновляет rep_ операцией += с d
664 Возвращает *this
```

<a id="sym-2033411"></a>

## absl::Time::operator -=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 666 · function

```
Time & absl::Time::operator -=(Duration d)
```

Границы Ctags · строки 666–669

```
667 Обновляет rep_ операцией -= с d
668 Возвращает *this
```

<a id="sym-2033412"></a>

## absl::Time::In

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 707 · prototype

```
Breakdown absl::Time::In(TimeZone tz) const
```

Комментарий исходника

```
Time::In()

Returns the breakdown of this instant in the given TimeZone.

Deprecated. Use `absl::TimeZone::At(Time)`.
```

<a id="sym-2033413"></a>

## absl::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 710 · function

```
H absl::AbslHashValue(H h,Time t)
```

AST · строки 710–712

```
711 Возвращает H::combine(std::move(h), t.rep_)
```

<a id="sym-2033414"></a>

## absl::Time::Time

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 723 · function

```
absl::Time::Time(Duration rep)
```

AST · строки 723–723

```
723 Инициализирует — : rep_(rep)
723 Пустое тело функции.
```

<a id="sym-2033415"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 728 · function

```
bool absl::operator <(Time lhs,Time rhs)
```

Результат определяет оператор < для левого операнда lhs.rep_ и правого операнда rhs.rep_.

AST · строки 728–728

```
728 Возвращает lhs.rep_ < rhs.rep_
```

<a id="sym-2033416"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 729 · function

```
bool absl::operator >(Time lhs,Time rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 729–729

```
729 Возвращает rhs < lhs
```

<a id="sym-2033417"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 730 · function

```
bool absl::operator >=(Time lhs,Time rhs)
```

AST · строки 730–730

```
730 Возвращает !(lhs < rhs)
```

<a id="sym-2033418"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 731 · function

```
bool absl::operator <=(Time lhs,Time rhs)
```

AST · строки 731–731

```
731 Возвращает !(rhs < lhs)
```

<a id="sym-2033419"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 732 · function

```
bool absl::operator ==(Time lhs,Time rhs)
```

Результат определяет оператор == для левого операнда lhs.rep_ и правого операнда rhs.rep_.

AST · строки 732–732

```
732 Возвращает lhs.rep_ == rhs.rep_
```

<a id="sym-2033420"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 733 · function

```
bool absl::operator !=(Time lhs,Time rhs)
```

AST · строки 733–733

```
733 Возвращает !(lhs == rhs)
```

<a id="sym-2033421"></a>

## absl::operator +

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 736 · function

```
Time absl::operator +(Time lhs,Duration rhs)
```

AST · строки 736–736

```
736 Возвращает lhs += rhs
```

<a id="sym-2033422"></a>

## absl::operator +

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 737 · function

```
Time absl::operator +(Duration lhs,Time rhs)
```

AST · строки 737–737

```
737 Возвращает rhs += lhs
```

<a id="sym-2033423"></a>

## absl::operator -

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 738 · function

```
Time absl::operator -(Time lhs,Duration rhs)
```

AST · строки 738–738

```
738 Возвращает lhs -= rhs
```

<a id="sym-2033424"></a>

## absl::operator -

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 739 · function

```
Duration absl::operator -(Time lhs,Time rhs)
```

AST · строки 739–739

```
739 Возвращает lhs.rep_ - rhs.rep_
```

<a id="sym-2033425"></a>

## absl::UnixEpoch

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 744 · function

```
Time absl::UnixEpoch()
```

Возвращает результат Time без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–744

```
744 Возвращает Time()
```

<a id="sym-2033426"></a>

## absl::UniversalEpoch

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 750 · function

```
Time absl::UniversalEpoch()
```

AST · строки 750–755

```
753 Возвращает Time( time_internal::MakeDuration(-24 * 719162 * int64_t{3600}, uint32_t{0}))
```

<a id="sym-2033427"></a>

## absl::InfiniteFuture

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 760 · function

```
Time absl::InfiniteFuture()
```

AST · строки 760–763

```
761 Возвращает Time(time_internal::MakeDuration((std::numeric_limits<int64_t>::max)(), ~uint32_t{0}))
```

<a id="sym-2033428"></a>

## absl::InfinitePast

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 768 · function

```
Time absl::InfinitePast()
```

AST · строки 768–771

```
769 Возвращает Time(time_internal::MakeDuration((std::numeric_limits<int64_t>::min)(), ~uint32_t{0}))
```

<a id="sym-2033429"></a>

## absl::FromUnixNanos

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 782 · prototype

```
Time absl::FromUnixNanos(int64_t ns)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033527)

Комментарий исходника

```
FromUnixNanos()
FromUnixMicros()
FromUnixMillis()
FromUnixSeconds()
FromTimeT()
FromUDate()
FromUniversal()

Creates an `absl::Time` from a variety of other representations.
```

<a id="sym-2033430"></a>

## absl::FromUnixMicros

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 783 · prototype

```
Time absl::FromUnixMicros(int64_t us)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033528)

<a id="sym-2033431"></a>

## absl::FromUnixMillis

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 784 · prototype

```
Time absl::FromUnixMillis(int64_t ms)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033529)

<a id="sym-2033432"></a>

## absl::FromUnixSeconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 785 · prototype

```
Time absl::FromUnixSeconds(int64_t s)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033530)

<a id="sym-2033433"></a>

## absl::FromTimeT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 786 · prototype

```
Time absl::FromTimeT(time_t t)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033531)

<a id="sym-2033434"></a>

## absl::FromUDate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 787 · prototype

```
Time absl::FromUDate(double udate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033435"></a>

## absl::FromUniversal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 788 · prototype

```
Time absl::FromUniversal(int64_t universal)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033436"></a>

## absl::ToUnixNanos

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 802 · prototype

```
int64_t absl::ToUnixNanos(Time t)
```

Комментарий исходника

```
ToUnixNanos()
ToUnixMicros()
ToUnixMillis()
ToUnixSeconds()
ToTimeT()
ToUDate()
ToUniversal()

Converts an `absl::Time` to a variety of other representations.  Note that
these operations round down toward negative infinity where necessary to
adjust to the resolution of the result type.  Beware of possible time_t
over/underflow in ToTime{T,val,spec}() on 32-bit platforms.
```

<a id="sym-2033437"></a>

## absl::ToUnixMicros

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 803 · prototype

```
int64_t absl::ToUnixMicros(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033438"></a>

## absl::ToUnixMillis

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 804 · prototype

```
int64_t absl::ToUnixMillis(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033439"></a>

## absl::ToUnixSeconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 805 · prototype

```
int64_t absl::ToUnixSeconds(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033440"></a>

## absl::ToTimeT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 806 · prototype

```
time_t absl::ToTimeT(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033441"></a>

## absl::ToUDate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 807 · prototype

```
double absl::ToUDate(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033442"></a>

## absl::ToUniversal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 808 · prototype

```
int64_t absl::ToUniversal(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033443"></a>

## absl::DurationFromTimespec

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 824 · prototype

```
Duration absl::DurationFromTimespec(timespec ts)
```

Комментарий исходника

```
DurationFromTimespec()
DurationFromTimeval()
ToTimespec()
ToTimeval()
TimeFromTimespec()
TimeFromTimeval()
ToTimespec()
ToTimeval()

Some APIs use a timespec or a timeval as a Duration (e.g., nanosleep(2)
and select(2)), while others use them as a Time (e.g. clock_gettime(2)
and gettimeofday(2)), so conversion functions are provided for both cases.
The "to timespec/val" direction is easily handled via overloading, but
for "from timespec/val" the desired type is part of the function name.
```

<a id="sym-2033444"></a>

## absl::DurationFromTimeval

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 825 · prototype

```
Duration absl::DurationFromTimeval(timeval tv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033445"></a>

## absl::ToTimespec

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 826 · prototype

```
timespec absl::ToTimespec(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033446"></a>

## absl::ToTimeval

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 827 · prototype

```
timeval absl::ToTimeval(Duration d)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033447"></a>

## absl::TimeFromTimespec

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 828 · prototype

```
Time absl::TimeFromTimespec(timespec ts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033448"></a>

## absl::TimeFromTimeval

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 829 · prototype

```
Time absl::TimeFromTimeval(timeval tv)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033449"></a>

## absl::ToTimespec

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 830 · prototype

```
timespec absl::ToTimespec(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033450"></a>

## absl::ToTimeval

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 831 · prototype

```
timeval absl::ToTimeval(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033451"></a>

## absl::FromChrono

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 842 · prototype

```
Time absl::FromChrono(const std::chrono::system_clock::time_point & tp)
```

Комментарий исходника

```
FromChrono()

Converts a std::chrono::system_clock::time_point to an absl::Time.

Example:

auto tp = std::chrono::system_clock::from_time_t(123);
absl::Time t = absl::FromChrono(tp);
// t == absl::FromTimeT(123)
```

<a id="sym-2033452"></a>

## absl::ToChronoTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 855 · prototype

```
std::chrono::system_clock::time_point absl::ToChronoTime(Time)
```

Комментарий исходника

```
ToChronoTime()

Converts an absl::Time to a std::chrono::system_clock::time_point. If
overflow would occur, the returned value will saturate at the min/max time
point value instead.

Example:

absl::Time t = absl::FromTimeT(123);
auto tp = absl::ToChronoTime(t);
// tp == std::chrono::system_clock::from_time_t(123);
```

<a id="sym-2033453"></a>

## absl::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 871 · prototype

```
bool absl::AbslParseFlag(absl::string_view text,Time * t,std::string * error)
```

Комментарий исходника

```
AbslParseFlag()

Parses the command-line flag string representation `text` into a Time value.
Time flags must be specified in a format that matches absl::RFC3339_full.

For example:

--start_time=2016-01-02T03:04:05.678+08:00

Note: A UTC offset (or 'Z' indicating a zero-offset from UTC) is required.

Additionally, if you'd like to specify a time as a count of
seconds/milliseconds/etc from the Unix epoch, use an absl::Duration flag
and add that duration to absl::UnixEpoch() to get an absl::Time.
```

<a id="sym-2033454"></a>

## absl::AbslUnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 877 · prototype

```
std::string absl::AbslUnparseFlag(Time t)
```

Комментарий исходника

```
AbslUnparseFlag()

Unparses a Time value into a command-line string representation using
the format specified by `absl::ParseTime()`.
```

<a id="sym-2033455"></a>

## absl::ParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 880 · prototype

```
ABSL_DEPRECATED ("Use AbslParseFlag() instead.")bool absl::ParseFlag(const std::string & text,Time * t,std::string * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033456"></a>

## absl::UnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 882 · prototype

```
absl::UnparseFlag(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033457"></a>

## absl::TimeZone::TimeZone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 914 · function

```
absl::TimeZone::TimeZone(time_internal::cctz::time_zone tz)
```

AST · строки 914–914

```
914 Инициализирует — : cz_(tz)
914 Пустое тело функции.
```

<a id="sym-2033458"></a>

## absl::TimeZone::TimeZone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 915 · prototype

```
absl::TimeZone::TimeZone()
```

Явное объявление · строки 915–915

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033459"></a>

## absl::TimeZone::TimeZone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 918 · prototype

```
absl::TimeZone::TimeZone(const TimeZone &)
```

Явное объявление · строки 918–918

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033460"></a>

## absl::TimeZone::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 919 · prototype

```
TimeZone & absl::TimeZone::operator =(const TimeZone &)
```

Явное объявление · строки 919–919

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033461"></a>

## absl::TimeZone::operator time_internal::cctz::time_zone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 921 · function

```
absl::TimeZone::operator time_internal::cctz::time_zone() const
```

Границы Ctags · строки 921–921

```
921 Возвращает cz_
```

<a id="sym-2033462"></a>

## absl::TimeZone::name

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 923 · function

```
std::string absl::TimeZone::name() const
```

Возвращает результат cz_.name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 923–923

```
923 Возвращает cz_.name()
```

<a id="sym-2033463"></a>

## absl::TimeZone::At

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 959 · prototype

```
CivilInfo absl::TimeZone::At(Time t) const
```

Комментарий исходника

```
TimeZone::At(Time)

Returns the civil time for this TimeZone at a certain `absl::Time`.
If the input time is infinite, the output civil second will be set to
CivilSecond::max() or min(), and the subsecond will be infinite.

Example:

const auto epoch = lax.At(absl::UnixEpoch());
// epoch.cs == 1969-12-31 16:00:00
// epoch.subsecond == absl::ZeroDuration()
// epoch.offset == -28800
// epoch.is_dst == false
// epoch.abbr == "PST"
```

<a id="sym-2033464"></a>

## absl::TimeZone::At

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1015 · prototype

```
TimeInfo absl::TimeZone::At(CivilSecond ct) const
```

Комментарий исходника

```
TimeZone::At(CivilSecond)

Returns an `absl::TimeInfo` containing the absolute time(s) for this
TimeZone at an `absl::CivilSecond`. When the civil time is skipped or
repeated, returns times calculated using the pre-transition and post-
transition UTC offsets, plus the transition time itself.

Examples:

// A unique civil time
const auto jan01 = lax.At(absl::CivilSecond(2011, 1, 1, 0, 0, 0));
// jan01.kind == TimeZone::TimeInfo::UNIQUE
// jan01.pre    is 2011-01-01 00:00:00 -0800
// jan01.trans  is 2011-01-01 00:00:00 -0800
// jan01.post   is 2011-01-01 00:00:00 -0800

// A Spring DST transition, when there is a gap in civil time
const auto mar13 = lax.At(absl::CivilSecond(2011, 3, 13, 2, 15, 0));
// mar13.kind == TimeZone::TimeInfo::SKIPPED
// mar13.pre   is 2011-03-13 03:15:00 -0700
// mar13.trans is 2011-03-13 03:00:00 -0700
// mar13.post  is 2011-03-13 01:15:00 -0800

// A Fall DST transition, when civil times are repeated
const auto nov06 = lax.At(absl::CivilSecond(2011, 11, 6, 1, 15, 0));
// nov06.kind == TimeZone::TimeInfo::REPEATED
// nov06.pre   is 2011-11-06 01:15:00 -0700
// nov06.trans is 2011-11-06 01:00:00 -0800
// nov06.post  is 2011-11-06 01:15:00 -0800
```

<a id="sym-2033465"></a>

## absl::TimeZone::NextTransition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1052 · prototype

```
bool absl::TimeZone::NextTransition(Time t,CivilTransition * trans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033466"></a>

## absl::TimeZone::PrevTransition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1053 · prototype

```
bool absl::TimeZone::PrevTransition(Time t,CivilTransition * trans) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033467"></a>

## absl::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1056 · function

```
H absl::AbslHashValue(H h,TimeZone tz)
```

AST · строки 1056–1058

```
1057 Возвращает H::combine(std::move(h), tz.cz_)
```

<a id="sym-2033468"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1061 · function

```
bool absl::operator ==(TimeZone a,TimeZone b)
```

Результат определяет оператор == для левого операнда a.cz_ и правого операнда b.cz_.

AST · строки 1061–1061

```
1061 Возвращает a.cz_ == b.cz_
```

<a id="sym-2033469"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1062 · function

```
bool absl::operator !=(TimeZone a,TimeZone b)
```

Результат определяет оператор != для левого операнда a.cz_ и правого операнда b.cz_.

AST · строки 1062–1062

```
1062 Возвращает a.cz_ != b.cz_
```

<a id="sym-2033470"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1063 · function

```
std::ostream & absl::operator <<(std::ostream & os,TimeZone tz)
```

Границы Ctags · строки 1063–1065

```
1064 Возвращает os << tz.name()
```

<a id="sym-2033471"></a>

## absl::LoadTimeZone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1075 · function

```
bool absl::LoadTimeZone(absl::string_view name,TimeZone * tz)
```

AST · строки 1075–1084

```
1076 Если (name == "localtime")
1077   Записывает в *tz значение TimeZone(time_internal::cctz::local_time_zone())
1078   Возвращает true
1080 Объявляет — time_internal::cctz::time_zone cz;
1081 Объявляет — const bool b = time_internal::cctz::load_time_zone(std::string(name), &cz);
1082 Записывает в *tz значение TimeZone(cz)
1083 Возвращает b
```

<a id="sym-2033472"></a>

## absl::FixedTimeZone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1091 · function

```
TimeZone absl::FixedTimeZone(int seconds)
```

AST · строки 1091–1094

```
1092 Возвращает TimeZone( time_internal::cctz::fixed_time_zone(std::chrono::seconds(seconds)))
```

<a id="sym-2033473"></a>

## absl::UTCTimeZone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1099 · function

```
TimeZone absl::UTCTimeZone()
```

AST · строки 1099–1101

```
1100 Возвращает TimeZone(time_internal::cctz::utc_time_zone())
```

<a id="sym-2033474"></a>

## absl::LocalTimeZone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1109 · function

```
TimeZone absl::LocalTimeZone()
```

AST · строки 1109–1111

```
1110 Возвращает TimeZone(time_internal::cctz::local_time_zone())
```

<a id="sym-2033475"></a>

## absl::ToCivilSecond

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1127 · function

```
CivilSecond absl::ToCivilSecond(Time t,TimeZone tz)
```

AST · строки 1127–1129

```
1128 Возвращает tz.At(t).cs
```

<a id="sym-2033476"></a>

## absl::ToCivilMinute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1130 · function

```
CivilMinute absl::ToCivilMinute(Time t,TimeZone tz)
```

AST · строки 1130–1132

```
1131 Возвращает CivilMinute(tz.At(t).cs)
```

<a id="sym-2033477"></a>

## absl::ToCivilHour

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1133 · function

```
CivilHour absl::ToCivilHour(Time t,TimeZone tz)
```

AST · строки 1133–1135

```
1134 Возвращает CivilHour(tz.At(t).cs)
```

<a id="sym-2033478"></a>

## absl::ToCivilDay

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1136 · function

```
CivilDay absl::ToCivilDay(Time t,TimeZone tz)
```

AST · строки 1136–1138

```
1137 Возвращает CivilDay(tz.At(t).cs)
```

<a id="sym-2033479"></a>

## absl::ToCivilMonth

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1139 · function

```
CivilMonth absl::ToCivilMonth(Time t,TimeZone tz)
```

AST · строки 1139–1141

```
1140 Возвращает CivilMonth(tz.At(t).cs)
```

<a id="sym-2033480"></a>

## absl::ToCivilYear

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1142 · function

```
CivilYear absl::ToCivilYear(Time t,TimeZone tz)
```

AST · строки 1142–1144

```
1143 Возвращает CivilYear(tz.At(t).cs)
```

<a id="sym-2033481"></a>

## absl::FromCivil

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1158 · function

```
Time absl::FromCivil(CivilSecond ct,TimeZone tz)
```

AST · строки 1158–1162

```
1159 Объявляет — const auto ti = tz.At(ct);
1160 Если (ti.kind == TimeZone::TimeInfo::SKIPPED)
1160   Возвращает ti.trans
1161 Возвращает ti.pre
```

<a id="sym-2033482"></a>

## absl::ConvertDateTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1207 · prototype

```
TimeConversion absl::ConvertDateTime(int64_t year,int mon,int day,int hour,int min,int sec,TimeZone tz)
```

Комментарий исходника

```
ConvertDateTime()

Legacy version of `absl::TimeZone::At(absl::CivilSecond)` that takes
the civil time as six, separate values (YMDHMS).

The input month, day, hour, minute, and second values can be outside
of their valid ranges, in which case they will be "normalized" during
the conversion.

Example:

// "October 32" normalizes to "November 1".
absl::TimeConversion tc =
absl::ConvertDateTime(2013, 10, 32, 8, 30, 0, lax);
// tc.kind == TimeConversion::UNIQUE && tc.normalized == true
// absl::ToCivilDay(tc.pre, tz).month() == 11
// absl::ToCivilDay(tc.pre, tz).day() == 1

Deprecated. Use `absl::TimeZone::At(CivilSecond)`.
```

<a id="sym-2033483"></a>

## absl::FromDateTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1225 · function

```
Time absl::FromDateTime(int64_t year,int mon,int day,int hour,int min,int sec,TimeZone tz)
```

AST · строки 1225–1228

```
1227 Возвращает ConvertDateTime(year, mon, day, hour, min, sec, tz).pre
```

<a id="sym-2033484"></a>

## absl::FromTM

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1243 · prototype

```
Time absl::FromTM(const struct tm & tm,TimeZone tz)
```

Комментарий исходника

```
FromTM()

Converts the `tm_year`, `tm_mon`, `tm_mday`, `tm_hour`, `tm_min`, and
`tm_sec` fields to an `absl::Time` using the given time zone. See ctime(3)
for a description of the expected values of the tm fields. If the civil time
is unique (see `absl::TimeZone::At(absl::CivilSecond)` above), the matching
time instant is returned.  Otherwise, the `tm_isdst` field is consulted to
choose between the possible results.  For a repeated civil time, `tm_isdst !=
0` returns the matching DST instant, while `tm_isdst == 0` returns the
matching non-DST instant.  For a skipped civil time there is no matching
instant, so `tm_isdst != 0` returns the DST instant, and `tm_isdst == 0`
returns the non-DST instant, that would have matched if the transition never
happened.
```

<a id="sym-2033485"></a>

## absl::ToTM

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1249 · prototype

```
struct:tm absl::ToTM(Time t,TimeZone tz)
```

Комментарий исходника

```
ToTM()

Converts the given `absl::Time` to a struct tm using the given time zone.
See ctime(3) for a description of the values of the tm fields.
```

<a id="sym-2033486"></a>

## absl::FormatTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1308 · prototype

```
std::string absl::FormatTime(absl::string_view format,Time t,TimeZone tz)
```

Комментарий исходника

```
FormatTime()

Formats the given `absl::Time` in the `absl::TimeZone` according to the
provided format string. Uses strftime()-like formatting options, with
the following extensions:

- %Ez  - RFC3339-compatible numeric UTC offset (+hh:mm or -hh:mm)
- %E*z - Full-resolution numeric UTC offset (+hh:mm:ss or -hh:mm:ss)
- %E#S - Seconds with # digits of fractional precision
- %E*S - Seconds with full fractional precision (a literal '*')
- %E#f - Fractional seconds with # digits of precision
- %E*f - Fractional seconds with full precision (a literal '*')
- %E4Y - Four-character years (-999 ... -001, 0000, 0001 ... 9999)
- %ET  - The RFC3339 "date-time" separator "T"

Note that %E0S behaves like %S, and %E0f produces no characters.  In
contrast %E*f always produces at least one digit, which may be '0'.

Note that %Y produces as many characters as it takes to fully render the
year.  A year outside of [-999:9999] when formatted with %E4Y will produce
more than four characters, just like %Y.

We recommend that format strings include the UTC offset (%z, %Ez, or %E*z)
so that the result uniquely identifies a time instant.

Example:

absl::CivilSecond cs(2013, 1, 2, 3, 4, 5);
absl::Time t = absl::FromCivil(cs, lax);
std::string f = absl::FormatTime("%H:%M:%S", t, lax);  // "03:04:05"
f = absl::FormatTime("%H:%M:%E3S", t, lax);  // "03:04:05.000"

Note: If the given `absl::Time` is `absl::InfiniteFuture()`, the returned
string will be exactly "infinite-future". If the given `absl::Time` is
`absl::InfinitePast()`, the returned string will be exactly "infinite-past".
In both cases the given format string and `absl::TimeZone` are ignored.
```

<a id="sym-2033487"></a>

## absl::FormatTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1313 · prototype

```
std::string absl::FormatTime(Time t,TimeZone tz)
```

Комментарий исходника

```
Convenience functions that format the given time using the RFC3339_full
format.  The first overload uses the provided TimeZone, while the second
uses LocalTimeZone().
```

<a id="sym-2033488"></a>

## absl::FormatTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1314 · prototype

```
std::string absl::FormatTime(Time t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033489"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1317 · function

```
std::ostream & absl::operator <<(std::ostream & os,Time t)
```

Границы Ctags · строки 1317–1319

```
1318 Возвращает os << FormatTime(t)
```

<a id="sym-2033490"></a>

## absl::ParseTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1370 · prototype

```
bool absl::ParseTime(absl::string_view format,absl::string_view input,Time * time,std::string * err)
```

Комментарий исходника

```
ParseTime()

Parses an input string according to the provided format string and
returns the corresponding `absl::Time`. Uses strftime()-like formatting
options, with the same extensions as FormatTime(), but with the
exceptions that %E#S is interpreted as %E*S, and %E#f as %E*f.  %Ez
and %E*z also accept the same inputs, which (along with %z) includes
'z' and 'Z' as synonyms for +00:00.  %ET accepts either 'T' or 't'.

%Y consumes as many numeric characters as it can, so the matching data
should always be terminated with a non-numeric.  %E4Y always consumes
exactly four characters, including any sign.

Unspecified fields are taken from the default date and time of ...

"1970-01-01 00:00:00.0 +0000"

For example, parsing a string of "15:45" (%H:%M) will return an absl::Time
that represents "1970-01-01 15:45:00.0 +0000".

Note that since ParseTime() returns time instants, it makes the most sense
to parse fully-specified date/time strings that include a UTC offset (%z,
%Ez, or %E*z).

Note also that `absl::ParseTime()` only heeds the fields year, month, day,
hour, minute, (fractional) second, and UTC offset.  Other fields, like
weekday (%a or %A), while parsed for syntactic validity, are ignored
in the conversion.

Date and time fields that are out-of-range will be treated as errors
rather than normalizing them like `absl::CivilSecond` does.  For example,
it is an error to parse the date "Oct 32, 2013" because 32 is out of range.

A leap second of ":60" is normalized to ":00" of the following minute
with fractional seconds discarded.  The following table shows how the
given seconds and subseconds will be parsed:

"59.x" -> 59.x  // exact
"60.x" -> 00.0  // normalized
"00.x" -> 00.x  // exact

Errors are indicated by returning false and assigning an error message
to the "err" out param if it is non-null.

Note: If the input string is exactly "infinite-future", the returned
`absl::Time` will be `absl::InfiniteFuture()` and `true` will be returned.
If the input string is "infinite-past", the returned `absl::Time` will be
`absl::InfinitePast()` and `true` will be returned.
```

<a id="sym-2033491"></a>

## absl::ParseTime

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1380 · prototype

```
bool absl::ParseTime(absl::string_view format,absl::string_view input,TimeZone tz,Time * time,std::string * err)
```

Комментарий исходника

```
Like ParseTime() above, but if the format string does not contain a UTC
offset specification (%z/%Ez/%E*z) then the input is interpreted in the
given TimeZone.  This means that the input, by itself, does not identify a
unique instant.  Being time-zone dependent, it also admits the possibility
of ambiguity or non-existence, in which case the "pre" time (as defined
by TimeZone::TimeInfo) is returned.  For these reasons we recommend that
all date/time strings include a UTC offset so they're context independent.
```

<a id="sym-2033492"></a>

## absl::time_internal::MakeDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1392 · function

```
Duration absl::time_internal::MakeDuration(int64_t hi,uint32_t lo=0)
```

Возвращает результат Duration с аргументами hi, lo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1392–1394

```
1393 Возвращает Duration(hi, lo)
```

<a id="sym-2033493"></a>

## absl::time_internal::MakeDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1396 · function

```
Duration absl::time_internal::MakeDuration(int64_t hi,int64_t lo)
```

AST · строки 1396–1398

```
1397 Возвращает MakeDuration(hi, static_cast<uint32_t>(lo))
```

<a id="sym-2033494"></a>

## absl::time_internal::MakePosDoubleDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1403 · function

```
Duration absl::time_internal::MakePosDoubleDuration(double n)
```

AST · строки 1403–1410

```
1404 Объявляет — const int64_t int_secs = static_cast<int64_t>(n);
1405 Объявляет — const uint32_t ticks = static_cast<uint32_t>( std::round((n - static_cast<double>(int_secs)) * kTicksPerSecond));
1407 Возвращает ticks < kTicksPerSecond ? MakeDuration(int_secs, ticks) : MakeDuration(int_secs + 1, ticks - kTicksPerSecond)
```

<a id="sym-2033495"></a>

## absl::time_internal::MakeNormalizedDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1416 · function

```
Duration absl::time_internal::MakeNormalizedDuration(int64_t sec,int64_t ticks)
```

AST · строки 1416–1419

```
1417 Возвращает (ticks < 0) ? MakeDuration(sec - 1, ticks + kTicksPerSecond) : MakeDuration(sec, ticks)
```

<a id="sym-2033496"></a>

## absl::time_internal::GetRepHi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1422 · function

```
int64_t absl::time_internal::GetRepHi(Duration d)
```

AST · строки 1422–1422

```
1422 Возвращает d.rep_hi_
```

<a id="sym-2033497"></a>

## absl::time_internal::GetRepLo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1423 · function

```
uint32_t absl::time_internal::GetRepLo(Duration d)
```

AST · строки 1423–1423

```
1423 Возвращает d.rep_lo_
```

<a id="sym-2033498"></a>

## absl::time_internal::IsInfiniteDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1426 · function

```
bool absl::time_internal::IsInfiniteDuration(Duration d)
```

AST · строки 1426–1428

```
1427 Возвращает GetRepLo(d) == ~uint32_t{0}
```

<a id="sym-2033499"></a>

## absl::time_internal::OppositeInfinity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1432 · function

```
Duration absl::time_internal::OppositeInfinity(Duration d)
```

AST · строки 1432–1437

```
1433 Возвращает GetRepHi(d) < 0 ? MakeDuration((std::numeric_limits<int64_t>::max)(), ~uint32_t{0}) : MakeDuration((std::numeric_limits<int64_t>::min)(), ~uint32_t{0})
```

<a id="sym-2033500"></a>

## absl::time_internal::NegateAndSubtractOne

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1440 · function

```
int64_t absl::time_internal::NegateAndSubtractOne(int64_t n)
```

AST · строки 1440–1444

```
1443 Возвращает (n < 0) ? -(n + 1) : (-n) - 1
```

<a id="sym-2033501"></a>

## absl::time_internal::FromUnixDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1450 · function

```
Time absl::time_internal::FromUnixDuration(Duration d)
```

Возвращает результат Time с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1450–1450

```
1450 Возвращает Time(d)
```

<a id="sym-2033502"></a>

## absl::time_internal::ToUnixDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1451 · function

```
Duration absl::time_internal::ToUnixDuration(Time t)
```

AST · строки 1451–1451

```
1451 Возвращает t.rep_
```

<a id="sym-2033503"></a>

## absl::time_internal::FromInt64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1454 · function

```
Duration absl::time_internal::FromInt64(int64_t v,std::ratio<1,N>)
```

AST · строки 1454–1459

```
1455 Операция — static_assert(0 < N && N <= 1000 * 1000 * 1000, "Unsupported ratio");
1457 Возвращает MakeNormalizedDuration( v / N, v % N * kTicksPerNanosecond * 1000 * 1000 * 1000 / N)
```

<a id="sym-2033504"></a>

## absl::time_internal::FromInt64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1460 · function

```
Duration absl::time_internal::FromInt64(int64_t v,std::ratio<60>)
```

AST · строки 1460–1465

```
1461 Возвращает (v <= (std::numeric_limits<int64_t>::max)() / 60 && v >= (std::numeric_limits<int64_t>::min)() / 60) ? MakeDuration(v * 60) : v > 0 ? InfiniteDuration() : -InfiniteDuration()
```

<a id="sym-2033505"></a>

## absl::time_internal::FromInt64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1466 · function

```
Duration absl::time_internal::FromInt64(int64_t v,std::ratio<3600>)
```

AST · строки 1466–1471

```
1467 Возвращает (v <= (std::numeric_limits<int64_t>::max)() / 3600 && v >= (std::numeric_limits<int64_t>::min)() / 3600) ? MakeDuration(v * 3600) : v > 0 ? InfiniteDuration() : -InfiniteDuration()
```

<a id="sym-2033506"></a>

## absl::time_internal::IsValidRep64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1476 · function

```
decltype(int64_t{std::declval<T>()} ==0) absl::time_internal::IsValidRep64(int)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1476–1478

```
1477 Возвращает true
```

<a id="sym-2033507"></a>

## absl::time_internal::IsValidRep64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1480 · function

```
bool absl::time_internal::IsValidRep64(char)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1480–1482

```
1481 Возвращает false
```

<a id="sym-2033508"></a>

## absl::time_internal::FromChrono

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1486 · function

```
Duration absl::time_internal::FromChrono(const std::chrono::duration<Rep,Period> & d)
```

AST · строки 1486–1489

```
1487 Операция — static_assert(IsValidRep64<Rep>(0), "duration::rep is invalid");
1488 Возвращает FromInt64(int64_t{d.count()}, Period{})
```

<a id="sym-2033509"></a>

## absl::time_internal::ToInt64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1492 · function

```
int64_t absl::time_internal::ToInt64(Duration d,Ratio)
```

Возвращает результат ToInt64Seconds с аргументами d * Ratio::den / Ratio::num. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1492–1496

```
1495 Возвращает ToInt64Seconds(d * Ratio::den / Ratio::num)
```

<a id="sym-2033510"></a>

## absl::time_internal::ToInt64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1498 · function

```
int64_t absl::time_internal::ToInt64(Duration d,std::nano)
```

Возвращает результат ToInt64Nanoseconds с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1498–1500

```
1499 Возвращает ToInt64Nanoseconds(d)
```

<a id="sym-2033511"></a>

## absl::time_internal::ToInt64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1501 · function

```
int64_t absl::time_internal::ToInt64(Duration d,std::micro)
```

Возвращает результат ToInt64Microseconds с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1501–1503

```
1502 Возвращает ToInt64Microseconds(d)
```

<a id="sym-2033512"></a>

## absl::time_internal::ToInt64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1504 · function

```
int64_t absl::time_internal::ToInt64(Duration d,std::milli)
```

Возвращает результат ToInt64Milliseconds с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1504–1506

```
1505 Возвращает ToInt64Milliseconds(d)
```

<a id="sym-2033513"></a>

## absl::time_internal::ToInt64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1507 · function

```
int64_t absl::time_internal::ToInt64(Duration d,std::ratio<1>)
```

Возвращает результат ToInt64Seconds с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1507–1509

```
1508 Возвращает ToInt64Seconds(d)
```

<a id="sym-2033514"></a>

## absl::time_internal::ToInt64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1510 · function

```
int64_t absl::time_internal::ToInt64(Duration d,std::ratio<60>)
```

Возвращает результат ToInt64Minutes с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1510–1512

```
1511 Возвращает ToInt64Minutes(d)
```

<a id="sym-2033515"></a>

## absl::time_internal::ToInt64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1513 · function

```
int64_t absl::time_internal::ToInt64(Duration d,std::ratio<3600>)
```

Возвращает результат ToInt64Hours с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1513–1515

```
1514 Возвращает ToInt64Hours(d)
```

<a id="sym-2033516"></a>

## absl::time_internal::ToChronoDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1519 · function

```
T absl::time_internal::ToChronoDuration(Duration d)
```

AST · строки 1519–1529

```
1520 Операция — using Rep = typename T::rep;
1521 Операция — using Period = typename T::period;
1522 Операция — static_assert(IsValidRep64<Rep>(0), "duration::rep is invalid");
1523 Если (time_internal::IsInfiniteDuration(d))
1524   Возвращает d < ZeroDuration() ? (T::min)() : (T::max)()
1525 Объявляет — const auto v = ToInt64(d, Period{});
1526 Если (v > (std::numeric_limits<Rep>::max)())
1526   Возвращает (T::max)()
1527 Если (v < (std::numeric_limits<Rep>::min)())
1527   Возвращает (T::min)()
1528 Возвращает T{v}
```

<a id="sym-2033517"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1533 · function

```
bool absl::operator <(Duration lhs,Duration rhs)
```

AST · строки 1533–1540

```
1534 Возвращает time_internal::GetRepHi(lhs) != time_internal::GetRepHi(rhs) ? time_internal::GetRepHi(lhs) < time_internal::GetRepHi(rhs) : time_internal::GetRepHi(lhs) == (std::numeric_limits<int64_t>::min)() ? time_internal::GetRepLo(lhs) + 1 < time_internal::GetRepLo(rhs) + 1 : time_internal::GetRepLo(lhs) < time_internal::GetRepLo(rhs)
```

<a id="sym-2033518"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1542 · function

```
bool absl::operator ==(Duration lhs,Duration rhs)
```

AST · строки 1542–1545

```
1543 Возвращает time_internal::GetRepHi(lhs) == time_internal::GetRepHi(rhs) && time_internal::GetRepLo(lhs) == time_internal::GetRepLo(rhs)
```

<a id="sym-2033519"></a>

## absl::operator -

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1547 · function

```
Duration absl::operator -(Duration d)
```

AST · строки 1547–1571

```
1559 Возвращает time_internal::GetRepLo(d) == 0 ? time_internal::GetRepHi(d) == (std::numeric_limits<int64_t>::min)() ? InfiniteDuration() : time_internal::MakeDuration(-time_internal::GetRepHi(d)) : time_internal::IsInfiniteDuration(d) ? time_internal::OppositeInfinity(d) : time_internal::MakeDuration( time_internal::NegateAndSubtractOne( time_internal::GetRepHi(d)), time_internal::kTicksPerSecond - time_internal::GetRepLo(d))
```

<a id="sym-2033520"></a>

## absl::InfiniteDuration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1573 · function

```
Duration absl::InfiniteDuration()
```

AST · строки 1573–1576

```
1574 Возвращает time_internal::MakeDuration((std::numeric_limits<int64_t>::max)(), ~uint32_t{0})
```

<a id="sym-2033521"></a>

## absl::FromChrono

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1578 · function

```
Duration absl::FromChrono(const std::chrono::nanoseconds & d)
```

Возвращает результат time_internal::FromChrono с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1578–1580

```
1579 Возвращает time_internal::FromChrono(d)
```

<a id="sym-2033522"></a>

## absl::FromChrono

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1581 · function

```
Duration absl::FromChrono(const std::chrono::microseconds & d)
```

Возвращает результат time_internal::FromChrono с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1581–1583

```
1582 Возвращает time_internal::FromChrono(d)
```

<a id="sym-2033523"></a>

## absl::FromChrono

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1584 · function

```
Duration absl::FromChrono(const std::chrono::milliseconds & d)
```

Возвращает результат time_internal::FromChrono с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1584–1586

```
1585 Возвращает time_internal::FromChrono(d)
```

<a id="sym-2033524"></a>

## absl::FromChrono

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1587 · function

```
Duration absl::FromChrono(const std::chrono::seconds & d)
```

Возвращает результат time_internal::FromChrono с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1587–1589

```
1588 Возвращает time_internal::FromChrono(d)
```

<a id="sym-2033525"></a>

## absl::FromChrono

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1590 · function

```
Duration absl::FromChrono(const std::chrono::minutes & d)
```

Возвращает результат time_internal::FromChrono с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1590–1592

```
1591 Возвращает time_internal::FromChrono(d)
```

<a id="sym-2033526"></a>

## absl::FromChrono

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1593 · function

```
Duration absl::FromChrono(const std::chrono::hours & d)
```

Возвращает результат time_internal::FromChrono с аргументами d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1593–1595

```
1594 Возвращает time_internal::FromChrono(d)
```

<a id="sym-2033527"></a>

## absl::FromUnixNanos

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1597 · function

```
Time absl::FromUnixNanos(int64_t ns)
```

AST · строки 1597–1599

```
1598 Возвращает time_internal::FromUnixDuration(Nanoseconds(ns))
```

<a id="sym-2033528"></a>

## absl::FromUnixMicros

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1601 · function

```
Time absl::FromUnixMicros(int64_t us)
```

AST · строки 1601–1603

```
1602 Возвращает time_internal::FromUnixDuration(Microseconds(us))
```

<a id="sym-2033529"></a>

## absl::FromUnixMillis

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1605 · function

```
Time absl::FromUnixMillis(int64_t ms)
```

AST · строки 1605–1607

```
1606 Возвращает time_internal::FromUnixDuration(Milliseconds(ms))
```

<a id="sym-2033530"></a>

## absl::FromUnixSeconds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1609 · function

```
Time absl::FromUnixSeconds(int64_t s)
```

AST · строки 1609–1611

```
1610 Возвращает time_internal::FromUnixDuration(Seconds(s))
```

<a id="sym-2033531"></a>

## absl::FromTimeT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/time/time.h, строка 1613 · function

```
Time absl::FromTimeT(time_t t)
```

AST · строки 1613–1615

```
1614 Возвращает time_internal::FromUnixDuration(Seconds(t))
```

<a id="sym-2033532"></a>

## absl::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 96 · prototype

```
void absl::swap(any & x,any & y)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033567)

Комментарий исходника

```
swap()

Swaps two `absl::any` values. Equivalent to `x.swap(y) where `x` and `y` are
`absl::any` types.
```

<a id="sym-2033533"></a>

## absl::make_any

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 102 · prototype

```
any absl::make_any(Args &&...args)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033568)

Комментарий исходника

```
make_any()

Constructs an `absl::any` of type `T` with the given arguments.
```

<a id="sym-2033534"></a>

## absl::make_any

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 107 · prototype

```
any absl::make_any(std::initializer_list<U> il,Args &&...args)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033569)

Комментарий исходника

```
Overload of `absl::make_any()` for constructing an `absl::any` type from an
initializer list.
```

<a id="sym-2033535"></a>

## absl::any_cast

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 123 · prototype

```
ValueType absl::any_cast(const any & operand)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033570)

Комментарий исходника

```
any_cast()

Statically casts the value of a `const absl::any` type to the given type.
This function will throw `absl::bad_any_cast` if the stored value type of the
`absl::any` does not match the cast.

`any_cast()` can also be used to get a reference to the internal storage iff
a reference type is passed as its `ValueType`:

Example:

absl::any my_any = std::vector<int>();
absl::any_cast<std::vector<int>&>(my_any).push_back(42);
```

<a id="sym-2033536"></a>

## absl::any_cast

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 130 · prototype

```
ValueType absl::any_cast(any & operand)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033571)

Комментарий исходника

```
Overload of `any_cast()` to statically cast the value of a non-const
`absl::any` type to the given type. This function will throw
`absl::bad_any_cast` if the stored value type of the `absl::any` does not
match the cast.
```

<a id="sym-2033537"></a>

## absl::any_cast

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 136 · prototype

```
ValueType absl::any_cast(any && operand)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033572)

Комментарий исходника

```
Overload of `any_cast()` to statically cast the rvalue of an `absl::any`
type. This function will throw `absl::bad_any_cast` if the stored value type
of the `absl::any` does not match the cast.
```

<a id="sym-2033538"></a>

## absl::any_cast

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 142 · prototype

```
const ValueType * absl::any_cast(const any * operand)
```

Комментарий исходника

```
Overload of `any_cast()` to statically cast the value of a const pointer
`absl::any` type to the given pointer type, or `nullptr` if the stored value
type of the `absl::any` does not match the cast.
```

<a id="sym-2033539"></a>

## absl::any_cast

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 148 · prototype

```
ValueType * absl::any_cast(any * operand)
```

Комментарий исходника

```
Overload of `any_cast()` to statically cast the value of a pointer
`absl::any` type to the given pointer type, or `nullptr` if the stored value
type of the `absl::any` does not match the cast.
```

<a id="sym-2033540"></a>

## absl::any::any

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 199 · prototype

```
absl::any::any()
```

Комментарий исходника

```
Constructs an empty `absl::any` object (`any::has_value()` will return
`false`).
```

<a id="sym-2033541"></a>

## absl::any::any

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 204 · function

```
absl::any::any(const any & other)
```

AST · строки 204–206

```
205 Инициализирует — : obj_(other.has_value() ? other.obj_->Clone() : std::unique_ptr<ObjInterface>())
206 Пустое тело функции.
```

<a id="sym-2033542"></a>

## absl::any::any

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 211 · prototype

```
absl::any::any(any && other)
```

Явное объявление · строки 211–211

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033543"></a>

## absl::any::any

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 223 · function

```
absl::any::any(T && value)
```

AST · строки 223–223

```
223 Инициализирует — : obj_(new Obj<VT>(in_place, std::forward<T>(value)))
223 Пустое тело функции.
```

<a id="sym-2033544"></a>

## absl::any::any

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 231 · function

```
absl::any::any(in_place_type_t<T>,Args &&...args)
```

AST · строки 231–232

```
232 Инициализирует — : obj_(new Obj<VT>(in_place, std::forward<Args>(args)...))
232 Пустое тело функции.
```

<a id="sym-2033545"></a>

## absl::any::any

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 244 · function

```
absl::any::any(in_place_type_t<T>,std::initializer_list<U> ilist,Args &&...args)
```

AST · строки 244–246

```
246 Инициализирует — : obj_(new Obj<VT>(in_place, ilist, std::forward<Args>(args)...))
246 Пустое тело функции.
```

<a id="sym-2033546"></a>

## absl::any::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 252 · function

```
any & absl::any::operator =(const any & rhs)
```

Границы Ctags · строки 252–255

```
253 Вызывает any(rhs).swap(*this)
254 Возвращает *this
```

<a id="sym-2033547"></a>

## absl::any::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 259 · function

```
any & absl::any::operator =(any && rhs)
```

Границы Ctags · строки 259–262

```
260 Вызывает any(std::move(rhs)).swap(*this)
261 Возвращает *this
```

<a id="sym-2033548"></a>

## absl::any::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 269 · function

```
any & absl::any::operator =(T && rhs)
```

Границы Ctags · строки 269–273

```
270 Объявляет — any tmp(in_place_type_t<VT>(), std::forward<T>(rhs));
271 Вызывает tmp.swap(*this)
272 Возвращает *this
```

<a id="sym-2033549"></a>

## absl::any::emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 291 · function

```
VT & absl::any::emplace(Args &&...args)
```

Границы Ctags · строки 291–297

```
292 Вызывает reset()
293 Объявляет — Obj<VT>* const object_ptr = new Obj<VT>(in_place, std::forward<Args>(args)...);
295 Записывает в obj_ значение std::unique_ptr<ObjInterface>(object_ptr)
296 Возвращает object_ptr->value
```

<a id="sym-2033550"></a>

## absl::any::emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 315 · function

```
VT & absl::any::emplace(std::initializer_list<U> ilist,Args &&...args)
```

Границы Ctags · строки 315–321

```
316 Вызывает reset()
317 Объявляет — Obj<VT>* const object_ptr = new Obj<VT>(in_place, ilist, std::forward<Args>(args)...);
319 Записывает в obj_ значение std::unique_ptr<ObjInterface>(object_ptr)
320 Возвращает object_ptr->value
```

<a id="sym-2033551"></a>

## absl::any::reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 327 · function

```
void absl::any::reset()
```

Выполняет присваивание obj_ из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 327–327

```
327 Записывает в obj_ значение nullptr
```

<a id="sym-2033552"></a>

## absl::any::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 332 · function

```
void absl::any::swap(any & other)
```

Передаёт управление obj_.swap с аргументами other.obj_. Сам вызов записан как отдельная инструкция.

AST · строки 332–332

```
332 Вызывает obj_.swap(other.obj_)
```

<a id="sym-2033553"></a>

## absl::any::has_value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 340 · function

```
bool absl::any::has_value() const
```

Результат определяет оператор != для левого операнда obj_ и правого операнда nullptr.

AST · строки 340–340

```
340 Возвращает obj_ != nullptr
```

<a id="sym-2033554"></a>

## absl::any::type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 345 · function

```
const std::type_info & absl::any::type() const
```

Границы Ctags с фрагментами · строки 345–351

```
346 Если (has_value())
347   Возвращает obj_->Type()
350 Возвращает typeid(void)
```

<a id="sym-2033555"></a>

## absl::any::ObjInterface::~ObjInterface

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 358 · prototype

```
absl::any::ObjInterface::~ObjInterface()
```

Явное объявление · строки 358–358

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033556"></a>

## absl::any::ObjInterface::Clone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 359 · prototype

```
std::unique_ptr<ObjInterface> absl::any::ObjInterface::Clone() const
```

Явное объявление · строки 359–359

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2033557"></a>

## absl::any::ObjInterface::ObjTypeId

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 360 · prototype

```
const void * absl::any::ObjInterface::ObjTypeId() const
```

Явное объявление · строки 360–360

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2033558"></a>

## absl::any::ObjInterface::Type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 362 · prototype

```
const std::type_info & absl::any::ObjInterface::Type() const
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2033559"></a>

## absl::any::Obj::Obj

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 371 · function

```
absl::any::Obj::Obj(in_place_t,Args &&...args)
```

AST · строки 371–372

```
372 Инициализирует — : value(std::forward<Args>(args)...)
372 Пустое тело функции.
```

<a id="sym-2033560"></a>

## absl::any::Obj::Clone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 374 · function

```
std::unique_ptr<ObjInterface> absl::any::Obj::Clone() const
```

AST · строки 374–376

```
375 Возвращает std::unique_ptr<ObjInterface>(new Obj(in_place, value))
```

<a id="sym-2033561"></a>

## absl::any::Obj::ObjTypeId

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 378 · function

```
const void * absl::any::Obj::ObjTypeId() const
```

AST · строки 378–378

```
378 Возвращает IdForType<T>()
```

<a id="sym-2033562"></a>

## absl::any::Obj::Type

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 381 · function

```
const std::type_info & absl::any::Obj::Type() const
```

Возвращает результат typeid с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 381–381

```
381 Возвращает typeid(T)
```

<a id="sym-2033563"></a>

## absl::any::CloneObj

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 387 · function

```
std::unique_ptr<ObjInterface> absl::any::CloneObj() const
```

AST · строки 387–390

```
388 Если (!obj_)
388   Возвращает nullptr
389 Возвращает obj_->Clone()
```

<a id="sym-2033564"></a>

## absl::any::IdForType

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 393 · function

```
const void * absl::any::IdForType()
```

AST · строки 393–399

```
395 Операция — using NormalizedType = typename std::remove_cv<typename std::remove_reference<T>::type>::type;
398 Возвращает base_internal::FastTypeId<NormalizedType>()
```

<a id="sym-2033565"></a>

## absl::any::GetObjTypeId

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 401 · function

```
const void * absl::any::GetObjTypeId() const
```

AST · строки 401–403

```
402 Возвращает obj_ ? obj_->ObjTypeId() : base_internal::FastTypeId<void>()
```

<a id="sym-2033566"></a>

## absl::any::any

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 430 · prototype

```
absl::any::any()
```

Явное объявление · строки 430–430

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033567"></a>

## absl::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 438 · function

```
void absl::swap(any & x,any & y)
```

Передаёт управление x.swap с аргументами y. Сам вызов записан как отдельная инструкция.

AST · строки 438–438

```
438 Вызывает x.swap(y)
```

<a id="sym-2033568"></a>

## absl::make_any

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 442 · function

```
any absl::make_any(Args &&...args)
```

AST · строки 442–444

```
443 Возвращает any(in_place_type_t<T>(), std::forward<Args>(args)...)
```

<a id="sym-2033569"></a>

## absl::make_any

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 448 · function

```
any absl::make_any(std::initializer_list<U> il,Args &&...args)
```

AST · строки 448–450

```
449 Возвращает any(in_place_type_t<T>(), il, std::forward<Args>(args)...)
```

<a id="sym-2033570"></a>

## absl::any_cast

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 454 · function

```
ValueType absl::any_cast(const any & operand)
```

AST · строки 454–464

```
455 Операция — using U = typename std::remove_cv< typename std::remove_reference<ValueType>::type>::type;
457 Операция — static_assert(std::is_constructible<ValueType, const U&>::value, "Invalid ValueType");
459 Объявляет — auto* const result = (any_cast<U>)(&operand);
460 Если (result == nullptr)
461   Вызывает any_internal::ThrowBadAnyCast()
463 Возвращает static_cast<ValueType>(*result)
```

<a id="sym-2033571"></a>

## absl::any_cast

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 468 · function

```
ValueType absl::any_cast(any & operand)
```

AST · строки 468–478

```
469 Операция — using U = typename std::remove_cv< typename std::remove_reference<ValueType>::type>::type;
471 Операция — static_assert(std::is_constructible<ValueType, U&>::value, "Invalid ValueType");
473 Объявляет — auto* result = (any_cast<U>)(&operand);
474 Если (result == nullptr)
475   Вызывает any_internal::ThrowBadAnyCast()
477 Возвращает static_cast<ValueType>(*result)
```

<a id="sym-2033572"></a>

## absl::any_cast

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 482 · function

```
ValueType absl::any_cast(any && operand)
```

AST · строки 482–488

```
483 Операция — using U = typename std::remove_cv< typename std::remove_reference<ValueType>::type>::type;
485 Операция — static_assert(std::is_constructible<ValueType, U>::value, "Invalid ValueType");
487 Возвращает static_cast<ValueType>(std::move((any_cast<U&>)(operand)))
```

<a id="sym-2033573"></a>

## absl::any_cast

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 492 · function

```
const T * absl::any_cast(const any * operand)
```

AST · строки 492–499

```
493 Операция — using U = typename std::remove_cv<typename std::remove_reference<T>::type>::type;
495 Возвращает operand && operand->GetObjTypeId() == any::IdForType<U>() ? std::addressof( static_cast<const any::Obj<U>*>(operand->obj_.get())->value) : nullptr
```

<a id="sym-2033574"></a>

## absl::any_cast

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/any.h, строка 503 · function

```
T * absl::any_cast(any * operand)
```

AST · строки 503–510

```
504 Операция — using U = typename std::remove_cv<typename std::remove_reference<T>::type>::type;
506 Возвращает operand && operand->GetObjTypeId() == any::IdForType<U>() ? std::addressof( static_cast<any::Obj<U>*>(operand->obj_.get())->value) : nullptr
```

<a id="sym-2033575"></a>

## absl::bad_any_cast::what

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/bad_any_cast.h, строка 62 · prototype

```
const char * absl::bad_any_cast::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033576"></a>

## absl::any_internal::ThrowBadAnyCast

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/bad_any_cast.h, строка 67 · prototype

```
void absl::any_internal::ThrowBadAnyCast()
```

Реализация для этой записи пока не установлена.

<a id="sym-2033577"></a>

## absl::bad_optional_access::bad_optional_access

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/bad_optional_access.h, строка 62 · prototype

```
absl::bad_optional_access::bad_optional_access()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033578"></a>

## absl::bad_optional_access::what

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/bad_optional_access.h, строка 64 · prototype

```
const char * absl::bad_optional_access::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033579"></a>

## absl::optional_internal::throw_bad_optional_access

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/bad_optional_access.h, строка 70 · prototype

```
ABSL_DLL void absl::optional_internal::throw_bad_optional_access()
```

Комментарий исходника

```
throw delegator
```

<a id="sym-2033580"></a>

## absl::bad_variant_access::bad_variant_access

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/bad_variant_access.h, строка 66 · prototype

```
absl::bad_variant_access::bad_variant_access()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033581"></a>

## absl::bad_variant_access::what

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/bad_variant_access.h, строка 68 · prototype

```
const char * absl::bad_variant_access::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2033582"></a>

## absl::variant_internal::ThrowBadVariantAccess

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/bad_variant_access.h, строка 73 · prototype

```
ABSL_DLL void absl::variant_internal::ThrowBadVariantAccess()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 329](symbols-2035.md#sym-2034084) · [строка 930](symbols-2035.md#sym-2034116)

<a id="sym-2033583"></a>

## absl::variant_internal::Rethrow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/bad_variant_access.h, строка 74 · prototype

```
ABSL_DLL void absl::variant_internal::Rethrow()
```

Реализация для этой записи пока не установлена.

<a id="sym-2033584"></a>

## absl::compare_internal::OnlyLiteralZero::OnlyLiteralZero

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 56 · function

```
absl::compare_internal::OnlyLiteralZero::OnlyLiteralZero(NullPtrT)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-2033585"></a>

## absl::compare_internal::OnlyLiteralZero::OnlyLiteralZero

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 69 · prototype

```
absl::compare_internal::OnlyLiteralZero::OnlyLiteralZero(T)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033586"></a>

## absl::compare_internal::weak_equality_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 117 · prototype

```
absl::compare_internal::weak_equality_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(equivalent)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033587"></a>

## absl::compare_internal::weak_equality_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 118 · prototype

```
absl::compare_internal::weak_equality_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(nonequivalent)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033588"></a>

## absl::compare_internal::strong_equality_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 123 · prototype

```
absl::compare_internal::strong_equality_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(equal)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033589"></a>

## absl::compare_internal::strong_equality_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 124 · prototype

```
absl::compare_internal::strong_equality_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(nonequal)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033590"></a>

## absl::compare_internal::strong_equality_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 125 · prototype

```
absl::compare_internal::strong_equality_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(equivalent)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033591"></a>

## absl::compare_internal::strong_equality_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 126 · prototype

```
absl::compare_internal::strong_equality_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(nonequivalent)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033592"></a>

## absl::compare_internal::partial_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 131 · prototype

```
absl::compare_internal::partial_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(less)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033593"></a>

## absl::compare_internal::partial_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 132 · prototype

```
absl::compare_internal::partial_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(equivalent)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033594"></a>

## absl::compare_internal::partial_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 133 · prototype

```
absl::compare_internal::partial_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(greater)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033595"></a>

## absl::compare_internal::partial_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 134 · prototype

```
absl::compare_internal::partial_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(unordered)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033596"></a>

## absl::compare_internal::weak_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 139 · prototype

```
absl::compare_internal::weak_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(less)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033597"></a>

## absl::compare_internal::weak_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 140 · prototype

```
absl::compare_internal::weak_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(equivalent)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033598"></a>

## absl::compare_internal::weak_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 141 · prototype

```
absl::compare_internal::weak_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(greater)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033599"></a>

## absl::compare_internal::strong_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 146 · prototype

```
absl::compare_internal::strong_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(less)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033600"></a>

## absl::compare_internal::strong_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 147 · prototype

```
absl::compare_internal::strong_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(equal)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033601"></a>

## absl::compare_internal::strong_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 148 · prototype

```
absl::compare_internal::strong_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(equivalent)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033602"></a>

## absl::compare_internal::strong_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 149 · prototype

```
absl::compare_internal::strong_ordering_base::ABSL_COMPARE_INLINE_BASECLASS_DECL(greater)
```

[Одноимённые определения макроса](macros.md#macro-2)

<a id="sym-2033603"></a>

## absl::weak_equality::weak_equality

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 156 · function

```
absl::weak_equality::weak_equality(compare_internal::eq v)
```

AST · строки 156–157

```
157 Инициализирует — : value_(static_cast<compare_internal::value_type>(v))
157 Пустое тело функции.
```

<a id="sym-2033604"></a>

## absl::weak_equality::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 161 · prototype

```
absl::weak_equality::ABSL_COMPARE_INLINE_SUBCLASS_DECL(weak_equality,equivalent)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033605"></a>

## absl::weak_equality::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 162 · prototype

```
absl::weak_equality::ABSL_COMPARE_INLINE_SUBCLASS_DECL(weak_equality,nonequivalent)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033606"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 165 · function

```
bool absl::operator ==(weak_equality v,compare_internal::OnlyLiteralZero<>)
```

Результат определяет оператор == для левого операнда v.value_ и правого операнда 0.

AST · строки 165–168

```
167 Возвращает v.value_ == 0
```

<a id="sym-2033607"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 169 · function

```
bool absl::operator !=(weak_equality v,compare_internal::OnlyLiteralZero<>)
```

Результат определяет оператор != для левого операнда v.value_ и правого операнда 0.

AST · строки 169–172

```
171 Возвращает v.value_ != 0
```

<a id="sym-2033608"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 173 · function

```
bool absl::operator ==(compare_internal::OnlyLiteralZero<>,weak_equality v)
```

Результат определяет оператор == для левого операнда 0 и правого операнда v.value_.

AST · строки 173–176

```
175 Возвращает 0 == v.value_
```

<a id="sym-2033609"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 177 · function

```
bool absl::operator !=(compare_internal::OnlyLiteralZero<>,weak_equality v)
```

Результат определяет оператор != для левого операнда 0 и правого операнда v.value_.

AST · строки 177–180

```
179 Возвращает 0 != v.value_
```

<a id="sym-2033610"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 181 · function

```
bool absl::operator ==(weak_equality v1,weak_equality v2)
```

Результат определяет оператор == для левого операнда v1.value_ и правого операнда v2.value_.

AST · строки 181–184

```
183 Возвращает v1.value_ == v2.value_
```

<a id="sym-2033611"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 185 · function

```
bool absl::operator !=(weak_equality v1,weak_equality v2)
```

Результат определяет оператор != для левого операнда v1.value_ и правого операнда v2.value_.

AST · строки 185–188

```
187 Возвращает v1.value_ != v2.value_
```

<a id="sym-2033612"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 193 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(weak_equality,equivalent,compare_internal::eq::equivalent)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033613"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 195 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(weak_equality,nonequivalent,compare_internal::eq::nonequivalent)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033614"></a>

## absl::strong_equality::strong_equality

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 200 · function

```
absl::strong_equality::strong_equality(compare_internal::eq v)
```

AST · строки 200–201

```
201 Инициализирует — : value_(static_cast<compare_internal::value_type>(v))
201 Пустое тело функции.
```

<a id="sym-2033615"></a>

## absl::strong_equality::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 205 · prototype

```
absl::strong_equality::ABSL_COMPARE_INLINE_SUBCLASS_DECL(strong_equality,equal)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033616"></a>

## absl::strong_equality::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 206 · prototype

```
absl::strong_equality::ABSL_COMPARE_INLINE_SUBCLASS_DECL(strong_equality,nonequal)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033617"></a>

## absl::strong_equality::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 207 · prototype

```
absl::strong_equality::ABSL_COMPARE_INLINE_SUBCLASS_DECL(strong_equality,equivalent)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033618"></a>

## absl::strong_equality::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 208 · prototype

```
absl::strong_equality::ABSL_COMPARE_INLINE_SUBCLASS_DECL(strong_equality,nonequivalent)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033619"></a>

## absl::strong_equality::operator weak_equality

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 211 · function

```
absl::strong_equality::operator weak_equality() const
```

Границы Ctags · строки 211–214

```
212 Возвращает value_ == 0 ? weak_equality::equivalent : weak_equality::nonequivalent
```

<a id="sym-2033620"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 216 · function

```
bool absl::operator ==(strong_equality v,compare_internal::OnlyLiteralZero<>)
```

Результат определяет оператор == для левого операнда v.value_ и правого операнда 0.

AST · строки 216–219

```
218 Возвращает v.value_ == 0
```

<a id="sym-2033621"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 220 · function

```
bool absl::operator !=(strong_equality v,compare_internal::OnlyLiteralZero<>)
```

Результат определяет оператор != для левого операнда v.value_ и правого операнда 0.

AST · строки 220–223

```
222 Возвращает v.value_ != 0
```

<a id="sym-2033622"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 224 · function

```
bool absl::operator ==(compare_internal::OnlyLiteralZero<>,strong_equality v)
```

Результат определяет оператор == для левого операнда 0 и правого операнда v.value_.

AST · строки 224–227

```
226 Возвращает 0 == v.value_
```

<a id="sym-2033623"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 228 · function

```
bool absl::operator !=(compare_internal::OnlyLiteralZero<>,strong_equality v)
```

Результат определяет оператор != для левого операнда 0 и правого операнда v.value_.

AST · строки 228–231

```
230 Возвращает 0 != v.value_
```

<a id="sym-2033624"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 232 · function

```
bool absl::operator ==(strong_equality v1,strong_equality v2)
```

Результат определяет оператор == для левого операнда v1.value_ и правого операнда v2.value_.

AST · строки 232–235

```
234 Возвращает v1.value_ == v2.value_
```

<a id="sym-2033625"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 236 · function

```
bool absl::operator !=(strong_equality v1,strong_equality v2)
```

Результат определяет оператор != для левого операнда v1.value_ и правого операнда v2.value_.

AST · строки 236–239

```
238 Возвращает v1.value_ != v2.value_
```

<a id="sym-2033626"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 244 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(strong_equality,equal,compare_internal::eq::equal)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033627"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 245 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(strong_equality,nonequal,compare_internal::eq::nonequal)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033628"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 247 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(strong_equality,equivalent,compare_internal::eq::equivalent)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033629"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 249 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(strong_equality,nonequivalent,compare_internal::eq::nonequivalent)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033630"></a>

## absl::partial_ordering::partial_ordering

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 254 · function

```
absl::partial_ordering::partial_ordering(compare_internal::eq v)
```

AST · строки 254–255

```
255 Инициализирует — : value_(static_cast<compare_internal::value_type>(v))
255 Пустое тело функции.
```

<a id="sym-2033631"></a>

## absl::partial_ordering::partial_ordering

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 256 · function

```
absl::partial_ordering::partial_ordering(compare_internal::ord v)
```

AST · строки 256–257

```
257 Инициализирует — : value_(static_cast<compare_internal::value_type>(v))
257 Пустое тело функции.
```

<a id="sym-2033632"></a>

## absl::partial_ordering::partial_ordering

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 258 · function

```
absl::partial_ordering::partial_ordering(compare_internal::ncmp v)
```

AST · строки 258–259

```
259 Инициализирует — : value_(static_cast<compare_internal::value_type>(v))
259 Пустое тело функции.
```

<a id="sym-2033633"></a>

## absl::partial_ordering::is_ordered

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 262 · function

```
bool absl::partial_ordering::is_ordered() const
```

AST · строки 262–265

```
263 Возвращает value_ != compare_internal::value_type(compare_internal::ncmp::unordered)
```

<a id="sym-2033634"></a>

## absl::partial_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 268 · prototype

```
absl::partial_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL(partial_ordering,less)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033635"></a>

## absl::partial_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 269 · prototype

```
absl::partial_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL(partial_ordering,equivalent)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033636"></a>

## absl::partial_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 270 · prototype

```
absl::partial_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL(partial_ordering,greater)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033637"></a>

## absl::partial_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 271 · prototype

```
absl::partial_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL(partial_ordering,unordered)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033638"></a>

## absl::partial_ordering::operator weak_equality

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 274 · function

```
absl::partial_ordering::operator weak_equality() const
```

Границы Ctags · строки 274–277

```
275 Возвращает value_ == 0 ? weak_equality::equivalent : weak_equality::nonequivalent
```

<a id="sym-2033639"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 279 · function

```
bool absl::operator ==(partial_ordering v,compare_internal::OnlyLiteralZero<>)
```

AST · строки 279–282

```
281 Возвращает v.is_ordered() && v.value_ == 0
```

<a id="sym-2033640"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 283 · function

```
bool absl::operator !=(partial_ordering v,compare_internal::OnlyLiteralZero<>)
```

AST · строки 283–286

```
285 Возвращает !v.is_ordered() || v.value_ != 0
```

<a id="sym-2033641"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 287 · function

```
bool absl::operator <(partial_ordering v,compare_internal::OnlyLiteralZero<>)
```

AST · строки 287–290

```
289 Возвращает v.is_ordered() && v.value_ < 0
```

<a id="sym-2033642"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 291 · function

```
bool absl::operator <=(partial_ordering v,compare_internal::OnlyLiteralZero<>)
```

AST · строки 291–294

```
293 Возвращает v.is_ordered() && v.value_ <= 0
```

<a id="sym-2033643"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 295 · function

```
bool absl::operator >(partial_ordering v,compare_internal::OnlyLiteralZero<>)
```

AST · строки 295–298

```
297 Возвращает v.is_ordered() && v.value_ > 0
```

<a id="sym-2033644"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 299 · function

```
bool absl::operator >=(partial_ordering v,compare_internal::OnlyLiteralZero<>)
```

AST · строки 299–302

```
301 Возвращает v.is_ordered() && v.value_ >= 0
```

<a id="sym-2033645"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 303 · function

```
bool absl::operator ==(compare_internal::OnlyLiteralZero<>,partial_ordering v)
```

AST · строки 303–306

```
305 Возвращает v.is_ordered() && 0 == v.value_
```

<a id="sym-2033646"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 307 · function

```
bool absl::operator !=(compare_internal::OnlyLiteralZero<>,partial_ordering v)
```

AST · строки 307–310

```
309 Возвращает !v.is_ordered() || 0 != v.value_
```

<a id="sym-2033647"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 311 · function

```
bool absl::operator <(compare_internal::OnlyLiteralZero<>,partial_ordering v)
```

AST · строки 311–314

```
313 Возвращает v.is_ordered() && 0 < v.value_
```

<a id="sym-2033648"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 315 · function

```
bool absl::operator <=(compare_internal::OnlyLiteralZero<>,partial_ordering v)
```

AST · строки 315–318

```
317 Возвращает v.is_ordered() && 0 <= v.value_
```

<a id="sym-2033649"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 319 · function

```
bool absl::operator >(compare_internal::OnlyLiteralZero<>,partial_ordering v)
```

AST · строки 319–322

```
321 Возвращает v.is_ordered() && 0 > v.value_
```

<a id="sym-2033650"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 323 · function

```
bool absl::operator >=(compare_internal::OnlyLiteralZero<>,partial_ordering v)
```

AST · строки 323–326

```
325 Возвращает v.is_ordered() && 0 >= v.value_
```

<a id="sym-2033651"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 327 · function

```
bool absl::operator ==(partial_ordering v1,partial_ordering v2)
```

Результат определяет оператор == для левого операнда v1.value_ и правого операнда v2.value_.

AST · строки 327–330

```
329 Возвращает v1.value_ == v2.value_
```

<a id="sym-2033652"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 331 · function

```
bool absl::operator !=(partial_ordering v1,partial_ordering v2)
```

Результат определяет оператор != для левого операнда v1.value_ и правого операнда v2.value_.

AST · строки 331–334

```
333 Возвращает v1.value_ != v2.value_
```

<a id="sym-2033653"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 339 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(partial_ordering,less,compare_internal::ord::less)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033654"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 340 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(partial_ordering,equivalent,compare_internal::eq::equivalent)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033655"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 342 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(partial_ordering,greater,compare_internal::ord::greater)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033656"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 344 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(partial_ordering,unordered,compare_internal::ncmp::unordered)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033657"></a>

## absl::weak_ordering::weak_ordering

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 349 · function

```
absl::weak_ordering::weak_ordering(compare_internal::eq v)
```

AST · строки 349–350

```
350 Инициализирует — : value_(static_cast<compare_internal::value_type>(v))
350 Пустое тело функции.
```

<a id="sym-2033658"></a>

## absl::weak_ordering::weak_ordering

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 351 · function

```
absl::weak_ordering::weak_ordering(compare_internal::ord v)
```

AST · строки 351–352

```
352 Инициализирует — : value_(static_cast<compare_internal::value_type>(v))
352 Пустое тело функции.
```

<a id="sym-2033659"></a>

## absl::weak_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 356 · prototype

```
absl::weak_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL(weak_ordering,less)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033660"></a>

## absl::weak_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 357 · prototype

```
absl::weak_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL(weak_ordering,equivalent)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033661"></a>

## absl::weak_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 358 · prototype

```
absl::weak_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL(weak_ordering,greater)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033662"></a>

## absl::weak_ordering::operator weak_equality

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 361 · function

```
absl::weak_ordering::operator weak_equality() const
```

Границы Ctags · строки 361–364

```
362 Возвращает value_ == 0 ? weak_equality::equivalent : weak_equality::nonequivalent
```

<a id="sym-2033663"></a>

## absl::weak_ordering::operator partial_ordering

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 365 · function

```
absl::weak_ordering::operator partial_ordering() const
```

Границы Ctags · строки 365–369

```
366 Возвращает value_ == 0 ? partial_ordering::equivalent : (value_ < 0 ? partial_ordering::less : partial_ordering::greater)
```

<a id="sym-2033664"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 371 · function

```
bool absl::operator ==(weak_ordering v,compare_internal::OnlyLiteralZero<>)
```

Результат определяет оператор == для левого операнда v.value_ и правого операнда 0.

AST · строки 371–374

```
373 Возвращает v.value_ == 0
```

<a id="sym-2033665"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 375 · function

```
bool absl::operator !=(weak_ordering v,compare_internal::OnlyLiteralZero<>)
```

Результат определяет оператор != для левого операнда v.value_ и правого операнда 0.

AST · строки 375–378

```
377 Возвращает v.value_ != 0
```

<a id="sym-2033666"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 379 · function

```
bool absl::operator <(weak_ordering v,compare_internal::OnlyLiteralZero<>)
```

Результат определяет оператор < для левого операнда v.value_ и правого операнда 0.

AST · строки 379–382

```
381 Возвращает v.value_ < 0
```

<a id="sym-2033667"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 383 · function

```
bool absl::operator <=(weak_ordering v,compare_internal::OnlyLiteralZero<>)
```

Результат определяет оператор <= для левого операнда v.value_ и правого операнда 0.

AST · строки 383–386

```
385 Возвращает v.value_ <= 0
```

<a id="sym-2033668"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 387 · function

```
bool absl::operator >(weak_ordering v,compare_internal::OnlyLiteralZero<>)
```

Результат определяет оператор > для левого операнда v.value_ и правого операнда 0.

AST · строки 387–390

```
389 Возвращает v.value_ > 0
```

<a id="sym-2033669"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 391 · function

```
bool absl::operator >=(weak_ordering v,compare_internal::OnlyLiteralZero<>)
```

Результат определяет оператор >= для левого операнда v.value_ и правого операнда 0.

AST · строки 391–394

```
393 Возвращает v.value_ >= 0
```

<a id="sym-2033670"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 395 · function

```
bool absl::operator ==(compare_internal::OnlyLiteralZero<>,weak_ordering v)
```

Результат определяет оператор == для левого операнда 0 и правого операнда v.value_.

AST · строки 395–398

```
397 Возвращает 0 == v.value_
```

<a id="sym-2033671"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 399 · function

```
bool absl::operator !=(compare_internal::OnlyLiteralZero<>,weak_ordering v)
```

Результат определяет оператор != для левого операнда 0 и правого операнда v.value_.

AST · строки 399–402

```
401 Возвращает 0 != v.value_
```

<a id="sym-2033672"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 403 · function

```
bool absl::operator <(compare_internal::OnlyLiteralZero<>,weak_ordering v)
```

Результат определяет оператор < для левого операнда 0 и правого операнда v.value_.

AST · строки 403–406

```
405 Возвращает 0 < v.value_
```

<a id="sym-2033673"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 407 · function

```
bool absl::operator <=(compare_internal::OnlyLiteralZero<>,weak_ordering v)
```

Результат определяет оператор <= для левого операнда 0 и правого операнда v.value_.

AST · строки 407–410

```
409 Возвращает 0 <= v.value_
```

<a id="sym-2033674"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 411 · function

```
bool absl::operator >(compare_internal::OnlyLiteralZero<>,weak_ordering v)
```

Результат определяет оператор > для левого операнда 0 и правого операнда v.value_.

AST · строки 411–414

```
413 Возвращает 0 > v.value_
```

<a id="sym-2033675"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 415 · function

```
bool absl::operator >=(compare_internal::OnlyLiteralZero<>,weak_ordering v)
```

Результат определяет оператор >= для левого операнда 0 и правого операнда v.value_.

AST · строки 415–418

```
417 Возвращает 0 >= v.value_
```

<a id="sym-2033676"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 419 · function

```
bool absl::operator ==(weak_ordering v1,weak_ordering v2)
```

Результат определяет оператор == для левого операнда v1.value_ и правого операнда v2.value_.

AST · строки 419–422

```
421 Возвращает v1.value_ == v2.value_
```

<a id="sym-2033677"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 423 · function

```
bool absl::operator !=(weak_ordering v1,weak_ordering v2)
```

Результат определяет оператор != для левого операнда v1.value_ и правого операнда v2.value_.

AST · строки 423–426

```
425 Возвращает v1.value_ != v2.value_
```

<a id="sym-2033678"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 431 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(weak_ordering,less,compare_internal::ord::less)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033679"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 432 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(weak_ordering,equivalent,compare_internal::eq::equivalent)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033680"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 434 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(weak_ordering,greater,compare_internal::ord::greater)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033681"></a>

## absl::strong_ordering::strong_ordering

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 439 · function

```
absl::strong_ordering::strong_ordering(compare_internal::eq v)
```

AST · строки 439–440

```
440 Инициализирует — : value_(static_cast<compare_internal::value_type>(v))
440 Пустое тело функции.
```

<a id="sym-2033682"></a>

## absl::strong_ordering::strong_ordering

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 441 · function

```
absl::strong_ordering::strong_ordering(compare_internal::ord v)
```

AST · строки 441–442

```
442 Инициализирует — : value_(static_cast<compare_internal::value_type>(v))
442 Пустое тело функции.
```

<a id="sym-2033683"></a>

## absl::strong_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 446 · prototype

```
absl::strong_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL(strong_ordering,less)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033684"></a>

## absl::strong_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 447 · prototype

```
absl::strong_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL(strong_ordering,equal)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033685"></a>

## absl::strong_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 448 · prototype

```
absl::strong_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL(strong_ordering,equivalent)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033686"></a>

## absl::strong_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 449 · prototype

```
absl::strong_ordering::ABSL_COMPARE_INLINE_SUBCLASS_DECL(strong_ordering,greater)
```

[Одноимённые определения макроса](macros.md#macro-4)

<a id="sym-2033687"></a>

## absl::strong_ordering::operator weak_equality

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 452 · function

```
absl::strong_ordering::operator weak_equality() const
```

Границы Ctags · строки 452–455

```
453 Возвращает value_ == 0 ? weak_equality::equivalent : weak_equality::nonequivalent
```

<a id="sym-2033688"></a>

## absl::strong_ordering::operator strong_equality

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 456 · function

```
absl::strong_ordering::operator strong_equality() const
```

Границы Ctags · строки 456–458

```
457 Возвращает value_ == 0 ? strong_equality::equal : strong_equality::nonequal
```

<a id="sym-2033689"></a>

## absl::strong_ordering::operator partial_ordering

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 459 · function

```
absl::strong_ordering::operator partial_ordering() const
```

Границы Ctags · строки 459–463

```
460 Возвращает value_ == 0 ? partial_ordering::equivalent : (value_ < 0 ? partial_ordering::less : partial_ordering::greater)
```

<a id="sym-2033690"></a>

## absl::strong_ordering::operator weak_ordering

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 464 · function

```
absl::strong_ordering::operator weak_ordering() const
```

Границы Ctags · строки 464–468

```
465 Возвращает value_ == 0 ? weak_ordering::equivalent : (value_ < 0 ? weak_ordering::less : weak_ordering::greater)
```

<a id="sym-2033691"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 470 · function

```
bool absl::operator ==(strong_ordering v,compare_internal::OnlyLiteralZero<>)
```

Результат определяет оператор == для левого операнда v.value_ и правого операнда 0.

AST · строки 470–473

```
472 Возвращает v.value_ == 0
```

<a id="sym-2033692"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 474 · function

```
bool absl::operator !=(strong_ordering v,compare_internal::OnlyLiteralZero<>)
```

Результат определяет оператор != для левого операнда v.value_ и правого операнда 0.

AST · строки 474–477

```
476 Возвращает v.value_ != 0
```

<a id="sym-2033693"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 478 · function

```
bool absl::operator <(strong_ordering v,compare_internal::OnlyLiteralZero<>)
```

Результат определяет оператор < для левого операнда v.value_ и правого операнда 0.

AST · строки 478–481

```
480 Возвращает v.value_ < 0
```

<a id="sym-2033694"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 482 · function

```
bool absl::operator <=(strong_ordering v,compare_internal::OnlyLiteralZero<>)
```

Результат определяет оператор <= для левого операнда v.value_ и правого операнда 0.

AST · строки 482–485

```
484 Возвращает v.value_ <= 0
```

<a id="sym-2033695"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 486 · function

```
bool absl::operator >(strong_ordering v,compare_internal::OnlyLiteralZero<>)
```

Результат определяет оператор > для левого операнда v.value_ и правого операнда 0.

AST · строки 486–489

```
488 Возвращает v.value_ > 0
```

<a id="sym-2033696"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 490 · function

```
bool absl::operator >=(strong_ordering v,compare_internal::OnlyLiteralZero<>)
```

Результат определяет оператор >= для левого операнда v.value_ и правого операнда 0.

AST · строки 490–493

```
492 Возвращает v.value_ >= 0
```

<a id="sym-2033697"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 494 · function

```
bool absl::operator ==(compare_internal::OnlyLiteralZero<>,strong_ordering v)
```

Результат определяет оператор == для левого операнда 0 и правого операнда v.value_.

AST · строки 494–497

```
496 Возвращает 0 == v.value_
```

<a id="sym-2033698"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 498 · function

```
bool absl::operator !=(compare_internal::OnlyLiteralZero<>,strong_ordering v)
```

Результат определяет оператор != для левого операнда 0 и правого операнда v.value_.

AST · строки 498–501

```
500 Возвращает 0 != v.value_
```

<a id="sym-2033699"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 502 · function

```
bool absl::operator <(compare_internal::OnlyLiteralZero<>,strong_ordering v)
```

Результат определяет оператор < для левого операнда 0 и правого операнда v.value_.

AST · строки 502–505

```
504 Возвращает 0 < v.value_
```

<a id="sym-2033700"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 506 · function

```
bool absl::operator <=(compare_internal::OnlyLiteralZero<>,strong_ordering v)
```

Результат определяет оператор <= для левого операнда 0 и правого операнда v.value_.

AST · строки 506–509

```
508 Возвращает 0 <= v.value_
```

<a id="sym-2033701"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 510 · function

```
bool absl::operator >(compare_internal::OnlyLiteralZero<>,strong_ordering v)
```

Результат определяет оператор > для левого операнда 0 и правого операнда v.value_.

AST · строки 510–513

```
512 Возвращает 0 > v.value_
```

<a id="sym-2033702"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 514 · function

```
bool absl::operator >=(compare_internal::OnlyLiteralZero<>,strong_ordering v)
```

Результат определяет оператор >= для левого операнда 0 и правого операнда v.value_.

AST · строки 514–517

```
516 Возвращает 0 >= v.value_
```

<a id="sym-2033703"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 518 · function

```
bool absl::operator ==(strong_ordering v1,strong_ordering v2)
```

Результат определяет оператор == для левого операнда v1.value_ и правого операнда v2.value_.

AST · строки 518–521

```
520 Возвращает v1.value_ == v2.value_
```

<a id="sym-2033704"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 522 · function

```
bool absl::operator !=(strong_ordering v1,strong_ordering v2)
```

Результат определяет оператор != для левого операнда v1.value_ и правого операнда v2.value_.

AST · строки 522–525

```
524 Возвращает v1.value_ != v2.value_
```

<a id="sym-2033705"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 530 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(strong_ordering,less,compare_internal::ord::less)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033706"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 531 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(strong_ordering,equal,compare_internal::eq::equal)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033707"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 532 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(strong_ordering,equivalent,compare_internal::eq::equivalent)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033708"></a>

## absl::ABSL_COMPARE_INLINE_INIT

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 534 · prototype

```
absl::ABSL_COMPARE_INLINE_INIT(strong_ordering,greater,compare_internal::ord::greater)
```

[Одноимённые определения макроса](macros.md#macro-3)

<a id="sym-2033709"></a>

## absl::compare_internal::compare_result_as_less_than

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 549 · function

```
bool absl::compare_internal::compare_result_as_less_than(const Bool r)
```

AST · строки 549–549

```
549 Возвращает r
```

<a id="sym-2033710"></a>

## absl::compare_internal::compare_result_as_less_than

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 550 · function

```
bool absl::compare_internal::compare_result_as_less_than(const absl::weak_ordering r)
```

Результат определяет оператор < для левого операнда r и правого операнда 0.

AST · строки 550–552

```
551 Возвращает r < 0
```

<a id="sym-2033711"></a>

## absl::compare_internal::do_less_than_comparison

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 555 · function

```
bool absl::compare_internal::do_less_than_comparison(const Compare & compare,const K & x,const LK & y)
```

AST · строки 555–558

```
557 Возвращает compare_result_as_less_than(compare(x, y))
```

<a id="sym-2033712"></a>

## absl::compare_internal::compare_result_as_ordering

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 565 · function

```
absl::weak_ordering absl::compare_internal::compare_result_as_ordering(const Int c)
```

AST · строки 565–569

```
566 Возвращает c < 0 ? absl::weak_ordering::less : c == 0 ? absl::weak_ordering::equivalent : absl::weak_ordering::greater
```

<a id="sym-2033713"></a>

## absl::compare_internal::compare_result_as_ordering

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 570 · function

```
absl::weak_ordering absl::compare_internal::compare_result_as_ordering(const absl::weak_ordering c)
```

AST · строки 570–573

```
572 Возвращает c
```

<a id="sym-2033714"></a>

## absl::compare_internal::do_three_way_comparison

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 580 · function

```
absl::weak_ordering absl::compare_internal::do_three_way_comparison(const Compare & compare,const K & x,const LK & y)
```

AST · строки 580–583

```
582 Возвращает compare_result_as_ordering(compare(x, y))
```

<a id="sym-2033715"></a>

## absl::compare_internal::do_three_way_comparison

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/compare.h, строка 589 · function

```
absl::weak_ordering absl::compare_internal::do_three_way_comparison(const Compare & compare,const K & x,const LK & y)
```

AST · строки 589–594

```
591 Возвращает compare(x, y) ? absl::weak_ordering::less : compare(y, x) ? absl::weak_ordering::greater : absl::weak_ordering::equivalent
```

<a id="sym-2033716"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 43 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasTrivialDefaultConstructor,ConformanceProfile<default_constructible::trivial>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033717"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 47 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasNothrowDefaultConstructor,ConformanceProfile<default_constructible::nothrow>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033718"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 51 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasDefaultConstructor,ConformanceProfile<default_constructible::yes>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033719"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 54 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasTrivialMoveConstructor,ConformanceProfile<default_constructible::maybe,move_constructible::trivial>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033720"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 58 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasNothrowMoveConstructor,ConformanceProfile<default_constructible::maybe,move_constructible::nothrow>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033721"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 62 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasMoveConstructor,ConformanceProfile<default_constructible::maybe,move_constructible::yes>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033722"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 66 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasTrivialCopyConstructor,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::trivial>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033723"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 71 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasNothrowCopyConstructor,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::nothrow>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033724"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 76 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasCopyConstructor,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::yes>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033725"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 81 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasTrivialMoveAssign,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::trivial>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033726"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 86 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasNothrowMoveAssign,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::nothrow>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033727"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 91 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasMoveAssign,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::yes>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033728"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 96 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasTrivialCopyAssign,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::trivial>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033729"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 102 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasNothrowCopyAssign,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::nothrow>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033730"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 108 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasCopyAssign,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::yes>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033731"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 114 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasTrivialDestructor,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::trivial>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033732"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 120 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasNothrowDestructor,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::nothrow>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033733"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 126 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasDestructor,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::yes>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033734"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 132 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasNothrowEquality,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::maybe,equality_comparable::nothrow>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033735"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 139 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasEquality,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::maybe,equality_comparable::yes>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033736"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 146 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasNothrowInequality,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::maybe,equality_comparable::maybe,inequality_comparable::nothrow>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033737"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 154 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasInequality,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::maybe,equality_comparable::maybe,inequality_comparable::yes>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033738"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 161 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasNothrowLessThan,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::maybe,equality_comparable::maybe,inequality_comparable::maybe,less_than_comparable::nothrow>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033739"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 169 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasLessThan,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::maybe,equality_comparable::maybe,inequality_comparable::maybe,less_than_comparable::yes>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033740"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 177 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasNothrowLessEqual,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::maybe,equality_comparable::maybe,inequality_comparable::maybe,less_than_comparable::maybe,less_equal_comparable::nothrow>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033741"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 186 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasLessEqual,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::maybe,equality_comparable::maybe,inequality_comparable::maybe,less_than_comparable::maybe,less_equal_comparable::yes>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033742"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 195 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasNothrowGreaterEqual,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::maybe,equality_comparable::maybe,inequality_comparable::maybe,less_than_comparable::maybe,less_equal_comparable::maybe,greater_equal_comparable::nothrow>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033743"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 204 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasGreaterEqual,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::maybe,equality_comparable::maybe,inequality_comparable::maybe,less_than_comparable::maybe,less_equal_comparable::maybe,greater_equal_comparable::yes>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033744"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 213 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasNothrowGreaterThan,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::maybe,equality_comparable::maybe,inequality_comparable::maybe,less_than_comparable::maybe,less_equal_comparable::maybe,greater_equal_comparable::maybe,greater_than_comparable::nothrow>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033745"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 223 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasGreaterThan,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::maybe,equality_comparable::maybe,inequality_comparable::maybe,less_than_comparable::maybe,less_equal_comparable::maybe,greater_equal_comparable::maybe,greater_than_comparable::yes>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033746"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 233 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasNothrowSwap,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::maybe,equality_comparable::maybe,inequality_comparable::maybe,less_than_comparable::maybe,less_equal_comparable::maybe,greater_equal_comparable::maybe,greater_than_comparable::maybe,swappable::nothrow>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033747"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 243 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasSwap,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::maybe,equality_comparable::maybe,inequality_comparable::maybe,less_than_comparable::maybe,less_equal_comparable::maybe,greater_equal_comparable::maybe,greater_than_comparable::maybe,swappable::yes>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033748"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 253 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HasStdHashSpecialization,ConformanceProfile<default_constructible::maybe,move_constructible::maybe,copy_constructible::maybe,move_assignable::maybe,copy_assignable::maybe,destructible::maybe,equality_comparable::maybe,inequality_comparable::maybe,less_than_comparable::maybe,less_equal_comparable::maybe,greater_equal_comparable::maybe,greater_than_comparable::maybe,swappable::maybe,hashable::yes>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033749"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 267 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(Equatable,CombineProfiles<HasEqualityProfile,HasInequalityProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033750"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 270 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(Comparable,CombineProfiles<EquatableProfile,HasLessThanProfile,HasLessEqualProfile,HasGreaterEqualProfile,HasGreaterThanProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033751"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 275 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(NothrowEquatable,CombineProfiles<HasNothrowEqualityProfile,HasNothrowInequalityProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033752"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 279 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(NothrowComparable,CombineProfiles<NothrowEquatableProfile,HasNothrowLessThanProfile,HasNothrowLessEqualProfile,HasNothrowGreaterEqualProfile,HasNothrowGreaterThanProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033753"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 285 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(Value,CombineProfiles<HasNothrowMoveConstructorProfile,HasCopyConstructorProfile,HasNothrowMoveAssignProfile,HasCopyAssignProfile,HasNothrowDestructorProfile,HasNothrowSwapProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033754"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 291 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(EquatableValue,CombineProfiles<EquatableProfile,ValueProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033755"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 294 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(ComparableValue,CombineProfiles<ComparableProfile,ValueProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033756"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 297 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(DefaultConstructibleValue,CombineProfiles<HasDefaultConstructorProfile,ValueProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033757"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 301 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(NothrowMoveConstructible,CombineProfiles<HasNothrowMoveConstructorProfile,HasNothrowDestructorProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033758"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 305 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(EquatableNothrowMoveConstructible,CombineProfiles<EquatableProfile,NothrowMoveConstructibleProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033759"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 309 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(ComparableNothrowMoveConstructible,CombineProfiles<ComparableProfile,NothrowMoveConstructibleProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033760"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 313 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(DefaultConstructibleNothrowMoveConstructible,CombineProfiles<HasDefaultConstructorProfile,NothrowMoveConstructibleProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033761"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 318 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(CopyConstructible,CombineProfiles<HasNothrowMoveConstructorProfile,HasCopyConstructorProfile,HasNothrowDestructorProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033762"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 323 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(EquatableCopyConstructible,CombineProfiles<EquatableProfile,CopyConstructibleProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033763"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 327 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(ComparableCopyConstructible,CombineProfiles<ComparableProfile,CopyConstructibleProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033764"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 331 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(DefaultConstructibleCopyConstructible,CombineProfiles<HasDefaultConstructorProfile,CopyConstructibleProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033765"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 335 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(NothrowMovable,CombineProfiles<HasNothrowMoveConstructorProfile,HasNothrowMoveAssignProfile,HasNothrowDestructorProfile,HasNothrowSwapProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033766"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 341 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(EquatableNothrowMovable,CombineProfiles<EquatableProfile,NothrowMovableProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033767"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 345 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(ComparableNothrowMovable,CombineProfiles<ComparableProfile,NothrowMovableProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033768"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 349 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(DefaultConstructibleNothrowMovable,CombineProfiles<HasDefaultConstructorProfile,NothrowMovableProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033769"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 353 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(TrivialSpecialMemberFunctions,CombineProfiles<HasTrivialDefaultConstructorProfile,HasTrivialMoveConstructorProfile,HasTrivialCopyConstructorProfile,HasTrivialMoveAssignProfile,HasTrivialCopyAssignProfile,HasTrivialDestructorProfile,HasNothrowSwapProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033770"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 361 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(TriviallyComplete,CombineProfiles<TrivialSpecialMemberFunctionsProfile,ComparableProfile,HasStdHashSpecializationProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033771"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 366 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HashableNothrowMoveConstructible,CombineProfiles<HasStdHashSpecializationProfile,NothrowMoveConstructibleProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033772"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 371 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HashableCopyConstructible,CombineProfiles<HasStdHashSpecializationProfile,CopyConstructibleProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033773"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 375 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HashableNothrowMovable,CombineProfiles<HasStdHashSpecializationProfile,NothrowMovableProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033774"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 379 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(HashableValue,CombineProfiles<HasStdHashSpecializationProfile,ValueProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033775"></a>

## absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_aliases.h, строка 383 · prototype

```
absl::types_internal::ABSL_INTERNAL_PROFILE_AND_ARCHETYPE_ALIAS(ComparableHashableValue,CombineProfiles<HashableValueProfile,ComparableProfile>)
```

[Одноимённые определения макроса](macros.md#macro-13)

<a id="sym-2033776"></a>

## absl::types_internal::ArchetypeStateBase::ArchetypeStateBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 94 · function

```
absl::types_internal::ArchetypeStateBase::ArchetypeStateBase()
```

AST · строки 94–97

```
97 Пустое тело функции.
```

<a id="sym-2033777"></a>

## absl::types_internal::ArchetypeStateBase::ArchetypeStateBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 98 · function

```
absl::types_internal::ArchetypeStateBase::ArchetypeStateBase(MakeArchetypeState,ArchetypeState state)
```

AST · строки 98–99

```
99 Инициализирует — : archetype_state(state)
99 Пустое тело функции.
```

<a id="sym-2033778"></a>

## absl::types_internal::ArchetypeStateBase::ArchetypeStateBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 106 · prototype

```
absl::types_internal::ArchetypeStateBase::ArchetypeStateBase()
```

[Разбор связанной реализации](symbols-2034.md#sym-2033776)

<a id="sym-2033779"></a>

## absl::types_internal::ArchetypeStateBase::ArchetypeStateBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 107 · function

```
absl::types_internal::ArchetypeStateBase::ArchetypeStateBase(MakeArchetypeState,ArchetypeState state)
```

AST · строки 107–108

```
108 Инициализирует — : archetype_state(state)
108 Пустое тело функции.
```

<a id="sym-2033780"></a>

## absl::types_internal::ArchetypeStateBase::ArchetypeStateBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 115 · prototype

```
absl::types_internal::ArchetypeStateBase::ArchetypeStateBase()
```

[Разбор связанной реализации](symbols-2034.md#sym-2033776)

<a id="sym-2033781"></a>

## absl::types_internal::ArchetypeStateBase::ArchetypeStateBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 116 · function

```
absl::types_internal::ArchetypeStateBase::ArchetypeStateBase(MakeArchetypeState,ArchetypeState state)
```

AST · строки 116–117

```
117 Инициализирует — : archetype_state(state)
117 Пустое тело функции.
```

<a id="sym-2033782"></a>

## absl::types_internal::ArchetypeMoveConstructor::ArchetypeMoveConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 131 · function

```
absl::types_internal::ArchetypeMoveConstructor::ArchetypeMoveConstructor(MakeArchetypeState,ArchetypeState state)
```

AST · строки 131–134

```
133 Инициализирует — : ArchetypeStateBase<DefaultConstructibleValue>(MakeArchetypeState(), state)
134 Пустое тело функции.
```

<a id="sym-2033783"></a>

## absl::types_internal::ArchetypeMoveConstructor::ArchetypeMoveConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 136 · prototype

```
absl::types_internal::ArchetypeMoveConstructor::ArchetypeMoveConstructor()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033784"></a>

## absl::types_internal::ArchetypeMoveConstructor::ArchetypeMoveConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 137 · function

```
absl::types_internal::ArchetypeMoveConstructor::ArchetypeMoveConstructor(ArchetypeMoveConstructor && other)
```

AST · строки 137–140

```
139 Инициализирует — : ArchetypeStateBase<DefaultConstructibleValue>(MakeArchetypeState(), other.archetype_state)
140 Пустое тело функции.
```

<a id="sym-2033785"></a>

## absl::types_internal::ArchetypeMoveConstructor::ArchetypeMoveConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 141 · prototype

```
absl::types_internal::ArchetypeMoveConstructor::ArchetypeMoveConstructor(const ArchetypeMoveConstructor &)
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033786"></a>

## absl::types_internal::ArchetypeMoveConstructor::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 142 · prototype

```
ArchetypeMoveConstructor & absl::types_internal::ArchetypeMoveConstructor::operator =(ArchetypeMoveConstructor &&)
```

Явное объявление · строки 142–142

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033787"></a>

## absl::types_internal::ArchetypeMoveConstructor::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 143 · prototype

```
ArchetypeMoveConstructor & absl::types_internal::ArchetypeMoveConstructor::operator =(const ArchetypeMoveConstructor &)
```

Явное объявление · строки 143–143

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033788"></a>

## absl::types_internal::ArchetypeMoveConstructor::ArchetypeMoveConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 151 · function

```
absl::types_internal::ArchetypeMoveConstructor::ArchetypeMoveConstructor(MakeArchetypeState,ArchetypeState state)
```

AST · строки 151–154

```
153 Инициализирует — : ArchetypeStateBase<DefaultConstructibleValue>(MakeArchetypeState(), state)
154 Пустое тело функции.
```

<a id="sym-2033789"></a>

## absl::types_internal::ArchetypeMoveConstructor::ArchetypeMoveConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 156 · prototype

```
absl::types_internal::ArchetypeMoveConstructor::ArchetypeMoveConstructor()
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033790"></a>

## absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 169 · function

```
absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor(MakeArchetypeState,ArchetypeState state)
```

AST · строки 169–173

```
171 Инициализирует — : ArchetypeMoveConstructor<DefaultConstructibleValue, MoveConstructibleValue>(MakeArchetypeState(), state)
173 Пустое тело функции.
```

<a id="sym-2033791"></a>

## absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 175 · prototype

```
absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor()
```

Явное объявление · строки 175–175

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033792"></a>

## absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 176 · prototype

```
absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor(ArchetypeCopyConstructor &&)
```

Явное объявление · строки 176–176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033793"></a>

## absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 177 · function

```
absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor(const ArchetypeCopyConstructor & other)
```

AST · строки 177–181

```
179 Инициализирует — : ArchetypeMoveConstructor<DefaultConstructibleValue, MoveConstructibleValue>( MakeArchetypeState(), other.archetype_state)
181 Пустое тело функции.
```

<a id="sym-2033794"></a>

## absl::types_internal::ArchetypeCopyConstructor::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 182 · prototype

```
ArchetypeCopyConstructor & absl::types_internal::ArchetypeCopyConstructor::operator =(ArchetypeCopyConstructor &&)
```

Явное объявление · строки 182–182

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033795"></a>

## absl::types_internal::ArchetypeCopyConstructor::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 183 · prototype

```
ArchetypeCopyConstructor & absl::types_internal::ArchetypeCopyConstructor::operator =(const ArchetypeCopyConstructor &)
```

Явное объявление · строки 183–183

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033796"></a>

## absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 194 · function

```
absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor(MakeArchetypeState,ArchetypeState state)
```

AST · строки 194–198

```
196 Инициализирует — : ArchetypeMoveConstructor<DefaultConstructibleValue, MoveConstructibleValue>(MakeArchetypeState(), state)
198 Пустое тело функции.
```

<a id="sym-2033797"></a>

## absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 200 · prototype

```
absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor()
```

Явное объявление · строки 200–200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033798"></a>

## absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 201 · prototype

```
absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor(ArchetypeCopyConstructor &&)
```

Явное объявление · строки 201–201

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033799"></a>

## absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 202 · prototype

```
absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor(const ArchetypeCopyConstructor &)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033793)

<a id="sym-2033800"></a>

## absl::types_internal::ArchetypeCopyConstructor::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 203 · prototype

```
ArchetypeCopyConstructor & absl::types_internal::ArchetypeCopyConstructor::operator =(ArchetypeCopyConstructor &&)
```

Явное объявление · строки 203–203

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033801"></a>

## absl::types_internal::ArchetypeCopyConstructor::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 204 · prototype

```
ArchetypeCopyConstructor & absl::types_internal::ArchetypeCopyConstructor::operator =(const ArchetypeCopyConstructor &)
```

Явное объявление · строки 204–204

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033802"></a>

## absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 215 · function

```
absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor(MakeArchetypeState,ArchetypeState state)
```

AST · строки 215–219

```
217 Инициализирует — : ArchetypeMoveConstructor<DefaultConstructibleValue, MoveConstructibleValue>(MakeArchetypeState(), state)
219 Пустое тело функции.
```

<a id="sym-2033803"></a>

## absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 221 · prototype

```
absl::types_internal::ArchetypeCopyConstructor::ArchetypeCopyConstructor()
```

Явное объявление · строки 221–221

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033804"></a>

## absl::types_internal::ArchetypeMoveAssign::ArchetypeMoveAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 235 · function

```
absl::types_internal::ArchetypeMoveAssign::ArchetypeMoveAssign(MakeArchetypeState,ArchetypeState state)
```

AST · строки 235–240

```
237 Инициализирует — : ArchetypeCopyConstructor<DefaultConstructibleValue, MoveConstructibleValue, CopyConstructibleValue>(MakeArchetypeState(), state)
240 Пустое тело функции.
```

<a id="sym-2033805"></a>

## absl::types_internal::ArchetypeMoveAssign::ArchetypeMoveAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 242 · prototype

```
absl::types_internal::ArchetypeMoveAssign::ArchetypeMoveAssign()
```

Явное объявление · строки 242–242

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033806"></a>

## absl::types_internal::ArchetypeMoveAssign::ArchetypeMoveAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 243 · prototype

```
absl::types_internal::ArchetypeMoveAssign::ArchetypeMoveAssign(ArchetypeMoveAssign &&)
```

Явное объявление · строки 243–243

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033807"></a>

## absl::types_internal::ArchetypeMoveAssign::ArchetypeMoveAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 244 · prototype

```
absl::types_internal::ArchetypeMoveAssign::ArchetypeMoveAssign(const ArchetypeMoveAssign &)
```

Явное объявление · строки 244–244

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033808"></a>

## absl::types_internal::ArchetypeMoveAssign::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 245 · function

```
ArchetypeMoveAssign & absl::types_internal::ArchetypeMoveAssign::operator =(ArchetypeMoveAssign && other)
```

Границы Ctags · строки 245–249

```
247 Записывает в this->archetype_state значение other.archetype_state
248 Возвращает *this
```

<a id="sym-2033809"></a>

## absl::types_internal::ArchetypeMoveAssign::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 251 · prototype

```
ArchetypeMoveAssign & absl::types_internal::ArchetypeMoveAssign::operator =(const ArchetypeMoveAssign &)
```

Явное объявление · строки 251–251

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033810"></a>

## absl::types_internal::ArchetypeMoveAssign::ArchetypeMoveAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 261 · function

```
absl::types_internal::ArchetypeMoveAssign::ArchetypeMoveAssign(MakeArchetypeState,ArchetypeState state)
```

AST · строки 261–266

```
263 Инициализирует — : ArchetypeCopyConstructor<DefaultConstructibleValue, MoveConstructibleValue, CopyConstructibleValue>(MakeArchetypeState(), state)
266 Пустое тело функции.
```

<a id="sym-2033811"></a>

## absl::types_internal::ArchetypeMoveAssign::ArchetypeMoveAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 268 · prototype

```
absl::types_internal::ArchetypeMoveAssign::ArchetypeMoveAssign()
```

Явное объявление · строки 268–268

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033812"></a>

## absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 283 · function

```
absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign(MakeArchetypeState,ArchetypeState state)
```

AST · строки 283–287

```
285 Инициализирует — : ArchetypeMoveAssign<DefaultConstructibleValue, MoveConstructibleValue, CopyConstructibleValue, MoveAssignableValue>( MakeArchetypeState(), state)
287 Пустое тело функции.
```

<a id="sym-2033813"></a>

## absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 289 · prototype

```
absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign()
```

Явное объявление · строки 289–289

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033814"></a>

## absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 290 · prototype

```
absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign(ArchetypeCopyAssign &&)
```

Явное объявление · строки 290–290

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033815"></a>

## absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 291 · prototype

```
absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign(const ArchetypeCopyAssign &)
```

Явное объявление · строки 291–291

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033816"></a>

## absl::types_internal::ArchetypeCopyAssign::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 292 · prototype

```
ArchetypeCopyAssign & absl::types_internal::ArchetypeCopyAssign::operator =(ArchetypeCopyAssign &&)
```

Явное объявление · строки 292–292

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033817"></a>

## absl::types_internal::ArchetypeCopyAssign::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 294 · function

```
ArchetypeCopyAssign & absl::types_internal::ArchetypeCopyAssign::operator =(const ArchetypeCopyAssign & other)
```

Границы Ctags · строки 294–298

```
296 Записывает в this->archetype_state значение other.archetype_state
297 Возвращает *this
```

<a id="sym-2033818"></a>

## absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 310 · function

```
absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign(MakeArchetypeState,ArchetypeState state)
```

AST · строки 310–314

```
312 Инициализирует — : ArchetypeMoveAssign<DefaultConstructibleValue, MoveConstructibleValue, CopyConstructibleValue, MoveAssignableValue>( MakeArchetypeState(), state)
314 Пустое тело функции.
```

<a id="sym-2033819"></a>

## absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 316 · prototype

```
absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign()
```

Явное объявление · строки 316–316

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033820"></a>

## absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 317 · prototype

```
absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign(ArchetypeCopyAssign &&)
```

Явное объявление · строки 317–317

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033821"></a>

## absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 318 · prototype

```
absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign(const ArchetypeCopyAssign &)
```

Явное объявление · строки 318–318

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033822"></a>

## absl::types_internal::ArchetypeCopyAssign::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 319 · prototype

```
ArchetypeCopyAssign & absl::types_internal::ArchetypeCopyAssign::operator =(ArchetypeCopyAssign &&)
```

Явное объявление · строки 319–319

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033823"></a>

## absl::types_internal::ArchetypeCopyAssign::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 320 · prototype

```
ArchetypeCopyAssign & absl::types_internal::ArchetypeCopyAssign::operator =(const ArchetypeCopyAssign &)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033817)

<a id="sym-2033824"></a>

## absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 332 · function

```
absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign(MakeArchetypeState,ArchetypeState state)
```

AST · строки 332–336

```
334 Инициализирует — : ArchetypeMoveAssign<DefaultConstructibleValue, MoveConstructibleValue, CopyConstructibleValue, MoveAssignableValue>( MakeArchetypeState(), state)
336 Пустое тело функции.
```

<a id="sym-2033825"></a>

## absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 338 · prototype

```
absl::types_internal::ArchetypeCopyAssign::ArchetypeCopyAssign()
```

Явное объявление · строки 338–338

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033826"></a>

## absl::types_internal::ArchetypeDestructor::ArchetypeDestructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 355 · function

```
absl::types_internal::ArchetypeDestructor::ArchetypeDestructor(MakeArchetypeState,ArchetypeState state)
```

AST · строки 355–359

```
357 Инициализирует — : ArchetypeCopyAssign<DefaultConstructibleValue, MoveConstructibleValue, CopyConstructibleValue, MoveAssignableValue, CopyAssignableValue>(MakeArchetypeState(), state)
359 Пустое тело функции.
```

<a id="sym-2033827"></a>

## absl::types_internal::ArchetypeDestructor::ArchetypeDestructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 361 · prototype

```
absl::types_internal::ArchetypeDestructor::ArchetypeDestructor()
```

Явное объявление · строки 361–361

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033828"></a>

## absl::types_internal::ArchetypeDestructor::ArchetypeDestructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 362 · prototype

```
absl::types_internal::ArchetypeDestructor::ArchetypeDestructor(ArchetypeDestructor &&)
```

Явное объявление · строки 362–362

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033829"></a>

## absl::types_internal::ArchetypeDestructor::ArchetypeDestructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 363 · prototype

```
absl::types_internal::ArchetypeDestructor::ArchetypeDestructor(const ArchetypeDestructor &)
```

Явное объявление · строки 363–363

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033830"></a>

## absl::types_internal::ArchetypeDestructor::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 364 · prototype

```
ArchetypeDestructor & absl::types_internal::ArchetypeDestructor::operator =(ArchetypeDestructor &&)
```

Явное объявление · строки 364–364

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033831"></a>

## absl::types_internal::ArchetypeDestructor::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 365 · prototype

```
ArchetypeDestructor & absl::types_internal::ArchetypeDestructor::operator =(const ArchetypeDestructor &)
```

Явное объявление · строки 365–365

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033832"></a>

## absl::types_internal::ArchetypeDestructor::~ArchetypeDestructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 366 · function

```
absl::types_internal::ArchetypeDestructor::~ArchetypeDestructor()
```

AST · строки 366–366

```
366 Пустое тело функции.
```

<a id="sym-2033833"></a>

## absl::types_internal::ArchetypeDestructor::ArchetypeDestructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 380 · function

```
absl::types_internal::ArchetypeDestructor::ArchetypeDestructor(MakeArchetypeState,ArchetypeState state)
```

AST · строки 380–384

```
382 Инициализирует — : ArchetypeCopyAssign<DefaultConstructibleValue, MoveConstructibleValue, CopyConstructibleValue, MoveAssignableValue, CopyAssignableValue>(MakeArchetypeState(), state)
384 Пустое тело функции.
```

<a id="sym-2033834"></a>

## absl::types_internal::ArchetypeDestructor::ArchetypeDestructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 386 · prototype

```
absl::types_internal::ArchetypeDestructor::ArchetypeDestructor()
```

Явное объявление · строки 386–386

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033835"></a>

## absl::types_internal::MakeArchetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 415 · function

```
Arch absl::types_internal::MakeArchetype(ArchetypeState state)
```

AST · строки 415–420

```
416 Операция — static_assert(IsArchetype<Arch>::value, "The explicit template argument to MakeArchetype is required " "to be an Archetype.");
419 Возвращает Arch(MakeArchetypeState(), state)
```

<a id="sym-2033836"></a>

## absl::types_internal::ShouldDeleteConstructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 427 · function

```
bool absl::types_internal::ShouldDeleteConstructor()
```

AST · строки 427–436

```
428 Возвращает !((PropertiesOfT<Prof>::move_constructible_support != move_constructible::maybe && std::is_same<T, Archetype<Prof>>::value) || (PropertiesOfT<Prof>::copy_constructible_support != copy_constructible::maybe && (std::is_same<T, const Archetype<Prof>&>::value || std::is_same<T, Archetype<Prof>&>::value || std::is_same<T, const Archetype<Prof>>::value)))
```

<a id="sym-2033837"></a>

## absl::types_internal::ShouldDeleteAssign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 443 · function

```
bool absl::types_internal::ShouldDeleteAssign()
```

AST · строки 443–451

```
444 Возвращает !( (PropertiesOfT<Prof>::move_assignable_support != move_assignable::maybe && std::is_same<T, Archetype<Prof>>::value) || (PropertiesOfT<Prof>::copy_assignable_support != copy_assignable::maybe && (std::is_same<T, const Archetype<Prof>&>::value || std::is_same<T, Archetype<Prof>&>::value || std::is_same<T, const Archetype<Prof>>::value)))
```

<a id="sym-2033838"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 485 · prototype

```
absl::types_internal::Archetype::Archetype()
```

Явное объявление · строки 485–485

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033839"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 490 · prototype

```
absl::types_internal::Archetype::Archetype(T &&)
```

Явное объявление · строки 490–490

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033840"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 495 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(T &&)
```

Явное объявление · строки 495–495

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033841"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 506 · function

```
absl::types_internal::Archetype::Archetype(MakeArchetypeState,ArchetypeState state)
```

AST · строки 506–514

```
507 Инициализирует — : ArchetypeSpecialMembersBase< PropertiesOfT<Prof>::default_constructible_support, PropertiesOfT<Prof>::move_constructible_support, PropertiesOfT<Prof>::copy_constructible_support, PropertiesOfT<Prof>::move_assignable_support, PropertiesOfT<Prof>::copy_assignable_support, PropertiesOfT<Prof>::destructible_support>(MakeArchetypeState(), state)
514 Пустое тело функции.
```

<a id="sym-2033842"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 535 · prototype

```
absl::types_internal::Archetype::Archetype()
```

Явное объявление · строки 535–535

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033843"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 536 · prototype

```
absl::types_internal::Archetype::Archetype(Archetype &&)
```

Явное объявление · строки 536–536

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033844"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 537 · prototype

```
absl::types_internal::Archetype::Archetype(const Archetype &)
```

Явное объявление · строки 537–537

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033845"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 538 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(Archetype &&)
```

Явное объявление · строки 538–538

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033846"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 539 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(const Archetype &)
```

Явное объявление · строки 539–539

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033847"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 544 · prototype

```
absl::types_internal::Archetype::Archetype(T &&)
```

Явное объявление · строки 544–544

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033848"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 549 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(T &&)
```

Явное объявление · строки 549–549

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033849"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 560 · function

```
absl::types_internal::Archetype::Archetype(MakeArchetypeState,ArchetypeState state)
```

AST · строки 560–568

```
561 Инициализирует — : ArchetypeSpecialMembersBase< PropertiesOfT<Prof>::default_constructible_support, PropertiesOfT<Prof>::move_constructible_support, PropertiesOfT<Prof>::copy_constructible_support, PropertiesOfT<Prof>::move_assignable_support, PropertiesOfT<Prof>::copy_assignable_support, PropertiesOfT<Prof>::destructible_support>(MakeArchetypeState(), state)
568 Пустое тело функции.
```

<a id="sym-2033850"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 589 · prototype

```
absl::types_internal::Archetype::Archetype()
```

Явное объявление · строки 589–589

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033851"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 590 · prototype

```
absl::types_internal::Archetype::Archetype(Archetype &&)
```

Явное объявление · строки 590–590

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033852"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 591 · prototype

```
absl::types_internal::Archetype::Archetype(const Archetype &)
```

Явное объявление · строки 591–591

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033853"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 592 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(Archetype &&)
```

Явное объявление · строки 592–592

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033854"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 593 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(const Archetype &)
```

Явное объявление · строки 593–593

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033855"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 598 · prototype

```
absl::types_internal::Archetype::Archetype(T &&)
```

Явное объявление · строки 598–598

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033856"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 603 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(T &&)
```

Явное объявление · строки 603–603

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033857"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 614 · function

```
absl::types_internal::Archetype::Archetype(MakeArchetypeState,ArchetypeState state)
```

AST · строки 614–622

```
615 Инициализирует — : ArchetypeSpecialMembersBase< PropertiesOfT<Prof>::default_constructible_support, PropertiesOfT<Prof>::move_constructible_support, PropertiesOfT<Prof>::copy_constructible_support, PropertiesOfT<Prof>::move_assignable_support, PropertiesOfT<Prof>::copy_assignable_support, PropertiesOfT<Prof>::destructible_support>(MakeArchetypeState(), state)
622 Пустое тело функции.
```

<a id="sym-2033858"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 643 · prototype

```
absl::types_internal::Archetype::Archetype()
```

Явное объявление · строки 643–643

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033859"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 644 · prototype

```
absl::types_internal::Archetype::Archetype(Archetype &&)
```

Явное объявление · строки 644–644

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033860"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 645 · prototype

```
absl::types_internal::Archetype::Archetype(const Archetype &)
```

Явное объявление · строки 645–645

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033861"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 646 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(Archetype &&)
```

Явное объявление · строки 646–646

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033862"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 647 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(const Archetype &)
```

Явное объявление · строки 647–647

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033863"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 652 · prototype

```
absl::types_internal::Archetype::Archetype(T &&)
```

Явное объявление · строки 652–652

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033864"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 657 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(T &&)
```

Явное объявление · строки 657–657

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033865"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 668 · function

```
absl::types_internal::Archetype::Archetype(MakeArchetypeState,ArchetypeState state)
```

AST · строки 668–676

```
669 Инициализирует — : ArchetypeSpecialMembersBase< PropertiesOfT<Prof>::default_constructible_support, PropertiesOfT<Prof>::move_constructible_support, PropertiesOfT<Prof>::copy_constructible_support, PropertiesOfT<Prof>::move_assignable_support, PropertiesOfT<Prof>::copy_assignable_support, PropertiesOfT<Prof>::destructible_support>(MakeArchetypeState(), state)
676 Пустое тело функции.
```

<a id="sym-2033866"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 697 · prototype

```
absl::types_internal::Archetype::Archetype()
```

Явное объявление · строки 697–697

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033867"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 698 · prototype

```
absl::types_internal::Archetype::Archetype(Archetype &&)
```

Явное объявление · строки 698–698

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033868"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 699 · prototype

```
absl::types_internal::Archetype::Archetype(const Archetype &)
```

Явное объявление · строки 699–699

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033869"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 700 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(Archetype &&)
```

Явное объявление · строки 700–700

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033870"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 701 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(const Archetype &)
```

Явное объявление · строки 701–701

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033871"></a>

## absl::types_internal::Archetype::~Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 702 · prototype

```
absl::types_internal::Archetype::~Archetype()
```

Явное объявление · строки 702–702

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033872"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 707 · prototype

```
absl::types_internal::Archetype::Archetype(T &&)
```

Явное объявление · строки 707–707

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033873"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 712 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(T &&)
```

Явное объявление · строки 712–712

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033874"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 723 · function

```
absl::types_internal::Archetype::Archetype(MakeArchetypeState,ArchetypeState state)
```

AST · строки 723–731

```
724 Инициализирует — : ArchetypeSpecialMembersBase< PropertiesOfT<Prof>::default_constructible_support, PropertiesOfT<Prof>::move_constructible_support, PropertiesOfT<Prof>::copy_constructible_support, PropertiesOfT<Prof>::move_assignable_support, PropertiesOfT<Prof>::copy_assignable_support, PropertiesOfT<Prof>::destructible_support>(MakeArchetypeState(), state)
731 Пустое тело функции.
```

<a id="sym-2033875"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 752 · prototype

```
absl::types_internal::Archetype::Archetype()
```

Явное объявление · строки 752–752

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033876"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 753 · prototype

```
absl::types_internal::Archetype::Archetype(Archetype &&)
```

Явное объявление · строки 753–753

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033877"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 754 · prototype

```
absl::types_internal::Archetype::Archetype(const Archetype &)
```

Явное объявление · строки 754–754

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033878"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 755 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(Archetype &&)
```

Явное объявление · строки 755–755

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033879"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 756 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(const Archetype &)
```

Явное объявление · строки 756–756

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033880"></a>

## absl::types_internal::Archetype::~Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 757 · prototype

```
absl::types_internal::Archetype::~Archetype()
```

Явное объявление · строки 757–757

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033881"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 762 · prototype

```
absl::types_internal::Archetype::Archetype(T &&)
```

Явное объявление · строки 762–762

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033882"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 767 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(T &&)
```

Явное объявление · строки 767–767

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033883"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 778 · function

```
absl::types_internal::Archetype::Archetype(MakeArchetypeState,ArchetypeState state)
```

AST · строки 778–786

```
779 Инициализирует — : ArchetypeSpecialMembersBase< PropertiesOfT<Prof>::default_constructible_support, PropertiesOfT<Prof>::move_constructible_support, PropertiesOfT<Prof>::copy_constructible_support, PropertiesOfT<Prof>::move_assignable_support, PropertiesOfT<Prof>::copy_assignable_support, PropertiesOfT<Prof>::destructible_support>(MakeArchetypeState(), state)
786 Пустое тело функции.
```

<a id="sym-2033884"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 807 · prototype

```
absl::types_internal::Archetype::Archetype()
```

Явное объявление · строки 807–807

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033885"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 808 · prototype

```
absl::types_internal::Archetype::Archetype(Archetype &&)
```

Явное объявление · строки 808–808

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033886"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 809 · prototype

```
absl::types_internal::Archetype::Archetype(const Archetype &)
```

Явное объявление · строки 809–809

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033887"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 810 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(Archetype &&)
```

Явное объявление · строки 810–810

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033888"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 811 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(const Archetype &)
```

Явное объявление · строки 811–811

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2033889"></a>

## absl::types_internal::Archetype::~Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 812 · prototype

```
absl::types_internal::Archetype::~Archetype()
```

Явное объявление · строки 812–812

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033890"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 817 · prototype

```
absl::types_internal::Archetype::Archetype(T &&)
```

Явное объявление · строки 817–817

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033891"></a>

## absl::types_internal::Archetype::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 822 · prototype

```
Archetype & absl::types_internal::Archetype::operator =(T &&)
```

Явное объявление · строки 822–822

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033892"></a>

## absl::types_internal::Archetype::Archetype

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 833 · function

```
absl::types_internal::Archetype::Archetype(MakeArchetypeState,ArchetypeState state)
```

AST · строки 833–841

```
834 Инициализирует — : ArchetypeSpecialMembersBase< PropertiesOfT<Prof>::default_constructible_support, PropertiesOfT<Prof>::move_constructible_support, PropertiesOfT<Prof>::copy_constructible_support, PropertiesOfT<Prof>::move_assignable_support, PropertiesOfT<Prof>::copy_assignable_support, PropertiesOfT<Prof>::destructible_support>(MakeArchetypeState(), state)
841 Пустое тело функции.
```

<a id="sym-2033893"></a>

## absl::types_internal::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 851 · prototype

```
void absl::types_internal::swap(Archetype<Prof> &,Archetype<Prof> &)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033894)

<a id="sym-2033894"></a>

## absl::types_internal::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 857 · function

```
void absl::types_internal::swap(Archetype<Prof> & lhs,Archetype<Prof> & rhs)
```

Передаёт управление std::swap с аргументами lhs.archetype_state, rhs.archetype_state. Сам вызов записан как отдельная инструкция.

AST · строки 857–860

```
859 Вызывает std::swap(lhs.archetype_state, rhs.archetype_state)
```

<a id="sym-2033895"></a>

## absl::types_internal::NothrowBool::NothrowBool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 865 · prototype

```
absl::types_internal::NothrowBool::NothrowBool()
```

Явное объявление · строки 865–865

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033896"></a>

## absl::types_internal::NothrowBool::~NothrowBool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 866 · prototype

```
absl::types_internal::NothrowBool::~NothrowBool()
```

Явное объявление · строки 866–866

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033897"></a>

## absl::types_internal::NothrowBool::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 872 · prototype

```
NothrowBool & absl::types_internal::NothrowBool::operator =(NothrowBool const &)
```

Явное объявление · строки 872–872

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033898"></a>

## absl::types_internal::NothrowBool::operator bool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 874 · function

```
absl::types_internal::NothrowBool::operator bool() const
```

Границы Ctags · строки 874–874

```
874 Возвращает value
```

<a id="sym-2033899"></a>

## absl::types_internal::NothrowBool::make

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 876 · function

```
NothrowBool absl::types_internal::NothrowBool::make(bool const value)
```

Возвращает результат NothrowBool с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 876–878

```
877 Возвращает NothrowBool(value)
```

<a id="sym-2033900"></a>

## absl::types_internal::NothrowBool::NothrowBool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 881 · function

```
absl::types_internal::NothrowBool::NothrowBool(bool const value)
```

AST · строки 881–881

```
881 Инициализирует — : value(value)
881 Пустое тело функции.
```

<a id="sym-2033901"></a>

## absl::types_internal::ExceptionalBool::ExceptionalBool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 892 · prototype

```
absl::types_internal::ExceptionalBool::ExceptionalBool()
```

Явное объявление · строки 892–892

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033902"></a>

## absl::types_internal::ExceptionalBool::~ExceptionalBool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 893 · prototype

```
absl::types_internal::ExceptionalBool::~ExceptionalBool()
```

Явное объявление · строки 893–893

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2033903"></a>

## absl::types_internal::ExceptionalBool::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 899 · prototype

```
ExceptionalBool & absl::types_internal::ExceptionalBool::operator =(ExceptionalBool const &)
```

Явное объявление · строки 899–899

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033904"></a>

## absl::types_internal::ExceptionalBool::operator bool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 901 · function

```
absl::types_internal::ExceptionalBool::operator bool() const
```

Границы Ctags · строки 901–901

```
901 Возвращает value
```

<a id="sym-2033905"></a>

## absl::types_internal::ExceptionalBool::make

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 903 · function

```
ExceptionalBool absl::types_internal::ExceptionalBool::make(bool const value)
```

Возвращает результат ExceptionalBool с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 903–905

```
904 Возвращает ExceptionalBool(value)
```

<a id="sym-2033906"></a>

## absl::types_internal::ExceptionalBool::ExceptionalBool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 908 · function

```
absl::types_internal::ExceptionalBool::ExceptionalBool(bool const value)
```

AST · строки 908–908

```
908 Инициализирует — : value(value)
908 Пустое тело функции.
```

<a id="sym-2033907"></a>

## absl::types_internal::PoisonedHash::PoisonedHash

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 949 · prototype

```
absl::types_internal::PoisonedHash::PoisonedHash()
```

Явное объявление · строки 949–949

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033908"></a>

## absl::types_internal::PoisonedHash::PoisonedHash

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 950 · prototype

```
absl::types_internal::PoisonedHash::PoisonedHash(const PoisonedHash &)
```

Явное объявление · строки 950–950

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2033909"></a>

## absl::types_internal::PoisonedHash::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 951 · prototype

```
PoisonedHash & absl::types_internal::PoisonedHash::operator =(const PoisonedHash &)
```

Явное объявление · строки 951–951

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2033910"></a>

## absl::types_internal::EnabledHash::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_archetype.h, строка 959 · function

```
result_type absl::types_internal::EnabledHash::operator ()(const argument_type & arg) const
```

AST · строки 959–961

```
960 Возвращает std::hash<ArchetypeState>()(arg.archetype_state)
```

<a id="sym-2033911"></a>

## absl::types_internal::UnderlyingValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 61 · function

```
absl::underlying_type_t<Enum> absl::types_internal::UnderlyingValue(Enum value)
```

AST · строки 61–63

```
62 Возвращает static_cast<absl::underlying_type_t<Enum>>(value)
```

<a id="sym-2033912"></a>

## absl::types_internal::ConformanceErrors::ConformanceErrors

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 76 · function

```
absl::types_internal::ConformanceErrors::ConformanceErrors(std::string type_name)
```

AST · строки 76–84

```
77 Инициализирует — : assertion_result_(false), type_name_(std::move(type_name))
78 Операция — assertion_result_ << "\n\n" "Assuming the following type alias:\n" "\n" "  using _T = " << type_name_ << ";\n\n"
83 Вызывает outputDivider()
```

<a id="sym-2033913"></a>

## absl::types_internal::ConformanceErrors::addTestSuccess

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 90 · function

```
void absl::types_internal::ConformanceErrors::addTestSuccess(absl::string_view test_name)
```

AST · строки 90–98

```
91 Объявляет — auto normalized_test_name = absl::AsciiStrToLower(test_name);
95 Если (test_failures_.find(normalized_test_name) == test_failures_.end())
96   Вызывает test_successes_.insert(std::move(normalized_test_name))
```

<a id="sym-2033914"></a>

## absl::types_internal::ConformanceErrors::addTestFailure

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 108 · function

```
void absl::types_internal::ConformanceErrors::addTestFailure(absl::string_view test_name,const P &...args)
```

AST · строки 108–126

```
110 Операция — assertion_result_ << "\n\n" "Failed test: " << test_name << "\n\n"
113 Вызывает addTestFailureImpl(args...)
114 Операция — assertion_result_ << "\n\n"
115 Вызывает outputDivider()
117 Объявляет — auto normalized_test_name = absl::AsciiStrToLower(test_name);
120 Вызывает test_successes_.erase(normalized_test_name)
123 Вызывает test_failures_.insert(std::move(normalized_test_name))
125 Записывает в has_error_ значение true
```

<a id="sym-2033915"></a>

## absl::types_internal::ConformanceErrors::assertionResult

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 130 · function

```
::testing::AssertionResult absl::types_internal::ConformanceErrors::assertionResult() const
```

AST · строки 130–132

```
131 Возвращает has_error_ ? assertion_result_ : ::testing::AssertionSuccess()
```

<a id="sym-2033916"></a>

## absl::types_internal::ConformanceErrors::expectFailedTests

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 137 · function

```
::testing::AssertionResult absl::types_internal::ConformanceErrors::expectFailedTests(const std::set<std::string> & test_names) const
```

AST · строки 137–218

```
141 Если (!has_error_)
142   Возвращает ::testing::AssertionFailure() << "Unexpected conformance of type:\n" "    " << type_name_ << "\n\n"
150 Объявляет — std::vector<std::string> nonfailing_tests;
151 Вызывает absl::c_set_difference(test_names, test_failures_, std::back_inserter(nonfailing_tests))
155 Объявляет — std::vector<std::string> unrun_tests;
156 Вызывает absl::c_set_difference(nonfailing_tests, test_successes_, std::back_inserter(unrun_tests))
160 Если (!unrun_tests.empty())
161   Объявляет — const bool tests_were_run = !(test_failures_.empty() && test_successes_.empty());
166   Объявляет — ::testing::AssertionResult result = ::testing::AssertionFailure();
167   Операция — result << "When testing type:\n    " << type_name_ << "\n\nThe following tests were expected to fail but were not " "run"
171   Если (tests_were_run)
171     Операция — result << " (was the test name spelled correctly?)"
173   Операция — result << ":\n\n"
176   Перебор — for (const auto& test_name : unrun_tests)
177     Операция — result << "    " << test_name << "\n"
180   Если (!tests_were_run)
180     Операция — result << "\nNo tests were run."
182   Если (!test_failures_.empty())
184     Операция — result << "\nThe tests that were run and failed are:\n\n"
185     Перебор — for (const auto& test_name : test_failures_)
186       Операция — result << "    " << test_name << "\n"
190   Если (!test_successes_.empty())
192     Операция — result << "\nThe tests that were run and succeeded are:\n\n"
193     Перебор — for (const auto& test_name : test_successes_)
194       Операция — result << "    " << test_name << "\n"
198   Возвращает result
202 Если (nonfailing_tests.empty())
202   Возвращает ::testing::AssertionSuccess()
206 Объявляет — ::testing::AssertionResult unexpected_successes = ::testing::AssertionFailure();
208 Операция — unexpected_successes << "When testing type:\n    " << type_name_ << "\n\nThe following tests passed when they were " "expected to fail:\n\n"
213 Перебор — for (const auto& test_name : nonfailing_tests)
214   Операция — unexpected_successes << "    " << test_name << "\n"
217 Возвращает unexpected_successes
```

<a id="sym-2033917"></a>

## absl::types_internal::ConformanceErrors::outputDivider

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 221 · function

```
void absl::types_internal::ConformanceErrors::outputDivider()
```

AST · строки 221–223

```
222 Операция — assertion_result_ << "========================================"
```

<a id="sym-2033918"></a>

## absl::types_internal::ConformanceErrors::addTestFailureImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 225 · function

```
void absl::types_internal::ConformanceErrors::addTestFailureImpl()
```

AST · строки 225–225

```
225 Пустое тело функции.
```

<a id="sym-2033919"></a>

## absl::types_internal::ConformanceErrors::addTestFailureImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 228 · function

```
void absl::types_internal::ConformanceErrors::addTestFailureImpl(const H & head,const T &...tail)
```

AST · строки 228–231

```
229 Операция — assertion_result_ << head
230 Вызывает addTestFailureImpl(tail...)
```

<a id="sym-2033920"></a>

## absl::types_internal::PessimisticPropertyDescription

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 266 · function

```
const char * absl::types_internal::PessimisticPropertyDescription(function_support v)
```

AST · строки 266–273

```
267 Возвращает v == function_support::maybe ? "no" : v == function_support::yes ? "yes, potentially throwing" : v == function_support::nothrow ? "yes, nothrow" : "yes, trivial"
```

<a id="sym-2033921"></a>

## absl::types_internal::ExpectedFunctionKindList

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 277 · function

```
std::string absl::types_internal::ExpectedFunctionKindList(function_support min,function_support max)
```

AST · строки 277–298

```
279 Если (min == max)
280   Объявляет — std::string result = absl::StrCat("Expected:\n  ", PessimisticPropertyDescription( static_cast<function_support>(UnderlyingValue(min))), "\n");
285   Возвращает result
288 Объявляет — std::string result = "Expected one of:\n";
289 Цикл — for (auto curr_support = UnderlyingValue(min); curr_support <= UnderlyingValue(max); ++curr_support)
291   Вызывает absl::StrAppend(&result, "  ", PessimisticPropertyDescription( static_cast<function_support>(curr_support)), "\n")
297 Возвращает result
```

<a id="sym-2033922"></a>

## absl::types_internal::ExpectModelOfImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 301 · function

```
void absl::types_internal::ExpectModelOfImpl(ConformanceErrors * errors,Enum min_support,Enum max_support,Enum kind)
```

AST · строки 301–319

```
303 Объявляет — const auto kind_value = UnderlyingValue(kind);
304 Объявляет — const auto min_support_value = UnderlyingValue(min_support);
305 Объявляет — const auto max_support_value = UnderlyingValue(max_support);
307 Если (!(kind_value >= min_support_value && kind_value <= max_support_value))
308   Вызывает errors->addTestFailure( PropertyName(kind), "**Failed property expectation**\n\n", ExpectedFunctionKindList( static_cast<function_support>(min_support_value), static_cast<function_support>(max_support_value)), '\n', "Actual:\n  ", PessimisticPropertyDescription( static_cast<function_support>(kind_value)))
316 Иначе
317   Вызывает errors->addTestSuccess(PropertyName(kind))
```

<a id="sym-2033923"></a>

## absl::types_internal::PropertyName

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 362 · function

```
const char * absl::types_internal::PropertyName(hashable v)
```

AST · строки 362–364

```
363 Возвращает "support for std::hash"
```

<a id="sym-2033924"></a>

## absl::types_internal::ABSL_INTERNAL_PESSIMISTIC_MODEL_OF_SPECIAL_MEMBER

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 388 · prototype

```
absl::types_internal::ABSL_INTERNAL_PESSIMISTIC_MODEL_OF_SPECIAL_MEMBER(DefaultConstructible,default_constructible)
```

[Одноимённые определения макроса](macros.md#macro-12)

<a id="sym-2033925"></a>

## absl::types_internal::ABSL_INTERNAL_PESSIMISTIC_MODEL_OF_SPECIAL_MEMBER

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 391 · prototype

```
absl::types_internal::ABSL_INTERNAL_PESSIMISTIC_MODEL_OF_SPECIAL_MEMBER(MoveConstructible,move_constructible)
```

[Одноимённые определения макроса](macros.md#macro-12)

<a id="sym-2033926"></a>

## absl::types_internal::ABSL_INTERNAL_PESSIMISTIC_MODEL_OF_SPECIAL_MEMBER

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 394 · prototype

```
absl::types_internal::ABSL_INTERNAL_PESSIMISTIC_MODEL_OF_SPECIAL_MEMBER(CopyConstructible,copy_constructible)
```

[Одноимённые определения макроса](macros.md#macro-12)

<a id="sym-2033927"></a>

## absl::types_internal::ABSL_INTERNAL_PESSIMISTIC_MODEL_OF_SPECIAL_MEMBER

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 397 · prototype

```
absl::types_internal::ABSL_INTERNAL_PESSIMISTIC_MODEL_OF_SPECIAL_MEMBER(MoveAssignable,move_assignable)
```

[Одноимённые определения макроса](macros.md#macro-12)

<a id="sym-2033928"></a>

## absl::types_internal::ABSL_INTERNAL_PESSIMISTIC_MODEL_OF_SPECIAL_MEMBER

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 400 · prototype

```
absl::types_internal::ABSL_INTERNAL_PESSIMISTIC_MODEL_OF_SPECIAL_MEMBER(CopyAssignable,copy_assignable)
```

[Одноимённые определения макроса](macros.md#macro-12)

<a id="sym-2033929"></a>

## absl::types_internal::ABSL_INTERNAL_PESSIMISTIC_MODEL_OF_SPECIAL_MEMBER

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 403 · prototype

```
absl::types_internal::ABSL_INTERNAL_PESSIMISTIC_MODEL_OF_SPECIAL_MEMBER(Destructible,destructible)
```

[Одноимённые определения макроса](macros.md#macro-12)

<a id="sym-2033930"></a>

## absl::types_internal::BoolFunction

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 407 · prototype

```
void absl::types_internal::BoolFunction(bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-2033931"></a>

## absl::types_internal::swappable_support_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 509 · function

```
swappable absl::types_internal::swappable_support_of()
```

AST · строки 509–515

```
510 Возвращает type_traits_internal::IsSwappable<T>::value ? type_traits_internal::IsNothrowSwappable<T>::value ? swappable::nothrow : swappable::yes : swappable::maybe
```

<a id="sym-2033932"></a>

## absl::types_internal::ExpectModelOfSwappable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 518 · function

```
void absl::types_internal::ExpectModelOfSwappable(ConformanceErrors * errors)
```

AST · строки 518–522

```
519 Вызывает (ExpectModelOfImpl)(errors, PropertiesOfT<MinProf>::swappable_support, PropertiesOfT<MaxProf>::swappable_support, swappable_support_of<T>())
```

<a id="sym-2033933"></a>

## absl::types_internal::hashable_support_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 530 · function

```
hashable absl::types_internal::hashable_support_of()
```

AST · строки 530–533

```
531 Возвращает type_traits_internal::IsHashable<T>::value ? hashable::yes : hashable::maybe
```

<a id="sym-2033934"></a>

## absl::types_internal::ExpectModelOfHashable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 536 · function

```
void absl::types_internal::ExpectModelOfHashable(ConformanceErrors * errors)
```

AST · строки 536–540

```
537 Вызывает (ExpectModelOfImpl)(errors, PropertiesOfT<MinProf>::hashable_support, PropertiesOfT<MaxProf>::hashable_support, hashable_support_of<T>())
```

<a id="sym-2033935"></a>

## absl::types_internal::conservative_hashable_support_of::Invoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 668 · function

```
hashable absl::types_internal::conservative_hashable_support_of::Invoke()
```

AST · строки 668–668

```
668 Возвращает hashable::maybe
```

<a id="sym-2033936"></a>

## absl::types_internal::conservative_hashable_support_of::Invoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 673 · function

```
hashable absl::types_internal::conservative_hashable_support_of::Invoke()
```

AST · строки 673–673

```
673 Возвращает hashable_support_of<T>()
```

<a id="sym-2033937"></a>

## absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 723 · prototype

```
absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF(default_constructible)
```

[Одноимённые определения макроса](macros.md#macro-8)

<a id="sym-2033938"></a>

## absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 724 · prototype

```
absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF(move_constructible)
```

[Одноимённые определения макроса](macros.md#macro-8)

<a id="sym-2033939"></a>

## absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 725 · prototype

```
absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF(copy_constructible)
```

[Одноимённые определения макроса](macros.md#macro-8)

<a id="sym-2033940"></a>

## absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 726 · prototype

```
absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF(move_assignable)
```

[Одноимённые определения макроса](macros.md#macro-8)

<a id="sym-2033941"></a>

## absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 727 · prototype

```
absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF(copy_assignable)
```

[Одноимённые определения макроса](macros.md#macro-8)

<a id="sym-2033942"></a>

## absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 728 · prototype

```
absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF(destructible)
```

[Одноимённые определения макроса](macros.md#macro-8)

<a id="sym-2033943"></a>

## absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 729 · prototype

```
absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF(equality_comparable)
```

[Одноимённые определения макроса](macros.md#macro-8)

<a id="sym-2033944"></a>

## absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 730 · prototype

```
absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF(inequality_comparable)
```

[Одноимённые определения макроса](macros.md#macro-8)

<a id="sym-2033945"></a>

## absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 731 · prototype

```
absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF(less_than_comparable)
```

[Одноимённые определения макроса](macros.md#macro-8)

<a id="sym-2033946"></a>

## absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 732 · prototype

```
absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF(less_equal_comparable)
```

[Одноимённые определения макроса](macros.md#macro-8)

<a id="sym-2033947"></a>

## absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 733 · prototype

```
absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF(greater_equal_comparable)
```

[Одноимённые определения макроса](macros.md#macro-8)

<a id="sym-2033948"></a>

## absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 734 · prototype

```
absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF(greater_than_comparable)
```

[Одноимённые определения макроса](macros.md#macro-8)

<a id="sym-2033949"></a>

## absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 735 · prototype

```
absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF(swappable)
```

[Одноимённые определения макроса](macros.md#macro-8)

<a id="sym-2033950"></a>

## absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 736 · prototype

```
absl::types_internal::ABSL_INTERNAL_CONFORMANCE_TESTING_DATA_MEMBER_DEF(hashable)
```

[Одноимённые определения макроса](macros.md#macro-8)

<a id="sym-2033951"></a>

## absl::types_internal::MinEnum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 745 · function

```
H absl::types_internal::MinEnum(H head)
```

AST · строки 745–747

```
746 Возвращает head
```

<a id="sym-2033952"></a>

## absl::types_internal::MinEnum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 750 · function

```
H absl::types_internal::MinEnum(H head,N next,T...tail)
```

AST · строки 750–754

```
751 Возвращает (UnderlyingValue)(head) < (UnderlyingValue)(next) ? (MinEnum)(head, tail...) : (MinEnum)(next, tail...)
```

<a id="sym-2033953"></a>

## absl::types_internal::MaxEnum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 819 · function

```
H absl::types_internal::MaxEnum(H head)
```

AST · строки 819–821

```
820 Возвращает head
```

<a id="sym-2033954"></a>

## absl::types_internal::MaxEnum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_profile.h, строка 824 · function

```
H absl::types_internal::MaxEnum(H head,N next,T...tail)
```

AST · строки 824–828

```
825 Возвращает (UnderlyingValue)(next) < (UnderlyingValue)(head) ? (MaxEnum)(head, tail...) : (MaxEnum)(next, tail...)
```

<a id="sym-2033955"></a>

## absl::types_internal::constexpr_instantiation_when_unevaluated

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 58 · function

```
bool absl::types_internal::constexpr_instantiation_when_unevaluated()
```

AST · строки 58–69

```
59 Ветка препроцессора — #if defined(__apple_build_version__) // TODO(calabrese) Make more specific
60   Возвращает true
61   Ветка препроцессора — #elif defined(__clang__)
62     Возвращает __clang_major__ < 4
63     Ветка препроцессора — #elif defined(__GNUC__)
65       Возвращает __GNUC__ < 5 || (__GNUC__ == 5 && __GNUC_MINOR__ < 2) || __GNUC__ >= 7
66       Ветка препроцессора — #else
67         Возвращает false
```

<a id="sym-2033956"></a>

## absl::types_internal::poisoned_hash_fails_instantiation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 73 · function

```
bool absl::types_internal::poisoned_hash_fails_instantiation()
```

AST · строки 73–79

```
74 Ветка препроцессора — #if defined(_MSC_VER) && !defined(_LIBCPP_VERSION)
75   Возвращает _MSC_VER < 1914
76   Ветка препроцессора — #else
77     Возвращает false
```

<a id="sym-2033957"></a>

## absl::types_internal::GeneratorType::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 83 · function

```
decltype(std::declval<const Fun &> ()()) absl::types_internal::GeneratorType::operator ()() const
```

Возвращает результат fun без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает fun()
```

<a id="sym-2033958"></a>

## absl::types_internal::Generator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 96 · function

```
GeneratorType<Fun> absl::types_internal::Generator(Fun fun,const char * description)
```

AST · строки 96–98

```
97 Возвращает GeneratorType<Fun>{absl::move(fun), description}
```

<a id="sym-2033959"></a>

## absl::types_internal::EquivalenceClass

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 114 · function

```
EquivalenceClassType<Funs...> absl::types_internal::EquivalenceClass(GeneratorType<Funs>...funs)
```

AST · строки 114–116

```
115 Возвращает {std::make_tuple(absl::move(funs)...)}
```

<a id="sym-2033960"></a>

## absl::types_internal::GivenDeclaration::outputDeclaration

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 128 · function

```
std::string absl::types_internal::GivenDeclaration::outputDeclaration(std::size_t width) const
```

AST · строки 128–141

```
129 Объявляет — const std::size_t indent_size = 2;
130 Объявляет — std::string result = absl::StrCat("  ", name);
132 Если (!expression.empty())
134   Вызывает result.resize(indent_size + width, ' ')
135   Вызывает absl::StrAppend(&result, " = ", expression, ";\n")
136 Иначе
137   Вызывает absl::StrAppend(&result, ";\n")
140 Возвращает result
```

<a id="sym-2033961"></a>

## absl::types_internal::PrepareGivenContext

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 149 · function

```
std::string absl::types_internal::PrepareGivenContext(const Decls &...decls)
```

AST · строки 149–152

```
150 Объявляет — const std::size_t width = (std::max)({decls.name.size()...});
151 Возвращает absl::StrCat("Given:\n", decls.outputDeclaration(width)..., "\n")
```

<a id="sym-2033962"></a>

## absl::types_internal::ExpectSameHash::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 222 · function

```
void absl::types_internal::ExpectSameHash::operator ()(absl::string_view test_name,absl::string_view context,const T & lhs,const T & rhs,absl::string_view lhs_name,absl::string_view rhs_name) const
```

AST · строки 222–240

```
225 Если (std::hash<T>()(lhs) != std::hash<T>()(rhs))
226   Вызывает errors->addTestFailure( test_name, absl::StrCat(context, "**Unexpected hash result**\n" "\n" "Expression:\n" "  std::hash<T>()(", lhs_name, ") == std::hash<T>()(", rhs_name, ")\n" "\n" "Expected: true\n" "  Actual: false"))
237 Иначе
238   Вызывает errors->addTestSuccess(test_name)
```

<a id="sym-2033963"></a>

## absl::types_internal::ExpectOneWayEquality

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 253 · function

```
void absl::types_internal::ExpectOneWayEquality(ConformanceErrors * errors,absl::string_view test_name,absl::string_view context,const T & lhs,const T & rhs,absl::string_view lhs_name,absl::string_view rhs_name)
```

AST · строки 253–278

```
258 Вызывает If<PropertiesOfT<Prof>::is_equality_comparable>::Invoke( ExpectEq{errors}, test_name, context, lhs, rhs, lhs_name, rhs_name)
261 Вызывает If<PropertiesOfT<Prof>::is_inequality_comparable>::Invoke( ExpectNotNe{errors}, test_name, context, lhs, rhs, lhs_name, rhs_name)
264 Вызывает If<PropertiesOfT<Prof>::is_less_than_comparable>::Invoke( ExpectNotLt{errors}, test_name, context, lhs, rhs, lhs_name, rhs_name)
267 Вызывает If<PropertiesOfT<Prof>::is_less_equal_comparable>::Invoke( ExpectLe{errors}, test_name, context, lhs, rhs, lhs_name, rhs_name)
270 Вызывает If<PropertiesOfT<Prof>::is_greater_equal_comparable>::Invoke( ExpectGe{errors}, test_name, context, lhs, rhs, lhs_name, rhs_name)
273 Вызывает If<PropertiesOfT<Prof>::is_greater_than_comparable>::Invoke( ExpectNotGt{errors}, test_name, context, lhs, rhs, lhs_name, rhs_name)
276 Вызывает If<PropertiesOfT<Prof>::is_hashable>::Invoke( ExpectSameHash{errors}, test_name, context, lhs, rhs, lhs_name, rhs_name)
```

<a id="sym-2033964"></a>

## absl::types_internal::ExpectEquality

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 285 · function

```
void absl::types_internal::ExpectEquality(ConformanceErrors * errors,absl::string_view test_name,absl::string_view context,const T & lhs,const T & rhs,absl::string_view lhs_name,absl::string_view rhs_name)
```

AST · строки 285–292

```
288 Вызывает (ExpectOneWayEquality<T, Prof>)(errors, test_name, context, lhs, rhs, lhs_name, rhs_name)
290 Вызывает (ExpectOneWayEquality<T, Prof>)(errors, test_name, context, rhs, lhs, rhs_name, lhs_name)
```

<a id="sym-2033965"></a>

## absl::types_internal::ExpectMoveConstructOneGenerator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 299 · function

```
void absl::types_internal::ExpectMoveConstructOneGenerator::operator ()(const Fun & generator) const
```

AST · строки 299–312

```
300 Объявляет — const T object = generator();
301 Объявляет — const T moved_object = absl::move(generator());
303 Вызывает (ExpectEquality<T, Prof>)(errors, "Move construction", PrepareGivenContext( GivenDeclaration{"const _T object", generator.description}, GivenDeclaration{"const _T moved_object", std::string("std::move(") + generator.description + ")"}), object, moved_object, "object", "moved_object")
```

<a id="sym-2033966"></a>

## absl::types_internal::ExpectCopyConstructOneGenerator::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 322 · function

```
void absl::types_internal::ExpectCopyConstructOneGenerator::operator ()(const Fun & generator) const
```

AST · строки 322–335

```
323 Объявляет — const T object = generator();
324 Объявляет — const T copied_object = static_cast<const T&>(generator());
326 Вызывает (ExpectEquality<T, Prof>)(errors, "Copy construction", PrepareGivenContext( GivenDeclaration{"const _T object", generator.description}, GivenDeclaration{ "const _T copied_object", std::string("static_cast<const _T&>(") + generator.description + ")"}), object, copied_object, "object", "copied_object")
```

<a id="sym-2033967"></a>

## absl::types_internal::ExpectDefaultConstructWithDestruct::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 349 · function

```
void absl::types_internal::ExpectDefaultConstructWithDestruct::operator ()() const
```

AST · строки 349–357

```
352 Объявляет — T object;
353 Вызывает static_cast<void>(object)
356 Вызывает errors->addTestSuccess("Default construction")
```

<a id="sym-2033968"></a>

## absl::types_internal::ExpectDefaultConstructWithMoveAssign::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 366 · function

```
void absl::types_internal::ExpectDefaultConstructWithMoveAssign::operator ()(const Fun & generator) const
```

AST · строки 366–380

```
367 Объявляет — const T source_of_truth = generator();
368 Объявляет — T object;
369 Записывает в object значение generator()
371 Вызывает (ExpectEquality<T, Prof>)(errors, "Move assignment", PrepareGivenContext( GivenDeclaration{"const _T object", generator.description}, GivenDeclaration{"_T object", ""}, GivenDeclaration{"object", generator.description}), object, source_of_truth, "std::as_const(object)", "source_of_truth")
```

<a id="sym-2033969"></a>

## absl::types_internal::ExpectDefaultConstructWithCopyAssign::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 389 · function

```
void absl::types_internal::ExpectDefaultConstructWithCopyAssign::operator ()(const Fun & generator) const
```

AST · строки 389–405

```
390 Объявляет — const T source_of_truth = generator();
391 Объявляет — T object;
392 Записывает в object значение static_cast<const T&>(generator())
394 Вызывает (ExpectEquality<T, Prof>)(errors, "Copy assignment", PrepareGivenContext( GivenDeclaration{"const _T source_of_truth", generator.description}, GivenDeclaration{"_T object", ""}, GivenDeclaration{ "object", std::string("static_cast<const _T&>(") + generator.description + ")"}), object, source_of_truth, "std::as_const(object)", "source_of_truth")
```

<a id="sym-2033970"></a>

## absl::types_internal::ExpectSelfMoveAssign::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 414 · function

```
void absl::types_internal::ExpectSelfMoveAssign::operator ()(const Fun & generator) const
```

AST · строки 414–427

```
415 Объявляет — T object = generator();
416 Записывает в object значение absl::move(object)
420 Вызывает (ExpectEquality<T, Prof>)(errors, "Move assignment", PrepareGivenContext( GivenDeclaration{"_T object", generator.description}, GivenDeclaration{"object", "std::move(object)"}), object, object, "object", "object")
```

<a id="sym-2033971"></a>

## absl::types_internal::ExpectSelfCopyAssign::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 436 · function

```
void absl::types_internal::ExpectSelfCopyAssign::operator ()(const Fun & generator) const
```

AST · строки 436–452

```
437 Объявляет — const T source_of_truth = generator();
438 Объявляет — T object = generator();
439 Объявляет — const T& const_object = object;
440 Записывает в object значение const_object
442 Вызывает (ExpectEquality<T, Prof>)(errors, "Copy assignment", PrepareGivenContext( GivenDeclaration{"const _T source_of_truth", generator.description}, GivenDeclaration{"_T object", generator.description}, GivenDeclaration{"object", "std::as_const(object)"}), const_object, source_of_truth, "std::as_const(object)", "source_of_truth")
```

<a id="sym-2033972"></a>

## absl::types_internal::ExpectSelfSwap::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 461 · function

```
void absl::types_internal::ExpectSelfSwap::operator ()(const Fun & generator) const
```

AST · строки 461–479

```
462 Объявляет — const T source_of_truth = generator();
463 Объявляет — T object = generator();
465 Вызывает type_traits_internal::Swap(object, object)
467 Объявляет — std::string preliminary_info = absl::StrCat( PrepareGivenContext( GivenDeclaration{"const _T source_of_truth", generator.description}, GivenDeclaration{"_T object", generator.description}), "After performing a self-swap:\n" "  using std::swap;\n" "  swap(object, object);\n" "\n");
476 Вызывает (ExpectEquality<T, Prof>)(errors, "Swap", std::move(preliminary_info), object, source_of_truth, "std::as_const(object)", "source_of_truth")
```

<a id="sym-2033973"></a>

## absl::types_internal::ExpectSelfComparison::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 489 · function

```
void absl::types_internal::ExpectSelfComparison::operator ()(const Fun & generator) const
```

AST · строки 489–496

```
490 Объявляет — const T object = generator();
491 Вызывает (ExpectOneWayEquality<T, Prof>)(errors, "Comparison", PrepareGivenContext(GivenDeclaration{ "const _T object", generator.description}), object, object, "object", "object")
```

<a id="sym-2033974"></a>

## absl::types_internal::ExpectConsistency::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 506 · function

```
void absl::types_internal::ExpectConsistency::operator ()(const Fun & generator) const
```

AST · строки 506–531

```
507 Вызывает If<PropertiesOfT<Prof>::is_move_constructible>::Invoke( ExpectMoveConstructOneGenerator<T, Prof>{errors}, generator)
510 Вызывает If<PropertiesOfT<Prof>::is_copy_constructible>::Invoke( ExpectCopyConstructOneGenerator<T, Prof>{errors}, generator)
513 Вызывает If<PropertiesOfT<Prof>::is_default_constructible && PropertiesOfT<Prof>::is_move_assignable>:: Invoke(ExpectDefaultConstructWithMoveAssign<T, Prof>{errors}, generator)
518 Вызывает If<PropertiesOfT<Prof>::is_default_constructible && PropertiesOfT<Prof>::is_copy_assignable>:: Invoke(ExpectDefaultConstructWithCopyAssign<T, Prof>{errors}, generator)
523 Вызывает If<PropertiesOfT<Prof>::is_move_assignable>::Invoke( ExpectSelfMoveAssign<T, Prof>{errors}, generator)
526 Вызывает If<PropertiesOfT<Prof>::is_copy_assignable>::Invoke( ExpectSelfCopyAssign<T, Prof>{errors}, generator)
529 Вызывает If<PropertiesOfT<Prof>::is_swappable>::Invoke( ExpectSelfSwap<T, Prof>{errors}, generator)
```

<a id="sym-2033975"></a>

## absl::types_internal::ExpectMoveAssign::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 540 · function

```
void absl::types_internal::ExpectMoveAssign::operator ()(const Fun0 & generator0,const Fun1 & generator1) const
```

AST · строки 540–555

```
541 Объявляет — const T source_of_truth1 = generator1();
542 Объявляет — T object = generator0();
543 Записывает в object значение generator1()
545 Вызывает (ExpectEquality<T, Prof>)(errors, "Move assignment", PrepareGivenContext( GivenDeclaration{"const _T source_of_truth1", generator1.description}, GivenDeclaration{"_T object", generator0.description}, GivenDeclaration{"object", generator1.description}), object, source_of_truth1, "std::as_const(object)", "source_of_truth1")
```

<a id="sym-2033976"></a>

## absl::types_internal::ExpectCopyAssign::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 564 · function

```
void absl::types_internal::ExpectCopyAssign::operator ()(const Fun0 & generator0,const Fun1 & generator1) const
```

AST · строки 564–581

```
565 Объявляет — const T source_of_truth1 = generator1();
566 Объявляет — T object = generator0();
567 Записывает в object значение static_cast<const T&>(generator1())
569 Вызывает (ExpectEquality<T, Prof>)(errors, "Copy assignment", PrepareGivenContext( GivenDeclaration{"const _T source_of_truth1", generator1.description}, GivenDeclaration{"_T object", generator0.description}, GivenDeclaration{ "object", std::string("static_cast<const _T&>(") + generator1.description + ")"}), object, source_of_truth1, "std::as_const(object)", "source_of_truth1")
```

<a id="sym-2033977"></a>

## absl::types_internal::ExpectSwap::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 590 · function

```
void absl::types_internal::ExpectSwap::operator ()(const Fun0 & generator0,const Fun1 & generator1) const
```

AST · строки 590–617

```
591 Объявляет — const T source_of_truth0 = generator0();
592 Объявляет — const T source_of_truth1 = generator1();
593 Объявляет — T object0 = generator0();
594 Объявляет — T object1 = generator1();
596 Вызывает type_traits_internal::Swap(object0, object1)
598 Объявляет — const std::string context = PrepareGivenContext( GivenDeclaration{"const _T source_of_truth0", generator0.description}, GivenDeclaration{"const _T source_of_truth1", generator1.description}, GivenDeclaration{"_T object0", generator0.description}, GivenDeclaration{"_T object1", generator1.description}) + "After performing a swap:\n" "  using std::swap;\n" "  swap(object0, object1);\n" "\n";
611 Вызывает (ExpectEquality<T, Prof>)(errors, "Swap", context, object0, source_of_truth1, "std::as_const(object0)", "source_of_truth1")
614 Вызывает (ExpectEquality<T, Prof>)(errors, "Swap", context, object1, source_of_truth0, "std::as_const(object1)", "source_of_truth0")
```

<a id="sym-2033978"></a>

## absl::types_internal::ExpectEquivalenceClassComparison::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 626 · function

```
void absl::types_internal::ExpectEquivalenceClassComparison::operator ()(const Fun0 & generator0,const Fun1 & generator1) const
```

AST · строки 626–637

```
627 Объявляет — const T object0 = generator0();
628 Объявляет — const T object1 = generator1();
630 Вызывает (ExpectEquality<T, Prof>)(errors, "Comparison", PrepareGivenContext( GivenDeclaration{"const _T object0", generator0.description}, GivenDeclaration{"const _T object1", generator1.description}), object0, object1, "object0", "object1")
```

<a id="sym-2033979"></a>

## absl::types_internal::ExpectEquivalenceClassConsistency::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 646 · function

```
void absl::types_internal::ExpectEquivalenceClassConsistency::operator ()(const Fun0 & generator0,const Fun1 & generator1) const
```

AST · строки 646–655

```
647 Вызывает If<PropertiesOfT<Prof>::is_move_assignable>::Invoke( ExpectMoveAssign<T, Prof>{errors}, generator0, generator1)
650 Вызывает If<PropertiesOfT<Prof>::is_copy_assignable>::Invoke( ExpectCopyAssign<T, Prof>{errors}, generator0, generator1)
653 Вызывает If<PropertiesOfT<Prof>::is_swappable>::Invoke(ExpectSwap<T, Prof>{errors}, generator0, generator1)
```

<a id="sym-2033980"></a>

## absl::types_internal::ExpectOrdered

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 663 · function

```
void absl::types_internal::ExpectOrdered(ConformanceErrors * errors,absl::string_view context,const T & small,const T & big,absl::string_view small_name,absl::string_view big_name)
```

AST · строки 663–703

```
666 Объявляет — const absl::string_view test_name = "Comparison";
668 Вызывает If<PropertiesOfT<Prof>::is_equality_comparable>::Invoke( ExpectNotEq{errors}, test_name, context, small, big, small_name, big_name)
671 Вызывает If<PropertiesOfT<Prof>::is_equality_comparable>::Invoke( ExpectNotEq{errors}, test_name, context, big, small, big_name, small_name)
675 Вызывает If<PropertiesOfT<Prof>::is_inequality_comparable>::Invoke( ExpectNe{errors}, test_name, context, small, big, small_name, big_name)
677 Вызывает If<PropertiesOfT<Prof>::is_inequality_comparable>::Invoke( ExpectNe{errors}, test_name, context, big, small, big_name, small_name)
680 Вызывает If<PropertiesOfT<Prof>::is_less_than_comparable>::Invoke( ExpectLt{errors}, test_name, context, small, big, small_name, big_name)
682 Вызывает If<PropertiesOfT<Prof>::is_less_than_comparable>::Invoke( ExpectNotLt{errors}, test_name, context, big, small, big_name, small_name)
686 Вызывает If<PropertiesOfT<Prof>::is_less_equal_comparable>::Invoke( ExpectLe{errors}, test_name, context, small, big, small_name, big_name)
688 Вызывает If<PropertiesOfT<Prof>::is_less_equal_comparable>::Invoke( ExpectNotLe{errors}, test_name, context, big, small, big_name, small_name)
692 Вызывает If<PropertiesOfT<Prof>::is_greater_equal_comparable>::Invoke( ExpectNotGe{errors}, test_name, context, small, big, small_name, big_name)
695 Вызывает If<PropertiesOfT<Prof>::is_greater_equal_comparable>::Invoke( ExpectGe{errors}, test_name, context, big, small, big_name, small_name)
698 Вызывает If<PropertiesOfT<Prof>::is_greater_than_comparable>::Invoke( ExpectNotGt{errors}, test_name, context, small, big, small_name, big_name)
701 Вызывает If<PropertiesOfT<Prof>::is_greater_than_comparable>::Invoke( ExpectGt{errors}, test_name, context, big, small, big_name, small_name)
```

<a id="sym-2033981"></a>

## absl::types_internal::ExpectEquivalenceClassComparisons::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 711 · function

```
void absl::types_internal::ExpectEquivalenceClassComparisons::operator ()(EquivalenceClassType<Funs...> eq_class) const
```

AST · строки 711–717

```
712 Вызывает (ForEachTupleElement)(ExpectSelfComparison<T, Prof>{errors}, eq_class.generators)
715 Вызывает (ForEveryTwo)(ExpectEquivalenceClassComparison<T, Prof>{errors}, eq_class.generators)
```

<a id="sym-2033982"></a>

## absl::types_internal::ExpectEquivalenceClass::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 729 · function

```
void absl::types_internal::ExpectEquivalenceClass::operator ()(EquivalenceClassType<Funs...> eq_class) const
```

AST · строки 729–735

```
730 Вызывает (ForEachTupleElement)(ExpectConsistency<T, Prof>{errors}, eq_class.generators)
733 Вызывает (ForEveryTwo)(ExpectEquivalenceClassConsistency<T, Prof>{errors}, eq_class.generators)
```

<a id="sym-2033983"></a>

## absl::types_internal::ExpectBiggerGeneratorThanComparisons::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 746 · function

```
void absl::types_internal::ExpectBiggerGeneratorThanComparisons::operator ()(BigGenerator big_gen) const
```

AST · строки 746–757

```
747 Объявляет — const T small = small_gen();
748 Объявляет — const T big = big_gen();
750 Вызывает (ExpectOrdered<T, Prof>)(errors, PrepareGivenContext( GivenDeclaration{"const _T small", small_gen.description}, GivenDeclaration{"const _T big", big_gen.description}), small, big, "small", "big")
```

<a id="sym-2033984"></a>

## absl::types_internal::ExpectBiggerGeneratorThan::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 768 · function

```
void absl::types_internal::ExpectBiggerGeneratorThan::operator ()(BigGenerator big_gen) const
```

AST · строки 768–781

```
769 Вызывает If<PropertiesOfT<Prof>::is_move_assignable>::Invoke( ExpectMoveAssign<T, Prof>{errors}, small_gen, big_gen)
771 Вызывает If<PropertiesOfT<Prof>::is_move_assignable>::Invoke( ExpectMoveAssign<T, Prof>{errors}, big_gen, small_gen)
774 Вызывает If<PropertiesOfT<Prof>::is_copy_assignable>::Invoke( ExpectCopyAssign<T, Prof>{errors}, small_gen, big_gen)
776 Вызывает If<PropertiesOfT<Prof>::is_copy_assignable>::Invoke( ExpectCopyAssign<T, Prof>{errors}, big_gen, small_gen)
779 Вызывает If<PropertiesOfT<Prof>::is_swappable>::Invoke(ExpectSwap<T, Prof>{errors}, small_gen, big_gen)
```

<a id="sym-2033985"></a>

## absl::types_internal::ExpectBiggerGeneratorThanEqClassesComparisons::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 792 · function

```
void absl::types_internal::ExpectBiggerGeneratorThanEqClassesComparisons::operator ()(BigEqClass big_eq_class) const
```

AST · строки 792–797

```
793 Вызывает (ForEachTupleElement)( ExpectBiggerGeneratorThanComparisons<T, Prof, SmallGenerator>{small_gen, errors}, big_eq_class.generators)
```

<a id="sym-2033986"></a>

## absl::types_internal::ExpectBiggerGeneratorThanEqClasses::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 809 · function

```
void absl::types_internal::ExpectBiggerGeneratorThanEqClasses::operator ()(BigEqClass big_eq_class) const
```

AST · строки 809–813

```
810 Вызывает (ForEachTupleElement)( ExpectBiggerGeneratorThan<T, Prof, SmallGenerator>{small_gen, errors}, big_eq_class.generators)
```

<a id="sym-2033987"></a>

## absl::types_internal::ExpectOrderedEquivalenceClassesComparisons::Impl::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 828 · function

```
void absl::types_internal::ExpectOrderedEquivalenceClassesComparisons::Impl::operator ()(SmallGenerator small_gen) const
```

AST · строки 828–832

```
829 Вызывает (ForEachTupleElement)(ExpectBiggerGeneratorThanEqClassesComparisons< T, Prof, SmallGenerator>{small_gen, errors}, big_eq_classes)
```

<a id="sym-2033988"></a>

## absl::types_internal::ExpectOrderedEquivalenceClassesComparisons::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 839 · function

```
void absl::types_internal::ExpectOrderedEquivalenceClassesComparisons::operator ()() const
```

AST · строки 839–839

```
839 Пустое тело функции.
```

<a id="sym-2033989"></a>

## absl::types_internal::ExpectOrderedEquivalenceClassesComparisons::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 842 · function

```
void absl::types_internal::ExpectOrderedEquivalenceClassesComparisons::operator ()(SmallEqClass small_eq_class,BigEqClasses...big_eq_classes) const
```

AST · строки 842–853

```
846 Вызывает (ForEachTupleElement)( Impl<BigEqClasses...>{std::make_tuple(absl::move(big_eq_classes)...), errors}, small_eq_class.generators)
852 Вызывает (*this)(absl::move(big_eq_classes)...)
```

<a id="sym-2033990"></a>

## absl::types_internal::ExpectOrderedEquivalenceClasses::Impl::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 866 · function

```
void absl::types_internal::ExpectOrderedEquivalenceClasses::Impl::operator ()(SmallGenerator small_gen) const
```

AST · строки 866–871

```
867 Вызывает (ForEachTupleElement)( ExpectBiggerGeneratorThanEqClasses<T, Prof, SmallGenerator>{small_gen, errors}, big_eq_classes)
```

<a id="sym-2033991"></a>

## absl::types_internal::ExpectOrderedEquivalenceClasses::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 880 · function

```
void absl::types_internal::ExpectOrderedEquivalenceClasses::operator ()(SmallEqClass small_eq_class,BigEqClasses...big_eq_classes) const
```

AST · строки 880–888

```
882 Вызывает (ForEachTupleElement)( Impl<BigEqClasses...>{std::make_tuple(absl::move(big_eq_classes)...), errors}, small_eq_class.generators)
887 Вызывает (*this)(absl::move(big_eq_classes)...)
```

<a id="sym-2033992"></a>

## absl::types_internal::ExpectOrderedEquivalenceClasses::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 891 · function

```
void absl::types_internal::ExpectOrderedEquivalenceClasses::operator ()() const
```

AST · строки 891–891

```
891 Пустое тело функции.
```

<a id="sym-2033993"></a>

## absl::types_internal::ExpectHashable::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 900 · function

```
void absl::types_internal::ExpectHashable::operator ()() const
```

AST · строки 900–902

```
901 Вызывает ExpectModelOfHashable<T, MinProf, MaxProf>(errors)
```

<a id="sym-2033994"></a>

## absl::types_internal::ExpectModels::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 911 · function

```
void absl::types_internal::ExpectModels::operator ()(ConformanceErrors * errors) const
```

AST · строки 911–929

```
912 Вызывает ExpectModelOfDefaultConstructible<T, MinProf, MaxProf>(errors)
913 Вызывает ExpectModelOfMoveConstructible<T, MinProf, MaxProf>(errors)
914 Вызывает ExpectModelOfCopyConstructible<T, MinProf, MaxProf>(errors)
915 Вызывает ExpectModelOfMoveAssignable<T, MinProf, MaxProf>(errors)
916 Вызывает ExpectModelOfCopyAssignable<T, MinProf, MaxProf>(errors)
917 Вызывает ExpectModelOfDestructible<T, MinProf, MaxProf>(errors)
918 Вызывает ExpectModelOfEqualityComparable<T, MinProf, MaxProf>(errors)
919 Вызывает ExpectModelOfInequalityComparable<T, MinProf, MaxProf>(errors)
920 Вызывает ExpectModelOfLessThanComparable<T, MinProf, MaxProf>(errors)
921 Вызывает ExpectModelOfLessEqualComparable<T, MinProf, MaxProf>(errors)
922 Вызывает ExpectModelOfGreaterEqualComparable<T, MinProf, MaxProf>(errors)
923 Вызывает ExpectModelOfGreaterThanComparable<T, MinProf, MaxProf>(errors)
924 Вызывает ExpectModelOfSwappable<T, MinProf, MaxProf>(errors)
927 Вызывает If<!poisoned_hash_fails_instantiation()>::Invoke( ExpectHashable<T, MinProf, MaxProf>{errors})
```

<a id="sym-2033995"></a>

## absl::types_internal::ExpectRegularityImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 957 · function

```
ConformanceErrors absl::types_internal::ExpectRegularityImpl(OrderedEquivalenceClasses<EqClasses...> vals)
```

AST · строки 957–999

```
959 Объявляет — ConformanceErrors errors((NameOf<T>()));
961 Вызывает If<!constexpr_instantiation_when_unevaluated()>::Invoke( ExpectModels<T, MinProf, MaxProf>(), &errors)
964 Операция — using minimal_profile = typename absl::conditional_t< constexpr_instantiation_when_unevaluated(), Always<LogicalProf>, MinimalCheckableProfile<LogicalProf, T>>::type;
968 Вызывает If<PropertiesOfT<minimal_profile>::is_default_constructible>::Invoke( ExpectDefaultConstructWithDestruct<T>{&errors})
977 Вызывает (ForEachTupleElement)( ExpectEquivalenceClassComparisons<T, minimal_profile>{&errors}, vals.eq_classes)
984 Вызывает absl::apply( ExpectOrderedEquivalenceClassesComparisons<T, minimal_profile>{&errors}, vals.eq_classes)
992 Вызывает (ForEachTupleElement)(ExpectEquivalenceClass<T, minimal_profile>{&errors}, vals.eq_classes)
995 Вызывает absl::apply(ExpectOrderedEquivalenceClasses<T, minimal_profile>{&errors}, vals.eq_classes)
998 Возвращает errors
```

<a id="sym-2033996"></a>

## absl::types_internal::ExpectConformanceOf::initializer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 1164 · function

```
ABSL_MUST_USE_RESULT ExpectConformanceOf<ExpectSuccess,T,EqClasses...,EquivalenceClassType<Fun>> absl::types_internal::ExpectConformanceOf::initializer(GeneratorType<Fun> fun)
```

AST · строки 1164–1169

```
1165 Возвращает { {std::tuple_cat(absl::move(ordered_vals.eq_classes), std::make_tuple((EquivalenceClass)(absl::move(fun))))}, std::move(expected_failed_tests)}
```

<a id="sym-2033997"></a>

## absl::types_internal::ExpectConformanceOf::due_to

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 1177 · function

```
ABSL_MUST_USE_RESULT ExpectConformanceOf<ExpectSuccess,T,EqClasses...> absl::types_internal::ExpectConformanceOf::due_to(TestNames &&...test_names)
```

AST · строки 1177–1182

```
1178 Вызывает (InsertEach)(&expected_failed_tests, absl::AsciiStrToLower(absl::string_view(test_names))...)
1181 Возвращает {absl::move(ordered_vals), std::move(expected_failed_tests)}
```

<a id="sym-2033998"></a>

## absl::types_internal::ExpectConformanceOf::due_to

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 1190 · function

```
ABSL_MUST_USE_RESULT ExpectConformanceOf<ExpectSuccess,T,EqClasses...> absl::types_internal::ExpectConformanceOf::due_to(TestNames &&...test_names)
```

AST · строки 1190–1196

```
1193 Операция — static_assert(!ExpectSuccess, "DUE_TO cannot be called when conformance is expected -- did " "you mean to use ASSERT_NONCONFORMANCE_OF?");
```

<a id="sym-2033999"></a>

## absl::types_internal::ExpectConformanceOf::dont_class_directly_stateful_initializer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 1210 · function

```
ABSL_MUST_USE_RESULT ExpectConformanceOf<ExpectSuccess,T,EqClasses...,EquivalenceClassType<Fun>> absl::types_internal::ExpectConformanceOf::dont_class_directly_stateful_initializer(GeneratorType<Fun> fun)
```

AST · строки 1210–1215

```
1211 Возвращает { {std::tuple_cat(absl::move(ordered_vals.eq_classes), std::make_tuple((EquivalenceClass)(absl::move(fun))))}, std::move(expected_failed_tests)}
```

<a id="sym-2034000"></a>

## absl::types_internal::ExpectConformanceOf::equivalence_class

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/types/internal/conformance_testing.h, строка 1225 · function

```
ABSL_MUST_USE_RESULT ExpectConformanceOf<ExpectSuccess,T,EqClasses...,EquivalenceClassType<Funs...>> absl::types_internal::ExpectConformanceOf::equivalence_class(GeneratorType<Funs>...funs)
```

AST · строки 1225–1230

```
1226 Возвращает {{std::tuple_cat( absl::move(ordered_vals.eq_classes), std::make_tuple((EquivalenceClass)(absl::move(funs)...)))}, std::move(expected_failed_tests)}
```

