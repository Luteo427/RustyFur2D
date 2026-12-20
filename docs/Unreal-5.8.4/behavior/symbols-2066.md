# Записи 2065001–2066000

[По модулям](README.md) · [Предыдущий том](symbols-2065.md) · [Следующий том](symbols-2067.md)

<a id="sym-2065001"></a>

## testing::ThrowingValue::operator ^

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 458 · function

```
ThrowingValue testing::ThrowingValue::operator ^(const ThrowingValue & other) const
```

AST · строки 458–461

```
459 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
460 Возвращает ThrowingValue(dummy_ ^ other.dummy_, nothrow_ctor)
```

<a id="sym-2065002"></a>

## testing::ThrowingValue::operator +=

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 464 · function

```
ThrowingValue & testing::ThrowingValue::operator +=(const ThrowingValue & other)
```

Границы Ctags · строки 464–468

```
465 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
466 Обновляет dummy_ операцией += с other.dummy_
467 Возвращает *this
```

<a id="sym-2065003"></a>

## testing::ThrowingValue::operator -=

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 470 · function

```
ThrowingValue & testing::ThrowingValue::operator -=(const ThrowingValue & other)
```

Границы Ctags · строки 470–474

```
471 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
472 Обновляет dummy_ операцией -= с other.dummy_
473 Возвращает *this
```

<a id="sym-2065004"></a>

## testing::ThrowingValue::operator *=

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 476 · function

```
ThrowingValue & testing::ThrowingValue::operator *=(const ThrowingValue & other)
```

Границы Ctags · строки 476–480

```
477 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
478 Обновляет dummy_ операцией *= с other.dummy_
479 Возвращает *this
```

<a id="sym-2065005"></a>

## testing::ThrowingValue::operator /=

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 482 · function

```
ThrowingValue & testing::ThrowingValue::operator /=(const ThrowingValue & other)
```

Границы Ctags · строки 482–486

```
483 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
484 Обновляет dummy_ операцией /= с other.dummy_
485 Возвращает *this
```

<a id="sym-2065006"></a>

## testing::ThrowingValue::operator %=

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 488 · function

```
ThrowingValue & testing::ThrowingValue::operator %=(const ThrowingValue & other)
```

Границы Ctags · строки 488–492

```
489 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
490 Обновляет dummy_ операцией %= с other.dummy_
491 Возвращает *this
```

<a id="sym-2065007"></a>

## testing::ThrowingValue::operator &=

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 494 · function

```
ThrowingValue & testing::ThrowingValue::operator &=(const ThrowingValue & other)
```

Границы Ctags · строки 494–498

```
495 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
496 Обновляет dummy_ операцией &= с other.dummy_
497 Возвращает *this
```

<a id="sym-2065008"></a>

## testing::ThrowingValue::operator |=

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 500 · function

```
ThrowingValue & testing::ThrowingValue::operator |=(const ThrowingValue & other)
```

Границы Ctags · строки 500–504

```
501 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
502 Обновляет dummy_ операцией |= с other.dummy_
503 Возвращает *this
```

<a id="sym-2065009"></a>

## testing::ThrowingValue::operator ^=

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 506 · function

```
ThrowingValue & testing::ThrowingValue::operator ^=(const ThrowingValue & other)
```

Границы Ctags · строки 506–510

```
507 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
508 Обновляет dummy_ операцией ^= с other.dummy_
509 Возвращает *this
```

<a id="sym-2065010"></a>

## testing::ThrowingValue::operator <<=

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 512 · function

```
ThrowingValue & testing::ThrowingValue::operator <<=(int shift)
```

Границы Ctags · строки 512–516

```
513 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
514 Обновляет dummy_ операцией <<= с shift
515 Возвращает *this
```

<a id="sym-2065011"></a>

## testing::ThrowingValue::operator >>=

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 518 · function

```
ThrowingValue & testing::ThrowingValue::operator >>=(int shift)
```

Границы Ctags · строки 518–522

```
519 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
520 Обновляет dummy_ операцией >>= с shift
521 Возвращает *this
```

<a id="sym-2065012"></a>

## testing::ThrowingValue::operator &

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 525 · prototype

```
void testing::ThrowingValue::operator &() const
```

Явное объявление · строки 525–525

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2065013"></a>

## testing::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 528 · function

```
std::ostream & testing::operator <<(std::ostream & os,const ThrowingValue & tv)
```

Границы Ctags · строки 528–531

```
529 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
530 Возвращает os << GetInstanceString(tv.dummy_)
```

<a id="sym-2065014"></a>

## testing::operator >>

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 533 · function

```
std::istream & testing::operator >>(std::istream & is,const ThrowingValue &)
```

Границы Ctags · строки 533–536

```
534 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
535 Возвращает is
```

<a id="sym-2065015"></a>

## testing::ThrowingValue::operator new

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 539 · function

```
void * testing::ThrowingValue::operator new(size_t s)
```

AST · строки 539–545

```
541 Если (!IsSpecified(TypeSpec::kNoThrowNew))
542   Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION, true)
544 Возвращает ::operator new(s)
```

<a id="sym-2065016"></a>

## testing::ThrowingValue::operator new[]

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 547 · function

```
void * testing::ThrowingValue::operator new[](size_t s)
```

AST · строки 547–553

```
549 Если (!IsSpecified(TypeSpec::kNoThrowNew))
550   Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION, true)
552 Возвращает ::operator new[](s)
```

<a id="sym-2065017"></a>

## testing::ThrowingValue::operator new

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 556 · function

```
void * testing::ThrowingValue::operator new(size_t s,Args &&...args)
```

AST · строки 556–562

```
558 Если (!IsSpecified(TypeSpec::kNoThrowNew))
559   Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION, true)
561 Возвращает ::operator new(s, std::forward<Args>(args)...)
```

<a id="sym-2065018"></a>

## testing::ThrowingValue::operator new[]

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 565 · function

```
void * testing::ThrowingValue::operator new[](size_t s,Args &&...args)
```

AST · строки 565–571

```
567 Если (!IsSpecified(TypeSpec::kNoThrowNew))
568   Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION, true)
570 Возвращает ::operator new[](s, std::forward<Args>(args)...)
```

<a id="sym-2065019"></a>

## testing::ThrowingValue::operator delete

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 575 · function

```
void testing::ThrowingValue::operator delete(void * p)
```

AST · строки 575–575

```
575 Вызывает ::operator delete(p)
```

<a id="sym-2065020"></a>

## testing::ThrowingValue::operator delete

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 578 · function

```
void testing::ThrowingValue::operator delete(void * p,Args &&...args)
```

AST · строки 578–580

```
579 Вызывает ::operator delete(p, std::forward<Args>(args)...)
```

<a id="sym-2065021"></a>

## testing::ThrowingValue::operator delete[]

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 582 · function

```
void testing::ThrowingValue::operator delete[](void * p)
```

AST · строки 582–582

```
582 Возвращает ::operator delete[](p)
```

<a id="sym-2065022"></a>

## testing::ThrowingValue::operator delete[]

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 585 · function

```
void testing::ThrowingValue::operator delete[](void * p,Args &&...args)
```

AST · строки 585–587

```
586 Возвращает ::operator delete[](p, std::forward<Args>(args)...)
```

<a id="sym-2065023"></a>

## testing::ThrowingValue::Get

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 591 · function

```
int & testing::ThrowingValue::Get()
```

Границы Ctags · строки 591–591

```
591 Возвращает dummy_
```

<a id="sym-2065024"></a>

## testing::ThrowingValue::Get

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 592 · function

```
const int & testing::ThrowingValue::Get() const
```

Границы Ctags · строки 592–592

```
592 Возвращает dummy_
```

<a id="sym-2065025"></a>

## testing::ThrowingValue::GetInstanceString

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 595 · function

```
std::string testing::ThrowingValue::GetInstanceString(int dummy)
```

AST · строки 595–599

```
596 Возвращает absl::StrCat("ThrowingValue<", exceptions_internal::GetSpecString(Spec), ">(", dummy, ")")
```

<a id="sym-2065026"></a>

## testing::operator ,

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 606 · prototype

```
void testing::operator ,(const ThrowingValue<Spec> &,T &&)
```

Явное объявление · строки 606–606

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2065027"></a>

## testing::operator ,

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 608 · prototype

```
void testing::operator ,(T &&,const ThrowingValue<Spec> &)
```

Явное объявление · строки 608–608

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2065028"></a>

## testing::ThrowingAllocator::IsSpecified

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 631 · function

```
bool testing::ThrowingAllocator::IsSpecified(AllocSpec spec)
```

AST · строки 631–633

```
632 Возвращает static_cast<bool>(Spec & spec)
```

<a id="sym-2065029"></a>

## testing::ThrowingAllocator::ThrowingAllocator

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 653 · function

```
testing::ThrowingAllocator::ThrowingAllocator()
```

AST · строки 653–656

```
653 Инициализирует — : TrackedObject(GetInstanceString(next_id_))
654 Вызывает exceptions_internal::MaybeThrow(ABSL_PRETTY_FUNCTION)
655 Записывает в dummy_ значение std::make_shared<const int>(next_id_++)
```

<a id="sym-2065030"></a>

## testing::ThrowingAllocator::ThrowingAllocator

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 659 · function

```
testing::ThrowingAllocator::ThrowingAllocator(const ThrowingAllocator<U,Spec> & other)
```

AST · строки 659–661

```
660 Инициализирует — : TrackedObject(GetInstanceString(*other.State())), dummy_(other.State())
661 Пустое тело функции.
```

<a id="sym-2065031"></a>

## testing::ThrowingAllocator::ThrowingAllocator

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 665 · function

```
testing::ThrowingAllocator::ThrowingAllocator(const ThrowingAllocator & other)
```

AST · строки 665–667

```
666 Инициализирует — : TrackedObject(GetInstanceString(*other.State())), dummy_(other.State())
667 Пустое тело функции.
```

<a id="sym-2065032"></a>

## testing::ThrowingAllocator::ThrowingAllocator

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 670 · function

```
testing::ThrowingAllocator::ThrowingAllocator(ThrowingAllocator<U,Spec> && other)
```

AST · строки 670–672

```
671 Инициализирует — : TrackedObject(GetInstanceString(*other.State())), dummy_(std::move(other.State()))
672 Пустое тело функции.
```

<a id="sym-2065033"></a>

## testing::ThrowingAllocator::ThrowingAllocator

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 674 · function

```
testing::ThrowingAllocator::ThrowingAllocator(ThrowingAllocator && other)
```

AST · строки 674–676

```
675 Инициализирует — : TrackedObject(GetInstanceString(*other.State())), dummy_(std::move(other.State()))
676 Пустое тело функции.
```

<a id="sym-2065034"></a>

## testing::ThrowingAllocator::~ThrowingAllocator

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 678 · prototype

```
testing::ThrowingAllocator::~ThrowingAllocator()
```

Явное объявление · строки 678–678

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2065035"></a>

## testing::ThrowingAllocator::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 680 · function

```
ThrowingAllocator & testing::ThrowingAllocator::operator =(const ThrowingAllocator & other)
```

Границы Ctags · строки 680–683

```
681 Записывает в dummy_ значение other.State()
682 Возвращает *this
```

<a id="sym-2065036"></a>

## testing::ThrowingAllocator::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 686 · function

```
ThrowingAllocator & testing::ThrowingAllocator::operator =(const ThrowingAllocator<U,Spec> & other)
```

Границы Ctags · строки 686–690

```
688 Записывает в dummy_ значение other.State()
689 Возвращает *this
```

<a id="sym-2065037"></a>

## testing::ThrowingAllocator::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 693 · function

```
ThrowingAllocator & testing::ThrowingAllocator::operator =(ThrowingAllocator<U,Spec> && other)
```

Границы Ctags · строки 693–696

```
694 Записывает в dummy_ значение std::move(other.State())
695 Возвращает *this
```

<a id="sym-2065038"></a>

## testing::ThrowingAllocator::allocate

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 703 · function

```
pointer testing::ThrowingAllocator::allocate(size_type n)
```

AST · строки 703–707

```
705 Вызывает ReadStateAndMaybeThrow(ABSL_PRETTY_FUNCTION)
706 Возвращает static_cast<pointer>(::operator new(n * sizeof(T)))
```

<a id="sym-2065039"></a>

## testing::ThrowingAllocator::allocate

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 709 · function

```
pointer testing::ThrowingAllocator::allocate(size_type n,const_void_pointer)
```

Возвращает результат allocate с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 709–712

```
711 Возвращает allocate(n)
```

<a id="sym-2065040"></a>

## testing::ThrowingAllocator::deallocate

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 714 · function

```
void testing::ThrowingAllocator::deallocate(pointer ptr,size_type)
```

AST · строки 714–717

```
715 Вызывает ReadState()
716 Вызывает ::operator delete(static_cast<void*>(ptr))
```

<a id="sym-2065041"></a>

## testing::ThrowingAllocator::construct

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 720 · function

```
void testing::ThrowingAllocator::construct(U * ptr,Args &&...args)
```

AST · строки 720–724

```
722 Вызывает ReadStateAndMaybeThrow(ABSL_PRETTY_FUNCTION)
723 Операция — ::new (static_cast<void*>(ptr)) U(std::forward<Args>(args)...)
```

<a id="sym-2065042"></a>

## testing::ThrowingAllocator::destroy

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 727 · function

```
void testing::ThrowingAllocator::destroy(U * p)
```

AST · строки 727–730

```
728 Вызывает ReadState()
729 Вызывает p->~U()
```

<a id="sym-2065043"></a>

## testing::ThrowingAllocator::max_size

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 732 · function

```
size_type testing::ThrowingAllocator::max_size() const
```

AST · строки 732–734

```
733 Возвращает (std::numeric_limits<difference_type>::max)() / sizeof(value_type)
```

<a id="sym-2065044"></a>

## testing::ThrowingAllocator::select_on_container_copy_construction

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 736 · function

```
ThrowingAllocator testing::ThrowingAllocator::select_on_container_copy_construction()
```

AST · строки 736–740

```
738 Вызывает ReadStateAndMaybeThrow(ABSL_PRETTY_FUNCTION)
739 Возвращает *this
```

<a id="sym-2065045"></a>

## testing::ThrowingAllocator::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 743 · function

```
bool testing::ThrowingAllocator::operator ==(const ThrowingAllocator<U,Spec> & other) const
```

Результат определяет оператор == для левого операнда dummy_ и правого операнда other.dummy_.

AST · строки 743–745

```
744 Возвращает dummy_ == other.dummy_
```

<a id="sym-2065046"></a>

## testing::ThrowingAllocator::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 748 · function

```
bool testing::ThrowingAllocator::operator !=(const ThrowingAllocator<U,Spec> & other) const
```

Результат определяет оператор != для левого операнда dummy_ и правого операнда other.dummy_.

AST · строки 748–750

```
749 Возвращает dummy_ != other.dummy_
```

<a id="sym-2065047"></a>

## testing::ThrowingAllocator::GetInstanceString

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 756 · function

```
std::string testing::ThrowingAllocator::GetInstanceString(int dummy)
```

AST · строки 756–760

```
757 Возвращает absl::StrCat("ThrowingAllocator<", exceptions_internal::GetSpecString(Spec), ">(", dummy, ")")
```

<a id="sym-2065048"></a>

## testing::ThrowingAllocator::State

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 762 · function

```
const std::shared_ptr<const int> & testing::ThrowingAllocator::State() const
```

Границы Ctags · строки 762–762

```
762 Возвращает dummy_
```

<a id="sym-2065049"></a>

## testing::ThrowingAllocator::State

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 763 · function

```
std::shared_ptr<const int> & testing::ThrowingAllocator::State()
```

Границы Ctags · строки 763–763

```
763 Возвращает dummy_
```

<a id="sym-2065050"></a>

## testing::ThrowingAllocator::ReadState

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 765 · function

```
void testing::ThrowingAllocator::ReadState()
```

AST · строки 765–769

```
768 Если (*dummy_ < 0)
768   Вызывает std::abort()
```

<a id="sym-2065051"></a>

## testing::ThrowingAllocator::ReadStateAndMaybeThrow

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 771 · function

```
void testing::ThrowingAllocator::ReadStateAndMaybeThrow(absl::string_view msg) const
```

AST · строки 771–776

```
772 Если (!IsSpecified(AllocSpec::kNoThrowAllocate))
773   Вызывает exceptions_internal::MaybeThrow( absl::Substitute("Allocator id $0 threw from $1", *dummy_, msg))
```

<a id="sym-2065052"></a>

## testing::TestThrowingCtor

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 789 · function

```
void testing::TestThrowingCtor(Args &&...args)
```

AST · строки 789–803

```
790 Объявляет — struct Cleanup { ~Cleanup() { exceptions_internal::UnsetCountdown(); } } c;
793 Цикл — for (int count = 0;; ++count)
794   Объявляет — exceptions_internal::ConstructorTracker ct(count);
795   Вызывает exceptions_internal::SetCountdown(count)
796   Защищённый блок — try
797     Объявляет — T temp(std::forward<Args>(args)...);
798     Вызывает static_cast<void>(temp)
799     Выходит из ближайшего цикла или switch — break;
800     Обработчик исключения — catch (const exceptions_internal::TestException&)
```

<a id="sym-2065053"></a>

## testing::TestThrowingCtor::Cleanup::~Cleanup

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 791 · function

```
testing::TestThrowingCtor::Cleanup::~Cleanup()
```

Передаёт управление exceptions_internal::UnsetCountdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 791–791

```
791 Вызывает exceptions_internal::UnsetCountdown()
```

<a id="sym-2065054"></a>

## testing::TestNothrowOp

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 809 · function

```
testing::AssertionResult testing::TestNothrowOp(const Operation & operation)
```

AST · строки 809–826

```
810 Объявляет — struct Cleanup { Cleanup() { exceptions_internal::SetCountdown(); } ~Cleanup() { exceptions_internal::UnsetCountdown(); } } c;
814 Защищённый блок — try
815   Вызывает operation()
816   Возвращает testing::AssertionSuccess()
817   Обработчик исключения — catch (const exceptions_internal::TestException&)
818     Возвращает testing::AssertionFailure() << "TestException thrown during call to operation() when nothrow " "guarantee was expected."
821   Обработчик исключения — catch (...)
822     Возвращает testing::AssertionFailure() << "Unknown exception thrown during call to operation() when " "nothrow guarantee was expected."
```

<a id="sym-2065055"></a>

## testing::TestNothrowOp::Cleanup::Cleanup

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 811 · function

```
testing::TestNothrowOp::Cleanup::Cleanup()
```

Передаёт управление exceptions_internal::SetCountdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 811–811

```
811 Вызывает exceptions_internal::SetCountdown()
```

<a id="sym-2065056"></a>

## testing::TestNothrowOp::Cleanup::~Cleanup

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 812 · function

```
testing::TestNothrowOp::Cleanup::~Cleanup()
```

Передаёт управление exceptions_internal::UnsetCountdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 812–812

```
812 Вызывает exceptions_internal::UnsetCountdown()
```

<a id="sym-2065057"></a>

## testing::exceptions_internal::DefaultFactory::DefaultFactory

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 836 · function

```
testing::exceptions_internal::DefaultFactory::DefaultFactory(const T & t)
```

AST · строки 836–836

```
836 Инициализирует — : t_(t)
836 Пустое тело функции.
```

<a id="sym-2065058"></a>

## testing::exceptions_internal::DefaultFactory::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 837 · function

```
std::unique_ptr<T> testing::exceptions_internal::DefaultFactory::operator ()() const
```

AST · строки 837–837

```
837 Возвращает absl::make_unique<T>(t_)
```

<a id="sym-2065059"></a>

## testing::MakeExceptionSafetyTester

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 865 · prototype

```
exceptions_internal::ExceptionSafetyTestBuilder<> testing::MakeExceptionSafetyTester()
```

Комментарий исходника

```
Constructs an empty ExceptionSafetyTestBuilder. All
ExceptionSafetyTestBuilder objects are immutable and all With[thing] mutation
methods return new instances of ExceptionSafetyTestBuilder.

In order to test a T for exception safety, a factory for that T, a testable
operation, and at least one contract callback returning an assertion
result must be applied using the respective methods.
```

<a id="sym-2065060"></a>

## testing::exceptions_internal::ExceptionSafetyTest::ExceptionSafetyTest

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 895 · function

```
testing::exceptions_internal::ExceptionSafetyTest::ExceptionSafetyTest(const Factory & f,const Operation & op,const Contracts &...contracts)
```

AST · строки 895–897

```
897 Инициализирует — : factory_(f), operation_(op), contracts_{WrapContract(contracts)...}
897 Пустое тело функции.
```

<a id="sym-2065061"></a>

## testing::exceptions_internal::ExceptionSafetyTest::Test

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 899 · function

```
AssertionResult testing::exceptions_internal::ExceptionSafetyTest::Test() const
```

AST · строки 899–920

```
900 Цикл — for (int count = 0;; ++count)
901   Объявляет — exceptions_internal::ConstructorTracker ct(count);
903   Перебор — for (const auto& contract : contracts_)
904     Объявляет — auto t_ptr = factory_();
905     Защищённый блок — try
906       Вызывает SetCountdown(count)
907       Вызывает operation_(t_ptr.get())
911       Вызывает UnsetCountdown()
912       Возвращает AssertionSuccess()
913       Обработчик исключения — catch (const exceptions_internal::TestException& e)
914         Если (!contract(t_ptr.get()))
915           Возвращает AssertionFailure() << e.what() << " failed contract check"
```

<a id="sym-2065062"></a>

## testing::exceptions_internal::ExceptionSafetyTest::WrapContract

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 924 · function

```
Contract testing::exceptions_internal::ExceptionSafetyTest::WrapContract(const ContractFn & contract)
```

AST · строки 924–926

```
925 Возвращает [contract](T* t_ptr) { return AssertionResult(contract(t_ptr)); }
```

<a id="sym-2065063"></a>

## testing::exceptions_internal::ExceptionSafetyTest::WrapContract::__anon2181d7850102

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 925 · function

```
testing::exceptions_internal::ExceptionSafetyTest::WrapContract::__anon2181d7850102(T* t_ptr)
```

Лямбда AST · строки 925–925

```
925 Захват лямбды — [contract]
925 Возвращает AssertionResult(contract(t_ptr))
```

<a id="sym-2065064"></a>

## testing::exceptions_internal::ExceptionSafetyTest::WrapContract

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 928 · function

```
Contract testing::exceptions_internal::ExceptionSafetyTest::WrapContract(StrongGuaranteeTagType)
```

AST · строки 928–930

```
929 Возвращает [this](T* t_ptr) { return AssertionResult(*factory_() == *t_ptr); }
```

<a id="sym-2065065"></a>

## testing::exceptions_internal::ExceptionSafetyTest::WrapContract::__anon2181d7850202

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 929 · function

```
testing::exceptions_internal::ExceptionSafetyTest::WrapContract::__anon2181d7850202(T* t_ptr)
```

Лямбда AST · строки 929–929

```
929 Захват лямбды — [this]
929 Возвращает AssertionResult(*factory_() == *t_ptr)
```

<a id="sym-2065066"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::WithInitialValue

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 985 · function

```
ExceptionSafetyTestBuilder<DefaultFactory<T>,Operation,Contracts...> testing::exceptions_internal::ExceptionSafetyTestBuilder::WithInitialValue(const T & t) const
```

AST · строки 985–987

```
986 Возвращает WithFactory(DefaultFactory<T>(t))
```

<a id="sym-2065067"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::WithFactory

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 998 · function

```
ExceptionSafetyTestBuilder<absl::decay_t<NewFactory>,Operation,Contracts...> testing::exceptions_internal::ExceptionSafetyTestBuilder::WithFactory(const NewFactory & new_factory) const
```

AST · строки 998–1000

```
999 Возвращает {new_factory, operation_, contracts_}
```

<a id="sym-2065068"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::WithOperation

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 1009 · function

```
ExceptionSafetyTestBuilder<Factory,absl::decay_t<NewOperation>,Contracts...> testing::exceptions_internal::ExceptionSafetyTestBuilder::WithOperation(const NewOperation & new_operation) const
```

AST · строки 1009–1011

```
1010 Возвращает {factory_, new_operation, contracts_}
```

<a id="sym-2065069"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::WithContracts

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 1029 · function

```
ExceptionSafetyTestBuilder<Factory,Operation,Contracts...,absl::decay_t<MoreContracts>...> testing::exceptions_internal::ExceptionSafetyTestBuilder::WithContracts(const MoreContracts &...more_contracts) const
```

AST · строки 1029–1034

```
1030 Возвращает { factory_, operation_, std::tuple_cat(contracts_, std::tuple<absl::decay_t<MoreContracts>...>( more_contracts...))}
```

<a id="sym-2065070"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::Test

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 1055 · function

```
testing::AssertionResult testing::exceptions_internal::ExceptionSafetyTestBuilder::Test(const NewOperation & new_operation) const
```

AST · строки 1055–1057

```
1056 Возвращает TestImpl(new_operation, absl::index_sequence_for<Contracts...>())
```

<a id="sym-2065071"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::Test

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 1074 · function

```
testing::AssertionResult testing::exceptions_internal::ExceptionSafetyTestBuilder::Test() const
```

Возвращает результат Test с аргументами operation_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1074–1076

```
1075 Возвращает Test(operation_)
```

<a id="sym-2065072"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::ExceptionSafetyTestBuilder

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 1084 · function

```
testing::exceptions_internal::ExceptionSafetyTestBuilder::ExceptionSafetyTestBuilder()
```

AST · строки 1084–1084

```
1084 Пустое тело функции.
```

<a id="sym-2065073"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::ExceptionSafetyTestBuilder

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 1086 · function

```
testing::exceptions_internal::ExceptionSafetyTestBuilder::ExceptionSafetyTestBuilder(const Factory & f,const Operation & o,const std::tuple<Contracts...> & i)
```

AST · строки 1086–1088

```
1088 Инициализирует — : factory_(f), operation_(o), contracts_(i)
1088 Пустое тело функции.
```

<a id="sym-2065074"></a>

## testing::exceptions_internal::ExceptionSafetyTestBuilder::TestImpl

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/exception_safety_testing.h, строка 1091 · function

```
testing::AssertionResult testing::exceptions_internal::ExceptionSafetyTestBuilder::TestImpl(SelectedOperation selected_operation,absl::index_sequence<Indices...>) const
```

AST · строки 1091–1096

```
1093 Возвращает ExceptionSafetyTest<FactoryElementType<Factory>>( factory_, selected_operation, std::get<Indices>(contracts_)...) .Test()
```

<a id="sym-2065075"></a>

## absl::base_internal::FastTypeId

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/fast_type_id.h, строка 42 · function

```
FastTypeIdType absl::base_internal::FastTypeId()
```

AST · строки 42–44

```
43 Возвращает &FastTypeTag<Type>::dummy_var
```

<a id="sym-2065076"></a>

## absl::base_internal::HideMask

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/hide_ptr.h, строка 28 · function

```
uintptr_t absl::base_internal::HideMask()
```

AST · строки 28–30

```
29 Возвращает (uintptr_t{0xF03A5F7BU} << (sizeof(uintptr_t) - 4) * 8) | 0xF03A5F7BU
```

<a id="sym-2065077"></a>

## absl::base_internal::HidePtr

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/hide_ptr.h, строка 36 · function

```
uintptr_t absl::base_internal::HidePtr(T * ptr)
```

AST · строки 36–38

```
37 Возвращает reinterpret_cast<uintptr_t>(ptr) ^ HideMask()
```

<a id="sym-2065078"></a>

## absl::base_internal::UnhidePtr

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/hide_ptr.h, строка 43 · function

```
T * absl::base_internal::UnhidePtr(uintptr_t hidden)
```

AST · строки 43–45

```
44 Возвращает reinterpret_cast<T*>(hidden ^ HideMask())
```

<a id="sym-2065079"></a>

## absl::inline_variable_testing_internal::ABSL_INTERNAL_INLINE_CONSTEXPR

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/inline_variable_testing.h, строка 34 · prototype

```
absl::inline_variable_testing_internal::ABSL_INTERNAL_INLINE_CONSTEXPR(void (*)(),inline_variable_fun_ptr,nullptr)
```

[Одноимённые определения макроса](macros.md#macro-11)

<a id="sym-2065080"></a>

## absl::inline_variable_testing_internal::get_foo_a

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/inline_variable_testing.h, строка 36 · prototype

```
const Foo & absl::inline_variable_testing_internal::get_foo_a()
```

Реализация для этой записи пока не установлена.

<a id="sym-2065081"></a>

## absl::inline_variable_testing_internal::get_foo_b

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/inline_variable_testing.h, строка 37 · prototype

```
const Foo & absl::inline_variable_testing_internal::get_foo_b()
```

Реализация для этой записи пока не установлена.

<a id="sym-2065082"></a>

## absl::inline_variable_testing_internal::get_int_a

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/inline_variable_testing.h, строка 39 · prototype

```
const int & absl::inline_variable_testing_internal::get_int_a()
```

Реализация для этой записи пока не установлена.

<a id="sym-2065083"></a>

## absl::inline_variable_testing_internal::get_int_b

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/inline_variable_testing.h, строка 40 · prototype

```
const int & absl::inline_variable_testing_internal::get_int_b()
```

Реализация для этой записи пока не установлена.

<a id="sym-2065084"></a>

## absl::base_internal::MemFunAndRef::Invoke

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/invoke.h, строка 104 · function

```
decltype((std::declval<Obj> ().* std::declval<MemFun> ())(std::declval<Args> ()...)) absl::base_internal::MemFunAndRef::Invoke(MemFun && mem_fun,Obj && obj,Args &&...args)
```

AST · строки 104–117

```
107 Ветка препроцессора — #if ABSL_INTERNAL_HAVE_MIN_GNUC_VERSION(11, 0)
108   Операция — #pragma GCC diagnostic push
109   Операция — #pragma GCC diagnostic ignored "-Warray-bounds"
110   Операция — #pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
112 Возвращает (std::forward<Obj>(obj).* std::forward<MemFun>(mem_fun))(std::forward<Args>(args)...)
114 Ветка препроцессора — #if ABSL_INTERNAL_HAVE_MIN_GNUC_VERSION(11, 0)
115   Операция — #pragma GCC diagnostic pop
```

<a id="sym-2065085"></a>

## absl::base_internal::MemFunAndPtr::Invoke

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/invoke.h, строка 135 · function

```
decltype(((* std::declval<Ptr> ()).* std::declval<MemFun> ())(std::declval<Args> ()...)) absl::base_internal::MemFunAndPtr::Invoke(MemFun && mem_fun,Ptr && ptr,Args &&...args)
```

AST · строки 135–138

```
136 Возвращает ((*std::forward<Ptr>(ptr)).* std::forward<MemFun>(mem_fun))(std::forward<Args>(args)...)
```

<a id="sym-2065086"></a>

## absl::base_internal::DataMemAndRef::Invoke

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/invoke.h, строка 154 · function

```
decltype(std::declval<Ref> ().* std::declval<DataMem> ()) absl::base_internal::DataMemAndRef::Invoke(DataMem && data_mem,Ref && ref)
```

AST · строки 154–157

```
156 Возвращает std::forward<Ref>(ref).*std::forward<DataMem>(data_mem)
```

<a id="sym-2065087"></a>

## absl::base_internal::DataMemAndPtr::Invoke

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/invoke.h, строка 172 · function

```
decltype((* std::declval<Ptr> ()).* std::declval<DataMem> ()) absl::base_internal::DataMemAndPtr::Invoke(DataMem && data_mem,Ptr && ptr)
```

AST · строки 172–175

```
174 Возвращает (*std::forward<Ptr>(ptr)).*std::forward<DataMem>(data_mem)
```

<a id="sym-2065088"></a>

## absl::base_internal::Callable::Invoke

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/invoke.h, строка 183 · function

```
decltype(std::declval<F> ()(std::declval<Args> ()...)) absl::base_internal::Callable::Invoke(F && f,Args &&...args)
```

AST · строки 183–186

```
185 Возвращает std::forward<F>(f)(std::forward<Args>(args)...)
```

<a id="sym-2065089"></a>

## absl::base_internal::invoke

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/invoke.h, строка 211 · function

```
invoke_result_t<F,Args...> absl::base_internal::invoke(F && f,Args &&...args)
```

AST · строки 211–214

```
212 Возвращает Invoker<F, Args...>::type::Invoke(std::forward<F>(f), std::forward<Args>(args)...)
```

<a id="sym-2065090"></a>

## absl::base_internal::LowLevelAlloc::Alloc

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_alloc.h, строка 72 · prototype

```
void * absl::base_internal::LowLevelAlloc::Alloc(size_t request)
```

Комментарий исходника

```
Returns a pointer to a block of at least "request" bytes
that have been newly allocated from the specific arena.
for Alloc() call the DefaultArena() is used.
Returns 0 if passed request==0.
Does not return 0 under other circumstances; it crashes if memory
is not available.
```

<a id="sym-2065091"></a>

## absl::base_internal::LowLevelAlloc::AllocWithArena

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_alloc.h, строка 73 · prototype

```
void * absl::base_internal::LowLevelAlloc::AllocWithArena(size_t request,Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065092"></a>

## absl::base_internal::LowLevelAlloc::Free

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_alloc.h, строка 81 · prototype

```
void absl::base_internal::LowLevelAlloc::Free(void * s)
```

Комментарий исходника

```
Deallocates a region of memory that was previously allocated with
Alloc().   Does nothing if passed 0.   "s" must be either 0,
or must have been returned from a call to Alloc() and not yet passed to
Free() since that call to Alloc().  The space is returned to the arena
from which it was allocated.
```

<a id="sym-2065093"></a>

## absl::base_internal::LowLevelAlloc::NewArena

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_alloc.h, строка 107 · prototype

```
Arena * absl::base_internal::LowLevelAlloc::NewArena(uint32_t flags)
```

Комментарий исходника

```
Construct a new arena.  The allocation of the underlying metadata honors
the provided flags.  For example, the call NewArena(kAsyncSignalSafe)
is itself async-signal-safe, as well as generatating an arena that provides
async-signal-safe Alloc/Free.
```

<a id="sym-2065094"></a>

## absl::base_internal::LowLevelAlloc::DeleteArena

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_alloc.h, строка 114 · prototype

```
bool absl::base_internal::LowLevelAlloc::DeleteArena(Arena * arena)
```

Комментарий исходника

```
Destroys an arena allocated by NewArena and returns true,
provided no allocated blocks remain in the arena.
If allocated blocks remain in the arena, does nothing and
returns false.
It is illegal to attempt to destroy the DefaultArena().
```

<a id="sym-2065095"></a>

## absl::base_internal::LowLevelAlloc::DefaultArena

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_alloc.h, строка 117 · prototype

```
Arena * absl::base_internal::LowLevelAlloc::DefaultArena()
```

Комментарий исходника

```
The default arena that always exists.
```

<a id="sym-2065096"></a>

## absl::base_internal::LowLevelAlloc::LowLevelAlloc

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_alloc.h, строка 120 · prototype

```
absl::base_internal::LowLevelAlloc::LowLevelAlloc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2065097"></a>

## __google_disable_rescheduling

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 28 · prototype

```
bool __google_disable_rescheduling(void)
```

Комментарий исходника

```
The following two declarations exist so SchedulingGuard may friend them with
the appropriate language linkage.  These callbacks allow libc internals, such
as function level statics, to schedule cooperatively when locking.
```

<a id="sym-2065098"></a>

## __google_enable_rescheduling

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 29 · prototype

```
void __google_enable_rescheduling(bool disable_result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065099"></a>

## absl::synchronization_internal::MutexDelay

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 37 · prototype

```
int absl::synchronization_internal::MutexDelay(int32_t c,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065100"></a>

## absl::base_internal::SchedulingGuard::ReschedulingIsAllowed

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 63 · prototype

```
bool absl::base_internal::SchedulingGuard::ReschedulingIsAllowed()
```

[Разбор связанной реализации](symbols-2066.md#sym-2065109)

Комментарий исходника

```
Returns true iff the calling thread may be cooperatively rescheduled.
```

<a id="sym-2065101"></a>

## absl::base_internal::SchedulingGuard::SchedulingGuard

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 64 · prototype

```
absl::base_internal::SchedulingGuard::SchedulingGuard(const SchedulingGuard &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2065102"></a>

## absl::base_internal::SchedulingGuard::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 65 · prototype

```
SchedulingGuard & absl::base_internal::SchedulingGuard::operator =(const SchedulingGuard &)
```

Явное объявление · строки 65–65

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2065103"></a>

## absl::base_internal::SchedulingGuard::DisableRescheduling

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 73 · prototype

```
bool absl::base_internal::SchedulingGuard::DisableRescheduling()
```

[Разбор связанной реализации](symbols-2066.md#sym-2065110)

Комментарий исходника

```
Disable cooperative rescheduling of the calling thread.  It may still
initiate scheduling operations (e.g. wake-ups), however, it may not itself
reschedule.  Nestable.  The returned result is opaque, clients should not
attempt to interpret it.
REQUIRES: Result must be passed to a pairing EnableScheduling().
```

<a id="sym-2065104"></a>

## absl::base_internal::SchedulingGuard::EnableRescheduling

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 78 · prototype

```
void absl::base_internal::SchedulingGuard::EnableRescheduling(bool disable_result)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065111)

Комментарий исходника

```
Marks the end of a rescheduling disabled region, previously started by
DisableRescheduling().
REQUIRES: Pairs with innermost call (and result) of DisableRescheduling().
```

<a id="sym-2065105"></a>

## absl::base_internal::SchedulingGuard::ScopedDisable::ScopedDisable

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 83 · function

```
absl::base_internal::SchedulingGuard::ScopedDisable::ScopedDisable()
```

AST · строки 83–83

```
83 Записывает в disabled значение SchedulingGuard::DisableRescheduling()
```

<a id="sym-2065106"></a>

## absl::base_internal::SchedulingGuard::ScopedDisable::~ScopedDisable

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 84 · function

```
absl::base_internal::SchedulingGuard::ScopedDisable::~ScopedDisable()
```

Передаёт управление SchedulingGuard::EnableRescheduling с аргументами disabled. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает SchedulingGuard::EnableRescheduling(disabled)
```

<a id="sym-2065107"></a>

## absl::base_internal::SchedulingGuard::ScopedEnable::ScopedEnable

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 93 · prototype

```
absl::base_internal::SchedulingGuard::ScopedEnable::ScopedEnable()
```

[Разбор связанной реализации](symbols-2066.md#sym-2065112)

<a id="sym-2065108"></a>

## absl::base_internal::SchedulingGuard::ScopedEnable::~ScopedEnable

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 94 · prototype

```
absl::base_internal::SchedulingGuard::ScopedEnable::~ScopedEnable()
```

[Разбор связанной реализации](symbols-2066.md#sym-2065113)

<a id="sym-2065109"></a>

## absl::base_internal::SchedulingGuard::ReschedulingIsAllowed

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 112 · function

```
bool absl::base_internal::SchedulingGuard::ReschedulingIsAllowed()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–114

```
113 Возвращает false
```

<a id="sym-2065110"></a>

## absl::base_internal::SchedulingGuard::DisableRescheduling

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 116 · function

```
bool absl::base_internal::SchedulingGuard::DisableRescheduling()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–118

```
117 Возвращает false
```

<a id="sym-2065111"></a>

## absl::base_internal::SchedulingGuard::EnableRescheduling

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 120 · function

```
void absl::base_internal::SchedulingGuard::EnableRescheduling(bool)
```

AST · строки 120–122

```
121 Завершает вызов без значения
```

<a id="sym-2065112"></a>

## absl::base_internal::SchedulingGuard::ScopedEnable::ScopedEnable

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 124 · function

```
absl::base_internal::SchedulingGuard::ScopedEnable::ScopedEnable()
```

Границы Ctags · строки 124–125

```
125 Пустое тело функции.
```

<a id="sym-2065113"></a>

## absl::base_internal::SchedulingGuard::ScopedEnable::~ScopedEnable

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/low_level_scheduling.h, строка 126 · function

```
absl::base_internal::SchedulingGuard::ScopedEnable::~ScopedEnable()
```

Передаёт управление ABSL_RAW_CHECK с аргументами scheduling_disabled_depth_ == 0, "disable unused warning". Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 126–128

```
127 Вызывает ABSL_RAW_CHECK(scheduling_disabled_depth_ == 0, "disable unused warning")
```

<a id="sym-2065114"></a>

## absl::base_internal::GetBadPointerInternal

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/poison.h, строка 26 · function

```
void * absl::base_internal::GetBadPointerInternal()
```

AST · строки 26–37

```
30 Объявляет — constexpr uint64_t kBadPtr = 0xBAD0BAD0BAD0BAD0;
31 Объявляет — auto ret = reinterpret_cast<void*>(static_cast<uintptr_t>(kBadPtr));
32 Ветка препроцессора — #ifndef _MSC_VER // MSVC doesn't support inline asm with `volatile`.
34   Операция — asm volatile("" : : "r"(ret) :)
36 Возвращает ret
```

<a id="sym-2065115"></a>

## absl::base_internal::InitializePoisonedPointerInternal

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/poison.h, строка 39 · prototype

```
void * absl::base_internal::InitializePoisonedPointerInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2065116"></a>

## absl::base_internal::get_poisoned_pointer

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/poison.h, строка 41 · function

```
void * absl::base_internal::get_poisoned_pointer()
```

AST · строки 41–53

```
42 Ветка препроцессора — #if defined(NDEBUG) && !defined(ABSL_HAVE_ADDRESS_SANITIZER) && \
46   Возвращает GetBadPointerInternal()
47   Ветка препроцессора — #else
50     Объявляет — static void* ptr = InitializePoisonedPointerInternal();
51     Возвращает ptr
```

<a id="sym-2065117"></a>

## absl::raw_log_internal::RawLog

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/raw_logging.h, строка 130 · prototype

```
void absl::raw_log_internal::RawLog(absl::LogSeverity severity,const char * file,int line,const char * format,...)
```

Комментарий исходника

```
Helper function to implement ABSL_RAW_LOG
Logs format... at "severity" level, reporting it
as called from file:line.
This does not allocate memory or acquire locks.
```

<a id="sym-2065118"></a>

## absl::raw_log_internal::AsyncSignalSafeWriteError

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/raw_logging.h, строка 135 · prototype

```
void absl::raw_log_internal::AsyncSignalSafeWriteError(const char * s,size_t len)
```

Комментарий исходника

```
Writes the provided buffer directly to stderr, in a signal-safe, low-level
manner.  Preserves errno.
```

<a id="sym-2065119"></a>

## absl::raw_log_internal::Basename

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/raw_logging.h, строка 140 · function

```
const char * absl::raw_log_internal::Basename(const char * fname,int offset)
```

AST · строки 140–144

```
141 Возвращает offset == 0 || fname[offset - 1] == '/' || fname[offset - 1] == '\\' ? fname + offset : Basename(fname, offset - 1)
```

<a id="sym-2065120"></a>

## absl::raw_log_internal::RawLoggingFullySupported

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/raw_logging.h, строка 152 · prototype

```
bool absl::raw_log_internal::RawLoggingFullySupported()
```

Комментарий исходника

```
For testing only.
Returns true if raw logging is fully supported. When it is not
fully supported, no messages will be emitted, but a log at FATAL
severity will cause an abort.

TODO(gfalcon): Come up with a better name for this method.
```

<a id="sym-2065121"></a>

## absl::raw_log_internal::RegisterLogFilterAndPrefixHook

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/raw_logging.h, строка 209 · prototype

```
void absl::raw_log_internal::RegisterLogFilterAndPrefixHook(LogFilterAndPrefixHook func)
```

Комментарий исходника

```
Registers hooks of the above types.  Only a single hook of each type may be
registered.  It is an error to call these functions multiple times with
different input arguments.

These functions are safe to call at any point during initialization; they do
not block or malloc, and are async-signal safe.
```

<a id="sym-2065122"></a>

## absl::raw_log_internal::RegisterAbortHook

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/raw_logging.h, строка 210 · prototype

```
void absl::raw_log_internal::RegisterAbortHook(AbortHook func)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065123"></a>

## absl::raw_log_internal::RegisterInternalLogFunction

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/raw_logging.h, строка 211 · prototype

```
void absl::raw_log_internal::RegisterInternalLogFunction(InternalLogFunction func)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065124"></a>

## absl::base_internal::ScopedSetEnv::ScopedSetEnv

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/scoped_set_env.h, строка 30 · prototype

```
absl::base_internal::ScopedSetEnv::ScopedSetEnv(const char * var_name,const char * new_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065125"></a>

## absl::base_internal::ScopedSetEnv::~ScopedSetEnv

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/scoped_set_env.h, строка 31 · prototype

```
absl::base_internal::ScopedSetEnv::~ScopedSetEnv()
```

Реализация для этой записи пока не установлена.

<a id="sym-2065126"></a>

## absl::base_internal::SpinLock::SpinLock

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 58 · function

```
absl::base_internal::SpinLock::SpinLock()
```

AST · строки 58–60

```
58 Инициализирует — : lockword_(kSpinLockCooperative)
59 Вызывает ABSL_TSAN_MUTEX_CREATE(this, __tsan_mutex_not_static)
```

<a id="sym-2065127"></a>

## absl::base_internal::SpinLock::SpinLock

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 64 · prototype

```
absl::base_internal::SpinLock::SpinLock(base_internal::SchedulingMode mode)
```

Комментарий исходника

```
Constructors that allow non-cooperative spinlocks to be created for use
inside thread schedulers.  Normal clients should not use these.
```

<a id="sym-2065128"></a>

## absl::base_internal::SpinLock::SpinLock

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 67 · function

```
absl::base_internal::SpinLock::SpinLock(absl::ConstInitType,base_internal::SchedulingMode mode)
```

AST · строки 67–68

```
68 Инициализирует — : lockword_(IsCooperative(mode) ? kSpinLockCooperative : 0)
68 Пустое тело функции.
```

<a id="sym-2065129"></a>

## absl::base_internal::SpinLock::~SpinLock

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 74 · function

```
absl::base_internal::SpinLock::~SpinLock()
```

Передаёт управление ABSL_TSAN_MUTEX_DESTROY с аргументами this, __tsan_mutex_not_static. Сам вызов записан как отдельная инструкция.

AST · строки 74–74

```
74 Вызывает ABSL_TSAN_MUTEX_DESTROY(this, __tsan_mutex_not_static)
```

<a id="sym-2065130"></a>

## absl::base_internal::SpinLock::~SpinLock

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 76 · prototype

```
absl::base_internal::SpinLock::~SpinLock()
```

[Разбор связанной реализации](symbols-2066.md#sym-2065129)

<a id="sym-2065131"></a>

## absl::base_internal::SpinLock::Lock

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 80 · function

```
void absl::base_internal::SpinLock::Lock()
```

Границы Ctags · строки 80–86

```
81 Вызывает ABSL_TSAN_MUTEX_PRE_LOCK(this, 0)
82 Если (!TryLockImpl())
83   Вызывает SlowLock()
85 Вызывает ABSL_TSAN_MUTEX_POST_LOCK(this, 0, 0)
```

<a id="sym-2065132"></a>

## absl::base_internal::SpinLock::TryLock

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 92 · function

```
ABSL_MUST_USE_RESULT bool absl::base_internal::SpinLock::TryLock()
```

Границы Ctags · строки 92–100

```
94 Вызывает ABSL_TSAN_MUTEX_PRE_LOCK(this, __tsan_mutex_try_lock)
95 Объявляет — bool res = TryLockImpl();
96 Вызывает ABSL_TSAN_MUTEX_POST_LOCK( this, __tsan_mutex_try_lock | (res ? 0 : __tsan_mutex_try_lock_failed), 0)
99 Возвращает res
```

<a id="sym-2065133"></a>

## absl::base_internal::SpinLock::Unlock

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 103 · function

```
void absl::base_internal::SpinLock::Unlock()
```

Границы Ctags · строки 103–119

```
104 Вызывает ABSL_TSAN_MUTEX_PRE_UNLOCK(this, 0)
105 Объявляет — uint32_t lock_value = lockword_.load(std::memory_order_relaxed);
106 Записывает в lock_value значение lockword_.exchange(lock_value & kSpinLockCooperative, std::memory_order_release)
109 Если ((lock_value & kSpinLockDisabledScheduling) != 0)
110   Вызывает base_internal::SchedulingGuard::EnableRescheduling(true)
112 Если ((lock_value & kWaitTimeMask) != 0)
116   Вызывает SlowUnlock(lock_value)
118 Вызывает ABSL_TSAN_MUTEX_POST_UNLOCK(this, 0)
```

<a id="sym-2065134"></a>

## absl::base_internal::SpinLock::IsHeld

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 124 · function

```
ABSL_MUST_USE_RESULT bool absl::base_internal::SpinLock::IsHeld() const
```

AST · строки 124–126

```
125 Возвращает (lockword_.load(std::memory_order_relaxed) & kSpinLockHeld) != 0
```

<a id="sym-2065135"></a>

## absl::base_internal::SpinLock::AssertHeld

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 130 · function

```
void absl::base_internal::SpinLock::AssertHeld() const
```

Границы Ctags · строки 130–134

```
131 Если (!IsHeld())
132   Вызывает ABSL_RAW_LOG(FATAL, "thread should hold the lock on SpinLock")
```

<a id="sym-2065136"></a>

## absl::base_internal::SpinLock::EncodeWaitCycles

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 141 · prototype

```
uint32_t absl::base_internal::SpinLock::EncodeWaitCycles(int64_t wait_start_time,int64_t wait_end_time)
```

Комментарий исходника

```
Store number of cycles between wait_start_time and wait_end_time in a
lock value.
```

<a id="sym-2065137"></a>

## absl::base_internal::SpinLock::DecodeWaitCycles

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 145 · prototype

```
int64_t absl::base_internal::SpinLock::DecodeWaitCycles(uint32_t lock_value)
```

Комментарий исходника

```
Extract number of wait cycles in a lock value.
```

<a id="sym-2065138"></a>

## absl::base_internal::SpinLock::IsCooperative

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 179 · function

```
bool absl::base_internal::SpinLock::IsCooperative(base_internal::SchedulingMode scheduling_mode)
```

Результат определяет оператор == для левого операнда scheduling_mode и правого операнда base_internal::SCHEDULE_COOPERATIVE_AND_KERNEL.

AST · строки 179–182

```
181 Возвращает scheduling_mode == base_internal::SCHEDULE_COOPERATIVE_AND_KERNEL
```

<a id="sym-2065139"></a>

## absl::base_internal::SpinLock::IsCooperative

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 184 · function

```
bool absl::base_internal::SpinLock::IsCooperative() const
```

AST · строки 184–186

```
185 Возвращает lockword_.load(std::memory_order_relaxed) & kSpinLockCooperative
```

<a id="sym-2065140"></a>

## absl::base_internal::SpinLock::TryLockInternal

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 188 · prototype

```
uint32_t absl::base_internal::SpinLock::TryLockInternal(uint32_t lock_value,uint32_t wait_cycles)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065152)

<a id="sym-2065141"></a>

## absl::base_internal::SpinLock::SlowLock

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 189 · prototype

```
void absl::base_internal::SpinLock::SlowLock()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-2066.md#sym-2065131)

<a id="sym-2065142"></a>

## absl::base_internal::SpinLock::SlowUnlock

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 190 · prototype

```
void absl::base_internal::SpinLock::SlowUnlock(uint32_t lock_value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 116](symbols-2066.md#sym-2065133)

<a id="sym-2065143"></a>

## absl::base_internal::SpinLock::SpinLoop

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 191 · prototype

```
uint32_t absl::base_internal::SpinLock::SpinLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-2065144"></a>

## absl::base_internal::SpinLock::TryLockImpl

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 193 · function

```
bool absl::base_internal::SpinLock::TryLockImpl()
```

AST · строки 193–196

```
194 Объявляет — uint32_t lock_value = lockword_.load(std::memory_order_relaxed);
195 Возвращает (TryLockInternal(lock_value, 0) & kSpinLockHeld) == 0
```

<a id="sym-2065145"></a>

## absl::base_internal::SpinLock::SpinLock

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 200 · prototype

```
absl::base_internal::SpinLock::SpinLock(const SpinLock &)
```

Явное объявление · строки 200–200

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2065146"></a>

## absl::base_internal::SpinLock::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 201 · prototype

```
SpinLock & absl::base_internal::SpinLock::operator =(const SpinLock &)
```

Явное объявление · строки 201–201

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2065147"></a>

## absl::base_internal::SpinLockHolder::ABSL_EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 217 · function

```
SpinLock * l absl::base_internal::SpinLockHolder::ABSL_EXCLUSIVE_LOCK_FUNCTION(l)
```

AST · строки 217–220

```
218 Инициализирует — : lock_(l)
219 Вызывает l->Lock()
```

<a id="sym-2065148"></a>

## absl::base_internal::SpinLockHolder::ABSL_UNLOCK_FUNCTION

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 221 · function

```
~SpinLockHolder () absl::base_internal::SpinLockHolder::ABSL_UNLOCK_FUNCTION()
```

Передаёт управление lock_->Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 221–221

```
221 Вызывает lock_->Unlock()
```

<a id="sym-2065149"></a>

## absl::base_internal::SpinLockHolder::SpinLockHolder

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 223 · prototype

```
absl::base_internal::SpinLockHolder::SpinLockHolder(const SpinLockHolder &)
```

Явное объявление · строки 223–223

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2065150"></a>

## absl::base_internal::SpinLockHolder::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 224 · prototype

```
SpinLockHolder & absl::base_internal::SpinLockHolder::operator =(const SpinLockHolder &)
```

Явное объявление · строки 224–224

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2065151"></a>

## absl::base_internal::RegisterSpinLockProfiler

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 237 · prototype

```
void absl::base_internal::RegisterSpinLockProfiler(void (* fn)(const void * lock,int64_t wait_cycles))
```

Комментарий исходника

```
Register a hook for profiling support.

The function pointer registered here will be called whenever a spinlock is
contended.  The callback is given an opaque handle to the contended spinlock
and the number of wait cycles.  This is thread-safe, but only a single
profiler can be registered.  It is an error to call this function multiple
times with different arguments.
```

<a id="sym-2065152"></a>

## absl::base_internal::SpinLock::TryLockInternal

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock.h, строка 246 · function

```
uint32_t absl::base_internal::SpinLock::TryLockInternal(uint32_t lock_value,uint32_t wait_cycles)
```

AST · строки 246–269

```
248 Если ((lock_value & kSpinLockHeld) != 0)
249   Возвращает lock_value
252 Объявляет — uint32_t sched_disabled_bit = 0;
253 Если ((lock_value & kSpinLockCooperative) == 0)
256   Если (base_internal::SchedulingGuard::DisableRescheduling())
257     Записывает в sched_disabled_bit значение kSpinLockDisabledScheduling
261 Если (!lockword_.compare_exchange_strong( lock_value, kSpinLockHeld | lock_value | wait_cycles | sched_disabled_bit, std::memory_order_acquire, std::memory_order_relaxed))
265   Вызывает base_internal::SchedulingGuard::EnableRescheduling(sched_disabled_bit != 0)
268 Возвращает lock_value
```

<a id="sym-2065153"></a>

## absl::base_internal::SpinLockWait

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock_wait.h, строка 44 · prototype

```
uint32_t absl::base_internal::SpinLockWait(std::atomic<uint32_t> * w,int n,const SpinLockWaitTransition trans[],SchedulingMode scheduling_mode)
```

Комментарий исходника

```
Wait until *w can transition from trans[i].from to trans[i].to for some i
satisfying 0<=i<n && trans[i].done, atomically make the transition,
then return the old value of *w.   Make any other atomic transitions
where !trans[i].done, but continue waiting.

Wakeups for threads blocked on SpinLockWait do not respect priorities.
```

<a id="sym-2065154"></a>

## absl::base_internal::SpinLockWake

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock_wait.h, строка 52 · prototype

```
void absl::base_internal::SpinLockWake(std::atomic<uint32_t> * w,bool all)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065159)

Комментарий исходника

```
If possible, wake some thread that has called SpinLockDelay(w, ...). If `all`
is true, wake all such threads. On some systems, this may be a no-op; on
those systems, threads calling SpinLockDelay() will always wake eventually
even if SpinLockWake() is never called.
```

<a id="sym-2065155"></a>

## absl::base_internal::SpinLockDelay

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock_wait.h, строка 58 · prototype

```
void absl::base_internal::SpinLockDelay(std::atomic<uint32_t> * w,uint32_t value,int loop,base_internal::SchedulingMode scheduling_mode)
```

Комментарий исходника

```
Wait for an appropriate spin delay on iteration "loop" of a
spin loop on location *w, whose previously observed value was "value".
SpinLockDelay() may do nothing, may yield the CPU, may sleep a clock tick,
or may wait for a call to SpinLockWake(w).
```

<a id="sym-2065156"></a>

## absl::base_internal::SpinLockSuggestedDelayNS

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock_wait.h, строка 63 · prototype

```
int absl::base_internal::SpinLockSuggestedDelayNS(int loop)
```

Комментарий исходника

```
Helper used by AbslInternalSpinLockDelay.
Returns a suggested delay in nanoseconds for iteration number "loop".
```

<a id="sym-2065157"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock_wait.h, строка 76 · prototype

```
void ABSL_INTERNAL_C_SYMBOL(AbslInternalSpinLockWake)
```

[Одноимённые определения макроса](macros.md#macro-9)

<a id="sym-2065158"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock_wait.h, строка 78 · prototype

```
void ABSL_INTERNAL_C_SYMBOL(AbslInternalSpinLockDelay)
```

[Одноимённые определения макроса](macros.md#macro-9)

<a id="sym-2065159"></a>

## absl::base_internal::SpinLockWake

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock_wait.h, строка 83 · function

```
void absl::base_internal::SpinLockWake(std::atomic<uint32_t> * w,bool all)
```

Границы Ctags · строки 83–86

```
85 Вызывает ABSL_INTERNAL_C_SYMBOL(AbslInternalSpinLockWake)(w, all)
```

<a id="sym-2065160"></a>

## absl::base_internal::SpinLockDelay

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/spinlock_wait.h, строка 88 · function

```
void absl::base_internal::SpinLockDelay(std::atomic<uint32_t> * w,uint32_t value,int loop,absl::base_internal::SchedulingMode scheduling_mode)
```

Границы Ctags · строки 88–93

```
91 Вызывает ABSL_INTERNAL_C_SYMBOL(AbslInternalSpinLockDelay) (w, value, loop, scheduling_mode)
```

<a id="sym-2065161"></a>

## absl::base_internal::StrError

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/strerror.h, строка 33 · prototype

```
std::string absl::base_internal::StrError(int errnum)
```

Комментарий исходника

```
A portable and thread-safe alternative to C89's `strerror`.

The C89 specification of `strerror` is not suitable for use in a
multi-threaded application as the returned string may be changed by calls to
`strerror` from another thread.  The many non-stdlib alternatives differ
enough in their names, availability, and semantics to justify this wrapper
around them.  `errno` will not be modified by a call to `absl::StrError`.
```

<a id="sym-2065162"></a>

## absl::base_internal::NominalCPUFrequency

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/sysinfo.h, строка 43 · prototype

```
double absl::base_internal::NominalCPUFrequency()
```

Комментарий исходника

```
Nominal core processor cycles per second of each processor.   This is _not_
necessarily the frequency of the CycleClock counter (see cycleclock.h)
Thread-safe.
```

<a id="sym-2065163"></a>

## absl::base_internal::NumCPUs

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/sysinfo.h, строка 46 · prototype

```
int absl::base_internal::NumCPUs()
```

Комментарий исходника

```
Number of logical processors (hyperthreads) in system. Thread-safe.
```

<a id="sym-2065164"></a>

## absl::base_internal::GetTID

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/sysinfo.h, строка 61 · prototype

```
pid_t absl::base_internal::GetTID()
```

Реализация для этой записи пока не установлена.

<a id="sym-2065165"></a>

## absl::base_internal::GetCachedTID

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/sysinfo.h, строка 68 · prototype

```
pid_t absl::base_internal::GetCachedTID()
```

Комментарий исходника

```
Like GetTID(), but caches the result in thread-local storage in order
to avoid unnecessary system calls. Note that there are some cases where
one must call through to GetTID directly, which is why this exists as a
separate function. For example, GetCachedTID() is not safe to call in
an asynchronous signal-handling context nor right after a call to fork().
```

<a id="sym-2065166"></a>

## absl::base_internal::PerThreadSynch::thread_identity

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/thread_identity.h, строка 61 · function

```
ThreadIdentity * absl::base_internal::PerThreadSynch::thread_identity()
```

AST · строки 61–63

```
62 Возвращает reinterpret_cast<ThreadIdentity*>(this)
```

<a id="sym-2065167"></a>

## absl::base_internal::CurrentThreadIdentityIfPresent

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/thread_identity.h, строка 177 · prototype

```
ThreadIdentity * absl::base_internal::CurrentThreadIdentityIfPresent()
```

[Разбор связанной реализации](symbols-2066.md#sym-2065170)

Комментарий исходника

```
Returns the ThreadIdentity object representing the calling thread; guaranteed
to be unique for its lifetime.  The returned object will remain valid for the
program's lifetime; although it may be re-assigned to a subsequent thread.
If one does not exist, return nullptr instead.

Does not malloc(*), and is async-signal safe.
[*] Technically pthread_setspecific() does malloc on first use; however this
is handled internally within tcmalloc's initialization already. Note that
darwin does *not* use tcmalloc, so this can catch you if using MallocHooks
on Apple platforms. Whatever function is calling your MallocHooks will need
to watch for recursion on Apple platforms.

New ThreadIdentity objects can be constructed and associated with a thread
by calling GetOrCreateCurrentThreadIdentity() in per-thread-sem.h.
```

<a id="sym-2065168"></a>

## absl::base_internal::SetCurrentThreadIdentity

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/thread_identity.h, строка 184 · prototype

```
void absl::base_internal::SetCurrentThreadIdentity(ThreadIdentity * identity,ThreadIdentityReclaimerFunction reclaimer)
```

Комментарий исходника

```
Sets the current thread identity to the given value.  'reclaimer' is a
pointer to the global function for cleaning up instances on thread
destruction.
```

<a id="sym-2065169"></a>

## absl::base_internal::ClearCurrentThreadIdentity

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/thread_identity.h, строка 190 · prototype

```
void absl::base_internal::ClearCurrentThreadIdentity()
```

Комментарий исходника

```
Removes the currently associated ThreadIdentity from the running thread.
This must be called from inside the ThreadIdentityReclaimerFunction, and only
from that function.
```

<a id="sym-2065170"></a>

## absl::base_internal::CurrentThreadIdentityIfPresent

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/thread_identity.h, строка 255 · function

```
ThreadIdentity * absl::base_internal::CurrentThreadIdentityIfPresent()
```

AST · строки 255–257

```
256 Возвращает thread_identity_ptr
```

<a id="sym-2065171"></a>

## absl::base_internal::ThrowStdLogicError

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 42 · prototype

```
void absl::base_internal::ThrowStdLogicError(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065172"></a>

## absl::base_internal::ThrowStdLogicError

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 43 · prototype

```
void absl::base_internal::ThrowStdLogicError(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065173"></a>

## absl::base_internal::ThrowStdInvalidArgument

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 44 · prototype

```
void absl::base_internal::ThrowStdInvalidArgument(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065174"></a>

## absl::base_internal::ThrowStdInvalidArgument

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 45 · prototype

```
void absl::base_internal::ThrowStdInvalidArgument(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065175"></a>

## absl::base_internal::ThrowStdDomainError

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 46 · prototype

```
void absl::base_internal::ThrowStdDomainError(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065176"></a>

## absl::base_internal::ThrowStdDomainError

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 47 · prototype

```
void absl::base_internal::ThrowStdDomainError(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065177"></a>

## absl::base_internal::ThrowStdLengthError

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 48 · prototype

```
void absl::base_internal::ThrowStdLengthError(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065178"></a>

## absl::base_internal::ThrowStdLengthError

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 49 · prototype

```
void absl::base_internal::ThrowStdLengthError(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065179"></a>

## absl::base_internal::ThrowStdOutOfRange

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 50 · prototype

```
void absl::base_internal::ThrowStdOutOfRange(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065180"></a>

## absl::base_internal::ThrowStdOutOfRange

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 51 · prototype

```
void absl::base_internal::ThrowStdOutOfRange(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065181"></a>

## absl::base_internal::ThrowStdRuntimeError

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 52 · prototype

```
void absl::base_internal::ThrowStdRuntimeError(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065182"></a>

## absl::base_internal::ThrowStdRuntimeError

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 53 · prototype

```
void absl::base_internal::ThrowStdRuntimeError(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065183"></a>

## absl::base_internal::ThrowStdRangeError

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 54 · prototype

```
void absl::base_internal::ThrowStdRangeError(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065184"></a>

## absl::base_internal::ThrowStdRangeError

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 55 · prototype

```
void absl::base_internal::ThrowStdRangeError(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065185"></a>

## absl::base_internal::ThrowStdOverflowError

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 56 · prototype

```
void absl::base_internal::ThrowStdOverflowError(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065186"></a>

## absl::base_internal::ThrowStdOverflowError

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 57 · prototype

```
void absl::base_internal::ThrowStdOverflowError(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065187"></a>

## absl::base_internal::ThrowStdUnderflowError

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 58 · prototype

```
void absl::base_internal::ThrowStdUnderflowError(const std::string & what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065188"></a>

## absl::base_internal::ThrowStdUnderflowError

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 59 · prototype

```
void absl::base_internal::ThrowStdUnderflowError(const char * what_arg)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065189"></a>

## absl::base_internal::ThrowStdBadFunctionCall

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 61 · prototype

```
void absl::base_internal::ThrowStdBadFunctionCall()
```

Реализация для этой записи пока не установлена.

<a id="sym-2065190"></a>

## absl::base_internal::ThrowStdBadAlloc

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/throw_delegate.h, строка 62 · prototype

```
void absl::base_internal::ThrowStdBadAlloc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2065191"></a>

## absl::base_internal::UnalignedLoad16

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/unaligned_access.h, строка 39 · function

```
uint16_t absl::base_internal::UnalignedLoad16(absl::Nonnull<const void * > p)
```

AST · строки 39–43

```
40 Объявляет — uint16_t t;
41 Вызывает memcpy(&t, p, sizeof t)
42 Возвращает t
```

<a id="sym-2065192"></a>

## absl::base_internal::UnalignedLoad32

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/unaligned_access.h, строка 45 · function

```
uint32_t absl::base_internal::UnalignedLoad32(absl::Nonnull<const void * > p)
```

AST · строки 45–49

```
46 Объявляет — uint32_t t;
47 Вызывает memcpy(&t, p, sizeof t)
48 Возвращает t
```

<a id="sym-2065193"></a>

## absl::base_internal::UnalignedLoad64

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/unaligned_access.h, строка 51 · function

```
uint64_t absl::base_internal::UnalignedLoad64(absl::Nonnull<const void * > p)
```

AST · строки 51–55

```
52 Объявляет — uint64_t t;
53 Вызывает memcpy(&t, p, sizeof t)
54 Возвращает t
```

<a id="sym-2065194"></a>

## absl::base_internal::UnalignedStore16

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/unaligned_access.h, строка 57 · function

```
void absl::base_internal::UnalignedStore16(absl::Nonnull<void * > p,uint16_t v)
```

Передаёт управление memcpy с аргументами p, &v, sizeof v. Сам вызов записан как отдельная инструкция.

AST · строки 57–59

```
58 Вызывает memcpy(p, &v, sizeof v)
```

<a id="sym-2065195"></a>

## absl::base_internal::UnalignedStore32

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/unaligned_access.h, строка 61 · function

```
void absl::base_internal::UnalignedStore32(absl::Nonnull<void * > p,uint32_t v)
```

Передаёт управление memcpy с аргументами p, &v, sizeof v. Сам вызов записан как отдельная инструкция.

AST · строки 61–63

```
62 Вызывает memcpy(p, &v, sizeof v)
```

<a id="sym-2065196"></a>

## absl::base_internal::UnalignedStore64

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/unaligned_access.h, строка 65 · function

```
void absl::base_internal::UnalignedStore64(absl::Nonnull<void * > p,uint64_t v)
```

Передаёт управление memcpy с аргументами p, &v, sizeof v. Сам вызов записан как отдельная инструкция.

AST · строки 65–67

```
66 Вызывает memcpy(p, &v, sizeof v)
```

<a id="sym-2065197"></a>

## absl::base_internal::UnscaledCycleClock::UnscaledCycleClock

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/unscaledcycleclock.h, строка 62 · prototype

```
absl::base_internal::UnscaledCycleClock::UnscaledCycleClock()
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2065198"></a>

## absl::base_internal::UnscaledCycleClock::Now

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/unscaledcycleclock.h, строка 66 · prototype

```
int64_t absl::base_internal::UnscaledCycleClock::Now()
```

[Разбор связанной реализации](symbols-2066.md#sym-2065200)

Комментарий исходника

```
Return the value of a cycle counter that counts at a rate that is
approximately constant.
```

<a id="sym-2065199"></a>

## absl::base_internal::UnscaledCycleClock::Frequency

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/unscaledcycleclock.h, строка 72 · prototype

```
double absl::base_internal::UnscaledCycleClock::Frequency()
```

Комментарий исходника

```
Return the how much UnscaledCycleClock::Now() increases per second.
This is not necessarily the core CPU clock frequency.
It may be the nominal value report by the kernel, rather than a measured
value.
```

<a id="sym-2065200"></a>

## absl::base_internal::UnscaledCycleClock::Now

Source/ThirdParty/abseil/20240722.0/include/absl/base/internal/unscaledcycleclock.h, строка 82 · function

```
int64_t absl::base_internal::UnscaledCycleClock::Now()
```

AST · строки 82–86

```
83 Объявляет — uint64_t low, high;
84 Операция — __asm__ volatile("rdtsc" : "=a"(low), "=d"(high))
85 Возвращает static_cast<int64_t>((high << 32) | low)
```

<a id="sym-2065201"></a>

## absl::LogSeverities

Source/ThirdParty/abseil/20240722.0/include/absl/base/log_severity.h, строка 82 · function

```
std::array<absl::LogSeverity,4> absl::LogSeverities()
```

AST · строки 82–85

```
83 Возвращает {{absl::LogSeverity::kInfo, absl::LogSeverity::kWarning, absl::LogSeverity::kError, absl::LogSeverity::kFatal}}
```

<a id="sym-2065202"></a>

## absl::LogSeverityName

Source/ThirdParty/abseil/20240722.0/include/absl/base/log_severity.h, строка 101 · function

```
const char * absl::LogSeverityName(absl::LogSeverity s)
```

AST · строки 101–109

```
102 Выбор ветви — switch (s)
103   Ветка absl::LogSeverity::kInfo
103     Возвращает "INFO"
104   Ветка absl::LogSeverity::kWarning
104     Возвращает "WARNING"
105   Ветка absl::LogSeverity::kError
105     Возвращает "ERROR"
106   Ветка absl::LogSeverity::kFatal
106     Возвращает "FATAL"
108 Возвращает "UNKNOWN"
```

<a id="sym-2065203"></a>

## absl::NormalizeLogSeverity

Source/ThirdParty/abseil/20240722.0/include/absl/base/log_severity.h, строка 115 · function

```
absl::LogSeverity absl::NormalizeLogSeverity(absl::LogSeverity s)
```

AST · строки 115–120

```
116 Объявляет — absl::LogSeverity n = s;
117 Если (n < absl::LogSeverity::kInfo)
117   Записывает в n значение absl::LogSeverity::kInfo
118 Если (n > absl::LogSeverity::kFatal)
118   Записывает в n значение absl::LogSeverity::kError
119 Возвращает n
```

<a id="sym-2065204"></a>

## absl::NormalizeLogSeverity

Source/ThirdParty/abseil/20240722.0/include/absl/base/log_severity.h, строка 121 · function

```
absl::LogSeverity absl::NormalizeLogSeverity(int s)
```

AST · строки 121–123

```
122 Возвращает absl::NormalizeLogSeverity(static_cast<absl::LogSeverity>(s))
```

<a id="sym-2065205"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/base/log_severity.h, строка 129 · prototype

```
std::ostream & absl::operator <<(std::ostream & os,absl::LogSeverity s)
```

Комментарий исходника

```
operator<<

The exact representation of a streamed `absl::LogSeverity` is deliberately
unspecified; do not rely on it.
```

<a id="sym-2065206"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/base/log_severity.h, строка 144 · prototype

```
std::ostream & absl::operator <<(std::ostream & os,absl::LogSeverityAtLeast s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065207"></a>

## absl::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/base/log_severity.h, строка 159 · prototype

```
std::ostream & absl::operator <<(std::ostream & os,absl::LogSeverityAtMost s)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065208"></a>

## absl::macros_internal::ArraySizeHelper

Source/ThirdParty/abseil/20240722.0/include/absl/base/macros.h, строка 53 · prototype

```
char (&)[N] absl::macros_internal::ArraySizeHelper(const T (& array)[N])
```

Комментарий исходника

```
Note: this internal template function declaration is used by ABSL_ARRAYSIZE.
The function doesn't need a definition, as we only use its type.
```

<a id="sym-2065209"></a>

## absl::NoDestructor::NoDestructor

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 121 · function

```
absl::NoDestructor::NoDestructor(Ts &&...args)
```

AST · строки 121–122

```
122 Инициализирует — : impl_(std::forward<Ts>(args)...)
122 Пустое тело функции.
```

<a id="sym-2065210"></a>

## absl::NoDestructor::NoDestructor

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 127 · function

```
absl::NoDestructor::NoDestructor(const T & x)
```

AST · строки 127–127

```
127 Инициализирует — : impl_(x)
127 Пустое тело функции.
```

<a id="sym-2065211"></a>

## absl::NoDestructor::NoDestructor

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 128 · function

```
absl::NoDestructor::NoDestructor(T && x)
```

AST · строки 128–129

```
129 Инициализирует — : impl_(std::move(x))
129 Пустое тело функции.
```

<a id="sym-2065212"></a>

## absl::NoDestructor::NoDestructor

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 132 · prototype

```
absl::NoDestructor::NoDestructor(const NoDestructor &)
```

Явное объявление · строки 132–132

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2065213"></a>

## absl::NoDestructor::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 133 · prototype

```
NoDestructor & absl::NoDestructor::operator =(const NoDestructor &)
```

Явное объявление · строки 133–133

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2065214"></a>

## absl::NoDestructor::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 137 · function

```
T & absl::NoDestructor::operator *()
```

Границы Ctags · строки 137–137

```
137 Возвращает *get()
```

<a id="sym-2065215"></a>

## absl::NoDestructor::operator ->

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 138 · function

```
absl::Nonnull<T * > absl::NoDestructor::operator ->()
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает get()
```

<a id="sym-2065216"></a>

## absl::NoDestructor::get

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 139 · function

```
absl::Nonnull<T * > absl::NoDestructor::get()
```

Возвращает результат impl_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает impl_.get()
```

<a id="sym-2065217"></a>

## absl::NoDestructor::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 140 · function

```
const T & absl::NoDestructor::operator *() const
```

Границы Ctags · строки 140–140

```
140 Возвращает *get()
```

<a id="sym-2065218"></a>

## absl::NoDestructor::operator ->

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 141 · function

```
absl::Nonnull<const T * > absl::NoDestructor::operator ->() const
```

Возвращает результат get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает get()
```

<a id="sym-2065219"></a>

## absl::NoDestructor::get

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 142 · function

```
absl::Nonnull<const T * > absl::NoDestructor::get() const
```

Возвращает результат impl_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–142

```
142 Возвращает impl_.get()
```

<a id="sym-2065220"></a>

## absl::NoDestructor::DirectImpl::DirectImpl

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 148 · function

```
absl::NoDestructor::DirectImpl::DirectImpl(Args &&...args)
```

AST · строки 148–149

```
149 Инициализирует — : value_(std::forward<Args>(args)...)
149 Пустое тело функции.
```

<a id="sym-2065221"></a>

## absl::NoDestructor::DirectImpl::get

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 150 · function

```
absl::Nonnull<const T * > absl::NoDestructor::DirectImpl::get() const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 150–150

```
150 Возвращает &value_
```

<a id="sym-2065222"></a>

## absl::NoDestructor::DirectImpl::get

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 151 · function

```
absl::Nonnull<T * > absl::NoDestructor::DirectImpl::get()
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 151–151

```
151 Возвращает &value_
```

<a id="sym-2065223"></a>

## absl::NoDestructor::PlacementImpl::PlacementImpl

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 160 · function

```
absl::NoDestructor::PlacementImpl::PlacementImpl(Args &&...args)
```

AST · строки 160–162

```
161 Операция — new (&space_) T(std::forward<Args>(args)...)
```

<a id="sym-2065224"></a>

## absl::NoDestructor::PlacementImpl::get

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 163 · function

```
absl::Nonnull<const T * > absl::NoDestructor::PlacementImpl::get() const
```

AST · строки 163–165

```
164 Возвращает Launder(reinterpret_cast<const T*>(&space_))
```

<a id="sym-2065225"></a>

## absl::NoDestructor::PlacementImpl::get

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 166 · function

```
absl::Nonnull<T * > absl::NoDestructor::PlacementImpl::get()
```

AST · строки 166–166

```
166 Возвращает Launder(reinterpret_cast<T*>(&space_))
```

<a id="sym-2065226"></a>

## absl::NoDestructor::PlacementImpl::Launder

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 170 · function

```
absl::Nonnull<P * > absl::NoDestructor::PlacementImpl::Launder(absl::Nonnull<P * > p)
```

AST · строки 170–188

```
171 Ветка препроцессора — #if defined(__cpp_lib_launder) && __cpp_lib_launder >= 201606L
172   Возвращает std::launder(p)
173   Ветка препроцессора — #elif ABSL_HAVE_BUILTIN(__builtin_launder)
174     Возвращает __builtin_launder(p)
175     Ветка препроцессора — #else
179       Ветка препроцессора — #if defined(__GNUC__) && !defined(__clang__)
180         Операция — #pragma GCC diagnostic push
181         Операция — #pragma GCC diagnostic ignored "-Wstrict-aliasing"
183       Возвращает p
184       Ветка препроцессора — #if defined(__GNUC__) && !defined(__clang__)
185         Операция — #pragma GCC diagnostic pop
```

<a id="sym-2065227"></a>

## absl::NoDestructor

Source/ThirdParty/abseil/20240722.0/include/absl/base/no_destructor.h, строка 206 · prototype

```
absl::NoDestructor(T)
```

Комментарий исходника

```
Provide 'Class Template Argument Deduction': the type of NoDestructor's T
will be the same type as the argument passed to NoDestructor's constructor.
```

<a id="sym-2065228"></a>

## absl::PrefetchToLocalCache

Source/ThirdParty/abseil/20240722.0/include/absl/base/prefetch.h, строка 81 · prototype

```
ABSL_NAMESPACE_BEGIN void absl::PrefetchToLocalCache(const void * addr)
```

Комментарий исходника

```
Moves data into the L1 cache before it is read, or "prefetches" it.

The value of `addr` is the address of the memory to prefetch. If
the target and compiler support it, data prefetch instructions are
generated. If the prefetch is done some time before the memory is
read, it may be in the cache by the time the read occurs.

This method prefetches data with the highest degree of temporal locality;
data is prefetched where possible into all levels of the cache.

Incorrect or gratuitous use of this function can degrade performance.
Use this function only when representative benchmarks show an improvement.

Example:

// Computes incremental checksum for `data`.
int ComputeChecksum(int sum, absl::string_view data);

// Computes cumulative checksum for all values in `data`
int ComputeChecksum(absl::Span<const std::string> data) {
int sum = 0;
auto it = data.begin();
auto pit = data.begin();
auto end = data.end();
for (int dist = 8; dist > 0 && pit != data.end(); --dist, ++pit) {
absl::PrefetchToLocalCache(pit->data());
}
for (; pit != end; ++pit, ++it) {
sum = ComputeChecksum(sum, *it);
absl::PrefetchToLocalCache(pit->data());
}
for (; it != end; ++it) {
sum = ComputeChecksum(sum, *it);
}
return sum;
}
```

<a id="sym-2065229"></a>

## absl::PrefetchToLocalCacheNta

Source/ThirdParty/abseil/20240722.0/include/absl/base/prefetch.h, строка 113 · prototype

```
void absl::PrefetchToLocalCacheNta(const void * addr)
```

Комментарий исходника

```
Moves data into the L1 cache before it is read, or "prefetches" it.

This function is identical to `PrefetchToLocalCache()` except that it has
non-temporal locality: the fetched data should not be left in any of the
cache tiers. This is useful for cases where the data is used only once /
short term, for example, invoking a destructor on an object.

Incorrect or gratuitous use of this function can degrade performance.
Use this function only when representative benchmarks show an improvement.

Example:

template <typename Iterator>
void DestroyPointers(Iterator begin, Iterator end) {
size_t distance = std::min(8U, bars.size());

int dist = 8;
auto prefetch_it = begin;
while (prefetch_it != end && --dist;) {
absl::PrefetchToLocalCacheNta(*prefetch_it++);
}
while (prefetch_it != end) {
delete *begin++;
absl::PrefetchToLocalCacheNta(*prefetch_it++);
}
while (begin != end) {
delete *begin++;
}
}
```

<a id="sym-2065230"></a>

## absl::PrefetchToLocalCacheForWrite

Source/ThirdParty/abseil/20240722.0/include/absl/base/prefetch.h, строка 136 · prototype

```
void absl::PrefetchToLocalCacheForWrite(const void * addr)
```

Комментарий исходника

```
Moves data into the L1 cache with the intent to modify it.

This function is similar to `PrefetchToLocalCache()` except that it
prefetches cachelines with an 'intent to modify' This typically includes
invalidating cache entries for this address in all other cache tiers, and an
exclusive access intent.

Incorrect or gratuitous use of this function can degrade performance. As this
function can invalidate cached cachelines on other caches and computer cores,
incorrect usage of this function can have an even greater negative impact
than incorrect regular prefetches.
Use this function only when representative benchmarks show an improvement.

Example:

void* Arena::Allocate(size_t size) {
void* ptr = AllocateBlock(size);
absl::PrefetchToLocalCacheForWrite(ptr);
return ptr;
}
```

<a id="sym-2065231"></a>

## absl::PrefetchToLocalCache

Source/ThirdParty/abseil/20240722.0/include/absl/base/prefetch.h, строка 145 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::PrefetchToLocalCache(const void * addr)
```

Передаёт управление __builtin_prefetch с аргументами addr, 0, 3. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает __builtin_prefetch(addr, 0, 3)
```

<a id="sym-2065232"></a>

## absl::PrefetchToLocalCacheNta

Source/ThirdParty/abseil/20240722.0/include/absl/base/prefetch.h, строка 150 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::PrefetchToLocalCacheNta(const void * addr)
```

Передаёт управление __builtin_prefetch с аргументами addr, 0, 0. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает __builtin_prefetch(addr, 0, 0)
```

<a id="sym-2065233"></a>

## absl::PrefetchToLocalCacheForWrite

Source/ThirdParty/abseil/20240722.0/include/absl/base/prefetch.h, строка 155 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::PrefetchToLocalCacheForWrite(const void * addr)
```

AST · строки 155–166

```
161 Ветка препроцессора — #if defined(__x86_64__) && !defined(__PRFCHW__)
162   Операция — asm("prefetchw %0" : : "m"(*reinterpret_cast<const char*>(addr)))
163   Ветка препроцессора — #else
164     Вызывает __builtin_prefetch(addr, 1, 3)
```

<a id="sym-2065234"></a>

## absl::PrefetchToLocalCache

Source/ThirdParty/abseil/20240722.0/include/absl/base/prefetch.h, строка 172 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::PrefetchToLocalCache(const void * addr)
```

AST · строки 172–175

```
174 Вызывает _mm_prefetch(reinterpret_cast<const char*>(addr), _MM_HINT_T0)
```

<a id="sym-2065235"></a>

## absl::PrefetchToLocalCacheNta

Source/ThirdParty/abseil/20240722.0/include/absl/base/prefetch.h, строка 177 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::PrefetchToLocalCacheNta(const void * addr)
```

AST · строки 177–180

```
179 Вызывает _mm_prefetch(reinterpret_cast<const char*>(addr), _MM_HINT_NTA)
```

<a id="sym-2065236"></a>

## absl::PrefetchToLocalCacheForWrite

Source/ThirdParty/abseil/20240722.0/include/absl/base/prefetch.h, строка 182 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::PrefetchToLocalCacheForWrite(const void * addr)
```

AST · строки 182–193

```
184 Ветка препроцессора — #if defined(_MM_HINT_ET0)
185   Вызывает _mm_prefetch(reinterpret_cast<const char*>(addr), _MM_HINT_ET0)
186   Ветка препроцессора — #elif !defined(_MSC_VER) && defined(__x86_64__)
191     Операция — asm("prefetchw %0" : : "m"(*reinterpret_cast<const char*>(addr)))
```

<a id="sym-2065237"></a>

## absl::PrefetchToLocalCache

Source/ThirdParty/abseil/20240722.0/include/absl/base/prefetch.h, строка 197 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::PrefetchToLocalCache(const void * addr)
```

AST · строки 197–198

```
198 Пустое тело функции.
```

<a id="sym-2065238"></a>

## absl::PrefetchToLocalCacheNta

Source/ThirdParty/abseil/20240722.0/include/absl/base/prefetch.h, строка 199 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::PrefetchToLocalCacheNta(const void * addr)
```

AST · строки 199–200

```
200 Пустое тело функции.
```

<a id="sym-2065239"></a>

## absl::PrefetchToLocalCacheForWrite

Source/ThirdParty/abseil/20240722.0/include/absl/base/prefetch.h, строка 201 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::PrefetchToLocalCacheForWrite(const void * addr)
```

AST · строки 201–202

```
202 Пустое тело функции.
```

<a id="sym-2065240"></a>

## absl::base_internal::ts_unchecked_read

Source/ThirdParty/abseil/20240722.0/include/absl/base/thread_annotations.h, строка 320 · function

```
const T & absl::base_internal::ts_unchecked_read(const T & v)
```

Границы Ctags · строки 320–322

```
321 Возвращает v
```

<a id="sym-2065241"></a>

## absl::base_internal::ts_unchecked_read

Source/ThirdParty/abseil/20240722.0/include/absl/base/thread_annotations.h, строка 325 · function

```
T & absl::base_internal::ts_unchecked_read(T & v)
```

Границы Ctags · строки 325–327

```
326 Возвращает v
```

<a id="sym-2065242"></a>

## absl::Cleanup::Cleanup

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/cleanup.h, строка 89 · function

```
absl::Cleanup::Cleanup(Callback callback)
```

AST · строки 89–89

```
89 Инициализирует — : storage_(std::move(callback))
89 Пустое тело функции.
```

<a id="sym-2065243"></a>

## absl::Cleanup::Cleanup

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/cleanup.h, строка 91 · prototype

```
absl::Cleanup::Cleanup(Cleanup && other)
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2065244"></a>

## absl::Cleanup::Cancel

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/cleanup.h, строка 93 · function

```
void absl::Cleanup::Cancel()
```

AST · строки 93–96

```
94 Вызывает ABSL_HARDENING_ASSERT(storage_.IsCallbackEngaged())
95 Вызывает storage_.DestroyCallback()
```

<a id="sym-2065245"></a>

## absl::Cleanup::Invoke

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/cleanup.h, строка 98 · function

```
void absl::Cleanup::Invoke()
```

AST · строки 98–102

```
99 Вызывает ABSL_HARDENING_ASSERT(storage_.IsCallbackEngaged())
100 Вызывает storage_.InvokeCallback()
101 Вызывает storage_.DestroyCallback()
```

<a id="sym-2065246"></a>

## absl::Cleanup::~Cleanup

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/cleanup.h, строка 104 · function

```
absl::Cleanup::~Cleanup()
```

AST · строки 104–109

```
105 Если (storage_.IsCallbackEngaged())
106   Вызывает storage_.InvokeCallback()
107   Вызывает storage_.DestroyCallback()
```

<a id="sym-2065247"></a>

## absl::Cleanup

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/cleanup.h, строка 120 · prototype

```
absl::Cleanup(Callback callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065248"></a>

## absl::MakeCleanup

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/cleanup.h, строка 127 · function

```
absl::Cleanup<cleanup_internal::Tag,Callback> absl::MakeCleanup(Callback callback)
```

AST · строки 127–135

```
128 Операция — static_assert(cleanup_internal::WasDeduced<cleanup_internal::Tag, Args...>(), "Explicit template parameters are not supported.");
131 Операция — static_assert(cleanup_internal::ReturnsVoid<Callback>(), "Callbacks that return values are not supported.");
134 Возвращает {std::move(callback)}
```

<a id="sym-2065249"></a>

## absl::cleanup_internal::WasDeduced

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/internal/cleanup.h, строка 35 · function

```
bool absl::cleanup_internal::WasDeduced()
```

AST · строки 35–38

```
36 Возвращает (std::is_same<cleanup_internal::Tag, Arg>::value) && (sizeof...(Args) == 0)
```

<a id="sym-2065250"></a>

## absl::cleanup_internal::ReturnsVoid

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/internal/cleanup.h, строка 41 · function

```
bool absl::cleanup_internal::ReturnsVoid()
```

AST · строки 41–43

```
42 Возвращает (std::is_same<base_internal::invoke_result_t<Callback>, void>::value)
```

<a id="sym-2065251"></a>

## absl::cleanup_internal::Storage::Storage

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/internal/cleanup.h, строка 48 · prototype

```
absl::cleanup_internal::Storage::Storage()
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2065252"></a>

## absl::cleanup_internal::Storage::Storage

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/internal/cleanup.h, строка 50 · function

```
absl::cleanup_internal::Storage::Storage(Callback callback)
```

AST · строки 50–56

```
54 Операция — ::new (GetCallbackBuffer()) Callback(std::move(callback))
55 Записывает в is_callback_engaged_ значение true
```

<a id="sym-2065253"></a>

## absl::cleanup_internal::Storage::Storage

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/internal/cleanup.h, строка 58 · function

```
absl::cleanup_internal::Storage::Storage(Storage && other)
```

AST · строки 58–65

```
59 Вызывает ABSL_HARDENING_ASSERT(other.IsCallbackEngaged())
61 Операция — ::new (GetCallbackBuffer()) Callback(std::move(other.GetCallback()))
62 Записывает в is_callback_engaged_ значение true
64 Вызывает other.DestroyCallback()
```

<a id="sym-2065254"></a>

## absl::cleanup_internal::Storage::Storage

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/internal/cleanup.h, строка 67 · prototype

```
absl::cleanup_internal::Storage::Storage(const Storage & other)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2065255"></a>

## absl::cleanup_internal::Storage::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/internal/cleanup.h, строка 69 · prototype

```
Storage & absl::cleanup_internal::Storage::operator =(Storage && other)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2065256"></a>

## absl::cleanup_internal::Storage::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/internal/cleanup.h, строка 71 · prototype

```
Storage & absl::cleanup_internal::Storage::operator =(const Storage & other)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2065257"></a>

## absl::cleanup_internal::Storage::GetCallbackBuffer

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/internal/cleanup.h, строка 73 · function

```
void * absl::cleanup_internal::Storage::GetCallbackBuffer()
```

AST · строки 73–73

```
73 Возвращает static_cast<void*>(+callback_buffer_)
```

<a id="sym-2065258"></a>

## absl::cleanup_internal::Storage::GetCallback

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/internal/cleanup.h, строка 75 · function

```
Callback & absl::cleanup_internal::Storage::GetCallback()
```

Границы Ctags · строки 75–77

```
76 Возвращает *reinterpret_cast<Callback*>(GetCallbackBuffer())
```

<a id="sym-2065259"></a>

## absl::cleanup_internal::Storage::IsCallbackEngaged

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/internal/cleanup.h, строка 79 · function

```
bool absl::cleanup_internal::Storage::IsCallbackEngaged() const
```

AST · строки 79–79

```
79 Возвращает is_callback_engaged_
```

<a id="sym-2065260"></a>

## absl::cleanup_internal::Storage::DestroyCallback

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/internal/cleanup.h, строка 81 · function

```
void absl::cleanup_internal::Storage::DestroyCallback()
```

AST · строки 81–84

```
82 Записывает в is_callback_engaged_ значение false
83 Вызывает GetCallback().~Callback()
```

<a id="sym-2065261"></a>

## absl::cleanup_internal::Storage::InvokeCallback

Source/ThirdParty/abseil/20240722.0/include/absl/cleanup/internal/cleanup.h, строка 86 · function

```
void absl::cleanup_internal::Storage::InvokeCallback()
```

Границы Ctags · строки 86–88

```
87 Вызывает std::move(GetCallback())()
```

<a id="sym-2065262"></a>

## absl::btree_map::btree_map

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_map.h, строка 136 · function

```
absl::btree_map::btree_map()
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-2065263"></a>

## absl::swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_map.h, строка 496 · function

```
void absl::swap(btree_map<K,V,C,A> & x,btree_map<K,V,C,A> & y)
```

Возвращает результат x.swap с аргументами y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 496–498

```
497 Возвращает x.swap(y)
```

<a id="sym-2065264"></a>

## absl::erase_if

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_map.h, строка 505 · function

```
btree_map<K,V,C,A>::size_type absl::erase_if(btree_map<K,V,C,A> & map,Pred pred)
```

AST · строки 505–508

```
507 Возвращает container_internal::btree_access::erase_if(map, std::move(pred))
```

<a id="sym-2065265"></a>

## absl::btree_multimap::btree_multimap

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_map.h, строка 574 · function

```
absl::btree_multimap::btree_multimap()
```

AST · строки 574–574

```
574 Пустое тело функции.
```

<a id="sym-2065266"></a>

## absl::swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_map.h, строка 838 · function

```
void absl::swap(btree_multimap<K,V,C,A> & x,btree_multimap<K,V,C,A> & y)
```

Возвращает результат x.swap с аргументами y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 838–840

```
839 Возвращает x.swap(y)
```

<a id="sym-2065267"></a>

## absl::erase_if

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_map.h, строка 847 · function

```
btree_multimap<K,V,C,A>::size_type absl::erase_if(btree_multimap<K,V,C,A> & map,Pred pred)
```

AST · строки 847–850

```
849 Возвращает container_internal::btree_access::erase_if(map, std::move(pred))
```

<a id="sym-2065268"></a>

## absl::container_internal::map_params::key

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_map.h, строка 870 · function

```
decltype((value.first)) absl::container_internal::map_params::key(const V & value ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 870–873

```
872 Возвращает value.first
```

<a id="sym-2065269"></a>

## absl::container_internal::map_params::key

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_map.h, строка 874 · function

```
const Key & absl::container_internal::map_params::key(const slot_type * s)
```

Возвращает результат slot_policy::key с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 874–874

```
874 Возвращает slot_policy::key(s)
```

<a id="sym-2065270"></a>

## absl::container_internal::map_params::key

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_map.h, строка 875 · function

```
const Key & absl::container_internal::map_params::key(slot_type * s)
```

Возвращает результат slot_policy::key с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 875–875

```
875 Возвращает slot_policy::key(s)
```

<a id="sym-2065271"></a>

## absl::container_internal::map_params::mutable_key

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_map.h, строка 877 · function

```
decltype(slot_policy::mutable_key (s)) absl::container_internal::map_params::mutable_key(slot_type * s)
```

Возвращает результат slot_policy::mutable_key с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 877–880

```
879 Возвращает slot_policy::mutable_key(s)
```

<a id="sym-2065272"></a>

## absl::container_internal::map_params::value

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_map.h, строка 881 · function

```
mapped_type & absl::container_internal::map_params::value(value_type * value)
```

Границы Ctags · строки 881–881

```
881 Возвращает value->second
```

<a id="sym-2065273"></a>

## absl::btree_set::btree_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_set.h, строка 138 · function

```
absl::btree_set::btree_set()
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-2065274"></a>

## absl::swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_set.h, строка 416 · function

```
void absl::swap(btree_set<K,C,A> & x,btree_set<K,C,A> & y)
```

Возвращает результат x.swap с аргументами y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–418

```
417 Возвращает x.swap(y)
```

<a id="sym-2065275"></a>

## absl::erase_if

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_set.h, строка 425 · function

```
btree_set<K,C,A>::size_type absl::erase_if(btree_set<K,C,A> & set,Pred pred)
```

AST · строки 425–428

```
427 Возвращает container_internal::btree_access::erase_if(set, std::move(pred))
```

<a id="sym-2065276"></a>

## absl::btree_multiset::btree_multiset

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_set.h, строка 494 · function

```
absl::btree_multiset::btree_multiset()
```

AST · строки 494–494

```
494 Пустое тело функции.
```

<a id="sym-2065277"></a>

## absl::swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_set.h, строка 753 · function

```
void absl::swap(btree_multiset<K,C,A> & x,btree_multiset<K,C,A> & y)
```

Возвращает результат x.swap с аргументами y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 753–755

```
754 Возвращает x.swap(y)
```

<a id="sym-2065278"></a>

## absl::erase_if

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_set.h, строка 762 · function

```
btree_multiset<K,C,A>::size_type absl::erase_if(btree_multiset<K,C,A> & set,Pred pred)
```

AST · строки 762–765

```
764 Возвращает container_internal::btree_access::erase_if(set, std::move(pred))
```

<a id="sym-2065279"></a>

## absl::container_internal::set_slot_policy::element

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_set.h, строка 777 · function

```
value_type & absl::container_internal::set_slot_policy::element(slot_type * slot)
```

Границы Ctags · строки 777–777

```
777 Возвращает *slot
```

<a id="sym-2065280"></a>

## absl::container_internal::set_slot_policy::element

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_set.h, строка 778 · function

```
const value_type & absl::container_internal::set_slot_policy::element(const slot_type * slot)
```

Границы Ctags · строки 778–778

```
778 Возвращает *slot
```

<a id="sym-2065281"></a>

## absl::container_internal::set_slot_policy::construct

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_set.h, строка 781 · function

```
void absl::container_internal::set_slot_policy::construct(Alloc * alloc,slot_type * slot,Args &&...args)
```

AST · строки 781–784

```
782 Вызывает absl::allocator_traits<Alloc>::construct(*alloc, slot, std::forward<Args>(args)...)
```

<a id="sym-2065282"></a>

## absl::container_internal::set_slot_policy::construct

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_set.h, строка 787 · function

```
void absl::container_internal::set_slot_policy::construct(Alloc * alloc,slot_type * slot,slot_type * other)
```

AST · строки 787–789

```
788 Вызывает absl::allocator_traits<Alloc>::construct(*alloc, slot, std::move(*other))
```

<a id="sym-2065283"></a>

## absl::container_internal::set_slot_policy::construct

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_set.h, строка 792 · function

```
void absl::container_internal::set_slot_policy::construct(Alloc * alloc,slot_type * slot,const slot_type * other)
```

AST · строки 792–794

```
793 Вызывает absl::allocator_traits<Alloc>::construct(*alloc, slot, *other)
```

<a id="sym-2065284"></a>

## absl::container_internal::set_slot_policy::destroy

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_set.h, строка 797 · function

```
void absl::container_internal::set_slot_policy::destroy(Alloc * alloc,slot_type * slot)
```

AST · строки 797–799

```
798 Вызывает absl::allocator_traits<Alloc>::destroy(*alloc, slot)
```

<a id="sym-2065285"></a>

## absl::container_internal::set_params::key

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_set.h, строка 812 · function

```
const V & absl::container_internal::set_params::key(const V & value)
```

Границы Ctags · строки 812–814

```
813 Возвращает value
```

<a id="sym-2065286"></a>

## absl::container_internal::set_params::key

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_set.h, строка 815 · function

```
const Key & absl::container_internal::set_params::key(const slot_type * slot)
```

Границы Ctags · строки 815–815

```
815 Возвращает *slot
```

<a id="sym-2065287"></a>

## absl::container_internal::set_params::key

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_set.h, строка 816 · function

```
const Key & absl::container_internal::set_params::key(slot_type * slot)
```

Границы Ctags · строки 816–816

```
816 Возвращает *slot
```

<a id="sym-2065288"></a>

## absl::container_internal::KeyOfValue::type::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_test.h, строка 51 · function

```
const K & absl::container_internal::KeyOfValue::type::operator ()(const V & p) const
```

Границы Ctags · строки 51–51

```
51 Возвращает p.first
```

<a id="sym-2065289"></a>

## absl::container_internal::KeyOfValue::type::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_test.h, строка 60 · function

```
const K & absl::container_internal::KeyOfValue::type::operator ()(const K & k) const
```

Границы Ctags · строки 60–60

```
60 Возвращает k
```

<a id="sym-2065290"></a>

## absl::container_internal::GenerateDigits

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_test.h, строка 64 · function

```
char * absl::container_internal::GenerateDigits(char buf[16],unsigned val,unsigned maxval)
```

AST · строки 64–75

```
65 Вызывает assert(val <= maxval)
66 Объявляет — constexpr unsigned kBase = 64;
67 Объявляет — unsigned p = 15;
68 Записывает в buf[p--] значение 0
69 Цикл с условием — while (maxval > 0)
70   Записывает в buf[p--] значение ' ' + (val % kBase)
71   Обновляет val операцией /= с kBase
72   Обновляет maxval операцией /= с kBase
74 Возвращает buf + p + 1
```

<a id="sym-2065291"></a>

## absl::container_internal::Generator::Generator

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_test.h, строка 80 · function

```
absl::container_internal::Generator::Generator(int m)
```

AST · строки 80–80

```
80 Инициализирует — : maxval(m)
80 Пустое тело функции.
```

<a id="sym-2065292"></a>

## absl::container_internal::Generator::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_test.h, строка 81 · function

```
K absl::container_internal::Generator::operator ()(int i) const
```

AST · строки 81–84

```
82 Вызывает assert(i <= maxval)
83 Возвращает K(i)
```

<a id="sym-2065293"></a>

## absl::container_internal::Generator::Generator

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_test.h, строка 90 · function

```
absl::container_internal::Generator::Generator(int m)
```

AST · строки 90–90

```
90 Инициализирует — : maxval(m)
90 Пустое тело функции.
```

<a id="sym-2065294"></a>

## absl::container_internal::Generator::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_test.h, строка 91 · function

```
absl::Time absl::container_internal::Generator::operator ()(int i) const
```

Возвращает результат absl::FromUnixMillis с аргументами i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает absl::FromUnixMillis(i)
```

<a id="sym-2065295"></a>

## absl::container_internal::Generator::Generator

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_test.h, строка 97 · function

```
absl::container_internal::Generator::Generator(int m)
```

AST · строки 97–97

```
97 Инициализирует — : maxval(m)
97 Пустое тело функции.
```

<a id="sym-2065296"></a>

## absl::container_internal::Generator::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_test.h, строка 98 · function

```
std::string absl::container_internal::Generator::operator ()(int i) const
```

AST · строки 98–101

```
99 Объявляет — char buf[16];
100 Возвращает GenerateDigits(buf, i, maxval)
```

<a id="sym-2065297"></a>

## absl::container_internal::Generator::Generator

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_test.h, строка 107 · function

```
absl::container_internal::Generator::Generator(int m)
```

AST · строки 107–107

```
107 Инициализирует — : maxval(m)
107 Пустое тело функции.
```

<a id="sym-2065298"></a>

## absl::container_internal::Generator::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_test.h, строка 108 · function

```
Cord absl::container_internal::Generator::operator ()(int i) const
```

AST · строки 108–111

```
109 Объявляет — char buf[16];
110 Возвращает Cord(GenerateDigits(buf, i, maxval))
```

<a id="sym-2065299"></a>

## absl::container_internal::Generator::Generator

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_test.h, строка 119 · function

```
absl::container_internal::Generator::Generator(int m)
```

AST · строки 119–119

```
119 Инициализирует — : tgen(m), ugen(m)
119 Пустое тело функции.
```

<a id="sym-2065300"></a>

## absl::container_internal::Generator::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_test.h, строка 120 · function

```
std::pair<T,U> absl::container_internal::Generator::operator ()(int i) const
```

AST · строки 120–122

```
121 Возвращает std::make_pair(tgen(i), ugen(i))
```

<a id="sym-2065301"></a>

## absl::container_internal::GenerateNumbersWithSeed

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_test.h, строка 126 · function

```
std::vector<int> absl::container_internal::GenerateNumbersWithSeed(int n,int maxval,int seed)
```

AST · строки 126–145

```
130 Объявляет — std::minstd_rand0 rng(seed);
132 Объявляет — std::vector<int> values;
133 Объявляет — absl::flat_hash_set<int> unique_values;
134 Если (values.size() < n)
135   Цикл — for (int i = values.size(); i < n; i++)
136     Объявляет — int value;
137     Тело цикла — do
138       Записывает в value значение static_cast<int>(rng()) % (maxval + 1)
137     Условие продолжения — (!unique_values.insert(value).second)
141     Вызывает values.push_back(value)
144 Возвращает values
```

<a id="sym-2065302"></a>

## absl::container_internal::GenerateValuesWithSeed

Source/ThirdParty/abseil/20240722.0/include/absl/container/btree_test.h, строка 149 · function

```
std::vector<V> absl::container_internal::GenerateValuesWithSeed(int n,int maxval,int seed)
```

AST · строки 149–160

```
150 Объявляет — const std::vector<int> nums = GenerateNumbersWithSeed(n, maxval, seed);
151 Объявляет — Generator<V> gen(maxval);
152 Объявляет — std::vector<V> vec;
154 Вызывает vec.reserve(n)
155 Цикл — for (int i = 0; i < n; i++)
156   Вызывает vec.push_back(gen(nums[i]))
159 Возвращает vec
```

<a id="sym-2065303"></a>

## absl::FixedArray::NoexceptCopyable

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 90 · function

```
bool absl::FixedArray::NoexceptCopyable()
```

AST · строки 90–93

```
91 Возвращает std::is_nothrow_copy_constructible<StorageElement>::value && absl::allocator_is_nothrow<allocator_type>::value
```

<a id="sym-2065304"></a>

## absl::FixedArray::NoexceptMovable

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 94 · function

```
bool absl::FixedArray::NoexceptMovable()
```

AST · строки 94–97

```
95 Возвращает std::is_nothrow_move_constructible<StorageElement>::value && absl::allocator_is_nothrow<allocator_type>::value
```

<a id="sym-2065305"></a>

## absl::FixedArray::DefaultConstructorIsNonTrivial

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 98 · function

```
bool absl::FixedArray::DefaultConstructorIsNonTrivial()
```

AST · строки 98–100

```
99 Возвращает !absl::is_trivially_default_constructible<StorageElement>::value
```

<a id="sym-2065306"></a>

## absl::FixedArray::FixedArray

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 120 · function

```
absl::FixedArray::FixedArray(const FixedArray & other)
```

AST · строки 120–123

```
121 Инициализирует — : FixedArray(other, AllocatorTraits::select_on_container_copy_construction( other.storage_.alloc()))
123 Пустое тело функции.
```

<a id="sym-2065307"></a>

## absl::FixedArray::FixedArray

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 125 · function

```
absl::FixedArray::FixedArray(const FixedArray & other,const allocator_type & a)
```

AST · строки 125–127

```
127 Инициализирует — : FixedArray(other.begin(), other.end(), a)
127 Пустое тело функции.
```

<a id="sym-2065308"></a>

## absl::FixedArray::FixedArray

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 129 · function

```
absl::FixedArray::FixedArray(FixedArray && other)
```

AST · строки 129–130

```
130 Инициализирует — : FixedArray(std::move(other), other.storage_.alloc())
130 Пустое тело функции.
```

<a id="sym-2065309"></a>

## absl::FixedArray::FixedArray

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 132 · function

```
absl::FixedArray::FixedArray(FixedArray && other,const allocator_type & a)
```

AST · строки 132–135

```
134 Инициализирует — : FixedArray(std::make_move_iterator(other.begin()), std::make_move_iterator(other.end()), a)
135 Пустое тело функции.
```

<a id="sym-2065310"></a>

## absl::FixedArray::FixedArray

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 139 · function

```
absl::FixedArray::FixedArray(size_type n,const allocator_type & a=allocator_type ())
```

AST · строки 139–145

```
140 Инициализирует — : storage_(n, a)
141 Если (DefaultConstructorIsNonTrivial())
142   Вызывает memory_internal::ConstructRange(storage_.alloc(), storage_.begin(), storage_.end())
```

<a id="sym-2065311"></a>

## absl::FixedArray::FixedArray

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 148 · function

```
absl::FixedArray::FixedArray(size_type n,const value_type & val,const allocator_type & a=allocator_type ())
```

AST · строки 148–153

```
150 Инициализирует — : storage_(n, a)
151 Вызывает memory_internal::ConstructRange(storage_.alloc(), storage_.begin(), storage_.end(), val)
```

<a id="sym-2065312"></a>

## absl::FixedArray::FixedArray

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 156 · function

```
absl::FixedArray::FixedArray(std::initializer_list<value_type> init_list,const allocator_type & a=allocator_type ())
```

AST · строки 156–158

```
158 Инициализирует — : FixedArray(init_list.begin(), init_list.end(), a)
158 Пустое тело функции.
```

<a id="sym-2065313"></a>

## absl::FixedArray::FixedArray

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 164 · function

```
absl::FixedArray::FixedArray(Iterator first,Iterator last,const allocator_type & a=allocator_type ())
```

AST · строки 164–168

```
166 Инициализирует — : storage_(std::distance(first, last), a)
167 Вызывает memory_internal::CopyRange(storage_.alloc(), storage_.begin(), first, last)
```

<a id="sym-2065314"></a>

## absl::FixedArray::~FixedArray

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 170 · function

```
absl::FixedArray::~FixedArray()
```

AST · строки 170–174

```
171 Цикл — for (auto* cur = storage_.begin(); cur != storage_.end(); ++cur)
172   Вызывает AllocatorTraits::destroy(storage_.alloc(), cur)
```

<a id="sym-2065315"></a>

## absl::FixedArray::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 178 · prototype

```
void absl::FixedArray::operator =(FixedArray &&)
```

Явное объявление · строки 178–178

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2065316"></a>

## absl::FixedArray::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 179 · prototype

```
void absl::FixedArray::operator =(const FixedArray &)
```

Явное объявление · строки 179–179

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2065317"></a>

## absl::FixedArray::size

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 184 · function

```
size_type absl::FixedArray::size() const
```

Возвращает результат storage_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–184

```
184 Возвращает storage_.size()
```

<a id="sym-2065318"></a>

## absl::FixedArray::max_size

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 191 · function

```
size_type absl::FixedArray::max_size() const
```

AST · строки 191–193

```
192 Возвращает (std::numeric_limits<difference_type>::max)() / sizeof(value_type)
```

<a id="sym-2065319"></a>

## absl::FixedArray::empty

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 198 · function

```
bool absl::FixedArray::empty() const
```

AST · строки 198–198

```
198 Возвращает size() == 0
```

<a id="sym-2065320"></a>

## absl::FixedArray::memsize

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 203 · function

```
size_t absl::FixedArray::memsize() const
```

AST · строки 203–203

```
203 Возвращает size() * sizeof(value_type)
```

<a id="sym-2065321"></a>

## absl::FixedArray::data

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 209 · function

```
const_pointer absl::FixedArray::data() const
```

Границы Ctags · строки 209–211

```
210 Возвращает AsValueType(storage_.begin())
```

<a id="sym-2065322"></a>

## absl::FixedArray::data

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 216 · function

```
pointer absl::FixedArray::data()
```

Границы Ctags · строки 216–218

```
217 Возвращает AsValueType(storage_.begin())
```

<a id="sym-2065323"></a>

## absl::FixedArray::operator []

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 224 · function

```
reference absl::FixedArray::operator [](size_type i)
```

Границы Ctags · строки 224–227

```
225 Вызывает ABSL_HARDENING_ASSERT(i < size())
226 Возвращает data()[i]
```

<a id="sym-2065324"></a>

## absl::FixedArray::operator []

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 232 · function

```
const_reference absl::FixedArray::operator [](size_type i) const
```

AST · строки 232–235

```
233 Вызывает ABSL_HARDENING_ASSERT(i < size())
234 Возвращает data()[i]
```

<a id="sym-2065325"></a>

## absl::FixedArray::at

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 241 · function

```
reference absl::FixedArray::at(size_type i)
```

Границы Ctags · строки 241–246

```
242 Если (ABSL_PREDICT_FALSE(i >= size()))
243   Вызывает base_internal::ThrowStdOutOfRange("FixedArray::at failed bounds check")
245 Возвращает data()[i]
```

<a id="sym-2065326"></a>

## absl::FixedArray::at

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 250 · function

```
const_reference absl::FixedArray::at(size_type i) const
```

Границы Ctags · строки 250–255

```
251 Если (ABSL_PREDICT_FALSE(i >= size()))
252   Вызывает base_internal::ThrowStdOutOfRange("FixedArray::at failed bounds check")
254 Возвращает data()[i]
```

<a id="sym-2065327"></a>

## absl::FixedArray::front

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 260 · function

```
reference absl::FixedArray::front()
```

Границы Ctags · строки 260–263

```
261 Вызывает ABSL_HARDENING_ASSERT(!empty())
262 Возвращает data()[0]
```

<a id="sym-2065328"></a>

## absl::FixedArray::front

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 267 · function

```
const_reference absl::FixedArray::front() const
```

Границы Ctags · строки 267–270

```
268 Вызывает ABSL_HARDENING_ASSERT(!empty())
269 Возвращает data()[0]
```

<a id="sym-2065329"></a>

## absl::FixedArray::back

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 275 · function

```
reference absl::FixedArray::back()
```

Границы Ctags · строки 275–278

```
276 Вызывает ABSL_HARDENING_ASSERT(!empty())
277 Возвращает data()[size() - 1]
```

<a id="sym-2065330"></a>

## absl::FixedArray::back

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 282 · function

```
const_reference absl::FixedArray::back() const
```

Границы Ctags · строки 282–285

```
283 Вызывает ABSL_HARDENING_ASSERT(!empty())
284 Возвращает data()[size() - 1]
```

<a id="sym-2065331"></a>

## absl::FixedArray::begin

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 290 · function

```
iterator absl::FixedArray::begin()
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 290–290

```
290 Возвращает data()
```

<a id="sym-2065332"></a>

## absl::FixedArray::begin

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 294 · function

```
const_iterator absl::FixedArray::begin() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 294–294

```
294 Возвращает data()
```

<a id="sym-2065333"></a>

## absl::FixedArray::cbegin

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 299 · function

```
const_iterator absl::FixedArray::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 299–301

```
300 Возвращает begin()
```

<a id="sym-2065334"></a>

## absl::FixedArray::end

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 306 · function

```
iterator absl::FixedArray::end()
```

Границы Ctags · строки 306–306

```
306 Возвращает data() + size()
```

<a id="sym-2065335"></a>

## absl::FixedArray::end

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 310 · function

```
const_iterator absl::FixedArray::end() const
```

Границы Ctags · строки 310–312

```
311 Возвращает data() + size()
```

<a id="sym-2065336"></a>

## absl::FixedArray::cend

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 317 · function

```
const_iterator absl::FixedArray::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 317–317

```
317 Возвращает end()
```

<a id="sym-2065337"></a>

## absl::FixedArray::rbegin

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 322 · function

```
reverse_iterator absl::FixedArray::rbegin()
```

Границы Ctags · строки 322–324

```
323 Возвращает reverse_iterator(end())
```

<a id="sym-2065338"></a>

## absl::FixedArray::rbegin

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 328 · function

```
const_reverse_iterator absl::FixedArray::rbegin() const
```

Границы Ctags · строки 328–330

```
329 Возвращает const_reverse_iterator(end())
```

<a id="sym-2065339"></a>

## absl::FixedArray::crbegin

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 335 · function

```
const_reverse_iterator absl::FixedArray::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 335–337

```
336 Возвращает rbegin()
```

<a id="sym-2065340"></a>

## absl::FixedArray::rend

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 342 · function

```
reverse_iterator absl::FixedArray::rend()
```

Границы Ctags · строки 342–344

```
343 Возвращает reverse_iterator(begin())
```

<a id="sym-2065341"></a>

## absl::FixedArray::rend

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 348 · function

```
const_reverse_iterator absl::FixedArray::rend() const
```

Границы Ctags · строки 348–350

```
349 Возвращает const_reverse_iterator(begin())
```

<a id="sym-2065342"></a>

## absl::FixedArray::crend

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 355 · function

```
const_reverse_iterator absl::FixedArray::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 355–357

```
356 Возвращает rend()
```

<a id="sym-2065343"></a>

## absl::FixedArray::fill

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 362 · function

```
void absl::FixedArray::fill(const value_type & val)
```

AST · строки 362–362

```
362 Вызывает std::fill(begin(), end(), val)
```

<a id="sym-2065344"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 366 · function

```
bool absl::operator ==(const FixedArray & lhs,const FixedArray & rhs)
```

AST · строки 366–368

```
367 Возвращает std::equal(lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
```

<a id="sym-2065345"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 370 · function

```
bool absl::operator !=(const FixedArray & lhs,const FixedArray & rhs)
```

AST · строки 370–372

```
371 Возвращает !(lhs == rhs)
```

<a id="sym-2065346"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 374 · function

```
bool absl::operator <(const FixedArray & lhs,const FixedArray & rhs)
```

AST · строки 374–377

```
375 Возвращает std::lexicographical_compare(lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
```

<a id="sym-2065347"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 379 · function

```
bool absl::operator >(const FixedArray & lhs,const FixedArray & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 379–381

```
380 Возвращает rhs < lhs
```

<a id="sym-2065348"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 383 · function

```
bool absl::operator <=(const FixedArray & lhs,const FixedArray & rhs)
```

AST · строки 383–385

```
384 Возвращает !(rhs < lhs)
```

<a id="sym-2065349"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 387 · function

```
bool absl::operator >=(const FixedArray & lhs,const FixedArray & rhs)
```

AST · строки 387–389

```
388 Возвращает !(lhs < rhs)
```

<a id="sym-2065350"></a>

## absl::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 392 · function

```
H absl::AbslHashValue(H h,const FixedArray & v)
```

AST · строки 392–395

```
393 Возвращает H::combine(H::combine_contiguous(std::move(h), v.data(), v.size()), v.size())
```

<a id="sym-2065351"></a>

## absl::FixedArray::AsValueType

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 428 · function

```
pointer absl::FixedArray::AsValueType(pointer ptr)
```

AST · строки 428–428

```
428 Возвращает ptr
```

<a id="sym-2065352"></a>

## absl::FixedArray::AsValueType

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 429 · function

```
pointer absl::FixedArray::AsValueType(StorageElementWrapper<value_type> * ptr)
```

Возвращает результат std::addressof с аргументами ptr->array. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–431

```
430 Возвращает std::addressof(ptr->array)
```

<a id="sym-2065353"></a>

## absl::FixedArray::NonEmptyInlinedStorage::data

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 438 · function

```
StorageElement * absl::FixedArray::NonEmptyInlinedStorage::data()
```

AST · строки 438–438

```
438 Возвращает reinterpret_cast<StorageElement*>(buff_)
```

<a id="sym-2065354"></a>

## absl::FixedArray::NonEmptyInlinedStorage::AnnotateConstruct

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 439 · prototype

```
void absl::FixedArray::NonEmptyInlinedStorage::AnnotateConstruct(size_type n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065355"></a>

## absl::FixedArray::NonEmptyInlinedStorage::AnnotateDestruct

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 440 · prototype

```
void absl::FixedArray::NonEmptyInlinedStorage::AnnotateDestruct(size_type n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065356"></a>

## absl::FixedArray::NonEmptyInlinedStorage::RedzoneBegin

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 443 · function

```
void * absl::FixedArray::NonEmptyInlinedStorage::RedzoneBegin()
```

Применяет унарный оператор & к redzone_begin_ и возвращает результат.

AST · строки 443–443

```
443 Возвращает &redzone_begin_
```

<a id="sym-2065357"></a>

## absl::FixedArray::NonEmptyInlinedStorage::RedzoneEnd

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 444 · function

```
void * absl::FixedArray::NonEmptyInlinedStorage::RedzoneEnd()
```

AST · строки 444–444

```
444 Возвращает &redzone_end_ + 1
```

<a id="sym-2065358"></a>

## absl::FixedArray::NonEmptyInlinedStorage::ABSL_ADDRESS_SANITIZER_REDZONE

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 448 · prototype

```
absl::FixedArray::NonEmptyInlinedStorage::ABSL_ADDRESS_SANITIZER_REDZONE(redzone_begin_)
```

[Одноимённые определения макроса](macros.md#macro-1)

<a id="sym-2065359"></a>

## absl::FixedArray::NonEmptyInlinedStorage::ABSL_ADDRESS_SANITIZER_REDZONE

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 450 · prototype

```
absl::FixedArray::NonEmptyInlinedStorage::ABSL_ADDRESS_SANITIZER_REDZONE(redzone_end_)
```

[Одноимённые определения макроса](macros.md#macro-1)

<a id="sym-2065360"></a>

## absl::FixedArray::EmptyInlinedStorage::data

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 455 · function

```
StorageElement * absl::FixedArray::EmptyInlinedStorage::data()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 455–455

```
455 Возвращает nullptr
```

<a id="sym-2065361"></a>

## absl::FixedArray::EmptyInlinedStorage::AnnotateConstruct

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 456 · function

```
void absl::FixedArray::EmptyInlinedStorage::AnnotateConstruct(size_type)
```

AST · строки 456–456

```
456 Пустое тело функции.
```

<a id="sym-2065362"></a>

## absl::FixedArray::EmptyInlinedStorage::AnnotateDestruct

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 457 · function

```
void absl::FixedArray::EmptyInlinedStorage::AnnotateDestruct(size_type)
```

AST · строки 457–457

```
457 Пустое тело функции.
```

<a id="sym-2065363"></a>

## absl::FixedArray::Storage::Storage

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 474 · function

```
absl::FixedArray::Storage::Storage(size_type n,const allocator_type & a)
```

AST · строки 474–475

```
475 Инициализирует — : size_alloc_(n, a), data_(InitializeData())
475 Пустое тело функции.
```

<a id="sym-2065364"></a>

## absl::FixedArray::Storage::~Storage

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 477 · function

```
absl::FixedArray::Storage::~Storage()
```

AST · строки 477–483

```
478 Если (UsingInlinedStorage(size()))
479   Вызывает InlinedStorage::AnnotateDestruct(size())
480 Иначе
481   Вызывает AllocatorTraits::deallocate(alloc(), AsValueType(begin()), size())
```

<a id="sym-2065365"></a>

## absl::FixedArray::Storage::size

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 485 · function

```
size_type absl::FixedArray::Storage::size() const
```

AST · строки 485–485

```
485 Возвращает size_alloc_.template get<0>()
```

<a id="sym-2065366"></a>

## absl::FixedArray::Storage::begin

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 486 · function

```
StorageElement * absl::FixedArray::Storage::begin() const
```

AST · строки 486–486

```
486 Возвращает data_
```

<a id="sym-2065367"></a>

## absl::FixedArray::Storage::end

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 487 · function

```
StorageElement * absl::FixedArray::Storage::end() const
```

AST · строки 487–487

```
487 Возвращает begin() + size()
```

<a id="sym-2065368"></a>

## absl::FixedArray::Storage::alloc

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 488 · function

```
allocator_type & absl::FixedArray::Storage::alloc()
```

Границы Ctags · строки 488–488

```
488 Возвращает size_alloc_.template get<1>()
```

<a id="sym-2065369"></a>

## absl::FixedArray::Storage::alloc

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 489 · function

```
const allocator_type & absl::FixedArray::Storage::alloc() const
```

Границы Ctags · строки 489–491

```
490 Возвращает size_alloc_.template get<1>()
```

<a id="sym-2065370"></a>

## absl::FixedArray::Storage::UsingInlinedStorage

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 494 · function

```
bool absl::FixedArray::Storage::UsingInlinedStorage(size_type n)
```

Результат определяет оператор <= для левого операнда n и правого операнда inline_elements.

AST · строки 494–496

```
495 Возвращает n <= inline_elements
```

<a id="sym-2065371"></a>

## absl::FixedArray::Storage::InitializeData

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 501 · function

```
ABSL_ATTRIBUTE_NOINLINE StorageElement * absl::FixedArray::Storage::InitializeData()
```

AST · строки 501–509

```
502 Если (UsingInlinedStorage(size()))
503   Вызывает InlinedStorage::AnnotateConstruct(size())
504   Возвращает InlinedStorage::data()
505 Иначе
506   Возвращает reinterpret_cast<StorageElement*>( AllocatorTraits::allocate(alloc(), size()))
```

<a id="sym-2065372"></a>

## absl::FixedArray::NonEmptyInlinedStorage::AnnotateConstruct

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 529 · function

```
void absl::FixedArray::NonEmptyInlinedStorage::AnnotateConstruct(typename FixedArray<T,N,A>::size_type n)
```

Границы Ctags · строки 529–539

```
531 Ветка препроцессора — #ifdef ABSL_HAVE_ADDRESS_SANITIZER
532   Если (!n)
532     Завершает вызов без значения
533   Вызывает ABSL_ANNOTATE_CONTIGUOUS_CONTAINER(data(), RedzoneEnd(), RedzoneEnd(), data() + n)
535   Вызывает ABSL_ANNOTATE_CONTIGUOUS_CONTAINER(RedzoneBegin(), data(), data(), RedzoneBegin())
538 Вызывает static_cast<void>(n)
```

<a id="sym-2065373"></a>

## absl::FixedArray::NonEmptyInlinedStorage::AnnotateDestruct

Source/ThirdParty/abseil/20240722.0/include/absl/container/fixed_array.h, строка 542 · function

```
void absl::FixedArray::NonEmptyInlinedStorage::AnnotateDestruct(typename FixedArray<T,N,A>::size_type n)
```

Границы Ctags · строки 542–552

```
544 Ветка препроцессора — #ifdef ABSL_HAVE_ADDRESS_SANITIZER
545   Если (!n)
545     Завершает вызов без значения
546   Вызывает ABSL_ANNOTATE_CONTIGUOUS_CONTAINER(data(), RedzoneEnd(), data() + n, RedzoneEnd())
548   Вызывает ABSL_ANNOTATE_CONTIGUOUS_CONTAINER(RedzoneBegin(), data(), RedzoneBegin(), data())
551 Вызывает static_cast<void>(n)
```

<a id="sym-2065374"></a>

## absl::flat_hash_map::flat_hash_map

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_map.h, строка 175 · function

```
absl::flat_hash_map::flat_hash_map()
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-2065375"></a>

## absl::erase_if

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_map.h, строка 572 · function

```
flat_hash_map<K,V,H,E,A>::size_type absl::erase_if(flat_hash_map<K,V,H,E,A> & c,Predicate pred)
```

Возвращает результат container_internal::EraseIf с аргументами pred, &c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–575

```
574 Возвращает container_internal::EraseIf(pred, &c)
```

<a id="sym-2065376"></a>

## absl::container_internal::c_for_each_fast

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_map.h, строка 587 · function

```
decay_t<Function> absl::container_internal::c_for_each_fast(const flat_hash_map<K,V,H,E,A> & c,Function && f)
```

AST · строки 587–591

```
589 Вызывает container_internal::ForEach(f, &c)
590 Возвращает f
```

<a id="sym-2065377"></a>

## absl::container_internal::c_for_each_fast

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_map.h, строка 594 · function

```
decay_t<Function> absl::container_internal::c_for_each_fast(flat_hash_map<K,V,H,E,A> & c,Function && f)
```

AST · строки 594–598

```
596 Вызывает container_internal::ForEach(f, &c)
597 Возвращает f
```

<a id="sym-2065378"></a>

## absl::container_internal::c_for_each_fast

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_map.h, строка 601 · function

```
decay_t<Function> absl::container_internal::c_for_each_fast(flat_hash_map<K,V,H,E,A> && c,Function && f)
```

AST · строки 601–605

```
603 Вызывает container_internal::ForEach(f, &c)
604 Возвращает f
```

<a id="sym-2065379"></a>

## absl::container_internal::FlatHashMapPolicy::construct

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_map.h, строка 620 · function

```
void absl::container_internal::FlatHashMapPolicy::construct(Allocator * alloc,slot_type * slot,Args &&...args)
```

AST · строки 620–622

```
621 Вызывает slot_policy::construct(alloc, slot, std::forward<Args>(args)...)
```

<a id="sym-2065380"></a>

## absl::container_internal::FlatHashMapPolicy::destroy

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_map.h, строка 626 · function

```
auto absl::container_internal::FlatHashMapPolicy::destroy(Allocator * alloc,slot_type * slot)
```

Возвращает результат slot_policy::destroy с аргументами alloc, slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 626–628

```
627 Возвращает slot_policy::destroy(alloc, slot)
```

<a id="sym-2065381"></a>

## absl::container_internal::FlatHashMapPolicy::transfer

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_map.h, строка 631 · function

```
auto absl::container_internal::FlatHashMapPolicy::transfer(Allocator * alloc,slot_type * new_slot,slot_type * old_slot)
```

Возвращает результат slot_policy::transfer с аргументами alloc, new_slot, old_slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–634

```
633 Возвращает slot_policy::transfer(alloc, new_slot, old_slot)
```

<a id="sym-2065382"></a>

## absl::container_internal::FlatHashMapPolicy::apply

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_map.h, строка 639 · function

```
decltype(absl::container_internal::DecomposePair (std::declval<F> (),std::declval<Args> ()...)) absl::container_internal::FlatHashMapPolicy::apply(F && f,Args &&...args)
```

AST · строки 639–642

```
640 Возвращает absl::container_internal::DecomposePair(std::forward<F>(f), std::forward<Args>(args)...)
```

<a id="sym-2065383"></a>

## absl::container_internal::FlatHashMapPolicy::get_hash_slot_fn

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_map.h, строка 645 · function

```
HashSlotFn absl::container_internal::FlatHashMapPolicy::get_hash_slot_fn()
```

AST · строки 645–649

```
646 Возвращает memory_internal::IsLayoutCompatible<K, V>::value ? &TypeErasedApplyToSlotFn<Hash, K> : nullptr
```

<a id="sym-2065384"></a>

## absl::container_internal::FlatHashMapPolicy::space_used

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_map.h, строка 651 · function

```
size_t absl::container_internal::FlatHashMapPolicy::space_used(const slot_type *)
```

AST · строки 651–651

```
651 Возвращает 0
```

<a id="sym-2065385"></a>

## absl::container_internal::FlatHashMapPolicy::element

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_map.h, строка 653 · function

```
std::pair<const K,V> & absl::container_internal::FlatHashMapPolicy::element(slot_type * slot)
```

Границы Ctags · строки 653–653

```
653 Возвращает slot->value
```

<a id="sym-2065386"></a>

## absl::container_internal::FlatHashMapPolicy::value

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_map.h, строка 655 · function

```
V & absl::container_internal::FlatHashMapPolicy::value(std::pair<const K,V> * kv)
```

Границы Ctags · строки 655–655

```
655 Возвращает kv->second
```

<a id="sym-2065387"></a>

## absl::container_internal::FlatHashMapPolicy::value

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_map.h, строка 656 · function

```
const V & absl::container_internal::FlatHashMapPolicy::value(const std::pair<const K,V> * kv)
```

Границы Ctags · строки 656–656

```
656 Возвращает kv->second
```

<a id="sym-2065388"></a>

## absl::flat_hash_set::flat_hash_set

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_set.h, строка 171 · function

```
absl::flat_hash_set::flat_hash_set()
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-2065389"></a>

## absl::erase_if

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_set.h, строка 476 · function

```
flat_hash_set<T,H,E,A>::size_type absl::erase_if(flat_hash_set<T,H,E,A> & c,Predicate pred)
```

Возвращает результат container_internal::EraseIf с аргументами pred, &c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–479

```
478 Возвращает container_internal::EraseIf(pred, &c)
```

<a id="sym-2065390"></a>

## absl::container_internal::c_for_each_fast

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_set.h, строка 490 · function

```
decay_t<Function> absl::container_internal::c_for_each_fast(const flat_hash_set<T,H,E,A> & c,Function && f)
```

AST · строки 490–494

```
492 Вызывает container_internal::ForEach(f, &c)
493 Возвращает f
```

<a id="sym-2065391"></a>

## absl::container_internal::c_for_each_fast

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_set.h, строка 496 · function

```
decay_t<Function> absl::container_internal::c_for_each_fast(flat_hash_set<T,H,E,A> & c,Function && f)
```

AST · строки 496–499

```
497 Вызывает container_internal::ForEach(f, &c)
498 Возвращает f
```

<a id="sym-2065392"></a>

## absl::container_internal::c_for_each_fast

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_set.h, строка 501 · function

```
decay_t<Function> absl::container_internal::c_for_each_fast(flat_hash_set<T,H,E,A> && c,Function && f)
```

AST · строки 501–504

```
502 Вызывает container_internal::ForEach(f, &c)
503 Возвращает f
```

<a id="sym-2065393"></a>

## absl::container_internal::FlatHashSetPolicy::construct

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_set.h, строка 518 · function

```
void absl::container_internal::FlatHashSetPolicy::construct(Allocator * alloc,slot_type * slot,Args &&...args)
```

AST · строки 518–521

```
519 Вызывает absl::allocator_traits<Allocator>::construct(*alloc, slot, std::forward<Args>(args)...)
```

<a id="sym-2065394"></a>

## absl::container_internal::FlatHashSetPolicy::destroy

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_set.h, строка 525 · function

```
auto absl::container_internal::FlatHashSetPolicy::destroy(Allocator * alloc,slot_type * slot)
```

AST · строки 525–528

```
526 Вызывает absl::allocator_traits<Allocator>::destroy(*alloc, slot)
527 Возвращает IsDestructionTrivial<Allocator, slot_type>()
```

<a id="sym-2065395"></a>

## absl::container_internal::FlatHashSetPolicy::element

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_set.h, строка 530 · function

```
T & absl::container_internal::FlatHashSetPolicy::element(slot_type * slot)
```

Границы Ctags · строки 530–530

```
530 Возвращает *slot
```

<a id="sym-2065396"></a>

## absl::container_internal::FlatHashSetPolicy::apply

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_set.h, строка 535 · function

```
decltype(absl::container_internal::DecomposeValue (std::declval<F> (),std::declval<Args> ()...)) absl::container_internal::FlatHashSetPolicy::apply(F && f,Args &&...args)
```

AST · строки 535–538

```
536 Возвращает absl::container_internal::DecomposeValue( std::forward<F>(f), std::forward<Args>(args)...)
```

<a id="sym-2065397"></a>

## absl::container_internal::FlatHashSetPolicy::space_used

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_set.h, строка 540 · function

```
size_t absl::container_internal::FlatHashSetPolicy::space_used(const T *)
```

AST · строки 540–540

```
540 Возвращает 0
```

<a id="sym-2065398"></a>

## absl::container_internal::FlatHashSetPolicy::get_hash_slot_fn

Source/ThirdParty/abseil/20240722.0/include/absl/container/flat_hash_set.h, строка 543 · function

```
HashSlotFn absl::container_internal::FlatHashSetPolicy::get_hash_slot_fn()
```

AST · строки 543–545

```
544 Возвращает &TypeErasedApplyToSlotFn<Hash, T>
```

<a id="sym-2065399"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 124 · function

```
absl::InlinedVector::InlinedVector()
```

AST · строки 124–124

```
124 Инициализирует — : storage_()
124 Пустое тело функции.
```

<a id="sym-2065400"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 127 · function

```
absl::InlinedVector::InlinedVector(const allocator_type & allocator)
```

AST · строки 127–128

```
128 Инициализирует — : storage_(allocator)
128 Пустое тело функции.
```

<a id="sym-2065401"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 131 · function

```
absl::InlinedVector::InlinedVector(size_type n,const allocator_type & allocator=allocator_type ())
```

AST · строки 131–135

```
133 Инициализирует — : storage_(allocator)
134 Вызывает storage_.Initialize(DefaultValueAdapter<A>(), n)
```

<a id="sym-2065402"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 138 · function

```
absl::InlinedVector::InlinedVector(size_type n,const_reference v,const allocator_type & allocator=allocator_type ())
```

AST · строки 138–142

```
140 Инициализирует — : storage_(allocator)
141 Вызывает storage_.Initialize(CopyValueAdapter<A>(std::addressof(v)), n)
```

<a id="sym-2065403"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 145 · function

```
absl::InlinedVector::InlinedVector(std::initializer_list<value_type> list,const allocator_type & allocator=allocator_type ())
```

AST · строки 145–147

```
147 Инициализирует — : InlinedVector(list.begin(), list.end(), allocator)
147 Пустое тело функции.
```

<a id="sym-2065404"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 157 · function

```
absl::InlinedVector::InlinedVector(ForwardIterator first,ForwardIterator last,const allocator_type & allocator=allocator_type ())
```

AST · строки 157–162

```
159 Инициализирует — : storage_(allocator)
160 Вызывает storage_.Initialize(IteratorValueAdapter<A, ForwardIterator>(first), static_cast<size_t>(std::distance(first, last)))
```

<a id="sym-2065405"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 168 · function

```
absl::InlinedVector::InlinedVector(InputIterator first,InputIterator last,const allocator_type & allocator=allocator_type ())
```

AST · строки 168–172

```
170 Инициализирует — : storage_(allocator)
171 Вызывает std::copy(first, last, std::back_inserter(*this))
```

<a id="sym-2065406"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 176 · function

```
absl::InlinedVector::InlinedVector(const InlinedVector & other)
```

AST · строки 176–177

```
177 Инициализирует — : InlinedVector(other, other.storage_.GetAllocator())
177 Пустое тело функции.
```

<a id="sym-2065407"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 181 · function

```
absl::InlinedVector::InlinedVector(const InlinedVector & other,const allocator_type & allocator)
```

AST · строки 181–200

```
182 Инициализирует — : storage_(allocator)
184 Если (other.empty())
185   Завершает вызов без значения
192 Если (absl::is_trivially_copy_constructible<value_type>::value && std::is_same<A, std::allocator<value_type>>::value && !other.storage_.GetIsAllocated())
195   Вызывает storage_.MemcpyFrom(other.storage_)
196   Завершает вызов без значения
199 Вызывает storage_.InitFrom(other.storage_)
```

<a id="sym-2065408"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 216 · function

```
absl::InlinedVector::InlinedVector(InlinedVector && other)
```

AST · строки 216–252

```
219 Инициализирует — : storage_(other.storage_.GetAllocator())
225 Если (absl::is_trivially_relocatable<value_type>::value && std::is_same<A, std::allocator<value_type>>::value)
227   Вызывает storage_.MemcpyFrom(other.storage_)
228   Вызывает other.storage_.SetInlinedSize(0)
229   Завершает вызов без значения
234 Если (other.storage_.GetIsAllocated())
235   Вызывает storage_.SetAllocation({other.storage_.GetAllocatedData(), other.storage_.GetAllocatedCapacity()})
237   Вызывает storage_.SetAllocatedSize(other.storage_.GetSize())
239   Вызывает other.storage_.SetInlinedSize(0)
240   Завершает вызов без значения
244 Объявляет — IteratorValueAdapter<A, MoveIterator<A>> other_values( MoveIterator<A>(other.storage_.GetInlinedData()));
247 Вызывает inlined_vector_internal::ConstructElements<A>( storage_.GetAllocator(), storage_.GetInlinedData(), other_values, other.storage_.GetSize())
251 Вызывает storage_.SetInlinedSize(other.storage_.GetSize())
```

<a id="sym-2065409"></a>

## absl::InlinedVector::InlinedVector

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 261 · function

```
absl::InlinedVector::InlinedVector(InlinedVector && other,const allocator_type & allocator)
```

AST · строки 261–294

```
265 Инициализирует — : storage_(allocator)
271 Если (absl::is_trivially_relocatable<value_type>::value && std::is_same<A, std::allocator<value_type>>::value)
273   Вызывает storage_.MemcpyFrom(other.storage_)
274   Вызывает other.storage_.SetInlinedSize(0)
275   Завершает вызов без значения
280 Если ((storage_.GetAllocator() == other.storage_.GetAllocator()) && other.storage_.GetIsAllocated())
282   Вызывает storage_.SetAllocation({other.storage_.GetAllocatedData(), other.storage_.GetAllocatedCapacity()})
284   Вызывает storage_.SetAllocatedSize(other.storage_.GetSize())
286   Вызывает other.storage_.SetInlinedSize(0)
287   Завершает вызов без значения
291 Вызывает storage_.Initialize( IteratorValueAdapter<A, MoveIterator<A>>(MoveIterator<A>(other.data())), other.size())
```

<a id="sym-2065410"></a>

## absl::InlinedVector::~InlinedVector

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 296 · function

```
absl::InlinedVector::~InlinedVector()
```

AST · строки 296–296

```
296 Пустое тело функции.
```

<a id="sym-2065411"></a>

## absl::InlinedVector::empty

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 305 · function

```
bool absl::InlinedVector::empty() const
```

AST · строки 305–305

```
305 Возвращает !size()
```

<a id="sym-2065412"></a>

## absl::InlinedVector::size

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 310 · function

```
size_type absl::InlinedVector::size() const
```

Возвращает результат storage_.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–310

```
310 Возвращает storage_.GetSize()
```

<a id="sym-2065413"></a>

## absl::InlinedVector::max_size

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 315 · function

```
size_type absl::InlinedVector::max_size() const
```

AST · строки 315–322

```
320 Возвращает (std::min)(AllocatorTraits<A>::max_size(storage_.GetAllocator()), (std::numeric_limits<size_type>::max)() / 2)
```

<a id="sym-2065414"></a>

## absl::InlinedVector::capacity

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 333 · function

```
size_type absl::InlinedVector::capacity() const
```

AST · строки 333–336

```
334 Возвращает storage_.GetIsAllocated() ? storage_.GetAllocatedCapacity() : storage_.GetInlinedCapacity()
```

<a id="sym-2065415"></a>

## absl::InlinedVector::data

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 344 · function

```
pointer absl::InlinedVector::data()
```

Границы Ctags · строки 344–347

```
345 Возвращает storage_.GetIsAllocated() ? storage_.GetAllocatedData() : storage_.GetInlinedData()
```

<a id="sym-2065416"></a>

## absl::InlinedVector::data

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 354 · function

```
const_pointer absl::InlinedVector::data() const
```

Границы Ctags · строки 354–357

```
355 Возвращает storage_.GetIsAllocated() ? storage_.GetAllocatedData() : storage_.GetInlinedData()
```

<a id="sym-2065417"></a>

## absl::InlinedVector::operator []

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 362 · function

```
reference absl::InlinedVector::operator [](size_type i)
```

Границы Ctags · строки 362–365

```
363 Вызывает ABSL_HARDENING_ASSERT(i < size())
364 Возвращает data()[i]
```

<a id="sym-2065418"></a>

## absl::InlinedVector::operator []

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 369 · function

```
const_reference absl::InlinedVector::operator [](size_type i) const
```

AST · строки 369–372

```
370 Вызывает ABSL_HARDENING_ASSERT(i < size())
371 Возвращает data()[i]
```

<a id="sym-2065419"></a>

## absl::InlinedVector::at

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 380 · function

```
reference absl::InlinedVector::at(size_type i)
```

Границы Ctags · строки 380–386

```
381 Если (ABSL_PREDICT_FALSE(i >= size()))
382   Вызывает base_internal::ThrowStdOutOfRange( "`InlinedVector::at(size_type)` failed bounds check")
385 Возвращает data()[i]
```

<a id="sym-2065420"></a>

## absl::InlinedVector::at

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 393 · function

```
const_reference absl::InlinedVector::at(size_type i) const
```

Границы Ctags · строки 393–399

```
394 Если (ABSL_PREDICT_FALSE(i >= size()))
395   Вызывает base_internal::ThrowStdOutOfRange( "`InlinedVector::at(size_type) const` failed bounds check")
398 Возвращает data()[i]
```

<a id="sym-2065421"></a>

## absl::InlinedVector::front

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 404 · function

```
reference absl::InlinedVector::front()
```

Границы Ctags · строки 404–407

```
405 Вызывает ABSL_HARDENING_ASSERT(!empty())
406 Возвращает data()[0]
```

<a id="sym-2065422"></a>

## absl::InlinedVector::front

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 411 · function

```
const_reference absl::InlinedVector::front() const
```

Границы Ctags · строки 411–414

```
412 Вызывает ABSL_HARDENING_ASSERT(!empty())
413 Возвращает data()[0]
```

<a id="sym-2065423"></a>

## absl::InlinedVector::back

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 419 · function

```
reference absl::InlinedVector::back()
```

Границы Ctags · строки 419–422

```
420 Вызывает ABSL_HARDENING_ASSERT(!empty())
421 Возвращает data()[size() - 1]
```

<a id="sym-2065424"></a>

## absl::InlinedVector::back

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 426 · function

```
const_reference absl::InlinedVector::back() const
```

Границы Ctags · строки 426–429

```
427 Вызывает ABSL_HARDENING_ASSERT(!empty())
428 Возвращает data()[size() - 1]
```

<a id="sym-2065425"></a>

## absl::InlinedVector::begin

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 434 · function

```
iterator absl::InlinedVector::begin()
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 434–434

```
434 Возвращает data()
```

<a id="sym-2065426"></a>

## absl::InlinedVector::begin

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 438 · function

```
const_iterator absl::InlinedVector::begin() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 438–440

```
439 Возвращает data()
```

<a id="sym-2065427"></a>

## absl::InlinedVector::end

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 445 · function

```
iterator absl::InlinedVector::end()
```

Границы Ctags · строки 445–447

```
446 Возвращает data() + size()
```

<a id="sym-2065428"></a>

## absl::InlinedVector::end

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 451 · function

```
const_iterator absl::InlinedVector::end() const
```

Границы Ctags · строки 451–453

```
452 Возвращает data() + size()
```

<a id="sym-2065429"></a>

## absl::InlinedVector::cbegin

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 458 · function

```
const_iterator absl::InlinedVector::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 458–460

```
459 Возвращает begin()
```

<a id="sym-2065430"></a>

## absl::InlinedVector::cend

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 465 · function

```
const_iterator absl::InlinedVector::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 465–467

```
466 Возвращает end()
```

<a id="sym-2065431"></a>

## absl::InlinedVector::rbegin

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 472 · function

```
reverse_iterator absl::InlinedVector::rbegin()
```

Границы Ctags · строки 472–474

```
473 Возвращает reverse_iterator(end())
```

<a id="sym-2065432"></a>

## absl::InlinedVector::rbegin

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 478 · function

```
const_reverse_iterator absl::InlinedVector::rbegin() const
```

Границы Ctags · строки 478–480

```
479 Возвращает const_reverse_iterator(end())
```

<a id="sym-2065433"></a>

## absl::InlinedVector::rend

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 485 · function

```
reverse_iterator absl::InlinedVector::rend()
```

Границы Ctags · строки 485–487

```
486 Возвращает reverse_iterator(begin())
```

<a id="sym-2065434"></a>

## absl::InlinedVector::rend

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 491 · function

```
const_reverse_iterator absl::InlinedVector::rend() const
```

Границы Ctags · строки 491–493

```
492 Возвращает const_reverse_iterator(begin())
```

<a id="sym-2065435"></a>

## absl::InlinedVector::crbegin

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 498 · function

```
const_reverse_iterator absl::InlinedVector::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 498–501

```
500 Возвращает rbegin()
```

<a id="sym-2065436"></a>

## absl::InlinedVector::crend

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 507 · function

```
const_reverse_iterator absl::InlinedVector::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 507–509

```
508 Возвращает rend()
```

<a id="sym-2065437"></a>

## absl::InlinedVector::get_allocator

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 514 · function

```
allocator_type absl::InlinedVector::get_allocator() const
```

Возвращает результат storage_.GetAllocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 514–514

```
514 Возвращает storage_.GetAllocator()
```

<a id="sym-2065438"></a>

## absl::InlinedVector::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 524 · function

```
InlinedVector & absl::InlinedVector::operator =(std::initializer_list<value_type> list)
```

Границы Ctags · строки 524–528

```
525 Вызывает assign(list.begin(), list.end())
527 Возвращает *this
```

<a id="sym-2065439"></a>

## absl::InlinedVector::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 532 · function

```
InlinedVector & absl::InlinedVector::operator =(const InlinedVector & other)
```

Границы Ctags · строки 532–539

```
533 Если (ABSL_PREDICT_TRUE(this != std::addressof(other)))
534   Объявляет — const_pointer other_data = other.data();
535   Вызывает assign(other_data, other_data + other.size())
538 Возвращает *this
```

<a id="sym-2065440"></a>

## absl::InlinedVector::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 546 · function

```
InlinedVector & absl::InlinedVector::operator =(InlinedVector && other)
```

Границы Ctags · строки 546–552

```
547 Если (ABSL_PREDICT_TRUE(this != std::addressof(other)))
548   Вызывает MoveAssignment(MoveAssignmentPolicy{}, std::move(other))
551 Возвращает *this
```

<a id="sym-2065441"></a>

## absl::InlinedVector::assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 557 · function

```
void absl::InlinedVector::assign(size_type n,const_reference v)
```

AST · строки 557–559

```
558 Вызывает storage_.Assign(CopyValueAdapter<A>(std::addressof(v)), n)
```

<a id="sym-2065442"></a>

## absl::InlinedVector::assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 563 · function

```
void absl::InlinedVector::assign(std::initializer_list<value_type> list)
```

AST · строки 563–565

```
564 Вызывает assign(list.begin(), list.end())
```

<a id="sym-2065443"></a>

## absl::InlinedVector::assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 573 · function

```
void absl::InlinedVector::assign(ForwardIterator first,ForwardIterator last)
```

AST · строки 573–576

```
574 Вызывает storage_.Assign(IteratorValueAdapter<A, ForwardIterator>(first), static_cast<size_t>(std::distance(first, last)))
```

<a id="sym-2065444"></a>

## absl::InlinedVector::assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 584 · function

```
void absl::InlinedVector::assign(InputIterator first,InputIterator last)
```

AST · строки 584–592

```
585 Объявляет — size_type i = 0;
586 Цикл — for (; i < size() && first != last; ++i, static_cast<void>(++first))
587   Записывает в data()[i] значение *first
590 Вызывает erase(data() + i, data() + size())
591 Вызывает std::copy(first, last, std::back_inserter(*this))
```

<a id="sym-2065445"></a>

## absl::InlinedVector::resize

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 600 · function

```
void absl::InlinedVector::resize(size_type n)
```

AST · строки 600–603

```
601 Вызывает ABSL_HARDENING_ASSERT(n <= max_size())
602 Вызывает storage_.Resize(DefaultValueAdapter<A>(), n)
```

<a id="sym-2065446"></a>

## absl::InlinedVector::resize

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 610 · function

```
void absl::InlinedVector::resize(size_type n,const_reference v)
```

AST · строки 610–613

```
611 Вызывает ABSL_HARDENING_ASSERT(n <= max_size())
612 Вызывает storage_.Resize(CopyValueAdapter<A>(std::addressof(v)), n)
```

<a id="sym-2065447"></a>

## absl::InlinedVector::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 619 · function

```
iterator absl::InlinedVector::insert(const_iterator pos,const_reference v)
```

Возвращает результат emplace с аргументами pos, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–622

```
621 Возвращает emplace(pos, v)
```

<a id="sym-2065448"></a>

## absl::InlinedVector::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 626 · function

```
iterator absl::InlinedVector::insert(const_iterator pos,value_type && v)
```

AST · строки 626–629

```
628 Возвращает emplace(pos, std::move(v))
```

<a id="sym-2065449"></a>

## absl::InlinedVector::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 634 · function

```
iterator absl::InlinedVector::insert(const_iterator pos,size_type n,const_reference v)
```

AST · строки 634–658

```
636 Вызывает ABSL_HARDENING_ASSERT(pos >= begin())
637 Вызывает ABSL_HARDENING_ASSERT(pos <= end())
639 Если (ABSL_PREDICT_TRUE(n != 0))
640   Объявляет — value_type dealias = v;
646   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
647     Операция — #pragma GCC diagnostic push
648     Операция — #pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
650   Возвращает storage_.Insert(pos, CopyValueAdapter<A>(std::addressof(dealias)), n)
652   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
653     Операция — #pragma GCC diagnostic pop
655 Иначе
656   Возвращает const_cast<iterator>(pos)
```

<a id="sym-2065450"></a>

## absl::InlinedVector::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 663 · function

```
iterator absl::InlinedVector::insert(const_iterator pos,std::initializer_list<value_type> list)
```

AST · строки 663–666

```
665 Возвращает insert(pos, list.begin(), list.end())
```

<a id="sym-2065451"></a>

## absl::InlinedVector::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 675 · function

```
iterator absl::InlinedVector::insert(const_iterator pos,ForwardIterator first,ForwardIterator last)
```

AST · строки 675–687

```
677 Вызывает ABSL_HARDENING_ASSERT(pos >= begin())
678 Вызывает ABSL_HARDENING_ASSERT(pos <= end())
680 Если (ABSL_PREDICT_TRUE(first != last))
681   Возвращает storage_.Insert( pos, IteratorValueAdapter<A, ForwardIterator>(first), static_cast<size_type>(std::distance(first, last)))
684 Иначе
685   Возвращает const_cast<iterator>(pos)
```

<a id="sym-2065452"></a>

## absl::InlinedVector::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 696 · function

```
iterator absl::InlinedVector::insert(const_iterator pos,InputIterator first,InputIterator last)
```

AST · строки 696–707

```
698 Вызывает ABSL_HARDENING_ASSERT(pos >= begin())
699 Вызывает ABSL_HARDENING_ASSERT(pos <= end())
701 Объявляет — size_type index = static_cast<size_type>(std::distance(cbegin(), pos));
702 Цикл — for (size_type i = index; first != last; ++i, static_cast<void>(++first))
703   Вызывает insert(data() + i, *first)
706 Возвращает iterator(data() + index)
```

<a id="sym-2065453"></a>

## absl::InlinedVector::emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 714 · function

```
iterator absl::InlinedVector::emplace(const_iterator pos,Args &&...args)
```

AST · строки 714–736

```
716 Вызывает ABSL_HARDENING_ASSERT(pos >= begin())
717 Вызывает ABSL_HARDENING_ASSERT(pos <= end())
719 Объявляет — value_type dealias(std::forward<Args>(args)...);
725 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
726   Операция — #pragma GCC diagnostic push
727   Операция — #pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
729 Возвращает storage_.Insert(pos, IteratorValueAdapter<A, MoveIterator<A>>( MoveIterator<A>(std::addressof(dealias))), 1)
733 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
734   Операция — #pragma GCC diagnostic pop
```

<a id="sym-2065454"></a>

## absl::InlinedVector::emplace_back

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 743 · function

```
reference absl::InlinedVector::emplace_back(Args &&...args)
```

Границы Ctags · строки 743–745

```
744 Возвращает storage_.EmplaceBack(std::forward<Args>(args)...)
```

<a id="sym-2065455"></a>

## absl::InlinedVector::push_back

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 750 · function

```
void absl::InlinedVector::push_back(const_reference v)
```

AST · строки 750–750

```
750 Вызывает static_cast<void>(emplace_back(v))
```

<a id="sym-2065456"></a>

## absl::InlinedVector::push_back

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 754 · function

```
void absl::InlinedVector::push_back(value_type && v)
```

AST · строки 754–756

```
755 Вызывает static_cast<void>(emplace_back(std::move(v)))
```

<a id="sym-2065457"></a>

## absl::InlinedVector::pop_back

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 761 · function

```
void absl::InlinedVector::pop_back()
```

AST · строки 761–766

```
762 Вызывает ABSL_HARDENING_ASSERT(!empty())
764 Вызывает AllocatorTraits<A>::destroy(storage_.GetAllocator(), data() + (size() - 1))
765 Вызывает storage_.SubtractSize(1)
```

<a id="sym-2065458"></a>

## absl::InlinedVector::erase

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 774 · function

```
iterator absl::InlinedVector::erase(const_iterator pos)
```

Границы Ctags · строки 774–792

```
775 Вызывает ABSL_HARDENING_ASSERT(pos >= begin())
776 Вызывает ABSL_HARDENING_ASSERT(pos < end())
783 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
784   Операция — #pragma GCC diagnostic push
785   Операция — #pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
786   Операция — #pragma GCC diagnostic ignored "-Wuninitialized"
788 Возвращает storage_.Erase(pos, pos + 1)
789 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
790   Операция — #pragma GCC diagnostic pop
```

<a id="sym-2065459"></a>

## absl::InlinedVector::erase

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 799 · function

```
iterator absl::InlinedVector::erase(const_iterator from,const_iterator to)
```

AST · строки 799–810

```
801 Вызывает ABSL_HARDENING_ASSERT(from >= begin())
802 Вызывает ABSL_HARDENING_ASSERT(from <= to)
803 Вызывает ABSL_HARDENING_ASSERT(to <= end())
805 Если (ABSL_PREDICT_TRUE(from != to))
806   Возвращает storage_.Erase(from, to)
807 Иначе
808   Возвращает const_cast<iterator>(from)
```

<a id="sym-2065460"></a>

## absl::InlinedVector::clear

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 816 · function

```
void absl::InlinedVector::clear()
```

AST · строки 816–822

```
817 Вызывает inlined_vector_internal::DestroyAdapter<A>::DestroyElements( storage_.GetAllocator(), data(), size())
819 Вызывает storage_.DeallocateIfAllocated()
821 Вызывает storage_.SetInlinedSize(0)
```

<a id="sym-2065461"></a>

## absl::InlinedVector::reserve

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 827 · function

```
void absl::InlinedVector::reserve(size_type n)
```

Передаёт управление storage_.Reserve с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 827–827

```
827 Вызывает storage_.Reserve(n)
```

<a id="sym-2065462"></a>

## absl::InlinedVector::shrink_to_fit

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 837 · function

```
void absl::InlinedVector::shrink_to_fit()
```

AST · строки 837–841

```
838 Если (storage_.GetIsAllocated())
839   Вызывает storage_.ShrinkToFit()
```

<a id="sym-2065463"></a>

## absl::InlinedVector::swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 846 · function

```
void absl::InlinedVector::swap(InlinedVector & other)
```

AST · строки 846–850

```
847 Если (ABSL_PREDICT_TRUE(this != std::addressof(other)))
848   Вызывает storage_.Swap(std::addressof(other.storage_))
```

<a id="sym-2065464"></a>

## absl::InlinedVector::MoveAssignment

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 856 · function

```
void absl::InlinedVector::MoveAssignment(MemcpyPolicy,InlinedVector && other)
```

AST · строки 856–871

```
860 Операция — static_assert(absl::is_trivially_destructible<value_type>::value, "");
861 Операция — static_assert(std::is_same<A, std::allocator<value_type>>::value, "");
866 Вызывает storage_.DeallocateIfAllocated()
869 Вызывает storage_.MemcpyFrom(other.storage_)
870 Вызывает other.storage_.SetInlinedSize(0)
```

<a id="sym-2065465"></a>

## absl::InlinedVector::DestroyExistingAndAdopt

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 877 · function

```
void absl::InlinedVector::DestroyExistingAndAdopt(InlinedVector && other)
```

AST · строки 877–886

```
878 Вызывает ABSL_HARDENING_ASSERT(other.storage_.GetIsAllocated())
880 Вызывает inlined_vector_internal::DestroyAdapter<A>::DestroyElements( storage_.GetAllocator(), data(), size())
882 Вызывает storage_.DeallocateIfAllocated()
884 Вызывает storage_.MemcpyFrom(other.storage_)
885 Вызывает other.storage_.SetInlinedSize(0)
```

<a id="sym-2065466"></a>

## absl::InlinedVector::MoveAssignment

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 888 · function

```
void absl::InlinedVector::MoveAssignment(ElementwiseAssignPolicy,InlinedVector && other)
```

AST · строки 888–900

```
892 Если (other.storage_.GetIsAllocated())
893   Вызывает DestroyExistingAndAdopt(std::move(other))
894   Завершает вызов без значения
897 Вызывает storage_.Assign(IteratorValueAdapter<A, MoveIterator<A>>( MoveIterator<A>(other.storage_.GetInlinedData())), other.size())
```

<a id="sym-2065467"></a>

## absl::InlinedVector::MoveAssignment

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 902 · function

```
void absl::InlinedVector::MoveAssignment(ElementwiseConstructPolicy,InlinedVector && other)
```

AST · строки 902–921

```
906 Если (other.storage_.GetIsAllocated())
907   Вызывает DestroyExistingAndAdopt(std::move(other))
908   Завершает вызов без значения
911 Вызывает inlined_vector_internal::DestroyAdapter<A>::DestroyElements( storage_.GetAllocator(), data(), size())
913 Вызывает storage_.DeallocateIfAllocated()
915 Объявляет — IteratorValueAdapter<A, MoveIterator<A>> other_values( MoveIterator<A>(other.storage_.GetInlinedData()));
917 Вызывает inlined_vector_internal::ConstructElements<A>( storage_.GetAllocator(), storage_.GetInlinedData(), other_values, other.storage_.GetSize())
920 Вызывает storage_.SetInlinedSize(other.storage_.GetSize())
```

<a id="sym-2065468"></a>

## absl::swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 934 · function

```
void absl::swap(absl::InlinedVector<T,N,A> & a,absl::InlinedVector<T,N,A> & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 934–937

```
936 Вызывает a.swap(b)
```

<a id="sym-2065469"></a>

## absl::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 943 · function

```
bool absl::operator ==(const absl::InlinedVector<T,N,A> & a,const absl::InlinedVector<T,N,A> & b)
```

AST · строки 943–948

```
945 Объявляет — auto a_data = a.data();
946 Объявляет — auto b_data = b.data();
947 Возвращает std::equal(a_data, a_data + a.size(), b_data, b_data + b.size())
```

<a id="sym-2065470"></a>

## absl::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 954 · function

```
bool absl::operator !=(const absl::InlinedVector<T,N,A> & a,const absl::InlinedVector<T,N,A> & b)
```

AST · строки 954–957

```
956 Возвращает !(a == b)
```

<a id="sym-2065471"></a>

## absl::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 964 · function

```
bool absl::operator <(const absl::InlinedVector<T,N,A> & a,const absl::InlinedVector<T,N,A> & b)
```

AST · строки 964–970

```
966 Объявляет — auto a_data = a.data();
967 Объявляет — auto b_data = b.data();
968 Возвращает std::lexicographical_compare(a_data, a_data + a.size(), b_data, b_data + b.size())
```

<a id="sym-2065472"></a>

## absl::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 977 · function

```
bool absl::operator >(const absl::InlinedVector<T,N,A> & a,const absl::InlinedVector<T,N,A> & b)
```

Результат определяет оператор < для левого операнда b и правого операнда a.

AST · строки 977–980

```
979 Возвращает b < a
```

<a id="sym-2065473"></a>

## absl::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 987 · function

```
bool absl::operator <=(const absl::InlinedVector<T,N,A> & a,const absl::InlinedVector<T,N,A> & b)
```

AST · строки 987–990

```
989 Возвращает !(b < a)
```

<a id="sym-2065474"></a>

## absl::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 997 · function

```
bool absl::operator >=(const absl::InlinedVector<T,N,A> & a,const absl::InlinedVector<T,N,A> & b)
```

AST · строки 997–1000

```
999 Возвращает !(a < b)
```

<a id="sym-2065475"></a>

## absl::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/container/inlined_vector.h, строка 1007 · function

```
H absl::AbslHashValue(H h,const absl::InlinedVector<T,N,A> & a)
```

AST · строки 1007–1010

```
1008 Объявляет — auto size = a.size();
1009 Возвращает H::combine(H::combine_contiguous(std::move(h), a.data(), size), size)
```

<a id="sym-2065476"></a>

## absl::container_internal::BtreeGenerationsEnabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 91 · function

```
bool absl::container_internal::BtreeGenerationsEnabled()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–91

```
91 Возвращает true
```

<a id="sym-2065477"></a>

## absl::container_internal::StringBtreeDefaultLess::StringBtreeDefaultLess

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 108 · prototype

```
absl::container_internal::StringBtreeDefaultLess::StringBtreeDefaultLess()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2065478"></a>

## absl::container_internal::StringBtreeDefaultLess::StringBtreeDefaultLess

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 111 · function

```
absl::container_internal::StringBtreeDefaultLess::StringBtreeDefaultLess(std::less<std::string>)
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-2065479"></a>

## absl::container_internal::StringBtreeDefaultLess::StringBtreeDefaultLess

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 112 · function

```
absl::container_internal::StringBtreeDefaultLess::StringBtreeDefaultLess(std::less<absl::string_view>)
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-2065480"></a>

## absl::container_internal::StringBtreeDefaultLess::operator std::less<std::string>

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 115 · function

```
absl::container_internal::StringBtreeDefaultLess::operator std::less<std::string>() const
```

Границы Ctags · строки 115–115

```
115 Возвращает {}
```

<a id="sym-2065481"></a>

## absl::container_internal::StringBtreeDefaultLess::operator std::less<absl::string_view>

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 116 · function

```
absl::container_internal::StringBtreeDefaultLess::operator std::less<absl::string_view>() const
```

Границы Ctags · строки 116–116

```
116 Возвращает {}
```

<a id="sym-2065482"></a>

## absl::container_internal::StringBtreeDefaultLess::operator std::less<absl::Cord>

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 117 · function

```
absl::container_internal::StringBtreeDefaultLess::operator std::less<absl::Cord>() const
```

Границы Ctags · строки 117–117

```
117 Возвращает {}
```

<a id="sym-2065483"></a>

## absl::container_internal::StringBtreeDefaultLess::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 119 · function

```
absl::weak_ordering absl::container_internal::StringBtreeDefaultLess::operator ()(absl::string_view lhs,absl::string_view rhs) const
```

AST · строки 119–122

```
121 Возвращает compare_internal::compare_result_as_ordering(lhs.compare(rhs))
```

<a id="sym-2065484"></a>

## absl::container_internal::StringBtreeDefaultLess::StringBtreeDefaultLess

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 123 · function

```
absl::container_internal::StringBtreeDefaultLess::StringBtreeDefaultLess(std::less<absl::Cord>)
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-2065485"></a>

## absl::container_internal::StringBtreeDefaultLess::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 124 · function

```
absl::weak_ordering absl::container_internal::StringBtreeDefaultLess::operator ()(const absl::Cord & lhs,const absl::Cord & rhs) const
```

AST · строки 124–127

```
126 Возвращает compare_internal::compare_result_as_ordering(lhs.Compare(rhs))
```

<a id="sym-2065486"></a>

## absl::container_internal::StringBtreeDefaultLess::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 128 · function

```
absl::weak_ordering absl::container_internal::StringBtreeDefaultLess::operator ()(const absl::Cord & lhs,absl::string_view rhs) const
```

AST · строки 128–131

```
130 Возвращает compare_internal::compare_result_as_ordering(lhs.Compare(rhs))
```

<a id="sym-2065487"></a>

## absl::container_internal::StringBtreeDefaultLess::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 132 · function

```
absl::weak_ordering absl::container_internal::StringBtreeDefaultLess::operator ()(absl::string_view lhs,const absl::Cord & rhs) const
```

AST · строки 132–135

```
134 Возвращает compare_internal::compare_result_as_ordering(-rhs.Compare(lhs))
```

<a id="sym-2065488"></a>

## absl::container_internal::StringBtreeDefaultGreater::StringBtreeDefaultGreater

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 141 · prototype

```
absl::container_internal::StringBtreeDefaultGreater::StringBtreeDefaultGreater()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2065489"></a>

## absl::container_internal::StringBtreeDefaultGreater::StringBtreeDefaultGreater

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 143 · function

```
absl::container_internal::StringBtreeDefaultGreater::StringBtreeDefaultGreater(std::greater<std::string>)
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-2065490"></a>

## absl::container_internal::StringBtreeDefaultGreater::StringBtreeDefaultGreater

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 144 · function

```
absl::container_internal::StringBtreeDefaultGreater::StringBtreeDefaultGreater(std::greater<absl::string_view>)
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-2065491"></a>

## absl::container_internal::StringBtreeDefaultGreater::operator std::greater<std::string>

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 147 · function

```
absl::container_internal::StringBtreeDefaultGreater::operator std::greater<std::string>() const
```

Границы Ctags · строки 147–147

```
147 Возвращает {}
```

<a id="sym-2065492"></a>

## absl::container_internal::StringBtreeDefaultGreater::operator std::greater<absl::string_view>

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 148 · function

```
absl::container_internal::StringBtreeDefaultGreater::operator std::greater<absl::string_view>() const
```

Границы Ctags · строки 148–148

```
148 Возвращает {}
```

<a id="sym-2065493"></a>

## absl::container_internal::StringBtreeDefaultGreater::operator std::greater<absl::Cord>

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 149 · function

```
absl::container_internal::StringBtreeDefaultGreater::operator std::greater<absl::Cord>() const
```

Границы Ctags · строки 149–149

```
149 Возвращает {}
```

<a id="sym-2065494"></a>

## absl::container_internal::StringBtreeDefaultGreater::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 151 · function

```
absl::weak_ordering absl::container_internal::StringBtreeDefaultGreater::operator ()(absl::string_view lhs,absl::string_view rhs) const
```

AST · строки 151–154

```
153 Возвращает compare_internal::compare_result_as_ordering(rhs.compare(lhs))
```

<a id="sym-2065495"></a>

## absl::container_internal::StringBtreeDefaultGreater::StringBtreeDefaultGreater

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 155 · function

```
absl::container_internal::StringBtreeDefaultGreater::StringBtreeDefaultGreater(std::greater<absl::Cord>)
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-2065496"></a>

## absl::container_internal::StringBtreeDefaultGreater::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 156 · function

```
absl::weak_ordering absl::container_internal::StringBtreeDefaultGreater::operator ()(const absl::Cord & lhs,const absl::Cord & rhs) const
```

AST · строки 156–159

```
158 Возвращает compare_internal::compare_result_as_ordering(rhs.Compare(lhs))
```

<a id="sym-2065497"></a>

## absl::container_internal::StringBtreeDefaultGreater::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 160 · function

```
absl::weak_ordering absl::container_internal::StringBtreeDefaultGreater::operator ()(const absl::Cord & lhs,absl::string_view rhs) const
```

AST · строки 160–163

```
162 Возвращает compare_internal::compare_result_as_ordering(-lhs.Compare(rhs))
```

<a id="sym-2065498"></a>

## absl::container_internal::StringBtreeDefaultGreater::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 164 · function

```
absl::weak_ordering absl::container_internal::StringBtreeDefaultGreater::operator ()(absl::string_view lhs,const absl::Cord & rhs) const
```

AST · строки 164–167

```
166 Возвращает compare_internal::compare_result_as_ordering(rhs.Compare(lhs))
```

<a id="sym-2065499"></a>

## absl::container_internal::checked_compare_base::checked_compare_base

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 174 · function

```
absl::container_internal::checked_compare_base::checked_compare_base(Compare c)
```

AST · строки 174–174

```
174 Инициализирует — : Compare(std::move(c))
174 Пустое тело функции.
```

<a id="sym-2065500"></a>

## absl::container_internal::checked_compare_base::comp

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 175 · function

```
const Compare & absl::container_internal::checked_compare_base::comp() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 175–175

```
175 Возвращает *this
```

<a id="sym-2065501"></a>

## absl::container_internal::checked_compare_base::checked_compare_base

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 179 · function

```
absl::container_internal::checked_compare_base::checked_compare_base(Compare c)
```

AST · строки 179–179

```
179 Инициализирует — : compare(std::move(c))
179 Пустое тело функции.
```

<a id="sym-2065502"></a>

## absl::container_internal::checked_compare_base::comp

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 180 · function

```
const Compare & absl::container_internal::checked_compare_base::comp() const
```

Границы Ctags · строки 180–180

```
180 Возвращает compare
```

<a id="sym-2065503"></a>

## absl::container_internal::key_compare_adapter::checked_compare::is_self_equivalent

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 215 · function

```
bool absl::container_internal::key_compare_adapter::checked_compare::is_self_equivalent(const Key & k) const
```

AST · строки 215–218

```
217 Возвращает comp()(k, k) == 0
```

<a id="sym-2065504"></a>

## absl::container_internal::key_compare_adapter::checked_compare::is_self_equivalent

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 221 · function

```
bool absl::container_internal::key_compare_adapter::checked_compare::is_self_equivalent(const T &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 221–223

```
222 Возвращает true
```

<a id="sym-2065505"></a>

## absl::container_internal::key_compare_adapter::checked_compare::checked_compare

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 227 · function

```
absl::container_internal::key_compare_adapter::checked_compare::checked_compare(Compare comp)
```

AST · строки 227–227

```
227 Инициализирует — : Base(std::move(comp))
227 Пустое тело функции.
```

<a id="sym-2065506"></a>

## absl::container_internal::key_compare_adapter::checked_compare::operator Compare

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 230 · function

```
absl::container_internal::key_compare_adapter::checked_compare::operator Compare() const
```

Возвращает результат comp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 230–230

```
230 Возвращает comp()
```

<a id="sym-2065507"></a>

## absl::container_internal::key_compare_adapter::checked_compare::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 236 · function

```
bool absl::container_internal::key_compare_adapter::checked_compare::operator ()(const T & lhs,const U & rhs) const
```

AST · строки 236–245

```
240 Вызывает assert(is_self_equivalent(lhs))
241 Вызывает assert(is_self_equivalent(rhs))
242 Объявляет — const bool lhs_comp_rhs = comp()(lhs, rhs);
243 Вызывает assert(!lhs_comp_rhs || !comp()(rhs, lhs))
244 Возвращает lhs_comp_rhs
```

<a id="sym-2065508"></a>

## absl::container_internal::key_compare_adapter::checked_compare::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 252 · function

```
absl::weak_ordering absl::container_internal::key_compare_adapter::checked_compare::operator ()(const T & lhs,const U & rhs) const
```

AST · строки 252–270

```
256 Вызывает assert(is_self_equivalent(lhs))
257 Вызывает assert(is_self_equivalent(rhs))
258 Объявляет — const absl::weak_ordering lhs_comp_rhs = comp()(lhs, rhs);
259 Ветка препроцессора — #ifndef NDEBUG
260   Объявляет — const absl::weak_ordering rhs_comp_lhs = comp()(rhs, lhs);
261   Если (lhs_comp_rhs > 0)
262     Вызывает assert(rhs_comp_lhs < 0 && "lhs_comp_rhs > 0 -> rhs_comp_lhs < 0")
263   Иначе
263     Если (lhs_comp_rhs == 0)
264       Вызывает assert(rhs_comp_lhs == 0 && "lhs_comp_rhs == 0 -> rhs_comp_lhs == 0")
265     Иначе
266       Вызывает assert(rhs_comp_lhs > 0 && "lhs_comp_rhs < 0 -> rhs_comp_lhs > 0")
269 Возвращает lhs_comp_rhs
```

<a id="sym-2065509"></a>

## absl::container_internal::compare_has_valid_result_type

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 340 · function

```
bool absl::container_internal::compare_has_valid_result_type()
```

AST · строки 340–344

```
341 Операция — using compare_result_type = compare_result_t<Compare, Key, Key>;
342 Возвращает std::is_same<compare_result_type, bool>::value || std::is_convertible<compare_result_type, absl::weak_ordering>::value
```

<a id="sym-2065510"></a>

## absl::container_internal::map_value_compare::map_value_compare

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 354 · function

```
absl::container_internal::map_value_compare::map_value_compare(original_key_compare c)
```

AST · строки 354–354

```
354 Инициализирует — : comp(std::move(c))
354 Пустое тело функции.
```

<a id="sym-2065511"></a>

## absl::container_internal::map_value_compare::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 359 · function

```
decltype(comp (lhs.first,rhs.first)) absl::container_internal::map_value_compare::operator ()(const value_type & lhs,const value_type & rhs) const
```

Возвращает результат comp с аргументами lhs.first, rhs.first. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает comp(lhs.first, rhs.first)
```

<a id="sym-2065512"></a>

## absl::container_internal::common_params::can_have_multiple_equivalent_keys

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 422 · function

```
bool absl::container_internal::common_params::can_have_multiple_equivalent_keys()
```

AST · строки 422–426

```
423 Возвращает IsMulti || (IsTransparent<key_compare>::value && !std::is_same<LookupKey, Key>::value && !kIsKeyCompareStringAdapted)
```

<a id="sym-2065513"></a>

## absl::container_internal::upper_bound_adapter::upper_bound_adapter

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 451 · function

```
absl::container_internal::upper_bound_adapter::upper_bound_adapter(const Compare & c)
```

AST · строки 451–451

```
451 Инициализирует — : comp(c)
451 Пустое тело функции.
```

<a id="sym-2065514"></a>

## absl::container_internal::upper_bound_adapter::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 453 · function

```
bool absl::container_internal::upper_bound_adapter::operator ()(const K1 & a,const K2 & b) const
```

AST · строки 453–456

```
455 Возвращает !compare_internal::compare_result_as_less_than(comp(b, a))
```

<a id="sym-2065515"></a>

## absl::container_internal::SearchResult::HasMatch

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 469 · function

```
bool absl::container_internal::SearchResult::HasMatch()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 469–469

```
469 Возвращает true
```

<a id="sym-2065516"></a>

## absl::container_internal::SearchResult::IsEq

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 470 · function

```
bool absl::container_internal::SearchResult::IsEq() const
```

Результат определяет оператор == для левого операнда match и правого операнда MatchKind::kEq.

AST · строки 470–470

```
470 Возвращает match == MatchKind::kEq
```

<a id="sym-2065517"></a>

## absl::container_internal::SearchResult::SearchResult

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 478 · prototype

```
absl::container_internal::SearchResult::SearchResult()
```

Явное объявление · строки 478–478

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2065518"></a>

## absl::container_internal::SearchResult::SearchResult

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 479 · function

```
absl::container_internal::SearchResult::SearchResult(V v)
```

AST · строки 479–479

```
479 Инициализирует — : value(v)
479 Пустое тело функции.
```

<a id="sym-2065519"></a>

## absl::container_internal::SearchResult::SearchResult

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 480 · function

```
absl::container_internal::SearchResult::SearchResult(V v,MatchKind)
```

AST · строки 480–480

```
480 Инициализирует — : value(v)
480 Пустое тело функции.
```

<a id="sym-2065520"></a>

## absl::container_internal::SearchResult::HasMatch

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 484 · function

```
bool absl::container_internal::SearchResult::HasMatch()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 484–484

```
484 Возвращает false
```

<a id="sym-2065521"></a>

## absl::container_internal::SearchResult::IsEq

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 485 · function

```
bool absl::container_internal::SearchResult::IsEq()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 485–485

```
485 Возвращает false
```

<a id="sym-2065522"></a>

## absl::container_internal::btree_node::~btree_node

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 572 · prototype

```
absl::container_internal::btree_node::~btree_node()
```

Явное объявление · строки 572–572

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2065523"></a>

## absl::container_internal::btree_node::btree_node

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 573 · prototype

```
absl::container_internal::btree_node::btree_node(btree_node const &)
```

Явное объявление · строки 573–573

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2065524"></a>

## absl::container_internal::btree_node::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 574 · prototype

```
btree_node & absl::container_internal::btree_node::operator =(btree_node const &)
```

Явное объявление · строки 574–574

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2065525"></a>

## absl::container_internal::btree_node::btree_node

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 577 · prototype

```
absl::container_internal::btree_node::btree_node()
```

Явное объявление · строки 577–577

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2065526"></a>

## absl::container_internal::btree_node::SizeWithNSlots

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 587 · function

```
size_type absl::container_internal::btree_node::SizeWithNSlots(size_type n)
```

AST · строки 587–589

```
588 Возвращает leaf_layout_type(/*slots*/ n, /*children*/ 0).AllocSize()
```

<a id="sym-2065527"></a>

## absl::container_internal::btree_node::MinimumOverhead

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 591 · function

```
size_type absl::container_internal::btree_node::MinimumOverhead()
```

AST · строки 591–593

```
592 Возвращает SizeWithNSlots(1) - sizeof(slot_type)
```

<a id="sym-2065528"></a>

## absl::container_internal::btree_node::NodeTargetSlots

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 597 · function

```
size_type absl::container_internal::btree_node::NodeTargetSlots(const size_type begin,const size_type end)
```

AST · строки 597–604

```
599 Возвращает begin == end ? begin : SizeWithNSlots((begin + end) / 2 + 1) > params_type::kTargetNodeSize ? NodeTargetSlots(begin, (begin + end) / 2) : NodeTargetSlots((begin + end) / 2 + 1, end)
```

<a id="sym-2065529"></a>

## absl::container_internal::btree_node::LeafLayout

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 631 · function

```
leaf_layout_type absl::container_internal::btree_node::LeafLayout(const size_type slot_count=kNodeSlots)
```

Возвращает результат leaf_layout_type с аргументами slot_count, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–634

```
633 Возвращает leaf_layout_type(slot_count, 0)
```

<a id="sym-2065530"></a>

## absl::container_internal::btree_node::InternalLayout

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 635 · function

```
auto absl::container_internal::btree_node::InternalLayout()
```

Возвращает результат internal_layout_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–635

```
635 Возвращает internal_layout_type()
```

<a id="sym-2065531"></a>

## absl::container_internal::btree_node::LeafSize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 636 · function

```
size_type absl::container_internal::btree_node::LeafSize(const size_type slot_count=kNodeSlots)
```

AST · строки 636–638

```
637 Возвращает LeafLayout(slot_count).AllocSize()
```

<a id="sym-2065532"></a>

## absl::container_internal::btree_node::InternalSize

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 639 · function

```
size_type absl::container_internal::btree_node::InternalSize()
```

AST · строки 639–641

```
640 Возвращает InternalLayout().AllocSize()
```

<a id="sym-2065533"></a>

## absl::container_internal::btree_node::Alignment

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 643 · function

```
size_type absl::container_internal::btree_node::Alignment()
```

AST · строки 643–647

```
644 Операция — static_assert(LeafLayout(1).Alignment() == InternalLayout().Alignment(), "Alignment of all nodes must be equal.");
646 Возвращает InternalLayout().Alignment()
```

<a id="sym-2065534"></a>

## absl::container_internal::btree_node::GetField

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 652 · function

```
layout_type::ElementType * absl::container_internal::btree_node::GetField()
```

AST · строки 652–656

```
654 Вызывает assert(N < 4 || is_internal())
655 Возвращает InternalLayout().template Pointer<N>(reinterpret_cast<char *>(this))
```

<a id="sym-2065535"></a>

## absl::container_internal::btree_node::GetField

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 658 · function

```
const typename layout_type::ElementType * absl::container_internal::btree_node::GetField() const
```

AST · строки 658–662

```
659 Вызывает assert(N < 4 || is_internal())
660 Возвращает InternalLayout().template Pointer<N>( reinterpret_cast<const char *>(this))
```

<a id="sym-2065536"></a>

## absl::container_internal::btree_node::set_parent

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 663 · function

```
void absl::container_internal::btree_node::set_parent(btree_node * p)
```

AST · строки 663–663

```
663 Записывает в *GetField<0>() значение p
```

<a id="sym-2065537"></a>

## absl::container_internal::btree_node::mutable_finish

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 664 · function

```
field_type & absl::container_internal::btree_node::mutable_finish()
```

Границы Ctags · строки 664–664

```
664 Возвращает GetField<2>()[2]
```

<a id="sym-2065538"></a>

## absl::container_internal::btree_node::slot

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 665 · function

```
slot_type * absl::container_internal::btree_node::slot(size_type i)
```

AST · строки 665–665

```
665 Возвращает &GetField<3>()[i]
```

<a id="sym-2065539"></a>

## absl::container_internal::btree_node::start_slot

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 666 · function

```
slot_type * absl::container_internal::btree_node::start_slot()
```

AST · строки 666–666

```
666 Возвращает slot(start())
```

<a id="sym-2065540"></a>

## absl::container_internal::btree_node::finish_slot

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 667 · function

```
slot_type * absl::container_internal::btree_node::finish_slot()
```

AST · строки 667–667

```
667 Возвращает slot(finish())
```

<a id="sym-2065541"></a>

## absl::container_internal::btree_node::slot

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 668 · function

```
const slot_type * absl::container_internal::btree_node::slot(size_type i) const
```

AST · строки 668–668

```
668 Возвращает &GetField<3>()[i]
```

<a id="sym-2065542"></a>

## absl::container_internal::btree_node::set_position

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 669 · function

```
void absl::container_internal::btree_node::set_position(field_type v)
```

AST · строки 669–669

```
669 Записывает в GetField<2>()[0] значение v
```

<a id="sym-2065543"></a>

## absl::container_internal::btree_node::set_start

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 670 · function

```
void absl::container_internal::btree_node::set_start(field_type v)
```

AST · строки 670–670

```
670 Записывает в GetField<2>()[1] значение v
```

<a id="sym-2065544"></a>

## absl::container_internal::btree_node::set_finish

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 671 · function

```
void absl::container_internal::btree_node::set_finish(field_type v)
```

AST · строки 671–671

```
671 Записывает в GetField<2>()[2] значение v
```

<a id="sym-2065545"></a>

## absl::container_internal::btree_node::set_max_count

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 673 · function

```
void absl::container_internal::btree_node::set_max_count(field_type v)
```

AST · строки 673–673

```
673 Записывает в GetField<2>()[3] значение v
```

<a id="sym-2065546"></a>

## absl::container_internal::btree_node::is_leaf

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 678 · function

```
bool absl::container_internal::btree_node::is_leaf() const
```

AST · строки 678–678

```
678 Возвращает GetField<2>()[3] != kInternalNodeMaxCount
```

<a id="sym-2065547"></a>

## absl::container_internal::btree_node::is_internal

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 681 · function

```
bool absl::container_internal::btree_node::is_internal() const
```

AST · строки 681–681

```
681 Возвращает !is_leaf()
```

<a id="sym-2065548"></a>

## absl::container_internal::btree_node::position

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 684 · function

```
field_type absl::container_internal::btree_node::position() const
```

AST · строки 684–684

```
684 Возвращает GetField<2>()[0]
```

<a id="sym-2065549"></a>

## absl::container_internal::btree_node::start

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 687 · function

```
field_type absl::container_internal::btree_node::start() const
```

AST · строки 687–691

```
689 Вызывает assert(GetField<2>()[1] == 0)
690 Возвращает 0
```

<a id="sym-2065550"></a>

## absl::container_internal::btree_node::finish

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 694 · function

```
field_type absl::container_internal::btree_node::finish() const
```

AST · строки 694–694

```
694 Возвращает GetField<2>()[2]
```

<a id="sym-2065551"></a>

## absl::container_internal::btree_node::count

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 697 · function

```
field_type absl::container_internal::btree_node::count() const
```

AST · строки 697–700

```
698 Вызывает assert(finish() >= start())
699 Возвращает finish() - start()
```

<a id="sym-2065552"></a>

## absl::container_internal::btree_node::max_count

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 701 · function

```
field_type absl::container_internal::btree_node::max_count() const
```

AST · строки 701–708

```
704 Объявляет — const field_type max_count = GetField<2>()[3];
705 Возвращает max_count == field_type{kInternalNodeMaxCount} ? field_type{kNodeSlots} : max_count
```

<a id="sym-2065553"></a>

## absl::container_internal::btree_node::parent

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 711 · function

```
btree_node * absl::container_internal::btree_node::parent() const
```

AST · строки 711–711

```
711 Возвращает *GetField<0>()
```

<a id="sym-2065554"></a>

## absl::container_internal::btree_node::is_root

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 715 · function

```
bool absl::container_internal::btree_node::is_root() const
```

AST · строки 715–715

```
715 Возвращает parent()->is_leaf()
```

<a id="sym-2065555"></a>

## absl::container_internal::btree_node::make_root

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 716 · function

```
void absl::container_internal::btree_node::make_root()
```

AST · строки 716–720

```
717 Вызывает assert(parent()->is_root())
718 Вызывает set_generation(parent()->generation())
719 Вызывает set_parent(parent()->parent())
```

<a id="sym-2065556"></a>

## absl::container_internal::btree_node::get_root_generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 723 · function

```
uint32_t * absl::container_internal::btree_node::get_root_generation() const
```

AST · строки 723–728

```
724 Вызывает assert(BtreeGenerationsEnabled())
725 Объявляет — const btree_node *curr = this;
726 Цикл — for (; !curr->is_root(); curr = curr->parent())
726   Переходит к следующей итерации — continue;
727 Возвращает const_cast<uint32_t *>(&curr->GetField<1>()[0])
```

<a id="sym-2065557"></a>

## absl::container_internal::btree_node::generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 731 · function

```
uint32_t absl::container_internal::btree_node::generation() const
```

AST · строки 731–733

```
732 Возвращает BtreeGenerationsEnabled() ? *get_root_generation() : 0
```

<a id="sym-2065558"></a>

## absl::container_internal::btree_node::set_generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 736 · function

```
void absl::container_internal::btree_node::set_generation(uint32_t generation)
```

AST · строки 736–738

```
737 Если (BtreeGenerationsEnabled())
737   Записывает в GetField<1>()[0] значение generation
```

<a id="sym-2065559"></a>

## absl::container_internal::btree_node::next_generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 740 · function

```
void absl::container_internal::btree_node::next_generation()
```

AST · строки 740–742

```
741 Если (BtreeGenerationsEnabled())
741   Операция — ++*get_root_generation()
```

<a id="sym-2065560"></a>

## absl::container_internal::btree_node::key

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 745 · function

```
const key_type & absl::container_internal::btree_node::key(size_type i) const
```

Границы Ctags · строки 745–745

```
745 Возвращает params_type::key(slot(i))
```

<a id="sym-2065561"></a>

## absl::container_internal::btree_node::value

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 746 · function

```
reference absl::container_internal::btree_node::value(size_type i)
```

AST · строки 746–746

```
746 Возвращает params_type::element(slot(i))
```

<a id="sym-2065562"></a>

## absl::container_internal::btree_node::value

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 747 · function

```
const_reference absl::container_internal::btree_node::value(size_type i) const
```

AST · строки 747–749

```
748 Возвращает params_type::element(slot(i))
```

<a id="sym-2065563"></a>

## absl::container_internal::btree_node::child

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 752 · function

```
btree_node * absl::container_internal::btree_node::child(field_type i) const
```

AST · строки 752–752

```
752 Возвращает GetField<4>()[i]
```

<a id="sym-2065564"></a>

## absl::container_internal::btree_node::start_child

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 753 · function

```
btree_node * absl::container_internal::btree_node::start_child() const
```

AST · строки 753–753

```
753 Возвращает child(start())
```

<a id="sym-2065565"></a>

## absl::container_internal::btree_node::mutable_child

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 754 · function

```
btree_node * & absl::container_internal::btree_node::mutable_child(field_type i)
```

Границы Ctags · строки 754–754

```
754 Возвращает GetField<4>()[i]
```

<a id="sym-2065566"></a>

## absl::container_internal::btree_node::clear_child

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 755 · function

```
void absl::container_internal::btree_node::clear_child(field_type i)
```

AST · строки 755–757

```
756 Вызывает absl::container_internal::SanitizerPoisonObject(&mutable_child(i))
```

<a id="sym-2065567"></a>

## absl::container_internal::btree_node::set_child_noupdate_position

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 758 · function

```
void absl::container_internal::btree_node::set_child_noupdate_position(field_type i,btree_node * c)
```

AST · строки 758–761

```
759 Вызывает absl::container_internal::SanitizerUnpoisonObject(&mutable_child(i))
760 Записывает в mutable_child(i) значение c
```

<a id="sym-2065568"></a>

## absl::container_internal::btree_node::set_child

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 762 · function

```
void absl::container_internal::btree_node::set_child(field_type i,btree_node * c)
```

AST · строки 762–765

```
763 Вызывает set_child_noupdate_position(i, c)
764 Вызывает c->set_position(i)
```

<a id="sym-2065569"></a>

## absl::container_internal::btree_node::init_child

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 766 · function

```
void absl::container_internal::btree_node::init_child(field_type i,btree_node * c)
```

AST · строки 766–769

```
767 Вызывает set_child(i, c)
768 Вызывает c->set_parent(this)
```

<a id="sym-2065570"></a>

## absl::container_internal::btree_node::lower_bound

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 773 · function

```
SearchResult<size_type,is_key_compare_to::value> absl::container_internal::btree_node::lower_bound(const K & k,const key_compare & comp) const
```

AST · строки 773–777

```
775 Возвращает use_linear_search::value ? linear_search(k, comp) : binary_search(k, comp)
```

<a id="sym-2065571"></a>

## absl::container_internal::btree_node::upper_bound

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 780 · function

```
size_type absl::container_internal::btree_node::upper_bound(const K & k,const key_compare & comp) const
```

AST · строки 780–784

```
781 Объявляет — auto upper_compare = upper_bound_adapter<key_compare>(comp);
782 Возвращает use_linear_search::value ? linear_search(k, upper_compare).value : binary_search(k, upper_compare).value
```

<a id="sym-2065572"></a>

## absl::container_internal::btree_node::linear_search

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 788 · function

```
SearchResult<size_type,btree_is_key_compare_to<Compare,key_type>::value> absl::container_internal::btree_node::linear_search(const K & k,const Compare & comp) const
```

AST · строки 788–791

```
789 Возвращает linear_search_impl(k, start(), finish(), comp, btree_is_key_compare_to<Compare, key_type>())
```

<a id="sym-2065573"></a>

## absl::container_internal::btree_node::binary_search

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 795 · function

```
SearchResult<size_type,btree_is_key_compare_to<Compare,key_type>::value> absl::container_internal::btree_node::binary_search(const K & k,const Compare & comp) const
```

AST · строки 795–798

```
796 Возвращает binary_search_impl(k, start(), finish(), comp, btree_is_key_compare_to<Compare, key_type>())
```

<a id="sym-2065574"></a>

## absl::container_internal::btree_node::linear_search_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 803 · function

```
SearchResult<size_type,false> absl::container_internal::btree_node::linear_search_impl(const K & k,size_type s,const size_type e,const Compare & comp,std::false_type) const
```

AST · строки 803–813

```
806 Цикл с условием — while (s < e)
807   Если (!comp(key(s), k))
808     Выходит из ближайшего цикла или switch — break;
810   Операция — ++s
812 Возвращает SearchResult<size_type, false>{s}
```

<a id="sym-2065575"></a>

## absl::container_internal::btree_node::linear_search_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 818 · function

```
SearchResult<size_type,true> absl::container_internal::btree_node::linear_search_impl(const K & k,size_type s,const size_type e,const Compare & comp,std::true_type) const
```

AST · строки 818–831

```
821 Цикл с условием — while (s < e)
822   Объявляет — const absl::weak_ordering c = comp(key(s), k);
823   Если (c == 0)
824     Возвращает {s, MatchKind::kEq}
825   Иначе
825     Если (c > 0)
826       Выходит из ближайшего цикла или switch — break;
828   Операция — ++s
830 Возвращает {s, MatchKind::kNe}
```

<a id="sym-2065576"></a>

## absl::container_internal::btree_node::binary_search_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 836 · function

```
SearchResult<size_type,false> absl::container_internal::btree_node::binary_search_impl(const K & k,size_type s,size_type e,const Compare & comp,std::false_type) const
```

AST · строки 836–848

```
839 Цикл с условием — while (s != e)
840   Объявляет — const size_type mid = (s + e) >> 1;
841   Если (comp(key(mid), k))
842     Записывает в s значение mid + 1
843   Иначе
844     Записывает в e значение mid
847 Возвращает SearchResult<size_type, false>{s}
```

<a id="sym-2065577"></a>

## absl::container_internal::btree_node::binary_search_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 853 · function

```
SearchResult<size_type,true> absl::container_internal::btree_node::binary_search_impl(const K & k,size_type s,size_type e,const CompareTo & comp,std::true_type) const
```

AST · строки 853–888

```
856 Если (params_type::template can_have_multiple_equivalent_keys<K>())
857   Объявляет — MatchKind exact_match = MatchKind::kNe;
858   Цикл с условием — while (s != e)
859     Объявляет — const size_type mid = (s + e) >> 1;
860     Объявляет — const absl::weak_ordering c = comp(key(mid), k);
861     Если (c < 0)
862       Записывает в s значение mid + 1
863     Иначе
864       Записывает в e значение mid
865       Если (c == 0)
869         Записывает в exact_match значение MatchKind::kEq
873   Возвращает {s, exact_match}
874 Иначе
875   Цикл с условием — while (s != e)
876     Объявляет — const size_type mid = (s + e) >> 1;
877     Объявляет — const absl::weak_ordering c = comp(key(mid), k);
878     Если (c < 0)
879       Записывает в s значение mid + 1
880     Иначе
880       Если (c > 0)
881         Записывает в e значение mid
882       Иначе
883         Возвращает {mid, MatchKind::kEq}
886   Возвращает {s, MatchKind::kNe}
```

<a id="sym-2065578"></a>

## absl::container_internal::btree_node::is_ordered_correctly

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 895 · function

```
bool absl::container_internal::btree_node::is_ordered_correctly(field_type i,const Compare & comp) const
```

AST · строки 895–920

```
896 Если (std::is_base_of<BtreeTestOnlyCheckedCompareOptOutBase, Compare>::value || params_type::kIsKeyCompareStringAdapted)
899   Возвращает true
902 Объявляет — const auto compare = [&](field_type a, field_type b) { const absl::weak_ordering cmp = compare_internal::do_three_way_comparison(comp, key(a), key(b)); return cmp < 0 ? -1 : cmp > 0 ? 1 : 0; };
907 Объявляет — int cmp = -1;
908 Объявляет — constexpr bool kCanHaveEquivKeys = params_type::template can_have_multiple_equivalent_keys<key_type>();
910 Цикл — for (field_type j = start(); j < finish(); ++j)
911   Если (j == i)
912     Если (cmp > 0)
912       Возвращает false
913     Переходит к следующей итерации — continue;
915   Объявляет — int new_cmp = compare(j, i);
916   Если (new_cmp < cmp || (!kCanHaveEquivKeys && new_cmp == 0))
916     Возвращает false
917   Записывает в cmp значение new_cmp
919 Возвращает true
```

<a id="sym-2065579"></a>

## absl::container_internal::btree_node::is_ordered_correctly::__anon7012e1080202

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 902 · function

```
absl::container_internal::btree_node::is_ordered_correctly::__anon7012e1080202(field_type a, field_type b)
```

Лямбда AST · строки 902–906

```
902 Захват лямбды — [&]
903 Объявляет — const absl::weak_ordering cmp = compare_internal::do_three_way_comparison(comp, key(a), key(b));
905 Возвращает cmp < 0 ? -1 : cmp > 0 ? 1 : 0
```

<a id="sym-2065580"></a>

## absl::container_internal::btree_node::emplace_value

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 925 · prototype

```
void absl::container_internal::btree_node::emplace_value(field_type i,allocator_type * alloc,Args &&...args)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065721)

Комментарий исходника

```
Emplaces a value at position i, shifting all existing values and
children at positions >= i to the right by 1.
```

<a id="sym-2065581"></a>

## absl::container_internal::btree_node::remove_values

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 930 · prototype

```
void absl::container_internal::btree_node::remove_values(field_type i,field_type to_erase,allocator_type * alloc)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065722)

Комментарий исходника

```
Removes the values at positions [i, i + to_erase), shifting all existing
values and children after that range to the left by to_erase. Clears all
children between [i, i + to_erase).
```

<a id="sym-2065582"></a>

## absl::container_internal::btree_node::rebalance_right_to_left

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 933 · prototype

```
void absl::container_internal::btree_node::rebalance_right_to_left(field_type to_move,btree_node * right,allocator_type * alloc)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065723)

Комментарий исходника

```
Rebalances a node with its right sibling.
```

<a id="sym-2065583"></a>

## absl::container_internal::btree_node::rebalance_left_to_right

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 935 · prototype

```
void absl::container_internal::btree_node::rebalance_left_to_right(field_type to_move,btree_node * right,allocator_type * alloc)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065724)

<a id="sym-2065584"></a>

## absl::container_internal::btree_node::split

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 939 · prototype

```
void absl::container_internal::btree_node::split(int insert_position,btree_node * dest,allocator_type * alloc)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065725)

Комментарий исходника

```
Splits a node, moving a portion of the node's values to its right sibling.
```

<a id="sym-2065585"></a>

## absl::container_internal::btree_node::merge

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 943 · prototype

```
void absl::container_internal::btree_node::merge(btree_node * src,allocator_type * alloc)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065726)

Комментарий исходника

```
Merges a node with its right sibling, moving all of the values and the
delimiting key in the parent node onto itself, and deleting the src node.
```

<a id="sym-2065586"></a>

## absl::container_internal::btree_node::init_leaf

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 946 · function

```
void absl::container_internal::btree_node::init_leaf(field_type position,field_type max_count,btree_node * parent)
```

AST · строки 946–956

```
948 Вызывает set_generation(0)
949 Вызывает set_parent(parent)
950 Вызывает set_position(position)
951 Вызывает set_start(0)
952 Вызывает set_finish(0)
953 Вызывает set_max_count(max_count)
954 Вызывает absl::container_internal::SanitizerPoisonMemoryRegion( start_slot(), max_count * sizeof(slot_type))
```

<a id="sym-2065587"></a>

## absl::container_internal::btree_node::init_internal

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 957 · function

```
void absl::container_internal::btree_node::init_internal(field_type position,btree_node * parent)
```

AST · строки 957–964

```
958 Вызывает init_leaf(position, kNodeSlots, parent)
961 Вызывает set_max_count(kInternalNodeMaxCount)
962 Вызывает absl::container_internal::SanitizerPoisonMemoryRegion( &mutable_child(start()), (kNodeSlots + 1) * sizeof(btree_node *))
```

<a id="sym-2065588"></a>

## absl::container_internal::btree_node::deallocate

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 966 · function

```
void absl::container_internal::btree_node::deallocate(const size_type size,btree_node * node,allocator_type * alloc)
```

AST · строки 966–970

```
968 Вызывает absl::container_internal::SanitizerUnpoisonMemoryRegion(node, size)
969 Вызывает absl::container_internal::Deallocate<Alignment()>(alloc, node, size)
```

<a id="sym-2065589"></a>

## absl::container_internal::btree_node::clear_and_delete

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 973 · prototype

```
void absl::container_internal::btree_node::clear_and_delete(btree_node * node,allocator_type * alloc)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065727)

Комментарий исходника

```
Deletes a node and all of its children.
```

<a id="sym-2065590"></a>

## absl::container_internal::btree_node::value_init

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 977 · function

```
void absl::container_internal::btree_node::value_init(const field_type i,allocator_type * alloc,Args &&...args)
```

AST · строки 977–981

```
978 Вызывает next_generation()
979 Вызывает absl::container_internal::SanitizerUnpoisonObject(slot(i))
980 Вызывает params_type::construct(alloc, slot(i), std::forward<Args>(args)...)
```

<a id="sym-2065591"></a>

## absl::container_internal::btree_node::value_destroy

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 982 · function

```
void absl::container_internal::btree_node::value_destroy(const field_type i,allocator_type * alloc)
```

AST · строки 982–986

```
983 Вызывает next_generation()
984 Вызывает params_type::destroy(alloc, slot(i))
985 Вызывает absl::container_internal::SanitizerPoisonObject(slot(i))
```

<a id="sym-2065592"></a>

## absl::container_internal::btree_node::value_destroy_n

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 987 · function

```
void absl::container_internal::btree_node::value_destroy_n(const field_type i,const field_type n,allocator_type * alloc)
```

AST · строки 987–994

```
989 Вызывает next_generation()
990 Цикл — for (slot_type *s = slot(i), *end = slot(i + n); s != end; ++s)
991   Вызывает params_type::destroy(alloc, s)
992   Вызывает absl::container_internal::SanitizerPoisonObject(s)
```

<a id="sym-2065593"></a>

## absl::container_internal::btree_node::transfer

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 996 · function

```
void absl::container_internal::btree_node::transfer(slot_type * dest,slot_type * src,allocator_type * alloc)
```

AST · строки 996–1000

```
997 Вызывает absl::container_internal::SanitizerUnpoisonObject(dest)
998 Вызывает params_type::transfer(alloc, dest, src)
999 Вызывает absl::container_internal::SanitizerPoisonObject(src)
```

<a id="sym-2065594"></a>

## absl::container_internal::btree_node::transfer

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1003 · function

```
void absl::container_internal::btree_node::transfer(const size_type dest_i,const size_type src_i,btree_node * src_node,allocator_type * alloc)
```

AST · строки 1003–1007

```
1005 Вызывает next_generation()
1006 Вызывает transfer(slot(dest_i), src_node->slot(src_i), alloc)
```

<a id="sym-2065595"></a>

## absl::container_internal::btree_node::transfer_n

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1011 · function

```
void absl::container_internal::btree_node::transfer_n(const size_type n,const size_type dest_i,const size_type src_i,btree_node * src_node,allocator_type * alloc)
```

AST · строки 1011–1020

```
1014 Вызывает next_generation()
1015 Цикл — for (slot_type *src = src_node->slot(src_i), *end = src + n, *dest = slot(dest_i); src != end; ++src, ++dest)
1018   Вызывает transfer(dest, src, alloc)
```

<a id="sym-2065596"></a>

## absl::container_internal::btree_node::transfer_n_backward

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1024 · function

```
void absl::container_internal::btree_node::transfer_n_backward(const size_type n,const size_type dest_i,const size_type src_i,btree_node * src_node,allocator_type * alloc)
```

AST · строки 1024–1038

```
1027 Вызывает next_generation()
1028 Цикл — for (slot_type *src = src_node->slot(src_i + n), *end = src - n, *dest = slot(dest_i + n); src != end; --src, --dest)
1036   Вызывает transfer(dest - 1, src - 1, alloc)
```

<a id="sym-2065597"></a>

## absl::container_internal::AreNodesFromSameContainer

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1049 · function

```
bool absl::container_internal::AreNodesFromSameContainer(const Node * node_a,const Node * node_b)
```

AST · строки 1049–1057

```
1053 Если (node_a == nullptr || node_b == nullptr)
1053   Возвращает true
1054 Цикл с условием — while (!node_a->is_root())
1054   Записывает в node_a значение node_a->parent()
1055 Цикл с условием — while (!node_b->is_root())
1055   Записывает в node_b значение node_b->parent()
1056 Возвращает node_a == node_b
```

<a id="sym-2065598"></a>

## absl::container_internal::btree_iterator_generation_info_enabled::btree_iterator_generation_info_enabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1061 · function

```
absl::container_internal::btree_iterator_generation_info_enabled::btree_iterator_generation_info_enabled(uint32_t g)
```

AST · строки 1061–1062

```
1062 Инициализирует — : generation_(g)
1062 Пустое тело функции.
```

<a id="sym-2065599"></a>

## absl::container_internal::btree_iterator_generation_info_enabled::update_generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1067 · function

```
void absl::container_internal::btree_iterator_generation_info_enabled::update_generation(const Node * node)
```

AST · строки 1067–1069

```
1068 Если (node != nullptr)
1068   Записывает в generation_ значение node->generation()
```

<a id="sym-2065600"></a>

## absl::container_internal::btree_iterator_generation_info_enabled::generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1070 · function

```
uint32_t absl::container_internal::btree_iterator_generation_info_enabled::generation() const
```

AST · строки 1070–1070

```
1070 Возвращает generation_
```

<a id="sym-2065601"></a>

## absl::container_internal::btree_iterator_generation_info_enabled::assert_valid_generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1073 · function

```
void absl::container_internal::btree_iterator_generation_info_enabled::assert_valid_generation(const Node * node) const
```

AST · строки 1073–1080

```
1074 Если (node != nullptr && node->generation() != generation_)
1075   Вызывает ABSL_INTERNAL_LOG( FATAL, "Attempting to use an invalidated iterator. The corresponding b-tree " "container has been mutated since this iterator was constructed.")
```

<a id="sym-2065602"></a>

## absl::container_internal::btree_iterator_generation_info_disabled::btree_iterator_generation_info_disabled

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1089 · function

```
absl::container_internal::btree_iterator_generation_info_disabled::btree_iterator_generation_info_disabled(uint32_t)
```

AST · строки 1089–1089

```
1089 Пустое тело функции.
```

<a id="sym-2065603"></a>

## absl::container_internal::btree_iterator_generation_info_disabled::update_generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1090 · function

```
void absl::container_internal::btree_iterator_generation_info_disabled::update_generation(const void *)
```

AST · строки 1090–1090

```
1090 Пустое тело функции.
```

<a id="sym-2065604"></a>

## absl::container_internal::btree_iterator_generation_info_disabled::generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1091 · function

```
uint32_t absl::container_internal::btree_iterator_generation_info_disabled::generation()
```

AST · строки 1091–1091

```
1091 Возвращает 0
```

<a id="sym-2065605"></a>

## absl::container_internal::btree_iterator_generation_info_disabled::assert_valid_generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1092 · function

```
void absl::container_internal::btree_iterator_generation_info_disabled::assert_valid_generation(const void *)
```

AST · строки 1092–1092

```
1092 Пустое тело функции.
```

<a id="sym-2065606"></a>

## absl::container_internal::btree_iterator::btree_iterator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1134 · function

```
absl::container_internal::btree_iterator::btree_iterator()
```

AST · строки 1134–1134

```
1134 Инициализирует — : btree_iterator(nullptr, -1)
1134 Пустое тело функции.
```

<a id="sym-2065607"></a>

## absl::container_internal::btree_iterator::btree_iterator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1135 · function

```
absl::container_internal::btree_iterator::btree_iterator(Node * n)
```

AST · строки 1135–1135

```
1135 Инициализирует — : btree_iterator(n, n->start())
1135 Пустое тело функции.
```

<a id="sym-2065608"></a>

## absl::container_internal::btree_iterator::btree_iterator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1136 · function

```
absl::container_internal::btree_iterator::btree_iterator(Node * n,int p)
```

AST · строки 1136–1140

```
1137 Инициализирует — : btree_iterator_generation_info(n != nullptr ? n->generation() : ~uint32_t{}), node_(n), position_(p)
1140 Пустое тело функции.
```

<a id="sym-2065609"></a>

## absl::container_internal::btree_iterator::btree_iterator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1150 · function

```
absl::container_internal::btree_iterator::btree_iterator(const btree_iterator<N,R,P> other)
```

AST · строки 1150–1153

```
1151 Инициализирует — : btree_iterator_generation_info(other), node_(other.node_), position_(other.position_)
1153 Пустое тело функции.
```

<a id="sym-2065610"></a>

## absl::container_internal::btree_iterator::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1155 · function

```
bool absl::container_internal::btree_iterator::operator ==(const iterator & other) const
```

Возвращает результат Equals с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1155–1157

```
1156 Возвращает Equals(other)
```

<a id="sym-2065611"></a>

## absl::container_internal::btree_iterator::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1158 · function

```
bool absl::container_internal::btree_iterator::operator ==(const const_iterator & other) const
```

Возвращает результат Equals с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1158–1160

```
1159 Возвращает Equals(other)
```

<a id="sym-2065612"></a>

## absl::container_internal::btree_iterator::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1161 · function

```
bool absl::container_internal::btree_iterator::operator !=(const iterator & other) const
```

AST · строки 1161–1163

```
1162 Возвращает !Equals(other)
```

<a id="sym-2065613"></a>

## absl::container_internal::btree_iterator::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1164 · function

```
bool absl::container_internal::btree_iterator::operator !=(const const_iterator & other) const
```

AST · строки 1164–1166

```
1165 Возвращает !Equals(other)
```

<a id="sym-2065614"></a>

## absl::container_internal::btree_iterator::operator -

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1170 · function

```
difference_type absl::container_internal::btree_iterator::operator -(const_iterator other) const
```

AST · строки 1170–1176

```
1171 Если (node_ == other.node_)
1172   Если (node_->is_leaf())
1172     Возвращает position_ - other.position_
1173   Если (position_ == other.position_)
1173     Возвращает 0
1175 Возвращает distance_slow(other)
```

<a id="sym-2065615"></a>

## absl::container_internal::btree_iterator::operator *

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1179 · function

```
reference absl::container_internal::btree_iterator::operator *() const
```

AST · строки 1179–1188

```
1180 Вызывает ABSL_HARDENING_ASSERT(node_ != nullptr)
1181 Вызывает assert_valid_generation(node_)
1182 Вызывает ABSL_HARDENING_ASSERT(position_ >= node_->start())
1183 Если (position_ >= node_->finish())
1184   Вызывает ABSL_HARDENING_ASSERT(!IsEndIterator() && "Dereferencing end() iterator")
1185   Вызывает ABSL_HARDENING_ASSERT(position_ < node_->finish())
1187 Возвращает node_->value(static_cast<field_type>(position_))
```

<a id="sym-2065616"></a>

## absl::container_internal::btree_iterator::operator ->

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1189 · function

```
pointer absl::container_internal::btree_iterator::operator ->() const
```

AST с фрагментами · строки 1189–1189

```
1189 Возвращает &operator*()
```

<a id="sym-2065617"></a>

## absl::container_internal::btree_iterator::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1191 · function

```
btree_iterator & absl::container_internal::btree_iterator::operator ++()
```

Границы Ctags · строки 1191–1194

```
1192 Вызывает increment()
1193 Возвращает *this
```

<a id="sym-2065618"></a>

## absl::container_internal::btree_iterator::operator --

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1195 · function

```
btree_iterator & absl::container_internal::btree_iterator::operator --()
```

Границы Ctags · строки 1195–1198

```
1196 Вызывает decrement()
1197 Возвращает *this
```

<a id="sym-2065619"></a>

## absl::container_internal::btree_iterator::operator ++

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1199 · function

```
btree_iterator absl::container_internal::btree_iterator::operator ++(int)
```

AST · строки 1199–1203

```
1200 Объявляет — btree_iterator tmp = *this;
1201 Операция — ++*this
1202 Возвращает tmp
```

<a id="sym-2065620"></a>

## absl::container_internal::btree_iterator::operator --

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1204 · function

```
btree_iterator absl::container_internal::btree_iterator::operator --(int)
```

AST · строки 1204–1208

```
1205 Объявляет — btree_iterator tmp = *this;
1206 Операция — --*this
1207 Возвращает tmp
```

<a id="sym-2065621"></a>

## absl::container_internal::btree_iterator::btree_iterator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1236 · function

```
absl::container_internal::btree_iterator::btree_iterator(const btree_iterator<N,R,P> other)
```

AST · строки 1236–1239

```
1237 Инициализирует — : btree_iterator_generation_info(other.generation()), node_(const_cast<node_type *>(other.node_)), position_(other.position_)
1239 Пустое тело функции.
```

<a id="sym-2065622"></a>

## absl::container_internal::btree_iterator::Equals

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1241 · function

```
bool absl::container_internal::btree_iterator::Equals(const const_iterator other) const
```

AST · строки 1241–1254

```
1242 Вызывает ABSL_HARDENING_ASSERT(((node_ == nullptr && other.node_ == nullptr) || (node_ != nullptr && other.node_ != nullptr)) && "Comparing default-constructed iterator with " "non-default-constructed iterator.")
1249 Вызывает assert(AreNodesFromSameContainer(node_, other.node_) && "Comparing iterators from different containers.")
1251 Вызывает assert_valid_generation(node_)
1252 Вызывает other.assert_valid_generation(other.node_)
1253 Возвращает node_ == other.node_ && position_ == other.position_
```

<a id="sym-2065623"></a>

## absl::container_internal::btree_iterator::IsEndIterator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1256 · function

```
bool absl::container_internal::btree_iterator::IsEndIterator() const
```

AST · строки 1256–1264

```
1257 Если (position_ != node_->finish())
1257   Возвращает false
1258 Объявляет — node_type *node = node_;
1259 Цикл с условием — while (!node->is_root())
1260   Если (node->position() != node->parent()->finish())
1260     Возвращает false
1261   Записывает в node значение node->parent()
1263 Возвращает true
```

<a id="sym-2065624"></a>

## absl::container_internal::btree_iterator::distance_slow

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1269 · prototype

```
difference_type absl::container_internal::btree_iterator::distance_slow(const_iterator other) const
```

[Разбор связанной реализации](symbols-2066.md#sym-2065728)

Комментарий исходника

```
Returns n such that n calls to ++other yields *this.
Precondition: n exists && (this->node_ != other.node_ ||
!this->node_->is_leaf() || this->position_ != other.position_).
```

<a id="sym-2065625"></a>

## absl::container_internal::btree_iterator::increment

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1272 · function

```
void absl::container_internal::btree_iterator::increment()
```

AST · строки 1272–1278

```
1273 Вызывает assert_valid_generation(node_)
1274 Если (node_->is_leaf() && ++position_ < node_->finish())
1275   Завершает вызов без значения
1277 Вызывает increment_slow()
```

<a id="sym-2065626"></a>

## absl::container_internal::btree_iterator::increment_slow

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1279 · prototype

```
void absl::container_internal::btree_iterator::increment_slow()
```

[Разбор связанной реализации](symbols-2066.md#sym-2065729)

<a id="sym-2065627"></a>

## absl::container_internal::btree_iterator::decrement

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1281 · function

```
void absl::container_internal::btree_iterator::decrement()
```

AST · строки 1281–1287

```
1282 Вызывает assert_valid_generation(node_)
1283 Если (node_->is_leaf() && --position_ >= node_->start())
1284   Завершает вызов без значения
1286 Вызывает decrement_slow()
```

<a id="sym-2065628"></a>

## absl::container_internal::btree_iterator::decrement_slow

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1288 · prototype

```
void absl::container_internal::btree_iterator::decrement_slow()
```

[Разбор связанной реализации](symbols-2066.md#sym-2065730)

<a id="sym-2065629"></a>

## absl::container_internal::btree_iterator::key

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1290 · function

```
const key_type & absl::container_internal::btree_iterator::key() const
```

Границы Ctags · строки 1290–1292

```
1291 Возвращает node_->key(static_cast<size_type>(position_))
```

<a id="sym-2065630"></a>

## absl::container_internal::btree_iterator::slot

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1293 · function

```
decltype(std::declval<Node * > ()->slot (0)) absl::container_internal::btree_iterator::slot()
```

AST · строки 1293–1295

```
1294 Возвращает node_->slot(static_cast<size_type>(position_))
```

<a id="sym-2065631"></a>

## absl::container_internal::btree_iterator::update_generation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1297 · function

```
void absl::container_internal::btree_iterator::update_generation()
```

Передаёт управление btree_iterator_generation_info::update_generation с аргументами node_. Сам вызов записан как отдельная инструкция.

AST · строки 1297–1299

```
1298 Вызывает btree_iterator_generation_info::update_generation(node_)
```

<a id="sym-2065632"></a>

## absl::container_internal::btree::EmptyNodeType::EmptyNodeType

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1330 · function

```
absl::container_internal::btree::EmptyNodeType::EmptyNodeType()
```

AST · строки 1330–1330

```
1330 Инициализирует — : parent(this)
1330 Пустое тело функции.
```

<a id="sym-2065633"></a>

## absl::container_internal::btree::EmptyNode

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1333 · function

```
node_type * absl::container_internal::btree::EmptyNode()
```

AST · строки 1333–1336

```
1334 Объявляет — alignas(node_type::Alignment()) static constexpr EmptyNodeType empty_node;
1335 Возвращает const_cast<EmptyNodeType *>(&empty_node)
```

<a id="sym-2065634"></a>

## absl::container_internal::btree::node_stats::node_stats

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1346 · function

```
absl::container_internal::btree::node_stats::node_stats(size_type l,size_type i)
```

AST · строки 1346–1346

```
1346 Инициализирует — : leaf_nodes(l), internal_nodes(i)
1346 Пустое тело функции.
```

<a id="sym-2065635"></a>

## absl::container_internal::btree::node_stats::operator +=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1348 · function

```
node_stats & absl::container_internal::btree::node_stats::operator +=(const node_stats & other)
```

Границы Ctags · строки 1348–1352

```
1349 Обновляет leaf_nodes операцией += с other.leaf_nodes
1350 Обновляет internal_nodes операцией += с other.internal_nodes
1351 Возвращает *this
```

<a id="sym-2065636"></a>

## absl::container_internal::btree::copy_or_move_values_in_order

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1388 · prototype

```
void absl::container_internal::btree::copy_or_move_values_in_order(Btree & other)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065731)

Комментарий исходника

```
Copies or moves (depending on the template parameter) the values in
other into this btree in their order in other. This btree must be empty
before this method is called. This method is used in copy construction,
copy assignment, and move assignment.
```

<a id="sym-2065637"></a>

## absl::container_internal::btree::static_assert_validation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1391 · prototype

```
bool absl::container_internal::btree::static_assert_validation()
```

[Разбор связанной реализации](symbols-2066.md#sym-2065732)

Комментарий исходника

```
Validates that various assumptions/requirements are true at compile time.
```

<a id="sym-2065638"></a>

## absl::container_internal::btree::btree

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1394 · function

```
absl::container_internal::btree::btree(const key_compare & comp,const allocator_type & alloc)
```

AST · строки 1394–1395

```
1395 Инициализирует — : root_(EmptyNode()), rightmost_(comp, alloc, EmptyNode()), size_(0)
1395 Пустое тело функции.
```

<a id="sym-2065639"></a>

## absl::container_internal::btree::btree

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1397 · function

```
absl::container_internal::btree::btree(const btree & other)
```

AST · строки 1397–1397

```
1397 Инициализирует — : btree(other, other.allocator())
1397 Пустое тело функции.
```

<a id="sym-2065640"></a>

## absl::container_internal::btree::btree

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1398 · function

```
absl::container_internal::btree::btree(const btree & other,const allocator_type & alloc)
```

AST · строки 1398–1401

```
1399 Инициализирует — : btree(other.key_comp(), alloc)
1400 Вызывает copy_or_move_values_in_order(other)
```

<a id="sym-2065641"></a>

## absl::container_internal::btree::btree

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1402 · function

```
absl::container_internal::btree::btree(btree && other)
```

AST · строки 1402–1407

```
1403 Инициализирует — : root_(std::exchange(other.root_, EmptyNode())), rightmost_(std::move(other.rightmost_)), size_(std::exchange(other.size_, 0u))
1406 Записывает в other.mutable_rightmost() значение EmptyNode()
```

<a id="sym-2065642"></a>

## absl::container_internal::btree::btree

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1408 · function

```
absl::container_internal::btree::btree(btree && other,const allocator_type & alloc)
```

AST · строки 1408–1416

```
1409 Инициализирует — : btree(other.key_comp(), alloc)
1410 Если (alloc == other.allocator())
1411   Вызывает swap(other)
1412 Иначе
1414   Вызывает copy_or_move_values_in_order(other)
```

<a id="sym-2065643"></a>

## absl::container_internal::btree::~btree

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1418 · function

```
absl::container_internal::btree::~btree()
```

AST · строки 1418–1423

```
1421 Операция — static_assert(static_assert_validation(), "This call must be elided.");
1422 Вызывает clear()
```

<a id="sym-2065644"></a>

## absl::container_internal::btree::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1426 · prototype

```
btree & absl::container_internal::btree::operator =(const btree & other)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065742)

Комментарий исходника

```
Assign the contents of other to *this.
```

<a id="sym-2065645"></a>

## absl::container_internal::btree::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1427 · prototype

```
btree & absl::container_internal::btree::operator =(btree && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065646"></a>

## absl::container_internal::btree::begin

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1429 · function

```
iterator absl::container_internal::btree::begin()
```

AST · строки 1429–1429

```
1429 Возвращает iterator(leftmost())
```

<a id="sym-2065647"></a>

## absl::container_internal::btree::begin

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1430 · function

```
const_iterator absl::container_internal::btree::begin() const
```

AST · строки 1430–1430

```
1430 Возвращает const_iterator(leftmost())
```

<a id="sym-2065648"></a>

## absl::container_internal::btree::end

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1431 · function

```
iterator absl::container_internal::btree::end()
```

AST · строки 1431–1431

```
1431 Возвращает iterator(rightmost(), rightmost()->finish())
```

<a id="sym-2065649"></a>

## absl::container_internal::btree::end

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1432 · function

```
const_iterator absl::container_internal::btree::end() const
```

AST · строки 1432–1434

```
1433 Возвращает const_iterator(rightmost(), rightmost()->finish())
```

<a id="sym-2065650"></a>

## absl::container_internal::btree::rbegin

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1435 · function

```
reverse_iterator absl::container_internal::btree::rbegin()
```

AST · строки 1435–1435

```
1435 Возвращает reverse_iterator(end())
```

<a id="sym-2065651"></a>

## absl::container_internal::btree::rbegin

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1436 · function

```
const_reverse_iterator absl::container_internal::btree::rbegin() const
```

AST · строки 1436–1438

```
1437 Возвращает const_reverse_iterator(end())
```

<a id="sym-2065652"></a>

## absl::container_internal::btree::rend

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1439 · function

```
reverse_iterator absl::container_internal::btree::rend()
```

AST · строки 1439–1439

```
1439 Возвращает reverse_iterator(begin())
```

<a id="sym-2065653"></a>

## absl::container_internal::btree::rend

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1440 · function

```
const_reverse_iterator absl::container_internal::btree::rend() const
```

AST · строки 1440–1442

```
1441 Возвращает const_reverse_iterator(begin())
```

<a id="sym-2065654"></a>

## absl::container_internal::btree::lower_bound

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1446 · function

```
iterator absl::container_internal::btree::lower_bound(const K & key)
```

AST · строки 1446–1448

```
1447 Возвращает internal_end(internal_lower_bound(key).value)
```

<a id="sym-2065655"></a>

## absl::container_internal::btree::lower_bound

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1450 · function

```
const_iterator absl::container_internal::btree::lower_bound(const K & key) const
```

AST · строки 1450–1452

```
1451 Возвращает internal_end(internal_lower_bound(key).value)
```

<a id="sym-2065656"></a>

## absl::container_internal::btree::lower_bound_equal

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1457 · prototype

```
std::pair<iterator,bool> absl::container_internal::btree::lower_bound_equal(const K & key) const
```

[Разбор связанной реализации](symbols-2066.md#sym-2065733)

Комментарий исходника

```
Finds the first element whose key is not less than `key` and also returns
whether that element is equal to `key`.
```

<a id="sym-2065657"></a>

## absl::container_internal::btree::upper_bound

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1461 · function

```
iterator absl::container_internal::btree::upper_bound(const K & key)
```

AST · строки 1461–1463

```
1462 Возвращает internal_end(internal_upper_bound(key))
```

<a id="sym-2065658"></a>

## absl::container_internal::btree::upper_bound

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1465 · function

```
const_iterator absl::container_internal::btree::upper_bound(const K & key) const
```

AST · строки 1465–1467

```
1466 Возвращает internal_end(internal_upper_bound(key))
```

<a id="sym-2065659"></a>

## absl::container_internal::btree::equal_range

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1473 · prototype

```
std::pair<iterator,iterator> absl::container_internal::btree::equal_range(const K & key)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065734)

Комментарий исходника

```
Finds the range of values which compare equal to key. The first member of
the returned pair is equal to lower_bound(key). The second member of the
pair is equal to upper_bound(key).
```

<a id="sym-2065660"></a>

## absl::container_internal::btree::equal_range

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1475 · function

```
std::pair<const_iterator,const_iterator> absl::container_internal::btree::equal_range(const K & key) const
```

AST · строки 1475–1477

```
1476 Возвращает const_cast<btree *>(this)->equal_range(key)
```

<a id="sym-2065661"></a>

## absl::container_internal::btree::insert_unique

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1484 · prototype

```
std::pair<iterator,bool> absl::container_internal::btree::insert_unique(const K & key,Args &&...args)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065735)

Комментарий исходника

```
Inserts a value into the btree only if it does not already exist. The
boolean return value indicates whether insertion succeeded or failed.
Requirement: if `key` already exists in the btree, does not consume `args`.
Requirement: `key` is never referenced after consuming `args`.
```

<a id="sym-2065662"></a>

## absl::container_internal::btree::insert_hint_unique

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1493 · prototype

```
std::pair<iterator,bool> absl::container_internal::btree::insert_hint_unique(iterator position,const K & key,Args &&...args)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065736)

Комментарий исходника

```
Inserts with hint. Checks to see if the value should be placed immediately
before `position` in the tree. If so, then the insertion will take
amortized constant time. If not, the insertion will take amortized
logarithmic time as if a call to insert_unique() were made.
Requirement: if `key` already exists in the btree, does not consume `args`.
Requirement: `key` is never referenced after consuming `args`.
```

<a id="sym-2065663"></a>

## absl::container_internal::btree::insert_iterator_unique

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1503 · prototype

```
void absl::container_internal::btree::insert_iterator_unique(InputIterator b,InputIterator e,int)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065737)

<a id="sym-2065664"></a>

## absl::container_internal::btree::insert_iterator_unique

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1507 · prototype

```
void absl::container_internal::btree::insert_iterator_unique(InputIterator b,InputIterator e,char)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065738)

Комментарий исходника

```
We need the second overload for cases in which we need to construct a
value_type in order to compare it with the keys already in the btree.
```

<a id="sym-2065665"></a>

## absl::container_internal::btree::insert_multi

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1511 · prototype

```
iterator absl::container_internal::btree::insert_multi(const key_type & key,ValueType && v)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065739)

Комментарий исходника

```
Inserts a value into the btree.
```

<a id="sym-2065666"></a>

## absl::container_internal::btree::insert_multi

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1515 · function

```
iterator absl::container_internal::btree::insert_multi(ValueType && v)
```

AST · строки 1515–1517

```
1516 Возвращает insert_multi(params_type::key(v), std::forward<ValueType>(v))
```

<a id="sym-2065667"></a>

## absl::container_internal::btree::insert_hint_multi

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1524 · prototype

```
iterator absl::container_internal::btree::insert_hint_multi(iterator position,ValueType && v)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065740)

Комментарий исходника

```
Insert with hint. Check to see if the value should be placed immediately
before position in the tree. If it does, then the insertion will take
amortized constant time. If not, the insertion will take amortized
logarithmic time as if a call to insert_multi(v) were made.
```

<a id="sym-2065668"></a>

## absl::container_internal::btree::insert_iterator_multi

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1528 · prototype

```
void absl::container_internal::btree::insert_iterator_multi(InputIterator b,InputIterator e)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065741)

Комментарий исходника

```
Insert a range of values into the btree.
```

<a id="sym-2065669"></a>

## absl::container_internal::btree::erase

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1535 · prototype

```
iterator absl::container_internal::btree::erase(iterator iter)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065744)

Комментарий исходника

```
Erase the specified iterator from the btree. The iterator must be valid
(i.e. not equal to end()).  Return an iterator pointing to the node after
the one that was erased (or end() if none exists).
Requirement: does not read the value at `*iter`.
```

<a id="sym-2065670"></a>

## absl::container_internal::btree::erase_range

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1539 · prototype

```
std::pair<size_type,iterator> absl::container_internal::btree::erase_range(iterator begin,iterator end)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065746)

Комментарий исходника

```
Erases range. Returns the number of keys erased and an iterator pointing
to the element after the last erased element.
```

<a id="sym-2065671"></a>

## absl::container_internal::btree::find

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1544 · function

```
iterator absl::container_internal::btree::find(const K & key)
```

AST · строки 1544–1546

```
1545 Возвращает internal_end(internal_find(key))
```

<a id="sym-2065672"></a>

## absl::container_internal::btree::find

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1548 · function

```
const_iterator absl::container_internal::btree::find(const K & key) const
```

AST · строки 1548–1550

```
1549 Возвращает internal_end(internal_find(key))
```

<a id="sym-2065673"></a>

## absl::container_internal::btree::clear

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1553 · prototype

```
void absl::container_internal::btree::clear()
```

[Разбор связанной реализации](symbols-2066.md#sym-2065747)

Комментарий исходника

```
Clear the btree, deleting all of the values it contains.
```

<a id="sym-2065674"></a>

## absl::container_internal::btree::swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1556 · prototype

```
void absl::container_internal::btree::swap(btree & other)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065748)

Комментарий исходника

```
Swaps the contents of `this` and `other`.
```

<a id="sym-2065675"></a>

## absl::container_internal::btree::key_comp

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1558 · function

```
const key_compare & absl::container_internal::btree::key_comp() const
```

Границы Ctags · строки 1558–1560

```
1559 Возвращает rightmost_.template get<0>()
```

<a id="sym-2065676"></a>

## absl::container_internal::btree::compare_keys

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1562 · function

```
bool absl::container_internal::btree::compare_keys(const K1 & a,const K2 & b) const
```

AST · строки 1562–1564

```
1563 Возвращает compare_internal::compare_result_as_less_than(key_comp()(a, b))
```

<a id="sym-2065677"></a>

## absl::container_internal::btree::value_comp

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1566 · function

```
value_compare absl::container_internal::btree::value_comp() const
```

AST · строки 1566–1568

```
1567 Возвращает value_compare(original_key_compare(key_comp()))
```

<a id="sym-2065678"></a>

## absl::container_internal::btree::verify

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1571 · prototype

```
void absl::container_internal::btree::verify() const
```

[Разбор связанной реализации](symbols-2066.md#sym-2065749)

Комментарий исходника

```
Verifies the structure of the btree.
```

<a id="sym-2065679"></a>

## absl::container_internal::btree::size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1574 · function

```
size_type absl::container_internal::btree::size() const
```

AST · строки 1574–1574

```
1574 Возвращает size_
```

<a id="sym-2065680"></a>

## absl::container_internal::btree::max_size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1575 · function

```
size_type absl::container_internal::btree::max_size() const
```

AST · строки 1575–1575

```
1575 Возвращает (std::numeric_limits<size_type>::max)()
```

<a id="sym-2065681"></a>

## absl::container_internal::btree::empty

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1576 · function

```
bool absl::container_internal::btree::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 1576–1576

```
1576 Возвращает size_ == 0
```

<a id="sym-2065682"></a>

## absl::container_internal::btree::height

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1579 · function

```
size_type absl::container_internal::btree::height() const
```

AST · строки 1579–1593

```
1580 Объявляет — size_type h = 0;
1581 Если (!empty())
1586   Объявляет — const node_type *n = root();
1587   Тело цикла — do
1588     Операция — ++h
1589     Записывает в n значение n->parent()
1587   Условие продолжения — (n != root())
1592 Возвращает h
```

<a id="sym-2065683"></a>

## absl::container_internal::btree::leaf_nodes

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1596 · function

```
size_type absl::container_internal::btree::leaf_nodes() const
```

AST · строки 1596–1596

```
1596 Возвращает internal_stats(root()).leaf_nodes
```

<a id="sym-2065684"></a>

## absl::container_internal::btree::internal_nodes

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1597 · function

```
size_type absl::container_internal::btree::internal_nodes() const
```

AST · строки 1597–1599

```
1598 Возвращает internal_stats(root()).internal_nodes
```

<a id="sym-2065685"></a>

## absl::container_internal::btree::nodes

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1600 · function

```
size_type absl::container_internal::btree::nodes() const
```

AST · строки 1600–1603

```
1601 Объявляет — node_stats stats = internal_stats(root());
1602 Возвращает stats.leaf_nodes + stats.internal_nodes
```

<a id="sym-2065686"></a>

## absl::container_internal::btree::bytes_used

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1607 · function

```
size_type absl::container_internal::btree::bytes_used() const
```

AST · строки 1607–1615

```
1608 Объявляет — node_stats stats = internal_stats(root());
1609 Если (stats.leaf_nodes == 1 && stats.internal_nodes == 0)
1610   Возвращает sizeof(*this) + node_type::LeafSize(root()->max_count())
1611 Иначе
1612   Возвращает sizeof(*this) + stats.leaf_nodes * node_type::LeafSize() + stats.internal_nodes * node_type::InternalSize()
```

<a id="sym-2065687"></a>

## absl::container_internal::btree::average_bytes_per_value

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1619 · function

```
double absl::container_internal::btree::average_bytes_per_value()
```

AST · строки 1619–1624

```
1622 Объявляет — const double expected_values_per_node = (kNodeSlots + kMinNodeValues) / 2.0;
1623 Возвращает node_type::LeafSize() / expected_values_per_node
```

<a id="sym-2065688"></a>

## absl::container_internal::btree::fullness

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1631 · function

```
double absl::container_internal::btree::fullness() const
```

AST · строки 1631–1634

```
1632 Если (empty())
1632   Возвращает 0.0
1633 Возвращает static_cast<double>(size()) / (nodes() * kNodeSlots)
```

<a id="sym-2065689"></a>

## absl::container_internal::btree::overhead

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1639 · function

```
double absl::container_internal::btree::overhead() const
```

AST · строки 1639–1643

```
1640 Если (empty())
1640   Возвращает 0.0
1641 Возвращает (bytes_used() - size() * sizeof(value_type)) / static_cast<double>(size())
```

<a id="sym-2065690"></a>

## absl::container_internal::btree::get_allocator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1646 · function

```
allocator_type absl::container_internal::btree::get_allocator() const
```

Возвращает результат allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1646–1646

```
1646 Возвращает allocator()
```

<a id="sym-2065691"></a>

## absl::container_internal::btree::root

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1652 · function

```
node_type * absl::container_internal::btree::root()
```

AST · строки 1652–1652

```
1652 Возвращает root_
```

<a id="sym-2065692"></a>

## absl::container_internal::btree::root

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1653 · function

```
const node_type * absl::container_internal::btree::root() const
```

AST · строки 1653–1653

```
1653 Возвращает root_
```

<a id="sym-2065693"></a>

## absl::container_internal::btree::mutable_root

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1654 · function

```
node_type * & absl::container_internal::btree::mutable_root()
```

Границы Ctags · строки 1654–1654

```
1654 Возвращает root_
```

<a id="sym-2065694"></a>

## absl::container_internal::btree::rightmost

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1655 · function

```
node_type * absl::container_internal::btree::rightmost()
```

AST · строки 1655–1655

```
1655 Возвращает rightmost_.template get<2>()
```

<a id="sym-2065695"></a>

## absl::container_internal::btree::rightmost

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1656 · function

```
const node_type * absl::container_internal::btree::rightmost() const
```

AST · строки 1656–1656

```
1656 Возвращает rightmost_.template get<2>()
```

<a id="sym-2065696"></a>

## absl::container_internal::btree::mutable_rightmost

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1657 · function

```
node_type * & absl::container_internal::btree::mutable_rightmost()
```

Границы Ctags · строки 1657–1659

```
1658 Возвращает rightmost_.template get<2>()
```

<a id="sym-2065697"></a>

## absl::container_internal::btree::mutable_key_comp

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1660 · function

```
key_compare * absl::container_internal::btree::mutable_key_comp()
```

AST · строки 1660–1662

```
1661 Возвращает &rightmost_.template get<0>()
```

<a id="sym-2065698"></a>

## absl::container_internal::btree::leftmost

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1665 · function

```
node_type * absl::container_internal::btree::leftmost()
```

AST · строки 1665–1665

```
1665 Возвращает root()->parent()
```

<a id="sym-2065699"></a>

## absl::container_internal::btree::leftmost

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1666 · function

```
const node_type * absl::container_internal::btree::leftmost() const
```

AST · строки 1666–1666

```
1666 Возвращает root()->parent()
```

<a id="sym-2065700"></a>

## absl::container_internal::btree::mutable_allocator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1669 · function

```
allocator_type * absl::container_internal::btree::mutable_allocator()
```

AST · строки 1669–1671

```
1670 Возвращает &rightmost_.template get<1>()
```

<a id="sym-2065701"></a>

## absl::container_internal::btree::allocator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1672 · function

```
const allocator_type & absl::container_internal::btree::allocator() const
```

Границы Ctags · строки 1672–1674

```
1673 Возвращает rightmost_.template get<1>()
```

<a id="sym-2065702"></a>

## absl::container_internal::btree::allocate

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1678 · function

```
node_type * absl::container_internal::btree::allocate(size_type size)
```

AST · строки 1678–1682

```
1679 Возвращает reinterpret_cast<node_type *>( absl::container_internal::Allocate<node_type::Alignment()>( mutable_allocator(), size))
```

<a id="sym-2065703"></a>

## absl::container_internal::btree::new_internal_node

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1685 · function

```
node_type * absl::container_internal::btree::new_internal_node(field_type position,node_type * parent)
```

AST · строки 1685–1689

```
1686 Объявляет — node_type *n = allocate(node_type::InternalSize());
1687 Вызывает n->init_internal(position, parent)
1688 Возвращает n
```

<a id="sym-2065704"></a>

## absl::container_internal::btree::new_leaf_node

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1690 · function

```
node_type * absl::container_internal::btree::new_leaf_node(field_type position,node_type * parent)
```

AST · строки 1690–1694

```
1691 Объявляет — node_type *n = allocate(node_type::LeafSize());
1692 Вызывает n->init_leaf(position, kNodeSlots, parent)
1693 Возвращает n
```

<a id="sym-2065705"></a>

## absl::container_internal::btree::new_leaf_root_node

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1695 · function

```
node_type * absl::container_internal::btree::new_leaf_root_node(field_type max_count)
```

AST · строки 1695–1699

```
1696 Объявляет — node_type *n = allocate(node_type::LeafSize(max_count));
1697 Вызывает n->init_leaf(/*position=*/0, max_count, /*parent=*/n)
1698 Возвращает n
```

<a id="sym-2065706"></a>

## absl::container_internal::btree::rebalance_after_delete

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1702 · prototype

```
iterator absl::container_internal::btree::rebalance_after_delete(iterator iter)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065745)

Комментарий исходника

```
Deletion helper routines.
```

<a id="sym-2065707"></a>

## absl::container_internal::btree::rebalance_or_split

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1705 · prototype

```
void absl::container_internal::btree::rebalance_or_split(iterator * iter)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065750)

Комментарий исходника

```
Rebalances or splits the node iter points to.
```

<a id="sym-2065708"></a>

## absl::container_internal::btree::merge_nodes

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1709 · prototype

```
void absl::container_internal::btree::merge_nodes(node_type * left,node_type * right)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065751)

Комментарий исходника

```
Merges the values of left, right and the delimiting key on their parent
onto left, removing the delimiting key and deleting right.
```

<a id="sym-2065709"></a>

## absl::container_internal::btree::try_merge_or_rebalance

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1715 · prototype

```
bool absl::container_internal::btree::try_merge_or_rebalance(iterator * iter)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065752)

Комментарий исходника

```
Tries to merge node with its left or right sibling, and failing that,
rebalance with its left or right sibling. Returns true if a merge
occurred, at which point it is no longer valid to access node. Returns
false if no merging took place.
```

<a id="sym-2065710"></a>

## absl::container_internal::btree::try_shrink

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1718 · prototype

```
void absl::container_internal::btree::try_shrink()
```

[Разбор связанной реализации](symbols-2066.md#sym-2065753)

Комментарий исходника

```
Tries to shrink the height of the tree by 1.
```

<a id="sym-2065711"></a>

## absl::container_internal::btree::internal_end

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1720 · function

```
iterator absl::container_internal::btree::internal_end(iterator iter)
```

AST · строки 1720–1722

```
1721 Возвращает iter.node_ != nullptr ? iter : end()
```

<a id="sym-2065712"></a>

## absl::container_internal::btree::internal_end

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1723 · function

```
const_iterator absl::container_internal::btree::internal_end(const_iterator iter) const
```

AST · строки 1723–1725

```
1724 Возвращает iter.node_ != nullptr ? iter : end()
```

<a id="sym-2065713"></a>

## absl::container_internal::btree::internal_emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1730 · prototype

```
iterator absl::container_internal::btree::internal_emplace(iterator iter,Args &&...args)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065755)

Комментарий исходника

```
Emplaces a value into the btree immediately before iter. Requires that
key(v) <= iter.key() and (--iter).key() <= key(v).
```

<a id="sym-2065714"></a>

## absl::container_internal::btree::internal_last

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1737 · prototype

```
IterType absl::container_internal::btree::internal_last(IterType iter)
```

[Разбор связанной реализации](symbols-2066.md#sym-2065754)

Комментарий исходника

```
Returns an iterator pointing to the first value >= the value "iter" is
pointing at. Note that "iter" might be pointing to an invalid location such
as iter.position_ == iter.node_->finish(). This routine simply moves iter
up in the tree to a valid location. Requires: iter.node_ is non-null.
```

<a id="sym-2065715"></a>

## absl::container_internal::btree::internal_locate

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1746 · prototype

```
SearchResult<iterator,is_key_compare_to::value> absl::container_internal::btree::internal_locate(const K & key) const
```

[Разбор связанной реализации](symbols-2066.md#sym-2065758)

Комментарий исходника

```
Returns an iterator pointing to the leaf position at which key would
reside in the tree, unless there is an exact match - in which case, the
result may not be on a leaf. When there's a three-way comparator, we can
return whether there was an exact match. This allows the caller to avoid a
subsequent comparison to determine if an exact match was made, which is
important for keys with expensive comparison, such as strings.
```

<a id="sym-2065716"></a>

## absl::container_internal::btree::internal_lower_bound

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1751 · prototype

```
SearchResult<iterator,is_key_compare_to::value> absl::container_internal::btree::internal_lower_bound(const K & key) const
```

[Разбор связанной реализации](symbols-2066.md#sym-2065759)

Комментарий исходника

```
Internal routine which implements lower_bound().
```

<a id="sym-2065717"></a>

## absl::container_internal::btree::internal_upper_bound

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1756 · prototype

```
iterator absl::container_internal::btree::internal_upper_bound(const K & key) const
```

[Разбор связанной реализации](symbols-2066.md#sym-2065760)

Комментарий исходника

```
Internal routine which implements upper_bound().
```

<a id="sym-2065718"></a>

## absl::container_internal::btree::internal_find

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1760 · prototype

```
iterator absl::container_internal::btree::internal_find(const K & key) const
```

[Разбор связанной реализации](symbols-2066.md#sym-2065761)

Комментарий исходника

```
Internal routine which implements find().
```

<a id="sym-2065719"></a>

## absl::container_internal::btree::internal_verify

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1763 · prototype

```
size_type absl::container_internal::btree::internal_verify(const node_type * node,const key_type * lo,const key_type * hi) const
```

[Разбор связанной реализации](symbols-2066.md#sym-2065762)

Комментарий исходника

```
Verifies the tree structure of node.
```

<a id="sym-2065720"></a>

## absl::container_internal::btree::internal_stats

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1766 · function

```
node_stats absl::container_internal::btree::internal_stats(const node_type * node) const
```

AST · строки 1766–1779

```
1768 Если (node == nullptr || (node == root() && empty()))
1769   Возвращает node_stats(0, 0)
1771 Если (node->is_leaf())
1772   Возвращает node_stats(1, 0)
1774 Объявляет — node_stats res(0, 1);
1775 Цикл — for (int i = node->start(); i <= node->finish(); ++i)
1776   Обновляет res операцией += с internal_stats(node->child(i))
1778 Возвращает res
```

<a id="sym-2065721"></a>

## absl::container_internal::btree_node::emplace_value

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1798 · function

```
void absl::container_internal::btree_node::emplace_value(const field_type i,allocator_type * alloc,Args &&...args)
```

AST · строки 1798–1818

```
1801 Вызывает assert(i >= start())
1802 Вызывает assert(i <= finish())
1805 Если (i < finish())
1806   Вызывает transfer_n_backward(finish() - i, /*dest_i=*/i + 1, /*src_i=*/i, this, alloc)
1809 Вызывает value_init(static_cast<field_type>(i), alloc, std::forward<Args>(args)...)
1810 Вызывает set_finish(finish() + 1)
1812 Если (is_internal() && finish() > i + 1)
1813   Цикл — for (field_type j = finish(); j > i + 1; --j)
1814     Вызывает set_child(j, child(j - 1))
1816   Вызывает clear_child(i + 1)
```

<a id="sym-2065722"></a>

## absl::container_internal::btree_node::remove_values

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1821 · function

```
void absl::container_internal::btree_node::remove_values(const field_type i,const field_type to_erase,allocator_type * alloc)
```

AST · строки 1821–1842

```
1825 Вызывает value_destroy_n(i, to_erase, alloc)
1826 Объявляет — const field_type orig_finish = finish();
1827 Объявляет — const field_type src_i = i + to_erase;
1828 Вызывает transfer_n(orig_finish - src_i, i, src_i, this, alloc)
1830 Если (is_internal())
1832   Цикл — for (field_type j = 0; j < to_erase; ++j)
1833     Вызывает clear_and_delete(child(i + j + 1), alloc)
1836   Цикл — for (field_type j = i + to_erase + 1; j <= orig_finish; ++j)
1837     Вызывает set_child(j - to_erase, child(j))
1838     Вызывает clear_child(j)
1841 Вызывает set_finish(orig_finish - to_erase)
```

<a id="sym-2065723"></a>

## absl::container_internal::btree_node::rebalance_right_to_left

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1845 · function

```
void absl::container_internal::btree_node::rebalance_right_to_left(field_type to_move,btree_node * right,allocator_type * alloc)
```

AST · строки 1845–1882

```
1848 Вызывает assert(parent() == right->parent())
1849 Вызывает assert(position() + 1 == right->position())
1850 Вызывает assert(right->count() >= count())
1851 Вызывает assert(to_move >= 1)
1852 Вызывает assert(to_move <= right->count())
1855 Вызывает transfer(finish(), position(), parent(), alloc)
1858 Вызывает transfer_n(to_move - 1, finish() + 1, right->start(), right, alloc)
1861 Вызывает parent()->transfer(position(), right->start() + to_move - 1, right, alloc)
1864 Вызывает right->transfer_n(right->count() - to_move, right->start(), right->start() + to_move, right, alloc)
1867 Если (is_internal())
1869   Цикл — for (field_type i = 0; i < to_move; ++i)
1870     Вызывает init_child(finish() + i + 1, right->child(i))
1872   Цикл — for (field_type i = right->start(); i <= right->finish() - to_move; ++i)
1873     Вызывает assert(i + to_move <= right->max_count())
1874     Вызывает right->init_child(i, right->child(i + to_move))
1875     Вызывает right->clear_child(i + to_move)
1880 Вызывает set_finish(finish() + to_move)
1881 Вызывает right->set_finish(right->finish() - to_move)
```

<a id="sym-2065724"></a>

## absl::container_internal::btree_node::rebalance_left_to_right

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1885 · function

```
void absl::container_internal::btree_node::rebalance_left_to_right(field_type to_move,btree_node * right,allocator_type * alloc)
```

AST · строки 1885–1929

```
1888 Вызывает assert(parent() == right->parent())
1889 Вызывает assert(position() + 1 == right->position())
1890 Вызывает assert(count() >= right->count())
1891 Вызывает assert(to_move >= 1)
1892 Вызывает assert(to_move <= count())
1901 Вызывает right->transfer_n_backward(right->count(), right->start() + to_move, right->start(), right, alloc)
1905 Вызывает right->transfer(right->start() + to_move - 1, position(), parent(), alloc)
1908 Вызывает right->transfer_n(to_move - 1, right->start(), finish() - (to_move - 1), this, alloc)
1912 Вызывает parent()->transfer(position(), finish() - to_move, this, alloc)
1914 Если (is_internal())
1916   Цикл — for (field_type i = right->finish() + 1; i > right->start(); --i)
1917     Вызывает right->init_child(i - 1 + to_move, right->child(i - 1))
1918     Вызывает right->clear_child(i - 1)
1920   Цикл — for (field_type i = 1; i <= to_move; ++i)
1921     Вызывает right->init_child(i - 1, child(finish() - to_move + i))
1922     Вызывает clear_child(finish() - to_move + i)
1927 Вызывает set_finish(finish() - to_move)
1928 Вызывает right->set_finish(right->finish() + to_move)
```

<a id="sym-2065725"></a>

## absl::container_internal::btree_node::split

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1932 · function

```
void absl::container_internal::btree_node::split(const int insert_position,btree_node * dest,allocator_type * alloc)
```

AST · строки 1932–1970

```
1934 Вызывает assert(dest->count() == 0)
1935 Вызывает assert(max_count() == kNodeSlots)
1936 Вызывает assert(position() + 1 == dest->position())
1937 Вызывает assert(parent() == dest->parent())
1943 Если (insert_position == start())
1944   Вызывает dest->set_finish(dest->start() + finish() - 1)
1945 Иначе
1945   Если (insert_position == kNodeSlots)
1946     Вызывает dest->set_finish(dest->start())
1947   Иначе
1948     Вызывает dest->set_finish(dest->start() + count() / 2)
1950 Вызывает set_finish(finish() - dest->count())
1951 Вызывает assert(count() >= 1)
1954 Вызывает dest->transfer_n(dest->count(), dest->start(), finish(), this, alloc)
1957 Операция — --mutable_finish()
1958 Вызывает parent()->emplace_value(position(), alloc, finish_slot())
1959 Вызывает value_destroy(finish(), alloc)
1960 Вызывает parent()->set_child_noupdate_position(position() + 1, dest)
1962 Если (is_internal())
1963   Цикл — for (field_type i = dest->start(), j = finish() + 1; i <= dest->finish(); ++i, ++j)
1965     Вызывает assert(child(j) != nullptr)
1966     Вызывает dest->init_child(i, child(j))
1967     Вызывает clear_child(j)
```

<a id="sym-2065726"></a>

## absl::container_internal::btree_node::merge

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 1973 · function

```
void absl::container_internal::btree_node::merge(btree_node * src,allocator_type * alloc)
```

AST · строки 1973–1998

```
1974 Вызывает assert(parent() == src->parent())
1975 Вызывает assert(position() + 1 == src->position())
1978 Вызывает value_init(finish(), alloc, parent()->slot(position()))
1981 Вызывает transfer_n(src->count(), finish() + 1, src->start(), src, alloc)
1983 Если (is_internal())
1985   Цикл — for (field_type i = src->start(), j = finish() + 1; i <= src->finish(); ++i, ++j)
1987     Вызывает init_child(j, src->child(i))
1988     Вызывает src->clear_child(i)
1993 Вызывает set_finish(start() + 1 + count() + src->count())
1994 Вызывает src->set_finish(src->start())
1997 Вызывает parent()->remove_values(position(), /*to_erase=*/1, alloc)
```

<a id="sym-2065727"></a>

## absl::container_internal::btree_node::clear_and_delete

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2001 · function

```
void absl::container_internal::btree_node::clear_and_delete(btree_node * node,allocator_type * alloc)
```

AST с фрагментами · строки 2001–2065

```
2002 Если (node->is_leaf())
2003   Вызывает node->value_destroy_n(node->start(), node->count(), alloc)
2004   Вызывает deallocate(LeafSize(node->max_count()), node, alloc)
2005   Завершает вызов без значения
2007 Если (node->count() == 0)
2008   Вызывает deallocate(InternalSize(), node, alloc)
2009   Завершает вызов без значения
2013 Объявляет — btree_node *delete_root_parent = node->parent();
2016 Цикл с условием — while (node->is_internal())
2016   Записывает в node значение node->start_child()
2017 Ветка препроцессора — #ifdef ABSL_BTREE_ENABLE_GENERATIONS
2023   Объявляет — btree_node *leftmost_leaf = node;
2027 Объявляет — size_type pos = node->position();
2028 Объявляет — btree_node *parent = node->parent();
2029 Цикл — for (;;)
2031   Вызывает assert(pos <= parent->finish())
2032   Тело цикла — do
2033     Записывает в node значение parent->child(static_cast<field_type>(pos))
2034     Если (node->is_internal())
2036       Цикл с условием — while (node->is_internal())
2036         Записывает в node значение node->start_child()
2037       Записывает в pos значение node->position()
2038       Записывает в parent значение node->parent()
2040     Вызывает node->value_destroy_n(node->start(), node->count(), alloc)
2041     Ветка препроцессора — #ifdef ABSL_BTREE_ENABLE_GENERATIONS
2042       Если (leftmost_leaf != node)
2042         Операция — 
2044     Вызывает deallocate(LeafSize(node->max_count()), node, alloc)
2045     Операция — ++pos
2032   Условие продолжения — (pos <= parent->finish())
2049   Вызывает assert(pos > parent->finish())
2050   Тело цикла — do
2051     Записывает в node значение parent
2052     Записывает в pos значение node->position()
2053     Записывает в parent значение node->parent()
2054     Вызывает node->value_destroy_n(node->start(), node->count(), alloc)
2055     Вызывает deallocate(InternalSize(), node, alloc)
2056     Если (parent == delete_root_parent)
2057       Ветка препроцессора — #ifdef ABSL_BTREE_ENABLE_GENERATIONS
2058         Вызывает deallocate(LeafSize(leftmost_leaf->max_count()), leftmost_leaf, alloc)
2060       Завершает вызов без значения
2062     Операция — ++pos
2050   Условие продолжения — (pos > parent->finish())
```

<a id="sym-2065728"></a>

## absl::container_internal::btree_iterator::distance_slow

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2072 · function

```
difference_type absl::container_internal::btree_iterator::distance_slow(const_iterator other) const
```

AST · строки 2072–2125

```
2074 Объявляет — const_iterator begin = other;
2075 Объявляет — const_iterator end = *this;
2076 Вызывает assert(begin.node_ != end.node_ || !begin.node_->is_leaf() || begin.position_ != end.position_)
2079 Объявляет — const node_type *node = begin.node_;
2081 Объявляет — difference_type count = node->is_leaf() ? -begin.position_ : 0;
2084 Если (node->is_internal())
2085   Операция — ++count
2086   Записывает в node значение node->child(begin.position_ + 1)
2088 Цикл с условием — while (node->is_internal())
2088   Записывает в node значение node->start_child()
2092 Объявляет — size_type pos = node->position();
2093 Объявляет — const node_type *parent = node->parent();
2094 Цикл — for (;;)
2096   Вызывает assert(pos <= parent->finish())
2097   Тело цикла — do
2098     Записывает в node значение parent->child(static_cast<field_type>(pos))
2099     Если (node->is_internal())
2101       Цикл с условием — while (node->is_internal())
2101         Записывает в node значение node->start_child()
2102       Записывает в pos значение node->position()
2103       Записывает в parent значение node->parent()
2105     Если (node == end.node_)
2105       Возвращает count + end.position_
2106     Если (parent == end.node_ && pos == static_cast<size_type>(end.position_))
2107       Возвращает count + node->count()
2109     Обновляет count операцией += с node->count() + 1
2110     Операция — ++pos
2097   Условие продолжения — (pos <= parent->finish())
2114   Вызывает assert(pos > parent->finish())
2115   Тело цикла — do
2116     Записывает в node значение parent
2117     Записывает в pos значение node->position()
2118     Записывает в parent значение node->parent()
2120     Если (parent == end.node_ && pos == static_cast<size_type>(end.position_))
2121       Возвращает count - 1
2122     Операция — ++pos
2115   Условие продолжения — (pos > parent->finish())
```

<a id="sym-2065729"></a>

## absl::container_internal::btree_iterator::increment_slow

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2128 · function

```
void absl::container_internal::btree_iterator::increment_slow()
```

AST · строки 2128–2149

```
2129 Если (node_->is_leaf())
2130   Вызывает assert(position_ >= node_->finish())
2131   Объявляет — btree_iterator save(*this);
2132   Цикл с условием — while (position_ == node_->finish() && !node_->is_root())
2133     Вызывает assert(node_->parent()->child(node_->position()) == node_)
2134     Записывает в position_ значение node_->position()
2135     Записывает в node_ значение node_->parent()
2138   Если (position_ == node_->finish())
2139     Записывает в *this значение save
2141 Иначе
2142   Вызывает assert(position_ < node_->finish())
2143   Записывает в node_ значение node_->child(static_cast<field_type>(position_ + 1))
2144   Цикл с условием — while (node_->is_internal())
2145     Записывает в node_ значение node_->start_child()
2147   Записывает в position_ значение node_->start()
```

<a id="sym-2065730"></a>

## absl::container_internal::btree_iterator::decrement_slow

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2152 · function

```
void absl::container_internal::btree_iterator::decrement_slow()
```

AST · строки 2152–2173

```
2153 Если (node_->is_leaf())
2154   Вызывает assert(position_ <= -1)
2155   Объявляет — btree_iterator save(*this);
2156   Цикл с условием — while (position_ < node_->start() && !node_->is_root())
2157     Вызывает assert(node_->parent()->child(node_->position()) == node_)
2158     Записывает в position_ значение node_->position() - 1
2159     Записывает в node_ значение node_->parent()
2162   Если (position_ < node_->start())
2163     Записывает в *this значение save
2165 Иначе
2166   Вызывает assert(position_ >= node_->start())
2167   Записывает в node_ значение node_->child(static_cast<field_type>(position_))
2168   Цикл с условием — while (node_->is_internal())
2169     Записывает в node_ значение node_->child(node_->finish())
2171   Записывает в position_ значение node_->finish() - 1
```

<a id="sym-2065731"></a>

## absl::container_internal::btree::copy_or_move_values_in_order

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2179 · function

```
void absl::container_internal::btree::copy_or_move_values_in_order(Btree & other)
```

AST · строки 2179–2196

```
2180 Операция — static_assert(std::is_same<btree, Btree>::value || std::is_same<const btree, Btree>::value, "Btree type must be same or const.");
2183 Вызывает assert(empty())
2187 Объявляет — auto iter = other.begin();
2188 Если (iter == other.end())
2188   Завершает вызов без значения
2189 Вызывает insert_multi(iter.slot())
2190 Операция — ++iter
2191 Цикл — for (; iter != other.end(); ++iter)
2194   Вызывает internal_emplace(end(), iter.slot())
```

<a id="sym-2065732"></a>

## absl::container_internal::btree::static_assert_validation

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2199 · function

```
bool absl::container_internal::btree::static_assert_validation()
```

AST · строки 2199–2224

```
2200 Операция — static_assert(std::is_nothrow_copy_constructible<key_compare>::value, "Key comparison must be nothrow copy constructible");
2202 Операция — static_assert(std::is_nothrow_copy_constructible<allocator_type>::value, "Allocator must be nothrow copy constructible");
2204 Операция — static_assert(std::is_trivially_copyable<iterator>::value, "iterator not trivially copyable.");
2209 Операция — static_assert( kNodeSlots < (1 << (8 * sizeof(typename node_type::field_type))), "target node size too large");
2214 Операция — static_assert( compare_has_valid_result_type<key_compare, key_type>(), "key comparison function must return absl::{weak,strong}_ordering or " "bool.");
2220 Операция — static_assert(node_type::MinimumOverhead() >= sizeof(void *) + 4, "node space assumption incorrect");
2223 Возвращает true
```

<a id="sym-2065733"></a>

## absl::container_internal::btree::lower_bound_equal

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2228 · function

```
std::pair<iterator,bool> absl::container_internal::btree::lower_bound_equal(const K & key) const
```

AST · строки 2228–2237

```
2230 Объявляет — const SearchResult<iterator, is_key_compare_to::value> res = internal_lower_bound(key);
2232 Объявляет — const iterator lower = iterator(internal_end(res.value));
2233 Объявляет — const bool equal = res.HasMatch() ? res.IsEq() : lower != end() && !compare_keys(key, lower.key());
2236 Возвращает {lower, equal}
```

<a id="sym-2065734"></a>

## absl::container_internal::btree::equal_range

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2241 · function

```
std::pair<iterator,iterator> absl::container_internal::btree::equal_range(const K & key)
```

AST · строки 2241–2266

```
2242 Объявляет — const std::pair<iterator, bool> lower_and_equal = lower_bound_equal(key);
2243 Объявляет — const iterator lower = lower_and_equal.first;
2244 Если (!lower_and_equal.second)
2245   Возвращает {lower, lower}
2248 Объявляет — const iterator next = std::next(lower);
2249 Если (!params_type::template can_have_multiple_equivalent_keys<K>())
2254   Вызывает assert(next == end() || compare_keys(key, next.key()))
2255   Возвращает {lower, next}
2261 Если (next == end() || compare_keys(key, next.key()))
2261   Возвращает {lower, next}
2265 Возвращает {lower, upper_bound(key)}
```

<a id="sym-2065735"></a>

## absl::container_internal::btree::insert_unique

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2270 · function

```
std::pair<iterator,bool> absl::container_internal::btree::insert_unique(const K & key,Args &&...args)
```

AST · строки 2270–2292

```
2272 Если (empty())
2273   Записывает в mutable_root() значение mutable_rightmost() = new_leaf_root_node(1)
2276 Объявляет — SearchResult<iterator, is_key_compare_to::value> res = internal_locate(key);
2277 Объявляет — iterator iter = res.value;
2279 Если (res.HasMatch())
2280   Если (res.IsEq())
2282     Возвращает {iter, false}
2284 Иначе
2285   Объявляет — iterator last = internal_last(iter);
2286   Если (last.node_ && !compare_keys(key, last.key()))
2288     Возвращает {last, false}
2291 Возвращает {internal_emplace(iter, std::forward<Args>(args)...), true}
```

<a id="sym-2065736"></a>

## absl::container_internal::btree::insert_hint_unique

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2296 · function

```
std::pair<iterator,bool> absl::container_internal::btree::insert_hint_unique(iterator position,const K & key,Args &&...args)
```

AST · строки 2296–2317

```
2299 Если (!empty())
2300   Если (position == end() || compare_keys(key, position.key()))
2301     Если (position == begin() || compare_keys(std::prev(position).key(), key))
2303       Возвращает {internal_emplace(position, std::forward<Args>(args)...), true}
2305   Иначе
2305     Если (compare_keys(position.key(), key))
2306       Операция — ++position
2307       Если (position == end() || compare_keys(key, position.key()))
2309         Возвращает {internal_emplace(position, std::forward<Args>(args)...), true}
2311     Иначе
2313       Возвращает {position, false}
2316 Возвращает insert_unique(key, std::forward<Args>(args)...)
```

<a id="sym-2065737"></a>

## absl::container_internal::btree::insert_iterator_unique

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2321 · function

```
void absl::container_internal::btree::insert_iterator_unique(InputIterator b,InputIterator e,int)
```

AST · строки 2321–2325

```
2322 Цикл — for (; b != e; ++b)
2323   Вызывает insert_hint_unique(end(), params_type::key(*b), *b)
```

<a id="sym-2065738"></a>

## absl::container_internal::btree::insert_iterator_unique

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2329 · function

```
void absl::container_internal::btree::insert_iterator_unique(InputIterator b,InputIterator e,char)
```

AST · строки 2329–2337

```
2330 Цикл — for (; b != e; ++b)
2332   Объявляет — auto node_handle = CommonAccess::Construct<node_handle_type>(get_allocator(), *b);
2334   Объявляет — slot_type *slot = CommonAccess::GetSlot(node_handle);
2335   Вызывает insert_hint_unique(end(), params_type::key(slot), slot)
```

<a id="sym-2065739"></a>

## absl::container_internal::btree::insert_multi

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2341 · function

```
iterator absl::container_internal::btree::insert_multi(const key_type & key,ValueType && v)
```

AST · строки 2341–2351

```
2342 Если (empty())
2343   Записывает в mutable_root() значение mutable_rightmost() = new_leaf_root_node(1)
2346 Объявляет — iterator iter = internal_upper_bound(key);
2347 Если (iter.node_ == nullptr)
2348   Записывает в iter значение end()
2350 Возвращает internal_emplace(iter, std::forward<ValueType>(v))
```

<a id="sym-2065740"></a>

## absl::container_internal::btree::insert_hint_multi

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2355 · function

```
iterator absl::container_internal::btree::insert_hint_multi(iterator position,ValueType && v)
```

AST · строки 2355–2373

```
2356 Если (!empty())
2357   Объявляет — const key_type &key = params_type::key(v);
2358   Если (position == end() || !compare_keys(position.key(), key))
2359     Если (position == begin() || !compare_keys(key, std::prev(position).key()))
2362       Возвращает internal_emplace(position, std::forward<ValueType>(v))
2364   Иначе
2365     Операция — ++position
2366     Если (position == end() || !compare_keys(position.key(), key))
2368       Возвращает internal_emplace(position, std::forward<ValueType>(v))
2372 Возвращает insert_multi(std::forward<ValueType>(v))
```

<a id="sym-2065741"></a>

## absl::container_internal::btree::insert_iterator_multi

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2377 · function

```
void absl::container_internal::btree::insert_iterator_multi(InputIterator b,InputIterator e)
```

AST · строки 2377–2381

```
2378 Цикл — for (; b != e; ++b)
2379   Вызывает insert_hint_multi(end(), *b)
```

<a id="sym-2065742"></a>

## absl::container_internal::btree::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2384 · function

```
btree & absl::container_internal::btree::operator =(const btree & other)
```

AST · строки 2384–2397

```
2385 Если (this != &other)
2386   Вызывает clear()
2388   Записывает в *mutable_key_comp() значение other.key_comp()
2389   Если (absl::allocator_traits< allocator_type>::propagate_on_container_copy_assignment::value)
2391     Записывает в *mutable_allocator() значение other.allocator()
2394   Вызывает copy_or_move_values_in_order(other)
2396 Возвращает *this
```

<a id="sym-2065743"></a>

## absl::container_internal::btree::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2400 · function

```
auto absl::container_internal::btree::operator =(btree && other)
```

AST · строки 2400–2429

```
2401 Если (this != &other)
2402   Вызывает clear()
2404   Объявляет — using std::swap;
2405   Если (absl::allocator_traits< allocator_type>::propagate_on_container_move_assignment::value)
2407     Вызывает swap(root_, other.root_)
2409     Вызывает swap(rightmost_, other.rightmost_)
2410     Вызывает swap(size_, other.size_)
2411   Иначе
2412     Если (allocator() == other.allocator())
2413       Вызывает swap(mutable_root(), other.mutable_root())
2414       Вызывает swap(*mutable_key_comp(), *other.mutable_key_comp())
2415       Вызывает swap(mutable_rightmost(), other.mutable_rightmost())
2416       Вызывает swap(size_, other.size_)
2417     Иначе
2423       Записывает в *mutable_key_comp() значение other.key_comp()
2424       Вызывает copy_or_move_values_in_order(other)
2428 Возвращает *this
```

<a id="sym-2065744"></a>

## absl::container_internal::btree::erase

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2432 · function

```
iterator absl::container_internal::btree::erase(iterator iter)
```

AST · строки 2432–2477

```
2433 Вызывает iter.node_->value_destroy(static_cast<field_type>(iter.position_), mutable_allocator())
2435 Вызывает iter.update_generation()
2437 Объявляет — const bool internal_delete = iter.node_->is_internal();
2438 Если (internal_delete)
2442   Объявляет — iterator internal_iter(iter);
2443   Операция — --iter
2444   Вызывает assert(iter.node_->is_leaf())
2445   Вызывает internal_iter.node_->transfer( static_cast<size_type>(internal_iter.position_), static_cast<size_type>(iter.position_), iter.node_, mutable_allocator())
2449 Иначе
2452   Объявляет — const field_type transfer_from = static_cast<field_type>(iter.position_ + 1);
2454   Объявляет — const field_type num_to_transfer = iter.node_->finish() - transfer_from;
2455   Вызывает iter.node_->transfer_n(num_to_transfer, static_cast<size_type>(iter.position_), transfer_from, iter.node_, mutable_allocator())
2460 Вызывает iter.node_->set_finish(iter.node_->finish() - 1)
2461 Операция — --size_
2470 Объявляет — iterator res = rebalance_after_delete(iter);
2473 Если (internal_delete)
2474   Операция — ++res
2476 Возвращает res
```

<a id="sym-2065745"></a>

## absl::container_internal::btree::rebalance_after_delete

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2480 · function

```
iterator absl::container_internal::btree::rebalance_after_delete(iterator iter)
```

AST · строки 2480–2518

```
2482 Объявляет — iterator res(iter);
2483 Объявляет — bool first_iteration = true;
2484 Цикл — for (;;)
2485   Если (iter.node_ == root())
2486     Вызывает try_shrink()
2487     Если (empty())
2488       Возвращает end()
2490     Выходит из ближайшего цикла или switch — break;
2492   Если (iter.node_->count() >= kMinNodeValues)
2493     Выходит из ближайшего цикла или switch — break;
2495   Объявляет — bool merged = try_merge_or_rebalance(&iter);
2498   Если (first_iteration)
2499     Записывает в res значение iter
2500     Записывает в first_iteration значение false
2502   Если (!merged)
2503     Выходит из ближайшего цикла или switch — break;
2505   Записывает в iter.position_ значение iter.node_->position()
2506   Записывает в iter.node_ значение iter.node_->parent()
2508 Вызывает res.update_generation()
2512 Если (res.position_ == res.node_->finish())
2513   Записывает в res.position_ значение res.node_->finish() - 1
2514   Операция — ++res
2517 Возвращает res
```

<a id="sym-2065746"></a>

## absl::container_internal::btree::erase_range

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2525 · function

```
std::pair<size_type,iterator> absl::container_internal::btree::erase_range(iterator begin,iterator end)
```

AST · строки 2525–2567

```
2527 Объявляет — size_type count = static_cast<size_type>(end - begin);
2528 Вызывает assert(count >= 0)
2530 Если (count == 0)
2531   Возвращает {0, begin}
2534 Если (static_cast<size_type>(count) == size_)
2535   Вызывает clear()
2536   Возвращает {count, this->end()}
2539 Если (begin.node_ == end.node_)
2540   Вызывает assert(end.position_ > begin.position_)
2541   Вызывает begin.node_->remove_values( static_cast<field_type>(begin.position_), static_cast<field_type>(end.position_ - begin.position_), mutable_allocator())
2545   Обновляет size_ операцией -= с count
2546   Возвращает {count, rebalance_after_delete(begin)}
2549 Объявляет — const size_type target_size = size_ - count;
2550 Цикл с условием — while (size_ > target_size)
2551   Если (begin.node_->is_leaf())
2552     Объявляет — const size_type remaining_to_erase = size_ - target_size;
2553     Объявляет — const size_type remaining_in_node = static_cast<size_type>(begin.node_->finish() - begin.position_);
2555     Объявляет — const field_type to_erase = static_cast<field_type>( (std::min)(remaining_to_erase, remaining_in_node));
2557     Вызывает begin.node_->remove_values(static_cast<field_type>(begin.position_), to_erase, mutable_allocator())
2559     Обновляет size_ операцией -= с to_erase
2560     Записывает в begin значение rebalance_after_delete(begin)
2561   Иначе
2562     Записывает в begin значение erase(begin)
2565 Вызывает begin.update_generation()
2566 Возвращает {count, begin}
```

<a id="sym-2065747"></a>

## absl::container_internal::btree::clear

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2570 · function

```
void absl::container_internal::btree::clear()
```

AST · строки 2570–2576

```
2571 Если (!empty())
2572   Вызывает node_type::clear_and_delete(root(), mutable_allocator())
2574 Записывает в mutable_root() значение mutable_rightmost() = EmptyNode()
2575 Записывает в size_ значение 0
```

<a id="sym-2065748"></a>

## absl::container_internal::btree::swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2579 · function

```
void absl::container_internal::btree::swap(btree & other)
```

AST · строки 2579–2593

```
2580 Объявляет — using std::swap;
2581 Если (absl::allocator_traits< allocator_type>::propagate_on_container_swap::value)
2584   Вызывает swap(rightmost_, other.rightmost_)
2585 Иначе
2587   Вызывает assert(allocator() == other.allocator())
2588   Вызывает swap(mutable_rightmost(), other.mutable_rightmost())
2589   Вызывает swap(*mutable_key_comp(), *other.mutable_key_comp())
2591 Вызывает swap(mutable_root(), other.mutable_root())
2592 Вызывает swap(size_, other.size_)
```

<a id="sym-2065749"></a>

## absl::container_internal::btree::verify

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2596 · function

```
void absl::container_internal::btree::verify() const
```

AST · строки 2596–2605

```
2597 Вызывает assert(root() != nullptr)
2598 Вызывает assert(leftmost() != nullptr)
2599 Вызывает assert(rightmost() != nullptr)
2600 Вызывает assert(empty() || size() == internal_verify(root(), nullptr, nullptr))
2601 Вызывает assert(leftmost() == (++const_iterator(root(), -1)).node_)
2602 Вызывает assert(rightmost() == (--const_iterator(root(), root()->finish())).node_)
2603 Вызывает assert(leftmost()->is_leaf())
2604 Вызывает assert(rightmost()->is_leaf())
```

<a id="sym-2065750"></a>

## absl::container_internal::btree::rebalance_or_split

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2608 · function

```
void absl::container_internal::btree::rebalance_or_split(iterator * iter)
```

AST · строки 2608–2713

```
2609 Объявляет — node_type *&node = iter->node_;
2610 Объявляет — int &insert_position = iter->position_;
2611 Вызывает assert(node->count() == node->max_count())
2612 Вызывает assert(kNodeSlots == node->max_count())
2615 Объявляет — node_type *parent = node->parent();
2616 Если (node != root())
2617   Если (node->position() > parent->start())
2619     Объявляет — node_type *left = parent->child(node->position() - 1);
2620     Вызывает assert(left->max_count() == kNodeSlots)
2621     Если (left->count() < kNodeSlots)
2625       Объявляет — field_type to_move = (kNodeSlots - left->count()) / (1 + (static_cast<field_type>(insert_position) < kNodeSlots));
2628       Записывает в to_move значение (std::max)(field_type{1}, to_move)
2630       Если (static_cast<field_type>(insert_position) - to_move >= node->start() || left->count() + to_move < kNodeSlots)
2633         Вызывает left->rebalance_right_to_left(to_move, node, mutable_allocator())
2635         Вызывает assert(node->max_count() - node->count() == to_move)
2636         Записывает в insert_position значение static_cast<int>( static_cast<field_type>(insert_position) - to_move)
2638         Если (insert_position < node->start())
2639           Записывает в insert_position значение insert_position + left->count() + 1
2640           Записывает в node значение left
2643         Вызывает assert(node->count() < node->max_count())
2644         Завершает вызов без значения
2649   Если (node->position() < parent->finish())
2651     Объявляет — node_type *right = parent->child(node->position() + 1);
2652     Вызывает assert(right->max_count() == kNodeSlots)
2653     Если (right->count() < kNodeSlots)
2657       Объявляет — field_type to_move = (kNodeSlots - right->count()) / (1 + (insert_position > node->start()));
2659       Записывает в to_move значение (std::max)(field_type{1}, to_move)
2661       Если (static_cast<field_type>(insert_position) <= node->finish() - to_move || right->count() + to_move < kNodeSlots)
2664         Вызывает node->rebalance_left_to_right(to_move, right, mutable_allocator())
2666         Если (insert_position > node->finish())
2667           Записывает в insert_position значение insert_position - node->count() - 1
2668           Записывает в node значение right
2671         Вызывает assert(node->count() < node->max_count())
2672         Завершает вызов без значения
2679   Вызывает assert(parent->max_count() == kNodeSlots)
2680   Если (parent->count() == kNodeSlots)
2681     Объявляет — iterator parent_iter(parent, node->position());
2682     Вызывает rebalance_or_split(&parent_iter)
2683     Записывает в parent значение node->parent()
2685 Иначе
2689   Записывает в parent значение new_internal_node(/*position=*/0, parent)
2690   Вызывает parent->set_generation(root()->generation())
2691   Вызывает parent->init_child(parent->start(), node)
2692   Записывает в mutable_root() значение parent
2694   Вызывает assert(parent->start_child()->is_internal() || parent->start_child() == rightmost())
2699 Объявляет — node_type *split_node;
2700 Если (node->is_leaf())
2701   Записывает в split_node значение new_leaf_node(node->position() + 1, parent)
2702   Вызывает node->split(insert_position, split_node, mutable_allocator())
2703   Если (rightmost() == node)
2703     Записывает в mutable_rightmost() значение split_node
2704 Иначе
2705   Записывает в split_node значение new_internal_node(node->position() + 1, parent)
2706   Вызывает node->split(insert_position, split_node, mutable_allocator())
2709 Если (insert_position > node->finish())
2710   Записывает в insert_position значение insert_position - node->count() - 1
2711   Записывает в node значение split_node
```

<a id="sym-2065751"></a>

## absl::container_internal::btree::merge_nodes

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2716 · function

```
void absl::container_internal::btree::merge_nodes(node_type * left,node_type * right)
```

AST · строки 2716–2719

```
2717 Вызывает left->merge(right, mutable_allocator())
2718 Если (rightmost() == right)
2718   Записывает в mutable_rightmost() значение left
```

<a id="sym-2065752"></a>

## absl::container_internal::btree::try_merge_or_rebalance

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2722 · function

```
bool absl::container_internal::btree::try_merge_or_rebalance(iterator * iter)
```

AST · строки 2722–2773

```
2723 Объявляет — node_type *parent = iter->node_->parent();
2724 Если (iter->node_->position() > parent->start())
2726   Объявляет — node_type *left = parent->child(iter->node_->position() - 1);
2727   Вызывает assert(left->max_count() == kNodeSlots)
2728   Если (1U + left->count() + iter->node_->count() <= kNodeSlots)
2729     Обновляет iter->position_ операцией += с 1 + left->count()
2730     Вызывает merge_nodes(left, iter->node_)
2731     Записывает в iter->node_ значение left
2732     Возвращает true
2735 Если (iter->node_->position() < parent->finish())
2737   Объявляет — node_type *right = parent->child(iter->node_->position() + 1);
2738   Вызывает assert(right->max_count() == kNodeSlots)
2739   Если (1U + iter->node_->count() + right->count() <= kNodeSlots)
2740     Вызывает merge_nodes(iter->node_, right)
2741     Возвращает true
2747   Если (right->count() > kMinNodeValues && (iter->node_->count() == 0 || iter->position_ > iter->node_->start()))
2749     Объявляет — field_type to_move = (right->count() - iter->node_->count()) / 2;
2750     Записывает в to_move значение (std::min)(to_move, static_cast<field_type>(right->count() - 1))
2752     Вызывает iter->node_->rebalance_right_to_left(to_move, right, mutable_allocator())
2753     Возвращает false
2756 Если (iter->node_->position() > parent->start())
2761   Объявляет — node_type *left = parent->child(iter->node_->position() - 1);
2762   Если (left->count() > kMinNodeValues && (iter->node_->count() == 0 || iter->position_ < iter->node_->finish()))
2765     Объявляет — field_type to_move = (left->count() - iter->node_->count()) / 2;
2766     Записывает в to_move значение (std::min)(to_move, static_cast<field_type>(left->count() - 1))
2767     Вызывает left->rebalance_left_to_right(to_move, iter->node_, mutable_allocator())
2768     Обновляет iter->position_ операцией += с to_move
2769     Возвращает false
2772 Возвращает false
```

<a id="sym-2065753"></a>

## absl::container_internal::btree::try_shrink

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2776 · function

```
void absl::container_internal::btree::try_shrink()
```

AST · строки 2776–2791

```
2777 Объявляет — node_type *orig_root = root();
2778 Если (orig_root->count() > 0)
2779   Завершает вызов без значения
2782 Если (orig_root->is_leaf())
2783   Вызывает assert(size() == 0)
2784   Записывает в mutable_root() значение mutable_rightmost() = EmptyNode()
2785 Иначе
2786   Объявляет — node_type *child = orig_root->start_child();
2787   Вызывает child->make_root()
2788   Записывает в mutable_root() значение child
2790 Вызывает node_type::clear_and_delete(orig_root, mutable_allocator())
```

<a id="sym-2065754"></a>

## absl::container_internal::btree::internal_last

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2795 · function

```
IterType absl::container_internal::btree::internal_last(IterType iter)
```

AST · строки 2795–2807

```
2796 Вызывает assert(iter.node_ != nullptr)
2797 Цикл с условием — while (iter.position_ == iter.node_->finish())
2798   Записывает в iter.position_ значение iter.node_->position()
2799   Записывает в iter.node_ значение iter.node_->parent()
2800   Если (iter.node_->is_leaf())
2801     Записывает в iter.node_ значение nullptr
2802     Выходит из ближайшего цикла или switch — break;
2805 Вызывает iter.update_generation()
2806 Возвращает iter
```

<a id="sym-2065755"></a>

## absl::container_internal::btree::internal_emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2811 · function

```
iterator absl::container_internal::btree::internal_emplace(iterator iter,Args &&...args)
```

AST · строки 2811–2886

```
2813 Если (iter.node_->is_internal())
2816   Операция — --iter
2817   Операция — ++iter.position_
2819 Объявляет — const field_type max_count = iter.node_->max_count();
2820 Объявляет — allocator_type *alloc = mutable_allocator();
2822 Объявляет — const auto transfer_and_delete = [&](node_type *old_node, node_type *new_node) { new_node->transfer_n(old_node->count(), new_node->start(), old_node->start(), old_node, alloc); new_node->set_finish(old_node->finish()); old_node->set_finish(old_node->start()); new_node->set_generation(old_node->generation()); node_type::clear_and_delete(old_node, alloc); };
2831 Объявляет — const auto replace_leaf_root_node = [&](field_type new_node_size) { assert(iter.node_ == root()); node_type *old_root = iter.node_; node_type *new_root = iter.node_ = new_leaf_root_node(new_node_size); transfer_and_delete(old_root, new_root); mutable_root() = mutable_rightmost() = new_root; };
2839 Объявляет — bool replaced_node = false;
2840 Если (iter.node_->count() == max_count)
2842   Если (max_count < kNodeSlots)
2845     Вызывает replace_leaf_root_node(static_cast<field_type>( (std::min)(static_cast<int>(kNodeSlots), 2 * max_count)))
2847     Записывает в replaced_node значение true
2848   Иначе
2849     Вызывает rebalance_or_split(&iter)
2852 Операция — (void)replaced_node
2853 Ветка препроцессора — #if defined(ABSL_HAVE_ADDRESS_SANITIZER) || \
2855   Если (!replaced_node)
2856     Вызывает assert(iter.node_->is_leaf())
2857     Если (iter.node_->is_root())
2858       Вызывает replace_leaf_root_node(max_count)
2859     Иначе
2860       Объявляет — node_type *old_node = iter.node_;
2861       Объявляет — const bool was_rightmost = rightmost() == old_node;
2862       Объявляет — const bool was_leftmost = leftmost() == old_node;
2863       Объявляет — node_type *parent = old_node->parent();
2864       Объявляет — const field_type position = old_node->position();
2865       Объявляет — node_type *new_node = iter.node_ = new_leaf_node(position, parent);
2866       Вызывает parent->set_child_noupdate_position(position, new_node)
2867       Вызывает transfer_and_delete(old_node, new_node)
2868       Если (was_rightmost)
2868         Записывает в mutable_rightmost() значение new_node
2870       Если (was_leftmost)
2870         Вызывает root()->set_parent(new_node)
2874 Вызывает iter.node_->emplace_value(static_cast<field_type>(iter.position_), alloc, std::forward<Args>(args)...)
2876 Вызывает assert( iter.node_->is_ordered_correctly(static_cast<field_type>(iter.position_), original_key_compare(key_comp())) && "If this assert fails, then either (1) the comparator may violate " "transitivity, i.e. comp(a,b) && comp(b,c) -> comp(a,c) (see " "https://en.cppreference.com/w/cpp/named_req/Compare), or (2) a " "key may have been mutated after it was inserted into the tree.")
2883 Операция — ++size_
2884 Вызывает iter.update_generation()
2885 Возвращает iter
```

<a id="sym-2065756"></a>

## absl::container_internal::btree::internal_emplace::__anon7012e1080402

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2823 · function

```
absl::container_internal::btree::internal_emplace::__anon7012e1080402(node_type *old_node, node_type *new_node)
```

Лямбда AST · строки 2823–2830

```
2822 Захват лямбды — [&]
2824 Вызывает new_node->transfer_n(old_node->count(), new_node->start(), old_node->start(), old_node, alloc)
2826 Вызывает new_node->set_finish(old_node->finish())
2827 Вызывает old_node->set_finish(old_node->start())
2828 Вызывает new_node->set_generation(old_node->generation())
2829 Вызывает node_type::clear_and_delete(old_node, alloc)
```

<a id="sym-2065757"></a>

## absl::container_internal::btree::internal_emplace::__anon7012e1080502

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2831 · function

```
absl::container_internal::btree::internal_emplace::__anon7012e1080502(field_type new_node_size)
```

Лямбда AST · строки 2831–2837

```
2831 Захват лямбды — [&]
2832 Вызывает assert(iter.node_ == root())
2833 Объявляет — node_type *old_root = iter.node_;
2834 Объявляет — node_type *new_root = iter.node_ = new_leaf_root_node(new_node_size);
2835 Вызывает transfer_and_delete(old_root, new_root)
2836 Записывает в mutable_root() значение mutable_rightmost() = new_root
```

<a id="sym-2065758"></a>

## absl::container_internal::btree::internal_locate

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2890 · function

```
SearchResult<iterator,is_key_compare_to::value> absl::container_internal::btree::internal_locate(const K & key) const
```

AST · строки 2890–2912

```
2892 Объявляет — iterator iter(const_cast<node_type *>(root()));
2893 Цикл — for (;;)
2894   Объявляет — SearchResult<size_type, is_key_compare_to::value> res = iter.node_->lower_bound(key, key_comp());
2896   Записывает в iter.position_ значение static_cast<int>(res.value)
2897   Если (res.IsEq())
2898     Возвращает {iter, MatchKind::kEq}
2904   Если (iter.node_->is_leaf())
2905     Выходит из ближайшего цикла или switch — break;
2907   Записывает в iter.node_ значение iter.node_->child(static_cast<field_type>(iter.position_))
2911 Возвращает {iter, MatchKind::kNe}
```

<a id="sym-2065759"></a>

## absl::container_internal::btree::internal_lower_bound

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2916 · function

```
SearchResult<iterator,is_key_compare_to::value> absl::container_internal::btree::internal_lower_bound(const K & key) const
```

AST · строки 2916–2937

```
2918 Если (!params_type::template can_have_multiple_equivalent_keys<K>())
2919   Объявляет — SearchResult<iterator, is_key_compare_to::value> ret = internal_locate(key);
2920   Записывает в ret.value значение internal_last(ret.value)
2921   Возвращает ret
2923 Объявляет — iterator iter(const_cast<node_type *>(root()));
2924 Объявляет — SearchResult<size_type, is_key_compare_to::value> res;
2925 Объявляет — bool seen_eq = false;
2926 Цикл — for (;;)
2927   Записывает в res значение iter.node_->lower_bound(key, key_comp())
2928   Записывает в iter.position_ значение static_cast<int>(res.value)
2929   Если (iter.node_->is_leaf())
2930     Выходит из ближайшего цикла или switch — break;
2932   Записывает в seen_eq значение seen_eq || res.IsEq()
2933   Записывает в iter.node_ значение iter.node_->child(static_cast<field_type>(iter.position_))
2935 Если (res.IsEq())
2935   Возвращает {iter, MatchKind::kEq}
2936 Возвращает {internal_last(iter), seen_eq ? MatchKind::kEq : MatchKind::kNe}
```

<a id="sym-2065760"></a>

## absl::container_internal::btree::internal_upper_bound

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2941 · function

```
iterator absl::container_internal::btree::internal_upper_bound(const K & key) const
```

AST · строки 2941–2951

```
2942 Объявляет — iterator iter(const_cast<node_type *>(root()));
2943 Цикл — for (;;)
2944   Записывает в iter.position_ значение static_cast<int>(iter.node_->upper_bound(key, key_comp()))
2945   Если (iter.node_->is_leaf())
2946     Выходит из ближайшего цикла или switch — break;
2948   Записывает в iter.node_ значение iter.node_->child(static_cast<field_type>(iter.position_))
2950 Возвращает internal_last(iter)
```

<a id="sym-2065761"></a>

## absl::container_internal::btree::internal_find

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2955 · function

```
iterator absl::container_internal::btree::internal_find(const K & key) const
```

AST · строки 2955–2968

```
2956 Объявляет — SearchResult<iterator, is_key_compare_to::value> res = internal_locate(key);
2957 Если (res.HasMatch())
2958   Если (res.IsEq())
2959     Возвращает res.value
2961 Иначе
2962   Объявляет — const iterator iter = internal_last(res.value);
2963   Если (iter.node_ != nullptr && !compare_keys(key, iter.key()))
2964     Возвращает iter
2967 Возвращает {nullptr, 0}
```

<a id="sym-2065762"></a>

## absl::container_internal::btree::internal_verify

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 2971 · function

```
btree<P>::size_type absl::container_internal::btree::internal_verify(const node_type * node,const key_type * lo,const key_type * hi) const
```

AST · строки 2971–2996

```
2973 Вызывает assert(node->count() > 0)
2974 Вызывает assert(node->count() <= node->max_count())
2975 Если (lo)
2976   Вызывает assert(!compare_keys(node->key(node->start()), *lo))
2978 Если (hi)
2979   Вызывает assert(!compare_keys(*hi, node->key(node->finish() - 1)))
2981 Цикл — for (int i = node->start() + 1; i < node->finish(); ++i)
2982   Вызывает assert(!compare_keys(node->key(i), node->key(i - 1)))
2984 Объявляет — size_type count = node->count();
2985 Если (node->is_internal())
2986   Цикл — for (field_type i = node->start(); i <= node->finish(); ++i)
2987     Вызывает assert(node->child(i) != nullptr)
2988     Вызывает assert(node->child(i)->parent() == node)
2989     Вызывает assert(node->child(i)->position() == i)
2990     Обновляет count операцией += с internal_verify(node->child(i), i == node->start() ? lo : &node->key(i - 1), i == node->finish() ? hi : &node->key(i))
2995 Возвращает count
```

<a id="sym-2065763"></a>

## absl::container_internal::btree_access::erase_if

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree.h, строка 3000 · function

```
BtreeContainer::size_type absl::container_internal::btree_access::erase_if(BtreeContainer & container,Pred pred)
```

AST · строки 3000–3037

```
3002 Объявляет — const auto initial_size = container.size();
3003 Объявляет — auto &tree = container.tree_;
3004 Объявляет — auto *alloc = tree.mutable_allocator();
3005 Цикл — for (auto it = container.begin(); it != container.end();)
3006   Если (!pred(*it))
3007     Операция — ++it
3008     Переходит к следующей итерации — continue;
3010   Объявляет — auto *node = it.node_;
3011   Если (node->is_internal())
3013     Записывает в it значение container.erase(it)
3014     Переходит к следующей итерации — continue;
3020   Объявляет — int to_pos = it.position_;
3021   Вызывает node->value_destroy(it.position_, alloc)
3022   Цикл с условием — while (++it.position_ < node->finish())
3023     Вызывает it.update_generation()
3024     Если (pred(*it))
3025       Вызывает node->value_destroy(it.position_, alloc)
3026     Иначе
3027       Вызывает node->transfer(node->slot(to_pos++), node->slot(it.position_), alloc)
3030   Объявляет — const int num_deleted = node->finish() - to_pos;
3031   Обновляет tree.size_ операцией -= с num_deleted
3032   Вызывает node->set_finish(to_pos)
3033   Записывает в it.position_ значение to_pos
3034   Записывает в it значение tree.rebalance_after_delete(it)
3036 Возвращает initial_size - container.size()
```

<a id="sym-2065764"></a>

## absl::container_internal::btree_container::btree_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 74 · function

```
absl::container_internal::btree_container::btree_container()
```

AST · строки 74–74

```
74 Инициализирует — : tree_(key_compare(), allocator_type())
74 Пустое тело функции.
```

<a id="sym-2065765"></a>

## absl::container_internal::btree_container::btree_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 75 · function

```
absl::container_internal::btree_container::btree_container(const key_compare & comp,const allocator_type & alloc=allocator_type ())
```

AST · строки 75–77

```
77 Инициализирует — : tree_(comp, alloc)
77 Пустое тело функции.
```

<a id="sym-2065766"></a>

## absl::container_internal::btree_container::btree_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 78 · function

```
absl::container_internal::btree_container::btree_container(const allocator_type & alloc)
```

AST · строки 78–79

```
79 Инициализирует — : tree_(key_compare(), alloc)
79 Пустое тело функции.
```

<a id="sym-2065767"></a>

## absl::container_internal::btree_container::btree_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 81 · function

```
absl::container_internal::btree_container::btree_container(const btree_container & other)
```

AST · строки 81–84

```
82 Инициализирует — : btree_container(other, absl::allocator_traits<allocator_type>:: select_on_container_copy_construction( other.get_allocator()))
84 Пустое тело функции.
```

<a id="sym-2065768"></a>

## absl::container_internal::btree_container::btree_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 85 · function

```
absl::container_internal::btree_container::btree_container(const btree_container & other,const allocator_type & alloc)
```

AST · строки 85–86

```
86 Инициализирует — : tree_(other.tree_, alloc)
86 Пустое тело функции.
```

<a id="sym-2065769"></a>

## absl::container_internal::btree_container::btree_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 88 · prototype

```
absl::container_internal::btree_container::btree_container(btree_container && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065770"></a>

## absl::container_internal::btree_container::btree_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 90 · function

```
absl::container_internal::btree_container::btree_container(btree_container && other,const allocator_type & alloc)
```

AST · строки 90–91

```
91 Инициализирует — : tree_(std::move(other.tree_), alloc)
91 Пустое тело функции.
```

<a id="sym-2065771"></a>

## absl::container_internal::btree_container::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 93 · prototype

```
btree_container & absl::container_internal::btree_container::operator =(const btree_container & other)
```

Явное объявление · строки 93–93

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2065772"></a>

## absl::container_internal::btree_container::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 94 · prototype

```
btree_container & absl::container_internal::btree_container::operator =(btree_container && other)
```

Явное объявление · строки 94–94

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2065773"></a>

## absl::container_internal::btree_container::begin

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 98 · function

```
iterator absl::container_internal::btree_container::begin()
```

Возвращает результат tree_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 98–98

```
98 Возвращает tree_.begin()
```

<a id="sym-2065774"></a>

## absl::container_internal::btree_container::begin

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 99 · function

```
const_iterator absl::container_internal::btree_container::begin() const
```

Возвращает результат tree_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99–101

```
100 Возвращает tree_.begin()
```

<a id="sym-2065775"></a>

## absl::container_internal::btree_container::cbegin

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 102 · function

```
const_iterator absl::container_internal::btree_container::cbegin() const
```

Возвращает результат tree_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 102–104

```
103 Возвращает tree_.begin()
```

<a id="sym-2065776"></a>

## absl::container_internal::btree_container::end

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 105 · function

```
iterator absl::container_internal::btree_container::end()
```

Возвращает результат tree_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 105–105

```
105 Возвращает tree_.end()
```

<a id="sym-2065777"></a>

## absl::container_internal::btree_container::end

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 106 · function

```
const_iterator absl::container_internal::btree_container::end() const
```

Возвращает результат tree_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 106–108

```
107 Возвращает tree_.end()
```

<a id="sym-2065778"></a>

## absl::container_internal::btree_container::cend

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 109 · function

```
const_iterator absl::container_internal::btree_container::cend() const
```

Возвращает результат tree_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 109–111

```
110 Возвращает tree_.end()
```

<a id="sym-2065779"></a>

## absl::container_internal::btree_container::rbegin

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 112 · function

```
reverse_iterator absl::container_internal::btree_container::rbegin()
```

Возвращает результат tree_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 112–114

```
113 Возвращает tree_.rbegin()
```

<a id="sym-2065780"></a>

## absl::container_internal::btree_container::rbegin

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 115 · function

```
const_reverse_iterator absl::container_internal::btree_container::rbegin() const
```

Возвращает результат tree_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 115–117

```
116 Возвращает tree_.rbegin()
```

<a id="sym-2065781"></a>

## absl::container_internal::btree_container::crbegin

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 118 · function

```
const_reverse_iterator absl::container_internal::btree_container::crbegin() const
```

Возвращает результат tree_.rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 118–120

```
119 Возвращает tree_.rbegin()
```

<a id="sym-2065782"></a>

## absl::container_internal::btree_container::rend

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 121 · function

```
reverse_iterator absl::container_internal::btree_container::rend()
```

Возвращает результат tree_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 121–121

```
121 Возвращает tree_.rend()
```

<a id="sym-2065783"></a>

## absl::container_internal::btree_container::rend

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 122 · function

```
const_reverse_iterator absl::container_internal::btree_container::rend() const
```

Возвращает результат tree_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 122–124

```
123 Возвращает tree_.rend()
```

<a id="sym-2065784"></a>

## absl::container_internal::btree_container::crend

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 125 · function

```
const_reverse_iterator absl::container_internal::btree_container::crend() const
```

Возвращает результат tree_.rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 125–127

```
126 Возвращает tree_.rend()
```

<a id="sym-2065785"></a>

## absl::container_internal::btree_container::count

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 131 · function

```
size_type absl::container_internal::btree_container::count(const key_arg<K> & key) const
```

AST · строки 131–134

```
132 Объявляет — auto equal_range = this->equal_range(key);
133 Возвращает equal_range.second - equal_range.first
```

<a id="sym-2065786"></a>

## absl::container_internal::btree_container::find

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 136 · function

```
iterator absl::container_internal::btree_container::find(const key_arg<K> & key)
```

Возвращает результат tree_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 136–138

```
137 Возвращает tree_.find(key)
```

<a id="sym-2065787"></a>

## absl::container_internal::btree_container::find

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 140 · function

```
const_iterator absl::container_internal::btree_container::find(const key_arg<K> & key) const
```

Возвращает результат tree_.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает tree_.find(key)
```

<a id="sym-2065788"></a>

## absl::container_internal::btree_container::contains

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 145 · function

```
bool absl::container_internal::btree_container::contains(const key_arg<K> & key) const
```

AST · строки 145–147

```
146 Возвращает find(key) != end()
```

<a id="sym-2065789"></a>

## absl::container_internal::btree_container::lower_bound

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 149 · function

```
iterator absl::container_internal::btree_container::lower_bound(const key_arg<K> & key)
```

Возвращает результат tree_.lower_bound с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–151

```
150 Возвращает tree_.lower_bound(key)
```

<a id="sym-2065790"></a>

## absl::container_internal::btree_container::lower_bound

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 153 · function

```
const_iterator absl::container_internal::btree_container::lower_bound(const key_arg<K> & key) const
```

Возвращает результат tree_.lower_bound с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает tree_.lower_bound(key)
```

<a id="sym-2065791"></a>

## absl::container_internal::btree_container::upper_bound

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 158 · function

```
iterator absl::container_internal::btree_container::upper_bound(const key_arg<K> & key)
```

Возвращает результат tree_.upper_bound с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–160

```
159 Возвращает tree_.upper_bound(key)
```

<a id="sym-2065792"></a>

## absl::container_internal::btree_container::upper_bound

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 162 · function

```
const_iterator absl::container_internal::btree_container::upper_bound(const key_arg<K> & key) const
```

Возвращает результат tree_.upper_bound с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает tree_.upper_bound(key)
```

<a id="sym-2065793"></a>

## absl::container_internal::btree_container::equal_range

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 167 · function

```
std::pair<iterator,iterator> absl::container_internal::btree_container::equal_range(const key_arg<K> & key)
```

Возвращает результат tree_.equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает tree_.equal_range(key)
```

<a id="sym-2065794"></a>

## absl::container_internal::btree_container::equal_range

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 172 · function

```
std::pair<const_iterator,const_iterator> absl::container_internal::btree_container::equal_range(const key_arg<K> & key) const
```

Возвращает результат tree_.equal_range с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает tree_.equal_range(key)
```

<a id="sym-2065795"></a>

## absl::container_internal::btree_container::erase

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 183 · function

```
iterator absl::container_internal::btree_container::erase(const_iterator iter)
```

Границы Ctags · строки 183–185

```
184 Возвращает tree_.erase(iterator(iter))
```

<a id="sym-2065796"></a>

## absl::container_internal::btree_container::erase

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 186 · function

```
iterator absl::container_internal::btree_container::erase(iterator iter)
```

Возвращает результат tree_.erase с аргументами iter. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 186–188

```
187 Возвращает tree_.erase(iter)
```

<a id="sym-2065797"></a>

## absl::container_internal::btree_container::erase

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 189 · function

```
iterator absl::container_internal::btree_container::erase(const_iterator first,const_iterator last)
```

AST · строки 189–192

```
191 Возвращает tree_.erase_range(iterator(first), iterator(last)).second
```

<a id="sym-2065798"></a>

## absl::container_internal::btree_container::erase

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 194 · function

```
size_type absl::container_internal::btree_container::erase(const key_arg<K> & key)
```

AST · строки 194–197

```
195 Объявляет — auto equal_range = this->equal_range(key);
196 Возвращает tree_.erase_range(equal_range.first, equal_range.second).first
```

<a id="sym-2065799"></a>

## absl::container_internal::btree_container::extract_and_get_next

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 200 · function

```
extract_and_get_next_return_type absl::container_internal::btree_container::extract_and_get_next(const_iterator position)
```

AST · строки 200–208

```
205 Возвращает {CommonAccess::Construct<node_type>(get_allocator(), iterator(position).slot()), erase(position)}
```

<a id="sym-2065800"></a>

## absl::container_internal::btree_container::extract

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 209 · function

```
node_type absl::container_internal::btree_container::extract(iterator position)
```

AST · строки 209–216

```
212 Объявляет — auto node = CommonAccess::Construct<node_type>(get_allocator(), position.slot());
214 Вызывает erase(position)
215 Возвращает node
```

<a id="sym-2065801"></a>

## absl::container_internal::btree_container::extract

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 217 · function

```
node_type absl::container_internal::btree_container::extract(const_iterator position)
```

AST · строки 217–219

```
218 Возвращает extract(iterator(position))
```

<a id="sym-2065802"></a>

## absl::container_internal::btree_container::clear

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 222 · function

```
ABSL_ATTRIBUTE_REINITIALIZES void absl::container_internal::btree_container::clear()
```

Передаёт управление tree_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 222–222

```
222 Вызывает tree_.clear()
```

<a id="sym-2065803"></a>

## absl::container_internal::btree_container::swap

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 223 · function

```
void absl::container_internal::btree_container::swap(btree_container & other)
```

Передаёт управление tree_.swap с аргументами other.tree_. Сам вызов записан как отдельная инструкция.

AST · строки 223–223

```
223 Вызывает tree_.swap(other.tree_)
```

<a id="sym-2065804"></a>

## absl::container_internal::btree_container::verify

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 224 · function

```
void absl::container_internal::btree_container::verify() const
```

Передаёт управление tree_.verify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 224–224

```
224 Вызывает tree_.verify()
```

<a id="sym-2065805"></a>

## absl::container_internal::btree_container::size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 227 · function

```
size_type absl::container_internal::btree_container::size() const
```

Возвращает результат tree_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает tree_.size()
```

<a id="sym-2065806"></a>

## absl::container_internal::btree_container::max_size

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 228 · function

```
size_type absl::container_internal::btree_container::max_size() const
```

Возвращает результат tree_.max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает tree_.max_size()
```

<a id="sym-2065807"></a>

## absl::container_internal::btree_container::empty

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 229 · function

```
bool absl::container_internal::btree_container::empty() const
```

Возвращает результат tree_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает tree_.empty()
```

<a id="sym-2065808"></a>

## absl::container_internal::operator ==

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 231 · function

```
bool absl::container_internal::operator ==(const btree_container & x,const btree_container & y)
```

AST · строки 231–234

```
232 Если (x.size() != y.size())
232   Возвращает false
233 Возвращает std::equal(x.begin(), x.end(), y.begin())
```

<a id="sym-2065809"></a>

## absl::container_internal::operator !=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 236 · function

```
bool absl::container_internal::operator !=(const btree_container & x,const btree_container & y)
```

AST · строки 236–238

```
237 Возвращает !(x == y)
```

<a id="sym-2065810"></a>

## absl::container_internal::operator <

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 240 · function

```
bool absl::container_internal::operator <(const btree_container & x,const btree_container & y)
```

AST · строки 240–242

```
241 Возвращает std::lexicographical_compare(x.begin(), x.end(), y.begin(), y.end())
```

<a id="sym-2065811"></a>

## absl::container_internal::operator >

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 244 · function

```
bool absl::container_internal::operator >(const btree_container & x,const btree_container & y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 244–246

```
245 Возвращает y < x
```

<a id="sym-2065812"></a>

## absl::container_internal::operator <=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 248 · function

```
bool absl::container_internal::operator <=(const btree_container & x,const btree_container & y)
```

AST · строки 248–250

```
249 Возвращает !(y < x)
```

<a id="sym-2065813"></a>

## absl::container_internal::operator >=

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 252 · function

```
bool absl::container_internal::operator >=(const btree_container & x,const btree_container & y)
```

AST · строки 252–254

```
253 Возвращает !(x < y)
```

<a id="sym-2065814"></a>

## absl::container_internal::btree_container::get_allocator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 257 · function

```
allocator_type absl::container_internal::btree_container::get_allocator() const
```

Возвращает результат tree_.get_allocator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает tree_.get_allocator()
```

<a id="sym-2065815"></a>

## absl::container_internal::btree_container::key_comp

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 260 · function

```
key_compare absl::container_internal::btree_container::key_comp() const
```

AST · строки 260–260

```
260 Возвращает key_compare(tree_.key_comp())
```

<a id="sym-2065816"></a>

## absl::container_internal::btree_container::value_comp

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 261 · function

```
value_compare absl::container_internal::btree_container::value_comp() const
```

Возвращает результат tree_.value_comp без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–261

```
261 Возвращает tree_.value_comp()
```

<a id="sym-2065817"></a>

## absl::container_internal::AbslHashValue

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 265 · function

```
State absl::container_internal::AbslHashValue(State h,const btree_container & b)
```

AST · строки 265–270

```
266 Перебор — for (const auto &v : b)
267   Записывает в h значение State::combine(std::move(h), v)
269 Возвращает State::combine(std::move(h), b.size())
```

<a id="sym-2065818"></a>

## absl::container_internal::btree_set_container::btree_set_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 303 · function

```
absl::container_internal::btree_set_container::btree_set_container()
```

AST · строки 303–303

```
303 Пустое тело функции.
```

<a id="sym-2065819"></a>

## absl::container_internal::btree_set_container::btree_set_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 307 · function

```
absl::container_internal::btree_set_container::btree_set_container(InputIterator b,InputIterator e,const key_compare & comp=key_compare (),const allocator_type & alloc=allocator_type ())
```

AST · строки 307–312

```
310 Инициализирует — : super_type(comp, alloc)
311 Вызывает insert(b, e)
```

<a id="sym-2065820"></a>

## absl::container_internal::btree_set_container::btree_set_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 314 · function

```
absl::container_internal::btree_set_container::btree_set_container(InputIterator b,InputIterator e,const allocator_type & alloc)
```

AST · строки 314–316

```
316 Инициализирует — : btree_set_container(b, e, key_compare(), alloc)
316 Пустое тело функции.
```

<a id="sym-2065821"></a>

## absl::container_internal::btree_set_container::btree_set_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 319 · function

```
absl::container_internal::btree_set_container::btree_set_container(std::initializer_list<init_type> init,const key_compare & comp=key_compare (),const allocator_type & alloc=allocator_type ())
```

AST · строки 319–322

```
322 Инициализирует — : btree_set_container(init.begin(), init.end(), comp, alloc)
322 Пустое тело функции.
```

<a id="sym-2065822"></a>

## absl::container_internal::btree_set_container::btree_set_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 323 · function

```
absl::container_internal::btree_set_container::btree_set_container(std::initializer_list<init_type> init,const allocator_type & alloc)
```

AST · строки 323–325

```
325 Инициализирует — : btree_set_container(init.begin(), init.end(), alloc)
325 Пустое тело функции.
```

<a id="sym-2065823"></a>

## absl::container_internal::btree_set_container::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 328 · function

```
std::pair<iterator,bool> absl::container_internal::btree_set_container::insert(const value_type & v)
```

Границы Ctags · строки 328–331

```
330 Возвращает this->tree_.insert_unique(params_type::key(v), v)
```

<a id="sym-2065824"></a>

## absl::container_internal::btree_set_container::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 332 · function

```
std::pair<iterator,bool> absl::container_internal::btree_set_container::insert(value_type && v)
```

Границы Ctags · строки 332–335

```
334 Возвращает this->tree_.insert_unique(params_type::key(v), std::move(v))
```

<a id="sym-2065825"></a>

## absl::container_internal::btree_set_container::emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 337 · function

```
std::pair<iterator,bool> absl::container_internal::btree_set_container::emplace(Args &&...args)
```

Границы Ctags · строки 337–344

```
340 Объявляет — auto node = CommonAccess::Construct<node_type>(this->get_allocator(), std::forward<Args>(args)...);
342 Объявляет — auto *slot = CommonAccess::GetSlot(node);
343 Возвращает this->tree_.insert_unique(params_type::key(slot), slot)
```

<a id="sym-2065826"></a>

## absl::container_internal::btree_set_container::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 345 · function

```
iterator absl::container_internal::btree_set_container::insert(const_iterator hint,const value_type & v)
```

AST · строки 345–350

```
347 Возвращает this->tree_ .insert_hint_unique(iterator(hint), params_type::key(v), v) .first
```

<a id="sym-2065827"></a>

## absl::container_internal::btree_set_container::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 351 · function

```
iterator absl::container_internal::btree_set_container::insert(const_iterator hint,value_type && v)
```

AST · строки 351–356

```
353 Возвращает this->tree_ .insert_hint_unique(iterator(hint), params_type::key(v), std::move(v)) .first
```

<a id="sym-2065828"></a>

## absl::container_internal::btree_set_container::emplace_hint

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 358 · function

```
iterator absl::container_internal::btree_set_container::emplace_hint(const_iterator hint,Args &&...args)
```

AST · строки 358–367

```
361 Объявляет — auto node = CommonAccess::Construct<node_type>(this->get_allocator(), std::forward<Args>(args)...);
363 Объявляет — auto *slot = CommonAccess::GetSlot(node);
364 Возвращает this->tree_ .insert_hint_unique(iterator(hint), params_type::key(slot), slot) .first
```

<a id="sym-2065829"></a>

## absl::container_internal::btree_set_container::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 369 · function

```
void absl::container_internal::btree_set_container::insert(InputIterator b,InputIterator e)
```

Передаёт управление this->tree_.insert_iterator_unique с аргументами b, e, 0. Сам вызов записан как отдельная инструкция.

AST · строки 369–371

```
370 Вызывает this->tree_.insert_iterator_unique(b, e, 0)
```

<a id="sym-2065830"></a>

## absl::container_internal::btree_set_container::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 372 · function

```
void absl::container_internal::btree_set_container::insert(std::initializer_list<init_type> init)
```

AST · строки 372–374

```
373 Вызывает this->tree_.insert_iterator_unique(init.begin(), init.end(), 0)
```

<a id="sym-2065831"></a>

## absl::container_internal::btree_set_container::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 375 · function

```
insert_return_type absl::container_internal::btree_set_container::insert(node_type && node)
```

Границы Ctags · строки 375–386

```
376 Если (!node)
376   Возвращает {this->end(), false, node_type()}
377 Объявляет — std::pair<iterator, bool> res = this->tree_.insert_unique(params_type::key(CommonAccess::GetSlot(node)), CommonAccess::GetSlot(node));
380 Если (res.second)
381   Вызывает CommonAccess::Destroy(&node)
382   Возвращает {res.first, true, node_type()}
383 Иначе
384   Возвращает {res.first, false, std::move(node)}
```

<a id="sym-2065832"></a>

## absl::container_internal::btree_set_container::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 387 · function

```
iterator absl::container_internal::btree_set_container::insert(const_iterator hint,node_type && node)
```

AST · строки 387–395

```
389 Если (!node)
389   Возвращает this->end()
390 Объявляет — std::pair<iterator, bool> res = this->tree_.insert_hint_unique( iterator(hint), params_type::key(CommonAccess::GetSlot(node)), CommonAccess::GetSlot(node));
393 Если (res.second)
393   Вызывает CommonAccess::Destroy(&node)
394 Возвращает res.first
```

<a id="sym-2065833"></a>

## absl::container_internal::btree_set_container::extract

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 399 · function

```
node_type absl::container_internal::btree_set_container::extract(const key_arg<K> & key)
```

AST · строки 399–404

```
400 Объявляет — const std::pair<iterator, bool> lower_and_equal = this->tree_.lower_bound_equal(key);
402 Возвращает lower_and_equal.second ? extract(lower_and_equal.first) : node_type()
```

<a id="sym-2065834"></a>

## absl::container_internal::btree_set_container::merge

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 419 · function

```
void absl::container_internal::btree_set_container::merge(btree_container<T> & src)
```

AST · строки 419–427

```
420 Цикл — for (auto src_it = src.begin(); src_it != src.end();)
421   Если (insert(std::move(params_type::element(src_it.slot()))).second)
422     Записывает в src_it значение src.erase(src_it)
423   Иначе
424     Операция — ++src_it
```

<a id="sym-2065835"></a>

## absl::container_internal::btree_set_container::merge

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 438 · function

```
void absl::container_internal::btree_set_container::merge(btree_container<T> && src)
```

Передаёт управление merge с аргументами src. Сам вызов записан как отдельная инструкция.

AST · строки 438–440

```
439 Вызывает merge(src)
```

<a id="sym-2065836"></a>

## absl::container_internal::btree_map_container::btree_map_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 465 · function

```
absl::container_internal::btree_map_container::btree_map_container()
```

AST · строки 465–465

```
465 Пустое тело функции.
```

<a id="sym-2065837"></a>

## absl::container_internal::btree_map_container::insert_or_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 471 · function

```
std::pair<iterator,bool> absl::container_internal::btree_map_container::insert_or_assign(const key_arg<K> & k,const M & obj)
```

Возвращает результат insert_or_assign_impl с аргументами k, obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–474

```
473 Возвращает insert_or_assign_impl(k, obj)
```

<a id="sym-2065838"></a>

## absl::container_internal::btree_map_container::insert_or_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 476 · function

```
std::pair<iterator,bool> absl::container_internal::btree_map_container::insert_or_assign(key_arg<K> && k,const M & obj)
```

AST · строки 476–479

```
478 Возвращает insert_or_assign_impl(std::forward<K>(k), obj)
```

<a id="sym-2065839"></a>

## absl::container_internal::btree_map_container::insert_or_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 481 · function

```
std::pair<iterator,bool> absl::container_internal::btree_map_container::insert_or_assign(const key_arg<K> & k,M && obj)
```

AST · строки 481–484

```
483 Возвращает insert_or_assign_impl(k, std::forward<M>(obj))
```

<a id="sym-2065840"></a>

## absl::container_internal::btree_map_container::insert_or_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 486 · function

```
std::pair<iterator,bool> absl::container_internal::btree_map_container::insert_or_assign(key_arg<K> && k,M && obj)
```

AST · строки 486–489

```
488 Возвращает insert_or_assign_impl(std::forward<K>(k), std::forward<M>(obj))
```

<a id="sym-2065841"></a>

## absl::container_internal::btree_map_container::insert_or_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 491 · function

```
iterator absl::container_internal::btree_map_container::insert_or_assign(const_iterator hint,const key_arg<K> & k,const M & obj)
```

Возвращает результат insert_or_assign_hint_impl с аргументами hint, k, obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 491–494

```
493 Возвращает insert_or_assign_hint_impl(hint, k, obj)
```

<a id="sym-2065842"></a>

## absl::container_internal::btree_map_container::insert_or_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 496 · function

```
iterator absl::container_internal::btree_map_container::insert_or_assign(const_iterator hint,key_arg<K> && k,const M & obj)
```

AST · строки 496–499

```
498 Возвращает insert_or_assign_hint_impl(hint, std::forward<K>(k), obj)
```

<a id="sym-2065843"></a>

## absl::container_internal::btree_map_container::insert_or_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 501 · function

```
iterator absl::container_internal::btree_map_container::insert_or_assign(const_iterator hint,const key_arg<K> & k,M && obj)
```

AST · строки 501–504

```
503 Возвращает insert_or_assign_hint_impl(hint, k, std::forward<M>(obj))
```

<a id="sym-2065844"></a>

## absl::container_internal::btree_map_container::insert_or_assign

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 506 · function

```
iterator absl::container_internal::btree_map_container::insert_or_assign(const_iterator hint,key_arg<K> && k,M && obj)
```

AST · строки 506–510

```
508 Возвращает insert_or_assign_hint_impl(hint, std::forward<K>(k), std::forward<M>(obj))
```

<a id="sym-2065845"></a>

## absl::container_internal::btree_map_container::try_emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 515 · function

```
std::pair<iterator,bool> absl::container_internal::btree_map_container::try_emplace(const key_arg<K> & k,Args &&...args)
```

AST · строки 515–518

```
517 Возвращает try_emplace_impl(k, std::forward<Args>(args)...)
```

<a id="sym-2065846"></a>

## absl::container_internal::btree_map_container::try_emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 522 · function

```
std::pair<iterator,bool> absl::container_internal::btree_map_container::try_emplace(key_arg<K> && k,Args &&...args)
```

AST · строки 522–525

```
524 Возвращает try_emplace_impl(std::forward<K>(k), std::forward<Args>(args)...)
```

<a id="sym-2065847"></a>

## absl::container_internal::btree_map_container::try_emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 527 · function

```
iterator absl::container_internal::btree_map_container::try_emplace(const_iterator hint,const key_arg<K> & k,Args &&...args)
```

AST · строки 527–530

```
529 Возвращает try_emplace_hint_impl(hint, k, std::forward<Args>(args)...)
```

<a id="sym-2065848"></a>

## absl::container_internal::btree_map_container::try_emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 532 · function

```
iterator absl::container_internal::btree_map_container::try_emplace(const_iterator hint,key_arg<K> && k,Args &&...args)
```

AST · строки 532–536

```
534 Возвращает try_emplace_hint_impl(hint, std::forward<K>(k), std::forward<Args>(args)...)
```

<a id="sym-2065849"></a>

## absl::container_internal::btree_map_container::operator []

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 539 · function

```
mapped_type & absl::container_internal::btree_map_container::operator [](const key_arg<K> & k)
```

Границы Ctags · строки 539–541

```
540 Возвращает try_emplace(k).first->second
```

<a id="sym-2065850"></a>

## absl::container_internal::btree_map_container::operator []

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 543 · function

```
mapped_type & absl::container_internal::btree_map_container::operator [](key_arg<K> && k)
```

Границы Ctags · строки 543–545

```
544 Возвращает try_emplace(std::forward<K>(k)).first->second
```

<a id="sym-2065851"></a>

## absl::container_internal::btree_map_container::at

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 548 · function

```
mapped_type & absl::container_internal::btree_map_container::at(const key_arg<K> & key)
```

Границы Ctags · строки 548–553

```
549 Объявляет — auto it = this->find(key);
550 Если (it == this->end())
551   Вызывает base_internal::ThrowStdOutOfRange("absl::btree_map::at")
552 Возвращает it->second
```

<a id="sym-2065852"></a>

## absl::container_internal::btree_map_container::at

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 555 · function

```
const mapped_type & absl::container_internal::btree_map_container::at(const key_arg<K> & key) const
```

Границы Ctags · строки 555–561

```
557 Объявляет — auto it = this->find(key);
558 Если (it == this->end())
559   Вызывает base_internal::ThrowStdOutOfRange("absl::btree_map::at")
560 Возвращает it->second
```

<a id="sym-2065853"></a>

## absl::container_internal::btree_map_container::insert_or_assign_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 568 · function

```
std::pair<iterator,bool> absl::container_internal::btree_map_container::insert_or_assign_impl(K && k,M && obj)
```

AST · строки 568–573

```
569 Объявляет — const std::pair<iterator, bool> ret = this->tree_.insert_unique(k, std::forward<K>(k), std::forward<M>(obj));
571 Если (!ret.second)
571   Записывает в ret.first->second значение std::forward<M>(obj)
572 Возвращает ret
```

<a id="sym-2065854"></a>

## absl::container_internal::btree_map_container::insert_or_assign_hint_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 575 · function

```
iterator absl::container_internal::btree_map_container::insert_or_assign_hint_impl(const_iterator hint,K && k,M && obj)
```

AST · строки 575–580

```
576 Объявляет — const std::pair<iterator, bool> ret = this->tree_.insert_hint_unique( iterator(hint), k, std::forward<K>(k), std::forward<M>(obj));
578 Если (!ret.second)
578   Записывает в ret.first->second значение std::forward<M>(obj)
579 Возвращает ret.first
```

<a id="sym-2065855"></a>

## absl::container_internal::btree_map_container::try_emplace_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 583 · function

```
std::pair<iterator,bool> absl::container_internal::btree_map_container::try_emplace_impl(K && k,Args &&...args)
```

AST · строки 583–587

```
584 Возвращает this->tree_.insert_unique( k, std::piecewise_construct, std::forward_as_tuple(std::forward<K>(k)), std::forward_as_tuple(std::forward<Args>(args)...))
```

<a id="sym-2065856"></a>

## absl::container_internal::btree_map_container::try_emplace_hint_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 589 · function

```
iterator absl::container_internal::btree_map_container::try_emplace_hint_impl(const_iterator hint,K && k,Args &&...args)
```

AST · строки 589–595

```
590 Возвращает this->tree_ .insert_hint_unique(iterator(hint), k, std::piecewise_construct, std::forward_as_tuple(std::forward<K>(k)), std::forward_as_tuple(std::forward<Args>(args)...)) .first
```

<a id="sym-2065857"></a>

## absl::container_internal::btree_multiset_container::btree_multiset_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 622 · function

```
absl::container_internal::btree_multiset_container::btree_multiset_container()
```

AST · строки 622–622

```
622 Пустое тело функции.
```

<a id="sym-2065858"></a>

## absl::container_internal::btree_multiset_container::btree_multiset_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 626 · function

```
absl::container_internal::btree_multiset_container::btree_multiset_container(InputIterator b,InputIterator e,const key_compare & comp=key_compare (),const allocator_type & alloc=allocator_type ())
```

AST · строки 626–631

```
629 Инициализирует — : super_type(comp, alloc)
630 Вызывает insert(b, e)
```

<a id="sym-2065859"></a>

## absl::container_internal::btree_multiset_container::btree_multiset_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 633 · function

```
absl::container_internal::btree_multiset_container::btree_multiset_container(InputIterator b,InputIterator e,const allocator_type & alloc)
```

AST · строки 633–635

```
635 Инициализирует — : btree_multiset_container(b, e, key_compare(), alloc)
635 Пустое тело функции.
```

<a id="sym-2065860"></a>

## absl::container_internal::btree_multiset_container::btree_multiset_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 638 · function

```
absl::container_internal::btree_multiset_container::btree_multiset_container(std::initializer_list<init_type> init,const key_compare & comp=key_compare (),const allocator_type & alloc=allocator_type ())
```

AST · строки 638–641

```
641 Инициализирует — : btree_multiset_container(init.begin(), init.end(), comp, alloc)
641 Пустое тело функции.
```

<a id="sym-2065861"></a>

## absl::container_internal::btree_multiset_container::btree_multiset_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 642 · function

```
absl::container_internal::btree_multiset_container::btree_multiset_container(std::initializer_list<init_type> init,const allocator_type & alloc)
```

AST · строки 642–644

```
644 Инициализирует — : btree_multiset_container(init.begin(), init.end(), alloc)
644 Пустое тело функции.
```

<a id="sym-2065862"></a>

## absl::container_internal::btree_multiset_container::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 647 · function

```
iterator absl::container_internal::btree_multiset_container::insert(const value_type & v)
```

Возвращает результат this->tree_.insert_multi с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 647–649

```
648 Возвращает this->tree_.insert_multi(v)
```

<a id="sym-2065863"></a>

## absl::container_internal::btree_multiset_container::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 650 · function

```
iterator absl::container_internal::btree_multiset_container::insert(value_type && v)
```

Границы Ctags · строки 650–652

```
651 Возвращает this->tree_.insert_multi(std::move(v))
```

<a id="sym-2065864"></a>

## absl::container_internal::btree_multiset_container::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 653 · function

```
iterator absl::container_internal::btree_multiset_container::insert(const_iterator hint,const value_type & v)
```

AST · строки 653–656

```
655 Возвращает this->tree_.insert_hint_multi(iterator(hint), v)
```

<a id="sym-2065865"></a>

## absl::container_internal::btree_multiset_container::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 657 · function

```
iterator absl::container_internal::btree_multiset_container::insert(const_iterator hint,value_type && v)
```

AST · строки 657–660

```
659 Возвращает this->tree_.insert_hint_multi(iterator(hint), std::move(v))
```

<a id="sym-2065866"></a>

## absl::container_internal::btree_multiset_container::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 662 · function

```
void absl::container_internal::btree_multiset_container::insert(InputIterator b,InputIterator e)
```

Передаёт управление this->tree_.insert_iterator_multi с аргументами b, e. Сам вызов записан как отдельная инструкция.

AST · строки 662–664

```
663 Вызывает this->tree_.insert_iterator_multi(b, e)
```

<a id="sym-2065867"></a>

## absl::container_internal::btree_multiset_container::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 665 · function

```
void absl::container_internal::btree_multiset_container::insert(std::initializer_list<init_type> init)
```

AST · строки 665–667

```
666 Вызывает this->tree_.insert_iterator_multi(init.begin(), init.end())
```

<a id="sym-2065868"></a>

## absl::container_internal::btree_multiset_container::emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 669 · function

```
iterator absl::container_internal::btree_multiset_container::emplace(Args &&...args)
```

Границы Ctags · строки 669–674

```
671 Объявляет — auto node = CommonAccess::Construct<node_type>(this->get_allocator(), std::forward<Args>(args)...);
673 Возвращает this->tree_.insert_multi(CommonAccess::GetSlot(node))
```

<a id="sym-2065869"></a>

## absl::container_internal::btree_multiset_container::emplace_hint

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 676 · function

```
iterator absl::container_internal::btree_multiset_container::emplace_hint(const_iterator hint,Args &&...args)
```

AST · строки 676–683

```
679 Объявляет — auto node = CommonAccess::Construct<node_type>(this->get_allocator(), std::forward<Args>(args)...);
681 Возвращает this->tree_.insert_hint_multi(iterator(hint), CommonAccess::GetSlot(node))
```

<a id="sym-2065870"></a>

## absl::container_internal::btree_multiset_container::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 684 · function

```
iterator absl::container_internal::btree_multiset_container::insert(node_type && node)
```

Границы Ctags · строки 684–691

```
685 Если (!node)
685   Возвращает this->end()
686 Объявляет — iterator res = this->tree_.insert_multi(params_type::key(CommonAccess::GetSlot(node)), CommonAccess::GetSlot(node));
689 Вызывает CommonAccess::Destroy(&node)
690 Возвращает res
```

<a id="sym-2065871"></a>

## absl::container_internal::btree_multiset_container::insert

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 692 · function

```
iterator absl::container_internal::btree_multiset_container::insert(const_iterator hint,node_type && node)
```

AST · строки 692–700

```
694 Если (!node)
694   Возвращает this->end()
695 Объявляет — iterator res = this->tree_.insert_hint_multi( iterator(hint), std::move(params_type::element(CommonAccess::GetSlot(node))));
698 Вызывает CommonAccess::Destroy(&node)
699 Возвращает res
```

<a id="sym-2065872"></a>

## absl::container_internal::btree_multiset_container::extract

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 704 · function

```
node_type absl::container_internal::btree_multiset_container::extract(const key_arg<K> & key)
```

AST · строки 704–709

```
705 Объявляет — const std::pair<iterator, bool> lower_and_equal = this->tree_.lower_bound_equal(key);
707 Возвращает lower_and_equal.second ? extract(lower_and_equal.first) : node_type()
```

<a id="sym-2065873"></a>

## absl::container_internal::btree_multiset_container::merge

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 723 · function

```
void absl::container_internal::btree_multiset_container::merge(btree_container<T> & src)
```

AST · строки 723–728

```
724 Цикл — for (auto src_it = src.begin(), end = src.end(); src_it != end; ++src_it)
725   Вызывает insert(std::move(params_type::element(src_it.slot())))
727 Вызывает src.clear()
```

<a id="sym-2065874"></a>

## absl::container_internal::btree_multiset_container::merge

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 739 · function

```
void absl::container_internal::btree_multiset_container::merge(btree_container<T> && src)
```

Передаёт управление merge с аргументами src. Сам вызов записан как отдельная инструкция.

AST · строки 739–741

```
740 Вызывает merge(src)
```

<a id="sym-2065875"></a>

## absl::container_internal::btree_multimap_container::btree_multimap_container

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/btree_container.h, строка 756 · function

```
absl::container_internal::btree_multimap_container::btree_multimap_container()
```

AST · строки 756–756

```
756 Пустое тело функции.
```

<a id="sym-2065876"></a>

## absl::container_internal::node_handle_base::node_handle_base

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 59 · prototype

```
absl::container_internal::node_handle_base::node_handle_base()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2065877"></a>

## absl::container_internal::node_handle_base::node_handle_base

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 60 · function

```
absl::container_internal::node_handle_base::node_handle_base(node_handle_base && other)
```

AST · строки 60–62

```
61 Записывает в *this значение std::move(other)
```

<a id="sym-2065878"></a>

## absl::container_internal::node_handle_base::~node_handle_base

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 63 · function

```
absl::container_internal::node_handle_base::~node_handle_base()
```

Передаёт управление destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает destroy()
```

<a id="sym-2065879"></a>

## absl::container_internal::node_handle_base::operator =

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 64 · function

```
node_handle_base & absl::container_internal::node_handle_base::operator =(node_handle_base && other)
```

Границы Ctags · строки 64–72

```
65 Вызывает destroy()
66 Если (!other.empty())
67   Записывает в alloc_ значение other.alloc_
68   Вызывает PolicyTraits::transfer(alloc(), slot(), other.slot())
69   Вызывает other.reset()
71 Возвращает *this
```

<a id="sym-2065880"></a>

## absl::container_internal::node_handle_base::empty

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 74 · function

```
bool absl::container_internal::node_handle_base::empty() const
```

Возвращает результат применения оператора ! к alloc_.

AST · строки 74–74

```
74 Возвращает !alloc_
```

<a id="sym-2065881"></a>

## absl::container_internal::node_handle_base::operator bool

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 75 · function

```
absl::container_internal::node_handle_base::operator bool() const
```

Границы Ctags · строки 75–75

```
75 Возвращает !empty()
```

<a id="sym-2065882"></a>

## absl::container_internal::node_handle_base::get_allocator

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 76 · function

```
allocator_type absl::container_internal::node_handle_base::get_allocator() const
```

AST · строки 76–76

```
76 Возвращает *alloc_
```

<a id="sym-2065883"></a>

## absl::container_internal::node_handle_base::node_handle_base

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 82 · function

```
absl::container_internal::node_handle_base::node_handle_base(transfer_tag_t,const allocator_type & a,slot_type * s)
```

AST · строки 82–85

```
83 Инициализирует — : alloc_(a)
84 Вызывает PolicyTraits::transfer(alloc(), slot(), s)
```

<a id="sym-2065884"></a>

## absl::container_internal::node_handle_base::node_handle_base

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 89 · function

```
absl::container_internal::node_handle_base::node_handle_base(construct_tag_t,const allocator_type & a,Args &&...args)
```

AST · строки 89–92

```
90 Инициализирует — : alloc_(a)
91 Вызывает PolicyTraits::construct(alloc(), slot(), std::forward<Args>(args)...)
```

<a id="sym-2065885"></a>

## absl::container_internal::node_handle_base::destroy

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 94 · function

```
void absl::container_internal::node_handle_base::destroy()
```

AST · строки 94–99

```
95 Если (!empty())
96   Вызывает PolicyTraits::destroy(alloc(), slot())
97   Вызывает reset()
```

<a id="sym-2065886"></a>

## absl::container_internal::node_handle_base::reset

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 101 · function

```
void absl::container_internal::node_handle_base::reset()
```

AST · строки 101–104

```
102 Вызывает assert(alloc_.has_value())
103 Записывает в alloc_ значение absl::nullopt
```

<a id="sym-2065887"></a>

## absl::container_internal::node_handle_base::slot

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 106 · function

```
slot_type * absl::container_internal::node_handle_base::slot() const
```

AST · строки 106–109

```
107 Вызывает assert(!empty())
108 Возвращает reinterpret_cast<slot_type*>(std::addressof(slot_space_))
```

<a id="sym-2065888"></a>

## absl::container_internal::node_handle_base::alloc

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 110 · function

```
allocator_type * absl::container_internal::node_handle_base::alloc()
```

Возвращает результат std::addressof с аргументами *alloc_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–110

```
110 Возвращает std::addressof(*alloc_)
```

<a id="sym-2065889"></a>

## absl::container_internal::node_handle::node_handle

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 126 · function

```
absl::container_internal::node_handle::node_handle()
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-2065890"></a>

## absl::container_internal::node_handle::value

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 128 · function

```
value_type & absl::container_internal::node_handle::value() const
```

Границы Ctags · строки 128–128

```
128 Возвращает PolicyTraits::element(this->slot())
```

<a id="sym-2065891"></a>

## absl::container_internal::node_handle::node_handle

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 148 · function

```
absl::container_internal::node_handle::node_handle()
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-2065892"></a>

## absl::container_internal::node_handle::key

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 152 · function

```
decltype(PolicyTraits::mutable_key (std::declval<slot_type * > ())) absl::container_internal::node_handle::key() const
```

AST · строки 152–155

```
154 Возвращает PolicyTraits::mutable_key(this->slot())
```

<a id="sym-2065893"></a>

## absl::container_internal::node_handle::mapped

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 157 · function

```
mapped_type & absl::container_internal::node_handle::mapped() const
```

Границы Ctags · строки 157–159

```
158 Возвращает PolicyTraits::value(&PolicyTraits::element(this->slot()))
```

<a id="sym-2065894"></a>

## absl::container_internal::CommonAccess::GetSlot

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 170 · function

```
decltype(node.slot ()) absl::container_internal::CommonAccess::GetSlot(const Node & node)
```

Возвращает результат node.slot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–172

```
171 Возвращает node.slot()
```

<a id="sym-2065895"></a>

## absl::container_internal::CommonAccess::Destroy

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 175 · function

```
void absl::container_internal::CommonAccess::Destroy(Node * node)
```

Передаёт управление node->destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–177

```
176 Вызывает node->destroy()
```

<a id="sym-2065896"></a>

## absl::container_internal::CommonAccess::Reset

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 180 · function

```
void absl::container_internal::CommonAccess::Reset(Node * node)
```

Передаёт управление node->reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–182

```
181 Вызывает node->reset()
```

<a id="sym-2065897"></a>

## absl::container_internal::CommonAccess::Transfer

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 185 · function

```
T absl::container_internal::CommonAccess::Transfer(Args &&...args)
```

AST с фрагментами · строки 185–187

```
186 Возвращает T(typename T::transfer_tag_t{}, std::forward<Args>(args)...)
```

<a id="sym-2065898"></a>

## absl::container_internal::CommonAccess::Construct

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common.h, строка 190 · function

```
T absl::container_internal::CommonAccess::Construct(Args &&...args)
```

AST с фрагментами · строки 190–192

```
191 Возвращает T(typename T::construct_tag_t{}, std::forward<Args>(args)...)
```

<a id="sym-2065899"></a>

## absl::container_internal::common_policy_traits::construct

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common_policy_traits.h, строка 42 · function

```
void absl::container_internal::common_policy_traits::construct(Alloc * alloc,slot_type * slot,Args &&...args)
```

AST · строки 42–44

```
43 Вызывает Policy::construct(alloc, slot, std::forward<Args>(args)...)
```

<a id="sym-2065900"></a>

## absl::container_internal::common_policy_traits::destroy

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common_policy_traits.h, строка 50 · function

```
auto absl::container_internal::common_policy_traits::destroy(Alloc * alloc,slot_type * slot)
```

Возвращает результат Policy::destroy с аргументами alloc, slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–52

```
51 Возвращает Policy::destroy(alloc, slot)
```

<a id="sym-2065901"></a>

## absl::container_internal::common_policy_traits::transfer

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common_policy_traits.h, строка 66 · function

```
void absl::container_internal::common_policy_traits::transfer(Alloc * alloc,slot_type * new_slot,slot_type * old_slot)
```

Передаёт управление transfer_impl с аргументами alloc, new_slot, old_slot, Rank2{}. Сам вызов записан как отдельная инструкция.

AST · строки 66–68

```
67 Вызывает transfer_impl(alloc, new_slot, old_slot, Rank2{})
```

<a id="sym-2065902"></a>

## absl::container_internal::common_policy_traits::element

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common_policy_traits.h, строка 75 · function

```
decltype(P::element (slot)) absl::container_internal::common_policy_traits::element(absl::remove_const_t<slot_type> * slot)
```

Возвращает результат P::element с аргументами slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает P::element(slot)
```

<a id="sym-2065903"></a>

## absl::container_internal::common_policy_traits::element

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common_policy_traits.h, строка 80 · function

```
decltype(P::element (slot)) absl::container_internal::common_policy_traits::element(const slot_type * slot)
```

Возвращает результат P::element с аргументами slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–82

```
81 Возвращает P::element(slot)
```

<a id="sym-2065904"></a>

## absl::container_internal::common_policy_traits::transfer_uses_memcpy

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common_policy_traits.h, строка 84 · function

```
bool absl::container_internal::common_policy_traits::transfer_uses_memcpy()
```

AST · строки 84–88

```
85 Возвращает std::is_same<decltype(transfer_impl<std::allocator<char>>( nullptr, nullptr, nullptr, Rank2{})), std::true_type>::value
```

<a id="sym-2065905"></a>

## absl::container_internal::common_policy_traits::destroy_is_trivial

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common_policy_traits.h, строка 92 · function

```
bool absl::container_internal::common_policy_traits::destroy_is_trivial()
```

AST · строки 92–95

```
93 Возвращает std::is_same<decltype(destroy<Alloc>(nullptr, nullptr)), std::true_type>::value
```

<a id="sym-2065906"></a>

## absl::container_internal::common_policy_traits::transfer_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common_policy_traits.h, строка 107 · function

```
decltype(P::transfer (alloc,new_slot,old_slot)) absl::container_internal::common_policy_traits::transfer_impl(Alloc * alloc,slot_type * new_slot,slot_type * old_slot,Rank2)
```

Возвращает результат P::transfer с аргументами alloc, new_slot, old_slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–112

```
111 Возвращает P::transfer(alloc, new_slot, old_slot)
```

<a id="sym-2065907"></a>

## absl::container_internal::common_policy_traits::transfer_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common_policy_traits.h, строка 119 · function

```
std::true_type absl::container_internal::common_policy_traits::transfer_impl(Alloc *,slot_type * new_slot,slot_type * old_slot,Rank1)
```

AST · строки 119–128

```
123 Вызывает std::memcpy( static_cast<void*>(std::launder( const_cast<std::remove_const_t<value_type>*>(&element(new_slot)))), static_cast<const void*>(&element(old_slot)), sizeof(value_type))
127 Возвращает {}
```

<a id="sym-2065908"></a>

## absl::container_internal::common_policy_traits::transfer_impl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/common_policy_traits.h, строка 132 · function

```
void absl::container_internal::common_policy_traits::transfer_impl(Alloc * alloc,slot_type * new_slot,slot_type * old_slot,Rank0)
```

AST · строки 132–136

```
134 Вызывает construct(alloc, new_slot, std::move(element(old_slot)))
135 Вызывает destroy(alloc, old_slot)
```

<a id="sym-2065909"></a>

## absl::container_internal::internal_compressed_tuple::ShouldUseBase

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 75 · function

```
bool absl::container_internal::internal_compressed_tuple::ShouldUseBase()
```

AST · строки 75–79

```
76 Возвращает std::is_class<T>::value && std::is_empty<T>::value && !std::is_final<T>::value && !std::is_base_of<uses_inheritance, T>::value
```

<a id="sym-2065910"></a>

## absl::container_internal::internal_compressed_tuple::Storage::Storage

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 87 · prototype

```
absl::container_internal::internal_compressed_tuple::Storage::Storage()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2065911"></a>

## absl::container_internal::internal_compressed_tuple::Storage::Storage

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 89 · function

```
absl::container_internal::internal_compressed_tuple::Storage::Storage(absl::in_place_t,V && v)
```

AST · строки 89–90

```
90 Инициализирует — : value(std::forward<V>(v))
90 Пустое тело функции.
```

<a id="sym-2065912"></a>

## absl::container_internal::internal_compressed_tuple::Storage::get

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 91 · function

```
const T & absl::container_internal::internal_compressed_tuple::Storage::get() const
```

Границы Ctags · строки 91–91

```
91 Возвращает value
```

<a id="sym-2065913"></a>

## absl::container_internal::internal_compressed_tuple::Storage::get

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 92 · function

```
T & absl::container_internal::internal_compressed_tuple::Storage::get()
```

Границы Ctags · строки 92–92

```
92 Возвращает value
```

<a id="sym-2065914"></a>

## absl::container_internal::internal_compressed_tuple::Storage::get

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 93 · function

```
const T && absl::container_internal::internal_compressed_tuple::Storage::get() const
```

Границы Ctags · строки 93–93

```
93 Возвращает std::move(*this).value
```

<a id="sym-2065915"></a>

## absl::container_internal::internal_compressed_tuple::Storage::get

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 94 · function

```
T && absl::container_internal::internal_compressed_tuple::Storage::get()
```

Границы Ctags · строки 94–94

```
94 Возвращает std::move(*this).value
```

<a id="sym-2065916"></a>

## absl::container_internal::internal_compressed_tuple::Storage::Storage

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 99 · prototype

```
absl::container_internal::internal_compressed_tuple::Storage::Storage()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2065917"></a>

## absl::container_internal::internal_compressed_tuple::Storage::Storage

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 102 · function

```
absl::container_internal::internal_compressed_tuple::Storage::Storage(absl::in_place_t,V && v)
```

AST · строки 102–102

```
102 Инициализирует — : T(std::forward<V>(v))
102 Пустое тело функции.
```

<a id="sym-2065918"></a>

## absl::container_internal::internal_compressed_tuple::Storage::get

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 104 · function

```
const T & absl::container_internal::internal_compressed_tuple::Storage::get() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 104–104

```
104 Возвращает *this
```

<a id="sym-2065919"></a>

## absl::container_internal::internal_compressed_tuple::Storage::get

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 105 · function

```
T & absl::container_internal::internal_compressed_tuple::Storage::get()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 105–105

```
105 Возвращает *this
```

<a id="sym-2065920"></a>

## absl::container_internal::internal_compressed_tuple::Storage::get

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 106 · function

```
const T && absl::container_internal::internal_compressed_tuple::Storage::get() const
```

Возвращает результат std::move с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 106–106

```
106 Возвращает std::move(*this)
```

<a id="sym-2065921"></a>

## absl::container_internal::internal_compressed_tuple::Storage::get

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 107 · function

```
T && absl::container_internal::internal_compressed_tuple::Storage::get()
```

Возвращает результат std::move с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 107–107

```
107 Возвращает std::move(*this)
```

<a id="sym-2065922"></a>

## absl::container_internal::internal_compressed_tuple::CompressedTupleImpl::CompressedTupleImpl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 122 · prototype

```
absl::container_internal::internal_compressed_tuple::CompressedTupleImpl::CompressedTupleImpl()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2065923"></a>

## absl::container_internal::internal_compressed_tuple::CompressedTupleImpl::CompressedTupleImpl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 124 · function

```
absl::container_internal::internal_compressed_tuple::CompressedTupleImpl::CompressedTupleImpl(absl::in_place_t,Vs &&...args)
```

AST · строки 124–125

```
125 Инициализирует — : Storage<Ts, I>(absl::in_place, std::forward<Vs>(args))...
125 Пустое тело функции.
```

<a id="sym-2065924"></a>

## absl::container_internal::internal_compressed_tuple::CompressedTupleImpl::CompressedTupleImpl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 134 · prototype

```
absl::container_internal::internal_compressed_tuple::CompressedTupleImpl::CompressedTupleImpl()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2065925"></a>

## absl::container_internal::internal_compressed_tuple::CompressedTupleImpl::CompressedTupleImpl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 136 · function

```
absl::container_internal::internal_compressed_tuple::CompressedTupleImpl::CompressedTupleImpl(absl::in_place_t,Vs &&...args)
```

AST · строки 136–137

```
137 Инициализирует — : Storage<Ts, I, false>(absl::in_place, std::forward<Vs>(args))...
137 Пустое тело функции.
```

<a id="sym-2065926"></a>

## absl::container_internal::internal_compressed_tuple::Or

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 141 · prototype

```
std::false_type absl::container_internal::internal_compressed_tuple::Or(std::initializer_list<std::false_type>)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065927"></a>

## absl::container_internal::internal_compressed_tuple::Or

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 142 · prototype

```
std::true_type absl::container_internal::internal_compressed_tuple::Or(std::initializer_list<bool>)
```

Реализация для этой записи пока не установлена.

<a id="sym-2065928"></a>

## absl::container_internal::internal_compressed_tuple::ShouldAnyUseBase

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 147 · function

```
bool absl::container_internal::internal_compressed_tuple::ShouldAnyUseBase()
```

AST с фрагментами · строки 147–150

```
148 Возвращает decltype( Or({std::integral_constant<bool, ShouldUseBase<Ts>()>()...})){}
```

<a id="sym-2065929"></a>

## absl::container_internal::CompressedTuple::CompressedTuple

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 218 · function

```
absl::container_internal::CompressedTuple::CompressedTuple()
```

AST · строки 218–218

```
218 Инициализирует — : CompressedTuple::CompressedTupleImpl()
218 Пустое тело функции.
```

<a id="sym-2065930"></a>

## absl::container_internal::CompressedTuple::CompressedTuple

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 222 · function

```
absl::container_internal::CompressedTuple::CompressedTuple(const Ts &...base)
```

AST · строки 222–223

```
223 Инициализирует — : CompressedTuple::CompressedTupleImpl(absl::in_place, base...)
223 Пустое тело функции.
```

<a id="sym-2065931"></a>

## absl::container_internal::CompressedTuple::CompressedTuple

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 234 · function

```
absl::container_internal::CompressedTuple::CompressedTuple(First && first,Vs &&...base)
```

AST · строки 234–237

```
235 Инициализирует — : CompressedTuple::CompressedTupleImpl(absl::in_place, std::forward<First>(first), std::forward<Vs>(base)...)
237 Пустое тело функции.
```

<a id="sym-2065932"></a>

## absl::container_internal::CompressedTuple::get

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 240 · function

```
ElemT<I> & absl::container_internal::CompressedTuple::get()
```

Границы Ctags · строки 240–242

```
241 Возвращает StorageT<I>::get()
```

<a id="sym-2065933"></a>

## absl::container_internal::CompressedTuple::get

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 245 · function

```
const ElemT<I> & absl::container_internal::CompressedTuple::get() const
```

Границы Ctags · строки 245–247

```
246 Возвращает StorageT<I>::get()
```

<a id="sym-2065934"></a>

## absl::container_internal::CompressedTuple::get

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 250 · function

```
ElemT<I> && absl::container_internal::CompressedTuple::get()
```

Границы Ctags · строки 250–252

```
251 Возвращает std::move(*this).StorageT<I>::get()
```

<a id="sym-2065935"></a>

## absl::container_internal::CompressedTuple::get

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/compressed_tuple.h, строка 255 · function

```
const ElemT<I> && absl::container_internal::CompressedTuple::get() const
```

Границы Ctags · строки 255–257

```
256 Возвращает std::move(*this).StorageT<I>::get()
```

<a id="sym-2065936"></a>

## absl::container_internal::Allocate

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 55 · function

```
void * absl::container_internal::Allocate(Alloc * alloc,size_t n)
```

AST · строки 55–69

```
56 Операция — static_assert(Alignment > 0, "");
57 Вызывает assert(n && "n must be positive")
58 Операция — using M = AlignedType<Alignment>;
59 Операция — using A = typename absl::allocator_traits<Alloc>::template rebind_alloc<M>;
60 Операция — using AT = typename absl::allocator_traits<Alloc>::template rebind_traits<M>;
64 Объявляет — A my_mem_alloc(*alloc);
65 Объявляет — void* p = AT::allocate(my_mem_alloc, (n + sizeof(M) - 1) / sizeof(M));
66 Вызывает assert(reinterpret_cast<uintptr_t>(p) % Alignment == 0 && "allocator does not respect alignment")
68 Возвращает p
```

<a id="sym-2065937"></a>

## absl::container_internal::IsDestructionTrivial

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 74 · function

```
auto absl::container_internal::IsDestructionTrivial()
```

AST · строки 74–81

```
75 Объявляет — constexpr bool result = std::is_trivially_destructible<ValueType>::value && std::is_same<typename absl::allocator_traits< Allocator>::template rebind_alloc<char>, std::allocator<char>>::value;
80 Возвращает std::integral_constant<bool, result>()
```

<a id="sym-2065938"></a>

## absl::container_internal::Deallocate

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 86 · function

```
void absl::container_internal::Deallocate(Alloc * alloc,void * p,size_t n)
```

AST · строки 86–98

```
87 Операция — static_assert(Alignment > 0, "");
88 Вызывает assert(n && "n must be positive")
89 Операция — using M = AlignedType<Alignment>;
90 Операция — using A = typename absl::allocator_traits<Alloc>::template rebind_alloc<M>;
91 Операция — using AT = typename absl::allocator_traits<Alloc>::template rebind_traits<M>;
95 Объявляет — A my_mem_alloc(*alloc);
96 Вызывает AT::deallocate(my_mem_alloc, static_cast<M*>(p), (n + sizeof(M) - 1) / sizeof(M))
```

<a id="sym-2065939"></a>

## absl::container_internal::memory_internal::ConstructFromTupleImpl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 105 · function

```
void absl::container_internal::memory_internal::ConstructFromTupleImpl(Alloc * alloc,T * ptr,Tuple && t,absl::index_sequence<I...>)
```

AST · строки 105–109

```
107 Вызывает absl::allocator_traits<Alloc>::construct( *alloc, ptr, std::get<I>(std::forward<Tuple>(t))...)
```

<a id="sym-2065940"></a>

## absl::container_internal::memory_internal::WithConstructedImplF::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 114 · function

```
decltype(std::declval<F> ()(std::declval<T> ())) absl::container_internal::memory_internal::WithConstructedImplF::operator ()(Args &&...args) const
```

AST · строки 114–117

```
116 Возвращает std::forward<F>(f)(T(std::forward<Args>(args)...))
```

<a id="sym-2065941"></a>

## absl::container_internal::memory_internal::WithConstructedImpl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 122 · function

```
decltype(std::declval<F> ()(std::declval<T> ())) absl::container_internal::memory_internal::WithConstructedImpl(Tuple && t,absl::index_sequence<Is...>,F && f)
```

AST · строки 122–126

```
124 Возвращает WithConstructedImplF<T, F>{std::forward<F>(f)}( std::get<Is>(std::forward<Tuple>(t))...)
```

<a id="sym-2065942"></a>

## absl::container_internal::memory_internal::TupleRefImpl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 129 · function

```
decltype(std::forward_as_tuple (std::get<Is> (std::forward<T> (t))...)) absl::container_internal::memory_internal::TupleRefImpl(T && t,absl::index_sequence<Is...>)
```

AST · строки 129–132

```
131 Возвращает std::forward_as_tuple(std::get<Is>(std::forward<T>(t))...)
```

<a id="sym-2065943"></a>

## absl::container_internal::memory_internal::TupleRef

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 137 · function

```
decltype(TupleRefImpl (std::forward<T> (t),absl::make_index_sequence<std::tuple_size<typename std::decay<T>::type>::value> ())) absl::container_internal::memory_internal::TupleRef(T && t)
```

AST · строки 137–145

```
141 Возвращает TupleRefImpl( std::forward<T>(t), absl::make_index_sequence< std::tuple_size<typename std::decay<T>::type>::value>())
```

<a id="sym-2065944"></a>

## absl::container_internal::memory_internal::DecomposePairImpl

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 150 · function

```
decltype(std::declval<F> ()(std::declval<const K &> (),std::piecewise_construct,std::declval<std::tuple<K>> (),std::declval<V> ())) absl::container_internal::memory_internal::DecomposePairImpl(F && f,std::pair<std::tuple<K>,V> p)
```

AST · строки 150–154

```
151 Объявляет — const auto& key = std::get<0>(p.first);
152 Возвращает std::forward<F>(f)(key, std::piecewise_construct, std::move(p.first), std::move(p.second))
```

<a id="sym-2065945"></a>

## absl::container_internal::ConstructFromTuple

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 161 · function

```
void absl::container_internal::ConstructFromTuple(Alloc * alloc,T * ptr,Tuple && t)
```

AST · строки 161–166

```
162 Вызывает memory_internal::ConstructFromTupleImpl( alloc, ptr, std::forward<Tuple>(t), absl::make_index_sequence< std::tuple_size<typename std::decay<Tuple>::type>::value>())
```

<a id="sym-2065946"></a>

## absl::container_internal::WithConstructed

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 171 · function

```
decltype(std::declval<F> ()(std::declval<T> ())) absl::container_internal::WithConstructed(Tuple && t,F && f)
```

AST · строки 171–178

```
173 Возвращает memory_internal::WithConstructedImpl<T>( std::forward<Tuple>(t), absl::make_index_sequence< std::tuple_size<typename std::decay<Tuple>::type>::value>(), std::forward<F>(f))
```

<a id="sym-2065947"></a>

## absl::container_internal::PairArgs

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 191 · function

```
std::pair<std::tuple<>,std::tuple<>> absl::container_internal::PairArgs()
```

AST · строки 191–191

```
191 Возвращает {}
```

<a id="sym-2065948"></a>

## absl::container_internal::PairArgs

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 193 · function

```
std::pair<std::tuple<F &&>,std::tuple<S &&>> absl::container_internal::PairArgs(F && f,S && s)
```

AST · строки 193–196

```
194 Возвращает {std::piecewise_construct, std::forward_as_tuple(std::forward<F>(f)), std::forward_as_tuple(std::forward<S>(s))}
```

<a id="sym-2065949"></a>

## absl::container_internal::PairArgs

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 198 · function

```
std::pair<std::tuple<const F &>,std::tuple<const S &>> absl::container_internal::PairArgs(const std::pair<F,S> & p)
```

Возвращает результат PairArgs с аргументами p.first, p.second. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает PairArgs(p.first, p.second)
```

<a id="sym-2065950"></a>

## absl::container_internal::PairArgs

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 203 · function

```
std::pair<std::tuple<F &&>,std::tuple<S &&>> absl::container_internal::PairArgs(std::pair<F,S> && p)
```

AST · строки 203–205

```
204 Возвращает PairArgs(std::forward<F>(p.first), std::forward<S>(p.second))
```

<a id="sym-2065951"></a>

## absl::container_internal::PairArgs

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 207 · function

```
decltype(std::make_pair (memory_internal::TupleRef (std::forward<F> (f)),memory_internal::TupleRef (std::forward<S> (s)))) absl::container_internal::PairArgs(std::piecewise_construct_t,F && f,S && s)
```

AST · строки 207–212

```
210 Возвращает std::make_pair(memory_internal::TupleRef(std::forward<F>(f)), memory_internal::TupleRef(std::forward<S>(s)))
```

<a id="sym-2065952"></a>

## absl::container_internal::DecomposePair

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 216 · function

```
decltype(memory_internal::DecomposePairImpl (std::forward<F> (f),PairArgs (std::forward<Args> (args)...))) absl::container_internal::DecomposePair(F && f,Args &&...args)
```

AST · строки 216–221

```
219 Возвращает memory_internal::DecomposePairImpl( std::forward<F>(f), PairArgs(std::forward<Args>(args)...))
```

<a id="sym-2065953"></a>

## absl::container_internal::DecomposeValue

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 226 · function

```
decltype(std::declval<F> ()(std::declval<const Arg &> (),std::declval<Arg> ())) absl::container_internal::DecomposeValue(F && f,Arg && arg)
```

AST · строки 226–229

```
227 Объявляет — const auto& key = arg;
228 Возвращает std::forward<F>(f)(key, std::forward<Arg>(arg))
```

<a id="sym-2065954"></a>

## absl::container_internal::SanitizerPoisonMemoryRegion

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 232 · function

```
void absl::container_internal::SanitizerPoisonMemoryRegion(const void * m,size_t s)
```

AST · строки 232–241

```
233 Ветка препроцессора — #ifdef ABSL_HAVE_ADDRESS_SANITIZER
234   Вызывает ASAN_POISON_MEMORY_REGION(m, s)
236 Ветка препроцессора — #ifdef ABSL_HAVE_MEMORY_SANITIZER
237   Вызывает __msan_poison(m, s)
239 Операция — (void)m
240 Операция — (void)s
```

<a id="sym-2065955"></a>

## absl::container_internal::SanitizerUnpoisonMemoryRegion

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 243 · function

```
void absl::container_internal::SanitizerUnpoisonMemoryRegion(const void * m,size_t s)
```

AST · строки 243–252

```
244 Ветка препроцессора — #ifdef ABSL_HAVE_ADDRESS_SANITIZER
245   Вызывает ASAN_UNPOISON_MEMORY_REGION(m, s)
247 Ветка препроцессора — #ifdef ABSL_HAVE_MEMORY_SANITIZER
248   Вызывает __msan_unpoison(m, s)
250 Операция — (void)m
251 Операция — (void)s
```

<a id="sym-2065956"></a>

## absl::container_internal::SanitizerPoisonObject

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 255 · function

```
void absl::container_internal::SanitizerPoisonObject(const T * object)
```

AST · строки 255–257

```
256 Вызывает SanitizerPoisonMemoryRegion(object, sizeof(T))
```

<a id="sym-2065957"></a>

## absl::container_internal::SanitizerUnpoisonObject

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 260 · function

```
void absl::container_internal::SanitizerUnpoisonObject(const T * object)
```

AST · строки 260–262

```
261 Вызывает SanitizerUnpoisonMemoryRegion(object, sizeof(T))
```

<a id="sym-2065958"></a>

## absl::container_internal::memory_internal::IsLayoutCompatible::LayoutCompatible

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 294 · function

```
bool absl::container_internal::memory_internal::IsLayoutCompatible::LayoutCompatible()
```

AST · строки 294–301

```
295 Возвращает std::is_standard_layout<P>() && sizeof(P) == sizeof(Pair) && alignof(P) == alignof(Pair) && memory_internal::OffsetOf<P>::kFirst == memory_internal::OffsetOf<Pair>::kFirst && memory_internal::OffsetOf<P>::kSecond == memory_internal::OffsetOf<Pair>::kSecond
```

<a id="sym-2065959"></a>

## absl::container_internal::map_slot_type::map_slot_type

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 341 · function

```
absl::container_internal::map_slot_type::map_slot_type()
```

AST · строки 341–341

```
341 Пустое тело функции.
```

<a id="sym-2065960"></a>

## absl::container_internal::map_slot_type::~map_slot_type

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 342 · prototype

```
absl::container_internal::map_slot_type::~map_slot_type()
```

Явное объявление · строки 342–342

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2065961"></a>

## absl::container_internal::map_slot_policy::emplace

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 360 · function

```
void absl::container_internal::map_slot_policy::emplace(slot_type * slot)
```

AST · строки 360–364

```
363 Операция — new (slot) slot_type
```

<a id="sym-2065962"></a>

## absl::container_internal::map_slot_policy::element

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 371 · function

```
value_type & absl::container_internal::map_slot_policy::element(slot_type * slot)
```

Границы Ctags · строки 371–371

```
371 Возвращает slot->value
```

<a id="sym-2065963"></a>

## absl::container_internal::map_slot_policy::element

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 372 · function

```
const value_type & absl::container_internal::map_slot_policy::element(const slot_type * slot)
```

Границы Ctags · строки 372–374

```
373 Возвращает slot->value
```

<a id="sym-2065964"></a>

## absl::container_internal::map_slot_policy::mutable_key

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 379 · function

```
K & absl::container_internal::map_slot_policy::mutable_key(slot_type * slot)
```

Границы Ctags · строки 379–385

```
382 Возвращает kMutableKeys::value ? slot->key : *std::launder(const_cast<K*>( std::addressof(slot->value.first)))
```

<a id="sym-2065965"></a>

## absl::container_internal::map_slot_policy::mutable_key

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 387 · function

```
const K & absl::container_internal::map_slot_policy::mutable_key(slot_type * slot)
```

Возвращает результат key с аргументами slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 387–387

```
387 Возвращает key(slot)
```

<a id="sym-2065966"></a>

## absl::container_internal::map_slot_policy::key

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 390 · function

```
const K & absl::container_internal::map_slot_policy::key(const slot_type * slot)
```

Выбирает возвращаемое выражение по условию kMutableKeys::value. При истинном условии вычисляется slot->key, при ложном — slot->value.first.

Границы Ctags · строки 390–392

```
391 Возвращает kMutableKeys::value ? slot->key : slot->value.first
```

<a id="sym-2065967"></a>

## absl::container_internal::map_slot_policy::construct

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 395 · function

```
void absl::container_internal::map_slot_policy::construct(Allocator * alloc,slot_type * slot,Args &&...args)
```

AST · строки 395–404

```
396 Вызывает emplace(slot)
397 Если (kMutableKeys::value)
398   Вызывает absl::allocator_traits<Allocator>::construct(*alloc, &slot->mutable_value, std::forward<Args>(args)...)
400 Иначе
401   Вызывает absl::allocator_traits<Allocator>::construct(*alloc, &slot->value, std::forward<Args>(args)...)
```

<a id="sym-2065968"></a>

## absl::container_internal::map_slot_policy::construct

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 408 · function

```
void absl::container_internal::map_slot_policy::construct(Allocator * alloc,slot_type * slot,slot_type * other)
```

AST · строки 408–417

```
409 Вызывает emplace(slot)
410 Если (kMutableKeys::value)
411   Вызывает absl::allocator_traits<Allocator>::construct( *alloc, &slot->mutable_value, std::move(other->mutable_value))
413 Иначе
414   Вызывает absl::allocator_traits<Allocator>::construct(*alloc, &slot->value, std::move(other->value))
```

<a id="sym-2065969"></a>

## absl::container_internal::map_slot_policy::construct

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 421 · function

```
void absl::container_internal::map_slot_policy::construct(Allocator * alloc,slot_type * slot,const slot_type * other)
```

AST · строки 421–426

```
423 Вызывает emplace(slot)
424 Вызывает absl::allocator_traits<Allocator>::construct(*alloc, &slot->value, other->value)
```

<a id="sym-2065970"></a>

## absl::container_internal::map_slot_policy::destroy

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 429 · function

```
auto absl::container_internal::map_slot_policy::destroy(Allocator * alloc,slot_type * slot)
```

AST · строки 429–436

```
430 Если (kMutableKeys::value)
431   Вызывает absl::allocator_traits<Allocator>::destroy(*alloc, &slot->mutable_value)
432 Иначе
433   Вызывает absl::allocator_traits<Allocator>::destroy(*alloc, &slot->value)
435 Возвращает IsDestructionTrivial<Allocator, value_type>()
```

<a id="sym-2065971"></a>

## absl::container_internal::map_slot_policy::transfer

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 439 · function

```
auto absl::container_internal::map_slot_policy::transfer(Allocator * alloc,slot_type * new_slot,slot_type * old_slot)
```

AST с фрагментами · строки 439–464

```
441 Объявляет — auto is_relocatable = typename absl::is_trivially_relocatable<value_type>::type();
444 Вызывает emplace(new_slot)
445 Ветка препроцессора — #if defined(__cpp_lib_launder) && __cpp_lib_launder >= 201606
446   Если (is_relocatable)
448     Вызывает std::memcpy(static_cast<void*>(std::launder(&new_slot->value)), static_cast<const void*>(&old_slot->value), sizeof(value_type))
451     Возвращает is_relocatable
455 Если (kMutableKeys::value)
456   Вызывает absl::allocator_traits<Allocator>::construct( *alloc, &new_slot->mutable_value, std::move(old_slot->mutable_value))
458 Иначе
459   Вызывает absl::allocator_traits<Allocator>::construct(*alloc, &new_slot->value, std::move(old_slot->value))
462 Вызывает destroy(alloc, old_slot)
463 Возвращает is_relocatable
```

<a id="sym-2065972"></a>

## absl::container_internal::TypeErasedApplyToSlotFn

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 473 · function

```
size_t absl::container_internal::TypeErasedApplyToSlotFn(const void * fn,void * slot)
```

AST · строки 473–476

```
474 Объявляет — const auto* f = static_cast<const Fn*>(fn);
475 Возвращает (*f)(*static_cast<const T*>(slot))
```

<a id="sym-2065973"></a>

## absl::container_internal::TypeErasedDerefAndApplyToSlotFn

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/container_memory.h, строка 481 · function

```
size_t absl::container_internal::TypeErasedDerefAndApplyToSlotFn(const void * fn,void * slot_ptr)
```

AST · строки 481–485

```
482 Объявляет — const auto* f = static_cast<const Fn*>(fn);
483 Объявляет — const T* slot = *static_cast<const T**>(slot_ptr);
484 Возвращает (*f)(*slot)
```

<a id="sym-2065974"></a>

## absl::container_internal::StringHash::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_function_defaults.h, строка 79 · function

```
size_t absl::container_internal::StringHash::operator ()(absl::string_view v) const
```

AST · строки 79–81

```
80 Возвращает absl::Hash<absl::string_view>{}(v)
```

<a id="sym-2065975"></a>

## absl::container_internal::StringHash::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_function_defaults.h, строка 82 · function

```
size_t absl::container_internal::StringHash::operator ()(const absl::Cord & v) const
```

AST · строки 82–84

```
83 Возвращает absl::Hash<absl::Cord>{}(v)
```

<a id="sym-2065976"></a>

## absl::container_internal::StringEq::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_function_defaults.h, строка 89 · function

```
bool absl::container_internal::StringEq::operator ()(absl::string_view lhs,absl::string_view rhs) const
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 89–91

```
90 Возвращает lhs == rhs
```

<a id="sym-2065977"></a>

## absl::container_internal::StringEq::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_function_defaults.h, строка 92 · function

```
bool absl::container_internal::StringEq::operator ()(const absl::Cord & lhs,const absl::Cord & rhs) const
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 92–94

```
93 Возвращает lhs == rhs
```

<a id="sym-2065978"></a>

## absl::container_internal::StringEq::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_function_defaults.h, строка 95 · function

```
bool absl::container_internal::StringEq::operator ()(const absl::Cord & lhs,absl::string_view rhs) const
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 95–97

```
96 Возвращает lhs == rhs
```

<a id="sym-2065979"></a>

## absl::container_internal::StringEq::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_function_defaults.h, строка 98 · function

```
bool absl::container_internal::StringEq::operator ()(absl::string_view lhs,const absl::Cord & rhs) const
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 98–100

```
99 Возвращает lhs == rhs
```

<a id="sym-2065980"></a>

## absl::container_internal::BasicStringHash::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_function_defaults.h, строка 122 · function

```
size_t absl::container_internal::BasicStringHash::operator ()(std::basic_string_view<TChar> v) const
```

AST · строки 122–124

```
123 Возвращает absl::Hash<std::basic_string_view<TChar>>{}(v)
```

<a id="sym-2065981"></a>

## absl::container_internal::BasicStringEq::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_function_defaults.h, строка 130 · function

```
bool absl::container_internal::BasicStringEq::operator ()(std::basic_string_view<TChar> lhs,std::basic_string_view<TChar> rhs) const
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 130–133

```
132 Возвращает lhs == rhs
```

<a id="sym-2065982"></a>

## absl::container_internal::HashEq::Hash::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_function_defaults.h, строка 164 · function

```
size_t absl::container_internal::HashEq::Hash::operator ()(const U & ptr) const
```

AST · строки 164–166

```
165 Возвращает absl::Hash<const T*>{}(HashEq::ToPtr(ptr))
```

<a id="sym-2065983"></a>

## absl::container_internal::HashEq::Eq::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_function_defaults.h, строка 171 · function

```
bool absl::container_internal::HashEq::Eq::operator ()(const A & a,const B & b) const
```

AST · строки 171–173

```
172 Возвращает HashEq::ToPtr(a) == HashEq::ToPtr(b)
```

<a id="sym-2065984"></a>

## absl::container_internal::HashEq::ToPtr

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_function_defaults.h, строка 177 · function

```
const T * absl::container_internal::HashEq::ToPtr(const T * ptr)
```

AST · строки 177–177

```
177 Возвращает ptr
```

<a id="sym-2065985"></a>

## absl::container_internal::HashEq::ToPtr

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_function_defaults.h, строка 179 · function

```
const T * absl::container_internal::HashEq::ToPtr(const std::unique_ptr<U,D> & ptr)
```

Возвращает результат ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–181

```
180 Возвращает ptr.get()
```

<a id="sym-2065986"></a>

## absl::container_internal::HashEq::ToPtr

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_function_defaults.h, строка 183 · function

```
const T * absl::container_internal::HashEq::ToPtr(const std::shared_ptr<U> & ptr)
```

Возвращает результат ptr.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–185

```
184 Возвращает ptr.get()
```

<a id="sym-2065987"></a>

## absl::container_internal::hash_internal::GetSharedRng

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_generator_testing.h, строка 51 · prototype

```
std::mt19937_64 * absl::container_internal::hash_internal::GetSharedRng()
```

Реализация для этой записи пока не установлена.

<a id="sym-2065988"></a>

## absl::container_internal::hash_internal::operator <<

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_generator_testing.h, строка 63 · function

```
std::ostream & absl::container_internal::hash_internal::operator <<(std::ostream & o,const EnumClass & ec)
```

Границы Ctags · строки 63–65

```
64 Возвращает o << static_cast<uint64_t>(ec)
```

<a id="sym-2065989"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_generator_testing.h, строка 72 · function

```
T absl::container_internal::hash_internal::Generator::operator ()() const
```

AST · строки 72–75

```
73 Объявляет — std::uniform_int_distribution<T> dist;
74 Возвращает dist(*GetSharedRng())
```

<a id="sym-2065990"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_generator_testing.h, строка 80 · function

```
Enum absl::container_internal::hash_internal::Generator::operator ()() const
```

AST · строки 80–88

```
81 Объявляет — std::uniform_int_distribution<typename std::underlying_type<Enum>::type> dist;
83 Цикл с условием — while (true)
84   Объявляет — auto variate = dist(*GetSharedRng());
85   Если (variate != kEnumEmpty && variate != kEnumDeleted)
86     Возвращает static_cast<Enum>(variate)
```

<a id="sym-2065991"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_generator_testing.h, строка 93 · function

```
EnumClass absl::container_internal::hash_internal::Generator::operator ()() const
```

AST · строки 93–102

```
94 Объявляет — std::uniform_int_distribution< typename std::underlying_type<EnumClass>::type> dist;
97 Цикл с условием — while (true)
98   Объявляет — EnumClass variate = static_cast<EnumClass>(dist(*GetSharedRng()));
99   Если (variate != EnumClass::kEmpty && variate != EnumClass::kDeleted)
100     Возвращает static_cast<EnumClass>(variate)
```

<a id="sym-2065992"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_generator_testing.h, строка 107 · prototype

```
std::string absl::container_internal::hash_internal::Generator::operator ()() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2065993"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_generator_testing.h, строка 112 · prototype

```
absl::string_view absl::container_internal::hash_internal::Generator::operator ()() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2065994"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_generator_testing.h, строка 117 · function

```
NonStandardLayout absl::container_internal::hash_internal::Generator::operator ()() const
```

AST · строки 117–119

```
118 Возвращает NonStandardLayout(Generator<std::string>()())
```

<a id="sym-2065995"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_generator_testing.h, строка 124 · function

```
std::pair<K,V> absl::container_internal::hash_internal::Generator::operator ()() const
```

AST · строки 124–127

```
125 Возвращает std::pair<K, V>(Generator<typename std::decay<K>::type>()(), Generator<typename std::decay<V>::type>()())
```

<a id="sym-2065996"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_generator_testing.h, строка 132 · function

```
std::tuple<Ts...> absl::container_internal::hash_internal::Generator::operator ()() const
```

AST · строки 132–134

```
133 Возвращает std::tuple<Ts...>(Generator<typename std::decay<Ts>::type>()()...)
```

<a id="sym-2065997"></a>

## absl::container_internal::hash_internal::Generator::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_generator_testing.h, строка 139 · function

```
std::unique_ptr<T> absl::container_internal::hash_internal::Generator::operator ()() const
```

AST · строки 139–141

```
140 Возвращает absl::make_unique<T>(Generator<T>()())
```

<a id="sym-2065998"></a>

## absl::container_internal::hash_internal::UniqueGenerator::operator ()

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_generator_testing.h, строка 165 · function

```
T absl::container_internal::hash_internal::UniqueGenerator::operator ()()
```

AST · строки 165–174

```
166 Вызывает assert(values.size() < kMaxValues)
167 Цикл — for (;;)
168   Объявляет — T value = gen();
169   Если (std::find(values.begin(), values.end(), value) == values.end())
170     Вызывает values.push_back(value)
171     Возвращает value
```

<a id="sym-2065999"></a>

## absl::container_internal::hash_testing_internal::WithId::WithId

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 39 · function

```
absl::container_internal::hash_testing_internal::WithId::WithId()
```

AST · строки 39–39

```
39 Инициализирует — : id_(next_id<Derived>())
39 Пустое тело функции.
```

<a id="sym-2066000"></a>

## absl::container_internal::hash_testing_internal::WithId::WithId

Source/ThirdParty/abseil/20240722.0/include/absl/container/internal/hash_policy_testing.h, строка 40 · function

```
absl::container_internal::hash_testing_internal::WithId::WithId(const WithId & that)
```

AST · строки 40–40

```
40 Инициализирует — : id_(that.id_)
40 Пустое тело функции.
```

